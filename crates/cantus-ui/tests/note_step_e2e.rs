//! Round 48 (ADR 0188) — a step's chance, repeats, pan and fine pitch the way a user sets
//! them: `CantusApp::assemble`, the rack's lane opened with Alt+click, its chooser and its
//! bars under the pointer; heard in the engine's own output; undone; saved and opened again.
//! And the piano roll's rows of the same four, and what a chooser does not offer.

mod support;

use cantus_core::note_step::{NoteStep, StepProp};
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_engine::Processor;
use cantus_ui::app::{CentralView, Files};
use cantus_ui::views::channel_rack::lane;
use cantus_ui::views::channel_rack::look::RackLook;
use cantus_ui::views::device_chrome::{spot, Spot};
use cantus_ui::{views, CantusApp};
use egui::{pos2, vec2, Event, Modifiers, PointerButton, Pos2, Rect};
use std::path::Path;
use std::sync::OnceLock;

/// Frames of a bar at 120 bpm, and of a sixteenth.
const BAR: usize = 96_000;
const STEP: usize = 6_000;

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

/// One track: a kit's one pad, or a Firmus; a note on steps 0 and 8.
fn song(kit: bool) -> Project {
    let mut p = Project::new("Steps");
    let mut t = p.make_track(if kit { "Kit" } else { "Bass" });
    let mut pitch = 40;
    if kit {
        let mut pads = PulsusParams::default().pads;
        pads.retain(|d| d.pitch == 38);
        t.instrument = InstrumentSpec::Pulsus(PulsusParams::of(pads));
        pitch = 38;
    } else {
        t.instrument = InstrumentSpec::Firmus(Default::default());
    }
    let mut c = p.make_clip("Verse", Ticks::ZERO, Ticks::beats(4));
    for s in [0, 8] {
        let n = p.make_note(Ticks::SIXTEENTH * s, Ticks::SIXTEENTH * 4, pitch, 100);
        c.notes.push(n);
    }
    t.clips.push(c);
    p.tracks.push(t);
    p
}

struct Rig {
    a: CantusApp,
    engine: Processor,
    ctx: egui::Context,
    time: f64,
    mods: Modifiers,
    last: Vec<egui::epaint::ClippedShape>,
}

