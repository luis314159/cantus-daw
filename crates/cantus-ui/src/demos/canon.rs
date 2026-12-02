//! **Canon in D** — Johann Pachelbel's canon over a ground (c. 1680; he died in 1706, the
//! music is in the public domain), in Cantus's own arrangement for Arcus's classical
//! strings at 64 BPM (r43:arcus-ship).
//!
//! The cello lays down the eight-note ground and the double bass doubles it; the first
//! violin plays a variation every two bars, the second violin plays each one two bars later
//! and the viola two bars after that — a canon at the unison (the viola an octave down
//! where its range allows), as Pachelbel wrote it for three violins. The first variations
//! are Pachelbel's; the rest are written for this arrangement over his ground. Chorda's
//! baroque piano realises the continuo in the middle; the bass turns to pizzicato for the
//! light variations and back to the bow for the last; a ritardando into the final chord.
//! Sixteen times the ground, then the chord: about two and a half minutes.
//!
//! Every bowed part is played by Arcus's classical player (ADR 0166) from what a player
//! writes: slurs, bows, the strokes, a dynamic on CC1.

use super::bowed::{self, Played, Role};
use super::parts::lay;
use super::song::{self, colors, native, Song};
use super::theory::Ev;
use crate::i18n::t;
use cantus_core::tempo::TempoPoint;
use cantus_core::{EffectKind as K, InstrumentKind as I, LaneKind, Project, Ticks, TrackIcon};

pub const BPM: f64 = 64.0;
/// Beats in one statement of the ground (two bars).
const GROUND_BEATS: f64 = 8.0;

/// Pachelbel's ground, a chord a beat: D A Bm F#m G D G A.
const CHART: [(&str, f64); 8] = [
    ("D", 1.0),
    ("A", 1.0),
    ("Bm", 1.0),
    ("F#m", 1.0),
    ("G", 1.0),
    ("D", 1.0),
    ("G", 1.0),
    ("A", 1.0),
];
/// The ground on the cello, quarter notes.
const GROUND: &str = "D3:1 A2:1 B2:1 F#2:1 G2:1 D2:1 G2:1 A2:1";
/// The ground walking in eighths (the climax): the root, then the chord's fifth.
const GROUND_WALK: &str = "D3:0.5 A3:0.5 A2:0.5 E3:0.5 B2:0.5 F#3:0.5 F#2:0.5 C#3:0.5 \
     G2:0.5 D3:0.5 D2:0.5 A2:0.5 G2:0.5 D3:0.5 A2:0.5 E3:0.5";
/// The double bass's ground: the cello's an octave under where the bass reaches.
const BASS_GROUND: &str = "D2:1 A1:1 B1:1 F#1:1 G1:1 D2:1 G1:1 A1:1";
/// The same, plucked (a pizzicato on each beat).
const BASS_PIZZ: &str = "D2:1p A1:1p B1:1p F#1:1p G1:1p D2:1p G1:1p A1:1p";

