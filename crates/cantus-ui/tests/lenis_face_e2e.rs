//! Lenis's bench end to end (round 51's sixth batch, ADR 0190's way), on the boot path: an
//! app made by `CantusApp::assemble`, Lenis inserted on a strip and its editor opened as a
//! user opens it, drawn by the app's own frame:
//!
//! - the bench is the face with nothing chosen, and every control of the editor is on it —
//!   the Depth dial, Sharpness and Selectivity, the deck's knobs (the focus band's three for
//!   the band its keys choose), the band's switch, the lamp keys — each change undone in one
//!   step; the screen's limits and band handles drag as before, one step each;
//! - through the real engine, the screen draws the spectrum, the outline and the threshold
//!   the law judges it by, what is shaved off, and names the ring cut most with the law's
//!   own numbers (depth × the soft gate × the bump); when the sound stops the picture
//!   settles and the face asks for no frame (ADR 0106);
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn by
//!   the next start; *The bench* brings it back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::lenis::banco::Hits;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1800.0, 1200.0);
/// Words only the bench prints (the law's names in the screen's legend).
const BENCH: &str = "What is shaved off";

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
    /// The app as it starts, Lenis added to a track at its defaults and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, Lenis (at its defaults: a neutral insert) on its
    /// first track's strip, its editor open; the engine's processor to play it.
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
        app.add_effect(strip, EffectKind::ResonanceSuppressor);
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
        r.app.fx.pos = Some(Pos2::new(10.0, 10.0));
        r.frames(4);
        (r, proc)
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.t += 1.0 / 60.0;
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

    fn all(&self) -> Vec<&str> {
        self.words.iter().map(|(t, _)| t.as_str()).collect()
    }

    fn hits(&self) -> Hits {
        self.app.fx.lenis.banco.hits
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
        let more = self.app.fx.lenis.chrome.more_button.expect("the ⋯ key");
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

/// The deck's knobs' keys, in the face's order (`banco::DECK`), the focus band's for band
/// `n`.
fn deck(n: usize) -> [&'static str; 9] {
    use cantus_core::fx::lenis::band_key;
    [
        "att",
        "rel",
        "lo",
        "hi",
        band_key(n, "hz"),
        band_key(n, "amt"),
        band_key(n, "w"),
        "mix",
        "out",
    ]
}

#[test]
fn the_bench_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let _t = turn();
    let mut r = Rig::new();
    assert!(!face::classic("lenis"), "the bench with nothing chosen");
    for w in [
        BENCH,
        "Spectrum in",
        "Spectrum out",
        "Outline",
        "Threshold",
        "Focus",
        "Cut per frequency",
        "1024-point frame \u{b7} bins of 47 Hz",
        "6 dB",
        "12 dB",
        "From 20 Hz",
        "To 20 kHz",
        "dBFS",
        "\u{2212}24",
        "Twice",
        "As set",
        "Left alone",
        "20 Hz",
        "1 kHz",
        "20 kHz",
        "Waiting for a signal",
        "Time",
        "Attack",
        "Release",
        "From",
        "To",
        "Focus band",
        "Off",
        "Band",
        "Frequency",
        "Amount",
        "Width",
        "oct",
        "Output",
        "Mix",
        "Depth",
        "Sharpness",
        "Selectivity",
        "Most cut",
        "Latency",
        "Quality",
        "Fast",
        "Standard",
        "Precise",
        "Curve",
        "Soft",
        "Hard",
        "Listen",
        "What is removed",
        "Channels",
        "Linked",
        "Independent",
        "Mid and side",
        "Input",
        "Resonance analyser and suppressor",
    ] {
        assert!(r.has(w), "«{w}» on the bench: {:?}", r.all());
    }

    // The heroes and the deck's knobs: each dragged, one undo step each.
    let h = r.hits();
    for (rect, key) in [(h.depth, "depth"), (h.sharp, "sharp"), (h.select, "select")] {
        r.nudge(rect, key);
    }
    for (rect, key) in h.knobs.iter().zip(deck(0)) {
        r.nudge(*rect, key);
    }
    let mut seen = r.controls();

    // The lamp keys: each sets its parameter, one undo step each.
    let h = r.hits();
    r.press(h.qual[0], "qual", 0.0);
    r.press(h.qual[2], "qual", 2.0);
    r.press(h.curve[1], "curve", 1.0);
    r.press(h.delta, "delta", 1.0);
    r.press(h.chan[2], "chan", 2.0);

    // The band keys choose the band the deck shows; its switch and its knobs are that band's.
    r.click(h.bands[3].center());
    assert_eq!(r.app.fx.lenis.band, 3, "band 4 chosen");
    let h = r.hits();
    r.press(h.band_on, "b3on", 1.0);
    for (rect, key) in h.knobs.iter().zip(deck(3)).skip(4).take(3) {
        r.nudge(*rect, key);
    }
    seen.extend(r.controls());

    // The screen's grips: a limit's tab drags along the axis, a band's handle in frequency
    // and amount (switched on by the same step); one undo step each.
    let tab = r.app.fx.lenis.gate(false).expect("the low limit's tab");
    r.drag(tab.center(), Vec2::new(120.0, 0.0));
    assert!(r.get("lo") > 40.0, "the limit dragged: {}", r.get("lo"));
    r.app.undo();
    assert_eq!(r.get("lo"), 20.0, "one step");
    r.frames(2);
    let node = r.app.fx.lenis.node(2).expect("band 3's handle");
    r.drag(node, Vec2::new(0.0, -20.0));
    assert_eq!(r.get("b2on"), 1.0, "switched on by the drag");
    assert!(r.get("b2amt") > 0.1, "raised: {}", r.get("b2amt"));
    assert_eq!(r.app.fx.lenis.band, 2, "the handle chooses its band");
    r.app.undo();
    assert_eq!((r.get("b2on"), r.get("b2amt")), (0.0, 0.0), "one step");
    r.frames(2);
    seen.extend(r.controls());

    // Classic from the ⋯ menu: the cards of before, every one of their controls on the bench.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("lenis"));
    assert!(!r.has(BENCH), "the cards, not the bench");
    let classic = r.controls();
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the bench: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    assert_eq!(
        r.app.settings.unit_views.get("lenis").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"lenis\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("lenis"), "kept across starts");
    assert!(!again.has(BENCH));
    again.choose("The bench");
    again.frames(2);
    assert!(!face::classic("lenis"));
    assert!(again.has(BENCH), "the bench again");
}

/// Through the real engine: a band's part through Lenis at full depth. The screen draws the
/// spectrum, the law's outline and threshold, what is shaved off, and names the ring cut
/// most with the law's numbers; stopped, the picture settles and the face rests.
#[test]
fn the_bench_reads_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    let _t = turn();
    set_view("lenis", "banco");
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    // The bench whatever the settings file kept (the other test may have stopped on
    // Classic).
    set_view("lenis", "banco");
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
    r.set("depth", 1.0);
    r.set("select", 0.0);
    r.frames(4);
    assert!(r.has("Waiting for a signal"), "nothing heard yet");
    assert!(!r.app.fx.lenis.pic.moving(), "at rest before the music");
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
    for i in 0..90 {
        let out = heard(&mut proc, 6);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (90 - 1 - i) * 6 * 512 < 96_000 {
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
    assert!(
        r.app.fx.lenis.pic.moving(),
        "playing: the face wants frames"
    );
    let now = r.app.fx.lenis.banco.now;
    assert!(
        now.drawn.outline,
        "the outline and the threshold drawn: {now:?}"
    );
    assert!(
        now.drawn.bars > 0 && now.drawn.shaved > 0,
        "the engine cuts: {now:?}"
    );
    assert!(!r.has("Waiting for a signal"));
    // The ring cut most: one peak of one frame — the sentence names the point the lane's
    // tallest bar stands on, with that bar's cut, and Most cut reads the same peak.
    let ring = now.ring.expect("a ring the engine cuts");
    let cut = r.app.fx.lenis.pic.cut;
    let peak = cut.iter().fold(0.0f32, |a, c| a.max(*c));
    assert!(ring.cut > 0.0, "{ring:?}");
    assert_eq!(ring.cut, peak, "the ring is the tallest bar: {ring:?}");
    assert_eq!(cut[ring.i], ring.cut, "{ring:?}");
    assert!(ring.over.is_finite(), "{ring:?}");
    let cut_words = format!("{:.1} dB of it taken off", ring.cut);
    assert!(
        r.all()
            .iter()
            .any(|w| w.contains("dB over the outline:") && w.contains(&cut_words)),
        "the ring named with its bar's cut ({cut_words}): {:?}",
        r.all()
    );
    assert_eq!(
        now.most, ring.cut,
        "Most cut reads the frame's peak, the ring's: {now:?}"
    );

    // Stopped: the picture settles; past it the face holds and rests.
    r.app.toggle_play();
    for _ in 0..420 {
        heard(&mut proc, 2);
        r.frames(1);
    }
    let held = r.app.fx.lenis.banco.now;
    for _ in 0..4 {
        heard(&mut proc, 20);
        r.frames(1);
    }
    let still = r.app.fx.lenis.banco.now;
    assert_eq!(still, held, "nothing moves at rest");
    assert!(
        !r.app.fx.lenis.pic.moving(),
        "at rest, the face asks for no frame"
    );
    assert!(r.has("Waiting for a signal"), "the screen settled");
}
