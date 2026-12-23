//! fix-ui — round 45's piano-roll review (`docs/round45/review-roll-1.md`), each finding
//! reproduced the way a user reaches it: `CantusApp::assemble`, the roll's own `show` (its
//! `interact`) fed pointer and key events frame by frame, and the app's own actions.

mod support;

use cantus_core::inst::NativeSpec;
use cantus_core::play_profile::{tech, NoteTech};
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::views::piano_roll::Tool;
use cantus_ui::{views, CantusApp};
use egui::{pos2, Event, Modifiers, PointerButton, Pos2};
use std::path::Path;
use std::sync::OnceLock;

const W: f32 = 1400.0;
const H: f32 = 900.0;

fn data() -> &'static Path {
    static DIR: OnceLock<tempfile::TempDir> = OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        d
    })
    .path()
}

fn assembled(project: Project) -> CantusApp {
    cantus_ui::i18n::default_thread_locale(cantus_ui::i18n::Locale::En);
    let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    let (engine, _proc) = EngineHandle::manual(48_000.0);
    CantusApp::assemble(&ctx, files, Some(project), engine, None, None, None, false)
}

/// The roll on screen: the app, its context and the frame's clock.
struct Roll {
    a: CantusApp,
    ctx: egui::Context,
    time: f64,
    mods: Modifiers,
}

impl Roll {
    /// The first track's first clip opened in the roll, one frame laid out.
    fn open(project: Project) -> Roll {
        let mut a = assembled(project);
        // r46:drum-song — these hold round 45's grid, one row per stroke (a setting now;
        // the grouped grid's own tests are `drum_grouped.rs`).
        a.settings.roll.drum_by_piece = false; // r46:drum-song
        let (t, c) = first(&a);
        a.select_clip(t, c);
        a.focus_piano_roll();
        let mut r = Roll {
            a,
            ctx: support::ctx(),
            time: 0.0,
            mods: Modifiers::NONE,
        };
        r.frame(vec![]);
        r.frame(vec![]);
        r
    }

    fn ids(&self) -> (TrackId, ClipId) {
        first(&self.a)
    }

    /// One frame of the piano roll with `events`.
    fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
        self.time += 1.0 / 60.0;
        let mut ev = vec![Event::ModifiersChanged(self.mods)];
        ev.extend(events);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(W, H))),
            events: ev,
            time: Some(self.time),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let a = &mut self.a;
        let mut out = self.ctx.run_ui(input, |ui| {
            // The tab's keys run in the app's key pass, before the views (`CantusApp::frame`).
            views::tab_view::keys(a, ui.ctx());
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| views::piano_roll::show(a, ui));
        });
        out.textures_delta.clear();
        out
    }

    fn button(&mut self, at: Pos2, button: PointerButton, pressed: bool) {
        let mods = self.mods;
        self.frame(vec![Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: mods,
        }]);
    }

    fn click(&mut self, at: Pos2) {
        self.frame(vec![Event::PointerMoved(at)]);
        self.button(at, PointerButton::Primary, true);
        self.button(at, PointerButton::Primary, false);
        // Past the double-click's window, so the next click is a click of its own.
        self.time += 1.0;
        self.frame(vec![]);
    }

    /// A drag from `from` to `to` in `steps` moves, the button held.
    fn drag(&mut self, from: Pos2, to: Pos2, steps: usize) {
        self.frame(vec![Event::PointerMoved(from)]);
        self.button(from, PointerButton::Primary, true);
        for i in 1..=steps {
            let p = from + (to - from) * (i as f32 / steps as f32);
            self.frame(vec![Event::PointerMoved(p)]);
        }
        self.button(to, PointerButton::Primary, false);
        self.time += 1.0;
        self.frame(vec![]);
    }

    /// Where `pitch`'s row and `beat` were drawn last frame.
    fn at(&self, pitch: u8, beat: f32) -> Pos2 {
        self.a
            .piano_roll
            .point_of(pitch, beat)
            .unwrap_or_else(|| panic!("no row for {pitch}: {:?}", self.rows()))
    }

    fn rows(&self) -> Vec<u8> {
        self.a.piano_roll.shown_rows()
    }

    fn notes(&self) -> Vec<Note> {
        let (t, c) = self.ids();
        self.a
            .project()
            .track(t)
            .unwrap()
            .clip(c)
            .unwrap()
            .notes
            .clone()
    }
}

fn first(a: &CantusApp) -> (TrackId, ClipId) {
    let t = &a.project().tracks[0];
    (t.id, t.clips[0].id)
}

/// A Tympanum kit with a clip holding `hits` (key, beat), each a 1/8-beat hit.
fn kit(hits: &[(u8, i64)]) -> Project {
    let mut p = Project::new("Drums");
    let mut t = p.make_track("Kit");
    t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::AcousticDrums));
    let mut c = p.make_clip("Groove", Ticks::ZERO, Ticks::beats(4));
    for (k, b) in hits {
        c.notes
            .push(p.make_note(Ticks::beats(*b), Ticks(PPQ / 8), *k, 100));
    }
    t.clips.push(c);
    p.tracks.push(t);
    p
}

// ---- B-H1: the drum grid ------------------------------------------------------------------

#[test]
fn b_h1_an_empty_kit_shows_its_standard_pieces_and_keeps_them_after_the_first_note() {
    let mut r = Roll::open(kit(&[]));
    r.a.piano_roll.tool = Tool::Draw;
    let rows = r.rows();
    for k in [36u8, 38, 42, 46, 49, 51] {
        assert!(rows.contains(&k), "{k} missing from an empty kit: {rows:?}");
    }
    assert!(
        rows.len() <= 16,
        "an empty part shows the standard pieces: {rows:?}"
    );
    // The first note, drawn on the snare's row: every other row stays to draw into.
    let p = r.at(38, 0.05);
    r.click(p);
    assert_eq!(r.notes().len(), 1);
    assert_eq!(r.notes()[0].pitch, 38);
    let rows = r.rows();
    assert!(
        rows.contains(&36) && rows.contains(&42) && rows.contains(&49),
        "the grid shrank after the first note: {rows:?}"
    );
    // A second piece drawn where the screen shows it.
    let p = r.at(42, 1.05);
    r.click(p);
    assert_eq!(r.notes().len(), 2);
    assert_eq!(r.notes()[1].pitch, 42);
    // A part of four pieces shows its used rows, and + Row adds a piece to draw into.
    let p = r.at(36, 2.05);
    r.click(p);
    let p = r.at(49, 3.05);
    r.click(p);
    // fix-ui (review N3): no row vanishes at the fourth piece.
    let rows = r.rows();
    for k in [46u8, 51, 45] {
        assert!(
            rows.contains(&k),
            "a row vanished at the fourth piece: {rows:?}"
        );
    }
    // + Row adds a piece past the standard ones to draw into.
    let (t, _) = r.ids();
    let missing = views::drum_grid::missing(&r.a, t);
    let crash2 = missing
        .iter()
        .find(|m| m.key == 57)
        .expect("a second crash is offered");
    views::drum_grid::add_piece(&mut r.a, t, crash2.key);
    r.frame(vec![]);
    assert!(r.rows().contains(&57), "{:?}", r.rows());
    let p = r.at(57, 3.55);
    r.click(p);
    assert!(r.notes().iter().any(|n| n.pitch == 57));
}

#[test]
fn b_h1_no_row_moves_under_the_pointer_in_a_delete_stroke() {
    // Past the standard pieces: a second crash (57) on top, a splash (55) under it with a
    // second hit. Erasing the crash empties its row.
    let mut r = Roll::open(kit(&[(36, 0), (55, 0), (55, 1), (57, 0)]));
    let rows = r.rows();
    assert_eq!(rows.last(), Some(&57), "{rows:?}");
    assert!(rows.contains(&55));
    r.a.piano_roll.tool = Tool::Delete;
    let from = r.at(57, 0.06);
    let to = r.at(57, 1.06);
    r.drag(from, to, 8);
    let left: Vec<(u8, Ticks)> = r.notes().iter().map(|n| (n.pitch, n.start)).collect();
    assert!(
        !left.iter().any(|(k, _)| *k == 57),
        "the crash was erased: {left:?}"
    );
    assert!(
        left.contains(&(55, Ticks::beats(1))),
        "a row moved under the stroke and the splash's hit was erased: {left:?}"
    );
    // Let go, the emptied row goes; the standard pieces stay.
    let rows = r.rows();
    assert!(!rows.contains(&57) && rows.contains(&51), "{rows:?}");
}

