//! Modulus's algorithm face end to end (round 51, ADR 0190; `docs/round51/faces5.md`), on
//! the boot path: an app made by `CantusApp::assemble` with the real engine handle and
//! processor, a Modulus on a track with its demo's electric piano, its editor opened as a
//! user opens it, Play view.
//!
//! - The screen is the patch: the operators as rings wired in the algorithm, each wire's
//!   index and each carrier's level on it, the spare operators on the shelf, the numbers a
//!   macro moves framed; under them the partials those wires make at the strike, the same the
//!   voice makes (the law's), told apart by carrier.
//! - Every control of the classic Play view is on it; a knob, a wire's number, a ring dragged
//!   onto another and a cell of the Grid change the real parameters, one undo step each.
//! - Notes played through the real engine draw the loudness arcs and light their keys, and
//!   the partials follow the note; at rest the arcs are gone.
//! - *Classic* is chosen from the ⋯ menu and kept in the settings, and back.
//! - Every factory preset's macro names, in English and Spanish at 75, 100 and 200 %, stand
//!   whole inside the macros' panel, its right margin kept, clear of the next knob.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::views::inst::{fm, View};
use cantus_ui::CantusApp;
use std::collections::BTreeMap;
use std::path::Path;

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

/// The face is a process-wide setting: the tests take turns.
fn turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

struct Rig {
    app: CantusApp,
    proc_: Processor,
    ctx: egui::Context,
    t: f64,
    track: TrackId,
    /// The screen (larger for a window at 200 %).
    screen: egui::Vec2,
}

const SIZE: egui::Vec2 = egui::Vec2::new(1700.0, 1100.0);

impl Rig {
    fn new() -> Rig {
        Rig::with(cantus_ui::i18n::Locale::En)
    }

