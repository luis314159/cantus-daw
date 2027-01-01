//! Audio setup flows (round 20): plug-and-play, problems with their fix, the first run,
//! channel names and routing, the chip's lamp. As in `audio_setup.rs`, gestures go
//! through the published rects and nothing opens the machine's sound card.

mod support;

use cantus_engine::hotplug::{DeviceList, DeviceWatch};
use cantus_ui::audio_setup::recover::Check;
use cantus_ui::audio_setup::recover_open::{Act, Asked, Script};
use cantus_ui::audio_setup::{self as setup, demo, problems, Hit, Notice};

use cantus_ui::CantusApp;
use egui::{Pos2, Rect};

fn studio() -> (CantusApp, tempfile::TempDir) {
    let mut a = support::app(cantus_ui::welcome_project());
    let dir = tempfile::tempdir().unwrap();
    a.settings_path = dir.path().join("settings.json");
    a.layouts_path = dir.path().join("layouts.json");
    demo::setup(&mut a);
    (a, dir)
}

fn run(a: &mut CantusApp, ctx: &egui::Context, events: Vec<egui::Event>) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 720.0))),
        events,
        ..Default::default()
    };
    ctx.run_ui(input, |ui| a.frame(ui)).textures_delta.clear();
}

fn click(a: &mut CantusApp, ctx: &egui::Context, h: Hit) {
    run(a, ctx, vec![]);
    let at = a
        .audio_setup
        .geo
        .rect(&h)
        .unwrap_or_else(|| panic!("{h:?} was not drawn; drawn: {:?}", a.audio_setup.geo.hits))
        .center();
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    run(a, ctx, vec![egui::Event::PointerMoved(at)]);
    run(a, ctx, vec![button(true)]);
    run(a, ctx, vec![button(false)]);
}

fn devices(with_umc: bool) -> DeviceList {
    let s = demo::scan(with_umc);
    DeviceList {
        outputs: s.outputs.clone(),
        inputs: s.inputs.iter().map(|i| i.name.clone()).collect(),
        default_output: s.outputs.first().cloned(),
        default_input: None,
    }
}

fn has(a: &CantusApp, n: &Notice) -> bool {
    a.audio_setup.notices.iter().any(|(x, _)| x == n)
}

#[test]
fn a_lost_interface_keeps_the_session_working_and_comes_back_by_itself() {
    let (mut a, _dir) = studio();
    let ctx = support::ctx();
    a.attach(&ctx);
    setup::plug::devices_changed(&mut a, devices(true));
    assert!(
        a.audio_setup.notices.is_empty(),
        "the first list is the baseline"
    );
    a.audio_setup.scan = Some(demo::scan(true));
    setup::plug::devices_changed(&mut a, devices(false));
    assert_eq!(a.audio_setup.plug.lost.as_deref(), Some(demo::UMC));
    assert!(has(&a, &Notice::Lost(demo::UMC.into())));
    use cantus_ui::views::audio_chip::{health, Health};
    assert_eq!(health(&a), Health::Lost, "the chip turns red");
    // The session keeps working: frames draw, edits and undo work.
    let tracks = a.project().tracks.len();
    a.add_audio_track();
    run(&mut a, &ctx, vec![]);
    assert_eq!(a.project().tracks.len(), tracks + 1);
    a.undo();
    assert_eq!(a.project().tracks.len(), tracks);
    let lost = a.audio_setup.plug.lost.clone();
    let found = problems::diagnose(&setup::live(&mut a, false), lost.as_deref(), None, 0);
    assert!(matches!(found[0].0, problems::Problem::Lost { .. }));
    assert!(
        found[0].0.text().contains(demo::UMC),
        "said by name: {}",
        found[0].0.text()
    );
    assert_eq!(found[0].1, vec![problems::Fix::UseDefault]);
    // Plugged back in: opened again with what it had, without asking.
    let log = script(&mut a, &[Act::Plays], &[]);
    let had = a.settings.audio_setup.recall(demo::UMC).cloned().unwrap();
    setup::plug::devices_changed(&mut a, devices(true));
    pass(&mut a, &ctx, 30);
    assert_eq!(*log.borrow(), [Asked::Open(had)], "once, as it was");
    assert_eq!(a.settings.audio.device.as_deref(), Some(demo::UMC_OUT));
    assert_eq!(a.audio_setup.plug.lost, None);
    assert!(a.audio_setup.recover.closed().is_none(), "it plays");
    assert_eq!(a.status.text, "UMC204HD 192k is back");
    assert!(!a
        .audio_setup
        .notices
        .iter()
        .any(|(n, _)| matches!(n, Notice::Lost(_))));
}