impl Rig {
    fn open(p: Project) -> Rig {
        cantus_ui::i18n::default_thread_locale(cantus_ui::i18n::Locale::En);
        let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
        let (handle, engine) = EngineHandle::manual(48_000.0);
        let ctx = egui::Context::default();
        let mut a = CantusApp::assemble(&ctx, files, Some(p), handle, None, None, None, false);
        a.settings.look.rack = RackLook::default();
        let t = &a.project().tracks[0];
        let (t, c) = (t.id, t.clips[0].id);
        a.select_clip(t, c);
        a.show_central(CentralView::ChannelRack);
        let mut r = Rig {
            a,
            engine,
            ctx: support::ctx(),
            time: 0.0,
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
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))),
            events: ev,
            time: Some(self.time),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let a = &mut self.a;
        let roll = a.central == CentralView::PianoRoll;
        let mut out = self.ctx.run_ui(input, |ui| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| {
                    if roll {
                        views::piano_roll::show(a, ui)
                    } else {
                        views::channel_rack::show(a, ui)
                    }
                });
        });
        out.textures_delta.clear();
        self.last = out.shapes;
    }

    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(vec![]);
        }
    }

    fn press(&mut self, at: Pos2, button: PointerButton) {
        self.frame(vec![Event::PointerMoved(at)]);
        for pressed in [true, false] {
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
        self.time += 1.0;
        self.frames(2);
    }

    fn click(&mut self, at: Pos2) {
        self.press(at, PointerButton::Primary);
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

    fn says(&self, w: &str) -> bool {
        self.words().iter().any(|(t, _)| t == w)
    }

    /// The lowest place a word is painted at.
    fn word(&self, w: &str) -> Rect {
        let words = self.words();
        let mut found: Vec<Rect> = words.iter().filter(|(t, _)| t == w).map(|w| w.1).collect();
        found.sort_by(|a, b| a.top().total_cmp(&b.top()));
        *found
            .last()
            .unwrap_or_else(|| panic!("«{w}» is not on screen: {words:?}"))
    }

    /// Alt+click on the pad's key, or the channel's: its lane.
    fn open_lane(&mut self) -> lane::Of {
        let g = self.a.rack.geometry().unwrap();
        let row = g.rows.iter().position(|r| r.lane.is_some()).unwrap();
        let t = &self.a.project().tracks[0];
        let kit = t.instrument.pulsus().is_some();
        let of = (t.id, kit.then_some(38));
        let at = if kit {
            pos2(180.0, g.cell(row, 0).center().y)
        } else {
            spot(&self.ctx, Spot::RackButton(t.id)).unwrap().center()
        };
        self.mods = Modifiers::ALT;
        self.click(at);
        self.mods = Modifiers::NONE;
        self.frame(vec![]);
        assert_eq!(self.a.rack.lanes.len(), 1, "its lane is open");
        of
    }

    /// The lane's chooser, opened.
    fn menu(&mut self) {
        let of = self.a.rack.lane_rects[0].0;
        let k = self.a.rack.lanes.iter().find(|(o, _)| *o == of).unwrap().1;
        let shown = cantus_ui::i18n::t(k.name_key());
        let at = self.word(&shown).center();
        self.click(at);
    }

    fn choose(&mut self, w: &str) {
        self.menu();
        let at = self.word(w).center();
        self.click(at);
    }

    /// The lane's point over a step, at a share of its bars' height.
    fn bar(&self, step: usize, level: f32) -> Pos2 {
        let g = self.a.rack.geometry().unwrap();
        let r = self.a.rack.lane_rects[0].1;
        let x = g.cell(0, step).center().x;
        pos2(x, r.top() + r.height() / 40.0 * (33.0 - 26.0 * level))
    }

    fn steps(&self) -> Vec<Option<NoteStep>> {
        let c = &self.a.project().tracks[0].clips[0];
        c.notes.iter().map(|n| n.step).collect()
    }

    /// The song's first bar, as the engine plays it from the top.
    fn hear(&mut self) -> Vec<f32> {
        self.a.sync_engine();
        self.a.engine.seek(Ticks::ZERO);
        self.a.engine.play();
        let bar = self.run(BAR);
        self.a.engine.stop();
        self.run(2 * BAR);
        bar
    }

    fn run(&mut self, frames: usize) -> Vec<f32> {
        let mut out = vec![0f32; frames * 2];
        for block in out.chunks_mut(256 * 2) {
            self.engine.process(block, 2);
            self.a.engine.poll();
        }
        out
    }

    /// This song saved to a file and opened in a new window.
    fn reopened(&mut self) -> Rig {
        let path = data().join("steps.cantus");
        self.a.save_to_path(&path);
        let p = cantus_project::store::load(&path, true).unwrap().project;
        assert_eq!(p.tracks, self.a.project().tracks);
        Rig::open(p)
    }
}

/// The level of `x` (interleaved) over a step's frames: left and right.
fn level(x: &[f32], step: usize) -> (f32, f32) {
    let part = &x[step * STEP * 2..(step + 2) * STEP * 2];
    let of = |c: usize| {
        let s: f32 = part.iter().skip(c).step_by(2).map(|v| v * v).sum();
        (s / (part.len() / 2) as f32).sqrt()
    };
    (of(0), of(1))
}

fn loud(x: &[f32], step: usize) -> f32 {
    let (l, r) = level(x, step);
    l + r
}

/// How hard a step's first 25 ms strike.
fn attack(x: &[f32], step: usize) -> f32 {
    let part = &x[step * STEP * 2..(step * STEP + 1_200) * 2];
    (part.iter().map(|v| v * v).sum::<f32>() / part.len() as f32).sqrt()
}

/// How far apart two renders are, against the first.
fn apart(a: &[f32], b: &[f32]) -> f64 {
    let d: f64 = a.iter().zip(b).map(|(a, b)| f64::from(a - b).powi(2)).sum();
    let e: f64 = a.iter().map(|a| f64::from(*a).powi(2)).sum();
    (d / e.max(1e-12)).sqrt()
}

#[test]
fn chance_set_in_the_rack_silences_its_step_and_comes_back() {
    let _g = turn();
    let mut r = Rig::open(song(true));
    let plain = r.hear();
    assert!(loud(&plain, 0) > 0.01 && loud(&plain, 8) > 0.01);
    r.open_lane();
    r.choose("Chance");
    let at = r.bar(8, 0.0);
    r.click(at);
    let never = NoteStep {
        chance: 0,
        ..NoteStep::PLAIN
    };
    assert_eq!(r.steps(), vec![None, Some(never)]);
    assert!(r.says("0 %"), "{:?}", r.words());
    let heard = r.hear();
    assert!(loud(&heard, 0) > 0.01, "the other step still plays");
    assert!(
        loud(&heard, 8) < loud(&plain, 8) * 0.02,
        "{} of {}",
        loud(&heard, 8),
        loud(&plain, 8)
    );
    let mut again = r.reopened();
    let saved = again.hear();
    assert!(loud(&saved, 8) < loud(&plain, 8) * 0.02, "saved and opened");
    r.a.undo();
    assert_eq!(r.steps(), vec![None, None]);
    let back = r.hear();
    assert!(loud(&back, 8) > loud(&plain, 8) * 0.5, "undone");
    // The right button gives back a fresh step's; a half is a half.
    let half = r.bar(0, 0.5);
    r.click(half);
    assert_eq!(r.steps()[0].unwrap().chance, 50);
    r.press(half, PointerButton::Secondary);
    assert_eq!(r.steps(), vec![None, None]);
}

#[test]
fn repeats_set_in_the_rack_strike_again_and_come_back() {
    let _g = turn();
    let mut r = Rig::open(song(true));
    let plain = r.hear();
    r.open_lane();
    r.choose("Repeat");
    let at = r.bar(0, 0.5);
    r.click(at);
    let four = NoteStep {
        repeat: 4,
        ..NoteStep::PLAIN
    };
    assert_eq!(r.steps(), vec![Some(four), None]);
    assert!(r.says("\u{d7}4"), "{:?}", r.words());
    let heard = r.hear();
    // Its length, four steps, is four strikes: as the same song written out.
    let written = {
        let mut p = song(true);
        let mut c = p.tracks[0].clips[0].clone();
        c.notes[0].length = Ticks::SIXTEENTH;
        for s in 1..4 {
            let n = p.make_note(Ticks::SIXTEENTH * s, Ticks::SIXTEENTH, 38, 100);
            c.notes.push(n);
        }
        c.notes.sort_by_key(|n| n.start);
        p.tracks[0].clips[0] = c;
        Rig::open(p).hear()
    };
    // (A strike's noise is its own, so the levels are what is compared.)
    let strikes = |x: &[f32]| (0..4).map(|s| attack(x, s)).collect::<Vec<_>>();
    let like = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(a, b)| (a / b - 1.0).abs() < 0.25);
    let (w, p, h) = (strikes(&written), strikes(&plain), strikes(&heard));
    assert!(p[1] < 0.6 * w[1] && p[3] < 0.2 * w[3], "{p:?} {w:?}");
    assert!(like(&h, &w), "{h:?} {w:?}");
    let saved = strikes(&r.reopened().hear());
    assert!(like(&saved, &w), "saved and opened: {saved:?}");
    r.a.undo();
    assert_eq!(r.steps(), vec![None, None]);
    let back = strikes(&r.hear());
    assert!(
        back[1] < 0.6 * w[1] && back[3] < 0.2 * w[3],
        "undone: {back:?}"
    );
}

