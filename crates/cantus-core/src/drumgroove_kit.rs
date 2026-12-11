//! A groove's roles on a real kit (ADR 0178): which key each [`Role`] plays on the target
//! track — Tympanum's pieces and articulations, General MIDI's map, or a track's own drum
//! names — and the notes a placed groove writes. Also the way back, a key to its role, for
//! a `.mid` read in as a groove.

use crate::drumgroove::{DrumGroove, Role};
use crate::inst::tympanum_kit::{KitDef, PieceKind};
use crate::model::{Note, NoteId};
use crate::time::Ticks;

/// How a role is played on a kit.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Figure {
    /// Its own key.
    Key(u8),
    /// A flam the kit has no key for: a grace on the key, then the stroke.
    Flam(u8),
    /// A drag the kit has no key for: two graces, then the stroke.
    Drag(u8),
}

impl Figure {
    pub fn key(self) -> u8 {
        match self {
            Figure::Key(k) | Figure::Flam(k) | Figure::Drag(k) => k,
        }
    }
}

/// Where each role lands on one kit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KitMap {
    figures: Vec<Option<Figure>>,
}

fn slot(r: Role) -> usize {
    Role::ALL.iter().position(|x| *x == r).unwrap_or(0)
}

/// The roles a missing role falls back to, in order.
fn fallbacks(r: Role) -> &'static [Role] {
    use Role::*;
    match r {
        SnareRim | SnareCross | SnareBuzz | Clap => &[Snare],
        HatHalf => &[HatOpen, HatClosed],
        HatOpen => &[HatHalf, HatClosed],
        HatSplash => &[HatPedal],
        Tom1 => &[Tom2, Tom3, Tom4],
        Tom2 => &[Tom1, Tom3, Tom4],
        Tom3 => &[Tom4, Tom2, Tom1],
        Tom4 => &[Tom3, Tom2, Tom1],
        Crash2 => &[Crash],
        Crash => &[Crash2],
        Splash => &[Crash2, Crash],
        China => &[Crash2, Crash],
        RideCrash => &[Crash2, Crash],
        RideBell => &[Ride],
        Ride => &[RideBell, HatHalf],
        // A drummer's own stand-ins: hand drums on the toms, a cowbell part on the ride's
        // bell, the clave on a cross-stick.
        CongaHigh => &[CongaLow, BongoHigh, Tom2],
        CongaLow => &[CongaHigh, BongoLow, Tom3],
        BongoHigh => &[BongoLow, CongaHigh, Tom1],
        BongoLow => &[BongoHigh, CongaLow, Tom2],
        TimbaleHigh => &[TimbaleLow, Tom1],
        TimbaleLow => &[TimbaleHigh, Tom2],
        AgogoHigh => &[AgogoLow, Cowbell, RideBell],
        AgogoLow => &[AgogoHigh, Cowbell, RideBell],
        Cowbell => &[RideBell],
        Claves => &[SnareCross],
        _ => &[],
    }
}

impl KitMap {
    /// A map with nothing in it.
    pub fn empty() -> KitMap {
        KitMap {
            figures: vec![None; Role::ALL.len()],
        }
    }

    /// General MIDI's drum map (every role has a key).
    pub fn gm() -> KitMap {
        let mut m = KitMap::empty();
        for r in Role::ALL {
            let f = match r {
                Role::SnareFlam => Figure::Flam(38),
                Role::SnareDrag => Figure::Drag(38),
                _ => Figure::Key(r.gm_key()),
            };
            m.set(r, f);
        }
        m
    }

    pub fn set(&mut self, r: Role, f: Figure) {
        self.figures[slot(r)] = Some(f);
    }

    /// How the role plays here, its fallbacks taken.
    pub fn figure(&self, r: Role) -> Option<Figure> {
        self.figures[slot(r)].or_else(|| {
            let f = fallbacks(r).iter().find_map(|x| self.figures[slot(*x)])?;
            Some(match r {
                Role::SnareFlam => Figure::Flam(f.key()),
                Role::SnareDrag => Figure::Drag(f.key()),
                _ => f,
            })
        })
    }

