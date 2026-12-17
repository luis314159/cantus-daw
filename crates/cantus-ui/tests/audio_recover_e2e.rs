//! r50:desk — an interface that stops, end to end (ADR 0192): the app made by
//! `CantusApp::assemble` over the real engine, a pretend interface that the engine reports as
//! a real one (`attach_fake_output`, `attach_fake_input`) and that stops calling back in the
//! middle of a take, the app's own frames, its card and its keys.
//!
//! What opens devices is made up (`Bench`): nothing of this machine's is ever opened. Each
//! device it opens is a real engine with a processor of its own, which plays when the card
//! says the interface is back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::{Command, MonitorMode, Project, Ticks, TrackInput};
use cantus_engine::devices::DeviceTelemetry;
use cantus_engine::{DeviceState, EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::audio_setup::recover::{Check, Seen};
use cantus_ui::audio_setup::recover_open::{Answer, Opener, Trial};
use cantus_ui::audio_setup::{demo, Hit};
use cantus_ui::settings::AudioSettings;
use cantus_ui::CantusApp;
use egui::{vec2, Event, Pos2, Rect};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

const SR: f64 = 48_000.0;
const BLOCK: usize = 480;

/// What a pretend device does when it is opened.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Dev {
    Good,
    Mute,
    Refused,
}

/// A device running beside the app: its processor is the callback's.
struct Running {
    proc: Processor,
    beat: Arc<DeviceTelemetry>,
    stopped: bool,
}

#[derive(Default)]
struct World {
    devs: VecDeque<Dev>,
    checks: VecDeque<Check>,
    running: Option<Running>,
    /// What was opened, and for each the takes on disk at that moment (name, seconds).
    opened: Vec<(AudioSettings, Vec<f64>)>,
    asked: usize,
    answer: Option<Answer>,
    takes: PathBuf,
}

/// Every finished take in `dir`, in seconds.
fn takes_in(dir: &Path) -> Vec<f64> {
    let mut v = Vec::new();
    let Ok(d) = std::fs::read_dir(dir) else {
        return v;
    };
    for e in d.flatten() {
        let p = e.path();
        if p.is_dir() {
            v.extend(takes_in(&p));
        } else if p.extension().is_some_and(|x| x == "wav") {
            if let Ok(r) = hound::WavReader::open(&p) {
                v.push(f64::from(r.duration()) / f64::from(r.spec().sample_rate));
            }
        }
    }
    v
}

struct Bench(Rc<RefCell<World>>);

/// A device that opened and says nothing, without waiting four real seconds for it: half a
/// second by the recovery's clock.
struct Mute(EngineHandle, u32);

impl Trial for Mute {
    fn seen(&mut self) -> Seen {
        self.1 += 1;
        Seen {
            state: if self.1 < 5 {
                DeviceState::Starting
            } else {
                DeviceState::Stalled
            },
            output: 0,
            input: None,
        }
    }
    fn engine(self: Box<Self>) -> Option<EngineHandle> {
        Some(self.0)
    }
}

impl Opener for Bench {
    fn open(&mut self, old: Option<EngineHandle>, open: &AudioSettings, _: &str) {
        drop(old);
        let mut w = self.0.borrow_mut();
        w.running = None;
        let takes = takes_in(&w.takes);
        w.opened.push((open.clone(), takes));
        let dev = w.devs.pop_front().unwrap_or(Dev::Refused);
        let (mut engine, proc) = EngineHandle::manual(SR);
        let name = open.device.clone().expect("a recovery names its device");
        let beat = engine.attach_fake_output(open.driver.as_deref().unwrap_or("WASAPI"), &name);
        w.answer = Some(match dev {
            Dev::Good => {
                w.running = Some(Running {
                    proc,
                    beat,
                    stopped: false,
                });
                Answer::Opened(Box::new(engine))
            }
            Dev::Mute => Answer::Opened(Box::new(Mute(engine, 0))),
            Dev::Refused => Answer::Refused("error 0x88890004".into()),
        });
    }
    fn check(&mut self, old: Option<EngineHandle>, device: &str) {
        drop(old);
        let mut w = self.0.borrow_mut();
        w.running = None;
        assert_eq!(device, demo::UMC_OUT);
        w.asked += 1;
        let c = w.checks.pop_front().unwrap_or(Check::Silent);
        w.answer = Some(Answer::Checked(c));
    }
    fn poll(&mut self) -> Option<Answer> {
        self.0.borrow_mut().answer.take()
    }
    fn abandon(&mut self, old: Option<EngineHandle>) {
        drop(old);
        let mut w = self.0.borrow_mut();
        w.answer = None;
        w.running = None;
    }
}

