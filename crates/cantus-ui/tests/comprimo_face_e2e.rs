//! Comprimo's paper and needle end to end (round 51's fourth batch, ADR 0190's way), on the
//! boot path: an app made by `CantusApp::assemble`, Comprimo inserted on a strip and its
//! editor opened as a user opens it, drawn by the app's own frame:
//!
//! - paper and needle is the face with nothing chosen, and every control of the classic
//!   face is on it — Threshold, Ratio (its click stops), Knee, Range, the oversampling;
//!   Attack, Release, Hold, Lookahead, the auto release, the note snap; the nine styles,
//!   the engine's lever, Back to, its five knobs; where the key listens, Key EQ, Level,
//!   High-pass, Link, the selected band's shape, numbers and on; Make-up, Dry, Mix, Input,
//!   Output, the auto gain, Reset I; the history's speed, bars, freeze and scale; what you
//!   hear — each change undone in one step; the threshold dragged on the history and on the
//!   curve; its words are the parameters';
//! - through the real engine, the history and the bars draw the meter's columns, the needle
//!   falls by the reduction, the loudness is measured; stopped, the meters fall and the face
//!   rests (ADR 0192);
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn
//!   by the next start; *Paper and needle* brings it back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::comp_editor::paper::Hits;
use cantus_ui::views::comp_editor::Speed;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1700.0, 1000.0);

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
    words: Vec<(String, Rect)>,
}

impl Rig {
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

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
        app.add_effect(strip, EffectKind::Compressor);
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

    /// A word painted, spaces and case aside.
    fn has(&self, text: &str) -> bool {
        let bare = |t: &str| t.replace([' ', '\u{a0}'], "").to_lowercase();
        let want = bare(text);
        self.words.iter().any(|(t, _)| bare(t) == want)
    }

    fn word(&self, text: &str) -> Option<Rect> {
        self.words
            .iter()
            .rev()
            .find(|(t, _)| t == text)
            .map(|(_, r)| *r)
    }

