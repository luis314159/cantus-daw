//! Saltus's leap end to end (round 51's third batch, ADR 0190's way), on the boot path: an
//! app made by `CantusApp::assemble`, Saltus inserted on a strip and its editor opened as a
//! user opens it, drawn by the app's own frame:
//!
//! - the leap is the face with nothing chosen, and every control of the editor is on it in
//!   each mode — the voices' interval (or degrees), fine, level and balance; the octaves and
//!   their style; the pedal, heel, toe, what plays it and its glide; Harmony's source, key and
//!   scale as menus on the glass; the engine, formants, throat, reference, dry and output —
//!   each change undone in one step; the modes are the glass's pills; a landing dragged to
//!   another key sets the voice's interval; the voices' names are the parameters' («Fifth
//!   up», «+7 st», «Third up · +2 degrees · G4» …);
//! - through the real engine, the glass draws what the unit hears: a chord played on the
//!   track through the poly engine lights A3, C4 and E4 and lands each voice an octave up
//!   and down from every note; when the song stops it holds and the face asks for no frame
//!   (ADR 0106);
//! - *Classic* in the ⋯ menu brings the display and cards of before, kept in
//!   `settings.json` and worn by the next start; *The leap* brings it back; with *Units wear
//!   their own faces* off the menu offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::saltus::glass::Scene;
use cantus_ui::views::fx::saltus::leap::Hits;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1700.0, 1100.0);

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
    /// The app as it starts, Saltus added to a track and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, the unit on its first track's strip, its
    /// editor open; the engine's processor to play it.
    fn with(project: Project) -> (Rig, cantus_engine::Processor) {
        Rig::in_locale(project, cantus_ui::i18n::Locale::En, 1.0)
    }

    /// [`Rig::with`] in `locale`, the window at scale `k`.
    fn in_locale(
        project: Project,
        locale: cantus_ui::i18n::Locale,
        k: f32,
    ) -> (Rig, cantus_engine::Processor) {
        cantus_ui::i18n::set_thread_locale(locale);
        let files = Files::read(data(), Some(locale));
        let ctx = egui::Context::default();
        cantus_ui::design::install_fonts(&ctx);
        cantus_ui::design::install_style(&ctx);
        let (engine, proc) = EngineHandle::manual(48_000.0);
        let mut app =
            CantusApp::assemble(&ctx, files, Some(project), engine, None, None, None, false);
        let strip = app.project().tracks[0].strip.expect("a strip");
        app.add_effect(strip, EffectKind::PitchShift);
        let fx = app
            .project()
            .strip(strip)
            .unwrap()
            .effects
            .last()
            .unwrap()
            .id;
        cantus_ui::views::fx::frame::shell_of(EffectKind::PitchShift).set_scale(&ctx, k);
        let mut r = Rig {
            app,
            ctx,
            t: 0.0,
            strip,
            fx,
            words: Vec::new(),
            under: Vec::new(),
        };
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
        self.frames(2);
    }

    /// A word painted, spaces (and unbreakable spaces) aside.
    fn has(&self, text: &str) -> bool {
        let bare = |t: &str| t.replace([' ', '\u{a0}'], "");
        let want = bare(text);
        self.words
            .iter()
            .any(|(t, _)| bare(t).eq_ignore_ascii_case(&want))
    }

    fn word(&self, text: &str) -> Option<Rect> {
        self.words
            .iter()
            .rev()
            .find(|(t, _)| t == text)
            .map(|(_, r)| *r)
    }

    fn hits(&self) -> Hits {
        self.app.fx.saltus.leap.hits.clone()
    }

    fn scene(&self) -> Scene {
        self.app
            .fx
            .saltus
            .leap
            .scene
            .clone()
            .expect("the leap drew")
    }

    /// A knob moved by a drag (up, or down when up moves nothing), then undone.
    fn nudge(&mut self, key: &str) {
        let rect = self
            .hits()
            .knob(key)
            .unwrap_or_else(|| panic!("{key} on the face"));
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

    /// A choice clicked, then undone.
    fn choose_place(&mut self, at: Rect, key: &str, want: f32) {
        let before = self.get(key);
        assert_ne!(before, want, "{key} is not {want} already");
        self.click(at.center());
        assert_eq!(self.get(key), want, "{key} chosen");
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
        let more = self.app.fx.saltus.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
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

/// The notes the glass shows heard, rounded.
fn heard_keys(sc: &Scene) -> Vec<i32> {
    sc.heard.iter().map(|n| n.round() as i32).collect()
}

/// Each voice's landings, rounded.
fn lands(sc: &Scene, v: usize) -> Vec<i32> {
    sc.voices[v]
        .moves
        .iter()
        .map(|m| m.1.round() as i32)
        .collect()
}

#[test]
fn the_leap_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(!face::classic("saltus"), "the leap with nothing chosen");
    for w in [
        "Shift", "Harmony", "Octave", "Pedal", "HEARD", "VOICE 1", "VOICE 2", "SOUND", "MIX",
    ] {
        assert!(r.has(w), "{w} on the leap");
    }
    // Nothing heard yet: the leaps start from A3, the readout empty.
    let sc = r.scene();
    assert!(!sc.live);
    assert_eq!(heard_keys(&sc), [57]);
    assert!(r.has("\u{2014}"), "HEARD says nothing");

    // Shift: the voices' words are the parameters'.
    for (k, v) in [
        ("mode", 0.0),
        ("st1", 7.0),
        ("lvl1", 0.6),
        ("st2", -5.0),
        ("lvl2", 0.5),
    ] {
        r.set(k, v);
    }
    assert!(r.has("Fifth up") && r.has("+7 st"), "voice 1 named");
    assert!(
        r.has("Fourth down") && r.has("\u{2212}5 st"),
        "voice 2 named"
    );
    let sc = r.scene();
    assert_eq!(lands(&sc, 0), [64]);
    assert_eq!(lands(&sc, 1), [52]);
    assert!(
        sc.voices[0].at.0 && !sc.voices[1].at.0,
        "up over the keys, down under"
    );
    r.set("lvl2", 0.0);
    assert!(r.has("Off"), "a silent voice says so");
    assert!(r.scene().voices[1].moves.is_empty());
    r.set("lvl2", 0.5);

    // Every Shift control, each change one undo step.
    for key in [
        "st1", "ct1", "lvl1", "pan1", "st2", "ct2", "lvl2", "pan2", "throat", "a4", "dry", "out",
    ] {
        r.nudge(key);
    }
    let h = r.hits();
    r.choose_place(h.engine[0], "engine", 0.0);
    let h = r.hits();
    r.choose_place(h.formant[1], "formant", 0.0);

    // A landing dragged to another key: voice 1's interval goes there, one undo step.
    let sc = r.scene();
    let (_, z, _) = sc.voices[0].moves[0];
    let glass = r.hits().glass;
    let (gx, gy, gw, gh) = cantus_ui::views::fx::saltus::glass::GLASS;
    let to_screen = |x: f32, y: f32| {
        Pos2::new(
            glass.left() + (x - gx) / gw * glass.width(),
            glass.top() + (y - gy) / gh * glass.height(),
        )
    };
    // The landing ring is the leap's end: over the landing key, just above the keys.
    let ring = to_screen(sc.keys.cx(z), sc.keys.kt - 3.0);
    let to_g4 = to_screen(sc.keys.cx(z + 3.0), sc.keys.kt - 3.0) - ring;
    r.drag(ring, to_g4);
    assert_eq!(
        r.get("st1"),
        10.0,
        "the landing dragged from E4 to G4: a minor seventh"
    );
    r.app.undo();
    assert_eq!(r.get("st1"), 7.0, "undone in one step");
    r.frames(1);
    let mut seen = r.controls();

    // Harmony: degrees, the scale dotted, the ruler, the menus on the glass.
    let h = r.hits();
    r.click(h.modes[1].center());
    assert_eq!(r.get("mode"), 1.0, "Harmony from its pill");
    for (k, v) in [
        ("deg1", 2.0),
        ("deg2", 4.0),
        ("key", 0.0),
        ("scale", 1.0),
        ("hsrc", 0.0),
    ] {
        r.set(k, v);
    }
    assert!(
        r.has("Third up") && r.has("+2 degrees · C4"),
        "degrees named, landing named"
    );
    assert!(
        r.has("Fifth up") && r.has("+4 degrees · E4"),
        "{:?}",
        r.words.iter().map(|w| &w.0).collect::<Vec<_>>()
    );
    assert!(r.has("DEGREES") && r.has("COUNTS IN"));
    let sc = r.scene();
    assert_eq!(lands(&sc, 0), [60], "A3, a third up in C major: C4");
    assert_eq!(lands(&sc, 1), [64]);
    for key in ["deg1", "deg2", "ct1", "lvl1", "pan1"] {
        r.nudge(key);
    }
    // The key's menu: D chosen from its list, one undo step.
    let chip = r.hits().chips.key;
    assert!(chip.is_positive(), "the key on the glass");
    r.click(chip.center());
    let d = r.word("D").expect("the key's list open");
    r.click(d.center());
    assert_eq!(r.get("key"), 2.0, "D from the list");
    r.app.undo();
    assert_eq!(r.get("key"), 0.0);
    r.frames(1);
    seen.extend(r.controls());
    r.set("hsrc", 1.0);
    assert!(
        r.hits().chips.notes.is_positive(),
        "the track it hears, on the glass"
    );
    assert!(
        !r.hits().chips.key.is_positive(),
        "no key while it counts in the chord"
    );
    seen.extend(r.controls());
    r.set("hsrc", 0.0);

    // Octave: the octaves below and above, and their style.
    let h = r.hits();
    r.click(h.modes[2].center());
    assert_eq!(r.get("mode"), 2.0);
    for (k, v) in [("sub1", 0.7), ("sub2", 0.5), ("up1", 0.0)] {
        r.set(k, v);
    }
    assert!(r.has("BELOW") && r.has("ABOVE") && r.has("Octaves down"));
    assert!(r.has("\u{2212}12 and \u{2212}24 st"));
    let sc = r.scene();
    assert_eq!(lands(&sc, 1), [45, 33], "one and two octaves under A3");
    assert!(
        sc.voices[0].moves.is_empty() && sc.voices[0].off,
        "the octave up is off"
    );
    for key in ["sub1", "sub2", "up1"] {
        r.nudge(key);
    }
    let h = r.hits();
    r.choose_place(h.ostyle[1], "ostyle", 1.0);
    seen.extend(r.controls());

    // Pedal: the pedal, its heel and toe, what plays it, its glide.
    let h = r.hits();
    r.click(h.modes[3].center());
    assert_eq!(r.get("mode"), 3.0);
    for (k, v) in [
        ("pedal", 0.5),
        ("heel", 0.0),
        ("toe", 12.0),
        ("engine", 0.0),
    ] {
        r.set(k, v);
    }
    assert!(
        r.has("POSITION") && r.has("PLAYED BY") && r.has("+6.0 st"),
        "the pedal's leap"
    );
    assert!(r.has("HEEL · 0 st") && r.has("TOE · +12 st"), "its travel");
    let sc = r.scene();
    assert_eq!(lands(&sc, 0), [63]);
    assert_eq!(sc.ghosts, [(57.0, 69.0)], "the whole travel, faint");
    for key in ["pedal", "heel", "toe", "glide"] {
        r.nudge(key);
    }
    let h = r.hits();
    r.choose_place(h.wsrc[1], "wsrc", 1.0);
    seen.extend(r.controls());

    // Every parameter of the unit has a control on the leap, in one mode or another.
    for info in EffectKind::PitchShift.params() {
        let name = cantus_ui::views::fx::frame::tr(info.label_key).to_string();
        assert!(
            seen.contains(&name),
            "{} ({name}) on the leap: {seen:?}",
            info.key
        );
    }

    // Classic from the ⋯ menu, kept in the settings and worn by the next start.
    r.set("mode", 0.0);
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("saltus"));
    assert!(
        r.app.fx.saltus.leap.scene.is_some(),
        "the leap's last picture stays"
    );
    assert_eq!(
        r.app.settings.unit_views.get("saltus").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"saltus\""), "{kept}");
    let mut again = Rig::new();
    assert!(face::classic("saltus"), "kept across starts");
    again.choose("The leap");
    again.frames(2);
    assert!(!face::classic("saltus"));
    assert!(
        again.has("Each voice moves every note heard by its interval"),
        "the leap again"
    );

    // With faces off: the classic window, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    let more = again.app.fx.saltus.chrome.more_button.expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The leap").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// Through the real engine: an A minor chord played on the first track, Saltus on its
