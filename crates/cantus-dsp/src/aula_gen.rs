//! Aula's own impulse responses (ADR 0112): rooms, halls, plates, springs and chambers,
//! made by Cantus itself — the same bits on every machine, at any rate, nothing to
//! download. All true stereo (left→left, left→right, right→left, right→right), each path
//! its own draw of the room, so a source off centre is heard on both sides.
//!
//! - **Rooms, chambers and halls**: early reflections (a seeded pattern that thins out),
//!   then a late field of noise in three bands (under 300 Hz, 300 Hz – 3 kHz, above), each
//!   decaying at its own RT60, building up from the reflections. Since round 51 (`air`,
//!   `docs/round51/aula-bands.md`) the mid-size rooms, the chambers and the halls split
//!   their bands with fourth-order Linkwitz–Riley filters (each band decays at its own
//!   RT60, measured so) and the air takes its share on top by absolute time: ISO 9613-1's
//!   absorption at 20 °C, 50 % relative humidity, as a fall in dB per second at every
//!   frequency ([`air_db_per_s`]). The three RT60s are then the surfaces' (and the seats').
//!   The small rooms keep the first generator to the bit.
//! - **Plates**: no reflections, a field that builds in a millisecond or two, bright.
//! - **Springs**: an impulse round a loop of a delay, a chain of first-order all-pass
//!   sections (the dispersion that makes the chirp) and a low-pass, two springs of
//!   different lengths.

use crate::aula_kernel::Format;
use crate::aula_shape::Ir;
use crate::math;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Family {
    Room,
    Chamber,
    Hall,
    Plate,
    Spring,
}

/// One response of the set.
#[derive(Copy, Clone, Debug)]
pub struct Factory {
    /// Round 51: the steep band split and the air (rooms, chambers and halls large enough
    /// for the air to be heard; [`aired`]).
    pub air: bool,
    /// Round 51: the level, dB, after the loudness normalisation ([`trim`]): white noise
    /// sets the normalisation, and a room the air darkens came out of it louder on music
    /// (pink noise, K-weighted: +1.4 … +4.2 dB) — this brings it back to where it was.
    pub trim_db: f32,
    /// Its name's locale key: `aula.ir.{key}`.
    pub key: &'static str,
    pub family: Family,
    /// RT60 under 300 Hz, between, above 3 kHz, seconds (a spring's loop decay: `[0]`).
    pub rt: [f32; 3],
    /// Early reflections: how many, the first (ms), over how long (ms), their level.
    pub er: (usize, f32, f32, f32),
    /// The late field's build-up and its start, ms.
    pub build_ms: f32,
    pub late_ms: f32,
    /// How much the cross paths carry, 0 … 1.
    pub cross: f32,
    /// A spring's two loop delays, ms.
    pub spring_ms: [f32; 2],
    pub seed: u64,
}

#[allow(clippy::too_many_arguments)]
const fn room(
    key: &'static str,
    family: Family,
    rt: [f32; 3],
    er: (usize, f32, f32, f32),
    build_ms: f32,
    late_ms: f32,
    cross: f32,
    seed: u64,
) -> Factory {
    Factory {
        air: false,
        trim_db: 0.0,
        key,
        family,
        rt,
        er,
        build_ms,
        late_ms,
        cross,
        spring_ms: [0.0; 2],
        seed,
    }
}

impl Factory {
    /// The RT60 heard in the middle (500 Hz – 1 kHz): `rt[1]`, with the air's share there
    /// when the response has the air (round 51: then `rt` is the surfaces'). What the
    /// editor prints beside the response's name.
    pub fn heard_rt(&self) -> f32 {
        if !self.air {
            return self.rt[1];
        }
        let air = (air_db_per_s(500.0) + air_db_per_s(1_000.0)) / 2.0;
        60.0 / (60.0 / self.rt[1] + air)
    }
}

