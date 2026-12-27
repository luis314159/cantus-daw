//! Tonsor's blade end to end (round 51, ADR 0190's way), on the boot path: an app made
//! by `CantusApp::assemble`, Tonsor inserted on a strip and its editor opened as a user
//! opens it, drawn by the app's own frame:
//!
//! - the blade is the face with nothing chosen, and every control of the editor is on it —
//!   the curve's three places, the bats, the oversampling, the four capped knobs and the
//!   ceiling dragged on the scope, each change undone in one step;
//! - *Classic* in the ⋯ menu brings the cards of before with the same controls, kept in
//!   `settings.json` and worn by the next start; *The blade* brings it back;
//! - with *Units wear their own faces* off the menu offers no face;
//! - playing, what is red is input minus output and one cut is on the strip, the meter and
//!   the numbers; bypassed or stopped the face rests and asks for no frame (ADR 0192).
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::tonsor::blade::Hits;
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
    /// The app as it starts, Tonsor added to a track and its editor open.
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
        app.add_effect(strip, EffectKind::Clipper);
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
        self.app.fx.tonsor.blade.hits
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
        let more = self.app.fx.tonsor.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }
}

#[test]
fn the_blade_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let _turn = turn();
    let mut r = Rig::new();
    // A face another test left chosen in the settings is not this test's start.
    r.app.set_unit_view("tonsor", "blade");
    r.frames(2);
    assert!(!face::classic("tonsor"), "the blade with nothing chosen");
    assert!(r.has("Cut now"), "the blade is shown");
    // The wave's time is its own, under it and over the strip's five seconds.
    let hits = r.hits();
    for word in ["\u{2212}100\u{a0}ms", "\u{2212}300\u{a0}ms"] {
        let at = r.word(word).unwrap_or_else(|| panic!("no {word:?}"));
        assert!(
            at.center().y > hits.scope.bottom(),
            "{word:?} under the wave"
        );
        assert!(at.center().y < hits.strip.top(), "{word:?} over the strip");
    }
    let five = r.word("\u{2212}5\u{a0}s").expect("the strip's time");
    assert!(five.center().y > hits.strip.bottom());

    // The curve's three places on its bat, one undo each.
    for c in [0usize, 2, 1] {
        let before = r.get("curve");
        r.click(r.hits().curves[c].center());
        assert_eq!(r.get("curve"), c as f32, "curve {c}");
        if before != c as f32 {
            r.app.undo();
            assert_eq!(r.get("curve"), before);
            r.app.redo();
        }
        r.frames(1);
    }
    // The bats' nuts toggle.
    for (rect, key) in [(r.hits().matched, "match"), (r.hits().true_peak, "tp")] {
        let before = r.get(key);
        r.click(rect.center());
        assert_ne!(r.get(key), before, "{key} toggled");
        r.app.undo();
        assert_eq!(r.get(key), before, "{key} undone");
    }
    // The oversampling: a column of five, 16× at its top; the last chosen is the middle.
    for part in [4usize, 0, 3, 1, 2] {
        let os = r.hits().os;
        assert!(os.height() > 2.0 * os.width(), "a column: {os:?}");
        r.click(os.lerp_inside(Vec2::new(0.5, (4 - part) as f32 / 5.0 + 0.1)));
        assert_eq!(r.get("os"), part as f32, "part {part}");
    }
    // The knobs.
    let h = r.hits();
    for (rect, key) in [
        (h.drive, "drive"),
        (h.knee, "knee"),
        (h.ceil, "ceil"),
        (h.out, "out"),
    ] {
        r.nudge(rect, key);
    }
    // The ceiling dragged on the scope: down lowers it; one step of undo.
    let before = r.get("ceil");
    let grab = r.hits().handle.center();
    r.drag(grab, Vec2::new(0.0, 30.0));
    assert!(
        r.get("ceil") < before,
        "ceiling down: {} → {}",
        before,
        r.get("ceil")
    );
    r.app.undo();
    assert_eq!(r.get("ceil"), before, "one step of undo");
    the_handle_moves_from_where_it_stood(&mut r);

    let blade = r.controls();
    for name in [
        "Drive",
        "Ceiling",
        "Knee",
        "Output",
        "Curve",
        "Oversampling",
    ] {
        assert!(blade.contains(name), "{name} in {blade:?}");
    }
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("tonsor"));
    assert!(!r.has("Cut now"), "the cards, not the blade");
    assert_eq!(r.controls(), blade, "Classic's controls are the blade's");
    assert_eq!(
        r.app.settings.unit_views.get("tonsor").map(String::as_str),
        Some("classic")
    );
    let mut again = Rig::new();
    assert!(face::classic("tonsor"), "kept across starts");
    again.choose("The blade");
    again.frames(2);
    assert!(!face::classic("tonsor"));
    assert!(again.has("Cut now"), "the blade again");
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has("Cut now"));
    let more = again.app.fx.tonsor.chrome.more_button.expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The blade").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// The ceiling's handle: a press alone, wherever on it, changes nothing; a drag moves the
