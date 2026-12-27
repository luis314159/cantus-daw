//! Latitudo's river end to end (round 51's fifth batch, ADR 0190's way), on the boot path:
//! an app made by `CantusApp::assemble`, Latitudo inserted on a strip and its editor opened
//! as a user opens it, drawn by the app's own frame:
//!
//! - the river is the face with nothing chosen, and every control of the editor is on it —
//!   Width, the image, the width by band, both tones, the mono bass, the output, Haas; the
//!   shelves' slope, the mono slope, Listen, the polarity and Haas's mode — each change
//!   undone in one step; its words are the parameters';
//! - the glass is an editor: a band's bar drags its width, a crossover's tab its frequency,
//!   the mono line pulled from the left end switches mono on there, a shelf's handle moves
//!   its corner and gain together, a double-click puts a handle back;
//! - through the real engine, the scope draws the unit's points and prints its correlation;
//!   when the sound stops it holds and the face asks for no frame (ADR 0106);
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn by
//!   the next start; *The river* brings it back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::stereo::river::Hits;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1700.0, 1000.0);
/// The river's title: only the river has it.
const RIVER: &str = "Width by frequency";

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
    /// The app as it starts, Latitudo added to a track and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, Latitudo on its first track's strip, its editor
    /// open; the engine's processor to play it.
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
        app.add_effect(strip, EffectKind::Stereo);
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

    fn double_click(&mut self, p: Pos2) {
        // A second's pause first: egui counts a click as a third (and no double-click) when
        // the click before the last came under 0.6 s ago, wherever it was.
        self.t += 1.0;
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerMoved(p)]);
        for _ in 0..2 {
            self.frame(vec![Self::button(p, true)]);
            self.frame(vec![Self::button(p, false)]);
        }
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
        self.app.fx.stereo.river.hits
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
        let more = self.app.fx.stereo.chrome.more_button.expect("the ⋯ key");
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

/// The knobs' keys, in the face's order (`river::KNOBS`).
const KNOBS: [&str; 22] = [
    "width", "mid", "side", "rot", "bal", "w_lo", "x_lo", "w_mid", "x_hi", "w_hi", "m_lo_f",
    "m_lo", "m_hi_f", "m_hi", "s_lo_f", "s_lo", "s_hi_f", "s_hi", "mono", "out", "haas",
    "haas_amt",
];