/// strip on the poly engine, «Octaves both ways». The glass lights what the unit hears —
/// A3, C4 and E4 — and lands each voice an octave up and down from every note; stopped, it
/// holds the chord and the face rests.
#[test]
fn the_glass_lights_the_chord_the_engine_hears() {
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("saltus", "leap");
    let mut p = cantus_ui::starter_project();
    let mut clip = p.make_clip("Chord", Ticks::ZERO, Ticks::beats(16));
    for pitch in [57u8, 60, 64] {
        let n = p.make_note(Ticks::ZERO, Ticks::beats(16), pitch, 100);
        clip.notes.push(n);
    }
    p.tracks[0].clips.push(clip);
    let (mut r, mut proc) = Rig::with(p);
    for (k, v) in cantus_ui::views::fx::saltus::DEMO {
        r.set(k, *v);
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
    let mut chords = Vec::new();
    let mut live = false;
    for i in 0..40 {
        let out = heard(&mut proc, 4);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (40 - 1 - i) * 4 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
        let sc = r.scene();
        if sc.live {
            chords.push(heard_keys(&sc));
        }
        live |= r.app.fx.saltus.leap.live();
    }
    assert!(loud > 1e-3, "the chord plays");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    assert!(live, "playing: the face wants frames");
    let last = chords.last().cloned().unwrap_or_default();
    assert_eq!(
        last,
        [57, 60, 64],
        "the glass lights the chord heard: {chords:?}"
    );
    let sc = r.scene();
    assert_eq!(lands(&sc, 0), [69, 72, 76], "an octave up from every note");
    assert_eq!(
        lands(&sc, 1),
        [45, 48, 52],
        "an octave down from every note"
    );
    assert!(r.has("A3 · C4 · E4"), "HEARD names them");
    // Stopped: once the tail has died the unit sends nothing new — the glass holds the
    // chord and the face rests.
    r.app.toggle_play();
    heard(&mut proc, 400);
    r.frames(1);
    let held = r.scene();
    for _ in 0..12 {
        heard(&mut proc, 4);
        r.frames(1);
    }
    assert_eq!(r.scene(), held, "the glass holds (ADR 0106)");
    assert_eq!(heard_keys(&held), [57, 60, 64], "the chord last heard");
    assert!(
        !r.app.fx.saltus.leap.live(),
        "at rest, the face asks for no frame"
    );
}

/// Every mode's words apart and whole, in English and Spanish, at the window's smallest
/// scale and at 100 % (the words test holds the default state; this one each mode, a
/// chord's black key lit, and Harmony counting in a MIDI chord).
#[test]
fn every_mode_sets_its_words_apart() {
    use cantus_ui::i18n::Locale;
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("saltus", "leap");
    let states: [(&str, &[(&str, f32)]); 6] = [
        (
            "shift",
            &[
                ("mode", 0.0),
                ("st1", 7.0),
                ("lvl1", 0.6),
                ("st2", -11.0),
                ("lvl2", 0.5),
            ],
        ),
        (
            "harmony",
            &[
                ("mode", 1.0),
                ("deg1", -3.0),
                ("deg2", 4.0),
                ("lvl2", 0.5),
                ("key", 6.0),
                ("scale", 3.0),
            ],
        ),
        ("chord", &[("mode", 1.0), ("hsrc", 1.0)]),
        (
            "octave",
            &[
                ("mode", 2.0),
                ("sub1", 0.7),
                ("sub2", 0.5),
                ("up1", 0.4),
                ("ostyle", 1.0),
            ],
        ),
        (
            "pedal",
            &[
                ("mode", 3.0),
                ("pedal", 0.97),
                ("heel", -5.0),
                ("toe", 12.0),
                ("wsrc", 1.0),
            ],
        ),
        (
            "pedal heel",
            &[
                ("mode", 3.0),
                ("pedal", 0.02),
                ("heel", -12.0),
                ("toe", -24.0),
            ],
        ),
    ];
    let mut bad = Vec::new();
    for locale in [Locale::En, Locale::Es] {
        for k in [0.75, 1.0] {
            let (mut r, _proc) = Rig::in_locale(cantus_ui::starter_project(), locale, k);
            for (name, sets) in states {
                for (key, v) in sets {
                    r.set(key, *v);
                }
                r.frames(2);
                let h = r.hits();
                let face = h
                    .glass
                    .union(h.knob("out").unwrap_or(h.glass))
                    .union(h.modes[0]);
                let left = h.knobs.first().map_or(h.glass, |(_, r)| *r);
                let face = face.union(left).expand(40.0);
                let words: Vec<&(String, Rect)> = r
                    .words
                    .iter()
                    .filter(|(t, rr)| !t.trim().is_empty() && face.contains(rr.center()))
                    .filter(|w| !r.under.contains(w))
                    .collect();
                let tag = format!("{locale:?} {:.0} % {name}", k * 100.0);
                let row = |q: &Rect| q.shrink2(Vec2::new(0.5, q.height() * 0.25));
                for (i, (a, ra)) in words.iter().enumerate() {
                    if a.trim_end().ends_with('\u{2026}') {
                        bad.push(format!("{tag}: «{a}» elided"));
                    }
                    for (b, rb) in &words[i + 1..] {
                        let x = row(ra).intersect(row(rb));
                        if x.width() > 0.5 && x.height() > 0.5 {
                            bad.push(format!("{tag}: «{a}» {ra:?} on «{b}» {rb:?}"));
                        }
                    }
                }
            }
        }
    }
    cantus_ui::i18n::set_thread_locale(Locale::En);
    assert!(bad.is_empty(), "{bad:#?}");
}
