//! Fractus's lanes end to end (round 51's fourth batch, ADR 0190's way), on the boot path:
//! an app made by `CantusApp::assemble`, Fractus inserted on a strip and its editor opened as
//! a user opens it, drawn by the app's own frame:
//!
//! - the lanes are the face with nothing chosen; their words are the unit's — the grid in
//!   words on the bezel, each row's main setting at its end, each block's amount and chance;
//!   **a lane's name opens its module** in the deck, and with each lane open in turn every
//!   control of the four pages of cards of before is on the face (a knob, a lamp key, a
//!   row's well, the cloud's Freeze), each moved and undone in one step; a press on the
//!   lanes picks the lane and paints a block; the picked block's Amount and Chance turn it
//!   in one undo step;
//! - through the real engine the playhead, the lanes sounding and the grains are the unit's
//!   telemetry; when the song stops the face holds and asks for no frame (ADR 0106);
//! - *Classic* in the ⋯ menu brings the display and pages of cards of before, kept in
//!   `settings.json` and worn by the next start; *The lanes* bring them back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::fx::fractus::LANES;
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::fractus::{self as fr, lanes::Hits};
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
    /// The app as it starts, Fractus added to a track with the demo's lanes and cloud, its
    /// editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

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
        app.add_effect(strip, EffectKind::Glitch);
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
        r.frames(2);
        fr::demo_setup(&mut r.app, strip, fx);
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

    fn button(p: Pos2, pressed: bool, button: PointerButton) -> Event {
        Event::PointerButton {
            pos: p,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    fn click(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Self::button(p, true, PointerButton::Primary)]);
        self.frame(vec![Self::button(p, false, PointerButton::Primary)]);
        self.frames(2);
    }

    /// A drag of `by` from `p`.
    fn drag(&mut self, p: Pos2, by: Vec2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Self::button(p, true, PointerButton::Primary)]);
        for i in 1..=4 {
            self.frame(vec![Event::PointerMoved(p + by * (i as f32 / 4.0))]);
        }
        self.frame(vec![Self::button(p + by, false, PointerButton::Primary)]);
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
    }

    fn lane(&self, lane: usize) -> Vec<cantus_core::fx::fractus::Block> {
        self.spec()
            .fractus
            .as_deref()
            .map(|p| p.lane(lane).to_vec())
            .unwrap_or_default()
    }

    /// A word painted, spaces aside (a value's unit is set apart from its number).
    fn has(&self, text: &str) -> bool {
        let bare = |t: &str| t.replace([' ', '\u{a0}'], "");
        let want = bare(text);
        self.words
            .iter()
            .any(|(t, _)| bare(t).eq_ignore_ascii_case(&want))
    }

    /// Each word of `text` painted (a reading's number and unit are set apart).
    fn has_words(&self, text: &str) -> bool {
        text.split(' ').all(|w| self.has(w))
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
        self.app.fx.fractus.face.hits.clone()
    }

    /// A control moved by a drag (up, or down when up moves nothing), then undone.
    fn nudge(&mut self, rect: Rect, key: &str) {
        let before = self.get(key);
        // Up, else down; a two-way switch's knob needs a longer throw.
        for dy in [-60.0, 60.0, -180.0, 180.0] {
            self.drag(rect.center(), Vec2::new(0.0, dy));
            if self.get(key) != before {
                break;
            }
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
        let more = self.app.fx.fractus.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }

    /// Open lane `lane`'s module by its name.
    fn open_lane(&mut self, lane: usize) {
        let name = self.hits().names[lane];
        self.click(name.center());
        assert_eq!(self.app.fx.fractus.face.lane, lane, "lane {lane} opened");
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
fn the_lanes_hold_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(!face::classic("fractus"), "the lanes with nothing chosen");
    assert_eq!(r.app.fx.fractus.face.lane, 0, "the first lane open");
    // The words are the unit's: the bezels, the grid, each row's main setting, the blocks.
    for w in [
        "The lanes, in time with the song",
        "The grain cloud",
        "Step 1/16 · Bars 1 · Swing 0 %",
        "Repeat",
        "Grain cloud",
        "Freeze",
        "Grid",
        "Playing",
        "Output",
        "Events",
        "Cloud",
        "Grains",
        "Two seconds back",
        "Now",
        "Size 110 ms",
        "Position 700 ms",
        "Build",
        "Length",
        "Step",
        "Stop",
        "Low",
        "1/8D",
        "65 %",
        "40 %",
        "80 %",
        "90 %",
        "50 % · 75 % chance",
    ] {
        assert!(r.has(w), "«{w}» on the lanes");
    }
    for w in [
        "+12 st", "6 bit", "45 %", "700 ms", "550 ms", "110 /s", "±12 st",
    ] {
        assert!(r.has_words(w), "«{w}» read on the face");
    }
    r.set("kbits", 8.0);
    r.set("bars", 2.0);
    r.frames(2);
    assert!(r.has_words("8 bit"), "the crush's row end follows its bits");
    assert!(r.has("Step 1/16 · Bars 2 · Swing 0 %"), "the grid in words");
    r.app.undo();
    r.app.undo();
    r.frames(2);

    // Every control of today's four pages is on the face, one lane's module at a time.
    let all: Vec<&str> = EffectKind::Glitch.params().iter().map(|p| p.key).collect();
    let mut drawn: BTreeSet<&str> = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut nudged: BTreeSet<&'static str> = BTreeSet::new();
    for lane in 0..LANES {
        r.open_lane(lane);
        assert!(r.has(fr_lane_name(lane)), "lane {lane}'s module named");
        let h = r.hits();
        for key in &all {
            if h.has(key) {
                drawn.insert(key);
            }
        }
        seen.extend(r.controls());
        for (key, rect) in h.knobs.clone() {
            if nudged.insert(key) {
                r.nudge(rect, key);
            }
        }
    }
    let missing: Vec<&&str> = all.iter().filter(|k| !drawn.contains(**k)).collect();
    assert!(missing.is_empty(), "not on the face: {missing:?}");
    // Each row's main setting in its well: dragged, undone in one step.
    let h = r.hits();
    for (lane, key) in fr::lanes::MAIN.iter().enumerate() {
        if !nudged.contains(key) {
            r.nudge(h.wells[lane], key);
        }
    }
    // The lamp keys and the Freeze key.
    r.press(h.key("trig", 1).expect("Notes"), "trig", 1.0);
    r.press(h.key("quant", 0).expect("At once"), "quant", 0.0);
    r.press(h.freeze, "cfreeze", 1.0);
    r.open_lane(2);
    let h = r.hits();
    r.press(h.key("tkind", 1).expect("Start"), "tkind", 1.0);
    r.open_lane(4);
    let h = r.hits();
    r.press(h.key("pstyle", 1).expect("Clean"), "pstyle", 1.0);
    r.open_lane(6);
    assert!(
        r.has("Low pass") && r.has("Band pass"),
        "the filter's kinds"
    );
    assert!(r.has("Block · steps 1–8"), "the filter's block picked");
    let h = r.hits();
    r.press(h.key("fkind", 2).expect("Band pass"), "fkind", 2.0);

    // The picked block's amount, turned in one undo step.
    r.open_lane(8);
    assert!(r.has("Block · step 7"), "the throw's block picked");
    let before = r.lane(8);
    assert_eq!(before[0].amount, 0.8);
    let amount = r.hits().amount;
    r.drag(amount.center(), Vec2::new(0.0, 40.0));
    let after = r.lane(8);
    assert!(after[0].amount < 0.8, "the block turned down: {after:?}");
    assert_eq!(after[0].at, 6, "the same block");
    r.app.undo();
    assert_eq!(r.lane(8), before, "one step");
    r.frames(1);
    let chance = r.hits().chance;
    r.drag(chance.center(), Vec2::new(0.0, 40.0));
    assert!(r.lane(8)[0].prob < 1.0, "its chance turned down");
    r.frames(1);
    assert!(
        r.has("chance"),
        "a chance under one is written on the block"
    );
    r.app.undo();
    assert_eq!(r.lane(8), before, "one step");

    // A press on the lanes picks the lane and paints a block there.
    let laid = r.app.fx.fractus.stroke.laid.expect("the lanes are drawn");
    let y = fr::paint::amount_y(&laid, 3, 0.9);
    let from = Pos2::new(fr::paint::step_x(&laid, 2), y);
    let to = Pos2::new(fr::paint::step_x(&laid, 5), y);
    r.drag(from, to - from);
    let painted = r.lane(3);
    assert_eq!(painted.len(), 1, "a block painted on the shuffle's lane");
    assert_eq!((painted[0].at, painted[0].len), (2, 4));
    assert_eq!(r.app.fx.fractus.face.lane, 3, "the lane painted is open");
    assert!(r.has("Block · steps 3–6"), "and its block picked");
    r.app.undo();
    assert!(r.lane(3).is_empty(), "one step");
    r.frames(1);

    for name in [
        "Step",
        "Bars",
        "Swing",
        "Mix",
        "Output",
        "Played by",
        "Notes start",
        "First lane key",
        "Seed",
        "Joins",
        "Repeat size",
        "Reverse slice",
        "Tape",
        "Shuffle slice",
        "Pitch jump",
        "Pitch style",
        "Bits",
        "Filter",
        "Sweep curve",
        "Gate rate",
        "Throw time",
        "Ping-pong",
        "Cloud level",
        "Grain size",
        "Cloud scale",
        "Grain shape",
        "Cloud freeze",
    ] {
        assert!(seen.contains(name), "{name} on the lanes: {seen:?}");
    }

    // Classic: the display and pages of before; every control it draws is on the lanes.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("fractus"));
    assert!(r.has("Sequencer"), "the pages of cards, not the lanes");
    let mut classic = BTreeSet::new();
    for page in 0..fr::PAGES.len() {
        fr::show_page(&mut r.app, page);
        r.frames(1);
        classic.extend(r.controls());
    }
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the lanes: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    assert_eq!(
        r.app.settings.unit_views.get("fractus").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"fractus\""), "{kept}");

    let mut again = Rig::new();
    assert!(face::classic("fractus"), "kept across starts");
    again.choose("The lanes");
    again.frames(2);
    assert!(!face::classic("fractus"));
    assert!(again.has("Two seconds back"), "the lanes again");
}

