//! A **strip node** (ADR 0031 §1.1): it **gathers** its inputs in canonical order
//! (`graph::gather`), then polarity → swap → inserts → EQ → width → pan law → fader, and
//! leaves for its consumers its **post-chain pair** and gains (what an undelayed send
//! scales), its **output edge** (what its destination adds as it is), each delayed send's
//! line output, its key (`l · gl`, for the inserts keyed from it) and its capture frames.
//!
//! A strip runs **whole passes** — usually the whole block — where the serial engine called
//! its chain once per segment, cut at every event of every track. It runs on whichever
//! thread of the pool takes it: everything it writes is its own cells, and everything it
//! reads from others is a producer's output the plan makes it wait for.

use super::ctx::{Frame, In};
use super::exec::{Nodes, Scratch};
use super::*;
use crate::automation::Ramp;
use crate::graph::gather::{add_stereo, Contribution};
use crate::profile::Node;
use std::sync::atomic::Ordering::Relaxed;

/// One mixer strip on the audio thread: its inserts and its controls. What it leaves for
/// its consumers each pass is its [`StripOut`].
///
/// Everything is allocated once for every possible strip, so routing can change with a
/// snapshot and nothing is allocated for it (ADR 0005).
#[allow(clippy::vec_box)]
pub(crate) struct StripSlot {
    pub id: Option<StripId>,
    /// Insert chain in processing order; capacity fixed at construction.
    pub effects: Vec<Box<EffectUnit>>,
    pub bypass: Box<[bool]>, // r47:inserts
    /// Each slot's dry/wet; 1.0 is skipped entirely.
    pub mix: Box<[f32]>, // r47:inserts
    /// The whole chain in or out.
    pub fx_enabled: bool,
    /// The strip's own EQ, one per channel. `eq_flat` says whether it runs at all.
    pub eq_l: ChannelEq,
    pub eq_r: ChannelEq,
    pub eq_flat: bool,
    pub gain: f32,
    pub pan: f32,
    pub width: f32,
    pub phase_invert: bool,
    pub swap: bool,
    pub muted: bool,
    /// The strip slot this one feeds; `None` is the master.
    pub output: Option<usize>,
    /// Sends as `(strip slot, level)`; the first `send_count` are live.
    pub sends: [(usize, f32); MAX_SENDS_PER_STRIP],
    /// Where each send takes its copy (aligned with `sends`): after the fader, or before
    /// it and the pan law (round 25, ADR 0041 §2).
    pub send_tap: [SendTap; MAX_SENDS_PER_STRIP],
    pub send_count: usize,
    /// A live send is pre-fader: under a fader ride, the pair before the ramp is kept.
    pub has_pre: bool,
    /// Per insert (aligned with `effects`): the strip it is keyed from, by id as the
    /// snapshot says and by slot once resolved — and whether that strip runs before this
    /// one (a key from a strip processed later is silence, as the serial engine heard it).
    pub key_id: Box<[Option<StripId>]>, // r47:inserts
    pub key: Box<[Option<usize>]>, // r47:inserts
    pub key_before: Box<[bool]>,   // r47:inserts
    /// Per insert: the track whose notes it hears (ADR 0022), and its place among the
    /// processor's listeners once resolved.
    pub midi_id: Box<[Option<TrackId>]>, // r47:inserts
    pub listener: Box<[Option<u16>]>, // r47:inserts
    /// Something's detector listens to this strip, so its post-fader output is kept.
    pub is_key: bool,
    /// r40:pads — the recorder's tap this strip writes after its inserts while recording
    /// (a track on it records *After FX*, ADR 0118).
    pub rec_tap: Option<u8>,
    /// Something came in, the last pass.
    pub active: bool,
    /// The block's peak, and the block it belongs to.
    pub peak: f32,
    /// r51:w-editors — the block's peak, left and right apart (`peak` is their larger).
    pub peak_lr: [f32; 2],
    pub peak_block: u64,
    /// Its compensation lines: the output edge, each send, each latent insert's dry path.
    pub out_line: Option<usize>,
    pub send_line: [Option<usize>; MAX_SENDS_PER_STRIP],
    pub dry_line: Box<[Option<usize>]>, // r47:inserts
    /// Automated fader and pan ramping (ADR 0027).
    pub gain_ramp: Option<Ramp>,
    pub pan_ramp: Option<Ramp>,
    /// A mix cue's fade over this control segment (ADR 0093 §3), on what leaves the chain.
    pub scene_env: Option<Ramp>, // r36:mix
    /// Its own pan law in place of the project's (ADR 0100: a pad's strip). // r37:drums
    pub law: Option<PanLaw>, // r37:drums
    /// A pad's chain (ADR 0100 §6): it rests while nothing comes in and its inserts are at
    /// rest. // r37:drums
    pub chain: bool, // r37:drums
    /// A pad's chain: the track slot of the kit it belongs to, whose stem its output joins
    /// (ADR 0100 §9: the chain is the instrument's sound). // r37:fixes
    pub chain_of: Option<usize>, // r37:fixes
    /// The output's peak since the last control point, for a modulator that follows the
    /// strip (ADR 0057); the control phase reads and empties it.
    pub follow_peak: f32,
    /// Frozen (ADR 0064): the render it plays into its width instead of what it gathers and
    /// its chain, and where its reader is.
    pub frozen: Option<Arc<crate::freeze::FrozenHandle>>,
    /// Frozen but played live for the moment (a solo, review 3): its render, whose board it
    /// keeps at the playhead without reading it.
    pub parked: Option<Arc<crate::freeze::FrozenHandle>>,
    pub frozen_place: crate::freeze::ReadPlace,
    /// It rests (ADR 0064): not run.
    pub rest: bool,
    /// Per insert: bypassed hard for low-latency monitoring (ADR 0064 §4) — not run, no
    /// latency, no dry line.
    pub ll_off: Box<[bool]>, // r47:inserts
}