#[test]
fn the_river_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let _t = turn();
    let mut r = Rig::new();
    assert!(!face::classic("latitudo"), "the river with nothing chosen");
    for w in [
        RIVER,
        "Vectorscope",
        "Image",
        "Width by band",
        "Mid tone",
        "Side tone",
        "Mono bass",
        "Output",
        "Haas",
        "Tone",
        "Listen",
        "Mono slope",
        "× every band",
        "Corr",
        "Bal",
        "lowest in 3 s",
        "Play to see the image",
        "mono off",
        "Low",
        "Mid",
        "High",
        "Stereo",
        "Safe",
    ] {
        assert!(r.has(w), "«{w}» on the river: {:?}", r.all());
    }

    // Its words are the parameters'.
    for (k, v) in [
        ("width", 1.5),
        ("bal", -0.4),
        ("mono", 120.0),
        ("haas", 12.0),
    ] {
        r.set(k, v);
    }
    r.frames(2);
    assert!(r.has("150") && r.has("%"), "Width's well: {:?}", r.all());
    assert!(r.has("−40"), "Balance's well");
    assert!(r.has("mono below 120 Hz"), "the mono line's word");
    assert!(r.has("12.0") && r.has("ms"), "Haas's well");
    for _ in 0..4 {
        r.app.undo();
    }
    r.frames(2);
    assert_eq!(r.get("width"), 1.0);
    assert!(r.has("mono off"));

    // The knobs: each dragged, one undo step each. Amount answers in Mono-safe only, with a
    // delay set.
    r.set("haas_mode", 2.0);
    r.set("haas", 12.0);
    r.frames(2);
    let h = r.hits();
    for (rect, key) in h.knobs.iter().zip(KNOBS) {
        r.nudge(*rect, key);
    }
    let mut seen = r.controls();
    r.app.undo();
    r.app.undo();
    r.frames(2);
    assert_eq!((r.get("haas_mode"), r.get("haas")), (0.0, 0.0));

    // Off Mono-safe, Amount is drawn dimmed and does not move.
    let amt = r.hits().knobs[21];
    let before = r.get("haas_amt");
    r.drag(amt.center(), Vec2::new(0.0, -60.0));
    assert_eq!(r.get("haas_amt"), before, "Amount waits for Mono-safe");

    // The keys: each sets its parameter, one undo step each.
    let h = r.hits();
    r.press(h.tone_slope[1], "tone_slope", 1.0);
    r.press(h.mono_slope[0], "mono_slope", 0.0);
    r.press(h.mono_slope[3], "mono_slope", 3.0);
    r.press(h.listen[1], "listen", 1.0);
    r.press(h.listen[2], "listen", 2.0);
    r.press(h.polarity[0], "swap", 1.0);
    r.press(h.polarity[1], "inv_l", 1.0);
    r.press(h.polarity[2], "inv_r", 1.0);
    r.press(h.haas_mode[1], "haas_mode", 1.0);
    r.press(h.haas_mode[2], "haas_mode", 2.0);
    seen.extend(r.controls());

    // The glass: a band's bar drags its width (100 % is `half` above the centre).
    let h = r.hits();
    assert_eq!(r.app.fx.stereo.river.now.scale, 1.0);
    r.drag(h.bands[2], Vec2::new(0.0, -0.5 * h.half));
    assert!(
        (r.get("w_hi") - 1.5).abs() < 0.02,
        "the high band dragged to 150 %: {}",
        r.get("w_hi")
    );
    // A double-click puts it back at 100 %.
    let bar = r.hits().bands[2];
    r.double_click(bar);
    assert_eq!(r.get("w_hi"), 1.0, "double-click: 100 %");
    r.app.undo();
    assert!((r.get("w_hi") - 1.5).abs() < 0.02, "the reset is one step");
    r.app.undo();
    assert_eq!(r.get("w_hi"), 1.0, "the drag is one step");
    r.frames(2);

    // A crossover's tab drags its frequency.
    let h = r.hits();
    r.drag(h.cross[0], Vec2::new(h.x(500.0) - h.x(250.0), 0.0));
    assert!(
        (r.get("x_lo") - 500.0).abs() < 10.0,
        "the low crossover dragged to 500 Hz: {}",
        r.get("x_lo")
    );
    r.app.undo();
    assert_eq!(r.get("x_lo"), 250.0, "one step");
    r.frames(2);

    // The mono line, parked at the left end while off, pulled right switches mono on there.
    let h = r.hits();
    r.drag(h.mono, Vec2::new(h.x(150.0) - h.mono.x, 0.0));
    assert!(
        (r.get("mono") - 150.0).abs() < 5.0,
        "mono on at 150 Hz: {}",
        r.get("mono")
    );
    r.frames(2);
    assert!(r.has("mono below 150 Hz"), "{:?}", r.all());
    // Pulled back to the left end, it is off.
    let h = r.hits();
    r.drag(h.mono, Vec2::new(h.river.left() - h.mono.x, 0.0));
    assert_eq!(r.get("mono"), 20.0, "pulled back: off");
    r.app.undo();
    r.app.undo();
    assert_eq!(r.get("mono"), 20.0);
    r.frames(2);

    // The side's high shelf: its corner and its gain in one gesture, one undo step.
    let h = r.hits();
    let range = r.app.fx.stereo.river.now.tone_range;
    let per_db = h.lane.height() * 0.5 * 0.82 / range;
    r.drag(
        h.shelves[3],
        Vec2::new(h.x(6_000.0) - h.x(8_000.0), -6.0 * per_db),
    );
    assert!(
        (r.get("s_hi_f") - 6_000.0).abs() < 150.0 && (r.get("s_hi") - 6.0).abs() < 0.3,
        "the side's high shelf at 6 kHz, +6 dB: {} Hz, {} dB",
        r.get("s_hi_f"),
        r.get("s_hi")
    );
    assert_eq!(r.get("m_hi"), 0.0, "the mid's shelf stays");
    r.app.undo();
    assert_eq!((r.get("s_hi_f"), r.get("s_hi")), (8_000.0, 0.0), "one step");
    r.frames(2);

    // A shelf past 7.3 dB steps the lane to ±12 so the curve never runs off it.
    r.set("m_lo", 10.0);
    r.frames(2);
    assert_eq!(r.app.fx.stereo.river.now.tone_range, 12.0);
    r.app.undo();
    r.frames(2);
    assert_eq!(r.app.fx.stereo.river.now.tone_range, 6.0);
    // A band past 200 % (with Width) draws the river smaller, never off the glass.
    r.set("width", 2.0);
    r.set("w_mid", 2.0);
    r.frames(2);
    assert!(
        r.app.fx.stereo.river.now.scale < 1.0,
        "the river drawn smaller"
    );
    r.app.undo();
    r.app.undo();
    r.frames(2);

    // Classic from the ⋯ menu: the cards of before, every one of their controls on the
    // river.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("latitudo"));
    assert!(!r.has(RIVER), "the cards, not the river");
    let classic = r.controls();
    r.click(r.app.fx.stereo.chrome.more_button.unwrap().center());
    r.frames(1);
    r.click(Pos2::new(5.0, 5.0));
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the river: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    assert_eq!(
        r.app
            .settings
            .unit_views
            .get("latitudo")
            .map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"latitudo\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("latitudo"), "kept across starts");
    assert!(!again.has(RIVER));
    again.choose("The river");
    again.frames(2);
    assert!(!face::classic("latitudo"));
    assert!(again.has(RIVER), "the river again");
}

