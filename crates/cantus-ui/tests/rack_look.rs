//! Round 48 (ADR 0187) — the channel rack's calm rows the way a user reaches them:
//! `CantusApp::assemble`, the rack's own `show` fed pointer events frame by frame. The calm
//! rows are the default and the old ones a choice kept across a restart; every gesture of
//! the steps works in both; a melodic channel shows its notes, opens them, shows its steps;
//! a lane under a row sets its velocities and releases; the head's grid, velocity and
//! swing; more steps than fit scroll; a word is never cut.

mod support;

use cantus_core::inst::NativeSpec;
use cantus_core::play_profile::{tech, NoteTech, Tech};
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::{CentralView, Files};
use cantus_ui::kit::desk_tokens::{self, Touch, TrackColour};
use cantus_ui::views::channel_rack::look::{RackLook, Rows, StepColour};
use cantus_ui::views::channel_rack::{lane, RowKind};
use cantus_ui::views::device_chrome::{spot, Spot};
use cantus_ui::{views, CantusApp};
use egui::{pos2, vec2, Event, Modifiers, PointerButton, Pos2, Rect};
use std::path::Path;
use std::sync::OnceLock;

const W: f32 = 900.0;
const H: f32 = 600.0;
const LANE_H: f32 = 40.0;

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

const KIT: usize = 0;
const BASS: usize = 1;
const CHORDS: usize = 2;

/// A kit of two pads, a bass of one pitch, two chords — a bar of sixteenths — and `more`
/// channels with a step on every beat.
fn song(more: usize) -> Project {
    let mut p = Project::new("Rack");
    for i in 0..3 + more {
        let mut t = p.make_track(match i {
            KIT => "Kit".into(),
            BASS => "Bass".into(),
            CHORDS => "Chords".into(),
            n => format!("Channel {n}"),
        });
        let mut c = p.make_clip("Verse", Ticks::ZERO, Ticks::beats(4));
        let mut put = |p: &mut Project, step: i64, len: i64, pitch: u8, v: u8| {
            let n = p.make_note(Ticks::SIXTEENTH * step, Ticks::SIXTEENTH * len, pitch, v);
            c.notes.push(n);
        };
        match i {
            KIT => {
                let mut pads = PulsusParams::default().pads;
                pads.retain(|d| d.pitch == 36 || d.pitch == 38);
                t.instrument = InstrumentSpec::Pulsus(PulsusParams::of(pads));
                for s in [0, 8] {
                    put(&mut p, s, 1, 36, 100);
                }
            }
            BASS => {
                for s in [0, 3, 6] {
                    put(&mut p, s, 1, 40, 100);
                }
            }
            CHORDS => {
                for (s, root) in [(0, 60), (8, 65)] {
                    for third in [0, 4, 7] {
                        put(&mut p, s, 8, root + third, 90);
                    }
                }
            }
            _ => {
                for s in [0, 4, 8, 12] {
                    put(&mut p, s, 1, 60, 100);
                }
            }
        }
        c.notes.sort_by_key(|n| (n.start, n.pitch));
        t.clips.push(c);
        p.tracks.push(t);
    }
    p
}

fn assembled(p: Project) -> CantusApp {
    cantus_ui::i18n::default_thread_locale(cantus_ui::i18n::Locale::En);
    let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    let (engine, _proc) = EngineHandle::manual(48_000.0);
    CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false)
}

struct Rack {
    a: CantusApp,
    ctx: egui::Context,
    time: f64,
    size: egui::Vec2,
    mods: Modifiers,
    last: Vec<egui::epaint::ClippedShape>,
}

impl Rack {
    fn open(p: Project) -> Rack {
        Rack::open_on(p, BASS)
    }