impl StripSlot {
    pub fn new() -> Self {
        StripSlot {
            id: None,
            effects: Vec::with_capacity(crate::chain_room::START_CHAIN), // r47:inserts
            bypass: crate::chain_room::per_insert(false, crate::chain_room::START_CHAIN), // r47:inserts
            mix: crate::chain_room::per_insert(1.0, crate::chain_room::START_CHAIN), // r47:inserts
            fx_enabled: true,
            eq_l: ChannelEq::default(),
            eq_r: ChannelEq::default(),
            eq_flat: true,
            gain: 1.0,
            pan: 0.0,
            width: 1.0,
            phase_invert: false,
            swap: false,
            muted: false,
            output: None,
            sends: [(0, 0.0); MAX_SENDS_PER_STRIP],
            send_tap: [SendTap::Post; MAX_SENDS_PER_STRIP],
            send_count: 0,
            has_pre: false,
            key_id: crate::chain_room::per_insert(None, crate::chain_room::START_CHAIN), // r47:inserts
            key: crate::chain_room::per_insert(None, crate::chain_room::START_CHAIN), // r47:inserts
            key_before: crate::chain_room::per_insert(false, crate::chain_room::START_CHAIN), // r47:inserts
            midi_id: crate::chain_room::per_insert(None, crate::chain_room::START_CHAIN), // r47:inserts
            listener: crate::chain_room::per_insert(None, crate::chain_room::START_CHAIN), // r47:inserts
            is_key: false,
            rec_tap: None, // r40:pads
            active: false,
            peak: 0.0,
            peak_lr: [0.0; 2], // r51:w-editors
            peak_block: 0,
            out_line: None,
            send_line: [None; MAX_SENDS_PER_STRIP],
            dry_line: crate::chain_room::per_insert(None, crate::chain_room::START_CHAIN), // r47:inserts
            gain_ramp: None,
            pan_ramp: None,
            scene_env: None, // r36:mix
            law: None,       // r37:drums
            chain: false,    // r37:drums
            chain_of: None,  // r37:fixes
            follow_peak: 0.0,
            frozen: None,
            parked: None,
            frozen_place: crate::freeze::ReadPlace::default(),
            rest: false,
            ll_off: crate::chain_room::per_insert(false, crate::chain_room::START_CHAIN), // r47:inserts
        }
    }

