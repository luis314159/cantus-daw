//! Round 48 (ADR 0185) — the drum grid's calm rows and its notes' colours the way a user
//! reaches them: `CantusApp::assemble`, the roll's own `show` fed pointer events frame by
//! frame, the words found where they were painted. The feel column speaks only where a value
//! is set; a row's header chooses it and the lanes under the grid become its own; M and S;
//! *Fold*; what the toolbar moved into its "⋯" menu; Settings ▸ Appearance's two rows, kept
//! across a restart; an older settings file opens in the new look with Jewel notes.

mod support;

use cantus_core::drumfeel;
use cantus_core::inst::NativeSpec;
use cantus_core::play_profile::tech;
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::views::piano_roll::{calm, drum_bar, Tool};
use cantus_ui::{views, CantusApp};
use egui::{pos2, Event, Modifiers, PointerButton, Pos2, Rect};
use std::path::Path;
use std::sync::OnceLock;

const W: f32 = 1280.0;
const H: f32 = 820.0;

fn data() -> &'static Path {
    static DIR: OnceLock<tempfile::TempDir> = OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        d
    })
    .path()
}

/// One test at a time: they share the data folder and the settings in it.
fn turn() -> std::sync::MutexGuard<'static, ()> {
    static M: std::sync::Mutex<()> = std::sync::Mutex::new(());
    M.lock().unwrap_or_else(|e| e.into_inner())
}

/// The kit with `bars` bars of sixteenths on the hat over its kick and snare.
fn dense(bars: i64) -> Project {
    let mut p = kit();
    let mut notes = Vec::new();
    for i in 0..bars * 16 {
        let at = Ticks(i * PPQ / 4);
        notes.push(p.make_note(at, Ticks(PPQ / 4), 42, 40 + (i * 37 % 88) as u8));
        if i % 4 == 0 {
            let key = if i % 8 == 0 { 36 } else { 38 };
            notes.push(p.make_note(at, Ticks(PPQ / 4), key, 110));
        }
    }
    let c = &mut p.tracks[0].clips[0];
    c.length = Ticks::beats(bars * 4);
    c.notes = notes;
    p
}

/// A Tympanum kit: kick on 1 and 3, snare on 2 and 4 (its last a rim shot), eighth hats.
fn kit() -> Project {
    let mut p = Project::new("Drums");
    let mut t = p.make_track("Kit");
    t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::AcousticDrums));
    let mut c = p.make_clip("Groove", Ticks::ZERO, Ticks::beats(4));
    for (k, b) in [(36u8, 0), (38, 1), (36, 2), (40, 3)] {
        c.notes
            .push(p.make_note(Ticks::beats(b), Ticks(PPQ / 4), k, 100));
    }
    for k in 0..8 {
        c.notes
            .push(p.make_note(Ticks(k * PPQ / 2), Ticks(PPQ / 4), 42, 80));
    }
    c.notes.sort_by_key(|n| (n.start, n.pitch));
    t.clips.push(c);
    p.tracks.push(t);
    p
}

fn assembled(dir: &Path) -> CantusApp {
    assembled_with(dir, kit())
}

fn assembled_with(dir: &Path, p: Project) -> CantusApp {
    assembled_heard(dir, p).0
}

fn assembled_heard(dir: &Path, p: Project) -> (CantusApp, cantus_engine::Processor) {
    cantus_ui::i18n::default_thread_locale(cantus_ui::i18n::Locale::En);
    let files = Files::read(dir, Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    let (engine, proc_) = EngineHandle::manual(48_000.0);
    let a = CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false);
    (a, proc_)
}

struct Roll {
    a: CantusApp,
    ctx: egui::Context,
    time: f64,
    last: Vec<egui::epaint::ClippedShape>,
    settings: bool,
}

impl Roll {
    fn open() -> Roll {
        Roll::open_with(kit())
    }

    fn open_with(p: Project) -> Roll {
        Roll::open_heard(p).0
    }