/// Through the real engine: a band's first part, Latitudo on its strip. The scope draws the
/// unit's points and the meter prints its correlation; stopped, it holds and the face rests.
#[test]
fn the_river_reads_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    let _t = turn();
    set_view("latitudo", "river");
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    // The river whatever the settings file kept (the other test may have stopped on Classic).
    set_view("latitudo", "river");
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
    assert!(r.has("Play to see the image"), "nothing heard yet");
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
    let mut lit = 0;
    for i in 0..80 {
        let out = heard(&mut proc, 6);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (80 - 1 - i) * 6 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
        lit += usize::from(r.app.fx.stereo.river.live());
    }
    assert!(loud > 1e-3, "the part plays");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    // The part has its rests: past a quarter of a second of one the face rests too.
    assert!(lit > 40, "playing: the face wants frames ({lit} of 80)");
    let now = r.app.fx.stereo.river.now;
    assert!(now.heard, "sound came: {now:?}");
    assert!(now.points > 100, "the scope drew the points: {now:?}");
    assert!(!r.has("Play to see the image"));
    let mut corr = String::new();
    let c = (now.corr * 100.0).round() / 100.0;
    if c < 0.0 {
        corr.push_str(&format!("\u{2212}{:.2}", -c));
    } else {
        corr.push_str(&format!("+{c:.2}"));
    }
    assert!(
        r.has(&corr),
        "the correlation printed {corr}: {:?}",
        r.all()
    );

    // Stopped: the tail dies while the blocks still run; past it the scope holds and the
    // face rests.
    r.app.toggle_play();
    for _ in 0..400 {
        heard(&mut proc, 4);
        r.frames(1);
    }
    r.frames(8);
    let held = r.app.fx.stereo.river.now;
    for _ in 0..4 {
        heard(&mut proc, 30);
        r.frames(1);
    }
    r.frames(8);
    let still = r.app.fx.stereo.river.now;
    assert!(
        still.heard && still.points > 0,
        "the scope holds (ADR 0106)"
    );
    assert_eq!(still, held, "nothing moves at rest");
    assert!(
        !r.app.fx.stereo.river.live(),
        "at rest, the face asks for no frame"
    );
}
