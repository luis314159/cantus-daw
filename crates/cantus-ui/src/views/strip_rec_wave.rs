//! r47:recorder — the recorder's display (ADR 0182): the last minutes it heard as a
//! waveform scrolling to the *now* edge, the takes kept over it, the take being recorded in
//! the record lamp's red; or one kept take, its trim and selection.
//!
//! The ring is minutes long, so its picture is kept as it grows: [`RingPeaks`] reads only
//! the frames published since the last frame (at most [`BUDGET`] a frame, so a ring that
//! is new or was swapped fills over a few frames, never in one long one) and reduces them to
//! the minimum and maximum of each [`BUCKET`] frames, per channel.

use cantus_engine::fx::strip_rec_ring::RecRing;
use std::collections::VecDeque;

/// Frames per peak.
pub const BUCKET: u64 = 256;
/// Frames read from the ring per frame drawn, at most.
pub const BUDGET: u64 = 1 << 21;
/// Buckets read at once.
const STEP: u64 = 64;

/// A min/max pair per channel.
pub type Pair2 = [(f32, f32); 2];

/// The ring's picture: a min/max pair per channel for every [`BUCKET`] frames it still
/// holds, oldest first.
#[derive(Default)]
pub struct RingPeaks {
    /// The ring this is the picture of (its address; another ring starts again).
    ring: usize,
    /// The bucket the first pair is.
    first: u64,
    /// The pairs, oldest first.
    peaks: VecDeque<Pair2>,
    scratch: Vec<f32>,
}

impl std::fmt::Debug for RingPeaks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RingPeaks")
            .field("first", &self.first)
            .field("len", &self.peaks.len())
            .finish()
    }
}

impl RingPeaks {
    /// The frame the picture reaches (a whole number of buckets).
    pub fn upto(&self) -> u64 {
        (self.first + self.peaks.len() as u64) * BUCKET
    }

    /// The first frame it shows.
    pub fn from(&self) -> u64 {
        self.first * BUCKET
    }

    /// Read what the ring published since the last call (within the budget); `true` when
    /// the picture changed.
    pub fn update(&mut self, ring: &RecRing) -> bool {
        let id = ring as *const RecRing as usize;
        let valid = ring.valid_from();
        let w = ring.written();
        let lo = valid.div_ceil(BUCKET);
        if id != self.ring || self.upto() < lo * BUCKET {
            self.ring = id;
            self.first = lo;
            self.peaks.clear();
        }
        let mut changed = false;
        while self.first < lo && !self.peaks.is_empty() {
            self.peaks.pop_front();
            self.first += 1;
            changed = true;
        }
        if self.peaks.is_empty() {
            self.first = self.first.max(lo);
        }
        let mut budget = BUDGET;
        while self.upto() + BUCKET <= w && budget > 0 {
            let from = self.upto();
            let n = ((w - from) / BUCKET).min(STEP);
            let frames = (n * BUCKET) as usize;
            self.scratch.resize(frames * 2, 0.0);
            let good = ring.read(from, &mut self.scratch);
            for b in 0..n as usize {
                let at = from + (b as u64) * BUCKET;
                let mut p = [(f32::MAX, f32::MIN); 2];
                if at + BUCKET <= good {
                    p = [(0.0, 0.0); 2];
                } else {
                    for i in 0..BUCKET as usize {
                        let j = (b * BUCKET as usize + i) * 2;
                        if at + (i as u64) < good {
                            continue;
                        }
                        for (c, pc) in p.iter_mut().enumerate() {
                            let v = self.scratch[j + c];
                            pc.0 = pc.0.min(v);
                            pc.1 = pc.1.max(v);
                        }
                    }
                    for pc in &mut p {
                        if pc.0 > pc.1 {
                            *pc = (0.0, 0.0);
                        }
                    }
                }
                self.peaks.push_back(p);
            }
            budget = budget.saturating_sub(n * BUCKET);
            changed = true;
        }
        changed
    }

