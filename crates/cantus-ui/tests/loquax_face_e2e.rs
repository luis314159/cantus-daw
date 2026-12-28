//! Loquax's seam end to end (round 51's sixth batch, ADR 0190's way), on the boot path: an
//! app made by `CantusApp::assemble`, Loquax inserted on a strip and its editor opened as a
//! user opens it, drawn by the app's own frame:
//!
//! - the seam is the face with nothing chosen, and every control of the editor is on it —
//!   the deck's thirty knobs and six rockers, each change undone in one step; the band
//!   levels are drawn across the upper half as before, one stroke one step;
//! - through the real engine, the glass lights the bands the voice speaks through, draws
//!   what the robot's drone gives each band and lights its note on the keyboard; when the
//!   sound stops the picture settles and the face asks for no frame (ADR 0106);
//! - *Classic* in the ⋯ menu brings the display and cards of before, kept in
//!   `settings.json` and worn by the next start; *The seam* brings it back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::loquax::costura::{self, Hits};
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1800.0, 1200.0);
/// Words only the seam prints (the carrier's half's caption).
const SEAM: &str = "What the carrier gives each band";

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

/// The tests take turns: they share the settings file, as two windows of Cantus do.
fn turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    TURN.lock().unwrap_or_else(|e| e.into_inner())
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
    /// The app as it starts, Loquax added to a track at its defaults and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, Loquax (at its defaults: a neutral insert) on its
    /// first track's strip, its editor open; the engine's processor to play it.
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
        app.settings.insert_neutral = true;
        app.add_effect(strip, EffectKind::Vocoder);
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
        r.app.fx.pos = Some(Pos2::new(10.0, 10.0));
        r.frames(4);
        (r, proc)
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.t += 1.0 / 60.0;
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

    fn all(&self) -> Vec<&str> {
        self.words.iter().map(|(t, _)| t.as_str()).collect()
    }

    fn hits(&self) -> Hits {
        self.app.fx.loquax.costura.hits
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
        let more = self.app.fx.loquax.chrome.more_button.expect("the ⋯ key");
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
fn the_seam_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let _t = turn();
    let mut r = Rig::new();
    assert!(!face::classic("loquax"), "the seam with nothing chosen");
    assert_eq!(
        cantus_ui::views::fx::frame::designed_size(EffectKind::Vocoder),
        Vec2::new(1340.0, 900.0),
        "the board's window"
    );
    for w in [
        SEAM,
        "The bands, lit by the voice",
        "Formant +0.0 st",
        "Bands 32 \u{b7} order 6",
        "100 Hz",
        "1 kHz",
        "Voice",
        "Carrier",
        "This track",
        "Consonant",
        "Hold",
        "Robot",
        "The synthesiser, played by notes",
        "Voices sounding 0",
        "Followers",
        "Attack",
        "Release",
        "Off",
        "On",
        "Character",
        "Formant",
        "Band shift",
        "Tilt",
        "Flatten",
        "Spread",
        "Consonants",
        "Sibilance",
        "Corner",
        "When",
        "Always",
        "Noise",
        "Who speaks",
        "Sidechain",
        "Synthesiser",
        "Both",
        "Through",
        "Oscillators",
        "Saw",
        "Pulse",
        "Width",
        "Octave",
        "Unison",
        "Copies",
        "Detune",
        "Envelope",
        "Level",
        "Note",
        "Gate",
        "Bands",
        "Lowest",
        "Highest",
        "Slope",
        "Order 4",
        "Order 6",
        "Order 8",
        "Output",
        "Mix",
        "\u{2212}40",
    ] {
        assert!(r.has(w), "«{w}» on the seam: {:?}", r.all());
    }
    // The synthesiser at its defaults sounds a saw: the carrier's half is drawn.
    assert!(
        r.app.fx.loquax.costura.drawn.carrier.is_some(),
        "the carrier's bands drawn"
    );

    // The deck's knobs: each dragged, one undo step each.
    let h = r.hits();
    let keys: Vec<&str> = costura::knob_keys().collect();
    assert_eq!(keys.len(), 30);
    for (rect, key) in h.knobs.iter().zip(keys) {
        r.nudge(*rect, key);
    }
    let mut seen = r.controls();

    // The rockers: each face not chosen sets its parameter, one undo step each.
    let h = r.hits();
    for (key, i) in [
        ("hold", 1),
        ("sibgate", 0),
        ("src", 0),
        ("src", 2),
        ("swap", 1),
        ("robot", 1),
        ("order", 0),
        ("order", 2),
    ] {
        let face = h.rocker(key, i).unwrap_or_else(|| panic!("{key} face {i}"));
        r.press(face, key, i as f32);
    }
    seen.extend(r.controls());

    // The band levels drawn across the upper half: one stroke near the top raises the bands
    // it crosses; one undo step puts them all back.
    let lane = r.hits().lane;
    assert!(lane.is_positive(), "the lane drawn");
    r.drag(
        lane.left_top() + Vec2::new(20.0, 6.0),
        Vec2::new(lane.width() * 0.4, 0.0),
    );
    let raised = (0..32).filter(|i| r.get(&format!("b{i}")) > 6.0).count();
    assert!(
        raised >= 4,
        "the stroke drew the bands it crossed: {raised}"
    );
    r.app.undo();
    assert!(
        (0..32).all(|i| r.get(&format!("b{i}")) == 0.0),
        "one stroke, one undo step"
    );
    r.frames(2);

    // Classic from the ⋯ menu: the display and cards of before, every one of their
    // controls on the seam.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("loquax"));
    assert!(!r.has(SEAM), "the cards, not the seam");
    let classic = r.controls();
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the seam: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    assert_eq!(
        r.app.settings.unit_views.get("loquax").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"loquax\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("loquax"), "kept across starts");
    assert!(!again.has(SEAM));
    again.choose("The seam");
    again.frames(2);
    assert!(!face::classic("loquax"));
    assert!(again.has(SEAM), "the seam again");
}

/// Through the real engine: a band's part speaks through Loquax with the robot's drone as
/// the carrier. The glass lights the bands it speaks through, draws the drone's share of
/// each band and lights its note; stopped, the picture settles and the face rests.
#[test]
fn the_seam_reads_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    let _t = turn();
    set_view("loquax", "costura");
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    // The seam whatever the settings file kept (the other test may have stopped on
    // Classic).
    set_view("loquax", "costura");
    r.frames(2);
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
    r.set("mix", 1.0);
    r.set("robot", 1.0);
    r.set("bands", 16.0);
    r.frames(4);
    assert!(
        r.has("Robot drone C3"),
        "the drone's note named: {:?}",
        r.all()
    );
    assert_eq!(r.app.fx.loquax.costura.drawn.note, Some(48), "C3 lit");
    let car = r
        .app
        .fx
        .loquax
        .costura
        .drawn
        .carrier
        .expect("the drone's bands");
    // A saw's share falls with frequency: the lowest bands get more than the highest.
    assert!(car[1] > car[15], "the saw's slope: {:?}", &car[..16]);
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
    for i in 0..90 {
        let out = heard(&mut proc, 6);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (90 - 1 - i) * 6 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
    }
    assert!(loud > 1e-3, "the part speaks through it");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    assert!(
        r.app.fx.loquax.costura.live(),
        "playing: the face wants frames"
    );
    let drawn = r.app.fx.loquax.costura.drawn;
    assert_eq!(drawn.bands, 16);
    assert!(
        drawn.out[..16].iter().filter(|c| **c > 0).count() >= 4,
        "the voice lights the bands: {:?}",
        &drawn.out[..16]
    );

    // Stopped: the picture settles; past it the face holds and rests.
    r.app.toggle_play();
    for _ in 0..420 {
        heard(&mut proc, 2);
        r.frames(1);
    }
    let held = r.app.fx.loquax.costura.drawn;
    for _ in 0..4 {
        heard(&mut proc, 20);
        r.frames(1);
    }
    assert_eq!(r.app.fx.loquax.costura.drawn, held, "nothing moves at rest");
    assert!(
        !r.app.fx.loquax.costura.live(),
        "at rest, the face asks for no frame"
    );
}
