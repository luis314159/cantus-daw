//! The recorder on the strip (round 47, ADR 0182), behind the engine's plug-in contract.
//!
//! **It never touches the sound**: `process` reads the block and leaves it as it came, to
//! the bit, whatever is set — a null test at every block size, offline and real time,
//! parallel and serial. It copies what reaches its slot into its memory
//! ([`super::strip_rec_ring::RecRing`]), which comes off the audio thread through the
//! memory path (`MemoryNeed::StripRec`): only the live engine answers it
//! (`EngineHandle`'s store), so **a render, a freeze, a stem or an export never records**.
//!
//! - **Always listening**: every frame that reaches it goes into the ring, the silence of
//!   a strip at rest too (`skip` writes it), so the ring's frames are the strip's time.
//! - **The song's clock**: before each block the strip tells it where the song is for the
//!   audio it hears (its lateness taken off: `EffectUnit::hear_position`); a mark is kept
//!   when that stops following the frames.
//! - **Record / stop / arm**, asked by the interface and answered at the block's start;
//!   *Arm* starts the take at the first sample that passes the threshold.
//! - Latency 0. At rest always (silence in, the same silence out; `skip` counts it).

use super::strip_rec_ring::{RecRing, RecState};
use super::{FxUnit, SongPosition};
use crate::effects::{EffectMemory, MemoryNeed};
use cantus_core::{EffectId, EffectSpec};
use std::sync::Arc;

/// What a recorder asks the live engine for: its ring, `frames` long.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct StripRecNeed {
    pub effect: EffectId,
    pub frames: usize,
}

/// The frames a recorder set as `spec` wants at `rate`.
pub fn frames_for(spec: &EffectSpec, rate: f32) -> usize {
    if spec.get("listen") >= 0.5 {
        cantus_core::fx::strip_rec::ring_frames(spec.get("minutes"), rate)
    } else {
        (super::strip_rec_ring::SHORT_SECONDS * f64::from(rate.max(1.0))) as usize
    }
}

#[derive(Debug, Clone)]
pub struct Unit {
    effect: EffectId,
    rate: f32,
    want: usize,
    thr: f32,
    ring: Option<Arc<RecRing>>,
    /// Where the song is for the next block (the last `set_position`).
    pos: SongPosition,
    /// Where the song should be at the next block if nothing jumped: `(playing, seconds)`.
    expect: Option<(bool, f64)>,
    /// The length a render answered with none: not asked for again (a render would ask
    /// forever, every answer clearing the engine's note of the ask).
    refused: Option<usize>,
}

impl Unit {
    pub fn new(effect: EffectId, rate: f32) -> Unit {
        Unit {
            effect,
            rate,
            want: cantus_core::fx::strip_rec::ring_frames(
                cantus_core::fx::strip_rec::DEFAULT_MINUTES,
                rate,
            ),
            thr: db_to_lin(-40.0),
            ring: None,
            pos: SongPosition::default(),
            expect: None,
            refused: None,
        }
    }

    /// The ring it writes, if the live engine gave it one.
    pub fn ring(&self) -> Option<&Arc<RecRing>> {
        self.ring.as_ref()
    }

    /// Write `n` frames (`None`: silence) into the ring: the clock, the take's controls,
    /// the samples, published every [`super::strip_rec_ring::GUARD`] frames.
    fn take_in(&mut self, l: Option<&[f32]>, r: Option<&[f32]>, n: usize) {
        let Some(ring) = self.ring.as_deref() else {
            return;
        };
        let w0 = ring.written();
        // The song's clock: a mark where it stops following the frames.
        let p = &self.pos;
        let jumped = match self.expect {
            None => true,
            Some((playing, secs)) => {
                playing != p.playing
                    || (p.playing && (p.seconds - secs).abs() > 0.5 / f64::from(self.rate))
            }
        };
        if jumped {
            ring.mark(w0, p.seconds, p.playing);
        }
        self.expect = Some((p.playing, p.seconds + n as f64 / f64::from(self.rate)));
        // What the interface asked, at the block's start.
        let mut state = ring.state();
        match ring.take_want() {
            1 if state != RecState::Recording => {
                ring.begin_take(w0);
                state = RecState::Recording;
            }
            2 if state == RecState::Idle => state = RecState::Armed,
            3 => {
                if state == RecState::Recording {
                    ring.end_take(w0);
                }
                state = RecState::Idle;
            }
            _ => {}
        }
        let thr = self.thr;
        let mut pl = 0.0f32;
        let mut pr = 0.0f32;
        let mut w = w0;
        for k in 0..n {
            let (a, b) = match (l, r) {
                (Some(l), Some(r)) => (l[k], r[k]),
                _ => (0.0, 0.0),
            };
            if state == RecState::Armed && (a.abs() >= thr || b.abs() >= thr) {
                ring.begin_take(w);
                state = RecState::Recording;
            }
            ring.put(w, a, b);
            pl = pl.max(a.abs());
            pr = pr.max(b.abs());
            w += 1;
            if (w - w0) % super::strip_rec_ring::GUARD == 0 {
                ring.publish(w);
            }
        }
        ring.publish(w);
        ring.set_state(state);
        if n > 0 {
            ring.raise_peak(pl, pr);
        }
    }
}

