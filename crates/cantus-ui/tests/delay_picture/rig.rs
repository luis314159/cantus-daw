//! What `delay_picture_e2e.rs` looks through: the app on the boot path with Delay's window open,
//! its engine and its window on one clock, and every vertex and word a frame painted, by their
//! places on the board.

use cantus_core::*;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::i18n::Locale;
use cantus_ui::kit::skin::boards::{DelayInk, DelayPal, DELAY_ROOMS};
use cantus_ui::views::fx::delay::{self, tape::Hits};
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

/// The board's places (`docs/round51/polish/delay-build.md`).
pub const X0: f32 = 84.0;
pub const X1: f32 = 930.0;
pub const MID: f32 = 175.0;
pub const LANE: f32 = 81.0;
pub const TAPE: f32 = 295.0;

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

/// Four seconds of short notes on every beat, looped before the engine ever sees them.
pub fn song() -> Project {
    let mut p = Project::new("Delay picture");
    p.tempo_bpm = 120.0;
    let mut track = p.make_track("Keys");
    let mut clip = p.make_clip("Hits", Ticks::ZERO, Ticks::beats(8));
    for b in 0..8 {
        clip.notes
            .push(p.make_note(Ticks::beats(b), Ticks::SIXTEENTH, 72, 110));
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
    proc_: Processor,
    ctx: egui::Context,
    pub t: f64,
    /// The engine's frames the clock has run and no buffer has worked yet (`glance`).
    owed: f64,
    pub strip: StripId,
    pub fx: EffectId,
    /// The last frame's words and vertices, from the face's covering on.
    pub words: Vec<(String, Rect)>,
    pub ink: Vec<(Pos2, Color32)>,
}

impl Rig {
    pub fn new() -> Rig {
        Rig::speaking(Locale::En)
    }

    pub fn speaking(locale: Locale) -> Rig {
        cantus_ui::i18n::set_thread_locale(locale);
        let files = Files::read(data(), Some(locale));
        let ctx = egui::Context::default();
        cantus_ui::design::install_fonts(&ctx);
        cantus_ui::design::install_style(&ctx);
        let (engine, proc_) = EngineHandle::manual(f64::from(SR));
        let mut app =
            CantusApp::assemble(&ctx, files, Some(song()), engine, None, None, None, false);
        let strip = app.project().tracks[0].strip.expect("a strip");
        app.add_effect(strip, EffectKind::Delay);
        let effects = &app.project().strip(strip).unwrap().effects;
        let fx = effects.last().unwrap().id;
        app.open_effect_editor(strip, fx);
        let mut r = Rig {
            app,
            proc_,
            ctx,
            t: 0.0,
            owed: 0.0,
            strip,
            fx,
            words: Vec::new(),
            ink: Vec::new(),
        };
        r.app.set_unit_view("delay", "tape");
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
        #[allow(clippy::type_complexity)]
        fn walk(shape: &egui::Shape, r: &mut (Vec<(String, Rect)>, Vec<(Pos2, Color32)>)) {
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
        let mut seen = (
            std::mem::take(&mut self.words),
            std::mem::take(&mut self.ink),
        );
        seen.0.clear();
        seen.1.clear();
        // The face starts at its covering: the desk painted before it lies under it.
        let covering = paint().vinyl0;
        for c in &out.shapes {
            if let egui::Shape::Mesh(m) = &c.shape {
                if m.vertices.iter().any(|v| v.color == covering) {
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

    pub fn hits(&self) -> Hits {
        self.app.fx.delay.tape.hits
    }

    /// The board's place of a point on screen, by the glass (24, 46, 952 wide).
    pub fn board(&self, p: Pos2) -> (f32, f32) {
        let glass = self.hits().glass;
        let k = glass.width() / 952.0;
        let d = (p - glass.min) / k;
        (24.0 + d.x, 46.0 + d.y)
    }

    /// Where `ink` was painted, on the board, `near` points or less from board x `x` at the
    /// heights `y`.
    pub fn painted(&self, ink: Color32, x: f32, near: f32, y: (f32, f32)) -> Vec<f32> {
        self.ink
            .iter()
            .filter(|(_, c)| *c == ink)
            .map(|(p, _)| self.board(*p))
            .filter(|(px, py)| (px - x).abs() <= near && (y.0..=y.1).contains(py))
            .map(|(_, py)| py)
            .collect()
    }

    pub fn says(&self, area: Rect, text: &str) -> bool {
        let want = text.replace(['\u{a0}', ' '], "");
        self.words
            .iter()
            .any(|(t, r)| area.contains(r.center()) && *t == want)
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
}

/// The face's paint in the theme the app wears.
pub fn paint() -> DelayInk {
    DelayPal::pick(&DELAY_ROOMS, &cantus_ui::kit::tokens::current())
}

/// A time's board x while the unit's time is `ms`.
pub fn x_of(t: f32, ms: f32) -> f32 {
    X0 + (X1 - X0) * t / delay::span_for(ms)
}

/// A level's height in its lane.
pub fn height(db: f32) -> f32 {
    LANE * (1.0 + db / 60.0).clamp(0.0, 1.0)
}

pub fn db(level: f32) -> f32 {
    20.0 * level.max(1e-9).log10()
}

/// The board's way with a time.
pub fn time_words(ms: f32) -> String {
    if ms < 99.95 {
        format!("{ms:.1} ms")
    } else if ms < 999.5 {
        format!("{ms:.0} ms")
    } else if ms < 9_995.0 {
        format!("{:.2} s", ms / 1000.0)
    } else {
        format!("{:.1} s", ms / 1000.0)
    }
}