#[test]
fn b_h1_the_arrow_keys_move_a_hit_to_the_row_drawn_above_it() {
    let mut r = Roll::open(kit(&[(36, 0), (38, 1)]));
    let rows = r.rows();
    let lane = rows.iter().position(|k| *k == 36).unwrap();
    let above = rows[lane + 1];
    let (t, c) = r.ids();
    let kick = r.notes().iter().find(|n| n.pitch == 36).unwrap().id;
    r.a.select_clip(t, c);
    r.a.selected_notes = vec![kick];
    // The arrow key's own action (the keymap's Up runs it).
    r.a.transpose_selection(1);
    let now = r.notes().iter().find(|n| n.id == kick).unwrap().pitch;
    assert_eq!(now, above, "the screen's next row is {above}: {rows:?}");
    assert_eq!(
        r.a.note_axis().len(),
        rows.len(),
        "one axis for keys and screen"
    );
}

// ---- the guitar, the piano, the violin ------------------------------------------------------

/// A plucked guitar (Exemplar told it is one), a piano (Chorda) and a violin (Arcus), each
/// with an empty two-bar clip; the guitar first.
fn band() -> Project {
    let mut p = Project::new("Band");
    let add = |p: &mut Project, name: &str, spec: InstrumentSpec| {
        let mut t = p.make_track(name);
        t.instrument = spec;
        let c = p.make_clip(name, Ticks::ZERO, Ticks::beats(8));
        t.clips.push(c);
        p.tracks.push(t);
    };
    let mut guitar = NativeSpec::new(InstrumentKind::Sampler);
    guitar.params.insert(
        cantus_core::play_profile_inst::EXEMPLAR_PROFILE_KEY.into(),
        2.0,
    );
    add(&mut p, "Guitar", InstrumentSpec::Native(guitar));
    add(
        &mut p,
        "Piano",
        InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Chorda)),
    );
    add(
        &mut p,
        "Violin",
        InstrumentSpec::Native(NativeSpec::new(InstrumentKind::BowedString)),
    );
    p
}

fn track_clip(a: &CantusApp, i: usize) -> (TrackId, ClipId) {
    let t = &a.project().tracks[i];
    (t.id, t.clips[0].id)
}

fn notes_of(a: &CantusApp, i: usize) -> Vec<Note> {
    a.project().tracks[i].clips[0].notes.clone()
}

/// Notes put straight into track `i`'s clip: (pitch, beat, beats long, techniques).
fn put(a: &mut CantusApp, i: usize, notes: &[(u8, f32, f32, Option<NoteTech>)]) -> Vec<NoteId> {
    let (t, c) = track_clip(a, i);
    let made: Vec<Note> = notes
        .iter()
        .map(|(k, b, l, q)| {
            let mut n = a.bus.new_note(
                Ticks((*b as f64 * PPQ as f64) as i64),
                Ticks((*l as f64 * PPQ as f64) as i64),
                *k,
                100,
            );
            n.tech = *q;
            n
        })
        .collect();
    let ids = made.iter().map(|n| n.id).collect();
    assert!(a.exec(Command::InsertNotes {
        track: t,
        clip: c,
        notes: made,
    }));
    ids
}

fn with_dir(mut q: NoteTech, dir: cantus_core::note_art::Bow, string: u8) -> NoteTech {
    q.dir = Some(dir);
    q.string = Some(string);
    q
}

// ---- B-H2: the brush is the profile's ---------------------------------------------------------

#[test]
fn b_h2_the_brush_stays_with_plucked_tracks_and_never_stamps_a_piano() {
    use views::piano_roll::tech as roll;
    let mut r = Roll::open(band());
    r.a.piano_roll.tool = Tool::Draw;
    let (g, _) = track_clip(&r.a, 0);
    roll::set_brush(&mut r.a, g, Some(tech::PALM_MUTE));
    r.frame(vec![]);
    let p = r.at(52, 0.05);
    r.click(p);
    assert!(notes_of(&r.a, 0)[0]
        .tech
        .is_some_and(|q| q.has(tech::PALM_MUTE)));
    // The piano: no brush, nothing stamped, whatever the guitar's brush is.
    let (pt, pc) = track_clip(&r.a, 1);
    r.a.select_clip(pt, pc);
    r.frame(vec![]);
    r.frame(vec![]);
    assert_eq!(roll::brush(&mut r.a, pt), None);
    let p = r.at(60, 0.05);
    r.click(p);
    assert_eq!(notes_of(&r.a, 1).len(), 1);
    assert_eq!(
        notes_of(&r.a, 1)[0].tech,
        None,
        "a palm mute stamped on a piano"
    );
    // The violin shows its own choice: none, until one is chosen for bowed strings.
    let (vt, vc) = track_clip(&r.a, 2);
    r.a.select_clip(vt, vc);
    r.frame(vec![]);
    assert_eq!(roll::brush(&mut r.a, vt), None);
    roll::set_brush(&mut r.a, vt, Some(tech::PIZZICATO));
    // Back on the guitar, its palm mute is still chosen.
    assert_eq!(roll::brush(&mut r.a, g), Some(tech::PALM_MUTE));
    assert_eq!(roll::brush(&mut r.a, vt), Some(tech::PIZZICATO));
}

#[test]
fn b_l5_the_brush_and_the_strum_settings_come_back_after_a_restart() {
    use views::piano_roll::tech as roll;
    let dir = tempfile::tempdir().unwrap();
    let boot = |p: Project| {
        let files = Files::read(dir.path(), Some(cantus_ui::i18n::Locale::En));
        let (engine, _proc) = EngineHandle::manual(48_000.0);
        CantusApp::assemble(
            &egui::Context::default(),
            files,
            Some(p),
            engine,
            None,
            None,
            None,
            false,
        )
    };
    let mut a = boot(band());
    let (g, _) = track_clip(&a, 0);
    roll::set_brush(&mut a, g, Some(tech::DEAD_NOTE));
    a.piano_roll.strum.accent = 0.5;
    a.piano_roll.strum.humanise = 0.0;
    a.piano_roll.strip = "DUDUDUDU".into();
    roll::store_prefs(&mut a);
    drop(a);
    let mut b = boot(band());
    let (g, _) = track_clip(&b, 0);
    assert_eq!(roll::brush(&mut b, g), Some(tech::DEAD_NOTE));
    assert_eq!(b.piano_roll.strum.accent, 0.5);
    assert_eq!(b.piano_roll.strum.humanise, 0.0);
    assert_eq!(b.piano_roll.strip, "DUDUDUDU");
}

// ---- B-H3: removing a technique -----------------------------------------------------------------

#[test]
fn b_h3_the_notes_menu_is_the_guitars_and_takes_a_technique_away_keeping_the_strum() {
    use cantus_core::note_art::Bow;
    use views::piano_roll::art::{self, Pick};
    let mut r = Roll::open(band());
    let strummed = with_dir(NoteTech::of(tech::PALM_MUTE), Bow::Up, 5);
    let ids = put(&mut r.a, 0, &[(52, 0.0, 1.0, Some(strummed))]);
    r.a.piano_roll.tool = Tool::Select;
    r.frame(vec![]);
    // A double-click on the note opens its menu: the guitar's techniques, not the bow's.
    let p = r.at(52, 0.3);
    r.frame(vec![Event::PointerMoved(p)]);
    for _ in 0..2 {
        r.button(p, PointerButton::Primary, true);
        r.button(p, PointerButton::Primary, false);
    }
    let out = r.frame(vec![]);
    let words = support::painted_text(&out.shapes);
    assert!(
        words.contains("Palm mute") && words.contains("Dead note"),
        "{words}"
    );
    assert!(words.contains("Remove techniques"), "{words}");
    assert!(
        !words.contains("Pizzicato"),
        "the bowed menu on a guitar: {words}"
    );
    // Its checked palm mute, clicked, goes; the pick's direction and the string stay.
    let (t, c) = track_clip(&r.a, 0);
    art::apply(&mut r.a, t, c, ids[0], Pick::Toggle(tech::PALM_MUTE));
    let q = notes_of(&r.a, 0)[0]
        .tech
        .expect("the direction and string stay");
    assert!(!q.has(tech::PALM_MUTE));
    assert_eq!((q.dir, q.string), (Some(Bow::Up), Some(5)));
    // A bend's amount from the menu's value, clamped to its range.
    art::apply(&mut r.a, t, c, ids[0], Pick::Toggle(tech::BEND));
    art::apply(&mut r.a, t, c, ids[0], Pick::Value(tech::BEND, 200));
    let q = notes_of(&r.a, 0)[0].tech.unwrap();
    assert_eq!(q.value_of(tech::BEND), Some(200));
    art::apply(&mut r.a, t, c, ids[0], Pick::Clear);
    let q = notes_of(&r.a, 0)[0].tech.unwrap();
    assert!(q.iter().next().is_none());
    assert_eq!((q.dir, q.string), (Some(Bow::Up), Some(5)));
}

