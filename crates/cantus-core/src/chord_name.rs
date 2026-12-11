//! Names for the chords a clip plays (round 48, `kits`, ADR 0189 §3): from its notes to
//! symbols, `C`, `Am7`, `Eb/G`, each where the harmony changes — what the arrangement
//! writes over a clip. The reverse of `harmony_chord.rs`, which reads a symbol: every
//! symbol written here is one it parses, to the same notes.
//!
//! [`of_notes`] finds the changes: notes struck together (or rolled, one held over the
//! next) and whatever still sounds under them. A held chord with a melody over it keeps its
//! name; a bass that moves under it is a change; a bass struck just before its chord is the
//! chord's. A bass line and a melody have no names. [`symbol`] names one set of notes,
//! spelled in the song's key.
//!
//! Never asked on the audio thread; a clip's names are cached by what shows them.

use crate::model::Note;
use crate::scale::{Key, ScaleKind};
use crate::time::{Ticks, PPQ};

/// A chord of a clip, from where it starts (the clip's own ticks).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedChord {
    pub at: Ticks,
    /// In letters (`F#m7b5`, `Bb/D`): `harmony::parse_chord` reads it.
    pub symbol: String,
}

/// Notes this near each other (a 32nd) are struck together.
const TOGETHER: i64 = PPQ / 8;
/// The slowest roll, from one note to the next.
const ROLL: i64 = PPQ / 2;
/// How much longer a note must sound past a chord's start to belong to it.
const HELD: i64 = PPQ / 4;
/// How long before its chord a lone bass may be struck.
const BASS_LEAD: i64 = PPQ;
/// How far under its chord a lone bass stands, at least.
const BASS_UNDER: u8 = 5;

/// A kind of chord: its notes above the root as a mask, how it is written, how unlikely it
/// is beside another reading of the same notes, and whether it is still itself without its
/// fifth.
struct Kind {
    mask: u16,
    suffix: &'static str,
    cost: u16,
    no5: bool,
}

const fn kind(intervals: &[u8], suffix: &'static str, cost: u16, no5: bool) -> Kind {
    let mut mask = 0u16;
    let mut i = 0;
    while i < intervals.len() {
        mask |= 1 << intervals[i];
        i += 1;
    }
    Kind {
        mask,
        suffix,
        cost,
        no5,
    }
}

/// Every chord named, in tenths.
const KINDS: &[Kind] = &[
    kind(&[0, 4, 7], "", 0, false),
    kind(&[0, 3, 7], "m", 0, false),
    kind(&[0, 3, 6], "dim", 10, false),
    kind(&[0, 4, 8], "aug", 15, false),
    kind(&[0, 5, 7], "sus4", 25, false),
    kind(&[0, 2, 7], "sus2", 26, false),
    // Sixths.
    kind(&[0, 4, 7, 9], "6", 20, false),
    kind(&[0, 3, 7, 9], "m6", 20, false),
    kind(&[0, 2, 4, 7, 9], "6/9", 25, false),
    kind(&[0, 2, 3, 7, 9], "m6/9", 28, false),
    // Sevenths.
    kind(&[0, 4, 7, 10], "7", 10, true),
    kind(&[0, 4, 7, 11], "maj7", 10, true),
    kind(&[0, 3, 7, 10], "m7", 10, true),
    kind(&[0, 3, 7, 11], "m(maj7)", 15, false),
    kind(&[0, 3, 6, 10], "m7b5", 15, false),
    kind(&[0, 3, 6, 9], "dim7", 15, false),
    kind(&[0, 5, 7, 10], "7sus4", 25, false),
    kind(&[0, 4, 8, 10], "7#5", 25, false),
    kind(&[0, 4, 6, 10], "7b5", 28, false),
    kind(&[0, 4, 8, 11], "maj7#5", 28, false),
    // Ninths and added notes.
    kind(&[0, 2, 4, 7], "add9", 25, true),
    kind(&[0, 2, 3, 7], "madd9", 25, false),
    kind(&[0, 2, 4, 7, 10], "9", 20, true),
    kind(&[0, 2, 4, 7, 11], "maj9", 20, true),
    kind(&[0, 2, 3, 7, 10], "m9", 20, true),
    kind(&[0, 2, 3, 7, 11], "m(maj9)", 30, false),
    kind(&[0, 2, 5, 7, 10], "9sus4", 28, false),
    kind(&[0, 1, 4, 7, 10], "7b9", 25, true),
    kind(&[0, 3, 4, 7, 10], "7#9", 25, true),
    // Elevenths and thirteenths.
    kind(&[0, 2, 3, 5, 7, 10], "m11", 30, true),
    kind(&[0, 4, 6, 7, 10], "7#11", 30, false),
    kind(&[0, 2, 4, 6, 7, 10], "9#11", 32, false),
    kind(&[0, 4, 6, 7, 11], "maj7#11", 30, true),
    kind(&[0, 2, 4, 6, 7, 11], "maj9#11", 32, false),
    kind(&[0, 4, 7, 9, 10], "13", 30, true),
    kind(&[0, 2, 4, 7, 9, 10], "13", 30, true),
    kind(&[0, 2, 4, 7, 9, 11], "maj13", 32, false),
    kind(&[0, 2, 3, 7, 9, 10], "m13", 32, false),
    kind(&[0, 4, 7, 8, 10], "7b13", 30, false),
];

