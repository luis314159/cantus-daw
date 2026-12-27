//! Cedo's recorder end to end (round 51's seventh batch, ADR 0190's way), on the boot path:
//! an app made by `CantusApp::assemble`, Cedo inserted on a strip and its editor opened as a
//! user opens it, drawn by the app's own frame:
//!
//! - the recorder is the face with nothing chosen, and in each trigger every control of the
//!   editor is on its deck — each dragged, each undone in one step; a value typed; the
//!   trigger's keys; the key's strip and the notes' track chosen from their fields;
//! - the glasses are editors: a point of the shape and the gauge drag, the crossover and the
//!   split answer in Lows, the envelope's handle and the threshold in Sidechain;
//! - through the real engine, playing, the paper runs, the engine's words say the reduction
//!   the unit sends; when the song stops it holds and the face asks for no frame (ADR 0106);
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn by
//!   the next start; *Recorder* brings it back;
//! - every trigger with every band fits in both languages, at 75, 100 and 200 %.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::cedo::edit;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1700.0, 1000.0);
/// The linear floor's cost on its own line: only the recorder writes it apart.
const FACE: &str = "60 Hz \u{b7} 36.8 ms";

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
    /// The keys held.
    mods: Modifiers,
    screen: Vec2,
    /// The last frame's words and where they are.
    words: Vec<(String, Rect)>,
}

/// The words of a shape and of the shapes in it, where they are.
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

impl Rig {
    /// The starter's song and a kick's track beside it, to key the ducker.
    fn new() -> Rig {
        let mut p = cantus_ui::starter_project();
        let kick = p.make_track("Kick");
        p.tracks.push(kick);
        Rig::with(p).0
    }

