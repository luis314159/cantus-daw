//! **Cedar Creek** — a bluegrass breakdown in A major at 120 BPM (r43:arcus-ship), an
//! original tune for Arcus's fiddle.
//!
//! Arcus's violin on its *Fiddle* character leads (the bow near the bridge, grit, a steel
//! set, a fiddler's own player — ADR 0164, ADR 0166): the shuffles' bows, slides and
//! blue notes, the chop on the kick-off and behind the banjo, and the open strings rung
//! beside the tune with one bow on two strings. Fides plays the banjo's rolls and the
//! guitar's boom-chuck; Arcus's double bass plays the two-beat pizzicato; Pulsus II's jazz
//! kit plays brushes. Kick-off 2 · A 8 · A 8 · B 8 · B 8 · banjo break 8 · A 8 · B 8 ·
//! tag 3 = 61 bars, about two minutes.

use super::bowed::{self, FiddleLine, Shuffle};
use super::parts::{bars, drums};
use super::song::{self, colors, native, Feel, Song};
use super::theory::{chord, shift, Ev};
use crate::i18n::t;
use cantus_core::{Color, EffectKind as K, InstrumentKind as I, LaneKind, Project, TrackIcon};

pub const BPM: f64 = 120.0;

/// The kick-off: chops on 2 and 4, then a run up into the tune.
const KICKOFF: &str = "r:1 A4:0.25c r:0.75 r:1 A4:0.25c r:0.75 | \
     r:1 B4:0.25c r:0.75 E4:0.5 F#4:0.5 G#4:0.5 B4:0.5";
/// The A part: | A | D | A | E | A | D | A E | A |.
const A_PART: &str = "A4:0.5 C#5:0.5 E5:0.5 C#5:0.5 A5:0.5 G#5:0.5 A5:0.5 E5:0.5 | \
     F#5:0.5/ E5:0.5 D5:0.5 E5:0.5 F#5:0.5 A5:0.5 F#5:0.5 D5:0.5 | \
     E5:0.5 C#5:0.5 A4:0.5 C#5:0.5 E5:0.5 F#5:0.5 E5:0.5 C#5:0.5 | \
     B4:0.5 C#5:0.5 D5:0.5b B4:0.5 G#4:0.5 A4:0.5 B4:0.5 G#4:0.5 | \
     A4:0.5 C#5:0.5/ E5:0.5 C#5:0.5 A5:0.5 G#5:0.5 A5:0.5 B5:0.5 | \
     A5:0.5g F#5:0.5 D5:0.5 F#5:0.5 A5:0.5 B5:0.5 A5:0.5 F#5:0.5 | \
     E5:0.5w C#5:0.5w A4:0.5w C#5:0.5w B4:0.5w G#4:0.5w E4:0.5w G#4:0.5w | \
     A4:1 E5:0.5 C#5:0.5 A4:1 E4:0.5 G#4:0.5";
/// The B part: | D | A | D | E | D | A | E | A |.
const B_PART: &str = "A5:0.5 B5:0.5 A5:0.5 F#5:0.5 D5:0.5 F#5:0.5 A5:0.5 F#5:0.5 | \
     E5:0.5 F#5:0.5 E5:0.5 C#5:0.5 A4:0.5 C#5:0.5 E5:0.5 C#5:0.5 | \
     D5:0.5 E5:0.5 F#5:0.5 G5:0.5b A5:0.5 B5:0.5 A5:0.5 F#5:0.5 | \
     G#5:0.5 F#5:0.5 E5:0.5 D5:0.5 B4:0.5 D5:0.5 E5:0.5 G#5:0.5 | \
     A5:0.5 B5:0.5 A5:0.5 F#5:0.5 >D6:1/ A5:1 | \
     C#6:0.5 B5:0.5 A5:0.5 E5:0.5 C#5:0.5 E5:0.5 A5:0.5 C#6:0.5 | \
     B5:0.5w G#5:0.5w E5:0.5w G#5:0.5w B5:0.5w A5:0.5w G#5:0.5w F#5:0.5w | \
     A5:1 E5:0.5 C#5:0.5 A4:1 r:1";