#[test]
fn a_new_interface_is_offered_and_one_click_switches_to_it() {
    let (mut a, _dir) = studio();
    let ctx = support::ctx();
    a.attach(&ctx);
    // Working on the laptop; then the UMC is plugged in — seen by the watcher thread.
    a.settings.audio.device = Some(demo::REALTEK_OUT.into());
    a.settings.audio.input_device = Some(demo::REALTEK_IN.into());
    a.audio_setup.demo.as_mut().unwrap().device = demo::REALTEK_OUT.into();
    a.audio_setup.scan = Some(demo::scan(false));
    let plugged = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let p = plugged.clone();
    a.audio_setup.plug.watch_with(DeviceWatch::with_source(
        std::time::Duration::from_millis(5),
        move || devices(p.load(std::sync::atomic::Ordering::Relaxed)),
    ));
    let wait = |a: &mut CantusApp, ctx: &egui::Context, until: &dyn Fn(&CantusApp) -> bool| {
        for _ in 0..400 {
            run(a, ctx, vec![]);
            if until(a) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("timed out");
    };
    wait(&mut a, &ctx, &|a| a.audio_setup.plug.last.is_some());
    assert!(a.audio_setup.notices.is_empty());
    plugged.store(true, std::sync::atomic::Ordering::Relaxed);
    wait(&mut a, &ctx, &|a| !a.audio_setup.notices.is_empty());
    assert_eq!(
        a.audio_setup.notices[0].0,
        Notice::Connected(demo::UMC.into())
    );
    // The card's first button switches; the remembered UMC settings come back.
    a.audio_setup.scan = Some(demo::scan(true));
    click(&mut a, &ctx, Hit::Notice(0, 0));
    assert_eq!(a.settings.audio.device.as_deref(), Some(demo::UMC_OUT));
    assert_eq!(a.settings.audio.buffer_frames, Some(128));
    assert!(a.audio_setup.notices.is_empty(), "answered");
}

#[test]
fn problems_are_said_in_words_and_their_fix_is_one_click() {
    let (mut a, _dir) = studio();
    let ctx = support::ctx();
    a.attach(&ctx);
    // Two interfaces at two rates: the input cannot follow the output.
    let live = a.audio_setup.demo.as_mut().unwrap();
    live.input = Some(demo::REALTEK_IN.into());
    live.input_error = Some(format!(
        "{}: the input runs at 44100 Hz and cannot run at 48000 Hz",
        demo::REALTEK_IN
    ));
    let own = setup::own_input(&a);
    let found = problems::diagnose(&setup::live(&mut a, false), None, own.as_deref(), 0);
    let (p, fixes) = &found[0];
    assert_eq!(
        *p,
        problems::Problem::RateMismatch {
            input: 44_100,
            output: 48_000
        }
    );
    assert!(
        p.text().contains("44.1") && p.text().contains("48"),
        "{}",
        p.text()
    );
    assert_eq!(fixes[0], problems::Fix::RunAt(44_100));
    assert_eq!(fixes[1], problems::Fix::UseInput(demo::UMC_IN.into()));
    // The fixes through the popover's buttons.
    a.audio_setup.popover = true;
    click(&mut a, &ctx, Hit::Fix(0, 1));
    assert_eq!(a.settings.audio.input_device.as_deref(), Some(demo::UMC_IN));
    click(&mut a, &ctx, Hit::Fix(0, 0));
    assert_eq!(a.settings.audio.sample_rate, Some(44_100));
    // Another application holds the device; a stalled ASIO driver; dropouts.
    let mut l = demo::live_on_umc();
    l.open_error = Some(format!("stream error {}", cantus_engine::devices::BUSY_TAG));
    let f = problems::diagnose(&l, None, None, 0);
    assert!(matches!(f[0].0, problems::Problem::Busy { .. }));
    let mut l = demo::live_on_umc();
    l.driver = "ASIO".into();
    l.stalled = true;
    let f = problems::diagnose(&l, None, None, 0);
    assert_eq!(f[0].0, problems::Problem::Stalled { asio: true });
    assert_eq!(f[0].1, vec![problems::Fix::RestartAudio]);
    assert!(f[0].0.is_silent());
    let f = problems::diagnose(&demo::live_on_umc(), None, None, 5);
    assert_eq!(
        f[0].0,
        problems::Problem::Dropouts {
            count: 5,
            buffer: 128
        }
    );
    assert_eq!(f[0].1, vec![problems::Fix::RaiseBuffer(256)]);
    setup::fix(&mut a, &f[0].1[0]);
    assert_eq!(a.settings.audio.buffer_frames, Some(256));
    assert!(problems::diagnose(&demo::live_on_umc(), None, None, 2).is_empty());
    // Every sentence exists in both languages.
    for loc in cantus_ui::i18n::Locale::ALL {
        cantus_ui::i18n::default_thread_locale(loc);
        for p in [
            problems::Problem::Lost { name: "X".into() },
            problems::Problem::Stalled { asio: true },
            problems::Problem::Stalled { asio: false },
            problems::Problem::OpenFailed { error: "e".into() },
            problems::Problem::Busy { name: "X".into() },
            problems::Problem::RateMismatch {
                input: 44_100,
                output: 48_000,
            },
            problems::Problem::InputFailed { error: "e".into() },
            problems::Problem::Dropouts {
                count: 3,
                buffer: 64,
            },
        ] {
            assert!(!p.text().starts_with("devices."), "{loc:?}: {}", p.text());
        }
    }
    cantus_ui::i18n::default_thread_locale(cantus_ui::i18n::Locale::En);
}

// --- round 21: a driver that stops is restarted, not called disconnected -----------------

/// r50:desk (ADR 0192): the demo's made-up machine, and the recovery's clock in the test's hand.
fn script(
    a: &mut CantusApp,
    acts: &[Act],
    checks: &[Check],
) -> std::rc::Rc<std::cell::RefCell<Vec<Asked>>> {
    let s = Script::new(acts, checks);
    let log = s.log.clone();
    a.audio_setup.recover.opener = Some(Box::new(s));
    let clock = std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now()));
    a.audio_setup.recover.clock = Some(clock);
    log
}