    /// `project` as the app starts with it, Cedo on its first track's strip, its editor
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
        app.add_effect(strip, EffectKind::Ducker);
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
            screen: SCREEN,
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
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.screen)),
            time: Some(self.t),
            predicted_dt: 1.0 / 60.0,
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.frame(ui));
        out.textures_delta.clear();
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

    fn spec(&self) -> EffectSpec {
        self.app
            .project()
            .effect(self.strip, self.fx)
            .unwrap()
            .spec
            .clone()
    }

    fn get(&self, key: &str) -> f32 {
        self.spec().get(key)
    }

    fn set(&mut self, key: &str, value: f32) {
        let (strip, effect) = (self.strip, self.fx);
        self.app.exec(Command::SetEffectParam {
            strip,
            effect,
            key: key.into(),
            value,
        });
        self.frames(2);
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

    fn knob(&self, key: &str) -> Rect {
        self.app
            .fx
            .cedo
            .recorder
            .hits
            .knob(key)
            .unwrap_or_else(|| panic!("no knob {key}"))
    }

    /// A control moved by a drag (up, or down when up moves nothing), then undone. Three
    /// quarters of the travel, so a choice of two crosses its middle.
    fn nudge(&mut self, key: &str) {
        let at = self.knob(key).center();
        let before = self.get(key);
        self.drag(at, Vec2::new(0.0, -150.0));
        if self.get(key) == before {
            self.drag(at, Vec2::new(0.0, 150.0));
        }
        assert_ne!(self.get(key), before, "{key} dragged");
        self.app.undo();
        assert_eq!(self.get(key), before, "{key} undone in one step");
        self.frames(1);
    }

    /// Each of `keys` on the deck and nothing else, each answering its drag.
    fn deck(&mut self, keys: &[&str]) {
        let drawn: BTreeSet<&str> = self
            .app
            .fx
            .cedo
            .recorder
            .hits
            .knobs
            .iter()
            .map(|(k, _)| *k)
            .collect();
        assert_eq!(drawn, keys.iter().copied().collect());
        for key in keys {
            self.nudge(key);
        }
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

    /// Choose the trigger by its key on the deck (or on the card's switch).
    fn trigger(&mut self, i: usize) {
        let p = self.app.fx.cedo.trigger_choice(i).expect("the trigger");
        self.click(p);
        assert_eq!(self.get("trig"), i as f32, "the trigger's key {i}");
    }

    /// Open the ⋯ menu and choose the row that says `row`.
    fn choose(&mut self, row: &str) {
        let more = self.app.fx.cedo.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }

    /// The controls each trigger offers, by trigger.
    fn inventory(&mut self) -> [BTreeSet<String>; 3] {
        let mut out: [BTreeSet<String>; 3] = Default::default();
        self.set("band", 1.0);
        for (i, set) in out.iter_mut().enumerate() {
            self.set("trig", i as f32);
            *set = self.controls();
        }
        out
    }
}

/// The band's and the output's knobs, on every deck.
const ALWAYS: [&str; 9] = [
    "band", "xhz", "xover", "lfloor", "depth", "link", "mix", "out", "listen",
];

fn with(own: &[&'static str]) -> Vec<&'static str> {
    own.iter().chain(&ALWAYS).copied().collect()
}

#[test]
fn the_recorder_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let _t = turn();
    let mut r = Rig::new();
    assert!(!face::classic("cedo"), "the recorder with nothing chosen");
    for w in [
        FACE,
        "Ducking engine",
        "Ducking shape, one cycle",
        "The last four seconds",
        "cycle starts",
        "Follows the song's tempo",
        "Reduction",
        "0.0 dB",
        "1/4",
        "Lin. floor",
        "Depth",
    ] {
        assert!(r.has(w), "«{w}» on the recorder: {:?}", r.all());
    }

    // Tempo's deck: every knob dragged, one undo step each.
    assert_eq!(r.get("trig"), 1.0);
    r.deck(&with(&["div", "swing", "edge"]));

    // A value typed with Ctrl+click: 12 dB of depth, one undo step; a double-click puts the
    // default back.
    let before = r.get("depth");
    let at = r.knob("depth").center();
    r.type_in(at, "12");
    assert_eq!(r.get("depth"), 12.0, "typed");
    assert!(r.has("−12 dB"), "the scale's foot follows: {:?}", r.all());
    r.app.undo();
    r.frames(2);
    assert_eq!(r.get("depth"), before, "typing is one step");
    r.frames(12);
    let mix = r.knob("mix").center();
    r.type_in(mix, "40");
    assert!((r.get("mix") - 0.4).abs() < 1e-4, "40 %: {}", r.get("mix"));
    r.frames(12);
    r.double_click(mix);
    assert_eq!(r.get("mix"), 1.0, "double-click: 100 %");
    r.app.undo();
    r.app.undo();
    r.frames(2);

    // The shape's point drags on the glass; the gauge deepens the duck.
    let spec = r.spec();
    let p = r.app.fx.cedo.shape_point(&spec, 1).unwrap();
    r.drag(p, Vec2::new(0.0, 60.0));
    let moved = edit::shape_of(&r.spec()).points;
    assert!(moved[1].y > 0.1, "the point dragged down: {:?}", moved[1]);
    r.app.undo();
    assert!(r.spec().cedo.is_none(), "one step");
    r.frames(1);
    let g = r.app.fx.cedo.gauge().unwrap();
    r.drag(g.center(), Vec2::new(0.0, 24.0));
    assert!(r.get("depth") > before + 3.0, "the gauge dragged down");
    r.app.undo();
    r.frames(1);
    assert_eq!(r.get("depth"), before);

    // Lows: the split's strip under the shape, its line and its word.
    r.set("band", 1.0);
    let line = r.app.fx.cedo.crossover_at(&r.spec()).expect("the strip");
    r.drag(line, Vec2::new(80.0, 0.0));
    assert!(r.get("xhz") > 200.0, "the crossover dragged");
    r.app.undo();
    r.frames(1);
    let split = r.app.fx.cedo.split_word().unwrap();
    r.click(split.center());
    assert_eq!(r.get("xover"), 1.0, "the split's word clicked");
    r.app.undo();
    r.app.undo();
    r.frames(1);
    assert_eq!((r.get("xover"), r.get("band")), (0.0, 0.0));

    // The song's paper with swing says the cycles' two lengths.
    r.set("swing", 0.5);
    assert!(
        r.words.iter().any(|(t, _)| t.contains("SWING 50 %")),
        "{:?}",
        r.all()
    );
    r.app.undo();
    r.frames(1);

    // MIDI's deck, and the track whose notes fire it.
    r.trigger(2);
    assert!(r.has("Notes from"), "{:?}", r.all());
    r.deck(&with(&["div", "vel", "edge"]));
    let field = r.app.fx.cedo.source_field.expect("the notes' field");
    r.click(field.center());
    let track = r.app.project().tracks[1].clone();
    let row = r.word(&track.name).expect("the track in the list");
    r.click(row.center());
    let from = |r: &Rig| r.app.project().effect(r.strip, r.fx).unwrap().midi_from;
    assert_eq!(from(&r), Some(track.id));
    r.app.undo();
    assert_eq!(from(&r), None, "one step");

    // Sidechain's deck, the key's strip, the envelope's handle and the threshold's line.
    r.trigger(0);
    r.frames(1);
    for w in ["Key filter", "Envelope", "key's level", "threshold", "Hit"] {
        assert!(r.has(w), "«{w}»: {:?}", r.all());
    }
    r.deck(&with(&[
        "thr", "look", "det", "rms", "kfilt", "khz", "kq", "att", "hold", "rel", "rshape",
    ]));
    let field = r.app.fx.cedo.source_field.expect("the key's field");
    r.click(field.center());
    let own = r.strip;
    let key = r
        .app
        .project()
        .strips
        .iter()
        .map(|s| s.id)
        .find(|id| *id != own && !r.app.project().routing_would_cycle(*id, Some(own)))
        .expect("another strip");
    let label = r
        .app
        .capture_label(cantus_engine::CaptureTarget::Strip(key));
    let row = r.word(&label).expect("the strip in the list");
    r.click(row.center());
    let from = |r: &Rig| r.app.project().effect(r.strip, r.fx).unwrap().sidechain;
    assert_eq!(from(&r), Some(key));
    r.app.undo();
    assert_eq!(from(&r), None, "one step");
    r.frames(1);
    let spec = r.spec();
    let h = r.app.fx.cedo.env_handle(&spec, 2).unwrap();
    r.drag(h, Vec2::new(-60.0, 0.0));
    assert!(
        r.get("rel") < spec.get("rel"),
        "the release dragged shorter"
    );
    r.app.undo();
    r.frames(1);
    let line = r.app.fx.cedo.threshold_at(&spec).unwrap();
    r.drag(line, Vec2::new(0.0, -10.0));
    assert!(r.get("thr") > spec.get("thr") + 5.0, "the threshold raised");
    r.app.undo();
    r.frames(1);

    // The recorder offers what Classic does, trigger by trigger.
    let own = r.inventory();
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("cedo"));
    assert!(!r.has(FACE), "the cards, not the recorder");
    let classic = r.inventory();
    for (i, (c, o)) in classic.iter().zip(&own).enumerate() {
        assert!(
            c.is_subset(o),
            "trigger {i}: Classic's {:?} are not on the recorder",
            c.difference(o).collect::<Vec<_>>()
        );
    }
    assert_eq!(
        r.app.settings.unit_views.get("cedo").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"cedo\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("cedo"), "kept across starts");
    assert!(!again.has(FACE));
    again.choose("Recorder");
    again.frames(2);
    assert!(!face::classic("cedo"));
    assert!(again.has(FACE), "the recorder again");
}

impl Rig {
    /// A Ctrl+click on a knob, `text` typed and Enter.
    fn type_in(&mut self, at: Pos2, text: &str) {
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

/// Through the real engine: a part plays, Cedo pumps it on the beat. The paper runs, the
/// words say the reduction the unit sends; stopped, it holds and the face rests.
#[test]
fn the_recorder_reads_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    let _t = turn();
    set_view("cedo", "recorder");
    let part = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(part);
    set_view("cedo", "recorder");
    r.frames(2);
    assert!(
        r.has("Waiting for the song to play"),
        "nothing heard yet: {:?}",
        r.all()
    );
    assert!(!r.app.fx.cedo.recorder.live());
    r.app.toggle_play();
    let mut loud = 0.0f32;
    let mut lit = 0;
    let mut said = 0;
    let mut deepest = 0.0f32;
    for _ in 0..80 {
        // Five blocks of 512 a frame: about the frame's own twentieth of a second.
        loud = loud.max(heard(&mut proc, 5));
        r.frames(1);
        lit += usize::from(r.app.fx.cedo.recorder.live());
        // The words by the playhead are the readout's reduction.
        for (t, _) in &r.words {
            if let Some(db) = t
                .split("\u{a0}dB\u{a0}now")
                .next()
                .filter(|x| x.len() < t.len())
            {
                assert!(r.has(&format!("{db} dB")), "«{t}» and its readout");
                deepest = deepest.max(db.trim_start_matches('\u{2212}').parse().unwrap());
                said += 1;
            }
        }
    }
    assert!(loud > 1e-3, "the part plays");
    assert!(lit > 70, "playing: the paper runs ({lit} of 80)");
    assert!(
        said > 60,
        "the reduction said by the playhead ({said} of 80)"
    );
    assert!(
        (4.0..=9.05).contains(&deepest),
        "the pump's nine decibels passed: {deepest}"
    );
    let points = r.app.fx.cedo.history_len();
    assert!(points > 60, "the paper's points: {points}");

    // Stopped: the unit's readings stand still; the paper holds and the face rests.
    r.app.toggle_play();
    for _ in 0..40 {
        heard(&mut proc, 5);
        r.frames(1);
    }
    r.frames(8);
    let held = r.app.fx.cedo.history_len();
    assert!(held >= points, "the paper keeps what it wrote");
    let words = r.all().iter().map(|w| w.to_string()).collect::<Vec<_>>();
    r.frames(6);
    assert_eq!(r.app.fx.cedo.history_len(), held, "nothing moves at rest");
    assert_eq!(words, r.all(), "nor any word");
    assert!(
        !r.app.fx.cedo.recorder.live(),
        "at rest, the face asks for no frame"
    );
}

/// Every trigger with every band, in both languages, at the smallest window, 100 and 200 %:
/// no word elided, none out of the face, none on another (`faces_words_fit`'s rule, which
/// sees the state a fresh insert has).
#[test]
fn every_trigger_and_band_fits_in_both_languages() {
    use cantus_ui::i18n::Locale;
    use cantus_ui::views::fx::{demo_feed, frame, unit_view::set_view};
    const WIDE: Vec2 = Vec2::new(2900.0, 1900.0);
    let _t = turn();
    set_view("cedo", "recorder");
    let mut wrong = Vec::new();
    for locale in [Locale::Es, Locale::En] {
        for k in [0.75f32, 1.0, 2.0] {
            let (mut r, _proc) = Rig::with(cantus_ui::starter_project());
            set_view("cedo", "recorder");
            cantus_ui::i18n::set_thread_locale(locale);
            r.screen = WIDE;
            frame::shell_of(EffectKind::Ducker).set_scale(&r.ctx, k);
            for (trig, band) in (0..3).flat_map(|t| (0..3).map(move |b| (t, b))) {
                r.set("trig", trig as f32);
                r.set("band", band as f32);
                r.set("xover", (band == 1) as u8 as f32);
                r.set("swing", if trig == 1 { 0.4 } else { 0.0 });
                demo_feed(&mut r.app, EffectKind::Ducker);
                r.frames(3);
                let key = egui::Id::new(("fx-editor", r.fx.0)).value();
                let (w, _) = cantus_ui::views::workspace_device::shown(&r.ctx, key).unwrap();
                let body = Rect::from_min_max(
                    w.min + Vec2::new(0.0, 28.0 * k),
                    w.max - Vec2::new(0.0, 24.0 * k),
                );
                let face = r.on_window(w.center());
                let face: Vec<_> = face
                    .iter()
                    .filter(|(t, x)| !t.trim().is_empty() && body.contains(x.center()))
                    .collect();
                let tag = format!("{locale:?} {k} trig {trig} band {band}");
                assert!(face.len() > 40, "{tag}: {} words", face.len());
                let row = |x: &Rect| x.shrink2(Vec2::new(0.5, x.height() * 0.25));
                for (i, (a, ra)) in face.iter().enumerate() {
                    if a.ends_with('\u{2026}') || !body.expand(0.5).contains_rect(*ra) {
                        wrong.push(format!("{tag}: «{a}» cut or out at {ra:?}"));
                    }
                    for (b, rb) in &face[i + 1..] {
                        let x = row(ra).intersect(row(rb));
                        if x.width() > 0.5 && x.height() > 0.5 {
                            wrong.push(format!("{tag}: «{a}» {ra:?} on «{b}» {rb:?}"));
                        }
                    }
                }
            }
        }
    }
    cantus_ui::i18n::set_thread_locale(Locale::En);
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

impl Rig {
    /// The words of the layer on top at `p`: the window's, not the app's behind it.
    fn on_window(&mut self, p: Pos2) -> Vec<(String, Rect)> {
        self.t += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.screen)),
            time: Some(self.t),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut words = Vec::new();
        let mut out = self.ctx.run_ui(input, |ui| {
            app.frame(ui);
            words.clear();
            let Some(layer) = ui.ctx().layer_id_at(p) else {
                return;
            };
            ui.ctx().graphics(|g| {
                for c in g.get(layer).into_iter().flat_map(|l| l.all_entries()) {
                    walk(&c.shape, &mut words);
                }
            });
        });
        out.textures_delta.clear();
        words
    }
}