/// What a reading costs more: its root not in the bass, no fifth, a bass not its own.
const INVERTED: u16 = 30;
const NO_FIFTH: u16 = 20;
const OTHER_BASS: u16 = 50;
/// The dearest reading still written.
const DEAREST: u16 = 80;

/// The chord `pitches` are, in letters; `None` for fewer than three different notes, and
/// for notes that are no chord.
pub fn symbol(pitches: &[u8], key: Option<Key>) -> Option<String> {
    let low = *pitches.iter().min()?;
    let bass = low % 12;
    let mask = classes(pitches);
    let (root, k) = read(mask, bass)?;
    let spelling = Spelling::of(key);
    let name = spelling.root(root);
    let mut out = format!("{name}{}", k.suffix);
    if bass != root {
        out.push('/');
        out.push_str(&spelling.over(&name, root, bass, k.mask));
    }
    Some(out)
}

/// The pitch classes of `pitches`, a bit each over C … B.
fn classes(pitches: &[u8]) -> u16 {
    pitches.iter().fold(0, |m, p| m | 1 << (p % 12))
}

/// `mask` as intervals above `root`.
fn above(mask: u16, root: u8) -> u16 {
    let m = u32::from(mask);
    (((m >> root) | (m << (12 - root))) & 0xFFF) as u16
}

/// The cheapest reading of the notes `mask` over `bass`: its root and its kind.
fn read(mask: u16, bass: u8) -> Option<(u8, &'static Kind)> {
    if mask.count_ones() < 3 {
        return None;
    }
    let mut best: Option<(u16, u8, &'static Kind)> = None;
    let mut offer = |cost: u16, root: u8, k: &'static Kind| {
        // Between readings as cheap, the one whose root is nearest over the bass.
        let near = |r: u8| (r + 12 - bass) % 12;
        let better = best.is_none_or(|(c, r, _)| (cost, near(root)) < (c, near(r)));
        if cost <= DEAREST && better {
            best = Some((cost, root, k));
        }
    };
    let without = mask & !(1 << bass);
    for root in (0..12u8).filter(|r| mask >> r & 1 == 1) {
        let over = if root == bass { 0 } else { INVERTED };
        let whole = above(mask, root);
        let upper = above(without, root);
        for k in KINDS {
            let bare = k.no5 && k.mask & !(1 << 7) == whole;
            if k.mask == whole {
                offer(k.cost + over, root, k);
            } else if bare {
                offer(k.cost + over + NO_FIFTH, root, k);
            }
            // A chord over a bass that is not one of its notes.
            if root != bass && without.count_ones() >= 3 && k.mask == upper {
                offer(k.cost + OTHER_BASS, root, k);
            }
        }
    }
    best.map(|(_, root, k)| (root, k))
}

// ---- spelling ------------------------------------------------------------------------------

const LETTERS: [(char, u8); 7] = [
    ('C', 0),
    ('D', 2),
    ('E', 4),
    ('F', 5),
    ('G', 7),
    ('A', 9),
    ('B', 11),
];
const SHARPS: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
const FLATS: [&str; 12] = [
    "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
];

/// How a key writes the twelve notes.
struct Spelling([String; 12]);