    /// On the clip of track `on`.
    fn open_on(p: Project, on: usize) -> Rack {
        let mut a = assembled(p);
        a.settings.look.rack = RackLook::default();
        let t = &a.project().tracks[on];
        let (t, c) = (t.id, t.clips[0].id);
        a.select_clip(t, c);
        a.show_central(CentralView::ChannelRack);
        let mut r = Rack {
            a,
            ctx: support::ctx(),
            time: 0.0,
            size: vec2(W, H),
            mods: Modifiers::NONE,
            last: Vec::new(),
        };
        r.frames(3);
        r
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 1.0 / 60.0;
        let mut ev = vec![Event::ModifiersChanged(self.mods)];
        ev.extend(events);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            events: ev,
            time: Some(self.time),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let a = &mut self.a;
        let mut out = self.ctx.run_ui(input, |ui| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| views::channel_rack::show(a, ui));
        });
        out.textures_delta.clear();
        self.last = out.shapes;
    }

    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(vec![]);
        }
    }

    fn button(&mut self, at: Pos2, button: PointerButton, pressed: bool) {
        let modifiers = self.mods;
        self.frame(vec![
            Event::PointerMoved(at),
            Event::PointerButton {
                pos: at,
                button,
                pressed,
                modifiers,
            },
        ]);
    }

    fn press(&mut self, at: Pos2, button: PointerButton) {
        self.frame(vec![Event::PointerMoved(at)]);
        self.button(at, button, true);
        self.button(at, button, false);
        self.time += 1.0;
        self.frames(2);
    }

    fn click(&mut self, at: Pos2) {
        self.press(at, PointerButton::Primary);
    }

    fn alt_click(&mut self, at: Pos2) {
        self.mods = Modifiers::ALT;
        self.click(at);
        self.mods = Modifiers::NONE;
        self.frame(vec![]);
    }

    fn drag(&mut self, from: Pos2, to: Pos2) {
        self.frame(vec![Event::PointerMoved(from)]);
        self.button(from, PointerButton::Primary, true);
        for i in 1..=8 {
            let p = from + (to - from) * (i as f32 / 8.0);
            self.frame(vec![Event::PointerMoved(p)]);
        }
        self.button(to, PointerButton::Primary, false);
        self.time += 1.0;
        self.frames(2);
    }

    /// The middle of a step of a track's row (its first editable one).
    fn step(&self, track: usize, step: usize) -> Pos2 {
        let g = self.a.rack.geometry().expect("the rack drew");
        let row = g
            .rows
            .iter()
            .position(|r| r.track == track && r.lane.is_some())
            .expect("a row");
        g.cell(row, step).center()
    }

    fn key(&self, track: usize) -> Pos2 {
        let id = self.a.project().tracks[track].id;
        spot(&self.ctx, Spot::RackButton(id))
            .expect("a key")
            .center()
    }

    fn notes(&self, track: usize) -> Vec<Note> {
        self.a.project().tracks[track].clips[0].notes.clone()
    }

    /// The steps of a track's clip that a note starts on, with its pitch.
    fn played(&self, track: usize) -> Vec<(i64, u8)> {
        let mut v: Vec<(i64, u8)> = self
            .notes(track)
            .iter()
            .map(|n| (n.start.0 / Ticks::SIXTEENTH.0, n.pitch))
            .collect();
        v.sort_unstable();
        v
    }

    /// An open lane's point over a step, at a share of its bars' height.
    fn bar(&self, of: lane::Of, step: usize, level: f32) -> Pos2 {
        let g = self.a.rack.geometry().unwrap();
        let (_, r) = self
            .a
            .rack
            .lane_rects
            .iter()
            .find(|(o, _)| *o == of)
            .expect("the lane is open");
        let x = g.cell(0, step).center().x;
        pos2(x, r.top() + r.height() / LANE_H * (33.0 - 26.0 * level))
    }

    fn id(&self, track: usize) -> TrackId {
        self.a.project().tracks[track].id
    }

    /// Every word painted last frame and where.
    fn words(&self) -> Vec<(String, Rect)> {
        fn walk(s: &egui::Shape, out: &mut Vec<(String, Rect)>) {
            match s {
                egui::Shape::Text(t) => out.push((
                    t.galley.text().into(),
                    Rect::from_min_size(t.pos, t.galley.size()),
                )),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for s in &self.last {
            walk(&s.shape, &mut out);
        }
        out
    }

    fn word(&self, w: &str) -> Rect {
        let words = self.words();
        let found = words.iter().find(|(t, _)| t == w);
        found
            .unwrap_or_else(|| panic!("«{w}» is not on screen: {words:?}"))
            .1
    }
}

#[test]
fn the_calm_rows_are_the_default_and_the_old_ones_a_choice_that_is_kept() {
    let _g = turn();
    std::fs::write(
        data().join("settings.json"),
        r#"{"audio_setup":{"setup_done":true},"look":{"mute_on":"Grey"}}"#,
    )
    .unwrap();
    let a = assembled(song(0));
    assert_eq!(a.settings.look.rack.rows, Rows::Calm, "an older file");
    // r51:desk — a lit step wears its channel's colour by default (board «Pasos en su color»).
    assert_eq!(a.settings.look.rack.steps, StepColour::Channel);
    let mut r = Rack::open(song(0));
    let row = |r: &Rack| r.a.rack.geometry().unwrap().rows[0].height;
    assert_eq!(row(&r), 34.0);
    let mut next = r.a.settings.look.clone();
    next.rack.rows = Rows::Classic;
    views::owner_look::set(&mut r.a, next);
    r.frames(2);
    assert_eq!(row(&r), 30.0, "the old rows' own height");
    let again = assembled(song(0));
    assert_eq!(again.settings.look.rack.rows, Rows::Classic, "kept");
    let mut next = r.a.settings.look.clone();
    next.rack = RackLook::default();
    views::owner_look::set(&mut r.a, next);
    // A height the user zoomed to is left alone.
    r.a.rack.row_h = 40.0;
    r.frames(2);
    assert_eq!(row(&r), 40.0);
}

#[test]
fn steps_are_drawn_rubbed_out_and_painted_in_both_looks() {
    let _g = turn();
    for rows in Rows::ALL {
        let mut r = Rack::open(song(0));
        r.a.settings.look.rack.rows = rows;
        r.frames(2);
        let before = r.a.project().tracks.clone();
        r.click(r.step(BASS, 1));
        assert!(r.played(BASS).contains(&(1, 40)), "{rows:?}");
        assert_eq!(r.a.project().tracks[BASS].clips[0].notes.len(), 4);
        r.press(r.step(BASS, 1), PointerButton::Secondary);
        assert_eq!(r.played(BASS), vec![(0, 40), (3, 40), (6, 40)], "{rows:?}");
        r.drag(r.step(BASS, 9), r.step(BASS, 12));
        let painted: Vec<i64> = r.played(BASS).iter().map(|n| n.0).collect();
        assert_eq!(painted, vec![0, 3, 6, 9, 10, 11, 12], "{rows:?}");
        for _ in 0..3 {
            r.a.undo();
        }
        assert_eq!(r.a.project().tracks, before, "{rows:?}");
        // Every step's cap is over its own cell: each aims at itself.
        for s in 0..16 {
            let g = r.a.rack.geometry().unwrap();
            assert!(g
                .cell(0, s)
                .contains(pos2(r.step(KIT, s).x, g.cell(0, s).center().y)));
        }
    }
}

#[test]
fn a_kits_pads_keep_the_columns_and_its_row_counts_the_ones_that_play() {
    let _g = turn();
    let mut r = Rack::open(song(0));
    assert!(r.word("1 of 2").is_positive(), "one of its two pads plays");
    let g = r.a.rack.geometry().unwrap();
    assert_eq!(g.rows[1].kind, RowKind::Pad);
    // A hit on the other pad: two of two.
    let at = g.cell(1, 4).center();
    r.click(at);
    r.word("2 of 2");
    // Its arrow folds it.
    let (_, fold) = r.a.rack.kit_folds[0];
    r.click(fold.center());
    assert_eq!(r.a.rack.geometry().unwrap().rows[1].track, BASS);
}

#[test]
fn a_melodic_channel_shows_its_notes_opens_them_and_shows_its_steps() {
    let _g = turn();
    let mut r = Rack::open(song(0));
    let before = r.a.project().tracks.clone();
    // A click, a right click and a drag over its notes change nothing…
    r.press(r.step(CHORDS, 2), PointerButton::Secondary);
    r.drag(r.step(CHORDS, 9), r.step(CHORDS, 13));
    assert_eq!(r.a.project().tracks, before);
    // …and the click opened them in the piano roll.
    r.a.show_central(CentralView::ChannelRack);
    r.click(r.step(CHORDS, 2));
    assert_eq!(r.a.project().tracks, before);
    assert_eq!(r.a.central, CentralView::PianoRoll);
    assert_eq!(r.a.selected_track, Some(r.id(CHORDS)));
    // Alt+click: its steps, the root's alone.
    r.a.show_central(CentralView::ChannelRack);
    r.frames(2);
    r.alt_click(r.step(CHORDS, 2));
    assert!(r.a.rack.as_steps.contains(&r.id(CHORDS)));
    assert_eq!(
        r.a.project().tracks,
        before,
        "a way of looking, not an edit"
    );
    r.word("STEPS");
    r.click(r.step(CHORDS, 2));
    assert!(r.played(CHORDS).contains(&(2, 60)), "the root");
    r.press(r.step(CHORDS, 0), PointerButton::Secondary);
    let chord: Vec<u8> = r
        .played(CHORDS)
        .iter()
        .filter(|n| n.0 == 0)
        .map(|n| n.1)
        .collect();
    assert_eq!(chord, vec![64, 67], "the root alone was rubbed out");
    r.alt_click(r.step(CHORDS, 5));
    assert!(r.a.rack.as_steps.is_empty(), "its notes again");
}

#[test]
fn a_lane_opens_under_any_row_and_sets_velocity_and_release() {
    let _g = turn();
    let mut r = Rack::open(song(0));
    let top = |r: &Rack, t: usize| {
        let g = r.a.rack.geometry().unwrap();
        g.rows.iter().find(|x| x.track == t).unwrap().top
    };
    let (bass, chords) = ((r.id(BASS), None), (r.id(CHORDS), None));
    let was = top(&r, CHORDS);
    r.alt_click(r.key(BASS));
    assert_eq!(top(&r, CHORDS) - was, LANE_H, "the rows under it make room");
    r.alt_click(r.key(CHORDS));
    assert_eq!(r.a.rack.lane_rects.len(), 2, "several at once");
    let before = r.a.project().tracks.clone();

    // A press: the step's notes at the pointer's height. A step without a note: nothing.
    r.click(r.bar(bass, 3, 0.5));
    let v: Vec<u8> = r.notes(BASS).iter().map(|n| n.velocity).collect();
    assert_eq!(v, vec![100, 64, 100]);
    r.click(r.bar(bass, 4, 1.0));
    assert_eq!(r.notes(BASS).len(), 3);
    r.a.undo();
    assert_eq!(r.a.project().tracks, before, "one undo");
    // A drag across them, along the line the hand drew: one undo.
    r.drag(r.bar(bass, 0, 1.0), r.bar(bass, 6, 0.0));
    let v: Vec<u8> = r.notes(BASS).iter().map(|n| n.velocity).collect();
    assert!(v[0] > 120 && (50..80).contains(&v[1]) && v[2] <= 2, "{v:?}");
    r.a.undo();
    assert_eq!(r.a.project().tracks, before);
    // The right button gives back a fresh step's.
    r.click(r.bar(bass, 3, 0.5));
    r.press(r.bar(bass, 3, 0.5), PointerButton::Secondary);
    assert_eq!(r.a.project().tracks, before);

    // A chord keeps its notes' distances; the loudest takes the value.
    let (t, c) = (r.id(CHORDS), r.a.project().tracks[CHORDS].clips[0].id);
    let mut notes = r.notes(CHORDS);
    notes.truncate(1);
    notes[0].velocity = 60;
    assert!(r.a.exec(Command::SetNotes {
        track: t,
        clip: c,
        notes
    }));
    r.frames(1);
    r.click(r.bar(chords, 0, 1.0));
    let v: Vec<u8> = r.notes(CHORDS).iter().take(3).map(|n| n.velocity).collect();
    assert_eq!(v, vec![97, 127, 127]);

    // Release.
    let at = r.word("Velocity");
    // (The head's own «Velocity» is above it.)
    let words = r.words();
    let at = words
        .iter()
        .filter(|(w, _)| w == "Velocity")
        .map(|(_, x)| *x)
        .find(|x| x.top() > at.bottom())
        .expect("the lane's chooser");
    r.click(at.center());
    r.click(r.word("Release").center());
    let (_, kind) = r.a.rack.lanes[0];
    assert_eq!(kind, lane::Kind::Release);
    r.click(r.bar(bass, 0, 0.5));
    assert_eq!(r.notes(BASS)[0].release, 64);
    assert_eq!(r.notes(BASS)[0].velocity, 100);
    // Alt+click closes it; it was never the song's.
    r.alt_click(r.key(BASS));
    assert_eq!(r.a.rack.lanes.len(), 1);
}

/// The round's integrated review: a lane's stroke is the left button's or the right's. A
/// middle-button drag over the bars (a pan) rewrote every velocity it passed.
#[test]
fn a_middle_button_drag_over_a_lane_edits_nothing() {
    let _g = turn();
    let mut r = Rack::open(song(0));
    let bass = (r.id(BASS), None);
    r.alt_click(r.key(BASS));
    let before = r.a.project().tracks.clone();
    let (from, to) = (r.bar(bass, 0, 0.9), r.bar(bass, 6, 0.1));
    r.frame(vec![Event::PointerMoved(from)]);
    r.button(from, PointerButton::Middle, true);
    for i in 1..=8 {
        let p = from + (to - from) * (i as f32 / 8.0);
        r.frame(vec![Event::PointerMoved(p)]);
    }
    r.button(to, PointerButton::Middle, false);
    r.frames(2);
    assert_eq!(r.a.project().tracks, before, "a pan edits nothing");
    // And the left button's stroke after it is whole.
    r.drag(r.bar(bass, 0, 0.5), r.bar(bass, 6, 0.5));
    let v: Vec<u8> = r.notes(BASS).iter().map(|n| n.velocity).collect();
    assert_eq!(v, vec![64, 64, 64]);
    // The middle button pressed while the left one draws changes nothing of its own.
    r.a.undo();
    assert_eq!(r.a.project().tracks, before);
}

/// A lane's stroke keeps the pitch it was pressed on: a lower note that comes while it is
/// held (a take, an agent) does not turn the stroke to it.
#[test]
fn a_lane_stroke_keeps_the_pitch_it_was_pressed_on() {
    let _g = turn();
    let mut r = Rack::open(song(0));
    let chords = (r.id(CHORDS), None);
    r.a.rack.as_steps.insert(chords.0);
    r.alt_click(r.key(CHORDS));
    let at = r.bar(chords, 0, 0.5);
    r.frame(vec![Event::PointerMoved(at)]);
    r.button(at, PointerButton::Primary, true);
    let clip = r.a.project().tracks[CHORDS].clips[0].id;
    let low = NoteId(9_999);
    let n = Note {
        id: low,
        start: Ticks::SIXTEENTH * 4,
        pitch: 50,
        velocity: 90,
        ..r.notes(CHORDS)[0].clone()
    };
    assert!(r.a.exec(Command::InsertNotes {
        track: chords.0,
        clip,
        notes: vec![n],
    }));
    let end = r.bar(chords, 5, 1.0);
    for i in 1..=8 {
        let p = at + (end - at) * (i as f32 / 8.0);
        r.frame(vec![Event::PointerMoved(p)]);
    }
    let back = r.bar(chords, 0, 1.0);
    r.frame(vec![Event::PointerMoved(back)]);
    r.button(back, PointerButton::Primary, false);
    r.frames(2);
    let of = |id: NoteId| {
        r.notes(CHORDS)
            .iter()
            .find(|n| n.id == id)
            .unwrap()
            .velocity
    };
    assert_eq!(of(low), 90, "the new root is not what the hand pressed");
    let root = r.notes(CHORDS);
    let root = root.iter().find(|n| n.pitch == 60).unwrap();
    assert_eq!(root.velocity, 127, "the pressed pitch took the stroke");
}

#[test]
fn the_head_sets_the_grid_the_velocity_and_the_swing() {
    let _g = turn();
    let mut r = Rack::open(song(0));
    let before = r.a.project().tracks.clone();
    // The velocity: dragged up; the next step gets it.
    let v = r.word("100");
    r.drag(v.center(), v.center() - vec2(0.0, 40.0));
    assert!(r.a.rack.velocity > 110, "{}", r.a.rack.velocity);
    r.click(r.step(BASS, 1));
    assert_eq!(
        r.notes(BASS).iter().map(|n| n.velocity).max(),
        Some(r.a.rack.velocity)
    );
    r.a.undo();
    // The swing: a knob, one undo, every clip of the pattern.
    let label = r.word("Swing");
    let knob = pos2(label.right() + 16.0, label.center().y);
    r.drag(knob, knob - vec2(0.0, 60.0));
    let groove = r.a.project().tracks[BASS].clips[0].groove.expect("a swing");
    assert!(matches!(groove.source, GrooveSource::Swing { percent, .. } if percent > 50));
    assert_eq!(r.a.project().tracks[KIT].clips[0].groove, Some(groove));
    r.a.undo();
    assert_eq!(r.a.project().tracks, before, "one undo");
    // The grid's list.
    r.frames(1);
    r.click(r.word("1/16").center());
    r.click(r.word("1/8").center());
    assert_eq!(r.a.rack.grid, Ticks::EIGHTH);
    assert_eq!(r.a.rack.geometry().unwrap().steps, 8);
}

#[test]
fn more_steps_than_fit_scroll_and_no_word_is_cut() {
    let _g = turn();
    for lang in [cantus_ui::i18n::Locale::En, cantus_ui::i18n::Locale::Es] {
        for (w, steps) in [(900.0, 16usize), (560.0, 64), (430.0, 64)] {
            let mut p = song(0);
            for t in &mut p.tracks {
                t.clips[0].length = Ticks::SIXTEENTH * steps as i64;
            }
            let mut r = Rack::open(p);
            cantus_ui::i18n::set_thread_locale(lang);
            r.size.x = w;
            r.frames(4);
            cantus_ui::kit::text::probe::start();
            r.frame(vec![]);
            let cut = cantus_ui::kit::text::probe::take();
            cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
            assert!(cut.is_empty(), "{lang:?} {w}: {cut:?}");
            let g = r.a.rack.geometry().unwrap();
            assert_eq!(g.steps, steps);
            let right = w - 12.0;
            assert!(g.cell(0, 0).left() >= g.grid_left - 0.5);
            if steps > 16 {
                // The wheel over the grid, sideways: the last step comes into view.
                let at = g.cell(1, 1).center();
                r.frame(vec![Event::PointerMoved(at)]);
                for _ in 0..40 {
                    r.frame(vec![Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: vec2(-200.0, 0.0),
                        phase: egui::TouchPhase::Move,
                        modifiers: Modifiers::NONE,
                    }]);
                }
                r.frames(20);
            }
            let g = r.a.rack.geometry().unwrap();
            let last = g.cell(0, steps - 1);
            assert!(
                last.right() <= right + 0.5,
                "{lang:?} {w}: the last of {steps} steps ends at {} of {right}",
                last.right()
            );
        }
    }
}

