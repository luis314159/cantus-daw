//! r43:arcus-ship — the bowed parts of the demo songs that feature Arcus: a part written as a
//! player reads it, turned into what a player in Cantus enters by hand — each note's
//! articulation and bow (`note_art`, ADR 0158), a per-note bend for a slide or a grace (the
//! piano roll's per-note expression, ADR 0080), and the clip's controller lanes (CC1 the
//! dynamic, CC11 the bow's pulse, CC21 the vibrato). Nothing here a musician could not have
//! drawn in the piano roll.
//!
//! The written line is the demos' melody text ([`super::theory::melody`]'s notes and
//! lengths) with marks after the length: `c` a chop, `/` a slide up from a semitone under,
//! `%` from a minor third under, `g` a hammered grace from a whole step under, `b` a bluesy
//! push up through the note, `w` a stroke of its own (never slurred), `s` staccato, `i`
//! spiccato, `p` pizzicato, `(` starts a slur and `)` ends one (one bow), `,` the phrase ends
//! after the note (the bow lifts). `>` before the note accents it, `_` plays it soft.

use super::theory::note;
use cantus_core::note_art::{Articulation, Bow, BowPart, BowStart, NoteArt};

/// A note as written: beats from the line's start, its key, its marks.
#[derive(Clone, Debug, PartialEq)]
pub struct Written {
    pub at: f64,
    pub len: f64,
    pub key: u8,
    /// +1 accented, −1 soft, 0 as written.
    pub accent: i8,
    pub marks: String,
}

/// A note as played: beats from the clip's start.
#[derive(Clone, Debug, PartialEq)]
pub struct Played {
    pub at: f64,
    pub len: f64,
    pub key: u8,
    pub vel: u8,
    pub art: Option<NoteArt>,
    /// The per-note bend: `(beats from the note's start, semitones)`.
    pub bend: Vec<(f64, f64)>,
}

/// A controller lane's points: `(beat from the clip's start, value 0…1)`.
pub type Lane = Vec<(f64, f32)>;

/// Read a written line. Bar lines (`|`) are for the eye.
pub fn line(text: &str) -> Vec<Written> {
    let mut at = 0.0;
    let mut out = Vec::new();
    for tok in text.split_whitespace() {
        if tok == "|" {
            continue;
        }
        let (name, rest) = tok
            .split_once(':')
            .unwrap_or_else(|| panic!("a bowed note without a length: {tok}"));
        let cut = rest
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(rest.len());
        let (len, marks) = rest.split_at(cut);
        let len: f64 = len
            .parse()
            .unwrap_or_else(|_| panic!("a bad length in {tok}"));
        let (accent, name) = if let Some(n) = name.strip_prefix('>') {
            (1, n)
        } else if let Some(n) = name.strip_prefix('_') {
            (-1, n)
        } else {
            (0, name)
        };
        if name != "r" {
            out.push(Written {
                at,
                len,
                key: note(name),
                accent,
                marks: marks.to_string(),
            });
        }
        at += len;
    }
    out
}

/// The articulation alone, with a bow.
pub fn art(a: Articulation, bow: Option<Bow>) -> NoteArt {
    NoteArt {
        bow,
        ..NoteArt::of(a)
    }
}

/// A seeded number in [−1, 1) (splitmix64): the same song on every machine.
pub fn unit(seed: u64, i: u64) -> f64 {
    let mut z = seed.wrapping_add(i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 52) as f64 - 1.0
}

fn flip(b: Bow) -> Bow {
    match b {
        Bow::Down => Bow::Up,
        Bow::Up => Bow::Down,
    }
}

/// How a fiddler bows a run of eighths: the Nashville shuffle (two slurred, then two
/// separate — long, short, short) or the Georgia shuffle (one, two slurred from the
/// off-beat, one).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Shuffle {
    Nashville,
    Georgia,
}

/// The bows of a fiddle line: `(first, last)` note of each.
fn fiddle_bows(w: &[Written], shuffle: Shuffle) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    let eighth = |k: usize| {
        (w[k].len - 0.5).abs() < 1e-9 && !w[k].marks.contains('w') && !w[k].marks.contains('c')
    };
    let joined = |a: usize, b: usize| (w[b].at - (w[a].at + w[a].len)).abs() < 1e-9;
    while i < w.len() {
        let on_half = w[i].at.rem_euclid(2.0).abs() < 1e-9;
        let four = i + 3 < w.len()
            && (0..4).all(|k| eighth(i + k))
            && (1..4).all(|k| joined(i + k - 1, i + k));
        match shuffle {
            Shuffle::Nashville if four && on_half => {
                out.extend([(i, i + 1), (i + 2, i + 2), (i + 3, i + 3)]);
                i += 4;
            }
            Shuffle::Georgia if four && on_half => {
                out.extend([(i, i), (i + 1, i + 2), (i + 3, i + 3)]);
                i += 4;
            }
            _ => {
                out.push((i, i));
                i += 1;
            }
        }
    }
    out
}