#[test]
fn b_h3_a_lane_stroke_starting_on_a_holder_takes_the_brush_away_in_one_undo_step() {
    use views::piano_roll::tech as roll;
    let mut r = Roll::open(band());
    let pm = Some(NoteTech::of(tech::PALM_MUTE));
    put(
        &mut r.a,
        0,
        &[(52, 0.0, 0.5, pm), (52, 1.0, 0.5, pm), (55, 2.0, 0.5, None)],
    );
    let (g, _) = track_clip(&r.a, 0);
    roll::set_brush(&mut r.a, g, Some(tech::PALM_MUTE));
    r.a.piano_roll.lanes.art = true;
    r.frame(vec![]);
    r.frame(vec![]);
    let lane = r.a.piano_roll.art_lane;
    assert!(lane.width() > 0.0, "the technique lane is open");
    let x = |b: f32| r.a.piano_roll.point_of(52, b).unwrap().x;
    let (x0, x2) = (x(0.0) + 1.0, x(2.0) + 1.0);
    let y = lane.center().y;
    r.drag(pos2(x0, y), pos2(x2, y), 10);
    let n = notes_of(&r.a, 0);
    assert!(
        n.iter()
            .all(|n| !n.tech.is_some_and(|q| q.has(tech::PALM_MUTE))),
        "the stroke took the palm mute away: {:?}",
        n.iter().map(|n| n.tech).collect::<Vec<_>>()
    );
    // One undo step gives both back.
    r.a.undo();
    let n = notes_of(&r.a, 0);
    assert_eq!(n.iter().filter(|n| n.tech == pm).count(), 2);
    // A stroke starting on a note without it paints it on.
    let x55 = r.a.piano_roll.point_of(55, 2.0).unwrap().x + 1.0;
    r.drag(pos2(x55, y), pos2(x55 + 4.0, y), 2);
    assert!(notes_of(&r.a, 0)[2]
        .tech
        .is_some_and(|q| q.has(tech::PALM_MUTE)));
}

// ---- B-M1, A-L4: paste and move report ----------------------------------------------------------

#[test]
fn b_m1_a_clip_moved_onto_a_piano_keeps_nothing_it_cannot_play_and_says_so() {
    use cantus_ui::views::arrangement::ClipDragResult;
    let mut r = Roll::open(band());
    put(
        &mut r.a,
        0,
        &[(52, 0.0, 1.0, Some(NoteTech::of(tech::DEAD_NOTE)))],
    );
    let (g, gc) = track_clip(&r.a, 0);
    r.a.focus_arrangement();
    r.a.select_clip(g, gc);
    r.a.commit_clip_drag(
        (g, gc),
        ClipDragResult::Move {
            delta: Ticks::ZERO,
            rows: 1,
            copy: false,
        },
    );
    let piano = &r.a.project().tracks[1];
    let moved = piano.clip(gc).expect("moved to the piano");
    assert_eq!(moved.notes[0].tech, None, "a dead note left on a piano");
    let report = r.a.piano_roll.paste_report.as_ref().expect("the card");
    assert!(report.body.contains("Dead note"), "{}", report.body);
    // The card is in the window's stack.
    let ctx = support::ctx();
    ctx.run_ui(egui::RawInput::default(), |_| {})
        .textures_delta
        .clear();
    assert!(!views::audio_notice::card_rects(&r.a, &ctx).is_empty());
    // One undo step: back on the guitar with its dead note.
    r.a.undo();
    let back = r.a.project().tracks[0].clip(gc).unwrap();
    assert_eq!(back.notes[0].tech, Some(NoteTech::of(tech::DEAD_NOTE)));
}

#[test]
fn b_m1_a_clip_pasted_onto_a_piano_in_the_arrangement_says_what_it_left() {
    use cantus_ui::keymap::Action;
    let mut r = Roll::open(band());
    put(
        &mut r.a,
        0,
        &[(52, 0.0, 1.0, Some(NoteTech::of(tech::PALM_MUTE)))],
    );
    let (g, gc) = track_clip(&r.a, 0);
    r.a.focus_arrangement();
    r.a.select_clip(g, gc);
    r.a.run_action(Action::Copy);
    let (p, _) = track_clip(&r.a, 1);
    r.a.select_track(p);
    r.a.focus_arrangement();
    // Past the piano's own clip, where the lane is free.
    r.a.seek(Ticks::beats(16));
    // The paste as the menu's lands once the system clipboard answers (no window here):
    // what the app copied.
    r.a.paste_now();
    let piano = &r.a.project().tracks[1];
    let pasted = piano
        .clips
        .iter()
        .find(|c| !c.notes.is_empty())
        .unwrap_or_else(|| {
            panic!(
                "pasted: {:?}",
                r.a.project()
                    .tracks
                    .iter()
                    .map(|t| t.clips.len())
                    .collect::<Vec<_>>()
            )
        });
    assert_eq!(pasted.notes[0].tech, None);
    let report = r.a.piano_roll.paste_report.as_ref().expect("the card");
    assert!(report.body.contains("Palm mute"), "{}", report.body);
}

// ---- B-M3, B-M4: the strum ------------------------------------------------------------------------

const E_CHORD: [u8; 6] = [40, 47, 52, 56, 59, 64];

#[test]
fn b_m3_strumming_two_chords_strums_each_on_its_own() {
    use cantus_core::note_art::Bow;
    use views::piano_roll::tech as roll;
    let mut r = Roll::open(band());
    let mut spec: Vec<(u8, f32, f32, Option<NoteTech>)> = Vec::new();
    for b in [0.0f32, 2.0] {
        spec.extend(E_CHORD.iter().map(|k| (*k, b, 2.0, None)));
    }
    let ids = put(&mut r.a, 0, &spec);
    let (t, c) = track_clip(&r.a, 0);
    r.a.select_clip(t, c);
    r.a.selected_notes = ids;
    assert!(roll::apply_strum(&mut r.a, t, c, Bow::Down));
    let n = notes_of(&r.a, 0);
    for (b, chord) in [(0i64, &n[..6]), (2, &n[6..])] {
        let first = chord.iter().map(|n| n.start).min().unwrap();
        assert_eq!(first, Ticks::beats(b), "each chord starts on its own beat");
        let low = chord.iter().find(|n| n.pitch == 40).unwrap();
        assert_eq!(low.start, Ticks::beats(b), "down: the low string first");
        assert!(chord
            .iter()
            .all(|n| n.tech.is_some_and(|q| q.dir == Some(Bow::Down))));
    }
    assert_eq!(roll::chords(&n).len(), 2, "two chords, still");
}