/// `n` frames, a tenth of a second apart on the recovery's clock.
fn pass(a: &mut CantusApp, ctx: &egui::Context, n: usize) {
    for _ in 0..n {
        let c = a.audio_setup.recover.clock.as_ref().unwrap();
        c.set(c.get() + std::time::Duration::from_millis(100));
        run(a, ctx, vec![]);
    }
}

fn stop(a: &mut CantusApp, state: cantus_engine::DeviceState) {
    a.audio_setup.demo.as_mut().unwrap().state = state;
}

#[test]
fn a_driver_that_stops_is_brought_back_and_never_called_disconnected() {
    use cantus_engine::DeviceState;
    use cantus_ui::views::audio_chip::{health, Health};
    let (mut a, _dir) = studio();
    let ctx = support::ctx();
    a.attach(&ctx);
    run(&mut a, &ctx, vec![]);
    script(&mut a, &[Act::Plays], &[]);
    let was = a.settings.audio.clone();
    stop(&mut a, DeviceState::Stalled);
    pass(&mut a, &ctx, 5);
    assert_eq!(a.audio_setup.applied, vec![was.clone()], "opened as it was");
    // Two steady seconds are needed: until then it is not said to be back.
    assert_eq!(health(&a), Health::Stalled);
    let live = setup::live(&mut a, false);
    let found = setup::recover_text::in_place(&a, problems::diagnose(&live, None, None, 0));
    assert!(matches!(found[0].0, problems::Problem::Recovering { .. }));
    assert!(found[0].1.is_empty(), "nothing to press while it tries");
    assert!(found[0].0.is_silent());
    for lang in [cantus_ui::i18n::Locale::En, cantus_ui::i18n::Locale::Es] {
        cantus_ui::i18n::set_thread_locale(lang);
        let r = a.audio_setup.recover.recovery.as_ref().unwrap();
        let text = setup::recover_text::title(r).to_lowercase();
        assert!(
            !text.contains("disconnected") && !text.contains("desconect"),
            "{text}"
        );
    }
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    pass(&mut a, &ctx, 25);
    assert_eq!(health(&a), Health::Good);
    assert_eq!(a.audio_setup.applied.len(), 1, "once");
    assert_eq!(a.settings.audio, was);
    assert_eq!(a.audio_setup.plug.lost, None);

    // A driver that asks to be reset (ASIO4ALL after its panel changed) is opened again too.
    pass(&mut a, &ctx, 700);
    stop(&mut a, DeviceState::RestartRequested);
    pass(&mut a, &ctx, 3);
    assert_eq!(a.audio_setup.applied.len(), 2);
    assert!(a.audio_setup.recover.closed().is_some());
    pass(&mut a, &ctx, 30);
    assert_eq!(health(&a), Health::Good);
    // An unplugged interface is still lost, and said so.
    stop(&mut a, DeviceState::Lost);
    pass(&mut a, &ctx, 1);
    assert_eq!(a.audio_setup.plug.lost.as_deref(), Some(demo::UMC));
    assert_eq!(health(&a), Health::Lost);
    // One whose stream says it is gone, and that the system goes on listing, stopped.
    pass(&mut a, &ctx, 45);
    assert_eq!(a.audio_setup.plug.lost, None);
    assert!(a.audio_setup.recover.recovery.is_some());
}

