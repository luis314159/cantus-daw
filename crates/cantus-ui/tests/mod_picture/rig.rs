//! What `tremor_picture_e2e.rs` and `vibrans_picture_e2e.rs` look through: the app on the boot
//! path with the unit's window open, its engine and its window on one clock, and every vertex
//! and word a frame painted, by their places on the board.

#![allow(dead_code)] // each test binary reads what it needs

use cantus_core::*;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::i18n::Locale;
use cantus_ui::CantusApp;
use egui::{Color32, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::path::Path;

pub const SCREEN: Vec2 = Vec2::new(1600.0, 1000.0);
pub const SR: f32 = 48_000.0;
/// The engine's blocks in a frame of the window, and the time they take: the window's clock
/// goes at the engine's.
pub const BLOCK: usize = 512;
pub const BLOCKS: usize = 2;
pub const STEP: f64 = (BLOCK * BLOCKS) as f64 / SR as f64;

/// Where a face tells a place on screen, and the same place on the board (left, top, width).
pub type Place = fn(&CantusApp) -> (Rect, (f32, f32, f32));

/// A unit and its face, as the rig opens and reads it.
pub struct Subject {
    pub kind: EffectKind,
    /// Its name for its view, and its own face's id.
    pub view: (&'static str, &'static str),
    /// A place the face tells on screen, and the same on the board (left, top, width).
    pub place: Place,
    /// The colour the face starts with: what the desk painted before it lies under it.
    pub ground: fn() -> Color32,
}

fn data() -> &'static Path {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        std::fs::write(
            d.path().join("settings.json"),
            r#"{"audio_setup":{"setup_done":true},"start_page_at_start":false}"#,
        )
        .unwrap();
        d
    })
    .path()
}

/// The tests take turns: they share the data folder.
pub fn turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

/// Four seconds: a held A4 in the first bar, a C5 on each beat of the second, one after the
/// other with no gap, looped before the engine ever sees them.
pub fn song() -> Project {
    let mut p = Project::new("Modulation picture");
    p.tempo_bpm = 120.0;
    let mut track = p.make_track("Keys");
    let mut clip = p.make_clip("Notes", Ticks::ZERO, Ticks::beats(8));
    clip.notes
        .push(p.make_note(Ticks::ZERO, Ticks::beats(4), 69, 110));
    for b in 4..8 {
        clip.notes
            .push(p.make_note(Ticks::beats(b), Ticks::beats(1), 72, 110));
    }
    track.clips.push(clip);
    p.tracks.push(track);
    p.loop_region = Some(LoopRegion {
        start: Ticks::ZERO,
        end: Ticks::beats(8),
    });
    p.loop_enabled = true;
    p
}

pub struct Rig {
    pub app: CantusApp,
    subject: Subject,
    proc_: Processor,
    ctx: egui::Context,
    pub t: f64,
    /// The engine's frames the clock has run and no buffer has worked yet (`glance`).
    owed: f64,
    pub strip: StripId,
    pub fx: EffectId,
    /// The last frame's words and vertices, from the face's ground on.
    pub words: Vec<(String, Rect)>,
    pub ink: Vec<(Pos2, Color32)>,
}

impl Rig {
    pub fn new(subject: Subject, locale: Locale) -> Rig {
        cantus_ui::i18n::set_thread_locale(locale);
        let files = Files::read(data(), Some(locale));
        let ctx = egui::Context::default();
        cantus_ui::design::install_fonts(&ctx);
        cantus_ui::design::install_style(&ctx);
        let (engine, proc_) = EngineHandle::manual(f64::from(SR));
        let mut app =
            CantusApp::assemble(&ctx, files, Some(song()), engine, None, None, None, false);
        let strip = app.project().tracks[0].strip.expect("a strip");
        app.add_effect(strip, subject.kind);
        let effects = &app.project().strip(strip).unwrap().effects;
        let fx = effects.last().unwrap().id;
        app.open_effect_editor(strip, fx);
        let (unit, face) = subject.view;
        let mut r = Rig {
            app,
            subject,
            proc_,
            ctx,
            t: 0.0,
            owed: 0.0,
            strip,
            fx,
            words: Vec::new(),
            ink: Vec::new(),
        };
        r.app.set_unit_view(unit, face);
        r.wait(12);
        r
    }