/// B-M4: a strum line drawn up over a chord strums it down, drawn down strums it up — at
/// the interface's `zoom`.
///
/// Round 51 (r51/window): the gesture is the user's, aimed at what is on screen. The roll's
/// board look (16-pt rows, the velocity lane under the grid) left the chord's low note, 47,
/// below the grid's foot at the old fixed scroll: the press at its row landed on the velocity
/// lane, which took the drag, and nothing was strummed. The chord is brought into view as
/// opening a clip does (`fit_clip`), and the line runs from the low note's body to the high
/// note's, both asserted inside the grid.
fn strum_line_over_a_chord_at(zoom: f32) {
    use cantus_core::note_art::Bow;
    let mut r = Roll::open(band());
    if zoom != 1.0 {
        let ctx = r.ctx.clone();
        r.a.apply_ui_scale(&ctx, zoom);
        r.frame(vec![]);
    }
    let spec: Vec<_> = [47u8, 52, 56, 59]
        .iter()
        .map(|k| (*k, 1.0f32, 1.0f32, None))
        .collect();
    put(&mut r.a, 0, &spec);
    let (t, c) = track_clip(&r.a, 0);
    views::piano_roll::fit_clip(&mut r.a, t, c);
    r.frame(vec![]);
    r.frame(vec![]);
    r.a.piano_roll.strum_line = true;
    // Drawn from the lowest note's body up to the highest's, leaning a little across time.
    let from = r.at(47, 1.05);
    let to = r.at(59, 1.12);
    let grid = r.a.piano_roll.grid_rect;
    assert!(
        grid.contains(from) && grid.contains(to),
        "at {zoom}: the line's ends {from:?} {to:?} are on the notes in the grid {grid:?}"
    );
    r.drag(from, to, 6);
    let n = notes_of(&r.a, 0);
    let low = n.iter().find(|n| n.pitch == 47).unwrap();
    let high = n.iter().find(|n| n.pitch == 59).unwrap();
    assert!(
        low.start < high.start,
        "at {zoom}: the low string first: a down strum"
    );
    assert!(n
        .iter()
        .all(|n| n.tech.is_some_and(|q| q.dir == Some(Bow::Down))));
    assert!(!r.a.piano_roll.strum_line, "the line is used once");
    // Drawn down: an up strum.
    r.a.undo();
    r.a.piano_roll.strum_line = true;
    let (a, b) = (r.at(59, 1.05), r.at(47, 1.05));
    r.drag(a, b, 6);
    let n = notes_of(&r.a, 0);
    let low = n.iter().find(|n| n.pitch == 47).unwrap();
    let high = n.iter().find(|n| n.pitch == 59).unwrap();
    assert!(
        high.start < low.start,
        "at {zoom}: the high string first: an up strum"
    );
    assert!(n
        .iter()
        .all(|n| n.tech.is_some_and(|q| q.dir == Some(Bow::Up))));
}

#[test]
fn b_m4_a_line_drawn_up_over_a_chord_strums_it_down() {
    strum_line_over_a_chord_at(1.0);
}

/// The same at 150 %.
#[test]
fn b_m4_a_line_over_a_chord_strums_at_150_percent() {
    strum_line_over_a_chord_at(1.5);
}

#[test]
fn b_m4_the_live_zones_keys_are_named_for_the_keyboards_grey_band() {
    use cantus_core::notation::{LiveKey, LiveTech};
    let mut r = Roll::open(band());
    let (t, _) = track_clip(&r.a, 0);
    let mut st = r.a.project().track(t).unwrap().score.clone();
    st.live = Some(LiveTech {
        keys: vec![
            LiveKey {
                key: 24,
                tech: None,
            },
            LiveKey {
                key: 25,
                tech: Some("palm_mute".into()),
            },
            LiveKey {
                key: 26,
                tech: Some("dead_note".into()),
            },
        ],
        pedal: None,
    });
    r.a.set_track_score(t, st);
    r.frame(vec![]);
    assert_eq!(
        views::piano_roll::tech::hidden_keys(&r.a, t),
        vec![(24, 26)]
    );
}

// ---- B-M5, B-L1: the held keys ---------------------------------------------------------------------

/// One frame of the whole window (`CantusApp::frame`, as the real one runs).
fn window(a: &mut CantusApp, ctx: &egui::Context, time: &mut f64, events: Vec<Event>) {
    *time += 1.0 / 60.0;
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(W, H))),
        events,
        time: Some(*time),
        predicted_dt: 1.0 / 60.0,
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| a.frame(ui));
    out.textures_delta.clear();
}

fn key(k: egui::Key, pressed: bool) -> Event {
    Event::Key {
        key: k,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn b_m5_x_held_over_a_guitars_roll_is_a_dead_note_not_an_octave() {
    let mut a = assembled(band());
    let (t, c) = track_clip(&a, 0);
    a.select_clip(t, c);
    a.show_pane(views::workspace::Pane::PianoRoll);
    a.focus_piano_roll();
    a.piano_roll.tool = Tool::Draw;
    a.keyboard_piano = true;
    let ctx = support::ctx();
    let mut time = 0.0;
    for _ in 0..3 {
        window(&mut a, &ctx, &mut time, vec![]);
    }
    let grid = a.piano_roll.grid_rect;
    assert!(grid.width() > 100.0, "the roll is on screen: {grid:?}");
    let octave = a.keyboard.octave;
    let over = grid.center();
    window(&mut a, &ctx, &mut time, vec![Event::PointerMoved(over)]);
    window(&mut a, &ctx, &mut time, vec![key(egui::Key::X, true)]);
    window(&mut a, &ctx, &mut time, vec![key(egui::Key::X, false)]);
    assert_eq!(
        a.keyboard.octave, octave,
        "X over the roll raised the octave"
    );
    // Away from the grid, X is the typing keyboard's again.
    window(
        &mut a,
        &ctx,
        &mut time,
        vec![Event::PointerMoved(pos2(4.0, 4.0))],
    );
    window(&mut a, &ctx, &mut time, vec![key(egui::Key::X, true)]);
    window(&mut a, &ctx, &mut time, vec![key(egui::Key::X, false)]);
    assert_eq!(a.keyboard.octave, octave + 1);
}

#[test]
fn b_l1_a_closed_roll_never_keeps_the_mixers_m() {
    use cantus_ui::keymap::Action;
    use views::piano_roll::tech as roll;
    let mut r = Roll::open(band());
    r.a.piano_roll.tool = Tool::Draw;
    let over = r.a.piano_roll.grid_rect.center();
    r.frame(vec![Event::PointerMoved(over)]);
    assert!(
        roll::takes(&r.a, &r.ctx, Action::ToggleStripMute),
        "open: M is a palm mute"
    );
    // The roll closes: frames without it, the pointer where its grid was.
    for _ in 0..3 {
        r.time += 1.0 / 60.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(W, H))),
            events: vec![Event::PointerMoved(over)],
            time: Some(r.time),
            ..Default::default()
        };
        let _ = r.ctx.run_ui(input, |_| {});
    }
    assert!(
        !roll::takes(&r.a, &r.ctx, Action::ToggleStripMute),
        "a closed roll kept the mixer's M"
    );
}

// ---- B-L2, B-L6, B-M2: the tab ------------------------------------------------------------------------

#[test]
fn b_l2_a_lone_digit_in_the_tab_is_written_when_its_wait_ends_without_a_move() {
    use views::tab_view;
    let mut r = Roll::open(band());
    r.frame(vec![]);
    r.frame(vec![]);
    let body = r.a.roll_views.body;
    assert!(body.width() > 0.0, "the guitar's tab lane is open");
    let g = tab_view::geo(&r.a, body, 6);
    let at = pos2(g.x(Ticks::beats(1)) + 3.0, g.y(2));
    r.click(at);
    assert!(r.a.roll_views.focused);
    // The tab's keys run in the app's key pass, before the views (as `CantusApp::frame`).
    let digit = |r: &mut Roll, k: egui::Key| {
        r.time += 1.0 / 60.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(W, H))),
            events: vec![key(k, true), key(k, false)],
            time: Some(r.time),
            ..Default::default()
        };
        let a = &mut r.a;
        let mut out = r.ctx.run_ui(input, |ui| {
            tab_view::keys(a, ui.ctx());
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| views::piano_roll::show(a, ui));
        });
        out.textures_delta.clear();
        out
    };
    let out = digit(&mut r, egui::Key::Num1);
    assert!(notes_of(&r.a, 0).is_empty(), "a 1 waits for a second digit");
    let wait = out
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .map(|v| v.repaint_delay)
        .unwrap();
    assert!(
        wait <= std::time::Duration::from_secs(1),
        "nothing asked for the frame the wait ends in: {wait:?}"
    );
    // That frame, with no input: the note is there, fret 1 of the second string.
    r.time += 0.9;
    r.frame(vec![]);
    let n = notes_of(&r.a, 0);
    assert_eq!(n.len(), 1, "the lone digit was written");
    assert_eq!(n[0].pitch, 59 + 1);
    // Two digits quickly: the 12th fret, one note.
    r.click(pos2(g.x(Ticks::beats(2)) + 3.0, g.y(1)));
    digit(&mut r, egui::Key::Num1);
    digit(&mut r, egui::Key::Num2);
    let n = notes_of(&r.a, 0);
    assert_eq!(n.len(), 2);
    assert_eq!(n[1].pitch, 64 + 12);
}

