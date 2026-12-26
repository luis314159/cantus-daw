//! Sibilus's s-window end to end (round 51's fifth batch, ADR 0190's way), on the boot path:
//! an app made by `CantusApp::assemble`, Sibilus inserted on a strip and its editor opened as
//! a user opens it, drawn by the app's own frame:
//!
//! - the s-window is the face with nothing chosen, and every control of the editor is on it —
//!   Threshold and Range, the band's two edges (their wells and their grips on the glass),
//!   attack, release, lookahead, link and sensitivity; the detection, stereo, what is turned
//!   down and what you hear as rockers; the key and Learn threshold — each change undone in
//!   one step; the threshold dragged on the history's level lane; its words are the
//!   parameters';
//! - through the real engine, the history draws the unit's telemetry columns, the bridge reads
//!   the newest one, the band window keeps the last "s"; when the sound stops the history
//!   holds and the face asks for no frame (ADR 0192);
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn by
//!   the next start; *The s-window* brings it back; with *Units wear their own faces* off the
//!   menu offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::deesser::window::{Hits, Now};
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1700.0, 1000.0);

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
    /// The app as it starts, Sibilus added to a track and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, Sibilus on its first track's strip, its editor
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
        app.add_effect(strip, EffectKind::DeEsser);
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

    fn hits(&self) -> Hits {
        self.app.fx.deesser.face.hits
    }

    fn now(&self) -> Now {
        self.app.fx.deesser.face.now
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
        let more = self.app.fx.deesser.chrome.more_button.expect("the ⋯ key");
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
fn the_s_window_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(
        !face::classic("sibilus"),
        "the s-window with nothing chosen"
    );
    for w in [
        "History",
        "Band",
        "Cut",
        "What is turned down",
        "Hear",
        "Learn threshold",
        "Its own input",
        "what the detector hears",
        "No de-essing yet",
    ] {
        assert!(r.has(w), "«{w}» on the s-window");
    }

    // Its words are the parameters'.
    for (k, v) in [
        ("thr", -38.0),
        ("range", 6.0),
        ("lo", 4_500.0),
        ("hi", 11_000.0),
    ] {
        r.set(k, v);
    }
    r.frames(2);
    assert!(r.has("−38.0") && r.has("dB"), "the threshold's well");
    assert!(r.has("6.0"), "the range's well");
    assert!(
        r.has("4.5") && r.has("11.0") && r.has("kHz"),
        "the edges' wells"
    );

    // The caps and the wells: each dragged, one undo step each.
    let h = r.hits();
    for (rect, key) in [
        (h.thr, "thr"),
        (h.range, "range"),
        (h.caps[0], "att"),
        (h.caps[1], "rel"),
        (h.caps[2], "look"),
        (h.caps[3], "link"),
        (h.caps[4], "sens"),
        (h.wells[0], "lo"),
        (h.wells[1], "hi"),
    ] {
        r.nudge(rect, key);
    }
    let mut seen = r.controls();

    // The rockers: each sets its parameter, one undo step each.
    let h = r.hits();
    r.press(h.mode[1], "mode", 1.0);
    r.press(h.stereo[2], "stereo", 2.0);
    r.press(h.proc[2], "proc", 2.0);
    r.press(h.listen[1], "listen", 1.0);
    // In Allround the classifier's sensitivity has nothing to do.
    r.set("mode", 1.0);
    r.frames(2);
    let sens = r.get("sens");
    let cap = r.hits().caps[4];
    r.drag(cap.center(), Vec2::new(0.0, -60.0));
    assert_eq!(r.get("sens"), sens, "sensitivity is off in Allround");
    r.set("mode", 0.0);
    r.frames(2);

    // The threshold dragged on the history's level lane (−20 … −60 dB).
    r.set("thr", -40.0);
    r.frames(2);
    let lane = r.hits().level;
    let y_of = |db: f32| lane.top() + (-20.0 - db) / 40.0 * lane.height();
    let at = Pos2::new(lane.center().x, y_of(-40.0));
    r.drag(at, Vec2::new(0.0, y_of(-30.0) - y_of(-40.0)));
    assert!(
        (r.get("thr") + 30.0).abs() < 0.8,
        "the threshold dragged to −30: {}",
        r.get("thr")
    );
    r.app.undo();
    assert_eq!(r.get("thr"), -40.0, "one step");
    r.frames(1);

    // The band's high edge dragged by its grip on the glass; the window's middle moves both.
    let hi = r.get("hi");
    let grip = r.hits().grips[1];
    r.drag(grip.center() + Vec2::new(0.0, 12.0), Vec2::new(-60.0, 0.0));
    assert!(
        r.get("hi") < hi - 500.0,
        "the high edge dragged down: {}",
        r.get("hi")
    );
    r.app.undo();
    assert_eq!(r.get("hi"), hi, "one step");
    r.frames(1);
    let (lo, hi) = (r.get("lo"), r.get("hi"));
    let [gl, gh] = r.hits().grips;
    let middle = Pos2::new(
        (gl.center().x + gh.center().x) * 0.5,
        r.hits().plot.center().y,
    );
    r.drag(middle, Vec2::new(-40.0, 0.0));
    assert!(r.get("lo") < lo && r.get("hi") < hi, "both edges moved");
    r.app.undo();
    assert_eq!((r.get("lo"), r.get("hi")), (lo, hi), "the band is one step");
    r.frames(1);

    // Learn threshold listens (its words count what it hears), a second click stops it.
    let learn = r.hits().learn;
    r.click(learn.center());
    assert!(r.app.fx.deesser.learning, "learning");
    assert!(r.has("Click to set · 0 heard"));
    r.click(learn.center());
    assert!(!r.app.fx.deesser.learning, "stopped");

    // The key's menu offers the strip's own input and the desk's strips.
    let key = r.hits().key;
    r.click(key.center());
    assert!(r.word("Its own input").is_some(), "the key's menu");
    r.click(Pos2::new(5.0, 5.0));

    seen.extend(r.controls());
    for name in [
        "Threshold",
        "Range",
        "Low edge",
        "High edge",
        "Attack",
        "Release",
        "Lookahead",
        "Link",
        "Sensitivity",
        "Detection",
        "Processing",
        "Stereo",
        "Listen",
    ] {
        assert!(seen.contains(name), "{name} on the s-window: {seen:?}");
    }

    // Classic from the ⋯ menu: the cards of before, every one of their controls on the
    // s-window.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("sibilus"));
    assert!(!r.has("What is turned down"), "the cards, not the s-window");
    let classic = r.controls();
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the s-window: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    assert_eq!(
        r.app.settings.unit_views.get("sibilus").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"sibilus\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("sibilus"), "kept across starts");
    assert!(!again.has("What is turned down"));
    again.choose("The s-window");
    again.frames(2);
    assert!(!face::classic("sibilus"));
    assert!(again.has("What is turned down"), "the s-window again");

    // With faces off: the cards, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has("What is turned down"));
    let more = again.app.fx.deesser.chrome.more_button.expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The s-window").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// Through the real engine: the drums' part, Sibilus on its strip in Allround with a low
/// threshold (the hats are its sibilance). The history draws the unit's telemetry columns,
/// the bridge reads the newest; stopped, the history holds and the face rests.
#[test]
fn the_s_window_reads_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("sibilus", "window");
    let drums = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Drums);
    let (mut r, mut proc) = Rig::with(drums);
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
    for (k, v) in [("mode", 1.0), ("thr", -50.0), ("range", 9.0)] {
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
    for i in 0..80 {
        let out = heard(&mut proc, 6);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (80 - 1 - i) * 6 * 512 < 96_000 {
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
    let now = r.now();
    assert!(now.columns > 100, "the history drew the columns: {now:?}");
    let last = *r.app.fx.deesser.history().back().unwrap();
    assert_eq!(
        now.band_db, last.det_db,
        "the bridge reads the newest column"
    );
    assert_eq!(now.cut_db, last.gr_db.max(0.0));
    assert!(
        r.app.fx.deesser.history().iter().any(|c| c.gr_db > 1.0),
        "the hats are cut"
    );
    assert!(
        now.peak_db > 1.0 && now.window_cut > 1.0,
        "the last s kept: {now:?}"
    );
    assert!(!r.has("No de-essing yet"), "the events counted");
    let now_t = r.t;
    assert!(
        r.app.fx.deesser.face.live(&r.app.fx.deesser, now_t),
        "playing: the face wants frames"
    );

    // Stopped: the release and the last hats settle while the blocks still run; past the
    // tail the history holds and the face rests.
    r.app.toggle_play();
    for _ in 0..120 {
        heard(&mut proc, 4);
        r.frames(1);
    }
    let held = r.app.fx.deesser.history().len();
    let back = *r.app.fx.deesser.history().back().unwrap();
    for _ in 0..6 {
        heard(&mut proc, 30);
        r.frames(1);
    }
    r.frames(8);
    assert_eq!(
        r.app.fx.deesser.history().len(),
        held,
        "the history holds (ADR 0192)"
    );
    assert_eq!(*r.app.fx.deesser.history().back().unwrap(), back);
    let now_t = r.t;
    assert!(
        !r.app.fx.deesser.face.live(&r.app.fx.deesser, now_t),
        "at rest, the face asks for no frame"
    );
}

/// A loud "s" (the demo voice through the real DSP: its spectrum passes −12 dB, the board's
/// ceiling) keeps its peak, and so what was taken under it, inside the band window: the
/// scale steps up to hold it, and holds while nothing new arrives.
#[test]
fn a_loud_s_keeps_its_peak_inside_the_band_window() {
    use cantus_ui::views::fx::deesser;
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("sibilus", "window");
    let mut r = Rig::new();
    let (strip, fx) = (r.strip, r.fx);
    deesser::demo_setup(&mut r.app, strip, fx);
    deesser::demo_feed(&mut r.app);
    r.frames(3);
    let now = r.now();
    assert!(
        now.window_peak_db > -12.0,
        "the demo's s is louder than the board's ceiling: {now:?}"
    );
    assert!(
        now.window_peak_db <= now.window_top_db,
        "the peak stays under the window's top: {now:?}"
    );
    assert!(
        now.window_top_db - 54.0 < now.window_peak_db && now.window_top_db <= 12.0,
        "the scale follows the signal, no further: {now:?}"
    );
    assert_eq!(
        (now.window_top_db / 12.0).fract(),
        0.0,
        "the top steps by 12 dB"
    );
    let top = now.window_top_db;
    r.frames(4);
    assert_eq!(r.now().window_top_db, top, "the scale holds at rest");
}
