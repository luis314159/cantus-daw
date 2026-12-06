//! The one place a note is named for the user (round 45, `looks`, ADR 0177 §8; the owner,
//! 2026-12-05: *"Nombres de las notas"* — a setting, *C D E…* by default in both languages,
//! or *Do Re Mi…*). Everything that shows a note's name goes through here: the piano roll's
//! keys and notes, the score, the tuners, the units, the inspector, the controllers' words.
//!
//! - **Octaves** as Cantus has always numbered them: middle C (MIDI 60) is `C4`, so `Do4`.
//! - **Accidentals** as each place wrote them: sharps with `#` (`C#4`, `Do#4`); a place that
//!   spells with flats (a key, a chord's root) asks for [`class_flat`] (`Eb`, `Mib`).
//! - **Solfège** syllables as Spanish writes them: Do Re Mi Fa Sol La Si.
//!
//! What is written for programs (a file's notes, the MCP's structured fields, a chord's
//! parser) keeps `cantus_core::pitch_name`'s letters: a name read back must parse the same
//! whatever the user chose. [`spelled`] turns such a letter-spelled name into the user's.

use std::fmt::Write as _;

/// How notes are named (Settings ▸ Appearance ▸ *Note names*).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NoteNames {
    /// C D E F G A B (the default, in every language).
    #[default]
    Letters,
    /// Do Re Mi Fa Sol La Si.
    Solfege,
}

const LETTERS: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
const LETTERS_FLAT: [&str; 12] = [
    "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
];
const SOLFEGE: [&str; 12] = [
    "Do", "Do#", "Re", "Re#", "Mi", "Fa", "Fa#", "Sol", "Sol#", "La", "La#", "Si",
];
const SOLFEGE_FLAT: [&str; 12] = [
    "Do", "Reb", "Re", "Mib", "Mi", "Fa", "Solb", "Sol", "Lab", "La", "Sib", "Si",
];
/// A key's root as the song's key spells it (`cantus_core::scale::ROOT_NAMES`: sharps on
/// C#, F#, flats on Eb, Ab, Bb), in each system.
const KEY_SOLFEGE: [&str; 12] = [
    "Do", "Do#", "Re", "Mib", "Mi", "Fa", "Fa#", "Sol", "Lab", "La", "Sib", "Si",
];
/// The seven naturals, C to B, in each system.
const NATURAL_LETTERS: [&str; 7] = ["C", "D", "E", "F", "G", "A", "B"];
const NATURAL_SOLFEGE: [&str; 7] = ["Do", "Re", "Mi", "Fa", "Sol", "La", "Si"];

/// The system in force on this thread (the user's choice, published with the look).
pub fn current() -> NoteNames {
    crate::views::owner_look_more::note_names()
}

/// Whether notes are named Do Re Mi.
pub fn solfege() -> bool {
    current() == NoteNames::Solfege
}

/// A pitch class's name (0 = C), sharps: `C#` / `Do#`.
pub fn class(pc: i32) -> &'static str {
    let i = pc.rem_euclid(12) as usize;
    if solfege() {
        SOLFEGE[i]
    } else {
        LETTERS[i]
    }
}

/// A pitch class's name spelled with flats: `Eb` / `Mib`.
pub fn class_flat(pc: i32) -> &'static str {
    let i = pc.rem_euclid(12) as usize;
    if solfege() {
        SOLFEGE_FLAT[i]
    } else {
        LETTERS_FLAT[i]
    }
}

/// A key's root (0 = C) as the song's key spells it: `Eb` / `Mib`, `F#` / `Fa#`.
pub fn key_class(pc: i32) -> &'static str {
    let i = pc.rem_euclid(12) as usize;
    if solfege() {
        KEY_SOLFEGE[i]
    } else {
        cantus_core::scale::ROOT_NAMES[i]
    }
}

/// A natural's name by its letter index (0 = C … 6 = B): a staff line, a string.
pub fn natural(i: usize) -> &'static str {
    if solfege() {
        NATURAL_SOLFEGE[i % 7]
    } else {
        NATURAL_LETTERS[i % 7]
    }
}

