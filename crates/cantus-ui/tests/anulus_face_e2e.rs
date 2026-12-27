//! Anulus's module end to end (round 51's second batch, ADR 0190's way), on the boot path:
//! an app made by `CantusApp::assemble`, Anulus inserted on a strip and its editor opened as
//! a user opens it, drawn by the app's own frame:
//!
//! - the module is the face with nothing chosen, and every control of the editor is on it —
//!   the frequency, the three waves, the stereo phase, the LFO's rate (or note value), its
//!   clock, its six shapes and its swing, the mix and the output — each change undone in
//!   one step; its words are the parameters' («c = 660 Hz», «E5 +2 ct»);
//! - through the real engine, the level window and the LFO's lamp read the unit's
//!   telemetry; when the sound stops they stop (ADR 0106);
//! - the scope's partials are the ones the analyser's pairs carry, to within a hertz, and
//!   the mirror puts them at c − f and c + f; with no new pairs it is not remade;
//! - *Classic* in the ⋯ menu brings the cards of before with the same controls, kept in
//!   `settings.json` and worn by the next start; *The module* brings it back; with *Units
//!   wear their own faces* off the menu offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::anulus::module::Hits;
use cantus_ui::views::fx::anulus::scope;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1600.0, 1000.0);
const CAPTION: &str = "A partial at f comes out at c \u{2212} f and c + f";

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
    /// The app as it starts, Anulus added to a track and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, the unit on its first track's strip, its
    /// editor open; the engine's processor to play it.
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
        app.add_effect(strip, EffectKind::RingMod);
        let fx = app
            .project()
            .strip(strip)
            .unwrap()
            .effects
            .last()
            .unwrap()
            .id;
        app.open_effect_editor(strip, fx);
        let mut r = Rig {
            app,
            ctx,
            t: 0.0,
            strip,
            fx,
            words: Vec::new(),
        };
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

    fn has(&self, text: &str) -> bool {
        self.words.iter().any(|(t, _)| t.eq_ignore_ascii_case(text))
    }

    fn word(&self, text: &str) -> Option<Rect> {
        self.words.iter().find(|(t, _)| t == text).map(|(_, r)| *r)
    }

    fn hits(&self) -> Hits {
        self.app.fx.anulus.module.hits
    }

    /// A knob moved by a drag (up, or down when up moves nothing), then undone.
    fn nudge(&mut self, rect: Rect, key: &str) {
        let before = self.get(key);
        self.drag(rect.center(), Vec2::new(0.0, -70.0));
        if self.get(key) == before {
            self.drag(rect.center(), Vec2::new(0.0, 70.0));
        }
        assert_ne!(self.get(key), before, "{key} dragged");
        self.app.undo();
        assert_eq!(self.get(key), before, "{key} undone in one step");
        self.frames(1);
    }

    /// The names of the controls the next frame draws: the knobs (from their cells) and
    /// the stepped controls (from their learn offers).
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
        let more = self.app.fx.anulus.chrome.more_button.expect("the ⋯ key");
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