struct Rig {
    app: CantusApp,
    ctx: egui::Context,
    world: Rc<RefCell<World>>,
    ring: rtrb::Producer<f32>,
    t: f64,
    clock: Instant,
    dir: tempfile::TempDir,
    copied: Option<String>,
}

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

const SONG: &str = "Aleluya de Ana";

/// The app over a project with one armed audio track, playing through the pretend UMC.
fn boot(devs: &[Dev], checks: &[Check]) -> Rig {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("settings.json"),
        r#"{"audio_setup":{"setup_done":true},"start_page_at_start":false}"#,
    )
    .unwrap();
    std::env::set_var("CANTUS_DATA_DIR", dir.path());
    let files = Files::read(dir.path(), Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (mut engine, mut proc) = EngineHandle::manual(SR);
    let beat = engine.attach_fake_output("WASAPI", demo::UMC_OUT);
    let (ring, consumer) = rtrb::RingBuffer::<f32>::new(SR as usize);
    engine.attach_fake_input(&mut proc, consumer, 1, demo::UMC_IN);
    let project = Project {
        name: SONG.into(),
        ..cantus_ui::welcome_project()
    };
    let mut app = CantusApp::assemble(&ctx, files, Some(project), engine, None, None, None, false);
    app.workflow.start.close();
    let audio = AudioSettings {
        device: Some(demo::UMC_OUT.into()),
        input_device: Some(demo::UMC_IN.into()),
        sample_rate: Some(48_000),
        buffer_frames: Some(128),
        ..Default::default()
    };
    app.settings.audio = audio;
    app.audio_setup.scan = Some(demo::scan(true));
    let mut track = app.bus.new_track("Voice".to_string());
    track.input = Some(TrackInput {
        monitor: MonitorMode::Off,
        ..TrackInput::mono(0)
    });
    track.armed = true;
    let id = track.id;
    app.exec(Command::InsertTrack {
        index: 0,
        track: Box::new(track),
    });
    app.select_track(id);
    let world = Rc::new(RefCell::new(World {
        devs: devs.iter().copied().collect(),
        checks: checks.iter().cloned().collect(),
        running: Some(Running {
            proc,
            beat,
            stopped: false,
        }),
        takes: dir.path().to_path_buf(),
        ..Default::default()
    }));
    app.audio_setup.recover.opener = Some(Box::new(Bench(world.clone())));
    let clock = Instant::now();
    let mut r = Rig {
        app,
        ctx,
        world,
        ring,
        t: 0.0,
        clock,
        dir,
        copied: None,
    };
    r.frames(4);
    r
}

