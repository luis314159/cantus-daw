//! r46:drum-song (ADR 0179, BACKLOG §6n item 55) — the drum grid's strokes grouped under a
//! folding row per piece, reached as a user reaches it: `CantusApp::assemble`, the roll's
//! own `show` fed pointer events frame by frame, its toolbar's own setters.

mod support;

use cantus_core::inst::NativeSpec;
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::views::drum_grid_groups as gg;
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

fn assembled_in(dir: &Path, project: Project) -> CantusApp {
    cantus_ui::i18n::default_thread_locale(cantus_ui::i18n::Locale::En);
    let files = Files::read(dir, Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    let (engine, _proc) = EngineHandle::manual(48_000.0);
    CantusApp::assemble(&ctx, files, Some(project), engine, None, None, None, false)
}

struct Roll {
    a: CantusApp,
    ctx: egui::Context,
    time: f64,
}

impl Roll {
    fn open(project: Project) -> Roll {
        let mut a = assembled_in(data(), project);
        // The binary's tests share a data folder; each states the setting it holds.
        a.settings.roll.drum_by_piece = true;
        a.settings.roll.drum_stroke.clear();
        let (t, c) = first(&a);
        a.select_clip(t, c);
        a.focus_piano_roll();
        a.piano_roll.tool = Tool::Draw;
        let mut r = Roll {
            a,
            ctx: support::ctx(),
            time: 0.0,
        };
        r.frame(vec![]);
        r.frame(vec![]);
        r
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 1.0 / 60.0;
        let mut ev = vec![Event::ModifiersChanged(Modifiers::NONE)];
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
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| views::piano_roll::show(a, ui));
        });
        out.textures_delta.clear();
    }

    fn button(&mut self, at: Pos2, pressed: bool) {
        self.frame(vec![Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }]);
    }

    fn click(&mut self, at: Pos2) {
        self.frame(vec![Event::PointerMoved(at)]);
        self.button(at, true);
        self.button(at, false);
        self.time += 1.0;
        self.frame(vec![]);
    }

    fn drag(&mut self, from: Pos2, to: Pos2) {
        self.frame(vec![Event::PointerMoved(from)]);
        self.button(from, true);
        for i in 1..=6 {
            self.frame(vec![Event::PointerMoved(
                from + (to - from) * (i as f32 / 6.0),
            )]);
        }
        self.button(to, false);
        self.time += 1.0;
        self.frame(vec![]);
    }

    fn at(&self, pitch: u8, beat: f32) -> Pos2 {
        self.a
            .piano_roll
            .point_of(pitch, beat)
            .unwrap_or_else(|| panic!("no row for {pitch}: {:?}", self.rows()))
    }

    /// The key column's fold mark on `pitch`'s row (the roll's left edge).
    fn fold_mark(&self, pitch: u8) -> Pos2 {
        pos2(8.0, self.at(pitch, 0.0).y)
    }

    fn rows(&self) -> Vec<u8> {
        self.a.piano_roll.shown_rows()
    }

    fn notes(&self) -> Vec<Note> {
        let (t, c) = first(&self.a);
        let mut n = self
            .a
            .project()
            .track(t)
            .unwrap()
            .clip(c)
            .unwrap()
            .notes
            .clone();
        n.sort_by_key(|n| (n.start, n.pitch));
        n
    }

    fn axis(&self) -> views::piano_roll::Axis {
        let (t, c) = first(&self.a);
        views::piano_roll::axis_for(&self.a, t, c)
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

/// Kick, snare (centre and a rim shot), hi-hat closed and open.
fn groove() -> Project {
    kit(&[(36, 0), (38, 1), (42, 0), (42, 1), (46, 2), (40, 3)])
}

#[test]
fn a_kits_strokes_stand_on_one_folded_row_per_piece() {
    let r = Roll::open(groove());
    let rows = r.rows();
    // Folded: the snare's rim shot and the open hi-hat have no row of their own.
    for k in [36u8, 38, 42] {
        assert!(rows.contains(&k), "{k}: {rows:?}");
    }
    for k in [40u8, 46, 37, 44] {
        assert!(
            !rows.contains(&k),
            "{k} has a row while its piece is folded: {rows:?}"
        );
    }
    // The rim shot's note stands on the snare's row, the open hat's on the hi-hat's.
    assert_eq!(r.at(40, 3.0).y, r.at(38, 3.0).y);
    assert_eq!(r.at(46, 2.0).y, r.at(42, 2.0).y);
    // The drummer's order, bottom up: kick, snare, hi-hat.
    let (k, s, h) = (r.at(36, 0.0).y, r.at(38, 0.0).y, r.at(42, 0.0).y);
    assert!(k > s && s > h, "kick {k}, snare {s}, hat {h}");
    // A folded row's key lists the strokes past the main one it holds.
    let axis = r.axis();
    let snare = axis.lane_of(38).unwrap();
    let g = axis.group(snare).unwrap();
    assert_eq!(g.kind, gg::LaneKind::Folded);
    assert_eq!(g.legend, vec!["RS".to_string()]);
    assert_eq!(axis.name_ref(snare), "Snare");
}

#[test]
fn drawing_on_a_folded_row_writes_the_main_stroke_or_the_brushs() {
    let mut r = Roll::open(groove());
    let p = r.at(38, 2.05);
    r.click(p);
    assert!(r
        .notes()
        .iter()
        .any(|n| n.pitch == 38 && n.start == Ticks::beats(2)));
    // The stroke brush: a rim shot on the snare's folded row.
    gg::set_stroke(&mut r.a, "rimshot");
    r.frame(vec![]);
    let p = r.at(38, 2.55);
    r.click(p);
    let half = Ticks::beats(2) + Ticks(PPQ / 2);
    assert!(
        r.notes().iter().any(|n| n.pitch == 40 && n.start == half),
        "{:?}",
        r.notes()
    );
    // A brush the piece lacks writes its main stroke: the kick has no rim shot.
    let p = r.at(36, 3.05);
    r.click(p);
    assert!(r
        .notes()
        .iter()
        .any(|n| n.pitch == 36 && n.start == Ticks::beats(3)));
    // Moving a stroke along its folded row keeps the stroke.
    let before = r.notes().len();
    let from = r.at(40, 3.06);
    let to = r.at(40, 3.56);
    r.drag(from, to);
    let moved: Vec<_> = r.notes().into_iter().filter(|n| n.pitch == 40).collect();
    assert_eq!(r.notes().len(), before);
    assert!(
        moved.iter().any(|n| n.start > Ticks::beats(3)),
        "the rim shot kept its stroke when moved: {moved:?}"
    );
}

#[test]
fn a_pieces_fold_mark_unfolds_it_in_one_undo_step() {
    let mut r = Roll::open(groove());
    let (t, _) = first(&r.a);
    let history = r.a.bus.history().len();
    let p = r.fold_mark(38);
    r.click(p);
    assert_eq!(r.a.bus.history().len(), history + 1, "one undo step");
    let rows = r.rows();
    // Unfolded: every stroke of the snare a row of its own, the rim shot's note on its own.
    for k in [38u8, 40, 37, 91, 92, 93, 94] {
        assert!(rows.contains(&k), "{k}: {rows:?}");
    }
    assert_ne!(r.at(40, 3.0).y, r.at(38, 3.0).y);
    let axis = r.axis();
    let lane = axis.lane_of(40).unwrap();
    assert_eq!(axis.group(lane).unwrap().kind, gg::LaneKind::Child);
    assert_eq!(axis.name_ref(lane), "Rim shot");
    // Its head sits over its first stroke: no note is drawn on it; a click on it folds.
    let head = axis.lane_of(38).unwrap() + 1;
    assert!(axis.is_head(head));
    let key_h = r.at(40, 2.5).y - r.at(38, 2.5).y; // the rows' pitch: the rim shot under the centre
    let on_head = pos2(r.at(38, 2.5).x, r.at(38, 2.5).y - key_h);
    let n = r.notes().len();
    r.click(on_head);
    assert_eq!(r.notes().len(), n, "a note drawn on a head");
    assert!(r
        .a
        .project()
        .track(t)
        .unwrap()
        .score
        .drum_folds
        .iter()
        .any(|f| f.open));
    let p = pos2(60.0, on_head.y);
    r.click(p);
    assert!(!r.rows().contains(&40), "the head folds its piece");
    // Undo: unfolded again, then as it began — to the bit.
    r.a.undo();
    r.frame(vec![]);
    assert!(r.rows().contains(&40));
    r.a.undo();
    r.frame(vec![]);
    assert!(!r.rows().contains(&40));
    assert!(r.a.project().track(t).unwrap().score.drum_folds.is_empty());
}

#[test]
fn one_row_per_stroke_is_round_45s_grid() {
    let mut r = Roll::open(groove());
    gg::set_by_piece(&mut r.a, false);
    r.frame(vec![]);
    let rows = r.rows();
    for k in [36u8, 38, 40, 42, 46] {
        assert!(rows.contains(&k), "{k}: {rows:?}");
    }
    assert!(r.axis().group(0).is_none());
    // Its rows by key, as round 45 drew them.
    let mut sorted = rows.clone();
    sorted.sort_unstable();
    assert_eq!(rows, sorted);
}

#[test]
fn the_grouped_setting_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = assembled_in(dir.path(), groove());
    assert_eq!(a.settings.roll.drum_by_piece, gg::BY_PIECE_DEFAULT);
    gg::set_by_piece(&mut a, !gg::BY_PIECE_DEFAULT);
    gg::set_stroke(&mut a, "flam");
    drop(a);
    let b = assembled_in(dir.path(), groove());
    assert_eq!(b.settings.roll.drum_by_piece, !gg::BY_PIECE_DEFAULT);
    assert_eq!(b.settings.roll.drum_stroke, "flam");
}

#[test]
fn a_hosted_general_midi_kit_groups_its_hats() {
    let mut p = Project::new("Hosted");
    let mut t = p.make_track("Kit");
    t.score.drum_names = views::drum_grid::gm_map();
    let mut c = p.make_clip("Groove", Ticks::ZERO, Ticks::beats(4));
    for (k, b) in [(36u8, 0i64), (38, 1), (42, 0), (46, 2), (44, 3)] {
        c.notes
            .push(p.make_note(Ticks::beats(b), Ticks(PPQ / 8), k, 100));
    }
    t.clips.push(c);
    p.tracks.push(t);
    let r = Roll::open(p);
    assert_eq!(r.at(46, 2.0).y, r.at(42, 2.0).y);
    assert_eq!(r.at(44, 3.0).y, r.at(42, 3.0).y);
    let axis = r.axis();
    let g = axis.group(axis.lane_of(42).unwrap()).unwrap();
    assert_eq!(g.legend.len(), 2, "{:?}", g.legend);
}
