use super::*;
use crate::harmony::parse_chord;
use crate::model::{NoteId, Project};

fn major(root: u8) -> Option<Key> {
    Some(Key::new(root, ScaleKind::Major))
}

fn minor(root: u8) -> Option<Key> {
    Some(Key::new(root, ScaleKind::Minor))
}

/// Chords written by hand, on the keyboard (60 is middle C), each as a lead sheet says it.
#[test]
fn chords_played_by_hand_have_their_lead_sheet_names() {
    let c = major(0);
    for (notes, name) in [
        // Triads, close and spread, with their octaves.
        (&[60u8, 64, 67][..], "C"),
        (&[36, 48, 52, 55, 60], "C"),
        (&[57, 60, 64], "Am"),
        (&[45, 52, 57, 60, 64], "Am"),
        (&[59, 62, 65], "Bdim"),
        (&[60, 64, 68], "Caug"),
        // Their inversions, and a bass of its own.
        (&[52, 55, 60], "C/E"),
        (&[43, 48, 52], "C/G"),
        (&[53, 57, 60], "F"),
        (&[48, 53, 57], "F/C"),
        (&[52, 57, 60], "Am/E"),
        (&[43, 53, 57, 60], "F/G"),
        (&[50, 60, 64, 67], "C/D"),
        // Suspended.
        (&[60, 65, 67], "Csus4"),
        (&[55, 57, 62], "Gsus2"),
        (&[43, 53, 60, 62], "G7sus4"),
        // Sixths and sevenths: the bass says which of two names the same notes have.
        (&[48, 52, 55, 57], "C6"),
        (&[45, 48, 52, 55], "Am7"),
        (&[50, 53, 57, 59], "Dm6"),
        (&[47, 50, 53, 57], "Bm7b5"),
        (&[55, 59, 62, 65], "G7"),
        (&[43, 53, 59], "G7"),
        (&[47, 55, 62, 65], "G7/B"),
        (&[60, 64, 67, 71], "Cmaj7"),
        (&[53, 57, 60, 64], "Fmaj7"),
        (&[48, 52, 59], "Cmaj7"),
        (&[50, 60, 65], "Dm7"),
        (&[48, 51, 55, 59], "Cm(maj7)"),
        (&[59, 62, 65, 68], "Bdim7"),
        // Ninths and past them.
        (&[48, 55, 62, 64], "Cadd9"),
        (&[48, 58, 62, 64], "C9"),
        (&[53, 57, 60, 64, 67], "Fmaj9"),
        (&[50, 53, 57, 60, 64], "Dm9"),
        (&[43, 53, 59, 64], "G13"),
        (&[43, 53, 56, 59, 62], "G7b9"),
        (&[43, 53, 59, 58, 62], "G7#9"),
        (&[43, 53, 57, 60, 62], "G9sus4"),
        (&[48, 52, 57, 62, 67], "C6/9"),
    ] {
        assert_eq!(symbol(notes, c).as_deref(), Some(name), "{notes:?}");
    }
}

#[test]
fn two_notes_and_clusters_are_no_chord() {
    for notes in [
        &[][..],
        &[60],
        &[60, 72, 48],
        &[60, 67],
        &[60, 61, 62],
        &[60, 61, 62, 63, 64, 65],
    ] {
        assert_eq!(symbol(notes, major(0)), None, "{notes:?}");
    }
}

/// A chord in the song's key is written with that key's letters.
#[test]
fn a_chord_is_spelled_in_the_song_s_key() {
    let third = |r: u8| [r, r + 4, r + 7];
    let of = |notes: &[u8], key| symbol(notes, key).unwrap();
    assert_eq!(of(&third(51), major(8)), "Eb");
    assert_eq!(of(&third(51), major(4)), "D#");
    assert_eq!(of(&third(49), major(8)), "Db");
    assert_eq!(of(&[49, 52, 56], minor(9)), "C#m");
    assert_eq!(of(&third(54), major(7)), "F#");
    assert_eq!(of(&third(58), None), "Bb");
    // E flat minor's own sixth degree is C flat, as its signature writes it.
    assert_eq!(of(&third(59), minor(3)), "Cb");
    // The bass by the letter it has in the chord: E over its G sharp, never A flat.
    assert_eq!(of(&[44, 52, 59], minor(9)), "E/G#");
    assert_eq!(of(&[43, 51, 58], minor(0)), "Eb/G");
    // A harmonic minor's leading note.
    let k = Some(Key::new(9, ScaleKind::HarmonicMinor));
    assert_eq!(of(&[56, 59, 62], k), "G#dim");
}