impl Rig {
    /// One frame of the window and a tenth of a second of the recovery's clock, with the
    /// device — while it runs — calling back beside it. What was painted.
    fn frame(&mut self, events: Vec<Event>) -> Vec<(String, Rect)> {
        self.t += 0.1;
        self.clock += Duration::from_millis(100);
        self.app.audio_setup.recover.clock = Some(self.clock);
        if let Some(d) = self.world.borrow_mut().running.as_mut() {
            if !d.stopped {
                for n in 0..BLOCK {
                    let _ = self.ring.push((n as f32 * 0.05).sin() * 0.5);
                }
                let mut audio = vec![0f32; BLOCK * 2];
                d.proc.process(&mut audio, 2);
                d.beat.output_beat.tick();
                d.beat.input_beat.tick();
                use std::sync::atomic::Ordering::Relaxed;
                d.beat.output_callbacks.fetch_add(1, Relaxed);
                d.beat.input_callbacks.fetch_add(1, Relaxed);
            }
        }
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1600.0, 900.0))),
            time: Some(self.t),
            predicted_dt: 0.1,
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| {
            let mut frame = eframe::Frame::_new_kittest();
            eframe::App::ui(app, ui, &mut frame);
        });
        out.textures_delta.clear();
        for c in &out.platform_output.commands {
            if let egui::OutputCommand::CopyText(t) = c {
                self.copied = Some(t.clone());
            }
        }
        fn walk(shape: &egui::Shape, clip: Rect, out: &mut Vec<(String, Rect)>) {
            match shape {
                egui::Shape::Text(t) => out.push((
                    t.galley.text().to_string(),
                    t.galley.rect.translate(t.pos.to_vec2()).intersect(clip),
                )),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
                _ => {}
            }
        }
        let mut v = Vec::new();
        for c in &out.shapes {
            walk(&c.shape, c.clip_rect, &mut v);
        }
        v
    }

    fn frames(&mut self, n: usize) -> Vec<(String, Rect)> {
        let mut t = Vec::new();
        for _ in 0..n {
            t = self.frame(Vec::new());
        }
        t
    }

    /// Frames until `words` are painted; what was painted meanwhile, by line.
    fn until(&mut self, words: &str) -> Vec<String> {
        let mut seen: Vec<String> = Vec::new();
        for _ in 0..600 {
            for (t, _) in self.frame(Vec::new()) {
                if !seen.contains(&t) {
                    seen.push(t);
                }
            }
            if seen.iter().any(|t| t == words) {
                return seen;
            }
        }
        panic!("{words:?} was never painted; {seen:#?}")
    }

    fn click(&mut self, h: &Hit) {
        self.frames(1);
        let at = self
            .app
            .audio_setup
            .geo
            .rect(h)
            .unwrap_or_else(|| panic!("{h:?} is not drawn"))
            .center();
        let b = |pressed| Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![b(true)]);
        self.frame(vec![b(false)]);
    }

    /// The interface stops calling back: a real second passes, as the engine counts it.
    fn stop_device(&mut self) {
        self.world.borrow_mut().running.as_mut().unwrap().stopped = true;
        std::thread::sleep(Duration::from_millis(1100));
        assert_eq!(self.app.engine.device_state(), DeviceState::Stalled);
    }
}

/// The painted words that a card may say and a log may not repeat: lines holding `w`.
fn some(lines: &[String], w: &str) -> bool {
    lines.iter().any(|t| t.contains(w))
}

#[test]
fn a_stop_in_the_middle_of_a_take_saves_it_and_the_interface_comes_back() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut r = boot(&[Dev::Mute, Dev::Good], &[]);
    let before = r.app.project().clone();
    r.app.toggle_record();
    r.frames(60);
    assert!(r.app.is_recording());
    r.stop_device();
    let seen = r.until("UMC204HD 192k is back, with a buffer of 512");
    for w in [
        "UMC204HD 192k stopped responding",
        "Opening it again (1 of 3)",
        "Trying another way to open it: buffer of 512 (2 of 3)",
        "Your song stays open. The recorded take is saved.",
        "Cantus will remember it for this interface.",
    ] {
        assert!(some(&seen, w), "{w:?} was never said: {seen:#?}");
    }

    // The take was whole on disk before anything was opened.
    let w = r.world.borrow();
    assert_eq!(w.opened.len(), 2, "two ways and no more: {:?}", w.opened);
    assert_eq!(w.opened[0].1.len(), 1, "one take, finished first");
    let secs = w.opened[0].1[0];
    assert!((0.4..=0.7).contains(&secs), "60 blocks of 10 ms: {secs} s");
    for (a, _) in &w.opened {
        assert_eq!(a.device.as_deref(), Some(demo::UMC_OUT));
        assert_eq!(a.input_device.as_deref(), Some(demo::UMC_IN));
    }
    drop(w);

    // It is in the song, as one step; nothing else changed.
    let clips = |p: &Project| p.tracks[0].clips.len();
    assert_eq!(clips(r.app.project()), clips(&before) + 1);
    r.app.undo();
    let mut now = r.app.project().clone();
    now.next_id = before.next_id;
    assert!(now == before, "the take is the only change to the song");
    r.app.redo();

    // What worked is the interface's own from now on, on disk too.
    assert_eq!(r.app.settings.audio.buffer_frames, Some(512));
    let kept = r.app.settings.audio_setup.recall(demo::UMC).unwrap();
    assert_eq!(kept.buffer_frames, Some(512));
    let file = std::fs::read_to_string(r.dir.path().join("settings.json")).unwrap();
    assert!(file.contains("512"), "{file}");

    // And the engine that proved itself is the one that plays.
    assert_eq!(r.app.engine.device_name, demo::UMC_OUT);
    assert_eq!(r.app.engine.device_state(), DeviceState::Running);
    r.app.engine.seek(Ticks::ZERO);
    r.app.engine.play();
    r.frames(20);
    assert!(r.app.engine.is_playing());
    assert!(
        r.app.engine.position() > Ticks::ZERO,
        "the song plays on it"
    );
    r.app.engine.stop();
    // The card goes by itself.
    r.frames(90);
    assert!(r.app.audio_setup.recover.recovery.is_none());
}

