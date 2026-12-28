//! Tonus's booth end to end (round 51's third batch, ADR 0190's way), on the boot path: an
//! app made by `CantusApp::assemble`, Tonus inserted on a strip and its editor opened as a
//! user opens it, drawn by the app's own frame:
//!
//! - the booth is the face with nothing chosen, and every control of the editor is on it —
//!   where the targets come from, the key, the scale, each note (the chart's key column: a
//!   click, a right-click), Speed, Amount, Humanise, Flex, the singer's vibrato, a made one's
//!   depth and rate, Formants, Throat, the reference A4 and the transposition (fields in
//!   the tuner), *Reset notes* in the ⋯ menu — each change undone in one step; the column
//!   scrolls by its caps; its words are the parameters' (A, Minor, 25 ms, 440 Hz);
//! - through the real engine, the chart and the tuner are the unit's telemetry: the chart
//!   fills with what was sung and what came out while a lead plays, the tuner reads the
//!   note it is tuned to and the cents of the voice from it; stopped, the chart holds and
//!   the face asks for no frame (ADR 0106);
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn by
//!   the next start; *The booth* brings it back; with *Units wear their own faces* off the
//!   menu offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::tonus::booth::{Hits, Now};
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
    /// The app as it starts, Tonus added to a track and its editor open.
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
        app.add_effect(strip, EffectKind::AutoTune);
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

    fn button(p: Pos2, pressed: bool, secondary: bool) -> Event {
        Event::PointerButton {
            pos: p,
            button: if secondary {
                PointerButton::Secondary
            } else {
                PointerButton::Primary
            },
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    fn click(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Self::button(p, true, false)]);
        self.frame(vec![Self::button(p, false, false)]);
        self.frames(2);
    }

    fn right_click(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Self::button(p, true, true)]);
        self.frame(vec![Self::button(p, false, true)]);
        self.frames(2);
    }

    /// A drag of `by` from `p`.
    fn drag(&mut self, p: Pos2, by: Vec2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Self::button(p, true, false)]);
        for i in 1..=4 {
            self.frame(vec![Event::PointerMoved(p + by * (i as f32 / 4.0))]);
        }
        self.frame(vec![Self::button(p + by, false, false)]);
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

    /// A word painted, spaces aside.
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

    fn count(&self, text: &str) -> usize {
        self.words.iter().filter(|(t, _)| t == text).count()
    }

    fn hits(&self) -> Hits {
        self.app.fx.tonus.booth.hits.clone()
    }

    fn now(&self) -> Now {
        self.app.fx.tonus.booth.now
    }

    /// No two words of the face overlap (their glyph rows).
    fn apart(&self, state: &str) {
        let h = self.hits();
        let body = h
            .plot
            .union(h.column)
            .union(h.tuner)
            .union(h.trans)
            .union(h.knob("speed").unwrap())
            .union(h.knob("throat").unwrap())
            .union(h.targets[0]);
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

    /// A knob or field moved by a drag (up, or down when up moves nothing), then undone.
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
        let more = self.app.fx.tonus.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        let r = self
            .words
            .iter()
            .rev()
            .find(|(t, _)| t == row)
            .map(|(_, r)| *r)
            .unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }

    /// The note states, C … B.
    fn notes(&self) -> [f32; 12] {
        std::array::from_fn(|i| self.get(&format!("n{i}")))
    }
}