fn db_to_lin(db: f32) -> f32 {
    cantus_dsp::math::powf(10.0, db / 20.0)
}

impl FxUnit for Unit {
    /// A copy for a range render's checkpoint: it records nothing (a render never does).
    fn fork(&self) -> Option<Box<dyn FxUnit>> {
        let mut u = self.clone();
        u.ring = None;
        Some(Box::new(u))
    }

    fn configure(&mut self, spec: &EffectSpec) {
        self.want = frames_for(spec, self.rate);
        self.thr = db_to_lin(spec.get("thr"));
        if let Some(r) = &self.ring {
            r.set_threshold(self.thr);
        }
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32], _key: Option<(&[f32], &[f32])>) {
        let n = left.len().min(right.len());
        // The sound passes untouched: only read.
        self.take_in(Some(&left[..n]), Some(&right[..n]), n);
    }

    fn reset(&mut self) {
        // The memory is the take's, not the sound's: a reset (a seek, a render's start)
        // keeps it; the clock marks the jump at the next block.
        self.expect = None;
    }

    fn at_rest(&self) -> bool {
        true
    }

    fn rest_blocker(&self) -> Option<&'static str> {
        None
    }

    fn skip(&mut self, frames: usize) {
        self.take_in(None, None, frames);
    }

    fn set_position(&mut self, position: &SongPosition) {
        self.pos = *position;
    }

    fn follows_song(&self) -> bool {
        self.ring.is_some()
    }

    fn memory_need(&self) -> Option<MemoryNeed> {
        if self.refused == Some(self.want) {
            return None;
        }
        let have = self.ring.as_ref().map(|r| r.asked());
        (have != Some(self.want)).then_some(MemoryNeed::StripRec(StripRecNeed {
            effect: self.effect,
            frames: self.want,
        }))
    }

    fn supply(&mut self, memory: EffectMemory) -> Option<EffectMemory> {
        match memory {
            EffectMemory::StripRec(Some(ring)) => {
                self.refused = None;
                ring.set_threshold(self.thr);
                self.expect = None;
                self.ring
                    .replace(ring)
                    .map(|old| EffectMemory::StripRec(Some(old)))
            }
            // A render's answer: nothing to record into; whatever it holds stays.
            EffectMemory::StripRec(None) => {
                self.refused = Some(self.want);
                None
            }
            other => Some(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_with_ring(frames: usize) -> (Unit, Arc<RecRing>) {
        let mut u = Unit::new(EffectId(7), 48_000.0);
        let ring = Arc::new(RecRing::new(frames, 48_000, frames));
        assert!(u
            .supply(EffectMemory::StripRec(Some(ring.clone())))
            .is_none());
        (u, ring)
    }

    #[test]
    fn it_passes_the_block_untouched_and_keeps_it() {
        let (mut u, ring) = unit_with_ring(1_000);
        let mut l: Vec<f32> = (0..300)
            .map(|i| cantus_dsp::math::sin(i as f32 * 0.01))
            .collect();
        let mut r: Vec<f32> = l.iter().map(|x| -x * 0.5).collect();
        let (l0, r0) = (l.clone(), r.clone());
        u.process(&mut l, &mut r, None);
        assert_eq!(l, l0);
        assert_eq!(r, r0);
        assert_eq!(ring.written(), 300);
        let mut out = vec![0.0; 600];
        assert_eq!(ring.read(0, &mut out), 0);
        for k in 0..300 {
            assert_eq!(out[2 * k].to_bits(), l0[k].to_bits());
            assert_eq!(out[2 * k + 1].to_bits(), r0[k].to_bits());
        }
    }

    #[test]
    fn the_ring_keeps_exactly_its_newest_frames() {
        let (mut u, ring) = unit_with_ring(1_000);
        let mut next = 0u32;
        for block in [17usize, 256, 1, 999, 64, 333] {
            let mut l: Vec<f32> = (0..block).map(|k| (next + k as u32) as f32).collect();
            let mut r = l.clone();
            next += block as u32;
            u.process(&mut l, &mut r, None);
        }
        let w = ring.written();
        assert_eq!(w, u64::from(next));
        let from = ring.valid_from();
        assert_eq!(from, w + super::super::strip_rec_ring::GUARD - 1_000);
        let mut out = vec![0.0; ((w - from) * 2) as usize];
        assert_eq!(ring.read(from, &mut out), from);
        for (k, f) in (from..w).enumerate() {
            assert_eq!(out[2 * k], f as f32, "frame {f}");
        }
        // Older frames are reported gone, never read wrong.
        let mut old = vec![1.0; 20];
        assert_eq!(ring.read(from - 10, &mut old), from);
        assert!(old.iter().all(|x| *x == 0.0));
    }

    #[test]
    fn record_stop_and_arm_answer_at_the_block_and_the_sample() {
        let (mut u, ring) = unit_with_ring(10_000);
        let block = |u: &mut Unit, v: f32, n: usize| {
            let mut l = vec![v; n];
            let mut r = vec![0.0; n];
            u.process(&mut l, &mut r, None);
        };
        block(&mut u, 0.0, 100);
        ring.record();
        block(&mut u, 0.0, 100);
        assert_eq!(ring.state(), RecState::Recording);
        assert_eq!(ring.take_span(), (100, None));
        block(&mut u, 0.0, 50);
        ring.stop();
        block(&mut u, 0.0, 10);
        assert_eq!(ring.take_span(), (100, Some(250)));
        assert_eq!(ring.state(), RecState::Idle);
        // Armed at −40 dB: the take starts at the first sample over 0.01.
        ring.arm();
        block(&mut u, 0.001, 20);
        assert_eq!(ring.state(), RecState::Armed);
        let mut l = vec![0.0; 40];
        l[13] = 0.2;
        let mut r = vec![0.0; 40];
        u.process(&mut l, &mut r, None);
        assert_eq!(ring.state(), RecState::Recording);
        assert_eq!(ring.take_span(), (260 + 20 + 13, None));
        assert_eq!(ring.serial(), 2);
    }

    #[test]
    fn the_clock_marks_starts_stops_and_jumps() {
        let (mut u, ring) = unit_with_ring(100_000);
        let at = |u: &mut Unit, playing: bool, secs: f64| {
            u.set_position(&SongPosition {
                playing,
                seconds: secs,
                ..SongPosition::default()
            });
            let mut l = vec![0.0; 480];
            let mut r = vec![0.0; 480];
            u.process(&mut l, &mut r, None);
        };
        at(&mut u, false, 0.0);
        at(&mut u, true, 1.0);
        at(&mut u, true, 1.01);
        at(&mut u, true, 1.02);
        at(&mut u, true, 4.0); // a seek
        at(&mut u, false, 4.01);
        let m = ring.marks();
        assert_eq!(m.len(), 4, "{m:?}");
        assert_eq!(ring.song_secs_at(10), None, "stopped");
        let s = ring.song_secs_at(480 + 960 + 48).unwrap();
        assert!((s - 1.021).abs() < 1e-12, "{s}");
        assert_eq!(ring.song_secs_at(480 * 4), Some(4.0));
        assert_eq!(ring.song_secs_at(480 * 5 + 3), None);
    }

    #[test]
    fn without_a_ring_it_is_a_wire_that_asks_once() {
        let mut u = Unit::new(EffectId(1), 48_000.0);
        assert!(u.memory_need().is_some());
        assert!(u.supply(EffectMemory::StripRec(None)).is_none());
        // Answered with none (a render): it asks no more, or a render would loop forever.
        assert!(u.memory_need().is_none());
        let mut l = vec![0.5; 64];
        let mut r = vec![0.25; 64];
        u.process(&mut l, &mut r, None);
        assert!(l.iter().all(|x| *x == 0.5) && r.iter().all(|x| *x == 0.25));
        assert!(!u.follows_song());
    }
}
