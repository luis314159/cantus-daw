//! Cribrum's sieve end to end (round 51's sixth batch, ADR 0190's way), on the boot path:
//! an app made by `CantusApp::assemble`, Cribrum inserted on a strip and its editor opened as
//! a user opens it, drawn by the app's own frame:
//!
//! - the sieve is the face with nothing chosen, and every control of the editor is on it —
//!   both filters at once (model, slope, the six responses, the knobs; B's switch), the
//!   output (routing, oversampling, mix, spread, level), each mover's own settings and its
//!   depths — each change undone in one step; its words are the parameters';
//! - a click on a mover chooses it: its settings under the glass; the curve's lane edits the
//!   curve as today's does;
//! - the glass is an editor: a handle dragged moves its filter's cutoff (across) and
//!   resonance (up) in one step, a double-click puts both back;
//! - through the real engine, the rows show where the movers have the cutoff now and the bars
//!   the music sieved; when the sound stops the face holds and asks for no frame (ADR 0192);
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn by
//!   the next start; *The sieve* brings it back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::cribrum::criba::Hits;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1800.0, 1100.0);
/// Words only the sieve prints.
const SIEVE: &str = "adds now";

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
    /// The app as it starts, Cribrum added to a track at its defaults and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, Cribrum (at its defaults: a neutral insert) on
    /// its first track's strip, its editor open; the engine's processor to play it.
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
        app.add_effect(strip, EffectKind::AutoFilter);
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
        self.app.fx.cribrum.criba.hits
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
        let more = self.app.fx.cribrum.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }

    /// The mover `i` chosen by a click on its module.
    fn mover(&mut self, i: usize) {
        let r = self.hits().movers[i];
        self.click(r.center());
        assert_eq!(self.app.fx.cribrum.source, i, "mover {i} chosen");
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

/// The deck's knobs' keys, in the face's order (`criba::DECK`).
const DECK: [&str; 12] = [
    "a.cut", "a.res", "a.drive", "a.vowel", "b.cut", "b.res", "b.drive", "b.vowel", "b.track",
    "mix", "spread", "out",
];

#[test]
fn the_sieve_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let _t = turn();
    let mut r = Rig::new();
    assert!(!face::classic("cribrum"), "the sieve with nothing chosen");
    for w in [
        SIEVE,
        "Movement",
        "LFO",
        "Follower",
        "Curve",
        "What passes",
        "Cutoff reach",
        "All",
        "No depth",
        "Filter A",
        "Filter B",
        "Off",
        "Output",
        "Routing",
        "Oversampling",
        "Serial",
        "Parallel",
        "Depth onto",
        "Free",
        "Sync",
        "Cutoff",
        "Resonance",
        "Drive",
        "Vowel",
        "Follows",
        "Mix",
        "Spread",
        "Note value",
        "Phase",
        "Stereo phase",
        "Edge",
        "set 1.0 kHz",
        "Hz",
    ] {
        assert!(r.has(w), "«{w}» on the sieve: {:?}", r.all());
    }

    // Its words are the parameters'.
    r.set("a.cut", 900.0);
    r.set("lfo.cut", 1.6);
    r.set("env.cut", 0.8);
    r.frames(2);
    assert!(r.has("set 900 Hz"), "the set cutoff's tick: {:?}", r.all());
    assert!(
        r.has("±1.6 oct") || (r.has("±1.6") && r.has("oct")),
        "the LFO's depth"
    );
    assert!(r.has("297 Hz – 2.7 kHz"), "the LFO's reach: {:?}", r.all());
    assert!(r.has("900 Hz – 1.6 kHz"), "the follower's reach");
    for _ in 0..3 {
        r.app.undo();
    }
    r.frames(2);
    assert_eq!(r.get("a.cut"), 1_000.0);

    // The deck's knobs and the output's: each dragged, one undo step each. B's need it on;
    // the vowels wait for Vowel mode.
    r.set("b.on", 1.0);
    r.frames(2);
    let h = r.hits();
    for (rect, key) in h.deck.iter().zip(DECK) {
        if key.ends_with(".vowel") {
            let before = r.get(key);
            r.drag(rect.center(), Vec2::new(0.0, -60.0));
            assert_eq!(r.get(key), before, "{key} waits for Vowel mode");
            continue;
        }
        r.nudge(*rect, key);
    }
    let mut seen = r.controls();

    // The keys: each sets its parameter, one undo step each.
    let h = r.hits();
    r.press(h.slope[0][1], "a.slope", 1.0);
    r.press(h.mode[0][2], "a.mode", 2.0);
    r.press(h.mode[1][3], "b.mode", 3.0);
    r.press(h.slope[1][1], "b.slope", 1.0);
    r.press(h.route[1], "route", 1.0);
    r.press(h.os[2], "os", 2.0);
    r.press(h.b_on, "b.on", 0.0);
    // The model's menu: its list under it, a row chosen.
    r.click(h.model[0].center());
    let row = r.word("Transistor ladder").expect("the models' list");
    r.click(row.center());
    assert_eq!(r.get("a.model"), 1.0, "the ladder chosen");
    r.app.undo();
    assert_eq!(r.get("a.model"), 0.0, "one step");
    r.frames(2);

    // The LFO, chosen with nothing chosen: its keys, its knobs (Edge waits for a wave that
    // jumps), its depths.
    let h = r.hits();
    r.press(h.pair[0], "lfo.sync", 0.0);
    r.press(h.shapes[2], "lfo.shape", 2.0);
    for (rect, key) in h.own.iter().zip(["lfo.div", "lfo.phase", "lfo.stereo"]) {
        r.nudge(*rect, key);
    }
    let before = r.get("lfo.edge");
    r.drag(h.own[3].center(), Vec2::new(0.0, -60.0));
    assert_eq!(
        r.get("lfo.edge"),
        before,
        "Edge waits for a wave that jumps"
    );
    for (rect, key) in h.depth.iter().zip(["lfo.cut", "lfo.res", "lfo.vowel"]) {
        r.nudge(*rect, key);
    }
    seen.extend(r.controls());

    // The follower: a click on its module.
    r.mover(1);
    assert!(r.has("Listens to") && r.has("Sidechain") && r.has("Sensitivity"));
    let h = r.hits();
    r.press(h.pair[1], "env.key", 1.0);
    for (rect, key) in h
        .own
        .iter()
        .zip(["env.att", "env.rel", "env.gain", "env.range"])
    {
        r.nudge(*rect, key);
    }
    for (rect, key) in h.depth.iter().zip(["env.cut", "env.res", "env.vowel"]) {
        r.nudge(*rect, key);
    }
    seen.extend(r.controls());

    // The curve: its lane edits the curve, its segment's shape on its keys.
    r.mover(2);
    assert!(r.has("Segment from point 1"), "{:?}", r.all());
    let h = r.hits();
    assert!(h.lane.is_positive(), "the curve's lane");
    r.press(h.shapes[1], "c0.s", 1.0);
    for (rect, key) in h.own.iter().zip(["cur.div", "cur.smooth"]) {
        r.nudge(*rect, key);
    }
    for (rect, key) in h.depth.iter().zip(["cur.cut", "cur.res", "cur.vowel"]) {
        r.nudge(*rect, key);
    }
    let used = |r: &Rig| {
        cantus_core::fx::cribrum::point_keys()
            .iter()
            .filter(|k| r.get(k[0]) >= 0.5)
            .count()
    };
    let n = used(&r);
    r.double_click(egui::pos2(
        h.lane.left() + h.lane.width() * 0.53,
        h.lane.top() + h.lane.height() * 0.3,
    ));
    assert_eq!(used(&r), n + 1, "a double-click on the lane adds a point");
    r.app.undo();
    assert_eq!(used(&r), n, "one step");
    seen.extend(r.controls());
    r.mover(0);

    // The glass: A's handle dragged an octave up and a little up; one step; a double-click
    // puts it back.
    let h = r.hits();
    let a = h.handles[0];
    r.drag(
        a,
        Vec2::new(h.x(2_000.0) - h.x(1_000.0), -0.1 * h.plot.height()),
    );
    let (cut, res) = (r.get("a.cut"), r.get("a.res"));
    assert!((cut - 2_000.0).abs() < 60.0, "an octave up: {cut} Hz");
    assert!(res > 0.27 && res < 0.4, "the resonance up a little: {res}");
    r.frames(2);
    let a = r.hits().handles[0];
    r.double_click(a);
    assert_eq!(
        (r.get("a.cut"), r.get("a.res")),
        (1_000.0, 0.25),
        "double-click"
    );
    r.app.undo();
    assert_eq!(
        (r.get("a.cut"), r.get("a.res")),
        (cut, res),
        "the reset is one step"
    );
    r.app.undo();
    assert_eq!(
        (r.get("a.cut"), r.get("a.res")),
        (1_000.0, 0.25),
        "the drag is one step"
    );
    r.frames(2);
    r.app.undo();
    r.frames(2);

    // Classic from the ⋯ menu: the cards of before, every one of their controls on the
    // sieve.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("cribrum"));
    assert!(!r.has(SIEVE), "the cards, not the sieve");
    let classic = r.controls();
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the sieve: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    assert_eq!(
        r.app.settings.unit_views.get("cribrum").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"cribrum\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("cribrum"), "kept across starts");
    assert!(!again.has(SIEVE));
    again.choose("The sieve");
    again.frames(2);
    assert!(!face::classic("cribrum"));
    assert!(again.has(SIEVE), "the sieve again");
}

/// Through the real engine: a band's first part, Cribrum on its strip, swept by its LFO and
/// its follower. The rows show where the movers have the cutoff now and the bars the music
/// sieved; stopped, it holds and the face rests.
#[test]
fn the_sieve_reads_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    let _t = turn();
    set_view("cribrum", "criba");
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    // The sieve whatever the settings file kept (the other test may have stopped on Classic).
    set_view("cribrum", "criba");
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
    for (k, v) in [
        ("mix", 1.0),
        ("a.cut", 900.0),
        ("lfo.cut", 1.6),
        ("env.cut", 0.8),
    ] {
        r.set(k, v);
    }
    r.frames(2);
    let now = r.app.fx.cribrum.criba.now;
    assert!(!now.moved && now.dots == 0, "nothing moves yet: {now:?}");
    assert_eq!(now.rows, 3, "the LFO's, the follower's and the sum's rows");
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
    let mut dots = 0;
    let mut cuts = Vec::new();
    for i in 0..80 {
        let out = heard(&mut proc, 6);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (80 - 1 - i) * 6 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
        lit += usize::from(r.app.fx.cribrum.criba.live());
        let now = r.app.fx.cribrum.criba.now;
        dots = dots.max(now.dots);
        cuts.push(now.a_cut);
    }
    assert!(loud > 1e-3, "the part plays");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    assert!(lit > 40, "playing: the face wants frames ({lit} of 80)");
    let now = r.app.fx.cribrum.criba.now;
    assert!(now.moved, "the filters drawn as moved: {now:?}");
    assert!(now.bars, "the music sieved");
    // Through the engine's own analyser ring: above the low-pass's reach (900 Hz swept at
    // most 2.6 octaves up, near 5.5 kHz) the output carries less than the input.
    let high: Vec<(f32, f32, f32)> = r
        .app
        .fx
        .cribrum
        .spectrum()
        .into_iter()
        .filter(|b| b.0 > 8_000.0)
        .collect();
    assert!(!high.is_empty(), "the spectrum reaches 8 kHz");
    let n = high.len() as f32;
    let inp = high.iter().map(|b| b.1).sum::<f32>() / n;
    let outp = high.iter().map(|b| b.2).sum::<f32>() / n;
    assert!(
        inp > outp + 6.0,
        "less above the cut in OUT than in IN: in {inp:.1} dB, out {outp:.1} dB"
    );
    assert_eq!(dots, 3, "the LFO's, the follower's and the sum's dots");
    assert!(now.adds[0].is_some() && now.adds[2].is_none(), "{now:?}");
    let (lo, hi) = cuts
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), c| (a.min(*c), b.max(*c)));
    assert!(hi / lo > 1.2, "the cutoff moves: {lo} … {hi} Hz");
    assert!(
        lo >= 900.0 * 2f32.powf(-1.6 - 0.2) && hi <= 900.0 * 2f32.powf(1.6 + 0.8 + 0.2),
        "inside the sum's reach: {lo} … {hi} Hz"
    );

    // Stopped: the tail dies while the blocks still run; past it the face holds and rests.
    r.app.toggle_play();
    for _ in 0..400 {
        heard(&mut proc, 4);
        r.frames(1);
    }
    r.frames(8);
    let held = r.app.fx.cribrum.criba.now;
    for _ in 0..4 {
        heard(&mut proc, 30);
        r.frames(1);
    }
    r.frames(8);
    let still = r.app.fx.cribrum.criba.now;
    assert_eq!(still, held, "nothing moves at rest");
    assert!(
        !r.app.fx.cribrum.criba.live(),
        "at rest, the face asks for no frame"
    );
}