    /// The key a role plays, its fallbacks taken.
    pub fn key(&self, r: Role) -> Option<u8> {
        self.figure(r).map(Figure::key)
    }

    /// Whether the role has its own figure here (no fallback).
    pub fn has_own(&self, r: Role) -> bool {
        self.figures[slot(r)].is_some()
    }

    /// Fill what a kit left empty with the flams and drags its snare plays as graces.
    fn graces(mut self) -> KitMap {
        if let Some(Figure::Key(k)) = self.figures[slot(Role::Snare)] {
            for (r, f) in [
                (Role::SnareFlam, Figure::Flam(k)),
                (Role::SnareDrag, Figure::Drag(k)),
            ] {
                if self.figures[slot(r)].is_none() {
                    self.set(r, f);
                }
            }
        }
        self
    }

    /// A Tympanum kit: its pieces by kind, their articulations by id; the toms by size
    /// (smallest the highest), the crashes in the kit's order.
    pub fn tympanum(kit: &KitDef) -> KitMap {
        let mut m = KitMap::empty();
        let art = |p: &crate::inst::tympanum_kit::PieceDef, id: &str| {
            p.articulations.iter().find(|a| a.id == id).map(|a| a.key)
        };
        let mut toms: Vec<&crate::inst::tympanum_kit::PieceDef> = Vec::new();
        let mut crashes = Vec::new();
        for p in &kit.pieces {
            let first = p.articulations.first().map(|a| a.key);
            let mut put = |r: Role, k: Option<u8>| {
                if let Some(k) = k {
                    if !m.has_own(r) {
                        m.set(r, Figure::Key(k));
                    }
                }
            };
            match p.kind {
                PieceKind::Kick => put(Role::Kick, art(p, "center").or(first)),
                PieceKind::Snare => {
                    put(Role::Snare, art(p, "center").or(first));
                    put(Role::SnareRim, art(p, "rimshot"));
                    put(Role::SnareCross, art(p, "sidestick"));
                    put(Role::SnareFlam, art(p, "flam"));
                    put(Role::SnareDrag, art(p, "drag"));
                    put(Role::SnareBuzz, art(p, "buzz").or(art(p, "roll")));
                }
                PieceKind::HiHat => {
                    put(Role::HatClosed, art(p, "closed").or(first));
                    put(Role::HatOpen, art(p, "open"));
                    put(Role::HatHalf, art(p, "half"));
                    put(Role::HatPedal, art(p, "pedal"));
                    put(Role::HatSplash, art(p, "splash"));
                }
                PieceKind::RackTom | PieceKind::FloorTom => toms.push(p),
                PieceKind::Crash => crashes.push(art(p, "edge").or(first)),
                PieceKind::Ride => {
                    put(Role::Ride, art(p, "bow").or(first));
                    put(Role::RideBell, art(p, "bell"));
                    put(Role::RideCrash, art(p, "edge"));
                }
                PieceKind::Splash => put(Role::Splash, art(p, "edge").or(first)),
                PieceKind::China => put(Role::China, art(p, "edge").or(first)),
                PieceKind::Stack => put(Role::China, art(p, "edge").or(first)),
                PieceKind::Cowbell => put(Role::Cowbell, first),
                PieceKind::Tambourine => put(Role::Tambourine, first),
                PieceKind::Percussion => {
                    if let Some(r) = role_of_name(&p.name) {
                        put(r, first);
                    }
                }
            }
        }
        // Toms: rack toms before floor toms, then the smaller first (the higher).
        toms.sort_by(|a, b| {
            let fa = a.kind == PieceKind::FloorTom;
            let fb = b.kind == PieceKind::FloorTom;
            fa.cmp(&fb).then(a.diameter.total_cmp(&b.diameter))
        });
        let keys: Vec<u8> = toms
            .iter()
            .filter_map(|p| art(p, "center").or(p.articulations.first().map(|a| a.key)))
            .collect();
        spread_toms(&mut m, &keys);
        for (r, k) in [Role::Crash, Role::Crash2].into_iter().zip(crashes) {
            if let Some(k) = k {
                m.set(r, Figure::Key(k));
            }
        }
        m.graces()
    }

