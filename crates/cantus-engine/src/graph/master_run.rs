//! The master node's pass (`master.rs`): gather, chain, strip, take, click — on the
//! callback, after the pool's part of the pass, reading what the other nodes left in
//! their cells.

use super::strip_run::{analyse, read_meters, scope, SILENCE};
use super::*;
use crate::graph::gather::add_interleaved;
use crate::profile::Node;

impl Processor {
    /// Run the master over the pass `[p0, p0 + n)`: `out` is the pass's stretch of the
    /// device's interleaved buffer, zeroed at the top of the block.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn run_master_node(
        &mut self,
        snap: Option<&Snapshot>,
        out: &mut [f32],
        channels: usize,
        p0: usize,
        n: usize,
        position: &crate::fx::SongPosition,
        strip: MasterStrip,
        peaks: &mut [f32; 2],
    ) {
        self.prof.enter(Node::Engine);
        // ---- gather, in canonical order: the tracks routed here, then each strip's
        // output edge in the order --------------------------------------------------------
        {
            let nodes = &*self.nodes;
            let master = self.plan.master();
            if let Some(frame) = nodes.read(&nodes.frame) {
                for i in frame.map.inputs(master) {
                    // r47:inserts — a strip into a device output is not the master's.
                    if self.gathered_elsewhere(*i) {
                        continue;
                    }
                    strip::with_input(nodes, *i, n, &mut |c| add_interleaved(out, channels, c));
                }
            }
        }
        // The master's insert chain, on the summed mix, before its fader (ADR 0026).
        self.run_master(out, channels, n, p0, position);
        // Master strip: width, then pan and gain, then polarity last of all. Automation
        // (ADR 0027) overrides the snapshot's values while it drives them.
        let master_width = self.auto.master[2].unwrap_or(strip.width);
        if channels > 1 && master_width != 1.0 {
            for frame in out.chunks_exact_mut(channels) {
                let (mut l, mut r) = (frame[0], frame[1]);
                let (mid, side) = ((l + r) * 0.5, (l - r) * 0.5 * master_width.clamp(0.0, 2.0));
                l = mid + side;
                r = mid - side;
                frame[0] = l;
                frame[1] = r;
            }
        }
        let master_ramp = self
            .auto
            .k0(self.transport.samples())
            .filter(|_| self.auto.master_gain.is_some() || self.auto.master_pan.is_some());
        let master_gain = self.auto.master[0].unwrap_or(strip.gain);
        let (master_l, master_r) = match self.auto.master[1] {
            Some(p) => balance_gains(p),
            None => (strip.l, strip.r),
        };
        let mut pass_peak = 0f32;
        // A mix cue's polarity and fade on the master (ADR 0093 §3). // r36:mix
        let sign = self.auto.master_sign.unwrap_or(strip.sign);
        let fade = self
            .auto
            .k0(self.transport.samples())
            .zip(self.auto.master_env);
        for (i, frame) in out.chunks_exact_mut(channels).enumerate() {
            let (g, ml, mr) = match master_ramp {
                Some(k0) => {
                    let k = k0 + i as u64;
                    let g = self.auto.master_gain.map_or(master_gain, |r| r.at(k));
                    let (l, r) = match self.auto.master_pan {
                        Some(p) => balance_gains(p.at(k)),
                        None => (master_l, master_r),
                    };
                    (g, l, r)
                }
                None => (master_gain, master_l, master_r),
            };
            for (ch, s) in frame.iter_mut().enumerate() {
                let pan = match ch {
                    0 => ml,
                    1 => mr,
                    _ => 1.0,
                };
                *s *= g * pan * sign; // r36:mix
                if let Some((k0, e)) = fade {
                    *s *= e.at(k0 + i as u64).clamp(0.0, 1.0); // r36:mix
                }
                if ch < 2 {
                    peaks[ch] = peaks[ch].max(s.abs());
                    pass_peak = pass_peak.max(s.abs());
                }
            }
        }
        // The recording mode's baked master (ADR 0092 §3): its render after the live strips,
        // which met the master's (locked) fader. // r36:record
        // Read where the live strips arrive: the output's latency behind the transport.
        let from = crate::freeze::frame_at(&self.transport) - self.stats.latency_samples as i64; // r36:record
        let (playing, offline) = (self.transport.is_playing(), self.offline); // r36:record
        let late = &self.nodes.stream_late; // r36:record
        self.master_bake
            .add(from, playing, offline, out, channels, n, peaks, late); // r36:record
                                                                         // What a modulator following the master hears (ADR 0057).
        self.auto.follow_master = self.auto.follow_master.max(pass_peak);
        // The master's loudness (ADR 0052): the mix as it leaves the master strip, read into
        // the scratch lanes the click uses next (it writes them before it reads them).
        {
            let (l, r) = (&mut self.edge_l[..n], &mut self.edge_r[..n]);
            for (i, frame) in out.chunks_exact(channels).enumerate() {
                l[i] = frame[0];
                r[i] = if channels > 1 { frame[1] } else { 0.0 };
            }
            let playing = self.transport.is_playing();
            // A mono output is one channel to BS.1770.
            self.master_loud
                .feed(l, (channels > 1).then_some(r), playing);
        }
        // The recorder, on the master: the mix as it leaves the master strip.
        if self.capture_target == CaptureTarget::Master {
            match self.nodes.capture.try_borrow_mut() {
                Some(mut cap) => {
                    for frame in out.chunks_exact(channels) {
                        let (l, r) = (frame[0], if channels > 1 { frame[1] } else { frame[0] });
                        cap.frame(l, r);
                    }
                }
                None => self.nodes.conflict(),
            }
        }
        self.run_click(snap, out, channels, n);
        // r47:inserts — the strips into device outputs, after the master strip and the click
        // (neither the fader nor the recorder touches them; ADR 0181 §7).
        self.add_device_outs(out, channels, p0, n);
    }

    /// The click, after the master strip: it is for the player, so the master fader does
    /// not turn it down and the recorder never hears it. It splits the pass at its own
    /// beats only: a beat due at a stretch's first sample sounds there, and the stretch
    /// ends at the next one.
    fn run_click(&mut self, snap: Option<&Snapshot>, out: &mut [f32], channels: usize, n: usize) {
        let beats = match snap {
            Some(s) if self.click_on() && self.transport.is_playing() => Some(s),
            _ => None,
        };
        let mut c0 = 0usize;
        while c0 < n {
            let mut c1 = n;
            if let Some(s) = beats {
                let until = |p: &Self| {
                    (p.transport.samples_until(p.next_beat_tick) as usize).saturating_sub(c0)
                };
                if until(self) == 0 {
                    let accent = self.click_beat(s);
                    if self.click_allowed_at(self.transport.samples() + c0 as u64) {
                        self.click.trigger(accent);
                    }
                }
                c1 = n.min(c0 + until(self).max(1));
            }
            self.click_stretch(&mut out[c0 * channels..c1 * channels], channels, c1 - c0);
            c0 = c1;
        }
    }

    /// One stretch of the click into the output. With latency it goes through a line of
    /// the output's latency, so it comes out with the beat it marks (ADR 0022).
    fn click_stretch(&mut self, out: &mut [f32], channels: usize, n: usize) {
        let click_line = self
            .click_line
            .filter(|li| self.click.is_active() || self.nodes.line_ringing(Some(*li)));
        if let Some(li) = click_line {
            let active = self.click.is_active();
            for i in 0..n {
                let c = if active { self.click.next() } else { 0.0 };
                self.edge_l[i] = c;
                self.edge_r[i] = c;
            }
            if let Some(mut line) = self.nodes.line(li) {
                line.run(&mut self.edge_l[..n], &mut self.edge_r[..n]);
            }
            for (i, frame) in out.chunks_exact_mut(channels).enumerate() {
                frame[0] += self.edge_l[i];
                if channels > 1 {
                    frame[1] += self.edge_r[i];
                }
            }
        } else if self.click.is_active() && self.click_line.is_none() {
            for frame in out.chunks_exact_mut(channels) {
                let c = self.click.next();
                frame[0] += c;
                if channels > 1 {
                    frame[1] += c;
                }
            }
        }
    }

    /// Run the master chain on the summed mix in `out` (interleaved, `n` frames, the pass
    /// starting `p0` frames into the block), in place. Called after the master's gather
    /// and before its width, gain, balance and polarity.
    ///
    /// A mono output carries the mix as `l + r`; the chain hears half of it on each side
    /// and gives back their sum, which at unity is the input to the bit.
    pub(super) fn run_master(
        &mut self,
        out: &mut [f32],
        channels: usize,
        n: usize,
        p0: usize,
        position: &crate::fx::SongPosition,
    ) {
        if self.master.effects.is_empty() {
            self.master.gr = 0.0;
            return;
        }
        // The deepest reduction of this block: the first pass starts it afresh.
        if p0 == 0 {
            self.master.gr = 0.0;
        }
        if !self.master.runs() {
            // The chain is a wire: a watched Speculum on it still hears every frame — the
            // mix itself (ADR 0056, review 1).
            if self
                .master
                .effects
                .iter()
                .any(|e| self.scoped.contains(&Some(e.id)))
            {
                let nodes = self.nodes.clone();
                let m = &mut self.master;
                let l = &mut m.buf_l[..n];
                let r = &mut m.buf_r[..n];
                for i in 0..n {
                    let frame = &out[i * channels..(i + 1) * channels];
                    if channels > 1 {
                        l[i] = frame[0];
                        r[i] = frame[1];
                    } else {
                        l[i] = frame[0] * 0.5;
                        r[i] = frame[0] * 0.5;
                    }
                }
                for e in &m.effects {
                    scope(
                        &nodes,
                        &self.scoped,
                        &self.scoped_delay,
                        position,
                        self.transport.map(),
                        self.sample_rate,
                        e.id,
                        l,
                        r,
                    );
                }
            }
            return;
        }
        // At rest (round 38, ADR 0031 §5.1): a silent mix in, and every insert that runs at
        // rest and hearing no key and no note — its calls skipped (told with `skip`)
        // change no sample. Nothing is watching it either.
        if self.master_may_rest(&out[..n * channels]) {
            let (rate, map) = (self.sample_rate, self.transport.map());
            let m = &mut self.master;
            for (i, e) in m.effects.iter_mut().enumerate() {
                if !strip::wire(&m.bypass, m.fx_enabled, &m.ll_off, i, e) {
                    // As in a resting strip: a unit that follows the song hears where it is.
                    e.hear_position(position, rate, map); // fx3:tabula
                    e.skip(n);
                }
            }
            self.stats.master_rests += 1;
            return;
        }
        let start = self.clock + p0 as u64;
        let pass = self.pass;
        let nodes = self.nodes.clone();
        let m = &mut self.master;
        let l = &mut m.buf_l[..n];
        let r = &mut m.buf_r[..n];
        for i in 0..n {
            let frame = &out[i * channels..(i + 1) * channels];
            if channels > 1 {
                l[i] = frame[0];
                r[i] = frame[1];
            } else {
                l[i] = frame[0] * 0.5;
                r[i] = frame[0] * 0.5;
            }
        }
        let dry_l = &mut m.dry_l[..n];
        let dry_r = &mut m.dry_r[..n];
        for (i, e) in m.effects.iter_mut().enumerate() {
            self.prof.enter(Node::MasterInsert(i));
            let looked_at = self.analysed == Some(e.id);
            let mut ana = if looked_at {
                let a = nodes.analysis.try_borrow_mut();
                if a.is_none() {
                    nodes.conflict();
                }
                a
            } else {
                None
            };
            if let Some(a) = ana.as_mut() {
                for k in 0..n {
                    a.pre[k] = (l[k] + r[k]) * 0.5;
                }
            }
            // Notes from the track it listens to, due in this pass (ADR 0022).
            if let Some(li) = m.listener[i] {
                if let Some(mut lis) = nodes.listener(li as usize) {
                    if let Some(outbox) = nodes.read(&nodes.tracks[lis.track].outbox) {
                        lis.deliver(&outbox, start, start + n as u64, |at, note| {
                            e.note(at, note)
                        });
                    }
                }
            }
            // Bypassed or switched off: a wire when it has no latency, a soft bypass (its
            // dry line, the effect still running) when it has.
            let off = m.bypass[i] || !m.fx_enabled;
            let latent = e.latency() > 0;
            // Bypassed hard for low-latency monitoring (ADR 0064 §4).
            if (off && !latent) || m.ll_off[i] {
                if let Some(a) = ana.as_mut() {
                    analyse(a, l, r);
                }
                scope(
                    &nodes,
                    &self.scoped,
                    &self.scoped_delay,
                    position,
                    self.transport.map(),
                    self.sample_rate,
                    e.id,
                    l,
                    r,
                );
                continue;
            }
            let mix = m.mix[i];
            // The master runs after every strip: a key written this pass is heard.
            let kbuf = m.key[i].and_then(|k| nodes.read(&nodes.strips[k].key));
            let key = m.key[i].map(|_| match kbuf.as_deref() {
                Some(b) if b.pass == pass => (&b.l[..n], &b.r[..n]),
                _ => (&SILENCE[..n], &SILENCE[..n]),
            });
            e.hear_position(position, self.sample_rate, self.transport.map()); // fx3:tabula
            if mix >= 1.0 && !latent {
                e.process_keyed(l, r, key);
            } else {
                dry_l.copy_from_slice(l);
                dry_r.copy_from_slice(r);
                if let Some(li) = m.dry_line[i] {
                    if let Some(mut line) = nodes.line(li) {
                        line.run(dry_l, dry_r);
                    }
                }
                e.process_keyed(l, r, key);
                if off {
                    l.copy_from_slice(dry_l);
                    r.copy_from_slice(dry_r);
                } else if mix < 1.0 {
                    let dry = 1.0 - mix;
                    for k in 0..n {
                        l[k] = l[k] * mix + dry_l[k] * dry;
                        r[k] = r[k] * mix + dry_r[k] * dry;
                    }
                }
            }
            drop(kbuf);
            let effect = e.id;
            e.drain_param_events(|event| {
                if self
                    .tx
                    .push(EngineEvent::FxParam { effect, event })
                    .is_err()
                {
                    self.stats.dropped_events += 1;
                }
            });
            // What found no room on its way into it, automated or not (review 2).
            self.stats.dropped_events += e.take_dropped();
            if let Some(a) = ana.as_mut() {
                analyse(a, l, r);
            }
            scope(
                &nodes,
                &self.scoped,
                &self.scoped_delay,
                position,
                self.transport.map(),
                self.sample_rate,
                e.id,
                l,
                r,
            );
            if off {
                continue;
            }
            if let Some(gr) = e.gain_reduction_db() {
                m.gr = m.gr.max(gr);
            }
            if let Some(a) = ana.as_mut() {
                read_meters(a, e, self.analysed_pedal);
            }
        }
        self.prof.enter(Node::Engine);
        for i in 0..n {
            let frame = &mut out[i * channels..(i + 1) * channels];
            if channels > 1 {
                frame[0] = l[i];
                frame[1] = r[i];
            } else {
                frame[0] = l[i] + r[i];
            }
        }
    }

    /// Whether the master chain may rest this pass, given the summed mix `out`: it is exact
    /// silence; every insert that runs is at rest and hears a silent key (no strip left one
    /// this pass) and no note; no latent insert's dry line holds signal; no analyser or scope
    /// is fed from it; and the tests have not asked for it to run.
    fn master_may_rest(&self, out: &[f32]) -> bool {
        let nodes = &*self.nodes;
        let m = &self.master;
        if nodes.never_rest.load(std::sync::atomic::Ordering::Relaxed)
            || m.listener.iter().any(|l| l.is_some())
            || m.dry_line.iter().any(|l| nodes.line_ringing(*l))
            || !out.iter().all(|x| *x == 0.0)
        {
            return false;
        }
        m.effects.iter().enumerate().all(|(i, e)| {
            if strip::wire(&m.bypass, m.fx_enabled, &m.ll_off, i, e) {
                return true;
            }
            let watched = self.analysed == Some(e.id) || self.scoped.contains(&Some(e.id));
            let key_silent = m.key[i].is_none_or(|k| {
                nodes
                    .read(&nodes.strips[k].key)
                    .is_none_or(|b| b.pass != self.pass)
            });
            !watched && key_silent && e.at_rest()
        })
    }
}

