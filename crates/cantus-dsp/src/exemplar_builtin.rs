//! Exemplar's built-in sounds: samples *computed* when a song first names them — single cycles,
//! plucked strings, bells, a pad, a small drum kit — so a zone can play something without
//! a file, the factory presets are real multisampled instruments, and no recorded content
//! ships while its licence is open (`research/instruments/sampler.md` §9.6).
//!
//! Deterministic: the same numbers on every machine (fixed seeds, `f64` arithmetic).
//! Single cycles are mip-mapped as periodic signals, so they stay exact at every octave.

use super::play::Source;
use super::resample::{halve, halve_periodic, MAX_LEVELS};
use crate::math;
use std::f64::consts::TAU;
use std::sync::{Arc, OnceLock};

/// One built-in sample.
#[derive(Clone, Debug)]
pub struct Builtin {
    /// Locale key suffix and English name (`smp.gen.<key>`).
    pub key: &'static str,
    pub rate: u32,
    pub root: u8,
    /// Cents the sample is sharp of `root` (the editor shows it; the engine corrects it).
    pub tune_ct: f32,
    /// A loop that suits it (inclusive frames), or none.
    pub loop_points: Option<(u32, u32)>,
    pub frames: usize,
    levels: [Option<Arc<[f32]>>; MAX_LEVELS],
}

impl Builtin {
    pub fn source(&self) -> Source {
        Source {
            levels: self.levels.clone(),
            channels: 1,
            rate: self.rate as f32,
            frames: self.frames,
            tune_ct: self.tune_ct,
            stream: None,
        }
    }
    /// Level 0, for the editor's waveform.
    pub fn data(&self) -> &[f32] {
        self.levels[0].as_deref().unwrap_or(&[])
    }

    /// Level 0, shared.
    pub fn level0(&self) -> Option<Arc<[f32]>> {
        self.levels[0].clone()
    }
}

const CYCLE: usize = 2048;
/// C1: single cycles are rooted here and mip-mapped upwards.
const CYCLE_ROOT: u8 = 24;

fn midi_hz(key: f64) -> f64 {
    440.0 * math::exp2((key - 69.0) / 12.0)
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
}

fn normalize(mut v: Vec<f64>, peak: f64) -> Vec<f32> {
    let m = v.iter().fold(0f64, |m, x| m.max(x.abs())).max(1e-12);
    v.iter_mut().for_each(|x| *x *= peak / m);
    v.into_iter().map(|x| x as f32).collect()
}

/// A single cycle from harmonic amplitudes (`amp(h)` for h = 1, 2, …), band-limited to
/// 20 kHz at its root.
fn cycle(amp: impl Fn(usize) -> f64) -> Vec<f32> {
    let f0 = midi_hz(CYCLE_ROOT as f64);
    let top = (20_000.0 / f0) as usize;
    let mut v = vec![0.0f64; CYCLE];
    for h in 1..=top.min(CYCLE / 2 - 1) {
        let a = amp(h);
        if a == 0.0 {
            continue;
        }
        for (i, x) in v.iter_mut().enumerate() {
            *x += a * math::sin(TAU * h as f64 * i as f64 / CYCLE as f64);
        }
    }
    normalize(v, 0.5)
}