// ---- r48:kits — the round's review of the rack -------------------------------------------

/// A row scrolled under the rows' top is not under the head's hand: a click there is the
/// head's alone, in a one-bar pattern (whose head stands right on the rows).
#[test]
fn a_row_scrolled_under_the_head_takes_no_click() {
    let _g = turn();
    let mut r = Rack::open(song(24));
    let before = r.a.selected_track;
    let channel = 3;
    let key = spot(&r.ctx, Spot::RackButton(r.id(channel))).expect("a key");
    let top = r.a.rack.geometry().unwrap().grid_top;
    // Its key's middle six points over the rows' top: in the head.
    r.a.rack.scroll_y = key.center().y - top + 6.0;
    r.frames(2);
    let key = spot(&r.ctx, Spot::RackButton(r.id(channel))).expect("a key");
    let at = pos2(key.center().x, top - 6.0);
    assert!(key.contains(at), "{key:?} {at:?}");
    r.click(at);
    assert_eq!(r.a.selected_track, before, "a hidden row took the click");
    // And nothing of the rows is painted over the head.
    let over = Rect::from_min_max(pos2(0.0, 0.0), pos2(key.right(), top - 1.0));
    let words = r.words();
    let hidden = words
        .iter()
        .find(|(w, x)| w.starts_with("Channel") && over.contains(x.center()));
    if let Some((w, x)) = hidden {
        let clipped = r.last.iter().all(|c| {
            c.clip_rect.top() >= top - 1.0
                || !matches!(&c.shape, egui::Shape::Text(t) if t.galley.text() == w)
        });
        assert!(clipped, "«{w}» at {x:?} over the head");
    }
}