/// The module's name each lane opens.
fn fr_lane_name(lane: usize) -> &'static str {
    [
        "Repeat",
        "Reverse",
        "Tape stop",
        "Shuffle",
        "Pitch jump",
        "Crush",
        "Filter sweep",
        "Gate",
        "Delay throw",
        "Grain cloud",
    ][lane]
}

#[test]
fn the_lanes_read_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("fractus", "lanes");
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
    let mut lit = false;
    for i in 0..80 {
        let out = heard(&mut proc, 6);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (80 - 1 - i) * 6 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
        lit |= r.app.fx.fractus.face.now.active != 0;
    }
    r.frames(1);
    let tel = r.app.fx_telemetry_of(r.fx, EffectKind::Glitch);
    let now = r.app.fx.fractus.face.now;
    assert_eq!(
        now,
        fr::display::Reading::of(&tel),
        "the face reads the unit's telemetry"
    );
    assert!(loud > 1e-3, "the part plays");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    assert!(lit, "a lane sounds as the playhead crosses its block");
    let now = r.app.fx.fractus.face.now;
    assert!(now.seen && now.steps == 16, "the cycle's steps: {now:?}");
    let mut t = String::new();
    use std::fmt::Write as _;
    let _ = write!(t, "Grains sounding {:.0}", now.grains.max(0.0));
    assert!(r.has(&t), "«{t}» at the cloud's top");
    assert!(
        r.app.fx.fractus.face.live(),
        "playing: the face wants frames"
    );

    r.app.toggle_play();
    for _ in 0..160 {
        heard(&mut proc, 4);
        r.frames(1);
    }
    let held = r.app.fx.fractus.face.now;
    for _ in 0..4 {
        heard(&mut proc, 30);
        r.frames(1);
    }
    assert_eq!(r.app.fx.fractus.face.now, held, "the lanes hold (ADR 0106)");
    assert!(
        !r.app.fx.fractus.face.live(),
        "at rest, the face asks for no frame"
    );
}
