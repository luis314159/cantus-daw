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
use std::cell::{Cell, RefCell};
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
    /// The system's default output now: what opens when no device is named.
    default: String,
    /// Opening takes this long, by the recovery's clock, on the window's own thread.
    slow: Duration,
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

struct Bench(Rc<RefCell<World>>, Rc<Cell<Instant>>);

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
        let name = open.device.clone().unwrap_or_else(|| w.default.clone());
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
        let mut w = self.0.borrow_mut();
        if w.answer.is_some() {
            self.1.set(self.1.get() + w.slow);
        }
        w.answer.take()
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
    clock: Rc<Cell<Instant>>,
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
        default: demo::UMC_OUT.into(),
        ..Default::default()
    }));
    let clock = Rc::new(Cell::new(Instant::now()));
    app.audio_setup.recover.opener = Some(Box::new(Bench(world.clone(), clock.clone())));
    app.audio_setup.recover.clock = Some(clock.clone());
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
        self.clock
            .set(self.clock.get() + Duration::from_millis(100));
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

impl Rig {
    /// Its driver asks to be restarted, as Windows' does when the default device changes.
    fn reset_device(&mut self) {
        use std::sync::atomic::Ordering::Release;
        let w = self.world.borrow();
        let beat = &w.running.as_ref().unwrap().beat;
        beat.restart_requested.store(true, Release);
    }

    /// Frames until the interface is back.
    fn until_back(&mut self) {
        for _ in 0..600 {
            self.frame(Vec::new());
            if self.app.audio_setup.recover.closed().is_none() {
                return;
            }
        }
        panic!("{:?}", self.app.audio_setup.recover.recovery);
    }

    fn opened(&self) -> Vec<AudioSettings> {
        let w = self.world.borrow();
        w.opened.iter().map(|(a, _)| a.clone()).collect()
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
    // The pretend scan has an ASIO driver on every system; only Windows's card offers one.
    let card: Vec<String> = r.frames(1).into_iter().map(|(t, _)| t).collect();
    assert!(some(&card, "Check the USB cable"));
    assert_eq!(
        some(&card, "Try another driver"),
        cfg!(windows),
        "{card:#?}"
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

// --- what the review of round 50 found ------------------------------------------------------

/// Headphones plugged in: the system has another default, and settings that leave the device to
/// the system play through it.
#[test]
fn the_systems_new_default_is_followed_and_remembered_as_its_own() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut r = boot(&[Dev::Good], &[]);
    r.app.settings.audio.device = None;
    r.app.settings.audio.input_device = None;
    let set = r.app.settings.audio.clone();
    r.world.borrow_mut().default = demo::REALTEK_OUT.into();
    r.reset_device();
    r.frames(1);
    r.until_back();
    let opened = r.opened();
    assert_eq!(opened.len(), 1);
    assert_eq!(opened[0], set, "as the settings are, naming nothing");
    assert_eq!(r.app.engine.device_name, demo::REALTEK_OUT);
    assert_eq!(r.app.settings.audio, set);
    let memory = &r.app.settings.audio_setup;
    assert!(memory.recall(demo::UMC).is_none(), "the UMC did nothing");
    assert_eq!(memory.recall("Realtek(R) Audio"), Some(&set));
    r.until("Realtek(R) Audio is back");
}

/// One that stopped is another matter: it is that device, never the one the system would choose.
#[test]
fn a_default_device_that_stopped_is_opened_by_its_name() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut r = boot(&[Dev::Good], &[]);
    r.app.settings.audio.device = None;
    r.world.borrow_mut().default = demo::REALTEK_OUT.into();
    r.stop_device();
    r.frames(1);
    r.until_back();
    assert_eq!(r.opened()[0].device.as_deref(), Some(demo::UMC_OUT));
}

/// A driver's panel moved twice in a minute asks twice: its buffer is nobody's to change.
#[test]
fn a_driver_that_asks_to_be_restarted_is_opened_as_it_was_every_time() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut r = boot(&[Dev::Good, Dev::Good, Dev::Good], &[]);
    for _ in 0..3 {
        r.reset_device();
        r.frames(1);
        r.until_back();
    }
    let buffers: Vec<_> = r.opened().iter().map(|a| a.buffer_frames).collect();
    assert_eq!(buffers, [Some(128); 3]);
    assert_eq!(r.app.settings.audio.buffer_frames, Some(128));
}