    /// A kit known only by its drum names (a sampler's pads, a hosted instrument's map, a
    /// track's own names): each name read for a role; the toms by key, highest first.
    pub fn from_names(names: &[(u8, String)]) -> KitMap {
        let mut m = KitMap::empty();
        let mut toms = Vec::new();
        let mut crashes = Vec::new();
        for (key, name) in names {
            // A rim pad on General MIDI's side-stick key is the cross-stick (Pulsus's «Rim»,
            // most sampler kits'); elsewhere a rim is a rimshot.
            let role = match role_of_name(name) {
                Some(Role::SnareRim) if *key == 37 => Some(Role::SnareCross),
                r => r,
            };
            match role {
                Some(Role::Tom1) => toms.push(*key),
                Some(Role::Crash) => crashes.push(*key),
                Some(r) if !m.has_own(r) => m.set(r, Figure::Key(*key)),
                _ => {}
            }
        }
        toms.sort_unstable_by(|a, b| b.cmp(a));
        spread_toms(&mut m, &toms);
        crashes.sort_unstable();
        for (r, k) in [Role::Crash, Role::Crash2].into_iter().zip(crashes) {
            m.set(r, Figure::Key(k));
        }
        m.graces()
    }

    /// The role a key plays on this kit, for a `.mid` read in: this map's own keys first,
    /// then General MIDI's (and Tympanum's figures past it).
    pub fn role_of(&self, key: u8) -> Option<Role> {
        Role::ALL
            .iter()
            .copied()
            .find(|r| self.figures[slot(*r)] == Some(Figure::Key(key)))
            .or_else(|| gm_role(key))
    }
}

/// Lay `keys` (highest first) over the four tom roles, evenly.
fn spread_toms(m: &mut KitMap, keys: &[u8]) {
    if keys.is_empty() {
        return;
    }
    for (i, r) in [Role::Tom1, Role::Tom2, Role::Tom3, Role::Tom4]
        .into_iter()
        .enumerate()
    {
        // Evenly from the highest to the lowest: 1 tom plays all four, 2 split high and
        // low, 3 give the middle ones the middle tom.
        let at = (i as f32 * (keys.len() - 1) as f32 / 3.0).round() as usize;
        let k = keys[at.min(keys.len() - 1)];
        m.set(r, Figure::Key(k));
    }
}

/// r46:drum-song (ADR 0179, the integrated review's finding 8) — **the** kit a track plays a
/// groove on, for the Grooves panel and song blocks alike: Tympanum's pieces and
/// articulations; else the track's drum names (its own map, then its instrument's) when they
/// name a kick or a snare; else General MIDI's, with whatever roles the names do give on
/// their own keys (a sampler that names only its shaker still plays its kick on 36).
pub fn for_track(track: &crate::model::Track) -> KitMap {
    use crate::instrument::InstrumentSpec;
    if let InstrumentSpec::Native(n) = &track.instrument {
        if n.kind == crate::inst::InstrumentKind::AcousticDrums {
            let kit = crate::inst::tympanum::KitRef::of(n);
            if let Some(def) = crate::inst::tympanum::cmd::definition(&kit) {
                return KitMap::tympanum(&def);
            }
        }
    }
    let mut names: Vec<(u8, String)> = track
        .score
        .drum_names
        .iter()
        .map(|d| (d.key, d.name.clone()))
        .collect();
    let profile =
        crate::play_profile_inst::profile_of(&track.instrument, track.tech_map.as_deref());
    for k in &profile.key_names {
        if !names.iter().any(|(key, _)| *key == k.key) {
            names.push((k.key, k.name.clone()));
        }
    }
    if names.is_empty() {
        return KitMap::gm();
    }
    let named = KitMap::from_names(&names);
    if named.has_own(Role::Kick) || named.has_own(Role::Snare) {
        return named;
    }
    let mut gm = KitMap::gm();
    for r in Role::ALL {
        if named.has_own(r) {
            if let Some(f) = named.figure(r) {
                gm.set(r, f);
            }
        }
    }
    gm
}

