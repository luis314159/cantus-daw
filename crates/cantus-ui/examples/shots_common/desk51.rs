//! The song of the boards `docs/round51/window/mezclador-espacio-A-*` (r51:auto, ADR 0199):
//! nine tracks with their inserts, their EQ and their sends to two returns docked right, and
//! more of the same kind up to any number. For the pictures (`shoot_mixer51`) and the tests
//! (`tests/mixer_auto_width_e2e.rs`): both the same desk.

#![allow(dead_code)]

use cantus_core::inst::{InstrumentKind, NativeSpec};
use cantus_core::{
    Color, Dock, EffectKind, InstrumentSpec, MixerStrip, Project, Send, StripEq, StripId,
};
use EffectKind::{Compressor, Delay, Eq, Gate, Limiter, Reverb, Saturator};

/// The boards' EQ curves, as a strip's own three bands `(Hz, dB, Q)`.
type Curve = [(f32, f32, f32); 3];
const FLAT: Curve = [
    (100.0, 0.0, 0.71),
    (1_000.0, 0.0, 0.71),
    (8_000.0, 0.0, 0.71),
];
const LOWCUT: Curve = [
    (120.0, -12.0, 0.71),
    (900.0, 0.0, 0.71),
    (7_000.0, 2.0, 0.71),
];
const BUMP: Curve = [(80.0, 4.0, 0.9), (520.0, -4.5, 1.2), (8_000.0, 0.0, 0.71)];
const AIR: Curve = [
    (110.0, -12.0, 0.71),
    (420.0, -3.0, 1.4),
    (6_500.0, 4.0, 0.71),
];
const SCOOP: Curve = [(90.0, 2.5, 0.8), (800.0, -5.0, 0.9), (9_000.0, 2.0, 0.71)];

/// One strip of the boards: its name, colour, inserts, pan, level, sends (Sala, Eco), EQ.
struct Row {
    name: &'static str,
    color: u32,
    inserts: &'static [EffectKind],
    pan: f32,
    db: f32,
    sends: [Option<f32>; 2],
    eq: Curve,
}

const AMBER: u32 = 0xEBB64D;
const BLUE: u32 = 0x86B6F2;
const GREEN: u32 = 0xA3D277;
const VIOLET: u32 = 0xB99AF5;
const TEAL: u32 = 0x4FC6C0;
const PINK: u32 = 0xEC9AC6;

const SONG: [Row; 9] = [
    row(
        "Bombo",
        AMBER,
        &[Eq, Compressor],
        0.0,
        -2.5,
        [None, None],
        BUMP,
    ),
    row(
        "Caja",
        AMBER,
        &[Eq, Gate, Compressor],
        -0.06,
        -4.0,
        [Some(-15.0), None],
        SCOOP,
    ),
    row("Hi-hat", AMBER, &[Eq], 0.24, -8.5, [None, None], LOWCUT),
    row(
        "Bajo",
        BLUE,
        &[Eq, Compressor, Saturator],
        0.0,
        -3.0,
        [None, None],
        BUMP,
    ),
    row(
        "Acordes",
        GREEN,
        &[Eq, Compressor],
        -0.2,
        0.0,
        [Some(-9.0), Some(-18.0)],
        SCOOP,
    ),
    row(
        "Lead",
        VIOLET,
        &[Eq, Delay],
        0.12,
        -5.5,
        [Some(-12.0), Some(-9.5)],
        AIR,
    ),
    row(
        "Pad",
        TEAL,
        &[Eq, Reverb],
        0.0,
        -9.5,
        [Some(-8.0), None],
        LOWCUT,
    ),
    row(
        "Voz",
        PINK,
        &[Eq, Compressor, Gate, Saturator],
        0.0,
        -1.5,
        [Some(-10.5), Some(-14.0)],
        AIR,
    ),
    row("Arpa", BLUE, &[Eq], -0.28, -7.0, [Some(-6.0), None], FLAT),
];

const fn row(
    name: &'static str,
    color: u32,
    inserts: &'static [EffectKind],
    pan: f32,
    db: f32,
    sends: [Option<f32>; 2],
    eq: Curve,
) -> Row {
    Row {
        name,
        color,
        inserts,
        pan,
        db,
        sends,
        eq,
    }
}

const MORE: [(&str, u32); 15] = [
    ("Coros", PINK),
    ("Piano", GREEN),
    ("Guitarra", TEAL),
    ("Cuerdas", BLUE),
    ("Palmas", AMBER),
    ("Platos", AMBER),
    ("Toms", AMBER),
    ("Sub", BLUE),
    ("Órgano", GREEN),
    ("Coro L", PINK),
    ("Coro R", PINK),
    ("Pluck", VIOLET),
    ("Brillo", VIOLET),
    ("Aire", TEAL),
    ("Subida", TEAL),
];

fn rgb(v: u32) -> Color {
    Color {
        r: (v >> 16) as u8,
        g: (v >> 8) as u8,
        b: v as u8,
    }
}