#[test]
fn a_device_chosen_by_hand_ends_it() {
    let (mut a, _dir) = studio();
    let ctx = support::ctx();
    a.attach(&ctx);
    run(&mut a, &ctx, vec![]);
    let log = script(&mut a, &[Act::Hangs], &[]);
    stop(&mut a, cantus_engine::DeviceState::Stalled);
    pass(&mut a, &ctx, 5);
    assert!(a.audio_setup.recover.closed().is_some());
    setup::choose_interface(&mut a, "Realtek(R) Audio");
    assert!(a.audio_setup.recover.recovery.is_none());
    assert_eq!(log.borrow().last(), Some(&Asked::Abandon));
    assert_eq!(a.settings.audio.device.as_deref(), Some(demo::REALTEK_OUT));
}

#[test]
fn the_speakers_are_never_the_interface_that_stopped() {
    let (mut a, _dir) = studio();
    let ctx = support::ctx();
    a.attach(&ctx);
    run(&mut a, &ctx, vec![]);
    let log = script(&mut a, &[Act::Refuses("no".into())], &[Check::Silent]);
    stop(&mut a, cantus_engine::DeviceState::Stalled);
    pass(&mut a, &ctx, 12);
    let r = a.audio_setup.recover.recovery.as_ref().unwrap();
    assert!(r.is_failed(), "{:?}", r.phase);
    // Every opening was of the UMC, or of its own ASIO driver.
    for x in log.borrow().iter() {
        if let Asked::Open(s) = x {
            let d = s.device.as_deref();
            assert!(
                d == Some(demo::UMC_OUT) || d == Some("UMC ASIO Driver"),
                "{s:?}"
            );
        }
    }
    click(&mut a, &ctx, Hit::RecoverSpeakers);
    assert!(a.audio_setup.recover.recovery.is_none());
    assert_eq!(a.settings.audio.device.as_deref(), Some(demo::REALTEK_OUT));
    assert_eq!(
        a.settings.audio.driver, None,
        "heard now, by the system's driver"
    );
    // The UMC's own settings are still remembered.
    let umc = a.settings.audio_setup.recall(demo::UMC).unwrap();
    assert_eq!(umc.device.as_deref(), Some(demo::UMC_OUT));
}

#[test]
fn unplugged_meanwhile_it_is_waited_for_and_opened_when_it_returns() {
    let (mut a, _dir) = studio();
    let ctx = support::ctx();
    a.attach(&ctx);
    run(&mut a, &ctx, vec![]);
    setup::plug::devices_changed(&mut a, devices(true));
    script(&mut a, &[Act::Refuses("no".into())], &[Check::Silent]);
    stop(&mut a, cantus_engine::DeviceState::Stalled);
    pass(&mut a, &ctx, 12);
    // The card's own steps: the cable out, then in.
    setup::plug::devices_changed(&mut a, devices(false));
    assert!(a.audio_setup.recover.recovery.is_none(), "nothing to try");
    assert!(has(&a, &Notice::Lost(demo::UMC.into())));
    let log = script(&mut a, &[Act::Plays], &[]);
    setup::plug::devices_changed(&mut a, devices(true));
    pass(&mut a, &ctx, 30);
    assert_eq!(log.borrow().len(), 1, "{:?}", log.borrow());
    assert!(a.audio_setup.recover.closed().is_none(), "it plays");
    assert_eq!(a.settings.audio.device.as_deref(), Some(demo::UMC_OUT));
}

