//! **Made clips' generators** (round 46, ADR 0180): a riser (and its mirror, the downlifter)
//! rendered offline from a window of a source — the pitch rising along a curve, a low-pass
//! opening, reverb and delay growing, the stereo widening, the level rising, a hard cut at
//! the end with an optional silence before it.
//!
//! Pure and deterministic (`crate::math` only), allocating, never on the audio thread: the
//! engine's `MakeService` calls [`render`] on its worker. At its null (0 st, the filter open,
//! no space, width 1, 0 dB, no silence) a riser is the source window — looped where it is
//! shorter than the riser — to the bit, but for the cut's last [`CUT_RAMP_S`].
//!
//! - **Tape** reads the source at the ratio `2^(c(x)·st/12)` through `stretch`'s Repitch (a
//!   band-limited windowed sinc): the pitch is the speed, every partial and formant moves.
//! - **Voice** keeps the formants and the timing: `psola`'s offline renderer over the window
//!   with the same ratio curve (one voice or line).

use crate::math;

#[cfg(test)]
#[path = "riser_tests.rs"]
mod tests;

/// The cut's ramp to zero, so the hard cut does not click.
pub const CUT_RAMP_S: f64 = 0.0005;
/// The crossfade at each wrap of a looped source window.
pub const LOOP_XFADE_S: f64 = 0.010;
/// The widest rise, semitones either way (two octaves, as stretch's).
pub const MAX_SEMITONES: f32 = 24.0;
/// A cutoff at or above this is "open": the filter is not run.
pub const OPEN_HZ: f32 = 20_000.0;
/// The Tape map's breakpoints are this many frames apart (soft points of a smooth curve).
const MAP_STEP: usize = 64;

/// How the pitch moves.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Voice {
    /// Pitch and speed together (the classic riser).
    #[default]
    Tape,
    /// The formants and the timing kept (a sung line).
    Formants,
}

/// A riser's settings (a downlifter is one with `fall`).
#[derive(Clone, Debug, PartialEq)]
pub struct Riser {
    /// The rise at the end, semitones (a fall's depth when `fall`).
    pub semitones: f32,
    /// The curve: 0 linear; above 0 later (slow start, fast end); below 0 earlier.
    pub tension: f32,
    pub voice: Voice,
    /// The low-pass's cutoff at the start and at the end, Hz ([`OPEN_HZ`]: open).
    pub filter_from_hz: f32,
    pub filter_to_hz: f32,
    /// 0 … 0.9.
    pub resonance: f32,
    /// The reverb's wet level at the end (0 … 1), from 0 along the curve.
    pub reverb: f32,
    /// The ping-pong delay's wet level at the end (0 … 1), from 0 along the curve.
    pub delay: f32,
    /// The delay's time, beats.
    pub delay_beats: f64,
    /// The delay's feedback, 0 … 0.9.
    pub feedback: f32,
    /// The stereo width at the end (1: as the source; 2: the side doubled).
    pub width: f32,
    /// The level at the start, dB (0 at the end).
    pub level_from_db: f32,
    /// Beats of silence before the cut; the rise ends where the sound stops.
    pub silence_beats: f64,
    /// The mirror: the pitch falls, the filter closes, the space fades out, the level falls.
    pub fall: bool,
}

impl Riser {
    /// The null: the source window, looped, cut at the end.
    pub fn null() -> Self {
        Riser {
            semitones: 0.0,
            tension: 0.0,
            voice: Voice::Tape,
            filter_from_hz: OPEN_HZ,
            filter_to_hz: OPEN_HZ,
            resonance: 0.0,
            reverb: 0.0,
            delay: 0.0,
            delay_beats: 0.5,
            feedback: 0.45,
            width: 1.0,
            level_from_db: 0.0,
            silence_beats: 0.0,
            fall: false,
        }
    }
}

/// The curve at `x` (0 … 1): `x^(1+2k)` for `k ≥ 0`, its mirror `1 − (1−x)^(1−2k)` below.
pub fn curve(x: f64, tension: f32) -> f64 {
    let x = x.clamp(0.0, 1.0);
    let k = f64::from(tension.clamp(-1.0, 1.0));
    if k >= 0.0 {
        math::powf(x, 1.0 + 2.0 * k)
    } else {
        1.0 - math::powf(1.0 - x, 1.0 - 2.0 * k)
    }
}