    /// With the engine's audio side, to hear it (r48:kits).
    fn open_heard(p: Project) -> (Roll, cantus_engine::Processor) {
        let (mut a, proc_) = assembled_heard(data(), p);
        a.settings.roll = Default::default();
        let t = &a.project().tracks[0];
        let (t, c) = (t.id, t.clips[0].id);
        a.select_clip(t, c);
        a.focus_piano_roll();
        let mut r = Roll {
            a,
            ctx: support::ctx(),
            time: 0.0,
            last: Vec::new(),
            settings: false,
        };
        r.frame(vec![]);
        r.frame(vec![]);
        (r, proc_)
    }

    fn ids(&self) -> (TrackId, ClipId) {
        let t = &self.a.project().tracks[0];
        (t.id, t.clips[0].id)
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 1.0 / 60.0;
        let mut ev = vec![Event::ModifiersChanged(Modifiers::NONE)];
        ev.extend(events);
        let h = if self.settings { 4000.0 } else { H };
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(W, h))),
            events: ev,
            time: Some(self.time),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let a = &mut self.a;
        let settings = self.settings;
        let mut out = self.ctx.run_ui(input, |ui| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| {
                    if settings {
                        views::workspace_settings::appearance_page(a, ui);
                    } else {
                        views::piano_roll::show(a, ui);
                    }
                });
        });
        out.textures_delta.clear();
        self.last = out.shapes;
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
        self.frame(vec![]);
    }

    fn drag(&mut self, from: Pos2, to: Pos2) {
        self.frame(vec![Event::PointerMoved(from)]);
        self.button(from, true);
        for i in 1..=8 {
            let p = from + (to - from) * (i as f32 / 8.0);
            self.frame(vec![Event::PointerMoved(p)]);
        }
        self.button(to, false);
        self.time += 1.0;
        self.frame(vec![]);
    }

    /// Every place the words `w` were painted last frame, top to bottom.
    fn all(&self, w: &str) -> Vec<Rect> {
        fn walk(s: &egui::Shape, w: &str, out: &mut Vec<Rect>) {
            match s {
                egui::Shape::Text(t) if t.galley.text() == w => {
                    out.push(Rect::from_min_size(t.pos, t.galley.size()))
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, w, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for s in &self.last {
            walk(&s.shape, w, &mut out);
        }
        out.sort_by(|a, b| a.top().total_cmp(&b.top()));
        out
    }

    fn words(&self, w: &str) -> Rect {
        *self.all(w).last().unwrap_or_else(|| {
            panic!(
                "«{w}» is not on screen: {}",
                support::painted_text(&self.last)
            )
        })
    }

    fn click_words(&mut self, w: &str) {
        let r = self.words(w);
        self.click(r.center());
    }

    fn notes(&self) -> Vec<Note> {
        let (t, c) = self.ids();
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

    /// The header's band of `key`'s row (the left edge to the headers' right).
    fn header(&self, key: u8) -> Rect {
        let y = self.a.piano_roll.point_of(key, 0.0).unwrap().y;
        let right = self.a.piano_roll.grid_rect.left() - calm::FEEL_W;
        Rect::from_min_max(
            pos2(0.0, y - calm::ROW * 0.5),
            pos2(right, y + calm::ROW * 0.5),
        )
    }

    /// A row's M (0) or S (1).
    fn key(&self, key: u8, which: usize) -> Pos2 {
        let s = cantus_ui::kit::Style::current();
        calm::ms_rects(self.header(key), &s).unwrap()[which].center()
    }

    /// Click a row's name: choose the row.
    fn choose(&mut self, key: u8) {
        let h = self.header(key);
        self.click(pos2(h.left() + 60.0, h.center().y));
    }

    fn menu(&mut self) {
        let at = self
            .ctx
            .data(|d| d.get_temp::<Rect>(egui::Id::new(drum_bar::MORE_KEY)))
            .expect("the toolbar's menu");
        self.click(at.center());
    }

    /// The velocity lane's y for a velocity, its body under the grid.
    fn lane_y(&self, v: f32) -> f32 {
        let g = self.a.piano_roll.grid_rect;
        let top = g.bottom() + calm::SPLIT_H + 8.0;
        let bottom = H - 3.0;
        bottom - (bottom - top) * v / 127.0
    }
}

#[test]
fn the_calm_rows_are_the_default_and_the_feel_speaks_only_where_it_is_set() {
    let _g = turn();
    let mut r = Roll::open();
    assert_eq!(r.a.settings.roll.drum_grid_look, 0);
    // One header for the feel, one row of 40 points a piece, no dash in any cell.
    assert_eq!(
        r.all("SWING · HUM.").len(),
        1,
        "{}",
        support::painted_text(&r.last)
    );
    assert!(r.all("—").is_empty(), "{}", support::painted_text(&r.last));
    let p = &r.a.piano_roll;
    let (k, s) = (p.point_of(36, 0.0).unwrap(), p.point_of(38, 0.0).unwrap());
    assert!(
        (k.y - s.y - calm::ROW).abs() < 0.5,
        "rows of 40: {k:?} {s:?}"
    );
    assert!((p.grid_rect.top() - calm::TOOLBAR_H - calm::HEAD_H).abs() < 0.5);
    // The hi-hat's cell: a click opens round 47's card, and the pill says what is set.
    let y = p.point_of(42, 0.0).unwrap().y;
    let x = p.grid_rect.left() - calm::FEEL_W * 0.5;
    r.click(pos2(x, y));
    r.click_words("58 %");
    let (t, _) = r.ids();
    let row = drumfeel::feel_of(r.a.project(), t)
        .and_then(|f| f.row(42).copied())
        .expect("the hi-hat's feel");
    assert_eq!(row.swing, 58);
    r.click(pos2(120.0, H - 12.0)); // the lanes' cell: nothing to draw on
    assert!(
        r.all("58%").len() + r.all("58 %").len() == 1,
        "{}",
        support::painted_text(&r.last)
    );
    assert_eq!(r.all("SWING").len(), 1, "the pill's caption");
    r.a.undo();
    assert!(
        drumfeel::feel_of(r.a.project(), t).is_none(),
        "one undo step"
    );
}

#[test]
fn a_rows_header_chooses_it_and_the_velocity_lane_is_its_own() {
    let _g = turn();
    let mut r = Roll::open();
    assert_eq!(
        r.all("All rows").len(),
        1,
        "{}",
        support::painted_text(&r.last)
    );
    let vel = |r: &Roll, key: u8, start: i64| {
        r.notes()
            .iter()
            .find(|n| n.pitch == key && n.start == Ticks::beats(start))
            .unwrap()
            .velocity
    };
    // No row chosen: the kick's stem at the start answers (the hat's too: the last wins).
    r.choose(36);
    let (t, _) = r.ids();
    assert_eq!(r.a.piano_roll.drum_row, Some((t, 36)));
    assert!(r.all("All rows").is_empty());
    assert!(!r.all("Edits the chosen row").is_empty());
    // A drag on the lane at the start of beat 3 changes the kick and not the hat there.
    let g = r.a.piano_roll.grid_rect;
    let s = cantus_ui::kit::Style::current();
    let ppb = r.a.piano_roll.px_per_beat;
    let x = g.left() + (2.0 - r.a.piano_roll.scroll_beats) * ppb;
    let x = x + calm::notes::stem_dx(ppb, &s);
    let before = (vel(&r, 36, 2), vel(&r, 42, 2));
    r.drag(pos2(x, r.lane_y(60.0)), pos2(x, r.lane_y(60.0) + 20.0));
    let after = (vel(&r, 36, 2), vel(&r, 42, 2));
    assert!(after.0 < before.0, "the kick's: {before:?} {after:?}");
    assert_eq!(after.1, before.1, "the hat's is untouched");
    r.a.undo();
    assert_eq!(vel(&r, 36, 2), before.0, "one undo step");
    // The lanes' own name frees them again.
    let name = r.words("Edits the chosen row");
    r.click(pos2(name.left() + 4.0, name.top() - 8.0));
    assert_eq!(r.a.piano_roll.drum_row, None);
    // A note drawn chooses its row.
    r.a.piano_roll.tool = Tool::Draw;
    let p = r.a.piano_roll.point_of(38, 2.05).unwrap();
    r.click(p);
    assert_eq!(r.a.piano_roll.drum_row, Some((t, 38)));
}

// r48:kits (ADR 0189) — M and S are the row's own state, not its notes'.

/// The keys the engine is handed to play on the first track, each once.
fn sounds(r: &Roll) -> Vec<u8> {
    let s = Snapshot::compile(r.a.project(), 1);
    let on = s.tracks[0].events.iter().filter(|e| e.is_on());
    let mut v: Vec<u8> = on.map(|e| e.pitch).collect();
    v.sort_unstable();
    v.dedup();
    v
}

#[test]
fn a_rows_m_and_s_are_the_rows_own_and_leave_its_notes_alone() {
    let _g = turn();
    let mut r = Roll::open();
    let before = r.notes();
    let at = r.key(38, 0);
    r.click(at);
    // The snare's folded row: its centre and its rim shot.
    assert_eq!(sounds(&r), [36, 42]);
    assert_eq!(r.notes(), before, "no note is touched");
    assert_eq!(r.a.piano_roll.drum_row, None, "a key is not the row's name");
    // A note drawn on the muted row is silent too.
    r.a.piano_roll.tool = Tool::Draw;
    let p = r.a.piano_roll.point_of(38, 0.55).unwrap();
    r.click(p);
    assert_eq!(r.notes().len(), before.len() + 1);
    assert_eq!(sounds(&r), [36, 42], "whatever is drawn on it");
    r.a.undo();
    r.click(at);
    assert_eq!(sounds(&r), [36, 38, 40, 42], "again: it sounds");
    r.click(at);
    r.a.undo();
    assert_eq!(sounds(&r), [36, 38, 40, 42], "one undo step");
}

#[test]
fn a_solo_gives_back_what_was_muted() {
    let _g = turn();
    let mut r = Roll::open();
    // One hat muted by hand, and the snare's row muted.
    let (t, c) = r.ids();
    let hand = Note {
        muted: true,
        ..r.notes().into_iter().find(|n| n.pitch == 42).unwrap()
    };
    assert!(r.a.exec(Command::SetNotes {
        track: t,
        clip: c,
        notes: vec![hand.clone()],
    }));
    r.frame(vec![]);
    let m = r.key(38, 0);
    r.click(m);
    let (state, notes) = (r.a.project().clone(), r.notes());
    let solo = r.key(36, 1);
    r.click(solo);
    assert_eq!(sounds(&r), [36]);
    assert_eq!(r.notes(), notes, "no note is touched");
    // Another row joins it, as a track's S does.
    let hat = r.key(42, 1);
    r.click(hat);
    assert_eq!(sounds(&r), [36, 42]);
    r.click(hat);
    r.click(solo);
    assert_eq!(sounds(&r), [36, 42], "the snare is muted still");
    assert!(r.notes().iter().any(|n| n.id == hand.id && n.muted));
    assert_eq!(r.a.project().drum_feel, state.drum_feel);
    r.click(solo);
    r.a.undo();
    assert_eq!(r.a.project().drum_feel, state.drum_feel, "one undo step");
    // A row with no notes yet is muted as any other: a stroke drawn later is silent.
    let rows = r.a.piano_roll.shown_rows();
    let empty = *rows.iter().find(|k| !matches!(**k, 36 | 38 | 42)).unwrap();
    let k = r.key(empty, 0);
    r.click(k);
    let n =
        r.a.bus
            .new_note(Ticks::beats(1), Ticks(PPQ / 4), empty, 100);
    assert!(r.a.exec(Command::InsertNotes {
        track: t,
        clip: c,
        notes: vec![n],
    }));
    assert!(!sounds(&r).contains(&empty));
}

/// Set with the mouse, heard (or not) in the engine's output, saved and opened again.
#[test]
fn a_muted_row_is_silent_in_the_engine_and_in_the_file() {
    let _g = turn();
    let mut p = kit();
    p.tempo_bpm = 120.0;
    p.tracks[0].clips[0].notes.retain(|n| n.pitch == 36);
    let (mut r, mut proc_) = Roll::open_heard(p);
    let mut play = |a: &mut CantusApp| -> f32 {
        a.sync_engine();
        a.seek(Ticks::ZERO);
        a.toggle_play();
        a.sync_engine();
        let mut peak = 0f32;
        for _ in 0..60 {
            let mut buf = vec![0f32; 512 * 2];
            proc_.process(&mut buf, 2);
            peak = buf.iter().fold(peak, |m, v| m.max(v.abs()));
        }
        a.toggle_play();
        a.sync_engine();
        // Let it ring out: the next play starts from silence.
        for _ in 0..2_000 {
            let mut buf = vec![0f32; 512 * 2];
            proc_.process(&mut buf, 2);
        }
        peak
    };
    let loud = play(&mut r.a);
    assert!(loud > 0.01, "the kick sounds: {loud}");
    let at = r.key(36, 0);
    r.click(at);
    let quiet = play(&mut r.a);
    assert!(quiet < loud * 1e-3, "the row is muted: {quiet} of {loud}");
    let text = cantus_project::ProjectFile::wrap(r.a.project().clone(), "test")
        .unwrap()
        .to_json()
        .unwrap();
    let back = cantus_project::parse(&text, true).unwrap().file.project;
    assert_eq!(&back.drum_feel, &r.a.project().drum_feel);
    let s = Snapshot::compile(&back, 1);
    assert!(s.tracks[0].events.is_empty(), "muted in the file");
    r.a.undo();
    let again = play(&mut r.a);
    assert!(again > 0.5 * loud, "undone, it sounds: {again}");
}

#[test]
fn fold_unfolds_every_piece_and_folds_them_again() {
    let _g = turn();
    let mut r = Roll::open();
    let rows = r.a.piano_roll.shown_rows().len();
    r.click_words("Fold");
    let open = r.a.piano_roll.shown_rows();
    assert!(open.len() > rows && open.contains(&40), "{open:?}");
    r.click_words("Fold");
    assert_eq!(r.a.piano_roll.shown_rows().len(), rows);
    r.a.undo();
    r.frame(vec![]);
    assert!(r.a.piano_roll.shown_rows().contains(&40), "one undo step");
}

/// The toolbar's *Fold* asks what a kit's pieces are once an edit, not once a frame.
#[test]
fn at_rest_the_toolbar_works_nothing_out() {
    let _g = turn();
    let mut r = Roll::open();
    for _ in 0..3 {
        r.frame(vec![]);
    }
    let n = r.a.piano_roll.folds.get().0;
    for _ in 0..20 {
        r.frame(vec![]);
    }
    assert_eq!(r.a.piano_roll.folds.get().0, n, "at rest");
    r.click_words("Fold");
    for _ in 0..20 {
        r.frame(vec![]);
    }
    assert_eq!(r.a.piano_roll.folds.get().0, n + 1, "once for the edit");
}

#[test]
fn the_toolbars_menu_holds_what_the_row_no_longer_does() {
    let _g = turn();
    let mut r = Roll::open();
    for w in ["DRAW", "SNAP", "VIEW", "Quantize"] {
        assert!(
            !r.all(w).is_empty(),
            "{w}: {}",
            support::painted_text(&r.last)
        );
    }
    for w in ["All rows ", "Score", "By piece"] {
        assert!(r.all(w).is_empty(), "{w} is still in the row");
    }
    // The technique brush: a flam, and a note drawn is born with it.
    r.menu();
    r.click_words("Technique: None");
    r.click_words("Flam");
    let (t, _) = r.ids();
    assert_eq!(
        views::piano_roll::tech::brush(&mut r.a, t),
        Some(tech::FLAM)
    );
    r.a.piano_roll.tool = Tool::Draw;
    let p = r.a.piano_roll.point_of(38, 2.05).unwrap();
    r.click(p);
    assert!(
        r.notes().iter().any(|n| n.pitch == 38
            && n.start == Ticks::beats(2)
            && n.tech.is_some_and(|q| q.iter().any(|k| k.id == tech::FLAM))),
        "{:?}",
        r.notes()
    );
    // The stroke brush.
    r.menu();
    r.click_words("Stroke: Main");
    r.click_words("Rim shot");
    assert_eq!(r.a.settings.roll.drum_stroke, "rimshot");
    // Grouped by piece or a row a stroke; All rows; + Row; the score under the roll.
    r.menu();
    r.click_words("By piece");
    assert!(!r.a.settings.roll.drum_by_piece);
    r.menu();
    r.click_words("+ Row");
    let first = views::drum_grid::missing(&r.a, t)[0].clone();
    r.click_words(&first.name);
    assert!(
        r.a.piano_roll.shown_rows().contains(&first.key) || {
            r.frame(vec![]);
            r.a.piano_roll.shown_rows().contains(&first.key)
        }
    );
    r.menu();
    r.click_words("Score");
    assert!(r.a.score.split_open);
    r.a.score.split_open = false;
}

#[test]
fn settings_choose_the_grid_and_its_colours_and_keep_them() {
    let _g = turn();
    let dir = tempfile::tempdir().unwrap();
    let mut r = Roll::open();
    r.a.settings_path = dir.path().join("settings.json");
    r.settings = true;
    r.frame(vec![]);
    r.frame(vec![]);
    assert_eq!(r.a.settings.roll.drum_note_colours, 2, "Jewel by default");
    let above = |r: Rect| pos2(r.center().x, r.top() - 30.0);
    for (name, n) in [
        ("One accent", 0),
        ("Neutral", 1),
        ("Velocity", 3),
        ("Jewel", 2),
    ] {
        let at = above(r.words(name));
        r.click(at);
        assert_eq!(r.a.settings.roll.drum_note_colours, n, "{name}");
    }
    let at = above(r.words("Neutral"));
    r.click(at);
    let at = above(r.words("Calm rows"));
    let classic = pos2(at.x + 172.0, at.y);
    r.click(classic);
    assert_eq!(r.a.settings.roll.drum_grid_look, calm::CLASSIC);
    // The grid itself is round 47's again: two heads, a dash in every empty cell.
    r.settings = false;
    r.frame(vec![]);
    r.frame(vec![]);
    assert!(!r.all("—").is_empty(), "{}", support::painted_text(&r.last));
    assert!(!r.all("Humanise").is_empty());
    // Kept across a restart.
    let b = assembled(dir.path());
    assert_eq!(b.settings.roll.drum_grid_look, calm::CLASSIC);
    assert_eq!(b.settings.roll.drum_note_colours, 1);
}

#[test]
fn an_older_settings_file_opens_in_the_calm_rows_with_jewel_notes() {
    let _g = turn();
    let dir = tempfile::tempdir().unwrap();
    // Round 47's file: the roll's preferences without this round's.
    std::fs::write(
        dir.path().join("settings.json"),
        r#"{"audio_setup":{"setup_done":true},"roll":{"drum_by_piece":false,"drum_tech_look":1,"drum_repeat":2}}"#,
    )
    .unwrap();
    let a = assembled(dir.path());
    assert!(!a.settings.roll.drum_by_piece, "what it said is kept");
    assert_eq!(a.settings.roll.drum_tech_look, 1);
    assert_eq!(a.settings.roll.drum_repeat, 2);
    assert_eq!(a.settings.roll.drum_grid_look, 0);
    assert_eq!(a.settings.roll.drum_note_colours, 2);
}

/// What a frame of the roll costs in each look, timed beside each other (a measurement, not
/// a gate: `cargo test -p cantus-ui --test drum_look -- --ignored --nocapture`).
#[test]
#[ignore = "a measurement"]
fn frame_cost_of_the_two_looks() {
    let _g = turn();
    for bars in [1, 16, 100] {
        frame_cost(Roll::open_with(dense(bars)), bars);
    }
}

fn frame_cost(mut r: Roll, bars: i64) {
    r.a.piano_roll.px_per_beat = 1000.0 / (bars * 4) as f32;
    let mut cost = [Vec::new(), Vec::new()];
    for round in 0..8 {
        for look in [calm::CLASSIC, 0] {
            r.a.settings.roll.drum_grid_look = look;
            for _ in 0..10 {
                r.frame(vec![]);
            }
            let t = std::time::Instant::now();
            for _ in 0..60 {
                r.frame(vec![]);
            }
            if round > 0 {
                cost[usize::from(look == 0)].push(t.elapsed().as_secs_f64() * 1000.0 / 60.0);
            }
        }
    }
    for v in &mut cost {
        v.sort_by(f64::total_cmp);
    }
    let (classic, calm_rows) = (cost[0][cost[0].len() / 2], cost[1][cost[1].len() / 2]);
    let notes = r.a.piano_roll_notes_drawn;
    eprintln!(
        "a frame of the roll, {notes} notes: classic {classic:.3} ms, calm rows {calm_rows:.3} ms ({:.2}x)",
        calm_rows / classic
    );
}

/// r51:window — board W15's «Same colour» where the roll has colours: the drum grid's rows
/// wear their families'. A kick selected, the toolbar's menu → *Select the same colour* →
/// both kicks and nothing else; → *Invert the selection* → every note but the kicks.
#[test]
fn the_drum_grids_menu_selects_a_family_and_inverts_it() {
    let _g = turn();
    let mut r = Roll::open();
    let notes = r.notes();
    let kick = notes.iter().find(|n| n.pitch == 36).unwrap().id;
    r.a.selected_notes = vec![kick];
    r.frame(vec![]);
    assert!(r.a.can_select_same_color());
    r.menu();
    r.click_words("Select the same colour");
    let mut got = r.a.selected_notes.clone();
    got.sort();
    let mut kicks: Vec<NoteId> = notes
        .iter()
        .filter(|n| n.pitch == 36)
        .map(|n| n.id)
        .collect();
    kicks.sort();
    assert_eq!(got, kicks, "the two kicks, no snare and no hat");
    r.menu();
    r.click_words("Invert the selection");
    let mut got = r.a.selected_notes.clone();
    got.sort();
    let mut rest: Vec<NoteId> = notes
        .iter()
        .filter(|n| n.pitch != 36)
        .map(|n| n.id)
        .collect();
    rest.sort();
    assert_eq!(got, rest, "every note but the kicks");
}

/// The melodic roll paints every note in the clip's one colour: «Same colour» is off there.
#[test]
fn the_melodic_roll_has_no_colours_to_match() {
    let _g = turn();
    let mut p = kit();
    p.tracks[0].instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Chorda));
    let mut r = Roll::open_with(p);
    let first = r.notes()[0].id;
    r.a.selected_notes = vec![first];
    r.frame(vec![]);
    assert!(!r.a.can_select_same_color());
    r.a.run_action(cantus_ui::keymap::Action::SelectSameColor);
    assert_eq!(r.a.selected_notes, [first], "nothing else chosen");
}