/// The tag: a run down, the turnaround, and the last hit.
const TAG: &str = "A5:0.5 G#5:0.5 F#5:0.5 E5:0.5 C#5:0.5 B4:0.5 A4:0.5 C#5:0.5 | \
     E5:0.5 C#5:0.5 B4:0.5 G#4:0.5 A4:1 E4:0.5 G#4:0.5 | >A4:0.75 r:3.25";

/// The chords, a bar each (a pair is two beats each).
const KICK_CHORDS: [&str; 2] = ["A", "E"];
const A_CHORDS: [&str; 8] = ["A", "D", "A", "E", "A", "D", "A E", "A"];
const B_CHORDS: [&str; 8] = ["D", "A", "D", "E", "D", "A", "E", "A"];
const TAG_CHORDS: [&str; 3] = ["A", "E A", "A"];

/// The sections: name key, first bar, bars, the fiddle's line (or none), its shuffle, its
/// drones, its dynamic (CC1), the chords.
type Section = (
    &'static str,
    f64,
    f64,
    Option<&'static str>,
    Shuffle,
    bool,
    f32,
    &'static [&'static str],
);
const FORM: [Section; 9] = [
    (
        "kickoff",
        0.0,
        2.0,
        Some(KICKOFF),
        Shuffle::Nashville,
        true,
        0.7,
        &KICK_CHORDS,
    ),
    (
        "a_part",
        2.0,
        8.0,
        Some(A_PART),
        Shuffle::Nashville,
        false,
        0.62,
        &A_CHORDS,
    ),
    (
        "a_part",
        10.0,
        8.0,
        Some(A_PART),
        Shuffle::Nashville,
        true,
        0.66,
        &A_CHORDS,
    ),
    (
        "b_part",
        18.0,
        8.0,
        Some(B_PART),
        Shuffle::Georgia,
        true,
        0.7,
        &B_CHORDS,
    ),
    (
        "b_part",
        26.0,
        8.0,
        Some(B_PART),
        Shuffle::Georgia,
        true,
        0.72,
        &B_CHORDS,
    ),
    (
        "banjo",
        34.0,
        8.0,
        None,
        Shuffle::Nashville,
        true,
        0.6,
        &A_CHORDS,
    ),
    (
        "a_part",
        42.0,
        8.0,
        Some(A_PART),
        Shuffle::Nashville,
        true,
        0.7,
        &A_CHORDS,
    ),
    (
        "b_part",
        50.0,
        8.0,
        Some(B_PART),
        Shuffle::Georgia,
        true,
        0.74,
        &B_CHORDS,
    ),
    (
        "tag",
        58.0,
        3.0,
        Some(TAG),
        Shuffle::Nashville,
        true,
        0.74,
        &TAG_CHORDS,
    ),
];

/// The chord sounding at `beat` of a section whose bars are `chords`.
fn chord_at(chords: &[&str], beat: f64) -> &'static str {
    let bar = ((beat / 4.0).floor().max(0.0) as usize).min(chords.len() - 1);
    let names: Vec<&str> = chords[bar].split(' ').collect();
    let half = if names.len() > 1 && beat.rem_euclid(4.0) >= 2.0 {
        1
    } else {
        0
    };
    match names[half] {
        "A" => "A",
        "D" => "D",
        "E" => "E",
        other => panic!("a chord Cedar Creek does not play: {other}"),
    }
}

/// The pitch classes of the chord sounding at `beat`.
fn classes_at(chords: &[&str], beat: f64) -> Vec<u8> {
    chord(chord_at(chords, beat)).classes()
}

const KICK: u8 = 36;
const RIM: u8 = 37;
const BRUSH: u8 = 38;
const PEDAL: u8 = 44;
const CRASH: u8 = 49;
const RIDE: u8 = 51;

/// The banjo's left hand for a chord (capo 2, open-G shapes): its low, middle and high
/// strings' notes and the drone (the fifth string's A, the first string's B under E).
fn banjo_shape(c: &str) -> [u8; 4] {
    match c {
        "A" => [57, 61, 64, 69],
        "D" => [57, 62, 66, 69],
        _ => [56, 59, 64, 71],
    }
}

/// The guitar's bass notes (root, alternate) and its strummed chord.
fn guitar_shape(c: &str) -> ([u8; 2], &'static [u8]) {
    match c {
        "A" => ([45, 40], &[52, 57, 61, 64]),
        "D" => ([50, 45], &[57, 62, 66]),
        _ => ([40, 47], &[52, 56, 59, 64]),
    }
}