/// A stroke that rubs out a melodic channel's steps rubs out the note it was pressed on
/// and no other, when the last of that note is gone.
#[test]
fn an_erasing_stroke_keeps_to_the_note_it_began_on() {
    let _g = turn();
    for button in [PointerButton::Secondary, PointerButton::Primary] {
        let mut r = Rack::open(song(0));
        let (t, c) = (r.id(CHORDS), r.a.project().tracks[CHORDS].clips[0].id);
        let mut notes = r.notes(CHORDS);
        notes.sort_by_key(|n| (n.start, n.pitch));
        // Low at the start, a higher one at the fifth step, higher still at the ninth.
        let ids: Vec<_> = notes.iter().skip(3).map(|n| n.id).collect();
        assert!(r.a.exec(Command::RemoveNotes {
            track: t,
            clip: c,
            ids
        }));
        for (i, n) in notes.iter_mut().take(3).enumerate() {
            n.start = Ticks::SIXTEENTH * (4 * i as i64);
        }
        notes.truncate(3);
        assert!(r.a.exec(Command::SetNotes {
            track: t,
            clip: c,
            notes
        }));
        r.frames(2);
        r.alt_click(r.step(CHORDS, 2));
        assert_eq!(r.played(CHORDS), vec![(0, 60), (4, 64), (8, 67)]);
        let (a, b) = (r.step(CHORDS, 0), r.step(CHORDS, 10));
        if button == PointerButton::Primary {
            r.mods = Modifiers::COMMAND | Modifiers::CTRL;
        }
        r.frame(vec![Event::PointerMoved(a)]);
        r.button(a, button, true);
        for i in 0..=40 {
            let p = a + (b - a) * (i as f32 / 40.0);
            r.frame(vec![Event::PointerMoved(p)]);
        }
        r.button(b, button, false);
        r.mods = Modifiers::NONE;
        r.frames(2);
        assert_eq!(r.played(CHORDS), vec![(4, 64), (8, 67)], "{button:?}");
    }
}

