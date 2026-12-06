//! **The struck plate as the kit plays it** (round 45, ADR 0174): the mode set, the exact
//! resonator and the band field of its parent module, put together into one voice that a kit
//! piece can strike, choke and render — with the weights the recordings measured, a strike that
//! knows *where* it lands and *how hard*, and two lanes.
//!
//! Until this file the plate was assembled by hand inside an ignored test
//! (`the_rides_first_sound`) and reached nothing. What moved here from it is the same arithmetic,
//! and it is held to it: built from the same spec, struck once at the bow at the reference
//! velocity, this voice's close lane is that render's own (`a_plate_voice_is_the_render_the_owner_heard`).
//!
//! What a strike is, and what each part of it stands on:
//!
//! - **the level** is a force, read from the piece's own level law (`force_db`), calibrated so
//!   the plate's first 80 ms follow the recorded table's from the softest stroke to the hardest
//!   (`the_ride_follows_the_recorded_ride_s_level_law`) — the drums' rule (ADR 0168);
//! - **the colour** is the contact's: a stick on bronze is a Hertz contact whose length goes as
//!   the speed to the −1/5 (`t_c ∝ v^−1/5`; DESIGN §1.6–1.7), and the speed spans ×19.7 over a
//!   ride tip's ladder (gap-speed). The measured weights already carry the contact of a middle
//!   stroke (`M19`: never count it twice), so a stroke is given only the **ratio** of its own
//!   contact's spectrum to that one — brighter when harder, by about 5 dB at 16 kHz across the
//!   ladder, which is the +4 to +6 dB of "the contact's shortening" the study measured. A linear
//!   plate with this is no longer the same colour at every velocity, which round 43 refused to
//!   pretend it was;
//! - **where it lands** is a zone — the bow (where the lines were measured), the bell, the edge —
//!   and a zone is a different **drive** of the same modes, never a different plate (DESIGN §3.1:
//!   one mode set, one bank). Each zone's drive is the bow's times the recordings' own
//!   third-octave difference between that zone's sustain and the bow's
//!   (`pulsus_struck_plate_zones_data.rs`), times a fresh draw per mode of the strike point's
//!   own scatter: a mode shape read at another radius is another number. That draw is a
//!   stand-in for the zone shapes (`M22`) and it is named as one;
//! - **the two lanes**: the close microphone's weights (`near`) are the main and the
//!   overhead's (`side`) the side, brought to the main's energy so a pair hears a plate as wide
//!   as it is and a mono microphone (which takes the main, `one_source`) hears the plate.
//!
//! **A choke is a hand on the rim** (DESIGN §3.2): while it is on, every mode's decay is the
//! hand's, and a stroke lifts it. **And the plate comes to rest**: once nothing it holds is
//! within [`QUIET_DB`] of its loudest, it stops — decided on the absolute sample grid, so any
//! chunking renders the same bits.
//!
//! Off the audio thread: [`Plate::new`] builds the set, poles the bank and draws the zones. On it:
//! a strike, a choke, a render and the rest allocate nothing and iterate a bounded number of times.

use super::bank::Bank;
use super::field::{Field, BANDS};
use super::{ladder, Line, Mode, Spec};
use crate::math;
use crate::pulsus::measured::law::LAW_VELS;

/// Where a stroke lands: the bow, the bell, the edge.
pub(crate) const ZONES: usize = 3;
pub(crate) const BOW: usize = 0;
pub(crate) const BELL: usize = 1;
pub(crate) const EDGE: usize = 2;

/// A plate stops once nothing it holds is within this much of the loudest it has been (dB). The
/// bank's own cull lets each mode go 220 dB down, which is a ride ringing for most of a minute;
/// this is where the kit stops computing it. A plate struck again is whole again.
pub(crate) const QUIET_DB: f32 = -100.0;
/// How often the plate asks whether it is quiet, on the absolute count of its samples.
const QUIET_EVERY: u64 = 256;
/// The decay a hand on the rim leaves every mode (s): Pulsus's own `CHOKE_T60`, which DESIGN §3.2
/// derived a hand's resistance for (121 N·s/m at a ride's rim, inside a hand's 10–100 × a few).
const CHOKE_T60: f64 = 0.05;

/// The contact of the stroke the weights were measured with: the tip's median width (159 µs,
/// gap-speed) at a middle velocity, and the speed ladder a ride tip spans over 1–127 (×19.7).
const T_REF: f64 = 160.0e-6;
const VEL_REF: f32 = 80.0;
const SPEED_SPAN: f64 = 19.7;

