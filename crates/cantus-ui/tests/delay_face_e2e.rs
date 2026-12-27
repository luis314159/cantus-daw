//! Delay's tape echo end to end (round 51, ADR 0190's way), on the boot path: an app made by
//! `CantusApp::assemble` with the real engine handle, Delay inserted on a strip and its
//! editor opened as a user opens it, drawn by the app's own frame:
//!
//! - the tape echo is the face with nothing chosen; its words and numbers are the
//!   parameters' (the note value, the repeats heard, the tail, what the
//!   feedback and the tone take from each);
//! - every control of the editor is on it — the note value as a dial with its feel on three
//!   keys, the clock's rocker, Feedback, Tone, Mix, the sides' rocker — and the two handles
//!   on the screen move the time and the feedback, each change undone in one step;
//! - the unit's telemetry, through the engine as it plays, lights the face; when the sound
//!   stops the face stops asking for frames (ADR 0192);
//! - *Classic* chosen in the ⋯ menu brings the window of before, is kept in
//!   `settings.json` and worn by the next start; *The tape echo* brings it back; with *Units
//!   wear their own faces* off the menu offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_dsp::delay::tel;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::delay::{self, tape::Hits};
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

/// The tests take turns: they share the data folder's `settings.json`, where a face chosen
/// is kept.
fn turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

struct Rig {
    app: CantusApp,
    proc_: Processor,
    ctx: egui::Context,
    t: f64,
    strip: StripId,
    fx: EffectId,
    /// The last frame's words and where they are.
    words: Vec<(String, Rect)>,
}

impl Rig {
    /// The app as it starts with `project`, Delay added to its first track and its editor
    /// open.
    fn with(project: Project) -> Rig {
        cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
        let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
        let ctx = egui::Context::default();
        cantus_ui::design::install_fonts(&ctx);
        cantus_ui::design::install_style(&ctx);
        let (engine, proc_) = EngineHandle::manual(48_000.0);
        let mut app =
            CantusApp::assemble(&ctx, files, Some(project), engine, None, None, None, false);
        let strip = app.project().tracks[0].strip.expect("a strip");
        app.add_effect(strip, EffectKind::Delay);
        let fx = app
            .project()
            .strip(strip)
            .unwrap()
            .effects
            .last()
            .unwrap()
            .id;
        // On its *Dotted eighth*, the song's clock on (the picker's starting preset).
        delay::demo_setup(&mut app, strip, fx);
        app.open_effect_editor(strip, fx);
        let mut r = Rig {
            app,
            proc_,
            ctx,
            t: 0.0,
            strip,
            fx,
            words: Vec::new(),
        };
        r.frames(4);
        r
    }

    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project())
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

    /// A value painted (its spaces aside: the kit parts number and unit by a gap).
    fn has_value(&self, text: &str) -> bool {
        let want = text.replace(['\u{a0}', ' '], "");
        self.words
            .iter()
            .any(|(t, _)| t.replace(['\u{a0}', ' '], "") == want)
    }

    fn has(&self, text: &str) -> bool {
        self.words
            .iter()
            .any(|(t, _)| t.trim().eq_ignore_ascii_case(text))
    }

    fn word(&self, text: &str) -> Option<Rect> {
        self.words.iter().find(|(t, _)| t == text).map(|(_, r)| *r)
    }

    fn hits(&self) -> Hits {
        self.app.fx.delay.tape.hits
    }

    /// A drag that moves `key` (`by`, or back the other way when that moves nothing), as
    /// one step that undo takes back.
    fn moves(&mut self, from: Pos2, by: Vec2, key: &str) {
        let before = self.get(key);
        let steps = self.app.bus.history().len();
        self.drag(from, by);
        if self.get(key) == before {
            self.drag(from, -by);
        }
        assert_ne!(self.get(key), before, "{key} dragged");
        assert_eq!(self.app.bus.history().len(), steps + 1, "{key}: one step");
        self.app.undo();
        assert_eq!(self.get(key), before, "{key} undone in one step");
        self.frames(1);
    }

    /// A knob moved by a drag up (or down), then undone.
    fn nudge(&mut self, rect: Rect, key: &str) {
        self.moves(rect.center(), Vec2::new(0.0, -70.0), key);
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
        let more = self.app.fx.delay.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }

    /// What the unit plays: the settings at the song's tempo.
    fn heard(&self) -> cantus_dsp::delay::DelaySettings {
        delay::heard_at(&self.spec(), self.app.project().tempo_bpm)
    }

    /// A block of the engine and a frame of the window.
    fn block(&mut self) {
        let mut out = vec![0f32; 1024];
        self.proc_.process(&mut out, 2);
        self.frames(1);
    }
}