/// `f` with the steep band split and the air (round 51), and its level after the
/// normalisation (`trim_db`: `examples/aula_bands.rs --compare`'s *music* column, negated).
const fn aired(f: Factory, trim_db: f32) -> Factory {
    Factory {
        air: true,
        trim_db,
        ..f
    }
}

/// The gain the response `index` plays at after the loudness normalisation (round 51: the
/// rooms with the air keep their loudness on music; every other response 1).
pub fn trim(index: usize) -> f32 {
    FACTORY
        .get(index)
        .map_or(1.0, |f| math::db_to_gain(f.trim_db))
}

const fn spring(key: &'static str, rt: f32, spring_ms: [f32; 2], seed: u64) -> Factory {
    Factory {
        air: false,
        trim_db: 0.0,
        key,
        family: Family::Spring,
        rt: [rt, rt, rt],
        er: (0, 0.0, 0.0, 0.0),
        build_ms: 0.0,
        late_ms: 0.0,
        cross: 0.45,
        spring_ms,
        seed,
    }
}

/// The set, in the order the `ir` parameter counts. **Forever once shipped**: a project
/// holds the index; a new response goes at the end.
pub const FACTORY: &[Factory] = &[
    room(
        "studio",
        Family::Room,
        [0.45, 0.4, 0.3],
        (14, 3.0, 25.0, 0.7),
        8.0,
        12.0,
        0.6,
        1,
    ),
    room(
        "small",
        Family::Room,
        [0.3, 0.25, 0.18],
        (12, 2.0, 15.0, 0.8),
        5.0,
        8.0,
        0.5,
        2,
    ),
    aired(
        room(
            "wood",
            Family::Room,
            [0.7, 0.62, 0.6],
            (16, 4.0, 35.0, 0.7),
            10.0,
            15.0,
            0.6,
            3,
        ),
        -1.35,
    ),
    aired(
        room(
            "live",
            Family::Room,
            [1.0, 0.94, 0.92],
            (18, 5.0, 45.0, 0.6),
            14.0,
            20.0,
            0.7,
            4,
        ),
        -2.02,
    ),
    room(
        "ambience",
        Family::Room,
        [0.25, 0.22, 0.15],
        (8, 1.5, 10.0, 0.5),
        3.0,
        4.0,
        0.6,
        5,
    ),
    aired(
        room(
            "chamber",
            Family::Chamber,
            [1.55, 1.36, 1.3],
            (24, 6.0, 50.0, 0.6),
            10.0,
            18.0,
            0.75,
            6,
        ),
        -2.42,
    ),
    aired(
        room(
            "stone",
            Family::Chamber,
            [2.15, 1.89, 1.82],
            (24, 8.0, 60.0, 0.6),
            12.0,
            22.0,
            0.75,
            7,
        ),
        -2.97,
    ),
    aired(
        room(
            "concert",
            Family::Hall,
            [2.95, 2.47, 2.35],
            (20, 12.0, 80.0, 0.45),
            30.0,
            35.0,
            0.8,
            8,
        ),
        -3.28,
    ),
    aired(
        room(
            "large",
            Family::Hall,
            [3.95, 3.37, 3.2],
            (20, 18.0, 110.0, 0.4),
            40.0,
            45.0,
            0.85,
            9,
        ),
        -3.76,
    ),
    aired(
        room(
            "cathedral",
            Family::Hall,
            [7.9, 7.33, 7.0],
            (16, 25.0, 160.0, 0.35),
            60.0,
            70.0,
            0.9,
            10,
        ),
        -4.20,
    ),
    room(
        "plate",
        Family::Plate,
        [1.6, 1.8, 1.6],
        (0, 0.0, 0.0, 0.0),
        1.5,
        0.0,
        0.7,
        11,
    ),
    room(
        "vocal",
        Family::Plate,
        [1.0, 1.2, 1.0],
        (0, 0.0, 0.0, 0.0),
        1.5,
        0.0,
        0.7,
        12,
    ),
    room(
        "dark",
        Family::Plate,
        [2.4, 2.5, 1.2],
        (0, 0.0, 0.0, 0.0),
        2.0,
        0.0,
        0.7,
        13,
    ),
    spring("spring", 1.8, [33.0, 41.0], 14),
    spring("long_spring", 3.2, [47.0, 59.0], 15),
];

