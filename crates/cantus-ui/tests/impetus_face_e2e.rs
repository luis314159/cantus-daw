//! Impetus's two knobs end to end (round 51, ADR 0190's way), on the boot path: an app made
//! by `CantusApp::assemble`, Impetus inserted on a strip and its editor opened as a user
//! opens it, drawn by the app's own frame:
//!
//! - the two knobs are the face with nothing chosen, and every control of the editor is on
//!   it — Attack and Sustain, Speed and Length, the band's three keys, the crossover, the
//!   output and what it detects from, each change undone in one step;
//! - *Classic* in the ⋯ menu brings the cards of before with the same controls, kept in
//!   `settings.json` and worn by the next start; *Two knobs* brings it back;
//! - with *Units wear their own faces* off the menu offers no face;
//! - playing, the live window is the columns the engine made and the output in it is the one
//!   measured, a split band included; bypassed or stopped the face rests and asks for no
//!   frame (ADR 0106).
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::impetus::knobs::Hits;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::views::workspace_ticker::{self as ticker, Reason};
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
    /// The app as it starts, Impetus added to a track and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, the unit on its first track's strip, its
    /// editor open; the engine's processor to play it (r51, ADR 0195).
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
        app.add_effect(strip, EffectKind::Transient);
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

    /// The song looped end to end, in one step, as every test that plays it needs it: it is
    /// four seconds long, and one that ran out would be silence.
    fn looped(&mut self) {
        use cantus_ui::preset_audition::BARS;
        let end = Ticks::from_beats_f64(BARS * 4.0);
        let region = Some(LoopRegion {
            start: Ticks::ZERO,
            end,
        });
        self.app.exec(Command::Batch {
            label_key: "cmd.set_loop_region".into(),
            commands: vec![
                Command::SetLoopRegion { region },
                Command::SetLoopEnabled { enabled: true },
            ],
        });
    }

    /// Only this strip is heard.
    fn alone(&mut self) {
        let strips = &self.app.project().strips;
        let ids: Vec<StripId> = strips.iter().map(|s| s.id).collect();
        for id in ids.into_iter().filter(|s| *s != self.strip) {
            self.app.exec(Command::SetStripMute { id, muted: true });
        }
    }

    /// Set `values`, a command each.
    fn set(&mut self, values: &[(&str, f32)]) {
        for (key, value) in values {
            self.app.exec(Command::SetEffectParam {
                strip: self.strip,
                effect: self.fx,
                key: (*key).into(),
                value: *value,
            });
        }
    }

    /// `n` frames of the window with the engine running between them, as they do.
    fn run(&mut self, proc: &mut cantus_engine::Processor, n: usize) {
        for _ in 0..n {
            heard(proc, 5);
            self.frame(Vec::new());
        }
    }

    /// The face asked for the next frame.
    fn moving(&self) -> bool {
        ticker::last(&self.ctx).has(Reason::Live)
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

    /// Two clicks at `p`, a second after anything before them (egui counts three clicks
    /// within 0.6 s as one triple).
    fn double_click(&mut self, p: Pos2) {
        self.frames(24);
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

    fn has(&self, text: &str) -> bool {
        self.words.iter().any(|(t, _)| t.eq_ignore_ascii_case(text))
    }

    fn word(&self, text: &str) -> Option<Rect> {
        self.words.iter().find(|(t, _)| t == text).map(|(_, r)| *r)
    }

    fn hits(&self) -> Hits {
        self.app.fx.impetus.knobs.hits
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
    /// the stepped controls (from their learn offers), .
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
        let more = self.app.fx.impetus.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }
}

#[test]
fn the_two_knobs_hold_every_control_and_the_menu_keeps_the_face_chosen() {
    let _turn = turn();
    let mut r = Rig::new();
    // A face another test left chosen in the settings is not this test's start.
    r.app.set_unit_view("impetus", "knobs");
    r.frames(2);
    assert!(
        !face::classic("impetus"),
        "the two knobs with nothing chosen"
    );
    assert!(r.has("Change"), "the two knobs are shown");
    // With the whole signal the crossover is greyed, and still turned.
    assert_eq!(r.get("band"), 0.0);
    r.nudge(r.hits().xover, "xover");

    // The band's keys: Highs, then the crossover is used.
    r.click(r.hits().bands[1].center());
    assert_eq!(r.get("band"), 1.0, "Highs");
    let h = r.hits();
    for (rect, key) in [
        (h.attack, "attack"),
        (h.sustain, "sustain"),
        (h.speed, "speed"),
        (h.length, "length"),
        (h.xover, "xover"),
        (h.out, "out"),
    ] {
        r.nudge(rect, key);
    }
    r.click(r.hits().bands[2].center());
    assert_eq!(r.get("band"), 2.0, "Lows");
    r.app.undo();
    assert_eq!(r.get("band"), 1.0, "one step of undo");
    a_press_is_no_edit_and_a_double_click_is_one(&mut r);
    the_field_chooses_what_it_hears(&mut r);

    let knobs = r.controls();
    for name in [
        "Attack",
        "Sustain",
        "Speed",
        "Length",
        "Crossover",
        "Output",
        "Band",
    ] {
        assert!(knobs.contains(name), "{name} in {knobs:?}");
    }
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("impetus"));
    assert!(!r.has("Change"), "the cards, not the two knobs");
    assert_eq!(r.controls(), knobs, "Classic's controls are the two knobs'");
    let mut again = Rig::new();
    assert!(face::classic("impetus"), "kept across starts");
    again.choose("Two knobs");
    again.frames(2);
    assert!(!face::classic("impetus"));
    assert!(again.has("Change"), "the two knobs again");
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has("Change"));
    let more = again.app.fx.impetus.chrome.more_button.expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("Two knobs").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// On every knob: a press alone changes nothing; a double-click puts it at its default, one
