//! **The struck plate's mode set** — the first part of model 7's cymbals (round 43/44, the
//! design in `research/cymbals-model7/design/DESIGN.md`, the measurements that corrected it in
//! `research/cymbals-model7/reports/measured-identification-limit.md`).
//!
//! A cymbal is not a drum and its modes cannot be listed. Only **4–13 %** of its lines are
//! nameable from a recording, and round 43 measured why, before any of this was written: at
//! this ride's own modal density (87.5 modes a kilohertz) the band under 3 kHz holds of the
//! order of 260 modes, while an ESPRIT of order 160 can describe 80 — so the per-band share of
//! energy the identified modes carry swings from 98 % at 315 Hz to 0 % at 1 kHz **in all three
//! microphones at once**, which is the analysis running out of room and not the instrument. So
//! the set is **generated**, and these are the laws it is generated from, each with the
//! measurement behind it:
//!
//! - **Two numbers a plate** — its diameter and its mass — and everything else derived
//!   (DESIGN.md §1.3). `E` is not fitted to the lines: the trusted `(m,0)` ladder for a 20-inch
//!   ride lands at 16.6–147 Hz while the identified lines begin at 79, so two of five members
//!   are inside the data and chance ties the best fit **48.5 %** of the time. It is nominal,
//!   carrying ±2.5 % in every frequency.
//! - **The identified lines carry the low end**, where they are sparse and real, and the
//!   lattice takes over above them.
//! - **Interleaved repelled families, never a lattice and never a Poisson draw** (`families`):
//!   within a family the spacings are Wigner's, between families nothing is coordinated. The
//!   lattice this replaced is kept in the history because its failure is instructive - it put
//!   every centre 22.9 Hz apart to within +-40 %, so the only beats a listener could hear were
//!   the doublet splits and the render's wobble piled into one rate.
//! - The old note, left for the record: the measured gap distributions have sd/mean
//!   well under 1 and *zero* gaps under 0.5 Hz in 40 of 40 band cells (level repulsion in a
//!   chaotic plate), where a Poisson draw at this density would put a third of the modes within
//!   a hertz of a neighbour.
//! - **Every generated mode is a split pair**, because without the splits the hum is dead.
//!   Round 43 measured the law the design had only estimated: nine pairs that can be told from
//!   a neighbour (their gap under a fifth of the local spacing), 115–480 Hz, are split by a
//!   constant **0.81 % — 14.3 ± 2.1 cents** — and the fraction is twice as tight as any
//!   constant number of hertz (sd/mean 0.15 against 0.34).
//! - **The damping is per plate and not one law**, with a maximum ring around 700 Hz–1.4 kHz
//!   falling by more than a decade above it (measured: 13.9 s at 710 Hz against 0.98 s at
//!   11.2 kHz). A single `sigma(f)` of the kind the drums use cannot bend like that.
//!
//! Nothing here allocates on the audio thread: a plate's ladder is built once, beside the kit.

// The set is built and [`bank::Bank`] plays it, but nothing outside these files' own tests
// reaches either yet: the strike through the drum's Hunt-Crossley contact, the zone shapes that
// fill the two observation lanes, and the wiring into `struck::kit` are the next delivery, and
// this attribute goes with them. Kept narrow on purpose — the set and the resonator are the
// parts most likely to be wrong, so they land first and alone, held by nine tests and
// twenty-four.
#![allow(dead_code)]

use crate::math;

/// The share of the mean thickness that carries the **modal density** — an experiment's knob
/// while round 43 settles it (see `geometry`). 0.94 is what the design assumed.
pub(crate) const DENSITY_H: f64 = 0.94;

/// The range the mode set is always drawn over, whatever top a caller asks for. Above the band,
/// so no plate is ever cut short by it, and fixed, so a set built to one top is the low end of a
/// set built to another.
const LADDER_TO: f64 = 24_000.0;

/// The resonator that plays a set: one exact (impulse-invariant) step a sample, f32 poles,
/// both observation lanes.
#[path = "pulsus_struck_plate_bank.rs"]
pub(crate) mod bank;
/// The broadband part of a cymbal: most of why one sounds like metal and not like a bank of
/// tones. Measured, and driven by the modes band by band.
#[path = "pulsus_struck_plate_field.rs"]
pub(crate) mod field;
/// The ride's identified lines and the weight each microphone measured for them (generated).
#[path = "pulsus_struck_plate_ride_data.rs"]
pub(crate) mod ride_data;

pub(crate) use ride_data::Line;

