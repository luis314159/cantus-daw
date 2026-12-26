//! Vinculum's console end to end (round 51's seventh batch, ADR 0190's way), on the boot
//! path: an app made by `CantusApp::assemble`, Vinculum inserted on a strip and its editor
//! opened as a user opens it, drawn by the app's own frame:
//!
//! - the console is the face with nothing chosen, and every control of the editor is on it
//!   for each model — the threshold, the make-up, the high-pass, the mix and the output; the
//!   VCA's ratio, attack and release; the opto's and the vari-mu's Compress or Limit, the
//!   vari-mu's time and colour; the key's field and the lamps — each change undone in one
//!   step; a value typed, a knob reset;
//! - through the real engine, the needles, the held peak and the history follow the unit;
//!   when the sound stops the needles come home, the history holds and the face asks for no
//!   frame (ADR 0192);
//! - bypassed while the song plays, the console reads nothing: the needles come home and the
//!   history holds, and both go on when the unit is back;
//! - *Classic* in the ⋯ menu brings the unit over its cards, kept in `settings.json` and worn
//!   by the next start; *The console* brings it back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::views::fx::vinculum::console::Hits;
use cantus_ui::CantusApp;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1700.0, 1000.0);
/// The gain element's title: only the console has it.
const CONSOLE: &str = "The gain element \u{b7} VCA";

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

/// The tests take turns: they share the settings file, as two windows of Cantus do.
fn turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

struct Rig {
    app: CantusApp,
    ctx: egui::Context,
    t: f64,
    strip: StripId,
    fx: EffectId,
    mods: Modifiers,
    /// The last frame's words and where they are.
    words: Vec<(String, Rect)>,
}