/// Karplus–Strong: a plucked string at `key`, `secs` long, at 44.1 kHz.
fn pluck(key: u8, secs: f64, seed: u64) -> (Vec<f32>, f32) {
    let fs = 44_100.0;
    let f = midi_hz(key as f64);
    // The ring's period is **n − 0.5** samples, not n + 0.5: the ring is read before it is
    // written and the two-tap average takes the *next* position, which is the older value, so
    // the half sample the averaging costs comes off the delay instead of being added to it.
    // The old code had that sign the other way and carried it into `tune_ct`, the correction
    // the engine applies, so every plucked zone played **sharp** — 2.6 cents at the lowest,
    // **41.2 at the highest** — and two zones of one preset beat against each other in a key
    // crossfade: the owner heard the nylon guitar's A4 as "a double note, one of them out of
    // tune" (2026-11-30).
    //
    // `n − 0.5` is verified three ways and not assumed: a sweep over six ring lengths and two
    // seeds matched it to **0.02 cents** (`tools/tympanum-phys`), the rendered A4 of this very
    // zone matched it to **0.11 cents**, and `the_plucked_strings_play_the_pitch_they_promise`
    // renders and measures it here. `n` is chosen to put that period nearest the pitch asked
    // for, which leaves the smallest correction and so asks the least of the resampler.
    let n = (fs / f + 0.5).round().max(2.0) as usize;
    let actual = fs / (n as f64 - 0.5);
    let mut rng = Rng(seed);
    let mut line: Vec<f64> = (0..n).map(|_| rng.next()).collect();
    // Soften the excitation (a pick, not a hammer).
    for _ in 0..2 {
        for i in 1..n {
            line[i] = 0.5 * (line[i] + line[i - 1]);
        }
    }
    let len = (secs * fs) as usize;
    let mut out = Vec::with_capacity(len);
    let decay = math::powf(0.996f64, 440.0 / f.max(60.0));
    let mut i = 0;
    for t in 0..len {
        let a = line[i];
        let b = line[(i + 1) % n];
        let y = decay * 0.5 * (a + b);
        line[i] = y;
        let fade = if t + 2_000 > len {
            (len - t) as f64 / 2_000.0
        } else {
            1.0
        };
        out.push(a * fade);
        i = (i + 1) % n;
    }
    (
        normalize(out, 0.5),
        (1200.0 * math::log2(actual / f)) as f32,
    )
}

/// A nylon string at `key`: the ring of [`pluck`], started from **a string's shape** instead
/// of a burst of noise.
///
/// [`pluck`]'s burst is another draw of noise for each root, so its three strings have three
/// timbres: at A4 the one sampled at C4 carries its seventh harmonic 14 dB under the
/// fundamental, and the one sampled at C6 80 dB under. A preset that crosses from one to the
/// other at A4 plays a tune whose A4 is the only bright note — and a seventh harmonic is 31
/// cents under the piano's — so the owner heard that one key out of tune three times, with
/// every partial measured within a cent of exact (round 48).
///
/// Here every root starts from the same harmonics in the same phase: a string pulled aside at
/// 23 % of its length (which is where a recorded E4's partials put the finger: −2, −7, −17 dB
/// for the second, third and fourth) and rounded by the flesh of it. Two roots therefore sound
/// alike at one key, and in a key crossfade they add up to one note. `rate`: the highest root
/// asks for twice the rate, for a ring as long as the one an octave under it: the averaging
/// takes a share of each harmonic per turn that depends on the ring's length.
fn nylon(key: u8, secs: f64, rate: u32) -> (Vec<f32>, f32) {
    const FINGER: f64 = 0.23;
    const FLESH: f64 = 14.0;
    const KNOCK: f64 = 0.05;
    let fs = rate as f64;
    let f = midi_hz(key as f64);
    // The ring and its correction: `pluck` says why the half sample comes off.
    let n = (fs / f + 0.5).round().max(2.0) as usize;
    let actual = fs / (n as f64 - 0.5);
    let mut line = vec![0.0f64; n];
    for h in 1..n / 2 {
        if h as f64 * f > 16_000.0 {
            break;
        }
        let h = h as f64;
        let a = math::sin(std::f64::consts::PI * FINGER * h) / h * math::exp(-h / FLESH);
        for (i, x) in line.iter_mut().enumerate() {
            *x += a * math::sin(TAU * h * i as f64 / n as f64);
        }
    }
    let len = (secs * fs) as usize;
    let mut out = Vec::with_capacity(len);
    let decay = math::powf(0.996f64, 440.0 / f.max(60.0));
    // The fingertip leaving the string: a few milliseconds of soft noise, the same for every
    // root.
    let mut rng = Rng(0x0A15E);
    let (mut soft, mut knock) = (0.0f64, KNOCK);
    let fall = math::exp(-1.0 / (0.005 * fs));
    let mut i = 0;
    for t in 0..len {
        let a = line[i];
        let b = line[(i + 1) % n];
        line[i] = decay * 0.5 * (a + b);
        let fade = if t + 2_000 > len {
            (len - t) as f64 / 2_000.0
        } else {
            1.0
        };
        soft += 0.25 * (rng.next() - soft);
        out.push(a * fade + knock * soft);
        knock *= fall;
        i = (i + 1) % n;
    }
    (
        normalize(out, 0.5),
        (1200.0 * math::log2(actual / f)) as f32,
    )
}