/// Every symbol is one `harmony_chord` reads, and to the notes it was written from.
#[test]
fn every_name_reads_back_as_the_notes_it_names() {
    let mut seen = 0;
    for key in [None, major(0), major(1), major(6), minor(3), minor(8)] {
        for root in 0..12u8 {
            for k in KINDS {
                let mut notes = vec![36 + root];
                notes.extend(
                    (1..12)
                        .filter(|i| k.mask >> i & 1 == 1)
                        .map(|i| 48 + root + i),
                );
                for bass in notes.clone() {
                    let mut notes = notes.clone();
                    notes.push(bass % 12 + 24);
                    let Some(name) = symbol(&notes, key) else {
                        panic!("{notes:?} in {key:?}: no name");
                    };
                    let read = parse_chord(&name).unwrap_or_else(|e| panic!("{e}"));
                    let played = classes(&notes);
                    assert_eq!(read.mask() & played, played, "{name}: {notes:?}");
                    assert!(
                        (read.mask() & !played).count_ones() <= 1,
                        "{name}: {notes:?}"
                    );
                    assert_eq!(read.bass, bass % 12, "{name}");
                    seen += 1;
                }
            }
        }
    }
    assert!(seen > 10_000);
}

// ---- a clip's changes ----------------------------------------------------------------------

/// A note as `(beat, beats long, pitch)`.
fn notes(list: &[(f64, f64, u8)]) -> Vec<Note> {
    let mut p = Project::new("x");
    let t = |b: f64| Ticks((b * PPQ as f64) as i64);
    list.iter()
        .map(|(at, len, k)| p.make_note(t(*at), t(*len), *k, 100))
        .collect()
}

/// The names and their beats.
fn named(list: &[(f64, f64, u8)]) -> Vec<(f64, String)> {
    of_notes(&notes(list), major(0))
        .into_iter()
        .map(|c| (c.at.0 as f64 / PPQ as f64, c.symbol))
        .collect()
}

fn block(at: f64, len: f64, keys: &[u8]) -> Vec<(f64, f64, u8)> {
    keys.iter().map(|k| (at, len, *k)).collect()
}

fn is(got: Vec<(f64, String)>, want: &[(f64, &str)]) {
    let got: Vec<(f64, &str)> = got.iter().map(|(b, s)| (*b, s.as_str())).collect();
    assert_eq!(got, want);
}

#[test]
fn a_progression_is_named_where_it_changes() {
    let mut l = Vec::new();
    for (i, keys) in [
        [48u8, 55, 64, 67],
        [45, 52, 60, 64],
        [41, 53, 57, 60],
        [43, 55, 59, 62],
    ]
    .iter()
    .enumerate()
    {
        // Each a bar, struck twice: named once.
        l.extend(block(4.0 * i as f64, 2.0, keys));
        l.extend(block(4.0 * i as f64 + 2.0, 2.0, keys));
    }
    is(
        named(&l),
        &[(0.0, "C"), (4.0, "Am"), (8.0, "F"), (12.0, "G")],
    );
}

#[test]
fn a_hand_that_is_not_a_machine_s_changes_nothing() {
    // The notes of a chord a few ms apart, the last one's tail over the next.
    let l = [
        (0.02, 4.06, 48),
        (0.0, 3.9, 60),
        (0.05, 4.1, 64),
        (0.03, 4.0, 67),
        (4.0, 3.9, 45),
        (4.04, 3.8, 60),
        (4.02, 3.9, 64),
        (4.06, 3.9, 69),
    ];
    is(named(&l), &[(0.0, "C"), (4.0, "Am")]);
}

#[test]
fn a_rolled_chord_is_one_name_at_its_first_note() {
    // A harp's: an eighth between notes, all held to the bar.
    let l = [
        (0.0, 4.0, 48),
        (0.5, 3.5, 52),
        (1.0, 3.0, 55),
        (1.5, 2.5, 59),
        (4.0, 4.0, 45),
        (4.25, 3.75, 52),
        (4.5, 3.5, 60),
        (4.75, 3.25, 67),
    ];
    is(named(&l), &[(0.0, "Cmaj7"), (4.0, "Am7")]);
}

