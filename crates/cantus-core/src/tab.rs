//! r45:roll-views — tablature (ADR 0172): a fretted instrument's tuning and the rule that
//! puts each note on a string and a fret.
//!
//! **The rule.** A note whose techniques name a string (`NoteTech::string`, MusicXML's
//! numbering, 1 the highest) is played there. Every other note takes the **lowest
//! position**: alone, the string where its fret is lowest — what Logic Pro documents ("each
//! note to the string on which it is playable, at the lowest possible position") and what
//! MuseScore's `StringData::convertPitch` does ("using the highest possible string", that is
//! the lowest fret). Notes that sound together (a chord, a strum spread over a few
//! milliseconds) never share a string: the chord's fingering is searched whole, the one with
//! the lowest highest fret winning, then the narrowest stretch, then the lowest sum —
//! MuseScore's `fretChords` resolves the same clash greedily, string by string, and leaves a
//! conflict when its first pick blocks a later note; the search never does while a fingering
//! exists. A note no string can reach is left without one (drawn as `?`).

use crate::play_profile::NoteTech;
use crate::time::{Ticks, PPQ};
use serde::{Deserialize, Serialize};

/// The highest fret a fingering uses (a 24-fret neck).
pub const FRETS: u8 = 24;
/// The most strings a tuning holds (a nine-string guitar, a six-string bass and less).
pub const MAX_STRINGS: usize = 9;
/// Notes starting this close together are one chord (a strum spreads a chord over up to a
/// thirty-second note).
pub const CHORD_WINDOW: Ticks = Ticks(PPQ / 8);
/// A stretch the hand reaches without moving (frets between the lowest and the highest
/// fretted note of a chord, inclusive of four fingers' span).
pub const SPAN: u8 = 4;

/// A fretted instrument's tuning: each open string's key, **string 1 (the highest) first**,
/// and a capo (frets are counted from it, as Guitar Pro and MuseScore show them).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Tuning {
    pub open: Vec<u8>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub capo: u8,
}

fn is_zero(v: &u8) -> bool {
    *v == 0
}

/// The tunings offered by name: `(locale key, open strings from the highest)`.
pub const PRESETS: &[(&str, &[u8])] = &[
    ("roll_views.tuning.guitar", &[64, 59, 55, 50, 45, 40]),
    ("roll_views.tuning.drop_d", &[64, 59, 55, 50, 45, 38]),
    ("roll_views.tuning.half_down", &[63, 58, 54, 49, 44, 39]),
    ("roll_views.tuning.dadgad", &[62, 57, 55, 50, 45, 38]),
    ("roll_views.tuning.open_g", &[62, 59, 55, 50, 43, 38]),
    ("roll_views.tuning.seven", &[64, 59, 55, 50, 45, 40, 35]),
    ("roll_views.tuning.bass4", &[43, 38, 33, 28]),
    ("roll_views.tuning.bass5", &[43, 38, 33, 28, 23]),
];

impl Tuning {
    /// A standard tuning for `strings` strings: the guitar's for six (or none said), a
    /// seven-string's, a four- or five-string bass's.
    pub fn standard(strings: u8) -> Tuning {
        let open = match strings {
            7 => PRESETS[5].1,
            4 => PRESETS[6].1,
            5 => PRESETS[7].1,
            _ => PRESETS[0].1,
        };
        Tuning {
            open: open.to_vec(),
            capo: 0,
        }
    }

    pub fn strings(&self) -> u8 {
        self.open.len() as u8
    }

    /// Whether a command may store it: 1–9 strings, keys 0–127, a capo below the last fret.
    pub fn is_valid(&self) -> bool {
        (1..=MAX_STRINGS).contains(&self.open.len())
            && self.open.iter().all(|k| *k <= 127)
            && self.capo < FRETS
    }

    /// The key a string sounds open (with the capo), `string` from 1.
    pub fn open_key(&self, string: u8) -> Option<u8> {
        if !self.is_valid() {
            return None; // r45 fix-engine (A-L3): `fret_on`/`pitch_at` count frets from the capo
        }
        let k = *self.open.get(usize::from(string).checked_sub(1)?)?;
        Some(k.saturating_add(self.capo).min(127))
    }