/// The frequency of `x` near `about`, in Hz, from the phase it gains between two windows.
///
/// Two half-second windows, the second right after the first: the signal's phase at `about`
/// is measured in each and the drift between them is the frequency error. On a decaying
/// harmonic signal this is good to a hundredth of a cent, which no spectral peak can manage
/// at 65 Hz without a window longer than the sample. `None` when there is not enough sound
/// to read, or when the signal holds nothing there.
///
/// Deterministic: `cantus_dsp::math` only, so every machine measures the same pitch and the
/// built-in's declared tuning is the same bits everywhere.
pub fn pitch_of(x: &[f32], rate: f64, about: f64) -> Option<f64> {
    // Past the attack, and then **as long as the sound lasts, not as long as we please**.
    // A quarter of a second was the first version and it was wrong for anything that decays
    // quickly: `pluck_c6` falls by `e` every 13 ms, so its second window held nothing but a
    // tail and the phase read off it was noise — the sample's declared tuning came out
    // 2.5 cents from what it really sounds at, which showed up only when the same sample was
    // played fifteen semitones down and measured again. So the two windows are placed inside
    // the stretch that still has sound in it, and share it equally.
    let at = (0.02 * rate) as usize;
    let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    if peak <= 0.0 || x.len() <= at {
        return None;
    }
    // Where the sound is over: the last sample still within 40 dB of the peak.
    let floor = peak * 0.01;
    let end = x.len() - x.iter().rev().take_while(|v| v.abs() <= floor).count();
    let usable = end.saturating_sub(at);
    // Two windows, each at most a quarter of a second — and at least four periods of `about`,
    // which is what a Hann window needs to tell the fundamental from its second harmonic. Less
    // than that and this says **no** rather than a number: the one thing it must never do is
    // be wrong.
    let l = (usable / 2).min((0.25 * rate) as usize);
    let least = ((4.0 * rate / about.max(1.0)) as usize).max(16);
    if l < least || x.len() < at + 2 * l {
        return None;
    }
    let one = |from: usize| -> (f64, f64) {
        let mut re = 0.0;
        let mut im = 0.0;
        for (k, v) in x[from..from + l].iter().enumerate() {
            // A Hann window on each segment. Without one the harmonics leak into the
            // estimate through a rectangular window's sidelobes: measured, 0.23 cents of
            // error at 65 Hz, which is more than this is meant to resolve.
            let w = 0.5 - 0.5 * math::cos(TAU * k as f64 / l as f64);
            let p = -TAU * about * (from + k) as f64 / rate;
            re += *v as f64 * w * math::cos(p);
            im += *v as f64 * w * math::sin(p);
        }
        (re, im)
    };
    let (ar, ai) = one(at);
    let (br, bi) = one(at + l);
    if ar * ar + ai * ai < 1.0e-12 || br * br + bi * bi < 1.0e-12 {
        return None;
    }
    // The phase the second window gained on the first, wrapped into (−π, π].
    let mut d = math::atan2(bi, br) - math::atan2(ai, ar);
    while d > std::f64::consts::PI {
        d -= TAU;
    }
    while d <= -std::f64::consts::PI {
        d += TAU;
    }
    Some(about + d / (TAU * l as f64 / rate))
}