    /// `n` columns of the frames from `from`, `per` frames each, into `out` (cleared first);
    /// a column the picture does not hold is silence.
    pub fn columns(&self, from: f64, per: f64, n: usize, out: &mut Vec<Pair2>) {
        out.clear();
        let len = self.peaks.len() as f64;
        let b = BUCKET as f64;
        for i in 0..n {
            let a = (from + i as f64 * per) / b - self.first as f64;
            let z = (from + (i + 1) as f64 * per) / b - self.first as f64;
            let (ia, iz) = (a.floor().max(0.0), z.ceil().min(len));
            if iz <= ia {
                out.push([(0.0, 0.0); 2]);
                continue;
            }
            let mut p = [(f32::MAX, f32::MIN); 2];
            for k in ia as usize..iz as usize {
                let q = self.peaks[k];
                for c in 0..2 {
                    p[c].0 = p[c].0.min(q[c].0);
                    p[c].1 = p[c].1.max(q[c].1);
                }
            }
            out.push(p);
        }
    }
}

/// Frames as a counter: «4:31.2» (minutes, seconds and tenths), «1:02:03» past an hour.
pub fn counter(frames: u64, rate: u32, out: &mut String) {
    use std::fmt::Write as _;
    let tenths = frames * 10 / u64::from(rate.max(1));
    let (h, m, s, t) = (
        tenths / 36_000,
        tenths / 600 % 60,
        tenths / 10 % 60,
        tenths % 10,
    );
    out.clear();
    if h > 0 {
        let _ = write!(out, "{h}:{m:02}:{s:02}");
    } else {
        let _ = write!(out, "{m}:{s:02}.{t}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_read_as_a_recorder_s() {
        let mut s = String::new();
        counter(0, 48_000, &mut s);
        assert_eq!(s, "0:00.0");
        counter(48_000 * 271 + 9_600, 48_000, &mut s);
        assert_eq!(s, "4:31.2");
        counter(48_000 * 3723, 48_000, &mut s);
        assert_eq!(s, "1:02:03");
    }

    /// The picture is the ring's frames bucket by bucket, follows it as it grows, and lets
    /// go of what the ring overwrote.
    #[test]
    fn the_picture_follows_the_ring_and_lets_go_of_what_it_lost() {
        use cantus_core::{EffectId, EffectKind, EffectSpec};
        use cantus_engine::effects::EffectMemory;
        use cantus_engine::fx::FxUnit as _;
        let ring = std::sync::Arc::new(RecRing::new(4096, 48_000, 4096));
        let mut u = cantus_engine::fx::strip_rec::Unit::new(EffectId(1), 48_000.0);
        u.configure(&EffectSpec::new(EffectKind::Recorder));
        let _ = u.supply(EffectMemory::StripRec(Some(ring.clone())));
        let v = |i: u64| i as f32 / 10_000.0;
        let mut i = 0u64;
        let mut feed = |u: &mut cantus_engine::fx::strip_rec::Unit, n: usize| {
            let mut l: Vec<f32> = (0..n as u64).map(|j| v(i + j)).collect();
            let mut r: Vec<f32> = l.iter().map(|x| -x).collect();
            u.process(&mut l, &mut r, None);
            i += n as u64;
        };
        let mut p = RingPeaks::default();
        for round in 0..2 {
            for _ in 0..3 {
                feed(&mut u, 1000);
            }
            assert!(p.update(&ring));
            let w = ring.written();
            assert_eq!(p.upto(), w / BUCKET * BUCKET, "round {round}");
            assert_eq!(p.from(), ring.valid_from().div_ceil(BUCKET) * BUCKET);
            let mut cols = Vec::new();
            let n = ((p.upto() - p.from()) / BUCKET) as usize;
            p.columns(p.from() as f64, BUCKET as f64, n, &mut cols);
            for (k, c) in cols.iter().enumerate() {
                let a = p.from() + k as u64 * BUCKET;
                assert_eq!(c[0], (v(a), v(a + BUCKET - 1)), "bucket {k}");
                assert_eq!(c[1], (-v(a + BUCKET - 1), -v(a)), "bucket {k}");
            }
        }
        assert!(
            p.from() > 0,
            "the ring wrapped and the picture let go of its head"
        );
    }
}