#[test]
fn b_l6_tab_numbers_never_overlap_zoomed_out() {
    use views::tab_view;
    let mut r = Roll::open(band());
    let spec: Vec<_> = (0..32)
        .map(|i| (57u8 + (i % 3) as u8, i as f32 * 0.25, 0.25, None))
        .collect();
    put(&mut r.a, 0, &spec);
    r.a.piano_roll.px_per_beat = 12.0;
    r.frame(vec![]);
    r.frame(vec![]);
    let s = cantus_ui::kit::Style::current();
    let tuning = tab_view::tuning_of(&r.a, r.ids().0).unwrap();
    let (t, c) = r.ids();
    let clip = r.a.project().track(t).unwrap().clip(c).unwrap().clone();
    let cells = tab_view::cells(&tuning, &clip);
    let g = tab_view::geo(&r.a, r.a.roll_views.body, tuning.strings());
    let shown = tab_view::numbered(&g, &cells, &|_| false, &s);
    let boxes: Vec<_> = cells
        .iter()
        .zip(&shown)
        .filter(|(_, s)| **s)
        .map(|(c, _)| (c.string, tab_view::cell_box(&g, c, &s)))
        .collect();
    for (i, (sa, a)) in boxes.iter().enumerate() {
        for (sb, b) in &boxes[i + 1..] {
            assert!(
                sa != sb || !a.intersects(*b),
                "two numbers overlap on string {sa}: {a:?} {b:?}"
            );
        }
    }
    assert!(shown.iter().any(|s| *s) && shown.iter().any(|s| !*s));
}

#[test]
fn b_m2_gravis_string_bass_offers_the_tab_its_808_does_not() {
    let mut p = Project::new("Bass");
    for mode in [2.0f32, 0.0] {
        let mut t = p.make_track("Gravis");
        let mut n = NativeSpec::new(InstrumentKind::Bass);
        n.params.insert("engine".into(), mode);
        t.instrument = InstrumentSpec::Native(n);
        let c = p.make_clip("Line", Ticks::ZERO, Ticks::beats(4));
        t.clips.push(c);
        p.tracks.push(t);
    }
    let a = assembled(p);
    let (string, e808) = (a.project().tracks[0].id, a.project().tracks[1].id);
    let tu = views::tab_view::tuning_of(&a, string).expect("a fretted bass offers the tab");
    assert_eq!(tu.strings(), 4);
    assert!(views::tab_view::tuning_of(&a, e808).is_none());
}

// ---- A-H2, B-L3: live techniques ------------------------------------------------------------------------

fn zone() -> cantus_core::notation::LiveTech {
    use cantus_core::notation::{LiveKey, LiveTech};
    LiveTech {
        keys: vec![
            LiveKey {
                key: 24,
                tech: None,
            },
            LiveKey {
                key: 25,
                tech: Some("palm_mute".into()),
            },
        ],
        pedal: None,
    }
}

#[test]
fn a_h2_a_latch_chosen_before_record_is_what_the_take_carries() {
    let mut a = assembled(band());
    let (t, c) = track_clip(&a, 0);
    a.select_clip(t, c);
    let mut st = a.project().track(t).unwrap().score.clone();
    st.live = Some(zone());
    a.set_track_score(t, st);
    // The player pressed the palm-mute key before record: the engine latched it and said so.
    a.roll_views.live.sync(t, tech::PALM_MUTE, false);
    a.toggle_arm(t, true);
    a.start_recording();
    assert!(a.is_recording());
    let ev = |tick: i64, pitch: u8, vel: u8| cantus_engine::NoteInput {
        track: t,
        tick: Ticks(tick),
        pitch,
        velocity: vel,
        release: 0,
    };
    a.ingest_note_inputs(vec![ev(960, 50, 100), ev(1400, 50, 0)]);
    a.stop_recording();
    let notes: Vec<Note> = a.project().tracks[0]
        .clips
        .iter()
        .flat_map(|c| c.notes.clone())
        .collect();
    let rec = notes.iter().find(|n| n.pitch == 50).expect("recorded");
    assert_eq!(rec.tech, Some(NoteTech::of(tech::PALM_MUTE)));
}

#[test]
fn b_l3_live_techniques_stay_on_the_track_whose_zone_chose_them() {
    let mut a = assembled(band());
    let (g, gc) = track_clip(&a, 0);
    let (v, _) = track_clip(&a, 2);
    a.select_clip(g, gc);
    let mut st = a.project().track(g).unwrap().score.clone();
    st.live = Some(zone());
    a.set_track_score(g, st);
    a.toggle_arm(g, true);
    a.toggle_arm(v, false);
    assert!(a.project().track(v).unwrap().armed && a.project().track(g).unwrap().armed);
    a.start_recording();
    let ev = |tick: i64, pitch: u8, vel: u8| cantus_engine::NoteInput {
        track: g,
        tick: Ticks(tick),
        pitch,
        velocity: vel,
        release: 0,
    };
    a.ingest_note_inputs(vec![
        ev(900, 25, 100),
        ev(910, 25, 0),
        ev(960, 50, 100),
        ev(1400, 50, 0),
    ]);
    a.stop_recording();
    let rec = |i: usize| {
        a.project().tracks[i]
            .clips
            .iter()
            .flat_map(|c| c.notes.iter())
            .find(|n| n.pitch == 50)
            .cloned()
            .expect("recorded on each armed track")
    };
    assert_eq!(rec(0).tech, Some(NoteTech::of(tech::PALM_MUTE)));
    assert_eq!(rec(2).tech, None, "the violin took the guitar's palm mute");
}

// ---- B-L5: each track's tab lane ------------------------------------------------------------------------

#[test]
fn b_l5_each_track_keeps_its_own_tab_lane_with_the_song() {
    use views::tab_view;
    let mut p = band();
    // A second guitar.
    let mut t2 = p.tracks[0].clone();
    t2.id = TrackId(9_001);
    t2.name = "Guitar 2".into();
    t2.clips[0].id = ClipId(9_002);
    p.tracks.push(t2);
    let mut a = assembled(p);
    let (g1, g2) = (a.project().tracks[0].id, a.project().tracks[3].id);
    assert!(tab_view::is_open(&a, g1) && tab_view::is_open(&a, g2));
    let mut st = a.project().track(g1).unwrap().score.clone();
    st.tab_open = Some(false);
    a.set_track_score(g1, st);
    assert!(!tab_view::is_open(&a, g1));
    assert!(
        tab_view::is_open(&a, g2),
        "one switch closed every track's lane"
    );
    // Kept with the song.
    let file = cantus_project::format::ProjectFile::wrap(a.project().clone(), "test").unwrap();
    let back = cantus_project::format::parse(&file.to_json().unwrap(), true).unwrap();
    assert_eq!(back.file.project.tracks[0].score.tab_open, Some(false));
}

/// fix-ui (review B-M2, with `fix-engine`'s named string): a note on Gravis's String engine,
/// moved to the next string in the tab lane (its number clicked, `Alt+↓` — the tab's own
/// keys), sounds from that string: Gravis reports it through the real engine.
#[test]
fn b_m2_a_note_restrung_in_the_tab_sounds_from_that_string_on_gravis() {
    use cantus_engine::inst::bass::tel;
    use views::tab_view;
    let mut p = Project::new("Bass");
    let mut t = p.make_track("Gravis");
    let mut n = NativeSpec::new(InstrumentKind::Bass);
    n.params.insert("engine".into(), 2.0);
    t.instrument = InstrumentSpec::Native(n);
    let mut c = p.make_clip("Line", Ticks::ZERO, Ticks::beats(4));
    // D2: Gravis's own fingering plays it on the open D string.
    c.notes
        .push(p.make_note(Ticks::ZERO, Ticks::beats(1), 38, 100));
    t.clips.push(c);
    p.tracks.push(t);
    let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
    let (engine, mut proc_) = EngineHandle::manual(48_000.0);
    let a = CantusApp::assemble(
        &egui::Context::default(),
        files,
        Some(p),
        engine,
        None,
        None,
        None,
        false,
    );
    let mut r = Roll {
        a,
        ctx: support::ctx(),
        time: 0.0,
        mods: Modifiers::NONE,
    };
    let (track, clip) = r.ids();
    r.a.select_clip(track, clip);
    r.a.focus_piano_roll();
    r.frame(vec![]);
    r.frame(vec![]);
    // The note's number in the tab, clicked; then Alt+↓: the next string down (A).
    let tuning = tab_view::tuning_of(&r.a, track).expect("the bass's tab");
    let body = r.a.roll_views.body;
    assert!(body.width() > 0.0, "the tab lane is open");
    let g = tab_view::geo(&r.a, body, tuning.strings());
    let cl =
        r.a.project()
            .track(track)
            .unwrap()
            .clip(clip)
            .unwrap()
            .clone();
    let cells = tab_view::cells(&tuning, &cl);
    let s = cantus_ui::kit::Style::current();
    let at = tab_view::cell_box(&g, &cells[0], &s).center();
    assert_eq!(
        cells[0].string, 2,
        "the D string by the lowest-position rule"
    );
    r.click(at);
    r.mods = Modifiers::ALT;
    r.frame(vec![Event::Key {
        key: egui::Key::ArrowDown,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::ALT,
    }]);
    r.mods = Modifiers::NONE;
    r.frame(vec![]);
    let note = r.notes()[0].clone();
    assert_eq!(note.pitch, 38, "the same pitch");
    assert_eq!(note.tech.and_then(|q| q.string), Some(3), "on the A string");
    // Heard: Gravis sounds it from the A string (its telemetry counts the lowest as 0).
    r.a.sync_engine();
    r.a.engine.set_instrument_probe(Some(track));
    let mut buf = vec![0f32; 512 * 2];
    for _ in 0..4 {
        proc_.process(&mut buf, 2);
        r.a.engine.poll();
    }
    r.a.seek(Ticks::ZERO);
    r.a.toggle_play();
    r.a.sync_engine();
    for _ in 0..24 {
        proc_.process(&mut buf, 2);
        r.a.engine.poll();
    }
    assert_eq!(
        r.a.engine.meters().inst[tel::STRING],
        1.0,
        "the A string sounds"
    );
}