/// Alt and the wheel over a channel that shows its notes change nothing: there is no step
/// under the pointer to change.
#[test]
fn the_wheel_over_a_channels_notes_leaves_their_velocities() {
    let _g = turn();
    let mut r = Rack::open(song(0));
    let wheel = |r: &mut Rack, at: Pos2| {
        r.frame(vec![Event::PointerMoved(at)]);
        r.mods = Modifiers::ALT;
        for _ in 0..12 {
            r.frame(vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -40.0),
                phase: egui::TouchPhase::Move,
                modifiers: Modifiers::ALT,
            }]);
        }
        r.mods = Modifiers::NONE;
        r.frames(8);
    };
    let before = r.notes(CHORDS);
    let at = r.step(CHORDS, 0);
    wheel(&mut r, at);
    assert_eq!(r.notes(CHORDS), before);
    // Over a step it is what it was.
    let before = r.notes(BASS);
    let at = r.step(BASS, 0);
    wheel(&mut r, at);
    assert_ne!(r.notes(BASS), before);
}

/// A channel with notes in the pattern and a recording too is drawn by its notes: its
/// steps are still there to click.
#[test]
fn a_channel_with_notes_and_a_recording_shows_its_steps() {
    let _g = turn();
    let mut p = song(0);
    let id = cantus_core::AudioSourceId(p.alloc_id());
    p.audio_pool.push(cantus_core::AudioSource {
        id,
        name: "take".into(),
        path: "take.wav".into(),
        sample_rate: 48_000,
        channels: 1,
        frames: 96_000,
        sha256: None,
        recorded: true,
    });
    let clip = p.make_audio_clip("take", id, Ticks::ZERO, Ticks::beats(4));
    p.tracks[BASS].clips.push(clip);
    let mut r = Rack::open(p);
    r.click(r.step(BASS, 1));
    assert!(r.played(BASS).contains(&(1, 40)), "{:?}", r.played(BASS));
}

/// The head's velocity: a notch of the wheel is one step of it, however many frames the
/// wheel's motion is smoothed over.
#[test]
fn a_notch_over_the_head_s_velocity_is_one_step() {
    let _g = turn();
    let mut r = Rack::open(song(0));
    let at = r.word("100").center();
    let notch = |r: &mut Rack, lines: f32| {
        r.frame(vec![Event::PointerMoved(at)]);
        r.frame(vec![Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: vec2(0.0, lines),
            phase: egui::TouchPhase::Move,
            modifiers: Modifiers::NONE,
        }]);
        r.frames(30);
    };
    notch(&mut r, 1.0);
    assert_eq!(r.a.rack.velocity, 101);
    notch(&mut r, -1.0);
    notch(&mut r, -1.0);
    assert_eq!(r.a.rack.velocity, 99);
}

/// The swing's knob by an arrow key: a step of what the song keeps, fine or not — a
/// hundredth of the knob rounds back to where it was.
#[test]
fn an_arrow_key_turns_the_swing_a_step() {
    let _g = turn();
    let mut r = Rack::open(song(0));
    let percent = |r: &Rack| match r.a.project().tracks[BASS].clips[0].groove {
        Some(g) => match g.source {
            GrooveSource::Swing { percent, .. } => percent,
            _ => 0,
        },
        None => 50,
    };
    let press = |r: &mut Rack, key: egui::Key, mods: Modifiers| {
        r.mods = mods;
        for pressed in [true, false] {
            r.frame(vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: mods,
            }]);
        }
        r.mods = Modifiers::NONE;
        r.frames(2);
    };
    // Tab goes round the rack's controls to the knob.
    for _ in 0..120 {
        press(&mut r, egui::Key::Tab, Modifiers::NONE);
        press(&mut r, egui::Key::ArrowUp, Modifiers::NONE);
        if percent(&r) != 50 {
            break;
        }
    }
    assert_eq!(percent(&r), 51, "one press, one step");
    press(&mut r, egui::Key::ArrowUp, Modifiers::SHIFT);
    assert_eq!(percent(&r), 52, "a fine one too");
    press(&mut r, egui::Key::ArrowDown, Modifiers::NONE);
    assert_eq!(percent(&r), 51);
}