    /// The fret `pitch` takes on `string`, counted from the capo; `None` off the neck.
    pub fn fret_on(&self, pitch: u8, string: u8) -> Option<u8> {
        let open = self.open_key(string)?;
        let f = pitch.checked_sub(open)?;
        (f <= FRETS - self.capo).then_some(f)
    }

    /// The key a fret sounds on a string.
    pub fn pitch_at(&self, string: u8, fret: u8) -> Option<u8> {
        let k = u16::from(self.open_key(string)?) + u16::from(fret);
        (fret <= FRETS - self.capo && k <= 127).then_some(k as u8)
    }

    /// The name a string is labelled with at the tab's left ("E", "B", "G" …).
    pub fn label(&self, string: u8) -> &'static str {
        const NAMES: [&str; 12] = [
            "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
        ];
        self.open
            .get(usize::from(string).saturating_sub(1))
            .map(|k| NAMES[usize::from(*k % 12)])
            .unwrap_or("")
    }
}

/// Where a note is played.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Place {
    /// 1 the highest.
    pub string: u8,
    pub fret: u8,
}

/// A note as the fingering sees it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TabNote {
    pub start: Ticks,
    pub pitch: u8,
    /// The string its techniques name, if any.
    pub string: Option<u8>,
    /// A natural harmonic's partial (0 the instrument's choice): the note is the sounding
    /// pitch, played at the node's fret.
    pub harmonic: Option<u8>,
    /// r45:tab-staff — it is reached from the note before on one string (a hammer-on, a
    /// pull-off, a slide from it): played on that note's string where it can be.
    pub legato: bool,
}

/// The nodes of a natural harmonic: `(partial, semitones above the open string, fret)` —
/// the 12th fret's octave, the 7th's twelfth, the 5th's two octaves, the 4th's major third
/// above them and the 3rd's fifth (the 3.2 fret, written 3).
pub const NODES: [(u8, u8, u8); 5] = [(2, 12, 12), (3, 19, 7), (4, 24, 5), (5, 28, 4), (6, 31, 3)];

impl TabNote {
    pub fn of(start: Ticks, pitch: u8, tech: Option<&NoteTech>) -> TabNote {
        use crate::play_profile::tech;
        TabNote {
            start,
            pitch,
            string: tech.and_then(|t| t.string),
            harmonic: tech
                .and_then(|t| t.value_of(tech::HARMONIC))
                .map(|v| v.clamp(0, 8) as u8),
            legato: tech.is_some_and(|t| {
                t.has(tech::HAMMER_ON) || t.has(tech::PULL_OFF) || t.has(tech::SLIDE)
            }), // r45:tab-staff
        }
    }

    /// Its place on `string`, if that string can play it.
    pub fn on(&self, tuning: &Tuning, string: u8) -> Option<Place> {
        let fret = match self.harmonic {
            None => tuning.fret_on(self.pitch, string)?,
            Some(partial) => {
                let open = tuning.open_key(string)?;
                let above = self.pitch.checked_sub(open)?;
                NODES
                    .iter()
                    .find(|(n, semis, _)| *semis == above && (partial == 0 || partial == *n))
                    .map(|(_, _, f)| *f)?
            }
        };
        Some(Place { string, fret })
    }
}