/// The role a General MIDI drum key is (and Tympanum's keys past GM's, ADR 0124).
pub fn gm_role(key: u8) -> Option<Role> {
    use Role::*;
    Some(match key {
        35 | 36 => Kick,
        37 => SnareCross,
        38 => Snare,
        39 => Clap,
        40 => SnareRim,
        41 => Tom4,
        43 => Tom3,
        45 | 47 => Tom2,
        48 | 50 => Tom1,
        42 => HatClosed,
        44 => HatPedal,
        46 => HatOpen,
        49 => Crash,
        51 => Ride,
        52 => China,
        53 => RideBell,
        54 => Tambourine,
        55 => Splash,
        56 => Cowbell,
        57 => Crash2,
        59 => RideCrash,
        60 => BongoHigh,
        61 => BongoLow,
        62 | 63 => CongaHigh,
        64 => CongaLow,
        65 => TimbaleHigh,
        66 => TimbaleLow,
        67 => AgogoHigh,
        68 => AgogoLow,
        69 | 70 | 82 => Shaker,
        73 | 74 => Guiro,
        75 => Claves,
        91 => SnareFlam,
        92 => SnareDrag,
        93 | 94 => SnareBuzz,
        95 => HatSplash,
        _ => return None,
    })
}

/// The role a drum's name says it is, in English or Spanish; a tom is [`Role::Tom1`] and a
/// crash [`Role::Crash`] (the caller orders them).
pub fn role_of_name(name: &str) -> Option<Role> {
    let n = name.to_lowercase();
    let has = |w: &[&str]| w.iter().any(|x| n.contains(x));
    use Role::*;
    Some(if has(&["hat", "hh", "charles", "charleston"]) {
        if has(&["pedal", "foot", "pie", "chick"]) {
            HatPedal
        } else if has(&["half", "medio", "semi"]) {
            HatHalf
        } else if has(&["open", "abiert"]) {
            HatOpen
        } else if has(&["splash"]) {
            HatSplash
        } else {
            HatClosed
        }
    } else if has(&["kick", "bass drum", "bombo", "bd", "bassdrum"]) {
        Kick
    } else if has(&["side", "cross", "stick", "aro lateral"]) {
        SnareCross
    } else if has(&["rim", "aro"]) {
        SnareRim
    } else if has(&["flam"]) {
        SnareFlam
    } else if has(&["drag", "ruff"]) {
        SnareDrag
    } else if has(&["buzz", "roll", "redoble"]) {
        SnareBuzz
    } else if has(&["snare", "caja", "redoblante", "sd"]) {
        Snare
    } else if has(&["clap", "palma"]) {
        Clap
    } else if has(&["tom", "timbal de piso", "floor"]) {
        Tom1
    } else if has(&["cowbell", "cencerro"]) {
        Cowbell
    } else if has(&["bell", "campana"]) {
        RideBell
    } else if has(&["ride"]) {
        Ride
    } else if has(&["china"]) {
        China
    } else if has(&["splash"]) {
        Splash
    } else if has(&["crash", "platillo"]) {
        Crash
    } else if has(&["tamb", "pandereta", "pandero"]) {
        Tambourine
    } else if has(&["shaker", "maraca", "cabasa"]) {
        Shaker
    } else if has(&["guiro", "güiro", "guacharaca", "scrape"]) {
        Guiro
    } else if has(&["conga", "tumba"]) {
        if has(&["low", "baja", "grave", "tumba"]) {
            CongaLow
        } else {
            CongaHigh
        }
    } else if has(&["bongo"]) {
        if has(&["low", "baj", "grave", "hembra"]) {
            BongoLow
        } else {
            BongoHigh
        }
    } else if has(&["timbale", "timbal"]) {
        if has(&["low", "baj", "grave"]) {
            TimbaleLow
        } else {
            TimbaleHigh
        }
    } else if has(&["agogo", "agogô"]) {
        if has(&["low", "baj", "grave"]) {
            AgogoLow
        } else {
            AgogoHigh
        }
    } else if has(&["clave"]) {
        Claves
    } else {
        return None;
    })
}