/// What a zone is against the bow: dB of drive per third octave (Hz, dB), read on log frequency
/// and held flat outside, and the strike point's own scatter per mode (dB; 0 for the bow, whose
/// draw is already inside the measured levels).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ZoneShape {
    pub drive_db: &'static [(f64, f32)],
    pub scatter_db: f64,
}

/// A plate as the kit has it: what it is, where it can be struck, and how hard each velocity is.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PlateDef {
    pub spec: &'static Spec,
    /// The weights the lanes are read with: the per-third-octave curve of what a mode no line
    /// reached is worth, per lane, over the lines (Hz, near dB, side dB).
    pub top: &'static [(f64, f32, f32)],
    pub zones: [ZoneShape; ZONES],
    /// The force at each of [`LAW_VELS`], dB re 1 N.
    pub force_db: [f32; 17],
    // r45:tympanum — the bell family (round 45, second pass).
    /// The bell's **own family of modes** (round 45): another set in the same bank, with the
    /// lines, decays and weights the bell's own takes measured, struck by a bell stroke when
    /// [`Plate::set_bell_family`] is on and by nothing else. `None` for a plate without a bell.
    pub bell: Option<Family>,
}

/// A family of modes of its own in a plate's bank: what a stroke at one zone leaves ringing when
/// that zone's recordings say it is not the bow's modes driven another way (the ride's bell:
/// its lines ring 2–4× longer under 650 Hz and 20–35 % shorter over 850 Hz than the same
/// frequencies do after a bow stroke, `docs/round45/tympanum.md`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Family {
    pub spec: &'static Spec,
    /// What a mode no line reached is worth over the lines, per lane, as [`PlateDef::top`].
    pub top: &'static [(f64, f32, f32)],
    /// The force at each of [`LAW_VELS`], dB re 1 N, when the family is what a stroke plays.
    pub force_db: [f32; 17],
    /// What a stroke of this family sets off in the field besides its modes: per third octave,
    /// (Hz, share of the band's modal energy at the strike in dB, time constant in ms).
    pub glow: &'static [(f64, f32, f32)],
}

/// The row of [`Plate`]'s drives a bell stroke reads when the bell family is on.
const BELL_OWN: usize = ZONES;
/// The family's draws are its own: a strike elsewhere and the lanes it was measured through.
const FAMILY_SALT: u64 = 0x0B11_0000_0000_0000;

/// One struck plate.
pub(crate) struct Plate {
    bank: Bank,
    field: Field,
    near_e: [f32; BANDS],
    side_e: [f32; BANDS],
    /// Each mode's drive at each zone (zone-major), 1/kg, at the reference contact.
    drives: Vec<f32>,
    /// Each mode's frequency as built (for the contact's colour).
    hz: Vec<f32>,
    all: usize,
    side_k: f32,
    force_db: [f32; 17],
    /// The force waiting for the next sample, and whether that sample is a strike's.
    pending: f32,
    struck: bool,
    sounding: bool,
    /// The loudest the plate has been since it was last at rest, and its samples since then.
    peak: f32,
    count: u64,
    ratio: f64,
    decay: f64,
    /// A hand on the rim, and the decay factor it leaves (the longest mode at [`CHOKE_T60`]).
    held: bool,
    choke: f64,
    /// Whether a bell stroke plays the bell's own family (its row of `drives`, and its force
    /// law) or the bow's modes driven as the bell zone's table says (round 45's first pass).
    family: bool,
    family_force_db: [f32; 17],
}

