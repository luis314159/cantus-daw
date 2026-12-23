//! Comparatio's «La diferencia» end to end (round 51's fourth batch, ADR 0190's way), on the
//! boot path: an app made by `CantusApp::assemble`, Comparatio inserted as the picker
//! inserts it and its editor opened as a user opens it, drawn by the app's own frame:
//!
//! - «La diferencia» is the face with nothing chosen, and every control of the console of
//!   before is on it — what is heard (the selector, its two words, A, B and X), the match
//!   and what it is measured over, Offset, Crossfade, the playback, Ahead by, Loop start and
//!   end, the resolution, the match EQ's Amount and Most change — each change undone in one
//!   step; the blind test answers and starts again; the reference tracks' keys, Load
//!   reference…, Remove; a drag across the overview loops that stretch; its words are the
//!   parameters';
//! - through the real engine, the towers' readings are the unit's telemetry, the
//!   distribution its short-term histogram; when the song stops, the face holds and asks
//!   for no frame (ADR 0192);
//! - *Classic* in the ⋯ menu brings the console of before, kept in `settings.json` and worn
//!   by the next start; *The difference* brings it back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::fx::comparatio::{R_INTEGRATED, R_SHORT, R_TRUE_PEAK};
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::comparatio::difference::Hits;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const SCREEN: Vec2 = Vec2::new(1600.0, 1000.0);
const SR: usize = 48_000;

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

/// This binary's tests take turns: they share the settings and the face chosen.
fn turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

fn noise(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed as f32 / u32::MAX as f32) * 2.0 - 1.0
}

/// A stereo float WAV of steady noise through a one-pole low-pass `a`, `gain` after.
fn wav(name: &str, seed: u32, a: f32, gain: f32, frames: usize) -> PathBuf {
    let path = data().join(name);
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: SR as u32,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut w = hound::WavWriter::create(&path, spec).unwrap();
    let mut s = seed;
    let (mut l1, mut l2) = (0.0f32, 0.0f32);
    for i in 0..frames {
        l1 += a * (noise(&mut s) - l1);
        l2 += a * (noise(&mut s) - l2);
        // A swell, so the short-term loudness spreads over a few LU.
        let env = 0.6 + 0.4 * ((i as f32 / SR as f32) * 1.3).sin().abs();
        w.write_sample(gain * env * l1).unwrap();
        w.write_sample(gain * env * (0.7 * l1 + 0.3 * l2)).unwrap();
    }
    w.finalize().unwrap();
    path
}

struct Rig {
    app: CantusApp,
    ctx: egui::Context,
    t: f64,
    strip: StripId,
    fx: EffectId,
    words: Vec<(String, Rect)>,
    at_rest: bool,
}