/// One note a placed groove writes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PlacedNote {
    pub start: Ticks,
    pub length: Ticks,
    pub pitch: u8,
    pub velocity: u8,
}

/// What placing a groove on a kit writes.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Placed {
    /// Sorted by start, then pitch.
    pub notes: Vec<PlacedNote>,
    /// The roles the kit has no key for, even by a fallback: their hits are left out (the
    /// view says so).
    pub missing: Vec<Role>,
}

/// A drum note's length: a 32nd, or less to end before the same key's next stroke.
pub const NOTE_LEN: Ticks = Ticks(120);

/// How far before its stroke a flam's grace is, and a drag's two.
pub const GRACE: i64 = 24;

/// The notes `g` writes on `map`'s kit with its start at `at`. A hit played before the
/// groove's start (a pushed downbeat) sounds on it; nothing sounds past its end.
pub fn place(g: &DrumGroove, map: &KitMap, at: Ticks) -> Placed {
    let mut out = Placed::default();
    let end = g.length.0.max(1);
    for h in &g.hits {
        let Some(fig) = map.figure(h.role) else {
            if !out.missing.contains(&h.role) {
                out.missing.push(h.role);
            }
            continue;
        };
        let t = h.time().0.clamp(0, end - 1);
        let mut put = |t: i64, v: u8| {
            out.notes.push(PlacedNote {
                start: Ticks(at.0 + t),
                length: NOTE_LEN,
                pitch: fig.key(),
                velocity: v.clamp(1, 127),
            });
        };
        let grace = ((h.velocity as u32 * 45) / 100).max(1) as u8;
        match fig {
            Figure::Key(_) => put(t, h.velocity),
            Figure::Flam(_) => {
                put((t - GRACE).max(0), grace);
                put(t, h.velocity);
            }
            Figure::Drag(_) => {
                put((t - 2 * GRACE).max(0), grace);
                put((t - GRACE).max(0), grace);
                put(t, h.velocity);
            }
        }
    }
    out.notes.sort_by_key(|n| (n.start, n.pitch, n.velocity));
    // Two strokes of one key at one tick: the louder plays.
    out.notes.dedup_by(|b, a| {
        if a.start == b.start && a.pitch == b.pitch {
            a.velocity = a.velocity.max(b.velocity);
            true
        } else {
            false
        }
    });
    // Each note ends before its key's next stroke.
    let n = out.notes.len();
    for i in 0..n {
        let (start, pitch) = (out.notes[i].start, out.notes[i].pitch);
        if let Some(next) = out.notes[i + 1..].iter().find(|x| x.pitch == pitch) {
            let gap = next.start.0 - start.0;
            out.notes[i].length = Ticks(NOTE_LEN.0.min(gap).max(1));
        }
    }
    out
}

/// The placed notes as model notes, ids from `next_id`.
pub fn to_notes(p: &Placed, mut next_id: impl FnMut() -> NoteId) -> Vec<Note> {
    p.notes
        .iter()
        .map(|n| Note {
            id: next_id(),
            start: n.start,
            length: n.length,
            pitch: n.pitch,
            velocity: n.velocity,
            muted: false,
            release: 0,
            expr: None,
            tech: None,
            step: None, // r48:motor
        })
        .collect()
}