/// The response the parameter's index names (clamped into the set), at `rate`.
pub fn factory(index: usize, rate: f32) -> Ir {
    factory_from(&FACTORY[index.min(FACTORY.len() - 1)], rate)
}

/// The response `f` describes, at `rate` (for the measurements that try a description
/// before it joins the set: `examples/aula_bands.rs`).
#[doc(hidden)]
pub fn factory_from(f: &Factory, rate: f32) -> Ir {
    let mut channels: Vec<Vec<f32>> = match f.family {
        Family::Spring => springs(f, rate),
        _ => (0..4).map(|c| field(f, rate, c)).collect(),
    };
    // The air over the four paths, two at a time (one transform carries two real paths),
    // then their ends faded.
    if f.air {
        for pair in channels.chunks_mut(2) {
            if let [a, b] = pair {
                air(a, b, rate);
            }
        }
        for c in channels.iter_mut() {
            fade_end(c, rate);
        }
    }
    Ir {
        rate,
        format: Format::TrueStereo,
        channels,
    }
}

struct Noise(u64);

impl Noise {
    fn new(seed: u64) -> Noise {
        let mut s = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0xa017_2b11_d3c5_4e09;
        if s == 0 {
            s = 1;
        }
        Noise(s)
    }
    /// Uniform −√3 … √3 (unit variance).
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 40) as f32 / (1u64 << 23) as f32 - 1.0) * 1.732_050_8
    }
    fn unit(&mut self) -> f32 {
        0.5 + self.next() / (2.0 * 1.732_050_8)
    }
}

/// A one-pole's coefficient for a corner at `hz`.
fn pole(hz: f32, rate: f32) -> f32 {
    1.0 - math::exp(-std::f32::consts::TAU * hz / rate)
}

/// Path `c` (0 L→L, 1 L→R, 2 R→L, 3 R→R) of a room, chamber, hall or plate.
fn field(f: &Factory, rate: f32, c: usize) -> Vec<f32> {
    let cross = c == 1 || c == 2;
    let longest = f.rt.iter().fold(0.0f32, |m, v| m.max(*v));
    let len = ((longest * 1.1 + f.late_ms / 1000.0 + 0.05) * rate).max(0.2 * rate) as usize;
    let mut out = vec![0.0f32; len];
    let mut rng = Noise::new(f.seed * 16 + c as u64);
    // Early reflections: a blob of three taps each, thinning out.
    let (count, first, spread, level) = f.er;
    for k in 0..count {
        let x = (k + 1) as f32 / count as f32;
        let jitter = (rng.unit() - 0.5) * spread / count as f32;
        let ms = first + spread * math::powf(x, 1.3) + jitter;
        let at = (ms.max(0.5) / 1000.0 * rate) as usize;
        let sign = if rng.next() >= 0.0 { 1.0 } else { -1.0 };
        let side = if cross { f.cross * 0.8 } else { 1.0 };
        let g = level
            * math::exp(-1.5 * k as f32 / count as f32)
            * sign
            * side
            * (0.6 + 0.4 * rng.unit());
        for (d, w) in [0.25f32, 0.5, 0.25].iter().enumerate() {
            if let Some(v) = out.get_mut(at + d) {
                *v += g * w;
            }
        }
    }
    // The late field.
    let start = (f.late_ms / 1000.0 * rate) as usize;
    let r = |rt: f32| math::exp(-6.907_755 / (rt.max(0.05) * rate));
    let (rl, rm, rh) = (r(f.rt[0]), r(f.rt[1]), r(f.rt[2]));
    let rb = math::exp(-1.0 / (f.build_ms.max(0.1) / 1000.0 * rate));
    // The late field's level against the reflections: a plate is all field.
    let late =
        if f.family == Family::Plate { 1.0 } else { 0.35 } * if cross { f.cross } else { 1.0 };
    if f.air {
        let from = start.min(out.len());
        late_steep(&mut out[from..], &mut rng, rate, [rl, rm, rh], rb, late);
        // The air and the fade: in `factory_from`, two paths at a time.
        return out;
    } else {
        let (a1, a2) = (pole(300.0, rate), pole(3_000.0, rate));
        let (mut el, mut em, mut eh, mut q) = (1.0f32, 1.0f32, 1.0f32, 1.0f32);
        let (mut lp1, mut lp2) = (0.0f32, 0.0f32);
        for v in out.iter_mut().skip(start) {
            let w = rng.next();
            lp1 += a1 * (w - lp1);
            let rest = w - lp1;
            lp2 += a2 * (rest - lp2);
            let high = rest - lp2;
            *v += late * (lp1 * el + lp2 * em + high * eh) * (1.0 - q);
            el *= rl;
            em *= rm;
            eh *= rh;
            q *= rb;
        }
    }
    fade_end(&mut out, rate);
    out
}

