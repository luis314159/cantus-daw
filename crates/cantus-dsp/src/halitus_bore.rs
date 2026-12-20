//! What a note needs before it sounds, built once per process off the audio thread and
//! shared (plan §2's "build time" column, done at load from the generated data):
//!
//! - each note's modes, voiced (`Voice.voiced`) and given v15's first-register balance from
//!   [`super::unsw`];
//! - each note's radiation per dynamic — the stored H with the dynamic's static tilt and its
//!   calibration curve, inverse-transformed, its last quarter tapered and normalised as
//!   `tilt_filter` does — as an Aula kernel;
//! - the breath's zero-phase smoothing of the attack and of the release (`sosfiltfilt` at 30
//!   and 8 Hz on the reference's curves), on the control grid.

use super::data::{self, NFIR};
use super::noise::Biquad;
use super::player::{rise, Taper, FS_CTRL};
use super::unsw::BoreSource;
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

/// `tilt_filter(v, s, eq)`: the radiation with a tilt of `s` dB an octave above the note
/// (flat above [`data::TILT_TOP`]) and the calibration curve, as an FIR at 48 kHz.
pub fn tilt_filter(inst: Instrument, note: &NoteData, s: f64, eq: Option<&EqCurve>) -> Vec<f64> {
    let (norm, h) = rad_h(inst, note.midi).expect("every note has its radiation");
    let top = data::TILT_TOP.max(note.f);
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
                db += eq_db(e, k as f64 * SR / NFIR as f64);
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

/// The modes as the loop plays them: `Voice.voiced(voicing, top)` and v15's balance.
pub fn modes(inst: Instrument, note: &NoteData, source: BoreSource) -> (Vec<f64>, Vec<f64>) {
    let top = match inst {
        Instrument::Alto => source.voice_top().0,
        Instrument::Tenor => source.voice_top().1,
    };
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
    let fdb = source.first_db();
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
    /// Per dynamic: the modes' scale, the mouth pressure's scale and the level (dB) the
    /// tuning found ([`tuning`]).
    pub tune: [[f64; 3]; 5],
}

/// The breath's smoothing on the control grid.
#[derive(Debug, Default)]
pub struct Breath {
    a30: Vec<f64>,
    a8: Vec<f64>,
    r30: Vec<f64>,
    r8: Vec<f64>,
    /// v18's accent per instrument: the attack's breath times its decay from the tongue's
    /// release, smoothed alike (30 Hz, 8 Hz); a note adds it times its accent's gain − 1.
    k30: [Vec<f64>; 2],
    k8: [Vec<f64>; 2],
}

/// `sosfiltfilt(butter(2, fc), x)` for a signal that starts at rest at `x[0]` and ends held
/// at its last value.
fn filtfilt(x: &[f64], fc: f64, fs: f64) -> Vec<f64> {
    let mut q = Biquad::butter(fc, fs, false);
    q.settle(x[0]);
    let mut y: Vec<f64> = x.iter().map(|&v| q.run(v)).collect();
    let mut q = Biquad::butter(fc, fs, false);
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
        let a8 = take(filtfilt(&x, data::LAW_HI, SR_LOOP));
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
                take(filtfilt(&k, data::LAW_HI, SR_LOOP)),
            )
        };
        let (k30a, k8a) = accent(data::ACCENT_LOW[0].1);
        let (k30t, k8t) = accent(data::ACCENT_LOW[1].1);
        // the release: from 1 s before the note-off (held) to 1.5 s after it (stopped)
        let taper = Taper::new();
        let pre = SR_LOOP as usize;
        let n = pre + (1.5 * SR_LOOP) as usize;
        let x: Vec<f64> = (0..n)
            .map(|i| taper.fade((i as f64 - pre as f64) / SR_LOOP))
            .collect();
        let mut r30 = take2(filtfilt(&x, 30.0, SR_LOOP), pre);
        let mut r8 = take2(filtfilt(&x, data::LAW_HI, SR_LOOP), pre);
        // the end: the first tick past the stop where both have fallen under 1e-7
        let stop = (taper.t_stop * FS_CTRL) as usize;
        let end = (stop..r30.len())
            .find(|&i| r30[i].abs() < 1e-7 && r8[i].abs() < 1e-7)
            .unwrap_or(r30.len());
        r30.truncate(end);
        r8.truncate(end);
        Breath {
            a30,
            a8,
            r30,
            r8,
            k30: [k30a, k30t],
            k8: [k8a, k8t],
        }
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

    /// The release's (30 Hz, 8 Hz) at tick `c` after the note-off, and whether the breath has
    /// stopped for good.
    pub fn release(&self, c: usize) -> (f64, f64, bool) {
        if c >= self.r30.len() {
            (0.0, 0.0, true)
        } else {
            (self.r30[c], self.r8[c], false)
        }
    }

    /// The release's length in ticks.
    pub fn release_ticks(&self) -> usize {
        self.r30.len()
    }
}

fn take2(y: Vec<f64>, pre: usize) -> Vec<f64> {
    y[pre..].iter().step_by(TICK).copied().collect()
}

/// An instrument's notes for one bore source.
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

/// Everything, for one bore source: both instruments and the breath.
#[derive(Debug)]
pub struct Tables {
    pub source: BoreSource,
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

fn build_inst(inst: Instrument, source: BoreSource) -> InstTable {
    let eqs = match (inst, source.uses_v19_eq()) {
        (Instrument::Alto, true) => &data::ALTO_EQ,
        (Instrument::Alto, false) => &data::ALTO_EQ_FALLBACK,
        (Instrument::Tenor, true) => &data::TENOR_EQ,
        (Instrument::Tenor, false) => &data::TENOR_EQ_FALLBACK,
    };
    let cap = layout();
    let notes = inst
        .notes()
        .iter()
        .enumerate()
        .map(|(i, nd)| {
            let (w, c) = modes(inst, nd, source);
            let kernels = std::array::from_fn(|d| {
                let ir = tilt_filter(inst, nd, data::TILT[d], Some(&eqs[d]));
                let f: Vec<f32> = ir.iter().map(|&v| v as f32).collect();
                Arc::new(Kernel::new(Format::Mono, &[f], cap))
            });
            NoteTable {
                data: nd,
                w,
                c,
                kernels,
                tune: tuning::entry(source, inst, i),
            }
        })
        .collect();
    InstTable { inst, notes }
}

/// The tables for a bore source, built on first use (off the audio thread: a unit's
/// constructor asks for them).
pub fn tables(source: BoreSource) -> &'static Tables {
    static T: [OnceLock<Tables>; 2] = [OnceLock::new(), OnceLock::new()];
    T[source.index()].get_or_init(|| Tables {
        source,
        insts: [
            build_inst(Instrument::Alto, source),
            build_inst(Instrument::Tenor, source),
        ],
        breath: Breath::new(),
    })
}
