//! r48:motor — a note's chance, repeats, pan and fine pitch in the project file (schema 104,
//! ADR 0188): the v104 fixture opens with them and saves and opens the same; every older
//! fixture opens with none; a hand-edited one is put right.

use cantus_core::note_step::NoteStep;
use cantus_core::*;

fn fixtures() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn text(name: &str) -> String {
    std::fs::read_to_string(fixtures().join(name)).unwrap()
}

fn read(name: &str, text: &str) -> Project {
    cantus_project::parse(text, true)
        .unwrap_or_else(|e| panic!("{name}: {e}"))
        .file
        .project
}

/// Every step written on `p`'s notes.
fn steps(p: &Project) -> Vec<NoteStep> {
    p.tracks
        .iter()
        .flat_map(|t| t.clips.iter())
        .flat_map(|c| c.notes.iter())
        .filter_map(|n| n.step)
        .collect()
}

#[test]
fn the_v104_fixture_opens_with_its_steps_and_saves_them() {
    let p = read("v104.cantus", &text("v104.cantus"));
    let s = steps(&p);
    let has = |f: fn(&NoteStep) -> bool| s.iter().any(f);
    assert!(has(|s| s.chance == 60 && s.repeat == 1), "{s:?}");
    assert!(has(|s| s.repeat == 3));
    assert!(has(|s| (s.pan, s.fine) == (-40, 12)));
    // Its three-strike hat is three note-ons.
    let i = p.tracks.iter().rposition(|t| t.name == "Drums").unwrap();
    let ons = |p: &Project| {
        Snapshot::compile(p, 1).tracks[i]
            .events
            .iter()
            .filter(|e| e.is_on())
            .count()
    };
    let mut plain = p.clone();
    for n in plain.tracks[i].clips.iter_mut().flat_map(|c| &mut c.notes) {
        n.step = None;
    }
    assert!(ons(&p) > ons(&plain));
    let saved = cantus_project::ProjectFile::wrap(p.clone(), "test")
        .unwrap()
        .to_json()
        .unwrap();
    assert_eq!(read("saved", &saved), p);
}

#[test]
fn every_older_fixture_opens_with_none() {
    let mut seen = 0;
    for v in 1..104u32 {
        let name = format!("v{v}.cantus");
        if fixtures().join(&name).exists() {
            assert!(steps(&read(&name, &text(&name))).is_empty(), "{name}");
            seen += 1;
        }
    }
    assert!(seen > 80, "only {seen} older fixtures found");
}

#[test]
fn a_hand_edited_step_is_put_right() {
    let t = text("v104.cantus").replace("\"chance\": 60", "\"chance\": 160");
    let t = t.replace("\"repeat\": 3", "\"repeat\": 200");
    let report = cantus_project::parse(&t, false).unwrap();
    let s = steps(&report.file.project);
    assert!(s.iter().all(|s| s.is_valid() && *s != NoteStep::PLAIN));
    assert!(s.iter().any(|s| s.repeat == 8));
    assert!(!s.iter().any(|s| s.chance < 100));
}

/// A MIDI file plays repeats as the notes they are and a fine pitch as a bend, and holds a
/// note whatever its chance (ADR 0188).
#[test]
fn a_midi_file_holds_the_repeats_and_the_fine_pitch() {
    use cantus_core::model::note_expr::ExprKind;
    use cantus_project::midi::{self, ExportOptions};
    let mut p = Project::new("Steps");
    let mut t = p.make_track("Bass");
    let mut c = p.make_clip("Verse", Ticks::ZERO, Ticks::beats(4));
    for (beat, s) in [(0, (100, 1, 50)), (1, (100, 2, 0)), (2, (0, 1, 0))] {
        let mut n = p.make_note(Ticks::beats(beat), Ticks::QUARTER, 40, 100);
        let (chance, repeat, fine) = s;
        n.step = NoteStep {
            chance,
            repeat,
            fine,
            pan: 0,
        }
        .stored();
        c.notes.push(n);
    }
    t.clips.push(c);
    p.tracks.push(t);
    let bytes = midi::export(&p, &ExportOptions::default()).unwrap();
    let back = midi::read(&bytes, &Default::default()).unwrap();
    let notes = &back.tracks[0].notes;
    let half = Ticks(Ticks::QUARTER.0 / 2);
    let heard: Vec<_> = notes.iter().map(|n| (n.start, n.length)).collect();
    assert_eq!(
        heard,
        vec![
            (Ticks::ZERO, Ticks::QUARTER),
            (Ticks::beats(1), half),
            (Ticks::beats(1) + half, half),
            (Ticks::beats(2), Ticks::QUARTER),
        ]
    );
    let bend = notes[0].expr.as_deref().expect("a bend");
    let v = bend.value_at(ExprKind::Bend, 10).unwrap();
    assert!((v - 0.5).abs() < 0.01, "{v}");
}