    /// r47:inserts - take `room`'s longer per-insert state (ADR 0181), carrying what the
    /// chain holds; `room` ends holding the old state, to be handed back. Allocation-free.
    pub(crate) fn adopt(&mut self, room: &mut crate::chain_room::SlotRoom) {
        use crate::chain_room::{carry, carry_units};
        let n = self.effects.len();
        carry(&mut self.bypass, &mut room.bypass, n);
        carry(&mut self.mix, &mut room.mix, n);
        carry(&mut self.key_id, &mut room.key_id, n);
        carry(&mut self.key, &mut room.key, n);
        carry(&mut self.key_before, &mut room.key_before, n);
        carry(&mut self.midi_id, &mut room.midi_id, n);
        carry(&mut self.listener, &mut room.listener, n);
        carry(&mut self.dry_line, &mut room.dry_line, n);
        carry(&mut self.ll_off, &mut room.ll_off, n);
        carry_units(&mut self.effects, &mut room.effects);
    }

    /// The deepest reduction of the strip's working compressors, for the desk's lane.
    pub fn gr(&self) -> f32 {
        let mut gr = 0.0f32;
        if self.fx_enabled && self.active {
            for (i, e) in self.effects.iter().enumerate() {
                if let (false, Some(m)) = (self.bypass[i], e.comp_meter()) {
                    gr = gr.max(m.gr_db);
                }
            }
        }
        gr
    }
}

/// What a strip slot left for its consumers in the current pass.
#[derive(Clone)]
pub(crate) struct StripOut {
    /// It ran this pass: everything below is this pass's.
    pub ran: bool,
    pub muted: bool,
    /// The fader's gains after mute and automation (`(1, 1)` when a ramp already scaled
    /// the pair).
    pub gl: f32,
    pub gr: f32,
    /// Each send's level and tap this pass, for the consumers that scale the post-chain
    /// pair.
    pub send_level: [f32; MAX_SENDS_PER_STRIP],
    pub send_tap: [SendTap; MAX_SENDS_PER_STRIP],
    /// After the chain and the fader's ramp, before the fader's constant gains.
    pub post_l: Vec<f32>,
    pub post_r: Vec<f32>,
    /// `pre_l`/`pre_r` hold this pass's pre-fader pair: a fader ride scaled `post_l` in
    /// place, so the pair before the ramp was kept apart. Otherwise the pre-fader pair *is*
    /// `post_l`/`post_r` (the fader is still in `gl`/`gr`).
    pub pre_apart: bool,
    pub pre_l: Vec<f32>,
    pub pre_r: Vec<f32>,
    /// The output edge, as its destination adds it.
    pub out_l: Vec<f32>,
    pub out_r: Vec<f32>,
}

impl StripOut {
    pub fn new() -> Self {
        Self::with_room(PASS_FRAMES)
    }

    /// A slot not provisioned yet (ADR 0107): nothing allocated.
    pub fn bare() -> Self {
        Self::with_room(0)
    }

    fn with_room(frames: usize) -> Self {
        StripOut {
            ran: false,
            muted: false,
            gl: 1.0,
            gr: 1.0,
            send_level: [0.0; MAX_SENDS_PER_STRIP],
            send_tap: [SendTap::Post; MAX_SENDS_PER_STRIP],
            post_l: vec![0.0; frames],
            post_r: vec![0.0; frames],
            pre_apart: false,
            pre_l: vec![0.0; frames],
            pre_r: vec![0.0; frames],
            out_l: vec![0.0; frames],
            out_r: vec![0.0; frames],
        }
    }
}

