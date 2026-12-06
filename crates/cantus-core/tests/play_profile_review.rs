//! r45 fix-engine — the piano roll's first integrated review (`docs/round45/review-roll-1.md`),
//! the model's findings: A-L2/C-4 (one range check for a technique's value and a note's
//! string), C-5 and C-7 (MIDI 2.0's Note-On attribute, M2-123-UM v1.0 Figure 1 and Tables
//! 8–9, as `research/ui/playing-profile-verified.md` read them), A-L3 (a tuning no fingering
//! can use). A-M5 and B-M2 are in `play_profile_review2.rs` (they need the fixes' new calls).

use cantus_core::play_profile::{tech, NoteTech, Tech};
use cantus_core::*;

// ---- A-L2 / C-4: one range check ----

#[test]
fn a_technique_s_value_outside_its_range_is_refused() {
    for ok in [
        &["bend=1200"][..],
        &["bend=-1200"],
        &["harmonic=8"],
        &["slide=-24"],
        &["string.9"],
    ] {
        assert!(NoteTech::from_words(ok).is_ok(), "{ok:?}");
    }
    for bad in [
        &["bend=30000"][..],
        &["bend=-1201"],
        &["harmonic=9"],
        &["harmonic=1"],
        &["slide=25"],
        &["palm_mute=5"],
        &["string.10"],
    ] {
        assert!(NoteTech::from_words(bad).is_err(), "{bad:?}");
    }
    // A hand-edited file's value is brought into range on load, never refused whole.
    let n: NoteTech = serde_json::from_str(r#"["bend=30000","string.12"]"#).unwrap();
    assert_eq!(n.value_of(tech::BEND), Some(1200));
    assert_eq!(n.string, None);
}

#[test]
fn set_note_tech_refuses_a_value_outside_its_range() {
    let mut p = Project::new("range");
    let mut t = p.make_track("Guitar");
    let mut c = p.make_clip("c", Ticks::ZERO, Ticks::beats(1));
    let note = p.make_note(Ticks::ZERO, Ticks(100), 60, 100);
    let id = note.id;
    c.notes.push(note);
    let clip = c.id;
    t.clips.push(c);
    let track = t.id;
    p.tracks.push(t);
    let bad = NoteTech::EMPTY.with(Tech::with(tech::BEND, 30_000));
    let r = Command::SetNoteTech {
        track,
        clip,
        techs: vec![(id, Some(bad))],
    }
    .apply(&mut p);
    assert!(matches!(r, Err(CommandError::InvalidValue(_))), "{r:?}");
    let mut wide = NoteTech::EMPTY;
    wide.string = Some(10);
    let r = Command::SetNoteTech {
        track,
        clip,
        techs: vec![(id, Some(wide))],
    }
    .apply(&mut p);
    assert!(matches!(r, Err(CommandError::InvalidValue(_))), "{r:?}");
    let good = NoteTech::EMPTY.with(Tech::with(tech::BEND, 1200));
    assert!(Command::SetNoteTech {
        track,
        clip,
        techs: vec![(id, Some(good))],
    }
    .apply(&mut p)
    .is_ok());
}

// ---- C-5 and C-7: MIDI 2.0 ----

#[test]
fn a_short_marcato_is_martellato_and_an_accented_staccato_its_own() {
    let marc = NoteTech::of(tech::STACCATO).with(Tech::of(tech::MARCATO));
    assert_eq!(
        marc.midi2(),
        Some((0x11, 0x7 << 12)),
        "Table 9: 7 Martellato"
    );
    assert_eq!(NoteTech::from_midi2(0x11, 0x7 << 12), Some(marc));
    let acc = NoteTech::of(tech::STACCATO).with(Tech::of(tech::ACCENT));
    assert_eq!(
        acc.midi2(),
        Some((0x11, 0x3 << 12)),
        "Table 9: 3 Accented Staccato"
    );
    assert_eq!(NoteTech::from_midi2(0x11, 0x3 << 12), Some(acc));
}

#[test]
fn a_variation_and_core_sounds_part_2_read_as_their_technique() {
    // A library's second pizzicato (variation 2): still a pizzicato (§6.1's fallback: another
    // variation of the same subclass).
    assert_eq!(
        NoteTech::from_midi2(0x11, 0xA200),
        Some(NoteTech::of(tech::PIZZICATO))
    );
    // Core sounds span subclasses 0 and 1 (§4.1): both are the ordinary sustain.
    for data in [0x0000, 0x1000, 0x1500] {
        assert_eq!(
            NoteTech::from_midi2(0x10, data),
            Some(NoteTech::of(tech::SUSTAIN)),
            "{data:#06x}"
        );
    }
}

#[test]
fn string_seven_is_any_other_string() {
    // Table 6: 1–6 the strings, 7 "other string".
    let mut n = NoteTech::of(tech::PIZZICATO);
    for (s, sent) in [(1u8, 1u16), (6, 6), (7, 7), (9, 7)] {
        n.string = Some(s);
        assert_eq!(n.midi2().map(|m| m.1 & 7), Some(sent), "string {s}");
    }
    let back = NoteTech::from_midi2(0x11, 0xA000 | 7).unwrap();
    assert_eq!(back.string, None, "which other string is not said");
    assert_eq!(
        NoteTech::from_midi2(0x11, 0xA000 | 6).unwrap().string,
        Some(6)
    );
}

// ---- A-L3: a tuning no fingering can use ----

#[test]
fn a_tuning_past_the_limits_fingers_nothing_and_never_panics() {
    use cantus_core::tab::{finger, TabNote, Tuning};
    let notes = [
        TabNote::of(Ticks::ZERO, 60, None),
        TabNote::of(Ticks::ZERO, 64, None),
    ];
    for t in [
        Tuning {
            open: vec![40; 12],
            capo: 0,
        },
        Tuning {
            open: vec![64, 59, 55, 50, 45, 40],
            capo: 30,
        },
        Tuning {
            open: vec![],
            capo: 0,
        },
    ] {
        assert!(!t.is_valid());
        assert_eq!(finger(&t, &notes), vec![None, None]);
        assert_eq!(t.fret_on(60, 1), None);
        assert_eq!(t.pitch_at(1, 0), None);
    }
}

// ---- E4 (the second review): a stored note's words never fail a load ----

#[test]
fn a_stored_note_s_words_never_fail_a_load() {
    let read = |json: &str| -> NoteTech {
        serde_json::from_str(json).unwrap_or_else(|e| panic!("{json}: {e}"))
    };
    // A string no tuning has, or no number at all: dropped, the rest kept.
    for w in [
        r#"["string.300","palm_mute"]"#,
        r#"["string.x","palm_mute"]"#,
    ] {
        let n = read(w);
        assert_eq!(n.string, None, "{w}");
        assert!(n.has(tech::PALM_MUTE), "{w}");
    }
    // Values past any integer: brought to the range's end on their side.
    let n = read(r#"["bend=99999999999999999999999"]"#);
    assert_eq!(n.value_of(tech::BEND), Some(1200));
    let n = read(r#"["bend=-99999999999999999999999"]"#);
    assert_eq!(n.value_of(tech::BEND), Some(-1200));
    // A value that is no number: the technique at its default.
    assert_eq!(read(r#"["bend=abc"]"#).value_of(tech::BEND), Some(0));
    // A word no technique has, a second of one group, a direction no bow has: dropped.
    let n = read(r#"["no_such_technique","staccato","pizzicato","dir.sideways"]"#);
    assert!(n.has(tech::STACCATO) && !n.has(tech::PIZZICATO));
    assert_eq!(n.dir, None);
    // What is whole reads as written.
    let n = read(r#"["palm_mute","bend=200","dir.up","string.2"]"#);
    assert_eq!(
        n.words(),
        vec!["palm_mute", "bend=200", "dir.up", "string.2"]
    );
}
