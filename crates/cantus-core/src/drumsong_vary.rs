//! *Vary* (round 46, ADR 0179): a groove made simpler or busier the way a drummer does it —
//! a seeded, deterministic transform of its hits, read on the written grid (`Hit::at`).
//!
//! **Simpler** (−1 … −3) drops in tiers: the ghost notes and the sixteenths of the hats and
//! the kick first; then the hats' and the kick's off-beat eighths and the toms' and hand
//! percussion's off-pulse strokes; then every kick off the bar's two strong pulses and every
//! snare stroke that is not the backbeat. **Busier** (1 … 3) adds: ghost notes on the
//! snare's free sixteenths, the hats' sixteenths between their eighths, kick pickups on the
//! sixteenth before a pulse, and from 2 an open-hat accent on the last off-beat of the bar.
//!
//! **What stays, always:** the backbeat (the snare's strokes on the bar's even pulses) and
//! the downbeat (every hit on the bar's first tick). The number of hits never falls as the
//! amount rises (each tier's set holds the one before; the seed orders the choices once).

use crate::drumgroove::{pulse, DrumGroove, Hit, Role};
use crate::time::Ticks;

/// A ghost note is softer than this.
pub const GHOST: u8 = 60;
/// The velocities *Vary* writes.
const GHOST_VELOCITY: u8 = 34;
const PICKUP_VELOCITY: u8 = 82;

fn is_snare(r: Role) -> bool {
    matches!(r, Role::Snare | Role::SnareRim | Role::SnareCross)
}

fn is_snare_family(r: Role) -> bool {
    is_snare(r) || matches!(r, Role::SnareFlam | Role::SnareDrag | Role::SnareBuzz)
}

/// The time-keeping cymbal strokes *Vary* thins and fills in.
fn is_time(r: Role) -> bool {
    matches!(
        r,
        Role::HatClosed | Role::HatPedal | Role::HatHalf | Role::Ride
    )
}

fn is_hand_perc(r: Role) -> bool {
    matches!(
        r,
        Role::Tom1
            | Role::Tom2
            | Role::Tom3
            | Role::Tom4
            | Role::Shaker
            | Role::Tambourine
            | Role::Cowbell
            | Role::Guiro
            | Role::CongaHigh
            | Role::CongaLow
            | Role::BongoHigh
            | Role::BongoLow
            | Role::TimbaleHigh
            | Role::TimbaleLow
            | Role::AgogoHigh
            | Role::AgogoLow
            | Role::Claves
    )
}

/// The groove's grid: its bar, pulse, eighth and sixteenth.
struct Grid {
    bar: i64,
    pulse: i64,
    beat: i64,
    eighth: i64,
    sixteenth: i64,
}

impl Grid {
    fn of(g: &DrumGroove) -> Grid {
        let m = g.meta.meter;
        let beat = m.ticks_per_beat().0.max(1);
        Grid {
            bar: m.ticks_per_bar().0.max(1),
            pulse: pulse(m).0.max(1),
            beat,
            eighth: (Ticks::EIGHTH.0).max(1),
            sixteenth: (Ticks::SIXTEENTH.0).max(1),
        }
    }

    fn in_bar(&self, at: Ticks) -> i64 {
        at.0.rem_euclid(self.bar)
    }

    /// The bar's first tick.
    fn downbeat(&self, at: Ticks) -> bool {
        self.in_bar(at) == 0
    }

    /// The bar's even pulses (2 and 4 in 4/4): where the backbeat falls.
    fn backbeat(&self, at: Ticks) -> bool {
        let p = self.in_bar(at);
        p % self.pulse == 0 && (p / self.pulse) % 2 == 1
    }

    /// The bar's strong pulses (1 and 3 in 4/4).
    fn strong(&self, at: Ticks) -> bool {
        let p = self.in_bar(at);
        p % self.pulse == 0 && (p / self.pulse) % 2 == 0
    }
}

/// Whether a hit always stays: the downbeat, the backbeat.
fn kept(h: &Hit, g: &Grid) -> bool {
    g.downbeat(h.at) || (is_snare(h.role) && h.velocity >= GHOST && g.backbeat(h.at))
}

/// The tier (1 … 3) at which *simpler* drops a hit; 0: never.
fn drop_tier(h: &Hit, g: &Grid) -> u8 {
    if kept(h, g) {
        return 0;
    }
    let at = h.at.0;
    let on8 = at % g.eighth == 0;
    let on_beat = at % g.beat == 0;
    let r = h.role;
    if is_snare_family(r) && h.velocity < GHOST {
        return 1;
    }
    if (is_time(r) || r == Role::Kick) && !on8 {
        return 1;
    }
    if (is_time(r) || r == Role::Kick) && !on_beat {
        return 2;
    }
    if is_hand_perc(r) && at % g.pulse != 0 {
        return 2;
    }
    if r == Role::Kick && !g.strong(h.at) {
        return 3;
    }
    if is_snare_family(r) {
        return 3;
    }
    0
}