/// The tape echo worn, whatever a test before left chosen.
fn tape(r: &mut Rig) {
    r.app.set_unit_view("delay", "tape");
    r.frames(2);
}

/// A song of short notes on every beat for two bars, on a track of the default instrument.
fn hits() -> Project {
    let mut p = Project::new("Delay hits");
    p.tempo_bpm = 120.0;
    let mut track = p.make_track("Keys");
    let mut clip = p.make_clip("Hits", Ticks::ZERO, Ticks::beats(8));
    for b in 0..8 {
        clip.notes
            .push(p.make_note(Ticks::beats(b), Ticks::SIXTEENTH, 72, 110));
    }
    track.clips.push(clip);
    p.tracks.push(track);
    p
}

/// A value as painted: the kit sets a number and its unit apart by a gap, not a space.
fn value(v: f32, unit: &str) -> String {
    readout(v, unit).replace(' ', "")
}

fn readout(v: f32, unit: &str) -> String {
    let mut s = String::new();
    cantus_ui::views::fx::controls::write_readout(v, unit, &mut s);
    s
}

#[test]
fn the_tape_echo_reads_the_parameters_and_every_gesture_writes_them() {
    let _turn = turn();
    let mut r = Rig::new();
    tape(&mut r);
    assert!(!face::classic("delay"), "the tape echo with nothing chosen");
    assert!(r.has("Straight"), "the tape echo is shown");
    // The words are the parameters': the note value, the repeats to -60 dB, their tail.
    let ds = r.heard();
    assert!(
        ds.sync,
        "inserted on its starting preset, on the song's clock"
    );
    let note = delay::note_name(ds.note);
    assert!(r.has(note), "the note value {note} is read");
    let n = delay::repeats_heard(ds.feedback);
    assert!(r.has(&n.to_string()), "{n} repeats heard");
    let tail = value(n as f32 * ds.time_ms, "ms");
    assert!(r.has_value(&tail), "the tail {tail}");
    // What each repeat loses: to the feedback, and to the tone at 8 kHz.
    let lost = |gain: f32| format!("\u{2212}{:.1} dB", -20.0 * gain.log10());
    let each = lost(ds.feedback);
    assert!(r.has_value(&each), "each repeat {each}");
    let tone = delay::pass_gain(ds.tone_hz, 48_000.0, delay::REF_HZ);
    let tone = format!("{} at 8 kHz", lost(tone));
    assert!(r.has_value(&tone), "the tone per repeat {tone}");

    // The feel keys: the same note value, straight, triplet, dotted; one undo each.
    let base = ds.note / 3;
    for feel in [0usize, 2, 1] {
        let before = r.get("note");
        r.click(r.hits().feel[feel].center());
        assert_eq!(r.get("note"), (3 * base + feel) as f32, "feel {feel}");
        if before != r.get("note") {
            r.app.undo();
            assert_eq!(r.get("note"), before);
            r.app.redo();
        }
        r.frames(1);
    }
    assert!(r.has(delay::note_name(3 * base + 1)));
    // The hero dial steps the base and keeps the feel.
    r.nudge(r.hits().note, "note");
    r.drag(r.hits().note.center(), Vec2::new(0.0, -70.0));
    assert_eq!(r.get("note") as usize % 3, 1, "the feel kept");
    r.app.undo();

    // The handles: the first repeat's time across (a note value while synced), the decay
    // up and down for the feedback.
    let h = r.hits();
    r.moves(h.time_handle.center(), Vec2::new(160.0, 0.0), "note");
    r.moves(h.fb_handle.center(), Vec2::new(0.0, -30.0), "feedback");

    // The knobs.
    let h = r.hits();
    for (rect, key) in [
        (h.feedback, "feedback"),
        (h.tone, "tone_hz"),
        (h.mix, "mix"),
    ] {
        r.nudge(rect, key);
    }

    // The sides' rocker: each side its own, then ping-pong again.
    r.click(r.hits().sides[1].center());
    assert_eq!(r.get("ping_pong"), 0.0);
    r.click(r.hits().sides[0].center());
    assert_eq!(r.get("ping_pong"), 1.0);

    // The clock: free, the hero is the time in ms and the handle drags it; sync again.
    let synced = r.controls();
    r.click(r.hits().clock[0].center());
    assert_eq!(r.get("sync"), 0.0);
    r.nudge(r.hits().note, "time_ms");
    let h = r.hits();
    r.moves(h.time_handle.center(), Vec2::new(120.0, 0.0), "time_ms");
    let free = r.controls();
    // A feel key while free turns the clock on at the nearest note with that feel.
    let steps = r.app.bus.history().len();
    r.click(r.hits().feel[2].center());
    assert_eq!(r.get("sync"), 1.0, "a feel key syncs");
    assert_eq!(r.get("note") as usize % 3, 2, "a triplet");
    assert_eq!(r.app.bus.history().len(), steps + 1, "one step");
    r.app.undo();
    assert_eq!(r.get("sync"), 0.0);
    r.click(r.hits().clock[1].center());
    assert_eq!(r.get("sync"), 1.0);

    // Every parameter of the unit is reached on the face, by the name its menu and hint
    // give it (the clock's two states together).
    let all: BTreeSet<String> = synced.union(&free).cloned().collect();
    let names: BTreeSet<String> = [
        "Time",
        "Feedback",
        "Tone",
        "Ping-pong",
        "Mix",
        "Sync",
        "Note value",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert_eq!(names.len(), EffectKind::Delay.params().len());
    assert_eq!(all, names, "the tape echo's controls");
}

#[test]
fn the_units_telemetry_lights_the_face_and_it_rests_when_the_sound_stops() {
    let _turn = turn();
    let mut r = Rig::with(hits());
    tape(&mut r);
    // Injected (demos, tests): a hit heard lights the face, which asks for the next frame.
    let mut t = [0.0f32; cantus_engine::TELEMETRY_LEN];
    t[tel::BLOCKS] = 1.0;
    t[tel::IN] = 0.8;
    t[tel::ECHO_L] = 0.4;
    t[tel::TEMPO] = 120.0;
    r.app.fx.injected = Some(t);
    r.frames(1);
    assert!(r.app.fx.delay.live, "a block heard moves the face");
    // No block on the next frames is no news (a long buffer); none for half a second, rest.
    r.frames(4);
    assert!(r.app.fx.delay.live, "a fifth of a second is no rest");
    r.frames(8);
    assert!(!r.app.fx.delay.live, "no new block, no frame asked");
    t[tel::BLOCKS] += 1.0;
    r.app.fx.injected = Some(t);
    r.frames(1);
    assert!(r.app.fx.delay.live, "the hit again");
    // Silent blocks after it: the hit runs along the tape and its repeats are written back;
    // once the last has left the span, blocks alone ask for no frame.
    let ds = r.heard();
    let span = delay::span_for(ds.time_ms);
    let last = delay::repeats_heard(ds.feedback) as f32 * ds.time_ms / 1000.0;
    t[tel::IN] = 0.0;
    t[tel::ECHO_L] = 0.0;
    let mut silent = |r: &mut Rig, s: f32| {
        for _ in 0..(s / 0.05) as usize {
            t[tel::BLOCKS] += 1.0;
            r.app.fx.injected = Some(t);
            r.frames(1);
        }
    };
    silent(&mut r, 0.5 * span);
    assert!(r.app.fx.delay.live, "the hit still runs along the tape");
    silent(&mut r, 0.5 * span + last + 0.5);
    assert!(!r.app.fx.delay.live, "blocks of silence move nothing");
    r.app.fx.injected = None;
    r.frames(12);
    assert!(!r.app.fx.delay.live);

    // Through the engine: the song plays, the unit reports, the face moves with it.
    r.app.toggle_play();
    let mut lit = false;
    let mut echoed = false;
    let (mut ours, mut loudest) = (0, 0.0f32);
    for _ in 0..600 {
        r.block();
        let m = r.app.engine.meters();
        if m.fx_of == Some((r.fx, EffectKind::Delay)) {
            ours += 1;
            loudest = loudest.max(m.fx[tel::IN]);
            echoed |= m.fx[tel::ECHO_L] > 0.0 || m.fx[tel::ECHO_R] > 0.0;
            lit |= r.app.fx.delay.live && m.fx[tel::IN] > 0.0;
        }
        if lit && echoed {
            break;
        }
    }
    assert!(
        lit,
        "the input's hit lights the face: {ours} reports, the loudest {loudest}"
    );
    assert!(echoed, "the repeats report");
    // Stopped: the echoes die out, the unit rests and the face asks for no frame.
    r.app.toggle_play();
    let mut rested = false;
    for _ in 0..3000 {
        r.block();
        if !r.app.fx.delay.live {
            rested = true;
            r.frames(3);
            if !r.app.fx.delay.live {
                break;
            }
        }
    }
    assert!(rested && !r.app.fx.delay.live, "at rest, no frame asked");
}

#[test]
fn classic_is_kept_from_the_menu_and_faces_off_offers_none() {
    let _turn = turn();
    let mut r = Rig::new();
    assert!(r.has("Straight"));
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("delay"));
    assert!(!r.has("Straight"), "the window of before");
    assert!(r.app.fx.delay.display.is_some(), "its echoes are drawn");
    assert_eq!(
        r.app.settings.unit_views.get("delay").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"delay\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("delay"), "kept across starts");
    assert!(!again.has("Straight"));
    again.choose("The tape echo");
    again.frames(2);
    assert!(!face::classic("delay"));
    assert!(again.has("Straight"), "the tape echo again");

    // With faces off: the window of before, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has("Straight"));
    let more = again.app.fx.delay.chrome.more_button.expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The tape echo").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// The pictures' demo: the real unit run on a phrase, its telemetry injected — the face
/// lights as it would while a song plays.
#[test]
fn the_demo_feed_lights_the_face_with_the_units_telemetry() {
    let _turn = turn();
    let mut r = Rig::new();
    tape(&mut r);
    delay::demo_feed(&mut r.app);
    let t = r.app.fx.injected.expect("the demo's telemetry");
    eprintln!(
        "blocks {} in {} echoes {} {}",
        t[tel::BLOCKS],
        t[tel::IN],
        t[tel::ECHO_L],
        t[tel::ECHO_R]
    );
    assert!(t[tel::BLOCKS] > 0.0);
    assert!(
        t[tel::ECHO_L] > 0.0 || t[tel::ECHO_R] > 0.0,
        "the repeats sound"
    );
    r.frames(1);
    assert!(r.app.fx.delay.live, "the face moves with the demo");
    r.app.fx.injected = None;
}

/// The same in the pictures' app (`shoot_skins`, `raster::shoot`): no engine, the clock a
/// quarter second on each frame — the demo's moment is held, so the eighth frame (the one
/// drawn) still shows it.
#[test]
fn the_pictures_app_holds_the_demos_moment() {
    let _turn = turn();
    // An app built from parts holds the default settings, not the data folder's: kept, they
    // would overwrite the shared `settings.json` (setup undone, the start page on) and the
    // next test's app would open under the start page, its clicks lost. It keeps none, and
    // wears the face on this thread only.
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    let mut app = CantusApp::from_parts(
        Some(cantus_ui::welcome_project()),
        EngineHandle::dummy(),
        false,
    );
    app.scratch = true;
    cantus_ui::views::fx::unit_view::set_view("delay", "tape");
    app.demo_editor("delay");
    cantus_ui::views::fx::demo_feed(&mut app, EffectKind::Delay);
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    for frame in 0..8 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 640.0))),
            time: Some(frame as f64 * 0.25),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            cantus_ui::views::fx::window(&mut app, &ctx);
        });
        out.textures_delta.clear();
    }
    assert!(app.fx.delay.tape.hearing(), "the demo's moment held");
    // A real engine's block (another count) ends it: forgotten a moment after it stops.
    let mut t = app.fx.injected.expect("the demo's telemetry");
    t[tel::BLOCKS] += 1.0;
    app.fx.injected = Some(t);
    for frame in 8..14 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 640.0))),
            time: Some(frame as f64 * 0.25),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            cantus_ui::views::fx::window(&mut app, &ctx);
        });
        out.textures_delta.clear();
    }
    assert!(!app.fx.delay.tape.hearing(), "stopped: forgotten, at rest");
    app.fx.injected = None;
    assert_eq!(
        std::fs::read_to_string(data().join("settings.json")).unwrap(),
        kept,
        "the pictures' app leaves the data folder's settings as they were"
    );
}