// ---- review 2: N4, N5, W1 -----------------------------------------------------------------------------

fn alt_copy_in_place(r: &mut Roll, beats: i64) -> ClipId {
    use cantus_ui::views::arrangement::ClipDragResult;
    let (g, gc) = track_clip(&r.a, 0);
    r.a.focus_arrangement();
    r.a.select_clip(g, gc);
    r.a.settings.link_copies = true;
    r.a.commit_clip_drag(
        (g, gc),
        ClipDragResult::Move {
            delta: Ticks::beats(beats),
            rows: 0,
            copy: true,
        },
    );
    let clips = &r.a.project().tracks[0].clips;
    assert_eq!(clips.len(), 2, "a linked copy beside it");
    clips.iter().find(|c| c.id != gc).unwrap().id
}

#[test]
fn n5_w1_a_linked_copy_moved_to_a_piano_leaves_no_group_of_one_and_says_moved() {
    use cantus_ui::views::arrangement::ClipDragResult;
    let mut r = Roll::open(band());
    put(
        &mut r.a,
        0,
        &[(52, 0.0, 1.0, Some(NoteTech::of(tech::DEAD_NOTE)))],
    );
    let copy = alt_copy_in_place(&mut r, 16);
    let (g, gc) = track_clip(&r.a, 0);
    let link = r.a.project().tracks[0].clip(gc).unwrap().link;
    assert!(link.is_some(), "linked");
    r.a.select_clip(g, copy);
    r.a.commit_clip_drag(
        (g, copy),
        ClipDragResult::Move {
            delta: Ticks::ZERO,
            rows: 1,
            copy: false,
        },
    );
    let moved = r.a.project().tracks[1].clip(copy).expect("on the piano");
    assert_eq!(moved.link, None);
    assert_eq!(moved.notes[0].tech, None);
    assert_eq!(
        r.a.project().tracks[0].clip(gc).unwrap().link,
        None,
        "the source was left in a group of one"
    );
    let card = r.a.piano_roll.paste_report.as_ref().expect("the card");
    assert_eq!(card.title, "Moved without some techniques");
    assert!(card.body.contains("unlinked"), "{}", card.body);
    // One undo step: both linked again, the copy back on the guitar.
    r.a.undo();
    let p = r.a.project();
    assert_eq!(p.tracks[0].clip(gc).unwrap().link, link);
    assert_eq!(p.tracks[0].clip(copy).unwrap().link, link);
}

#[test]
fn n4_a_refused_move_reports_nothing() {
    use cantus_ui::views::arrangement::ClipDragResult;
    let mut p = band();
    p.tracks[1].frozen = Some(cantus_core::freeze::Frozen {
        content: "0".repeat(64),
    });
    let mut r = Roll::open(p);
    put(
        &mut r.a,
        0,
        &[(52, 0.0, 1.0, Some(NoteTech::of(tech::DEAD_NOTE)))],
    );
    let (g, gc) = track_clip(&r.a, 0);
    r.a.focus_arrangement();
    r.a.select_clip(g, gc);
    r.a.piano_roll.paste_report = None;
    r.a.commit_clip_drag(
        (g, gc),
        ClipDragResult::Move {
            delta: Ticks::ZERO,
            rows: 1,
            copy: false,
        },
    );
    assert!(
        r.a.project().tracks[0].clip(gc).is_some(),
        "the frozen piano refused the clip"
    );
    assert!(
        r.a.piano_roll.paste_report.is_none(),
        "a card for a move that never happened"
    );
}

// ---- review 2: N1, N2, N6, N7, N8, D1, D2 -------------------------------------------------------------

/// A hosted library with its own named techniques (`user:N`) in its map.
fn hosted(p: &mut Project, name: &str, id: &str, own: &[(u16, &str)]) -> TrackId {
    use cantus_core::play_profile_map::{OwnTech, TechMap, TechMapEntry, TechOut};
    let mut t = p.make_track(name);
    t.instrument = InstrumentSpec::External(cantus_core::ExternalPlugin::new(
        cantus_core::PluginFormat::Clap,
        id,
        name,
    ));
    t.tech_map = Some(Box::new(TechMap {
        own: own
            .iter()
            .map(|(n, s)| OwnTech {
                n: *n,
                name: s.to_string(),
                group: 0,
            })
            .collect(),
        entries: own
            .iter()
            .enumerate()
            .map(|(i, (n, _))| TechMapEntry {
                tech: TechId::user(*n),
                out: vec![TechOut::Key {
                    key: 24 + i as u8,
                    velocity: 100,
                }],
            })
            .collect(),
        ..Default::default()
    }));
    let c = p.make_clip(name, Ticks::ZERO, Ticks::beats(8));
    t.clips.push(c);
    let id = t.id;
    p.tracks.push(t);
    id
}

use cantus_core::play_profile::TechId;

#[test]
fn n2_own_techniques_move_by_name_and_the_brush_is_each_librarys() {
    use cantus_ui::views::arrangement::ClipDragResult;
    use views::piano_roll::tech as roll;
    let mut p = Project::new("Libraries");
    // Library A: 1 = Flautando, 2 = Harmonics. Library B: 1 = Harmonics, 5 = Trill.
    let a = hosted(
        &mut p,
        "Lib A",
        "org.example.a",
        &[(1, "Flautando"), (2, "Harmonics")],
    );
    let b = hosted(
        &mut p,
        "Lib B",
        "org.example.b",
        &[(1, "Harmonics"), (5, "Trill")],
    );
    let mut r = Roll::open(p);
    let ids = put(
        &mut r.a,
        0,
        &[
            (60, 0.0, 1.0, Some(NoteTech::of(TechId::user(2)))),
            (62, 1.0, 1.0, Some(NoteTech::of(TechId::user(1)))),
        ],
    );
    let (_, ac) = track_clip(&r.a, 0);
    r.a.focus_arrangement();
    r.a.select_clip(a, ac);
    r.a.commit_clip_drag(
        (a, ac),
        ClipDragResult::Move {
            delta: Ticks::ZERO,
            rows: 1,
            copy: false,
        },
    );
    let moved =
        r.a.project()
            .track(b)
            .unwrap()
            .clip(ac)
            .expect("moved to B");
    let tech_of = |id| moved.note(id).unwrap().tech;
    assert_eq!(
        tech_of(ids[0]),
        Some(NoteTech::of(TechId::user(1))),
        "A's Harmonics is B's user:1"
    );
    assert_eq!(tech_of(ids[1]), None, "B has no Flautando: left out");
    let card = r.a.piano_roll.paste_report.as_ref().expect("the card");
    assert!(card.body.contains("Flautando"), "{}", card.body);
    // The brush is each library's own.
    roll::set_brush(&mut r.a, a, Some(TechId::user(2)));
    assert_eq!(roll::brush(&mut r.a, b), None, "A's brush reached B");
    assert_eq!(roll::brush(&mut r.a, a), Some(TechId::user(2)));
}