impl Rig {
    /// The app as it starts, Vinculum added to a track and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, Vinculum on its first track's strip, its editor
    /// open; the engine's processor to play it.
    fn with(project: Project) -> (Rig, cantus_engine::Processor) {
        cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
        let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
        let ctx = egui::Context::default();
        cantus_ui::design::install_fonts(&ctx);
        cantus_ui::design::install_style(&ctx);
        let (engine, proc) = EngineHandle::manual(48_000.0);
        let mut app =
            CantusApp::assemble(&ctx, files, Some(project), engine, None, None, None, false);
        let strip = app.project().tracks[0].strip.expect("a strip");
        app.add_effect(strip, EffectKind::BusCompressor);
        let fx = app
            .project()
            .strip(strip)
            .unwrap()
            .effects
            .last()
            .unwrap()
            .id;
        let mut r = Rig {
            app,
            ctx,
            t: 0.0,
            strip,
            fx,
            mods: Modifiers::NONE,
            words: Vec::new(),
        };
        r.frames(3);
        r.app.open_effect_editor(strip, fx);
        r.app.fx.pos = Some(Pos2::new(20.0, 20.0));
        r.frames(4);
        (r, proc)
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.t += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
            time: Some(self.t),
            predicted_dt: 1.0 / 60.0,
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.frame(ui));
        out.textures_delta.clear();
        fn walk(shape: &egui::Shape, out: &mut Vec<(String, Rect)>) {
            match shape {
                egui::Shape::Text(t) => out.push((
                    t.galley.text().to_string(),
                    t.galley.rect.translate(t.pos.to_vec2()),
                )),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        self.words.clear();
        for c in &out.shapes {
            walk(&c.shape, &mut self.words);
        }
    }

    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(Vec::new());
        }
    }

    fn button(&self, p: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: self.mods,
        }
    }

    fn click(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerMoved(p)]);
        let e = self.button(p, true);
        self.frame(vec![e]);
        let e = self.button(p, false);
        self.frame(vec![e]);
        self.frames(2);
    }

    fn double_click(&mut self, p: Pos2) {
        // 0.7 s first: egui counts a click as the third of a triple, not the second of a double,
        // when the click before the last one came within 0.6 s, wherever it was.
        self.frames(14);
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerMoved(p)]);
        for _ in 0..2 {
            let e = self.button(p, true);
            self.frame(vec![e]);
            let e = self.button(p, false);
            self.frame(vec![e]);
        }
        self.frames(2);
    }

    /// A drag of `by` from `p`.
    fn drag(&mut self, p: Pos2, by: Vec2) {
        self.frame(vec![Event::PointerMoved(p)]);
        let e = self.button(p, true);
        self.frame(vec![e]);
        for i in 1..=4 {
            self.frame(vec![Event::PointerMoved(p + by * (i as f32 / 4.0))]);
        }
        let e = self.button(p + by, false);
        self.frame(vec![e]);
        self.frames(2);
    }

    fn get(&self, key: &str) -> f32 {
        self.app
            .project()
            .effect(self.strip, self.fx)
            .unwrap()
            .spec
            .get(key)
    }

    fn set(&mut self, key: &str, value: f32) {
        let (strip, effect) = (self.strip, self.fx);
        self.app.exec(Command::SetEffectParam {
            strip,
            effect,
            key: key.into(),
            value,
        });
    }

    /// A word painted, spaces aside (a value's unit is set apart from its number).
    fn has(&self, text: &str) -> bool {
        let bare = |t: &str| t.replace([' ', '\u{a0}'], "");
        let want = bare(text);
        self.words
            .iter()
            .any(|(t, _)| bare(t).eq_ignore_ascii_case(&want))
    }

    /// The last painted rect of a word (a menu's row is painted over the face).
    fn word(&self, text: &str) -> Option<Rect> {
        self.words
            .iter()
            .rev()
            .find(|(t, _)| t == text)
            .map(|(_, r)| *r)
    }

    fn all(&self) -> Vec<&str> {
        self.words.iter().map(|(t, _)| t.as_str()).collect()
    }

    fn hits(&self) -> Hits {
        self.app.fx.vinculum.console.hits
    }

    /// A control moved by a drag (up, or down when up moves nothing), then undone.
    fn nudge(&mut self, rect: Rect, key: &str) {
        let before = self.get(key);
        self.drag(rect.center(), Vec2::new(0.0, -60.0));
        if self.get(key) == before {
            self.drag(rect.center(), Vec2::new(0.0, 60.0));
        }
        assert_ne!(self.get(key), before, "{key} dragged");
        self.app.undo();
        assert_eq!(self.get(key), before, "{key} undone in one step");
        self.frames(1);
    }

    /// Every engraved position of a stepped control chooses itself; a click on its knob (or
    /// bat) steps it round; a drag turns a knob; each one undo step.
    fn step(&mut self, key: &str) {
        let (knob, words) = self.app.fx.vinculum.switch(key).expect("drawn");
        let before = self.get(key);
        for (i, w) in words.iter().enumerate() {
            if i as f32 != before {
                self.click(w.center());
                assert_eq!(self.get(key), i as f32, "{key}: its position {i}");
                self.app.undo();
                assert_eq!(self.get(key), before, "{key}: one undo step");
                self.frames(1);
            }
        }
        self.click(knob.center());
        assert_eq!(
            self.get(key),
            (before + 1.0) % words.len() as f32,
            "{key}: a click on the knob steps it"
        );
        self.app.undo();
        self.frames(1);
        let down = before > 0.0;
        self.drag(
            knob.center(),
            Vec2::new(0.0, if down { 300.0 } else { -300.0 }),
        );
        let end = if down { 0.0 } else { words.len() as f32 - 1.0 };
        assert_eq!(self.get(key), end, "{key}: dragged to its end");
        self.app.undo();
        assert_eq!(self.get(key), before, "{key}: a drag is one undo step");
        self.frames(1);
    }

    /// A Ctrl+click on a knob, `text` typed and Enter.
    fn type_into(&mut self, at: Pos2, text: &str) {
        self.mods = Modifiers::COMMAND;
        self.frame(vec![Event::ModifiersChanged(self.mods)]);
        self.click(at);
        self.mods = Modifiers::NONE;
        self.frame(vec![Event::ModifiersChanged(self.mods)]);
        self.frames(2);
        self.frame(vec![Event::Text(text.into())]);
        for pressed in [true, false] {
            self.frame(vec![Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }
        self.frames(3);
    }

    fn lamp(&self, word: &str) -> Option<bool> {
        self.app.fx.vinculum.lamp_lit(word)
    }

    /// The names of the controls the next frame draws: the cells (from their probe) and the
    /// stepped controls (from their learn offers).
    fn controls(&mut self) -> BTreeSet<String> {
        probe::start();
        self.frame(Vec::new());
        let knobs = probe::take().into_iter().map(|(n, _)| n);
        let stepped = probe::take_learn().into_iter().map(|(n, _)| n);
        knobs
            .chain(stepped)
            .filter(|n| {
                !["desk:", "spot:", "inspector.", "param."]
                    .iter()
                    .any(|p| n.starts_with(p))
            })
            .collect()
    }

    /// Open the ⋯ menu and choose the row that says `row`.
    fn choose(&mut self, row: &str) {
        let more = self
            .app
            .fx
            .vinculum
            .chrome
            .more_button
            .expect("the menu key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }
}

/// The loudest sample the engine's output carries over `blocks` blocks of 512.
fn heard(proc: &mut cantus_engine::Processor, blocks: usize) -> f32 {
    let mut out = vec![0f32; 512 * 2];
    let mut most = 0f32;
    for _ in 0..blocks {
        out.iter_mut().for_each(|x| *x = 0.0);
        proc.process(&mut out, 2);
        most = out.iter().fold(most, |m, x| m.max(x.abs()));
    }
    most
}

/// The continuous knobs' keys, in the face's order.
const KNOBS: [&str; 6] = ["thr", "makeup", "colour", "hpf", "mix", "out"];

#[test]
fn the_console_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let _t = turn();
    let mut r = Rig::new();
    assert!(
        !face::classic("vinculum"),
        "the console with nothing chosen"
    );
    // As inserted: Glue, the VCA.
    for w in [
        CONSOLE,
        "Console VCA bus compressor",
        "Gain reduction",
        "Reduction",
        "Ratio now",
        "Threshold",
        "The VCA's own",
        "Model",
        "Ratio",
        "Attack",
        "Release",
        "Make-up",
        "Sidechain",
        "Key",
        "Its own input",
        "High-pass",
        "Mix",
        "Output",
        "External key",
        "Auto release",
        "\u{2212}18.0dB",
        "10:1",
    ] {
        assert!(
            r.has(w) || w.contains("dB"),
            "«{w}» on the console: {:?}",
            r.all()
        );
    }
    assert!(r.has("\u{2212}18.0"), "a true minus: {:?}", r.all());

    // The knobs, by model: each dragged, one undo step each; the colour is the vari-mu's.
    let mut seen = BTreeSet::new();
    let own: [&[&str]; 3] = [&["ratio", "att", "rel"], &["char"], &["time", "char"]];
    for (model, steps) in own.iter().enumerate() {
        if model > 0 {
            r.set("model", model as f32);
            r.frames(2);
        }
        let h = r.hits();
        for (rect, key) in h.knobs.iter().zip(KNOBS) {
            if key == "colour" && model != 2 {
                assert!(!rect.is_positive(), "the colour is the vari-mu's own");
                continue;
            }
            r.nudge(*rect, key);
        }
        r.step("model");
        for key in *steps {
            r.step(key);
        }
        for key in ["ratio", "att", "rel", "char", "time"] {
            assert_eq!(
                r.app.fx.vinculum.switch(key).is_some(),
                steps.contains(&key),
                "{key} on model {model}"
            );
        }
        seen.extend(r.controls());
    }
    assert!(r.has("The gain element \u{b7} Vari-mu") && r.has("The vari-mu's own"));

    // The lamps are the unit's states: the valve colour, the limit.
    assert_eq!(r.lamp("vinculum.d.colour"), Some(false));
    r.set("colour", 0.4);
    r.set("char", 1.0);
    r.frames(2);
    assert_eq!(r.lamp("vinculum.d.colour"), Some(true));
    assert_eq!(r.lamp("vinculum.d.limit"), Some(true));
    for _ in 0..4 {
        r.app.undo();
    }
    r.frames(2);
    assert_eq!(r.get("model"), 0.0);
    assert_eq!(r.lamp("vinculum.d.auto"), Some(true), "Glue's Auto");

    // A value typed, and a double-click back to the default.
    let thr = r.hits().knobs[0].center();
    r.type_into(thr, "-24.5");
    assert_eq!(r.get("thr"), -24.5, "typed");
    assert!(r.has("\u{2212}24.5"));
    r.app.undo();
    assert_eq!(r.get("thr"), -18.0, "typing is one step");
    r.frames(1);
    let mix = r.hits().knobs[4].center();
    r.type_into(mix, "40");
    assert!((r.get("mix") - 0.4).abs() < 1e-4, "40 %: {}", r.get("mix"));
    r.frames(12);
    r.double_click(mix);
    assert_eq!(r.get("mix"), 1.0, "double-click: 100 %");
    r.app.undo();
    r.app.undo();
    assert_eq!(r.get("mix"), 1.0);
    r.frames(2);

    // The key's field: a strip of the desk, one undo step; its lamp lights.
    let field = r.app.fx.vinculum.key_field.expect("the key's field");
    let side = |r: &Rig| r.app.project().effect(r.strip, r.fx).unwrap().sidechain;
    assert_eq!((side(&r), r.lamp("vinculum.d.key")), (None, Some(false)));
    r.click(field.center());
    let own = r.word("Its own input").expect("the list is open");
    // Over or under the field, wherever the window has the room.
    assert!(!field.intersects(own), "beside its field: {own:?}");
    r.click(own.center() + Vec2::new(0.0, own.height().max(18.0) * 1.3));
    assert!(side(&r).is_some(), "a strip chosen: {:?}", r.all());
    r.frames(1);
    assert_eq!(r.lamp("vinculum.d.key"), Some(true));
    assert!(!r.has("Its own input"), "the field names the strip");
    r.app.undo();
    assert_eq!(side(&r), None, "one step");
    r.frames(2);

    // Classic from the menu: the unit over its cards, every control of it on the console.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("vinculum"));
    assert!(!r.has(CONSOLE), "the cards, not the console");
    let mut classic = r.controls();
    r.set("model", 2.0);
    r.frames(2);
    classic.extend(r.controls());
    r.app.undo();
    r.click(Pos2::new(5.0, 5.0));
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the console: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"vinculum\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("vinculum"), "kept across starts");
    assert!(!again.has(CONSOLE));
    again.choose("The console");
    again.frames(2);
    assert!(!face::classic("vinculum"));
    assert!(again.has(CONSOLE), "the console again");
}

/// Through the real engine: a band's bus part, Vinculum on its strip with a low threshold.
/// The needles, the held peak and the history follow the unit; stopped, they come to rest.
#[test]
fn the_console_reads_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    let _t = turn();
    set_view("vinculum", "console");
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    set_view("vinculum", "console");
    r.set("thr", -40.0);
    r.frames(2);
    let (gr, out, len) = {
        let v = &r.app.fx.vinculum;
        (v.needles().0, v.needles().1, v.history_len())
    };
    assert_eq!((gr, len), (0.0, 0), "nothing heard yet");
    assert!(out <= -60.0);
    assert!(!r.app.fx.vinculum.console.live(), "at rest before a sound");
    r.app.toggle_play();
    r.frames(2);
    let (mut loud, mut lit) = (0.0f32, 0);
    let (mut deepest, mut top) = (0.0f32, -96.0f32);
    for _ in 0..80 {
        loud = loud.max(heard(&mut proc, 6));
        r.frames(1);
        let v = &r.app.fx.vinculum;
        deepest = deepest.max(v.needles().0);
        top = top.max(v.needles().1);
        assert!(v.held_peak() >= 0.0);
        lit += usize::from(v.console.live());
    }
    assert!(loud > 1e-3, "the part plays");
    assert!(lit > 40, "playing: the face wants frames ({lit} of 80)");
    assert!(
        deepest > 1.0,
        "the reduction's needle swings: {deepest:.1} dB"
    );
    assert!(top > -40.0, "the output's needle swings: {top:.1} dBFS");
    assert!(
        r.app.fx.vinculum.held_peak() >= deepest * 0.5,
        "the peak is held"
    );
    // Eighty frames at 1/60 s at the least, a point each 1/30 s.
    assert!(r.app.fx.vinculum.history_len() >= 36, "the history fills");

    // Stopped: the tail dies while the blocks still run, the needles come home, the history
    // holds, and the face asks for no frame.
    r.app.toggle_play();
    for _ in 0..500 {
        heard(&mut proc, 4);
        r.frames(1);
    }
    let v = &r.app.fx.vinculum;
    assert!(!v.console.live(), "at rest: {:?}", v.needles());
    assert!(v.needles().0 < 0.06 && v.needles().1 < -58.9);
    let held = (v.needles(), v.held_peak(), v.history_len());
    for _ in 0..6 {
        heard(&mut proc, 10);
        r.frames(1);
    }
    let v = &r.app.fx.vinculum;
    assert_eq!(
        (v.needles(), v.held_peak(), v.history_len()),
        held,
        "nothing moves at rest"
    );
    assert!(v.history_len() >= 36, "the history holds (ADR 0192)");
}

/// Bypassed in the middle of a part that goes on playing, the unit does not run and the
/// engine keeps the last numbers it sent. The console must not take them for new ones: no
/// point joins the history, the needles come home, the face rests; back in, it reads on.
#[test]
fn a_bypassed_unit_adds_nothing_to_the_history() {
    use cantus_engine::fx::vinculum::t;
    use cantus_ui::views::fx::unit_view::set_view;
    let _t = turn();
    set_view("vinculum", "console");
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    set_view("vinculum", "console");
    r.set("thr", -40.0);
    r.frames(2);
    r.app.toggle_play();
    r.frames(2);
    let bypass = |r: &mut Rig, bypass: bool| {
        let (strip, effect) = (r.strip, r.fx);
        r.app.exec(Command::SetEffectBypass {
            strip,
            effect,
            bypass,
        });
    };
    // Into the part, to a block that is loud: the reading the engine will be left with.
    let last = |r: &Rig| {
        let tel = r.app.fx_telemetry_of(r.fx, EffectKind::BusCompressor);
        tel[t::IN_L].max(tel[t::IN_R])
    };
    let mut blocks = 0;
    while blocks < 60 || last(&r) < 0.01 {
        assert!(blocks < 200, "a loud block within two seconds");
        heard(&mut proc, 2);
        r.frames(1);
        blocks += 2;
    }
    let mut len = r.app.fx.vinculum.history_len();
    assert!(len > 0 && r.app.fx.vinculum.console.live());

    bypass(&mut r, true);
    let mut loud = 0.0f32;
    for _ in 0..60 {
        loud = loud.max(heard(&mut proc, 1));
        r.frames(1);
    }
    assert!(loud > 1e-3, "the part plays on, past the unit");
    let v = &r.app.fx.vinculum;
    assert_eq!(v.history_len(), len, "no point while bypassed");
    let (gr, out) = v.needles();
    assert!(gr < 0.06 && out < -58.9, "the needles home: {gr} {out}");

    bypass(&mut r, false);
    for _ in 0..30 {
        heard(&mut proc, 1);
        r.frames(1);
    }
    let held = std::mem::replace(&mut len, r.app.fx.vinculum.history_len());
    assert!(len > held, "back in, the history goes on: {held}, {len}");
    assert!(len < cantus_ui::views::fx::vinculum::HISTORY);

    bypass(&mut r, true);
    for _ in 0..500 {
        heard(&mut proc, 1);
        r.frames(1);
    }
    let v = &r.app.fx.vinculum;
    assert_eq!(v.history_len(), len, "held");
    assert!(!v.console.live(), "at rest while bypassed");
}