/// Put `row` on the strip `id`, its sends to the returns `to`.
fn dress_strip(p: &mut Project, id: StripId, row: &Row, to: [StripId; 2]) {
    let effects: Vec<_> = row.inserts.iter().map(|k| p.make_effect(*k)).collect();
    let mut eq = StripEq::default();
    for (b, (hz, db, q)) in eq.bands.iter_mut().zip(row.eq) {
        (b.freq_hz, b.gain_db, b.q) = (hz, db, q);
    }
    let sends = to
        .into_iter()
        .zip(row.sends)
        .filter_map(|(to, db)| {
            Some(Send {
                to,
                level: cantus_core::db_to_linear(db?),
                enabled: true,
                tap: Default::default(),
            })
        })
        .collect();
    let s = p.strips.iter_mut().find(|s| s.id == id).expect("the strip");
    (s.effects, s.eq, s.sends) = (effects, eq, sends);
    (s.pan, s.gain_db) = (row.pan, row.db);
}

/// The desk of the boards on `p`, a song whose tracks each have a strip: `n` tracks (the
/// first `n` kept, more added after them), the strips a new song has — sixteen at least, the
/// last three docked right — and the two returns, *Sala* and *Eco*, on the first two of them.
pub fn dress(mut p: Project, n: usize) -> Project {
    p.tracks.truncate(n);
    let kept: Vec<StripId> = p.tracks.iter().filter_map(|t| t.strip).collect();
    p.strips.retain(|s| kept.contains(&s.id));
    let mut k = p.tracks.len().saturating_sub(SONG.len());
    while p.tracks.len() < n {
        let (stem, color) = MORE[k % MORE.len()];
        let turn = k / MORE.len();
        let name = if turn == 0 {
            stem.to_string()
        } else {
            format!("{stem} {}", turn + 1)
        };
        let mut t = p.make_track(name.clone());
        t.color = rgb(color);
        t.instrument = InstrumentSpec::Native(NativeSpec::new(if color == AMBER {
            InstrumentKind::AcousticDrums
        } else {
            InstrumentKind::Analog
        }));
        let id = StripId(p.alloc_id());
        let mut s = MixerStrip::fresh(id);
        s.name = name;
        s.color = Some(rgb(color));
        t.strip = Some(id);
        p.strips.push(s);
        p.tracks.push(t);
        k += 1;
    }
    while p.strips.len() < (n + 3).max(16) {
        let s = p.make_strip("");
        p.strips.push(s);
    }
    let first = p.strips.len() - 3;
    let to = [p.strips[first].id, p.strips[first + 1].id];
    for s in &mut p.strips[first..] {
        s.dock = Dock::Right;
    }
    let returns = [
        row("Sala", GREEN, &[Reverb], 0.0, -6.0, [None, None], LOWCUT),
        row("Eco", GREEN, &[Delay, Eq], 0.0, -8.0, [None, None], LOWCUT),
    ];
    for (id, r) in to.into_iter().zip(&returns) {
        dress_strip(&mut p, id, r, to);
        let s = p.strips.iter_mut().find(|s| s.id == id).expect("a return");
        s.name = r.name.into();
        s.color = Some(rgb(r.color));
    }
    for i in 0..n {
        let (id, name) = {
            let t = &p.tracks[i];
            (t.strip.expect("its strip"), t.name.clone())
        };
        if let Some(r) = SONG.iter().find(|r| r.name == name) {
            dress_strip(&mut p, id, r, to);
            continue;
        }
        let k = i.saturating_sub(SONG.len());
        let more = Row {
            name: "",
            color: 0,
            inserts: [&[Eq][..], &[Eq, Compressor], &[Eq, Reverb]][k % 3],
            pan: [0.0, -0.24, 0.24, 0.0, -0.1][k % 5],
            db: [-3.5, -6.0, -4.5, -8.0, -5.0, -10.0, -7.5][k % 7],
            sends: [[Some(-12.0), None], [None, None], [Some(-9.0), Some(-15.0)]][k % 3],
            eq: [FLAT, LOWCUT, SCOOP, AIR][k % 4],
        };
        dress_strip(&mut p, id, &more, to);
    }
    p.master.effects = [Eq, Compressor, Limiter]
        .into_iter()
        .map(|k| p.make_effect(k))
        .collect();
    p
}

/// The boards' tracks without their clips or takes, for a test: `n` of them.
pub fn song(n: usize) -> Project {
    let mut p = Project::new("Desk");
    p.tracks.clear();
    p.strips.clear();
    for r in SONG.iter().take(n) {
        let mut t = p.make_track(r.name);
        t.color = rgb(r.color);
        let id = StripId(p.alloc_id());
        let mut s = MixerStrip::fresh(id);
        s.name = r.name.into();
        s.color = Some(rgb(r.color));
        t.strip = Some(id);
        p.strips.push(s);
        p.tracks.push(t);
    }
    dress(p, n)
}