/// A second-order Butterworth section (RBJ, Q 1/√2), low- or high-pass: two in a row are a
/// fourth-order Linkwitz–Riley.
#[derive(Copy, Clone)]
struct Section {
    b: [f64; 3],
    a: [f64; 2],
    x: [f64; 2],
    y: [f64; 2],
}

impl Section {
    fn new(hz: f32, rate: f32, high_pass: bool) -> Section {
        let w = std::f64::consts::TAU * f64::from(hz) / f64::from(rate);
        let (sn, cs) = (math::sin(w), math::cos(w));
        let alpha = sn * std::f64::consts::FRAC_1_SQRT_2;
        let a0 = 1.0 + alpha;
        let b = if high_pass {
            [(1.0 + cs) / 2.0, -(1.0 + cs), (1.0 + cs) / 2.0]
        } else {
            [(1.0 - cs) / 2.0, 1.0 - cs, (1.0 - cs) / 2.0]
        };
        Section {
            b: [b[0] / a0, b[1] / a0, b[2] / a0],
            a: [-2.0 * cs / a0, (1.0 - alpha) / a0],
            x: [0.0; 2],
            y: [0.0; 2],
        }
    }

    fn run(&mut self, v: f64) -> f64 {
        let y = self.b[0] * v + self.b[1] * self.x[0] + self.b[2] * self.x[1]
            - self.a[0] * self.y[0]
            - self.a[1] * self.y[1];
        self.x = [v, self.x[0]];
        self.y = [y, self.y[0]];
        y
    }
}

/// The late field of a room with the air (round 51): one draw of noise split by
/// fourth-order Linkwitz–Riley filters at 300 Hz and 3 kHz, so each band's energy decays at
/// its own rate (`r`, per sample) and none leaks into another's octaves, building up by
/// `rb` from the reflections.
fn late_steep(out: &mut [f32], rng: &mut Noise, rate: f32, r: [f32; 3], rb: f32, late: f32) {
    let lr = |hz: f32, high: bool| [Section::new(hz, rate, high); 2];
    let (mut lo, mut hi) = (lr(300.0, false), lr(3_000.0, true));
    let (mut mid_hp, mut mid_lp) = (lr(300.0, true), lr(3_000.0, false));
    let (mut el, mut em, mut eh, mut q) = (1.0f32, 1.0f32, 1.0f32, 1.0f32);
    for v in out.iter_mut() {
        let w = f64::from(rng.next());
        let chain = |s: &mut [Section; 2], v: f64| {
            let v = s[0].run(v);
            s[1].run(v)
        };
        let l = chain(&mut lo, w) as f32;
        let h = chain(&mut hi, w) as f32;
        let m = chain(&mut mid_lp, chain(&mut mid_hp, w)) as f32;
        *v += late * (l * el + m * em + h * eh) * (1.0 - q);
        el *= r[0];
        em *= r[1];
        eh *= r[2];
        q *= rb;
    }
}