/// An inharmonic bell: partial ratios and amplitudes, each decaying on its own.
fn bell(key: u8, bright: f64) -> Vec<f32> {
    let fs = 44_100.0;
    let f = midi_hz(key as f64);
    let partials = [
        (0.56, 1.0, 1.6),
        (1.0, 0.8, 1.2),
        (2.0, 0.5, 0.8),
        (2.76, 0.45 * bright, 0.55),
        (5.40, 0.3 * bright, 0.35),
        (8.93, 0.2 * bright * bright, 0.2),
        (13.34, 0.1 * bright * bright, 0.12),
    ];
    let len = (3.0 * fs) as usize;
    let v: Vec<f64> = (0..len)
        .map(|t| {
            let s = t as f64 / fs;
            let attack = (s / 0.002).min(1.0);
            partials
                .iter()
                .filter(|p| p.0 * f < 19_000.0)
                .map(|(r, a, d)| a * math::exp(-s / d) * math::sin(TAU * r * f * s))
                .sum::<f64>()
                * attack
        })
        .collect();
    normalize(v, 0.5)
}

/// Seven detuned band-limited saws: an ensemble pad at `key`, `secs` long.
fn pad(key: u8, secs: f64) -> Vec<f32> {
    let fs = 44_100.0;
    let f = midi_hz(key as f64);
    let detune = [-9.0, -4.0, 0.0, 4.5, 10.0];
    let len = (secs * fs) as usize;
    let top = (12_000.0 / f) as usize;
    let mut v = vec![0.0f64; len];
    for (k, ct) in detune.iter().enumerate() {
        let fk = f * math::exp2(ct / 1200.0f64);
        let phase0 = k as f64 * 0.37;
        for h in 1..=top {
            let a = 1.0 / h as f64 * (1.0 - h as f64 / (top as f64 + 1.0));
            // A rotating phasor: one complex multiply per sample instead of a sine.
            let w = TAU * fk * h as f64 / fs;
            let (dc, ds) = (math::cos(w), math::sin(w));
            let (mut c, mut s) = (math::cos(phase0 * h as f64), math::sin(phase0 * h as f64));
            for x in v.iter_mut() {
                *x += a * s;
                let c2 = c * dc - s * ds;
                s = s * dc + c * ds;
                c = c2;
            }
        }
    }
    let attack = (0.3 * fs) as usize;
    for (t, x) in v.iter_mut().enumerate().take(attack) {
        *x *= t as f64 / attack as f64;
    }
    normalize(v, 0.5)
}

/// Drums: a kick, snares, hats and a key click.
fn drum(kind: u8, seed: u64) -> Vec<f32> {
    let fs = 44_100.0;
    let mut rng = Rng(seed);
    let secs = match kind {
        0 => 0.6,
        1 => 0.35,
        2 => 0.08,
        3 => 0.5,
        _ => 0.04,
    };
    let len = (secs * fs) as usize;
    let (mut lp, mut prev) = (0.0f64, 0.0f64);
    let mut phase = 0.0f64;
    let v: Vec<f64> = (0..len)
        .map(|t| {
            let s = t as f64 / fs;
            let n = rng.next();
            match kind {
                0 => {
                    let f = 45.0 + 110.0 * math::exp(-s / 0.04);
                    phase += TAU * f / fs;
                    math::sin(phase) * math::exp(-s / 0.18) + 0.3 * n * math::exp(-s / 0.004)
                }
                1 => {
                    phase += TAU * 185.0 / fs;
                    lp += 0.45 * (n - lp);
                    0.5 * math::sin(phase) * math::exp(-s / 0.05) + lp * math::exp(-s / 0.09)
                }
                2 | 3 => {
                    let hp = n - prev;
                    prev = n;
                    let d = if kind == 2 { 0.018 } else { 0.16 };
                    hp * math::exp(-s / d)
                }
                _ => {
                    lp += 0.2 * (n - lp);
                    lp * math::exp(-s / 0.006)
                }
            }
        })
        .collect();
    normalize(v, 0.5)
}