/// Ten seconds inside the driver, on the window's thread, are not ten seconds of silence.
#[test]
fn a_slow_driver_is_judged_from_when_it_opened() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut r = boot(&[Dev::Good, Dev::Refused], &[]);
    r.world.borrow_mut().slow = Duration::from_secs(10);
    r.stop_device();
    r.frames(1);
    r.until_back();
    assert_eq!(r.opened().len(), 1, "the first way worked");
}

#[test]
fn nothing_is_recorded_while_the_interface_is_closed_and_the_rate_stays() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut r = boot(&[Dev::Mute, Dev::Good], &[]);
    let renders = r.dir.path().join("renders");
    // The device that comes back here has no input: the keys record on it.
    let mut keys = r.app.bus.new_track("Keys".to_string());
    keys.armed = true;
    let id = keys.id;
    r.app.exec(Command::InsertTrack {
        index: 1,
        track: Box::new(keys),
    });
    r.app.select_track(id);
    r.app.engine.sample_rate = 44_100.0;
    r.app.engine.frozen.set_app_dir(renders.clone());
    r.stop_device();
    r.frames(3);
    assert!(r.app.audio_setup.recover.closed().is_some());
    // What stands in meanwhile is at the same rate and finds the frozen renders.
    assert_eq!(r.app.engine.device_state(), DeviceState::Off);
    assert_eq!(r.app.engine.sample_rate, 44_100.0);
    assert_eq!(r.app.engine.frozen.app_dir(), Some(renders.as_path()));
    let song = r.app.project().clone();
    r.app.toggle_record();
    r.frames(2);
    assert!(!r.app.is_recording(), "a take of nothing");
    assert!(*r.app.project() == song);
    r.until_back();
    r.app.toggle_record();
    r.frames(30);
    assert!(r.app.is_recording(), "{}", r.app.status.text);
    r.app.stop_recording();
}

/// A key played in the last block before the device stopped is in the take.
#[test]
fn the_last_frames_notes_are_in_the_take() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut r = boot(&[Dev::Good], &[]);
    let mut keys = r.app.bus.new_track("Keys".to_string());
    keys.armed = true;
    let id = keys.id;
    r.app.exec(Command::InsertTrack {
        index: 1,
        track: Box::new(keys),
    });
    r.app.select_track(id);
    r.frames(3);
    r.app.toggle_record();
    r.frames(20);
    assert!(r.app.is_recording());
    r.app.engine.note_on(id, 61, 100);
    {
        // Its last block: the window draws no frame between it and the silence.
        let mut w = r.world.borrow_mut();
        let d = w.running.as_mut().unwrap();
        d.proc.process(&mut vec![0f32; BLOCK * 2], 2);
    }
    r.stop_device();
    r.frames(2);
    assert!(!r.app.is_recording());
    let t = r.app.project().track(id).unwrap();
    let pitches: Vec<u8> = (t.clips.iter())
        .flat_map(|c| c.notes.iter().map(|n| n.pitch))
        .collect();
    assert_eq!(pitches, [61]);
}

impl Rig {
    /// The system lists the interface, or no longer does — through the watcher, as it comes.
    fn watch(&mut self) -> Arc<std::sync::atomic::AtomicBool> {
        let there = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let t = there.clone();
        // Chosen once, so remembered by its name, as any interface in use is.
        let a = self.app.settings.audio.clone();
        self.app.settings.audio_setup.remember(demo::UMC, &a);
        self.app.audio_setup.plug.last = None;
        self.app.audio_setup.plug.pending = None;
        let w =
            cantus_engine::hotplug::DeviceWatch::with_source(Duration::from_millis(5), move || {
                let s = demo::scan(t.load(std::sync::atomic::Ordering::Acquire));
                cantus_engine::hotplug::DeviceList {
                    outputs: s.outputs.clone(),
                    inputs: s.inputs.iter().map(|i| i.name.clone()).collect(),
                    default_output: s.outputs.first().cloned(),
                    default_input: None,
                }
            });
        self.app.audio_setup.plug.watch_with(w);
        self.real_until("the first list", |a| a.audio_setup.plug.last.is_some());
        there
    }

