//! Nitor's «Sun and spectrum» end to end (round 51's second batch, ADR 0190's way), on the
//! boot path: an app made by `CantusApp::assemble`, Nitor inserted on a strip and its
//! editor opened as a user opens it, drawn by the app's own frame:
//!
//! - the sun is the face with nothing chosen, and every control of the editor is on it —
//!   Amount, the five characters, the low end's Key, keyboard, «Sub follows», crossover
//!   handle and four knobs, the exciter's four, the level match, Mix and Output — each
//!   change undone in one step; its words are the parameters' («G1», «36.7 Hz», «150 Hz»);
//! - fed the demo's song (the unit's own DSP, as a playing engine would), the glass and
//!   the low end draw the unit's numbers: the ring's band gains, «Tight now» and «Sub now»
//!   are the telemetry's, the bass is measured where the song's bass plays, the sub sits
//!   on its frequency, the tone carries the lift exactly; with no new sound nothing is
//!   remade and the face rests;
//! - through the real engine (a bass line), the face reads and then holds when it stops;
//! - *Classic* in the ⋯ menu brings the corona and cards of before with the same controls,
//!   kept in `settings.json` and worn by the next start; *Sun and spectrum* brings it back;
//!   with *Units wear their own faces* off the menu offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::nitor::{self, sun::Hits};
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1800.0, 1000.0);
/// The strip's title: only the sun has it.
const WHAT: &str = "What it does";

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
}

impl Rig {
    /// The app as it starts, Nitor added to a track and its editor open.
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
        app.add_effect(strip, EffectKind::Enhancer);
        let fx = app
            .project()
            .strip(strip)
            .unwrap()
            .effects
            .last()
            .unwrap()
            .id;
        app.open_effect_editor(strip, fx);
        app.fx.pos = Some(egui::pos2(10.0, 10.0));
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

    /// A word painted, whatever its case and its spaces.
    fn has(&self, text: &str) -> bool {
        let plain = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        self.words
            .iter()
            .any(|(t, _)| plain(t).eq_ignore_ascii_case(&plain(text)))
    }

    fn said(&self) -> Vec<&str> {
        self.words.iter().map(|(t, _)| t.as_str()).collect()
    }

    fn word(&self, text: &str) -> Option<Rect> {
        self.words.iter().find(|(t, _)| t == text).map(|(_, r)| *r)
    }

    fn hits(&self) -> Hits {
        self.app.fx.nitor.sun.hits
    }