/// Down to nought and up again, the pattern swings the grid it swung, with the accents it
/// had.
#[test]
fn a_swing_taken_to_nought_keeps_the_rest_of_its_groove() {
    let _g = turn();
    let mut p = song(0);
    let mut groove = cantus_core::ClipGroove::new(GrooveSource::Swing {
        grid: cantus_core::SwingGrid::Eighths,
        percent: 60,
    });
    groove.velocity = 0.5;
    p.tracks[BASS].clips[0].groove = Some(groove);
    let mut r = Rack::open(p);
    let label = r.word("Swing");
    let knob = pos2(label.right() + 16.0, label.center().y);
    let floor = knob + vec2(0.0, 200.0);
    r.frame(vec![Event::PointerMoved(knob)]);
    r.button(knob, PointerButton::Primary, true);
    for i in 1..=8 {
        let p = knob + (floor - knob) * (i as f32 / 8.0);
        r.frame(vec![Event::PointerMoved(p)]);
    }
    let now = r.a.project().tracks[BASS].clips[0].groove;
    assert!(
        now.is_none_or(|g| matches!(g.source, GrooveSource::Swing { percent: 50, .. })),
        "{now:?}"
    );
    for i in 1..=8 {
        r.frame(vec![Event::PointerMoved(
            floor - vec2(0.0, 10.0 * i as f32),
        )]);
    }
    r.button(floor - vec2(0.0, 80.0), PointerButton::Primary, false);
    r.frames(2);
    let now = r.a.project().tracks[BASS].clips[0].groove.expect("a swing");
    assert!(
        matches!(now.source, GrooveSource::Swing { grid: cantus_core::SwingGrid::Eighths, percent } if percent > 50),
        "{now:?}"
    );
    assert_eq!(now.velocity, 0.5);
}

/// The lanes of rows that are gone (a kit's pad, when the channel plays something else now)
/// leave no room under the last row.
#[test]
fn lanes_of_rows_that_are_gone_take_no_room() {
    let _g = turn();
    let floor = |lanes: usize| {
        let mut r = Rack::open(song(30));
        let id = r.id(KIT);
        for pitch in 0..lanes {
            let of = (id, Some(100 + pitch as u8));
            r.a.rack.lanes.push((of, lane::Kind::Velocity));
        }
        r.frames(1);
        r.a.rack.scroll_y = 100_000.0;
        r.frames(2);
        r.a.rack.scroll_y
    };
    assert_eq!(floor(6), floor(0));
}

/// A kit's «2 of 8» is said in the interface's language, at once when it changes.
#[test]
fn a_kit_s_count_follows_the_language() {
    let _g = turn();
    let mut r = Rack::open(song(0));
    r.word("1 of 2");
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::Es);
    r.frames(2);
    let words = r.words();
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    assert!(words.iter().any(|(w, _)| w == "1 de 2"), "{words:?}");
}

/// The picture of the rack, as the app paints it.
fn picture(r: &mut Rack, size: egui::Vec2) -> cantus_ui::raster::Canvas {
    let a = &mut r.a;
    cantus_ui::raster::shoot(&r.ctx, size, 1.0, 3, None, |ui| {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| views::channel_rack::show(a, ui));
    })
}

fn near(a: [u8; 4], b: egui::Color32, by: u8) -> bool {
    a[0].abs_diff(b.r()) <= by && a[1].abs_diff(b.g()) <= by && a[2].abs_diff(b.b()) <= by
}

#[test]
fn the_track_colour_tints_the_keys_and_the_step_colour_the_steps() {
    let _g = turn();
    let mut r = Rack::open(song(1));
    let t = cantus_ui::kit::Style::current().t;
    let d = desk_tokens::of(&t);
    let color = r.a.project().tracks[CHORDS].color;
    let hue = d.hue(cantus_ui::theme::track_color(color));
    let mut seen = Vec::new();
    for level in TrackColour::ALL {
        let mut next = r.a.settings.look.clone();
        next.desk.track_colour = level;
        views::owner_look::set(&mut r.a, next);
        let shot = picture(&mut r, vec2(W, H));
        let f = d.key_at(hue, level, false, Touch::Rest);
        let key = spot(&r.ctx, Spot::RackButton(r.id(CHORDS))).unwrap();
        // Between its name and its end, at the middle of its face.
        let at = shot.pixel((key.right() - 6.0) as usize, key.center().y as usize);
        let mid = cantus_ui::kit::color::mix(f.high, f.low, 0.5);
        assert!(near(at, mid, 6), "{level:?}: {at:?}, {mid:?}");
        seen.push(at);
        // The rows stay plain.
        let plain = shot.pixel(2, key.center().y as usize);
        assert!(near(plain, t.panel, 1), "{level:?}: {plain:?}");
    }
    seen.dedup();
    assert_eq!(seen.len(), 3, "three levels, three keys: {seen:?}");
    let mut lit = Vec::new();
    for colour in StepColour::ALL {
        let mut next = r.a.settings.look.clone();
        next.desk.track_colour = TrackColour::default();
        next.rack.steps = colour;
        views::owner_look::set(&mut r.a, next);
        let shot = picture(&mut r, vec2(W, H));
        let at = r.step(BASS, 0);
        let bass = r.a.project().tracks[BASS].color;
        let k = d.track(d.hue(cantus_ui::theme::track_color(bass)));
        let want = match colour {
            StepColour::Accent => d.step_lit,
            StepColour::Channel => k.step_lit,
        };
        let px = shot.pixel(at.x as usize, at.y as usize);
        assert!(near(px, want, 2), "{colour:?}: {px:?}, {want:?}");
        lit.push(px);
    }
    assert_ne!(lit[0], lit[1]);
    let mut next = r.a.settings.look.clone();
    next.rack = RackLook::default();
    views::owner_look::set(&mut r.a, next);
}

/// r51:desk — the colour of the bass's lit steps as the rack draws them by default: its
/// channel's (board «Pasos en su color»).
fn bass_lit(r: &Rack) -> egui::Color32 {
    let d = desk_tokens::of(&cantus_ui::kit::Style::current().t);
    let bass = r.a.project().tracks[BASS].color;
    d.track(d.hue(cantus_ui::theme::track_color(bass))).step_lit
}

