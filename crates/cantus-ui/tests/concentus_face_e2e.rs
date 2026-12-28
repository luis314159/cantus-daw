//! Concentus's wheel end to end (round 49, ADR 0190), on the boot path: an app made by
//! `CantusApp::assemble`, Concentus inserted on a strip and its editor opened as a user
//! opens it, drawn by the app's own frame:
//!
//! - the wheel is the face with nothing chosen, and every control of the editor is on it —
//!   each of the eight model keys chooses its model, the hub drags Mix, the foot's Free and
//!   Sync, waves and knobs set their parameters, each change undone in one step;
//! - *Classic* chosen in the ⋯ menu brings the face of before with the same controls, is
//!   kept in `settings.json` and worn by the next start; *The wheel* brings the wheel back;
//! - with *Units wear their own faces* off the menu offers no face, and the plain cards show;
//! - r51 faces8, the polish: the foot on one rhythm (the seven knobs' names on one line,
//!   their values on another, each in its knob's cell), the model's caption under the list
//!   with its name first, the mono sum's ruler, the history's scale and named zones — and,
//!   bypassed, no reading left standing (the figures stand in, no verdict), back on return.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder, and each test
//! reads and writes its settings in a folder of its own, so no test waits on another or
//! depends on what another chose.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1600.0, 1000.0);

/// The data folder the app's shared files go to (its caches, its session lock):
/// `CANTUS_DATA_DIR`, set once for the binary.
fn shared() -> &'static Path {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        d
    })
    .path()
}

