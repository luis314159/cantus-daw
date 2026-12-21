//! Fluctus through the whole engine (ADR 0055): a wire at its defaults and at depth 0, the
//! pump on the song's beats (from the start and from a later beat), the same render at
//! every block size while it works, and live equal to offline.

#[path = "support/modfx.rs"]
mod modfx;
mod support;
use cantus_core::*;
use cantus_dsp::nulltest::assert_null;
use modfx::*;
use support::*;

#[test]
fn fluctus_at_its_defaults_renders_exactly_as_no_fluctus() {
    let reference = render_of(&demo_project());
    let mut p = demo_project();
    add_effect(&mut p, EffectKind::VolumeShaper);
    assert_null(&reference, &render_of(&p), 0.0, "Fluctus at its defaults");
}

#[test]
fn at_depth_zero_any_curve_is_a_wire() {
    let reference = render_of(&demo_project());
    let mut p = demo_project();
    let fx = add_effect(&mut p, EffectKind::VolumeShaper);
    set_all(
        &mut p,
        fx,
        &[
            ("div", 14.0),
            ("p2.on", 1.0),
            ("p2.x", 0.8),
            ("p2.y", 0.2),
            ("p2.s", 4.0),
            ("smooth", 0.0),
        ],
    );
    assert_null(&reference, &render_of(&p), 0.0, "depth 0");
}

/// The pump at full depth and no smoothing: silent on each beat of the song, untouched
/// (to the bit) through the held second half.
fn check_pump(out: &[f32], reference: &[f32], what: &str) {
    let frames = out.len() / 2;
    let mut beat = 0.0;
    let mut checked = 0;
    while (beat + 1.0) * BEAT < frames as f64 {
        let at = |share: f64| ((beat + share) * BEAT) as usize;
        assert_eq!(out[2 * at(0.0)], 0.0, "{what}: beat {beat} starts silent");
        for f in at(0.55)..at(0.95) {
            assert_eq!(
                out[2 * f].to_bits(),
                reference[2 * f].to_bits(),
                "{what}: frame {f} is held open"
            );
        }
        checked += 1;
        beat += 1.0;
    }
    assert!(checked >= 4, "{what}");
}

#[test]
fn the_pump_follows_the_songs_beats_from_the_start_and_from_a_later_beat() {
    let base = lead_only();
    let mut p = base.clone();
    let fx = add_effect(&mut p, EffectKind::VolumeShaper);
    set_all(&mut p, fx, &[("depth", 1.0), ("smooth", 0.0)]);
    check_pump(
        &render_with(&p, 256),
        &render_with(&base, 256),
        "from the start",
    );
    let start = Ticks::beats(3);
    check_pump(
        &render_from(&p, start, 300),
        &render_from(&base, start, 300),
        "from beat 3",
    );
}

#[test]
fn the_render_does_not_depend_on_the_block_size_while_it_works() {
    let mut p = demo_project();
    let fx = add_effect(&mut p, EffectKind::VolumeShaper);
    set_all(
        &mut p,
        fx,
        &[
            ("depth", 0.85),
            ("div", 11.0),
            ("offset", 0.2),
            ("smooth", 3.0),
            ("p2.on", 1.0),
            ("p2.x", 0.75),
            ("p2.y", 0.4),
            ("p2.s", 1.0),
            ("p2.t", 0.6),
        ],
    );
    let reference = render_with(&p, 512);
    assert!(reference != render_with(&demo_project(), 512), "it works");
    for block in [1usize, 7, 64, 1000, 4096] {
        assert_null(
            &reference,
            &render_with(&p, block),
            0.0,
            &format!("block {block}"),
        );
    }
}

#[test]
fn live_playback_renders_what_the_offline_render_does() {
    let mut p = demo_project();
    let fx = add_effect(&mut p, EffectKind::VolumeShaper);
    set_all(
        &mut p,
        fx,
        &[("depth", 0.9), ("div", 11.0), ("smooth", 2.0)],
    );
    let offline = render_of(&p);
    assert_null(&offline, &realtime(&p, offline.len()), 0.0, "live");
}

/// r51 (ADR 0196): a cycle of a bar at full depth, no smoothing, the default curve made a
/// straight rise (silent at its start, open at its middle), on the lead's strip, the bass's
/// strip muted.
fn retriggered(trigger: f32) -> (Project, Project, EffectId) {
    let mut base = demo_project();
    strip_of(&mut base, 1).muted = true;
    let mut p = base.clone();
    let fx = add_effect(&mut p, EffectKind::VolumeShaper);
    set_all(
        &mut p,
        fx,
        &[
            ("depth", 1.0),
            ("smooth", 0.0),
            ("div", 3.0),
            ("p0.t", 0.0),
            ("trigger", trigger),
        ],
    );
    (base, p, fx)
}

