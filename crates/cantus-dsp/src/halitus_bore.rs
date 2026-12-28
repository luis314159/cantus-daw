//! What a note needs before it sounds, built once per process off the audio thread and
//! shared (plan §2's "build time" column, done at load from the generated data):
//!
//! - each note's modes, voiced (`Voice.voiced`) and given the first-register balance, v25's
//!   per-instrument constants ([`data::VOICE_TOP`], [`data::FIRST_DB`]);
//! - each note's radiation per dynamic — the stored H with the dynamic's static tilt and its
//!   calibration curve, inverse-transformed, its last quarter tapered and normalised as
//!   `tilt_filter` does — as an Aula kernel;
//! - the breath's zero-phase smoothing of the attack and of the release per dynamic class
//!   (`sosfiltfilt` at 30 and 8 Hz on the reference's curves), on the control grid.

use super::data::{self, NFIR};
use super::noise::Biquad;
use super::player::{rise, FS_CTRL};
use super::{tuning, EqCurve, Instrument, NoteData, SR, SR_LOOP, TICK};
use crate::aula_kernel::{Format, Kernel, Layout};
use crate::math;
use std::sync::{Arc, OnceLock};

/// The radiation's stored responses (`halitus_rad.bin`): per note H on NFIR/2 + 1 bins at
/// 48 kHz, and the normaliser max|irfft(H)|.
static RAD: &[u8] = include_bytes!("halitus_rad.bin");

/// One stored H: (instrument, midi, normaliser, the bins as f32 pairs).
fn rad_entry(inst: Instrument, midi: u8) -> Option<(f64, &'static [u8])> {
    if RAD.len() < 12 || &RAD[..4] != b"CALR" {
        return None;
    }
    let count = u32::from_le_bytes(RAD[8..12].try_into().ok()?) as usize;
    let mut at = 12;
    for _ in 0..count {
        let i = RAD[at];
        let m = RAD[at + 1];
        let bins = u32::from_le_bytes(RAD[at + 4..at + 8].try_into().ok()?) as usize;
        let norm = f64::from_le_bytes(RAD[at + 8..at + 16].try_into().ok()?);
        let body = &RAD[at + 16..at + 16 + bins * 8];
        if i as usize == inst.index() && m == midi {
            return Some((norm, body));
        }
        at += 16 + bins * 8;
    }
    None
}

/// The stored H of a note as complex pairs.
pub fn rad_h(inst: Instrument, midi: u8) -> Option<(f64, Vec<(f64, f64)>)> {
    let (norm, body) = rad_entry(inst, midi)?;
    let h = body
        .chunks_exact(8)
        .map(|c| {
            let re = f32::from_le_bytes(c[..4].try_into().unwrap()) as f64;
            let im = f32::from_le_bytes(c[4..].try_into().unwrap()) as f64;
            (re, im)
        })
        .collect();
    Some((norm, h))
}

/// An in-place radix-2 complex FFT, `f64` (sign −1 forward, +1 inverse; unscaled).
pub fn fft(re: &mut [f64], im: &mut [f64], inverse: bool) {
    let n = re.len();
    assert!(n.is_power_of_two() && im.len() == n);
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if j > i {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let sign = if inverse { 1.0 } else { -1.0 };
    let mut len = 2;
    while len <= n {
        let half = len / 2;
        for k in 0..half {
            let a = sign * std::f64::consts::TAU * k as f64 / len as f64;
            let (s, c) = math::sin_cos(a);
            let mut i = k;
            while i < n {
                let j = i + half;
                let tr = re[j] * c - im[j] * s;
                let ti = re[j] * s + im[j] * c;
                re[j] = re[i] - tr;
                im[j] = im[i] - ti;
                re[i] += tr;
                im[i] += ti;
                i += len;
            }
        }
        len *= 2;
    }
}

/// numpy's `irfft(H, n)` for H of n/2 + 1 bins (the DC's and Nyquist's imaginary parts
/// ignored).
pub fn irfft(h: &[(f64, f64)], n: usize) -> Vec<f64> {
    let mut re = vec![0.0; n];
    let mut im = vec![0.0; n];
    for k in 0..=n / 2 {
        let (r, i) = h[k];
        re[k] = r;
        im[k] = if k == 0 || k == n / 2 { 0.0 } else { i };
        if k > 0 && k < n / 2 {
            re[n - k] = r;
            im[n - k] = -i;
        }
    }
    fft(&mut re, &mut im, true);
    re.iter().map(|v| v / n as f64).collect()
}

/// A calibration curve at f (numpy's `interp` in log2 frequency, held beyond its ends).
pub fn eq_db(eq: &EqCurve, f: f64) -> f64 {
    let x = math::log2(f.max(20.0));
    let fc = eq.fc;
    let lx = |i: usize| math::log2(fc[i]);
    if x <= lx(0) {
        return eq.db[0];
    }
    let last = fc.len() - 1;
    if x >= lx(last) {
        return eq.db[last];
    }
    for i in 0..last {
        let (a, b) = (lx(i), lx(i + 1));
        if x <= b {
            return eq.db[i] + (eq.db[i + 1] - eq.db[i]) * (x - a) / (b - a);
        }
    }
    eq.db[last]
}

/// v48-v51: a note's calibration when its instrument has curves per register: the register's
/// curve (the low and the high blended by where the note sits between them) on the partials, the
/// whole range's between them, the air there raised by `air_db` (`modal_sax.tilt_filter`'s split).
#[derive(Clone, Copy, Debug)]
pub struct EqRegister<'a> {
    pub low: &'a EqCurve,
    pub high: &'a EqCurve,
    /// The high curve's share.
    pub w: f64,
    pub air_db: f64,
}

