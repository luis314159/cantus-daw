use super::*;
use crate::note_names::with;
use cantus_core::{Note, Project};

fn chord(p: &mut Project, c: &mut Clip, beat: i64, pitches: &[u8]) {
    for pitch in pitches {
        let n: Note = p.make_note(Ticks::beats(beat), Ticks::beats(2), *pitch, 100);
        c.notes.push(n);
    }
}

fn window(c: &Clip) -> ClipWindow {
    ClipWindow {
        start: c.start,
        length: c.length,
        offset: c.offset,
        content_length: c.content_length,
    }
}

/// Am, F, C, G: two beats each.
fn song() -> (Project, Clip) {
    let mut p = Project::new("Chords");
    let mut c = p.make_clip("Pad", Ticks::ZERO, Ticks::beats(8));
    chord(&mut p, &mut c, 0, &[57, 60, 64]);
    chord(&mut p, &mut c, 2, &[53, 57, 60]);
    chord(&mut p, &mut c, 4, &[55, 60, 64]);
    chord(&mut p, &mut c, 6, &[55, 59, 62]);
    (p, c)
}

#[test]
fn names_stand_where_there_is_room_and_the_key_where_there_is_not() {
    let (_, c) = song();
    let key = Some(Key::new(9, ScaleKind::Minor));
    let w = window(&c);
    let mut n = Chords::default();
    // Two beats a chord: 28 points at 14 a beat.
    assert_eq!(n.plan(&c, &w, 14.0, (1, key)), Some(Plan::Names));
    assert_eq!(n.plan(&c, &w, 13.5, (1, key)), Some(Plan::Key));
    assert_eq!(n.key_words, "Am");
    assert_eq!(n.plan(&c, &w, 13.5, (2, None)), None, "no key, no room");
    let said: Vec<&str> = n.clips[&c.id].names.iter().map(|x| x.1.as_str()).collect();
    assert_eq!(said, ["Am", "F", "C/G", "G"]);
}

#[test]
fn a_clip_is_read_once_and_again_only_when_its_chords_may_change() {
    let (mut p, mut c) = song();
    let key = Some(Key::new(9, ScaleKind::Minor));
    let w = window(&c);
    let mut n = Chords::default();
    for rev in [1, 1, 1, 2, 3, 3] {
        n.plan(&c, &w, 20.0, (rev, key));
    }
    assert_eq!(n.read, 1, "another clip's edits");
    chord(&mut p, &mut c, 7, &[55, 59, 62]);
    n.plan(&c, &w, 20.0, (4, key));
    assert_eq!(n.read, 2, "its notes");
    n.plan(&c, &w, 20.0, (5, None));
    assert_eq!(n.read, 3, "the song's key");
    with(NoteNames::Solfege, || n.plan(&c, &w, 20.0, (5, None)));
    assert_eq!(n.read, 4, "the notes' names");
}

#[test]
fn chords_and_keys_are_named_as_the_user_names_notes() {
    assert_eq!(named("Am7/G"), "Am7/G");
    with(NoteNames::Solfege, || {
        assert_eq!(named("Am7/G"), "Lam7/Sol");
        assert_eq!(named("Bb/D"), "Si\u{266d}/Re"); // r51: the signs (♯ ♭)
        assert_eq!(named("C6/9"), "Do6/9");
        assert_eq!(key_words(Key::new(9, ScaleKind::Minor)), "La m");
        assert_eq!(key_words(Key::new(0, ScaleKind::Major)), "Do");
    });
    assert_eq!(key_words(Key::new(9, ScaleKind::HarmonicMinor)), "Am");
    assert_eq!(bass("C6/9"), None);
    assert_eq!(bass("F#m7b5/E"), Some(("F#m7b5", "E")));
}

#[test]
fn the_rows_that_write_them_are_the_settings() {
    let on = |chords| ArrangeLook {
        chords,
        ..ArrangeLook::default()
    };
    for (chords, at44, at56, at24) in [
        (ChordNames::Tall, None, Some(Place::Line), None),
        (ChordNames::Off, None, None, None),
        (
            ChordNames::Always,
            Some(Place::Strip),
            Some(Place::Line),
            None,
        ),
    ] {
        assert_eq!(place(on(chords), 44.0), at44, "{chords:?}");
        assert_eq!(place(on(chords), 56.0), at56, "{chords:?}");
        assert_eq!(place(on(chords), 24.0), at24, "{chords:?}");
    }
    assert_eq!(ArrangeLook::default().chords, ChordNames::Tall);
}