/// The air's absorption as a fall in dB per second at `hz`: ISO 9613-1:1993's attenuation
/// coefficient (its §6 equations; 20 °C, 50 % relative humidity, 101.325 kPa) times the
/// speed of sound, 343.2 m/s. 0.94 dB/s at 500 Hz, 1.60 at 1 kHz, 3.39 at 2 kHz, 10.2 at
/// 4 kHz, 36.1 at 8 kHz — the same in any room, so the longer a room rings the more of its
/// top the air takes.
pub fn air_db_per_s(hz: f32) -> f32 {
    let f = f64::from(hz);
    let (t, t0, t01, hr) = (293.15f64, 293.15f64, 273.16f64, 50.0f64);
    let c = -6.8346 * math::powf(t01 / t, 1.261) + 4.6151;
    let h = hr * math::powf(10.0, c);
    let fr_o = 24.0 + 4.04e4 * h * (0.02 + h) / (0.391 + h);
    let fr_n = math::powf(t / t0, -0.5)
        * (9.0 + 280.0 * h * math::exp(-4.170 * (math::powf(t / t0, -1.0 / 3.0) - 1.0)));
    let a = 8.686
        * f
        * f
        * (1.84e-11 * math::powf(t / t0, 0.5)
            + math::powf(t / t0, -2.5)
                * (0.01275 * math::exp(-2239.1 / t) / (fr_o + f * f / fr_o)
                    + 0.1068 * math::exp(-3352.0 / t) / (fr_n + f * f / fr_n)));
    (a * 343.2) as f32
}

/// The air over two paths of a response by absolute time: short frames (512, hop 256,
/// √Hann both ways, which sums to one; the two real paths as one complex signal), each
/// frame's every frequency lowered by [`air_db_per_s`] times the frame's time from the
/// response's start — that gain carried from frame to frame by one multiplication per
/// frequency (each hop's own fall), not a power each time.
fn air(a: &mut Vec<f32>, b: &mut Vec<f32>, rate: f32) {
    const N: usize = 512;
    const HOP: usize = N / 2;
    let fft = crate::aula_fft::Fft::new(N);
    let win: Vec<f32> = (0..N)
        .map(|i| math::sin(std::f32::consts::PI * i as f32 / N as f32))
        .collect();
    let step: Vec<f32> = (0..=N / 2)
        .map(|k| math::db_to_gain(-air_db_per_s(k as f32 * rate / N as f32) * HOP as f32 / rate))
        .collect();
    let mut gain = vec![1.0f32; N / 2 + 1];
    let len = a.len().max(b.len());
    let (mut out_a, mut out_b) = (vec![0.0f32; len], vec![0.0f32; len]);
    let (mut re, mut im) = (vec![0.0f32; N], vec![0.0f32; N]);
    let at_of = |x: &[f32], at: isize| -> f32 {
        if at >= 0 {
            x.get(at as usize).copied().unwrap_or(0.0)
        } else {
            0.0
        }
    };
    let mut start: isize = -(HOP as isize);
    while start < len as isize {
        for i in 0..N {
            let at = start + i as isize;
            re[i] = at_of(a, at) * win[i];
            im[i] = at_of(b, at) * win[i];
        }
        fft.run(&mut re, &mut im, false);
        // The frame's time is (start + HOP) / rate: 0 for the first, a hop more each.
        for k in 0..=N / 2 {
            let g = gain[k];
            re[k] *= g;
            im[k] *= g;
            if k > 0 && k < N / 2 {
                re[N - k] *= g;
                im[N - k] *= g;
            }
            gain[k] *= step[k];
        }
        fft.run(&mut re, &mut im, true);
        for i in 0..N {
            let at = start + i as isize;
            if at >= 0 && (at as usize) < len {
                out_a[at as usize] += re[i] / N as f32 * win[i];
                out_b[at as usize] += im[i] / N as f32 * win[i];
            }
        }
        start += HOP as isize;
    }
    out_a.truncate(a.len());
    out_b.truncate(b.len());
    *a = out_a;
    *b = out_b;
}