/// The open strings of a violin: G3, D4, A4, E5.
const OPEN: [u8; 4] = [55, 62, 69, 76];

/// The open string a fiddler rings beside `key` under a chord of `classes` (pitch classes):
/// the string below the note's when it is in the chord, else the one above it, else none.
pub fn drone_for(key: u8, classes: &[u8]) -> Option<u8> {
    let s = OPEN.iter().rposition(|o| *o <= key)?;
    let ok = |o: u8| classes.contains(&(o % 12)) && o != key;
    if s > 0 && ok(OPEN[s - 1]) && key - OPEN[s - 1] <= 14 {
        return Some(OPEN[s - 1]);
    }
    if s + 1 < OPEN.len() && ok(OPEN[s + 1]) && OPEN[s + 1] - key >= 3 {
        return Some(OPEN[s + 1]);
    }
    None
}

/// A fiddle line played: its notes (the drones in them, one bow on two strings — the Fiddle
/// preset's `bow.pair`, ADR 0164) and its CC1, CC11 and CC21 lanes.
pub struct Fiddled {
    pub notes: Vec<Played>,
    pub cc1: Lane,
    pub cc11: Lane,
    pub cc21: Lane,
}

/// What a fiddle line asks of the fiddler.
pub struct FiddleLine<'a> {
    pub text: &'a str,
    pub shuffle: Shuffle,
    /// The open string rung beside each note (`drone_for`), from the chord sounding at a beat.
    pub drone: Option<&'a dyn Fn(f64) -> Vec<u8>>,
    /// CC1: the line's dynamic.
    pub dynamic: f32,
    pub bpm: f64,
    pub seed: u64,
}

