//! Lapsus's tape end to end (round 51's sixth batch, ADR 0190's way), on the boot path: an
//! app made by `CantusApp::assemble`, Lapsus inserted on a strip and its editor opened as a
//! user opens it, drawn by the app's own frame:
//!
//! - the tape is the face with nothing chosen, and every control of the editor is on it — the
//!   bank switch and the two playing names, the 36 pads (a click plays one, right-click gives
//!   a slot the factory's pattern back), the pattern's length, the tool, the grid, Copy and
//!   Paste, what a note does, Restart on note, and the deck's seven knobs — each change undone
//!   in one step;
//! - the two lanes are the editor of before: a drag moves a point, a double-click adds one;
//! - the slip reads the curves: *Tape stop ¼* is read as it comes for three beats, then late;
//! - through the real engine, the playhead runs while the song plays, the song fills the IN
//!   strip and what is heard the OUT strip; when it stops the face holds and asks for no frame
//!   (ADR 0106);
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn by
//!   the next start; *The tape* brings it back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::fx::lapsus::{self as model, Lane};
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::lapsus::tape::Hits;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1800.0, 1100.0);
/// Words only the tape prints (its slip's row).
const TAPE: &str = "Slip";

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
    /// The app as it starts, Lapsus added to a track on its starting preset and its editor
    /// open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, Lapsus on its first track's strip (on its starting
    /// preset, *Half time ½*), its editor open; the engine's processor to play it.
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
        app.add_effect(strip, EffectKind::TimeShaper);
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

    fn right_click(&mut self, p: Pos2) {
        let at = |pressed| Event::PointerButton {
            pos: p,
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![at(true)]);
        self.frame(vec![at(false)]);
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
        self.app.fx.lapsus.tape.hits
    }

    fn pattern(&self, lane: Lane, slot: usize) -> model::Pattern {
        let spec = &self.app.project().effect(self.strip, self.fx).unwrap().spec;
        model::pattern_of(spec.lapsus.as_deref(), lane, slot).clone()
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
        let more = self.app.fx.lapsus.chrome.more_button.expect("the ⋯ key");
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

/// The deck's knobs' keys, in the face's order (`tape::DECK`).
const DECK: [&str; 7] = ["xfade", "smooth", "tkey", "vkey", "ahead", "mix", "out"];

#[test]
fn the_tape_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let _t = turn();
    let mut r = Rig::new();
    assert!(!face::classic("lapsus"), "the tape with nothing chosen");
    assert_eq!(r.get("tslot"), 7.0, "half time ½, the starting preset");
    for w in [
        TAPE,
        "Banks",
        "Time",
        "Volume",
        "Stop",
        "Speed",
        "Repeat",
        "Reverse",
        "Scratch",
        "Juggle",
        "Time and level",
        "In",
        "Out",
        "now",
        "100%",
        "0%",
        "Before the cycle: silence",
        "120 BPM",
        "Pattern",
        "Length in bars",
        "Draw",
        "Points",
        "Pencil",
        "Grid",
        "1/16",
        "Edit",
        "Copy",
        "Paste",
        "Joins",
        "Crossfade",
        "Smooth",
        "Notes",
        "Each note",
        "Off",
        "Switch",
        "Hold",
        "Restart on note",
        "Time note",
        "Volume note",
        "C4",
        "C1",
        "Output",
        "Ahead",
        "Mix",
        "Volume C1\u{2013}B3",
        "Time C4\u{2013}B6",
    ] {
        assert!(r.has(w), "«{w}» on the tape: {:?}", r.all());
    }

    // The deck's knobs: each dragged, one undo step each.
    let h = r.hits();
    for (rect, key) in h.knobs.iter().zip(DECK) {
        r.nudge(*rect, key);
    }
    let mut seen = r.controls();

    // What a note does and Restart on note: each sets its parameter, one step.
    let h = r.hits();
    let notes = r.get("notes");
    let i = if notes == 0.0 { 1 } else { 0 };
    r.press(h.notes[i], "notes", i as f32);
    let retrig = r.get("retrig");
    r.press(h.retrig, "retrig", 1.0 - retrig);

    // A pad plays its pattern (one step); right-click gives a slot the factory's back.
    r.press(h.pad[3], "tslot", 3.0);
    r.app.exec(Command::SetLapsusPattern {
        strip: r.strip,
        effect: r.fx,
        lane: Lane::Time,
        slot: 9,
        pattern: Some(Box::new(model::Pattern {
            len: 0,
            points: vec![model::Point::new(0.0, 0.3)],
            name: None,
        })),
        pedal: None,
    });
    r.frames(2);
    r.right_click(r.hits().pad[9].center());
    assert_eq!(
        r.pattern(Lane::Time, 9),
        model::factory(Lane::Time)[9],
        "the factory's again"
    );

    // The bank switch shows the volume bank: its pads choose the volume pattern.
    r.click(r.hits().bank[1].center());
    assert_eq!(r.app.fx.lapsus.bank, Lane::Vol);
    assert!(r.has("Gate") && r.has("Tremolo"), "the volume bank's rows");
    r.press(r.hits().pad[12], "vslot", 12.0);
    // The time bank's playing name shows the time bank.
    r.click(r.hits().plays[0].center());
    assert_eq!(r.app.fx.lapsus.bank, Lane::Time);

    // The pattern shown: its length (one step), the tool, the grid.
    let len = r.pattern(Lane::Time, 7).len;
    r.click(r.hits().len[3].center());
    assert_eq!(r.pattern(Lane::Time, 7).len, 3, "two bars");
    r.app.undo();
    assert_eq!(r.pattern(Lane::Time, 7).len, len, "one step");
    r.frames(2);
    r.click(r.hits().tool[1].center());
    assert_eq!(r.app.fx.lapsus.tool, 1, "the pencil");
    r.click(r.hits().tool[0].center());
    r.click(r.hits().grid[3].center());
    assert_eq!(r.app.fx.lapsus.grid, 3, "1/32");
    r.click(r.hits().grid[2].center());

    // Paste waits for a copy; then it pastes into the pattern playing, one step.
    r.click(r.hits().edit[1].center());
    assert!(
        r.app
            .project()
            .effect(r.strip, r.fx)
            .unwrap()
            .spec
            .lapsus
            .is_none(),
        "nothing to paste before a copy"
    );
    r.click(r.hits().edit[0].center());
    r.set("tslot", 9.0);
    r.frames(2);
    r.click(r.hits().edit[1].center());
    assert_eq!(
        r.pattern(Lane::Time, 9),
        r.pattern(Lane::Time, 7),
        "half time pasted into slot 10"
    );
    r.app.undo();
    assert_eq!(
        r.pattern(Lane::Time, 9),
        model::factory(Lane::Time)[9],
        "one step"
    );
    r.app.undo();
    r.frames(2);
    assert_eq!(r.get("tslot"), 7.0);

    // The time lane is the editor of before: half time's end point (drawn at the half bar)
    // dragged down to three quarters, one step; a double-click adds a point.
    let time = r.hits().time;
    let end = egui::pos2(
        time.left() + time.width() * 0.5,
        time.top() + time.height() * 0.5,
    );
    r.drag(end, Vec2::new(0.0, time.height() * 0.25));
    let p = r.pattern(Lane::Time, 7);
    assert!((p.points[1].y - 0.75).abs() < 0.02, "{:?}", p.points);
    r.app.undo();
    assert_eq!(
        r.pattern(Lane::Time, 7),
        model::factory(Lane::Time)[7],
        "one step"
    );
    let at = egui::pos2(
        time.left() + time.width() * 0.125,
        time.top() + time.height() * 0.6,
    );
    r.double_click(at);
    assert_eq!(r.pattern(Lane::Time, 7).points.len(), 3, "a point added");
    r.app.undo();
    r.frames(2);
    seen.extend(r.controls());

    // The slip reads the curves: Tape stop ¼ with Fade the last beat, as the board drew it.
    r.set("tslot", 3.0);
    r.set("vslot", 21.0);
    r.frames(2);
    let now = r.app.fx.lapsus.tape.now;
    assert!(
        now.straight > 20 && now.late > 3,
        "three beats straight, then late: {now:?}"
    );
    assert_eq!(now.words, [true, true], "both words: {:?}", r.all());
    assert!(r.has("Read as it comes") && r.has("Read late: the tape slows"));
    assert!(r.has("4 Tape stop ¼ \u{b7} 1 bar"), "{:?}", r.all());
    assert!(r.has("22 Fade the last beat \u{b7} 1 bar"), "{:?}", r.all());

    // Classic from the ⋯ menu: the cards of before, every one of their controls on the tape.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("lapsus"));
    assert!(!r.has(TAPE), "the cards, not the tape");
    let classic = r.controls();
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the tape: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    assert_eq!(
        r.app.settings.unit_views.get("lapsus").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"lapsus\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("lapsus"), "kept across starts");
    assert!(!again.has(TAPE));
    again.choose("The tape");
    again.frames(2);
    assert!(!face::classic("lapsus"));
    assert!(again.has(TAPE), "the tape again");
}

/// Through the real engine: a band's first part through Lapsus. The playhead runs while the
/// song plays, the song fills the IN strip and what is heard the OUT strip; stopped, it holds
/// and rests.
#[test]
fn the_tape_reads_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    let _t = turn();
    set_view("lapsus", "tape");
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    // The tape whatever the settings file kept (the other test may have stopped on Classic).
    set_view("lapsus", "tape");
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
    r.set("tslot", 3.0);
    r.frames(4);
    let now = r.app.fx.lapsus.tape.now;
    assert_eq!(now.playhead, None, "no playhead while the song rests");
    assert_eq!(now.sum_in, 0.0, "nothing heard yet: {now:?}");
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
        lit += usize::from(r.app.fx.lapsus.tape.live());
    }
    assert!(loud > 1e-3, "the part plays");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    assert!(lit > 40, "playing: the face wants frames ({lit} of 80)");
    let now = r.app.fx.lapsus.tape.now;
    assert!(now.playhead.is_some(), "the playhead runs: {now:?}");
    assert!(now.sum_in > 0.0, "the song in the IN strip: {now:?}");
    assert!(now.sum_out > 0.0, "what is heard in the OUT strip: {now:?}");
    // Through the engine's own analyser ring the OUT strip is what the unit made of the IN
    // strip, not a copy of it (the starting preset slips the tape and lifts the output).
    assert!(
        (now.sum_out - now.sum_in).abs() > 0.01 * now.sum_in,
        "the OUT strip differs from the IN strip: {now:?}"
    );
    assert!(
        r.words.iter().any(|(w, _)| w.contains('\u{d7}')),
        "the slip's speed beside the playhead: {:?}",
        r.all()
    );

    // Stopped: past the last blocks the face holds and rests.
    r.app.toggle_play();
    for _ in 0..60 {
        heard(&mut proc, 4);
        r.frames(1);
    }
    r.frames(8);
    let held = r.app.fx.lapsus.tape.now;
    for _ in 0..4 {
        heard(&mut proc, 30);
        r.frames(1);
    }
    r.frames(8);
    assert_eq!(r.app.fx.lapsus.tape.now, held, "nothing moves at rest");
    assert_eq!(held.playhead, None, "the playhead gone with the song");
    assert!(held.sum_in > 0.0, "the song held in its strip: {held:?}");
    assert!(
        !r.app.fx.lapsus.tape.live(),
        "at rest, the face asks for no frame"
    );
}