/// The studio playing through the UMC's ASIO driver, with the audio setup never opened: no
/// scan, and `remembered` whether its profile is kept under its own name.
fn on_asio(remembered: bool) -> (CantusApp, tempfile::TempDir, egui::Context) {
    let (mut a, dir) = studio();
    let ctx = support::ctx();
    a.attach(&ctx);
    let asio = cantus_ui::settings::AudioSettings {
        driver: Some("ASIO".into()),
        device: Some(UMC_ASIO.into()),
        input_device: None,
        ..a.settings.audio.clone()
    };
    a.settings.audio = asio.clone();
    a.settings.audio_setup.profiles.clear();
    a.settings.audio_setup.last = None;
    if remembered {
        a.settings.audio_setup.remember(demo::UMC, &asio);
    }
    let live = a.audio_setup.demo.as_mut().unwrap();
    live.driver = "ASIO".into();
    live.device = UMC_ASIO.into();
    a.audio_setup.scan = None;
    run(&mut a, &ctx, vec![]);
    (a, dir, ctx)
}

const UMC_ASIO: &str = "UMC ASIO Driver";

/// The openings asked for through an ASIO driver.
fn asio_openings(log: &std::cell::RefCell<Vec<Asked>>) -> usize {
    log.borrow()
        .iter()
        .filter(|x| matches!(x, Asked::Open(s) if s.driver.as_deref() == Some("ASIO")))
        .count()
}

#[test]
fn an_asio_driver_waits_for_the_list_of_devices_and_opens_when_its_interface_is_there() {
    for remembered in [true, false] {
        let (mut a, _dir, ctx) = on_asio(remembered);
        let log = script(&mut a, &[Act::Plays], &[]);
        stop(&mut a, cantus_engine::DeviceState::Stalled);
        pass(&mut a, &ctx, 20);
        assert!(log.borrow().is_empty(), "nothing is opened on a guess");
        let r = a.audio_setup.recover.recovery.as_ref().unwrap();
        assert!(r.is_trying(), "and the card says it is at it");
        // The list arrives, with the interface in it.
        a.audio_setup.scan = Some(demo::scan(true));
        pass(&mut a, &ctx, 30);
        assert_eq!(asio_openings(&log), 1);
        assert!(a.audio_setup.recover.closed().is_none(), "it is back");
        assert_eq!(a.settings.audio.device.as_deref(), Some(UMC_ASIO));
        let kept = a.settings.audio_setup.recall(demo::UMC).unwrap();
        assert_eq!(kept.driver.as_deref(), Some("ASIO"), "by its own name");
    }
}

#[test]
fn an_asio_driver_whose_interface_was_unplugged_is_never_loaded() {
    for remembered in [true, false] {
        for watched in [true, false] {
            let what = format!("remembered {remembered}, watched {watched}");
            let (mut a, _dir, ctx) = on_asio(remembered);
            if watched {
                setup::plug::devices_changed(&mut a, devices(true));
            }
            let log = script(&mut a, &[Act::Plays], &[Check::Plays]);
            stop(&mut a, cantus_engine::DeviceState::RestartRequested);
            pass(&mut a, &ctx, 5);
            // The scan says it is gone; the watcher says so a moment later.
            a.audio_setup.scan = Some(demo::scan(false));
            pass(&mut a, &ctx, 5);
            setup::plug::devices_changed(&mut a, devices(false));
            pass(&mut a, &ctx, 300);
            assert_eq!(asio_openings(&log), 0, "{what}: {:?}", log.borrow());
            assert!(a.audio_setup.applied.is_empty(), "{what}");
            // It is waited for, like any interface that is unplugged, and not tried.
            assert!(a.audio_setup.recover.recovery.is_none(), "{what}");
            let name = if remembered || watched {
                demo::UMC
            } else {
                UMC_ASIO
            };
            assert_eq!(a.audio_setup.plug.lost.as_deref(), Some(name), "{what}");
            assert!(has(&a, &Notice::Lost(name.into())), "{what}");
            // Plugged in again: opened as it was, once the scan has found it too.
            setup::plug::devices_changed(&mut a, devices(true));
            pass(&mut a, &ctx, 5);
            assert_eq!(asio_openings(&log), 0, "{what}: on one list's word");
            a.audio_setup.scan = Some(demo::scan(true));
            pass(&mut a, &ctx, 30);
            assert_eq!(asio_openings(&log), 1, "{what}: {:?}", log.borrow());
            assert!(a.audio_setup.recover.closed().is_none(), "{what}");
            assert_eq!(a.settings.audio.device.as_deref(), Some(UMC_ASIO));
            assert_eq!(a.audio_setup.plug.lost, None, "{what}");
        }
    }
}