/// Build a built-in.
///
/// `tune_ct` is how far the samples really stand from `root`, and every caller knows it by
/// construction: a single cycle from the rounding of its rate, a plucked string from its ring,
/// an additive bell or pad from the frequencies it was summed at (zero), and the drum kit and
/// the noise from having no pitch at all (their `root` says where they sit on a keyboard).
///
/// It is **not** measured from the samples. [`pitch_of`] was tried for it and is in the tests
/// instead, with its limits written there: on a real plucked string, whose partials each decay
/// at their own rate, it read `pluck_c6` **8 cents** from where the rendered sound actually
/// is. What ships is the construction, and what holds it is a test that renders the note and
/// measures it with a spectral peak.
fn make(
    key: &'static str,
    rate: u32,
    root: u8,
    tune_ct: f32,
    loop_points: Option<(u32, u32)>,
    data: Vec<f32>,
    periodic: bool,
) -> Builtin {
    let frames = data.len();
    let mut levels: [Option<Arc<[f32]>>; MAX_LEVELS] = Default::default();
    let mut cur = data;
    for (k, slot) in levels.iter_mut().enumerate() {
        if k > 0 {
            if cur.len() < 16 {
                break;
            }
            cur = if periodic {
                halve_periodic(&cur, 1)
            } else {
                halve(&cur, 1)
            };
        }
        *slot = Some(Arc::from(cur.clone()));
    }
    Builtin {
        key,
        rate,
        root,
        tune_ct,
        loop_points,
        frames,
        levels,
    }
}

fn cycle_builtin(key: &'static str, data: Vec<f32>) -> Builtin {
    let f0 = midi_hz(CYCLE_ROOT as f64);
    let rate = (f0 * CYCLE as f64).round();
    let tune = 1200.0 * math::log2(rate / CYCLE as f64 / f0);
    make(
        key,
        rate as u32,
        CYCLE_ROOT,
        tune as f32,
        Some((0, CYCLE as u32 - 1)),
        data,
        true,
    )
}

/// The built-in sounds, in the order a zone's `gen` numbers them. **New ones go at the end**:
/// a project names its sound by number.
const KEYS: [&str; 26] = [
    "sine",
    "saw",
    "square",
    "triangle",
    "noise",
    "pluck_c2",
    "pluck_c4",
    "pluck_c6",
    "bell_soft",
    "bell_hard",
    "pad",
    "kick",
    "snare_1",
    "snare_2",
    "snare_3",
    "hat_1",
    "hat_2",
    "hat_open",
    "click",
    "organ",
    "choir",
    // Round 48: the nylon strings, an octave apart.
    "nylon_c2",
    "nylon_c3",
    "nylon_c4",
    "nylon_c5",
    "nylon_c6",
];