/// A test's own folder for its settings, as a fresh install leaves them: the face it
/// chooses is kept there and read by its own next start, never by another test.
fn own() -> tempfile::TempDir {
    let _ = shared();
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("settings.json"),
        r#"{"audio_setup":{"setup_done":true},"start_page_at_start":false}"#,
    )
    .unwrap();
    d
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
    /// The app as it starts with its settings in `dir`, Concentus added to a track and
    /// its editor open.
    fn new(dir: &Path) -> Rig {
        Rig::with(dir, cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it and its settings in `dir`, Concentus on its
    /// first track's strip, its editor open; the engine's processor to play it.
    fn with(dir: &Path, project: Project) -> (Rig, cantus_engine::Processor) {
        cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
        let files = Files::read(dir, Some(cantus_ui::i18n::Locale::En));
        let ctx = egui::Context::default();
        cantus_ui::design::install_fonts(&ctx);
        cantus_ui::design::install_style(&ctx);
        let (engine, proc) = EngineHandle::manual(48_000.0);
        let mut app =
            CantusApp::assemble(&ctx, files, Some(project), engine, None, None, None, false);
        let strip = app.project().tracks[0].strip.expect("a strip");
        app.add_effect(strip, EffectKind::Chorus);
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

    fn word(&self, text: &str) -> Option<Rect> {
        self.words.iter().find(|(t, _)| t == text).map(|(_, r)| *r)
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
            .filter(|n| !MODELS.contains(&n.as_str()))
            .collect()
    }

    /// The model keys the probe sees (radios, by the model's name).
    fn model_keys(&mut self) -> usize {
        probe::start();
        self.frame(Vec::new());
        let _ = probe::take();
        probe::take_learn()
            .into_iter()
            .filter(|(n, _)| MODELS.contains(&n.as_str()))
            .count()
    }

    /// Open the ⋯ menu and choose the row that says `row`.
    fn choose(&mut self, row: &str) {
        let more = self.app.fx.concentus.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }
}

const MODELS: [&str; 8] = [
    "Classic I",
    "Classic II",
    "Classic I+II",
    "Spatial 1",
    "Spatial 2",
    "Spatial 3",
    "Spatial 4",
    "Free voices",
];

/// Every control of the editor, by the name its menu and hint give it.
fn inventory() -> BTreeSet<String> {
    [
        "Mix", "Sync", "Shape", "Rate", "Voices", "Delay", "Depth", "Width", "Tone", "Output",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

#[test]
fn the_wheel_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let dir = own();
    let mut r = Rig::new(dir.path());
    assert!(!face::classic("concentus"), "the wheel with nothing chosen");
    assert!(r.word("over two cycles").is_some(), "the wheel is shown");

    // Every model key chooses its model; one undo each.
    for mode in [1usize, 0, 3, 6, 2, 4, 5, 7] {
        let before = r.get("mode");
        let key = r.app.fx.concentus.wheel.hits.models[mode];
        r.click(key.center());
        assert_eq!(r.get("mode"), mode as f32, "model {mode}");
        r.app.undo();
        assert_eq!(r.get("mode"), before);
        r.app.redo();
        r.frames(1);
    }
    // Free voices: every knob of the foot is the user's. The inventory, whole.
    assert_eq!(r.get("mode"), 7.0);
    assert_eq!(r.model_keys(), 8, "the eight model keys");
    assert_eq!(r.controls(), inventory(), "the wheel's controls");

    // The hub drags Mix.
    let mix = r.get("mix");
    let hub = r.app.fx.concentus.wheel.hits.mix.center();
    r.drag(hub, Vec2::new(0.0, -60.0));
    assert!(r.get("mix") > mix, "Mix up: {} → {}", mix, r.get("mix"));
    r.app.undo();
    assert_eq!(r.get("mix"), mix, "one step of undo");

    // The foot's knobs.
    let hits = r.app.fx.concentus.wheel.hits;
    for (rect, key) in [
        (hits.rate, "rate"),
        (hits.voices, "voices"),
        (hits.delay, "delay"),
        (hits.depth, "depth"),
        (hits.width, "spread"),
        (hits.tone, "tone"),
        (hits.out, "out"),
    ] {
        let before = r.get(key);
        // Tone and Width start at the top of their travel: down moves every one of them.
        let up = !matches!(key, "tone" | "spread");
        r.drag(rect.center(), Vec2::new(0.0, if up { -80.0 } else { 80.0 }));
        assert_ne!(r.get(key), before, "{key} dragged");
        r.app.undo();
        assert_eq!(r.get(key), before, "{key} undone");
        r.frames(1);
    }
    // Sync (the right half of its switch), then a wave (the left one: Sine).
    let sync = r.app.fx.concentus.wheel.hits.sync;
    r.click(sync.lerp_inside(Vec2::new(0.75, 0.5)));
    assert_eq!(r.get("sync"), 1.0);
    let shapes = r.app.fx.concentus.wheel.hits.shapes;
    r.click(shapes.lerp_inside(Vec2::new(0.25, 0.5)));
    assert_eq!(r.get("shape"), 0.0);
    r.click(shapes.lerp_inside(Vec2::new(0.75, 0.5)));
    assert_eq!(r.get("shape"), 1.0);
    r.click(sync.lerp_inside(Vec2::new(0.25, 0.5)));
    assert_eq!(r.get("sync"), 0.0);

    // Classic from the ⋯ menu: the cards of before, the same controls, kept.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("concentus"));
    assert!(
        r.word("over two cycles").is_none(),
        "the cards, not the wheel"
    );
    assert!(
        r.words
            .iter()
            .any(|(w, _)| w.to_lowercase() == "each voice's delay over two cycles"),
        "the classic card's title"
    );
    assert_eq!(r.controls(), inventory(), "Classic's controls");
    assert_eq!(
        r.app
            .settings
            .unit_views
            .get("concentus")
            .map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(dir.path().join("settings.json")).unwrap();
    assert!(kept.contains("\"concentus\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new(dir.path());
    assert!(face::classic("concentus"), "kept across starts");
    assert!(again.word("over two cycles").is_none());
    again.choose("The wheel");
    again.frames(2);
    assert!(!face::classic("concentus"));
    assert!(again.word("over two cycles").is_some(), "the wheel again");

    // With faces off: the plain cards, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(again.word("over two cycles").is_none());
    let more = again
        .app
        .fx
        .concentus
        .chrome
        .more_button
        .expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The wheel").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// Where the board's points fall on screen, from a foot cell's rect (its board rect is
/// `(cx − 43, 518, 86, 94)`; the board's body starts at y 28).
#[derive(Copy, Clone)]
struct Board {
    o: Pos2,
    k: f32,
}

impl Board {
    fn of(rate: Rect) -> Board {
        let k = rate.width() / 86.0;
        Board {
            o: Pos2::new(rate.left() - 219.0 * k, rate.top() - (518.0 - 28.0) * k),
            k,
        }
    }

    fn p(&self, x: f32, y: f32) -> Pos2 {
        Pos2::new(self.o.x + x * self.k, self.o.y + (y - 28.0) * self.k)
    }

    fn r(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        Rect::from_min_max(self.p(x0, y0), self.p(x1, y1))
    }
}

impl Rig {
    /// The words that say `text` with their middle in `area`.
    fn all_in(&self, text: &str, area: Rect) -> Vec<Rect> {
        self.words
            .iter()
            .filter(|(t, r)| t == text && area.contains(r.center()))
            .map(|(_, r)| *r)
            .collect()
    }

    /// The word that says `text` in `area`.
    fn within(&self, text: &str, area: Rect) -> Rect {
        *self
            .all_in(text, area)
            .first()
            .unwrap_or_else(|| panic!("no {text:?} in {area:?}: {:?}", self.texts_in(area)))
    }

    fn texts_in(&self, area: Rect) -> Vec<&str> {
        self.words
            .iter()
            .filter(|(_, r)| area.contains(r.center()))
            .map(|(t, _)| t.as_str())
            .collect()
    }

    /// The verdict said in `area`, if any («Safe in mono», «Mostly safe in mono», «Thins out
    /// in mono»).
    fn verdict_in(&self, area: Rect) -> Option<String> {
        self.texts_in(area)
            .into_iter()
            .find(|t| t.ends_with(" in mono"))
            .map(str::to_string)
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

    fn bypass(&mut self, bypass: bool) {
        let (strip, effect) = (self.strip, self.fx);
        self.app.exec(Command::SetEffectBypass {
            strip,
            effect,
            bypass,
        });
        self.frames(3);
    }
}

/// r51 faces8, the polish of «La rueda», on the boot path: the Juno's second button at half
/// mix with a playing unit's readings (the screenshots' feed).
#[test]
fn the_polished_wheel_reads_on_one_rhythm() {
    let dir = own();
    let mut r = Rig::new(dir.path());
    cantus_ui::views::fx::unit_view::set_view("concentus", "wheel");
    cantus_ui::views::fx::concentus::demo_setup(&mut r.app, r.strip, r.fx);
    cantus_ui::views::fx::demo_feed(&mut r.app, EffectKind::Chorus);
    r.frames(4);
    assert!(!face::classic("concentus"), "the wheel");
    assert_eq!(r.get("mode"), 1.0, "Classic II");
    let hits = r.app.fx.concentus.wheel.hits;
    let bd = Board::of(hits.rate);
    let k = bd.k;

    // The model's caption under the list, its name first, on one line with its words.
    let caption = bd.r(0.0, 466.0, 440.0, 496.0);
    let words = r.within("Faster, deeper: button II.", caption);
    let named = r.within("Classic II", caption);
    assert!(
        (named.center().y - words.center().y).abs() < 1.0,
        "one line"
    );
    assert!(named.right() < words.left(), "its name first");
    assert!(words.top() > hits.models[7].bottom(), "under the list");

    // The foot on one rhythm: each knob's name in its cell, on one line, the values on
    // another, (605 − 0.36·12.5) − (531 − 0.36·12) board points under the names.
    let cells = [
        ("Rate", hits.rate),
        ("Voices", hits.voices),
        ("Delay", hits.delay),
        ("Depth", hits.depth),
        ("Width", hits.width),
        ("Tone", hits.tone),
        ("Output", hits.out),
    ];
    let line = r.within("Rate", hits.rate).center().y;
    for (name, cell) in cells {
        let w = r.within(name, cell);
        assert!(
            (w.center().y - line).abs() < 0.5,
            "{name} on the names' line"
        );
        assert!(
            (w.center().x - cell.center().x).abs() < 1.0,
            "{name} centred"
        );
    }
    // Classic II's fixed figures and the output's own: one line of values under the names.
    let values = [
        ("0.86", hits.rate),
        ("1", hits.voices),
        ("3.5", hits.delay),
        ("1.8", hits.depth),
        ("100", hits.width),
        ("9.0", hits.tone),
    ];
    let vline = r.within("0.86", hits.rate).center().y;
    for (v, cell) in values {
        let w = r.within(v, cell);
        assert!(
            (w.center().y - vline).abs() < 0.5,
            "{v} on the values' line"
        );
    }
    let rhythm = (605.0 - 0.36 * 12.5) - (531.0 - 0.36 * 12.0);
    assert!(
        (vline - line - rhythm * k).abs() < 2.0,
        "names to values {} px, the board's {}",
        vline - line,
        rhythm * k
    );
    // A unit 3.5 points after its number, never against it.
    let (num, unit) = (r.within("3.5", hits.delay), r.within("ms", hits.delay));
    let gap = unit.left() - num.right();
    assert!(gap > 2.0 * k && gap < 6.0 * k, "the unit's gap {gap}");
    // What the model fixes is said on the two cards it fixes, on the titles' line.
    let foot = bd.r(0.0, 497.0, 1000.0, 613.0);
    assert_eq!(
        r.all_in("Fixed by the model", foot).len(),
        2,
        "«Fixed by the model» on LFO and Voices"
    );

    // The mono check: the sum on its ruler, the history's scale and its zones named.
    let glass = bd.r(770.0, 58.0, 984.0, 464.0);
    for want in [
        "\u{2212}3",
        "\u{2212}6",
        "\u{2212}9",
        "dB",
        "+1",
        "0",
        "\u{2212}1",
        "safe above +0.2",
        "thins below \u{2212}0.2",
        "6 s ago",
        "now",
    ] {
        let _ = r.within(want, glass);
    }
    // The ruler's end: its unit the kit's gap after its number, as the foot's values.
    let (num, unit) = (r.within("\u{2212}9", glass), r.within("dB", glass));
    let gap = unit.left() - num.right();
    assert!(gap > 2.0 * k && gap < 6.0 * k, "the ruler's unit gap {gap}");
    assert!(
        (num.center().y - unit.center().y).abs() < 1.0,
        "on one line"
    );
    let safe = r.within("safe above +0.2", glass);
    let thin = r.within("thins below \u{2212}0.2", glass);
    assert!(safe.bottom() < thin.top(), "safe above, thins below");
    assert!(
        (safe.left() - thin.left()).abs() < 0.5,
        "both from the well's left"
    );
    assert!(
        r.within("now", glass).top() > thin.bottom(),
        "the ends under it"
    );

    // The screenshots' feed: its verdict and its figures (the engine's own readings, held
    // in silence and blank when bypassed, are the next test's).
    assert!(r.verdict_in(glass).is_some(), "{:?}", r.texts_in(glass));
    assert!(
        r.all_in("\u{2014}", glass).is_empty(),
        "no figure stands in"
    );
}

/// What the engine's output carried, block by block: judged by its peak over the last bar
/// (the blocks that end within 96 000 samples, 2 s, of the reading), never by a running
/// maximum from the start.
#[derive(Default)]
struct Ears {
    /// Each block's end (samples played) and its peak.
    blocks: std::collections::VecDeque<(u64, f32)>,
    at: u64,
}

impl Ears {
    const BLOCK: usize = 512;
    const BAR: u64 = 96_000;

    /// Play `n` blocks of 512.
    fn play(&mut self, proc: &mut cantus_engine::Processor, n: usize) {
        let mut out = vec![0f32; Self::BLOCK * 2];
        for _ in 0..n {
            out.iter_mut().for_each(|x| *x = 0.0);
            proc.process(&mut out, 2);
            self.at += Self::BLOCK as u64;
            let peak = out.iter().fold(0f32, |m, x| m.max(x.abs()));
            self.blocks.push_back((self.at, peak));
            while self
                .blocks
                .front()
                .is_some_and(|(end, _)| *end + Self::BAR <= self.at)
            {
                self.blocks.pop_front();
            }
        }
    }

    /// The loudest sample of the last bar.
    fn last_bar(&self) -> f32 {
        self.blocks.iter().fold(0f32, |m, (_, p)| m.max(*p))
    }
}

/// Whether the unit's readings carry sound (the face's own rule, ADR 0106).
fn sounding(t: &cantus_engine::Telemetry) -> bool {
    use cantus_dsp::modfx_clock::tel;
    t[tel::BLOCKS] > 0.0 && (t[tel::IN_PEAK] > -150.0 || t[tel::OUT_PEAK] > -150.0)
}

/// Through the real engine (r51 faces8, the reading pass): a band's part looped, Concentus
/// on its strip at Classic II. Playing, the mono check reads the unit — its correlation is
/// the figure, its history grows; bypassed while the part plays on, nothing is read and the
/// history holds; back in, it reads on; stopped, once the tails have died, the readings are
/// held and nothing moves while the blocks still run (ADR 0106).
#[test]
fn the_mono_check_reads_what_the_engine_runs_and_holds_in_silence() {
    let dir = own();
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(dir.path(), band);
    cantus_ui::views::fx::unit_view::set_view("concentus", "wheel");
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
    r.set("mode", 1.0);
    r.set("mix", 0.5);
    // Loop the song before play, in one step.
    let end = r.app.project().content_end();
    r.app.exec(Command::Batch {
        label_key: "cmd.set_loop_region".into(),
        commands: vec![
            Command::SetLoopRegion {
                region: Some(LoopRegion {
                    start: Ticks::ZERO,
                    end,
                }),
            },
            Command::SetLoopEnabled { enabled: true },
        ],
    });
    r.frames(2);
    let glass = Board::of(r.app.fx.concentus.wheel.hits.rate).r(770.0, 58.0, 984.0, 464.0);
    let len = |r: &Rig| r.app.fx.concentus.history_len();
    assert_eq!(len(&r), 0, "nothing heard yet");
    assert_eq!(r.all_in("\u{2014}", glass).len(), 2, "nothing read yet");

    // Playing: the unit's readings.
    let mut ears = Ears::default();
    r.app.toggle_play();
    r.frames(2);
    for _ in 0..60 {
        ears.play(&mut proc, 2);
        r.frames(1);
    }
    assert!(
        ears.last_bar() > 1e-3,
        "the part plays: {}",
        ears.last_bar()
    );
    assert!(
        len(&r) > 10,
        "the history takes the engine's points: {}",
        len(&r)
    );
    assert!(r.verdict_in(glass).is_some(), "{:?}", r.texts_in(glass));
    let tel = r.app.fx_telemetry_of(r.fx, EffectKind::Chorus);
    if sounding(&tel) {
        let c = tel[cantus_dsp::concentus::T_CORR];
        let want = if c <= -0.005 {
            format!("\u{2212}{:.2}", -c)
        } else {
            format!("+{:.2}", c.abs())
        };
        assert_eq!(
            r.all_in(&want, glass).len(),
            1,
            "the figure is the unit's correlation {want}: {:?}",
            r.texts_in(glass)
        );
    }

    // Bypassed while the part plays on: nothing read, the history holds.
    r.bypass(true);
    let held = len(&r);
    for _ in 0..30 {
        ears.play(&mut proc, 2);
        r.frames(1);
    }
    assert!(ears.last_bar() > 1e-3, "the part plays on, past the unit");
    assert_eq!(len(&r), held, "no point while bypassed");
    assert_eq!(r.verdict_in(glass), None, "no verdict while bypassed");
    assert_eq!(
        r.all_in("\u{2014}", glass).len(),
        2,
        "{:?}",
        r.texts_in(glass)
    );
    // Back in: it reads on.
    r.bypass(false);
    for _ in 0..30 {
        ears.play(&mut proc, 2);
        r.frames(1);
    }
    assert!(len(&r) > held, "back in, the history goes on");
    assert!(r.verdict_in(glass).is_some());

    // Stopped: once the tails have died the unit sends silence with its blocks still
    // running; the readings are held and the history takes no point.
    r.app.toggle_play();
    ears.play(&mut proc, 1_200);
    r.frames(1);
    assert!(ears.last_bar() < 1e-3, "silence: {}", ears.last_bar());
    let still = len(&r);
    let shown: Vec<String> = r.texts_in(glass).iter().map(|t| t.to_string()).collect();
    for _ in 0..20 {
        ears.play(&mut proc, 4);
        r.frames(1);
    }
    assert_eq!(len(&r), still, "silent: the history holds (ADR 0106)");
    let now: Vec<String> = r.texts_in(glass).iter().map(|t| t.to_string()).collect();
    assert_eq!(now, shown, "silent: the readings held");
    assert!(
        r.verdict_in(glass).is_some(),
        "the last verdict heard stays"
    );
}
