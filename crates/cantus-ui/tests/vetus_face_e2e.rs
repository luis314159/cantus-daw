//! Vetus's deck end to end (round 51's seventh batch, ADR 0190's way), on the boot path: an
//! app made by `CantusApp::assemble`, Vetus inserted on a strip and its editor opened as a
//! user opens it, drawn by the app's own frame:
//!
//! - the deck is the face with nothing chosen, and every control of the editor is on it,
//!   each moved by a hand and undone in one step; a value typed in its well; the figures
//!   are the settings the engine runs after Character;
//! - the instruments are controls: the cassette and the record turn back Character, the
//!   plot takes the bits, the rate and the medium's band; a double-click on any dial, line
//!   or ring is its default again;
//! - a module that is off sleeps — its lamps out — and its names keep their ink; bypassed,
//!   the whole face sleeps;
//! - each row of names, of values and of keys stands on one baseline, at every scale;
//! - no dial's name is cut by its cell, in Spanish and in English;
//! - through the real engine the trace is the wobble's own pitch, ±its cents, and the plot
//!   the output's spectrum; when nothing plays it holds and the face asks for no frame (ADR 0106);
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn by
//!   the next start; the object chosen before round 51 is still the object, on both faces.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::unit_view::{face, set_view};
use cantus_ui::views::fx::vetus::deck::{Hits, KEYS, KNOBS, MODULES};
use cantus_ui::CantusApp;
use egui::{Color32, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1700.0, 1000.0);
/// The trace's name: only the deck has it.
const DECK: &str = "Wow and flutter \u{b7} last 2 s";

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
    /// What each word is clipped to.
    clips: Vec<Rect>,
    /// What each word is painted in.
    inks: Vec<Color32>,
    /// The baseline of each word, in pixels.
    feet: Vec<f32>,
    /// Pixels a point.
    ppp: f32,
}

