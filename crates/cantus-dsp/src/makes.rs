//! **The made clips' other generators** (round 46, ADR 0180 §6), beside [`crate::riser`]:
//! the reverse swell (the reverb's tail before the note, the note dry), the reverse, the
//! tape stop and the stutter / gate build. Pure and deterministic (`crate::math` only),
//! allocating, never on the audio thread; each returns two channels.

use crate::math;
use crate::riser::{curve, looped, Voice};

#[cfg(test)]
#[path = "makes_tests.rs"]
mod tests;

/// The reverse swell: the window reversed through a reverb, the tail reversed again so it
/// rises into the note's onset, then the note itself, dry.
#[derive(Clone, Debug, PartialEq)]
pub struct Swell {
    /// The swell's length before the note, beats.
    pub beats: f64,
    /// The reverb's size and damping (0 … 1).
    pub size: f32,
    pub damping: f32,
    /// The swell's level, dB.
    pub level_db: f32,
    /// The note after the swell (dry); off: the swell alone.
    pub with_note: bool,
}

/// The tape stop: the window played as it is, then over its last `beats` the speed (and the
/// pitch with it) falls along the curve to `depth` semitones, where it stops.
#[derive(Clone, Debug, PartialEq)]
pub struct TapeStop {
    pub beats: f64,
    /// The pitch at the stop, semitones (below 0).
    pub depth: f32,
    /// The fall's curve (as the riser's: 0 linear, above 0 later).
    pub tension: f32,
}

/// The stutter / gate build: the window's first slice repeated on a grid whose step halves
/// `steps − 1` times over the length (¼ → ⅛ → …), each repeat gated to `gate` of its step.
#[derive(Clone, Debug, PartialEq)]
pub struct Stutter {
    /// The first step, beats.
    pub start_beats: f64,
    /// How many rates (each half the one before), at least 1.
    pub steps: u8,
    /// The share of a step a repeat sounds, 0.05 … 1 (silence, to the bit, after it).
    pub gate: f32,
    /// The level at the start, dB (0 at the end); 0 leaves every repeat as the slice.
    pub level_from_db: f32,
}

fn stereo(window: &[&[f32]], n: usize) -> (Vec<f32>, Vec<f32>) {
    let get = |c: usize| -> Vec<f32> {
        let src = window.get(c).or_else(|| window.first());
        let mut v: Vec<f32> = src.map(|s| s.to_vec()).unwrap_or_default();
        v.resize(n, 0.0);
        v
    };
    (get(0), get(1))
}

fn window_len(window: &[&[f32]]) -> usize {
    window.first().map_or(0, |w| w.len())
}

/// The reverse: the window backwards, sample for sample.
pub fn reverse(window: &[&[f32]]) -> [Vec<f32>; 2] {
    let n = window_len(window);
    let (mut l, mut r) = stereo(window, n);
    l.reverse();
    r.reverse();
    [l, r]
}

/// The swell's length in frames at `beat` frames a beat.
pub fn swell_frames(s: &Swell, beat: f64) -> usize {
    (s.beats.max(0.0) * beat).round() as usize
}