    fn with(locale: cantus_ui::i18n::Locale) -> Rig {
        cantus_ui::i18n::set_thread_locale(locale);
        cantus_ui::views::fx::unit_view::set_view("modulus", fm::algo::NEW);
        let mut p = Project::new("Modulus");
        let mut t = p.make_track("Keys");
        t.strip = Some(p.strips[0].id);
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Fm));
        let track = t.id;
        p.tracks.push(t);
        let files = Files::read(data(), Some(locale));
        let ctx = egui::Context::default();
        cantus_ui::design::install_fonts(&ctx);
        cantus_ui::design::install_style(&ctx);
        let (engine, proc_) = EngineHandle::manual(48_000.0);
        let app = CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false);
        let mut r = Rig {
            app,
            proc_,
            ctx,
            t: 0.0,
            track,
            screen: SIZE,
        };
        // The board's instrument: the demo's electric piano (A from B at 1.40, C from D at
        // 2.20, C at −4 dB, Tine on B's index and Bark on D's).
        cantus_ui::views::inst::demo_setup(&mut r.app, track, InstrumentKind::Fm);
        // The engine plays here: no demo telemetry.
        r.app.inst.injected = None;
        r.app.open_inst_editor(track);
        r.app.inst.view = View::Play;
        r.idle(6);
        r
    }

    fn frame(&mut self, events: Vec<egui::Event>) {
        let mut buf = vec![0f32; 800 * 2];
        self.proc_.process(&mut buf, 2);
        self.t += 1.0 / 60.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.screen)),
            time: Some(self.t),
            predicted_dt: 1.0 / 60.0,
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        self.ctx
            .run_ui(input, |ui| app.frame(ui))
            .textures_delta
            .clear();
    }

    /// A frame of the editor alone at its own scale (as a screenshot draws it: in the app
    /// the workspace's tab sizes it), and every word it painted that shows, with its
    /// rectangle.
    fn words(&mut self) -> Vec<(String, egui::Rect)> {
        let mut buf = vec![0f32; 800 * 2];
        self.proc_.process(&mut buf, 2);
        self.t += 1.0 / 60.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.screen)),
            time: Some(self.t),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let k = cantus_ui::kit::shell::Shell::new(("inst", self.track.0)).scale(&self.ctx);
        let window = egui::Rect::from_min_size(
            egui::pos2(40.0, 40.0),
            cantus_ui::views::inst::editor_size(InstrumentKind::Fm) * k,
        );
        let app = &mut self.app;
        let mut full = self.ctx.run_ui(input, |ui| {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(window));
            cantus_ui::views::inst::window_in(app, &mut child);
        });
        full.textures_delta.clear();
        fn walk(shape: &egui::Shape, out: &mut Vec<(String, egui::Rect)>) {
            match shape {
                egui::Shape::Text(t) => out.push((
                    t.galley.text().to_string(),
                    t.galley.rect.translate(t.pos.to_vec2()),
                )),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for c in &full.shapes {
            if c.clip_rect.intersects(c.shape.visual_bounding_rect()) {
                walk(&c.shape, &mut out);
            }
        }
        out
    }

    fn idle(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(Vec::new());
        }
    }

    fn button(&mut self, at: egui::Pos2, pressed: bool) {
        self.frame(vec![egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }]);
    }

    fn click(&mut self, at: egui::Pos2) {
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.button(at, true);
        self.button(at, false);
        self.idle(2);
    }

    fn double_click(&mut self, at: egui::Pos2) {
        // A second's pause first: the clicks before (a frame is 1/60 s here) would make egui
        // count this pair as a triple click.
        self.t += 1.0;
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.button(at, true);
        self.button(at, false);
        self.button(at, true);
        self.button(at, false);
        self.idle(2);
    }

    /// A drag from `from` by `by`, in small steps.
    fn drag(&mut self, from: egui::Pos2, by: egui::Vec2) {
        self.frame(vec![egui::Event::PointerMoved(from)]);
        self.button(from, true);
        for i in 1..=10 {
            let at = from + by * (i as f32 / 10.0);
            self.frame(vec![egui::Event::PointerMoved(at)]);
        }
        self.button(from + by, false);
        self.idle(2);
    }

    fn hits(&self) -> &fm::algo::Hits {
        &self.app.inst.fm.algo.hits
    }

    fn control(&self, name: &str) -> egui::Rect {
        self.hits()
            .control(name)
            .unwrap_or_else(|| panic!("no {name} on the face: {:?}", self.names()))
    }

    fn names(&self) -> Vec<String> {
        self.hits()
            .controls
            .iter()
            .map(|(n, _)| n.clone())
            .collect()
    }

    fn value(&self, key: &str) -> String {
        self.hits()
            .value(key)
            .unwrap_or_else(|| panic!("no {key} read on the face"))
            .replace('\u{a0}', " ")
    }

    fn get(&self, key: &str) -> f32 {
        self.app.native_of(self.track).unwrap().get(key)
    }

    /// Every name the help line says as the pointer sweeps `area`.
    fn said(&mut self, area: egui::Rect) -> BTreeMap<String, egui::Pos2> {
        let mut out = BTreeMap::new();
        let mut y = area.top() + 3.0;
        while y < area.bottom() {
            let mut x = area.left() + 4.0;
            while x < area.right() {
                let at = egui::pos2(x, y);
                self.frame(vec![egui::Event::PointerMoved(at)]);
                let said = cantus_ui::kit::hint::read(&self.ctx, |h| h.map(|h| h.name.clone()));
                if let Some(name) = said {
                    out.entry(name).or_insert(at);
                }
                x += 14.0;
            }
            y += 8.0;
        }
        self.frame(vec![egui::Event::PointerGone]);
        out
    }

    fn view(&self) -> Option<&str> {
        self.app
            .settings
            .unit_views
            .get("modulus")
            .map(String::as_str)
    }
}

