//! r47:drummer (ADR 0183 §7) — the drummer's grid controls the way a user reaches them:
//! `CantusApp::assemble`, the roll's own `show` fed pointer events frame by frame, the words
//! found where they were painted. Each row's swing and humanise beside a kit's keys and the
//! row's card (one undo step a change); note repeat's card in the toolbar and the Paint
//! tool's stroke writing a run at its rate with a rising velocity (one undo step); a kit's
//! CC 4 lane named and scaled as the hi-hat's openness; Settings ▸ Appearance's choice of
//! how a rudiment reads.

mod support;

use cantus_core::clip_lanes::LaneKind;
use cantus_core::drumfeel;
use cantus_core::inst::NativeSpec;
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::views::piano_roll::Tool;
use cantus_ui::{views, CantusApp};
use egui::{pos2, Event, Modifiers, PointerButton, Pos2, Rect};
use std::path::Path;
use std::sync::OnceLock;

const W: f32 = 1600.0;
const H: f32 = 1000.0;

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

/// A Tympanum kit with a groove: kick, snare on 2 and 4, eighth hats.
fn kit() -> Project {
    let mut p = Project::new("Drums");
    let mut t = p.make_track("Kit");
    t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::AcousticDrums));
    let mut c = p.make_clip("Groove", Ticks::ZERO, Ticks::beats(8));
    for b in [0, 2, 4, 6] {
        c.notes
            .push(p.make_note(Ticks::beats(b), Ticks(PPQ / 4), 36, 100));
    }
    for b in [1, 3, 5, 7] {
        c.notes
            .push(p.make_note(Ticks::beats(b), Ticks(PPQ / 4), 38, 100));
    }
    for k in 0..16 {
        c.notes
            .push(p.make_note(Ticks(k * PPQ / 2), Ticks(PPQ / 4), 42, 80));
    }
    c.notes.sort_by_key(|n| (n.start, n.pitch));
    t.clips.push(c);
    p.tracks.push(t);
    p
}

/// What is on screen: the app, its context, its clock and the shapes painted last frame.
struct Roll {
    a: CantusApp,
    ctx: egui::Context,
    time: f64,
    last: Vec<egui::epaint::ClippedShape>,
    /// Draw Settings ▸ Appearance's page instead of the roll.
    settings: bool,
}

impl Roll {
    fn open() -> Roll {
        cantus_ui::i18n::default_thread_locale(cantus_ui::i18n::Locale::En);
        let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
        let ctx = egui::Context::default();
        let (engine, _proc) = EngineHandle::manual(48_000.0);
        let mut a = CantusApp::assemble(&ctx, files, Some(kit()), engine, None, None, None, false);
        a.settings.roll = Default::default();
        a.settings.roll.drum_by_piece = false;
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
        r
    }

