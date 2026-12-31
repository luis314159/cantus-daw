//! The one place a note is named for the user (round 45, `looks`, ADR 0177 §8; the owner,
//! 2026-12-05: *"Nombres de las notas"* — a setting, *C D E…* by default in both languages,
//! or *Do Re Mi…*). Everything that shows a note's name goes through here: the piano roll's
//! keys and notes, the score, the tuners, the units, the inspector, the controllers' words.
//!
//! - **Octaves** as Cantus has always numbered them: middle C (MIDI 60) is `C4`, so `Do4`.
//! - **Accidentals** in their own signs (round 51, `w-editors`: the board, and the font that
//!   now has them, `design::MUSIC_SIGNS`): sharps `♯` (`C♯4`, `Do♯4`); a place that spells
//!   with flats (a key, a chord's root) asks for [`class_flat`] (`E♭`, `Mi♭`). What the user
//!   types may still say `#` and `b`; [`spelled`] reads both and writes the signs.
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
    "C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B",
];
const LETTERS_FLAT: [&str; 12] = [
    "C", "D♭", "D", "E♭", "E", "F", "G♭", "G", "A♭", "A", "B♭", "B",
];
const SOLFEGE: [&str; 12] = [
    "Do", "Do♯", "Re", "Re♯", "Mi", "Fa", "Fa♯", "Sol", "Sol♯", "La", "La♯", "Si",
];
const SOLFEGE_FLAT: [&str; 12] = [
    "Do", "Re♭", "Re", "Mi♭", "Mi", "Fa", "Sol♭", "Sol", "La♭", "La", "Si♭", "Si",
];
/// A key's root as the song's key spells it (`cantus_core::scale::ROOT_NAMES`: sharps on
/// C#, F#, flats on Eb, Ab, Bb), in each system, in the signs.
const KEY_LETTERS: [&str; 12] = [
    "C", "C♯", "D", "E♭", "E", "F", "F♯", "G", "A♭", "A", "B♭", "B",
];
const KEY_SOLFEGE: [&str; 12] = [
    "Do", "Do♯", "Re", "Mi♭", "Mi", "Fa", "Fa♯", "Sol", "La♭", "La", "Si♭", "Si",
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

/// A pitch class's name (0 = C), sharps: `C♯` / `Do♯`.
pub fn class(pc: i32) -> &'static str {
    let i = pc.rem_euclid(12) as usize;
    if solfege() {
        SOLFEGE[i]
    } else {
        LETTERS[i]
    }
}

/// A pitch class's name spelled with flats: `E♭` / `Mi♭`.
pub fn class_flat(pc: i32) -> &'static str {
    let i = pc.rem_euclid(12) as usize;
    if solfege() {
        SOLFEGE_FLAT[i]
    } else {
        LETTERS_FLAT[i]
    }
}

/// A key's root (0 = C) as the song's key spells it: `E♭` / `Mi♭`, `F♯` / `Fa♯`.
pub fn key_class(pc: i32) -> &'static str {
    let i = pc.rem_euclid(12) as usize;
    if solfege() {
        KEY_SOLFEGE[i]
    } else {
        KEY_LETTERS[i]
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

/// A MIDI pitch's name with its octave: `C4` / `Do4` for 60, `A♯3` / `La♯3` for 58.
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
/// notes: its leading note — a letter A–G and any `#`/`b`/`♯`/`♭` right after it — in the
/// system chosen and in the signs (`E♭3`, `Mi♭3`, `Do♯m7`), the rest as it was. Anything
/// that does not start with a note comes back whole.
pub fn spelled(letters: &str) -> String {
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
    let mut rest = &letters[first.len_utf8()..];
    // The accidental right after the letter, in its sign.
    let sign = match rest.chars().next() {
        Some('#') | Some('\u{266f}') => Some('\u{266f}'),
        Some('b') | Some('\u{266d}') => Some('\u{266d}'),
        _ => None,
    };
    if let Some(c) = rest.chars().next().filter(|_| sign.is_some()) {
        rest = &rest[c.len_utf8()..];
    }
    let mut out = String::with_capacity(letters.len() + 4);
    out.push_str(if solfege() {
        NATURAL_SOLFEGE[i]
    } else {
        NATURAL_LETTERS[i]
    });
    if let Some(c) = sign {
        out.push(c);
    }
    out.push_str(rest);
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
        assert_eq!(name(58), "A\u{266f}3");
        assert_eq!(name(0), "C-1");
        assert_eq!(name(127), "G9");
        assert_eq!(class_flat(3), "E\u{266d}");
        with(NoteNames::Solfege, || {
            assert_eq!(name(60), "Do4");
            assert_eq!(name(58), "La\u{266f}3");
            assert_eq!(name(67), "Sol4");
            assert_eq!(name(71), "Si4");
            assert_eq!(class_flat(10), "Si\u{266d}");
            assert_eq!(natural(4), "Sol");
            assert_eq!(key_class(3), "Mi\u{266d}");
            assert_eq!(key_class(6), "Fa\u{266f}");
            assert_eq!(spelled("Eb3"), "Mi\u{266d}3");
            assert_eq!(spelled("C#m7"), "Do\u{266f}m7");
            assert_eq!(spelled("Bb major"), "Si\u{266d} major");
            assert_eq!(spelled("(none)"), "(none)");
            assert_eq!(spelled("as"), "as", "a lower-case word is no note");
        });
        // Typed with # and b, or with the signs: written in the signs.
        assert_eq!(spelled("Eb3"), "E\u{266d}3");
        assert_eq!(spelled("F#m"), "F\u{266f}m");
        assert_eq!(spelled("F\u{266f}m"), "F\u{266f}m");
        assert_eq!(spelled("Am"), "Am");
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
    fn every_pitch_is_named_as_the_core_names_it_in_letters_with_the_sign() {
        for p in 0..=127u8 {
            let core = cantus_core::pitch_name(p).replace('#', "\u{266f}");
            assert_eq!(name(p), core, "{p}");
        }
    }

    /// r51:w-editors — every name the formatter writes, in both systems, is drawn by a
    /// bundled font: no missing-glyph box (the music signs' face has ♯ ♭ ♮).
    #[test]
    fn every_name_is_drawn_by_a_bundled_font() {
        let signs =
            crate::font_fallback::cmap_of(include_bytes!("../assets/fonts/NotoMusic-Signs.ttf"), 0);
        for c in ['\u{266d}', '\u{266e}', '\u{266f}'] {
            assert!(signs.contains(&(c as u32)), "the signs' face has {c}");
        }
        for n in [NoteNames::Letters, NoteNames::Solfege] {
            with(n, || {
                for p in 0..=127u8 {
                    for w in [name(p), class_flat(i32::from(p)).to_string()] {
                        for c in w.chars() {
                            assert!(crate::font_fallback::bundled_has(c), "{w}: {c}");
                        }
                    }
                }
                for pc in 0..12 {
                    for c in key_class(pc).chars() {
                        assert!(crate::font_fallback::bundled_has(c), "{pc}: {c}");
                    }
                }
            });
        }
    }
}
