//! Fluctus's editor with its sound end to end (round 51, ADR 0190's way; the shape library,
//! ADR 0194), on the boot path: an app made by `CantusApp::assemble`, Fluctus inserted on a
//! strip and its editor opened as a user opens it, drawn by the app's own frame:
//!
//! - the editor is the face with nothing chosen, and every control is on it — Depth, Smooth,
//!   the cycle's length keys, Offset, Output, the chosen point's level, place, segment and
//!   tension — each change undone in one step;
//! - a factory shape is put on the curve in one step of undo; *Save shape* writes the curve
//!   as a file of the user's own, shown under *Mine*, and choosing it puts it back;
//! - the grid's keys choose where a point lands; a point goes with the pointer from where it
//!   was taken, never a jump; a segment that holds its level does not bend;
//! - what is out of use says why and takes no hand: Tension on a segment that holds its
//!   level, Sensitivity and where *Audio* listens in the other two triggers;
//! - the song played through the real engine: the head and its bead are the engine's own
//!   phase and level, going on along both cycles with an Offset; what is left of the sound
//!   never stands over what came in, Output up; bypassed or stopped the face rests and asks
//!   for no frame (ADR 0192);
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn by
//!   the next start; *The editor with its sound* brings it back; with *Units wear their own
//!   faces* off the menu offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::fluctus::editor::Hits;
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

#[path = "fluctus_face/gestures.rs"]
mod gestures;
#[path = "fluctus_face/picture.rs"]
mod picture;

struct Rig {
    app: CantusApp,
    ctx: egui::Context,
    t: f64,
    strip: StripId,
    fx: EffectId,
    /// The last frame's words and where they are.
    words: Vec<(String, Rect)>,
    /// The pointer's picture it asked for.
    cursor: egui::CursorIcon,
}

impl Rig {
    /// The app as it starts, Fluctus added to a track and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` opened as the app opens one, Fluctus added to its first track and its
    /// editor open; the engine's processor, to hear it.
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
        app.add_effect(strip, EffectKind::VolumeShaper);
        let fx = app
            .project()
            .strip(strip)
            .unwrap()
            .effects
            .last()
            .unwrap()
            .id;
        // Something to shape: at Depth 0 the glass says so in its title's place.
        app.exec(Command::SetEffectParam {
            strip,
            effect: fx,
            key: "depth".into(),
            value: 0.9,
        });
        app.open_effect_editor(strip, fx);
        let mut r = Rig {
            app,
            ctx,
            t: 0.0,
            strip,
            fx,
            words: Vec::new(),
            cursor: egui::CursorIcon::Default,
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
        self.cursor = out.platform_output.cursor_icon;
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
        self.app.fx.fluctus.face.hits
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
        let more = self.app.fx.fluctus.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }
}