    /// A knob moved by a drag (up, or down when up moves nothing), then undone.
    fn nudge(&mut self, rect: Rect, key: &str) {
        let before = self.get(key);
        let at = rect.center();
        self.drag(at, Vec2::new(0.0, -60.0));
        if self.get(key) == before {
            self.drag(at, Vec2::new(0.0, 60.0));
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
        let more = self.app.fx.nitor.chrome.more_button.expect("the ⋯ key");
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
fn the_sun_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(!face::classic("nitor"), "the sun with nothing chosen");
    assert!(r.has(WHAT), "the sun is shown: {:?}", r.said());
    for w in [
        "Character",
        "Output",
        "Exciter",
        "Low end",
        "Tuned to",
        "Sub follows",
        "Level match",
        "Up to",
        "Tight now",
        "Sub now",
        "Even",
        "Odd",
    ] {
        assert!(r.has(w), "{w}: {:?}", r.said());
    }

    // Its words are the parameters'.
    for (k, v) in [
        ("amount", 0.5),
        ("key", 3.0),
        ("xover", 150.0),
        ("sub", 0.4),
        ("out", -2.0),
        ("submode", 1.0),
    ] {
        r.set(k, v);
    }
    r.frames(2);
    assert!(r.has("50 %"), "the sun's amount: {:?}", r.said());
    assert!(
        r.has("D1") && r.has("36.7 Hz"),
        "tuned to D: {:?}",
        r.said()
    );
    assert!(r.has("D"), "the key field");
    assert!(r.has("150 Hz"), "the crossover's chip");
    assert!(
        r.has("40") && r.has("\u{2212}2.0"),
        "Sub's and Output's wells"
    );
    assert!(
        r.has("Sub on D1 \u{b7} 37 Hz"),
        "the strip's sub: {:?}",
        r.said()
    );
    // Not played yet: the live readings say so.
    assert!(r.has("\u{2014}"), "no reading before the unit runs");

    // Every knob: dragged, one undo each.
    let h = r.hits();
    for (i, key) in nitor::sun::KNOBS.iter().enumerate() {
        r.nudge(h.knobs[i], key);
    }
    // A facet chooses the character.
    r.click(r.hits().facets[2].center());
    assert_eq!(r.get("char"), 2.0, "Warm");
    r.app.undo();
    assert_eq!(r.get("char"), 0.0, "one step");
    // The level match's pills, «Sub follows»' pills.
    r.click(r.hits().match_pills[0].center());
    assert_eq!(r.get("match"), 0.0, "level match off");
    r.app.undo();
    assert_eq!(r.get("match"), 1.0, "one step");
    r.click(r.hits().sub_pills[0].center());
    assert_eq!(r.get("submode"), 0.0, "the octave");
    r.app.undo();
    assert_eq!(r.get("submode"), 1.0);
    // The keyboard tunes to a key of its own.
    r.click(r.hits().keys[7].center());
    assert_eq!(r.get("key"), 8.0, "G");
    r.frames(1);
    assert!(r.has("G1") && r.has("49.0 Hz"), "{:?}", r.said());
    r.app.undo();
    assert_eq!(r.get("key"), 3.0, "one step");
    // The black keys answer over the white ones.
    r.click(r.hits().keys[6].center());
    assert_eq!(r.get("key"), 7.0, "F sharp");
    // The key field's list brings the song's back.
    r.click(r.hits().key_field.center());
    let row = r.word("The song's").expect("the list is open");
    r.click(row.center());
    assert_eq!(r.get("key"), 0.0, "the song's key");
    r.app.undo();
    assert_eq!(r.get("key"), 7.0, "one step");
    // The crossover's handle, dragged right, and back in one undo.
    let before = r.get("xover");
    r.drag(r.hits().handle.center(), Vec2::new(30.0, 0.0));
    assert!(r.get("xover") > before + 5.0, "{}", r.get("xover"));
    r.app.undo();
    assert_eq!(r.get("xover"), before, "one step");
    r.frames(1);
    let sun = r.controls();
    for name in [
        "Amount",
        "Character",
        "Sub",
        "Sub follows",
        "Bass harmonics",
        "Tight",
        "Lift on the tonic",
        "Low band up to",
        "Body",
        "Presence",
        "Air",
        "Colour",
        "Level match",
        "Key",
        "Mix",
        "Output",
    ] {
        assert!(sun.contains(name), "{name} on the sun: {sun:?}");
    }

    // Classic from the ⋯ menu: the corona and cards of before, the same controls, kept.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("nitor"));
    assert!(!r.has(WHAT), "the cards, not the sun");
    assert_eq!(r.controls(), sun, "Classic's controls are the sun's");
    assert_eq!(
        r.app.settings.unit_views.get("nitor").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"nitor\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("nitor"), "kept across starts");
    assert!(!again.has(WHAT));
    again.choose("Sun and spectrum");
    again.frames(2);
    assert!(!face::classic("nitor"));
    assert!(again.has(WHAT), "the sun again");

    // With faces off: the cards, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has(WHAT));
    let more = again.app.fx.nitor.chrome.more_button.expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("Sun and spectrum").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// Fed the demo's song (the unit's own DSP, as a playing engine would): the ring's gains,
/// the live readings, the bass measured, the sub, the tone — the unit's; then it rests.
#[test]
fn the_glass_and_the_low_end_draw_the_units_numbers() {
    use cantus_engine::fx::nitor as t;
    cantus_ui::views::fx::unit_view::set_view("nitor", "sun");
    let mut r = Rig::new();
    nitor::demo_setup(&mut r.app, r.strip, r.fx);
    cantus_ui::views::fx::demo_feed(&mut r.app, EffectKind::Enhancer);
    r.frames(3);
    let tel = r.app.fx.injected.expect("the demo's telemetry");
    let face = &r.app.fx.nitor.sun;
    // The ring: the character's dynamics now.
    assert!(face.pic.bands_live, "the bands are the telemetry's");
    for i in 0..4 {
        assert_eq!(face.pic.bands_db[i], tel[t::T_BANDS + i], "band {i}");
        let mut w = String::new();
        cantus_ui::views::fx::modfx::db_pill(tel[t::T_BANDS + i], &mut w);
        assert!(r.has(&w), "band {i}'s gain {w}: {:?}", r.said());
    }
    // The live readings.
    let d = &face.drawn;
    assert_eq!(d.tight_now, Some(tel[t::T_TIGHT].min(0.0)));
    assert_eq!(d.sub_now, Some(tel[t::T_SUB]));
    assert!(tel[t::T_TIGHT] < -0.05, "the demo is tightened");
    let tight = format!("\u{2212}{:.1} dB", -tel[t::T_TIGHT]);
    let sub = format!("\u{2212}{:.1} dBFS", -tel[t::T_SUB]);
    assert!(
        r.has(&tight) && r.has(&sub),
        "{tight} {sub}: {:?}",
        r.said()
    );
    // Tuned to the song's G, the sub on it.
    assert!(
        r.has("G1") && r.has("The song's \u{b7} G"),
        "{:?}",
        r.said()
    );
    let (hz, db) = d.sub.expect("the sub drawn");
    assert_eq!(hz, tel[t::T_SUB_HZ]);
    assert!((hz - 49.0).abs() < 0.5, "the sub on G1: {hz}");
    assert_eq!(db, tel[t::T_SUB]);
    assert!(r.has("Sub on G1 \u{b7} 49 Hz"), "{:?}", r.said());
    // The bass heard: the song's bass is on G1 (49 Hz) and its octave.
    let bass = &face.bass;
    assert!(bass.heard, "the bass measured");
    let (most, _) =
        bass.db.iter().enumerate().fold(
            (0, f32::MIN),
            |(i, m), (j, &v)| if v > m { (j, v) } else { (i, m) },
        );
    let at = nitor::lowend::point_hz(most);
    assert!(
        (40.0..60.0).contains(&at),
        "the bass's strongest at {at} Hz"
    );
    // The tone carries the lift's bells: on the tonic its gain is the bands' plus 6 dB × the
    // lift in force, with the octave's bell (half as high, Q 2.5) adding its skirt — under
    // a tenth of a dB at this lift; on the octave, half of it plus the tonic's skirt.
    let spec = r.app.project().effect(r.strip, r.fx).unwrap().spec.clone();
    let ns = cantus_engine::fx::nitor::settings(&spec, Some(7));
    let lift = ns.levels().lift;
    assert_eq!(face.pic.lift, lift);
    let flat = without_lift(&face.pic, face.pic.tonic_hz);
    let with = face.pic.tone_db(face.pic.tonic_hz);
    let over = with - flat - 6.0 * lift;
    assert!(
        (0.0..0.1).contains(&over),
        "the lift at the tonic: {with} − {flat} vs {}",
        6.0 * lift
    );
    let octave = 2.0 * face.pic.tonic_hz;
    let over = face.pic.tone_db(octave) - without_lift(&face.pic, octave) - 3.0 * lift;
    assert!(
        (0.0..0.3).contains(&over),
        "the lift on the octave: {over} over {}",
        3.0 * lift
    );
    // The exciter's harmonics are its levels in force.
    assert_eq!(face.pic.excite, ns.levels().excite);
    // The level match's words.
    let mut m = String::new();
    cantus_ui::views::fx::modfx::db_pill(tel[t::T_MATCH], &mut m);
    assert!(
        r.has(&format!("Heard as colour, not loudness: {m}")),
        "{:?}",
        r.said()
    );

    // No new sound: nothing remade, and the face rests.
    let made = r.app.fx.nitor.sun.bass.made;
    r.frames(10);
    assert_eq!(r.app.fx.nitor.sun.bass.made, made, "not remade");
    assert!(!r.app.fx.nitor.sun.live(), "the face rests");
}

/// The tone without the lift: the bands alone.
fn without_lift(pic: &nitor::glass::Picture, f: f32) -> f32 {
    let mut p = *pic;
    p.lift = 0.0;
    p.tone_db(f)
}

/// Through the real engine: a bass line, Nitor on its strip. The face reads what the unit
/// does; stopped, it holds and rests.
#[test]
fn the_engine_feeds_the_sun_and_it_rests_when_the_sound_stops() {
    cantus_ui::views::fx::unit_view::set_view("nitor", "sun");
    let bass = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bass);
    let (mut r, mut proc) = Rig::with(bass);
    nitor::demo_setup(&mut r.app, r.strip, r.fx);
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
    for i in 0..80 {
        let out = heard(&mut proc, 3);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (80 - 1 - i) * 3 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
    }
    assert!(loud > 1e-3, "the bass plays");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    let face = &r.app.fx.nitor.sun;
    assert!(face.drawn.tight_now.is_some(), "the readings are live");
    assert!(face.pic.bands_live, "the ring reads the dynamics");
    // (The bass curve reads the analyser tap's pairs, which a manual engine has no ring
    // for: `the_glass_and_the_low_end_draw_the_units_numbers` feeds them as the tap does.)
    assert!(face.live(), "the face moves with the sound");

    // Stopped: the picture holds and the face comes to rest.
    r.app.toggle_play();
    for _ in 0..10 {
        heard(&mut proc, 8);
        r.frames(1);
    }
    for _ in 0..10 {
        heard(&mut proc, 8);
        r.frames(1);
    }
    assert!(!r.app.fx.nitor.sun.live(), "the face rests");
}