impl Rig {
    /// The app as it starts, Comparatio added to a track's strip and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project(), None).0
    }

    fn with(project: Project, master: Option<()>) -> (Rig, cantus_engine::Processor) {
        cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
        let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
        let ctx = egui::Context::default();
        cantus_ui::design::install_fonts(&ctx);
        cantus_ui::design::install_style(&ctx);
        let (engine, proc) = EngineHandle::manual(48_000.0);
        let app = CantusApp::assemble(&ctx, files, Some(project), engine, None, None, None, false);
        let mut r = Rig {
            app,
            ctx,
            t: 0.0,
            strip: StripId::MASTER,
            fx: EffectId(0),
            words: Vec::new(),
            at_rest: false,
        };
        if master.is_none() {
            r.insert();
        }
        (r, proc)
    }

    /// Comparatio on the first track's strip (or the master's last slot when there is
    /// none), its editor open.
    fn insert(&mut self) {
        let strip = self
            .app
            .project()
            .tracks
            .first()
            .and_then(|t| t.strip)
            .unwrap_or(StripId::MASTER);
        self.app.add_effect(strip, EffectKind::Reference);
        let fx = self
            .app
            .project()
            .effects_of(strip)
            .unwrap()
            .last()
            .unwrap()
            .id;
        self.strip = strip;
        self.fx = fx;
        self.frames(3);
        self.app.open_effect_editor(strip, fx);
        self.app.fx.pos = Some(Pos2::new(20.0, 20.0));
        self.frames(4);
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
        self.at_rest = self.app.fx.comparatio.face.resting;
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

    fn drag(&mut self, p: Pos2, by: Vec2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Self::button(p, true, PointerButton::Primary)]);
        for i in 1..=6 {
            self.frame(vec![Event::PointerMoved(p + by * (i as f32 / 6.0))]);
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

    /// A word painted, spaces and case aside.
    fn has(&self, text: &str) -> bool {
        let bare = |t: &str| t.replace([' ', '\u{a0}'], "").to_lowercase();
        let want = bare(text);
        self.words.iter().any(|(t, _)| bare(t) == want)
    }

    fn word(&self, text: &str) -> Option<Rect> {
        self.words
            .iter()
            .rev()
            .find(|(t, _)| t == text)
            .map(|(_, r)| *r)
    }

    fn hits(&self) -> Hits {
        self.app.fx.comparatio.face.hits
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

    /// The names of the controls the next frame draws: the cells and the stepped controls.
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
            .comparatio
            .chrome
            .more_button
            .expect("the ⋯ key");
        self.click(more.center());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }

    /// The reference at `path` loaded as *Load reference…* loads it, and read.
    fn load(&mut self, path: &Path) {
        {
            let mut host = cantus_ui::views::fx::host::DawHost::new(
                &mut self.app,
                self.strip,
                self.fx,
                "comparatio",
            );
            assert!(cantus_ui::views::fx::comparatio::add_references(
                &mut host,
                &[path.to_path_buf()]
            ));
        }
        let stored = self.spec().ir.clone().unwrap().path;
        let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while !matches!(
            cantus_engine::fx::comparatio_store::status(&stored),
            cantus_engine::fx::comparatio_store::RefStatus::Loaded { .. }
        ) {
            assert!(std::time::Instant::now() < until, "the reference is read");
            self.app.sync_engine();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        self.app.sync_engine();
        self.frames(3);
    }
}

#[test]
fn the_difference_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let _turn = turn();
    let mut r = Rig::new();
    assert!(
        !face::classic("comparatio"),
        "«La diferencia» with nothing chosen"
    );
    for w in [
        "Reference comparator",
        "Your mix",
        "Reference",
        "Tonal balance",
        "Tonal resolution",
        "Thirds",
        "Sixths",
        "Your mix against the reference",
        "More in your mix",
        "More in the reference",
        "Match EQ",
        "Stereo",
        "Width",
        "Correlation",
        "0 = mono",
        "+1 = mono",
        "below 200 Hz",
        "kHz",
        "time at each loudness",
        "Stereo width",
        "Crest factor",
        "Peak to loudness",
        "Short-term loudness, LUFS",
        "Never changed by Comparatio",
        "Loudness match",
        "Integrated",
        "Short-term",
        "By hand",
        "Measured over",
        "What has played",
        "Whole file",
        "Offset",
        "Crossfade",
        "Amount",
        "Most change",
        "Send to Aequalis",
        "Blind test",
        "New test",
        "X is your mix",
        "X is the reference",
        "Listen to A, B and X, then say which X is",
        "Reference tracks",
        "No reference loaded",
        "Load reference…",
        "Remove",
        "Reference playback",
        "Its own playhead",
        "Locked to song",
        "Loop",
        "Ahead by",
        "Loop start",
        "Loop end",
        "Load a reference track to compare",
    ] {
        assert!(r.has(w), "«{w}» on the face");
    }
    // The wells read the parameters: Offset +0.0 dB, Crossfade 30.0 ms, Amount 50 %, Most
    // change +6.0 dB, the playback's three 0.0 s.
    for w in ["+0.0", "30.0", "50", "+6.0", "0.0", "dB", "ms", "%", "s"] {
        assert!(r.has(w), "«{w}» in a well");
    }
    r.set("offset", -3.0);
    r.set("eqmax", 9.0);
    r.set("lend", 12.5);
    r.frames(2);
    assert!(r.has("\u{2212}3.0"), "Offset's well is the parameter");
    assert!(r.has("+9.0"), "Most change's");
    assert!(r.has("12.5"), "Loop end's");
    for _ in 0..3 {
        r.app.undo();
    }
    r.frames(2);

    // Every knob and value field: each dragged, one undo step each.
    let h = r.hits();
    r.nudge(h.offset, "offset");
    r.nudge(h.fade, "fade");
    r.nudge(h.eqamt, "eqamt");
    r.nudge(h.eqmax, "eqmax");
    r.nudge(h.soff, "soff");
    r.nudge(h.lstart, "lstart");
    r.nudge(h.lend, "lend");
    let mut seen = r.controls();

    // The keys: each sets its parameter, one undo step each.
    let h = r.hits();
    r.press(h.matching[1], "match", 1.0);
    r.press(h.matching[2], "match", 2.0);
    r.press(h.refl[1], "refl", 1.0);
    r.press(h.sync[1], "sync", 1.0);
    r.press(h.sync[2], "sync", 2.0);
    r.press(h.res[1], "res", 1.0);
    r.press(h.keys[1], "listen", 1.0);
    r.press(h.keys[2], "listen", 2.0);
    r.press(h.selector, "listen", 1.0);
    r.press(h.listen[1], "listen", 1.0);
    r.set("listen", 1.0);
    r.frames(1);
    r.press(h.listen[0], "listen", 0.0);
    r.press(h.keys[0], "listen", 0.0);
    r.app.undo();
    r.frames(1);
    // Send to Aequalis waits for a match EQ to send; Remove for a reference.
    let before = r.app.project().effects_of(r.strip).unwrap().len();
    r.click(h.send.center());
    r.click(h.remove.center());
    assert_eq!(r.app.project().effects_of(r.strip).unwrap().len(), before);

    // The blind test: X heard, an answer counts and moves to the next trial; the score and
    // the chance in the start line's place; New test starts again in a new order.
    r.click(h.keys[2].center());
    assert_eq!(r.get("listen"), 2.0);
    let trial = r.get("trial");
    r.click(h.answers[1].center());
    assert_eq!(
        r.get("trial"),
        trial + 1.0,
        "an answer moves to the next trial"
    );
    assert_eq!(r.app.fx.comparatio.blind.answers.len(), 1);
    r.frames(1);
    assert!(
        r.has("1 of 1 right") || r.has("0 of 1 right"),
        "the score in the start line's place"
    );
    assert!(r
        .words
        .iter()
        .any(|(t, _)| t.starts_with("chance of guessing:")));
    assert!(!r.has("Listen to A, B and X, then say which X is"));
    let seed = r.get("seed");
    r.click(r.hits().restart.center());
    assert_ne!(r.get("seed"), seed, "a new order");
    assert_eq!(r.get("trial"), 0.0);
    assert!(r.app.fx.comparatio.blind.answers.is_empty());
    r.app.undo();
    assert_eq!(r.get("seed"), seed, "New test is one step");
    r.app.undo();
    r.app.undo();
    r.frames(1);
    seen.extend(r.controls());
    for name in [
        "Listen to",
        "Loudness match",
        "Reference offset",
        "Reference loudness from",
        "Switch crossfade",
        "Reference playback",
        "Reference ahead by",
        "Loop start",
        "Loop end",
        "Tonal resolution",
        "Match EQ amount",
        "Match EQ most boost or cut",
    ] {
        assert!(seen.contains(name), "{name} on «La diferencia»: {seen:?}");
    }

    // A reference loaded: its memory key, its line; Remove takes it off in one step;
    // Load reference… adds a file picked as the dialog would; a drag across the overview
    // loops that stretch, one step.
    let reference = wav("Finished master.wav", 0x0BAD_5EED, 0.6, 0.3, 6 * SR);
    r.load(&reference);
    assert!(r.has("1"), "its memory key");
    assert!(
        r.words
            .iter()
            .any(|(t, _)| t.starts_with("Finished master \u{b7} 0:06")),
        "the reference's line: {:?}",
        r.words
            .iter()
            .filter(|(t, _)| t.contains("master"))
            .collect::<Vec<_>>()
    );
    let second = wav("Album master.wav", 0x1234_5678, 0.3, 0.2, 3 * SR);
    cantus_ui::views::fx::comparatio::pick_for_tests(vec![second]);
    r.click(r.hits().load.center());
    assert_eq!(
        r.spec().refs.as_deref().unwrap().list.len(),
        2,
        "Load reference… adds it"
    );
    assert!(r
        .spec()
        .ir
        .as_deref()
        .unwrap()
        .path
        .ends_with("Album master.wav"));
    r.click(r.hits().memories[0].center());
    assert!(
        r.spec()
            .ir
            .as_deref()
            .unwrap()
            .path
            .ends_with("Finished master.wav"),
        "its key compares it"
    );
    r.app.undo();
    r.app.undo();
    r.frames(2);
    assert_eq!(r.spec().refs.as_deref().unwrap().list.len(), 1);
    r.click(r.hits().remove.center());
    assert!(r.spec().ir.is_none(), "Remove takes it off");
    r.app.undo();
    assert!(r.spec().ir.is_some(), "one step");
    r.frames(3);
    // The overview is 512 board points wide from x 386: 0.5 s … 4.5 s of the 6 s file.
    let o = r.hits().overview;
    let kx = o.width() / 512.0;
    let at = |t: f32| o.left() + (8.0 + 496.0 * t / 6.0) * kx;
    let from = Pos2::new(at(0.5), o.center().y);
    r.drag(from, Vec2::new(at(4.5) - at(0.5), 0.0));
    assert_eq!(r.get("sync"), 2.0, "the drag loops");
    assert!(
        (r.get("lstart") - 0.5).abs() < 0.15,
        "from {}",
        r.get("lstart")
    );
    assert!((r.get("lend") - 4.5).abs() < 0.15, "to {}", r.get("lend"));
    r.app.undo();
    assert_eq!(r.get("sync"), 0.0, "one step");
    r.frames(2);

    // Classic from the ⋯ menu: the console of before, every one of its controls here.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("comparatio"));
    assert!(!r.has("time at each loudness"), "the console of before");
    let classic = r.controls();
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on «La diferencia»: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    assert_eq!(
        r.app
            .settings
            .unit_views
            .get("comparatio")
            .map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"comparatio\""), "{kept}");

    // The next start wears it; The difference brings it back.
    let mut again = Rig::new();
    assert!(face::classic("comparatio"), "kept across starts");
    assert!(!again.has("time at each loudness"));
    again.choose("The difference");
    again.frames(2);
    assert!(!face::classic("comparatio"));
    assert!(again.has("time at each loudness"), "«La diferencia» again");
}