/// r51 (ADR 0196): *Notes* — the bass's notes (one on each beat from beat 2 to 7) routed
/// into the lead's Fluctus start its cycle on each note's own sample: silent there, rising
/// from nothing after it, open before it; the same at every block size; live equal to
/// offline. In *Sync* the bar's middle is open there.
#[test]
fn a_routed_note_starts_the_cycle_on_its_own_sample() {
    let (base, mut p, fx) = retriggered(1.0);
    let bass = p.tracks[1].id;
    strip_of(&mut p, 0)
        .effects
        .iter_mut()
        .find(|e| e.id == fx)
        .unwrap()
        .midi_from = Some(bass);
    let out = render_with(&p, 256);
    let reference = render_with(&base, 256);
    let gain = |f: usize| {
        let r = reference[2 * f];
        (r.abs() > 1e-3).then(|| out[2 * f] / r)
    };
    let mut checked = 0;
    for beat in 2..8 {
        let f = (beat as f64 * BEAT) as usize;
        assert_eq!(out[2 * f], 0.0, "beat {beat}: silent on the note's sample");
        assert_eq!(out[2 * f + 1], 0.0, "beat {beat}: both sides");
        let after: Vec<f32> = (f + 1..f + 200).filter_map(gain).collect();
        assert!(
            after.iter().all(|g| g.abs() < 0.01),
            "beat {beat}: rising from nothing after it"
        );
        let before: Vec<f32> = (f - 400..f).filter_map(gain).collect();
        if !before.is_empty() {
            assert!(
                before.iter().any(|g| g.abs() > 0.05),
                "beat {beat}: open before it"
            );
            checked += 1;
        }
    }
    assert!(
        checked >= 3,
        "the lead sounds before {checked} of the bass's notes"
    );
    for block in [1usize, 7, 1000, 4096] {
        assert_null(
            &out,
            &render_with(&p, block),
            0.0,
            &format!("block {block}"),
        );
    }
    assert_null(&out, &realtime(&p, out.len()), 0.0, "live");
    // Sync with the same curve: the bar's middle (beat 2) is not silent.
    let (_, mut sync, sfx) = retriggered(0.0);
    let bass = sync.tracks[1].id;
    strip_of(&mut sync, 0)
        .effects
        .iter_mut()
        .find(|e| e.id == sfx)
        .unwrap()
        .midi_from = Some(bass);
    let s = render_with(&sync, 256);
    let f = (2.0 * BEAT) as usize;
    assert!(
        (f..f + 400).any(|i| s[2 * i] != 0.0),
        "Sync does not start the cycle on a note"
    );
}

/// r51 (ADR 0196): *Audio* — the lead's own attacks start its cycle: it changes the sound
/// from Sync's, and the render is the same at every block size and live.
#[test]
fn the_inputs_hits_start_the_cycle_the_same_at_every_block_size() {
    let (_, sync, _) = retriggered(0.0);
    let (_, p, fx) = retriggered(2.0);
    let mut p = p;
    set(&mut p, fx, "thresh", -40.0);
    let out = render_with(&p, 256);
    assert!(out != render_with(&sync, 256), "the hits restart the cycle");
    for block in [1usize, 7, 1000, 4096] {
        assert_null(
            &out,
            &render_with(&p, block),
            0.0,
            &format!("block {block}"),
        );
    }
    assert_null(&out, &realtime(&p, out.len()), 0.0, "live");
}

fn fnv(x: &[f32]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for v in x {
        for b in v.to_bits().to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

/// A Fluctus at work on the lead: depth, a dotted length, an offset, smoothing and a third
/// point bending the curve.
fn working() -> (Project, EffectId) {
    let mut p = demo_project();
    let fx = add_effect(&mut p, EffectKind::VolumeShaper);
    set_all(
        &mut p,
        fx,
        &[
            ("depth", 0.85),
            ("div", 11.0),
            ("offset", 0.2),
            ("smooth", 3.0),
            ("p2.on", 1.0),
            ("p2.x", 0.75),
            ("p2.y", 0.4),
            ("p2.s", 1.0),
            ("p2.t", 0.6),
        ],
    );
    (p, fx)
}

/// r51 (ADR 0196): *Sync* is the unit as it was, to the bit — a working Fluctus renders the
/// very samples the code before the trigger rendered (their hash measured on `e71688bfb`,
/// at blocks of 512 and 7) — and with the bass's strip as its key and the bass's notes
/// routed in, *Sync* hears neither: the same render.
#[test]
fn sync_renders_to_the_bit_what_fluctus_rendered_before_the_trigger() {
    let (p, fx) = working();
    // FNV-1a of the render's bits (384 000 samples), the same at both block sizes then.
    const BEFORE: u64 = 0x9fe3_cc61_ec4d_eb4a;
    for block in [512usize, 7] {
        assert_eq!(
            fnv(&render_with(&p, block)),
            BEFORE,
            "block {block}: the render of before"
        );
    }
    let mut keyed = p.clone();
    let bass_strip = keyed.tracks[1].strip.expect("the bass's strip");
    let bass = keyed.tracks[1].id;
    let slot = strip_of(&mut keyed, 0)
        .effects
        .iter_mut()
        .find(|e| e.id == fx)
        .unwrap();
    slot.sidechain = Some(bass_strip);
    slot.midi_from = Some(bass);
    assert_null(
        &render_with(&p, 512),
        &render_with(&keyed, 512),
        0.0,
        "a key and notes routed into Sync change nothing",
    );
}

/// r51 (ADR 0196): a project saved before the trigger (the v106 fixture holds a Fluctus at
/// its defaults) loads with it in *Sync*, at the old sensitivity, no key and no notes routed
/// — the graph and its delay compensation built as before.
#[test]
fn an_older_projects_fluctus_loads_in_sync_with_nothing_routed() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../cantus-project/fixtures/v106.cantus"
    );
    let report = cantus_project::parse(&std::fs::read_to_string(path).unwrap(), false).unwrap();
    let mut seen = 0;
    for strip in &report.file.project.strips {
        for e in strip
            .effects
            .iter()
            .filter(|e| e.spec.kind == EffectKind::VolumeShaper)
        {
            assert_eq!(e.spec.get("trigger"), 0.0, "Sync");
            assert_eq!(e.spec.get("thresh"), -24.0);
            assert!(e.sidechain.is_none() && e.midi_from.is_none());
            let s = cantus_engine::fx::fluctus::settings(&e.spec);
            assert_eq!(s.trigger, cantus_dsp::fluctus::Trigger::Sync);
            seen += 1;
        }
    }
    assert!(seen > 0, "the fixture holds a Fluctus");
}

