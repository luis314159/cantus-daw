//! Fervor's projection end to end (round 51's sixth batch, ADR 0190's way), on the boot
//! path: an app made by `CantusApp::assemble`, Fervor inserted on a strip and its editor
//! opened as a user opens it, drawn by the app's own frame:
//!
//! - the projection is the face with nothing chosen, and every control of the editor is on
//!   it — the seven models, the deck's knobs (the character named for the model), ×100, the
//!   level match, the channels, the oversampling and its filters, the test's level — each
//!   change undone in one step; its words are the parameters';
//! - the square is an editor: a drag drives an analytic model; with the drawn curve a
//!   double-click adds a point, Symmetric and the ready-made curves are beside it;
//! - through the real engine, the input's sine is drawn at the music's peak and the output
//!   is the curve's; when the sound stops the face holds and asks for no frame (ADR 0106);
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn by
//!   the next start; *The projection* brings it back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::saturator::proj::Hits;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1800.0, 1100.0);
/// Words only the projection prints (the test tone in the harmonics' head).
const PROJ: &str = "test 721 Hz at \u{2212}18 dBFS";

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
    /// The app as it starts, Fervor added to a track at its defaults and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, Fervor (at its defaults: a neutral insert) on
    /// its first track's strip, its editor open; the engine's processor to play it.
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
        app.settings.insert_neutral = true;
        app.add_effect(strip, EffectKind::Saturator);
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
        // A second's pause first: egui counts a click as a third (and no double-click) when
        // the click before the last came under 0.6 s ago, wherever it was.
        self.t += 1.0;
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
        self.app.fx.saturator.proj.hits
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
        let more = self.app.fx.saturator.chrome.more_button.expect("the ⋯ key");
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

/// The deck's knobs' keys, in the face's order (`proj::DECK`).
const DECK: [&str; 10] = [
    "drive", "char", "bias", "lo_cut", "tone", "hi_cut", "bits", "rate", "mix", "out",
];

/// How many of the drawn curve's points are in use.
fn used(r: &Rig) -> usize {
    cantus_core::fx::saturator::point_keys()
        .iter()
        .filter(|k| r.get(k[0]) >= 0.5)
        .count()
}

/// Where the drawn curve's point (`x`, `y`) is on the square (the editor's ±1 across,
/// ±1.25 up).
fn on_square(square: Rect, x: f32, y: f32) -> Pos2 {
    egui::pos2(
        square.center().x + x * square.width() * 0.5,
        square.center().y - y / 1.25 * square.height() * 0.5,
    )
}