impl EqRegister<'_> {
    /// The note's place between the span's ends.
    pub fn of<'a>(
        low: &'a EqCurve,
        high: &'a EqCurve,
        span: (f64, f64),
        midi: u8,
        air_db: f64,
    ) -> EqRegister<'a> {
        let w = ((midi as f64 - span.0) / (span.1 - span.0)).clamp(0.0, 1.0);
        EqRegister {
            low,
            high,
            w,
            air_db,
        }
    }

    fn db(&self, f: f64) -> f64 {
        (1.0 - self.w) * eq_db(self.low, f) + self.w * eq_db(self.high, f)
    }
}

/// v50: 1 at each partial k f0, a Gaussian of [`data::PARTIAL_LOBE`] f0 around it, 0 between
/// (`modal_sax.partial_comb`; the partials past the nearest one on each side add under 1e-21).
pub fn partial_comb(f: f64, f0: f64) -> f64 {
    let kn = (f / f0).round().max(1.0);
    let mut c = 0.0;
    for k in [kn - 1.0, kn, kn + 1.0] {
        if k >= 1.0 {
            let d = (f - k * f0) / (data::PARTIAL_LOBE * f0);
            c += math::exp(-0.5 * d * d);
        }
    }
    c.clamp(0.0, 1.0)
}

/// v56: the air's own curve at `f` (dB at [`data::AIR_BANDS`], held beyond them, straight between
/// in log frequency: `np.interp` over log2 f, f no lower than 20 Hz, as `modal_sax.tilt_filter`).
fn air_curve_db(a: &[f64; 3], f: f64) -> f64 {
    let x = math::log2(f.max(20.0));
    let b = data::AIR_BANDS;
    if x <= math::log2(b[0]) {
        return a[0];
    }
    for i in 0..2 {
        let (lo, hi) = (math::log2(b[i]), math::log2(b[i + 1]));
        if x <= hi {
            return a[i] + (a[i + 1] - a[i]) * (x - lo) / (hi - lo);
        }
    }
    a[2]
}