#[test]
fn a_rudiment_is_drawn_in_its_step() {
    let _g = turn();
    let mut r = Rack::open(song(0));
    let at = r.step(BASS, 0);
    let plain = picture(&mut r, vec2(W, H));
    let lit = bass_lit(&r);
    let lit_in = |c: &cantus_ui::raster::Canvas| {
        let y = (at.y + 6.0) as usize;
        (0..26)
            .filter(|i| near(c.pixel((at.x - 13.0) as usize + i, y), lit, 8))
            .count()
    };
    let whole = lit_in(&plain);
    for id in [tech::FLAM, tech::DRAG, tech::RUFF, tech::ROLL] {
        let (t, c) = (r.id(BASS), r.a.project().tracks[BASS].clips[0].id);
        let mut n = r.notes(BASS)[0].clone();
        n.tech = Some(NoteTech::EMPTY.with(Tech::with(id, 0)));
        r.a.exec(Command::SetNotes {
            track: t,
            clip: c,
            notes: vec![n],
        });
        let drawn = picture(&mut r, vec2(W, H));
        let now = lit_in(&drawn);
        assert!(now < whole, "{id:?}: {now} lit of {whole}: no gap in it");
    }
}

/// r48:motor (ADR 0188): a step that may not play loses the corner of its fill, at the
/// fill's top; one that repeats is cut in as many blocks, four at most.
#[test]
fn a_chance_and_repeats_are_drawn_in_their_step() {
    use cantus_core::note_step::NoteStep;
    let _g = turn();
    let mut r = Rack::open(song(0));
    let at = r.step(BASS, 0);
    let lit = bass_lit(&r);
    let mut drawn = |chance: u8, repeat: u8| {
        let (t, c) = (r.id(BASS), r.a.project().tracks[BASS].clips[0].id);
        let mut n = r.notes(BASS)[0].clone();
        n.step = NoteStep {
            chance,
            repeat,
            ..NoteStep::PLAIN
        }
        .stored();
        r.a.exec(Command::SetNotes {
            track: t,
            clip: c,
            notes: vec![n],
        });
        let p = picture(&mut r, vec2(W, H));
        // The lit points of the step: each row of points, from the left.
        let (x0, y0) = ((at.x - 20.0) as usize, (at.y - 16.0) as usize);
        (0..32)
            .map(|y| {
                (0..40)
                    .map(|x| near(p.pixel(x0 + x, y0 + y), lit, 8))
                    .collect()
            })
            .collect::<Vec<Vec<bool>>>()
    };
    let half = |p: &[Vec<bool>], right: bool| -> usize {
        let side = p
            .iter()
            .flat_map(|r| if right { &r[20..] } else { &r[..20] });
        side.filter(|l| **l).count()
    };
    let plain = drawn(100, 1);
    let cut = drawn(60, 1);
    assert_eq!(half(&plain, false), half(&cut, false), "its left is whole");
    let gone = half(&plain, true) - half(&cut, true);
    assert!((14..36).contains(&gone), "a 7-pt corner: {gone} points");
    let low = |p: &[Vec<bool>]| p[22].clone();
    assert_eq!(low(&plain), low(&cut), "its foot is whole");
    // The blocks of a row of points: runs of lit ones.
    let blocks = |p: &[Vec<bool>]| {
        let row = low(p);
        (0..row.len())
            .filter(|i| row[*i] && (*i == 0 || !row[i - 1]))
            .count()
    };
    assert_eq!(blocks(&plain), 1);
    for (repeat, shown) in [(2, 2), (3, 3), (4, 4), (8, 4)] {
        assert_eq!(blocks(&drawn(100, repeat)), shown, "\u{d7}{repeat}");
    }
}

#[test]
#[ignore = "a measurement"]
fn frame_cost_of_the_two_looks() {
    let _g = turn();
    for channels in [16usize, 100] {
        let mut r = Rack::open(song(channels - 3));
        r.size = vec2(1600.0, 1000.0);
        r.a.rack.row_h = 16.0;
        let mut cost = [Vec::new(), Vec::new()];
        for round in 0..8 {
            for (i, rows) in [Rows::Classic, Rows::Calm].into_iter().enumerate() {
                r.a.settings.look.rack.rows = rows;
                r.a.rack.row_h = if channels > 16 { 16.0 } else { 34.0 };
                r.frames(10);
                let t = std::time::Instant::now();
                r.frames(60);
                if round > 0 {
                    cost[i].push(t.elapsed().as_secs_f64() * 1000.0 / 60.0);
                }
            }
        }
        for v in &mut cost {
            v.sort_by(f64::total_cmp);
        }
        let mid = |v: &[f64]| v[v.len() / 2];
        let (classic, calm) = (mid(&cost[0]), mid(&cost[1]));
        eprintln!(
            "a frame of the rack, {channels} channels: classic {classic:.3} ms, calm \
             {calm:.3} ms ({:.2}x)",
            calm / classic
        );
    }
}

/// A Tympanum, an Exemplar that plays as a kit and a drum machine the user named: each
/// with a kick, a snare and a hat. What follows is the same for all three, and for Pulsus.
fn kits() -> Project {
    let mut p = Project::new("Kits");
    let mut sampler = NativeSpec::new(InstrumentKind::Sampler);
    sampler.params.insert("kit".into(), 1.0);
    for (zone, key) in [(1, 36.0), (2, 38.0), (3, 42.0)] {
        for (k, v) in [("gen", 1.0), ("lo", key), ("hi", key), ("root", key)] {
            sampler.params.insert(format!("z{zone}.{k}"), v);
        }
    }
    let mut pads = PulsusParams::default().pads;
    pads.retain(|d| [36, 38, 42].contains(&d.pitch));
    for (name, inst) in [
        (
            "Tympanum",
            InstrumentSpec::Native(NativeSpec::new(InstrumentKind::AcousticDrums)),
        ),
        ("Samples", InstrumentSpec::Native(sampler)),
        (
            "Machine",
            InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Wavetable)),
        ),
        ("Pulsus", InstrumentSpec::Pulsus(PulsusParams::of(pads))),
    ] {
        let mut t = p.make_track(name);
        t.instrument = inst;
        if name == "Machine" {
            t.score.drum_names = [(36, "Boom"), (38, "Crack"), (42, "Tick")]
                .map(|(key, name)| cantus_core::notation::DrumName {
                    key,
                    name: name.into(),
                })
                .to_vec();
        }
        let mut c = p.make_clip("Beat", Ticks::ZERO, Ticks::beats(4));
        for (s, k) in [(0, 36), (4, 38), (8, 42)] {
            let n = p.make_note(Ticks::SIXTEENTH * s, Ticks::SIXTEENTH, k, 100);
            c.notes.push(n);
        }
        t.clips.push(c);
        p.tracks.push(t);
    }
    p
}