#[test]
fn the_booth_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(!face::classic("tonus"), "the booth with nothing chosen");
    for (k, v) in [
        ("key", 9.0),
        ("scale", 2.0),
        ("speed", 25.0),
        ("n4", 3.0),
        ("n7", 2.0),
    ] {
        r.set(k, v);
    }
    r.frames(2);
    for w in [
        "Targets",
        "Scale",
        "MIDI notes",
        "MIDI melody",
        "Key",
        "Minor",
        "Retune",
        "Expression",
        "Vibrato",
        "Voice",
        "Note sung",
        "Reference A4",
        "Transpose",
        "Keep",
        "Follow",
        "Target",
        "Removed",
        "Left alone",
        "now",
    ] {
        assert!(r.has(w), "«{w}» on the booth");
    }
    // Its words are the parameters'.
    assert!(r.word("A").is_some(), "the key");
    assert!(r.has("25") && r.has("ms"), "Speed 25 ms");
    assert!(r.has("440") && r.has("Hz"), "the reference");
    // The paper spends its lanes on the sung range: C3 … G4 with no voice yet.
    assert_eq!(r.now().lanes, (48, 20));
    assert!(r.has("C3") && r.has("G4") && !r.has("G#4"));
    assert!(r.has("No voice"), "the tuner says it hears nothing");
    r.apart("at rest");
    let mut seen = r.controls();

    // The knobs and the tuner's fields.
    let h = r.hits();
    for key in [
        "speed", "amount", "human", "flex", "vib", "vdepth", "vrate", "throat", "a4", "trans",
    ] {
        r.nudge(h.knob(key).unwrap_or_else(|| panic!("{key} drawn")), key);
    }
    // Where the targets come from, and the formants: a lamp key each, one step.
    r.click(r.hits().targets[2].center());
    assert_eq!(r.get("src"), 2.0, "MIDI melody");
    r.frames(1);
    assert!(
        r.has("Track") && r.has("Held now"),
        "played by notes: the track"
    );
    assert!(r.hits().key == Rect::NOTHING && r.hits().track != Rect::NOTHING);
    r.apart("MIDI");
    seen.extend(r.controls());
    r.app.undo();
    assert_eq!(r.get("src"), 0.0, "one step");
    r.frames(2);
    r.click(r.hits().formant[1].center());
    assert_eq!(r.get("formant"), 0.0, "Follow");
    r.app.undo();
    assert_eq!(r.get("formant"), 1.0, "one step");
    r.frames(1);

    // The key and the scale: their lists open under them.
    r.click(r.hits().key.center());
    assert!(r.count("D#") > 0, "the keys listed");
    let row = r.words.iter().rev().find(|(t, _)| t == "D#").unwrap().1;
    r.click(row.center());
    assert_eq!(r.get("key"), 3.0, "D#");
    r.app.undo();
    assert_eq!(r.get("key"), 9.0, "one step");
    r.frames(1);
    r.click(r.hits().scale.center());
    let row = r.word("Dorian").expect("the scales listed");
    r.click(row.center());
    assert_eq!(r.get("scale"), 5.0, "Dorian");
    r.app.undo();
    assert_eq!(r.get("scale"), 2.0, "one step");
    r.frames(1);

    // Each note on its key: E4 left alone goes back to the scale, a right-click leaves G3
    // alone, a click removes C4 — one step each.
    let key = |r: &Rig, n: i32| r.hits().key_of(n).unwrap_or_else(|| panic!("{n} in view"));
    r.click(key(&r, 64).center());
    assert_eq!(r.get("n4"), 0.0, "E back to the scale");
    r.app.undo();
    assert_eq!(r.get("n4"), 3.0);
    r.frames(1);
    r.right_click(key(&r, 55).center());
    assert_eq!(r.get("n7"), 3.0, "G left alone");
    r.app.undo();
    assert_eq!(r.get("n7"), 2.0);
    r.frames(1);
    r.click(key(&r, 60).center());
    assert_eq!(r.get("n0"), 2.0, "C removed");
    r.app.undo();
    assert_eq!(r.get("n0"), 0.0);
    r.frames(1);
    // The column scrolls by its caps.
    r.click(r.hits().up.center());
    assert_eq!(r.now().lanes.0, 49, "▲: a note higher");
    assert!(r.has("G#4") && !r.has("C3"));
    r.click(r.hits().down.center());
    r.click(r.hits().down.center());
    assert_eq!(r.now().lanes.0, 47, "▼▼: two lower");
    // Reset notes, from the ⋯ menu, in one step.
    r.choose("Reset notes");
    assert_eq!(r.notes(), [0.0; 12], "every note as the scale says");
    r.app.undo();
    assert_eq!(r.get("n4"), 3.0, "one step");
    assert_eq!(r.get("n7"), 2.0);
    r.frames(2);
    seen.extend(r.controls());
    for name in [
        "Speed",
        "Amount",
        "Humanise",
        "Flex",
        "Vibrato",
        "Depth",
        "Rate",
        "Throat",
        "Transpose",
        "A4",
        "Targets",
        "Key",
        "Scale",
        "Formants",
    ] {
        assert!(seen.contains(name), "{name} on the booth: {seen:?}");
    }

    // Classic from the ⋯ menu: the cards of before, every one of their controls on the booth.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("tonus"));
    assert!(!r.has("Retune"), "the cards, not the booth");
    assert!(r.has("More"));
    assert!(r.app.fx.tonus.geometry.is_some(), "the cards drawn");
    r.app.fx.tonus.more = true;
    r.frames(2);
    let mut classic = r.controls();
    r.app.fx.tonus.more = false;
    // Classic names its menus and its source's keys by their help lines.
    for (tip, name) in [
        ("tonus.key_tip", "Key"),
        ("tonus.scale_tip", "Scale"),
        ("tonus.src_tip", "Targets"),
    ] {
        if classic.remove(&cantus_ui::i18n::t(tip)) {
            classic.insert(name.to_string());
        }
    }
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the booth: {classic:?} vs {seen:?}"
    );
    assert_eq!(
        r.app.settings.unit_views.get("tonus").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"tonus\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("tonus"), "kept across starts");
    assert!(!again.has("Retune"));
    again.choose("The booth");
    again.frames(2);
    assert!(!face::classic("tonus"));
    assert!(again.has("Retune"), "the booth again");

    // With faces off: the cards, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has("Retune"));
    let more = again.app.fx.tonus.chrome.more_button;
    if let Some(more) = more {
        again.click(more.center());
        assert!(again.word("The booth").is_none(), "no face rows");
        again.click(Pos2::new(5.0, 5.0));
    }
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// The tuner's reading from a telemetry header, as the face reads it.
fn reading_of(h: &cantus_engine::fx::tonus::Header, trans: f32) -> Option<(i32, f32, f32)> {
    let pitch = h.pitch?;
    let note = match h.target {
        Some(t) if !h.on_bypass => t,
        _ => pitch.round() as i32,
    };
    let out = if h.shift == 0.0 {
        pitch
    } else {
        pitch + h.shift - trans
    };
    Some((
        note,
        (pitch - note as f32) * 100.0,
        (out - note as f32) * 100.0,
    ))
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

/// Through the real engine: a lead line (a synth singing), Tonus on its strip. The chart
/// is the unit's telemetry — what was sung and what came out fill it — and the tuner
/// reads the note it is tuned to and the voice's cents from it. Stopped, the chart holds
/// and the face rests.
#[test]
fn the_chart_reads_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("tonus", "booth");
    let lead = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Vocal);
    let (mut r, mut proc) = Rig::with(lead);
    r.set("speed", 25.0);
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
    let mut readings = 0;
    for i in 0..60 {
        let out = heard(&mut proc, 4);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (60 - 1 - i) * 4 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
        let h = r.app.fx.tonus.header;
        if let (Some((note, sung, out)), Some(got)) = (reading_of(&h, 0.0), r.now().reading) {
            assert_eq!(got.note, note, "the note it is tuned to");
            assert!((got.sung_ct - sung).abs() < 1e-3, "{got:?} vs {sung}");
            assert!((got.out_ct - out).abs() < 1e-3, "{got:?} vs {out}");
            readings += 1;
        }
    }
    assert!(loud > 1e-3, "the lead plays");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    assert!(readings > 5, "the tuner read the voice: {readings}");
    let now = r.now();
    assert!(now.voiced > 50, "the chart filled: {now:?}");
    let tel = r.app.fx_telemetry_of(r.fx, EffectKind::AutoTune);
    assert_eq!(
        cantus_engine::fx::tonus::header(&tel).seq,
        r.app.fx.tonus.header.seq,
        "the editor reads the unit's telemetry"
    );
    assert!(
        r.app.fx.tonus.booth.live(),
        "playing: the face wants frames"
    );
    assert!(r.has("cents from") || r.words.iter().any(|(t, _)| t.starts_with("cents from")));

    // Stopped: the tails die while the blocks still run; past a quarter of a second of
    // silence the chart holds and the face rests.
    r.app.toggle_play();
    for _ in 0..12 {
        heard(&mut proc, 30);
        r.frames(1);
    }
    r.frames(8);
    let held = r.now();
    for _ in 0..6 {
        heard(&mut proc, 30);
        r.frames(1);
    }
    r.frames(8);
    assert_eq!(r.now().columns, held.columns, "the chart holds (ADR 0106)");
    assert_eq!(r.now().voiced, held.voiced);
    assert_eq!(r.now().reading, held.reading, "and so does the tuner");
    assert!(r.now().reading.is_some(), "holding the last voice");
    assert!(
        !r.app.fx.tonus.booth.live(),
        "at rest, the face asks for no frame"
    );
}

