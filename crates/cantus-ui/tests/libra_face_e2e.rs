//! Libra's «True» face end to end (round 51's sixth batch, ADR 0190's way), on the boot
//! path: an app made by `CantusApp::assemble`, Libra inserted on a strip and its editor
//! opened as a user opens it, drawn by the app's own frame:
//!
//! - «True» is the face with nothing chosen, and every control of the editor is on it — the
//!   two Delays, Balance, Width, Gain and the reference A dragged, the polarity keys, the
//!   seven operations, the delays' unit, DC and Mute — each change undone in one step; the
//!   balance's glass is dragged for the balance and centred by a double-click, as before;
//! - its words stay in the measure's glass and clear of each other at every extreme: the
//!   fullest balance either way at the narrowest and the widest image, the longest delays
//!   shown in samples, both polarities inverted;
//! - through the real engine, the pans' levels and the goniometer's cloud come from the
//!   unit's telemetry while a part plays; when the sound stops the face settles and asks for
//!   no frame (ADR 0106);
//! - *Classic* in the ⋯ menu brings the measure and cards of before, kept in
//!   `settings.json` and worn by the next start; *True* brings it back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::libra::fiel::Hits;
use cantus_ui::views::fx::unit_view::{face, set_view};
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1800.0, 1200.0);
/// Words only «True» prints (the arrival scopes' caption).
const TRUE_FACE: &str = "When it arrives";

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
    /// The app as it starts, Libra added to a track at its defaults and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, Libra (at its defaults: a neutral insert) on its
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
        app.add_effect(strip, EffectKind::Utility);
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

    fn double_click(&mut self, p: Pos2) {
        // A second's pause first: egui counts a click as a third (and no double-click) when
        // the click before the last came under 0.6 s ago, wherever it was.
        self.t += 1.0;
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

    fn hits(&self) -> &Hits {
        &self.app.fx.libra.fiel.hits
    }

    fn hit(&self, name: &str) -> Rect {
        self.hits()
            .get(name)
            .unwrap_or_else(|| panic!("«{name}» drawn"))
    }

    /// A control moved by a drag (up, or down when up moves nothing), then undone.
    fn nudge(&mut self, name: &str, key: &str) {
        let rect = self.hit(name);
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
    fn press(&mut self, name: &str, key: &str, want: f32) {
        let rect = self.hit(name);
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
        let more = self.app.fx.libra.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }

    /// Every word in `area`: inside it, none on another (their glyph rows).
    fn clear_in(&self, area: Rect, tag: &str) {
        let inside: Vec<&(String, Rect)> = self
            .words
            .iter()
            .filter(|(t, r)| !t.trim().is_empty() && area.contains(r.center()))
            .collect();
        assert!(inside.len() >= 6, "{tag}: words on the measure: {inside:?}");
        let row = |r: &Rect| r.shrink2(Vec2::new(0.5, r.height() * 0.25));
        for (i, (a, ra)) in inside.iter().enumerate() {
            assert!(
                area.expand(0.5).contains_rect(row(ra)),
                "{tag}: «{a}» leaves the glass: {ra:?} in {area:?}"
            );
            for (b, rb) in &inside[i + 1..] {
                let x = row(ra).intersect(row(rb));
                assert!(
                    !(x.width() > 0.5 && x.height() > 0.5),
                    "{tag}: «{a}» {ra:?} on «{b}» {rb:?}"
                );
            }
        }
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
fn the_true_face_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let _t = turn();
    let mut r = Rig::new();
    assert!(!face::classic("libra"), "«True» with nothing chosen");
    assert_eq!(
        cantus_ui::views::fx::frame::designed_size(EffectKind::Utility),
        Vec2::new(1180.0, 600.0),
        "the board's window"
    );
    for w in [
        TRUE_FACE,
        "Tuner",
        "No pitch",
        "cents",
        "\u{2212}50",
        "+25",
        "Reference A",
        "440 Hz",
        "The measure",
        "C",
        "Left",
        "Right",
        "Level \u{2013} \u{b7} Delay 0.0 ms",
        "\u{2212}1",
        "+1",
        "Correlation +0.00",
        "Goniometer",
        "M",
        "S",
        "balance, width as set",
        "Delay",
        "0.0 ms",
        "Polarity",
        "\u{d8} Invert",
        "0 ms",
        "1 ms",
        "2 ms",
        "Channels",
        "Stereo",
        "Swap",
        "Mono",
        "Mid",
        "Side",
        "Image",
        "Balance",
        "Width",
        "Delays in",
        "ms",
        "Samples",
        "Output",
        "Gain",
        "DC",
        "Mute",
    ] {
        assert!(r.has(w), "«{w}» on «True»: {:?}", r.all());
    }

    // The knobs and the reference A's field: each dragged, one undo step each.
    for (name, key) in [
        ("delay.l", "delay.l"),
        ("delay.r", "delay.r"),
        ("pan", "pan"),
        ("width", "width"),
        ("out", "out"),
        ("reference", "tuner.ref"),
    ] {
        r.nudge(name, key);
    }
    let mut seen = r.controls();
    // The keys: each sets its value or switches, one undo step each.
    for (name, key, want) in [
        ("pol.l", "pol.l", 1.0),
        ("pol.r", "pol.r", 1.0),
        ("chan.1", "chan", 1.0),
        ("chan.6", "chan", 6.0),
        ("unit.1", "delay.unit", 1.0),
        ("dc", "dc", 1.0),
        ("mute", "mute", 1.0),
    ] {
        r.press(name, key, want);
    }
    // And back: Stereo and ms set back what Mid and Samples set.
    r.set("chan", 5.0);
    r.set("delay.unit", 1.0);
    r.frames(2);
    r.press("chan.0", "chan", 0.0);
    r.press("unit.0", "delay.unit", 0.0);
    r.set("chan", 0.0);
    r.set("delay.unit", 0.0);
    r.frames(2);
    seen.extend(r.controls());

    // The measure's glass: dragged across for the balance (one undo step), centred by a
    // double-click.
    let glass = r.hit("measure");
    let before = r.get("pan");
    r.drag(glass.center() + Vec2::new(0.0, -40.0), Vec2::new(90.0, 0.0));
    assert!(r.get("pan") > before, "dragged right: {}", r.get("pan"));
    r.app.undo();
    assert_eq!(r.get("pan"), before, "one drag, one undo step");
    r.set("pan", 0.5);
    r.set("width", 1.5);
    r.frames(2);
    r.double_click(glass.center() + Vec2::new(0.0, -40.0));
    assert_eq!((r.get("pan"), r.get("width")), (0.0, 1.0), "centred");
    r.app.undo();
    assert_eq!(
        (r.get("pan"), r.get("width")),
        (0.5, 1.5),
        "centred in one step"
    );
    r.set("pan", 0.0);
    r.set("width", 1.0);
    r.frames(2);

    // Classic from the ⋯ menu: the measure and cards of before, every one of their controls
    // on «True».
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("libra"));
    assert!(!r.has(TRUE_FACE), "the cards, not «True»");
    let classic = r.controls();
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on «True»: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    assert_eq!(
        r.app.settings.unit_views.get("libra").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"libra\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("libra"), "kept across starts");
    assert!(!again.has(TRUE_FACE));
    again.choose("True");
    again.frames(2);
    assert!(!face::classic("libra"));
    assert!(again.has(TRUE_FACE), "«True» again");
}

/// The measure's words stay inside its glass and clear of each other at every extreme
/// (the owner's rule: nothing overlaps): the fullest balance either way at the narrowest,
/// the board's and the widest image, the longest delays in samples, both polarities
/// inverted.
#[test]
fn the_measure_keeps_its_words_clear_at_every_extreme() {
    let _t = turn();
    set_view("libra", "fiel");
    let mut r = Rig::new();
    set_view("libra", "fiel");
    r.frames(2);
    r.clear_in(r.hit("measure"), "at its defaults");
    for (pol, unit, delay) in [(0.0, 0.0, 0.0), (1.0, 1.0, 100.0)] {
        r.set("pol.l", pol);
        r.set("pol.r", pol);
        r.set("delay.unit", unit);
        r.set("delay.l", delay);
        r.set("delay.r", delay * 0.5);
        for width in [0.0, 0.85, 1.0, 2.0] {
            for pan in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                r.set("pan", pan);
                r.set("width", width);
                r.frames(2);
                let tag = format!("pan {pan}, width {width}, delays {delay} ms, unit {unit}");
                r.clear_in(r.hit("measure"), &tag);
            }
        }
    }
    // The arrival scopes stretch to the delays: the later transient arrives inside.
    assert!(r.has("150 ms"), "the scope's span grew: {:?}", r.all());
}

/// Through the real engine: a band's part plays through Libra. The pans' levels come from
/// the unit's telemetry and the face wants frames; stopped, it settles and rests.
#[test]
fn the_true_face_reads_what_the_engine_runs() {
    let _t = turn();
    set_view("libra", "fiel");
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    // «True» whatever the settings file kept (the other test may have stopped on Classic).
    set_view("libra", "fiel");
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
    assert!(
        r.has("Level \u{2013} \u{b7} Delay 0.0 ms"),
        "at rest, no level"
    );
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
    for i in 0..120 {
        let out = heard(&mut proc, 6);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (120 - 1 - i) * 6 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
    }
    assert!(loud > 1e-3, "the part plays through it");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    assert!(
        r.all()
            .iter()
            .any(|w| w.starts_with("Level \u{2212}") && w.contains(" dB \u{b7} Delay")),
        "the pans read their levels: {:?}",
        r.all()
    );
    assert!(r.app.fx.libra.fiel.live(), "playing: the face wants frames");

    // Stopped: the cloud fades and the needle settles; past it the face rests.
    r.app.toggle_play();
    for _ in 0..300 {
        heard(&mut proc, 2);
        r.frames(1);
    }
    for _ in 0..4 {
        heard(&mut proc, 20);
        r.frames(1);
    }
    assert!(
        !r.app.fx.libra.fiel.live(),
        "at rest, the face asks for no frame"
    );
}
