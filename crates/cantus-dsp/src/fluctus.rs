//! Fluctus: the volume shaper (ADR 0055) — LFO Tool and Kickstart's job: the level follows
//! a **drawn curve** that repeats in time with the song, the sidechain pump without a key.
//!
//! - **The curve** is up to sixteen points across one cycle, each with the segment that
//!   starts there shaped as the automation editor shapes it (its six: curve, S-curve,
//!   hold, stairs, pulse, wave, with their tension) — the shape function is handed in by
//!   the engine (`cantus_core::automation::Shape::at`), so the editor, the automation and
//!   Fluctus draw a segment the same way. The curve wraps: the last point runs to the
//!   first one a cycle later.
//! - **The cycle** is a note value from 4/1 to 1/16, **a function of the song position**
//!   (the family's clock): a render from bar 5 hears what bar 5 of the full render hears.
//! - **Smoothing**: a one-pole glide on the level (0 … 50 ms), so a step — a hold's jump,
//!   the wrap from full to nothing — never clicks.
//! - **Depth**: the level is `1 − depth·(1 − curve)`; at depth 0 (the default) every sample
//!   passes untouched.
//!
//! The level depends on the song position alone, never on the audio, so silence in gives
//! silence out; `skip` runs the level's glide exactly as processing silence would.
//!
//! **Trigger** (round 51, ADR 0196): *Sync* (the default) is all of the above. *Notes* and
//! *Audio* start the cycle again — at its offset — on the sample a note begins (handed in
//! with [`Fluctus::note_on`], sample-exact) or the sample a transient rises in the key (the
//! side-chain, or the input when none is routed): a fast and a slow follower, a hit when
//! the fast one is over the threshold and half again over the slow one, then 60 ms deaf.
//! Between triggers the cycle runs on at the song's tempo and repeats. When nothing has
//! been heard — no note, no sample of input or key — for one whole cycle, it **parks**: the
//! cycle waits at its start (the level there, the detector cleared), as a new unit does, and
//! the unit is at rest (ADR 0106); the next note, hit or sound starts it from there. While
//! it sounds, nothing of this touches a sample: only a silence of a whole cycle parks it.
//! Any number of notes in one block start the cycle, each on its own sample (a bit per
//! sample, [`MAX_FRAMES`] of them: the engine's largest block).

use crate::modfx_clock::{peak_db, peak_of, tel, Clock, Transport};
use crate::modfx_lfo::{Lfo, LfoSettings, Rate};
use crate::modfx_line::Glide;

/// How many points the curve may hold.
pub const POINTS: usize = 16;

/// One point of the curve.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct CurvePoint {
    /// Where in the cycle, 0 … 1.
    pub x: f32,
    /// The level, 0 … 1.
    pub y: f32,
    /// The tension of the segment that starts here, −1 … 1.
    pub tension: f32,
    /// The segment's shape (the automation editor's, by index).
    pub shape: u8,
}

/// How far (0 … 1) a segment of `shape` with `tension` is at `u` (0 … 1) of the way.
pub type ShapeFn = fn(u8, f32, f32) -> f32;

/// A plain line, for a unit built without the automation's shapes (tests, tools).
pub fn linear(_shape: u8, _tension: f32, u: f32) -> f32 {
    u
}

/// What starts the cycle (ADR 0196).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Trigger {
    /// The song's position: the cycle is a function of it.
    #[default]
    Sync,
    /// A note's start, from the slot's MIDI source.
    Notes,
    /// A transient in the key (the side-chain, or the input when none is routed).
    Audio,
}

impl Trigger {
    /// The parameter's value (0, 1, 2) as a mode.
    pub fn from_index(v: f32) -> Trigger {
        match v.round() as i32 {
            1 => Trigger::Notes,
            2 => Trigger::Audio,
            _ => Trigger::Sync,
        }
    }
}

/// The longest block *Notes* places a start in, sample-exact: one bit per sample (the
/// engine's `MAX_BLOCK_FRAMES`; the plug-ins' chunks are shorter). A note past it (no
/// caller sends one) starts the cycle on the block's last bit.
pub const MAX_FRAMES: usize = 8192;
const WORDS: usize = MAX_FRAMES / 64;
/// Below this level (−50 dBFS) the detector hears nothing.
const ONSET_FLOOR: f32 = 0.003_16;
/// A hit is the fast follower this much over the slow one.
const ONSET_RISE: f32 = 1.5;

