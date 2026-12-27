//! Multiplex's curtains end to end (round 51's fourth batch, ADR 0190's way), on the boot
//! path: an app made by `CantusApp::assemble`, Multiplex inserted on a strip and its editor
//! opened as a user opens it, drawn by the app's own frame:
//!
//! - the curtains are the face with nothing chosen, and every control of the editor of
//!   before is on them — the mode, the slope, what to hear and the key's menu; the band's
//!   on, solo, mute, place, key and free key, Remove band; its thresholds, ratios and
//!   ranges (above and below), the key's range, knee, attack, release, lookahead and gain;
//!   the output — each change undone in one step; on the glass a threshold, a gain dot and
//!   a crossover dragged, a double-click splits a band, a right-click opens its menu; the
//!   transfer's point dragged; its words are the parameters';
//! - through the real engine, the gains over the columns, the level bars and the hold
//!   lines are the unit's telemetry; when the sound stops the face holds and asks for no
//!   frame (ADR 0106);
//! - *Classic* in the ⋯ menu brings the display and cards of before, kept in
//!   `settings.json` and worn by the next start; *The curtains* bring them back; with *Units
//!   wear their own faces* off the menu offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::multiband as mb;
use cantus_ui::views::fx::multiband::curtains::{Hits, Now};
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
    /// The app as it starts, Multiplex added to a track with the demo's four bands (band 3
    /// picked) and its editor open.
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
        app.add_effect(strip, EffectKind::Multiband);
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
        mb::demo_setup(&mut r.app, strip, fx);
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

    fn click_with(&mut self, p: Pos2, button: PointerButton) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Self::button(p, true, button)]);
        self.frame(vec![Self::button(p, false, button)]);
        self.frames(2);
    }

    fn click(&mut self, p: Pos2) {
        self.click_with(p, PointerButton::Primary);
    }

    fn double_click(&mut self, p: Pos2) {
        // A second's pause first: egui counts a click as a third (and no double-click) when
        // the click before the last came under 0.6 s ago, wherever it was.
        self.t += 1.0;
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerMoved(p)]);
        for _ in 0..2 {
            self.frame(vec![Self::button(p, true, PointerButton::Primary)]);
            self.frame(vec![Self::button(p, false, PointerButton::Primary)]);
        }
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

    /// Each word of `text` painted (a mono reading is set a word at a time).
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
        self.app.fx.multiband.face.hits
    }

    fn now(&self) -> Now {
        self.app.fx.multiband.face.now
    }

    /// The screen point of the board point `(x, y)` (the glass is 860 board points wide
    /// from x 56, its top at y 102).
    fn at(&self, x: f32, y: f32) -> Pos2 {
        let g = self.hits().glass;
        let k = g.width() / 860.0;
        Pos2::new(g.left() + (x - 56.0) * k, g.top() + (y - 102.0) * k)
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
        let more = self.app.fx.multiband.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }
}

/// The glass's board x of `hz`.
fn fx(hz: f32) -> f32 {
    56.0 + 860.0 * (hz / 20.0).ln() / 1000f32.ln()
}