    pub fn frame(&mut self, events: Vec<Event>, dt: f64) {
        self.t += dt;
        let mut input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
            time: Some(self.t),
            predicted_dt: dt as f32,
            events,
            ..Default::default()
        };
        input
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(2.0);
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.frame(ui));
        out.textures_delta.clear();
        type Seen = (Vec<(String, Rect)>, Vec<(Pos2, Color32)>);
        fn walk(shape: &egui::Shape, r: &mut Seen) {
            match shape {
                egui::Shape::Text(t) => r.0.push((
                    t.galley.text().replace(['\u{a0}', ' '], ""),
                    t.galley.rect.translate(t.pos.to_vec2()),
                )),
                egui::Shape::Mesh(m) => r.1.extend(m.vertices.iter().map(|v| (v.pos, v.color))),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, r)),
                _ => {}
            }
        }
        let mut seen: Seen = (Vec::new(), Vec::new());
        let ground = (self.subject.ground)();
        for c in &out.shapes {
            if let egui::Shape::Mesh(m) = &c.shape {
                if m.vertices.iter().any(|v| v.color == ground) {
                    seen.0.clear();
                    seen.1.clear();
                }
            }
            walk(&c.shape, &mut seen);
        }
        (self.words, self.ink) = seen;
    }

    pub fn wait(&mut self, frames: usize) {
        for _ in 0..frames {
            self.frame(Vec::new(), 0.05);
        }
    }

    /// The engine's blocks of one frame, then the frame: the loudest sample they made.
    pub fn step(&mut self) -> f32 {
        let mut most = 0.0f32;
        for _ in 0..BLOCKS {
            let mut out = [0.0f32; 2 * BLOCK];
            self.proc_.process(&mut out, 2);
            most = out.iter().fold(most, |m, v| m.max(v.abs()));
        }
        self.frame(Vec::new(), STEP);
        most
    }

    /// Steps for `s` seconds.
    pub fn play(&mut self, s: f64) -> f32 {
        (0..(s / STEP) as usize).fold(0.0f32, |m, _| m.max(self.step()))
    }

    /// One frame of a 60 Hz screen over a device that asks for `buffer` frames at a time: the
    /// loudest sample of the buffers worked since the last one, `None` when there was none.
    pub fn glance(&mut self, buffer: usize) -> Option<f32> {
        self.owed += f64::from(SR) / 60.0;
        let mut most = None;
        while self.owed >= buffer as f64 {
            self.owed -= buffer as f64;
            let mut out = vec![0.0f32; 2 * buffer];
            self.proc_.process(&mut out, 2);
            let loud = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            most = Some(loud.max(most.unwrap_or(0.0)));
        }
        self.frame(Vec::new(), 1.0 / 60.0);
        most
    }

    /// The song played for eight seconds with the longest buffer the settings offer, which
    /// reports every fifth or sixth frame of the screen: on the frames between two reports the
    /// face asks for the next (`moving`) and its `head` stands where it was.
    pub fn outlasts_the_longest_buffer(
        &mut self,
        moving: fn(&CantusApp) -> bool,
        head: fn(&CantusApp) -> Pos2,
    ) {
        let longest = cantus_ui::settings::BUFFER_SIZES.into_iter().max();
        let buffer = longest.unwrap() as usize;
        self.app.toggle_play();
        let (mut sound, mut between, mut last) = (0.0f32, 0, Pos2::ZERO);
        for i in 0..480 {
            let came = self.glance(buffer);
            let now = head(&self.app);
            if i >= 60 {
                assert!(moving(&self.app), "frame {i}: no news is no rest");
                match came {
                    Some(most) => sound = sound.max(most),
                    None => {
                        let still = now == last || !(now.is_finite() || last.is_finite());
                        assert!(still, "frame {i}: {last:?} to {now:?} with no report");
                        between += usize::from(now.is_finite());
                    }
                }
            }
            last = now;
        }
        assert!(sound > 1e-3, "the song sounds: {sound}");
        assert!(between > 100, "{between} frames between two reports");
        self.app.toggle_play();
        self.wait(20);
        assert!(!moving(&self.app), "at rest, no frame asked");
    }

    pub fn set(&mut self, values: &[(&str, f32)]) {
        for (key, value) in values {
            self.app.exec(Command::SetEffectParam {
                strip: self.strip,
                effect: self.fx,
                key: (*key).into(),
                value: *value,
            });
        }
        self.wait(2);
    }

    pub fn get(&self, key: &str) -> f32 {
        let e = self.app.project().effect(self.strip, self.fx).unwrap();
        e.spec.get(key)
    }

    pub fn bypass(&mut self, bypass: bool) {
        self.app.exec(Command::SetEffectBypass {
            strip: self.strip,
            effect: self.fx,
            bypass,
        });
    }

    /// What the unit said last.
    pub fn told(&self) -> [f32; 64] {
        self.app.engine.meters().fx
    }

    /// Where the song is, in beats, as the engine has it.
    pub fn beats(&self) -> f64 {
        self.app.engine.engine_position().0 as f64 / PPQ as f64
    }

    /// The board's scale on screen.
    pub fn k(&self) -> f32 {
        let (r, (_, _, w)) = (self.subject.place)(&self.app);
        r.width() / w
    }

    /// The board's place of a point on screen.
    pub fn board(&self, p: Pos2) -> (f32, f32) {
        let (r, (x, y, _)) = (self.subject.place)(&self.app);
        let d = (p - r.min) / self.k();
        (x + d.x, y + d.y)
    }

    /// A place on the board, on screen.
    pub fn at(&self, x: f32, y: f32) -> Pos2 {
        let (r, (x0, y0, _)) = (self.subject.place)(&self.app);
        r.min + Vec2::new(x - x0, y - y0) * self.k()
    }

    /// The board's body on screen.
    pub fn body(&self) -> Rect {
        Rect::from_min_size(self.at(0.0, 28.0), Vec2::new(1000.0, 588.0) * self.k())
    }

    /// The heights at which `ink` was painted, on the board, `near` points or less from `x`,
    /// between the heights `y`.
    pub fn painted(&self, ink: Color32, x: f32, near: f32, y: (f32, f32)) -> Vec<f32> {
        self.ink
            .iter()
            .filter(|(_, c)| *c == ink)
            .map(|(p, _)| self.board(*p))
            .filter(|(px, py)| (px - x).abs() <= near && (y.0..=y.1).contains(py))
            .map(|(_, py)| py)
            .collect()
    }

    /// How many vertices of `ink` lie from `near` to `far` points round `c` (screen).
    pub fn round(&self, ink: Color32, c: Pos2, near: f32, far: f32) -> usize {
        let k = self.k();
        self.ink
            .iter()
            .filter(|(p, v)| *v == ink && (near * k..=far * k).contains(&p.distance(c)))
            .count()
    }

    pub fn says(&self, area: Rect, text: &str) -> bool {
        let want = text.replace(['\u{a0}', ' '], "");
        self.words
            .iter()
            .any(|(t, r)| area.contains(r.center()) && *t == want)
    }

    /// The words of the face that are cut, leave it or lie on another.
    pub fn crowded(&self) -> Vec<String> {
        let body = self.body();
        let face: Vec<_> = self
            .words
            .iter()
            .filter(|(t, r)| !t.is_empty() && body.contains(r.center()))
            .collect();
        assert!(face.len() > 20, "the face is shown: {} words", face.len());
        let mut out = Vec::new();
        // A line box's middle: its leading is not the word.
        let row = |r: &Rect| r.shrink2(Vec2::new(0.5, r.height() * 0.25));
        for (i, (a, ra)) in face.iter().enumerate() {
            if a.ends_with('\u{2026}') || !body.contains_rect(*ra) {
                out.push(format!("«{a}» is not whole"));
            }
            for (b, rb) in &face[i + 1..] {
                let x = row(ra).intersect(row(rb));
                if x.width() > 0.5 && x.height() > 0.5 {
                    out.push(format!("«{a}» on «{b}»"));
                }
            }
        }
        out
    }

    pub fn button(p: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    pub fn click(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)], 0.05);
        self.frame(vec![Self::button(p, true)], 0.05);
        self.frame(vec![Self::button(p, false)], 0.05);
        self.wait(1);
    }

    pub fn drag(&mut self, p: Pos2, by: Vec2) {
        self.frame(vec![Event::PointerMoved(p)], 0.05);
        self.frame(vec![Self::button(p, true)], 0.05);
        for i in 1..=5 {
            let at = p + by * (i as f32 / 5.0);
            self.frame(vec![Event::PointerMoved(at)], 0.05);
        }
        self.frame(vec![Self::button(p + by, false)], 0.05);
        self.wait(1);
    }

    pub fn steps(&self) -> usize {
        self.app.bus.history().len()
    }

    /// The knob of `key` at `area`: pressed and held it edits nothing; dragged, one step;
    /// a double-click, its default in one more; each undone in one.
    pub fn holds_its_gestures(&mut self, key: &str, area: fn(&CantusApp) -> Rect) {
        let p = area(&self.app).center();
        let (steps, before) = (self.steps(), self.get(key));
        self.frame(vec![Event::PointerMoved(p)], 0.05);
        self.frame(vec![Self::button(p, true)], 0.05);
        self.wait(25);
        self.frame(vec![Self::button(p, false)], 0.05);
        self.wait(25);
        assert_eq!((self.steps(), self.get(key)), (steps, before), "{key} held");
        let info = self.subject.kind.param(key).unwrap();
        let up = before - info.min < info.max - before;
        self.drag(p, Vec2::new(0.0, if up { -40.0 } else { 40.0 }));
        let moved = self.get(key);
        assert_ne!(moved, before, "{key} dragged");
        assert_eq!(self.steps(), steps + 1, "{key}: one step");
        // A second and more before the next press: three within 0.6 s are a triple click.
        self.wait(25);
        self.click(p);
        self.click(p);
        assert_eq!(self.get(key), info.default, "{key} back to its default");
        assert_eq!(self.steps(), steps + 2, "{key}: one step more");
        self.app.undo();
        assert_eq!(self.get(key), moved, "{key}: undone in one");
        self.app.undo();
        assert_eq!(self.get(key), before);
        self.wait(25);
    }

    /// The knob of `key` at `area`, not used now: a drag over it changes nothing.
    pub fn is_out_of_use(&mut self, key: &str, area: fn(&CantusApp) -> Rect) {
        let (steps, before) = (self.steps(), self.get(key));
        let p = area(&self.app).center();
        self.drag(p, Vec2::new(0.0, -40.0));
        self.drag(p, Vec2::new(0.0, 40.0));
        assert_eq!((self.steps(), self.get(key)), (steps, before), "{key}");
        self.wait(25);
    }
}