#[test]
fn the_projection_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let _t = turn();
    let mut r = Rig::new();
    assert!(
        !face::classic("fervor"),
        "the projection with nothing chosen"
    );
    for w in [
        PROJ,
        "Model",
        "Tape",
        "Tube",
        "Overdrive",
        "Fuzz",
        "Clip",
        "Fold",
        "Curve",
        "In",
        "Out",
        "Peak in",
        "\u{2014}",
        "Tape: soft, odd harmonics \u{b7} highs saturate first",
        "Harmonics",
        "THD",
        "Even/odd",
        "Aliasing",
        "1×",
        "4×",
        "8×",
        "Linear",
        "Minimum",
        "Test",
        "\u{2212}18",
        "0 dB",
        "Drive",
        "Emphasis",
        "Bias",
        "\u{d7}100",
        "+40 dB",
        "Tone",
        "Low cut",
        "High cut",
        "Crush",
        "Bits",
        "Rate",
        "Output",
        "Mix",
        "Match",
        "L+R",
        "Mid",
        "Side",
    ] {
        assert!(r.has(w), "«{w}» on the projection: {:?}", r.all());
    }

    // Its words are the parameters'.
    r.set("char", 0.6);
    r.frames(2);
    assert!(
        r.has("Emphasis 60 %: highs into the curve first"),
        "the character in words: {:?}",
        r.all()
    );
    r.app.undo();
    r.frames(2);

    // The deck's knobs: each dragged, one undo step each.
    let h = r.hits();
    for (rect, key) in h.knobs.iter().zip(DECK) {
        r.nudge(*rect, key);
    }
    let mut seen = r.controls();

    // The keys and the bats: each sets its parameter, one undo step each.
    let h = r.hits();
    r.press(h.boost, "boost", 1.0);
    r.press(h.auto, "auto", 0.0);
    r.press(h.chan[1], "chan", 1.0);
    r.press(h.os[2], "os", 2.0);
    // The filters' phase waits for oversampling.
    r.click(h.phase[1].center());
    assert_eq!(r.get("phase"), 0.0, "no filters without oversampling");
    r.set("os", 2.0);
    r.frames(2);
    r.press(r.hits().phase[1], "phase", 1.0);
    r.app.undo();
    r.frames(2);
    // The test's level is the editor's: the head says it.
    r.click(h.test[2].center());
    assert_eq!(r.app.fx.saturator.test_level, 2);
    r.frames(4);
    assert!(r.has("test 721 Hz at \u{2212}6 dBFS"), "{:?}", r.all());
    r.click(h.test[0].center());
    seen.extend(r.controls());

    // A drag on the square drives an analytic model, one step.
    let sq = r.hits().square;
    let before = r.get("drive");
    r.drag(sq.center(), Vec2::new(0.0, -80.0));
    assert!(r.get("drive") > before + 3.0, "driven: {}", r.get("drive"));
    r.app.undo();
    assert_eq!(r.get("drive"), before, "the drag is one step");
    r.frames(2);

    // The models: a key chooses one; the drawn curve brings its tools.
    let tube = r.hits().models[1];
    r.click(tube.center());
    assert_eq!(r.get("model"), 1.0, "the tube chosen");
    r.frames(1);
    assert!(r.has("Asymmetry"), "the character named for the tube");
    r.app.undo();
    assert_eq!(r.get("model"), 0.0, "one step");
    r.frames(1);
    let curve = r.hits().models[6];
    r.click(curve.center());
    assert_eq!(r.get("model"), 6.0);
    r.frames(2);
    let h = r.hits();
    assert!(
        h.sym.is_positive() && h.shapes.is_positive(),
        "the curve's tools"
    );
    assert!(r.has("Symmetric") && r.has("Shapes") && r.has("0 of 16 points"));
    let ch = r.get("char");
    r.drag(h.knobs[1].center(), Vec2::new(0.0, -60.0));
    assert_eq!(
        r.get("char"),
        ch,
        "the character is idle with a drawn curve"
    );
    r.press(h.sym, "c.sym", 0.0);
    // A double-click on the square adds a point; one step.
    let n = used(&r);
    // On the square's empty glass, clear of the curve and of its handles.
    r.double_click(on_square(h.square, 0.3, 1.0));
    assert_eq!(used(&r), n + 1, "a double-click adds a point");
    r.app.undo();
    assert_eq!(used(&r), n, "one step");
    r.frames(2);
    // A ready-made curve from the menu, one step.
    r.click(r.hits().shapes.center());
    let row = r.word("Soft knee").expect("the shapes' list");
    r.click(row.center());
    assert_eq!(used(&r), 2, "the soft knee's two points");
    r.app.undo();
    assert_eq!(used(&r), n, "one step");
    seen.extend(r.controls());
    r.app.undo();
    r.frames(2);
    assert_eq!(r.get("model"), 0.0, "back to Tape");

    // Classic from the ⋯ menu: the cards of before, every one of their controls on the
    // projection.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("fervor"));
    assert!(!r.has(PROJ), "the cards, not the projection");
    let classic = r.controls();
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the projection: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    assert_eq!(
        r.app.settings.unit_views.get("fervor").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"fervor\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("fervor"), "kept across starts");
    assert!(!again.has(PROJ));
    again.choose("The projection");
    again.frames(2);
    assert!(!face::classic("fervor"));
    assert!(again.has(PROJ), "the projection again");
}

/// Through the real engine: a band's first part through Fervor, driven. The input's sine is
/// drawn at the music's peak and the output is the curve's; stopped, it holds and rests.
#[test]
fn the_projection_reads_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    let _t = turn();
    set_view("fervor", "proj");
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    // The projection whatever the settings file kept (the other test may have stopped on
    // Classic).
    set_view("fervor", "proj");
    r.frames(2);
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
    r.set("drive", 16.0);
    r.frames(4);
    let now = r.app.fx.saturator.proj.now;
    assert!(!now.heard, "nothing heard yet: {now:?}");
    let no_peak = |r: &Rig| r.own_words().any(|(t, _)| t == "\u{2014}");
    assert!(no_peak(&r), "no peak in yet");
    assert!(now.bars >= 3, "the harmonics measured: {now:?}");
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
    let mut lit = 0;
    for i in 0..80 {
        let out = heard(&mut proc, 6);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (80 - 1 - i) * 6 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
        lit += usize::from(r.app.fx.saturator.proj.live());
    }
    assert!(loud > 1e-3, "the part plays");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    assert!(lit > 40, "playing: the face wants frames ({lit} of 80)");
    let now = r.app.fx.saturator.proj.now;
    assert!(now.heard && now.peak > 1e-3, "the music's peak: {now:?}");
    assert!(now.xr >= now.peak, "the square holds the input: {now:?}");
    assert!(
        now.out[0] > now.peak && now.out[1] < -now.peak,
        "16 dB of drive lifts the peaks: {now:?}"
    );
    assert!(!no_peak(&r), "the input's peak read");
    assert!(r.hits().balls[0] != Pos2::ZERO, "the balls on the curve");

    // Stopped: the tail dies while the blocks still run; past it the face holds and rests.
    r.app.toggle_play();
    for _ in 0..400 {
        heard(&mut proc, 4);
        r.frames(1);
    }
    r.frames(8);
    let held = r.app.fx.saturator.proj.now;
    for _ in 0..4 {
        heard(&mut proc, 30);
        r.frames(1);
    }
    r.frames(8);
    let still = r.app.fx.saturator.proj.now;
    assert_eq!(still, held, "nothing moves at rest");
    assert!(held.heard && held.peak > 1e-3, "the waves held: {held:?}");
    assert!(
        !r.app.fx.saturator.proj.live(),
        "at rest, the face asks for no frame"
    );
}
