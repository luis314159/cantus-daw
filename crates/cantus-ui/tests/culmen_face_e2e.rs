//! Culmen's summit end to end (round 51's third batch, ADR 0190's way), on the boot path: an
//! app made by `CantusApp::assemble`, Culmen inserted on a strip and its editor opened as a
//! user opens it, drawn by the app's own frame:
//!
//! - the summit is the face with nothing chosen, and every control of the editor is on it —
//!   the target's menu and value, Learn drive and Reset; Drive, Ceiling, the character's five
//!   keys, look-ahead, attack, release, the two stereo links and the clipper; the band count,
//!   the crossovers' way and slope, the splits, each band's on and solo lamps; the selected
//!   band's thresholds, ratios and ranges in wells, where it listens, knee, attack, release
//!   and gain; Output / 1:1 / Match, Delta, True peak, the DC filter, Dither and its noise
//!   shaping — each change undone in one step; the ceiling dragged on the gain over time and
//!   the thresholds and ranges on the selected band's curve; its words are the parameters';
//! - through the real engine, the gain over time draws the unit's telemetry columns, the
//!   loudness is measured from them, the band levels are its own; when the sound stops it
//!   holds and the face asks for no frame (ADR 0106);
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn by
//!   the next start; *The summit* brings it back; with *Units wear their own faces* off the
//!   menu offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::maximizer::summit::{Hits, Now};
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
    /// The app as it starts, Culmen added to a track and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, Culmen on its first track's strip, its editor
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
        app.add_effect(strip, EffectKind::Maximizer);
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
        self.app.fx.maximizer.summit.hits
    }

    fn now(&self) -> Now {
        self.app.fx.maximizer.summit.now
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
        let more = self.app.fx.maximizer.chrome.more_button.expect("the ⋯ key");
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
fn the_summit_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(!face::classic("culmen"), "the summit with nothing chosen");
    for w in [
        "Loudness",
        "Gain over time",
        "Brickwall",
        "Bands",
        "Hear",
        "Integrated",
        "Not measured yet",
    ] {
        assert!(r.has(w), "«{w}» on the summit");
    }

    // Its words are the parameters'.
    for (k, v) in [("gain", 7.0), ("ceiling", -1.0), ("target", -14.0)] {
        r.set(k, v);
    }
    r.frames(2);
    // A well paints its number and its unit apart.
    assert!(r.has("+7.0") && r.has("dB"), "the drive's well");
    assert!(r.has("−1.0"), "the ceiling's well");
    assert!(r.has("Ceiling −1.0 dB"), "the ceiling in the legend");
    assert!(
        r.has("Streaming −14") && r.has("−14.0") && r.has("LUFS"),
        "the target"
    );
    r.set("target", -12.0);
    r.frames(2);
    assert!(r.has("Custom −12.0"), "a target of no delivery");
    r.app.undo();
    r.frames(2);
    assert!(r.has("Streaming −14"));

    // The encoders and the wells: each dragged, one undo step each.
    let h = r.hits();
    for (rect, key) in [
        (h.drive, "gain"),
        (h.ceiling, "ceiling"),
        (h.look, "look"),
        (h.lim_att, "lim_att"),
        (h.lim_rel, "lim_rel"),
        (h.link_t, "link_t"),
        (h.link_r, "link_r"),
        (h.clip, "clip"),
        (h.knee, "all.knee"),
        (h.att, "all.att"),
        (h.rel, "all.rel"),
        (h.gain, "all.gain"),
        (h.wells[0], "all.thr"),
        (h.wells[1], "all.ratio"),
        (h.wells[2], "all.range"),
        (h.wells[3], "all.thr_lo"),
        (h.wells[4], "all.ratio_lo"),
        (h.wells[5], "all.range_lo"),
        (h.splits[0], "x1"),
        (h.splits[1], "x2"),
        (h.target, "target"),
    ] {
        r.nudge(rect, key);
    }
    let mut seen = r.controls();

    // The keys: each sets its parameter, one undo step each.
    let h = r.hits();
    r.press(h.style[2], "style", 2.0);
    r.press(h.count[1], "bands", 2.0);
    r.press(h.slope[3], "slope", 48.0);
    r.press(h.monitor[2], "monitor", 2.0);
    r.press(h.delta, "delta", 1.0);
    r.press(h.tp, "tp", 0.0);
    r.press(h.dc, "dc", 1.0);
    r.press(h.place[1], "all.place", 1.0);
    r.press(h.on[3], "all.on", 0.0);
    r.press(h.on[0], "lo.on", 0.0);
    r.press(h.solo[1], "mid.solo", 1.0);
    // The full band has no solo: its S says why and does nothing.
    let solo_full = r.hits().solo[3];
    r.click(solo_full.center());
    assert!(r.app.project().effect(r.strip, r.fx).is_some());

    // Delta on: the display says what you hear.
    r.set("delta", 1.0);
    r.frames(2);
    assert!(r.has("You hear only what Culmen changes"), "Δ's badge");
    r.set("delta", 0.0);

    // The menus: the crossovers' way, dither, noise shaping, the delivery.
    let h = r.hits();
    r.pick(h.xmode, "Linear phase");
    assert_eq!(r.get("xmode"), 2.0);
    r.app.undo();
    assert_eq!(r.get("xmode"), 0.0, "one step");
    r.frames(1);
    r.pick(h.dither, "16 bit");
    assert_eq!(r.get("dither"), 5.0);
    r.pick(h.shape, "Optimized");
    assert_eq!(r.get("shape"), 2.0);
    r.pick(h.target_menu, "Apple −16");
    assert_eq!((r.get("target"), r.get("ceiling")), (-16.0, -1.0));
    r.app.undo();
    assert_eq!(r.get("target"), -14.0, "the delivery is one step");
    r.frames(1);

    // A module chosen: the editor below is that band's.
    let low = r.hits().modules[0];
    r.click(low.center());
    assert_eq!(r.now().band, 0, "the low band shown");
    assert_eq!(r.app.fx.maximizer.selected, 0);
    let well = r.hits().wells[0];
    r.nudge(well, "lo.thr");
    seen.extend(r.controls());
    // With one band, the low band is not in use: the full band is shown.
    r.set("bands", 1.0);
    r.frames(2);
    assert_eq!(r.now().band, 3, "the full band when the low is not in use");
    assert!(r.has("Not in use"));
    assert_eq!(r.hits().splits[0], Rect::NOTHING, "no split with one band");
    r.set("bands", 3.0);
    let full = r.hits().modules[3];
    r.click(full.center());
    assert_eq!(r.now().band, 3);

    // The ceiling dragged on the gain over time.
    r.set("ceiling", -6.0);
    r.frames(2);
    let plot = r.hits().history;
    // −6 dB is a quarter of the way down the 24 dB plot.
    let at = Pos2::new(plot.center().x, plot.top() + plot.height() * 0.25);
    r.drag(at, Vec2::new(0.0, plot.height() * 0.25));
    assert!(
        (r.get("ceiling") + 12.0).abs() < 0.3,
        "the ceiling dragged to −12: {}",
        r.get("ceiling")
    );
    r.app.undo();
    assert_eq!(r.get("ceiling"), -6.0, "one step");
    r.set("ceiling", -1.0);
    r.frames(2);

    // The selected band's threshold dragged along its curve, its range by its dashed line.
    r.set("all.thr", -24.0);
    r.set("all.ratio", 2.0);
    r.frames(2);
    let plot = r.hits().plot;
    let x_of = |db: f32| plot.left() + (db + 60.0) / 60.0 * plot.width();
    let y_of = |db: f32| plot.bottom() - (db + 60.0) / 60.0 * plot.height();
    r.drag(
        Pos2::new(x_of(-24.0), y_of(-24.0)),
        Vec2::new(x_of(-12.0) - x_of(-24.0), 0.0),
    );
    assert!(
        (r.get("all.thr") + 12.0).abs() < 1.0,
        "the threshold dragged to −12: {}",
        r.get("all.thr")
    );
    r.app.undo();
    assert_eq!(r.get("all.thr"), -24.0);
    r.set("all.ratio", 1.0);
    r.frames(2);
    // The upper range's line, out = in − 12, at in = −10: drag it down 6 dB.
    let at = Pos2::new(x_of(-10.0), y_of(-22.0));
    let by = y_of(-28.0) - y_of(-22.0);
    r.drag(at, Vec2::new(0.0, by));
    assert!(
        (r.get("all.range") - 18.0).abs() < 1.0,
        "the range dragged to 18: {}",
        r.get("all.range")
    );
    r.app.undo();
    assert_eq!(r.get("all.range"), 12.0);

    // Learn drive listens (lit, «Stop»), a second click stops it; Reset starts over.
    let learn = r.hits().learn;
    r.click(learn.center());
    assert!(r.app.fx.maximizer.learn.is_some(), "learning");
    assert!(r.has("Stop"));
    r.click(learn.center());
    assert!(r.app.fx.maximizer.learn.is_none(), "stopped");
    let reset = r.hits().reset;
    r.click(reset.center());
    assert!(r.app.fx.maximizer.integrated().is_none());

    for name in [
        "Drive",
        "Ceiling",
        "Lookahead",
        "Attack",
        "Release",
        "Link transients",
        "Link release",
        "Clipper",
        "Knee",
        "Band gain",
        "Threshold",
        "Ratio",
        "Range",
        "Lower threshold",
        "Lower ratio",
        "Lower range",
        "Low split",
        "High split",
        "Target",
        "Character",
        "Hear",
        "Delta",
        "True peak",
        "DC filter",
        "Bands",
        "Crossovers",
        "Slope",
        "Dither",
        "Noise shaping",
        "Stereo",
        "On",
        "Solo",
    ] {
        assert!(seen.contains(name), "{name} on the summit: {seen:?}");
    }

    // Classic from the ⋯ menu: the cards of before, every one of their controls on the
    // summit.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("culmen"));
    assert!(!r.has("Not measured yet"), "the cards, not the summit");
    // Classic's two segmented rows are named by their help line (`fx.max.bands_tip`,
    // `fx.max.xmode_tip`); the summit names them by their parameters.
    let named = |n: String| {
        if n == cantus_ui::i18n::t("fx.max.bands_tip") {
            "Bands".to_string()
        } else if n == cantus_ui::i18n::t("fx.max.xmode_tip") {
            "Crossovers".to_string()
        } else {
            n
        }
    };
    let classic: BTreeSet<String> = r.controls().into_iter().map(named).collect();
    r.click(r.app.fx.maximizer.chrome.more_button.unwrap().center());
    r.frames(1);
    r.click(Pos2::new(5.0, 5.0));
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the summit: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    assert_eq!(
        r.app.settings.unit_views.get("culmen").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"culmen\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("culmen"), "kept across starts");
    assert!(!again.has("Not measured yet"));
    again.choose("The summit");
    again.frames(2);
    assert!(!face::classic("culmen"));
    assert!(again.has("Not measured yet"), "the summit again");

    // With faces off: the cards, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has("Not measured yet"));
    let more = again
        .app
        .fx
        .maximizer
        .chrome
        .more_button
        .expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The summit").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// Through the real engine: a band's first part, Culmen on its strip. The gain over time
/// draws the unit's telemetry columns, the loudness is measured from their energies, the
/// band levels are the unit's; stopped, it holds and the face rests.
#[test]
fn the_summit_reads_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("culmen", "summit");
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
    r.set("gain", 9.0);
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
    for i in 0..60 {
        let out = heard(&mut proc, 6);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (60 - 1 - i) * 6 * 512 < 96_000 {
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
    assert!(now.columns > 100, "the glass drew the columns: {now:?}");
    assert_eq!(
        now.last,
        *r.app.fx.maximizer.history.back().unwrap(),
        "the newest column drawn is the telemetry's"
    );
    assert!(now.heard, "the band levels came");
    let tel = r.app.fx_telemetry_of(r.fx, EffectKind::Maximizer);
    let level = tel[cantus_dsp::culmen::telemetry::LEVELS + 3];
    assert!(
        now.levels[3] > -60.0 && now.levels[3] == level,
        "the full band's level is the unit's: {:?} vs {level}",
        now.levels
    );
    assert!(
        r.app.fx.maximizer.history.iter().any(|c| c.limit_db > 0.1),
        "9 dB of drive: the brickwall works"
    );
    let i = r.app.fx.maximizer.integrated().expect("measured");
    let words = format!("{:.1}", i).replace('-', "\u{2212}");
    assert!(r.has(&words), "the integrated reading {words}");
    assert!(!r.has("Not measured yet"));
    assert!(
        r.app.fx.maximizer.summit.live(),
        "playing: the face wants frames"
    );

    // Stopped: the tails die while the blocks still run; past the tail the glass holds and
    // the face rests.
    r.app.toggle_play();
    // Four blocks a frame: every column reaches the editor (its ring holds six).
    for _ in 0..200 {
        heard(&mut proc, 4);
        r.frames(1);
    }
    r.frames(6);
    let held = r.now();
    assert!(held.held_back > 0, "the silence held back: {held:?}");
    for _ in 0..4 {
        heard(&mut proc, 30);
        r.frames(1);
    }
    r.frames(6);
    assert_eq!(r.now().columns, held.columns, "the glass holds (ADR 0106)");
    assert_eq!(r.now().last, held.last);
    assert!(
        !r.app.fx.maximizer.summit.live(),
        "at rest, the face asks for no frame"
    );
}