impl Rack {
    /// The kit `track`'s pad row that plays `pitch`: its row, the lamp's and the key's
    /// places. Every other kit is folded, so that it is on screen.
    fn pad(&mut self, track: usize, pitch: u8) -> (usize, Pos2, Pos2) {
        let ids: Vec<_> = self.a.project().tracks.iter().map(|t| t.id).collect();
        for (i, id) in ids.iter().enumerate() {
            if i == track {
                self.a.rack.folded.remove(id);
            } else {
                self.a.rack.folded.insert(*id);
            }
        }
        self.a.rack.reveal_track(ids[track]);
        self.frames(2);
        let axis = self.axis(track);
        let g = self.a.rack.geometry().unwrap();
        let row = g
            .rows
            .iter()
            .position(|r| {
                r.track == track
                    && r.kind == RowKind::Pad
                    && r.lane.is_some_and(|l| axis.pitch(l) == pitch)
            })
            .unwrap_or_else(|| panic!("track {track}: no pad of {pitch}"));
        let y = g.rows[row].top + g.rows[row].height * 0.5;
        assert!(y > g.grid_top && y < H - 20.0, "on screen: {y}");
        (row, pos2(14.0, y), pos2(160.0, y))
    }

    fn axis(&self, track: usize) -> cantus_ui::views::piano_roll::Axis {
        let t = &self.a.project().tracks[track];
        cantus_ui::views::channel_rack::rows_of(&self.a, t, &t.clips[0])
    }

    fn state(&self, track: usize, pitch: u8) -> cantus_core::drumfeel::RowState {
        cantus_core::drumfeel::row_state(self.a.project(), self.id(track), &[pitch])
    }
}

/// Every kit is a kit in the rack: a row a pad, under its own, whose lamp silences it,
/// whose key chooses it and plays it, whose steps are its notes, whose count says how many
/// play — and nothing is drawn that it cannot do.
#[test]
fn every_kit_is_a_kit_of_pads_that_work() {
    let _g = turn();
    for rows in Rows::ALL {
        let mut r = Rack::open_on(kits(), 0);
        r.a.settings.look.rack.rows = rows;
        r.frames(2);
        for track in 0..4 {
            let name = r.a.project().tracks[track].name.clone();
            let at = format!("{name}, {rows:?}");
            let (row, lamp, key) = r.pad(track, 38);
            // The lamp.
            r.click(lamp);
            assert!(r.state(track, 38).muted, "{at}: the lamp mutes");
            assert_eq!(r.played(track).len(), 3, "{at}: and takes no note away");
            r.click(lamp);
            assert_eq!(r.state(track, 38), Default::default(), "{at}");
            r.press(lamp, PointerButton::Secondary);
            assert!(
                r.state(track, 38).soloed && r.state(track, 36).silent,
                "{at}"
            );
            // A pad out of the solo: its lamp lets it in.
            let (_, other, _) = r.pad(track, 36);
            r.click(other);
            assert!(!r.state(track, 36).silent, "{at}: heard");
            r.a.undo();
            r.a.undo();
            assert_eq!(
                r.state(track, 36),
                Default::default(),
                "{at}: one undo each"
            );
            // The key.
            r.frames(2);
            r.click(key);
            let id = r.id(track);
            assert_eq!(r.a.selected_track, Some(id), "{at}");
            assert_eq!(r.a.piano_roll.drum_row, Some((id, 38)), "{at}");
            // A step.
            let g = r.a.rack.geometry().unwrap();
            let cell = g.cell(row, 6).center();
            r.click(cell);
            assert!(r.played(track).contains(&(6, 38)), "{at}");
            r.press(cell, PointerButton::Secondary);
            assert!(!r.played(track).contains(&(6, 38)), "{at}");
            // The row's own heading says how many play.
            if rows == Rows::Calm {
                let of = r.axis(track).len();
                r.word(&format!("3 of {of}"));
            }
            // Its mixer track's number, its pan and its level: a Pulsus pad's alone.
            let own = r.a.rack.pad_wells.iter().filter(|w| w.0 == id).count();
            assert_eq!(own > 0, name == "Pulsus", "{at}: wells");
        }
    }
}

/// r48:motor (ADR 0189 §3) — a solo kept from another instrument is a row of every kit's, a
/// Pulsus's and a sampled one's too: its lamp says what keeps the others silent, and its S
/// gives them back.
#[test]
fn a_solo_from_another_instrument_is_seen_in_every_kit() {
    let _g = turn();
    for rows in Rows::ALL {
        let mut r = Rack::open_on(kits(), 0);
        r.a.settings.look.rack.rows = rows;
        r.frames(2);
        for track in 0..4 {
            let (id, cowbell) = (r.id(track), 56u8);
            let solo = cantus_core::drumfeel::solo_row(r.a.project(), id, &[cowbell], true);
            assert!(r.a.exec(solo.unwrap()));
            r.frames(2);
            let (_, lamp, _) = r.pad(track, cowbell);
            assert!(r.state(track, 36).silent);
            r.press(lamp, PointerButton::Secondary);
            assert_eq!(r.state(track, 36), Default::default(), "{track}, {rows:?}");
        }
    }
}

/// A row added by hand in the drum grid is a row of the rack's too, and a muted one that
/// nothing plays is not lost.
#[test]
fn the_rack_shows_the_drum_grid_s_rows() {
    let _g = turn();
    let mut r = Rack::open_on(kits(), 0);
    let id = r.id(0);
    let (n, cowbell) = (r.axis(0).len(), 56u8);
    assert!((0..n).all(|l| r.axis(0).pitch(l) != cowbell));
    r.a.piano_roll.extra_rows.push((id, cowbell));
    r.frames(2);
    r.pad(0, cowbell);
    r.a.piano_roll.extra_rows.clear();
    let mute = cantus_core::drumfeel::mute_row(r.a.project(), id, &[cowbell], true).unwrap();
    assert!(r.a.exec(mute));
    r.pad(0, cowbell);
}