/// blade as far as the pointer went; a double-click puts it at 0 dB — one undo step each.
fn the_handle_moves_from_where_it_stood(r: &mut Rig) {
    r.set(&[("ceil", -6.0)]);
    r.frames(2);
    let h = r.hits();
    for at in [Vec2::new(0.9, 0.05), Vec2::new(0.9, 0.95)] {
        r.click(h.handle.lerp_inside(at));
        r.frames(20);
        assert_eq!(r.get("ceil"), -6.0, "a press at {at:?} is no edit");
    }
    // The blade itself, a third along the wave: the same drag, relative too.
    let full = h.scope.height() / 2.72;
    let blade = |db: f32| h.scope.center().y - full * 10f32.powf(db / 20.0);
    let points = [
        h.handle.lerp_inside(Vec2::new(0.8, 0.9)),
        Pos2::new(h.scope.left() + h.scope.width() * 0.3, blade(-6.0) + 3.0),
    ];
    for from in points {
        r.drag(from, Vec2::new(0.0, 12.0));
        let want = 20.0 * (10f32.powf(-6.0 / 20.0) - 12.0 / full).log10();
        let got = r.get("ceil");
        assert!(
            (got - want).abs() < 0.11,
            "from {from:?}: {got}, not {want}"
        );
        r.app.undo();
        assert_eq!(r.get("ceil"), -6.0, "one drag, one undo step");
        r.frames(20);
    }
    r.double_click(h.handle.center());
    assert_eq!(r.get("ceil"), 0.0, "a double-click resets it");
    r.app.undo();
    assert_eq!(r.get("ceil"), -6.0, "in one undo step");
    r.app.undo();
    r.frames(20);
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
/// engine: a band's first part alone, Tonsor on its strip — with nothing over the ceiling
/// the difference is silence, driven into it it is heard, and undo gives the part back.
#[test]
fn the_delta_key_plays_only_the_difference_through_the_engine() {
    let _turn = turn();
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    r.app.set_unit_view("tonsor", "blade");
    r.looped();
    r.alone();
    // Nothing over the ceiling: the drive 12 dB down.
    let (strip, effect) = (r.strip, r.fx);
    r.app.exec(Command::SetEffectParam {
        strip,
        effect,
        key: "drive".into(),
        value: -12.0,
    });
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
        "nothing over the ceiling: the difference is silence"
    );
    r.app.exec(Command::SetEffectParam {
        strip,
        effect,
        key: "drive".into(),
        value: 18.0,
    });
    r.frames(2);
    heard(&mut proc, BAR);
    assert!(
        heard(&mut proc, BAR) > 1e-3,
        "driven into it: the difference is heard"
    );
    r.app.undo();
    r.app.undo();
    assert_eq!(r.get("delta"), 0.0, "one undo each");
    r.frames(2);
    heard(&mut proc, BAR);
    assert!(heard(&mut proc, BAR) > 1e-3, "the part again");
}

