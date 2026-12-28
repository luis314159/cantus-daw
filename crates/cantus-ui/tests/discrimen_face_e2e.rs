//! Discrimen's two lanes end to end (round 51's second batch, ADR 0190's way), on the boot
//! path: an app made by `CantusApp::assemble`, Discrimen inserted on a strip and its editor
//! opened as a user opens it, drawn by the app's own frame:
//!
//! - the two lanes are the face with nothing chosen, and every control of the editor is on
//!   it — each lane's Gain, Comp, Tilt and Solo, the detection's two keys, Sensitivity,
//!   Length and Output — each change undone in one step; its words are the parameters'
//!   («+3.0», «Latency 2.0 ms: …») and the telemetry's;
//! - the glass draws the split the unit made: its sweep's columns are the scope's columns
//!   a run of the same DSP on the same sound gives, its marks the onsets it heard, «Hits
//!   taken» their count; with no new sound it is not remade and the face rests;
//! - through the real engine (a band's drums), the sweep is the unit's: hits marked, the
//!   lanes' peaks and the In/Out meters read; when the sound stops it holds;
//! - *Classic* in the ⋯ menu brings the cards of before with the same controls, kept in
//!   `settings.json` and worn by the next start; *Two lanes* brings it back; with *Units
//!   wear their own faces* off the menu offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::discrimen::{self, lanes::Hits};
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1600.0, 1000.0);
/// The legend's words: only the two lanes have them.
const LEGEND: &str = "Transient window";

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
    /// The app as it starts, Discrimen added to a track and its editor open.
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
        app.add_effect(strip, EffectKind::TransientSplit);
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

    /// A word painted, whatever its case and its spaces (a value's number and its unit are
    /// one galley in two runs, the space between them drawn as a gap).
    fn has(&self, text: &str) -> bool {
        let plain = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        self.words
            .iter()
            .any(|(t, _)| plain(t).eq_ignore_ascii_case(&plain(text)))
    }

    /// Every word painted, for a failing assertion's message.
    fn said(&self) -> Vec<&str> {
        self.words.iter().map(|(t, _)| t.as_str()).collect()
    }

    fn word(&self, text: &str) -> Option<Rect> {
        self.words.iter().find(|(t, _)| t == text).map(|(_, r)| *r)
    }

    fn hits(&self) -> Hits {
        self.app.fx.discrimen.lanes.hits
    }

    /// A knob moved by a drag (up, or down when up moves nothing), then undone.
    fn nudge(&mut self, rect: Rect, key: &str) {
        let before = self.get(key);
        let at = rect.center();
        self.drag(at, Vec2::new(0.0, -60.0));
        if self.get(key) == before {
            self.drag(at, Vec2::new(0.0, 60.0));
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
        let more = self.app.fx.discrimen.chrome.more_button.expect("the ⋯ key");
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
fn the_lanes_hold_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(!face::classic("discrimen"), "the lanes with nothing chosen");
    assert!(r.has(LEGEND), "the two lanes are shown");
    for w in [
        "Input",
        "Detection",
        "Solo",
        "Transient / body splitter",
        "PEAK",
    ] {
        assert!(r.has(w), "{w}: {:?}", r.words);
    }

    // Its words are the parameters'.
    for (k, v) in [
        ("mode", 1.0),
        ("t.gain", 3.0),
        ("b.gain", -2.0),
        ("b.comp", 0.4),
        ("t.tilt", 2.0),
        ("speed", 12.0),
    ] {
        r.set(k, v);
    }
    r.frames(2);
    assert!(r.has("+3.0") && r.has("\u{2212}2.0"), "the gains' wells");
    assert!(r.has("40") && r.has("+2.0"), "comp and tilt in their wells");
    assert!(r.has("12.0"), "Length's well");
    assert!(
        r.has("Latency 2.0 ms: each hit is in the"),
        "the look-ahead's cost"
    );
    r.set("mode", 0.0);
    r.frames(2);
    assert!(r.has("No latency: the first instant of a"));

    // Every knob: dragged, one undo each.
    let h = r.hits();
    for (i, key) in discrimen::lanes::KNOBS.iter().enumerate() {
        r.nudge(h.knobs[i], key);
    }
    // The detection's keys.
    r.click(r.hits().modes[1].center());
    assert_eq!(r.get("mode"), 1.0, "Look-ahead");
    r.app.undo();
    assert_eq!(r.get("mode"), 0.0, "one step");
    r.click(r.hits().modes[1].center());
    // Solo: the transient alone, both again, the body alone.
    r.click(r.hits().solo[0].center());
    assert_eq!(r.get("listen"), 1.0, "the transient alone");
    r.click(r.hits().solo[0].center());
    assert_eq!(r.get("listen"), 0.0, "both again");
    r.click(r.hits().solo[1].center());
    assert_eq!(r.get("listen"), 2.0, "the body alone");
    r.app.undo();
    assert_eq!(r.get("listen"), 0.0, "one step");
    r.frames(1);
    let lanes = r.controls();
    for name in [
        "Transient gain",
        "Transient compression",
        "Transient tilt",
        "Body gain",
        "Body compression",
        "Body tilt",
        "Sensitivity",
        "Transient length",
        "Output",
        "Detection",
        "Listen",
    ] {
        assert!(lanes.contains(name), "{name} on the lanes: {lanes:?}");
    }

    // Classic from the ⋯ menu: the cards of before, the same controls, kept.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("discrimen"));
    assert!(!r.has(LEGEND), "the cards, not the lanes");
    assert_eq!(r.controls(), lanes, "Classic's controls are the lanes'");
    assert_eq!(
        r.app
            .settings
            .unit_views
            .get("discrimen")
            .map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"discrimen\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("discrimen"), "kept across starts");
    assert!(!again.has(LEGEND));
    again.choose("Two lanes");
    again.frames(2);
    assert!(!face::classic("discrimen"));
    assert!(again.has(LEGEND), "the lanes again");

    // With faces off: the cards, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has(LEGEND));
    let more = again
        .app
        .fx
        .discrimen
        .chrome
        .more_button
        .expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("Two lanes").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// The glass is the split the unit made: fed the demo's bar (the unit's own DSP, as a
/// playing engine would), its sweep's columns are a run of the scope's columns that the
/// same DSP gives on the same sound, its marks are the onsets it heard (taken or not),
/// «Hits taken» counts them, the parts' peaks are the telemetry's; with no new sound
/// nothing is remade and the face rests.
#[test]
fn the_glass_draws_the_split_the_unit_made() {
    use cantus_dsp::discrimen::{scope, tel, Discrimen};
    cantus_ui::views::fx::unit_view::set_view("discrimen", "lanes");
    let mut r = Rig::new();
    discrimen::demo_setup(&mut r.app, r.strip, r.fx);
    cantus_ui::views::fx::demo_feed(&mut r.app, EffectKind::TransientSplit);
    r.frames(2);

    // The same DSP on the same sound, every column and onset kept.
    let spec = r.app.project().effect(r.strip, r.fx).unwrap().spec.clone();
    let mut d = Discrimen::new(48_000.0);
    d.set(&cantus_engine::fx::discrimen::settings(&spec));
    d.reset();
    let (mut cols, mut ons) = (Vec::new(), Vec::new());
    let (mut lc, mut lo) = (None, None);
    let mut t = [0f32; 64];
    let blocks = discrimen::DEMO_BLOCKS;
    for blk in 0..blocks {
        let mut l: Vec<f32> = (0..512)
            .map(|i| discrimen::demo_signal(blk * 512 + i))
            .collect();
        let mut rr = l.clone();
        d.process(&mut l, &mut rr);
        d.telemetry(&mut t);
        lc = Some(scope::new_columns(&t, lc, |_, c| cols.push(c)));
        lo = Some(scope::new_onsets(&t, lo, |o| ons.push(o)));
    }
    let face = &r.app.fx.discrimen.lanes;
    let sw = face.beams.sweep.as_deref().expect("a sweep");
    let got = sw.cols();
    assert!(got.len() >= 100, "300 ms of columns: {}", got.len());
    let at = cols
        .windows(got.len())
        .rposition(|w| w == got)
        .expect("the sweep is a run of the unit's columns");
    // Its marks are the onsets heard inside it, where they were heard.
    let inside: Vec<_> = ons
        .iter()
        .filter(|o| (o.col as usize) >= at && (o.col as usize) < at + got.len())
        .collect();
    assert_eq!(
        sw.marks().len(),
        inside.len(),
        "{:?} vs {inside:?}",
        sw.marks()
    );
    for (m, o) in sw.marks().iter().zip(&inside) {
        assert_eq!(m.at as usize, o.col as usize - at, "where");
        assert_eq!(m.taken, o.taken, "taken");
    }
    assert_eq!(sw.marks().len(), 4, "the bar's four hits: {:?}", sw.marks());
    assert_eq!(sw.taken(), 3, "the ghost note stays in the body");
    assert!(
        r.has("Hits taken") && r.has("3 of 4"),
        "the chip says so: {:?}",
        r.said()
    );
    assert!(r.has("Under sensitivity"), "the ghost's caption");
    assert!(r.has("Length") && r.has("10 ms"), "Length's chip");
    // The parts' peaks are the telemetry's.
    let tel_now = r.app.fx.injected.expect("the demo's telemetry");
    let read = face.readings;
    assert_eq!(read.transient, Some(tel_now[tel::T_PEAK]));
    assert_eq!(read.body, Some(tel_now[tel::B_PEAK]));
    assert_eq!(read.input, Some(tel_now[tel::IN_PEAK]));
    let want = format!("\u{2212}{:.1}", -tel_now[tel::B_PEAK]);
    assert!(r.has(&want), "the body's peak {want}");
    assert!(tel_now[tel::B_GR] > 0.5, "the demo's body is brought down");
    let comp = format!("\u{2212}{:.1} dB", tel_now[tel::B_GR]);
    assert!(r.has(&comp), "the body's compression now: {comp}");

    // No new sound: no new sweep, and the face rests.
    let made = r.app.fx.discrimen.lanes.beams.made;
    r.frames(8);
    assert_eq!(r.app.fx.discrimen.lanes.beams.made, made, "not remade");
    assert!(!r.app.fx.discrimen.lanes.live(), "the face rests");
}

/// Through the real engine: a band's drums, Discrimen on their strip. The sweep is the
/// unit's — hits marked, the lanes' peaks and the meters read; stopped, it holds.
#[test]
fn the_engine_feeds_the_lanes_and_they_hold_when_the_sound_stops() {
    cantus_ui::views::fx::unit_view::set_view("discrimen", "lanes");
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
    for (k, v) in [("mode", 1.0), ("t.gain", 3.0), ("b.comp", 0.4)] {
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
    for i in 0..80 {
        let out = heard(&mut proc, 3);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (80 - 1 - i) * 3 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
    }
    assert!(loud > 1e-3, "the drums play");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    let face = &r.app.fx.discrimen.lanes;
    let sw = face.beams.sweep.as_deref().expect("a sweep of the drums");
    assert!(!sw.marks().is_empty(), "hits marked: {:?}", sw.marks());
    assert!(
        sw.cols().iter().any(|c| c.transient.is_some()),
        "a transient"
    );
    assert!(sw.cols().iter().any(|c| c.body.is_some()), "a body");
    let read = face.readings;
    assert!(read.input.is_some() && read.output.is_some(), "{read:?}");
    assert!(r.has("Hits taken"), "the chip");

    // Stopped: the sweep holds and the face comes to rest.
    r.app.toggle_play();
    for _ in 0..10 {
        heard(&mut proc, 8);
        r.frames(1);
    }
    let made = r.app.fx.discrimen.lanes.beams.made;
    let held: Vec<_> = r
        .app
        .fx
        .discrimen
        .lanes
        .beams
        .sweep
        .as_deref()
        .unwrap()
        .cols()
        .to_vec();
    for _ in 0..10 {
        heard(&mut proc, 8);
        r.frames(1);
    }
    let face = &r.app.fx.discrimen.lanes;
    assert_eq!(face.beams.made, made, "no new sweep in silence");
    assert_eq!(
        face.beams.sweep.as_deref().unwrap().cols(),
        &held[..],
        "it holds"
    );
    assert!(!face.live(), "the face rests");
}
