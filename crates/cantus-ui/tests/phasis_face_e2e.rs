//! Phasis's sweep map end to end (round 51's second batch, ADR 0190's way), on the boot
//! path: an app made by `CantusApp::assemble`, Phasis inserted on a strip and its editor
//! opened as a user opens it, drawn by the app's own frame:
//!
//! - the sweep map is the face with nothing chosen, and every control of the editor is on
//!   it — the rate (or note value), its clock, the six shapes, the edge, the stereo phase,
//!   the stages, Low and High (their knobs and their bound lines on the glass), the circuit,
//!   the intensity, the feedback, the mix and the output — each change undone in one step;
//!   its words are the parameters' («Right: 90° ahead», «0.30 Hz · 2 cycles shown», the
//!   bound tags, «2 notches») and the notches now are the DSP's law's;
//! - through the real engine, the playhead and the response now are the unit's telemetry
//!   (the classic's and the lamp vibe's): where the left lanes cross the playhead are the
//!   response's notches; when the sound stops they hold (ADR 0192);
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn by
//!   the next start; *The sweep map* brings it back; with *Units wear their own faces* off
//!   the menu offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::phasis::law;
use cantus_ui::views::fx::phasis::sweep::Hits;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1600.0, 1000.0);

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
    /// The app as it starts, Phasis added to a track and its editor open.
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
        app.add_effect(strip, EffectKind::Phaser);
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

    /// A word painted, spaces aside: a value's unit is set after its number with a gap,
    /// not a space ("100 Hz" paints as "100" and "Hz" in one galley, "100Hz").
    fn has(&self, text: &str) -> bool {
        let bare = |t: &str| t.replace([' ', '\u{a0}'], "");
        let want = bare(text);
        self.words
            .iter()
            .any(|(t, _)| bare(t).eq_ignore_ascii_case(&want))
    }

    fn word(&self, text: &str) -> Option<Rect> {
        self.words.iter().find(|(t, _)| t == text).map(|(_, r)| *r)
    }

    fn hits(&self) -> Hits {
        self.app.fx.phasis.sweep.hits
    }

    fn now(&self) -> cantus_ui::views::fx::phasis::sweep::Now {
        self.app.fx.phasis.sweep.now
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
        let more = self.app.fx.phasis.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        // The menu is painted last, over the face (whose circuit switch says «Classic» too).
        let r = self
            .words
            .iter()
            .rev()
            .find(|(t, _)| t == row)
            .map(|(_, r)| *r)
            .unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }
}