/// r48:motor (ADR 0189) — a Pulsus pad's own mute silences its row in a DAWproject too: its
/// notes are left out and counted, as the notes of a row muted in the drum grid are.
#[test]
fn a_dawproject_leaves_a_muted_pads_notes_out_and_says_so() {
    let mut p = Project::new("Kit");
    let mut t = p.make_track("Drums");
    t.instrument = InstrumentSpec::Pulsus(PulsusParams::default());
    let mut c = p.make_clip("A", Ticks::ZERO, Ticks::beats(4));
    for (b, k) in [(0, 36), (1, 38), (2, 36)] {
        c.notes
            .push(p.make_note(Ticks::beats(b), Ticks(240), k, 100));
    }
    t.clips.push(c);
    let id = t.id;
    p.tracks.push(t);
    let keys = |p: &Project| {
        let parts = cantus_project::dawproject::write::parts(p, "0");
        let n = parts.project_xml.matches("key=\"36\"").count();
        let said = parts
            .report
            .dropped_items()
            .any(|i| format!("{i:?}").contains("x_muted_notes"));
        (n, said)
    };
    assert_eq!(keys(&p), (2, false));
    let mute = drumfeel::mute_row(&p, id, &[36], true).unwrap();
    mute.apply(&mut p).unwrap();
    assert!(p.drum_feel.is_empty(), "the pad's own mute");
    assert_eq!(keys(&p), (0, true));
}

/// r48:motor — a MIDI file's two MPE zones go to the tracks whose expression was drawn before
/// one whose only expression is a step's fine pitch, however many notes it sounds at once;
/// and a fine pitch the instrument does not play is not written as a bend.
#[test]
fn a_midi_files_zones_are_the_drawn_expressions_first() {
    use cantus_core::model::note_expr::{ExprKind, ExprPoint, NoteExpr};
    use cantus_project::midi::{self, ExportOptions};
    let mut p = Project::new("Zones");
    for name in ["Step A", "Step B", "Drawn"] {
        let mut t = p.make_track(name);
        let mut c = p.make_clip("c", Ticks::ZERO, Ticks::beats(4));
        let drawn = name == "Drawn";
        for k in if drawn { vec![72] } else { vec![48, 52, 55] } {
            let mut n = p.make_note(Ticks::ZERO, Ticks::beats(2), k, 90);
            if drawn {
                n.expr = NoteExpr {
                    bend: vec![
                        ExprPoint(0, ExprKind::Bend.store(1.0)),
                        ExprPoint(960, ExprKind::Bend.store(-1.0)),
                    ],
                    ..NoteExpr::default()
                }
                .boxed();
            } else if k == 48 {
                n.step = NoteStep {
                    fine: 50,
                    ..NoteStep::PLAIN
                }
                .stored();
            }
            c.notes.push(n);
        }
        t.clips.push(c);
        p.tracks.push(t);
    }
    let read = |p: &Project| {
        let bytes = midi::export(p, &ExportOptions::default()).unwrap();
        midi::read(&bytes, &Default::default()).unwrap()
    };
    let back = read(&p);
    let bent = |t: usize| back.tracks[t].notes.iter().any(|n| n.expr.is_some());
    assert!(bent(2), "the drawn bend is kept");
    assert!(bent(0), "and the other zone is the first step's");
    // Chorda plays no fine pitch.
    let mut plain = Project::new("Keys");
    let mut t = p.tracks[0].clone();
    t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Chorda));
    plain.tracks.push(t);
    assert!(read(&plain).tracks[0]
        .notes
        .iter()
        .all(|n| n.expr.is_none()));
}