/// undo step.
fn a_press_is_no_edit_and_a_double_click_is_one(r: &mut Rig) {
    let h = r.hits();
    for (rect, key, moved, home) in [
        (h.attack, "attack", 0.37, 0.0),
        (h.sustain, "sustain", -0.23, 0.0),
        (h.speed, "speed", 11.0, 15.0),
        (h.length, "length", 510.0, 250.0),
        (h.out, "out", -6.5, 0.0),
    ] {
        let start = r.get(key);
        r.set(&[(key, moved)]);
        r.frames(24);
        r.click(rect.center());
        assert_eq!(r.get(key), moved, "{key}: a press is no edit");
        r.double_click(rect.center());
        assert_eq!(r.get(key), home, "{key}: a double-click resets it");
        r.app.undo();
        assert_eq!(r.get(key), moved, "{key}: in one undo step");
        r.app.undo();
        assert_eq!(r.get(key), start, "{key}");
        r.frames(24);
    }
}

/// The field under *Detect from* opens on the desk's strips; choosing one routes the key in
/// one undo step, and the field says its name.
fn the_field_chooses_what_it_hears(r: &mut Rig) {
    let key = |r: &Rig| {
        let fx = r.app.project().effect(r.strip, r.fx);
        fx.and_then(|e| e.sidechain)
    };
    assert_eq!(key(r), None);
    assert!(r.has("Its own signal"));
    let field = r.hits().key;
    assert!(field.is_positive(), "the field is drawn");
    // The list opened: its first row says the same words as the field, the strips stand
    // under it on the same left edge.
    r.click(field.center());
    let own = |word: &&(String, Rect)| {
        word.0.eq_ignore_ascii_case("Its own signal") && !field.contains(word.1.center())
    };
    let first = r.words.iter().find(own).expect("the list is open").1;
    let under = |word: &&(String, Rect)| {
        (word.1.left() - first.left()).abs() < 1.5
            && word.1.top() > first.center().y
            && word.1.top() < first.bottom() + first.height() * 2.0
    };
    let row = r.words.iter().rfind(under).expect("a strip in the list").1;
    r.click(row.center());
    let chosen = key(r).expect("a strip chosen from the list");
    assert_ne!(chosen, r.strip);
    r.frames(2);
    assert!(!r.has("Its own signal"), "the field says the strip");
    r.app.undo();
    r.frames(2);
    assert_eq!(key(r), None, "one undo step");
}

/// A bar at 120 beats a minute, in the engine's blocks of 512.
const BAR: usize = 188;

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

/// r51 (ADR 0195): the «Δ Listen to difference» key, clicked on the face, through the real
/// engine: a band's first part alone, Impetus on its strip — with attack and sustain at 0
/// the difference is silence, the attack up it is heard, and undo gives the part back.
#[test]
fn the_delta_key_plays_only_the_difference_through_the_engine() {
    let _turn = turn();
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    r.app.set_unit_view("impetus", "knobs");
    r.looped();
    r.alone();
    // Neutral: the starting preset an insert loads moves attack and sustain.
    let (strip, effect) = (r.strip, r.fx);
    for key in ["attack", "sustain"] {
        r.app.exec(Command::SetEffectParam {
            strip,
            effect,
            key: key.into(),
            value: 0.0,
        });
    }
    r.app.toggle_play();
    r.frames(2);
    assert!(heard(&mut proc, BAR) > 1e-3, "the part plays");
    let key = r.hits().delta;
    assert!(key.is_positive(), "the key is drawn");
    let group = r.hits().delta_box;
    assert!(
        group.shrink(4.0).contains_rect(key),
        "the key inside its group, with a margin: {key:?} in {group:?}"
    );
    r.click(key.center());
    assert_eq!(r.get("delta"), 1.0, "the key turns it on");
    r.frames(2);
    heard(&mut proc, BAR);
    assert!(
        heard(&mut proc, BAR) < 1e-7,
        "attack and sustain at 0: the difference is silence"
    );
    r.app.exec(Command::SetEffectParam {
        strip,
        effect,
        key: "attack".into(),
        value: 0.8,
    });
    r.frames(2);
    heard(&mut proc, BAR);
    assert!(
        heard(&mut proc, BAR) > 1e-3,
        "the attack up: the difference is heard"
    );
    r.app.undo();
    r.app.undo();
    assert_eq!(r.get("delta"), 0.0, "one undo each");
    r.frames(2);
    heard(&mut proc, BAR);
    assert!(heard(&mut proc, BAR) > 1e-3, "the part again");
}

