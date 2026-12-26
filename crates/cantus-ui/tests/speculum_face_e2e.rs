//! Speculum's meter bridge end to end (round 51's second batch, ADR 0190's way), on the boot
//! path: an app made by `CantusApp::assemble`, Speculum inserted on a strip and its editor
//! opened as a user opens it, drawn by the app's own frame:
//!
//! - the meter bridge is the face with nothing chosen, and every setting of the unit is on
//!   it — the six views as push-buttons, FFT, Average, Slope, Channel, Floor and Peak hold
//!   (the spectrum's views), Sync, Length and Window (the oscilloscope's), the integrated
//!   loudness's reset (the loudness view's) and Target in every view — each change undone
//!   in one step; the summary line says the settings;
//! - the glass reads what was measured: a known tone's peak and RMS per channel, the
//!   integrated loudness as the big number and its distance to the target, left alone up
//!   the left diagonal of the goniometer; the bridge's readings are the analysis's; with no
//!   new frames nothing is remade and the face rests (ADR 0192);
//! - through the real engine, the bridge moves while the song plays and rests when it stops;
//! - *Classic* in the ⋯ menu brings the tabs and cards of before, kept in `settings.json`
//!   and worn by the next start; *The meter bridge* brings it back; with *Units wear their
//!   own faces* off the menu offers no face (docking stays).
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::speculum::{self, bridge::Hits, glass};
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1600.0, 1000.0);
/// The hero's printed name in the overview: only the meter bridge has it.
const TITLE: &str = "Spectrum over spectrogram";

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
    /// The app as it starts, Speculum added to a track and its editor open.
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
        app.add_effect(strip, EffectKind::Analyzer);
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
        self.app.fx.speculum.face.hits
    }

    /// A click on `at` sets `key` to `want`, undone in one step.
    fn pick(&mut self, at: Rect, key: &str, want: f32) {
        let before = self.get(key);
        self.click(at.center());
        assert_eq!(self.get(key), want, "{key} by its key");
        if before != want {
            self.app.undo();
            assert_eq!(self.get(key), before, "{key} undone in one step");
            self.app.redo();
        }
        self.frames(1);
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
        let more = self.app.fx.speculum.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }

    /// `secs` of a sine of `amp` at `hz` on the left (and `right` times it on the right),
    /// measured as the engine's frames are.
    fn tone(&mut self, hz: f32, amp: f32, right: f32, secs: f32) {
        let n = (48_000.0 * secs) as usize;
        let block = 1_024;
        let mut start = 0;
        while start < n {
            let len = block.min(n - start);
            let l: Vec<f32> = (start..start + len)
                .map(|i| {
                    let t = i as f32 / 48_000.0;
                    amp * cantus_dsp::math::sin(std::f32::consts::TAU * ((hz * t) % 1.0))
                })
                .collect();
            let r: Vec<f32> = l.iter().map(|x| x * right).collect();
            speculum::feed(&mut self.app, &l, &r);
            start += len;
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
fn the_meter_bridge_holds_every_setting_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(
        !face::classic("speculum"),
        "the meter bridge with nothing chosen"
    );
    assert!(r.has(TITLE), "the meter bridge is shown");
    assert!(r.has("Loudness and stereo") && r.has("now"), "its words");
    assert!(
        r.has("Play the song: Speculum shows what passes through it"),
        "nothing measured yet: it says why"
    );

    // The summary line is the settings'.
    for (k, v) in [
        ("fft", 2.0),
        ("chan", 1.0),
        ("floor", 2.0),
        ("avg", 500.0),
        ("slope", 3.0),
        ("target", -23.0),
    ] {
        r.set(k, v);
    }
    r.frames(2);
    assert!(
        r.has("SIDE \u{b7} FFT 4k \u{b7} AVERAGE 500 ms \u{b7} SLOPE 3.0 dB/OCT \u{b7} FLOOR \u{2212}120 dB"),
        "the summary line: {:?}",
        r.words.iter().map(|w| &w.0).collect::<Vec<_>>()
    );
    assert!(r.has("\u{2212}23"), "the target's red mark");
    assert!(r.has("\u{2212}23") && r.has("LUFS"), "the target's well");

    // The six views, each by its push-button, one undo each.
    for i in [1usize, 2, 3, 4, 5, 0] {
        let at = r.hits().views[i];
        r.pick(at, "view", i as f32);
    }
    // The spectrum's settings: FFT 2k … 16k, the channels, the floors, the peak hold.
    for (i, v) in [(0usize, 1.0), (3, 4.0), (2, 3.0)] {
        let at = r.hits().fft[i];
        r.pick(at, "fft", v);
    }
    for i in [0usize, 2, 3, 4, 1] {
        let at = r.hits().chan[i];
        r.pick(at, "chan", i as f32);
    }
    for i in [0usize, 1] {
        let at = r.hits().floor[i];
        r.pick(at, "floor", i as f32);
    }
    let hold = r.get("hold");
    let at = r.hits().hold;
    r.pick(at, "hold", 1.0 - hold);
    let h = r.hits();
    for (rect, key) in [(h.avg, "avg"), (h.slope, "slope"), (h.target, "target")] {
        r.nudge(rect, key);
    }
    let spectrum = r.controls();
    for name in [
        "View",
        "FFT size",
        "Averaging",
        "Slope",
        "Channel",
        "Floor",
        "Peak hold",
        "Loudness target",
    ] {
        assert!(
            spectrum.contains(name),
            "{name} on the meter bridge: {spectrum:?}"
        );
    }

    // The oscilloscope's: Free and its window; Beat and its length — the other greyed.
    let at = r.hits().views[3];
    r.pick(at, "view", 3.0);
    let at = r.hits().sync[0];
    r.pick(at, "sync", 0.0);
    let window = r.hits().window;
    r.nudge(window, "ms");
    let before = r.get("beats");
    let at = r.hits().beats[4];
    r.click(at.center());
    assert_eq!(r.get("beats"), before, "the length is greyed while free");
    let at = r.hits().sync[2];
    r.pick(at, "sync", 2.0);
    let at = r.hits().beats[4];
    r.pick(at, "beats", 4.0);
    let scope = r.controls();
    for name in ["Scope sync", "Scope length", "Loudness target"] {
        assert!(scope.contains(name), "{name} on the scope's row: {scope:?}");
    }

    // The loudness view: the reset starts the integrated loudness over.
    let at = r.hits().views[5];
    r.pick(at, "view", 5.0);
    r.tone(1_000.0, 0.25, 1.0, 2.5);
    r.frames(2);
    assert!(r.has("0:02"), "two seconds measured");
    let at = r.hits().reset;
    r.click(at.center());
    assert!(r.has("0:00"), "the reset starts it over");
    assert!(
        r.app.fx.speculum.face.shown.integrated.is_none(),
        "no integrated loudness after the reset"
    );

    // Classic from the ⋯ menu: the tabs and cards of before, kept.
    let at = r.hits().views[0];
    r.pick(at, "view", 0.0);
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("speculum"));
    assert!(!r.has(TITLE), "the cards, not the meter bridge");
    assert!(r.has("Oscilloscope"), "Classic's overview");
    assert_eq!(
        r.app
            .settings
            .unit_views
            .get("speculum")
            .map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"speculum\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("speculum"), "kept across starts");
    assert!(!again.has(TITLE));
    again.choose("The meter bridge");
    again.frames(2);
    assert!(!face::classic("speculum"));
    assert!(again.has(TITLE), "the meter bridge again");

    // With faces off: the cards, no face to choose, the dock still offered.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has(TITLE));
    let more = again.app.fx.speculum.chrome.more_button.expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The meter bridge").is_none(), "no face rows");
    assert!(again.has("Dock in the workspace"), "docking stays");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// The glass reads what was measured: a known tone, left louder than right.
#[test]
fn the_glass_reads_what_it_measures_and_rests_when_nothing_comes() {
    let mut r = Rig::new();
    r.set("target", -14.0);
    // A 1 kHz sine at −6 dBFS on the left, −12 dBFS on the right (in phase).
    r.tone(1_000.0, 0.5, 0.5, 3.0);
    r.frames(1);
    assert!(
        r.app.fx.speculum.face.live(),
        "frames came: the glass moves"
    );
    let shown = r.app.fx.speculum.face.shown;
    let pk = shown.peak[0].expect("a left peak");
    assert!((pk + 6.02).abs() < 0.1, "left peak {pk}");
    let rms = shown.rms[0].expect("a left RMS");
    assert!((rms + 9.03).abs() < 0.1, "left RMS {rms}");
    let pr = shown.peak[1].expect("a right peak");
    assert!((pr + 12.04).abs() < 0.1, "right peak {pr}");
    assert!(
        r.has("\u{2212}6.0\u{a0}/\u{a0}\u{2212}9.0"),
        "the left row's words: {:?}",
        r.words.iter().map(|w| &w.0).collect::<Vec<_>>()
    );
    assert!(
        r.has("\u{2212}12.0\u{a0}/\u{a0}\u{2212}15.1"),
        "the right row's words"
    );
    let c = shown.correlation.expect("a correlation");
    assert!((c - 1.0).abs() < 1e-3, "in phase: {c}");
    assert!(r.has("+1.00"), "the correlation's words");
    // The integrated loudness as the big number, its distance to the target in words.
    let i = shown.integrated.expect("integrated after three seconds");
    let mut big = String::new();
    glass::minus(&mut big, i, 1);
    assert!(r.has(&big), "the big number {big}");
    let d = ((i + 14.0) * 10.0).round() / 10.0;
    let line = if d < 0.0 {
        format!("{:.1} LU under the target", -d)
    } else {
        format!("{d:.1} LU over the target")
    };
    assert!(r.has(&line), "{line}");
    for v in [shown.momentary, shown.short_term, shown.true_peak] {
        let mut w = String::new();
        glass::minus(&mut w, v.expect("measured"), 1);
        assert!(r.has(&w), "the reading {w}");
    }

    // With no new frames nothing is remade, and the face rests.
    let rows = r.app.fx.speculum.face.gram.made_rows();
    assert!(rows.is_some_and(|n| n > 0), "the spectrogram's picture");
    r.frames(8);
    assert_eq!(
        r.app.fx.speculum.face.gram.made_rows(),
        rows,
        "no new frames, no new picture (ADR 0192)"
    );
    assert!(
        !r.app.fx.speculum.face.live(),
        "at rest, the face asks for no frame"
    );

    // Left alone goes up the left diagonal, under its «L».
    r.tone(500.0, 0.5, 0.0, 0.2);
    r.frames(1);
    let v = speculum::take_view(&mut r.app).expect("measured");
    assert_eq!(
        glass::readings(&v),
        r.app.fx.speculum.face.shown,
        "the bridge reads the analysis"
    );
    let mut left = 0;
    for (mid, side) in v.analysis.vector_points().skip(2_048) {
        let p = glass::vector_at(mid, side);
        if mid.abs() > 0.05 {
            assert!(
                (p.x < 0.0) == (mid > 0.0) && (p.y < 0.0) == (mid > 0.0),
                "({mid}, {side}) at {p:?}"
            );
            left += 1;
        }
    }
    assert!(left > 100, "the left's frames: {left}");
}

/// Through the real engine: a band's first part, Speculum on its strip. The bridge moves
/// while the song plays and rests when it stops.
#[test]
fn through_the_engine_the_bridge_moves_with_the_song_and_rests_when_it_stops() {
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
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
    for i in 0..40 {
        let out = heard(&mut proc, 4);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (40 - 1 - i) * 4 * 512 < 96_000 {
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
    let measured = speculum::measured(&r.app, r.fx).expect("shown");
    assert!(measured > 48_000, "the frames came: {measured}");
    assert!(
        r.app.fx.speculum.face.live(),
        "playing: the face wants frames"
    );
    let shown = r.app.fx.speculum.face.shown;
    assert!(
        shown.momentary.is_some(),
        "the momentary loudness: {shown:?}"
    );
    assert!(shown.peak[0].is_some(), "the peak");
    // Stopped: the glass falls for a few seconds of silence, then rests.
    r.app.toggle_play();
    for _ in 0..60 {
        heard(&mut proc, 8);
        r.frames(1);
    }
    r.frames(8);
    assert!(
        !r.app.fx.speculum.face.live(),
        "stopped, the face asks for no frame"
    );
}