/// A lognormal-ish normal from a salt and a count: twelve uniforms, mean 0, sd 1.
fn normal(salt: u64, i: usize) -> f64 {
    let mut s = 0.0;
    for j in 0..12u64 {
        let mut z = (salt ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
            .wrapping_add(j.wrapping_mul(0xA076_1D64_78BD_642F))
            .wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        s += ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64;
    }
    s - 6.0
}

/// A curve of (Hz, dB) at `hz`, on log frequency, held flat outside its ends.
pub(crate) fn read_curve(c: &[(f64, f64)], hz: f64) -> f64 {
    let n = c.len();
    if n == 0 {
        return 0.0;
    }
    if hz <= c[0].0 || n < 2 {
        return c[0].1;
    }
    if hz >= c[n - 1].0 {
        return c[n - 1].1;
    }
    for i in 1..n {
        if hz < c[i].0 {
            let x = math::log2(hz / c[i - 1].0) / math::log2(c[i].0 / c[i - 1].0);
            return c[i - 1].1 + x * (c[i].1 - c[i - 1].1);
        }
    }
    c[n - 1].1
}

/// Half-octave groups of the lines' levels in one lane: (the lines' geometric mean frequency,
/// their median level, their weakest level). See `the_rides_first_sound` for why each choice.
fn line_bins(lines: &[Line], pick: fn(&Line) -> f32) -> Vec<(f64, f64, f64)> {
    let mut bins: Vec<(i64, Vec<f64>, Vec<f64>)> = Vec::new();
    for l in lines {
        let v = pick(l);
        if !v.is_finite() {
            continue;
        }
        let b = (math::log2(l.hz / 63.0) * 2.0).floor() as i64;
        match bins.iter_mut().find(|(k, _, _)| *k == b) {
            Some((_, xs, fs)) => {
                xs.push(v as f64);
                fs.push(math::log2(l.hz));
            }
            None => bins.push((b, vec![v as f64], vec![math::log2(l.hz)])),
        }
    }
    bins.sort_by_key(|(b, _, _)| *b);
    bins.iter()
        .map(|(_, xs, fs)| {
            let mut xs = xs.clone();
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let mid = if xs.len() % 2 == 1 {
                xs[xs.len() / 2]
            } else {
                0.5 * (xs[xs.len() / 2 - 1] + xs[xs.len() / 2])
            };
            let fbar = fs.iter().sum::<f64>() / fs.len() as f64;
            (math::exp2(fbar), mid, xs[0])
        })
        .collect()
}

/// The contact's spectrum at `x = f·T`, against DC: a smooth second-order fall past
/// `f T ≈ 0.65`, which is where a half-sine of width `T` is 3 dB down (its exact form has nulls
/// a real stick's does not have; this is its envelope).
fn contact(x: f64) -> f64 {
    let r = x / 0.65;
    1.0 / (1.0 + r * r * r * r).sqrt()
}

/// A sign from a salt and a count.
fn sign(salt: u64, i: usize) -> f64 {
    if normal(salt, i) > 0.0 {
        1.0
    } else {
        -1.0
    }
}

/// One set's drives and lanes: `modes` as the bank holds them over `range`, in the set's order
/// (the bank leaves out only what the rate cannot carry, so each mode's draws stay its own
/// whatever the rate). Each mode's frequency and its drive at the set's own reference stroke go
/// into `hz_of` and `own`. `salt` is 0 for the plate's own set — the draws the owner heard — and
/// another for a family, whose strike and lanes are measured elsewhere.
#[allow(clippy::too_many_arguments)]
fn fill(
    bank: &mut Bank,
    spec: &Spec,
    top: &[(f64, f32, f32)],
    modes: &[Mode],
    range: std::ops::Range<usize>,
    salt: u64,
    hz_of: &mut [f32],
    own: &mut [f32],
) {
    let g = spec.geometry();
    // One mode's mass, from the geometry: half the plate's for a shape normalised to 1.
    let mass = spec.rho * g.h * g.s / 2.0;
    let curve = |pick: fn(&Line) -> f32, top_of: fn(&(f64, f32, f32)) -> f32| -> Vec<(f64, f64)> {
        line_bins(spec.lines, pick)
            .iter()
            .map(|b| (b.0, b.1))
            .chain(top.iter().filter_map(|r| {
                let v = top_of(r);
                v.is_finite().then_some((r.0, v as f64))
            }))
            .collect()
    };
    let floor = |pick: fn(&Line) -> f32| -> Vec<(f64, f64)> {
        line_bins(spec.lines, pick)
            .iter()
            .map(|b| (b.0, b.2))
            .collect()
    };
    let (near_c, side_c) = (curve(|l| l.near_db, |r| r.1), curve(|l| l.side_db, |r| r.2));
    let (near_f, side_f) = (floor(|l| l.near_db), floor(|l| l.side_db));
    // The strike's own share of the measured 8.4 dB per-mode scatter, and the microphone's
    // (`the_rides_first_sound`: the net scatter is both together).
    let sd = 8.4 / 8.685_889_638_065_035 / std::f64::consts::SQRT_2;
    let mut j = range.start;
    for (i, m) in modes.iter().enumerate() {
        if j >= range.end {
            break;
        }
        let (hz, _) = bank.built_at(j);
        if hz != m.hz {
            continue;
        }
        let hz = hz as f64;
        let w0 = std::f64::consts::TAU * hz;
        // The plate's own wavenumber, and a 2 mm tip against it.
        let k = (spec.rho * g.h * w0 * w0 / g.d).sqrt().sqrt();
        let aperture = math::exp(-0.5 * (k * 0.002) * (k * 0.002));
        let phi = math::exp(sd * normal(salt ^ 0x51A1_0000, i)) * sign(salt ^ 0x51B1_0000, i);
        let drive = (phi * aperture / mass) as f32;
        bank.set_drive(j, drive);
        own[j] = drive;
        hz_of[j] = m.hz;
        let gi = bank.g_at(j) as f64;
        let lane = |db: f64, s: u64| -> f32 {
            if gi == 0.0 {
                return 0.0;
            }
            (math::powf(10.0f64, db / 20.0) / gi * sign(salt ^ s, i)) as f32
        };
        // A mode no line reached cannot have been louder than the weakest line of its own
        // half octave (`M17`); over the lines (2.9 kHz) the residual curve stands alone.
        let cap = |f: &[(f64, f64)], v: f64| -> f64 {
            if f.is_empty() || hz > 2_900.0 {
                v
            } else {
                v.min(read_curve(f, hz) + 2.0)
            }
        };
        let near_db = if m.near_db.is_finite() {
            m.near_db as f64
        } else {
            cap(
                &near_f,
                read_curve(&near_c, hz) + 8.4 * normal(salt ^ 0x51A2_0000, i),
            )
        };
        let side_db = if m.side_db.is_finite() {
            m.side_db as f64
        } else {
            cap(
                &side_f,
                read_curve(&side_c, hz) + 8.4 * normal(salt ^ 0x51A3_0000, i),
            )
        };
        bank.set_lane(j, lane(near_db, 0x51B2_0000), lane(side_db, 0x51B3_0000));
        j += 1;
    }
}

impl Plate {
    /// Build the plate for `rate`. Off the audio thread: it generates the set (and the bell's
    /// family, appended after it in the same bank), poles the bank and draws every zone's drive.
    pub(crate) fn new(def: &PlateDef, rate: f64) -> Plate {
        let spec = def.spec;
        let fmax = (0.45 * rate).min(20_000.0);
        let modes = ladder(spec, fmax);
        // The bell's family goes **after** the bow's modes: a mode at rest adds `w·0` and the
        // cull lets the trailing silent ones go first, so a stroke that never drives the family
        // renders the bits it rendered without it.
        let fam_modes = def.bell.map(|b| ladder(b.spec, fmax)).unwrap_or_default();
        let mut set = modes.clone();
        set.extend_from_slice(&fam_modes);
        let mut bank = Bank::new(&set, rate);
        bank.set_wander(spec.wander_db as f32, spec.wander_hz as f32);
        let all = bank.built();
        let bow_end = modes
            .iter()
            .filter(|m| super::bank::playable(m.hz, m.sigma, rate))
            .count()
            .min(all);
        let mut hz_of = vec![0.0f32; all];
        let mut own = vec![0.0f32; all];
        fill(
            &mut bank,
            spec,
            def.top,
            &modes,
            0..bow_end,
            0,
            &mut hz_of,
            &mut own,
        );
        if let Some(b) = def.bell {
            fill(
                &mut bank,
                b.spec,
                b.top,
                &fam_modes,
                bow_end..all,
                FAMILY_SALT,
                &mut hz_of,
                &mut own,
            );
        }
        // The side lane brought to the main's energy: each mode rings `(w g)^2 / (2 sigma)`.
        let energy = |bank: &Bank, r: std::ops::Range<usize>| -> (f64, f64, f64) {
            let (mut em, mut es, mut longest) = (0.0f64, 0.0f64, 0.0f64);
            for i in r {
                let (_, sig) = bank.built_at(i);
                let (w, v) = bank.lane_at(i);
                let gi = bank.g_at(i) as f64;
                let s = (sig as f64).max(1.0e-6);
                em += (w as f64 * gi) * (w as f64 * gi) / s;
                es += (v as f64 * gi) * (v as f64 * gi) / s;
                longest = longest.max(6.907_755 / s);
            }
            (em, es, longest)
        };
        let (em, es, longest) = energy(&bank, 0..bow_end);
        let side_k = if es > 0.0 {
            (em / es).sqrt() as f32
        } else {
            0.0
        };
        // The family's side to its own main's energy, under the one `side_k` every mode's side
        // is multiplied by on its way out.
        let (fm, fs, _) = energy(&bank, bow_end..all);
        if fs > 0.0 && side_k > 0.0 {
            let k = ((fm / fs).sqrt() / side_k as f64) as f32;
            for i in bow_end..all {
                let (w, v) = bank.lane_at(i);
                bank.set_lane(i, w, v * k);
            }
        }
        // Every zone's drive of the bow's modes: the bow's, the zone's measured difference, and
        // its own draw; the family's modes are driven by none of them. And one more row, the
        // bell's own stroke: its family and none of the bow's modes.
        let mut drives = vec![0.0f32; (ZONES + 1) * all];
        for (z, shape) in def.zones.iter().enumerate() {
            let curve: Vec<(f64, f64)> =
                shape.drive_db.iter().map(|&(f, d)| (f, d as f64)).collect();
            let s = shape.scatter_db / 8.685_889_638_065_035;
            for i in 0..bow_end {
                let lift = math::powf(10.0f64, read_curve(&curve, hz_of[i] as f64) / 20.0);
                // A fresh draw a mode, with its power kept: `E[exp(2 s N - 2 s^2)] = 1`.
                let draw = if s > 0.0 {
                    math::exp(s * normal(0x20E5_0000 + z as u64, i) - s * s)
                        * sign(0x20E6_0000 + z as u64, i)
                } else {
                    1.0
                };
                drives[z * all + i] = (own[i] as f64 * lift * draw) as f32;
            }
        }
        drives[BELL_OWN * all + bow_end..(BELL_OWN + 1) * all].copy_from_slice(&own[bow_end..all]);
        let mut field = Field::new(rate, spec.salt);
        field.set_gains(spec.click_db, spec.floor_db);
        field.set_glow(def.bell.map(|b| b.glow).unwrap_or(&[]));
        Plate {
            bank,
            field,
            near_e: [0.0; BANDS],
            side_e: [0.0; BANDS],
            drives,
            hz: hz_of,
            all,
            side_k,
            force_db: def.force_db,
            pending: 0.0,
            struck: false,
            sounding: false,
            peak: 0.0,
            count: 0,
            ratio: 1.0,
            decay: 1.0,
            held: false,
            choke: (CHOKE_T60 / longest.max(CHOKE_T60)).max(1.0e-3),
            family: false,
            family_force_db: def.bell.map(|b| b.force_db).unwrap_or(def.force_db),
        }
    }

    /// The force a velocity asks for, newtons: the level law read between its velocities.
    pub(crate) fn force(&self, vel: f32) -> f32 {
        Self::force_on(&self.force_db, vel)
    }

    /// The force a level law gives a velocity, read between the law's velocities.
    fn force_on(law: &[f32; 17], vel: f32) -> f32 {
        let v = vel.clamp(LAW_VELS[0], LAW_VELS[16]);
        let j = LAW_VELS.iter().position(|x| *x >= v).unwrap_or(16).max(1);
        let x = (v - LAW_VELS[j - 1]) / (LAW_VELS[j] - LAW_VELS[j - 1]);
        let db = law[j - 1] + x * (law[j] - law[j - 1]);
        math::powf(10.0f32, db / 20.0)
    }

    /// The contact's length at a velocity: `t_c ∝ v^(-1/5)` on the speed ladder.
    pub(crate) fn contact_s(vel: f32) -> f64 {
        let x = (vel.clamp(1.0, 127.0) - VEL_REF) as f64 / (126.0 * 5.0);
        T_REF * math::powf(SPEED_SPAN, -x)
    }

    /// Retune and re-damp (the piece's tuning and ring), only when they change.
    pub(crate) fn voice(&mut self, ratio: f64, decay: f64) {
        if ratio == self.ratio && decay == self.decay {
            return;
        }
        self.ratio = ratio;
        self.decay = decay;
        let d = if self.held { decay * self.choke } else { decay };
        self.bank.voice(ratio, d);
    }

    /// A stroke at `vel` (1–127) on `zone`, with `force` newtons (the level law's, unless a
    /// caller knows better). Allocation-free: one pass over the modes for the contact's colour.
    pub(crate) fn strike_with(&mut self, vel: f32, zone: usize, force: f32) {
        let z = zone.min(ZONES - 1);
        let t = Self::contact_s(vel);
        let row = if z == BELL && self.family {
            BELL_OWN
        } else {
            z
        };
        let base = row * self.all;
        for i in 0..self.all {
            let f = self.hz[i] as f64 * self.ratio;
            let c = contact(f * t) / contact(f * T_REF);
            self.bank.set_drive(i, self.drives[base + i] * c as f32);
        }
        if self.held {
            // The hand lifts for the stroke.
            self.held = false;
            self.bank.voice(self.ratio, self.decay);
        }
        self.bank.wake();
        self.field.strike();
        if row == BELL_OWN {
            self.field.strike_glow();
        }
        self.pending += force;
        self.struck = true;
        self.sounding = true;
    }

    pub(crate) fn strike(&mut self, vel: f32, zone: usize) {
        let f = if zone == BELL && self.family {
            Self::force_on(&self.family_force_db, vel)
        } else {
            self.force(vel)
        };
        self.strike_with(vel, zone, f);
    }

    /// Whether a bell stroke plays the bell's own family of modes (round 45, second pass) or
    /// the bow's modes driven as the bell zone's table says (the first pass, and the default
    /// until the owner has heard both). Takes effect from the next stroke.
    pub(crate) fn set_bell_family(&mut self, on: bool) {
        self.family = on;
    }

    /// A hand on the rim: every mode dies as a hand makes it, until the next stroke.
    pub(crate) fn choke(&mut self) {
        if self.held || !self.sounding {
            return;
        }
        self.held = true;
        self.bank.voice(self.ratio, self.decay * self.choke);
    }

    /// Whether it is sounding.
    pub(crate) fn active(&self) -> bool {
        self.sounding
    }

    /// Silence, at once, and **as new**: what a kit's reset (a seek, a render's start) gives, so
    /// a song renders the same bits from wherever it starts.
    pub(crate) fn reset(&mut self) {
        self.bank.renew();
        self.field.renew();
        self.stop();
    }

    /// At rest by itself: the same plate, its modes' wander going on from where it was (as a
    /// drum's strokes go on being counted), only no longer computed.
    fn stop(&mut self) {
        self.bank.rest();
        self.field.rest();
        self.pending = 0.0;
        self.struck = false;
        self.sounding = false;
        self.peak = 0.0;
        self.count = 0;
        if self.held {
            self.held = false;
            self.bank.voice(self.ratio, self.decay);
        }
    }

    /// One sample of both lanes: the main (the close microphone's weights) and the side.
    fn tick(&mut self) -> (f32, f32) {
        let f = self.pending;
        self.pending = 0.0;
        let (m, s) = self.bank.step(f);
        // On the field's grid, **and on the strike itself**: the click must be at the strike.
        if self.bank.gather_now() || self.struck {
            self.struck = false;
            self.bank.band_energy(&mut self.near_e, &mut self.side_e);
            self.field.drive(&self.near_e, &self.side_e);
        }
        let (fm, fs) = self.field.tick();
        (m + fm, (s + fs) * self.side_k)
    }

    /// Render `main.len()` frames of both lanes (overwriting them). Returns whether it sounded.
    pub(crate) fn render(&mut self, main: &mut [f32], side: &mut [f32]) -> bool {
        if !self.sounding {
            return false;
        }
        let quiet = math::powf(10.0f32, QUIET_DB / 20.0);
        let n = main.len().min(side.len());
        for k in 0..n {
            if !self.sounding {
                main[k] = 0.0;
                side[k] = 0.0;
                continue;
            }
            let (a, b) = self.tick();
            main[k] = a;
            side[k] = b;
            self.count += 1;
            if self.count.is_multiple_of(QUIET_EVERY) && self.pending == 0.0 {
                let l = self.bank.loudest();
                self.peak = self.peak.max(l);
                if l <= quiet * self.peak {
                    self.stop();
                }
            }
        }
        true
    }

    /// Modes built, and live now (for the cost's own counters).
    pub(crate) fn built(&self) -> usize {
        self.all
    }
    pub(crate) fn live(&self) -> usize {
        self.bank.live()
    }
}

impl Clone for Plate {
    fn clone(&self) -> Plate {
        Plate {
            bank: self.bank.clone(),
            field: self.field.clone(),
            near_e: self.near_e,
            side_e: self.side_e,
            drives: self.drives.clone(),
            hz: self.hz.clone(),
            all: self.all,
            side_k: self.side_k,
            force_db: self.force_db,
            pending: self.pending,
            struck: self.struck,
            sounding: self.sounding,
            peak: self.peak,
            count: self.count,
            ratio: self.ratio,
            decay: self.decay,
            held: self.held,
            choke: self.choke,
            family: self.family,
            family_force_db: self.family_force_db,
        }
    }
}

#[cfg(test)]
#[path = "pulsus_struck_plate_voice_tests.rs"]
mod tests;