/// The engine's output over `blocks` blocks of 512, answering it as the app does between
/// blocks.
fn play(r: &mut Rig, proc: &mut cantus_engine::Processor, blocks: usize) {
    let mut out = vec![0f32; 512 * 2];
    for _ in 0..blocks {
        out.iter_mut().for_each(|x| *x = 0.0);
        proc.process(&mut out, 2);
        r.app.engine.poll();
    }
}

/// The readings as the towers print them: a true minus, one decimal.
fn reading(v: f32) -> String {
    let v = if v.abs() < 0.05 { 0.0 } else { v };
    if v < 0.0 {
        format!("\u{2212}{:.1}", -v)
    } else {
        format!("{v:.1}")
    }
}

/// Through the real engine: a mix imported on its track, Comparatio on the master with a
/// reference loaded. The towers' readings are the unit's telemetry, the distribution its
/// short-term histogram; stopped, the face holds and rests.
#[test]
fn the_towers_read_what_the_engine_measures() {
    let _turn = turn();
    cantus_ui::views::fx::unit_view::set_view("comparatio", "difference");
    let mut p = Project::empty("Comparatio");
    p.tempo_bpm = 120.0;
    let (mut r, mut proc) = Rig::with(p, Some(()));
    let mix = wav("mix.wav", 0x5EED_0001, 0.08, 0.25, 8 * SR);
    assert_eq!(r.app.import_audio(&[mix], Ticks::ZERO, None), 1, "imported");
    let track = r.app.project().tracks[0].id;
    r.app.add_strips_up_to(1);
    if r.app.project().track(track).unwrap().strip.is_none() {
        let s = r.app.project().strips[0].id;
        r.app.route_track(track, Some(s));
    }
    r.app.add_effect(StripId::MASTER, EffectKind::Reference);
    r.strip = StripId::MASTER;
    r.fx = r.app.project().master.effects.last().unwrap().id;
    r.frames(2);
    r.app.open_effect_editor(r.strip, r.fx);
    r.app.fx.pos = Some(Pos2::new(20.0, 20.0));
    r.frames(3);
    let reference = wav("Radio single.wav", 0x0BAD_5EED, 0.6, 0.30, 8 * SR);
    r.load(&reference);
    r.app.seek(Ticks::ZERO);
    r.app.sync_engine();
    proc.settle();
    r.app.toggle_play();
    for _ in 0..50 {
        play(&mut r, &mut proc, 6);
        r.frames(1);
    }
    assert!(!r.at_rest, "playing: the face wants frames");
    let tel = r.app.fx_telemetry_of(r.fx, EffectKind::Reference);
    let pic = &r.app.fx.comparatio.pic;
    use cantus_engine::fx::comparatio::t;
    assert_eq!(
        pic.mix[R_INTEGRATED],
        tel[t::MIX + R_INTEGRATED],
        "the tower's integrated is the unit's"
    );
    assert!(pic.mix[R_INTEGRATED].is_finite(), "measured");
    assert!(
        pic.reference[R_INTEGRATED].is_finite(),
        "the reference measured as it plays"
    );
    let mix_hist: f32 = pic.mix_hist.iter().sum();
    assert!(
        mix_hist > 0.0,
        "the distribution is the short-term histogram"
    );
    let (short, integ, tp) = (
        pic.mix[R_SHORT],
        pic.mix[R_INTEGRATED],
        pic.reference[R_TRUE_PEAK],
    );
    r.frames(1);
    for v in [short, integ, tp] {
        let w = reading(v);
        assert!(r.has(&w), "«{w}» on a tower");
    }
    assert!(
        r.words
            .iter()
            .any(|(t, _)| t.starts_with("Lowered") || t.starts_with("Raised")),
        "the match under the reference's tower"
    );

    // Stopped: the blocks still run, the short-term window empties (3 s) and the measures
    // settle; then the face holds and rests.
    r.app.toggle_play();
    for _ in 0..160 {
        play(&mut r, &mut proc, 4);
        r.frames(1);
    }
    let held: Vec<String> = r.words.iter().map(|(t, _)| t.clone()).collect();
    for _ in 0..20 {
        play(&mut r, &mut proc, 4);
        r.frames(1);
    }
    let now: Vec<String> = r.words.iter().map(|(t, _)| t.clone()).collect();
    assert_eq!(now, held, "the towers hold (ADR 0192)");
    assert!(r.at_rest, "at rest, the face asks for no frame");
}
