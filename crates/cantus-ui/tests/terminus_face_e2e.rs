//! Terminus's ceiling end to end (round 51's fifth batch, ADR 0190's way), on the boot path:
//! an app made by `CantusApp::assemble`, Terminus inserted on a strip and its editor opened as
//! a user opens it, drawn by the app's own frame:
//!
//! - the ceiling is the face with nothing chosen, and every control of the editor is on it —
//!   Gain and the DC filter, Ceiling and true peak; Live | Song with the span and Freeze, or
//!   Follow, Whole song and Forget; the ceiling dragged on the glass and the target in its
//!   loudness lane and on the ruler; the platform's menu and the target's well; Reset, Pause
//!   and On play; Style's five keys; Delta, what you hear, the trigger, Dither and its noise
//!   shaping; the seven rings — each change undone in one step; its words are the
//!   parameters';
//! - through the real engine, the glass draws the unit's telemetry columns, the cut row
//!   prints the reduction, the loudness is measured from them; when the sound stops it holds
//!   and the face asks for no frame (ADR 0192);
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn by
//!   the next start; *The ceiling* brings it back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::limiter::ceiling::{Hits, Now};
use cantus_ui::views::fx::limiter::View;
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
    /// The app as it starts, Terminus added to a track and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, Terminus on its first track's strip, its editor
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
        app.add_effect(strip, EffectKind::Limiter);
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
        self.app.fx.limiter.face.hits
    }

    fn now(&self) -> Now {
        self.app.fx.limiter.face.now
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

    /// A menu opened and its row `row` chosen.
    fn pick(&mut self, menu: Rect, row: &str) {
        self.click(menu.center());
        let r = self
            .word(row)
            .unwrap_or_else(|| panic!("no row {row:?} in the menu"));
        self.click(r.center());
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
        let more = self.app.fx.limiter.chrome.more_button.expect("the ⋯ key");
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
fn the_ceiling_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(
        !face::classic("terminus"),
        "the ceiling with nothing chosen"
    );
    for w in [
        "Gain",
        "Ceiling",
        "DC filter",
        "True peak",
        "Style",
        "Output",
        "Live",
        "Song",
        "Integrated",
        "Now",
        "The song",
        "Target",
        "Reset",
        "On play",
    ] {
        assert!(r.has(w), "«{w}» on the ceiling");
    }

    // Its words are the parameters'.
    for (k, v) in [
        ("gain", 7.5),
        ("ceiling", -1.0),
        ("target", -14.0),
        ("tp", 1.0),
    ] {
        r.set(k, v);
    }
    r.frames(2);
    // A well paints its number and its unit apart.
    assert!(r.has("+7.5") && r.has("dB"), "the gain's well");
    assert!(r.has("−1.0") && r.has("dBTP"), "the ceiling's well");
    assert!(
        r.has("Spotify −14") && r.has("−14.0"),
        "the platform and the target"
    );
    assert!(r.has("Spotify"), "the platform's menu");
    r.set("target", -12.0);
    r.frames(2);
    assert!(
        r.has("Custom") && r.has("Target −12"),
        "a target of no platform"
    );
    r.app.undo();
    r.frames(2);
    assert!(r.has("Spotify −14"));

    // The rings and the wells: each dragged, one undo step each.
    let h = r.hits();
    for (rect, key) in [
        (h.gain, "gain"),
        (h.ceiling, "ceiling"),
        (h.rings[0], "look"),
        (h.rings[1], "att"),
        (h.rings[2], "rel"),
        (h.rings[3], "knee"),
        (h.rings[4], "clip"),
        (h.rings[5], "link_t"),
        (h.rings[6], "link_r"),
        (h.target, "target"),
    ] {
        r.nudge(rect, key);
    }
    let mut seen = r.controls();

    // The keys: each sets its parameter, one undo step each.
    let h = r.hits();
    r.press(h.style[2], "style", 2.0);
    r.press(h.monitor[2], "monitor", 2.0);
    r.press(h.delta, "delta", 1.0);
    r.press(h.tp, "tp", 0.0);
    r.press(h.dc, "dc", 1.0);

    // The menus: dither, its noise shaping (only while it dithers), the platform.
    let h = r.hits();
    r.pick(h.dither, "16 bit");
    assert_eq!(r.get("dither"), 5.0);
    let shape = r.hits().shape;
    r.pick(shape, "Optimized");
    assert_eq!(r.get("shape"), 2.0);
    r.pick(h.profile, "Apple Music  −16 LUFS \u{b7} −1.0 dBTP");
    assert_eq!((r.get("target"), r.get("ceiling")), (-16.0, -1.0));
    r.app.undo();
    assert_eq!(r.get("target"), -14.0, "the platform is one step");
    r.frames(2);
    assert!(r.hits().trigger.is_positive(), "the trigger's field");
    seen.extend(r.controls());

    // The ceiling dragged on the glass: its scale follows it, so a drag moves it by what
    // the pointer travelled (21 dB over the music's 122 points).
    let h = r.hits();
    let k = h.plot.height() / 174.0;
    r.drag(h.grip.center(), Vec2::new(0.0, 122.0 * k * 6.0 / 21.0));
    assert!(
        (r.get("ceiling") + 7.0).abs() < 0.3,
        "the ceiling dragged to −7: {}",
        r.get("ceiling")
    );
    r.app.undo();
    assert_eq!(r.get("ceiling"), -1.0, "one step");
    r.frames(2);
    // The target in its lane (8 LU over 43 points).
    let h = r.hits();
    let at = Pos2::new(h.plot.center().x, h.target_y);
    r.drag(at, Vec2::new(0.0, -43.0 * k * 2.0 / 8.0));
    assert!(
        (r.get("target") + 12.0).abs() < 0.3,
        "the target dragged to −12: {}",
        r.get("target")
    );
    r.app.undo();
    assert_eq!(r.get("target"), -14.0, "one step");
    r.frames(2);
    // The target on the ruler (21 LU over 904 points).
    let h = r.hits();
    let kr = h.ruler.width() / 944.0;
    let at = Pos2::new(h.ruler_x, h.ruler.top() + 31.0 * kr);
    r.drag(at, Vec2::new(904.0 * kr * 2.0 / 21.0, 0.0));
    assert!(
        (r.get("target") + 12.0).abs() < 0.3,
        "the target dragged on the ruler to −12: {}",
        r.get("target")
    );
    r.app.undo();
    assert_eq!(r.get("target"), -14.0, "one step");
    r.frames(2);

    // The views: Song with Follow, Whole song and Forget; Live with its span and Freeze.
    let views = r.hits().views;
    r.click(views[1].center());
    assert_eq!(r.app.fx.limiter.view, View::Song);
    assert!(r.has("Follow") && r.has("Whole song") && r.has("Forget"));
    let follow = r.app.fx.limiter.follow;
    r.click(r.hits().follow.center());
    assert_ne!(r.app.fx.limiter.follow, follow, "Follow toggles");
    r.click(r.hits().forget.center());
    assert!(r.app.fx.limiter.song.is_empty());
    r.click(r.hits().whole.center());
    r.click(views[0].center());
    assert_eq!(r.app.fx.limiter.view, View::Live);
    r.click(r.hits().spans[1].center());
    assert_eq!(r.app.fx.limiter.span_s, 20.0);
    r.click(r.hits().freeze.center());
    assert!(r.app.fx.limiter.frozen_at.is_some(), "frozen");
    assert!(r.has("frozen — double-click to go live"));
    r.click(r.hits().freeze.center());
    assert!(r.app.fx.limiter.frozen_at.is_none());

    // The measurement's keys.
    r.click(r.hits().pause.center());
    assert!(r.app.fx.limiter.paused);
    assert!(r.has("Resume"));
    r.click(r.hits().pause.center());
    assert!(!r.app.fx.limiter.paused);
    r.click(r.hits().on_play.center());
    assert!(r.app.fx.limiter.auto_reset);
    r.click(r.hits().reset.center());
    assert!(r.app.fx.limiter.loud.integrated().is_none());

    for name in [
        "Gain",
        "Ceiling",
        "Lookahead",
        "Attack",
        "Release",
        "Knee",
        "Clipper",
        "Link transients",
        "Link release",
        "Target",
        "Style",
        "Hear",
        "Delta",
        "True peak",
        "DC filter",
        "Dither",
        "Noise shaping",
    ] {
        assert!(seen.contains(name), "{name} on the ceiling: {seen:?}");
    }

    // Classic from the ⋯ menu: the cards of before, every one of their controls on the
    // ceiling.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("terminus"));
    assert!(!r.has("The song"), "the cards, not the ceiling");
    let classic = r.controls();
    r.click(r.app.fx.limiter.chrome.more_button.unwrap().center());
    r.frames(1);
    r.click(Pos2::new(5.0, 5.0));
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the ceiling: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    assert_eq!(
        r.app
            .settings
            .unit_views
            .get("terminus")
            .map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"terminus\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("terminus"), "kept across starts");
    assert!(!again.has("The song"));
    again.choose("The ceiling");
    again.frames(2);
    assert!(!face::classic("terminus"));
    assert!(again.has("The song"), "the ceiling again");
}

/// Through the real engine: a band's first part, Terminus on its strip driven into its
/// ceiling. The glass draws the unit's telemetry columns, the cut row prints its reduction,
/// the loudness is measured from their energies; stopped, it holds and the face rests.
#[test]
fn the_ceiling_reads_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("terminus", "ceiling");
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
    r.set("gain", 12.0);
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
    assert!(now.heard, "sound came: {now:?}");
    assert!(now.strips > 50, "the glass drew the columns: {now:?}");
    assert!(
        r.app.fx.limiter.live.iter().any(|c| c.gr_db > 0.5),
        "12 dB of gain: the limiter works"
    );
    assert!(now.cuts > 0 && now.deepest > 0.5, "the cut row: {now:?}");
    let deepest = format!("\u{2212}{:.1}", now.deepest);
    assert!(r.has(&deepest), "the deepest cut printed {deepest}");
    assert!(now.held_gr > 0.5, "the meters hold the deepest");
    let i = r.app.fx.limiter.loud.integrated().expect("measured");
    let words = format!("{:.1}", i).replace('-', "\u{2212}");
    assert!(r.has(&words), "the integrated reading {words}");
    assert!(
        r.app.fx.limiter.face.live(),
        "playing: the face wants frames"
    );

    // Stopped: the tail dies while the blocks still run; past it the glass holds and the
    // face rests.
    r.app.toggle_play();
    for _ in 0..400 {
        heard(&mut proc, 4);
        r.frames(1);
    }
    r.frames(8);
    let held = r.now();
    for _ in 0..4 {
        heard(&mut proc, 30);
        r.frames(1);
    }
    r.frames(8);
    assert_eq!(r.now().end, held.end, "the glass holds (ADR 0192)");
    assert_eq!(r.now().strips, held.strips);
    assert!(
        !r.app.fx.limiter.face.live(),
        "at rest, the face asks for no frame"
    );
}