/// The master's loudness meter (ADR 0052): BS.1770 K-weighting, 10 ms columns, momentary,
/// short-term and integrated LUFS and a 4× true peak (`cantus_dsp::terminus::loudness`),
/// fed with the mix as it leaves the master strip — after the recorder's tap point, before
/// the click. It only reads (its lanes are a scratch copy): no sample of the output depends
/// on it (the goldens hold it).
///
/// - Built with the processor, pre-faulted with it ([`Self::prefault`]); feeding it never
///   allocates.
/// - A mono output is weighed as one channel.
/// - A sample that is not finite is metered as silence, so the filters never hold a NaN.
/// - The integrated reading is the pass's: it starts again when playback starts (its gating
///   blocks hold nothing from before Play), is worked out only when a 100 ms gating block
///   was added while playing, and holds after Stop.
/// - The true peak is the highest since the last reading **delivered** ([`Self::sent`]): a
///   report the UI's queue had no room for loses no over.
#[derive(Clone, Debug)]
pub(crate) struct MasterLoud {
    meter: cantus_dsp::terminus::loudness::LoudnessMeter,
    playing: bool,
    /// The gating blocks the integrated reading was worked out from, and the reading.
    blocks_seen: u64,
    integrated: f32,
    /// How many times the integrated reading was worked out (tests).
    pub(crate) scans: u64,
}