/// Two springs, each an impulse round a loop: delay, a chain of all-passes, a low-pass.
fn springs(f: &Factory, rate: f32) -> Vec<Vec<f32>> {
    let len = (f.rt[0] * 1.1 * rate) as usize;
    let one = |delay_ms: f32, a: f32| -> Vec<f32> {
        const STAGES: usize = 80;
        let d = ((delay_ms / 1000.0 * rate) as usize).max(1);
        let g = math::powf(10.0f32, -3.0 * d as f32 / (f.rt[0] * rate));
        let mut line = vec![0.0f32; d];
        let mut pos = 0;
        let (mut xs, mut ys) = ([0.0f32; STAGES], [0.0f32; STAGES]);
        let lp_a = pole(4_500.0, rate);
        let (mut lp, mut hp_x, mut hp_y) = (0.0f32, 0.0f32, 0.0f32);
        let hp_r = math::exp(-std::f32::consts::TAU * 120.0 / rate);
        let mut out = vec![0.0f32; len];
        for (n, o) in out.iter_mut().enumerate() {
            lp += lp_a * (line[pos] - lp);
            let mut v = if n == 0 { 1.0 } else { 0.0 } + g * lp;
            for s in 0..STAGES {
                let y = a * v + xs[s] - a * ys[s];
                xs[s] = v;
                ys[s] = y;
                v = y;
            }
            line[pos] = v;
            pos = (pos + 1) % d;
            // A gentle high-pass: springs are thin.
            let y = hp_r * (hp_y + v - hp_x);
            hp_x = v;
            hp_y = y;
            *o = y;
        }
        fade_end(&mut out, rate);
        out
    };
    let a = one(f.spring_ms[0], 0.62);
    let b = one(f.spring_ms[1], 0.66);
    let lr: Vec<f32> = b.iter().map(|v| v * f.cross).collect();
    let rl: Vec<f32> = a.iter().map(|v| v * f.cross).collect();
    vec![a, lr, rl, b]
}