/// The song playing through the real engine into a hard ceiling: each of the picture's
/// points, taken again here from the analyser's pairs, is input minus output; the strip's
/// newest column, the number and the meter are the unit's own cut. At 2× the guard is what
/// holds the ceiling (the residual's filter lets the top of the band past it, and the
/// picture shows it); at 1× the clip is plain and nothing passes the blade. Bypassed the face rests
/// at once, and stopped it rests when its five seconds have run out — with no frame asked.
#[test]
fn what_is_red_is_what_the_engine_took_off_and_at_rest_nothing_moves() {
    use cantus_dsp::tonsor::tel;
    use cantus_ui::views::fx::tonsor::blade::{PER, WAVE};
    let _turn = turn();
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    r.app.set_unit_view("tonsor", "blade");
    r.looped();
    r.alone();
    let (drive, ceil) = (18.0f32, -6.0f32);
    r.set(&[
        ("drive", drive),
        ("ceil", ceil),
        ("knee", 0.0),
        ("curve", 0.0),
        ("os", 1.0),
        ("tp", 0.0),
        ("match", 0.0),
        ("out", -3.0),
    ]);
    r.app.toggle_play();
    r.frames(2);
    heard(&mut proc, BAR);
    assert!(heard(&mut proc, BAR) > 1e-3, "the part plays");
    let gain = |db: f32| 10f32.powf(db / 20.0);
    let (mut most, mut deepest) = (0.0f32, 0.0f32);
    for step in 0..80 {
        // Half the way at 2×, half at 1×; each with the scope filled anew first.
        let plain = step >= 40;
        if step % 40 == 0 {
            r.set(&[("os", if plain { 0.0 } else { 1.0 })]);
            r.frames(1);
            r.run(&mut proc, 40);
            // (The strip holds five seconds: only this half's cuts are still on it.)
            deepest = 0.0;
        }
        r.run(&mut proc, 1);
        let told = r.app.fx_telemetry_of(r.fx, EffectKind::Clipper);
        let late = told[tel::LATENCY] as usize;
        let blade = &r.app.fx.tonsor.blade;
        let pairs = &r.app.fx.pairs;
        let columns = ((pairs.len() - late) / PER).min(WAVE);
        assert!(columns > 200, "the scope is filled: {columns}");
        for c in 0..columns {
            let end = pairs.len() - c * PER;
            let span = end - PER..end;
            let top = |v: f32, w: f32| v.max(w);
            let ins = span.clone().map(|o| pairs[o - late].0 * gain(drive));
            let outs = span.map(|o| pairs[o].1 / gain(-3.0));
            let (in_hi, out_hi) = (ins.fold(0.0, top), outs.fold(0.0, top));
            let (red, _) = blade.wave.points()[WAVE - 1 - c].taken();
            assert!(
                (red - (in_hi - out_hi).max(0.0)).abs() < 1e-3,
                "column {c}: {red} red, in {in_hi}, out {out_hi}"
            );
            if plain {
                assert!(out_hi <= gain(ceil) + 1e-3, "{out_hi} over the blade");
            }
            most = most.max(red);
        }
        let cut = told[tel::REDUCTION].max(told[tel::GUARD]);
        assert_eq!(blade.now.cut, cut, "the number and the meter");
        let newest = blade.strip.iter().last().unwrap();
        assert!(
            newest >= cut,
            "the strip's newest column: {newest} of {cut}"
        );
        deepest = deepest.max(cut);
        assert_eq!(blade.now.in_db, told[tel::IN_PEAK]);
        assert_eq!(blade.now.out_db, told[tel::OUT_PEAK]);
        assert!(r.moving(), "playing, it asks for frames");
    }
    assert!(
        most > 0.05 && deepest > 1.0,
        "it cuts: {most}, {deepest} dB"
    );
    assert!(r.app.fx.tonsor.blade.strip.max() >= deepest - 1e-3);

    // Bypassed: its resting state at once, though the song goes on.
    let (strip, effect) = (r.strip, r.fx);
    let bypass = |bypass| Command::SetEffectBypass {
        strip,
        effect,
        bypass,
    };
    r.app.exec(bypass(true));
    r.run(&mut proc, 3);
    let blade = &r.app.fx.tonsor.blade;
    assert!(!blade.now.live && !blade.live(), "{:?}", blade.now);
    assert_eq!((blade.strip.max(), blade.wave.peak()), (0.0, 0.0));
    assert!(!r.moving(), "bypassed, it asks for none");
    r.app.exec(bypass(false));
    r.run(&mut proc, 20);
    assert!(r.app.fx.tonsor.blade.now.live && r.moving(), "and back");

    // Stopped: the engine's blocks go on in silence, and the strip runs out in five seconds.
    r.app.toggle_play();
    r.run(&mut proc, 200);
    assert!(!r.app.fx.tonsor.blade.live(), "{:?}", r.app.fx.tonsor.blade);
    assert!(!r.moving(), "in silence it asks for none");
    // With no block at all (no device) it is at rest too, a quarter of a second later.
    r.app.toggle_play();
    r.run(&mut proc, 40);
    assert!(r.app.fx.tonsor.blade.live(), "it plays again");
    r.frames(24);
    assert!(!r.app.fx.tonsor.blade.live(), "the last block is long gone");
    assert!(!r.app.fx.tonsor.blade.now.live);
}