#[test]
fn n1_a_learn_lets_go_when_the_roll_is_hidden_and_the_note_plays() {
    use views::piano_roll::map;
    let mut p = Project::new("Lib");
    let t = hosted(&mut p, "Lib", "org.example.a", &[(1, "Harmonics")]);
    let ctx = support::ctx();
    let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
    let (engine, _proc) = EngineHandle::manual(48_000.0);
    let mut a = CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false);
    let c = a.project().tracks[0].clips[0].id;
    a.select_clip(t, c);
    a.show_pane(views::workspace::Pane::PianoRoll);
    a.focus_piano_roll();
    let mut time = 0.0;
    for _ in 0..3 {
        window(&mut a, &ctx, &mut time, vec![]);
    }
    map::open(&mut a, t);
    map::arm(&mut a, map::Row::Entry(0));
    window(&mut a, &ctx, &mut time, vec![]);
    let before = a.project().track(t).unwrap().tech_map.clone();
    // The roll goes; a while later a note is played.
    a.toggle_pane(views::workspace::Pane::PianoRoll);
    for _ in 0..3 {
        window(&mut a, &ctx, &mut time, vec![]);
    }
    let note = cantus_engine::midi::Heard {
        port: 0,
        event: cantus_engine::MidiEvent::note_on(60, 100),
        at: std::time::Instant::now(),
    };
    assert!(
        !map::heard(&mut a, &note),
        "a hidden map's learn took the note"
    );
    assert_eq!(
        a.project().track(t).unwrap().tech_map,
        before,
        "the map changed"
    );
    assert!(
        a.piano_roll
            .map_edit
            .as_ref()
            .is_none_or(|e| e.learn.is_none()),
        "the learn let go"
    );
}

#[test]
fn n6_the_tab_lane_is_view_state_no_undo_step_and_saved_with_the_song() {
    use views::tab_view;
    let mut a = assembled(band());
    let (g, _) = track_clip(&a, 0);
    let steps = a.bus.current_step();
    let rev = a.bus.revision();
    tab_view::set_open(&mut a, g, false);
    assert!(!tab_view::is_open(&a, g));
    assert_eq!(a.bus.current_step(), steps, "an undo step for a view");
    assert_eq!(a.bus.revision(), rev, "the song marked changed for a view");
    let mut saved = a.project().clone();
    tab_view::as_saved(&a, &mut saved);
    assert_eq!(saved.tracks[0].score.tab_open, Some(false));
}

#[test]
fn n7_a_dot_answers_clicks_only_on_the_dot() {
    use views::tab_view;
    let mut r = Roll::open(band());
    let spec: Vec<_> = (0..32)
        .map(|i| (57u8 + (i % 3) as u8, i as f32 * 0.25, 0.25, None))
        .collect();
    put(&mut r.a, 0, &spec);
    r.a.piano_roll.px_per_beat = 12.0;
    r.frame(vec![]);
    r.frame(vec![]);
    let s = cantus_ui::kit::Style::current();
    let (t, c) = r.ids();
    let tuning = tab_view::tuning_of(&r.a, t).unwrap();
    let clip = r.a.project().track(t).unwrap().clip(c).unwrap().clone();
    let cells = tab_view::cells(&tuning, &clip);
    let g = tab_view::geo(&r.a, r.a.roll_views.body, tuning.strings());
    let shown = tab_view::numbered(&g, &cells, &|_| false, &s);
    let i = shown.iter().position(|s| !*s).expect("a dot");
    let full = tab_view::cell_box(&g, &cells[i], &s);
    let dot = tab_view::hit_box(&g, &cells[i], false, &s);
    assert!(dot.area() < full.area() * 0.8, "{dot:?} vs {full:?}");
    // A point of the full box away from the dot is not this cell.
    let far = egui::pos2(full.right() - 1.0, full.center().y);
    if !dot.contains(far) {
        assert_ne!(tab_view::hit(&g, &cells, far, &|_| false, &s), Some(i));
    }
}

#[test]
fn n8_an_armed_strum_line_lets_go_on_a_track_that_does_not_strum() {
    let mut r = Roll::open(band());
    r.a.piano_roll.strum_line = true;
    let (pt, pc) = track_clip(&r.a, 1);
    r.a.select_clip(pt, pc);
    r.frame(vec![]);
    r.a.piano_roll.tool = Tool::Draw;
    let p = r.at(60, 0.05);
    r.click(p);
    assert!(!r.a.piano_roll.strum_line, "still armed on a piano");
    assert_eq!(notes_of(&r.a, 1).len(), 1, "the grid draws again");
}

#[test]
fn d1_d2_every_drum_row_name_fits_and_says_its_stroke() {
    let r = Roll::open(kit(&[]));
    let s = cantus_ui::kit::Style::current();
    let (t, c) = r.ids();
    let track = r.a.project().track(t).unwrap().clone();
    let axis = views::piano_roll::Axis::build_for(&track, track.clip(c).unwrap(), &[]);
    let w = views::piano_roll::pad_keys_width(&r.ctx, &axis, &s);
    for l in 0..axis.len() {
        let name = axis.name(l);
        let need = cantus_ui::kit::text::measure(
            &r.ctx,
            &cantus_ui::kit::text::Text::new(&name, cantus_ui::kit::text::Role::Label, s.t.text),
            s.tk(),
        )
        .x / s.k;
        assert!(need + 12.0 <= w, "«{name}» is cut: {need} in {w}");
        if name.starts_with("Floor") || name.starts_with("Base") {
            assert!(name.contains(" · "), "«{name}» does not say its stroke");
        }
    }
}

// ---- review 2: T1 — the map editor and the brush field through the whole window ---------------------

/// The window, its context and its clock: `CantusApp::frame` as the real one runs it, the
/// kit's painters registering what they drew (`kit::inspect`), and the words painted.
struct Win {
    a: CantusApp,
    ctx: egui::Context,
    time: f64,
    last: Vec<egui::epaint::ClippedShape>,
}