#[test]
fn when_nothing_works_the_card_says_what_to_do_and_it_opens_by_itself_later() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let layer = cantus_engine::device_check::system_layer();
    let mut r = boot(
        &[Dev::Mute, Dev::Refused, Dev::Refused],
        &[Check::Silent, Check::Silent, Check::Plays],
    );
    let song = r.app.project().clone();
    r.stop_device();
    let title = format!("{layer} gets no sound from UMC204HD 192k either");
    let seen = r.until(&title);
    assert!(some(&seen, "Check the USB cable"));
    assert!(some(
        &seen,
        "Cantus opens it by itself as soon as it answers."
    ));
    assert_eq!(
        some(&seen, "ASIO"),
        cfg!(windows) && some(&seen, "UMC ASIO")
    );
    let ways = r.world.borrow().opened.len();
    assert_eq!(r.world.borrow().asked, 1, "asked once every way had failed");

    // The report is on the clipboard, with nothing of the song or of the user.
    r.click(&Hit::RecoverReport);
    let report = r.copied.clone().expect("the report was copied");
    assert!(report.contains("UMC204HD 192k") && report.contains("0x88890004"));
    let folder = r.dir.path().to_string_lossy().to_string();
    for w in [SONG, "Ana", "Voice", folder.as_str(), "settings.json"] {
        assert!(!report.contains(w), "{w:?} is in the report:\n{report}");
    }

    // It is asked again after 15 s and 30 s, and nothing of Cantus's is opened for it.
    r.frames(140);
    assert_eq!(r.world.borrow().asked, 1);
    r.frames(20);
    assert_eq!(r.world.borrow().asked, 2);
    assert_eq!(r.world.borrow().opened.len(), ways);
    // Then it answers: opened as it was, by itself.
    r.world.borrow_mut().devs.push_back(Dev::Good);
    let seen = r.until("UMC204HD 192k is back");
    assert!(some(&seen, "UMC204HD 192k answers again"));
    assert_eq!(r.app.settings.audio.buffer_frames, Some(128), "as it was");
    assert_eq!(r.app.engine.device_state(), DeviceState::Running);
    assert!(*r.app.project() == song, "the song was never touched");
}

#[test]
fn it_stops_again_soon_after_and_the_list_goes_on() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut r = boot(&[Dev::Good, Dev::Good], &[]);
    r.stop_device();
    r.until("UMC204HD 192k is back");
    r.stop_device();
    r.until("UMC204HD 192k is back, with a buffer of 512");
    let buffers: Vec<_> = r
        .world
        .borrow()
        .opened
        .iter()
        .map(|(a, _)| a.buffer_frames)
        .collect();
    assert_eq!(buffers, [Some(128), Some(512)], "never the same way twice");
}

#[test]
fn the_user_can_stop_it_and_start_it_again() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut r = boot(&[Dev::Mute, Dev::Good], &[]);
    r.stop_device();
    r.until("UMC204HD 192k stopped responding");
    r.click(&Hit::RecoverClose);
    let opened = r.world.borrow().opened.len();
    r.frames(400);
    assert_eq!(
        r.world.borrow().opened.len(),
        opened,
        "nothing more is opened"
    );
    assert_eq!(r.world.borrow().asked, 0, "nor asked");
    assert!(r.app.audio_setup.geo.rect(&Hit::RecoverClose).is_none());
    // The chip still says what is wrong, and its popover starts it again.
    r.app.audio_setup.popover = true;
    let t = r.frames(3);
    assert!(
        t.iter().any(|(t, _)| t.contains("is not responding")),
        "{t:#?}"
    );
    r.world.borrow_mut().devs = [Dev::Good].into();
    r.click(&Hit::Fix(0, 0));
    r.until("UMC204HD 192k is back");
}