#[test]
fn pan_set_in_the_rack_places_its_step_and_comes_back() {
    let _g = turn();
    let mut r = Rig::open(song(true));
    r.open_lane();
    r.choose("Pan");
    let at = r.bar(8, 0.0);
    r.click(at);
    assert_eq!(r.steps()[0], None);
    assert_eq!(r.steps()[1].unwrap().get(StepProp::Pan), -100);
    assert!(r.says("L100"), "{:?}", r.words());
    let heard = r.hear();
    let ((l0, r0), (l8, r8)) = (level(&heard, 0), level(&heard, 8));
    assert!((l0 / r0 - 1.0).abs() < 0.1, "the other in the middle");
    assert!(l8 > 10.0 * r8, "hard left: {l8} {r8}");
    let saved = r.reopened().hear();
    let (l8, r8) = level(&saved, 8);
    assert!(l8 > 10.0 * r8, "saved and opened");
    r.a.undo();
    assert_eq!(r.steps(), vec![None, None]);
    let (l8, r8) = level(&r.hear(), 8);
    assert!((l8 / r8 - 1.0).abs() < 0.1, "undone");
    // The middle catches.
    let near = r.bar(0, 0.51);
    r.click(near);
    assert_eq!(r.steps(), vec![None, None]);
}

#[test]
fn fine_pitch_set_in_the_rack_tunes_its_step_and_comes_back() {
    let _g = turn();
    let mut r = Rig::open(song(false));
    let plain = r.hear();
    let up = {
        let mut p = song(false);
        p.tracks[0].clips[0].notes[1].pitch = 41;
        Rig::open(p).hear()
    };
    let at8 = |x: &[f32]| x[8 * STEP * 2..10 * STEP * 2].to_vec();
    let (plain, up) = (at8(&plain), at8(&up));
    r.open_lane();
    r.choose("Fine pitch");
    let at = r.bar(8, 1.0);
    r.click(at);
    assert_eq!(r.steps()[0], None);
    assert_eq!(r.steps()[1].unwrap().get(StepProp::Fine), 100);
    assert!(r.says("+100"), "{:?}", r.words());
    let heard = at8(&r.hear());
    let nearer = |x: &[f32]| apart(&up, x) < 0.5 * apart(&plain, x);
    assert!(
        nearer(&heard),
        "a hundred cents is the next key: {} {}",
        apart(&up, &heard),
        apart(&plain, &heard)
    );
    let saved = at8(&r.reopened().hear());
    assert!(nearer(&saved), "saved and opened");
    r.a.undo();
    assert_eq!(r.steps(), vec![None, None]);
    let back = at8(&r.hear());
    assert!(apart(&plain, &back) < 0.5 * apart(&up, &back), "undone");
}