/// Review of round 50: by hand too. Its driver chosen in the popover or in Settings while its
/// interface is unplugged was loaded at once.
#[test]
fn an_asio_driver_chosen_by_hand_waits_for_its_interface() {
    let (mut a, _dir, ctx) = on_asio(true);
    let asio = a.settings.audio.clone();
    a.audio_setup.scan = Some(demo::scan(false));
    setup::plug::devices_changed(&mut a, devices(false));
    // With the computer's own audio playing, that goes on as it was.
    let speakers = cantus_ui::settings::AudioSettings {
        device: Some(demo::REALTEK_OUT.into()),
        ..Default::default()
    };
    a.settings.audio = speakers.clone();
    let live = a.audio_setup.demo.as_mut().unwrap();
    live.driver = "WASAPI".into();
    live.device = demo::REALTEK_OUT.into();
    setup::apply(&mut a, asio.clone());
    assert!(a.audio_setup.applied.is_empty(), "nothing was opened");
    assert_eq!(a.settings.audio, speakers);
    assert_eq!(a.audio_setup.plug.lost, None);
    // With nothing playing, the choice is kept, and opened when the interface is there.
    stop(&mut a, cantus_engine::DeviceState::Lost);
    let longer = cantus_ui::settings::AudioSettings {
        buffer_frames: Some(512),
        ..asio
    };
    setup::apply(&mut a, longer.clone());
    assert!(a.audio_setup.applied.is_empty());
    assert_eq!(a.settings.audio, longer);
    assert_eq!(a.audio_setup.plug.lost.as_deref(), Some(demo::UMC));
    run(&mut a, &ctx, vec![]);
    let log = script(&mut a, &[Act::Plays], &[]);
    setup::plug::devices_changed(&mut a, devices(true));
    a.audio_setup.scan = Some(demo::scan(true));
    pass(&mut a, &ctx, 30);
    assert_eq!(*log.borrow(), [Asked::Open(longer)]);
    assert_eq!(a.audio_setup.plug.lost, None);
}

/// And at start: the settings name an ASIO driver, and the interface is in a drawer.
#[test]
fn at_start_an_asio_driver_is_not_loaded_without_its_interface() {
    let (a, _dir, _ctx) = on_asio(true);
    let missing = |list: &DeviceList| setup::plug::missing_at_start(&a.settings, list);
    assert_eq!(missing(&devices(false)).as_deref(), Some(demo::UMC));
    assert_eq!(missing(&devices(true)), None);
    // One whose interface was never known is believed: a wrapper has none.
    let mut s = a.settings.clone();
    s.audio.device = Some("ASIO4ALL v2".into());
    assert_eq!(setup::plug::missing_at_start(&s, &devices(false)), None);
    s.audio.driver = None;
    assert_eq!(setup::plug::missing_at_start(&s, &devices(false)), None);
}