    /// Frames with a little real time between them (the watcher has a thread of its own).
    fn real_until(&mut self, what: &str, done: impl Fn(&CantusApp) -> bool) {
        for _ in 0..1000 {
            self.frame(Vec::new());
            if done(&self.app) {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("{what} never came");
    }

    fn unplug(&mut self, there: &std::sync::atomic::AtomicBool) {
        use std::sync::atomic::Ordering::Release;
        if let Some(r) = self.world.borrow().running.as_ref() {
            r.beat.stream_lost.store(true, Release);
        }
        there.store(false, Release);
        self.real_until("the loss", |a| a.audio_setup.plug.lost.is_some());
        // What the watcher said of it is taken in before it is plugged in again.
        self.real_until("the list without it", |a| {
            let l = a.audio_setup.plug.last.as_ref().unwrap();
            !l.outputs.iter().any(|o| o == demo::UMC_OUT)
        });
    }
}

/// The owner's own test of the cable (2027-01-01): plugged in again, Windows refused every
/// opening for 49 seconds, and Cantus gave up at the first.
#[test]
fn an_interface_plugged_in_again_is_waited_for_until_it_opens() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let held = || Check::Refused("error 0x80010106".into());
    let mut r = boot(
        &[Dev::Refused, Dev::Good],
        &[held(), held(), held(), held(), Check::Plays],
    );
    let song = r.app.project().clone();
    let there = r.watch();
    r.unplug(&there);
    let seen = r.until("UMC204HD 192k was disconnected");
    assert!(!some(&seen, "UMC204HD 192k is connected again"));
    there.store(true, std::sync::atomic::Ordering::Release);
    r.real_until("its return", |a| a.audio_setup.recover.closed().is_some());
    let seen = r.until("UMC204HD 192k is connected, but not ready yet");
    assert!(some(
        &seen,
        "Cantus opens it by itself as soon as it answers."
    ));
    assert!(!some(&seen, "UMC204HD 192k was disconnected"));
    let seen = r.until("UMC204HD 192k is back");
    assert!(some(&seen, "It plays as it did before."), "{seen:#?}");

    // Twice, and only as it was: no longer buffer was tried, or kept, for a passing refusal.
    let opened = r.opened();
    assert_eq!(opened.len(), 2, "{opened:?}");
    for o in &opened {
        assert_eq!(o.device.as_deref(), Some(demo::UMC_OUT));
        assert_eq!(o.input_device.as_deref(), Some(demo::UMC_IN));
        assert_eq!(o.buffer_frames, Some(128));
    }
    assert_eq!(r.app.settings.audio.buffer_frames, Some(128));
    assert_eq!(r.app.engine.device_name, demo::UMC_OUT);
    assert_eq!(r.app.engine.device_state(), DeviceState::Running);
    assert!(*r.app.project() == song, "the song was never touched");
}

/// A take being recorded meanwhile on another device is not cut by the interface's return.
#[test]
fn an_interface_that_returns_waits_for_the_take_to_end() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut r = boot(&[Dev::Good], &[]);
    let there = r.watch();
    // The interface is gone, and what plays and records is another one.
    there.store(false, std::sync::atomic::Ordering::Release);
    r.real_until("the loss", |a| a.audio_setup.plug.lost.is_some());
    assert_eq!(r.app.engine.device_state(), DeviceState::Running);
    r.app.toggle_record();
    r.frames(30);
    assert!(r.app.is_recording());
    there.store(true, std::sync::atomic::Ordering::Release);
    r.real_until("its return", |a| a.audio_setup.plug.returned.is_some());
    r.frames(30);
    assert!(r.app.is_recording(), "the take goes on");
    assert!(r.opened().is_empty(), "nothing was opened under it");
    r.app.stop_recording();
    r.until("UMC204HD 192k is back");
    assert_eq!(r.opened().len(), 1);
}