impl MasterLoud {
    pub(crate) fn new(sample_rate: f32) -> Self {
        MasterLoud {
            meter: cantus_dsp::terminus::loudness::LoudnessMeter::new(sample_rate),
            playing: false,
            blocks_seen: 0,
            integrated: f32::NEG_INFINITY,
            scans: 0,
        }
    }

    /// Touch the meter's histograms on the building thread, so their pages are never first
    /// written by the audio thread (ADR 0031 R11).
    pub(crate) fn prefault(&mut self) {
        let c = &mut self.meter.columns;
        c.blocks.clear();
        c.shorts.clear();
        std::hint::black_box(&c.blocks);
        std::hint::black_box(&c.shorts);
    }

    /// One stretch of the master's output, in scratch lanes: `l`, and `r` — `None` for a
    /// mono output.
    pub(crate) fn feed(&mut self, l: &mut [f32], r: Option<&mut [f32]>, playing: bool) {
        if playing && !self.playing {
            // A new measurement from this sample; the momentary reading runs on.
            self.meter.restart_measurement();
            self.blocks_seen = 0;
            self.integrated = f32::NEG_INFINITY;
        }
        self.playing = playing;
        let finite = |x: &mut f32| {
            if !x.is_finite() {
                *x = 0.0;
            }
        };
        l.iter_mut().for_each(finite);
        match r {
            Some(r) => {
                r.iter_mut().for_each(finite);
                self.meter.process(l, r);
            }
            None => self.meter.process_mono(l),
        }
        // The pass's integrated loudness: worked out when a gating block was added while
        // playing; after Stop it holds.
        let blocks = self.meter.columns.blocks.len();
        if playing && blocks != self.blocks_seen {
            self.blocks_seen = blocks;
            self.scans += 1;
            self.integrated = self
                .meter
                .integrated()
                .map_or(f32::NEG_INFINITY, |v| v as f32);
        }
    }