/// A fiddler's playing of `f` (after round 42's study of fiddling, `docs/round42/fiddle.md`):
/// the shuffle's bows alternating, the long on-beat eighth a little louder and the
/// off-beat a little late (the lilt), the slides, graces and blue notes as per-note bends,
/// a chop from the air at the frog, a separate stroke changing bow on the string, the
/// drone's open string bowed with the melody's note, a little late vibrato on a long note
/// before a rest.
pub fn fiddle(f: &FiddleLine) -> Fiddled {
    let w = line(f.text);
    let bows = fiddle_bows(&w, f.shuffle);
    let beats = |s: f64| s * f.bpm / 60.0;
    let mut notes: Vec<Played> = Vec::new();
    let mut dir = Bow::Down;
    let mut last_end = f64::NEG_INFINITY;
    let mut same_bow = vec![false; w.len()];
    for &(a, b) in &bows {
        // After a rest the bow starts down on a beat, up on an off-beat.
        if w[a].at - last_end > 0.25 {
            dir = if w[a].at.fract().abs() < 1e-9 {
                Bow::Down
            } else {
                Bow::Up
            };
        }
        for (i, x) in w.iter().enumerate().take(b + 1).skip(a) {
            same_bow[i] = i < b;
            let offbeat = (x.at.fract() - 0.5).abs() < 1e-9;
            let chop = x.marks.contains('c');
            let at = x.at
                + if offbeat { 0.05 } else { 0.0 }
                + beats(0.008 * unit(f.seed, i as u64)).clamp(-0.02, 0.02);
            let mut vel = if chop {
                127.0
            } else if offbeat {
                84.0
            } else if x.at.rem_euclid(4.0).abs() < 1e-9 {
                92.0
            } else {
                89.0
            };
            if i != a {
                vel -= 8.0; // inside a slur
            }
            vel += 12.0 * f64::from(x.accent);
            let na = if chop {
                NoteArt {
                    start: Some(BowStart::Air),
                    part: Some(BowPart::Frog),
                    ..art(Articulation::Chop, Some(Bow::Down))
                }
            } else if i == a {
                let mut n = art(Articulation::Sustain, Some(dir));
                if x.len <= 0.5 {
                    n.part = Some(BowPart::Middle);
                }
                n
            } else {
                art(Articulation::Legato, Some(dir))
            };
            let bend = if x.marks.contains('/') {
                vec![(0.0, -1.0), (beats(0.07), 0.0)]
            } else if x.marks.contains('%') {
                vec![(0.0, -3.0), (beats(0.1), 0.0)]
            } else if x.marks.contains('g') {
                vec![(0.0, -2.0), (beats(0.034), -2.0), (beats(0.036), 0.0)]
            } else if x.marks.contains('b') {
                vec![(0.0, 0.0), (beats(0.12), 0.2), (x.len, 0.25)]
            } else {
                Vec::new()
            };
            notes.push(Played {
                at,
                len: x.len,
                key: x.key,
                vel: vel.clamp(20.0, 127.0) as u8,
                art: Some(na),
                bend,
            });
        }
        last_end = w[b].at + w[b].len;
        dir = flip(dir);
    }
    // A slur's notes meet; a separate stroke changes bow on the string (a breath of 2 ms);
    // a chop is short.
    for i in 0..notes.len() {
        let end = w[i].at + w[i].len;
        let mut e = end;
        if i + 1 < notes.len() && (w[i + 1].at - end).abs() < 1e-9 {
            e = if same_bow[i] {
                notes[i + 1].at
            } else {
                notes[i + 1].at - 0.004
            };
        }
        if w[i].marks.contains('c') {
            e = notes[i].at + 0.2;
        }
        notes[i].len = (e - notes[i].at).max(0.06);
    }
    // The drones: the open string beside the melody's, joined across a slur.
    let mut drones: Vec<Played> = Vec::new();
    if let Some(chord) = f.drone {
        for (n, x) in notes.iter().zip(&w) {
            let Some(d) = drone_for(x.key, &chord(x.at)) else {
                continue;
            };
            let slurred = n
                .art
                .is_some_and(|a| a.articulation == Articulation::Legato);
            if let Some(last) = drones.last_mut() {
                if slurred && last.key == d && (last.at + last.len - n.at).abs() < 0.05 {
                    last.len = n.at + n.len - last.at;
                    continue;
                }
            }
            let mut a = n.art.unwrap_or(NoteArt::of(Articulation::Sustain));
            if a.articulation == Articulation::Legato {
                a.articulation = Articulation::Sustain;
            }
            drones.push(Played {
                at: n.at,
                len: n.len,
                key: d,
                vel: n.vel,
                art: Some(a),
                bend: Vec::new(),
            });
        }
    }
    // CC1 the line's dynamic; CC11 the pulse (an off-beat lift); CC21 the vibrato — none,
    // but a little and late on a long note before a rest.
    let len = w.last().map(|x| x.at + x.len).unwrap_or(0.0).ceil();
    let cc1 = vec![(0.0, f.dynamic), (len, f.dynamic)];
    let mut cc11 = Vec::new();
    let mut t = 0.0;
    while t < len - 1e-9 {
        cc11.extend([(t, 0.88), (t + 0.5, 0.97), (t + 0.75, 0.9)]);
        t += 1.0;
    }
    let mut cc21 = vec![(0.0, 0.0)];
    for (i, n) in notes.iter().enumerate() {
        let rest_after = i + 1 == notes.len() || notes[i + 1].at - (n.at + n.len) > 0.3;
        if n.len >= 1.0 && rest_after {
            let on = n.at + beats(0.3);
            cc21.extend([
                (n.at, 0.0),
                (on, 0.0),
                (on + beats(0.25), 0.28),
                (n.at + n.len, 0.2),
                (n.at + n.len + 0.05, 0.0),
            ]);
        }
    }
    cc21.sort_by(|a, b| a.0.total_cmp(&b.0));
    cc21.dedup_by(|a, b| (a.0 - b.0).abs() < 1.0 / 96.0);
    notes.extend(drones);
    Fiddled {
        notes,
        cc1,
        cc11,
        cc21,
    }
}

/// A part's place in a classical texture: how loud its notes sit and how loose its timing.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Role {
    Melody,
    Inner,
    Bass,
}