impl Spelling {
    /// A key of seven notes writes a letter for each; the others as its signature leans.
    /// No key writes them as a key's root is (`scale::ROOT_NAMES`).
    fn of(key: Option<Key>) -> Spelling {
        let names = |t: &[&str; 12]| t.map(str::to_string);
        let Some(key) = key.filter(Key::is_valid) else {
            return Spelling(names(&crate::scale::ROOT_NAMES));
        };
        // The major scale with the same notes, or the nearest: its signature.
        let home = match key.scale {
            ScaleKind::Chromatic => return Spelling(names(&crate::scale::ROOT_NAMES)),
            _ => signature(key.mask(), key.root),
        };
        // As its own root is written, where that has a sign (E flat minor, not D sharp).
        let sign = crate::scale::ROOT_NAMES[usize::from(key.root)]
            .chars()
            .nth(1);
        let mut out = match (sign, home) {
            (Some('b'), _) | (_, 1) => names(&FLATS),
            (Some(_), _) => names(&SHARPS),
            (None, 0) => names(&crate::scale::ROOT_NAMES),
            (None, 2 | 4 | 6 | 7 | 9 | 11) => names(&SHARPS),
            _ => names(&FLATS),
        };
        // Its own seven notes, a letter each, from its root's.
        if key.mask().count_ones() == 7 {
            let first = out[usize::from(key.root)].chars().next().unwrap_or('C');
            let at = LETTERS.iter().position(|l| l.0 == first).unwrap_or(0);
            let scale = (0..12u8).filter(|i| above(key.mask(), key.root) >> i & 1 == 1);
            for (degree, interval) in scale.enumerate() {
                let pc = (key.root + interval) % 12;
                if let Some(n) = lettered(LETTERS[(at + degree) % 7], pc, 1) {
                    out[usize::from(pc)] = n;
                }
            }
        }
        Spelling(out)
    }

    fn root(&self, pc: u8) -> String {
        self.0[usize::from(pc % 12)].clone()
    }

    /// The bass of a chord on `root` (written `name`): a note of the chord by the letter it
    /// has in it (`E/G#`), any other as the key writes it.
    fn over(&self, name: &str, root: u8, bass: u8, chord: u16) -> String {
        let interval = (bass + 12 - root) % 12;
        let steps = match interval {
            _ if chord >> interval & 1 == 0 => None,
            1 | 2 => Some(1),
            3 if chord >> 4 & 1 == 1 => Some(1), // a sharp ninth
            3 | 4 => Some(2),
            5 => Some(3),
            6 if chord >> 7 & 1 == 1 => Some(3), // a sharp eleventh
            8 if chord >> 7 & 1 == 1 => Some(5), // a flat thirteenth
            6..=8 => Some(4),
            9 if chord == 0b10_0100_1001 => Some(6), // a diminished seventh
            9 => Some(5),
            10 | 11 => Some(6),
            _ => None,
        };
        let first = name.chars().next();
        let at = LETTERS.iter().position(|l| Some(l.0) == first);
        steps
            .zip(at)
            .and_then(|(n, at)| lettered(LETTERS[(at + n) % 7], bass, 1))
            .unwrap_or_else(|| self.root(bass))
    }
}

/// Pitch class `pc` written with `letter` and at most `most` accidentals.
fn lettered(letter: (char, u8), pc: u8, most: i32) -> Option<String> {
    let d = (i32::from(pc) - i32::from(letter.1) + 18).rem_euclid(12) - 6;
    (d.abs() <= most).then(|| {
        let sign = if d < 0 { "b" } else { "#" };
        format!("{}{}", letter.0, sign.repeat(d.unsigned_abs() as usize))
    })
}

/// The major key (its root) whose notes `mask` shares most: of those as near, the one with
/// the fewest sharps or flats, and `root`'s own first.
fn signature(mask: u16, root: u8) -> u8 {
    let major = Key::new(0, ScaleKind::Major);
    // Fifths from C: 0, 1 … 6 sharps or flats.
    let marks = |r: u8| {
        let f = u32::from(r) * 7 % 12;
        f.min(12 - f)
    };
    (0..12u8)
        .min_by_key(|r| {
            let k = Key::new(*r, major.scale).mask();
            let apart = (k ^ mask).count_ones();
            (apart, u32::from(*r != root), marks(*r))
        })
        .unwrap_or(0)
}

/// The key to spell `notes` in when the song has none: the major whose notes they share
/// most, its signature's few marks first.
fn leaning(notes: &[&Note]) -> Option<Key> {
    let mut weight = [0i64; 12];
    for n in notes {
        weight[usize::from(n.pitch % 12)] += n.length.0.clamp(1, 8 * PPQ);
    }
    let marks = |r: u8| {
        let f = i64::from(r) * 7 % 12;
        f.min(12 - f)
    };
    let held = |r: u8| -> i64 {
        let m = Key::new(r, ScaleKind::Major).mask();
        (0..12).filter(|i| m >> i & 1 == 1).map(|i| weight[i]).sum()
    };
    (0..12u8)
        .max_by_key(|r| (held(*r), -marks(*r)))
        .map(|r| Key::new(r, ScaleKind::Major))
}

// ---- the changes ---------------------------------------------------------------------------