    /// The readings; the true peak is the highest since the last reading [`Self::sent`].
    pub(crate) fn take(&self) -> crate::messages::MasterLoudness {
        let m = &self.meter;
        crate::messages::MasterLoudness {
            momentary: m.momentary() as f32,
            short_term: m.short_term() as f32,
            integrated: self.integrated,
            true_peak: m.max_true_peak,
        }
    }

    /// The last reading reached the UI: the true peak starts again for the next.
    pub(crate) fn sent(&mut self) {
        self.meter.max_true_peak = 0.0;
    }
}

#[cfg(test)]
mod loud_tests {
    use super::MasterLoud;

    const SR: f32 = 48_000.0;

    /// `blocks` blocks of `n` frames of a 1 kHz sine at `db` dBFS peak, fed stereo (or mono);
    /// the last reading.
    fn sine(
        m: &mut MasterLoud,
        db: f32,
        blocks: usize,
        n: usize,
        mono: bool,
        playing: bool,
        t: &mut usize,
    ) -> crate::messages::MasterLoudness {
        let a = cantus_dsp::math::powf(10f32, db / 20.0);
        let mut buf = vec![0f32; n];
        let mut r = m.take();
        for _ in 0..blocks {
            for x in buf.iter_mut() {
                let ph = (*t as f64 * 1_000.0 / SR as f64).fract() as f32;
                *x = a * cantus_dsp::math::sin(ph * std::f32::consts::TAU);
                *t += 1;
            }
            let mut r2 = buf.clone();
            m.feed(&mut buf.clone(), (!mono).then_some(&mut r2[..]), playing);
            r = m.take();
            m.sent();
        }
        r
    }

