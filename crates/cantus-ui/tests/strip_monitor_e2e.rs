//! r50:desk — Monitor on the mixer strip, end to end (the approved board
//! `docs/round50/design/monitor-A`): the app made by `CantusApp::assemble` over the real
//! engine with a pretend input, the mixer shown, the headphones clicked — and what comes out
//! of the engine is what they say.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::controller::MappingTarget;
use cantus_core::{Command, MonitorMode, StripId, TrackId, TrackInput};
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::{CentralView, Files};
use cantus_ui::i18n::{self, Locale};
use cantus_ui::views::mixer::monitor::{self, Heard};
use cantus_ui::views::mixer::{self, layout::WidthMode, Control};
use cantus_ui::CantusApp;
use egui::{vec2, Event, PointerButton, Pos2, Rect};

const SR: f64 = 48_000.0;
const BLOCK: usize = 480;

struct Rig {
    app: CantusApp,
    ctx: egui::Context,
    proc: Processor,
    ring: rtrb::Producer<f32>,
    t: f64,
    phase: f32,
    pointer: Pos2,
    _dir: tempfile::TempDir,
    texts: Vec<(String, Rect, Rect)>,
}

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Voice and Choir with an input each, on strips of their own; Bass with none.
fn boot() -> (Rig, [TrackId; 3], [StripId; 3]) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("settings.json"),
        r#"{"audio_setup":{"setup_done":true},"start_page_at_start":false}"#,
    )
    .unwrap();
    std::env::set_var("CANTUS_DATA_DIR", dir.path());
    i18n::set_thread_locale(Locale::En);
    let files = Files::read(dir.path(), Some(Locale::En));
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (mut engine, mut proc) = EngineHandle::manual(SR);
    let (ring, consumer) = rtrb::RingBuffer::<f32>::new(SR as usize);
    engine.attach_fake_input(&mut proc, consumer, 1, "Test Mic");
    let project = cantus_core::Project::new("Strips");
    let mut app = CantusApp::assemble(&ctx, files, Some(project), engine, None, None, None, false);
    app.workflow.start.close();
    let mut ids = Vec::new();
    for (name, input) in [("Voice", true), ("Choir", true), ("Bass", false)] {
        let mut t = app.bus.new_track(name.to_string());
        t.input = input.then(|| TrackInput::mono(0));
        ids.push(t.id);
        let index = app.project().tracks.len();
        app.exec(Command::InsertTrack {
            index,
            track: Box::new(t),
        });
    }
    let strips: Vec<StripId> = ids
        .iter()
        .map(|t| {
            app.project()
                .track(*t)
                .unwrap()
                .strip
                .expect("a new track has a strip of its own")
        })
        .collect();
    app.show_central(CentralView::Mixer);
    app.workspace
        .toggle_fold(cantus_ui::views::workspace::Pane::Arrangement);
    let mut r = Rig {
        app,
        ctx,
        proc,
        ring,
        t: 0.0,
        phase: 0.0,
        pointer: Pos2::new(5.0, 5.0),
        _dir: dir,
        texts: Vec::new(),
    };
    r.frames(5);
    (
        r,
        [ids[0], ids[1], ids[2]],
        [strips[0], strips[1], strips[2]],
    )
}