impl Win {
    fn frame(&mut self, events: Vec<Event>) {
        self.time += 1.0 / 60.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(2200.0, 1200.0),
            )),
            events,
            time: Some(self.time),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let a = &mut self.a;
        let mut out = self.ctx.run_ui(input, |ui| a.frame(ui));
        out.textures_delta.clear();
        self.last = out.shapes;
    }

    fn click(&mut self, at: Pos2) {
        self.frame(vec![Event::PointerMoved(at)]);
        for pressed in [true, false] {
            self.frame(vec![Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
        self.time += 1.0;
        self.frame(vec![]);
        self.frame(vec![]);
    }

    /// Where the words `w` were painted last frame (the last of several: a popup's on top).
    fn words(&self, w: &str) -> Option<egui::Rect> {
        fn walk(s: &egui::Shape, w: &str, out: &mut Option<egui::Rect>) {
            match s {
                egui::Shape::Text(t) if t.galley.text() == w => {
                    *out = Some(egui::Rect::from_min_size(t.pos, t.galley.size()))
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, w, out)),
                _ => {}
            }
        }
        let mut out = None;
        for s in &self.last {
            walk(&s.shape, w, &mut out);
        }
        out
    }

    fn click_words(&mut self, w: &str) {
        let r = self.words(w).unwrap_or_else(|| {
            panic!(
                "«{w}» is not on screen: {}",
                support::painted_text(&self.last)
            )
        });
        self.click(r.center());
    }

    /// The kit's parts named `part` painted last frame, top to bottom.
    fn parts(&self, part: &str) -> Vec<egui::Rect> {
        let mut v: Vec<egui::Rect> = cantus_ui::kit::inspect::items(&self.ctx)
            .into_iter()
            .filter(|i| i.part == part)
            .map(|i| i.rect)
            .collect();
        v.sort_by(|a, b| {
            a.top()
                .total_cmp(&b.top())
                .then(a.left().total_cmp(&b.left()))
        });
        v
    }
}

#[test]
fn t1_the_technique_map_and_the_brush_field_driven_through_the_window() {
    use cantus_core::play_profile_map::TechOut;
    use views::piano_roll::map;
    let mut p = Project::new("Lib");
    let t = hosted(
        &mut p,
        "Lib",
        "org.example.lib",
        &[(1, "Harmonics"), (2, "Trill")],
    );
    let ctx = support::ctx();
    // A machine whose audio is set up: no first-run dialog over the window.
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("settings.json"),
        r#"{"audio_setup":{"setup_done":true}}"#,
    )
    .unwrap();
    let files = Files::read(dir.path(), Some(cantus_ui::i18n::Locale::En));
    let (engine, _proc) = EngineHandle::manual(48_000.0);
    let a = CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false);
    let mut w = Win {
        a,
        ctx,
        time: 0.0,
        last: Vec::new(),
    };
    let c = w.a.project().tracks[0].clips[0].id;
    w.a.select_clip(t, c);
    w.a.show_pane(views::workspace::Pane::PianoRoll);
    w.a.focus_piano_roll();
    cantus_ui::kit::inspect::set_enabled(&w.ctx, true);
    for _ in 0..4 {
        w.frame(vec![]);
    }
    let map_of = |w: &Win| w.a.project().track(t).unwrap().tech_map.clone().unwrap();
    // The brush's field: its menu lists the library's own techniques; Trill chosen.
    w.click_words("None");
    w.click_words("Trill");
    assert_eq!(
        views::piano_roll::tech::brush(&mut w.a, t),
        Some(TechId::user(2)),
        "the brush field chose the library's Trill"
    );
    // The toolbar's key opens the map.
    w.click_words("Technique map");
    assert!(w.a.piano_roll.map_edit.is_some(), "the map's window opened");
    // A row's Learn, then a key on the keyboard (what the controllers' frame hands the map,
    // `map::heard`).
    let learn = w.words("Learn").expect("a Learn key");
    w.click(learn.center());
    let row =
        w.a.piano_roll
            .map_edit
            .as_ref()
            .and_then(|e| e.learn)
            .expect("Learn armed its row")
            .0;
    let heard = cantus_engine::midi::Heard {
        port: 0,
        event: cantus_engine::MidiEvent::note_on(30, 90),
        at: std::time::Instant::now(),
    };
    assert!(
        map::heard(&mut w.a, &heard),
        "the learning row took the key"
    );
    w.frame(vec![]);
    let first = |w: &Win| map::first(&map_of(w), row);
    assert!(
        matches!(first(&w), Some(TechOut::Key { key: 30, .. })),
        "{:?}",
        first(&w)
    );
    let on_row = |r: &egui::Rect| (r.center().y - learn.center().y).abs() < 8.0;
    // The row's kind: CC (the middle of Key · CC · Program).
    let seg = *w
        .parts("segmented")
        .iter()
        .find(|r| on_row(r))
        .expect("the row's kinds");
    w.click(egui::pos2(seg.center().x, seg.center().y));
    let cc0 = match first(&w) {
        Some(TechOut::Cc { cc, .. }) => cc,
        other => panic!("the kind segment did not make it a CC: {other:?}"),
    };
    // The number's › stepper.
    let num = *w
        .parts("menu_field")
        .iter()
        .find(|r| on_row(r))
        .expect("the row's number field");
    let s = cantus_ui::kit::Style::current();
    let next = cantus_ui::kit::well::field_rects(num, &s, true)
        .next
        .expect("a › stepper");
    w.click(next.center());
    assert!(
        matches!(first(&w), Some(TechOut::Cc { cc, .. }) if cc == cc0 + 1),
        "{:?}",
        first(&w)
    );
    // Another technique's ×: its row goes.
    let before = map_of(&w).entries.len();
    let removes = w.parts("remove");
    let other = *removes
        .iter()
        .find(|r| !on_row(r))
        .expect("another row's ×");
    w.click(other.center());
    assert_eq!(
        map_of(&w).entries.len(),
        before - 1,
        "the × removed its row"
    );
    // Add a technique from the menu.
    w.click_words("Add technique");
    w.click_words("Pizzicato");
    assert!(
        map_of(&w).entries.iter().any(|e| e.tech == tech::PIZZICATO),
        "Add technique added pizzicato"
    );
    // The hide box.
    let hidden = map_of(&w).hidden_keys;
    let hide = support::painted_text(&w.last)
        .split(" | ")
        .find(|s| s.starts_with("Hide the key-switch keys"))
        .expect("the hide box")
        .to_string();
    w.click_words(&hide);
    assert_ne!(
        map_of(&w).hidden_keys,
        hidden,
        "the hide box changed nothing"
    );
    // A learn that hears nothing for 15 s lets go.
    w.click_words("Learn");
    let row = w.a.piano_roll.map_edit.as_ref().unwrap().learn.unwrap().0;
    w.a.piano_roll.map_edit.as_mut().unwrap().learn = Some((
        row,
        std::time::Instant::now() - map::LEARN_TIMEOUT - std::time::Duration::from_secs(1),
    ));
    w.frame(vec![]);
    assert!(w.a.piano_roll.map_edit.as_ref().unwrap().learn.is_none());
    // Esc closes it.
    w.frame(vec![
        key(egui::Key::Escape, true),
        key(egui::Key::Escape, false),
    ]);
    w.frame(vec![]);
    assert!(w.a.piano_roll.map_edit.is_none(), "Esc left the map open");
}

// ---- ADR 0175: the roll's toolbar at narrow widths, the notes' names ------------------------------------

/// Every word painted in the roll's toolbar strip, `w` points wide (a window's pixels over
/// its scale: 1280 px at 125 % is 1024 points).
fn toolbar_words(a: &mut CantusApp, w: f32) -> Vec<(String, egui::Rect)> {
    let ctx = support::ctx();
    let mut out = None;
    for i in 0..4 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(w, 760.0))),
            time: Some(i as f64 / 60.0),
            ..Default::default()
        };
        let mut o = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| views::piano_roll::show(a, ui));
        });
        o.textures_delta.clear();
        out = Some(o);
    }
    let bar_h = 40.0;
    let mut v = Vec::new();
    fn walk(s: &egui::Shape, h: f32, v: &mut Vec<(String, egui::Rect)>) {
        match s {
            egui::Shape::Text(t) if t.pos.y < h => v.push((
                t.galley.text().to_string(),
                egui::Rect::from_min_size(t.pos, t.galley.size()),
            )),
            egui::Shape::Vec(x) => x.iter().for_each(|s| walk(s, h, v)),
            _ => {}
        }
    }
    for s in &out.unwrap().shapes {
        walk(&s.shape, bar_h, &mut v);
    }
    v
}

#[test]
fn adr0175_the_rolls_toolbar_cuts_no_word_and_the_more_menu_reaches_every_key() {
    let mut p = Project::new("Lib");
    let t = hosted(
        &mut p,
        "Strings library",
        "org.example.lib",
        &[(1, "Harmonics")],
    );
    let mut a = assembled(p);
    let c = a.project().tracks[0].clips[0].id;
    a.select_clip(t, c);
    a.focus_piano_roll();
    // Words whose own text ends in an ellipsis (a command that opens a dialog).
    let own: Vec<String> = [cantus_ui::i18n::t("roll_views.emap")].to_vec();
    // 1280 and 1024 px at 100 % and 125 %: 1280, 1024, 1024 and 819 points.
    for w in [1280.0f32, 1024.0, 819.2] {
        let words = toolbar_words(&mut a, w);
        assert!(!words.is_empty());
        for (word, _) in &words {
            assert!(
                !word.ends_with('…') || own.contains(word),
                "«{word}» is cut at {w} points"
            );
        }
    }
    // Every key the row may drop is in the "⋯" menu, whole.
    let more: Vec<String> = views::piano_roll::more_items(&a, t)
        .into_iter()
        .map(|(_, w, _)| w)
        .collect();
    for key in [
        "roll.map.open",
        "roll_views.emap",
        "roll_views.gm_names",
        "pianoroll.snap",
    ] {
        assert!(
            more.contains(&cantus_ui::i18n::t(key)),
            "{key} unreachable: {more:?}"
        );
    }
    views::piano_roll::more(&mut a, t, views::piano_roll::More::TechniqueMap);
    assert!(
        a.piano_roll.map_edit.is_some(),
        "the menu's Technique map opens it"
    );
}

#[test]
fn adr0175_a_notes_name_is_whole_or_not_drawn() {
    let mut r = Roll::open(kit(&[(36, 0), (38, 1), (36, 2), (38, 3)]));
    for ppb in [48.0f32, 96.0, 240.0] {
        r.a.piano_roll.px_per_beat = ppb;
        r.frame(vec![]);
        let out = r.frame(vec![]);
        let words = support::painted_text(&out.shapes);
        for w in words.split(" | ") {
            assert!(!w.ends_with('…'), "«{w}» cut at {ppb} points a beat");
        }
    }
}