#[test]
fn the_algorithm_shows_the_patch_and_keeps_every_control() {
    let _turn = turn();
    let r = Rig::new();
    assert!(fm::algo::on(), "a new install wears the algorithm");
    assert!(r.hits().lcd.is_positive(), "the screen drawn");
    // The patch's numbers, on its wires.
    for (key, text) in [
        ("m.b.a", "1.40"),
        ("m.d.c", "2.20"),
        ("out.a", "+0.0 dB"),
        ("out.c", "\u{2212}4.0 dB"),
        ("macro1", "0 %"),
    ] {
        assert_eq!(r.value(key), text, "{key}");
    }
    // A, B, C and D wired, E to H on the shelf; Tine and Bark frame the two indices.
    let rings = &r.hits().rings;
    assert_eq!(rings.len(), 8);
    for (o, _, _, spare) in rings {
        assert_eq!(*spare, *o >= 4, "operator {o}");
    }
    let framed = &r.hits().framed;
    assert!(framed.contains(&"m.b.a".to_string()) && framed.contains(&"m.d.c".to_string()));
    // The partials are the law's at C4: two stacks told apart, A's and C's.
    let spec = r.app.native_of(r.track).unwrap();
    let law = fm::algo::law::strike(&spec, 60, 48_000.0);
    assert!(law.apart && law.stacks.len() == 2, "{law:?}");
    let want: usize = law.stacks.iter().map(|s| s.partials.len()).sum();
    let bars = &r.hits().bars;
    assert_eq!(bars.len(), want, "a bar per partial");
    for (i, stack) in law.stacks.iter().enumerate() {
        for &(f, db) in &stack.partials {
            assert!(
                bars.iter().any(|b| b.0 == i && b.1 == f && b.2 == db),
                "stack {i}: {f} Hz {db} dB"
            );
        }
    }
    // A's own partial is J0(1.4) under the carrier: −4.93 dB, by Bessel's law.
    let (_, db) = law.stacks[0]
        .partials
        .iter()
        .copied()
        .min_by(|a, b| (a.0 - 261.6).abs().total_cmp(&(b.0 - 261.6).abs()))
        .unwrap();
    assert!((db + 4.93).abs() < 0.6, "A at C4: {db}");
    // At rest no arc is drawn and no key lit.
    assert!(r.hits().arcs.is_empty() && r.hits().lit.is_empty());
    // The inventory: every control of the classic Play view, here.
    let want: Vec<String> = [
        "algorithm",
        "algorithm.prev",
        "algorithm.next",
        "dx7",
        "graph",
        "grid",
        "bake",
        "macro.bright",
        "macro.harm",
        "macro.detune",
        "macro.a",
        "macro.d",
        "macro.s",
        "macro.r",
        "morph.x",
        "morph.y",
        "pad",
        "corner.1",
        "corner.4",
        "mode=0",
        "mode=2",
        "glide",
        "transpose",
        "tune",
        "gain",
        "macro1",
        "menu.macros",
        "menu.mods",
        "m.b.a",
        "m.d.c",
        "out.a",
        "out.c",
        "out",
        "op.a",
        "op.h",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let names = r.names();
    let missing: Vec<&String> = want.iter().filter(|w| !names.contains(w)).collect();
    assert!(
        missing.is_empty(),
        "not on the face: {missing:?}\n{names:?}"
    );
    assert!(
        names.iter().any(|n| n.starts_with("src.")),
        "the modulation sources: {names:?}"
    );
}

#[test]
fn knobs_numbers_rings_and_cells_set_it_one_undo_step_each() {
    let _turn = turn();
    let mut r = Rig::new();
    // A knob.
    let before = r.get("macro.bright");
    let knob = r.control("macro.bright");
    r.drag(knob.center(), egui::vec2(0.0, -40.0));
    let after = r.get("macro.bright");
    assert!(after > before + 0.05, "Brightness turned up: {after}");
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("macro.bright"), before, "one undo step");

    // A wire's number: dragged up, one step; double-clicked away, one step.
    let idx = r.get("m.b.a");
    let pill = r.control("m.b.a");
    r.drag(pill.center(), egui::vec2(0.0, -25.0));
    let up = r.get("m.b.a");
    assert!(up > idx + 0.2, "B's index up: {up}");
    assert_eq!(r.value("m.b.a"), format!("{up:.2}"));
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("m.b.a"), idx, "one undo step");
    r.double_click(r.control("m.b.a").center());
    assert_eq!(r.get("m.b.a"), 0.0, "the wire gone");
    r.idle(2);
    assert!(
        r.hits().rings.iter().any(|x| x.0 == 1 && x.3),
        "B on the shelf"
    );
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("m.b.a"), idx);

    // A spare ring dragged onto A modulates it.
    let e = r.control("op.e").center();
    let a = r.control("op.a").center();
    r.drag(e, a - e);
    assert_ne!(r.get("m.e.a"), 0.0, "E into A");
    r.idle(2);
    assert!(
        r.hits().rings.iter().any(|x| x.0 == 4 && !x.3),
        "E off the shelf"
    );
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("m.e.a"), 0.0, "one undo step");
    // A click selects.
    r.click(r.control("op.c").center());
    assert_eq!(r.app.inst.fm.selected, 2);

    // Grid: the matrix in the graph's place.
    r.click(r.control("grid").center());
    assert!(r.app.inst.fm.matrix_view);
    r.idle(2);
    assert!(r.hits().rings.is_empty(), "no rings on the matrix");
    let cell = r.control("m.d.c");
    assert_eq!(r.value("m.d.c"), "2.20");
    r.drag(cell.center(), egui::vec2(0.0, -25.0));
    assert!(r.get("m.d.c") > 2.4, "D's index up");
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("m.d.c"), 2.2);
    let empty = r.control("m.f.b");
    r.drag(empty.center(), egui::vec2(0.0, -25.0));
    assert!(r.get("m.f.b") > 0.2, "a wire made from the matrix");
    r.app.undo();
    r.click(r.control("graph").center());
    assert!(!r.app.inst.fm.matrix_view);
}