/// Each note's place (`None`: no string reaches it), in the order given. The notes may come
/// in any order; chords are found by their starts.
pub fn finger(tuning: &Tuning, notes: &[TabNote]) -> Vec<Option<Place>> {
    // r45 fix-engine (review A-L3): a tuning no command would store (more strings than the
    // search's table, a capo past the neck) places nothing rather than panicking. Every way
    // a tuning arrives validates it (a command, a load's repair, MusicXML's reader); this
    // keeps a caller that builds one in code safe too.
    if !tuning.is_valid() {
        return vec![None; notes.len()];
    }
    // A harmonic of the instrument's choice is the 12th fret's where a string has it.
    let resolved: Vec<TabNote> = notes
        .iter()
        .map(|n| match n.harmonic {
            Some(0) => {
                let octave = TabNote {
                    harmonic: Some(2),
                    ..*n
                };
                let any = (1..=tuning.strings()).any(|s| octave.on(tuning, s).is_some());
                if any {
                    octave
                } else {
                    *n
                }
            }
            _ => *n,
        })
        .collect();
    let notes = &resolved[..];
    let mut out = vec![None; notes.len()];
    let mut order: Vec<usize> = (0..notes.len()).collect();
    order.sort_by_key(|&i| (notes[i].start, std::cmp::Reverse(notes[i].pitch), i));
    let mut i = 0;
    let mut before: Vec<usize> = Vec::new(); // r45:tab-staff — the cluster before
    while i < order.len() {
        let first = notes[order[i]].start;
        let mut j = i + 1;
        while j < order.len() && notes[order[j]].start - first < CHORD_WINDOW {
            j += 1;
        }
        // At most as many notes as strings are fingered together; the rest of a cluster too
        // thick for the neck start a cluster of their own.
        let j = j.min(i + tuning.open.len().max(1));
        let chord: Vec<usize> = order[i..j].to_vec();
        for (k, p) in chord.iter().zip(finger_chord(tuning, notes, &chord)) {
            out[*k] = p;
        }
        // r45:tab-staff — a single note hammered, pulled or slid from the note before stays
        // on that note's string (the nearest in pitch of the cluster before) where it can:
        // a hammer-on is one string's.
        if let [k] = chord[..] {
            let n = notes[k];
            if n.legato && n.string.is_none() {
                let from = before
                    .iter()
                    .filter_map(|b| out[*b].map(|p| (notes[*b].pitch, p.string)))
                    .filter_map(|(pitch, s)| {
                        n.on(tuning, s).map(|pl| (pitch.abs_diff(n.pitch), pl))
                    })
                    .min_by_key(|(d, pl)| (*d, pl.string))
                    .map(|(_, pl)| pl);
                if let Some(pl) = from {
                    out[k] = Some(pl);
                }
            }
        }
        before = chord;
        i = j;
    }
    out
}

/// One chord's fingering: the explicit strings kept, the rest searched.
fn finger_chord(tuning: &Tuning, notes: &[TabNote], chord: &[usize]) -> Vec<Option<Place>> {
    let n = chord.len();
    let mut used = [false; MAX_STRINGS + 1];
    let mut fixed: Vec<Option<Place>> = vec![None; n];
    // A named string is the player's: kept even when it cannot sound the pitch (the note is
    // then left without a fret, as MuseScore marks a fret conflict).
    let mut named = vec![false; n];
    for (k, &i) in chord.iter().enumerate() {
        if let Some(s) = notes[i].string {
            if (1..=tuning.strings()).contains(&s) && !used[usize::from(s)] {
                used[usize::from(s)] = true;
                named[k] = true;
                fixed[k] = notes[i].on(tuning, s);
            }
        }
    }
    let free: Vec<usize> = (0..n).filter(|k| !named[*k]).collect();
    let mut best: Option<(Cost, Vec<Option<Place>>)> = None;
    let mut cur = fixed.clone();
    search(
        tuning, notes, chord, &free, 0, &mut used, &mut cur, &mut best,
    );
    match best {
        Some((_, b)) => b,
        // No fingering for them all: each free note alone at its lowest fret on a string
        // left, the rest without one.
        None => {
            let mut out = fixed;
            for &k in &free {
                let note = notes[chord[k]];
                let pick = (1..=tuning.strings())
                    .filter(|s| !used[usize::from(*s)])
                    .filter_map(|s| note.on(tuning, s))
                    .min_by_key(|pl| (pl.fret, pl.string));
                if let Some(pl) = pick {
                    used[usize::from(pl.string)] = true;
                }
                out[k] = pick;
            }
            out
        }
    }
}

/// A fingering's price: the highest fret, the stretch beyond the hand, the frets' sum, and
/// the strings' order (lower strings for lower notes break the last ties).
type Cost = (u8, u8, u16, u16);