/// The variations, two bars each over the ground. 1–4 are Pachelbel's; 5–12 this
/// arrangement's (every beat opens on a note of its chord).
const VAR: [&str; 12] = [
    // 1: the descending crotchets.
    "F#5:1( E5:1) D5:1( C#5:1) B4:1( A4:1) B4:1( C#5:1)",
    // 2: the same, a third down.
    "D5:1( C#5:1) B4:1( A4:1) G4:1( F#4:1) G4:1( E4:1)",
    // 3: the quavers.
    "D4:0.5( F#4:0.5 A4:0.5 G4:0.5) F#4:0.5( D4:0.5 F#4:0.5 E4:0.5) \
     D4:0.5( B3:0.5 D4:0.5 A4:0.5) G4:0.5( B4:0.5 A4:0.5 G4:0.5)",
    // 4: the leaping quavers.
    "F#4:0.5( D4:0.5) E4:0.5( C#5:0.5) D5:0.5( F#5:0.5) A5:0.5( A4:0.5) \
     B4:0.5( G4:0.5) A4:0.5( F#4:0.5) D4:0.5( D5:0.5) D5:0.5( C#5:0.5)",
    // 5: semiquavers falling by step from each beat's note.
    "F#5:0.25( D5:0.25 E5:0.25 F#5:0.25) E5:0.25( C#5:0.25 D5:0.25 E5:0.25) \
     D5:0.25( B4:0.25 C#5:0.25 D5:0.25) C#5:0.25( A4:0.25 B4:0.25 C#5:0.25) \
     B4:0.25( G4:0.25 A4:0.25 B4:0.25) A4:0.25( F#4:0.25 G4:0.25 A4:0.25) \
     B4:0.25( G4:0.25 A4:0.25 B4:0.25) C#5:0.25( A4:0.25 B4:0.25 C#5:0.25)",
    // 6: broken chords falling through each beat.
    "D5:0.25( A4:0.25 F#4:0.25 A4:0.25) C#5:0.25( A4:0.25 E4:0.25 A4:0.25) \
     B4:0.25( F#4:0.25 D4:0.25 F#4:0.25) A4:0.25( F#4:0.25 C#4:0.25 F#4:0.25) \
     G4:0.25( D4:0.25 B3:0.25 D4:0.25) F#4:0.25( D4:0.25 A3:0.25 D4:0.25) \
     G4:0.25( D4:0.25 B3:0.25 D4:0.25) A4:0.25( E4:0.25 C#4:0.25 E4:0.25)",
    // 7: a singing line, dotted.
    "A5:1 E5:0.5( A5:0.5) F#5:1 C#5:0.5( F#5:0.5) D5:1 A5:0.75( F#5:0.25) \
     G5:0.5( B5:0.5) A5:0.5( G5:0.5)",
    // 8: arpeggios rising to the climax.
    "D5:0.25( F#5:0.25 A5:0.25 F#5:0.25) C#5:0.25( E5:0.25 A5:0.25 E5:0.25) \
     D5:0.25( F#5:0.25 B5:0.25 F#5:0.25) C#5:0.25( F#5:0.25 A5:0.25 F#5:0.25) \
     B4:0.25( D5:0.25 G5:0.25 D5:0.25) A4:0.25( D5:0.25 F#5:0.25 D5:0.25) \
     B4:0.25( D5:0.25 G5:0.25 B5:0.25) A5:0.25( E5:0.25 C#5:0.25 E5:0.25)",
    // 9: long notes held across the chords they share, the last one suspended.
    ">A5:2 F#5:2 D5:2 D5:1( C#5:1),",
    // 10: light, off the string.
    "F#5:0.5i D5:0.5i E5:0.5i C#5:0.5i D5:0.5i B4:0.5i C#5:0.5i A4:0.5i \
     B4:0.5i G4:0.5i A4:0.5i F#4:0.5i G4:0.5i B4:0.5i A4:0.5i C#5:0.5i",
    // 11: turns around each beat's note.
    "F#5:0.25( G5:0.25 F#5:0.25 E5:0.25) E5:0.25( F#5:0.25 E5:0.25 D5:0.25) \
     D5:0.25( E5:0.25 D5:0.25 C#5:0.25) C#5:0.25( D5:0.25 C#5:0.25 B4:0.25) \
     B4:0.25( C#5:0.25 B4:0.25 A4:0.25) A4:0.25( B4:0.25 A4:0.25 G4:0.25) \
     B4:0.25( C#5:0.25 B4:0.25 A4:0.25) A4:0.25( B4:0.25 C#5:0.25 D5:0.25)",
    // 12: octaves leaping, the brightest.
    "D5:0.5( D6:0.5) C#6:0.5( A5:0.5) B5:0.5( F#5:0.5) A5:0.5( C#6:0.5) \
     B5:0.5( G5:0.5) A5:0.5( F#5:0.5) G5:0.5( B5:0.5) A5:0.5( C#6:0.5)",
];

/// The first violin's variation on each statement of the ground (0 for none), the
/// statement's dynamic (CC1), and whether the double bass plucks.
const PLAN: [(usize, f32, bool); 16] = [
    (0, 0.38, false),
    (1, 0.42, false),
    (2, 0.46, false),
    (3, 0.5, false),
    (4, 0.54, false),
    (5, 0.58, false),
    (6, 0.62, false),
    (7, 0.66, false),
    (8, 0.72, false),
    (12, 0.78, false),
    (9, 0.66, true),
    (10, 0.5, true),
    (11, 0.56, true),
    (5, 0.62, false),
    (2, 0.54, false),
    (1, 0.44, false),
];

/// The viola plays a variation an octave down when its lowest note stays on the viola (C3).
fn viola_text(v: &str) -> (String, i32) {
    let lowest = bowed::line(v).iter().map(|w| w.key).min().unwrap_or(60);
    (v.to_string(), if lowest >= 60 { -12 } else { 0 })
}

/// A part's line over every statement: `pick(statement)` gives its text (two bars) and how
/// far to transpose it, or none (it rests).
fn whole(pick: impl Fn(usize) -> Option<(String, i32)>) -> Vec<(String, i32)> {
    (0..PLAN.len())
        .map(|c| pick(c).unwrap_or_else(|| ("r:8".to_string(), 0)))
        .collect()
}

/// Play a part statement by statement, its bows running on across them, each statement
/// transposed as asked.
fn play(statements: &[(String, i32)], role: Role, seed: u64) -> Vec<Played> {
    let text: String = statements
        .iter()
        .map(|(s, _)| s.as_str())
        .collect::<Vec<_>>()
        .join(" | ");
    let mut notes = bowed::classical(&text, role, BPM, seed);
    for n in &mut notes {
        let c = ((n.at + 0.01) / GROUND_BEATS).floor().max(0.0) as usize;
        let shift = statements.get(c).map(|s| s.1).unwrap_or(0);
        n.key = (i32::from(n.key) + shift).clamp(0, 127) as u8;
    }
    notes
}