/// The octave Cantus writes after a MIDI pitch's name (60 → 4).
pub fn octave(pitch: i32) -> i32 {
    pitch.div_euclid(12) - 1
}

/// A MIDI pitch's name with its octave: `C4` / `Do4` for 60, `A#3` / `La#3` for 58.
pub fn name(pitch: u8) -> String {
    name_i(i32::from(pitch))
}

/// [`name`] for a pitch held as a wider integer (a unit's parameter, a scale's lane).
pub fn name_i(pitch: i32) -> String {
    let mut s = String::with_capacity(5);
    write_i(&mut s, pitch);
    s
}

/// [`name`] written into `out` (no allocation where `out` has room).
pub fn write(out: &mut String, pitch: u8) {
    write_i(out, i32::from(pitch));
}

/// [`write`] for a wider integer.
pub fn write_i(out: &mut String, pitch: i32) {
    let _ = write!(out, "{}{}", class(pitch), octave(pitch));
}

/// A name spelled in letters (`Eb3`, `F#`, `Am`, `C#m7`, `Bb major`) as the user names
/// notes: its leading note — a letter A–G and any `#`/`b`/`♯`/`♭` after it — in the system
/// chosen, the rest as it was. Anything that does not start with a note comes back whole.
pub fn spelled(letters: &str) -> String {
    if !solfege() {
        return letters.to_string();
    }
    let mut chars = letters.char_indices();
    let Some((_, first)) = chars.next() else {
        return String::new();
    };
    let Some(i) = "CDEFGAB"
        .find(first.to_ascii_uppercase())
        .filter(|_| first.is_ascii_uppercase())
    else {
        return letters.to_string();
    };
    let mut out = String::with_capacity(letters.len() + 2);
    out.push_str(NATURAL_SOLFEGE[i]);
    out.push_str(&letters[first.len_utf8()..]);
    out
}

/// Run `f` with notes named as `n` on this thread, then put back what was there (the
/// painters' tests, the previews).
pub fn with<R>(n: NoteNames, f: impl FnOnce() -> R) -> R {
    crate::views::owner_look_more::with_edit(|m| m.note_names = n, f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_by_default_and_solfege_by_choice_with_the_same_octaves() {
        assert_eq!(current(), NoteNames::Letters);
        assert_eq!(name(60), "C4");
        assert_eq!(name(58), "A#3");
        assert_eq!(name(0), "C-1");
        assert_eq!(name(127), "G9");
        assert_eq!(class_flat(3), "Eb");
        with(NoteNames::Solfege, || {
            assert_eq!(name(60), "Do4");
            assert_eq!(name(58), "La#3");
            assert_eq!(name(67), "Sol4");
            assert_eq!(name(71), "Si4");
            assert_eq!(class_flat(10), "Sib");
            assert_eq!(natural(4), "Sol");
            assert_eq!(key_class(3), "Mib");
            assert_eq!(key_class(6), "Fa#");
            assert_eq!(spelled("Eb3"), "Mib3");
            assert_eq!(spelled("C#m7"), "Do#m7");
            assert_eq!(spelled("Bb major"), "Sib major");
            assert_eq!(spelled("(none)"), "(none)");
            assert_eq!(spelled("as"), "as", "a lower-case word is no note");
        });
        assert_eq!(spelled("Eb3"), "Eb3");
    }

    #[test]
    fn a_key_in_solfege_is_its_letter_key_spelled() {
        for pc in 0..12 {
            let letters = key_class(pc);
            with(NoteNames::Solfege, || {
                assert_eq!(key_class(pc), spelled(letters), "{pc}")
            });
        }
    }

    #[test]
    fn every_pitch_is_named_as_the_core_names_it_in_letters() {
        for p in 0..=127u8 {
            assert_eq!(name(p), cantus_core::pitch_name(p), "{p}");
        }
    }
}