fn cost(places: &[Option<Place>]) -> Cost {
    let fretted: Vec<u8> = places
        .iter()
        .flatten()
        .map(|p| p.fret)
        .filter(|f| *f > 0)
        .collect();
    let hi = fretted.iter().copied().max().unwrap_or(0);
    let lo = fretted.iter().copied().min().unwrap_or(0);
    let stretch = (hi - lo).saturating_sub(SPAN - 1);
    let sum = places.iter().flatten().map(|p| u16::from(p.fret)).sum();
    let strings = places.iter().flatten().map(|p| u16::from(p.string)).sum();
    (stretch.min(1) * 100 + hi, stretch, sum, strings)
}

#[allow(clippy::too_many_arguments)]
fn search(
    tuning: &Tuning,
    notes: &[TabNote],
    chord: &[usize],
    free: &[usize],
    at: usize,
    used: &mut [bool; MAX_STRINGS + 1],
    cur: &mut Vec<Option<Place>>,
    best: &mut Option<(Cost, Vec<Option<Place>>)>,
) {
    if at == free.len() {
        let c = cost(cur);
        if best.as_ref().is_none_or(|(b, _)| c < *b) {
            *best = Some((c, cur.clone()));
        }
        return;
    }
    let k = free[at];
    let note = notes[chord[k]];
    for s in 1..=tuning.strings() {
        if used[usize::from(s)] {
            continue;
        }
        if let Some(pl) = note.on(tuning, s) {
            used[usize::from(s)] = true;
            cur[k] = Some(pl);
            search(tuning, notes, chord, free, at + 1, used, cur, best);
            cur[k] = None;
            used[usize::from(s)] = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(start: i64, pitch: u8) -> TabNote {
        TabNote {
            start: Ticks(start),
            pitch,
            string: None,
            harmonic: None,
            legato: false,
        }
    }

    fn places(t: &Tuning, notes: &[TabNote]) -> Vec<(u8, u8)> {
        finger(t, notes)
            .into_iter()
            .map(|p| p.map(|p| (p.string, p.fret)).unwrap_or((0, 0)))
            .collect()
    }

    #[test]
    fn a_single_note_takes_its_lowest_fret() {
        let g = Tuning::standard(6);
        // E4 open on the first string, A4 at the fifth fret of the first, C3 on the fifth.
        assert_eq!(places(&g, &[at(0, 64)]), vec![(1, 0)]);
        assert_eq!(places(&g, &[at(0, 69)]), vec![(1, 5)]);
        assert_eq!(places(&g, &[at(0, 48)]), vec![(5, 3)]);
        // B3 open on the second string rather than the fourth fret of the third.
        assert_eq!(places(&g, &[at(0, 59)]), vec![(2, 0)]);
    }

    #[test]
    fn an_open_e_major_chord_is_fingered_as_guitarists_play_it() {
        let g = Tuning::standard(6);
        let chord: Vec<TabNote> = [40, 47, 52, 56, 59, 64]
            .iter()
            .enumerate()
            // A strum: each string a few ticks after the one before.
            .map(|(i, k)| at(i as i64 * 6, *k))
            .collect();
        assert_eq!(
            places(&g, &chord),
            vec![(6, 0), (5, 2), (4, 2), (3, 1), (2, 0), (1, 0)]
        );
    }

    #[test]
    fn a_strum_whose_strings_are_named_keeps_them() {
        let g = Tuning::standard(6);
        let chord: Vec<TabNote> = [40u8, 47, 52, 56, 59, 64]
            .iter()
            .enumerate()
            .map(|(i, k)| TabNote {
                string: Some(6 - i as u8),
                ..at(i as i64 * 30, *k)
            })
            .collect();
        assert_eq!(
            places(&g, &chord),
            vec![(6, 0), (5, 2), (4, 2), (3, 1), (2, 0), (1, 0)]
        );
    }

    #[test]
    fn a_chord_never_puts_two_notes_on_one_string() {
        let g = Tuning::standard(6);
        // G3 and B3 alone would both want low frets; together they need two strings.
        let p = places(&g, &[at(0, 55), at(0, 59), at(0, 62)]);
        let mut strings: Vec<u8> = p.iter().map(|x| x.0).collect();
        strings.sort_unstable();
        strings.dedup();
        assert_eq!(strings.len(), 3);
        assert!(p.iter().all(|x| x.0 != 0));
    }

    #[test]
    fn a_named_string_is_kept() {
        let g = Tuning::standard(6);
        let mut n = at(0, 64);
        n.string = Some(2);
        assert_eq!(places(&g, &[n]), vec![(2, 5)]);
        // A string that cannot sound the pitch is still the player's: no fret on it.
        n.string = Some(1);
        n.pitch = 60;
        assert_eq!(finger(&g, &[n]), vec![None]);
    }

    /// r45:tab-staff — a hammer-on from G on the low E's third fret is the A on its fifth,
    /// not the open A string (a hammer-on is one string's); without one, the open string.
    #[test]
    fn a_hammer_on_stays_on_the_string_it_comes_from() {
        let g = Tuning::standard(6);
        let legato = TabNote {
            legato: true,
            ..at(480, 45)
        };
        assert_eq!(places(&g, &[at(0, 43), legato]), vec![(6, 3), (6, 5)]);
        assert_eq!(places(&g, &[at(0, 43), at(480, 45)]), vec![(6, 3), (5, 0)]);
        // A string it names wins; a note the string cannot reach takes its own.
        let named = TabNote {
            string: Some(5),
            ..legato
        };
        assert_eq!(places(&g, &[at(0, 43), named]), vec![(6, 3), (5, 0)]);
        let far = TabNote {
            legato: true,
            ..at(480, 75)
        };
        assert_eq!(places(&g, &[at(0, 43), far]), vec![(6, 3), (1, 11)]);
    }

    #[test]
    fn a_harmonic_sits_on_its_node() {
        let g = Tuning::standard(6);
        // E5 (76) as the first string's octave harmonic: <12> on string 1; B5 (83) its
        // twelfth: <7> on string 1; E4 (64) two octaves over the low E: <5> on string 6.
        let h = |p: u8, partial: u8| TabNote {
            harmonic: Some(partial),
            ..at(0, p)
        };
        assert_eq!(places(&g, &[h(76, 0)]), vec![(1, 12)]);
        assert_eq!(places(&g, &[h(83, 3)]), vec![(1, 7)]);
        assert_eq!(places(&g, &[h(64, 4)]), vec![(6, 5)]);
        // A pitch no node sounds gets no place.
        assert_eq!(finger(&g, &[h(77, 0)]), vec![None]);
    }

    #[test]
    fn notes_off_the_neck_get_no_place() {
        let g = Tuning::standard(6);
        assert_eq!(finger(&g, &[at(0, 30)]), vec![None]);
        assert_eq!(finger(&g, &[at(0, 64 + 25)]), vec![None]);
        assert!(finger(&g, &[at(0, 64 + 24)])[0].is_some());
    }

    #[test]
    fn the_capo_counts_frets_from_itself() {
        let mut g = Tuning::standard(6);
        g.capo = 2;
        assert_eq!(g.fret_on(66, 1), Some(0));
        assert_eq!(g.pitch_at(1, 3), Some(69));
        assert_eq!(g.fret_on(64, 1), None);
    }

    #[test]
    fn the_bass_and_the_presets_are_valid() {
        for (_, open) in PRESETS {
            let t = Tuning {
                open: open.to_vec(),
                capo: 0,
            };
            assert!(t.is_valid());
            assert!(open.windows(2).all(|w| w[0] > w[1]), "highest first");
        }
        let b = Tuning::standard(4);
        assert_eq!(places(&b, &[at(0, 28)]), vec![(4, 0)]);
        assert_eq!(b.label(4), "E");
        assert!(!Tuning {
            open: vec![],
            capo: 0
        }
        .is_valid());
    }

    #[test]
    fn a_crowded_cluster_still_fingers_every_note_it_can() {
        let g = Tuning::standard(6);
        // Seven notes at once on six strings: six fingered together, the seventh alone.
        let notes: Vec<TabNote> = [40, 45, 50, 55, 59, 64, 67]
            .iter()
            .map(|k| at(0, *k))
            .collect();
        assert!(finger(&g, &notes).iter().all(|p| p.is_some()));
    }
}