/// A position's place in the seed's order: a 64-bit mix of the seed and the tick.
fn rank(seed: u32, salt: u64, at: i64) -> u64 {
    let mut x =
        (seed as u64) ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (at as u64).rotate_left(17);
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^ (x >> 33)
}

/// The first `level / per` of `cands` (rounded up), in the seed's order: a larger level's
/// choice holds a smaller one's.
fn take(mut cands: Vec<i64>, level: u8, per: usize, seed: u32, salt: u64) -> Vec<i64> {
    cands.sort_by_key(|at| (rank(seed, salt, *at), *at));
    let n = (cands.len() * level as usize)
        .div_ceil(per)
        .min(cands.len());
    cands.truncate(n);
    cands
}

/// `g` made simpler (`amount` < 0) or busier (> 0) by up to [`crate::drumsong::VARY_MAX`].
pub fn vary(g: &DrumGroove, amount: i8, seed: u32) -> DrumGroove {
    let amount = amount.clamp(-crate::drumsong::VARY_MAX, crate::drumsong::VARY_MAX);
    let mut out = g.clone();
    if amount == 0 {
        return out;
    }
    let grid = Grid::of(g);
    let level = amount.unsigned_abs();
    if amount < 0 {
        out.hits.retain(|h| {
            let t = drop_tier(h, &grid);
            t == 0 || t > level
        });
        out.sort();
        return out;
    }
    let len = g.length.0;
    let has =
        |role: &dyn Fn(Role) -> bool, at: i64| g.hits.iter().any(|h| role(h.role) && h.at.0 == at);
    let sixteenths: Vec<i64> = (0..len).step_by(grid.sixteenth as usize).collect();
    // Ghost notes on the snare's free sixteenths off the pulse.
    let ghosts: Vec<i64> = sixteenths
        .iter()
        .copied()
        .filter(|at| at % grid.pulse != 0 && !has(&is_snare_family, *at))
        .collect();
    for at in take(ghosts, level, 6, seed, 1) {
        out.hits.push(Hit {
            at: Ticks(at),
            shift: 0,
            velocity: GHOST_VELOCITY,
            role: Role::Snare,
        });
    }
    // The hats' (or the ride's) sixteenths between the eighths they play.
    let time_role = [Role::HatClosed, Role::Ride, Role::HatHalf]
        .into_iter()
        .max_by_key(|r| g.hits.iter().filter(|h| h.role == *r).count())
        .filter(|r| g.hits.iter().any(|h| h.role == *r));
    if let Some(tr) = time_role {
        let vel = g
            .hits
            .iter()
            .filter(|h| h.role == tr)
            .map(|h| h.velocity as u32)
            .sum::<u32>()
            / g.hits.iter().filter(|h| h.role == tr).count().max(1) as u32;
        let between: Vec<i64> = sixteenths
            .iter()
            .copied()
            .filter(|at| at % grid.eighth != 0 && !has(&is_time, *at))
            .filter(|at| has(&|r| r == tr, at - grid.sixteenth))
            .collect();
        for at in take(between, level, 3, seed, 2) {
            out.hits.push(Hit {
                at: Ticks(at),
                shift: 0,
                velocity: (vel * 3 / 4).clamp(1, 127) as u8,
                role: tr,
            });
        }
    }
    // Kick pickups: the sixteenth before a pulse.
    let pickups: Vec<i64> = (1..=len / grid.pulse)
        .map(|k| k * grid.pulse - grid.sixteenth)
        .filter(|at| *at > 0 && *at < len && !has(&|r| r == Role::Kick, *at))
        .collect();
    for at in take(pickups, level, 6, seed, 3) {
        out.hits.push(Hit {
            at: Ticks(at),
            shift: 0,
            velocity: PICKUP_VELOCITY,
            role: Role::Kick,
        });
    }
    // From 2: an open hi-hat on the bar's last off-beat eighth (the last bar's at 2, every
    // bar's at 3), where a closed one was.
    if level >= 2 {
        let bars = (len / grid.bar).max(1);
        for b in 0..bars {
            if level == 2 && b != bars - 1 {
                continue;
            }
            let at = (b + 1) * grid.bar - grid.eighth;
            if let Some(h) = out
                .hits
                .iter_mut()
                .find(|h| h.role == Role::HatClosed && h.at.0 == at)
            {
                h.role = Role::HatOpen;
            }
        }
    }
    out.sort();
    out
}