#[test]
fn a_melody_over_a_chord_leaves_its_name_and_a_bass_under_it_changes_it() {
    let mut l = block(0.0, 4.0, &[55, 60, 64]);
    l.extend([(0.0, 2.0, 48), (2.0, 2.0, 47)]); // the bass: C, then B
    l.extend([
        (0.5, 0.5, 74),
        (1.0, 0.5, 76),
        (1.5, 0.5, 77),
        (3.0, 1.0, 81),
    ]);
    is(named(&l), &[(0.0, "C"), (2.0, "Cmaj7/B")]);
}

#[test]
fn a_bass_struck_before_its_chord_is_the_chord_s() {
    // A waltz: the bass, then the chord twice; its second bar's bass is its fifth.
    let mut l = Vec::new();
    for (bar, bass, up) in [
        (0.0, 48u8, [64u8, 67, 72]),
        (3.0, 43, [64, 67, 72]),
        (6.0, 45, [60, 64, 69]),
    ] {
        l.push((bar, 0.9, bass));
        l.extend(block(bar + 1.0, 0.5, &up));
        l.extend(block(bar + 2.0, 0.5, &up));
    }
    is(named(&l), &[(0.0, "C"), (6.0, "Am")]);
}

#[test]
fn a_bass_line_and_a_melody_have_no_names() {
    let line: Vec<(f64, f64, u8)> = [36u8, 36, 43, 41, 40, 38, 36, 35]
        .iter()
        .enumerate()
        .map(|(i, k)| (i as f64 * 0.5, 0.5, *k))
        .collect();
    assert!(named(&line).is_empty());
    // Legato: each note a little over the next.
    let tune: Vec<(f64, f64, u8)> = [60u8, 64, 67, 72, 71, 67, 64, 62, 60]
        .iter()
        .enumerate()
        .map(|(i, k)| (i as f64 * 0.5, 0.6, *k))
        .collect();
    assert!(named(&tune).is_empty());
    // In thirds.
    let thirds: Vec<(f64, f64, u8)> = tune
        .iter()
        .flat_map(|(t, l, k)| [(*t, *l, *k), (*t, *l, *k + 4)])
        .collect();
    assert!(named(&thirds).is_empty());
}

#[test]
fn a_muted_note_is_not_in_the_chord() {
    let mut n = notes(&block(0.0, 4.0, &[48, 52, 55, 58]));
    n[3].muted = true;
    let got = of_notes(&n, major(0));
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].symbol, "C");
    n[3].muted = false;
    assert_eq!(of_notes(&n, major(0))[0].symbol, "C7");
}

/// With no key in the song, the clip's own notes say flats or sharps.
#[test]
fn a_clip_with_no_key_spells_itself() {
    let mut l = block(0.0, 4.0, &[56, 60, 63]); // A flat
    l.extend(block(4.0, 4.0, &[49, 56, 65])); // D flat
    let got = of_notes(&notes(&l), None);
    let names: Vec<&str> = got.iter().map(|c| c.symbol.as_str()).collect();
    assert_eq!(names, ["Ab", "Db"]);
    let mut l = block(0.0, 4.0, &[52, 56, 59]); // E
    l.extend(block(4.0, 4.0, &[54, 57, 61])); // F sharp minor
    let got = of_notes(&notes(&l), None);
    let names: Vec<&str> = got.iter().map(|c| c.symbol.as_str()).collect();
    assert_eq!(names, ["E", "F#m"]);
}

/// Twenty thousand notes are named in the time a page takes to open, and the notes of a
/// damaged file break nothing.
#[test]
fn a_long_clip_and_a_damaged_one_are_safe() {
    let mut p = Project::new("x");
    let mut n: Vec<Note> = (0..5_000i64)
        .flat_map(|i| [60u8, 64, 67, 71].map(|k| (i, k)))
        .map(|(i, k)| p.make_note(Ticks(i * PPQ), Ticks(PPQ), k + (i % 2) as u8 * 2, 90))
        .collect();
    assert_eq!(of_notes(&n, None).len(), 5_000);
    n[0].length = Ticks(i64::MAX / 4);
    n[1].start = Ticks(-5);
    n[2].id = NoteId(u64::MAX);
    n[3].pitch = 255;
    let _ = of_notes(
        &n,
        Some(Key {
            root: 200,
            scale: ScaleKind::Major,
        }),
    );
}