#[test]
fn notes_draw_the_arcs_light_the_keys_and_the_partials_follow_the_note() {
    let _turn = turn();
    let mut r = Rig::new();
    assert!(r.hits().arcs.is_empty(), "nothing sounds at rest");
    r.app.engine.note_on(r.track, 72, 110);
    r.idle(10);
    let ops: Vec<usize> = r.hits().arcs.iter().map(|(o, _)| *o).collect();
    assert!(
        ops.contains(&0) && ops.contains(&2),
        "the carriers loud now: {ops:?}"
    );
    assert!(ops.iter().all(|o| *o < 4), "no arc on a spare: {ops:?}");
    assert!(r.hits().lit.contains(&72), "C5 lit");
    // The partials of the new note are worked out on a thread: the glass keeps the last
    // until they arrive.
    let mut frames = 0;
    while !r.app.inst.fm.algo.partials.ready() && frames < 600 {
        std::thread::sleep(std::time::Duration::from_millis(5));
        r.idle(1);
        frames += 1;
    }
    r.idle(1);
    let spec = r.app.native_of(r.track).unwrap();
    assert_eq!(
        r.app.inst.fm.algo.partials.strike,
        fm::algo::law::strike(&spec, 72, 48_000.0),
        "the partials of the note sounding"
    );
    r.app.engine.note_off(r.track, 72);
    let mut frames = 0;
    while !r.hits().arcs.is_empty() && frames < 1200 {
        r.idle(20);
        frames += 20;
    }
    r.idle(4);
    assert!(
        r.hits().arcs.is_empty(),
        "no arc when the note has rung out"
    );
    assert!(r.hits().lit.is_empty());

    // The face's keyboard plays.
    let kb = r.hits().keyboard;
    let at = egui::pos2(kb.left() + kb.width() * 0.5, kb.bottom() - 4.0);
    r.frame(vec![egui::Event::PointerMoved(at)]);
    r.button(at, true);
    r.idle(6);
    assert_eq!(r.app.inst.held.len(), 1, "a key held");
    assert!(!r.hits().arcs.is_empty(), "the key sounds");
    r.button(at, false);
    r.idle(2);
    assert!(r.app.inst.held.is_empty(), "let go");
}

#[test]
fn classic_is_chosen_from_the_menu_and_kept() {
    let _turn = turn();
    let mut r = Rig::new();
    let window = egui::Rect::from_min_size(
        r.hits().lcd.min - egui::vec2(20.0, 74.0),
        egui::vec2(1040.0, 680.0),
    );
    choose_face(&mut r, window, "Classic");
    assert_eq!(r.view(), Some("classic"));
    assert!(!fm::algo::on());
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"modulus\""), "{kept}");
    r.app.inst.fm.algo.hits.lcd = egui::Rect::NOTHING;
    r.idle(3);
    assert!(
        !r.hits().lcd.is_positive(),
        "the classic cards, not the algorithm"
    );
    choose_face(&mut r, window, "Algorithm");
    assert_eq!(r.view(), Some("algorithm"));
    assert!(fm::algo::on());
    r.idle(3);
    assert!(r.hits().lcd.is_positive());
}