    fn hits(&self) -> Hits {
        self.app.comp_editor.paper.hits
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

    /// The names of the controls the next frame draws (the cells' probe, the stepped
    /// controls' learn offers).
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
        let more = self.app.comp_editor.chrome.more_button.expect("the ⋯ key");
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

#[test]
fn paper_and_needle_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(
        !face::classic("comprimo"),
        "paper and needle with nothing chosen"
    );
    for w in [
        "History",
        "Dynamics",
        "Time",
        "Style",
        "Key",
        "Output",
        "Hear",
        "Scale",
        "GAIN REDUCTION dB",
        "Reduction",
        "Loudness out",
        "Listens to",
        "Play to see the level and the reduction",
    ] {
        assert!(r.has(w), "«{w}» on the face");
    }
    // Its words are the parameters'.
    r.set("thr", -26.0);
    r.set("knee", 9.0);
    r.frames(2);
    assert!(r.has("4.0:1 · knee 9.0 dB"), "the curve's line");
    let twice = r.words.iter().filter(|(t, _)| t == "\u{2212}26.0").count();
    assert!(
        twice >= 2,
        "the threshold's well and its reading under its line"
    );
    assert!(r.has("9.0") && r.has(":1") && r.has("dB"), "the wells");
    r.set("ratio", 100.0);
    r.frames(2);
    assert!(r.has("∞:1 · knee 9.0 dB"), "∞");
    r.app.undo();
    r.frames(2);

    // The knobs and the wells: each dragged, one undo step each.
    let h = r.hits();
    for (rect, key) in [
        (h.thr, "thr"),
        (h.ratio, "ratio"),
        (h.knee, "knee"),
        (h.range, "range"),
        (h.att, "att"),
        (h.rel, "rel"),
        (h.hold, "hold"),
        (h.look, "look"),
        (h.key_knobs[0], "key_gain"),
        (h.key_knobs[1], "key_hpf"),
        (h.key_knobs[2], "link"),
        (h.out_knobs[0], "makeup"),
        (h.out_knobs[1], "dry"),
        (h.out_knobs[2], "mix"),
        (h.out_knobs[3], "in_gain"),
        (h.out_knobs[4], "out_gain"),
    ] {
        r.nudge(rect, key);
    }
    // The ratio lands on its click stops.
    let ratio = r.hits().ratio;
    r.drag(ratio.center(), Vec2::new(0.0, -25.0));
    let v = r.get("ratio");
    assert!(
        cantus_ui::views::comp_editor::RATIO_STOPS
            .iter()
            .any(|s| (s - v).abs() < 1e-3)
            || cantus_ui::views::comp_editor::snap_ratio(v) == v,
        "the ratio's stops: {v}"
    );
    r.app.undo();
    r.frames(1);
    // An engine knob: the style becomes Custom from its own numbers, in one step.
    let fb = r.hits().engine_knobs[1];
    r.drag(fb.center(), Vec2::new(0.0, -40.0));
    assert_eq!(r.get("custom"), 1.0, "custom");
    assert!(r.get("det_fb") > 0.0);
    assert!(
        r.has("Back to Clean") || r.has("Back to"),
        "{:?}",
        r.words.len()
    );
    r.app.undo();
    assert_eq!(r.get("custom"), 0.0, "one step");
    r.frames(1);
    let mut seen = r.controls();
    // The keys: each sets its parameter, one undo step each.
    let h = r.hits();
    r.press(h.os[1], "os", 1.0);
    r.press(h.hear[1], "listen", 3.0);
    r.press(h.hear[4], "listen", 4.0);
    r.press(h.styles[2], "style", 2.0);
    r.press(h.auto_rel, "auto_rel", 1.0);
    r.press(h.auto_gain, "auto_gain", 1.0);
    r.press(h.key_eq, "key_eq", 0.0);
    r.press(h.engine, "custom", 1.0);
    // Back to the style, from a custom engine.
    r.set("custom", 1.0);
    r.frames(2);
    let back = r.hits().back;
    r.click(back.center());
    assert_eq!(r.get("custom"), 0.0, "back to the style");
    r.app.undo();
    r.app.undo();
    r.frames(1);
    // The history's own keys and its scale.
    let h = r.hits();
    r.click(h.speed[1].center());
    assert_eq!(r.app.comp_editor.speed, Speed::Slow);
    r.click(h.speed[0].center());
    r.click(h.bars.center());
    assert!(!r.app.comp_editor.grid, "bars off");
    r.click(h.bars.center());
    r.click(h.freeze.center());
    assert!(r.app.comp_editor.frozen, "frozen");
    r.click(h.freeze.center());
    r.click(h.scale.center());
    let row = r.word("36 dB").expect("the scale's rows");
    r.click(row.center());
    assert_eq!(r.app.comp_editor.range_db, 36.0);
    r.click(r.hits().scale.center());
    let row = r.word("48 dB").expect("the scale's rows");
    r.click(row.center());
    // The note snap: a quarter at the project's tempo.
    r.click(r.hits().note.center());
    let quarter = r
        .words
        .iter()
        .rev()
        .find(|(t, _)| t.starts_with("1/4 "))
        .map(|(_, rr)| *rr)
        .expect("a quarter in the list");
    r.click(quarter.center());
    let bpm = cantus_ui::views::bars::bpm_at(r.app.project(), Ticks(0)) as f32;
    assert!(
        (r.get("rel") - 60_000.0 / bpm).abs() < 0.5,
        "{}",
        r.get("rel")
    );
    r.app.undo();
    r.frames(1);
    // The threshold dragged on the history, then on the curve.
    let g = r.app.comp_editor.geometry();
    let hist = g.history.expect("the history's paper");
    let y = |d: f32| hist.top() + (-d / 48.0) * hist.height();
    r.drag(
        Pos2::new(hist.center().x, y(-26.0)),
        Vec2::new(0.0, y(-12.0) - y(-26.0)),
    );
    assert!(
        (r.get("thr") + 12.0).abs() < 0.6,
        "on the history: {}",
        r.get("thr")
    );
    r.app.undo();
    assert_eq!(r.get("thr"), -26.0, "one step");
    r.frames(2);
    let g = r.app.comp_editor.geometry();
    let out = -26.0 - 0.75 * 4.5 * 4.5 / 18.0;
    let at = g.transfer_point(-26.0, out).expect("the curve");
    let to = g.transfer_point(-12.0, out).unwrap();
    r.drag(at, to - at);
    assert!(
        (r.get("thr") + 12.0).abs() < 1.0,
        "on the curve: {}",
        r.get("thr")
    );
    r.app.undo();
    r.frames(1);
    // The key EQ: a bell put in, its dot chosen; its numbers in wells, its on key, its ⋯.
    for (k, v) in [
        ("sc1.used", 1.0),
        ("sc1.freq", 2_500.0),
        ("sc1.gain", 4.0),
        ("sc1.q", 1.2),
    ] {
        r.set(k, v);
    }
    r.frames(2);
    assert!(r.has("Click a band's dot to see its numbers here"));
    let g = r.app.comp_editor.geometry();
    let dot = g.key_eq_point(2_500.0, 4.0).expect("the key EQ");
    r.click(dot);
    assert_eq!(r.app.comp_editor.key_band(), Some(1), "band 2 chosen");
    assert!(r.has("Bell") && r.has("2.5") && r.has("kHz") && r.has("1.20"));
    let h = r.hits();
    r.nudge(h.band_wells[0], "sc1.freq");
    r.nudge(h.band_wells[1], "sc1.gain");
    r.nudge(h.band_wells[2], "sc1.q");
    seen.extend(r.controls());
    r.press(r.hits().band_on, "sc1.on", 0.0);
    r.click(r.hits().band_menu.center());
    assert!(
        r.has("Remove band") || r.word("Bypass band").is_some(),
        "the band's menu"
    );
    r.click(Pos2::new(5.0, 5.0));
    // Reset I starts the integrated loudness over.
    r.app.comp_editor.blocks.push(-20.0);
    r.click(r.hits().reset_i.center());
    assert!(r.app.comp_editor.blocks.is_empty(), "reset");
    for name in [
        "Threshold",
        "Ratio",
        "Knee",
        "Range",
        "Attack",
        "Release",
        "Hold",
        "Lookahead",
        "Make-up",
        "Dry",
        "Mix",
        "Input",
        "Output",
        "Level",
        "High-pass",
        "Stereo link",
        "Oversampling",
        "Auto release",
        "Auto gain",
        "Style",
        "Listen",
        "Key EQ",
        "Detector",
        "Feedback",
        "Program",
        "Second stage",
        "Release curve",
    ] {
        assert!(seen.contains(name), "{name} on the face: {seen:?}");
    }
    // Classic from the ⋯ menu: the cards of before, every one of their controls here.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("comprimo"));
    assert!(!r.has("GAIN REDUCTION dB"), "the cards, not the face");
    r.app.comp_editor.engine_open = true;
    r.frames(2);
    let classic = r.controls();
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on paper and needle: {:?}",
        classic.difference(&seen).collect::<Vec<_>>()
    );
    assert_eq!(
        r.app
            .settings
            .unit_views
            .get("comprimo")
            .map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"comprimo\""), "{kept}");
    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("comprimo"), "kept across starts");
    again.choose("Paper and needle");
    again.frames(2);
    assert!(!face::classic("comprimo"));
    assert!(again.has("GAIN REDUCTION dB"), "the face again");
}

