//! Flexus's fan end to end (round 51's third batch, ADR 0190's way), on the boot path: an
//! app made by `CantusApp::assemble`, Flexus inserted on a strip and its editor opened as a
//! user opens it, drawn by the app's own frame:
//!
//! - the fan is the face with nothing chosen, and every control of the editor is on it —
//!   Depth and Feedback, the Sweep's bat toggle with the controls of each way (LFO: rate or
//!   note value, clock, shape, stereo phase; Envelope: attack, release, sensitivity; Manual:
//!   position), through zero, invert, the plain delay (greyed through zero), mix and output
//!   — each change undone in one step; its words are the parameters' («Reach ±4.0 ms»,
//!   «Peaks: feedback +40 %») and the notches the needle lights are the comb's law;
//! - through the real engine, the needle is the unit's telemetry (the wet's delay against
//!   the dry), its ghosts where the LFO carried it from; when the sound stops it holds and
//!   the face asks for no frame (ADR 0106);
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn by
//!   the next start; *The fan* brings it back; with *Units wear their own faces* off the menu
//!   offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::flexus::fan::{Hits, Now};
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
    /// The app's words with no editor open (painted under the window).
    under: Vec<(String, Rect)>,
}

impl Rig {
    /// The app as it starts, Flexus added to a track and its editor open.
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
        app.add_effect(strip, EffectKind::Flanger);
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
            under: Vec::new(),
        };
        // The app's own words, under where the window opens.
        r.frames(3);
        r.under = std::mem::take(&mut r.words);
        r.app.open_effect_editor(strip, fx);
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

    /// No two words of the face overlap (their glyph rows), in whatever state it is in:
    /// the words test holds the default state; this one each way of the sweep.
    fn apart(&self, state: &str) {
        let h = self.hits();
        let body = h
            .tube
            .union(h.depth)
            .union(h.fb)
            .union(h.out)
            .union(h.mode[2]);
        let face: Vec<&(String, Rect)> = self
            .words
            .iter()
            .filter(|(t, r)| !t.trim().is_empty() && body.expand(12.0).contains(r.center()))
            .filter(|w| !self.under.contains(w))
            .collect();
        let row = |r: &Rect| r.shrink2(Vec2::new(0.5, r.height() * 0.25));
        for (i, (a, ra)) in face.iter().enumerate() {
            for (b, rb) in &face[i + 1..] {
                let x = row(ra).intersect(row(rb));
                assert!(
                    !(x.width() > 0.5 && x.height() > 0.5),
                    "{state}: «{a}» {ra:?} on «{b}» {rb:?}"
                );
            }
        }
    }

    fn hits(&self) -> Hits {
        self.app.fx.flexus.fan.hits
    }

    fn now(&self) -> Now {
        self.app.fx.flexus.fan.now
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
        let more = self.app.fx.flexus.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        // The menu is painted last, over the face .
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

/// A notch as the gutter names it: the first with its unit.
fn gutter(f: f32, first: bool) -> String {
    let mut s = if f >= 1_000.0 {
        let t = format!("{:.2}k", f / 1_000.0);
        t.replace(".00k", "k")
    } else {
        format!("{f:.0}")
    };
    if first {
        s.push_str(" Hz");
    }
    s
}

#[test]
fn the_fan_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(!face::classic("flexus"), "the fan with nothing chosen");
    assert!(
        r.has("The comb across the sweep") && r.has("0 · dry"),
        "the tube is shown"
    );
    assert!(r.has("Sweep") && r.has("Path") && r.has("FLEXUS"));

    // Its words are the parameters'.
    for (k, v) in [
        ("mode", 0.0),
        ("tz", 1.0),
        ("invert", 0.0),
        ("mix", 0.5),
        ("depth", 8.0),
        ("fb", 0.4),
        ("rate", 0.3),
        ("sync", 0.0),
    ] {
        r.set(k, v);
    }
    r.frames(2);
    assert!(
        r.has("Reach ±4.0 ms") && r.has("round the dry"),
        "the reach"
    );
    assert!(r.has("Peaks: feedback +40 %"), "the feedback's legend");
    assert!(r.has("← the wet ahead of the dry") && r.has("the wet behind the dry →"));
    assert!(
        r.has("Set by") && r.has("through zero"),
        "the delay set by through zero"
    );
    // Before a block, the LFO's start: the wet on the dry, its ghosts where it came from.
    let now = r.now();
    assert!(!now.heard, "no block yet: the sweep's start");
    assert_eq!(now.tau, 0.0, "{now:?}");
    assert_eq!(now.count, 0, "at the crossing no notch under 20 kHz");
    assert!(r.has("Now +0.00 ms · no notch under 20 kHz"));
    assert_eq!(
        now.ghost_count, 3,
        "three ghosts behind the needle: {now:?}"
    );
    // The hand holds it where it says: ±4 ms × (2 × 0.8 − 1) = +2.40 ms.
    r.set("mode", 2.0);
    r.set("manual", 0.8);
    r.frames(2);
    // The needle and the notches it lights: the comb's law at its delay (odd multiples of
    // 1/2τ: the wet the right way up, the feedback below the mix).
    let now = r.now();
    assert!((now.tau - 2.4).abs() < 1e-4, "{now:?}");
    assert_eq!(now.ghost_count, 0, "the hand leaves no trail");
    let every = 1_000.0 / now.tau.abs();
    assert!(
        r.has(&format!(
            "Now {}{:.2} ms · a notch every {every:.0} Hz",
            if now.tau < 0.0 { '\u{2212}' } else { '+' },
            now.tau.abs()
        )),
        "the reading: {now:?}"
    );
    assert!(now.count >= 1);
    for (i, f) in now.notches[..now.count].iter().enumerate() {
        let want = (2 * i + 1) as f32 * 1_000.0 / (2.0 * now.tau.abs());
        assert!((f / want - 1.0).abs() < 1e-3, "notch {i}: {f} vs {want}");
        assert!(
            r.has(&gutter(*f, i == 0)),
            "the notch {} named",
            gutter(*f, i == 0)
        );
    }
    // Upside down, the notches fall on whole multiples of 1/τ.
    r.set("invert", 1.0);
    r.frames(2);
    let now = r.now();
    let want = 1_000.0 / now.tau.abs();
    assert!((now.notches[0] / want - 1.0).abs() < 1e-3, "{now:?}");
    r.set("invert", 0.0);
    // At mix 0 the comb is gone and the tube says so.
    r.set("mix", 0.0);
    r.frames(2);
    assert_eq!(r.now().count, 0);
    assert!(r.has("Mix is 0 %: the sound passes untouched"));
    r.set("mix", 0.5);
    r.set("mode", 0.0);
    r.frames(2);

    // The LFO's controls: the clock's bat (Sync: the note value), the shapes, the knobs.
    for i in [0usize, 1] {
        r.click(r.hits().shapes[i].center());
        assert_eq!(r.get("shape"), i as f32, "shape {i}");
    }
    r.click(r.hits().clock[1].center());
    assert_eq!(r.get("sync"), 1.0);
    r.app.undo();
    assert_eq!(r.get("sync"), 0.0, "one step");
    r.frames(1);
    r.click(r.hits().clock[1].center());
    r.apart("Sync");
    let rate = r.hits().rate;
    r.nudge(rate, "div");
    let mut seen = r.controls();
    r.click(r.hits().clock[0].center());
    assert_eq!(r.get("sync"), 0.0);
    let h = r.hits();
    for (rect, key) in [
        (h.rate, "rate"),
        (h.spread, "spread"),
        (h.depth, "depth"),
        (h.fb, "fb"),
        (h.mix, "mix"),
        (h.out, "out"),
    ] {
        r.nudge(rect, key);
    }
    seen.extend(r.controls());
    // The delay is greyed through zero; off, it turns.
    let before = r.get("delay");
    let delay = r.hits().delay;
    r.drag(delay.center(), Vec2::new(0.0, -70.0));
    assert_eq!(r.get("delay"), before, "Delay greyed through zero");
    r.click(r.hits().tz[0].center());
    assert_eq!(r.get("tz"), 0.0, "through zero off");
    r.frames(1);
    assert!(r.has("behind the dry") && !r.has("← the wet ahead of the dry"));
    r.apart("plain");
    let delay = r.hits().delay;
    r.nudge(delay, "delay");
    seen.extend(r.controls());
    r.app.undo();
    assert_eq!(r.get("tz"), 1.0, "one step");
    r.frames(1);
    r.click(r.hits().invert[1].center());
    assert_eq!(r.get("invert"), 1.0);
    r.click(r.hits().invert[0].center());
    assert_eq!(r.get("invert"), 0.0);

    // The Sweep's bat: Envelope shows its three, and only them; Manual its one.
    r.click(r.hits().mode[1].center());
    assert_eq!(r.get("mode"), 1.0);
    assert!(r.hits().rate == Rect::NOTHING, "the LFO's controls gone");
    assert!(r.has("Playing harder") && r.has("sweeps further."));
    r.apart("Envelope");
    let h = r.hits();
    for (rect, key) in [(h.att, "att"), (h.rel, "rel"), (h.sens, "sens")] {
        r.nudge(rect, key);
    }
    seen.extend(r.controls());
    r.click(r.hits().mode[2].center());
    assert_eq!(r.get("mode"), 2.0);
    assert!(!r.has("Playing harder"));
    r.apart("Manual");
    let manual = r.hits().manual;
    r.nudge(manual, "manual");
    seen.extend(r.controls());
    // The nut steps on: Manual → LFO, one undo step.
    r.click(r.hits().mode_nut.center());
    assert_eq!(r.get("mode"), 0.0, "the nut steps to the next place");
    r.app.undo();
    assert_eq!(r.get("mode"), 2.0);
    r.set("mode", 0.0);
    r.frames(2);
    for name in [
        "Depth",
        "Feedback",
        "Sweep by",
        "Rate",
        "Note value",
        "Sync",
        "Shape",
        "Stereo phase",
        "Attack",
        "Release",
        "Sensitivity",
        "Position",
        "Through zero",
        "Invert wet",
        "Delay",
        "Mix",
        "Output",
    ] {
        assert!(seen.contains(name), "{name} on the fan: {seen:?}");
    }

    // Classic from the ⋯ menu: the cards of before, every one of their controls on the fan.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("flexus"));
    assert!(
        !r.has("The comb across the sweep"),
        "the cards, not the fan"
    );
    assert!(r.has("The comb now"));
    let mut classic = r.controls();
    for mode in [1.0, 2.0, 0.0] {
        r.set("mode", mode);
        classic.extend(r.controls());
    }
    r.click(r.app.fx.flexus.chrome.more_button.unwrap().center());
    r.frames(1);
    r.click(Pos2::new(5.0, 5.0));
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the fan: {classic:?} vs {seen:?}"
    );
    assert_eq!(
        r.app.settings.unit_views.get("flexus").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"flexus\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("flexus"), "kept across starts");
    assert!(!again.has("The comb across the sweep"));
    again.choose("The fan");
    again.frames(2);
    assert!(!face::classic("flexus"));
    assert!(again.has("The comb across the sweep"), "the fan again");

    // With faces off: the cards, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has("The comb across the sweep"));
    let more = again.app.fx.flexus.chrome.more_button.expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The fan").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// Through the real engine: a band's first part, Flexus on its strip. The needle is the
/// unit's telemetry (the wet's delay against the dry), its ghosts where the LFO carried it
/// from, its lit notches the comb's law there; stopped, it holds and the face rests.
#[test]
fn the_needle_reads_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("flexus", "fan");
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
        ("mode", 0.0),
        ("tz", 1.0),
        ("invert", 0.0),
        ("mix", 0.5),
        ("depth", 8.0),
        ("fb", 0.4),
        ("rate", 1.0),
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
        let now = r.now();
        if now.heard {
            places.push(now.tau);
        }
    }
    assert!(loud > 1e-3, "the part plays");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    assert!(
        places.len() > 10,
        "the needle is the telemetry's: {places:?}"
    );
    assert!(
        places.windows(2).any(|w| w[0] != w[1]),
        "the needle moves with the LFO: {places:?}"
    );
    assert!(
        places.iter().all(|t| t.abs() <= 4.0 + 1e-3),
        "inside the reach: {places:?}"
    );
    let tel = r.app.fx_telemetry_of(r.fx, EffectKind::Flanger);
    let now = r.now();
    assert_eq!(
        now.tau,
        tel[cantus_dsp::flexus::T_DELAY_MS],
        "the needle is the delay the unit sends"
    );
    assert_eq!(now.ghost_count, 3, "the LFO's ghosts: {now:?}");
    for (i, f) in now.notches[..now.count].iter().enumerate() {
        let want = (2 * i + 1) as f32 * 1_000.0 / (2.0 * now.tau.abs());
        assert!((f / want - 1.0).abs() < 1e-3, "notch {i}: {f} vs {want}");
    }
    assert!(r.app.fx.flexus.fan.live(), "playing: the face wants frames");
    // Stopped: once the tails have died (the envelope's release settles too) the unit rests
    // and sends nothing new — with blocks still running, the needle holds and the face
    // rests (ADR 0106).
    r.app.toggle_play();
    heard(&mut proc, 1_200);
    r.frames(1);
    let held = r.now();
    for _ in 0..20 {
        heard(&mut proc, 4);
        r.frames(1);
    }
    assert_eq!(r.now(), held, "the tube holds (ADR 0106)");
    assert!(
        !r.app.fx.flexus.fan.live(),
        "at rest, the face asks for no frame"
    );
}
