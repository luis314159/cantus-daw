//! Purus's drawers end to end (round 51's sixth batch, ADR 0190's way), on the boot path:
//! an app made by `CantusApp::assemble`, Purus inserted on a strip and its editor opened as
//! a user opens it, drawn by the app's own frame:
//!
//! - «Drawers» is the face with nothing chosen, and every control of the editor is on it —
//!   the drawers' eighteen knobs and the bench's Output, the three levers, the keys (50 Hz,
//!   60 Hz, Gentle, Set by hand, Estimated, the three Hear keys), each change undone in one
//!   step; the comb is dragged by the spectrogram's scale and the room's tail as before;
//! - through the real engine, the spectrogram fills from the slot's analyser tap while a
//!   part plays; when the sound stops the picture settles and the face asks for no frame
//!   (ADR 0192);
//! - *Classic* in the ⋯ menu brings the bench and cards of before, kept in `settings.json`
//!   and worn by the next start; *Drawers* brings it back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::purus::cajones::{self, Hits};
use cantus_ui::views::fx::purus::Act;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1800.0, 1200.0);
/// Words only the drawers print (the clicks' picture's caption).
const DRAWERS: &str = "The last six seconds";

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
    /// The app as it starts, Purus added to a track at its defaults and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, Purus (at its defaults: a neutral insert) on its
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
        app.add_effect(strip, EffectKind::Repair);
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
        self.app.fx.purus.cajones.hits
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
        let more = self.app.fx.purus.chrome.more_button.expect("the ⋯ key");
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
fn the_drawers_hold_every_control_and_the_menu_keeps_the_face_chosen() {
    let _t = turn();
    let mut r = Rig::new();
    assert!(!face::classic("purus"), "the drawers with nothing chosen");
    assert_eq!(
        cantus_ui::views::fx::frame::designed_size(EffectKind::Repair),
        Vec2::new(1340.0, 940.0),
        "the board's window"
    );
    for w in [
        DRAWERS,
        "Purus",
        "Latency 0.0 ms",
        "What is heard",
        "What is taken out",
        "Hum harmonics",
        "50 Hz",
        "1 kHz",
        "10 kHz",
        "Six seconds ago",
        "Now",
        "Hum removal",
        // The hum drawer's status under its name, which already says «Hum removal».
        "Off",
        "Click removal",
        "0 rebuilt in all",
        "Room removal",
        "Decay 0.80 s, set by hand",
        "60 Hz",
        "Gentle",
        "Hear what is removed",
        "Set by hand",
        "Estimated",
        "The notches",
        "As",
        "heard",
        "\u{d7}1",
        "\u{d7}8",
        "50 Hz \u{d7}15",
        "width 2.0 Hz",
        "depth 40 dB",
        "Clicks rebuilt",
        "Each click rebuilt",
        "from the music around it",
        "The room's tail",
        "before",
        "when on",
        "early kept",
        "Off: would take the tail down 12.0 dB",
        "0.4 s",
        "1.2 s",
        "\u{2212}60",
        "Frequency",
        "Fixed",
        "Fundamental",
        "50.00",
        "Harmonics",
        "Depth",
        "Notch width",
        "Sensitivity",
        "Crackle",
        "Reduction",
        "Decay time",
        "800",
        "Direct sound",
        "Smoothing",
        "Early",
        "Mix",
        "Output",
    ] {
        assert!(r.has(w), "«{w}» on the drawers: {:?}", r.all());
    }

    // The knobs: each dragged, one undo step each.
    let h = r.hits();
    let keys: Vec<&str> = cajones::knob_keys().collect();
    assert_eq!(keys.len(), 19);
    for (rect, key) in h.knobs.iter().zip(keys) {
        r.nudge(*rect, key);
    }
    let mut seen = r.controls();

    // The levers: each throws its module on, one undo step each.
    let h = r.hits();
    for key in cajones::lever_keys() {
        let lever = h.lever(key).unwrap_or_else(|| panic!("{key}'s lever"));
        r.press(lever, key, 1.0);
    }
    // The keys: each sets its value or switches, one undo step each.
    for (act, key, want) in [
        (Act::Set("hhz", 60.0), "hhz", 60.0),
        (Act::Toggle("hgentle"), "hgentle", 1.0),
        (Act::Toggle("hdelta"), "hdelta", 1.0),
        (Act::Toggle("cdelta"), "cdelta", 1.0),
        (Act::Set("vdecay", 1.0), "vdecay", 1.0),
        (Act::Toggle("vdelta"), "vdelta", 1.0),
    ] {
        let k = h.key(act).unwrap_or_else(|| panic!("{act:?}'s key"));
        r.press(k, key, want);
    }
    // 50 Hz and Set by hand set back what 60 Hz and Estimated set.
    r.set("hhz", 60.0);
    r.set("vdecay", 1.0);
    r.frames(2);
    let h = r.hits();
    r.press(h.key(Act::Set("hhz", 50.0)).unwrap(), "hhz", 50.0);
    r.press(h.key(Act::Set("vdecay", 0.0)).unwrap(), "vdecay", 0.0);
    r.set("hhz", 50.0);
    r.set("vdecay", 0.0);
    r.frames(2);
    seen.extend(r.controls());

    // The comb by the spectrogram's scale: with the hum removal on, a drag on the
    // fundamental's mark moves the fundamental; one undo step.
    r.set("hon", 1.0);
    r.frames(2);
    let rail = r.hits().rail;
    assert!(rail.is_positive(), "the scale drawn");
    let mark = r.hits().mark(50.0);
    let before = r.get("hhz");
    // Past egui's 6-point drag threshold (a 6-point move is still a click).
    r.drag(mark, Vec2::new(0.0, -12.0));
    assert_ne!(r.get("hhz"), before, "the comb followed: {}", r.get("hhz"));
    r.app.undo();
    assert_eq!(r.get("hhz"), before, "one drag, one undo step");
    // The room's tail: with the room removal on, a drag down it sets the reduction.
    r.set("von", 1.0);
    r.frames(2);
    let tail = r.hits().tail;
    assert!(tail.is_positive(), "the tail drawn");
    let before = r.get("vamount");
    r.drag(
        tail.center() + Vec2::new(tail.width() * 0.3, 0.0),
        Vec2::new(0.0, tail.height() * 0.2),
    );
    assert_ne!(r.get("vamount"), before, "the tail set the reduction");
    r.app.undo();
    assert_eq!(r.get("vamount"), before, "one drag, one undo step");
    r.frames(2);

    // Classic from the ⋯ menu: the bench and cards of before, every one of their controls
    // on the drawers.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("purus"));
    assert!(!r.has(DRAWERS), "the cards, not the drawers");
    let classic = r.controls();
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the drawers: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    assert_eq!(
        r.app.settings.unit_views.get("purus").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"purus\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("purus"), "kept across starts");
    assert!(!again.has(DRAWERS));
    again.choose("Drawers");
    again.frames(2);
    assert!(!face::classic("purus"));
    assert!(again.has(DRAWERS), "the drawers again");
}

/// Through the real engine: a band's part plays through Purus with its hum removal on.
/// The spectrogram fills with the part from the slot's analyser tap and the face wants
/// frames; stopped, the picture settles and the face rests.
#[test]
fn the_drawers_read_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    let _t = turn();
    set_view("purus", "cajones");
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    // The drawers whatever the settings file kept (the other test may have stopped on
    // Classic).
    set_view("purus", "cajones");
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
    r.set("hon", 1.0);
    r.frames(2);
    assert!(
        !r.has("Hum removal is off"),
        "the hum drawer says what it does"
    );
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
    for i in 0..120 {
        let out = heard(&mut proc, 6);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (120 - 1 - i) * 6 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
    }
    assert!(loud > 1e-3, "the part plays through it");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    let pic = &r.app.fx.purus.pic.0;
    assert!(
        pic.cols
            .iter()
            .any(|c| c.heard.iter().filter(|v| **v > 60).count() > 4),
        "the spectrogram filled: {} columns",
        pic.cols.len()
    );
    // Through the engine's own analyser ring the hum's notches take something out: what
    // is removed is the input less the output, not nothing.
    assert!(
        pic.cols.iter().any(|c| c.removed.iter().any(|v| *v > 0)),
        "the notches took something out of the music"
    );
    assert!(
        r.app.fx.purus.cajones.live(),
        "playing: the face wants frames"
    );

    // Stopped: the picture settles (the six seconds shown run quiet); past it the face
    // rests.
    r.app.toggle_play();
    for _ in 0..600 {
        heard(&mut proc, 2);
        r.frames(1);
    }
    for _ in 0..4 {
        heard(&mut proc, 20);
        r.frames(1);
    }
    assert!(
        !r.app.fx.purus.cajones.live(),
        "at rest, the face asks for no frame"
    );
}