/// Through the real engine: a band's first part, Comprimo on its strip set to work. The
/// history and the bars draw the meter's columns, the needle falls by the reduction, the
/// loudness is measured; stopped, the meters fall and the face rests (ADR 0192).
#[test]
fn paper_and_needle_reads_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("comprimo", "paper");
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
    r.set("thr", -40.0);
    r.set("ratio", 6.0);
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
    let mut needle = 0.0f32;
    for i in 0..80 {
        let out = heard(&mut proc, 6);
        loud = loud.max(out);
        // The last bar's peak (two seconds at 120 BPM): between two hits a frame's blocks
        // can be nearly silent.
        if (80 - 1 - i) * 6 * 512 < 96_000 {
            last_bar = last_bar.max(out);
        }
        r.frames(1);
        needle = needle.max(r.app.comp_editor.needle_gr());
    }
    assert!(loud > 1e-3, "the part plays");
    // Read while it plays: the last bar still carries the music (the maximum over the whole
    // run hid a song that had ended before the face was read).
    assert!(
        last_bar > 1e-3,
        "still playing when the face is read: the last bar's peak {last_bar}"
    );
    let (cols, _) = r.app.comp_editor.columns();
    assert!(cols > 40, "the history took the meter's columns: {cols}");
    assert!(needle > 1.0, "the needle fell by the reduction: {needle}");
    // The bars read the meter as it is this frame.
    let (inp, _, gr) = r.app.comp_editor.meter_now();
    let fmt = |v: f32| {
        let s = format!("{:.1}", v.abs());
        if v <= -99.0 {
            "\u{2212}\u{221e}".to_string()
        } else if v < -0.05 {
            format!("\u{2212}{s}")
        } else {
            s
        }
    };
    assert!(r.has(&fmt(inp)), "IN reads {}", fmt(inp));
    assert!(r.has(&fmt(-gr.max(0.0))), "GR reads {}", fmt(-gr));
    // The loudness: the telemetry's momentary and short-term, measured.
    let tel = r.app.fx_telemetry_of(r.fx, EffectKind::Compressor);
    assert!(tel[cantus_dsp::comprimo::tele::OUT_S] > -70.0, "measured");
    assert!(
        !r.app.comp_editor.blocks.is_empty(),
        "the integrated loudness counts"
    );
    assert!(
        r.app.comp_editor.face_live(r.t),
        "playing: the face wants frames"
    );
    // Stopped: the meters fall to rest and the face asks for no frame.
    r.app.toggle_play();
    for _ in 0..700 {
        heard(&mut proc, 1);
        r.frames(1);
    }
    let (cols_rest, _) = r.app.comp_editor.columns();
    assert!(
        !r.app.comp_editor.face_live(r.t),
        "at rest, the face asks for no frame"
    );
    for _ in 0..6 {
        heard(&mut proc, 30);
        r.frames(1);
    }
    assert_eq!(
        r.app.comp_editor.columns().0,
        cols_rest,
        "the history holds (ADR 0192)"
    );
}