#[test]
fn the_module_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(!face::classic("anulus"), "the module with nothing chosen");
    assert!(r.has(CAPTION), "the module is shown");
    assert!(r.has("Level") && r.has("Clock"), "its panels' words");

    // Its words are the parameters'.
    r.set("freq", 660.0);
    r.set("lfo", 5.0);
    r.frames(2);
    assert!(r.has("c = 660 Hz"), "the chip is the carrier's frequency");
    assert!(r.has("E5 +2 ct"), "the carrier's note and its cents");
    assert!(
        r.has("LFO swing \u{b1}5 st"),
        "the legend's swing is the LFO's"
    );
    r.set("lfo", 0.0);
    r.frames(2);
    assert!(
        !r.has("LFO swing \u{b1}5 st"),
        "no swing, no swing in the legend"
    );

    // The swing first: the LFO's group is greyed while it moves nothing.
    let swing = r.hits().swing;
    r.drag(swing.center(), Vec2::new(0.0, -60.0));
    assert!(r.get("lfo") > 0.0, "the swing dragged up");

    // The three waves, each by its key, one undo each.
    for wave in [2usize, 1, 0] {
        let before = r.get("wave");
        r.click(r.hits().waves[wave].center());
        assert_eq!(r.get("wave"), wave as f32, "wave {wave}");
        if before != wave as f32 {
            r.app.undo();
            assert_eq!(r.get("wave"), before, "one step");
            r.app.redo();
        }
        r.frames(1);
    }
    // The six shapes, each chosen by its key.
    for i in [1usize, 2, 3, 4, 5, 0] {
        r.click(r.hits().shapes[i].center());
        assert_eq!(r.get("shape"), i as f32, "shape {i}");
    }
    // The clock: Sync, the note value; Free, the rate.
    r.click(r.hits().clock[1].center());
    assert_eq!(r.get("sync"), 1.0);
    let rate = r.hits().rate;
    r.nudge(rate, "div");
    let module = r.controls();
    r.click(r.hits().clock[0].center());
    assert_eq!(r.get("sync"), 0.0);
    let rate = r.hits().rate;
    r.nudge(rate, "rate");
    let h = r.hits();
    for (rect, key) in [
        (h.freq, "freq"),
        (h.spread, "spread"),
        (h.swing, "lfo"),
        (h.mix, "mix"),
        (h.out, "out"),
    ] {
        r.nudge(rect, key);
    }
    for name in [
        "Frequency",
        "Carrier",
        "Stereo phase",
        "Sync",
        "Note value",
        "Shape",
        "LFO swing",
        "Mix",
        "Output",
    ] {
        assert!(module.contains(name), "{name} on the module: {module:?}");
    }

    // Classic from the ⋯ menu: the cards of before, the same controls, kept.
    r.click(r.hits().clock[1].center());
    let module = r.controls();
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("anulus"));
    assert!(!r.has(CAPTION), "the cards, not the module");
    assert_eq!(r.controls(), module, "Classic's controls are the module's");
    assert_eq!(
        r.app.settings.unit_views.get("anulus").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"anulus\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("anulus"), "kept across starts");
    assert!(!again.has(CAPTION));
    again.choose("The module");
    again.frames(2);
    assert!(!face::classic("anulus"));
    assert!(again.has(CAPTION), "the module again");

    // With faces off: the cards, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has(CAPTION));
    let more = again.app.fx.anulus.chrome.more_button.expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The module").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// Through the real engine: a band's first part, Anulus on its strip. The level window and
/// the lamp are the unit's telemetry; stopped, they hold.
#[test]
fn the_level_and_the_lamp_read_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("anulus", "module");
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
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
    for (k, v) in [("freq", 660.0), ("mix", 0.7), ("lfo", 5.0), ("wave", 0.0)] {
        r.set(k, v);
    }
    // The song looped with the transport's loop, as a user plays it (it lasts a few
    // seconds): the face is read while the music plays, never in the silence after it nor
    // from a picture held over from it.
    let end = r.app.project().content_end();
    r.app.exec(Command::Batch {
        label_key: "cmd.loop_to_selection".into(),
        commands: vec![
            Command::SetLoopRegion {
                region: Some(cantus_core::LoopRegion {
                    start: cantus_core::Ticks::ZERO,
                    end,
                }),
            },
            Command::SetLoopEnabled { enabled: true },
        ],
    });
    r.app.toggle_play();
    r.frames(2);
    let mut loud = 0.0f32;
    let mut last_bar = 0.0f32;
    for i in 0..40 {
        let out = heard(&mut proc, 4);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (40 - 1 - i) * 4 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
    }
    assert!(loud > 1e-3, "the part plays");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    let md = &r.app.fx.anulus.module;
    assert!(
        md.levels.0 > -60.0 && md.levels.1 > -60.0,
        "the level window reads the telemetry: {:?}",
        md.levels
    );
    assert!(md.lamp > 0.0, "the lamp is lit by the LFO the unit runs");
    // The mirror from the engine's own analyser ring: the music's partials, traced.
    assert!(md.scope.traced, "the input's trace from the engine's ring");
    assert!(
        !md.scope.partials().is_empty(),
        "the music's partials measured from the engine's ring"
    );
    assert!(r.has("c = 660 Hz"));

    // Stopped: no new telemetry — the level and the lamp hold still.
    r.app.toggle_play();
    for _ in 0..10 {
        heard(&mut proc, 8);
        r.frames(1);
    }
    let levels = r.app.fx.anulus.module.levels;
    let lamp = r.app.fx.anulus.module.lamp;
    r.frames(10);
    let md = &r.app.fx.anulus.module;
    assert_eq!(md.levels, levels, "the level window holds");
    assert_eq!(md.lamp, lamp, "the lamp holds");
}

/// The scope's partials are the ones the analyser is fed (the engine's pairs, here a
/// known tone), to within a hertz; the mirror puts each at c − f and c + f.
#[test]
fn the_mirror_measures_the_partials_it_is_fed() {
    let mut r = Rig::new();
    r.set("freq", 1_000.0);
    r.set("wave", 0.0);
    let sr = 48_000.0f64;
    let mut pairs = Vec::with_capacity(2 * 16_384);
    for i in 0..16_384 {
        let t = i as f64 / sr;
        let tau = std::f64::consts::TAU;
        let v = 0.4 * cantus_dsp::math::sin((tau * 300.0 * t) % tau)
            + 0.2 * cantus_dsp::math::sin((tau * 870.0 * t) % tau);
        pairs.push(v as f32);
        pairs.push(0.0);
    }
    // The analyser's pairs as the app pumps them from the engine (`pump_analyser`): the
    // manual engine of a test has no analyser ring, so they are fed the same way here.
    r.app.fx.feed(&pairs);
    r.frames(2);
    let made = r.app.fx.anulus.module.scope.made;
    r.frames(5);
    assert_eq!(
        r.app.fx.anulus.module.scope.made, made,
        "no new pairs, no new picture (ADR 0106)"
    );
    let sc = &r.app.fx.anulus.module.scope;
    assert!(sc.traced, "the input's trace");
    let parts = sc.partials().to_vec();
    assert_eq!(parts.len(), 2, "two partials: {parts:?}");
    assert!((parts[0].0 - 300.0).abs() < 1.0, "{parts:?}");
    assert!((parts[1].0 - 870.0).abs() < 1.0, "{parts:?}");
    assert!((parts[0].1 - 0.4).abs() < 0.03 && (parts[1].1 - 0.2).abs() < 0.03);
    let mut side = [(0.0f32, 0.0f32); 96];
    let n = scope::sidebands(
        &parts,
        1_000.0,
        cantus_dsp::anulus::Wave::Sine,
        2_000.0,
        &mut side,
    );
    let freqs: Vec<f32> = side[..n].iter().map(|s| s.0.round()).collect();
    for want in [700.0, 1_300.0, 130.0, 1_870.0] {
        assert!(
            freqs.iter().any(|f| (f - want).abs() <= 1.0),
            "{want} Hz in {freqs:?}"
        );
    }
    assert!(
        r.has("In (D4)"),
        "the legend names the lowest partial's note"
    );
    assert!(
        r.has("\u{2212}300") && r.has("+300"),
        "the first partial's distances"
    );
}