// r45:tympanum — the plate in the kit (ADR 0174).
/// The bell's own lines, decays and weights, as its takes measured them (generated).
#[path = "pulsus_struck_plate_bell_data.rs"]
pub(crate) mod bell_data;
/// The bell's attack, as a burst a band (generated).
#[path = "pulsus_struck_plate_bell_glow_data.rs"]
pub(crate) mod bell_glow_data;
/// The plate as the kit plays it: the set, the bank and the field as one voice, struck by zone
/// and velocity, choked by a hand, two lanes.
#[path = "pulsus_struck_plate_voice.rs"]
pub(crate) mod voice;
/// Where a ride is struck, as a drive: each zone against the bow (generated).
#[path = "pulsus_struck_plate_zones_data.rs"]
pub(crate) mod zones_data;

/// The scatter a mode's drive has from one place struck to another, dB: the measured 8.4 dB per
/// mode (gap-density) is the strike and the microphone together, so a strike's own is
/// `8.4/sqrt(2)`, and the ratio of two independent strikes' is that times `sqrt(2)` again.
const ZONE_SCATTER_DB: f64 = 8.4;

/// The ride as the kit has it (round 45): its spec and lanes as `the_rides_first_sound` heard
/// them, the bell and the edge as the recordings' own difference from the bow, and the force at
/// each velocity that puts its first 80 ms on the recorded ride's level law
/// (`the_struck_ride_follows_the_recorded_ride_s_level_law` holds it; `ride_force_dump` prints
/// it again from both renders).
pub(crate) const RIDE_PLATE: voice::PlateDef = voice::PlateDef {
    spec: &RIDE,
    top: ride_data::RIDE_TOP,
    zones: [
        voice::ZoneShape {
            drive_db: &[],
            scatter_db: 0.0,
        },
        voice::ZoneShape {
            drive_db: zones_data::BELL,
            scatter_db: ZONE_SCATTER_DB,
        },
        voice::ZoneShape {
            drive_db: zones_data::EDGE,
            scatter_db: ZONE_SCATTER_DB,
        },
    ],
    // `ride_force_dump`, 2026-12-05: the recorded ride's first 80 ms (model 6) less the plate's
    // at 1 N, at each of the law's velocities (one pass is exact: the plate is linear in force).
    force_db: [
        -72.71, -67.60, -61.85, -56.09, -50.23, -47.04, -43.73, -41.49, -39.37, -37.75, -35.58,
        -35.47, -34.39, -33.22, -31.85, -30.00, -29.29,
    ],
    bell: Some(voice::Family {
        spec: &RIDE_BELL,
        top: bell_data::BELL_TOP,
        // `bell_force_dump`: the recorded ride's bell (model 6) over its first 80 ms less the
        // family's at 1 N, at each of the law's velocities.
        force_db: BELL_FORCE_DB,
        // `tools/tympanum-phys/bell_glow.py`: the bell's attack, which its lines do not hold.
        glow: bell_glow_data::BELL_GLOW,
    }),
};

// r45:tympanum — the bell family (round 45, second pass).
/// The bell's band decays over its lines against the bow's, the same measure on both
/// (`tools/tympanum-phys/bell_shape.py --decay`, every take, 3.2-12.7 kHz): 0.82, 0.76, 0.80,
/// 0.92, 0.85, 0.85, 0.91, mean 0.844. Under 3 kHz the bell's own lines carry their own decays.
const BELL_T60_RATIO: f64 = 0.844;

/// The force of a bell stroke at each of the law's velocities, when the family plays it.
const BELL_FORCE_DB: [f32; 17] = [
    -72.71, -67.60, -61.85, -56.09, -50.23, -47.04, -43.73, -41.49, -39.37, -37.75, -35.58, -35.47,
    -34.39, -33.22, -31.85, -30.00, -29.29,
];

/// **The ride as a bell stroke leaves it** (round 45): the same plate - its geometry, its
/// families, its splits, its wander and its salt, so every mode no line reached is where the
/// bow's is - with the **bell's** identified lines anchored on it, carrying the bell's own
/// decays and weights, and over the lines the bow's law shortened by what the bell's bands
/// measure.
///
/// Why a family of its own and not another drive of the bow's modes: of the bell's 67 lines
/// with a believed decay, 40 are the bow's lines to within 1.3 Hz (most to 0.3) and ring
/// 1.6-4.9 times longer than the bow reads them under 410 Hz and 0.46-0.8 times as long over
/// 850 Hz. One frequency with two decays is not something a re-weighting of one set of modes
/// can do. What it physically is - the other member of a split pair the identification merged,
/// excited in another proportion from another place, or the plate's nonlinearity - is not
/// settled by these data; this family is a stand-in for it (`M22`), and named as one.
pub(crate) const RIDE_BELL: Spec = Spec {
    key: "ride-bell",
    lines: bell_data::BELL_LINES,
    decay: bell_data::BELL_DECAY,
    loss: (0.0671 / BELL_T60_RATIO, 2.342e-7 / BELL_T60_RATIO, 1.54),
    top: &[(11_200.0, 0.98 * BELL_T60_RATIO)],
    ..RIDE
};