/// Notes struck together or rolled: `notes[from..to]`, the last of them at `last`.
struct Strike {
    from: usize,
    to: usize,
    at: i64,
    last: i64,
}

/// The strikes of `notes` (sorted by start).
fn strikes(notes: &[&Note]) -> Vec<Strike> {
    let mut out: Vec<Strike> = Vec::new();
    for (i, n) in notes.iter().enumerate() {
        let t = n.start.0;
        match out.last_mut() {
            Some(s) if t - s.at <= TOGETHER => {
                s.to = i + 1;
                s.last = t;
            }
            _ => out.push(Strike {
                from: i,
                to: i + 1,
                at: t,
                last: t,
            }),
        }
    }
    // A roll: single notes one after another, all one way, evenly, each held over the next.
    let mut rolled: Vec<Strike> = Vec::with_capacity(out.len());
    // The last roll's step (its time, its way) while it may go on.
    let mut step: Option<(i64, bool)> = None;
    for s in out {
        let one = s.to - s.from == 1;
        let joins = rolled.last().and_then(|p| {
            let up = notes[s.from].pitch > notes[p.to - 1].pitch;
            let gap = s.last - p.last;
            let begins = p.to - p.from == 1 || step.is_some();
            let even = step.is_none_or(|(g, way)| way == up && gap <= g * 3 / 2);
            let held = notes[p.from..p.to].iter().all(|n| n.end().0 >= s.at + HELD);
            (one && begins && gap <= ROLL && even && held).then_some((gap.max(TOGETHER), up))
        });
        match (joins, rolled.last_mut()) {
            (Some(j), Some(p)) => {
                p.to = s.to;
                p.last = s.last;
                step = Some(step.unwrap_or(j));
            }
            _ => {
                rolled.push(s);
                step = None;
            }
        }
    }
    rolled
}

/// The chords `notes` play, one where each begins; a muted note is not played. `key`: the
/// song's, to spell them in; without one, they are spelled in the key they lean to.
pub fn of_notes(notes: &[Note], key: Option<Key>) -> Vec<NamedChord> {
    let mut sorted: Vec<&Note> = notes.iter().filter(|n| !n.muted).collect();
    if sorted.len() < 3 {
        return Vec::new();
    }
    sorted.sort_by_key(|n| (n.start, n.pitch));
    let key = key.or_else(|| leaning(&sorted));
    let mut out: Vec<NamedChord> = Vec::new();
    // A lone bass waiting for its chord: its pitch and where it was struck.
    let mut lone: Option<(u8, i64)> = None;
    // The notes the last name was given with a lone bass: struck again alone, they are it.
    let mut borrowed = 0u16;
    // What sounds, the earliest first (a note that ended leaves).
    let mut sounding: Vec<&Note> = Vec::new();
    for s in strikes(&sorted) {
        sounding.retain(|n| n.end().0 >= s.last + HELD);
        let held: Vec<u8> = sounding.iter().map(|n| n.pitch).collect();
        let fresh: Vec<u8> = sorted[s.from..s.to].iter().map(|n| n.pitch).collect();
        sounding.extend(&sorted[s.from..s.to]);
        let low = fresh.iter().copied().min().unwrap_or(0);
        let under = held.iter().all(|p| low < *p);
        // A melody over a chord still sounding.
        if classes(&held).count_ones() >= 3 && !under {
            continue;
        }
        let mut pitches = held;
        pitches.extend(&fresh);
        if classes(&pitches).count_ones() < 3 {
            lone = (fresh.len() == 1).then_some((low, s.at));
            continue;
        }
        let mut at = s.at;
        let mut name = None;
        if let Some((bass, t)) = lone.take() {
            let mut with = pitches.clone();
            with.push(bass);
            let near = s.at - t <= BASS_LEAD && bass + BASS_UNDER <= low;
            // The bass that goes from a chord's root to its fifth and back is its own.
            if near && borrowed != 0 && classes(&with) & !borrowed == 0 {
                continue;
            }
            if near {
                name = symbol(&with, key);
            }
            if name.is_some() {
                at = t;
                borrowed = classes(&with);
            }
        } else if borrowed != 0 && classes(&pitches) & !borrowed == 0 {
            continue;
        }
        if name.is_none() {
            name = symbol(&pitches, key);
            if name.is_some() {
                borrowed = 0;
            }
        }
        let Some(symbol) = name else {
            continue;
        };
        if out.last().is_none_or(|l| l.symbol != symbol) {
            out.push(NamedChord {
                at: Ticks(at),
                symbol,
            });
        }
    }
    out
}

#[cfg(test)]
#[path = "chord_name_tests.rs"]
mod tests;