/// Open the editor's ⋯ menu by clicking its key, and click the row that says `row`.
fn choose_face(r: &mut Rig, window: egui::Rect, row: &str) {
    let header =
        egui::Rect::from_min_max(window.min, egui::pos2(window.right(), window.top() + 28.0));
    let keys = r.said(header);
    let more = *keys
        .get("More")
        .unwrap_or_else(|| panic!("no ⋯ key in the header: {:?}", keys.keys()));
    r.click(more);
    r.idle(3);
    assert_eq!(
        r.app.inst.popup,
        cantus_ui::views::inst::Popup::More,
        "the key opened the menu"
    );
    let rows = r.said(egui::Rect::from_min_max(
        egui::pos2(window.left(), window.top()),
        egui::pos2(window.right() + 200.0, window.top() + 400.0),
    ));
    let at = *rows
        .get(row)
        .unwrap_or_else(|| panic!("no {row} in the menu: {:?}", rows.keys()));
    r.click(at);
    r.idle(3);
}

/// Every FM factory preset's macro names, in English and Spanish at 75, 100 and 200 % (round
/// 51, Modulus's second pass: Spanish «LADRIDO» ended 4 px from the panel's edge): on every
/// page each name stands whole, 10 points inside the macros' panel (its left margin) and 4
/// points before the next knob.
#[test]
fn macro_names_keep_the_panel_margin_in_every_preset() {
    use cantus_ui::i18n::Locale;
    let _turn = turn();
    let presets = cantus_ui::views::inst::factory_presets(InstrumentKind::Fm);
    assert!(presets.len() >= 10, "{} FM presets", presets.len());
    let mut failures = Vec::new();
    let mut names_seen = 0;
    for locale in [Locale::En, Locale::Es] {
        let mut r = Rig::with(locale);
        // Room for the window at 200 % (a smaller screen would fit it smaller).
        r.screen = egui::vec2(3600.0, 2600.0);
        for k in [0.75f32, 1.0, 2.0] {
            cantus_ui::kit::shell::Shell::new(("inst", r.track.0)).set_scale(&r.ctx, k);
            for fp in presets {
                let spec = cantus_ui::views::inst::preset_spec(InstrumentKind::Fm, fp);
                r.app.apply_inst_spec(r.track, &spec, "cmd.fx_preset");
                r.app.inst.fm.algo.macro_page = 0;
                r.idle(3);
                for _ in 0..2 {
                    r.words();
                }
                let tag = format!("{locale:?} {:.0} % {}", k * 100.0, fp.label_key);
                // The names the preset gives its macros, as the face writes them.
                let want: Vec<String> = (0..8)
                    .filter_map(|m| spec.text(&format!("macro{}.name", m + 1)))
                    .map(|n| cantus_ui::views::inst::macro_name(n).to_uppercase())
                    .collect();
                let mut seen = Vec::new();
                for page in 0..8 {
                    r.app.inst.fm.algo.macro_page = page;
                    let words = r.words();
                    if r.app.inst.fm.algo.macro_page != page {
                        break;
                    }
                    let band = r.control("macros.band");
                    // The face at the scale asked, not fitted smaller to the screen.
                    let shown = band.width() / 292.0;
                    if (shown - k).abs() > 0.02 * k {
                        failures.push(format!("{tag}: the face at {shown:.2}, not {k:.2}"));
                    }
                    let k = shown;
                    let knobs: Vec<egui::Rect> = r
                        .hits()
                        .controls
                        .iter()
                        .filter(|(n, _)| n.starts_with("macro_knob."))
                        .map(|(_, rect)| *rect)
                        .collect();
                    for (text, rect) in &words {
                        let name = text.trim();
                        if !want.iter().any(|w| w == name) || !band.contains(rect.center()) {
                            continue;
                        }
                        seen.push(name.to_string());
                        if rect.right() > band.right() - 10.0 * k + 0.5 {
                            failures.push(format!(
                                "{tag}: «{name}» ends {:.1} pt from the panel's edge",
                                (band.right() - rect.right()) / k
                            ));
                        }
                        for knob in &knobs {
                            let near = knob.left() > rect.center().x
                                && rect.right() > knob.left() - 4.0 * k + 0.5;
                            if near {
                                failures.push(format!(
                                    "{tag}: «{name}» runs {:.1} pt into the next knob's room",
                                    (rect.right() - knob.left()) / k + 4.0
                                ));
                            }
                        }
                    }
                }
                for w in &want {
                    if !seen.contains(w) {
                        failures.push(format!("{tag}: «{w}» not shown whole on any page"));
                    }
                }
                names_seen += seen.len();
            }
        }
    }
    assert!(names_seen >= 60, "{names_seen} names measured");
    assert!(
        failures.is_empty(),
        "{} macro names out of place:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
