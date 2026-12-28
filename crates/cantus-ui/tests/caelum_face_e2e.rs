//! Caelum's astrolabe end to end (round 51's seventh batch, ADR 0190's way), on the boot
//! path: an app made by `CantusApp::assemble`, Caelum inserted on a strip and its editor
//! opened as a user opens it, drawn by the app's own frame:
//!
//! - the astrolabe is the face with nothing chosen, and every control of the editor is on
//!   it, each moved by a hand and undone in one step; a value typed in its well; its words
//!   are the parameters';
//! - the instruments are controls: the alidade and the needle turn the voices, the tubes
//!   take the decay, the gauge the sustain;
//! - through the real engine the sky climbs by the voice's interval and says the level the
//!   unit measured; when the tail is gone it holds and the face asks for no frame
//!   (ADR 0106);
//! - *Classic* in the ⋯ menu brings the display and the cards of before, kept in
//!   `settings.json` and worn by the next start; *The astrolabe* brings it back; the
//!   colourways dress both.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::caelum::face::{Hits, KNOBS};
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1700.0, 1000.0);
/// The width's word on the sky: only the astrolabe has it.
const ASTROLABE: &str = "a band's width: the tail's measured level, shared by the climb, 48 dB";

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
    /// The last frame's words and where they are.
    words: Vec<(String, Rect)>,
}

impl Rig {
    /// The app as it starts, Caelum added to a track and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, Caelum on its first track's strip, its editor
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
        app.add_effect(strip, EffectKind::Shimmer);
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

