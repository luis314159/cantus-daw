//! Arca under the lid end to end (round 51's seventh batch, ADR 0190's way), on the boot
//! path: an app made by `CantusApp::assemble`, Arca inserted on a strip and its editor opened
//! as a user opens it, drawn by the app's own frame:
//!
//! - the open chassis is the face with nothing chosen, and every control of the editor is on
//!   it — the amps, the oversampling, the plate's nine knobs, the cabinet's list, the three
//!   microphones, the microphone on the cone, along its two scales and by its two readings —
//!   each change undone in one step; values typed; a double-click takes back every knob, both
//!   readings and the microphone wherever it is dragged;
//! - the knobs' names stand on one baseline and their values on another, at every scale;
//! - each amp shows its own circuit: the valves and facts, a tone stack's curve that is the
//!   DSP's at the knobs, a cut for the top boost; none chosen, cold sockets;
//! - through the real engine, the valves light and the supply sags with the part; when the
//!   sound stops they cool and the face asks for no frame (ADR 0106);
//! - *Classic* in the ⋯ menu brings the chassis and cabinet of before, kept in
//!   `settings.json` and worn by the next start; *Under the lid* brings it back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::arca::lid::{Hits, KNOBS};
use cantus_ui::views::fx::unit_view::{face, set_view};
use cantus_ui::CantusApp;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1700.0, 1000.0);
/// The tone stack's curve's title: only the open chassis has it.
const LID: &str = "What it passes";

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
    /// The baseline of each word, in pixels.
    feet: Vec<f32>,
    /// Pixels a point.
    ppp: f32,
}