/// Add one input, as its producer left it for this pass of `n` frames, through `add` —
/// or nothing (the producer was idle, did not run, or — a muted strip's undelayed send —
/// sends nothing). Returns whether it added. The producer's output is borrowed shared for
/// the call: the plan made this node wait for it.
#[inline]
pub(crate) fn with_input(
    nodes: &Nodes,
    input: In,
    n: usize,
    add: &mut dyn FnMut(Contribution<'_>),
) -> bool {
    match input {
        In::Track(slot) => {
            let Some(o) = nodes.read(&nodes.tracks[slot as usize].out) else {
                return false;
            };
            let o: &TrackOut = &o;
            if !o.active {
                return false;
            }
            add(Contribution::Plain(&o.l[..n], &o.r[..n]));
        }
        In::Out(slot) => {
            let Some(o) = nodes.read(&nodes.strips[slot as usize].out) else {
                return false;
            };
            let o: &StripOut = &o;
            if !o.ran {
                return false;
            }
            add(Contribution::Plain(&o.out_l[..n], &o.out_r[..n]));
        }
        In::Line(slot, li) => {
            let ran = nodes
                .read(&nodes.strips[slot as usize].out)
                .is_some_and(|o| {
                    let o: &StripOut = &o;
                    o.ran
                });
            if !ran {
                return false;
            }
            let Some(e) = nodes.read(&nodes.edges[li as usize]) else {
                return false;
            };
            let [l, r] = &*e;
            add(Contribution::Plain(&l[..n], &r[..n]));
        }
        In::Send(slot, k) => {
            let Some(o) = nodes.read(&nodes.strips[slot as usize].out) else {
                return false;
            };
            let o: &StripOut = &o;
            if !o.ran || o.muted {
                return false;
            }
            let level = o.send_level[k as usize];
            match o.send_tap[k as usize] {
                SendTap::Post => {
                    let (sl, sr) = (o.gl * level, o.gr * level);
                    add(Contribution::Scaled(&o.post_l[..n], &o.post_r[..n], sl, sr));
                }
                // Before the fader and the pan law: the level alone. (Mute and solo
                // silenced it above.)
                SendTap::Pre if o.pre_apart => {
                    add(Contribution::Scaled(
                        &o.pre_l[..n],
                        &o.pre_r[..n],
                        level,
                        level,
                    ));
                }
                SendTap::Pre => {
                    add(Contribution::Scaled(
                        &o.post_l[..n],
                        &o.post_r[..n],
                        level,
                        level,
                    ));
                }
            }
        }
    }
    true
}

/// Gather `inputs` in canonical order into a stereo accumulator; `false` when none came
/// (the accumulator is then untouched).
fn gather(nodes: &Nodes, inputs: &[In], n: usize, acc_l: &mut [f32], acc_r: &mut [f32]) -> bool {
    let mut first = true;
    for &i in inputs {
        with_input(nodes, i, n, &mut |c| {
            add_stereo(&mut acc_l[..n], &mut acc_r[..n], c, first);
            first = false;
        });
    }
    !first
}

/// A frozen strip's (or track's) input this pass: its render's frames at the transport,
/// into the scratch pair; whether any came (playing, and inside the render). Its board
/// points at the block it reads — while stopped too, so a start finds its blocks; the
/// cursor's blocks ahead cover what comes next (review 1: pointed past the pass, an
/// offline render starting just before a block's end never asked for the block it read).
pub(crate) fn frozen_input(
    nodes: &Nodes,
    ctx: &super::ctx::PassCtx,
    h: &crate::freeze::FrozenHandle,
    place: &mut crate::freeze::ReadPlace,
    sc: &mut Scratch,
) -> bool {
    let n = ctx.n;
    let from = crate::freeze::frame_at(&ctx.transport);
    let playing = ctx.transport.is_playing();
    crate::freeze::point(h, place, from);
    if !playing || from + n as i64 <= 0 || from >= h.frames as i64 {
        return false;
    }
    let late = crate::freeze::read(
        h,
        from,
        &mut sc.buf_l[..n],
        &mut sc.buf_r[..n],
        &mut sc.inter,
        ctx.offline,
    );
    if late > 0 {
        nodes.stream_late.fetch_add(late as u64, Relaxed);
    }
    true
}

/// Whether a strip's outgoing delay lines still hold signal, so the strip must run this
/// pass even though nothing new came in.
fn lines_ringing(nodes: &Nodes, st: &StripSlot) -> bool {
    nodes.line_ringing(st.out_line) || st.send_line.iter().any(|l| nodes.line_ringing(*l))
}

/// Whether insert `i` is a wire this pass — bypassed (or the chain off) with no latency, or
/// bypassed hard for low-latency monitoring — so it does not run (`strip_run`'s rule).
pub(crate) fn wire(
    bypass: &[bool],
    fx_enabled: bool,
    ll_off: &[bool],
    i: usize,
    e: &EffectUnit,
) -> bool {
    let off = bypass[i] || !fx_enabled;
    (off && e.latency() == 0) || ll_off[i]
}

/// Whether listener `li` has a note to hand on before absolute sample `end` — or cannot
/// tell (its cell is taken), which keeps the strip running.
fn note_due(nodes: &Nodes, li: usize, end: u64) -> bool {
    let Some(lis) = nodes.listener(li) else {
        return true;
    };
    nodes
        .read(&nodes.tracks[lis.track].outbox)
        .is_some_and(|outbox| lis.due_before(&outbox, end))
}

/// Whether a silent strip with inserts may rest this pass (ADR 0031 §5.1): every insert
/// that runs is at rest and hears a silent key (its key strip left none this pass — what
/// it would read as silence) and no note; no latent insert's dry line still holds signal;
/// no analyser, scope or recorder is fed from it; and the tests have not asked for every
/// strip to run.
fn may_rest(nodes: &Nodes, ctx: &super::ctx::PassCtx, slot: usize, st: &StripSlot) -> bool {
    if nodes.never_rest.load(Relaxed) || ctx.capture_slot == Some(slot) {
        return false;
    }
    if st.dry_line.iter().any(|l| nodes.line_ringing(*l)) {
        return false;
    }
    // Notes reach every insert, a bypassed one too (it knows what is held when it is back),
    // so an insert that hears a track keeps its strip running — unless it rests between
    // notes (r51 polish, ADR 0196 §4) and none is due before this pass ends.
    let end = ctx.clock + ctx.p0 as u64 + ctx.n as u64;
    for (i, l) in st.listener.iter().enumerate() {
        let Some(li) = *l else { continue };
        let between = st.effects.get(i).is_some_and(|e| e.rests_between_notes());
        if !between || note_due(nodes, li as usize, end) {
            return false;
        }
    }
    // r40:pads — a strip playing an insert's key runs, whatever its own signal (ADR 0118).
    if ctx.hear_key.is_some() && st.effects.iter().any(|e| ctx.hear_key == Some(e.id)) {
        return false;
    }
    st.effects.iter().enumerate().all(|(i, e)| {
        if wire(&st.bypass, st.fx_enabled, &st.ll_off, i, e) {
            return true;
        }
        let watched = ctx.analysed == Some(e.id) || ctx.scoped.contains(&Some(e.id));
        let key_silent = match st.key[i] {
            Some(k) if st.key_before[i] => nodes
                .read(&nodes.strips[k].key)
                .is_none_or(|b| b.pass != ctx.pass),
            _ => true,
        };
        !watched && key_silent && e.at_rest()
    })
}

/// Run plan node `node`, the strip in slot `slot`, over the pass. It rests when nothing
/// came in and nothing in it rings.
pub(crate) fn run_strip(nodes: &Nodes, frame: &Frame, node: usize, slot: usize, sc: &mut Scratch) {
    sc.prof.enter(Node::Strip(slot));
    let ctx = &frame.ctx;
    let n = ctx.n;
    let Some(mut st) = nodes.strip(slot) else {
        return;
    };
    let Some(mut out) = nodes.strips[slot].out.try_borrow_mut() else {
        nodes.conflict();
        return;
    };
    if st.peak_block != ctx.block {
        st.peak = 0.0;
        st.peak_lr = [0.0; 2]; // r51:w-editors
        st.peak_block = ctx.block;
    }
    // ---- gather, in canonical order, into the scratch pair ------------------------------
    // A frozen strip (ADR 0064) gathers nothing: its render is what its chain made of it.
    let any = match st.frozen.clone() {
        Some(h) => frozen_input(nodes, ctx, &h, &mut st.frozen_place, sc),
        None => {
            // Played live while frozen (review 3): its render's blocks kept at the playhead.
            if let Some(h) = st.parked.clone() {
                let at = crate::freeze::frame_at(&ctx.transport);
                crate::freeze::point(&h, &mut st.frozen_place, at);
            }
            gather(
                nodes,
                frame.map.inputs(node),
                n,
                &mut sc.buf_l,
                &mut sc.buf_r,
            )
        }
    };
    // An EQ with signal still in it has to keep running over silence, or its state
    // would freeze at a different point for every block size and the next note would
    // meet a different filter. Quiet sections are exactly zero (denormals are
    // flushed), so skipping them changes nothing.
    let eq_ringing = !st.eq_flat && !(st.eq_l.is_quiet() && st.eq_r.is_quiet());
    let ringing = !st.effects.is_empty() || eq_ringing;
    st.active = any;
    // A strip with inserts at rest costs nothing (ADR 0031 §5.1; ADR 0100 §6 for a pad's
    // chain, every strip since round 38): nothing came in, its EQ and lines are quiet, no
    // key or note reaches its inserts, nobody watches them, and every insert that would
    // run is at rest — so skipping them (told with `skip`) changes no sample.
    let resting = !st.effects.is_empty()
        && !any
        && !eq_ringing
        && !lines_ringing(nodes, &st)
        && may_rest(nodes, ctx, slot, &st);
    if resting {
        let s = &mut *st;
        for (i, e) in s.effects.iter_mut().enumerate() {
            // An insert that is a wire this pass would not have run: nothing to count.
            if !wire(&s.bypass, s.fx_enabled, &s.ll_off, i, e) {
                // A unit that follows the song hears where it is as a running one would
                // (it would read the jump as a seek otherwise), then skips the pass.
                // fx3:tabula — a board tells each pedal as late as it hears it.
                e.hear_position(&ctx.position, ctx.sample_rate, ctx.transport.map());
                e.skip(n);
            }
        }
        if st.chain {
            nodes.chain_rests.fetch_add(1, Relaxed);
        }
        nodes.strip_rests.fetch_add(1, Relaxed);
        out.ran = false;
    } else if !any && !ringing && !lines_ringing(nodes, &st) {
        out.ran = false; // Nothing came in and nothing is ringing.
    } else {
        if !any {
            sc.buf_l[..n].iter_mut().for_each(|x| *x = 0.0);
            sc.buf_r[..n].iter_mut().for_each(|x| *x = 0.0);
        }
        let fader = super::strip_run::strip_chain(nodes, ctx, slot, &mut st, sc);
        super::strip_run::strip_outputs(nodes, ctx, slot, &mut st, &mut out, sc, fader);
    }
    nodes.strip_peak[slot].store(st.peak.to_bits(), Relaxed);
    nodes.strip_peak_l[slot].store(st.peak_lr[0].to_bits(), Relaxed); // r51:w-editors
    nodes.strip_peak_r[slot].store(st.peak_lr[1].to_bits(), Relaxed); // r51:w-editors
    nodes.strip_gr[slot].store(st.gr().to_bits(), Relaxed);
}