/// What a plate is: the two measured numbers, the laws, and the lines that carry its low end.
#[derive(Clone, Debug)]
pub(crate) struct Spec {
    pub key: &'static str,
    /// Across the bow, in inches, and its mass in grams — the two things that were weighed.
    pub diameter_in: f64,
    pub mass_g: f64,
    /// The one elastic constant, GPa. **Nominal, never fitted to the lines** (see above);
    /// B20 bronze is 100, and ±5 % here is ±2.5 % in every frequency.
    pub e_gpa: f64,
    pub rho: f64,
    pub nu: f64,
    /// The identified lines, ascending, each with the weight every microphone measured for it.
    /// They are taken as they were measured, **splits and all** — the 114.94/116.05 pair of
    /// this ride is one mode split 16.6 cents, not two modes — so nothing here splits them
    /// again.
    ///
    /// They are not a low-end detail. Summed per octave from these very levels they reproduce
    /// take 09's octave shape within 1–4 dB from 250 Hz to 2 kHz, **including the 13 dB notch
    /// at 1 kHz** that no lattice and no power law can make, and the ride's loudest octave is
    /// carried by essentially one line at 344.2 Hz. The first version of this file kept the
    /// five under 160 Hz and generated the rest; the owner heard it and said the rides did not
    /// sound like rides, and he was right. So every line is here and [`ladder`] **anchors** the
    /// lattice onto them.
    pub lines: &'static [Line],
    /// Where the lattice starts. Under it the lines are the modes; at and over it the lattice
    /// carries the density and the lines move its modes onto themselves.
    pub lows_to: f64,
    /// The **measured per-mode decay**, half-octave medians of the identified lines' own T60s,
    /// ascending. Where it covers, it is what a mode gets; outside it the band law below does.
    ///
    /// It exists because the band law is wrong about modes. A band's envelope on a real plate is
    /// fed by its neighbours and DESIGN §1.5 says so — "on a linear bank band-T30 equals
    /// per-mode T60; on a real plate it does not" — and the size of the error is 4× at 251 Hz,
    /// which is where this ride's loudest partial lives. The owner heard it as "se escucha muy
    /// grave" and he was right: the hum outlasted everything.
    ///
    /// **Three measurements said so and two were explained away first.** `tail.py` read 6.3 s at
    /// 180 Hz against the law's 14.5 and that was put down to the stand and the bleed; the
    /// study's per-line T60s were refused on their aggregate spread (4.4–45.6 s) without being
    /// read per line, where they are steady across fourteen takes and three microphones and the
    /// wild values all belong to one near-floor line at 96.53 Hz. The third was the owner's ear.
    pub decay: &'static [(f64, f32)],
    /// The decay law `1/T60 = a + b f^c`, and the frequency past which it is not trusted
    /// (this ride's published law over-predicts 16 kHz by 1.3–2.2×, and the sizzle ringing
    /// twice too long is the most audible error a ride can have).
    pub loss: (f64, f64, f64),
    pub loss_to: f64,
    /// Past `loss_to`, T60 read straight from the measured octaves: (Hz, seconds), ascending.
    pub top: &'static [(f64, f64)],
    /// A pair's split, **in hertz** — the same number at every frequency — with the spread a
    /// single pair's own split has about it, as the factor its p10–p90 spans. And a ceiling,
    /// as a share of the local spacing between pair centres, which is a guard rather than a
    /// parameter: a pair's two members must not reach its neighbours.
    ///
    /// **Constant hertz, measured three ways, after a wrong answer that cost the round a day.**
    /// Round 43 first fitted a constant *fraction*, 0.81 % — 14.3 cents — from nine pairs of
    /// identified lines at 115–480 Hz, and shipped it. The owner heard the result and said the
    /// rides still sounded very different, and the study's own per-partial envelope data says
    /// why. Of 943 trusted Ride-microphone rows the beat rates split into two populations: a
    /// **slow** one, which is the pair, and a **fast** one at 6–9 Hz, which is the beat against
    /// the *neighbouring mode* (the tracker's ±12 Hz baseband reaches it) and sits where the
    /// Weyl density's own 11.4 Hz spacing puts its nearest neighbour. The slow one is flat in
    /// frequency — a log–log slope of **0.081** against 1.0 for a constant fraction — with a
    /// median of **0.86 Hz** and medians by band of 0.75, 1.36, 1.19, 0.85, 0.87 Hz from
    /// 200 Hz to 3.2 kHz. Constant hertz holds it at sd/mean **0.52** where a constant fraction
    /// reads **0.91**, so it is also 1.75× the tighter description.
    ///
    /// The fitted fraction was wrong because of what it was fitted to: an ESPRIT over 0.15–2.15 s
    /// windows, clustered at 0.35 %, **cannot resolve a 0.86 Hz pair at 300 Hz at all** — it
    /// merges it into one line — so the nine "pairs" it offered were necessarily splits of a
    /// hertz or more, which is the fast population. And the window was not the ceiling here:
    /// 13 % of the measured beats are over 12 Hz, up to 25 Hz, and it is the **highest** band
    /// that has the fewest of them.
    ///
    /// Two measurements made before this one agree and were overruled by the bad fit: the
    /// design's own §1.4 says "a split pair **0.2–0.9 Hz** apart", and ride-data measured the
    /// ride's hum wobbling "3.7–8.5 dB at **1–5 cents** of split" — and 0.86 Hz is 4.3 cents at
    /// 344 Hz and 1.5 at 1 kHz, which is that range.
    pub split_hz: f64,
    pub split_spread: f64,
    pub split_cap: f64,
    /// How many **independent families** the pair centres are drawn as, and the smallest gap
    /// any two modes may have.
    ///
    /// A plate's modes are not spread evenly and are not a Poisson sprinkle. Within one
    /// symmetry class the eigenvalues **repel** - a chaotic shape's spacings follow Wigner's
    /// surmise, `P(s) = (pi/2) s exp(-pi s^2/4)` - and a plate has several such classes, which
    /// interleave and ignore each other. The identified lines measure that: their normalised
    /// spacings read `P(s < 0.3) = 0.129` against 0.259 for a Poisson draw and 0.068 for one
    /// repelled family, and simulating K families through the identification's own 0.35 %
    /// merge puts K at 3-4 (2 without the merge).
    ///
    /// **It is also what the modulation spectrum demanded.** The lattice this replaced put a
    /// pair every 22.9 Hz with +-40 % of jitter, so the only gaps left inside the 1-20 Hz band
    /// a listener hears as a wobble were the doublet splits - all drawn from one law - and the
    /// render's wobble piled into one rate: `gates.py` read its concentration at **0.53**
    /// where the recording is **0.24**, and its share under 2 Hz at 0.02 where the recording
    /// is 0.08. Interleaved families spread the centre gaps over roughly 1-60 Hz, which is
    /// where the study's own envelope data put the ride's beats: a slow population at 0.86 Hz
    /// (the pair) and a fast one at 6-9 Hz (the neighbour), with 13 % over 12 Hz.
    pub families: u32,
    pub min_gap_hz: f64,
    /// How far a single mode's decay strays from its band's law: the factor the measured
    /// per-line p10–p90 spans (2.0–2.6).
    pub loss_scatter: f64,
    /// **The wander**: how many decibels each mode's amplitude drifts, and the drift's corner in
    /// hertz. Zero is a steady bank, to the bit.
    ///
    /// This is the plate's stand-in for its modes trading energy through the nonlinearity
    /// (`M22`), and it is what a sweep settled rather than what anyone chose. Twelve renders
    /// over 0 to 6 dB, with and without the noise floor, scored on every gate divided by that
    /// gate's own measured tolerance: 3, 4 and 5 dB score 4.79, 4.84 and 4.72, where four draws
    /// of one setting spread over 1.37. So the sum cannot choose, and the choice is made on the
    /// worst single gate instead - 1.04 tolerances at 3 dB against 1.49 and 1.74 - and on the
    /// late spectrum read band by band, where 3 dB is the flattest and the recording is flat.
    pub wander_db: f64,
    pub wander_hz: f64,
    /// The strike's click, in decibels over the share that was measured, and the noise floor's
    /// own level in decibels (at or under -60 it is off).
    ///
    /// **The floor is off on this plate, and that is a measurement.** Read band by band against
    /// the recording's 9.8, 10.1, 10.0, 10.6, 9.6, 9.2 dB of late-spectrum lumpiness, the floor
    /// takes the 6.4-12.8 kHz band to **6.4** - 2.8 dB under - while the wander alone leaves it
    /// at 8.2, and with both it is 6.4 again. `plate_field.py`'s own docstring says why this was
    /// always possible: its statistic falls as readily when lines are *broadened* as when noise
    /// is put between them, and it cannot tell the two apart. The floor and the wander were
    /// standing in for the same physics, and the wander is the one that also answers the
    /// modulation. The click stays: it is a separate, separately measured mechanism.
    ///
    /// The click's +5.5 dB is the one number in this group the sweep settled outright - within
    /// one salt the crest reads 16.85, 17.66, 18.49 and 19.33 dB at +3, +4, +5 and +6 against
    /// the recording's 18.9.
    pub click_db: f64,
    pub floor_db: f64,
    /// This plate's own salt: every draw comes from a count and a salt, never from a running
    /// generator, so the set is the same on every machine and in any order.
    pub salt: u64,
}