/// The transient detector of *Audio*: two followers and a deaf time. Plain fields: nothing
/// allocated, nothing locked.
#[derive(Copy, Clone, Debug)]
struct Onset {
    fast: f32,
    slow: f32,
    deaf: u32,
    fast_up: f32,
    fast_down: f32,
    slow_k: f32,
    deaf_n: u32,
}

impl Onset {
    fn new(sr: f32) -> Onset {
        let k = |ms: f32| 1.0 - crate::math::exp(-1.0 / (ms * 0.001 * sr));
        Onset {
            fast: 0.0,
            slow: 0.0,
            deaf: 0,
            fast_up: k(0.5),
            fast_down: k(10.0),
            slow_k: k(60.0),
            deaf_n: (0.06 * sr) as u32,
        }
    }

    fn clear(&mut self) {
        self.fast = 0.0;
        self.slow = 0.0;
        self.deaf = 0;
    }

    /// One sample's level in; whether a transient starts on it.
    #[inline]
    fn hit(&mut self, a: f32, threshold: f32) -> bool {
        let a = if a.is_finite() { a } else { 0.0 };
        let k = if a > self.fast {
            self.fast_up
        } else {
            self.fast_down
        };
        self.fast += (a - self.fast) * k;
        self.slow += (a - self.slow) * self.slow_k;
        if self.deaf > 0 {
            self.deaf -= 1;
            return false;
        }
        if self.fast > threshold.max(ONSET_FLOOR) && self.fast > self.slow * ONSET_RISE {
            self.deaf = self.deaf_n;
            return true;
        }
        false
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FluctusSettings {
    /// 0 … 1.
    pub depth: f32,
    /// Beats in a cycle.
    pub beats: f64,
    /// Where in the song's cycle the curve starts, 0 … 1.
    pub offset: f32,
    pub smooth_ms: f32,
    pub out_db: f32,
    pub points: [Option<CurvePoint>; POINTS],
    /// What starts the cycle (ADR 0196).
    pub trigger: Trigger,
    /// *Audio*: the level a transient must reach, dBFS.
    pub threshold_db: f32,
}

impl Default for FluctusSettings {
    fn default() -> Self {
        let mut points = [None; POINTS];
        points[0] = Some(CurvePoint {
            x: 0.0,
            y: 0.0,
            tension: -0.6,
            shape: 0,
        });
        points[1] = Some(CurvePoint {
            x: 0.5,
            y: 1.0,
            tension: 0.0,
            shape: 2,
        });
        FluctusSettings {
            depth: 0.0,
            beats: 1.0,
            offset: 0.0,
            smooth_ms: 2.0,
            out_db: 0.0,
            points,
            trigger: Trigger::Sync,
            threshold_db: -24.0,
        }
    }
}

/// The curve, its points sorted by place: what is evaluated per sample.
#[derive(Copy, Clone, Debug)]
pub struct Curve {
    pts: [CurvePoint; POINTS],
    n: usize,
    shape: ShapeFn,
}

impl Curve {
    pub fn new(points: &[Option<CurvePoint>; POINTS], shape: ShapeFn) -> Curve {
        let mut pts = [CurvePoint::default(); POINTS];
        let mut n = 0;
        for p in points.iter().flatten() {
            pts[n] = CurvePoint {
                x: p.x.clamp(0.0, 1.0),
                y: p.y.clamp(0.0, 1.0),
                ..*p
            };
            n += 1;
        }
        // Sorted by place, equal places in their numbers' order: an insertion sort, which
        // allocates nothing (this runs on the audio thread).
        for i in 1..n {
            let mut j = i;
            while j > 0 && pts[j - 1].x > pts[j].x {
                pts.swap(j - 1, j);
                j -= 1;
            }
        }
        Curve { pts, n, shape }
    }

    /// The points, sorted.
    pub fn points(&self) -> &[CurvePoint] {
        &self.pts[..self.n]
    }

    /// The level at `phase` (0 … 1): 1 with no point.
    pub fn at(&self, phase: f32) -> f32 {
        let n = self.n;
        if n == 0 {
            return 1.0;
        }
        let p = &self.pts[..n];
        // The segment that holds `phase`: from the last point at or before it, wrapping
        // from the last point to the first one a cycle on.
        let i = p.partition_point(|q| q.x <= phase);
        let (a, b, x0, x1) = if i == 0 {
            (p[n - 1], p[0], p[n - 1].x - 1.0, p[0].x)
        } else if i == n {
            (p[n - 1], p[0], p[n - 1].x, p[0].x + 1.0)
        } else {
            (p[i - 1], p[i], p[i - 1].x, p[i].x)
        };
        let span = x1 - x0;
        if span <= 0.0 {
            return b.y;
        }
        let u = ((phase - x0) / span).clamp(0.0, 1.0);
        a.y + (b.y - a.y) * (self.shape)(a.shape, a.tension, u)
    }
}

const SNAP: f32 = 1e-6;

/// Fluctus's own telemetry: the level now (0 … 1).
pub const T_LEVEL: usize = tel::OWN;

#[derive(Clone, Debug)]
pub struct Fluctus {
    sr: f32,
    set: FluctusSettings,
    clock: Clock,
    lfo: Lfo,
    curve: Curve,
    shape: ShapeFn,
    /// The level's glide (the smoothing).
    level: f32,
    k: f32,
    depth: Glide,
    out: Glide,
    tel: [f32; 16],
    blocks: u32,
    // ---- retrigger (ADR 0196) ----
    /// The cycle's phase in *Notes* and *Audio*, 0 … 1.
    free: f64,
    /// Notes' starts in the next block: bit `i` set when a note begins on sample `i`.
    starts: [u64; WORDS],
    /// One past the highest word `starts` has a bit in (0: none).
    used: usize,
    onset: Onset,
    threshold: f32,
    /// Parked (a retriggered mode): the cycle waits at its start for a note, a hit or a
    /// sound; nothing advances on silence.
    parked: bool,
    /// Cycles of silence heard since the last sound or start (parks at one).
    quiet: f64,
}

impl Fluctus {
    /// fx/final — every glide at its target: what the last `set` asked for, taken at once
    /// (`FxUnit::snap`: a start, a seek, a loop's wrap) — the depth, the output and the
    /// level on the curve where the song is (its smoothing glides from there, as after a
    /// reset). The clock and the LFO's phase are kept. A retriggered cycle (*Notes*, *Audio*,
    /// ADR 0196) follows no clock: it starts again where a new unit's starts, at its offset,
    /// with the detector cleared — as `set` does when the mode changes (r51 integration:
    /// `fx_snap` found a moved unit keeping the cycle of the offset it was made at).
    pub fn snap(&mut self) {
        self.depth.jump(self.depth.target);
        self.out.jump(self.out.target);
        if self.set.trigger != Trigger::Sync {
            self.free = f64::from(self.set.offset.clamp(0.0, 1.0));
            self.onset.clear();
        }
        self.level = 1.0 - self.depth.value * (1.0 - self.curve.at(self.phase(0)));
    }

    /// A shaper whose segments take `shape` (the automation editor's `Shape::at`).
    pub fn new(sample_rate: f32, shape: ShapeFn) -> Fluctus {
        let set = FluctusSettings::default();
        let mut f = Fluctus {
            sr: sample_rate,
            set,
            clock: Clock::new(),
            lfo: Lfo::new(sample_rate),
            curve: Curve::new(&set.points, shape),
            shape,
            level: 1.0,
            k: 1.0,
            depth: Glide::new(0.0, 10.0, sample_rate, SNAP),
            out: Glide::new(1.0, 10.0, sample_rate, SNAP),
            tel: [0.0; 16],
            blocks: 0,
            free: 0.0,
            starts: [0; WORDS],
            used: 0,
            onset: Onset::new(sample_rate),
            threshold: 0.063,
            parked: true,
            quiet: 0.0,
        };
        f.set(&set);
        f.reset();
        f
    }

    pub fn settings(&self) -> &FluctusSettings {
        &self.set
    }

    pub fn curve(&self) -> &Curve {
        &self.curve
    }

    pub fn set(&mut self, s: &FluctusSettings) {
        self.curve = Curve::new(&s.points, self.shape);
        let n = s.smooth_ms.clamp(0.0, 50.0) * 0.001 * self.sr;
        self.k = if n < 1.0 {
            1.0
        } else {
            1.0 - crate::math::exp(-1.0 / n)
        };
        self.depth.target = s.depth.clamp(0.0, 1.0);
        self.out.target = if s.out_db == 0.0 {
            1.0
        } else {
            crate::math::db_to_gain(s.out_db)
        };
        let lfo = LfoSettings {
            rate: Rate::Beats(s.beats.max(1e-3)),
            offset: f64::from(s.offset.clamp(0.0, 1.0)),
            ..LfoSettings::default()
        };
        self.lfo.set(&lfo, &self.clock);
        self.threshold = crate::math::db_to_gain(s.threshold_db.clamp(-60.0, 0.0));
        if s.trigger != self.set.trigger {
            // A mode starts where its cycle starts.
            self.free = f64::from(s.offset.clamp(0.0, 1.0));
            self.clear_starts();
            self.onset.clear();
            // Waiting at the start: a sound or a start goes on from there at once, as
            // before; a silence no longer runs the cycle.
            self.parked = true;
            self.quiet = 0.0;
        }
        self.set = *s;
    }

    fn clear_starts(&mut self) {
        self.starts[..self.used].fill(0);
        self.used = 0;
    }

    /// *Notes*: a note starts `offset` samples into the next `process` (ADR 0196). Called in
    /// time order before it; never allocates. Ignored in the other modes.
    pub fn note_on(&mut self, offset: usize) {
        if self.set.trigger == Trigger::Notes {
            let i = offset.min(MAX_FRAMES - 1);
            let w = i >> 6;
            self.starts[w] |= 1 << (i & 63);
            self.used = self.used.max(w + 1);
        }
    }

    /// Whether a note starts the cycle on sample `i` of this block.
    #[inline]
    fn starts_at(&self, i: usize) -> bool {
        let w = i >> 6;
        w < self.used && (self.starts[w] >> (i & 63)) & 1 == 1
    }

    /// The level a parked cycle waits at: the curve's start, at the depth now.
    fn parked_level(&self) -> f32 {
        let d = self.depth.value;
        if d == 0.0 {
            1.0
        } else {
            1.0 - d * (1.0 - self.curve.at(self.free as f32))
        }
    }

    /// Park: the cycle at its start, the detector cleared, the level where a new unit's is.
    fn park(&mut self) {
        self.free = f64::from(self.set.offset.clamp(0.0, 1.0));
        self.onset.clear();
        self.parked = true;
        self.level = self.parked_level();
    }

    /// The cycle's step per sample at the song's tempo, in a retriggered mode.
    #[inline]
    fn free_step(&self) -> f64 {
        let tempo = self.clock.tempo();
        let tempo = if tempo > 0.0 { tempo } else { 120.0 };
        tempo / (60.0 * f64::from(self.sr) * self.set.beats.max(1e-3))
    }

    pub fn set_transport(&mut self, t: &Transport) {
        let epoch = self.clock.epoch();
        self.clock.set(t);
        self.lfo.follow(&self.clock);
        if self.clock.epoch() != epoch {
            // Playback starts on the curve where the song is, as the full render is there:
            // no glide from wherever the level was while stopped. (A seek or a loop's wrap
            // while playing glides, so it never clicks.)
            let d = self.depth.value;
            self.level = if d == 0.0 {
                1.0
            } else {
                1.0 - d * (1.0 - self.curve.at(self.phase(0)))
            };
        }
    }

    pub fn reset(&mut self) {
        self.clock.reset();
        self.lfo.reset();
        self.depth.jump(self.depth.target);
        self.out.jump(self.out.target);
        self.free = f64::from(self.set.offset.clamp(0.0, 1.0));
        self.clear_starts();
        self.onset.clear();
        self.parked = true;
        self.quiet = 0.0;
        self.level = 1.0 - self.depth.value * (1.0 - self.curve.at(self.phase(0)));
        self.tel = [0.0; 16];
        self.blocks = 0;
    }

    pub fn latency(&self) -> usize {
        0
    }

    /// At rest: the depth and the gain landed. In *Sync* the level follows the song alone,
    /// never the audio, and [`Fluctus::skip`] runs it as processing would. In *Notes* and
    /// *Audio*, once a whole cycle of silence has parked the cycle at its start and the
    /// level has landed there: the state a new unit starts in, which silence leaves alone.
    pub fn at_rest(&self) -> bool {
        self.rest_blocker().is_none()
    }

    pub fn rest_blocker(&self) -> Option<&'static str> {
        if self.set.trigger != Trigger::Sync {
            if !self.parked {
                return Some("a retriggered cycle runs until a cycle of silence parks it");
            }
            if !self.depth.still() || !self.out.still() {
                return Some("a glide is moving");
            }
            return (self.level != self.parked_level()).then_some("the level is landing");
        }
        (!self.depth.still() || !self.out.still()).then_some("a glide is moving")
    }

    /// The curve's phase `i` samples into the next call.
    #[inline]
    fn phase(&self, i: usize) -> f32 {
        if self.set.trigger == Trigger::Sync {
            self.lfo.phase(&self.clock, i).0 as f32
        } else {
            self.free as f32
        }
    }

    /// The gain for sample `i` of the next call; advances the level's glide.
    #[inline]
    fn step(&mut self, i: usize) -> f32 {
        let depth = self.depth.next();
        let out = self.out.next();
        let target = if depth == 0.0 {
            1.0
        } else {
            1.0 - depth * (1.0 - self.curve.at(self.phase(i)))
        };
        let next = self.level + (target - self.level) * self.k;
        // Landed, or stalled (the step rounds away in f32, a few millionths short of the
        // target): on the target, so a held level is exactly the curve's.
        self.level = if next == self.level || (next - target).abs() < 1e-7 {
            target
        } else {
            next
        };
        self.level * out
    }

    /// `frames` of silence skipped: the level glides as it would have.
    pub fn skip(&mut self, frames: usize) {
        for i in 0..frames {
            let _ = self.step(i);
        }
        self.clock.skip(frames);
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        self.process_keyed(l, r, None);
    }

    /// [`Fluctus::process`] with the side-chain *Audio* listens to (ADR 0196).
    pub fn process_keyed(&mut self, l: &mut [f32], r: &mut [f32], key: Option<(&[f32], &[f32])>) {
        let n = l.len().min(r.len());
        let in_peak = peak_of(&l[..n], &r[..n]);
        let trigger = self.set.trigger;
        if trigger == Trigger::Sync {
            for i in 0..n {
                let g = self.step(i);
                if g != 1.0 {
                    l[i] *= g;
                    r[i] *= g;
                }
            }
        } else {
            let key = key.filter(|(kl, kr)| kl.len() >= n && kr.len() >= n);
            let start = f64::from(self.set.offset.clamp(0.0, 1.0));
            let inc = self.free_step();
            for i in 0..n {
                let silent = l[i] == 0.0
                    && r[i] == 0.0
                    && key.is_none_or(|(kl, kr)| kl[i] == 0.0 && kr[i] == 0.0);
                let noted = trigger == Trigger::Notes && self.starts_at(i);
                if self.parked {
                    if silent && !noted {
                        // Waiting at the start: nothing runs (the detector is clear, and
                        // silence leaves it so), the level holds there.
                        let _ = self.step(i);
                        continue;
                    }
                    self.parked = false;
                    self.quiet = 0.0;
                }
                let hit = match trigger {
                    Trigger::Notes => noted,
                    _ => {
                        let a = match key {
                            Some((kl, kr)) => kl[i].abs().max(kr[i].abs()),
                            None => l[i].abs().max(r[i].abs()),
                        };
                        self.onset.hit(a, self.threshold)
                    }
                };
                if hit {
                    self.free = start;
                }
                let g = self.step(i);
                if g != 1.0 {
                    l[i] *= g;
                    r[i] *= g;
                }
                self.free += inc;
                if self.free >= 1.0 {
                    self.free -= 1.0;
                }
                // A whole cycle with nothing heard and nothing started parks it.
                if silent && !hit {
                    self.quiet += inc;
                    if self.quiet >= 1.0 {
                        self.park();
                    }
                } else {
                    self.quiet = 0.0;
                }
            }
            self.clear_starts();
        }
        let ph = self.phase(n.saturating_sub(1));
        self.clock.advance(n);
        self.blocks = (self.blocks + 1) % (1 << 24);
        self.tel[tel::SAMPLE_RATE] = self.sr;
        self.tel[tel::TEMPO] = self.clock.tempo() as f32;
        self.tel[tel::PLAYING] = if self.clock.playing() { 1.0 } else { 0.0 };
        self.tel[tel::PHASE_L] = ph;
        self.tel[tel::PHASE_R] = ph;
        self.tel[tel::MOD_L] = 2.0 * self.level - 1.0;
        self.tel[tel::MOD_R] = self.tel[tel::MOD_L];
        self.tel[tel::IN_PEAK] = peak_db(in_peak);
        self.tel[tel::OUT_PEAK] = peak_db(peak_of(&l[..n], &r[..n]));
        self.tel[tel::BLOCKS] = self.blocks as f32;
        self.tel[T_LEVEL] = self.level;
    }

    pub fn telemetry(&self, out: &mut [f32; 64]) {
        out[..16].copy_from_slice(&self.tel);
    }
}

#[cfg(test)]
#[path = "fluctus_tests.rs"]
mod tests;