/// `tilt_filter(v, s, eq, air)`: the radiation with a tilt of `s` dB an octave above the note
/// (flat above [`data::TILT_TOP`]) and the calibration curve, as an FIR at 48 kHz; with `reg`
/// (v50) the curve per register on the partials and the air at the partials' level; with `air`
/// (v56) the air's own curve, between the partials only.
pub fn tilt_filter(
    inst: Instrument,
    note: &NoteData,
    s: f64,
    eq: Option<&EqCurve>,
    reg: Option<EqRegister>,
    air: Option<&[f64; 3]>,
) -> Vec<f64> {
    let (norm, h) = rad_h(inst, note.midi).expect("every note has its radiation");
    let top = data::TILT_TOP.max(note.f);
    // v61: partial k's own lobe moved per note (`HTRIM`), the dB at this note
    let trims: Vec<(f64, f64)> = data::HTRIM[inst.index()]
        .iter()
        .map(|&(k, pts)| (k as f64, interp(note.midi as f64, pts)))
        .filter(|&(_, d)| d != 0.0)
        .collect();
    let g: Vec<(f64, f64)> = h
        .iter()
        .enumerate()
        .map(|(k, &(re, im))| {
            let fr = if k == 0 {
                1.0
            } else {
                k as f64 * SR / NFIR as f64
            };
            let mut db = s * math::log2(fr.clamp(note.f, top) / note.f);
            if let Some(e) = eq {
                let f = k as f64 * SR / NFIR as f64;
                let whole = eq_db(e, f);
                db += whole;
                if let Some(r) = &reg {
                    let comb = partial_comb(f, note.f);
                    db += comb * (r.db(f) - whole);
                    db += (1.0 - comb) * r.air_db;
                }
            }
            if let Some(ac) = air {
                let f = k as f64 * SR / NFIR as f64;
                db += (1.0 - partial_comb(f, note.f)) * air_curve_db(ac, f);
            }
            for &(kk, d) in &trims {
                let f = k as f64 * SR / NFIR as f64;
                let x = (f - kk * note.f) / (data::PARTIAL_LOBE * note.f);
                db += d * math::exp(-0.5 * x * x);
            }
            let a = math::powf(10.0, db / 20.0);
            (re * a, im * a)
        })
        .collect();
    let mut ir = irfft(&g, NFIR);
    let tail = NFIR / 4;
    for (i, v) in ir[NFIR - tail..].iter_mut().enumerate() {
        *v *= 0.5 + 0.5 * math::cos(std::f64::consts::PI * i as f64 / tail as f64);
    }
    for v in &mut ir {
        *v /= norm;
    }
    ir
}

/// The modes as the loop plays them: `Voice.voiced(voicing, top)` and the first register's
/// balance (v25's constants).
pub fn modes(inst: Instrument, note: &NoteData) -> (Vec<f64>, Vec<f64>) {
    let top = data::VOICE_TOP[inst.index()];
    let mut w = note.w.to_vec();
    let i0 = note.i_note as usize;
    let w0 = w[i0];
    let h = data::VOICING;
    for wj in w.iter_mut().skip(i0 + 1) {
        let tgt = if note.register > 1 {
            w0 * (*wj / w0 * 2.0).round_ties_even() / 2.0
        } else {
            w0 * (*wj / w0).round_ties_even()
        };
        if *wj / (2.0 * std::f64::consts::PI) < top {
            *wj += h * (tgt - *wj);
        }
    }
    let mut c = note.c.to_vec();
    let fdb = data::FIRST_DB[inst.index()];
    if fdb != 0.0 && note.register == 1 {
        c[i0] *= math::powf(10.0, fdb / 20.0);
    }
    (w, c)
}

/// One note, ready to sound.
#[derive(Debug)]
pub struct NoteTable {
    pub data: &'static NoteData,
    /// The voiced modes and the balanced weights.
    pub w: Vec<f64>,
    pub c: Vec<f64>,
    /// The radiation per dynamic (pp … ff).
    pub kernels: [Arc<Kernel>; 5],
    /// Per dynamic: the modes' scale, the mouth pressure's scale, the level (dB), the held
    /// note's level there (dB re full scale, v23's leak is relative to it) and its
    /// power-weighted octave (v24's colour wander turns about it), as the tuning found them
    /// ([`tuning`]).
    pub tune: [[f64; 5]; 5],
}

/// The breath's smoothing on the control grid.
#[derive(Debug, Default)]
pub struct Breath {
    a30: Vec<f64>,
    a8: Vec<f64>,
    /// The release per dynamic class (soft, mid, loud).
    r30: [Vec<f64>; 3],
    r8: [Vec<f64>; 3],
    /// v18's accent per instrument: the attack's breath times its decay from the tongue's
    /// release, smoothed alike (30 Hz, 8 Hz); a note adds it times its accent's gain − 1.
    k30: [Vec<f64>; 2],
    k8: [Vec<f64>; 2],
    /// v34's settle per instrument (alto, tenor; v36) and dynamic (pp … ff): the attack's breath times its decay from the
    /// tongue's release, smoothed at 30 Hz; a note subtracts it times its share.
    s30: [[Vec<f64>; 5]; 2],
    /// v60: a dynamic's settle per note ([`data::SETTLE_NOTE`]), each note's own curve from its
    /// instrument's lowest note up; empty where the dynamic has none.
    s30n: [[Vec<Vec<f64>>; 5]; 2],
}