/// What the two measured numbers give (DESIGN.md §1.3's derivation).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Geometry {
    /// The plate's radius (m), its surface (m²) — 4 % over the flat disc's, since a cymbal is
    /// not flat — and the thickness the mass implies.
    pub a: f64,
    pub s: f64,
    pub h: f64,
    /// The thickness that carries the density (0.94 h: a cymbal is thinner at its edge).
    pub h_harm: f64,
    /// The bending stiffness (N·m) and the modal density (modes a hertz).
    pub d: f64,
    pub per_hz: f64,
    /// The plate's wave impedance (N·s/m) and its coincidence frequency (Hz).
    pub z: f64,
    pub fc: f64,
}

impl Spec {
    pub(crate) fn geometry(&self) -> Geometry {
        let a = 0.0254 * self.diameter_in / 2.0;
        let s = 1.04 * std::f64::consts::PI * a * a;
        let h = (self.mass_g * 1.0e-3) / (self.rho * s);
        let h_harm = DENSITY_H * h;
        let e = self.e_gpa * 1.0e9;
        let d = e * h * h * h / (12.0 * (1.0 - self.nu * self.nu));
        let per_hz = s / (2.0 * h_harm) * (12.0 * self.rho * (1.0 - self.nu * self.nu) / e).sqrt();
        Geometry {
            a,
            s,
            h,
            h_harm,
            d,
            per_hz,
            z: 8.0 * (d * self.rho * h).sqrt(),
            fc: 17.9 / h,
        }
    }