/// CC1 across the piece: each statement's dynamic, a hairpin into the next, with the part's
/// place in the texture over it; the last chord dies away.
fn dynamics(lift: f32) -> Vec<(f64, f32)> {
    let at = |v: f32| (v + lift).clamp(0.05, 1.0);
    let mut pts: Vec<(f64, f32)> = PLAN
        .iter()
        .enumerate()
        .map(|(c, p)| (c as f64 * GROUND_BEATS, at(p.1)))
        .collect();
    let end = PLAN.len() as f64 * GROUND_BEATS;
    pts.push((end, at(0.42)));
    pts.push((end + 4.0, at(0.3)));
    pts
}

/// The points of `lane` from beat `from` to `to`, moved to start at `from`.
fn window(lane: &[(f64, f32)], from: f64, to: f64) -> Vec<(f64, f32)> {
    lane.iter()
        .filter(|(b, _)| *b >= from - 1e-9 && *b <= to + 1e-9)
        .map(|(b, v)| (b - from, *v))
        .collect()
}

pub fn build() -> Project {
    let mut s = Song::new(&t("demos.song.canon"), BPM, 0x00CA_404D);

    // ---- the strings and the continuo: (name, preset, pan, seed) ----
    let parts = [
        (
            "demos.track.violin_1",
            "arcus.preset.violin_cantabile",
            -0.45,
            11.0,
        ),
        (
            "demos.track.violin_2",
            "arcus.preset.violin_cantabile",
            -0.15,
            23.0,
        ),
        (
            "demos.track.viola",
            "arcus.preset.viola_cantabile",
            0.2,
            37.0,
        ),
        (
            "demos.track.cello",
            "arcus.preset.cello_cantabile",
            0.45,
            53.0,
        ),
        (
            "demos.track.double_bass",
            "arcus.preset.bass_cantabile",
            0.3,
            71.0,
        ),
    ];
    let strings: Vec<song::Part> = parts
        .iter()
        .map(|(name, preset, _, seed)| {
            s.part(
                &t(name),
                native(I::BowedString, preset, &[("seed", *seed)]),
                colors::STRINGS,
                TrackIcon::Strings,
            )
        })
        .collect();
    // The baroque preset is tuned to A = 415 Hz (period pitch); Arcus plays at 440, so the
    // continuo comes up to the strings' pitch (it sounded a semitone flat at its entry).
    let keys = s.part(
        &t("demos.track.continuo"),
        native(I::Chorda, "chorda.preset.baroque", &[("a4", 440.0)]),
        colors::KEYS,
        TrackIcon::Keys,
    );
    let (vln1, vln2, vla, vc, cb) = (strings[0], strings[1], strings[2], strings[3], strings[4]);

    // ---- the desk: the strings' bus, a hall, the master ----
    let bus = s.bus(&t("demos.strip.strings_bus"), colors::BUS, &strings);
    let hall = s.ret(&t("demos.strip.reverb"));
    let low_cut = |hz: f32, slope: f32| {
        [
            ("b0.used", 1.0),
            ("b0.shape", 3.0),
            ("b0.freq", hz),
            ("b0.slope", slope),
        ]
    };
    for part in [vln1, vln2, vla] {
        s.insert(part.strip, K::Eq, None, &low_cut(140.0, 12.0));
    }
    s.insert(cb.strip, K::Eq, None, &low_cut(30.0, 24.0));
    s.insert(keys.strip, K::Eq, None, &low_cut(180.0, 12.0));
    s.insert(bus, K::Compressor, Some("comp.preset.glue"), &[]);
    s.insert(
        hall,
        K::Space,
        Some("space.preset.concert_hall"),
        &[("mix", 1.0), ("decay", 2.6)],
    );
    s.send(bus, hall, -9.0);
    s.send(keys.strip, hall, -10.0);
    s.master(K::Eq, None, &low_cut(25.0, 18.0));
    s.master(K::Multiband, Some("mb.preset.glue"), &[]);
    s.master(K::Stereo, Some("preset.st.master_low"), &[]);
    s.master(K::Maximizer, Some("preset.max.streaming"), &[("gain", 6.6)]);
    for (part, (_, _, pan, _)) in strings.iter().zip(parts.iter()) {
        s.mix(part.strip, 0.0, *pan);
    }
    // r43:arcus-fix — Arcus's presets moved to the browser's level windows (ADR 0157): the
    // violins' cantabile 1.4 dB down, the bass's 3.3 dB up; the canon's balance, made against
    // the old levels, kept by the channels' trims (the strings' bus sees what it saw).
    s.trim(vln1, 1.4);
    s.trim(vln2, 1.4);
    s.trim(cb, -3.3);
    s.trim(keys, -2.0);
    s.mix(keys.strip, -6.0, 0.0);
    s.mix(bus, 0.0, 0.0);
    s.mix(hall, -4.0, 0.0);

    // ---- the music ----
    let var = |i: usize| (i > 0).then(|| VAR[i - 1].to_string());
    let v1 = whole(|c| var(PLAN[c].0).map(|v| (v, 0)));
    let v2 = whole(|c| {
        c.checked_sub(1)
            .and_then(|c| var(PLAN[c].0))
            .map(|v| (v, 0))
    });
    let va = whole(|c| {
        c.checked_sub(2)
            .and_then(|c| var(PLAN[c].0))
            .map(|v| viola_text(&v))
    });
    let cello = whole(|c| {
        let g = if (7..10).contains(&c) {
            GROUND_WALK
        } else {
            GROUND
        };
        Some((g.to_string(), 0))
    });
    let bass = whole(|c| {
        let g = if PLAN[c].2 { BASS_PIZZ } else { BASS_GROUND };
        (c >= 1).then(|| (g.to_string(), 0))
    });
    // (part, its notes, its place over the dynamic, its note in the last chord)
    let lines = [
        (vln1, play(&v1, Role::Melody, 1), 0.04f32, "F#5"),
        (vln2, play(&v2, Role::Inner, 2), 0.0, "A4"),
        (vla, play(&va, Role::Inner, 3), -0.02, "D4"),
        (vc, play(&cello, Role::Bass, 4), -0.02, "D3"),
        (cb, play(&bass, Role::Bass, 5), -0.05, "D2"),
    ];
    let end = PLAN.len() as f64 * GROUND_BEATS;
    let phrase = 4.0 * GROUND_BEATS;
    for (part, notes, lift, last) in lines.iter() {
        let cc1 = dynamics(*lift);
        // A clip a phrase (four statements, eight bars), as a player's part is laid out.
        for k in 0..PLAN.len() / 4 {
            let from = k as f64 * phrase;
            let here: Vec<Played> = notes
                .iter()
                .filter(|n| n.at + 1e-6 >= from && n.at < from + phrase)
                .map(|n| Played {
                    at: n.at - from,
                    ..n.clone()
                })
                .collect();
            if here.is_empty() {
                continue;
            }
            let lane = window(&cc1, from, from + phrase);
            let name = format!("{} {}", t("demos.section.canon"), k + 1);
            s.bowed_clip(
                *part,
                &name,
                from / 4.0,
                phrase / 4.0,
                &here,
                &[(LaneKind::Cc(1), &lane)],
            );
        }
        // The final chord, every part on it, under the ritardando's last breath.
        let chord = bowed::classical(&format!("{last}:3.9,"), Role::Melody, 50.0, 9);
        let lane = window(&cc1, end, end + 4.0);
        s.bowed_clip(
            *part,
            &t("demos.section.coda"),
            end / 4.0,
            1.0,
            &chord,
            &[(LaneKind::Cc(1), &lane)],
        );
    }
    // The continuo: the ground's chords in the middle of the keyboard, a beat each, from
    // the fourth statement to the last; then the final chord.
    let laid = lay(&CHART, 3, 57, 72, 64);
    let from = 3.0 * GROUND_BEATS;
    let mut cont: Vec<Ev> = Vec::new();
    for (c, plan) in PLAN.iter().enumerate().skip(3) {
        let vel = (40.0 + 40.0 * plan.1) as u8;
        for (at, len, _, v) in &laid.items {
            for p in v {
                let beat = c as f64 * GROUND_BEATS + at - from;
                cont.push(Ev::new(beat, len * 0.92, *p, vel));
            }
        }
    }
    s.clip(
        keys,
        &t("demos.section.canon"),
        from / 4.0,
        (end - from) / 4.0,
        &cont,
    );
    let fin: Vec<Ev> = [50u8, 57, 62, 66]
        .iter()
        .map(|p| Ev::new(0.0, 3.9, *p, 58))
        .collect();
    s.clip(keys, &t("demos.section.coda"), end / 4.0, 1.0, &fin);

    // The tempo: steady, then a ritardando over the last two statements into the chord.
    s.p.tempo_points = vec![
        TempoPoint {
            tick: Ticks::ZERO,
            bpm: BPM,
            ramp: false,
        },
        TempoPoint {
            tick: Ticks::from_beats_f64(end - 2.0 * GROUND_BEATS),
            bpm: BPM,
            ramp: true,
        },
        TempoPoint {
            tick: Ticks::from_beats_f64(end),
            bpm: 50.0,
            ramp: false,
        },
    ];
    s.finish()
}