/// Straight between the points `(x, y)` (sorted by x), flat past the ends (the tables').
pub fn interp(x: f64, pts: &[(f64, f64)]) -> f64 {
    match pts {
        [] => 0.0,
        [only] => only.1,
        _ => {
            if x <= pts[0].0 {
                return pts[0].1;
            }
            for w in pts.windows(2) {
                if x <= w[1].0 {
                    let u = (x - w[0].0) / (w[1].0 - w[0].0);
                    return w[0].1 + (w[1].1 - w[0].1) * u;
                }
            }
            pts[pts.len() - 1].1
        }
    }
}

/// v60: the settle (the share a missing at the release, its time constant in ms) of instrument
/// `k` (alto, tenor) at dynamic `d` (pp … ff as 0 … 4) for note `midi`: [`data::SETTLE_NOTE`]'s
/// line where the dynamic has one, else [`data::SETTLE`]'s.
pub fn settle_at(k: usize, d: usize, midi: f64) -> (f64, f64) {
    let pts = data::SETTLE_NOTE[k][d];
    if pts.is_empty() {
        return data::SETTLE[k][d];
    }
    // straight between the points, flat past the ends (no allocation: a note's start reads it)
    let n = pts.len();
    if n == 1 || midi <= pts[0].0 {
        return (pts[0].1, pts[0].2);
    }
    for j in 1..n {
        let (p0, p1) = (pts[j - 1], pts[j]);
        if midi <= p1.0 {
            let u = (midi - p0.0) / (p1.0 - p0.0);
            return (p0.1 + (p1.1 - p0.1) * u, p0.2 + (p1.2 - p0.2) * u);
        }
    }
    (pts[n - 1].1, pts[n - 1].2)
}

/// `sosfiltfilt(butter(2, fc), x)` for a signal that starts at rest at `x[0]` and ends held
/// at its last value.
fn filtfilt(x: &[f64], fc: f64, fs: f64) -> Vec<f64> {
    filtfilt_with(x, || Biquad::butter(fc, fs, false))
}

/// The same with the colour law's smoothing (`Biquad::law`: v37 critically damped).
fn filtfilt_law(x: &[f64], fs: f64) -> Vec<f64> {
    filtfilt_with(x, || Biquad::law(data::LAW_HI, fs))
}

fn filtfilt_with(x: &[f64], mk: impl Fn() -> Biquad) -> Vec<f64> {
    let mut q = mk();
    q.settle(x[0]);
    let mut y: Vec<f64> = x.iter().map(|&v| q.run(v)).collect();
    let mut q = mk();
    q.settle(*y.last().unwrap_or(&0.0));
    for v in y.iter_mut().rev() {
        *v = q.run(*v);
    }
    y
}