    /// What the meter costs the audio thread at 32, 64 and 256-frame callbacks, measured:
    /// `cargo test --release -p cantus-engine --lib loud_cost -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn loud_cost() {
        for n in [32usize, 64, 256] {
            let mut m = MasterLoud::new(SR);
            let buf: Vec<f32> = (0..n)
                .map(|i| ((i * 37 % 101) as f32 / 101.0) - 0.5)
                .collect();
            let blocks = 48_000 * 20 / n;
            let (mut l, mut r) = (buf.clone(), buf.clone());
            let t = std::time::Instant::now();
            for _ in 0..blocks {
                l.copy_from_slice(&buf);
                r.copy_from_slice(&buf);
                m.feed(&mut l, Some(&mut r), true);
                std::hint::black_box(m.take());
                m.sent();
            }
            let secs = t.elapsed().as_secs_f64();
            let audio = (blocks * n) as f64 / SR as f64;
            eprintln!(
                "master loudness at {n}-frame callbacks: {:.0} ns a callback, {:.1} ns a \
                 stereo frame, {:.3} % of one core at 48 kHz",
                secs * 1e9 / blocks as f64,
                secs * 1e9 / (blocks * n) as f64,
                100.0 * secs / audio
            );
        }
    }

    /// A 1 kHz sine at −20 dBFS peak on both channels reads −20 LUFS (BS.1770's
    /// calibration: a full-scale stereo 1 kHz sine is 0 LUFS) within 0.1 LU, momentary,
    /// short-term and integrated; its true peak is its peak.
    #[test]
    fn a_stereo_sine_reads_as_bs1770_says() {
        let a = cantus_dsp::math::powf(10f32, -20.0 / 20.0);
        let mut m = MasterLoud::new(SR);
        let r = sine(&mut m, -20.0, 400, 480, false, true, &mut 0);
        for v in [r.momentary, r.short_term, r.integrated] {
            assert!((v + 20.0).abs() < 0.1, "{r:?}");
        }
        assert!((r.true_peak - a).abs() < 0.01 * a, "{r:?}");
        // The block's true peak is the block's: once the oversampler's short history has
        // passed, a silent block reads 0.
        for _ in 0..2 {
            m.feed(&mut [0.0; 480], Some(&mut [0.0; 480]), true);
        }
        let _ = m.take();
        m.sent();
        m.feed(&mut [0.0; 480], Some(&mut [0.0; 480]), true);
        assert_eq!(m.take().true_peak, 0.0);
    }

    /// Review 2: a reading the UI's queue had no room for loses no over: the true peak
    /// starts again only once a reading was delivered.
    #[test]
    fn an_undelivered_reading_keeps_its_true_peak() {
        let a = cantus_dsp::math::powf(10f32, -3.0 / 20.0);
        let mut m = MasterLoud::new(SR);
        let mut t = 0;
        let _ = sine(&mut m, -3.0, 10, 480, false, true, &mut t);
        // The last block's report was dropped (fed again, no `sent`); then silence.
        let _ = sine(&mut m, -3.0, 1, 480, false, true, &mut t);
        m.feed(&mut [0.5; 480], Some(&mut [0.5; 480]), true);
        for _ in 0..20 {
            m.feed(&mut [0.0; 480], Some(&mut [0.0; 480]), true);
            let r = m.take();
            assert!(r.true_peak >= a.max(0.5) * 0.99, "{r:?}");
        }
        m.sent();
        m.feed(&mut [0.0; 480], Some(&mut [0.0; 480]), true);
        assert_eq!(m.take().true_peak, 0.0);
    }

    /// Review 2: the pass's integrated reading holds nothing from before Play: silence
    /// while stopped, then a steady sine played reads the sine's level within 0.05 LU.
    #[test]
    fn the_integrated_reading_holds_nothing_from_before_play() {
        let mut m = MasterLoud::new(SR);
        let mut t = 0;
        let _ = sine(&mut m, -120.0, 100, 480, false, false, &mut t);
        let r = sine(&mut m, -20.0, 200, 480, false, true, &mut t);
        assert!((r.integrated + 20.0).abs() < 0.05, "{r:?}");
        // And the momentary reading ran on through the edge.
        assert!((r.momentary + 20.0).abs() < 0.1, "{r:?}");
    }

    /// A mono output is one channel: the same sine reads 3 dB less than on two (review 1).
    #[test]
    fn a_mono_output_is_weighed_as_one_channel() {
        let mut m = MasterLoud::new(SR);
        let r = sine(&mut m, -20.0, 400, 480, true, true, &mut 0);
        assert!((r.momentary + 23.01).abs() < 0.1, "{r:?}");
    }

    /// A sample that is not a number reaches the meter as silence: the readings come back
    /// with the music (review 1: one NaN left them at −∞ for good).
    #[test]
    fn a_nan_does_not_poison_the_meter() {
        let mut m = MasterLoud::new(SR);
        let mut t = 0;
        let _ = sine(&mut m, -20.0, 100, 480, false, true, &mut t);
        m.feed(&mut [f32::NAN; 480], Some(&mut [f32::INFINITY; 480]), true);
        let r = sine(&mut m, -20.0, 400, 480, false, true, &mut t);
        assert!((r.momentary + 20.0).abs() < 0.1, "{r:?}");
        assert!((r.short_term + 20.0).abs() < 0.1, "{r:?}");
    }

    /// The integrated reading is the played pass's: what sounds after Stop leaves it as it
    /// was; Play starts it again (review 1).
    #[test]
    fn the_integrated_reading_holds_while_stopped() {
        let mut m = MasterLoud::new(SR);
        let mut t = 0;
        let played = sine(&mut m, -20.0, 400, 480, false, true, &mut t).integrated;
        let after = sine(&mut m, -8.0, 400, 480, false, false, &mut t);
        assert_eq!(after.integrated, played);
        assert!(after.momentary > -9.0, "momentary stays live: {after:?}");
        let again = sine(&mut m, -8.0, 400, 480, false, true, &mut t);
        assert!((again.integrated + 8.0).abs() < 0.2, "{again:?}");
    }

    /// The integrated reading is worked out when a gating block is added (every 100 ms),
    /// not on every callback (review 1; review 2: past the first 400 ms, so the gate opens).
    #[test]
    fn the_integrated_reading_is_worked_out_only_when_it_can_change() {
        let mut m = MasterLoud::new(SR);
        let mut t = 0;
        // 3 000 callbacks of 32 frames: 2 s, 200 columns. The first gating block at
        // column 40, then one every 10: 17 blocks, 17 scans, not 3 000.
        let _ = sine(&mut m, -20.0, 3_000, 32, false, true, &mut t);
        let blocks = m.meter.columns.blocks.len();
        assert_eq!(blocks, 17);
        assert_eq!(m.scans, blocks, "one scan a gating block");
        // Callbacks inside one 100 ms step add no block, and so no scan.
        let _ = sine(&mut m, -20.0, 50, 32, false, true, &mut t);
        assert_eq!(m.meter.columns.blocks.len(), blocks);
        assert_eq!(m.scans, blocks, "no new block, no scan");
    }
}