#[test]
fn with_no_list_of_devices_ever_the_asio_driver_is_not_loaded() {
    let (mut a, _dir, ctx) = on_asio(true);
    let log = script(&mut a, &[Act::Plays], &[Check::Plays]);
    stop(&mut a, cantus_engine::DeviceState::Stalled);
    pass(&mut a, &ctx, 110);
    assert!(a.audio_setup.recover.recovery.as_ref().unwrap().is_trying());
    pass(&mut a, &ctx, 300);
    assert!(a.audio_setup.recover.recovery.as_ref().unwrap().is_failed());
    setup::recover_run::try_again(&mut a);
    pass(&mut a, &ctx, 300);
    assert!(a.audio_setup.recover.recovery.as_ref().unwrap().is_failed());
    assert_eq!(asio_openings(&log), 0, "{:?}", log.borrow());
    assert!(a.audio_setup.applied.is_empty());
    // The list comes after all, with it there: it is opened.
    a.audio_setup.scan = Some(demo::scan(true));
    pass(&mut a, &ctx, 30);
    assert_eq!(asio_openings(&log), 1);
    assert!(a.audio_setup.recover.closed().is_none());
}

#[test]
fn a_wrapper_driver_has_nothing_to_be_plugged_in_and_is_opened_again() {
    // ASIO4ALL says what it is; another maker's is believed while nothing has left.
    for (driver, left, opens) in [
        ("ASIO4ALL v2", true, true),
        ("Generic Low Latency ASIO Driver", false, true),
        ("Generic Low Latency ASIO Driver", true, false),
    ] {
        let (mut a, _dir, ctx) = on_asio(false);
        a.settings.audio.device = Some(driver.into());
        a.audio_setup.demo.as_mut().unwrap().device = driver.into();
        setup::plug::devices_changed(&mut a, devices(true));
        if left {
            setup::plug::devices_changed(&mut a, devices(false));
        }
        let log = script(&mut a, &[Act::Plays], &[]);
        stop(&mut a, cantus_engine::DeviceState::RestartRequested);
        pass(&mut a, &ctx, 5);
        assert_eq!(asio_openings(&log), 0, "{driver}: not before the list");
        a.audio_setup.scan = Some(demo::scan(!left));
        pass(&mut a, &ctx, 30);
        assert_eq!(asio_openings(&log), usize::from(opens), "{driver}, {left}");
    }
}

#[test]
fn the_buffer_the_driver_dictates_is_shown() {
    let (mut a, _dir) = studio();
    let ctx = support::ctx();
    a.attach(&ctx);
    {
        let d = a.audio_setup.demo.as_mut().unwrap();
        d.driver = "ASIO".into();
        d.block = 512;
        d.asked_buffer = Some(128);
        d.rate_refused = Some(96_000);
    }
    let found = problems::diagnose(&setup::live(&mut a, false), None, None, 0);
    let dictated = found
        .iter()
        .find(|(p, _)| matches!(p, problems::Problem::Dictated { .. }))
        .expect("the buffer the driver runs is said");
    assert_eq!(
        dictated.0,
        problems::Problem::Dictated {
            asked: 128,
            runs: 512
        }
    );
    assert!(dictated.0.text().contains("512") && dictated.0.text().contains("128"));
    assert!(!dictated.0.is_silent());
    assert_eq!(dictated.1, vec![problems::Fix::RaiseBuffer(512)]);
    assert!(found.iter().any(|(p, _)| *p
        == problems::Problem::RateRefused {
            asked: 96_000,
            runs: 48_000
        }));
    // The chip prints what runs.
    run(&mut a, &ctx, vec![]);
}