impl Breath {
    pub fn new() -> Breath {
        // the attack: from 0.5 s before the note (rest) to 1.5 s into it (held)
        let pre = (0.5 * SR_LOOP) as usize;
        let n = pre + (1.5 * SR_LOOP) as usize;
        let x: Vec<f64> = (0..n)
            .map(|i| rise((i as f64 - pre as f64) / SR_LOOP))
            .collect();
        let take = |y: Vec<f64>| -> Vec<f64> { y[pre..].iter().step_by(TICK).copied().collect() };
        let a30 = take(filtfilt(&x, 30.0, SR_LOOP));
        let a8 = take(filtfilt_law(&x, SR_LOOP));
        // the accent's share (the reference's `accent_low`: the breath times
        // 1 + (A − 1)·e^(−t/tau) from the tongue's release; filtfilt is linear, so the note
        // adds (A − 1) times this)
        let t_rel = data::TONGUE_MS / 1000.0;
        let accent = |tau_ms: f64| {
            let tau = tau_ms.max(1e-3) / 1000.0;
            let k: Vec<f64> = x
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let s = (i as f64 - pre as f64) / SR_LOOP - t_rel;
                    v * math::exp(-s.max(0.0) / tau)
                })
                .collect();
            (
                take(filtfilt(&k, 30.0, SR_LOOP)),
                take(filtfilt_law(&k, SR_LOOP)),
            )
        };
        let (k30a, k8a) = accent(data::ACCENT_LOW[0].1);
        let (k30t, k8t) = accent(data::ACCENT_LOW[1].1);
        let settle = std::array::from_fn(|k| {
            std::array::from_fn(|d| {
                if data::SETTLE[k][d].0 == 0.0 {
                    vec![0.0]
                } else {
                    accent(data::SETTLE[k][d].1).0
                }
            })
        });
        // the release per class (v27): from 1 s before the note-off (held) to 2 s after it
        let release = |k: usize| {
            let pre = SR_LOOP as usize;
            let n = pre + (2.0 * SR_LOOP) as usize;
            let x: Vec<f64> = (0..n)
                .map(|i| release_fade(k, (i as f64 - pre as f64) / SR_LOOP))
                .collect();
            let mut r30 = take2(filtfilt(&x, 30.0, SR_LOOP), pre);
            let mut r8 = take2(filtfilt_law(&x, SR_LOOP), pre);
            // the end: the first tick past the stop where both have fallen under 1e-7
            let stop = (release_stop(k) * FS_CTRL) as usize;
            let end = (stop..r30.len())
                .find(|&i| r30[i].abs() < 1e-7 && r8[i].abs() < 1e-7)
                .unwrap_or(r30.len());
            r30.truncate(end);
            r8.truncate(end);
            (r30, r8)
        };
        let (s30, s8) = release(0);
        let (m30, m8) = release(1);
        let (l30, l8) = release(2);
        // v60: the settle per note where a dynamic has one
        let s30n = std::array::from_fn(|k| {
            std::array::from_fn(|d| {
                if data::SETTLE_NOTE[k][d].is_empty() {
                    return Vec::new();
                }
                let inst = if k == 0 {
                    Instrument::Alto
                } else {
                    Instrument::Tenor
                };
                let (lo, hi) = inst.range();
                (lo..=hi)
                    .map(|m| {
                        let (a, ms) = settle_at(k, d, m as f64);
                        if a == 0.0 {
                            vec![0.0]
                        } else {
                            accent(ms).0
                        }
                    })
                    .collect()
            })
        });
        Breath {
            a30,
            a8,
            r30: [s30, m30, l30],
            r8: [s8, m8, l8],
            k30: [k30a, k30t],
            k8: [k8a, k8t],
            s30: settle,
            s30n,
        }
    }

    /// v34's settle of instrument `k` (alto, tenor) and dynamic `d` (pp … ff as 0 … 4) at
    /// control tick `c`, for a share of 1 (v36: per instrument; v60: per note, `note` its
    /// place from the instrument's lowest, where the dynamic has a settle per note).
    pub fn settle(&self, k: usize, d: usize, c: usize, note: usize) -> f64 {
        let per = &self.s30n[k][d];
        let s = if per.is_empty() {
            &self.s30[k][d]
        } else {
            &per[note.min(per.len() - 1)]
        };
        s[c.min(s.len() - 1)]
    }

    /// The attack's smoothed breath (30 Hz, 8 Hz) at control tick `c` of the note.
    pub fn attack(&self, c: usize) -> (f64, f64) {
        let i = c.min(self.a30.len() - 1);
        (self.a30[i], self.a8[i])
    }

    /// The accent's share of the smoothed breath (30 Hz, 8 Hz) at control tick `c` of a note
    /// of instrument `inst` (its index), for an accent of gain 2 (A − 1 = 1).
    pub fn accent(&self, inst: usize, c: usize) -> (f64, f64) {
        let (k30, k8) = (&self.k30[inst], &self.k8[inst]);
        let i = c.min(k30.len() - 1);
        (k30[i], k8[i])
    }

    /// The release of dynamic class `k` (0 soft, 1 mid, 2 loud): (30 Hz, 8 Hz) at tick `c`
    /// after the note-off, and whether the breath has stopped for good.
    pub fn release(&self, k: usize, c: usize) -> (f64, f64, bool) {
        let (r30, r8) = (&self.r30[k], &self.r8[k]);
        if c >= r30.len() {
            (0.0, 0.0, true)
        } else {
            (r30[c], r8[c], false)
        }
    }

    /// The release's length in ticks, for class `k`.
    pub fn release_ticks(&self, k: usize) -> usize {
        self.r30[k].len()
    }
}