impl Rig {
    /// The app as it starts, Arca added to a track and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, Arca on its first track's strip, its editor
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
        app.add_effect(strip, EffectKind::Amp);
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
            feet: Vec::new(),
            ppp: 1.0,
        };
        r.frames(3);
        r.app.open_effect_editor(strip, fx);
        r.app.fx.pos = Some(Pos2::new(20.0, 20.0));
        r.frames(4);
        (r, proc)
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.t += 0.05;
        let mut viewports = egui::ViewportIdMap::default();
        viewports.insert(
            egui::ViewportId::ROOT,
            egui::ViewportInfo {
                native_pixels_per_point: Some(self.ppp),
                ..Default::default()
            },
        );
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
            time: Some(self.t),
            viewports,
            predicted_dt: 1.0 / 60.0,
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.frame(ui));
        out.textures_delta.clear();
        fn walk(shape: &egui::Shape, out: &mut Vec<(String, Rect)>, feet: &mut Vec<f32>, ppp: f32) {
            match shape {
                egui::Shape::Text(t) => {
                    out.push((
                        t.galley.text().to_string(),
                        t.galley.rect.translate(t.pos.to_vec2()),
                    ));
                    let foot = t.galley.rows.first().and_then(|r| {
                        let g = r.glyphs.first()?;
                        Some((t.pos.y * ppp).round() + ((r.pos.y + g.pos.y) * ppp).round())
                    });
                    feet.push(foot.unwrap_or(f32::NAN));
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out, feet, ppp)),
                _ => {}
            }
        }
        self.words.clear();
        self.feet.clear();
        let ppp = self.ctx.pixels_per_point();
        for c in &out.shapes {
            walk(&c.shape, &mut self.words, &mut self.feet, ppp);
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

    /// The baselines of the face's words whose middle is in `rect`, in pixels, as egui
    /// rounds them. The face's words start at «Oversampling», drawn before its keys and the
    /// knobs: what lies under the editor's window is not read.
    fn feet_in(&self, rect: Rect) -> Vec<f32> {
        let first = self
            .words
            .iter()
            .rposition(|(t, _)| t.eq_ignore_ascii_case("Oversampling"));
        let first = first.unwrap_or_else(|| panic!("no face: {:?}", self.all()));
        let words = self.words.iter().zip(&self.feet).skip(first);
        words
            .filter(|((t, w), _)| !t.trim().is_empty() && rect.contains(w.center()))
            .map(|(_, foot)| *foot)
            .collect()
    }

    fn all(&self) -> Vec<&str> {
        self.words.iter().map(|(t, _)| t.as_str()).collect()
    }

    fn hits(&self) -> Hits {
        self.app.fx.arca.lid.hits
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

    /// `key` off its default, then a double-click where `at` says it then is: the default
    /// again, and an undo takes that back. (A click on a scale moves the microphone there
    /// first: a step of its own.)
    fn reset(&mut self, key: &str, at: impl Fn(&Hits) -> Pos2) {
        let was = self.get(key);
        let (default, off) = {
            let effect = self.app.project().effect(self.strip, self.fx).unwrap();
            let p = effect.spec.param(key).unwrap();
            (p.default, p.min + (p.max - p.min) * 0.62)
        };
        self.set(key, off);
        self.frames(12);
        let at = at(&self.hits());
        self.double_click(at);
        assert_eq!(self.get(key), default, "{key}: a double-click, the default");
        self.app.undo();
        assert_ne!(self.get(key), default, "{key}: undone");
        self.set(key, was);
        self.frames(12);
    }

    /// Every choice of a stepped control chooses itself with a click, one undo step each.
    fn choices(&mut self, key: &str, rects: &[Rect]) {
        let before = self.get(key);
        for (i, r) in rects.iter().enumerate() {
            if i as f32 != before {
                self.click(r.center());
                assert_eq!(self.get(key), i as f32, "{key}: its choice {i}");
                self.app.undo();
                assert_eq!(self.get(key), before, "{key}: one undo step");
                self.frames(1);
            }
        }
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
        let more = self.app.fx.arca.chrome.more_button.expect("the menu key");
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
fn the_open_chassis_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let _t = turn();
    let mut r = Rig::new();
    assert!(
        !face::classic("arca"),
        "the open chassis with nothing chosen"
    );
    // As inserted: the clean combo.
    for w in [
        LID,
        "Clean",
        "Wide and sparkling, breaks up late",
        "2 \u{d7} 6V6GT \u{b7} 22 W",
        "Fixed, push-pull",
        "Valve: it sags",
        "12AX7",
        "6V6GT",
        "Rectifier",
        "Supply",
        "V below idle",
        "How hard each valve works",
        "Tone stack",
        "Transformers",
        "Oversampling",
        "Gain",
        "Middle",
        "Presence",
        "Master",
        "Sag",
        "The cabinet",
        "1\u{d7}12 open back",
        "Dynamic",
        "Position",
        "Side view",
        "Distance",
        "Response",
    ] {
        assert!(r.has(w), "«{w}» on the face: {:?}", r.all());
    }

    // The plate's knobs: each dragged, one undo step each.
    let h = r.hits();
    for (rect, kn) in h.knobs.iter().zip(&KNOBS) {
        r.nudge(*rect, kn.key);
    }
    // The amps, the oversampling, the microphones: a click chooses each.
    r.choices("model", &h.models);
    r.choices("os", &h.os);
    r.choices("mic", &h.cab.mics);

    // The cabinet's list.
    let before = r.get("cab");
    r.click(h.cab.field.center());
    let row = r.word("4\u{d7}12 vintage").expect("the list is open");
    r.click(row.center());
    assert_eq!(r.get("cab"), 3.0, "the 4\u{d7}12 chosen");
    assert!(r.has("4\u{d7}12 vintage"), "the field names it");
    r.app.undo();
    assert_eq!(r.get("cab"), before, "one step");
    r.frames(2);

    // The microphone on the cone, along its position's scale, along the side view's.
    let (pos, dist) = (r.get("micpos"), r.get("micdist"));
    let (c, rad) = r.hits().cab.cone.expect("the miked cone");
    r.drag(
        c + Vec2::new(pos * rad, 0.0),
        Vec2::new((0.8 - pos) * rad, 0.0),
    );
    assert!((r.get("micpos") - 0.8).abs() < 0.02, "{}", r.get("micpos"));
    r.app.undo();
    assert_eq!(r.get("micpos"), pos, "one gesture, one step");
    r.frames(1);
    let scale = r.hits().cab.position;
    let at = Pos2::new(scale.left() + pos * scale.width(), scale.bottom() - 1.0);
    r.drag(at, Vec2::new(0.3 * scale.width(), 0.0));
    assert!((r.get("micpos") - pos - 0.3).abs() < 0.02);
    r.app.undo();
    assert_eq!(r.get("micpos"), pos);
    r.frames(1);
    let side = r.hits().cab.distance;
    let x = |cm: f32| side.left() + side.width() * cm.ln() / 30f32.ln();
    let at = Pos2::new(x(dist), side.bottom() - 1.0);
    r.drag(at, Vec2::new(x(10.0) - x(dist), 0.0));
    assert!(
        (r.get("micdist") - 10.0).abs() < 0.3,
        "{}",
        r.get("micdist")
    );
    r.app.undo();
    assert_eq!(r.get("micdist"), dist);
    r.frames(1);

    // Its two readings are cells: dragged, and typed into.
    let [p, d] = r.hits().cab.readings;
    r.nudge(p, "micpos");
    r.nudge(d, "micdist");
    r.type_into(p.center(), "55");
    assert!((r.get("micpos") - 0.55).abs() < 1e-4, "{}", r.get("micpos"));
    r.app.undo();
    r.frames(1);
    r.type_into(r.hits().cab.readings[1].center(), "12.5");
    assert!((r.get("micdist") - 12.5).abs() < 1e-3);
    r.app.undo();
    r.frames(1);

    // A value typed on the plate, and a double-click back to the default.
    let gain = r.hits().knobs[0].center();
    let was = r.get("gain");
    r.type_into(gain, "72");
    assert!(
        (r.get("gain") - 0.72).abs() < 1e-4,
        "typed: {}",
        r.get("gain")
    );
    r.app.undo();
    assert_eq!(r.get("gain"), was, "typing is one step");
    r.frames(12);
    r.double_click(gain);
    assert_eq!(r.get("gain"), 0.5, "double-click: the default");
    r.app.undo();
    r.frames(2);
    // So does every other knob, both readings, and the microphone on the cone and along its
    // two scales.
    for (n, kn) in KNOBS.iter().enumerate() {
        r.reset(kn.key, |h| h.knobs[n].center());
    }
    r.reset("micpos", |h| h.cab.readings[0].center());
    r.reset("micdist", |h| h.cab.readings[1].center());
    r.reset("micpos", |h| {
        let (c, rad) = h.cab.cone.expect("the miked cone");
        c + Vec2::new(0.0, 0.8 * rad)
    });
    let along = |s: Rect| Pos2::new(s.left() + 0.8 * s.width(), s.bottom() - 1.0);
    r.reset("micpos", |h| along(h.cab.position));
    r.reset("micdist", |h| along(h.cab.distance));

    // Classic from the menu: every control of it is on the open chassis.
    let seen = r.controls();
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("arca"));
    assert!(!r.has(LID), "the face of before");
    let classic = r.controls();
    r.click(Pos2::new(5.0, 5.0));
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the face: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"arca\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("arca"), "kept across starts");
    assert!(!again.has(LID));
    again.choose("Under the lid");
    again.frames(2);
    assert!(!face::classic("arca"));
    assert!(again.has(LID), "the open chassis again");
}

/// The nine knobs, large and small: their names on one baseline; their values, each number
/// and its unit, on another — to the pixel, at every scale.
#[test]
fn the_knobs_names_and_values_stand_on_two_lines() {
    let _t = turn();
    set_view("arca.face", "lid");
    let mut r = Rig::new();
    set_view("arca.face", "lid");
    for ppp in [1.0, 1.25, 1.5, 2.0] {
        r.ppp = ppp;
        r.frames(12);
        let (mut names, mut values) = (Vec::new(), Vec::new());
        for knob in r.hits().knobs {
            let (top, foot) = knob.split_top_bottom_at_y(knob.center().y);
            let (n, v) = (r.feet_in(top), r.feet_in(foot));
            assert_eq!((n.len(), v.len()), (1, 2), "{knob:?} at {ppp}");
            names.extend(n);
            values.extend(v);
        }
        assert!(names.iter().all(|y| *y == names[0]), "{ppp}: {names:?}");
        assert!(values.iter().all(|y| *y == values[0]), "{ppp}: {values:?}");
        // The oversampling's keys, their number and their latency on one line too.
        let os: Vec<f32> = r.hits().os.iter().flat_map(|k| r.feet_in(*k)).collect();
        assert_eq!(os.len(), 9, "{ppp}: {os:?}");
        assert!(os.iter().all(|y| *y == os[0]), "{ppp}: {os:?}");
    }
}

/// Each amp's own circuit on the chassis, and the curve the DSP's own network gives at the
/// knobs; with no amp the sockets are empty and there is no curve.
#[test]
fn each_amp_stands_on_its_own_circuit() {
    use cantus_dsp::arca::{net::Knobs, AmpModel};
    let _t = turn();
    set_view("arca", "lid");
    let mut r = Rig::new();
    set_view("arca", "lid");
    let facts = [
        ("2 \u{d7} 6V6GT \u{b7} 22 W", "Valve: it sags"),
        ("2 \u{d7} EL34 \u{b7} 50 W", "Solid state: it holds"),
        ("4 \u{d7} EL84 \u{b7} 30 W", "Valve: it sags"),
        ("4 \u{d7} 6L6GC \u{b7} 100 W", "Solid state: it holds"),
        ("2 \u{d7} 5881 \u{b7} 45 W", "Valve: it sags"),
    ];
    for (n, model) in AmpModel::ALL.into_iter().enumerate() {
        r.set("model", (n + 1) as f32);
        for (key, value) in [("bass", 0.7), ("mid", 0.2), ("treble", 0.6)] {
            r.set(key, value);
        }
        r.frames(2);
        for w in [facts[n].0, facts[n].1] {
            assert!(r.has(w), "{model:?}: «{w}»: {:?}", r.all());
        }
        assert_eq!(r.has("Cut"), model.has_cut(), "{model:?}");
        assert_eq!(r.has("12AY7"), model == AmpModel::Bass);
        let tone = model.tone().expect("a tone stack");
        let k = Knobs {
            bass: r.get("bass") as f64,
            mid: r.get("mid") as f64,
            treble: r.get("treble") as f64,
            ..Knobs::default()
        };
        // Its two ends fall on points of the curve.
        for hz in [50.0f32, 16_000.0] {
            let (of, db) = r.app.fx.arca.lid.curve.level(hz).expect("drawn");
            assert_eq!(of, model);
            let dsp = tone.gain_db(&k, hz as f64) as f32;
            assert!((db - dsp).abs() < 0.02, "{model:?} {hz}: {db} and {dsp}");
        }
    }
    r.set("model", 0.0);
    r.frames(2);
    assert!(r.has("No amp chosen: the valves are cold"), "{:?}", r.all());
    assert!(!r.has(LID) && !r.has("12AX7") && !r.has("Now"));

    // No cabinet: its microphone has nothing to hear, and the panel says so.
    r.set("cab", 0.0);
    r.frames(2);
    assert!(r.hits().cab.cone.is_none());
    assert!(r.has("No cabinet: the amp as from its speaker jack"));
}

/// Through the real engine: a band's bus part, Arca on its strip driven hard. The valves
/// light and the supply sags; stopped, they cool and nothing moves.
#[test]
fn the_open_chassis_glows_with_what_the_engine_runs() {
    let _t = turn();
    set_view("arca", "lid");
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    set_view("arca", "lid");
    r.set("gain", 0.9);
    r.frames(2);
    let cold = r.app.fx.arca.work();
    assert!(cold.preamp < 0.01 && cold.power < 0.01, "cold: {cold:?}");
    assert!(
        r.app.fx.injected.is_none(),
        "nothing stands in for the engine"
    );
    r.app.toggle_play();
    r.frames(2);
    let (mut loud, mut moved) = (0.0f32, 0);
    let (mut pre, mut power, mut sag) = (0.0f32, 0.0f32, 0.0f32);
    for _ in 0..80 {
        loud = loud.max(heard(&mut proc, 6));
        r.frames(1);
        let w = r.app.fx.arca.work();
        pre = pre.max(w.preamp);
        power = power.max(w.power);
        sag = sag.max(w.sag);
        moved += usize::from(w.moving);
    }
    assert!(loud > 1e-3, "the part plays");
    assert!(moved > 40, "playing: the face wants frames ({moved} of 80)");
    assert!(pre > 0.1 && power > 0.05, "the valves light: {pre} {power}");
    assert!(sag > 0.05, "the supply sags: {sag} V");
    assert!(r.has("Now"), "the supply is read: {:?}", r.all());

    // Stopped: the tail dies while the blocks still run, the valves cool, nothing moves.
    r.app.toggle_play();
    for _ in 0..500 {
        heard(&mut proc, 4);
        r.frames(1);
    }
    let held = r.app.fx.arca.work();
    assert!(!held.moving, "at rest: {held:?}");
    assert!(held.preamp < 0.01, "cooled: {held:?}");
    for _ in 0..6 {
        heard(&mut proc, 10);
        r.frames(1);
    }
    assert_eq!(r.app.fx.arca.work(), held, "nothing moves at rest");
}