/// Compute the sound `key`.
fn build(key: &'static str) -> Builtin {
    let shot = |rate: u32, root: u8, data: Vec<f32>| make(key, rate, root, 0.0, None, data, false);
    let plucked = |root: u8| {
        let (d, tune) = pluck(root, 2.4 - root as f64 / 60.0, 0xC0FFEE + root as u64);
        make(key, 44_100, root, tune, None, d, false)
    };
    let string = |root: u8, secs: f64, rate: u32| {
        let (d, tune) = nylon(root, secs, rate);
        make(key, rate, root, tune, None, d, false)
    };
    match key {
        "sine" => cycle_builtin(key, cycle(|h| if h == 1 { 1.0 } else { 0.0 })),
        "saw" => cycle_builtin(key, cycle(|h| 1.0 / h as f64)),
        "square" => cycle_builtin(
            key,
            cycle(|h| if h % 2 == 1 { 1.0 / h as f64 } else { 0.0 }),
        ),
        "triangle" => cycle_builtin(
            key,
            cycle(|h| {
                if h % 2 == 1 {
                    let s = if (h / 2) % 2 == 0 { 1.0 } else { -1.0 };
                    s / (h * h) as f64
                } else {
                    0.0
                }
            }),
        ),
        "noise" => {
            let mut rng = Rng(0x0A15E);
            let noise: Vec<f64> = (0..88_200).map(|_| rng.next()).collect();
            let looped = Some((22_050, 88_199));
            make(key, 44_100, 60, 0.0, looped, normalize(noise, 0.5), false)
        }
        "pluck_c2" => plucked(36),
        "pluck_c4" => plucked(60),
        "pluck_c6" => plucked(84),
        "bell_soft" => shot(44_100, 72, bell(72, 0.35)),
        "bell_hard" => shot(44_100, 72, bell(72, 1.0)),
        // The pad's five layers are detuned −9, −4, 0, +4.5 and +10 cents **on purpose** —
        // that spread is the sound. Its middle layer is exactly its root, so its correction is
        // zero by construction, and measuring it would only report where in the beat the
        // window landed.
        "pad" => {
            let looped = Some((44_100, 129_999));
            make(key, 44_100, 48, 0.0, looped, pad(48, 3.0), false)
        }
        "kick" => shot(44_100, 36, drum(0, 1)),
        "snare_1" => shot(44_100, 38, drum(1, 100)),
        "snare_2" => shot(44_100, 38, drum(1, 101)),
        "snare_3" => shot(44_100, 38, drum(1, 102)),
        "hat_1" => shot(44_100, 42, drum(2, 200)),
        "hat_2" => shot(44_100, 42, drum(2, 201)),
        "hat_open" => shot(44_100, 46, drum(3, 300)),
        "click" => shot(44_100, 60, drum(4, 400)),
        "organ" => {
            let organ = [1.0, 0.8, 0.0, 0.6, 0.0, 0.45, 0.0, 0.35, 0.0, 0.0, 0.0, 0.2];
            cycle_builtin(key, cycle(|h| organ.get(h - 1).copied().unwrap_or(0.0)))
        }
        "choir" => {
            let f0 = midi_hz(CYCLE_ROOT as f64 + 24.0);
            cycle_builtin(
                key,
                cycle(|h| {
                    let f = f0 * h as f64;
                    let peak = |c: f64, w: f64| math::exp(-math::powi((f - c) / w, 2));
                    (peak(700.0, 130.0) + 0.7 * peak(1_150.0, 150.0) + 0.3 * peak(2_600.0, 250.0))
                        / (h as f64).sqrt()
                }),
            )
        }
        "nylon_c2" => string(36, 3.0, 44_100),
        "nylon_c3" => string(48, 2.8, 44_100),
        "nylon_c4" => string(60, 2.4, 44_100),
        "nylon_c5" => string(72, 2.0, 44_100),
        "nylon_c6" => string(84, 1.6, 88_200),
        other => unreachable!("{other} is in KEYS and has no sound"),
    }
}

static BUILTINS: [OnceLock<Builtin>; KEYS.len()] = [const { OnceLock::new() }; KEYS.len()];

/// Every built-in sound; `gen` n (1-based) is `builtins()[n − 1]`. Computes the ones nobody
/// has asked for yet: for tests and tools. A song asks for its own ([`get`]).
pub fn builtins() -> &'static [&'static Builtin] {
    static ALL: OnceLock<Vec<&'static Builtin>> = OnceLock::new();
    ALL.get_or_init(|| (1..=KEYS.len() as u8).filter_map(get).collect())
}

/// How many of the built-in sounds have been computed (ADR 0120 §5: none at a start, and
/// then those a song's zones name).
pub fn built() -> usize {
    BUILTINS.iter().filter(|b| b.get().is_some()).count()
}

/// Whether the sound a zone's `gen` names has been computed.
pub fn is_built(gen: u8) -> bool {
    let slot = usize::from(gen)
        .checked_sub(1)
        .and_then(|i| BUILTINS.get(i));
    slot.is_some_and(|b| b.get().is_some())
}

/// The built-in for a zone's `gen` value. The first call for each computes it (from one to
/// tens of milliseconds): make it off the audio thread, as `Exemplar`'s owner does with
/// every sound a song names (`cantus_engine::inst::prepare_assets`).
pub fn get(gen: u8) -> Option<&'static Builtin> {
    let i = usize::from(gen).checked_sub(1)?;
    Some(BUILTINS.get(i)?.get_or_init(|| build(KEYS[i])))
}

/// `gen` numbers of the built-ins by key, for presets.
pub fn index_of(key: &str) -> Option<u8> {
    KEYS.iter().position(|k| *k == key).map(|i| i as u8 + 1)
}

#[cfg(test)]
#[path = "exemplar_builtin_tests.rs"]
mod tests;