/// The source window repeated to at least `need` frames, a [`LOOP_XFADE_S`] linear (equal
/// gain) crossfade at each wrap — a loop joins a signal to itself, correlated, where equal
/// power would swell by up to 3 dB; the window itself, untouched, while it is long enough.
pub fn looped(window: &[f32], need: usize, rate: f32) -> Vec<f32> {
    let n = window.len();
    if n == 0 {
        return vec![0.0; need];
    }
    if n >= need {
        return window.to_vec();
    }
    let xf = ((LOOP_XFADE_S * f64::from(rate)) as usize).min(n / 4);
    let period = n - xf;
    let mut out = Vec::with_capacity(need);
    out.extend_from_slice(&window[..period]);
    let mut k = 0usize;
    while out.len() < need {
        let v = if k < xf {
            let u = ((k as f64 + 0.5) / xf as f64) as f32;
            window[n - xf + k] * (1.0 - u) + window[k] * u
        } else {
            window[k]
        };
        out.push(v);
        k += 1;
        if k == period {
            k = 0;
        }
    }
    out
}

/// Render `riser` over `window` (one or two channels at `rate`, the source's stretch the
/// riser reads) into `len` frames, `beat` frames a beat. Two channels out, always.
pub fn render(window: &[&[f32]], rate: f32, riser: &Riser, len: usize, beat: f64) -> [Vec<f32>; 2] {
    let silence = ((riser.silence_beats.max(0.0) * beat).round() as usize).min(len);
    let sound = len - silence;
    let sign = if riser.fall { -1.0 } else { 1.0 };
    let st = f64::from(riser.semitones.clamp(-MAX_SEMITONES, MAX_SEMITONES)) * sign;
    let shape: Vec<f64> = (0..sound)
        .map(|t| {
            curve(
                t as f64 / sound.max(2).saturating_sub(1).max(1) as f64,
                riser.tension,
            )
        })
        .collect();
    // How far along the change is at `t`: a riser grows with the curve; a fall's space,
    // width and level fade as it falls.
    let grow = |t: usize| shape[t];
    let fade = |t: usize| if riser.fall { 1.0 - shape[t] } else { shape[t] };
    let mut chans: Vec<Vec<f32>> = read(window, rate, riser.voice, st, &shape);
    for c in &mut chans {
        c.resize(sound, 0.0);
    }
    let (mut l, mut r) = match chans.len() {
        0 => (vec![0.0; sound], vec![0.0; sound]),
        1 => {
            let m = chans.remove(0);
            (m.clone(), m)
        }
        _ => {
            let r = chans.remove(1);
            (chans.remove(0), r)
        }
    };
    // The filter, its cutoff glided in log frequency along the curve.
    let (f0, f1) = if riser.fall {
        (riser.filter_to_hz, riser.filter_from_hz)
    } else {
        (riser.filter_from_hz, riser.filter_to_hz)
    };
    if f0 < OPEN_HZ || f1 < OPEN_HZ {
        let (a, b) = (
            math::ln(f64::from(f0.max(20.0))),
            math::ln(f64::from(f1.max(20.0))),
        );
        let mut fl = crate::filter::Svf::new(rate);
        let mut fr = crate::filter::Svf::new(rate);
        let res = riser.resonance.clamp(0.0, 0.9);
        for t in 0..sound {
            let hz = math::exp(a + (b - a) * grow(t)) as f32;
            fl.set(hz, res);
            fr.set(hz, res);
            l[t] = fl.process(l[t]);
            r[t] = fr.process(r[t]);
        }
    }
    // The space, from nothing along the curve (a fall's from its full level to nothing).
    if riser.reverb > 0.0 {
        let mut wl = l.clone();
        let mut wr = r.clone();
        let mut rev = crate::reverb::Reverb::new(rate);
        rev.set(&crate::reverb::ReverbSettings {
            size: 0.85,
            damping: 0.35,
            width: 1.0,
            predelay_ms: 20.0,
            mix: 1.0,
        });
        rev.process(&mut wl, &mut wr);
        let amt = riser.reverb.clamp(0.0, 1.0);
        for t in 0..sound {
            let a = amt * fade(t) as f32;
            // The dry gives way as the space grows (half of it at a full wet), so the
            // riser rises in space, not in clipping.
            l[t] = l[t] * (1.0 - 0.5 * a) + wl[t] * a;
            r[t] = r[t] * (1.0 - 0.5 * a) + wr[t] * a;
        }
    }
    if riser.delay > 0.0 {
        let d = ((riser.delay_beats.max(1.0 / 64.0) * beat).round() as usize).max(1);
        let fb = riser.feedback.clamp(0.0, 0.9);
        let amt = riser.delay.clamp(0.0, 1.0);
        // A ping-pong line: the sum enters left, each repeat crosses sides.
        let (mut bl, mut br) = (vec![0.0f32; d], vec![0.0f32; d]);
        let (mut tl, mut tr) = (0.0f32, 0.0f32);
        let tone = 1.0 - math::exp(-std::f32::consts::TAU * 5_000.0 / rate);
        for t in 0..sound {
            let i = t % d;
            let (ol, or) = (bl[i], br[i]);
            tl += (ol - tl) * tone;
            tr += (or - tr) * tone;
            let input = 0.5 * (l[t] + r[t]);
            bl[i] = input + tr * fb;
            br[i] = tl * fb;
            let a = amt * fade(t) as f32;
            l[t] = l[t] * (1.0 - 0.3 * a) + tl * a;
            r[t] = r[t] * (1.0 - 0.3 * a) + tr * a;
        }
    }
    // The width, by mid and side.
    if (riser.width - 1.0).abs() > 1e-6 {
        let w1 = riser.width.clamp(0.0, 2.0);
        for t in 0..sound {
            let w = 1.0 + (w1 - 1.0) * fade(t) as f32;
            let m = 0.5 * (l[t] + r[t]);
            let s = 0.5 * (l[t] - r[t]) * w;
            l[t] = m + s;
            r[t] = m - s;
        }
    }
    // The level: from `level_from_db` up to 0 dB (a fall: down to it).
    if riser.level_from_db != 0.0 {
        for t in 0..sound {
            let db = riser.level_from_db * (1.0 - fade(t) as f32);
            let g = math::db_to_gain(db);
            l[t] *= g;
            r[t] *= g;
        }
    }
    // The cut: a short ramp so it does not click, then silence, zero to the bit.
    let ramp = ((CUT_RAMP_S * f64::from(rate)).round() as usize).min(sound);
    for k in 0..ramp {
        let t = sound - ramp + k;
        let g = (ramp - k) as f32 / (ramp + 1) as f32;
        l[t] *= g;
        r[t] *= g;
    }
    l.resize(len, 0.0);
    r.resize(len, 0.0);
    [l, r]
}