impl Rig {
    fn frame(&mut self, events: Vec<Event>) {
        self.t += 0.2;
        let mut ev = vec![Event::PointerMoved(self.pointer)];
        ev.extend(events);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1600.0, 1000.0))),
            time: Some(self.t),
            predicted_dt: 0.2,
            events: ev,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| {
            let mut f = eframe::Frame::_new_kittest();
            eframe::App::ui(app, ui, &mut f);
        });
        out.textures_delta.clear();
        self.texts.clear();
        fn walk(s: &egui::Shape, clip: Rect, v: &mut Vec<(String, Rect, Rect)>) {
            match s {
                egui::Shape::Text(t) => v.push((
                    t.galley.text().to_string(),
                    t.galley.rect.translate(t.pos.to_vec2()),
                    clip,
                )),
                egui::Shape::Vec(x) => x.iter().for_each(|s| walk(s, clip, v)),
                _ => {}
            }
        }
        for c in &out.shapes {
            walk(&c.shape, c.clip_rect, &mut self.texts);
        }
        // The device goes on beside the window.
        self.sound(2);
    }

    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(Vec::new());
        }
    }

    /// `n` blocks of a steady tone at the input; how loud the output's last one was.
    fn sound(&mut self, n: usize) -> f32 {
        let mut peak = 0.0f32;
        for _ in 0..n {
            for _ in 0..BLOCK {
                self.phase += 0.1;
                let _ = self.ring.push(self.phase.sin() * 0.5);
            }
            let mut out = vec![0f32; BLOCK * 2];
            self.proc.process(&mut out, 2);
            peak = out.iter().fold(0.0, |m, x| m.max(x.abs()));
        }
        peak
    }

    /// What is heard once everything has settled.
    fn heard(&mut self) -> bool {
        self.frames(2);
        self.sound(60) > 0.05
    }

    fn at(&self, strip: StripId, c: Control) -> Option<Rect> {
        mixer::control_rect(&self.ctx, Some(strip), c)
    }

    fn press(&mut self, at: Pos2, button: PointerButton) {
        self.pointer = at;
        self.frame(Vec::new());
        let b = |pressed| Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: Default::default(),
        };
        self.frame(vec![b(true)]);
        self.frame(vec![b(false)]);
        self.frame(Vec::new());
    }

    fn click(&mut self, strip: StripId) {
        let at = self
            .at(strip, Control::Monitor)
            .expect("headphones")
            .center();
        self.press(at, PointerButton::Primary);
    }

    fn mode(&self, t: TrackId) -> MonitorMode {
        let t = self.app.project().track(t).unwrap();
        t.input.as_ref().unwrap().monitor
    }
}

#[test]
fn a_click_goes_round_the_three_and_the_engine_does_what_they_say() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (mut r, [voice, choir, _], [s, _, bass]) = boot();
    assert!(r.at(bass, Control::Mute).is_some());
    assert!(
        r.at(bass, Control::Monitor).is_none(),
        "no headphones without an audio input"
    );
    // The other microphone track out of the way of the ear.
    let sc = r.app.project().track(choir).unwrap().strip.unwrap();
    monitor::set(&mut r.app, sc, MonitorMode::Off);
    assert_eq!(r.mode(voice), MonitorMode::Auto, "as a new track is");
    assert!(!r.heard(), "Auto, not armed");
    r.app.exec(Command::SetTrackArmed {
        id: voice,
        armed: true,
    });
    assert!(r.heard(), "Auto, armed");
    r.app.exec(Command::SetTrackArmed {
        id: voice,
        armed: false,
    });
    r.click(s);
    assert_eq!(r.mode(voice), MonitorMode::On);
    assert!(r.heard(), "Yes: always");
    r.click(s);
    assert_eq!(r.mode(voice), MonitorMode::Off);
    r.app.exec(Command::SetTrackArmed {
        id: voice,
        armed: true,
    });
    assert!(!r.heard(), "No: never, armed or not");
    r.click(s);
    assert_eq!(r.mode(voice), MonitorMode::Auto);
    assert!(r.heard());
    // Each click one step of undo.
    r.app.undo();
    assert_eq!(r.mode(voice), MonitorMode::Off);
}

#[test]
fn several_tracks_on_a_strip_are_one_and_say_when_they_differ() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (mut r, [voice, choir, _], [s, _, _]) = boot();
    r.app.exec(Command::SetTrackStrip {
        id: choir,
        strip: Some(s),
    });
    r.app.set_monitor(choir, MonitorMode::On);
    r.frames(2);
    assert_eq!(monitor::of(r.app.project(), s), Some(Heard::Mixed));
    // Under the pointer it names each.
    r.pointer = r.at(s, Control::Monitor).unwrap().center();
    r.frames(3);
    assert!(
        r.texts
            .iter()
            .any(|(t, _, _)| t.contains("Voice: Auto · Choir: On")),
        "{:?}",
        r.texts.iter().map(|t| &t.0).collect::<Vec<_>>()
    );
    r.click(s);
    assert_eq!(
        monitor::of(r.app.project(), s),
        Some(Heard::All(MonitorMode::Auto))
    );
    r.click(s);
    assert_eq!(
        (r.mode(voice), r.mode(choir)),
        (MonitorMode::On, MonitorMode::On)
    );
    r.app.undo();
    assert_eq!(
        (r.mode(voice), r.mode(choir)),
        (MonitorMode::Auto, MonitorMode::Auto),
        "both in one step"
    );
    r.app.undo();
    assert_eq!(
        (r.mode(voice), r.mode(choir)),
        (MonitorMode::Auto, MonitorMode::On)
    );
}