    /// The decay of a mode at `hz`, in seconds, from the law where it is trusted and from the
    /// measured octaves above it (read straight between them on log frequency).
    pub(crate) fn t60(&self, hz: f64) -> f64 {
        // The measured per-mode curve first, where it reaches. Below its start it holds its
        // first value — the lowest modes of a plate move the most air and so lose energy
        // fastest, and nothing measured contradicts it down there (the one line under 200 Hz
        // that the tracker followed never fell far enough to fit).
        if let Some(&(f0, t0)) = self.decay.first() {
            let &(fn_, tn) = self.decay.last().unwrap_or(&(f0, t0));
            if hz <= f0 {
                return t0 as f64;
            }
            if hz <= fn_ {
                let mut prev = (f0, t0);
                for &(f, t) in self.decay {
                    if hz <= f {
                        let x = math::log2(hz / prev.0) / math::log2(f / prev.0);
                        return (prev.1 + x as f32 * (t - prev.1)) as f64;
                    }
                    prev = (f, t);
                }
                return tn as f64;
            }
            // Above the curve the band law carries on, with a step at the hand-over (the
            // curve reads 9.98 s at 3.4 kHz where the law says 7.63, 31 % or 2.4 dB over the
            // ring). Naming it rather than scaling the law by a four-line bin.
        }
        if hz <= self.loss_to || self.top.is_empty() {
            let (a, b, c) = self.loss;
            let inv = a + b * math::powf(hz.max(1.0), c);
            return if inv > 0.0 { 1.0 / inv } else { 0.0 };
        }
        let last = self.top[self.top.len() - 1];
        if hz >= last.0 {
            return last.1;
        }
        let mut prev = (self.loss_to, {
            let (a, b, c) = self.loss;
            1.0 / (a + b * math::powf(self.loss_to, c))
        });
        for &(f, t) in self.top {
            if hz < f {
                let x = math::log2(hz / prev.0) / math::log2(f / prev.0);
                return prev.1 + x * (t - prev.1);
            }
            prev = (f, t);
        }
        last.1
    }
}

/// One mode of a built set: where it is, how fast it dies, and which pair it belongs to
/// (`pair` is the same for the two members of one split pair, and `u32::MAX` for an
/// identified line, which is already whatever it is).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Mode {
    pub hz: f32,
    /// The amplitude rate, 1/s: `T60 = 6.9078 / sigma`, the drums' own convention.
    pub sigma: f32,
    pub pair: u32,
    /// What the close microphone and the overhead measured for this mode, in dB under the
    /// loudest measured line, or `NAN` where no line reached it and the statistics stand in.
    /// A measured mode is worth more than a drawn one, and this is where that shows.
    pub near_db: f32,
    pub side_db: f32,
}