/// r51 polish (ADR 0196 §4 as amended): the lead's riff, seven and a half seconds of
/// silence, the riff again; its own notes routed into its Fluctus in *Notes* with a beat's
/// cycle. In the gap the strip rests (a cycle of silence parked it), and the riff's return
/// wakes it with each note on its own sample: silent there. Live — resting, irregular
/// blocks — renders what the offline render does at every block size, to the bit.
#[test]
fn a_retriggered_fluctus_rests_in_a_gap_and_its_notes_wake_it() {
    let mut p = lead_only();
    let riff: Vec<_> = p.tracks[0].clips[0]
        .notes
        .iter()
        .map(|n| (n.start, n.length, n.pitch, n.velocity))
        .collect();
    let mut again = p.make_clip("Again", Ticks::beats(24), Ticks::beats(8));
    for (start, length, pitch, velocity) in riff {
        let n = p.make_note(start, length, pitch, velocity);
        again.notes.push(n);
    }
    p.tracks[0].clips.push(again);
    let fx = add_effect(&mut p, EffectKind::VolumeShaper);
    set_all(
        &mut p,
        fx,
        &[
            ("depth", 1.0),
            ("smooth", 0.0),
            ("div", cantus_dsp::modfx_clock::DIV_QUARTER as f32),
            ("p0.t", 0.0),
            ("trigger", 1.0),
        ],
    );
    let lead = p.tracks[0].id;
    strip_of(&mut p, 0)
        .effects
        .iter_mut()
        .find(|e| e.id == fx)
        .unwrap()
        .midi_from = Some(lead);
    let out = render_with(&p, 256);
    // Each eighth of the riff's return starts the cycle on its own sample.
    for i in 0..8 {
        let f = ((24.0 + 0.5 * i as f64) * BEAT) as usize;
        assert_eq!(
            out[2 * f],
            0.0,
            "note {i} of the return: silent on its sample"
        );
    }
    assert!(
        out[2 * (25 * BEAT as usize)..2 * (32 * BEAT as usize)]
            .iter()
            .any(|v| v.abs() > 1e-3),
        "the return sounds"
    );
    for block in [1usize, 7, 1000, 4096] {
        assert_null(
            &out,
            &render_with(&p, block),
            0.0,
            &format!("block {block}"),
        );
    }
    let (live, rests) = live_with_rests(&p, out.len());
    assert_null(&out, &live, 0.0, "live, resting in the gap");
    assert!(
        rests > 100,
        "the strip rests in the gap ({rests} passes rested)"
    );
}

/// [`realtime`], and how many strip passes rested.
fn live_with_rests(project: &Project, len: usize) -> (Vec<f32>, u64) {
    use cantus_engine::*;
    use std::sync::Arc;
    let (mut tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(64);
    let (tx_engine, mut rx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
    let mut p = Processor::without_midi(48_000.0, rx_engine, tx_engine);
    let mut snap = Snapshot::compile(project, 1);
    for strip in &snap.strips {
        for slot in &strip.effects {
            let unit = EffectUnit::new(slot, 48_000.0);
            tx.push(EngineMessage::AddEffect(Box::new(unit))).unwrap();
        }
    }
    snap.loop_region = None;
    tx.push(EngineMessage::SetSnapshot(Arc::new(snap))).unwrap();
    tx.push(EngineMessage::Seek(Ticks::ZERO)).unwrap();
    tx.push(EngineMessage::Play).unwrap();
    let mut out = Vec::with_capacity(len);
    let sizes = [128usize, 333, 512, 96, 1024, 17];
    let mut i = 0;
    while out.len() < len {
        let n = sizes[i % sizes.len()].min((len - out.len()) / 2);
        i += 1;
        let mut buf = vec![0f32; n * 2];
        p.process(&mut buf, 2);
        out.extend_from_slice(&buf);
        while rx.pop().is_ok() {}
    }
    (out, p.stats().strip_rests)
}