#[test]
fn the_right_button_opens_the_three_by_name() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (mut r, [voice, ..], [s, ..]) = boot();
    let at = r.at(s, Control::Monitor).unwrap().center();
    r.press(at, PointerButton::Secondary);
    r.frames(2);
    assert_eq!(
        r.mode(voice),
        MonitorMode::Auto,
        "opening it changes nothing"
    );
    let find = |r: &Rig, w: &str| {
        r.texts
            .iter()
            .find(|(t, _, _)| t.eq_ignore_ascii_case(w))
            .map(|(_, at, clip)| {
                assert!(clip.expand(1.0).contains_rect(*at), "{w:?} is cut");
                *at
            })
            .unwrap_or_else(|| {
                panic!(
                    "no {w:?}: {:?}",
                    r.texts.iter().map(|t| &t.0).collect::<Vec<_>>()
                )
            })
    };
    find(&r, "Monitoring of Voice");
    for w in [
        "you never hear yourself through Cantus",
        "while armed, except over a take",
    ] {
        find(&r, w);
    }
    let yes = find(&r, "you always hear yourself").center();
    r.press(yes, PointerButton::Primary);
    assert_eq!(r.mode(voice), MonitorMode::On);
    assert!(
        !r.texts
            .iter()
            .any(|(t, _, _)| t == "you always hear yourself"),
        "the menu closed"
    );
}

#[test]
fn the_three_keys_fit_the_narrowest_strip_side_by_side() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (mut r, _, [s, _, bass]) = boot();
    for mode in WidthMode::ALL {
        mixer::set_width_mode(&mut r.app, mode);
        r.frames(3);
        let [m, so, h] = [Control::Mute, Control::Solo, Control::Monitor]
            .map(|c| r.at(s, c).unwrap_or_else(|| panic!("{mode:?} {c:?}")));
        if mode == WidthMode::Compact {
            // r51:desk — Compact: M and S side by side, the headphones on a line of their own
            // under them (three in 30 points touched, «MS» and the headphones together).
            assert!(m.right() <= so.left() + 0.5, "{mode:?}");
            assert!(
                h.top() >= m.center().y && h.top() >= so.center().y,
                "{mode:?}: {h:?}"
            );
            assert!(h.width() >= 12.0, "{mode:?}: {h:?}");
        } else {
            assert!(
                m.right() <= so.left() + 0.5 && so.right() <= h.left() + 0.5,
                "{mode:?}"
            );
            assert!(h.height() >= 20.0 && h.width() >= 12.0, "{mode:?}: {h:?}");
        }
        assert!(
            h.right() - m.left() <= mode.pitch(),
            "{mode:?}: within the strip"
        );
        // The letters are drawn whole, one each, and never touch (r51:desk: «MS» did).
        let mut drawn = Vec::new();
        for (w, at) in [("M", m), ("S", so)] {
            let found: Vec<Rect> = r
                .texts
                .iter()
                .filter(|(t, p, _)| t == w && at.expand(2.0).contains(p.center()))
                .map(|(_, p, _)| *p)
                .collect();
            assert_eq!(found.len(), 1, "{mode:?}: {w}");
            drawn.push(found[0]);
        }
        assert!(
            drawn[1].left() - drawn[0].right() >= 2.0,
            "{mode:?}: M and S apart: {drawn:?}"
        );
        // A strip with no input keeps its two keys where they were.
        let [bm, bs] = [Control::Mute, Control::Solo].map(|c| r.at(bass, c).unwrap());
        assert!((bm.width() - bs.width()).abs() < 0.5);
        if mode == WidthMode::Compact {
            assert!(
                (bm.width() - m.width()).abs() < 0.5,
                "Compact: the same two keys"
            );
        } else {
            assert!(bm.width() > m.width());
        }
    }
}

#[test]
fn a_controller_learns_it_and_drives_the_three() {
    use cantus_ui::controllers::strip_learn_target;
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (mut r, [voice, ..], [s, _, bass]) = boot();
    assert_eq!(
        strip_learn_target(s, 7),
        Some(MappingTarget::StripMonitor(s))
    );
    // In the learn mode a click on the headphones offers them, and changes nothing.
    r.app.controllers.learn_mode = true;
    r.frames(2);
    r.click(s);
    assert_eq!(r.mode(voice), MonitorMode::Auto);
    assert!(
        r.app.learn_offer(&MappingTarget::StripMonitor(s)).armed,
        "waiting for the control"
    );
    assert!(!MappingTarget::StripMonitor(bass).exists(r.app.project()));
}