/// The last 10 % (at most 200 ms) faded out, so nothing ends on a cut.
fn fade_end(x: &mut [f32], rate: f32) {
    let n = x.len();
    let f = (n / 10).min((0.2 * rate) as usize).max(1);
    for i in 0..f {
        let g = math::cos(std::f32::consts::FRAC_PI_2 * (i + 1) as f32 / f as f32);
        x[n - f + i] *= g * g;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_response_is_finite_true_stereo_and_the_same_bits_twice() {
        for (i, f) in FACTORY.iter().enumerate() {
            let a = factory(i, 48_000.0);
            assert_eq!(a.format, Format::TrueStereo);
            assert_eq!(a.channels.len(), 4);
            assert!(
                a.channels.iter().flatten().all(|v| v.is_finite()),
                "{}",
                f.key
            );
            let peak = a
                .channels
                .iter()
                .flatten()
                .fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(peak > 0.01, "{} is silent", f.key);
            let b = factory(i, 48_000.0);
            assert!(a == b, "{} is not deterministic", f.key);
        }
    }

    #[test]
    fn longer_rooms_ring_longer() {
        let energy_after = |i: usize, s: f32| -> f64 {
            let ir = factory(i, 48_000.0);
            let from = (s * 48_000.0) as usize;
            ir.channels[0]
                .iter()
                .skip(from)
                .map(|v| (*v as f64) * (*v as f64))
                .sum()
        };
        let idx = |k: &str| FACTORY.iter().position(|f| f.key == k).unwrap();
        assert!(energy_after(idx("cathedral"), 1.0) > energy_after(idx("concert"), 1.0));
        assert!(energy_after(idx("concert"), 0.5) > energy_after(idx("small"), 0.5));
    }

    /// Round 51: the air's absorption is ISO 9613-1's — its Table 1 at 20 °C and 50 %
    /// relative humidity (0.44, 1.31, 2.73, 4.66, 9.86, 29.7 and 105 dB/km at 125 Hz …
    /// 8 kHz), times the speed of sound, to 2 %.
    #[test]
    fn the_air_is_iso_9613_1s() {
        for (hz, db_km) in [
            (125.0, 0.44),
            (250.0, 1.31),
            (500.0, 2.73),
            (1_000.0, 4.66),
            (2_000.0, 9.86),
            (4_000.0, 29.7),
            (8_000.0, 105.0),
        ] {
            let want = db_km / 1000.0 * 343.2;
            let got = air_db_per_s(hz);
            assert!(
                (got / want - 1.0).abs() < 0.02,
                "{hz} Hz: {got} dB/s against {want}"
            );
        }
    }

    /// Round 51 (`docs/round51/aula-bands.md`): a hall's highs die sooner than its lows, by
    /// the air — the concert hall's response over 3 kHz falls at least 6 dB a second faster
    /// than its response under 1 kHz (the air alone takes 10 dB/s at 4 kHz and 36 at
    /// 8 kHz); the small rooms, the plates and the springs keep the first generator.
    #[test]
    fn a_halls_highs_die_sooner_by_the_air() {
        use crate::aula_shape::bands;
        let slope = |v: &[f32], seconds: f32, from: f32, to: f32| -> f32 {
            // dB per second over [from, to] of the response, least squares.
            let n = v.len();
            let pts: Vec<(f32, f32)> = (0..n)
                .map(|i| (seconds * i as f32 / (n - 1) as f32, v[i]))
                .filter(|(t, x)| *t >= from && *t <= to && *x > 0.0)
                .map(|(t, x)| (t, 20.0 * math::log10(x)))
                .collect();
            let m = pts.len() as f32;
            let (sx, sy) = pts.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1));
            let (sxx, sxy) = pts
                .iter()
                .fold((0.0, 0.0), |a, p| (a.0 + p.0 * p.0, a.1 + p.0 * p.1));
            (m * sxy - sx * sy) / (m * sxx - sx * sx)
        };
        let idx = |k: &str| FACTORY.iter().position(|f| f.key == k).unwrap();
        let hall = factory(idx("concert"), 48_000.0);
        let (lows, highs) = bands(&hall, 200);
        let s = hall.seconds();
        let (lo, hi) = (slope(&lows, s, 0.2, 1.2), slope(&highs, s, 0.2, 1.2));
        assert!(hi < lo - 6.0, "highs {hi} dB/s against lows {lo}");
        assert!(FACTORY[idx("concert")].air && !FACTORY[idx("studio")].air);
        assert!(FACTORY
            .iter()
            .filter(|f| matches!(f.family, Family::Plate | Family::Spring))
            .all(|f| !f.air));
    }

    /// The RT60 the editor prints is the middle's as heard: the surfaces' with the air's
    /// share for a response with the air, the description's own for the others.
    #[test]
    fn the_printed_time_is_the_middles_as_heard() {
        let idx = |k: &str| FACTORY.iter().position(|f| f.key == k).unwrap();
        let hall = &FACTORY[idx("concert")];
        assert!(hall.heard_rt() < hall.rt[1] && hall.heard_rt() > 0.9 * hall.rt[1]);
        let studio = &FACTORY[idx("studio")];
        assert_eq!(studio.heard_rt(), studio.rt[1]);
    }
}