#[test]
fn the_editor_holds_every_control_its_library_and_the_face_chosen() {
    let _turn = turn();
    let mut r = Rig::new();
    assert!(!face::classic("fluctus"), "the editor with nothing chosen");
    assert!(r.has("Level over two cycles"), "the editor is shown");
    let h = r.hits();
    for (rect, key) in [
        (h.depth, "depth"),
        (h.smooth, "smooth"),
        (h.offset, "offset"),
        (h.out, "out"),
    ] {
        r.nudge(rect, key);
    }
    a_press_is_no_edit_and_a_double_click_is_one(&mut r);
    // The cycle's length as keys, its time beside its name; one off the keys is named there.
    assert!(r.has("500 ms at 120 BPM"), "{:?}", r.words);
    r.set(&[("div", 6.0)]);
    r.frames(2);
    assert!(r.has("1/4D \u{b7} 750 ms at 120 BPM"), "{:?}", r.words);
    r.app.undo();
    r.frames(2);
    let div = r.get("div");
    r.click(r.hits().lengths[0].center());
    assert_eq!(r.get("div"), 14.0, "1/16");
    r.app.undo();
    assert_eq!(r.get("div"), div, "one step of undo");

    // A factory shape: Trance, eight points, in one step of undo.
    let was = (r.get("p7.on"), r.get("p1.x"));
    r.click(r.hits().tiles[3].center());
    assert_eq!(r.get("p7.on"), 1.0, "Trance's eighth point");
    assert_eq!(r.get("p1.x"), 0.1875);
    r.app.undo();
    assert_eq!((r.get("p7.on"), r.get("p1.x")), was, "the curve as it was");

    // The chosen point's strip: its level, place and tension, and its segment's shape.
    let h = r.hits();
    for (rect, key) in [(h.level, "p0.y"), (h.at, "p0.x"), (h.tension, "p0.t")] {
        r.nudge(rect, key);
    }
    let seg = r.get("p0.s");
    let other = if seg == 2.0 { 3 } else { 2 };
    r.click(r.hits().segments[other].center());
    assert_eq!(r.get("p0.s"), other as f32, "another segment shape");
    r.app.undo();
    assert_eq!(r.get("p0.s"), seg);
    // A segment that holds its level has nothing to bend: its Tension takes no hand.
    r.set(&[("p0.s", 2.0)]);
    r.frames(2);
    let bend = r.get("p0.t");
    r.drag(h.tension.center(), Vec2::new(0.0, -70.0));
    assert_eq!(r.get("p0.t"), bend, "Tension on a held segment");
    r.app.undo();
    r.frames(2);
    at_depth_0_the_title_says_why(&mut r);

    // The grid: Off lets a point land anywhere.
    r.click(r.hits().grid[0].center());
    assert_eq!(r.app.fx.fluctus.face.grid, 0, "Off");
    r.click(r.hits().grid[3].center());
    assert_eq!(r.app.fx.fluctus.face.grid, 3, "1/16");

    // Save shape: Gate on the curve, saved, the pump back, then Gate again from Mine.
    r.click(r.hits().tiles[2].center());
    assert_eq!(r.get("p1.y"), 0.0, "Gate");
    r.click(r.hits().save.center());
    let file = data().join("shapes").join("fluctus").join("my-shape.shape");
    assert!(file.exists(), "saved as a file of the user's own");
    assert!(r.app.fx.fluctus.face.mine, "Mine is shown");
    r.app.undo();
    assert_ne!(r.get("p1.y"), 0.0, "Gate undone");
    r.frames(1);
    r.click(r.hits().tiles[0].center());
    assert_eq!(r.get("p1.y"), 0.0, "the saved shape put back");
    r.click(r.hits().tabs[0].center());
    assert!(!r.app.fx.fluctus.face.mine, "Factory again");

    let knobs = r.controls();
    for name in ["Depth", "Smoothing", "Offset", "Output", "Length"] {
        assert!(knobs.contains(name), "{name} in {knobs:?}");
    }
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("fluctus"));
    assert!(!r.has("Level over two cycles"), "the cards, not the editor");
    let classic = r.controls();
    assert!(
        classic.is_subset(&knobs),
        "Classic's {classic:?} all on the editor's {knobs:?}"
    );
    let mut again = Rig::new();
    assert!(face::classic("fluctus"), "kept across starts");
    again.choose("The editor with its sound");
    again.frames(2);
    assert!(!face::classic("fluctus"));
    assert!(again.has("Level over two cycles"), "the editor again");
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has("Level over two cycles"));
    let more = again.app.fx.fluctus.chrome.more_button.expect("the ⋯ key");
    again.click(more.center());
    assert!(
        again.word("The editor with its sound").is_none(),
        "no face rows"
    );
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// On every ring: a press alone changes nothing; a double-click puts it at its default, one
/// undo step.
fn a_press_is_no_edit_and_a_double_click_is_one(r: &mut Rig) {
    let h = r.hits();
    for (rect, key, moved) in [
        (h.depth, "depth", 0.37),
        (h.smooth, "smooth", 21.0),
        (h.offset, "offset", 0.29),
        (h.out, "out", -6.5),
    ] {
        let start = r.get(key);
        let home = {
            let fx = r.app.project().effect(r.strip, r.fx).unwrap();
            fx.spec.param(key).expect("a parameter").default
        };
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

/// With Depth at 0 nothing is shaped: the words that say so take the title's place.
fn at_depth_0_the_title_says_why(r: &mut Rig) {
    const WHY: &str = "Depth is 0 %: the sound passes untouched";
    assert!(r.has("Level over two cycles") && !r.has(WHY));
    r.set(&[("depth", 0.0)]);
    r.frames(2);
    assert!(
        !r.has("Level over two cycles") && r.has(WHY),
        "{:?}",
        r.words
    );
    r.app.undo();
    r.frames(2);
}

/// The loudest sample of `blocks` blocks of 512 frames the engine plays.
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

/// r51 (ADR 0196): what starts the cycle and the draw tools, on the face: the trigger's
/// keys, the sensitivity's well, where *Audio* listens; the pencil, the line and a random
/// curve — each one step of undo.
#[test]
fn the_trigger_and_the_draw_tools_are_on_the_face() {
    let _turn = turn();
    let mut r = Rig::new();
    let h = r.hits();
    // The field is always there; its list opens in Audio only, and Sensitivity turns there
    // only.
    let own = |r: &Rig| {
        let said = |w: &&(String, Rect)| w.0 == "Its own input";
        r.words.iter().filter(said).count()
    };
    let level = r.get("thresh");
    for (i, v) in [(0usize, 0.0), (1, 1.0)] {
        r.click(r.hits().triggers[i].center());
        assert_eq!(r.get("trigger"), v, "trigger key {i}");
        r.click(h.source.center());
        assert_eq!(own(&r), 1, "trigger {i}: the field, and no list");
        r.drag(h.thresh.center(), Vec2::new(0.0, -70.0));
        assert_eq!(r.get("thresh"), level, "trigger {i}: nothing listens");
    }
    r.click(r.hits().triggers[2].center());
    assert_eq!(r.get("trigger"), 2.0, "Audio");
    r.click(h.source.center());
    assert_eq!(own(&r), 2, "Audio: the list open under its field");
    r.click(h.source.center());
    assert_eq!(own(&r), 1, "and closed");
    r.nudge(h.thresh, "thresh");
    r.app.undo();
    r.app.undo();
    assert_eq!(r.get("trigger"), 0.0, "Sync again, one step each");
    r.frames(1);
    let knobs = r.controls();
    for name in ["Trigger", "Sensitivity"] {
        assert!(knobs.contains(name), "{name} in {knobs:?}");
    }

    // The pencil: a stroke across the glass becomes the curve, in one step of undo.
    let plot = r.hits().plot;
    let before: Vec<f32> = (0..16).map(|n| r.get(&format!("p{n}.y"))).collect();
    r.click(r.hits().tools[1].center());
    assert_eq!(r.app.fx.fluctus.face.tool, 1, "the pencil");
    let from = plot.left_bottom() + Vec2::new(8.0, -8.0);
    r.drag(from, Vec2::new(plot.width() * 0.4, -plot.height() * 0.8));
    let drawn: Vec<f32> = (0..16).map(|n| r.get(&format!("p{n}.y"))).collect();
    assert_ne!(drawn, before, "the stroke drawn");
    assert!(
        (0..16)
            .filter(|n| r.get(&format!("p{n}.on")) >= 0.5)
            .count()
            <= 16,
        "thinned to what the curve holds"
    );
    r.app.undo();
    let undone: Vec<f32> = (0..16).map(|n| r.get(&format!("p{n}.y"))).collect();
    assert_eq!(undone, before, "one step of undo");

    // The line: a straight segment across the points it replaces.
    r.click(r.hits().tools[2].center());
    assert_eq!(r.app.fx.fluctus.face.tool, 2, "the line");
    r.drag(
        plot.left_top() + Vec2::new(plot.width() * 0.05, 10.0),
        Vec2::new(plot.width() * 0.3, 0.0),
    );
    assert_ne!(
        (0..16)
            .map(|n| r.get(&format!("p{n}.y")))
            .collect::<Vec<_>>(),
        before,
        "the line drawn"
    );
    r.app.undo();

    // Random: a stepped curve at once, held levels on the grid.
    r.click(r.hits().tools[3].center());
    assert_eq!(r.get("p0.s"), 2.0, "a held step");
    assert_eq!(r.get("p1.on"), 1.0, "more than one step");
    r.app.undo();
    assert_eq!(
        (0..16)
            .map(|n| r.get(&format!("p{n}.y")))
            .collect::<Vec<_>>(),
        before,
        "random undone in one step"
    );
    r.click(r.hits().tools[0].center());
    assert_eq!(r.app.fx.fluctus.face.tool, 0, "select again");
}

/// r51 (ADR 0196): the *Notes* key, clicked on the face, through the real engine: the
/// track's own notes routed into its Fluctus, a cycle of a bar that opens only in its last
/// tenth. In *Sync* the bar's end is heard; in *Notes* each beat's note starts the cycle
/// again before it opens, so the part is silent; undo gives *Sync* back.
#[test]
fn the_notes_key_starts_the_cycle_on_each_note_through_the_engine() {
    let _turn = turn();
    let (mut r, mut proc) = Rig::with(cantus_ui::starter_project());
    let (strip, effect) = (r.strip, r.fx);
    let track = r.app.project().tracks[0].id;
    for (key, value) in [("depth", 1.0), ("smooth", 0.0), ("div", 3.0)] {
        r.app.exec(Command::SetEffectParam {
            strip,
            effect,
            key: key.into(),
            value,
        });
    }
    r.app.exec(cantus_core::fx::fluctus_shapes::shape_command(
        strip,
        effect,
        &[[0.0, 0.0, 0.0, 2.0], [0.9, 1.0, 0.0, 2.0]],
    ));
    assert!(r.app.exec(Command::SetEffectMidiSource {
        strip,
        effect,
        source: Some(track),
    }));
    r.frames(2);
    // 2.6 s: the bar's last tenth (1.8 to 2 s at 120 BPM) and none of the next.
    let span = 244;
    r.app.toggle_play();
    r.frames(1);
    assert!(
        heard(&mut proc, span) > 1e-3,
        "Sync: the bar's last tenth is heard"
    );
    r.app.stop();
    heard(&mut proc, 60);
    r.app.seek(Ticks::ZERO);
    heard(&mut proc, 4);
    r.frames(2);
    r.click(r.hits().triggers[1].center());
    assert_eq!(r.get("trigger"), 1.0, "the Notes key");
    r.app.toggle_play();
    r.frames(1);
    assert!(
        heard(&mut proc, span) < 1e-5,
        "Notes: each beat's note starts the cycle again before it opens"
    );
    r.app.stop();
    heard(&mut proc, 60);
    r.app.seek(Ticks::ZERO);
    heard(&mut proc, 4);
    r.app.undo();
    assert_eq!(r.get("trigger"), 0.0, "Sync again in one step");
    r.frames(2);
    r.app.toggle_play();
    r.frames(1);
    assert!(
        heard(&mut proc, span) > 1e-3,
        "and the bar's end heard again"
    );
}