/// The level region's board y of a level, dBFS.
fn ylev(db: f32) -> f32 {
    206.0 - db * (334.0 - 206.0) / 66.0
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
fn the_curtains_hold_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(
        !face::classic("multiplex"),
        "the curtains with nothing chosen"
    );
    assert_eq!(
        r.now().band,
        Some(2),
        "band 3 picked, as the demo leaves it"
    );
    for w in [
        "Band 3",
        "Above",
        "Below",
        "Key",
        "Response",
        "Transfer",
        "curtain: gain now",
        "deepest, last 2 s",
        "own gain",
        "4 of 8 bands",
        "No sidechain",
        "dBFS",
        "Remove band",
        "Free key",
        "Solo",
        "Mute",
    ] {
        assert!(r.has(w), "«{w}» on the curtains");
    }
    // The crossovers' frequencies in their wells (each word set apart, a mono space
    // between them).
    for w in ["150 Hz", "2.6 kHz", "9.0 kHz"] {
        assert!(r.has_words(w), "«{w}» under the glass");
    }

    // Its words are the parameters'.
    r.set("b2.thr", -30.0);
    r.set("b2.ratio", 5.0);
    r.frames(2);
    assert!(r.has("\u{2212}30.0") && r.has("5.0"), "the heroes' wells");
    assert!(
        r.has("\u{2212}30 \u{b7} 5.0:1"),
        "the reading at the column's top"
    );
    assert!(
        r.has("5.0:1") && r.has("1.0:1"),
        "the transfer's two ratios"
    );
    assert!(r.has("\u{2013}"), "the band's span");
    r.app.undo();
    r.app.undo();
    r.frames(2);

    // Every ring and the output: each dragged, one undo step each.
    let h = r.hits();
    for (i, field) in mb::curtains::CELL_FIELDS.iter().enumerate() {
        r.nudge(h.cells[i], &format!("b2.{field}"));
    }
    r.nudge(h.out, "out");
    let mut seen = r.controls();

    // The keys: each sets its parameter, one undo step each.
    let h = r.hits();
    r.press(h.mode[1], "mode", 1.0);
    r.press(h.slope[3], "slope", 48.0);
    r.press(h.listen[1], "listen", 1.0);
    r.press(h.place[2], "b2.place", 2.0);
    r.press(h.on, "b2.on", 0.0);
    r.press(h.solo, "b2.solo", 1.0);
    r.press(h.mute, "b2.mute", 1.0);
    r.press(h.free, "b2.key_free", 0.0);
    // Sidechain with no key chosen says how, and changes nothing.
    r.click(h.keyed[1].center());
    assert_eq!(r.get("b2.key"), 0.0, "no key to listen to");
    // Band 4 picked by its number over its column: the card is its.
    r.click(h.badges[3].center());
    assert_eq!(r.now().band, Some(3));
    assert!(r.has("Band 4"));
    seen.extend(r.controls());
    r.click(r.hits().badges[2].center());
    assert_eq!(r.now().band, Some(2));

    // Remove band, one step.
    let remove = r.hits().remove;
    r.click(remove.center());
    assert_eq!(r.get("b2.used"), 0.0, "band 3 removed");
    r.app.undo();
    assert_eq!(r.get("b2.used"), 1.0, "one step");
    r.app.fx.multiband.selected = Some(2);
    r.frames(2);

    // On the glass: band 2's threshold dragged down to −40 dBFS.
    let from = r.at(fx(600.0), ylev(-22.0));
    let to = r.at(fx(600.0), ylev(-40.0));
    r.drag(from, to - from);
    let thr = r.get("b1.thr");
    assert!((thr + 40.0).abs() < 1.5, "the threshold went to {thr}");
    assert_eq!(
        r.app.fx.multiband.selected,
        Some(1),
        "the band dragged is picked"
    );
    r.app.undo();
    assert_eq!(r.get("b1.thr"), -22.0, "one step");
    // Its own gain's dot dragged up 4 dB (4 board points a dB).
    let dot = r.hits().dots[1].center();
    let k = r.hits().glass.width() / 860.0;
    r.drag(dot, Vec2::new(0.0, -16.0 * k));
    let g = r.get("b1.gain");
    assert!((g - 5.5).abs() < 0.6, "the gain went from 1.5 to {g}");
    r.app.undo();
    assert_eq!(r.get("b1.gain"), 1.5);
    // The crossover at 150 Hz dragged by its handle to 300 Hz.
    let chip = r.hits().xovers[1].center();
    r.drag(chip, Vec2::new((fx(300.0) - fx(150.0)) * k, 0.0));
    let from = r.get("b1.from");
    assert!((from - 300.0).abs() < 25.0, "the crossover went to {from}");
    r.app.undo();
    assert_eq!(r.get("b1.from"), 150.0);
    // The transfer's filled point (band 3's threshold, −34) dragged 12 dB right.
    r.app.fx.multiband.selected = Some(2);
    r.frames(2);
    let bx = |d: f32| 216.0 + (d + 72.0) / 72.0 * 164.0;
    let by = |o: f32| 573.0 - (o + 72.0) / 72.0 * 164.0;
    let p = r.at(bx(-34.0), by(-34.0));
    r.drag(p, Vec2::new((bx(-22.0) - bx(-34.0)) * k, 0.0));
    let thr = r.get("b2.thr");
    assert!(
        (thr + 22.0).abs() < 1.5,
        "the transfer's threshold went to {thr}"
    );
    r.app.undo();
    assert_eq!(r.get("b2.thr"), -34.0);

    // A double-click on the spectrum, clear of every line, splits the band under it.
    r.app.fx.multiband.selected = Some(2);
    r.frames(1);
    r.double_click(r.at(fx(700.0), ylev(-50.0)));
    let set = cantus_engine::fx::multiband::settings(
        &r.app.project().effect(r.strip, r.fx).unwrap().spec,
    );
    let lay = cantus_dsp::multiplex::Layout::of(&set.bands);
    assert_eq!(lay.n, 5, "the double-click made a band");
    r.app.undo();
    r.frames(1);
    // A right-click opens the band's menu.
    r.click_with(r.at(fx(600.0), ylev(-50.0)), PointerButton::Secondary);
    assert!(r.word("Bypass band").is_some(), "the band's menu");
    r.click(Pos2::new(5.0, 5.0));
    r.frames(2);

    for name in [
        "Mode",
        "Slope",
        "Hear",
        "Output",
        "On",
        "Solo",
        "Mute",
        "Stereo",
        "Key",
        "Free key range",
        "Threshold",
        "Ratio",
        "Range",
        "Low threshold",
        "Low ratio",
        "Low range",
        "Key from",
        "Key to",
        "Knee",
        "Attack",
        "Release",
        "Lookahead",
        "Gain",
    ] {
        assert!(seen.contains(name), "{name} on the curtains: {seen:?}");
    }

    // Classic from the ⋯ menu: the display and cards of before, every one of their
    // controls on the curtains.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("multiplex"));
    assert!(!r.has("curtain: gain now"), "the cards, not the curtains");
    let classic = r.controls();
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the curtains: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    assert_eq!(
        r.app
            .settings
            .unit_views
            .get("multiplex")
            .map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"multiplex\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("multiplex"), "kept across starts");
    assert!(!again.has("curtain: gain now"));
    again.choose("The curtains");
    again.frames(2);
    assert!(!face::classic("multiplex"));
    assert!(again.has("curtain: gain now"), "the curtains again");

    // With faces off: the cards, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has("curtain: gain now"));
    let more = again
        .app
        .fx
        .multiband
        .chrome
        .more_button
        .expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The curtains").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// Through the real engine: a band's first part, Multiplex on its strip with the demo's
/// four bands. The gains over the columns, the level bars and the hold lines are the
/// unit's telemetry; stopped, the face holds and rests.
#[test]
fn the_curtains_read_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("multiplex", "curtains");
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
    let mut deepest = [0.0f32; 8];
    for i in 0..60 {
        let out = heard(&mut proc, 6);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (60 - 1 - i) * 6 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
        let now = r.now();
        for (d, g) in deepest.iter_mut().zip(now.gains) {
            if g.abs() > d.abs() {
                *d = g;
            }
        }
    }
    assert!(loud > 1e-3, "the part plays");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    let tel = r.app.fx_telemetry_of(r.fx, EffectKind::Multiband);
    let now = r.now();
    for b in 0..4 {
        assert_eq!(
            now.gains[b], tel[b],
            "band {b}'s gain over its column is the unit's"
        );
        assert_eq!(
            now.levels[b],
            tel[8 + b],
            "band {b}'s level bar is the unit's"
        );
    }
    assert!(
        now.levels[..4].iter().any(|l| *l > -60.0),
        "the bands hear the part: {:?}",
        now.levels
    );
    assert!(
        deepest[..3].iter().any(|g| *g < -0.1),
        "a band takes something: {deepest:?}"
    );
    // The hold line: a band's own gain and the deepest it went lately, never shallower
    // than now.
    let set = cantus_engine::fx::multiband::settings(
        &r.app.project().effect(r.strip, r.fx).unwrap().spec,
    );
    for b in 0..4 {
        let own = set.bands[b].gain_db;
        assert!(
            (now.holds[b] - own).abs() + 1e-4 >= now.gains[b].abs(),
            "band {b}: hold {} under now {}",
            now.holds[b],
            now.gains[b]
        );
    }
    // The header reads band 1's gain now.
    let g = tel[0];
    let text = if g > -0.05 {
        format!("+{:.1}", g.max(0.0))
    } else {
        format!("\u{2212}{:.1}", -g)
    };
    assert!(r.has(&text), "band 1's {text} over its column");
    assert!(r.now().peaks[0] > -60.0, "the in meter reads");
    assert!(
        r.app.fx.multiband.face.live(),
        "playing: the face wants frames"
    );

    // Stopped: the tails die while the blocks still run; then the face holds and rests.
    r.app.toggle_play();
    for _ in 0..160 {
        heard(&mut proc, 4);
        r.frames(1);
    }
    let held = r.now();
    for _ in 0..4 {
        heard(&mut proc, 30);
        r.frames(1);
    }
    assert_eq!(r.now(), held, "the glass holds (ADR 0106)");
    assert!(
        !r.app.fx.multiband.face.live(),
        "at rest, the face asks for no frame"
    );
}