/// A Tonus whose blocks keep running on silence: the chart scrolls a quarter of a second
/// into it, then holds — the silent columns held back, the picture still, no frame asked —
/// and when the voice comes back the gap comes in with it, so the clock stays true.
#[test]
fn a_silent_tonus_holds_its_chart() {
    use cantus_engine::FxUnit as _;
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("tonus", "booth");
    let mut r = Rig::new();
    let spec = r.app.project().effect(r.strip, r.fx).unwrap().spec.clone();
    let mut unit = cantus_engine::fx::tonus::Unit::new(48_000.0);
    unit.configure(&spec);
    let voice = cantus_ui::views::fx::tonus::demo_signal(2.35, 48_000.0);
    let mut at = 0usize;
    // One frame's worth of blocks: 50 ms.
    let mut frame = |r: &mut Rig, loud: bool| {
        for _ in 0..5 {
            let mut l: Vec<f32> = (0..480)
                .map(|i| {
                    if loud {
                        voice[(at + i) % voice.len()]
                    } else {
                        0.0
                    }
                })
                .collect();
            at += 480;
            let mut rr = l.clone();
            unit.process(&mut l, &mut rr, None);
        }
        r.app.fx.injected = Some(unit.telemetry());
        r.frames(1);
    };
    for _ in 0..20 {
        frame(&mut r, true);
    }
    assert!(r.app.fx.tonus.booth.live(), "singing: frames wanted");
    assert!(r.now().voiced > 100, "{:?}", r.now());
    assert_eq!(r.now().held_back, 0);
    let mut last = r.now();
    for i in 0..14 {
        frame(&mut r, false);
        let now = r.now();
        if i >= 8 {
            assert!(now.held_back > last.held_back, "silence held back: {now:?}");
            assert_eq!(now.columns, last.columns, "the chart stands still");
            assert_eq!(now.voiced, last.voiced);
        }
        last = now;
    }
    r.frames(8);
    assert!(!r.app.fx.tonus.booth.live(), "silent: the face rests");
    // The voice again: the silence comes in first, then the voice at the right edge.
    let gap = r.now().held_back;
    frame(&mut r, true);
    assert_eq!(r.now().held_back, 0, "the gap taken in ({gap} columns)");
    assert!(r.app.fx.tonus.booth.live());
}