    fn ids(&self) -> (TrackId, ClipId) {
        let t = &self.a.project().tracks[0];
        (t.id, t.clips[0].id)
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 1.0 / 60.0;
        let mut ev = vec![Event::ModifiersChanged(Modifiers::NONE)];
        ev.extend(events);
        let h = if self.settings { 3000.0 } else { H };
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

    fn drag(&mut self, from: Pos2, to: Pos2, steps: usize) {
        self.frame(vec![Event::PointerMoved(from)]);
        self.button(from, true);
        for i in 1..=steps {
            let p = from + (to - from) * (i as f32 / steps as f32);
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

    fn row(&self, key: u8) -> Option<drumfeel::RowFeel> {
        let (t, _) = self.ids();
        drumfeel::feel_of(self.a.project(), t).and_then(|f| f.row(key).copied())
    }
}

#[test]
fn a_rows_numbers_open_its_card_and_what_it_sets_is_one_undo_step() {
    let _g = turn();
    let mut r = Roll::open();
    // r48:drum — this holds round 47's grid, a choice now (the calm rows' own tests are
    // `drum_look.rs`).
    r.a.settings.roll.drum_grid_look = views::piano_roll::calm::CLASSIC;
    r.frame(vec![]);
    r.frame(vec![]);
    // The column's header, in the corner over it.
    let swing = r.words("Swing");
    let human = r.words("Humanise");
    assert!(
        swing.right() < human.left(),
        "the header: {swing:?} {human:?}"
    );
    let grid = r.a.piano_roll.grid_rect;
    assert!(
        human.right() <= grid.left() + 1.0,
        "the column stands before the grid"
    );
    // The hi-hat's row: its numbers say nothing yet, and a click opens its card.
    let y = r.a.piano_roll.point_of(42, 0.0).unwrap().y;
    let cell = pos2(swing.center().x, y);
    assert!(
        r.all("—")
            .iter()
            .any(|w| w.expand(4.0).contains(pos2(w.center().x, y))),
        "the row's cells read «—»"
    );
    r.click(cell);
    r.click_words("58 %");
    let row = r.row(42).expect("the hi-hat's row has a feel");
    assert_eq!((row.swing, row.timing_ms), (58, 0));
    // Its humanise, in the same card (still open), and the column says both.
    r.click_words("6 ms");
    r.click_words("10 %");
    let row = r.row(42).unwrap();
    assert_eq!((row.swing, row.timing_ms, row.level_pct), (58, 6, 10));
    assert!(r.row(38).is_none(), "the snare's row is its own");
    // Close the card (a click elsewhere), and the column shows the numbers.
    // (A readout sets a value's unit in its own ink, its gap drawn, not typed: «58%».)
    r.click(pos2(W - 20.0, H - 20.0));
    assert!(
        !r.all("58%").is_empty(),
        "{}",
        support::painted_text(&r.last)
    );
    assert!(!r.all("6ms · 10 %").is_empty());
    // Each change was its own undo step; three undos and the track has no feel.
    for _ in 0..3 {
        r.a.undo();
    }
    let (t, _) = r.ids();
    assert!(drumfeel::feel_of(r.a.project(), t).is_none());
}

#[test]
fn the_paint_tool_with_note_repeat_writes_a_rising_run_at_its_rate_in_one_undo_step() {
    let _g = turn();
    let mut r = Roll::open();
    // The toolbar's field opens the card; the card sets the rate, the gate and the ramp.
    r.click_words("Repeat 1/16");
    r.click_words("1/8");
    assert_eq!(r.a.settings.roll.drum_repeat, 2);
    r.click_words("Triplet");
    assert_eq!(r.a.settings.roll.drum_repeat, 3, "eighth triplets");
    r.click_words("Triplet");
    r.click_words("1/16");
    r.click_words("75 %");
    r.click_words("Rising");
    assert_eq!(r.a.settings.roll.drum_repeat, 4);
    assert_eq!(r.a.settings.roll.drum_repeat_gate, 75);
    assert_eq!(r.a.settings.roll.drum_repeat_vel, 1);
    assert!(!r.all("From 60 to 112").is_empty());
    r.click(pos2(W - 20.0, H - 20.0));
    // A Paint stroke along the low tom's row (empty) from beat 4 to past beat 5.
    let before = r.notes().len();
    r.a.piano_roll.tool = Tool::Paint;
    r.frame(vec![]);
    let rows = r.a.piano_roll.shown_rows();
    let key = *rows
        .iter()
        .find(|k| !matches!(**k, 36 | 38 | 42))
        .expect("an empty row");
    let from = r.a.piano_roll.point_of(key, 4.02).unwrap();
    let to = r.a.piano_roll.point_of(key, 5.1).unwrap();
    r.drag(from, to, 24);
    let run: Vec<Note> = r.notes().into_iter().filter(|n| n.pitch == key).collect();
    let starts: Vec<i64> = run.iter().map(|n| n.start.0).collect();
    let want: Vec<i64> = (0..5).map(|k| 4 * PPQ + k * PPQ / 4).collect();
    assert_eq!(starts, want, "a stroke at each sixteenth");
    assert!(
        run.iter().all(|n| n.length.0 == PPQ / 4 * 3 / 4),
        "75 % of a step"
    );
    let vels: Vec<u8> = run.iter().map(|n| n.velocity).collect();
    assert_eq!(vels.first(), Some(&60));
    assert_eq!(vels.last(), Some(&112));
    assert!(vels.windows(2).all(|w| w[0] < w[1]), "rising: {vels:?}");
    // One undo step takes the whole run away.
    r.a.undo();
    assert_eq!(r.notes().len(), before);
    // Repeat off: the same stroke paints the grid's cells, as before.
    r.a.settings.roll.drum_repeat = 0;
    r.drag(from, to, 24);
    let plain: Vec<Note> = r.notes().into_iter().filter(|n| n.pitch == key).collect();
    assert!(plain.iter().all(|n| n.velocity == 100), "as painted");
}

#[test]
fn a_kits_cc4_lane_is_the_hi_hat_openness_open_at_the_top() {
    let _g = turn();
    let mut r = Roll::open();
    let (t, c) = r.ids();
    r.a.piano_roll.vel_h = 260.0;
    assert!(views::piano_roll::lanes::add_lane(
        &mut r.a,
        t,
        c,
        LaneKind::Cc(drumfeel::OPENNESS_CC)
    ));
    r.frame(vec![]);
    r.frame(vec![]);
    let name = r.words("HI-HAT OPENNESS");
    let open = r.words("OPEN");
    let closed = r.words("CLOSED");
    assert!(open.top() < closed.top(), "open at the top");
    assert!(name.top() <= open.top() + 2.0);
    assert!(
        r.all("FOOT PEDAL").is_empty(),
        "not CC 4's plain name on a kit"
    );
}

#[test]
fn settings_appearance_chooses_how_a_rudiment_reads_and_shows_it() {
    let _g = turn();
    let mut r = Roll::open();
    r.settings = true;
    r.frame(vec![]);
    r.frame(vec![]);
    assert_eq!(r.a.settings.roll.drum_tech_look, 0, "A by default");
    let _ = r.words("Rudiments");
    r.click_words("The score's sign");
    assert_eq!(r.a.settings.roll.drum_tech_look, 1);
    r.click_words("Where they sound");
    assert_eq!(r.a.settings.roll.drum_tech_look, 0);
}