/// v27's release: the breath `s` seconds after the note-off for dynamic class `k`, the
/// class's knots ([`data::REL_BREATH`], dB) interpolated in time, cut to nothing at the last.
/// Round 30: the note-off is the stop, so the curve is read from [`data::REL_START`] on, the
/// breath re its level there (the ease before it is the player's diminuendo, inside the note).
pub fn release_fade(k: usize, s: f64) -> f64 {
    if s < 0.0 {
        return 1.0;
    }
    let kn = data::REL_BREATH[k];
    let s0 = data::REL_START[k];
    if s + s0 >= kn[kn.len() - 1].1 {
        return 0.0;
    }
    math::powf(10.0, (knots_db(kn, s + s0) - knots_db(kn, s0)) / 20.0)
}

/// The knots' dB at `s` (straight between them).
fn knots_db(kn: &[(f64, f64)], s: f64) -> f64 {
    let j = kn
        .iter()
        .position(|q| q.1 > s)
        .unwrap_or(kn.len() - 1)
        .max(1);
    let (a, b) = (kn[j - 1], kn[j]);
    a.0 + (b.0 - a.0) * (s - a.1) / (b.1 - a.1)
}

/// When class `k`'s breath stops (its last knot, -70 dB), s after the note-off.
pub fn release_stop(k: usize) -> f64 {
    let kn = data::REL_BREATH[k];
    kn[kn.len() - 1].1 - data::REL_START[k]
}

fn take2(y: Vec<f64>, pre: usize) -> Vec<f64> {
    y[pre..].iter().step_by(TICK).copied().collect()
}

/// An instrument's notes.
#[derive(Debug)]
pub struct InstTable {
    pub inst: Instrument,
    pub notes: Vec<NoteTable>,
}

impl InstTable {
    pub fn note(&self, midi: u8) -> &NoteTable {
        let lo = self.inst.range().0;
        &self.notes[(midi.saturating_sub(lo) as usize).min(self.notes.len() - 1)]
    }
}

/// Everything: both instruments and the breath.
#[derive(Debug)]
pub struct Tables {
    pub insts: [InstTable; 2],
    pub breath: Breath,
}

impl Tables {
    pub fn inst(&self, inst: Instrument) -> &InstTable {
        &self.insts[inst.index()]
    }
}

/// The FIR capacity every kernel is made for.
pub fn layout() -> Layout {
    Layout::for_taps(NFIR)
}

fn build_inst(inst: Instrument) -> InstTable {
    let (eqs, lows, highs, span) = match inst {
        Instrument::Alto => (
            &data::ALTO_EQ,
            &data::ALTO_EQ_LOW,
            &data::ALTO_EQ_HIGH,
            data::ALTO_EQ_SPAN,
        ),
        Instrument::Tenor => (
            &data::TENOR_EQ,
            &data::TENOR_EQ_LOW,
            &data::TENOR_EQ_HIGH,
            data::TENOR_EQ_SPAN,
        ),
    };
    let cap = layout();
    let notes = inst
        .notes()
        .iter()
        .enumerate()
        .map(|(i, nd)| {
            let (w, c) = modes(inst, nd);
            let kernels = std::array::from_fn(|d| {
                let reg = match span {
                    Some(sp) if data::EQ_PARTIALS => Some(EqRegister::of(
                        &lows[d],
                        &highs[d],
                        sp,
                        nd.midi,
                        inst.terms(nd.midi, d).air_db,
                    )),
                    _ => None,
                };
                let air = data::AIR_SHAPE[inst.index()][d].as_ref();
                let ir = tilt_filter(inst, nd, data::TILT[d], Some(&eqs[d]), reg, air);
                let f: Vec<f32> = ir.iter().map(|&v| v as f32).collect();
                Arc::new(Kernel::new(Format::Mono, &[f], cap))
            });
            NoteTable {
                data: nd,
                w,
                c,
                kernels,
                tune: tuning::entry(inst, i),
            }
        })
        .collect();
    InstTable { inst, notes }
}

/// The tables, built on first use (off the audio thread: a unit's constructor asks for
/// them).
pub fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| Tables {
        insts: [build_inst(Instrument::Alto), build_inst(Instrument::Tenor)],
        breath: Breath::new(),
    })
}