/// SplitMix64 over a salt and a count, as the rest of the crate draws (`gravis_voice::seed`):
/// every number here depends on *which* mode it is and on nothing else.
fn draw(salt: u64, count: u64) -> f64 {
    let mut z = salt
        .wrapping_add(count.wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    let z = z ^ (z >> 31);
    // The top 53 bits, so the value is the same whatever the platform's float does with the
    // rest: 0 included, 1 excluded.
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// How much one pair's split strays from the law, as a factor about 1.
///
/// The measured p10–p90 of the slow beats spans 0.42 to 2.1 Hz about a median of 0.86 — a
/// factor of 5 — so this is lognormal, with `sigma = ln(spread)/2.563` (the p10–p90 of a normal
/// spans 2.563 sigma). The normal comes from twelve draws, which is the crate's way of getting
/// one from a count and a salt and nothing else.
fn spread_of(spec: &Spec, pair: u32) -> f64 {
    if spec.split_spread <= 1.0 {
        return 1.0;
    }
    let sigma = math::ln(spec.split_spread) / 2.563;
    let mut z = -6.0;
    for j in 0..12u64 {
        z += draw(spec.salt ^ 0x5B17, (pair as u64) * 13 + j);
    }
    // Truncated at +-2.5 sigma: a lognormal's tail is unbounded and the envelope data never
    // showed a pair beating past about 4 Hz, so no pair is given a split the measurement did
    // not see. Untruncated, 693 pairs reach a 3.4 sigma draw and one of them splits 7 Hz.
    math::exp(sigma * z.clamp(-2.5, 2.5))
}

/// Build `spec`'s modes up to `fmax`: the measured lines where the lattice has not started, the
/// jittered lattice of split pairs above them, each with its own decay, and then the lines
/// **anchored** onto that lattice.
///
/// Off the audio thread. The set is deterministic: the same spec and `fmax` give the same
/// modes, in the same order, on every machine.
pub(crate) fn ladder(spec: &Spec, fmax: f64) -> Vec<Mode> {
    ladder_with_shift(spec, fmax).0
}

/// The same, and how far the furthest anchored line had to reach for a lattice mode — which is
/// what says whether the lattice is dense enough to carry the lines (a test holds it).
pub(crate) fn ladder_with_shift(spec: &Spec, fmax: f64) -> (Vec<Mode>, f64) {
    let g = spec.geometry();
    // How far a single mode's decay strays from its band's: the measured p10-p90 factor, as
    // the width of a uniform draw in the exponent (the p10-p90 of exp(k(u - 1/2)) spans
    // exp(0.8 k), so k = ln(factor) / 0.8).
    let k = if spec.loss_scatter > 1.0 {
        math::ln(spec.loss_scatter) / 0.8
    } else {
        0.0
    };
    let mut out: Vec<Mode> = Vec::with_capacity((g.per_hz * fmax) as usize + spec.lines.len() + 8);
    let mut count = 0u64;
    let mut push = |hz: f64, pair: u32, t60: f32, near_db: f32, side_db: f32, count: &mut u64| {
        // **A measured decay wins, and takes no scatter**: the scatter is what stands in for
        // not having measured this mode. The draw is still made, so the salt's stream - and
        // therefore every other mode - is the same whether a line carried a decay or not.
        let measured = t60.is_finite() && t60 > 0.0;
        let t60 = if measured { t60 as f64 } else { spec.t60(hz) };
        if t60 <= 0.0 || !t60.is_finite() {
            return;
        }
        *count += 1;
        let drawn = math::exp(k * (draw(spec.salt ^ 0x5173, *count) - 0.5));
        let spread = if measured { 1.0 } else { drawn };
        out.push(Mode {
            hz: hz as f32,
            sigma: (6.9078 / t60 * spread) as f32,
            pair,
            near_db,
            side_db,
        });
    };
    // Under where the lattice starts, the lines the recordings gave **are** the modes, as they
    // were measured.
    for l in spec.lines {
        if l.hz < spec.lows_to && l.hz < fmax {
            push(l.hz, u32::MAX, l.t60, l.near_db, l.side_db, &mut count);
        }
    }
    // And the families above them: a pair a step on average, so the pairs' own members make up
    // the modal density and the splitting adds no modes.
    //
    // The centres are **K interleaved repelled ladders**, not one jittered lattice. Inside a
    // family each gap is a Wigner draw of the family's own mean spacing, `K * step`; the
    // families never see each other, so where two of them happen to coincide the centres land
    // close - which is the whole point, and what a lattice of any jitter cannot do. The gaps
    // between adjacent centres then run from under a hertz to sixty, instead of 13.7 to 32.
    let step = 2.0 / g.per_hz;
    let fams = spec.families.max(1);
    let mut centres: Vec<f64> = Vec::with_capacity(((fmax - spec.lows_to) / step) as usize + 8);
    // **The span is the plate's whole range and never the caller's `fmax`.** The gaps are drawn
    // for a fixed count and scaled to fill the span, so if the span moved with `fmax` then
    // asking for 4 kHz would not give the low end of what 20 kHz gives - and the set must be a
    // prefix of itself, which a test holds. So the draw is always over the same range and the
    // modes over `fmax` are simply not pushed.
    let top = fmax.max(LADDER_TO);
    let span = top - spec.lows_to;
    for fam in 0..fams {
        // Each family draws from its own stream, so the set is a function of the salt and
        // nothing else - no running generator, no dependence on order.
        let salt = spec.salt ^ 0x9E37_79B9 ^ ((fam as u64) << 40);
        // **The count is fixed before a single gap is drawn**, and the gaps are then scaled to
        // fill the span exactly. A free walk ends wherever its draws take it, which makes the
        // mode count a function of the salt - and this file's own test caught that: two salts
        // built kits of 689 and 681 modes, which is the plate's density moving with a random
        // seed. Scaling conditions the gaps on their total, and with over two hundred of them
        // in a family that costs the distribution nothing worth measuring.
        let n = ((span / (step * fams as f64)).round() as usize).max(1);
        let mut gaps: Vec<f64> = Vec::with_capacity(n);
        let mut total = 0.0;
        for i in 0..n {
            // Wigner's surmise by its inverse law: `s = sqrt(-4 ln(1 - u) / pi)`, whose mean is
            // 1. Capped at 3.5, where the distribution has 4 parts in 10 000 left, so one
            // extreme draw cannot open a hole the rest would have to pay for.
            let u = draw(salt, i as u64).min(1.0 - 1.0e-12);
            let g = (-4.0 * math::ln(1.0 - u) / core::f64::consts::PI)
                .sqrt()
                .min(3.5);
            total += g;
            gaps.push(g);
        }
        let scale = if total > 0.0 { span / total } else { 0.0 };
        let mut cum = 0.0;
        for g in gaps {
            cum += g;
            let f = spec.lows_to + scale * (cum - 0.5 * g);
            if f < fmax {
                centres.push(f);
            }
        }
    }
    centres.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    // Every centre gives **exactly two** modes. Nothing is dropped: dropping would make the
    // mode count depend on the salt and pull the density under the plate's own (measured on the
    // first version of this: the pairs came every 24.6 Hz where the density asks for 22.8, and
    // two salts built different kits).
    for (pair, f) in centres.into_iter().enumerate() {
        let pair = pair as u32;
        // The split: the measured hertz, with this pair's own draw from the measured spread,
        // and never more than its share of the spacing (a guard that no longer bites — 0.86 Hz
        // against a 22.9 Hz pair spacing — which is itself a sign the law is the right shape:
        // the fraction it replaced needed the ceiling from 1.4 kHz up).
        let sp = (spec.split_hz * spread_of(spec, pair)).min(spec.split_cap * step);
        push(f - 0.5 * sp, pair, f32::NAN, f32::NAN, f32::NAN, &mut count);
        push(f + 0.5 * sp, pair, f32::NAN, f32::NAN, f32::NAN, &mut count);
    }
    out.sort_by(|a, b| a.hz.partial_cmp(&b.hz).unwrap_or(std::cmp::Ordering::Equal));
    let shift = anchor(spec, &mut out, fmax);
    out.sort_by(|a, b| a.hz.partial_cmp(&b.hz).unwrap_or(std::cmp::Ordering::Equal));
    // A **numerical** floor, and no longer a physical one. This used to clamp every gap open to
    // 0.5 Hz, on the grounds that the identified lines show no gap under 0.5 Hz in 40 of 40
    // band cells. That is not a property of the plate: the identification clusters ESPRIT's
    // poles at 0.35 %, which is 1.4 Hz at 400 Hz and 10.5 at 3 kHz, so it **cannot report** a
    // gap under half a hertz anywhere. The floor was a detection limit enforced as physics -
    // the same mistake, in the same data, as the split law that was fitted to beats under
    // 2.5 Hz after classifying everything slower as the pair.
    //
    // The clause that exempted a doublet from it said as much already, and what is left here is
    // only a guard against two modes landing on the same frequency, where two identical poles
    // would ring as one of twice the weight. Repulsion now comes from where it belongs: inside
    // a family, by construction, as a Wigner draw.
    for i in 1..out.len() {
        if out[i].pair != u32::MAX && out[i].pair == out[i - 1].pair {
            continue;
        }
        let floor = out[i - 1].hz + spec.min_gap_hz as f32;
        if out[i].hz < floor {
            out[i].hz = floor;
        }
    }
    (out, shift)
}

/// Move the lattice onto the measured lines. Each line at or over `lows_to` takes the nearest
/// mode no line has taken yet, and that mode is then **at** the measured frequency with the
/// measured weights.
///
/// Nothing is added and nothing is removed, so the plate's own modal density is exactly what
/// the lattice built — which matters, because the identified lines are *denser* than the pair
/// spacing where they cluster (eighteen of them between 251 and 465 Hz, a line every 11.9 Hz
/// against a pair every 22.9) and adding them would have put the density half again over the
/// plate's own. They are not denser than the **modes**: eighteen modes is what 214 Hz of this
/// ride holds, which is the first independent check that the lines and the Weyl count agree.
///
/// Returns how far the furthest line had to reach, so a test can say whether the lattice was
/// dense enough to carry them.
fn anchor(spec: &Spec, out: &mut [Mode], fmax: f64) -> f64 {
    // The lines this build can carry, ascending.
    let mut lines: Vec<&Line> = spec
        .lines
        .iter()
        .filter(|l| l.hz >= spec.lows_to && l.hz < fmax)
        .collect();
    lines.sort_by(|a, b| a.hz.partial_cmp(&b.hz).unwrap_or(std::cmp::Ordering::Equal));
    // The modes a line may take - everything the families made, in frequency order, since
    // `out` is sorted. `u32::MAX` is a mode that is already measured: a line under `lows_to`.
    let cand: Vec<usize> = out
        .iter()
        .enumerate()
        .filter(|(_, m)| m.pair != u32::MAX)
        .map(|(i, _)| i)
        .collect();
    let (n, m) = (lines.len(), cand.len());
    if n == 0 || m < n {
        return 0.0;
    }
    // **A monotone assignment, and no longer each line's nearest free mode.** Nearest-free is
    // greedy and depends on the order the lines are read in: once a crowded region's modes are
    // taken, a later line has to reach right across the thin spot the earlier ones left. With
    // an even lattice that cost a spacing or two and nobody noticed; with the repelled families
    // it reached **76.6 Hz** where the modes are 22.8 Hz apart, which drags a measured line's
    // mode out of its own neighbourhood and leaves a hole behind it.
    //
    // Both sets lie on one axis and the lines keep their order, so the assignment that
    // minimises the total reach is order-preserving, and a dynamic programme finds that one
    // exactly: `f(i, j)` is the best cost for lines `i..n` out of candidates `j..m`, either
    // skipping candidate `j` or spending it on line `i`. Ninety-four lines by fourteen hundred
    // modes is 130 000 steps, off the audio thread, once when a plate is built.
    let mut take = vec![false; n * m];
    let mut next = vec![0.0f64; m + 1];
    let mut cur = vec![f64::INFINITY; m + 1];
    for i in (0..n).rev() {
        cur[m] = f64::INFINITY;
        for j in (0..m).rev() {
            let skip = cur[j + 1];
            let spend = (out[cand[j]].hz as f64 - lines[i].hz).abs() + next[j + 1];
            if spend.is_finite() && spend <= skip {
                cur[j] = spend;
                take[i * m + j] = true;
            } else {
                cur[j] = skip;
            }
        }
        std::mem::swap(&mut next, &mut cur);
    }
    let mut worst = 0.0f64;
    let mut j = 0usize;
    for (i, l) in lines.iter().enumerate() {
        while j < m && !take[i * m + j] {
            j += 1;
        }
        if j >= m {
            break;
        }
        let idx = cand[j];
        j += 1;
        worst = worst.max((out[idx].hz as f64 - l.hz).abs());
        out[idx].hz = l.hz as f32;
        out[idx].near_db = l.near_db;
        out[idx].side_db = l.side_db;
        out[idx].pair = u32::MAX;
        // Its measured decay comes with it, and replaces whatever the law and the draw gave the
        // mode it took. **This is the correction that answered "se escucha muy grave"**: the law
        // rings 251-362 Hz for 14.5 s where those lines die in 3.6-5.7, and that band carries
        // this ride's loudest partial.
        if l.t60.is_finite() && l.t60 > 0.0 {
            out[idx].sigma = 6.9078 / l.t60;
        }
    }
    worst
}

/// A number that stands for a whole built set, so a change to any of it has to be meant
/// (DESIGN.md §1.4 asks for exactly this pin).
pub(crate) fn fingerprint(modes: &[Mode]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for m in modes {
        for b in
            m.hz.to_bits()
                .to_le_bytes()
                .iter()
                .chain(&m.sigma.to_bits().to_le_bytes())
                .chain(&m.pair.to_le_bytes())
                .chain(&m.near_db.to_bits().to_le_bytes())
                .chain(&m.side_db.to_bits().to_le_bytes())
        {
            h ^= *b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

/// DRSKit's ride: 20 inches, 2 210 g, Paiste Formula 602 thin (CuSn20, from Paiste's own
/// series pages). Its lines are the tip's ninety-four identified ones with the weight each
/// microphone measured for them (`tools/tympanum-phys/emit_plate.py`), its decay law
/// verify-data's to 10 kHz, and its top two octaves the measured ones
/// (`tools/tympanum-phys/tail.py`, the honest window).
pub(crate) const RIDE: Spec = Spec {
    key: "ride",
    diameter_in: 20.0,
    mass_g: 2210.0,
    e_gpa: 100.0,
    rho: 8573.0,
    nu: 0.33,
    lines: ride_data::RIDE_LINES,
    lows_to: 160.0,
    decay: ride_data::RIDE_DECAY,
    loss: (0.0671, 2.342e-7, 1.54),
    loss_to: 10_000.0,
    top: &[(11_200.0, 0.98)],
    split_hz: 0.86,
    split_spread: 3.4,
    split_cap: 0.5,
    families: 3,
    wander_db: 3.0,
    wander_hz: 3.0,
    click_db: 5.5,
    floor_db: -60.0,
    min_gap_hz: 0.02,
    loss_scatter: 2.2,
    salt: 0x0001_0000_0052_4944,
};

#[cfg(test)]
#[path = "pulsus_struck_plate_tests.rs"]
mod tests;