    fn button(p: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    fn click(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Self::button(p, true)]);
        self.frame(vec![Self::button(p, false)]);
        self.frames(2);
    }

    fn double_click(&mut self, p: Pos2) {
        // 0.7 s first: egui counts a click as the third of a triple, not the second of a double,
        // when the click before the last one came within 0.6 s, wherever it was.
        self.frames(14);
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerMoved(p)]);
        for _ in 0..2 {
            self.frame(vec![Self::button(p, true)]);
            self.frame(vec![Self::button(p, false)]);
        }
        self.frames(2);
    }

    /// A drag of `by` from `p`.
    fn drag(&mut self, p: Pos2, by: Vec2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Self::button(p, true)]);
        for i in 1..=4 {
            self.frame(vec![Event::PointerMoved(p + by * (i as f32 / 4.0))]);
        }
        self.frame(vec![Self::button(p + by, false)]);
        self.frames(2);
    }

    /// A Ctrl+click on a knob, `text` typed and Enter.
    fn type_in(&mut self, p: Pos2, text: &str) {
        let ctrl = Modifiers::COMMAND;
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::ModifiersChanged(ctrl)]);
        for pressed in [true, false] {
            self.frame(vec![Event::PointerButton {
                pos: p,
                button: PointerButton::Primary,
                pressed,
                modifiers: ctrl,
            }]);
        }
        self.frame(vec![Event::ModifiersChanged(Modifiers::NONE)]);
        self.frames(2);
        self.frame(vec![Event::Text(text.into())]);
        for pressed in [true, false] {
            self.frame(vec![Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }
        self.frames(3);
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
        self.app.fx.caelum.face.hits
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

    /// A key clicked sets `key` to `want`; undo puts it back in one step.
    fn press(&mut self, rect: Rect, key: &str, want: f32) {
        let before = self.get(key);
        assert_ne!(before, want, "{key} already {want}");
        self.click(rect.center());
        assert_eq!(self.get(key), want, "{key} set by its key");
        self.app.undo();
        assert_eq!(self.get(key), before, "{key} undone in one step");
        self.frames(1);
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
        let more = self.app.fx.caelum.chrome.more_button.expect("the ⋯ key");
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

fn knob(h: &Hits, key: &str) -> Rect {
    h.knobs[KNOBS.iter().position(|k| k.key == key).unwrap()]
}

#[test]
fn the_astrolabe_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let _t = turn();
    let mut r = Rig::new();
    assert!(
        !face::classic("caelum"),
        "the astrolabe with nothing chosen"
    );
    for w in [
        ASTROLABE,
        "The tank and the shimmer rising",
        "Shimmer voices",
        "Shimmer",
        "Tone",
        "Motion",
        "Ducking",
        "Decay by octave",
        "Damping",
        "Space",
        "Tank",
        "Output",
        "Endless",
        "Infinite",
        "Freeze",
        "Sustain",
        "Input",
        "8 lines",
        "16 lines",
        "Play something: the tail climbs here",
        "63 Hz",
        "8 kHz",
        "Free",
        "Eight seconds ago",
        "Now",
    ] {
        assert!(r.has(w), "«{w}» on the astrolabe: {:?}", r.all());
    }

    // Its words are the parameters'; the scale is the first voice's own steps.
    r.set("shim", 0.4);
    r.set("pa", 7.0);
    r.set("pblvl", 0.5);
    r.set("pb", -12.0);
    r.set("psync", 4.0);
    r.frames(2);
    for w in [
        "First voice +7 st",
        // The dot stands between the voices, a word of its own with a hair more on each side.
        "·",
        "Second voice −12 st, level 50 %",
        "+14 st",
        "+28 st",
        "−24 st",
        "1/8",
    ] {
        assert!(r.has(w), "«{w}»: {:?}", r.all());
    }
    // The two voices on one line, the dot clear of both.
    let voice = |name: &str| {
        let line = |t: &str| t == name || (t.starts_with(name) && t.contains(" st"));
        let at = r.words.iter().find(|(t, _)| line(t)).map(|(_, x)| *x);
        at.unwrap_or_else(|| panic!("{name}: {:?}", r.all()))
    };
    let [first, dot, second] = ["First voice", "\u{b7}", "Second voice"].map(voice);
    assert!(first.right() < dot.left(), "{first:?} {dot:?}");
    assert!(dot.right() < second.left(), "{dot:?} {second:?}");
    for _ in 0..5 {
        r.app.undo();
    }
    r.frames(2);

    // The knobs: each dragged, one undo step each.
    let h = r.hits();
    for (rect, k) in h.knobs.iter().zip(KNOBS) {
        r.nudge(*rect, k.key);
    }
    r.nudge(h.sustain, "isus");

    // A value typed in its well.
    r.type_in(knob(&h, "size").center(), "42");
    assert!((r.get("size") - 0.42).abs() < 1e-3, "{}", r.get("size"));
    assert!(r.has("42"), "the well says it");
    r.app.undo();
    assert_eq!(r.get("size"), 0.72, "typed: one step");
    r.frames(2);

    // The keys, each one undo step.
    r.press(h.lines[0], "lines", 0.0);
    let keys = r.app.fx.caelum.endless_rects();
    r.press(keys[0], "inf", 1.0);
    r.press(keys[1], "freeze", 1.0);
    let seen = r.controls();

    // The astrolabe: the alidade to a fifth over the octave, the needle to a fourth below.
    let at = |r: &Rig, st: f32| r.app.fx.caelum.voice_point(st).unwrap();
    let (from, to) = (at(&r, 12.0), at(&r, 19.0));
    r.drag(from, to - from);
    assert_eq!((r.get("pa"), r.get("pb")), (19.0, 7.0));
    let (from, to) = (at(&r, 7.0), at(&r, -5.0));
    r.drag(from, to - from);
    assert_eq!((r.get("pa"), r.get("pb")), (19.0, -5.0));
    r.app.undo();
    r.app.undo();
    assert_eq!((r.get("pa"), r.get("pb")), (12.0, 7.0), "a step each");
    r.frames(2);

    // The tubes take the decay; while infinite they show ∞ and take no drag.
    let (rack, y) = r.app.fx.caelum.decay_rack(6.5).unwrap();
    let (_, y12) = r.app.fx.caelum.decay_rack(12.0).unwrap();
    let p = Pos2::new(rack.left() + rack.width() * 0.3, y);
    r.drag(p, Vec2::new(0.0, y12 - y));
    assert_eq!(r.get("decay"), 12.0);
    r.app.undo();
    assert_eq!(r.get("decay"), 6.5, "one step");
    r.set("inf", 1.0);
    r.frames(2);
    assert!(!r.has("60 s"), "∞ stands for the top of the scale");
    r.drag(p, Vec2::new(0.0, y12 - y));
    assert_eq!(r.get("decay"), 6.5);

    // The gauge takes the sustain, a double click puts it back.
    let (gauge, x1) = r.app.fx.caelum.sustain_gauge(1.0).unwrap();
    let (_, x) = r.app.fx.caelum.sustain_gauge(0.4).unwrap();
    let p = Pos2::new(x1, gauge.center().y);
    r.drag(p, Vec2::new(x - x1, 0.0));
    assert!((r.get("isus") - 0.4).abs() < 0.011, "{}", r.get("isus"));
    assert!(r.has("40 %"), "{:?}", r.all());
    r.double_click(Pos2::new(x, p.y));
    assert_eq!(r.get("isus"), 1.0);
    for _ in 0..3 {
        r.app.undo();
    }
    assert_eq!((r.get("isus"), r.get("inf")), (1.0, 0.0));
    r.frames(2);

    // Classic from the ⋯ menu: every one of its controls is on the astrolabe.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("caelum"));
    assert!(!r.has(ASTROLABE), "the cards, not the astrolabe");
    let classic = r.controls();
    r.frames(1);
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the astrolabe: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    let view = r.app.settings.unit_views.get("caelum").cloned();
    assert_eq!(view.as_deref(), Some("classic"));
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"caelum\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("caelum"), "kept across starts");
    assert!(!again.has(ASTROLABE));
    again.choose("The astrolabe");
    again.frames(2);
    assert!(!face::classic("caelum"));
    assert!(again.has(ASTROLABE), "the astrolabe again");

    // A colourway dresses it and leaves the face chosen as it is.
    again.choose("Aurora");
    again.frames(2);
    let ways = &again.app.settings.unit_colourways;
    assert!(ways.values().any(|w| w == "aurora"), "{ways:?}");
    assert!(again.has(ASTROLABE), "the astrolabe in Aurora");
    again.choose("Night");
}

/// Through the real engine: a band's first part, Caelum on its strip. The sky climbs by the
/// voice's interval at the level the unit measured; once the tail is gone it holds and the
/// face rests.
#[test]
fn the_sky_reads_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    let _t = turn();
    set_view("caelum", "astrolabe");
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    set_view("caelum", "astrolabe");
    let others: Vec<StripId> = r
        .app
        .project()
        .strips
        .iter()
        .map(|s| s.id)
        .filter(|s| *s != r.strip)
        .collect();
    for s in others {
        r.app.exec(Command::SetStripMute { id: s, muted: true });
    }
    // A short tail that shimmers hard, in fifths, its loop's tone open to a bass.
    r.set("decay", 3.0);
    r.set("shim", 1.0);
    r.set("pa", 7.0);
    r.set("slo", 20.0);
    r.frames(2);
    assert!(r.has("Play something: the tail climbs here"));
    assert!(!r.app.fx.caelum.face.live(), "nothing heard: at rest");
    r.app.toggle_play();
    r.frames(2);
    let mut loud = 0.0f32;
    for _ in 0..80 {
        // A frame is 50 ms: five blocks of 512 and a little.
        loud = loud.max(heard(&mut proc, 5));
        r.frames(1);
    }
    assert!(loud > 1e-3, "the part plays");
    let tail = &r.app.fx.caelum.face.tail;
    assert!(
        tail.live() && tail.len() > 60,
        "{} rows, live {}, {:?}",
        tail.len(),
        tail.live(),
        &r.app.fx_telemetry_of(r.fx, EffectKind::Shimmer)[..28]
    );
    let peaks: Vec<f32> = [0, 7, 14].iter().map(|st| tail.peak(*st)).collect();
    assert!(
        peaks.iter().all(|v| *v > 0.1),
        "a step at a time: {peaks:?}"
    );
    assert!([1, 5, 12, -7].iter().all(|st| tail.peak(*st) == 0.0));
    // The bands add up to the level measured.
    let tel = r.app.fx_telemetry_of(r.fx, EffectKind::Shimmer);
    let level = tel[cantus_engine::fx::caelum::t::LEVEL];
    assert!(
        level > -60.0,
        "the unit's own number reaches the editor: {level}"
    );
    if level > -45.0 {
        let last = tail.len() - 1;
        let sum: f32 = (-72..=72)
            .map(|st| tail.width(last, st))
            .filter(|w| *w > 0.0)
            .map(|w| 10f32.powf((w * 48.0 - 60.0) / 10.0))
            .sum();
        let sum = 10.0 * sum.log10();
        assert!(
            (sum - level).abs() < 3.0,
            "{sum} dB of bands, {level} measured"
        );
    }
    assert!(!r.has("Play something: the tail climbs here"));

    // Stopped: the tail dies while the blocks still run; past it the sky holds.
    r.app.toggle_play();
    for _ in 0..400 {
        heard(&mut proc, 5);
        r.frames(1);
    }
    assert!(
        !r.app.fx.caelum.face.live(),
        "the tail gone: no frame asked"
    );
    let held = r.app.fx.caelum.face.tail.len();
    // The unit's words: the status bar says how long the last late block took, which changes
    // on a machine this busy.
    let own = |r: &Rig| -> Vec<(String, Rect)> {
        let bar = SCREEN.y - 24.0;
        let mut own = r.words.clone();
        own.retain(|(_, at)| at.max.y < bar);
        own
    };
    let words = own(&r);
    for _ in 0..4 {
        heard(&mut proc, 30);
        r.frames(2);
    }
    assert_eq!(
        r.app.fx.caelum.face.tail.len(),
        held,
        "nothing moves at rest"
    );
    assert_eq!(own(&r), words);
    assert!(held > 60, "what was heard is still there to read");
}