/// A frequency as the glass writes a notch.
fn hz(f: f32) -> String {
    if f < 1_000.0 {
        format!("{f:.0} Hz")
    } else if f < 10_000.0 {
        format!("{:.1} kHz", f / 1_000.0)
    } else {
        format!("{:.0} kHz", f / 1_000.0)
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
fn the_sweep_map_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(
        !face::classic("phasis"),
        "the sweep map with nothing chosen"
    );
    assert!(
        r.has("Response now") && r.has("Notches"),
        "the glass is shown"
    );
    assert!(r.has("Clock") && r.has("Range"), "the plate's words");

    // Its words are the parameters'.
    for (k, v) in [
        ("mix", 0.5),
        ("lo", 100.0),
        ("hi", 3_500.0),
        ("rate", 0.3),
        ("fb", 0.5),
        ("spread", 90.0),
    ] {
        r.set(k, v);
    }
    r.frames(2);
    assert!(r.has("100 Hz") && r.has("3.5 kHz"), "the bound tags");
    assert!(r.has("Right: 90° ahead"), "the right lane's lead");
    assert!(
        r.has("0.30 Hz") && r.has("\u{b7} 2 cycles shown"),
        "the rate and the span"
    );
    assert!(r.has("2 notches"));
    let now = r.now();
    assert_eq!(now.count, 2, "four stages, two notches: {now:?}");
    for f in &now.notches[..now.count] {
        assert!(r.has(&hz(*f)), "the notch {} named", hz(*f));
    }
    // The map's span is the two cycles: 2 / 0.30 Hz.
    let sw = r.app.fx.phasis.sweep.sweep.as_ref().expect("the map");
    assert!((sw.secs - 2.0 / 0.3).abs() < 1e-3);
    assert!(r.has("6 s") && !r.has("7 s"), "the seconds under the map");
    r.set("stages", 8.0);
    r.set("spread", 0.0);
    r.frames(2);
    assert!(r.has("4 notches") && r.has("Left and right"));
    assert_eq!(r.now().count, 4);

    // The bound lines: High's handle dragged up raises High, one undo step; Low's down.
    let hi = r.get("hi");
    let grip = r.hits().bounds[0];
    r.drag(grip.center(), Vec2::new(0.0, -30.0));
    assert!(r.get("hi") > hi * 1.2, "High dragged up: {}", r.get("hi"));
    r.app.undo();
    assert_eq!(r.get("hi"), hi, "one step");
    r.frames(1);
    let lo = r.get("lo");
    let grip = r.hits().bounds[1];
    r.drag(grip.center(), Vec2::new(0.0, 30.0));
    assert!(r.get("lo") < lo, "Low dragged down: {}", r.get("lo"));
    r.app.undo();
    assert_eq!(r.get("lo"), lo);
    r.frames(1);

    // The six shapes, each chosen by its key; the clock: Sync, the note value; Free, the rate.
    for i in [1usize, 2, 3, 4, 5, 0] {
        r.click(r.hits().shapes[i].center());
        assert_eq!(r.get("shape"), i as f32, "shape {i}");
    }
    r.click(r.hits().shapes[2].center());
    let edge = r.hits().edge;
    r.nudge(edge, "edge");
    r.click(r.hits().clock[1].center());
    assert_eq!(r.get("sync"), 1.0);
    let rate = r.hits().rate;
    r.nudge(rate, "div");
    let mut seen = r.controls();
    r.click(r.hits().clock[0].center());
    assert_eq!(r.get("sync"), 0.0);
    let rate = r.hits().rate;
    r.nudge(rate, "rate");
    let h = r.hits();
    for (rect, key) in [
        (h.spread, "spread"),
        (h.stages, "stages"),
        (h.lo, "lo"),
        (h.hi, "hi"),
        (h.fb, "fb"),
        (h.mix, "mix"),
        (h.out, "out"),
    ] {
        r.nudge(rect, key);
    }
    seen.extend(r.controls());
    // The circuit: Lamp vibe lights Intensity and greys the classic's own.
    r.click(r.hits().style[1].center());
    assert_eq!(r.get("style"), 1.0);
    let intensity = r.hits().intensity;
    r.nudge(intensity, "intensity");
    let before = r.get("stages");
    let stages = r.hits().stages;
    r.drag(stages.center(), Vec2::new(0.0, -70.0));
    assert_eq!(r.get("stages"), before, "Stages greyed in the lamp vibe");
    assert!(r.has("Lamp vibe only") && r.has("2 notches"));
    seen.extend(r.controls());
    r.click(r.hits().style[0].center());
    assert_eq!(r.get("style"), 0.0);
    for name in [
        "Rate",
        "Note value",
        "Sync",
        "Shape",
        "Edge",
        "Stereo phase",
        "Stages",
        "Low",
        "High",
        "Circuit",
        "Intensity",
        "Feedback",
        "Mix",
        "Output",
    ] {
        assert!(seen.contains(name), "{name} on the sweep map: {seen:?}");
    }

    // Classic from the ⋯ menu: the cards of before, every one of their controls on the map.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("phasis"));
    assert!(!r.has("Response now"), "the cards, not the map");
    let mut classic = r.controls();
    r.set("style", 1.0);
    classic.extend(r.controls());
    r.set("style", 0.0);
    r.click(r.app.fx.phasis.chrome.more_button.unwrap().center());
    r.frames(1);
    r.click(Pos2::new(5.0, 5.0));
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the map: {classic:?} vs {seen:?}"
    );
    assert_eq!(
        r.app.settings.unit_views.get("phasis").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"phasis\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("phasis"), "kept across starts");
    assert!(!again.has("Response now"));
    again.choose("The sweep map");
    again.frames(2);
    assert!(!face::classic("phasis"));
    assert!(again.has("Response now"), "the map again");

    // With faces off: the cards, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has("Response now"));
    let more = again.app.fx.phasis.chrome.more_button.expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The sweep map").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// Through the real engine: a band's first part, Phasis on its strip. The playhead and the
/// response now are the unit's telemetry — the classic's and the lamp vibe's; the left
/// lanes cross the playhead at the response's notches; stopped, they hold.
#[test]
fn the_playhead_and_the_response_now_read_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("phasis", "sweep");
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
        ("mix", 0.5),
        ("lo", 100.0),
        ("hi", 3_500.0),
        ("rate", 0.5),
        ("fb", 0.0),
        ("stages", 4.0),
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
    let mut places = Vec::new();
    for i in 0..30 {
        let out = heard(&mut proc, 4);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (30 - 1 - i) * 4 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
        if let Some(at) = r.now().at {
            places.push(at);
        }
    }
    assert!(loud > 1e-3, "the part plays");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    assert!(places.len() > 10, "the playhead is the telemetry's");
    assert!(
        places.windows(2).any(|w| w[0] != w[1]),
        "the playhead moves with the LFO: {places:?}"
    );
    let tel = r.app.fx_telemetry_of(r.fx, EffectKind::Phaser);
    let now = r.now();
    assert!(
        (now.fc - tel[cantus_dsp::phasis::T_FC_L]).abs() < 0.01 * now.fc,
        "the response now is the stages' frequency the unit sends: {now:?}"
    );
    // The rings: where the left lanes cross the playhead are the response's notches.
    let sw = r.app.fx.phasis.sweep.sweep.as_ref().expect("the map");
    let at = now.at.unwrap();
    let col = (at * (law::COLS - 1) as f32).round() as usize;
    for j in 0..now.count {
        let lane = sw.notch_l[col][j];
        let ratio = lane / now.notches[j];
        assert!(
            (ratio - 1.0).abs() < 0.04,
            "notch {j}: lane {lane} Hz at the playhead, response {} Hz",
            now.notches[j]
        );
    }
    assert!(
        r.app.fx.phasis.sweep.live(),
        "playing: the face wants frames"
    );
    // Stopped: no new telemetry — the playhead and the response hold still.
    r.app.toggle_play();
    for _ in 0..10 {
        heard(&mut proc, 8);
        r.frames(1);
    }
    let held = r.now();
    r.frames(10);
    assert_eq!(r.now(), held, "the glass holds (ADR 0192)");
    assert!(
        !r.app.fx.phasis.sweep.live(),
        "at rest, the face asks for no frame"
    );

    // The lamp vibe sends its phase too: its playhead moves.
    r.set("style", 1.0);
    r.app.toggle_play();
    let mut places = Vec::new();
    for _ in 0..30 {
        heard(&mut proc, 4);
        r.frames(1);
        if let Some(at) = r.now().at {
            places.push(at);
        }
    }
    places.dedup();
    assert!(
        places.len() > 3,
        "the lamp vibe's playhead moves: {places:?}"
    );
    assert_eq!(r.now().count, 2, "the vibe's four cells make two notches");
    // The vibe's lanes are the DSP's own lamp: at the playhead, the map's light is the
    // light of the cells the unit sends (a column is 1/90 of a cycle; the light's
    // steepest slope moves it by under 0.05 a column).
    let now = r.now();
    let sw = r.app.fx.phasis.sweep.sweep.as_ref().expect("the map");
    let fs = f64::from(sw.key.1);
    let col = (now.at.unwrap() * (law::COLS - 1) as f32).round() as usize;
    let drawn = law::Stages::vibe_light(sw.left[col].hz(fs));
    let sent = law::Stages::vibe_light(now.fc);
    assert!(
        (drawn - sent).abs() < 0.08,
        "the map's light {drawn} at the playhead, the cells' {sent}"
    );
    r.app.toggle_play();
}