/// The double bass's root and the fifth under it.
fn bass_shape(c: &str) -> [u8; 2] {
    match c {
        "A" => [33, 28],
        "D" => [38, 33],
        _ => [28, 35],
    }
}

/// The banjo's backup: a quiet forward roll in eighths.
fn banjo_backup(chords: &[&str]) -> Vec<Ev> {
    let mut out = Vec::new();
    for (bar, _) in chords.iter().enumerate() {
        for e in 0..8 {
            let at = bar as f64 * 4.0 + e as f64 * 0.5;
            let s = banjo_shape(chord_at(chords, at));
            let pick = [0, 1, 2, 3, 1, 2, 0, 3][e];
            out.push(Ev::new(at, 0.45, s[pick], if e % 2 == 0 { 54 } else { 46 }));
        }
    }
    out
}

/// The banjo's break: the tune in sixteenth-note rolls, its notes on the thumb's beats
/// (an octave down where the tune sits above the banjo), the chord's strings and the drone
/// between.
fn banjo_break(chords: &[&str], tune: &[bowed::Written]) -> Vec<Ev> {
    let melody_at = |beat: f64| {
        tune.iter().rev().find(|w| w.at <= beat + 1e-9).map(|w| {
            if w.key > 74 {
                w.key - 12
            } else {
                w.key
            }
        })
    };
    let mut out = Vec::new();
    let sixteenths = chords.len() * 16;
    for i in 0..sixteenths {
        let at = i as f64 * 0.25;
        let s = banjo_shape(chord_at(chords, at));
        let k = i % 8;
        let (key, vel) = match k {
            0 | 3 | 6 => (melody_at(at).unwrap_or(s[0]), 96),
            1 | 4 => (s[1], 62),
            2 | 7 => (s[3], 58),
            _ => (s[2], 64),
        };
        out.push(Ev::new(at, 0.3, key, vel));
    }
    // A note on the same key twice at once is a mistake in the writing: none here, but a
    // melody note that is the drone's key keeps only one.
    out.dedup_by(|a, b| a.at == b.at && a.pitch == b.pitch);
    out
}

/// The guitar's boom-chuck: the bass note on 1 and 3 (the root, then the alternate), the
/// chord strummed down on 2 and 4.
fn guitar(chords: &[&str]) -> Vec<Ev> {
    let mut out = Vec::new();
    for bar in 0..chords.len() {
        for beat in 0..4 {
            let at = bar as f64 * 4.0 + beat as f64;
            let (bass, strum) = guitar_shape(chord_at(chords, at));
            if beat % 2 == 0 {
                out.push(Ev::new(at, 0.9, bass[beat / 2], 92));
            } else {
                for (j, k) in strum.iter().enumerate() {
                    out.push(Ev::new(at + 0.012 * j as f64, 0.42, *k, 78 - 3 * j as u8));
                }
            }
        }
    }
    out
}

/// The double bass's two-beat: the root on 1, the fifth under it on 3; the last bar walks
/// up into what comes next.
fn bass_line(chords: &[&str], walk: bool) -> Vec<Ev> {
    let mut out = Vec::new();
    let n = chords.len();
    for bar in 0..n {
        let at = bar as f64 * 4.0;
        let first = bass_shape(chord_at(chords, at));
        let third = bass_shape(chord_at(chords, at + 2.0));
        if walk && bar == n - 1 {
            let r = first[0];
            out.push(Ev::new(at, 0.9, r, 100));
            out.push(Ev::new(at + 2.0, 0.9, r + 2, 92));
            out.push(Ev::new(at + 3.0, 0.9, r + 4, 94));
        } else {
            out.push(Ev::new(at, 1.6, first[0], 100));
            out.push(Ev::new(at + 2.0, 1.6, third[1], 92));
        }
    }
    out
}

/// The brushes: the train beat — swept eighths on the snare, the accents on 2 and 4, the
/// kick on 1 and 3, the pedal hat with the accents — a crash at the section's start.
fn brushes(n: usize, crash: bool) -> Vec<Ev> {
    let q = 0.25;
    bars(n, 4.0, |b| {
        let mut v = drums(
            &[
                ("g.g.x.g.g.g.x.g.", BRUSH),
                ("o.......o.......", KICK),
                ("....o.......o...", PEDAL),
            ],
            q,
        );
        if b == 0 && crash {
            v.extend(drums(&[("X...............", CRASH)], q));
        }
        if b == n - 1 {
            v.extend(drums(&[("..............g.", RIM)], q));
        }
        v
    })
}