impl Rig {
    /// The app as it starts, Vetus added to a track and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, Vetus on its first track's strip, its editor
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
        app.add_effect(strip, EffectKind::LoFi);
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
            clips: Vec::new(),
            inks: Vec::new(),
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
        fn walk(
            shape: &egui::Shape,
            out: &mut Vec<(String, Rect)>,
            inks: &mut Vec<Color32>,
            feet: &mut Vec<f32>,
            ppp: f32,
        ) {
            match shape {
                egui::Shape::Text(t) => {
                    out.push((
                        t.galley.text().to_string(),
                        t.galley.rect.translate(t.pos.to_vec2()),
                    ));
                    let own = t.galley.job.sections.first().map(|s| s.format.color);
                    let own = own.filter(|c| *c != Color32::PLACEHOLDER);
                    let ink = t.override_text_color.or(own);
                    inks.push(ink.unwrap_or(t.fallback_color));
                    let foot = t.galley.rows.first().and_then(|r| {
                        let g = r.glyphs.first()?;
                        Some((t.pos.y * ppp).round() + ((r.pos.y + g.pos.y) * ppp).round())
                    });
                    feet.push(foot.unwrap_or(f32::NAN));
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out, inks, feet, ppp)),
                _ => {}
            }
        }
        self.words.clear();
        self.clips.clear();
        self.inks.clear();
        self.feet.clear();
        let ppp = self.ctx.pixels_per_point();
        for c in &out.shapes {
            walk(
                &c.shape,
                &mut self.words,
                &mut self.inks,
                &mut self.feet,
                ppp,
            );
            self.clips.resize(self.words.len(), c.clip_rect);
        }
    }

    /// The words inside the unit's own window. The top bar behind it holds the master's peak
    /// two seconds of the clock's time (`transport_meter`), then says what sounds now: beside
    /// a slow or a fast machine's frames that is another figure, or a dash.
    fn own_words(&self) -> impl Iterator<Item = &(String, Rect)> {
        let key = egui::Id::new(("fx-editor", self.fx.0)).value();
        let (window, _) = cantus_ui::views::workspace_device::shown(&self.ctx, key)
            .expect("the unit's window drew");
        self.words
            .iter()
            .filter(move |(_, r)| window.contains(r.center()))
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

    /// The ink of the word painted in the middle of `rect`.
    fn ink_in(&self, rect: Rect) -> Color32 {
        let i = self.words.iter().rposition(|(_, w)| {
            let d = w.center() - rect.center();
            d.x.abs() < 3.0 && d.y.abs() < 6.0
        });
        self.inks[i.unwrap_or_else(|| panic!("no word in {rect:?}: {:?}", self.all()))]
    }

    /// The baselines of the face's words whose middle is in `rect`, in pixels, as egui
    /// rounds them. The face's words start at «Quantiser», drawn before the dials and the
    /// keys: what lies under the editor's window is not read.
    fn feet_in(&self, rect: Rect) -> Vec<f32> {
        let first = self
            .words
            .iter()
            .rposition(|(t, _)| t.eq_ignore_ascii_case("Quantiser"));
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
        self.app.fx.vetus.deck.hits.clone()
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

    /// `key` at `off`, then a double-click where `at` says its control then is: its default
    /// again, in one undo step.
    fn reset(&mut self, key: &str, off: f32, at: impl Fn(&Rig) -> Pos2) {
        let was = self.get(key);
        let effect = self.app.project().effect(self.strip, self.fx).unwrap();
        let default = effect.spec.param(key).unwrap().default;
        assert_ne!(off, default, "{key}: off its default");
        self.set(key, off);
        let off = self.get(key);
        self.frames(12);
        let at = at(self);
        self.double_click(at);
        assert_eq!(self.get(key), default, "{key}: a double-click, the default");
        self.app.undo();
        assert_eq!(self.get(key), off, "{key}: one step");
        self.set(key, was);
        self.frames(12);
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
        let more = self.app.fx.vetus.chrome.more_button.expect("the ⋯ key");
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

/// Every module on, a little Character: the board's state.
const WORN: &[(&str, f32)] = &[
    ("char", 0.35),
    ("bits.on", 1.0),
    ("bits.depth", 8.0),
    ("rate.on", 1.0),
    ("rate.hz", 11_000.0),
    ("wob.on", 1.0),
    ("wow", 18.0),
    ("wow.sync", 0.0),
    ("flut", 5.0),
    ("age.on", 1.0),
    ("noise.on", 1.0),
    ("tone.on", 1.0),
    ("tone.medium", 0.0),
    ("tone.lo", 60.0),
    ("tone.hi", 9_000.0),
];

#[test]
fn the_deck_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let _t = turn();
    let mut r = Rig::new();
    assert!(!face::classic("vetus.face"), "the deck with nothing chosen");
    for (key, value) in WORN {
        r.set(key, *value);
    }
    r.frames(2);
    // Its words; the figures are the engine's, after Character.
    for w in [
        DECK,
        "The cassette",
        "Character",
        "What comes out",
        "Bits",
        "Sample rate",
        "Wow and flutter",
        "Age",
        "Noise",
        "Tone",
        "Quantiser",
        "Converter filters",
        "Hiss of",
        "Mains",
        "Medium",
        "Dither",
        "Sync",
        "2026",
        "1976",
        "1926",
        "1991",
        "the tape's year",
        "Noise 6.6 bits",
        "\u{2212}44.5",
        "Nyquist 3.9 kHz \u{b7} aged by Character",
        "Tape 105 Hz \u{2013} 6.5 kHz \u{b7} aged by Character",
    ] {
        assert!(r.has(w), "«{w}» on the deck: {:?}", r.all());
    }
    let spec = &r.app.project().effect(r.strip, r.fx).unwrap().spec;
    let e = cantus_ui::views::fx::vetus::heard(spec);
    let depths = format!(
        "aged: wow {:.1} \u{b7} flutter {:.1} ct",
        e.wow_ct, e.flut_ct
    );
    assert!(r.has(&depths), "«{depths}»: {:?}", r.all());

    // The dials: each dragged, one undo step each; Character first moved off nothing.
    let h = r.hits();
    for (rect, k) in h.knobs.iter().zip(KNOBS) {
        r.nudge(*rect, k.key);
    }
    r.type_in(h.knob("char").center(), "50");
    assert!((r.get("char") - 0.5).abs() < 1e-3, "{}", r.get("char"));
    assert!(!r.has("1991"), "the year follows: {:?}", r.all());
    r.app.undo();
    assert_eq!(r.get("char"), 0.35, "typed: one step");
    r.frames(2);

    // The levers, the keys and the latches, each one undo step.
    for (rect, module) in h.levers.iter().zip(MODULES) {
        r.press(*rect, module.key, 0.0);
    }
    for g in KEYS {
        let rects = h.group(g.key).to_vec();
        assert!(rects.len() >= 2, "{}", g.key);
        let now = r.get(g.key) as usize;
        for (i, rect) in rects.iter().enumerate() {
            if i != now {
                r.press(*rect, g.key, i as f32);
            }
        }
    }
    r.press(h.dither, "bits.dither", 1.0);
    r.press(h.sync, "wow.sync", 1.0);
    // A medium brings its band, one step for the three.
    r.click(h.group("tone.medium")[2].center());
    let (lo, hi) = cantus_core::fx::vetus::MEDIUM_BANDS[2];
    assert_eq!((r.get("tone.lo"), r.get("tone.hi")), (lo, hi));
    r.app.undo();
    assert_eq!((r.get("tone.lo"), r.get("tone.hi")), (60.0, 9_000.0));
    r.frames(1);

    // Synced, the wow's rate is a note on the same dial.
    let mut seen = r.controls();
    r.set("wow.sync", 1.0);
    r.frames(2);
    seen.extend(r.controls());
    r.nudge(h.knob("wow.rate"), "wow.div");
    r.app.undo();
    r.frames(1);

    // The cassette turned back a quarter ages it by a quarter; a double click renews it.
    let quarter = |r: &mut Rig| {
        let (c, reach) = r.hits().object;
        let at = |a: f32| c + Vec2::angled(a) * reach * 0.7;
        r.frame(vec![Event::PointerMoved(at(0.0))]);
        r.frame(vec![Rig::button(at(0.0), true)]);
        for i in 1..=6 {
            let a = -std::f32::consts::FRAC_PI_2 * i as f32 / 6.0;
            r.frame(vec![Event::PointerMoved(at(a))]);
        }
        r.frame(vec![Rig::button(at(-std::f32::consts::FRAC_PI_2), false)]);
        r.frames(2);
        c + Vec2::new(0.0, reach * 0.3)
    };
    let p = quarter(&mut r);
    assert!((r.get("char") - 0.6).abs() < 0.09, "{}", r.get("char"));
    r.app.undo();
    assert_eq!(r.get("char"), 0.35, "one step");
    r.double_click(p);
    assert_eq!(r.get("char"), 0.0, "new again");
    r.app.undo();
    r.frames(2);

    // The plot takes the Nyquist, the floor and the band's edges.
    let plot = r.hits().plot;
    let x_of = |hz: f32| plot.left() + plot.width() * (hz / 20.0).ln() / 1_000f32.ln();
    r.set("char", 0.0);
    r.frames(2);
    let low = plot.bottom() - 20.0;
    r.drag(
        Pos2::new(x_of(5_500.0), low),
        Vec2::new(x_of(2_000.0) - x_of(5_500.0), 0.0),
    );
    assert!(
        (r.get("rate.hz") - 4_000.0).abs() < 60.0,
        "{}",
        r.get("rate.hz")
    );
    r.app.undo();
    assert_eq!(r.get("rate.hz"), 11_000.0, "one step");
    let y_of = |db: f32| plot.top() - plot.height() * db / 96.0;
    let floor = |bits: f32| -6.02 * bits - 4.77;
    let from = Pos2::new(x_of(30.0), y_of(floor(8.0)));
    r.drag(from, Vec2::new(0.0, y_of(floor(4.0)) - y_of(floor(8.0))));
    assert!(
        (r.get("bits.depth") - 4.0).abs() < 0.1,
        "{}",
        r.get("bits.depth")
    );
    r.app.undo();
    assert_eq!(r.get("bits.depth"), 8.0, "one step");
    // A ring stands on the tone's own curve, over the edge it moves.
    let ring = |r: &Rig, key: &str| {
        let spec = &r.app.project().effect(r.strip, r.fx).unwrap().spec;
        let set = cantus_engine::fx::vetus::settings(spec);
        let hz = spec.get(key);
        let db = cantus_dsp::vetus::tone_db(&set, hz, 48_000.0);
        Pos2::new(x_of(hz), plot.top() + 28.0 - 2.2 * db)
    };
    for (key, to) in [("tone.lo", 200.0), ("tone.hi", 3_000.0)] {
        let (was, from) = (r.get(key), ring(&r, key));
        r.drag(from, Vec2::new(x_of(to) - from.x, 0.0));
        assert!((r.get(key) / to - 1.0).abs() < 0.02, "{key} {}", r.get(key));
        r.app.undo();
        assert_eq!(r.get(key), was, "{key}: one step");
        r.frames(1);
    }
    r.app.undo();
    assert_eq!(r.get("char"), 0.35);
    r.frames(2);

    // A double-click takes each dial back to its default, and each line and ring of the
    // plot its own setting.
    for k in KNOBS {
        let spec = &r.app.project().effect(r.strip, r.fx).unwrap().spec;
        let p = spec.param(k.key).unwrap();
        let off = p.min + (p.max - p.min) * 0.62;
        r.reset(k.key, off, |r| r.hits().knob(k.key).center());
    }
    r.set("char", 0.0);
    r.frames(2);
    r.reset("rate.hz", 11_000.0, |_| Pos2::new(x_of(5_500.0), low));
    r.reset("bits.depth", 5.0, |_| {
        Pos2::new(x_of(30.0), y_of(floor(5.0)))
    });
    for (key, off) in [("tone.lo", 140.0), ("tone.hi", 3_000.0)] {
        r.reset(key, off, |r| ring(r, key));
    }
    r.set("char", 0.35);
    r.frames(2);

    // Classic from the ⋯ menu: every one of its controls is on the deck.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("vetus.face"));
    assert!(!r.has(DECK), "the cards, not the deck");
    let classic = r.controls();
    r.frames(1);
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the deck: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    let view = r.app.settings.unit_views.get("vetus.face").cloned();
    assert_eq!(view.as_deref(), Some("classic"));

    // The next start wears it; the object chosen there is the deck's too.
    let mut again = Rig::new();
    assert!(face::classic("vetus.face"), "kept across starts");
    assert!(!again.has(DECK));
    again.choose("The record");
    again.choose("The deck");
    again.frames(2);
    assert!(again.has(DECK), "the deck again");
    assert!(again.has("the record's year"), "{:?}", again.all());
    // The record turns back as the cassette does, one step a turn.
    let before = again.get("char");
    quarter(&mut again);
    let now = again.get("char");
    assert!((now - before - 0.25).abs() < 0.09, "{before} to {now}");
    again.app.undo();
    assert_eq!(again.get("char"), before, "one step");
    again.frames(2);
    let views = &again.app.settings.unit_views;
    assert_eq!(views.get("vetus").map(String::as_str), Some("record"));

    // A colourway dresses it and leaves the face and the object as they are.
    again.choose("Walnut");
    again.frames(2);
    let ways = &again.app.settings.unit_colourways;
    assert!(ways.values().any(|w| w == "walnut"), "{ways:?}");
    assert!(again.has(DECK) && again.has("the record's year"));
    again.choose("Cassette");
    again.choose("The cassette");
}

/// Each row of the deck has one baseline: the dials' names (with the names of the groups
/// of keys beside them), their values with their units, and the keys of every column.
#[test]
fn each_row_of_the_deck_stands_on_one_line() {
    let _t = turn();
    set_view("vetus.face", "deck");
    let mut r = Rig::new();
    set_view("vetus.face", "deck");
    const FIRST: &[&str] = &[
        "bits.depth",
        "rate.hz",
        "wow",
        "wow.rate",
        "wow.drift",
        "age.drop",
        "crackle",
        "hiss",
        "tone.lo",
        "tone.hi",
    ];
    const SECOND: &[&str] = &[
        "flut",
        "flut.rate",
        "age.wear",
        "hum",
        "noise.follow",
        "tone.res",
    ];
    for ppp in [1.0, 1.25, 1.5, 2.0] {
        r.ppp = ppp;
        r.frames(12);
        let h = r.hits();
        let level = |what: &str, feet: &[f32]| {
            let one = feet.iter().all(|y| *y == feet[0]);
            assert!(one, "{what} at {ppp}: {feet:?}");
        };
        for (n, row) in [&["mix", "out"][..], FIRST, SECOND].into_iter().enumerate() {
            let (mut names, mut values) = (Vec::new(), Vec::new());
            for key in row {
                let cell = h.knob(key);
                let (top, foot) = cell.split_top_bottom_at_y(cell.center().y);
                names.extend(r.feet_in(top));
                values.extend(r.feet_in(foot));
            }
            assert_eq!((names.len(), values.len()), (row.len(), 2 * row.len()));
            if n == 2 {
                for group in ["Quantiser", "Converter filters", "Medium"] {
                    let at = r
                        .words
                        .iter()
                        .rposition(|(t, _)| t.eq_ignore_ascii_case(group));
                    let at = at.unwrap_or_else(|| panic!("no «{group}»: {:?}", r.all()));
                    names.push(r.feet[at]);
                }
            }
            level("the names", &names);
            level("the values", &values);
        }
        let (bits, rate) = (h.group("bits.mode"), h.group("rate.filter"));
        let medium = h.group("tone.medium");
        for n in 0..3 {
            let keys = [bits[n], rate[n], medium[n]].map(|k| r.feet_in(k));
            assert!(keys.iter().all(|k| k.len() == 1), "{keys:?}");
            level("a row of keys", &keys.concat());
        }
        let mut last = [r.feet_in(h.dither), r.feet_in(medium[3])].concat();
        for key in h.group("hiss.kind").iter().chain(h.group("hum.hz")) {
            last.extend(r.feet_in(*key));
        }
        assert_eq!(last.len(), 6, "{last:?}");
        level("the last row of keys", &last);
    }
}

/// Off is told by the plate, the lever, the arcs and the lamps — not by words too faint to
/// read: the dials of a module that is off are still set (round 51).
#[test]
fn a_module_that_is_off_sleeps_and_is_still_read() {
    let _t = turn();
    set_view("vetus.face", "deck");
    let mut r = Rig::new();
    set_view("vetus.face", "deck");
    r.set("bits.on", 1.0);
    r.frames(12);
    let h = r.hits();
    let modes = h.group("bits.mode").to_vec();
    let name = |r: &Rig| {
        let cell = r.hits().knob("bits.depth");
        r.ink_in(Rect::from_center_size(
            cell.center_top() + Vec2::new(0.0, 6.0),
            Vec2::ZERO,
        ))
    };
    let look = |r: &Rig| (name(r), r.ink_in(modes[1]), r.ink_in(modes[0]));
    let on = look(&r);
    r.set("bits.on", 0.0);
    r.frames(12);
    let off = look(&r);
    assert_eq!((on.0, on.1), (off.0, off.1), "a dial's name and a key's");
    assert_ne!(on.2, off.2, "the chosen key's lamp is out");
    // Bypassed, a module whose lever is up sleeps too; running again, it wakes.
    r.set("bits.on", 1.0);
    r.frames(12);
    assert_eq!(look(&r), on);
    let (strip, effect) = (r.strip, r.fx);
    r.app.exec(Command::SetEffectBypass {
        strip,
        effect,
        bypass: true,
    });
    r.frames(12);
    assert_eq!(look(&r), off, "bypassed");
    r.app.undo();
    r.frames(12);
    assert_eq!(look(&r), on, "running again");
}

/// Every dial's name whole: laid out unelided is not enough, its cell must not cut it
/// («Velocidad flutter» lost both its ends in Spanish, round 51).
#[test]
fn no_dials_name_is_cut_by_its_cell() {
    use cantus_ui::i18n::{set_thread_locale, Locale};
    let _t = turn();
    set_view("vetus.face", "deck");
    let mut r = Rig::new();
    set_view("vetus.face", "deck");
    for locale in [Locale::Es, Locale::En] {
        set_thread_locale(locale);
        for sync in [0.0, 1.0] {
            r.set("wow.sync", sync);
            r.frames(3);
            let named = KNOBS.iter().filter(|k| k.key != "char");
            for k in named {
                let cell = r.hits().knob(k.key);
                // A name stands in the middle of its cell's top.
                let at = Pos2::new(cell.center().x, cell.top() + 6.0);
                let i = r.words.iter().rposition(|(_, w)| {
                    let d = w.center() - at;
                    d.x.abs() < 2.0 && d.y.abs() < 7.0
                });
                let i = i.unwrap_or_else(|| panic!("{locale:?}: no name over {}", k.key));
                let ((word, w), clip) = (&r.words[i], r.clips[i]);
                assert!(
                    clip.left() <= w.left() + 0.5 && clip.right() >= w.right() - 0.5,
                    "{locale:?}: «{word}» {w:?} cut by {clip:?}"
                );
            }
        }
    }
    set_thread_locale(Locale::En);
}

/// Settings saved before round 51 say only `"vetus": "record"`: the deck opens with the
/// record on it.
#[test]
fn an_object_saved_before_the_deck_is_still_the_object() {
    let _t = turn();
    let path = data().join("settings.json");
    std::fs::write(
        &path,
        r#"{"audio_setup":{"setup_done":true},"start_page_at_start":false,"unit_views":{"vetus":"record"}}"#,
    )
    .unwrap();
    let r = Rig::new();
    assert!(r.has(DECK), "the deck: {:?}", r.all());
    assert!(r.has("the record's year"), "with the record on it");
    std::fs::write(
        &path,
        r#"{"audio_setup":{"setup_done":true},"start_page_at_start":false}"#,
    )
    .unwrap();
}

/// Through the real engine: a band's first part, Vetus on its strip with a plain wow of 30
/// cents at 1 Hz. The trace is that wow; stopped, it holds and the face rests.
#[test]
fn the_trace_is_the_pitch_the_engine_makes() {
    let _t = turn();
    set_view("vetus.face", "deck");
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    set_view("vetus.face", "deck");
    set_view("vetus", "cassette");
    for (key, value) in [
        ("char", 0.0),
        ("wob.on", 1.0),
        ("wow", 30.0),
        ("wow.sync", 0.0),
        ("wow.rate", 1.0),
        ("wow.drift", 0.0),
        ("flut", 0.0),
        ("noise.on", 0.0),
    ] {
        r.set(key, value);
    }
    r.frames(2);
    assert!(!r.app.fx.vetus.deck.live(), "nothing heard: at rest");
    let quiet = r.app.fx.vetus.loudest();
    assert!(quiet < -100.0, "nothing on the plot yet: {quiet} dB");
    assert!(
        r.app.fx.injected.is_none(),
        "nothing stands in for the engine"
    );
    assert!(r.has("4.76 cm/s"), "no speed is said: {:?}", r.all());
    r.app.toggle_play();
    r.frames(2);
    let mut loud = 0.0f32;
    for _ in 0..90 {
        // A frame is 50 ms: five blocks of 512 and a little.
        loud = loud.max(heard(&mut proc, 5));
        r.frames(1);
    }
    assert!(loud > 1e-3, "the part plays");
    let top = r.app.fx.vetus.loudest();
    assert!(top > -60.0, "the plot hears the output: {top} dB");
    let deck = &r.app.fx.vetus.deck;
    let tl = r.app.fx_telemetry_of(r.fx, EffectKind::LoFi);
    assert!(deck.live(), "{:?}", &tl[..30]);
    let points: Vec<f32> = deck.trace.points().to_vec();
    assert_eq!(points.len(), deck.trace.span(), "two seconds of it");
    let told: Vec<f32> = points.iter().copied().filter(|c| c.is_finite()).collect();
    assert!(
        told.len() + 40 > points.len(),
        "{} of them told",
        told.len()
    );
    let hi = told.iter().fold(f32::MIN, |a, b| a.max(*b));
    let lo = told.iter().fold(f32::MAX, |a, b| a.min(*b));
    assert!((hi - 30.0).abs() < 1.5, "up {hi}");
    assert!((lo + 30.0).abs() < 1.5, "down {lo}");
    assert!(!r.has("4.76 cm/s"), "the speed now is said with it");

    // Stopped: past the tail nothing moves and no frame is asked.
    r.app.toggle_play();
    for _ in 0..200 {
        heard(&mut proc, 5);
        r.frames(1);
    }
    assert!(!r.app.fx.vetus.deck.live(), "at rest");
    assert!(r.has("4.76 cm/s"));
    let bits = |r: &Rig| -> Vec<u32> {
        let p = r.app.fx.vetus.deck.trace.points();
        p.iter().map(|c| c.to_bits()).collect()
    };
    let own = |r: &Rig| r.own_words().cloned().collect::<Vec<_>>();
    let (held, words) = (bits(&r), own(&r));
    assert!(words.iter().any(|(t, _)| t.contains("cm/s")), "{words:?}");
    for _ in 0..4 {
        heard(&mut proc, 30);
        r.frames(2);
    }
    assert_eq!(bits(&r), held, "the trace holds");
    assert_eq!(own(&r), words);
}
