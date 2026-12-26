//! Porta's door end to end (round 51's third batch, ADR 0190's way), on the boot path: an
//! app made by `CantusApp::assemble`, Porta inserted on a strip and its editor opened as a
//! user opens it, drawn by the app's own frame:
//!
//! - the door is the face with nothing chosen, and every control of the editor is on it —
//!   the style's rotary and words, what opens it (the bat), Threshold, Range, Hysteresis,
//!   Ratio, Knee, the four times, the key's source, what you hear, its two filters and their
//!   slope, and, played by notes, the track and Velocity — each change undone in one step;
//!   the glass's lines, square, dot, ring and handles drag the parameters they draw; its
//!   words are the parameters' (OPENS −30.0 dB, CLOSES −36.0 dB, RANGE 40 dB);
//! - through the real engine, the glass is the unit's telemetry: the history fills while
//!   the band plays, the lamps follow the gain, and played by notes the notes lane shows
//!   the note-ons with the velocities the track plays; stopped, it holds and the face asks
//!   for no frame (ADR 0192);
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn by
//!   the next start; *The door* brings it back; with *Units wear their own faces* off the
//!   menu offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::gate::door::{Hits, Now, View};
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
    /// The app as it starts, Porta added to a track and its editor open.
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
        app.add_effect(strip, EffectKind::Gate);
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

    /// No two words of the face overlap (their glyph rows), in whatever state it is in.
    fn apart(&self, state: &str) {
        let body = self
            .hits()
            .glass
            .union(self.hits().slope[2])
            .union(self.hits().styles[0]);
        let body = if self.hits().slope[2] == Rect::NOTHING {
            self.hits()
                .glass
                .union(self.hits().vel)
                .union(self.hits().styles[0])
        } else {
            body
        };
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

    fn hits(&self) -> Hits {
        self.app.fx.gate.door.hits
    }

    fn now(&self) -> Now {
        self.app.fx.gate.door.now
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
        let more = self.app.fx.gate.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self
            .words
            .iter()
            .rev()
            .find(|(t, _)| t == row)
            .map(|(_, r)| *r)
            .unwrap_or_else(|| panic!("no row {row:?}"));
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
fn the_door_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(!face::classic("porta"), "the door with nothing chosen");
    for (k, v) in [
        ("thr", -30.0),
        ("hyst", 6.0),
        ("range", 40.0),
        ("style", 0.0),
        ("trig", 0.0),
        ("listen", 0.0),
        ("key_slope", 24.0),
        ("hpf", 150.0),
        ("lpf", 8_000.0),
    ] {
        r.set(k, v);
    }
    r.frames(2);
    assert!(r.has("Style") && r.has("The door") && r.has("Time") && r.has("Key"));
    assert!(r.has("Level") && r.has("Transfer") && r.has("Key filter"));
    // Its words are the parameters'.
    assert!(r.has("\u{2212}30.0 dB"), "OPENS at the threshold");
    assert!(r.has("\u{2212}36.0 dB"), "CLOSES a hysteresis under it");
    assert!(r.has("40 dB"), "RANGE");
    assert!(r.has("Lowers what falls below") && r.has("Peak detector, dB lines"));
    assert_eq!(r.app.fx.gate.door.view, View::Level);
    r.apart("Level");
    let mut seen = r.controls();

    // The style: a word chooses, the rotary steps; one undo step each.
    r.click(r.hits().styles[2].center());
    assert_eq!(r.get("style"), 2.0, "Vocal");
    assert!(
        r.has("RMS detector, an S curve"),
        "Vocal says how it listens"
    );
    r.app.undo();
    assert_eq!(r.get("style"), 0.0);
    r.frames(1);
    r.click(r.hits().style.center());
    assert_eq!(r.get("style"), 1.0, "the rotary steps on");
    r.app.undo();
    r.frames(1);
    r.set("style", 4.0);
    r.frames(2);
    assert!(r.has("Raises what rises above") && r.has("Added"));
    r.apart("Upward");
    r.set("style", 0.0);
    r.frames(1);

    // The knobs.
    let h = r.hits();
    for (rect, key) in [
        (h.thr, "thr"),
        (h.range, "range"),
        (h.hyst, "hyst"),
        (h.ratio, "ratio"),
        (h.knee, "knee"),
        (h.att, "att"),
        (h.hold, "hold"),
        (h.rel, "rel"),
        (h.look, "look"),
        (h.hpf, "hpf"),
        (h.lpf, "lpf"),
    ] {
        r.nudge(rect, key);
    }
    // What you hear and the filters' slope.
    r.click(r.hits().hear[2].center());
    assert_eq!(r.get("listen"), 2.0, "Removed");
    r.app.undo();
    assert_eq!(r.get("listen"), 0.0, "one step");
    r.click(r.hits().slope[0].center());
    assert_eq!(r.get("key_slope"), 12.0);
    r.app.undo();
    assert_eq!(r.get("key_slope"), 24.0, "one step");
    r.frames(1);
    // The key's source: its list opens under it.
    let own = r.words.iter().filter(|(t, _)| t == "Its own input").count();
    r.click(r.hits().source.center());
    assert!(
        r.words.iter().filter(|(t, _)| t == "Its own input").count() > own,
        "the sources listed"
    );
    r.click(r.hits().source.center());

    // The glass: the open line, the close line, the range's square.
    let g = &r.app.fx.gate.door.glass;
    let (oy, cy, sq) = (g.open_y, g.close_y, g.range_handle.center());
    let x = r.hits().plot.center().x;
    r.drag(Pos2::new(x, oy), Vec2::new(0.0, -20.0));
    assert!(
        r.get("thr") > -30.0,
        "the open line raised: {}",
        r.get("thr")
    );
    assert_eq!(r.get("hyst"), 6.0, "the close line came along");
    r.app.undo();
    assert_eq!(r.get("thr"), -30.0, "one step");
    r.frames(1);
    r.drag(Pos2::new(x, cy), Vec2::new(0.0, 20.0));
    assert!(
        r.get("hyst") > 6.0,
        "the close line lowered: {}",
        r.get("hyst")
    );
    r.app.undo();
    assert_eq!(r.get("hyst"), 6.0, "one step");
    r.frames(1);
    r.drag(sq, Vec2::new(0.0, 20.0));
    assert_eq!(
        r.get("range"),
        50.0,
        "the square down 20 points: 10 dB more"
    );
    r.app.undo();
    assert_eq!(r.get("range"), 40.0, "one step");
    r.frames(1);

    // Transfer: the loop read in words; the dot drags the threshold, the square the range.
    r.click(r.hits().tabs[1].center());
    assert_eq!(r.app.fx.gate.door.view, View::Transfer);
    assert!(r.has("Open: out follows in") && r.has("Shut: 40 dB lower"));
    r.apart("Transfer");
    let g = &r.app.fx.gate.door.glass;
    let (dot, square) = (g.dot, g.square);
    r.drag(dot, Vec2::new(20.0, 0.0));
    assert!(
        r.get("thr") > -30.0,
        "the dot moved right: {}",
        r.get("thr")
    );
    r.app.undo();
    assert_eq!(r.get("thr"), -30.0);
    r.frames(1);
    r.drag(square, Vec2::new(0.0, 20.0));
    assert!(
        r.get("range") > 40.0,
        "the square lower: {}",
        r.get("range")
    );
    r.app.undo();
    assert_eq!(r.get("range"), 40.0);
    r.frames(1);
    // Key filter: the band over the spectrum, its handles dragged.
    r.click(r.hits().tabs[2].center());
    assert_eq!(r.app.fx.gate.door.view, View::KeyFilter);
    assert!(r.has("What opens") && r.has("HP 150 Hz") && r.has("LP 8.0 kHz"));
    r.apart("Key filter");
    let hp = r.app.fx.gate.door.glass.hp;
    r.drag(hp, Vec2::new(40.0, 0.0));
    assert!(r.get("hpf") > 150.0, "HP moved up: {}", r.get("hpf"));
    r.app.undo();
    assert_eq!(r.get("hpf"), 150.0);
    r.frames(1);
    r.click(r.hits().tabs[0].center());
    assert_eq!(r.app.fx.gate.door.view, View::Level);

    // Learn, Hits, the clip's drum.
    r.click(r.hits().learn.center());
    assert!(r.app.fx.gate.learning.is_some(), "learning");
    r.click(r.hits().learn.center());
    assert!(
        r.app.fx.gate.learning.is_none(),
        "learnt (or nothing to learn)"
    );
    let capturing = r.app.fx.gate.capturing;
    r.click(r.hits().hits_key.center());
    assert_ne!(r.app.fx.gate.capturing, capturing, "Hits toggles");
    r.click(r.hits().hits_key.center());
    let kicks = r.words.iter().filter(|(t, _)| t == "Kick").count();
    r.right_click(r.hits().to_clip.center());
    assert!(
        r.words.iter().filter(|(t, _)| t == "Kick").count() > kicks,
        "the drums listed"
    );
    r.click(Pos2::new(5.0, 5.0));

    // Opens on Notes: the key's panel becomes the notes'.
    r.click(r.hits().trig[1].center());
    assert_eq!(r.get("trig"), 1.0);
    r.frames(1);
    assert!(r.has("Notes") && r.has("Velocity") && r.has("A note held"));
    assert!(r.hits().hpf == Rect::NOTHING && r.hits().vel != Rect::NOTHING);
    assert!(
        r.hits().learn == Rect::NOTHING,
        "nothing to learn from notes"
    );
    r.apart("Notes");
    let vel = r.hits().vel;
    r.nudge(vel, "vel");
    seen.extend(r.controls());
    r.click(r.hits().trig_nut.center());
    assert_eq!(r.get("trig"), 0.0, "the nut steps back");
    r.app.undo();
    assert_eq!(r.get("trig"), 1.0, "one step");
    r.set("trig", 0.0);
    r.frames(2);
    seen.extend(r.controls());
    for name in [
        "Threshold",
        "Range",
        "Hysteresis",
        "Ratio",
        "Knee",
        "Attack",
        "Hold",
        "Release",
        "Lookahead",
        "Key HP",
        "Key LP",
        "Velocity",
        "Style",
        "Opens on",
        "Hear",
        "Slope",
    ] {
        assert!(seen.contains(name), "{name} on the door: {seen:?}");
    }

    // Classic from the ⋯ menu: the cards of before, every one of their controls on the door.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("porta"));
    assert!(!r.has("The door"), "the cards, not the door");
    assert!(r.has("Learn and hits"));
    let mut classic = r.controls();
    r.set("trig", 1.0);
    classic.extend(r.controls());
    r.set("trig", 0.0);
    r.click(r.app.fx.gate.chrome.more_button.unwrap().center());
    r.frames(1);
    r.click(Pos2::new(5.0, 5.0));
    // Classic names its slope's keys by their help line.
    if classic.remove("The key filters' slope, dB per octave.") {
        classic.insert("Slope".to_string());
    }
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the door: {classic:?} vs {seen:?}"
    );
    assert_eq!(
        r.app.settings.unit_views.get("porta").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"porta\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("porta"), "kept across starts");
    assert!(!again.has("The door"));
    again.choose("The door");
    again.frames(2);
    assert!(!face::classic("porta"));
    assert!(again.has("The door"), "the door again");

    // With faces off: the cards, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has("The door"));
    let more = again.app.fx.gate.chrome.more_button.expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The door").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// Through the real engine: a band's first part (the drums), Porta on its strip. The glass
/// is the unit's telemetry — the history fills, the lamps and the meter are the gain it
/// sends — and played by the drums' own notes, the notes lane shows the note-ons with the
/// velocities the part plays. Stopped, the glass holds and the face rests.
#[test]
fn the_glass_reads_what_the_engine_runs() {
    use cantus_dsp::porta::telemetry;
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("porta", "door");
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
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
        ("thr", -30.0),
        ("hyst", 6.0),
        ("range", 40.0),
        ("hold", 20.0),
        ("rel", 100.0),
        ("trig", 0.0),
    ] {
        r.set(k, v);
    }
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
    let mut opens = Vec::new();
    for i in 0..40 {
        let out = heard(&mut proc, 4);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (40 - 1 - i) * 4 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
        opens.push(r.now().open);
    }
    assert!(loud > 1e-3, "the part plays");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    assert!(r.app.fx.gate.history.len() > 100, "the history filled");
    assert!(r.now().columns > 100);
    assert!(
        opens.iter().any(|o| *o > 0.9) && opens.iter().any(|o| *o < 0.5),
        "the door opens and shuts with the drums: {opens:?}"
    );
    let tel = r.app.fx_telemetry_of(r.fx, EffectKind::Gate);
    let want = (1.0 + tel[telemetry::GAIN] / 40.0).clamp(0.0, 1.0);
    assert!(
        (r.now().open - want).abs() < 1e-6,
        "the lamps are the gain the unit sends: {} vs {want}",
        r.now().open
    );
    assert_eq!(r.now().lit, (want * 10.0).round() as usize);
    assert!(r.app.fx.gate.door.live(), "playing: the face wants frames");

    // Stopped: the tails die while the blocks still run (a stopped song's units run
    // theirs); past a quarter of a second of silence the glass holds and the face rests.
    r.app.toggle_play();
    heard(&mut proc, 400);
    for _ in 0..6 {
        heard(&mut proc, 30);
        r.frames(1);
    }
    r.frames(6);
    let held = r.now();
    assert!(held.held_back > 0, "the silence held back: {held:?}");
    for _ in 0..4 {
        heard(&mut proc, 30);
        r.frames(1);
    }
    r.frames(6);
    assert_eq!(r.now().columns, held.columns, "the glass holds (ADR 0192)");
    assert_eq!(r.now().open, held.open, "and so do the lamps");
    assert!(
        !r.app.fx.gate.door.live(),
        "at rest, the face asks for no frame"
    );

    // Played by the drums' own notes: the notes lane shows the note-ons the part plays.
    let drums = r.app.project().tracks[0].id;
    let played: BTreeSet<u8> = r.app.project().tracks[0]
        .clips
        .iter()
        .flat_map(|c| c.notes.iter().map(|n| n.velocity))
        .collect();
    assert!(!played.is_empty(), "the drums have notes");
    r.set("trig", 1.0);
    let (strip, effect) = (r.strip, r.fx);
    r.app.exec(Command::SetEffectMidiSource {
        strip,
        effect,
        source: Some(drums),
    });
    r.frames(2);
    r.app.toggle_play();
    let mut stems = 0;
    let mut velocities = BTreeSet::new();
    for _ in 0..40 {
        heard(&mut proc, 4);
        r.frames(1);
        let now = r.now();
        stems = stems.max(now.stems);
        velocities.extend(now.last_velocity);
    }
    r.app.toggle_play();
    assert!(stems > 2, "the notes lane shows the note-ons: {stems}");
    assert!(r.now().bars > 0, "and the notes held");
    assert!(
        velocities.is_subset(&played),
        "the velocities the part plays: {velocities:?} of {played:?}"
    );
    assert!(r.has("NOTES FROM drums") || r.has("NOTES FROM Drums"));
}

/// A gate whose blocks keep running on silence (a stopped song's units still run theirs):
/// the history keeps a quarter of a second of the silence, then holds — its newest silent
/// columns are held back, the picture stands still and the face asks for no frame.
#[test]
fn a_silent_gate_holds_its_glass() {
    use cantus_dsp::porta::Porta;
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("porta", "door");
    let mut r = Rig::new();
    let spec = r.app.project().effect(r.strip, r.fx).unwrap().spec.clone();
    let mut g = Porta::new(48_000.0);
    g.set(&cantus_engine::fx::gate::settings(&spec));
    // One frame's worth of blocks: 24 columns of 5 ms.
    let frame = |r: &mut Rig, g: &mut Porta, loud: bool| {
        let mut t = [0.0f32; 64];
        for b in 0..12 {
            let mut l: Vec<f32> = (0..480)
                .map(|i| {
                    if loud && b < 4 {
                        0.5 * cantus_dsp::math::sin(i as f32 * 0.07)
                    } else {
                        0.0
                    }
                })
                .collect();
            let mut rr = l.clone();
            g.process(&mut l, &mut rr, None);
        }
        g.write_telemetry(&mut t);
        r.app.fx.injected = Some(t);
        r.frames(1);
    };
    for _ in 0..10 {
        frame(&mut r, &mut g, true);
    }
    assert!(r.app.fx.gate.door.live(), "sounding: frames wanted");
    assert_eq!(r.now().held_back, 0);
    let mut last = r.now();
    for i in 0..12 {
        frame(&mut r, &mut g, false);
        let now = r.now();
        if i >= 6 {
            assert!(now.held_back > last.held_back, "silence held back: {now:?}");
            assert_eq!(now.columns, last.columns, "the glass stands still");
        }
        last = now;
    }
    r.frames(8);
    assert!(!r.app.fx.gate.door.live(), "silent: the face rests");
}