#[test]
fn a_deliberate_reopen_does_not_trigger_the_lost_watcher() {
    let (mut a, _dir) = studio();
    let ctx = support::ctx();
    a.attach(&ctx);
    let gone = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let g = gone.clone();
    a.audio_setup.plug.watch_with(DeviceWatch::with_source(
        std::time::Duration::from_millis(5),
        move || devices(!g.load(std::sync::atomic::Ordering::Relaxed)),
    ));
    let frames = |a: &mut CantusApp, n: usize| {
        for _ in 0..n {
            run(a, &ctx, vec![]);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    };
    for _ in 0..400 {
        frames(&mut a, 1);
        if a.audio_setup.plug.last.is_some() {
            break;
        }
    }
    assert!(
        a.audio_setup.plug.last.is_some(),
        "the watcher's first list"
    );
    // Reopened on purpose; while the driver closes and opens, the UMC's endpoints vanish
    // for a moment, then come back.
    let audio = a.settings.audio.clone();
    setup::apply(&mut a, audio);
    gone.store(true, std::sync::atomic::Ordering::Relaxed);
    frames(&mut a, 40);
    assert_eq!(a.audio_setup.plug.lost, None, "a reopen is not an unplug");
    gone.store(false, std::sync::atomic::Ordering::Relaxed);
    frames(&mut a, 40);
    // The quiet moment passes: the latest list (the UMC is there) changes nothing.
    a.audio_setup.reopened = Some(std::time::Instant::now() - setup::REOPEN_QUIET);
    frames(&mut a, 10);
    assert_eq!(a.audio_setup.plug.lost, None);
    assert!(!a
        .audio_setup
        .notices
        .iter()
        .any(|(n, _)| matches!(n, Notice::Lost(_))));
    // A real unplug afterwards is still noticed.
    gone.store(true, std::sync::atomic::Ordering::Relaxed);
    for _ in 0..400 {
        frames(&mut a, 1);
        if a.audio_setup.plug.lost.is_some() {
            break;
        }
    }
    assert_eq!(a.audio_setup.plug.lost.as_deref(), Some(demo::UMC));
}

/// Windows may list an interface's output a moment before its input: it is opened again once
/// both are there, instead of playing without its microphones until somebody notices.
#[test]
fn an_input_that_comes_late_is_opened_too() {
    let (mut a, _dir) = studio();
    let ctx = support::ctx();
    a.attach(&ctx);
    let log = script(&mut a, &[Act::Plays], &[]);
    a.audio_setup.demo.as_mut().unwrap().input_error = Some("it is not there".into());
    let mut half = devices(true);
    half.inputs.retain(|i| i != demo::UMC_IN);
    setup::plug::devices_changed(&mut a, half);
    pass(&mut a, &ctx, 2);
    assert!(log.borrow().is_empty(), "nothing new to open");
    setup::plug::devices_changed(&mut a, devices(true));
    pass(&mut a, &ctx, 30);
    let log = log.borrow();
    let [Asked::Open(o)] = log.as_slice() else {
        panic!("{log:?}")
    };
    assert_eq!(o.input_device.as_deref(), Some(demo::UMC_IN));
}

/// The same with nothing chosen: the system's default, as most people leave it and as the owner
/// had it (2027-01-01).
#[test]
fn the_default_input_that_comes_late_is_opened_too() {
    let (mut a, _dir) = studio();
    let ctx = support::ctx();
    a.attach(&ctx);
    a.settings.audio.device = None;
    a.settings.audio.input_device = None;
    let log = script(&mut a, &[Act::Plays], &[]);
    a.audio_setup.demo.as_mut().unwrap().input_error = Some("it is not there".into());
    let mut half = devices(true);
    half.inputs.retain(|i| i != demo::UMC_IN);
    setup::plug::devices_changed(&mut a, half);
    pass(&mut a, &ctx, 2);
    assert!(log.borrow().is_empty(), "nothing new to open");
    setup::plug::devices_changed(&mut a, devices(true));
    pass(&mut a, &ctx, 30);
    assert!(
        matches!(log.borrow().as_slice(), [Asked::Open(_)]),
        "{:?}",
        log.borrow()
    );
}

/// *Restart audio* with nothing open was one attempt: the owner pressed it while the system
/// still held the interface back, and nothing came of it.
#[test]
fn restart_audio_with_nothing_open_goes_on_until_it_answers() {
    let (mut a, _dir) = studio();
    let ctx = support::ctx();
    a.attach(&ctx);
    setup::plug::devices_changed(&mut a, devices(true));
    a.audio_setup.demo.as_mut().unwrap().live = false;
    let no = || Act::Refuses("error 0x80010106".into());
    let held = Check::Refused("error 0x80010106".into());
    let acts = [no(), no(), no(), Act::Plays];
    let log = script(&mut a, &acts, &[held, Check::Plays]);
    setup::fix(&mut a, &problems::Fix::RestartAudio);
    for _ in 0..40 {
        pass(&mut a, &ctx, 10);
        if a.audio_setup.recover.closed().is_none() {
            break;
        }
    }
    assert!(
        a.audio_setup.demo.as_ref().unwrap().live,
        "{:?}",
        log.borrow()
    );
    assert_eq!(a.settings.audio.device.as_deref(), Some(demo::UMC_OUT));
    assert_eq!(a.settings.audio.buffer_frames, Some(128), "as it was");
}