/// The reverse swell: `swell_frames` of rising tail, then (with the note) the window dry.
pub fn swell(window: &[&[f32]], rate: f32, s: &Swell, beat: f64) -> [Vec<f32>; 2] {
    let n = window_len(window);
    let pre = swell_frames(s, beat);
    let (dl, dr) = stereo(window, n);
    // Backwards through the reverb, fully wet, with room for its tail.
    let mut wl: Vec<f32> = dl.iter().rev().copied().collect();
    let mut wr: Vec<f32> = dr.iter().rev().copied().collect();
    wl.resize(n + pre, 0.0);
    wr.resize(n + pre, 0.0);
    let mut rev = crate::reverb::Reverb::new(rate);
    rev.set(&crate::reverb::ReverbSettings {
        size: s.size.clamp(0.0, 1.0),
        damping: s.damping.clamp(0.0, 1.0),
        width: 1.0,
        predelay_ms: 0.0,
        mix: 1.0,
    });
    rev.process(&mut wl, &mut wr);
    // The tail past the reversed note, forwards again: it rises into the onset.
    let g = math::db_to_gain(s.level_db);
    let tail = |w: &[f32]| -> Vec<f32> { (0..pre).map(|k| w[n + pre - 1 - k] * g).collect() };
    let (mut l, mut r) = (tail(&wl), tail(&wr));
    // A short fade-in so the swell starts from nothing.
    let fade = ((0.005 * f64::from(rate)) as usize).min(pre);
    for k in 0..fade {
        let f = k as f32 / fade as f32;
        l[k] *= f;
        r[k] *= f;
    }
    if s.with_note {
        l.extend_from_slice(&dl);
        r.extend_from_slice(&dr);
    }
    [l, r]
}

/// The tape stop over `len` frames (the window looped where it is shorter): as it is until
/// the last `beats`, then the fall, then the clip ends.
pub fn tape_stop(
    window: &[&[f32]],
    rate: f32,
    t: &TapeStop,
    len: usize,
    beat: f64,
) -> [Vec<f32>; 2] {
    let stop = ((t.beats.max(0.0) * beat).round() as usize).min(len);
    let at = len - stop;
    let shape: Vec<f64> = (0..len)
        .map(|i| {
            if i < at || stop < 2 {
                0.0
            } else {
                curve((i - at) as f64 / (stop - 1) as f64, t.tension)
            }
        })
        .collect();
    let depth = f64::from(t.depth.clamp(-60.0, 0.0));
    let mut chans = crate::riser::read(window, rate, Voice::Tape, depth, &shape);
    for c in &mut chans {
        c.resize(len, 0.0);
    }
    let r = chans.get(1).cloned().unwrap_or_else(|| chans[0].clone());
    let l = chans.swap_remove(0);
    [l, r]
}

/// The steps of a stutter over `len` frames: each `(from, to, step)` in frames.
pub fn stutter_grid(s: &Stutter, len: usize, beat: f64) -> Vec<(usize, usize, usize)> {
    let steps = usize::from(s.steps.max(1));
    let mut out = Vec::new();
    for k in 0..steps {
        let from = len * k / steps;
        let to = len * (k + 1) / steps;
        let step = ((s.start_beats.max(1.0 / 64.0) * beat) / f64::from(1u32 << k.min(16))).round()
            as usize;
        out.push((from, to, step.max(1)));
    }
    out
}

/// The stutter build over `len` frames.
pub fn stutter(window: &[&[f32]], s: &Stutter, len: usize, beat: f64) -> [Vec<f32>; 2] {
    let n = window_len(window);
    let (sl, sr) = stereo(window, n);
    let (mut l, mut r) = (vec![0.0f32; len], vec![0.0f32; len]);
    let gate = s.gate.clamp(0.05, 1.0);
    for (from, to, step) in stutter_grid(s, len, beat) {
        let sound = ((step as f32 * gate).round() as usize)
            .clamp(1, step)
            .min(n);
        let mut at = from;
        while at < to {
            let n = sound.min(to - at);
            l[at..at + n].copy_from_slice(&sl[..n]);
            r[at..at + n].copy_from_slice(&sr[..n]);
            at += step;
        }
    }
    if s.level_from_db != 0.0 {
        for t in 0..len {
            let db = s.level_from_db * (1.0 - t as f32 / len.max(1) as f32);
            let g = math::db_to_gain(db);
            l[t] *= g;
            r[t] *= g;
        }
    }
    [l, r]
}

/// The window looped to `len` (a stutter or tape stop reads past a short source).
pub fn fill(window: &[f32], len: usize, rate: f32) -> Vec<f32> {
    looped(window, len, rate)
}