/// The fiddle's backup behind the banjo: a chop on 2 and 4, on the chord's two strings.
fn chops(chords: &[&str]) -> String {
    let mut s = String::new();
    for bar in 0..chords.len() {
        for beat in [1.0, 3.0] {
            let key = match chord_at(chords, bar as f64 * 4.0 + beat) {
                "A" => "A4",
                "D" => "D4",
                _ => "B4",
            };
            s.push_str(&format!("r:1 {key}:0.25c r:0.75 "));
        }
    }
    s
}

pub fn build() -> Project {
    let mut s = Song::new(&t("demos.song.fiddle"), BPM, 0xCEDA_C4EE);
    let jazz = song::kit("pulsus.kit.jazz");

    // ---- the band ----
    let fid = s.part(
        &t("demos.track.fiddle"),
        native(I::BowedString, "arcus.preset.violin_fiddle", &[]),
        Color::rgb(0xD9, 0xA4, 0x41),
        TrackIcon::Strings,
    );
    let banjo = s.part(
        &t("demos.track.banjo"),
        native(I::Resonator, "fides.preset.banjo", &[]),
        colors::PLUCK,
        TrackIcon::Strings,
    );
    let gtr = s.part(
        &t("demos.track.guitar"),
        native(I::Resonator, "fides.preset.nylon", &[]),
        colors::BELLS,
        TrackIcon::Strings,
    );
    let bass = s.part(
        &t("demos.track.double_bass"),
        native(I::BowedString, "arcus.preset.bass_pizz", &[]),
        colors::BASS,
        TrackIcon::Strings,
    );
    let kit = s.part(
        &t("demos.track.drums"),
        song::pads(&jazz, &[KICK, RIM, BRUSH, PEDAL, CRASH, RIDE]),
        colors::SNARE,
        TrackIcon::Drums,
    );
    s.feel(
        kit,
        Feel {
            jitter: 0.008,
            ..Feel::HUMAN
        },
    );

    // ---- the desk ----
    let room = s.ret(&t("demos.strip.reverb"));
    s.insert(
        fid.strip,
        K::Eq,
        None,
        &[
            ("b0.used", 1.0),
            ("b0.shape", 3.0),
            ("b0.freq", 160.0),
            ("b0.slope", 12.0),
            ("b1.used", 1.0),
            ("b1.freq", 2_600.0),
            ("b1.gain", 1.5),
            ("b1.q", 0.9),
        ],
    );
    s.insert(fid.strip, K::Compressor, Some("comp.preset.vocal"), &[]);
    for part in [banjo, gtr] {
        s.insert(
            part.strip,
            K::Eq,
            None,
            &[
                ("b0.used", 1.0),
                ("b0.shape", 3.0),
                ("b0.freq", 110.0),
                ("b0.slope", 12.0),
            ],
        );
    }
    s.insert(
        bass.strip,
        K::Eq,
        None,
        &[
            ("b0.used", 1.0),
            ("b0.shape", 3.0),
            ("b0.freq", 32.0),
            ("b0.slope", 24.0),
            ("b1.used", 1.0),
            ("b1.freq", 700.0),
            ("b1.gain", 2.0),
            ("b1.q", 1.2),
        ],
    );
    s.insert(bass.strip, K::Compressor, Some("comp.preset.bass"), &[]);
    s.insert(kit.strip, K::Compressor, Some("comp.preset.drum_bus"), &[]);
    s.insert(
        room,
        K::Space,
        Some("space.preset.drum_room"),
        &[("mix", 1.0), ("decay", 1.3)],
    );
    for (part, level) in [
        (fid, -12.0),
        (banjo, -16.0),
        (gtr, -16.0),
        (bass, -24.0),
        (kit, -18.0),
    ] {
        s.send(part.strip, room, level);
    }
    s.master(
        K::Eq,
        None,
        &[
            ("b0.used", 1.0),
            ("b0.shape", 3.0),
            ("b0.freq", 28.0),
            ("b0.slope", 18.0),
            ("b1.used", 1.0),
            ("b1.shape", 2.0),
            ("b1.freq", 10_000.0),
            ("b1.gain", 1.0),
        ],
    );
    s.master(K::Multiband, Some("mb.preset.glue"), &[]);
    s.master(K::Stereo, Some("preset.st.master_low"), &[]);
    s.master(K::Maximizer, Some("preset.max.streaming"), &[("gain", 4.5)]);

    // Levels, set by ear-in-numbers (every part rendered alone, measured, then placed).
    // r43:arcus-fix — Arcus's presets moved to the browser's level windows (ADR 0157): the
    // Fiddle 0.2 dB down, the bass's pizzicato 0.1 dB; the song's balance kept by the trims.
    s.trim(fid, 0.2);
    s.mix(fid.strip, 0.0, -0.1);
    s.trim(banjo, 0.0);
    s.mix(banjo.strip, -1.0, 0.35);
    s.trim(gtr, 0.0);
    s.mix(gtr.strip, -3.0, -0.35);
    s.trim(bass, 0.1);
    s.mix(bass.strip, -1.0, 0.05);
    s.trim(kit, 4.0);
    s.mix(kit.strip, -4.0, 0.0);
    s.mix(room, -6.0, 0.0);

    // ---- the music ----
    let tune_a = bowed::line(A_PART);
    let mut first_a = true;
    let mut first_b = true;
    for (i, (key, at, len, text, shuffle, drone, dynamic, chords)) in FORM.iter().enumerate() {
        let name = song::section(key);
        let chords: &[&str] = chords;
        let ring = |beat: f64| classes_at(chords, beat);
        let line = match text {
            Some(text) => text.to_string(),
            None => chops(chords),
        };
        let played = bowed::fiddle(&FiddleLine {
            text: &line,
            shuffle: *shuffle,
            drone: drone.then_some(&ring as &dyn Fn(f64) -> Vec<u8>),
            dynamic: *dynamic,
            bpm: BPM,
            seed: 0xF1DD_1E00 + i as u64,
        });
        s.bowed_clip(
            fid,
            &name,
            *at,
            *len,
            &played.notes,
            &[
                (LaneKind::Cc(1), &played.cc1),
                (LaneKind::Cc(11), &played.cc11),
                (LaneKind::Cc(21), &played.cc21),
            ],
        );
        if *key == "kickoff" {
            continue;
        }
        let tag = *key == "tag";
        // The tag's band plays its first two bars; the third is the last hit, all together.
        let band: &[&str] = if tag { &chords[..2] } else { chords };
        let bars_played = band.len() as f64;
        s.clip(gtr, &name, *at, bars_played, &guitar(band));
        s.clip(bass, &name, *at, bars_played, &bass_line(band, !tag));
        let mut d = brushes(band.len(), true);
        if tag {
            let hit = at + bars_played;
            d.extend(shift(
                &drums(&[("X...", KICK), ("X...", CRASH), ("x...", BRUSH)], 0.25),
                4.0 * bars_played,
            ));
            let (_, strum) = guitar_shape("A");
            let mut g = vec![Ev::new(0.0, 2.0, 45, 100)];
            g.extend(
                strum
                    .iter()
                    .enumerate()
                    .map(|(j, k)| Ev::new(0.012 * (j + 1) as f64, 2.0, *k, 88)),
            );
            s.clip(gtr, &name, hit, 1.0, &g);
            s.clip(bass, &name, hit, 1.0, &[Ev::new(0.0, 2.0, 33, 110)]);
            let b = banjo_shape("A");
            s.clip(
                banjo,
                &name,
                hit,
                1.0,
                &[
                    Ev::new(0.0, 1.5, b[0], 96),
                    Ev::new(0.02, 1.5, b[1], 90),
                    Ev::new(0.04, 1.5, b[2], 90),
                ],
            );
        }
        s.clip(kit, &name, *at, *len, &d);
        match *key {
            "banjo" => s.clip(banjo, &name, *at, *len, &banjo_break(chords, &tune_a)),
            // The banjo sits out the first A and the first B, then rolls behind the fiddle.
            "a_part" if first_a => first_a = false,
            "b_part" if first_b => first_b = false,
            _ => s.clip(banjo, &name, *at, bars_played, &banjo_backup(band)),
        }
    }
    s.finish()
}