/// A classical line played (Arcus's player, `player` 1, shapes each stroke, its vibrato and
/// its intonation by itself — ADR 0166 — so a part needs only what a player writes in): one
/// bow per slur, the bows alternating (a phrase starting down on a beat, up on a pickup),
/// a slur's notes overlapping so the legato voice slurs them, a separate stroke changing bow
/// on the string, the marked strokes (staccato, spiccato, pizzicato, tremolo), the downbeats
/// a little weightier, a breath where the phrase ends, a few milliseconds of a player.
pub fn classical(text: &str, role: Role, bpm: f64, seed: u64) -> Vec<Played> {
    let w = line(text);
    let base: f64 = match role {
        Role::Melody => 78.0,
        Role::Inner => 68.0,
        Role::Bass => 72.0,
    };
    let beats = |s: f64| s * bpm / 60.0;
    let mut out: Vec<Played> = Vec::with_capacity(w.len());
    let mut dir = Bow::Down;
    let mut in_slur = false;
    let mut slur_first = true;
    let mut phrase_start = true;
    for (i, x) in w.iter().enumerate() {
        let opens = x.marks.contains('(');
        let closes = x.marks.contains(')');
        let starts_bow = !in_slur || opens;
        if phrase_start {
            dir = if x.at.fract().abs() < 1e-9 {
                Bow::Down
            } else {
                Bow::Up
            };
        } else if starts_bow {
            dir = flip(dir);
        }
        if opens {
            in_slur = true;
            slur_first = true;
        }
        let a = if x.marks.contains('p') {
            Articulation::Pizzicato
        } else if x.marks.contains('i') {
            Articulation::Spiccato
        } else if x.marks.contains('s') {
            Articulation::Staccato
        } else if x.marks.contains('t') {
            Articulation::Tremolo
        } else if in_slur && !slur_first {
            Articulation::Legato
        } else {
            Articulation::Sustain
        };
        let mut vel = base;
        if x.at.rem_euclid(4.0).abs() < 1e-9 {
            vel += 6.0;
        } else if x.at.fract().abs() > 1e-9 {
            vel -= 4.0;
        }
        if a == Articulation::Legato {
            vel -= 6.0;
        }
        if phrase_start {
            vel -= 8.0;
        }
        vel += 14.0 * f64::from(x.accent);
        let jitter = if i == 0 {
            0.0
        } else {
            beats(0.004 * unit(seed, i as u64))
        };
        out.push(Played {
            at: (x.at + jitter).max(0.0),
            len: x.len,
            key: x.key,
            vel: vel.clamp(24.0, 120.0) as u8,
            art: Some(art(a, Some(dir))),
            bend: Vec::new(),
        });
        if in_slur {
            slur_first = false;
        }
        if closes {
            in_slur = false;
        }
        phrase_start = x.marks.contains(',');
    }
    // The lengths: inside a slur a note runs a little into the next (the legato voice slurs
    // overlapping notes); a separate stroke changes bow on the string; a short stroke is
    // short; a breath lifts the bow.
    for i in 0..out.len() {
        let end = w[i].at + w[i].len;
        let next = out.get(i + 1).map(|n| n.at);
        let joined = next.is_some_and(|_| (w[i + 1].at - end).abs() < 1e-9);
        let slurred = joined
            && out[i + 1]
                .art
                .is_some_and(|a| a.articulation == Articulation::Legato);
        let mut e = match next {
            Some(n) if slurred => n + 0.03,
            Some(n) if joined => n - beats(0.003),
            _ => end,
        };
        match out[i].art.map(|a| a.articulation) {
            Some(Articulation::Staccato | Articulation::Spiccato) => {
                e = out[i].at + (w[i].len * 0.5).min(beats(0.16));
            }
            Some(Articulation::Pizzicato) => e = out[i].at + w[i].len.max(0.5),
            _ => {}
        }
        if w[i].marks.contains(',') {
            e = e.min(end - beats(0.12));
        }
        out[i].len = (e - out[i].at).max(0.05);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_reads_its_marks() {
        let w = line("A4:0.5c r:0.5 >C#5:1( E5:1) | _G3:2,");
        assert_eq!(w.len(), 4);
        assert_eq!((w[0].key, w[0].marks.as_str()), (69, "c"));
        assert_eq!((w[1].at, w[1].accent, w[1].marks.as_str()), (1.0, 1, "("));
        assert_eq!((w[3].key, w[3].accent, w[3].at), (55, -1, 3.0));
    }

    /// A slur is one bow: its first note bowed, the rest legato and overlapping the next
    /// (so the legato voice slurs them); the next bow goes the other way.
    #[test]
    fn a_slur_is_one_bow() {
        let p = classical("D5:1( E5:1 F#5:1) G5:1", Role::Melody, 60.0, 1);
        let a: Vec<_> = p.iter().map(|n| n.art.unwrap()).collect();
        assert_eq!(a[0].articulation, Articulation::Sustain);
        assert_eq!(a[1].articulation, Articulation::Legato);
        assert_eq!(a[2].articulation, Articulation::Legato);
        assert_eq!(a[3].articulation, Articulation::Sustain);
        assert_eq!(a[0].bow, Some(Bow::Down));
        assert_eq!(a[2].bow, Some(Bow::Down));
        assert_eq!(a[3].bow, Some(Bow::Up));
        assert!(p[0].at + p[0].len > p[1].at, "slurred notes overlap");
        assert!(p[2].at + p[2].len < p[3].at, "a bow change does not");
    }

    /// The drone is an open string beside the note's, in the chord, never the note itself.
    #[test]
    fn a_drone_is_an_open_string_in_the_chord() {
        let a = [9u8, 1, 4]; // A major
        assert_eq!(drone_for(note("C#5"), &a), Some(76)); // on the A string: the open E above
        assert_eq!(drone_for(note("E5"), &a), Some(69)); // the A beside the open E
        assert_eq!(drone_for(note("A4"), &a), Some(76)); // the E above the open A
        let d = [2u8, 6, 9]; // D major: no D string's neighbour clash
        assert_eq!(drone_for(note("F#5"), &d), Some(69));
        assert_eq!(drone_for(note("B4"), &d), Some(62));
    }
}