/// The song playing through the real engine with only its lows shaped: every column the live
/// window shows is the engine's own, its output the peak measured after the shaping — not the
/// input times the gain, which a split band makes untrue — on one scale with the numbers;
/// bypassed the face rests at once, and stopped it rests when its three seconds have run out,
/// with no frame asked.
#[test]
fn the_live_picture_is_the_engines_and_at_rest_nothing_moves() {
    use cantus_dsp::impetus::tel;
    let _turn = turn();
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    r.app.set_unit_view("impetus", "knobs");
    r.looped();
    r.alone();
    let out = -3.0f32;
    r.set(&[
        ("attack", 1.0),
        ("sustain", -1.0),
        ("speed", 10.0),
        ("length", 220.0),
        ("band", 2.0),
        ("xover", 180.0),
        ("out", out),
    ]);
    r.app.toggle_play();
    r.frames(2);
    heard(&mut proc, BAR);
    assert!(heard(&mut proc, BAR) > 1e-3, "the part plays");
    r.run(&mut proc, 60);
    let gain = |db: f32| 10f32.powf(db / 20.0);
    let (mut split, mut same, mut moved) = (0, 0, 0.0f32);
    for _ in 0..60 {
        r.run(&mut proc, 1);
        let told = r.app.fx_telemetry_of(r.fx, EffectKind::Transient);
        let knobs = &r.app.fx.impetus.knobs;
        // The ring's columns as the engine wrote them, the newest last.
        let count = told[2] as usize;
        let ring = |back: usize| {
            let at = 16 + 4 * ((count - 1 - back) % 12);
            [told[at], told[at + 1], told[at + 2], told[at + 3]]
        };
        let shown: Vec<[f32; 4]> = knobs.reel.last(281).collect();
        for back in 0..12 {
            assert_eq!(shown[280 - back], ring(back), "{back} columns ago");
        }
        // What was measured before Output, against the meter's peak after it: the meter
        // holds 50 ms, so it is never under the last columns whole within them.
        let loudest = (0..3).fold(0.0f32, |a, b| a.max(ring(b)[3]));
        let meter = gain(told[tel::OUT_PEAK] - out);
        assert!(
            loudest <= meter * 1.002,
            "{loudest} over the meter's {meter}"
        );
        same += usize::from((0..12).any(|b| (ring(b)[3] / meter - 1.0).abs() < 2e-3));
        for back in 0..5 {
            let [input, most, least, output] = ring(back);
            let far = if most > -least { most } else { least };
            split += usize::from((input * gain(far) - output).abs() > 0.05 * output.max(0.01));
        }
        let now = knobs.now;
        assert_eq!(now.most, told[tel::GAIN_MAX]);
        assert_eq!(now.least, told[tel::GAIN_MIN]);
        assert_eq!(
            (now.in_db, now.out_db),
            (told[tel::IN_PEAK], told[tel::OUT_PEAK])
        );
        moved = moved.max(now.most).max(now.least);
        assert!(r.moving(), "playing, it asks for frames");
    }
    assert!(moved > 1.0, "it shapes: {moved} dB");
    assert!(
        same > 40,
        "the meter's peak is one of the columns': {same} of 60"
    );
    assert!(
        split > 0,
        "a split band's output is not its input times the gain"
    );

    // Bypassed: its resting state at once, though the song goes on; the test hit stays.
    let (strip, effect) = (r.strip, r.fx);
    let bypass = |bypass| Command::SetEffectBypass {
        strip,
        effect,
        bypass,
    };
    r.app.exec(bypass(true));
    r.run(&mut proc, 3);
    let knobs = &r.app.fx.impetus.knobs;
    assert!(!knobs.now.live && !knobs.live(), "{:?}", knobs.now);
    assert_eq!(knobs.reel.most(281), (0.0, 0.0));
    assert!(knobs.hit.rise > 1.0, "the test hit needs no sound");
    assert!(r.has("0.0\u{a0}/\u{a0}0.0\u{a0}dB"), "{:?}", r.words);
    assert!(!r.moving(), "bypassed, it asks for none");
    r.app.exec(bypass(false));
    r.run(&mut proc, 20);
    assert!(r.app.fx.impetus.knobs.now.live && r.moving(), "and back");

    // Stopped: the engine's blocks go on in silence, and the window runs out in three seconds.
    r.app.toggle_play();
    r.run(&mut proc, 200);
    let knobs = &r.app.fx.impetus.knobs;
    assert!(!knobs.live(), "{:?} {:?}", knobs.now, knobs.reel.most(281));
    assert!(!r.moving(), "in silence it asks for none");
    // With no block at all (no device) it is at rest too, a quarter of a second later.
    r.app.toggle_play();
    r.run(&mut proc, 40);
    assert!(r.app.fx.impetus.knobs.live(), "it plays again");
    r.frames(24);
    assert!(
        !r.app.fx.impetus.knobs.live(),
        "the last block is long gone"
    );
    assert!(!r.app.fx.impetus.knobs.now.live);
}