/// The source read along the pitch curve, `shape.len()` frames: `st` semitones at the end.
pub(crate) fn read(
    window: &[&[f32]],
    rate: f32,
    voice: Voice,
    st: f64,
    shape: &[f64],
) -> Vec<Vec<f32>> {
    let len = shape.len();
    let ratio = |c: f64| math::exp2(c * st / 12.0);
    match voice {
        Voice::Tape => {
            // Where each output frame reads: the integral of the ratio.
            let mut pos = Vec::with_capacity(len + 1);
            let mut s = 0.0f64;
            for &c in shape {
                pos.push(s);
                s += ratio(c);
            }
            pos.push(s);
            let need = s.ceil() as usize + 64;
            // A read that stays inside the window takes it untouched (zeros past its end for
            // the reader's taps); only one that passes its end loops it.
            let reads = s.ceil() as usize;
            let looped: Vec<Vec<f32>> = window
                .iter()
                .map(|w| {
                    if reads <= w.len() {
                        let mut v = w.to_vec();
                        v.resize(need.max(w.len()), 0.0);
                        v
                    } else {
                        looped(w, need, rate)
                    }
                })
                .collect();
            if st == 0.0 {
                return looped
                    .into_iter()
                    .map(|mut c| {
                        c.resize(len, 0.0);
                        c
                    })
                    .collect();
            }
            let mut pts = Vec::new();
            let mut t = 0usize;
            while t < len {
                pts.push((t as f64, pos[t]));
                t += MAP_STEP;
            }
            pts.push((len as f64, pos[len]));
            let soft = vec![true; pts.len()];
            let Some(map) = crate::stretch::Map::with_soft(pts, soft) else {
                return vec![vec![0.0; len]; window.len()];
            };
            let refs: Vec<&[f32]> = looped.iter().map(|c| c.as_slice()).collect();
            let req = crate::stretch::Request {
                mode: crate::stretch::Mode::Repitch,
                map: &map,
                len,
                semitones: 0.0,
                formants: false,
                onsets: &[],
                pitch: None,
                tail: crate::stretch::Tail::Fade,
                origin: 0,
            };
            crate::stretch::render(&refs, rate, &req)
        }
        Voice::Formants => {
            let looped: Vec<Vec<f32>> = window.iter().map(|w| looped(w, len, rate)).collect();
            if st == 0.0 || looped.is_empty() {
                return looped;
            }
            let n = looped[0].len();
            let mono: Vec<f32> = (0..n)
                .map(|i| looped.iter().map(|c| c[i]).sum::<f32>() / looped.len() as f32)
                .collect();
            let analysis = crate::pitch::analyse(&mono, rate);
            let ratio_at = |t: f64| {
                let i = (t.max(0.0) as usize).min(len.saturating_sub(1));
                ratio(shape.get(i).copied().unwrap_or(0.0)) as f32
            };
            let formant = |_: f64| 0.0f32;
            let plan = crate::psola::Plan {
                ratio: &ratio_at,
                formant: &formant,
                time: crate::psola::TimeMap::identity(),
                len,
            };
            let refs: Vec<&[f32]> = looped.iter().map(|c| c.as_slice()).collect();
            crate::psola::render(&refs, &analysis, &plan)
        }
    }
}