#[test]
fn a_chooser_offers_what_the_instrument_plays_and_nothing_else() {
    let _g = turn();
    let four = ["Chance", "Repeat", "Pan", "Fine pitch"];
    let offered = |spec: InstrumentSpec| -> Vec<&'static str> {
        let mut p = song(false);
        p.tracks[0].instrument = spec;
        let mut r = Rig::open(p);
        r.open_lane();
        r.menu();
        assert!(r.says("Release"));
        four.into_iter().filter(|w| r.says(w)).collect()
    };
    let native = |k| InstrumentSpec::Native(NativeSpec::new(k));
    assert_eq!(
        offered(InstrumentSpec::Firmus(Default::default())),
        vec!["Chance", "Repeat", "Fine pitch"]
    );
    assert_eq!(
        offered(native(InstrumentKind::Organ)),
        vec!["Chance", "Repeat"]
    );
    assert_eq!(offered(native(InstrumentKind::Analog)), four.to_vec());
    // The instrument changed under an open lane: its velocities, never a dead lane.
    let mut r = Rig::open(song(false));
    r.open_lane();
    r.choose("Fine pitch");
    let t = r.a.project().tracks[0].id;
    assert!(r.a.exec(Command::SetInstrument {
        track: t,
        spec: Box::new(native(InstrumentKind::Organ)),
    }));
    r.frames(2);
    let at = r.bar(0, 0.5);
    r.click(at);
    assert_eq!(r.steps(), vec![None, None]);
    assert_eq!(r.a.project().tracks[0].clips[0].notes[0].velocity, 64);
}

#[test]
fn the_piano_rolls_rows_set_the_same_four() {
    let _g = turn();
    let mut r = Rig::open(song(false));
    r.a.show_central(CentralView::PianoRoll);
    r.a.piano_roll.lanes.step = [true, true, true, true];
    r.a.piano_roll.vel_h = 260.0;
    r.frames(3);
    // A Firmus plays no pan: the row is not there.
    for w in ["Chance", "Repeat", "Fine pitch"] {
        r.word(&w.to_uppercase());
    }
    assert!(!r.says("PAN"));
    let name = r.word("CHANCE");
    let repeat = r.word("REPEAT");
    let row = repeat.top() - name.top();
    let g = r.a.piano_roll.grid_rect;
    let x = |r: &Rig, beat: f32| {
        g.left() + (beat - r.a.piano_roll.scroll_beats) * r.a.piano_roll.px_per_beat
    };
    let at = |r: &Rig, beat: f32, level: f32| {
        let top = name.top() + 4.0;
        pos2(x(r, beat), top + (row - 8.0) * (1.0 - level))
    };
    let p = at(&r, 2.0, 0.3);
    r.click(p);
    let c = r.steps()[1].expect("a chance");
    assert!((5..60).contains(&c.chance), "{c:?}");
    assert_eq!(r.steps()[0], None);
    r.press(p, PointerButton::Secondary);
    assert_eq!(r.steps(), vec![None, None]);
    // Pressed on one of two chosen: both.
    let ids: Vec<NoteId> = r.a.project().tracks[0].clips[0]
        .notes
        .iter()
        .map(|n| n.id)
        .collect();
    r.a.selected_notes = ids;
    r.frames(1);
    r.click(p);
    let s = r.steps();
    assert!(s[0].is_some() && s[0] == s[1], "{s:?}");
    r.a.undo();
    assert_eq!(r.steps(), vec![None, None], "one undo");
}
