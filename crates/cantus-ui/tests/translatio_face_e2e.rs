//! Translatio's receiver end to end (round 51's second batch, ADR 0190's way), on the boot
//! path: an app made by `CantusApp::assemble`, Translatio inserted on a strip and its editor
//! opened as a user opens it, drawn by the app's own frame:
//!
//! - the receiver is the face with nothing chosen, and every control of the editor is on
//!   it — the shift (its knob and its dial), the three sidebands, the feedback, the LFO's
//!   swing, rate (or note value), clock and six shapes, the mix and the output — each change
//!   undone in one step; its words are the parameters' («+173», «LFO swing ±40 Hz»);
//! - the screen's partials are the ones the analyser's pairs carry, to within a hertz, each
//!   moved by the shift, the feedback's next turn at twice it, the hollow marks on the new
//!   fundamental's harmonics; with no new pairs it is not remade (ADR 0106);
//! - through the real engine, the shift the screen draws is the set one swung by the LFO
//!   where the telemetry has it; when the sound stops it holds, and the rejection printed
//!   is the unit's;
//! - *Classic* in the ⋯ menu brings the cards of before with the same controls, kept in
//!   `settings.json` and worn by the next start; *The receiver* brings it back; with *Units
//!   wear their own faces* off the menu offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::translatio::rack::Hits;
use cantus_ui::views::fx::translatio::screen;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1600.0, 1000.0);
/// The dial's printed ends: only the receiver has them.
const DIAL_UP: &str = "Up \u{2192}";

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
    /// The app as it starts, Translatio added to a track and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, the unit on its first track's strip, its
    /// editor open; the engine's processor to play it.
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
        app.add_effect(strip, EffectKind::FreqShift);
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

    fn set(&mut self, key: &str, value: f32) {
        let (strip, effect) = (self.strip, self.fx);
        self.app.exec(Command::SetEffectParam {
            strip,
            effect,
            key: key.into(),
            value,
        });
    }

    fn has(&self, text: &str) -> bool {
        self.words.iter().any(|(t, _)| t.eq_ignore_ascii_case(text))
    }

    fn word(&self, text: &str) -> Option<Rect> {
        self.words.iter().find(|(t, _)| t == text).map(|(_, r)| *r)
    }

    fn hits(&self) -> Hits {
        self.app.fx.translatio.rack.hits
    }

    /// Where the dial puts `hz`, on screen (its scale runs 22 board points in from each
    /// end of its 736-point glass, −2 k … +2 k Hz).
    fn dial_at(&self, hz: f32) -> Pos2 {
        let d = self.hits().dial;
        let k = d.width() / 736.0;
        let x = d.left() + (22.0 + 692.0 * (hz + 2_000.0) / 4_000.0) * k;
        Pos2::new(x, d.center().y)
    }

    /// A knob moved by a drag (up, or down when up moves nothing), then undone.
    fn nudge(&mut self, rect: Rect, key: &str) {
        let before = self.get(key);
        self.drag(rect.center(), Vec2::new(0.0, -70.0));
        if self.get(key) == before {
            self.drag(rect.center(), Vec2::new(0.0, 70.0));
        }
        assert_ne!(self.get(key), before, "{key} dragged");
        self.app.undo();
        assert_eq!(self.get(key), before, "{key} undone in one step");
        self.frames(1);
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
            .collect()
    }

    /// Open the ⋯ menu and choose the row that says `row`.
    fn choose(&mut self, row: &str) {
        let more = self
            .app
            .fx
            .translatio
            .chrome
            .more_button
            .expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }

    /// A tone of `parts` (Hz, amplitude) as the analyser's pairs, the way the app pumps
    /// them from the engine (`pump_analyser`; the manual engine of a test has none).
    fn feed(&mut self, parts: &[(f64, f64)]) {
        let sr = 48_000.0f64;
        let mut pairs = Vec::with_capacity(2 * 16_384);
        for i in 0..16_384 {
            let t = i as f64 / sr;
            let tau = std::f64::consts::TAU;
            let v: f64 = parts
                .iter()
                .map(|&(f, a)| a * cantus_dsp::math::sin((tau * f * t) % tau))
                .sum();
            pairs.push(v as f32);
            pairs.push(0.0);
        }
        self.app.fx.feed(&pairs);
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
fn the_receiver_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(
        !face::classic("translatio"),
        "the receiver with nothing chosen"
    );
    assert!(r.has(DIAL_UP), "the receiver is shown");
    assert!(r.has("Clock") && r.has("Sideband rejection"), "its words");

    // Its words are the parameters'.
    for (k, v) in [
        ("shift", 173.0),
        ("lfo", 40.0),
        ("fb", 0.4),
        ("mix", 0.8),
        ("side", 2.0),
    ] {
        r.set(k, v);
    }
    r.frames(2);
    assert!(r.has("+173"), "the shift's readout");
    assert!(r.has("LFO swing \u{b1}40 Hz"), "the swing's note");
    assert!(
        r.has("40") && r.has("80"),
        "feedback and mix in their wells"
    );
    r.set("lfo", 0.0);
    r.frames(2);
    assert!(r.has("No LFO swing"), "no swing, the note says so");

    // The dial: a click puts the needle where it lands, a drag tunes along it; one undo
    // each.
    let before = r.get("shift");
    let at = r.dial_at(500.0);
    r.click(at);
    assert!((r.get("shift") - 500.0).abs() <= 6.0, "{}", r.get("shift"));
    r.app.undo();
    assert_eq!(r.get("shift"), before, "the click undone in one step");
    let (a, z) = (r.dial_at(0.0), r.dial_at(-1_000.0));
    r.drag(a, z - a);
    assert!(
        (r.get("shift") + 1_000.0).abs() <= 6.0,
        "dragged to −1 k: {}",
        r.get("shift")
    );
    r.app.undo();
    assert_eq!(r.get("shift"), before, "the drag undone in one step");
    r.frames(1);

    // The swing first: the LFO's group is greyed while it moves nothing.
    let swing = r.hits().swing;
    r.drag(swing.center(), Vec2::new(0.0, -60.0));
    assert!(r.get("lfo") > 0.0, "the swing dragged up");

    // The three sidebands, each by its key, one undo each.
    for side in [0usize, 1, 2] {
        let before = r.get("side");
        r.click(r.hits().sides[side].center());
        assert_eq!(r.get("side"), side as f32, "side {side}");
        if before != side as f32 {
            r.app.undo();
            assert_eq!(r.get("side"), before, "one step");
            r.app.redo();
        }
        r.frames(1);
    }
    // The six shapes, each chosen by its key.
    for i in [1usize, 2, 3, 4, 5, 0] {
        r.click(r.hits().shapes[i].center());
        assert_eq!(r.get("shape"), i as f32, "shape {i}");
    }
    // The clock: Sync, the note value; Free, the rate.
    r.click(r.hits().clock[1].center());
    assert_eq!(r.get("sync"), 1.0);
    let rate = r.hits().rate;
    r.nudge(rate, "div");
    let receiver = r.controls();
    r.click(r.hits().clock[0].center());
    assert_eq!(r.get("sync"), 0.0);
    let rate = r.hits().rate;
    r.nudge(rate, "rate");
    let h = r.hits();
    for (rect, key) in [
        (h.shift, "shift"),
        (h.fb, "fb"),
        (h.swing, "lfo"),
        (h.mix, "mix"),
        (h.out, "out"),
    ] {
        r.nudge(rect, key);
    }
    for name in [
        "Shift",
        "Sideband",
        "Feedback",
        "Sync",
        "Note value",
        "Shape",
        "LFO swing",
        "Mix",
        "Output",
    ] {
        assert!(
            receiver.contains(name),
            "{name} on the receiver: {receiver:?}"
        );
    }

    // Classic from the ⋯ menu: the cards of before, the same controls, kept.
    r.click(r.hits().clock[1].center());
    let receiver = r.controls();
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("translatio"));
    assert!(!r.has(DIAL_UP), "the cards, not the receiver");
    assert_eq!(
        r.controls(),
        receiver,
        "Classic's controls are the receiver's"
    );
    assert_eq!(
        r.app
            .settings
            .unit_views
            .get("translatio")
            .map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"translatio\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("translatio"), "kept across starts");
    assert!(!again.has(DIAL_UP));
    again.choose("The receiver");
    again.frames(2);
    assert!(!face::classic("translatio"));
    assert!(again.has(DIAL_UP), "the receiver again");

    // With faces off: the cards, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has(DIAL_UP));
    let more = again
        .app
        .fx
        .translatio
        .chrome
        .more_button
        .expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The receiver").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// The screen's partials are the ones the analyser is fed (here a known tone), to within a
/// hertz; each moves by the shift, the feedback's next turn by twice it, and the hollow
/// marks stand on the new fundamental's harmonics. No new pairs, no new picture.
#[test]
fn the_screen_moves_the_partials_it_is_fed() {
    use cantus_dsp::translatio::Side;
    let mut r = Rig::new();
    for (k, v) in [
        ("shift", 120.0),
        ("side", 0.0),
        ("fb", 0.5),
        ("lfo", 0.0),
        ("mix", 1.0),
    ] {
        r.set(k, v);
    }
    r.feed(&[(300.0, 0.4), (870.0, 0.2)]);
    r.frames(2);
    let made = r.app.fx.translatio.rack.scope.made;
    r.frames(5);
    assert_eq!(
        r.app.fx.translatio.rack.scope.made, made,
        "no new pairs, no new picture (ADR 0106)"
    );
    let parts = r.app.fx.translatio.rack.scope.partials().to_vec();
    assert_eq!(parts.len(), 2, "two partials: {parts:?}");
    assert!((parts[0].0 - 300.0).abs() < 1.0, "{parts:?}");
    assert!((parts[1].0 - 870.0).abs() < 1.0, "{parts:?}");
    assert_eq!(
        r.app.fx.translatio.rack.shift_now, 120.0,
        "at rest, the set shift"
    );

    // Up: each by +120 Hz; the next turn by +240 Hz at the feedback's level.
    let mut mv = [screen::Move::default(); screen::MAX_MOVES];
    let n = screen::moves(&parts, 120.0, Side::Up, 1.0, 1.0, &mut mv);
    let to: Vec<f32> = mv[..n].iter().map(|q| q.to.round()).collect();
    assert!(
        to.iter()
            .zip([420.0, 990.0])
            .all(|(a, b)| (a - b).abs() <= 1.0),
        "{to:?}"
    );
    let n = screen::moves(&parts, 120.0, Side::Up, 2.0, 0.5, &mut mv);
    assert!((mv[0].to - 540.0).abs() <= 1.0 && (mv[0].amp - 0.2).abs() < 0.02);
    assert!((mv[1].to - 1_110.0).abs() <= 1.0, "{:?}", &mv[..n]);
    // The new fundamental's harmonics: 420, 840, 1 260 … — the 990 Hz partial misses.
    let f0 = screen::fundamental(&parts, 120.0, Side::Up).unwrap();
    assert!((f0 - 420.0).abs() <= 1.0);
    let mut mk = [0.0f32; screen::MAX_MARKS];
    let end = screen::axis_end(&parts, 120.0, 0.0, 48_000.0);
    assert_eq!(end, 2_000.0, "870 + 240 Hz on a 2 kHz axis");
    let nm = screen::marks(f0, end, &mut mk);
    assert_eq!(nm, 4, "{:?}", &mk[..nm]);
    // The words: the legend's, the chip's, the caption's.
    assert!(
        r.has("Where 420 Hz's harmonics would be"),
        "the marks' legend"
    );
    assert!(r.has("Feedback, next turn"), "the feedback's legend");
    assert!(r.has("+120"), "the chip on the first arrow");
    assert!(r.has("Each partial moves the same 120 Hz: no longer harmonic"));
    assert!(
        r.has("0.5\u{a0}k") && r.has("2\u{a0}kHz"),
        "the axis in kilohertz"
    );

    // Down: the chip says the way they went; Both: the two channels in the legend.
    r.set("side", 1.0);
    r.frames(2);
    assert!(r.has("\u{2212}120") && r.has("Down"), "down by 120 Hz");
    assert!(r.has("Where 180 Hz's harmonics would be"), "300 − 120");
    r.set("side", 2.0);
    r.frames(2);
    assert!(r.has("Left \u{b7} up") && r.has("Right \u{b7} down"));
    // No feedback: no next turn in the legend.
    r.set("fb", 0.0);
    r.frames(2);
    assert!(!r.has("Feedback, next turn"));
    // Mix at 0: the caption says the sound passes.
    r.set("mix", 0.0);
    r.frames(2);
    assert!(r.has("Mix is 0 %: the sound passes untouched"));
}

/// Through the real engine: a band's first part, Translatio on its strip. The shift the
/// screen draws is the set one swung by the LFO where the telemetry has it; stopped, it
/// holds; a turn of the knob at rest moves it; the rejection is the unit's.
#[test]
fn the_screen_follows_the_shift_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("translatio", "receiver");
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
    for (k, v) in [
        ("shift", 173.0),
        ("mix", 0.8),
        ("lfo", 40.0),
        ("rate", 3.0),
        ("sync", 0.0),
    ] {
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
    let mut seen = Vec::new();
    for i in 0..40 {
        let out = heard(&mut proc, 4);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (40 - 1 - i) * 4 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
        seen.push(r.app.fx.translatio.rack.shift_now);
    }
    assert!(loud > 1e-3, "the part plays");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    assert!(
        seen.iter().all(|s| (s - 173.0).abs() <= 40.01),
        "within the swing: {seen:?}"
    );
    let distinct = seen.iter().filter(|s| (**s - seen[0]).abs() > 1.0).count();
    assert!(distinct > 0, "the LFO swings the drawn shift: {seen:?}");
    let rack = &r.app.fx.translatio.rack;
    // The screen from the engine's own analyser ring: the music's partials, measured.
    assert!(
        !rack.scope.partials().is_empty(),
        "the music's partials measured from the engine's ring"
    );
    assert!(
        rack.rejection > 60.0,
        "the unit's rejection: {}",
        rack.rejection
    );
    assert!(r.has(&format!("{:.0}\u{a0}dB", rack.rejection)));

    // Stopped: no new telemetry — the drawn shift holds.
    r.app.toggle_play();
    for _ in 0..10 {
        heard(&mut proc, 8);
        r.frames(1);
    }
    let held = r.app.fx.translatio.rack.shift_now;
    r.frames(10);
    assert_eq!(r.app.fx.translatio.rack.shift_now, held, "it holds");
    // A turn of the knob at rest moves the picture by as much.
    r.set("shift", 300.0);
    r.frames(2);
    let moved = r.app.fx.translatio.rack.shift_now;
    assert!(
        (moved - held - 127.0).abs() < 0.01,
        "{held} → {moved}: the set shift's change"
    );
}
