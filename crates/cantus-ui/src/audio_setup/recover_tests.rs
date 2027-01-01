//! The recovery's order and its patience, with made-up devices and a made-up clock.

use super::*;

const UMC: &str = "Speakers (UMC404HD 192k)";

fn facts() -> Facts {
    Facts {
        key: "UMC404HD 192k".into(),
        opened: AudioSettings {
            device: Some(UMC.into()),
            input_device: Some("Line (UMC404HD 192k)".into()),
            sample_rate: Some(44_100),
            buffer_frames: Some(128),
            ..Default::default()
        },
        device: UMC.into(),
        input: Some("Line (UMC404HD 192k)".into()),
        driver: "WASAPI".into(),
        ran_buffer: 480,
        ran_rate: 44_100,
        own_rate: Some(48_000),
        buffers: None,
        other: Some(asio()),
        plugged: Plugged::Yes,
        follow: false,
    }
}

fn asio() -> AudioSettings {
    AudioSettings {
        driver: Some("ASIO".into()),
        device: Some("UMC ASIO Driver".into()),
        buffer_frames: Some(128),
        sample_rate: Some(44_100),
        ..Default::default()
    }
}

fn names(f: &Facts, tried: &[Opening]) -> Vec<Way> {
    ways(f, tried).into_iter().map(|w| w.way).collect()
}

#[test]
fn the_ways_go_from_the_same_again_to_the_other_driver() {
    assert_eq!(
        names(&facts(), &[]),
        [
            Way::Again,
            Way::Buffer(512),
            Way::Rate(48_000),
            Way::Driver("ASIO".into())
        ]
    );
    // Each changes one thing only, and names the device that ran.
    let w = ways(&facts(), &[]);
    assert_eq!(w[1].keep.sample_rate, Some(44_100));
    assert_eq!(w[2].keep.buffer_frames, Some(128));
    assert!(w[..3].iter().all(|w| w.open.device.as_deref() == Some(UMC)));
}

#[test]
fn the_longer_buffer_is_512_or_the_next_one_up_within_what_it_takes() {
    assert_eq!(longer_buffer(64, None), Some(512));
    assert_eq!(longer_buffer(512, None), Some(1024));
    assert_eq!(longer_buffer(700, None), Some(1024));
    assert_eq!(longer_buffer(2048, None), Some(4096));
    assert_eq!(longer_buffer(4096, None), None, "the longest there is");
    assert_eq!(longer_buffer(128, Some((64, 256))), None, "it takes none");
    assert_eq!(longer_buffer(128, Some((600, 4096))), Some(1024));
    // A driver that dictates its buffer has no such way.
    let f = Facts {
        buffers: Some((128, 128)),
        ..facts()
    };
    assert!(!names(&f, &[]).iter().any(|w| matches!(w, Way::Buffer(_))));
}

#[test]
fn a_rate_that_is_already_its_own_is_not_a_way() {
    let mut f = facts();
    f.opened.sample_rate = Some(48_000);
    assert!(!names(&f, &[]).contains(&Way::Rate(48_000)));
    f.opened.sample_rate = None;
    assert!(
        !names(&f, &[]).contains(&Way::Rate(48_000)),
        "left to the device"
    );
}

#[test]
fn the_default_device_is_opened_by_its_name_and_kept_as_the_default() {
    let mut f = facts();
    f.opened.device = None;
    f.opened.input_device = None;
    for w in ways(&f, &[]).iter().filter(|w| w.open.driver.is_none()) {
        assert_eq!(
            w.open.device.as_deref(),
            Some(UMC),
            "never another interface"
        );
        assert_eq!(w.open.input_device.as_deref(), Some("Line (UMC404HD 192k)"));
        assert_eq!(w.keep.device, None, "the choice stays the user's");
    }
    // No input stays no input.
    f.opened.input_device = Some(String::new());
    f.input = None;
    assert_eq!(ways(&f, &[])[0].open.input_device.as_deref(), Some(""));
}

#[test]
fn asio_is_never_loaded_for_an_interface_that_is_not_plugged_in() {
    for plugged in [Plugged::No, Plugged::Bare, Plugged::Unknown] {
        let f = Facts { plugged, ..facts() };
        assert!(
            !names(&f, &[]).contains(&Way::Driver("ASIO".into())),
            "{plugged:?}"
        );
    }
    // Already on ASIO: the driver that was running may be opened again when there is no
    // telling, never when the interface is known to be gone.
    let on_asio = |plugged| Facts {
        opened: asio(),
        driver: "ASIO".into(),
        device: "UMC ASIO Driver".into(),
        other: Some(facts().opened),
        plugged,
        ..facts()
    };
    for p in [Plugged::No, Plugged::Unknown] {
        let w = names(&on_asio(p), &[]);
        assert_eq!(w, [Way::Driver("WASAPI".into())], "only Windows' own");
    }
    let w = names(&on_asio(Plugged::Bare), &[]);
    assert_eq!(w[0], Way::Again);
    assert_eq!(w.last(), Some(&Way::Driver("WASAPI".into())));
    let w = ways(&on_asio(Plugged::Yes), &[]);
    assert_eq!(w.last().unwrap().open.device.as_deref(), Some(UMC));
}

#[test]
fn no_way_is_ever_tried_twice() {
    let f = facts();
    let all = ways(&f, &[]);
    let tried: Vec<Opening> = all.iter().map(|w| f.opening(&w.open)).collect();
    assert!(ways(&f, &tried).is_empty());
    for (i, a) in tried.iter().enumerate() {
        assert!(!tried[i + 1..].contains(a), "{a:?} twice");
    }
    // It came back with 512 and stopped again: the list goes on, it does not start over.
    let f = Facts {
        opened: all[1].keep.clone(),
        ran_buffer: 512,
        ..facts()
    };
    let tried: Vec<Opening> = all[..2].iter().map(|w| f.opening(&w.open)).collect();
    assert_eq!(
        names(&f, &tried),
        [
            Way::Buffer(1024),
            Way::Rate(48_000),
            Way::Driver("ASIO".into())
        ]
    );
}

/// A device stood in for: what it does once opened.
#[derive(Clone, Copy)]
enum Dev {
    /// Calls back for ever, every 10 ms.
    Good,
    /// Opens, never calls back.
    Mute,
    /// Calls back for this many ms, then stops.
    For(u64),
    /// Calls back for 300 ms of every second.
    Stutters,
    Refuses,
    Hangs,
}

impl Dev {
    fn count(self, ms: u64) -> u64 {
        match self {
            Dev::Good => ms / 10,
            Dev::Mute | Dev::Refuses | Dev::Hangs => 0,
            Dev::For(n) => ms.min(n) / 10,
            Dev::Stutters => ms / 1000 * 30 + (ms % 1000).min(300) / 10,
        }
    }
}

/// Run `r` with one device per way, stepping every 20 ms, until it stops trying; what it
/// opened and how long it took.
fn run(r: &mut Recovery, t0: Instant, devs: &[Dev], check: Check) -> (Vec<usize>, Duration) {
    let mut opened = Vec::new();
    let mut open: Option<(Dev, Instant)> = None;
    let mut heard = Heard::Nothing;
    for n in 0..20_000u64 {
        let now = t0 + Duration::from_millis(20 * n);
        if let Some((d, at)) = open {
            let ms = (now - at).as_millis() as u64;
            let output = d.count(ms);
            // As the engine classifies it: 4 s to start, 1 s of silence once running.
            let quiet = (0..ms / 20)
                .map(|k| ms - 20 * k)
                .find(|m| d.count(*m) != output)
                .map_or(ms, |m| ms - m);
            let state = if (output == 0 && ms >= 4000) || (output > 0 && quiet > 1000) {
                DeviceState::Stalled
            } else if output == 0 {
                DeviceState::Starting
            } else {
                DeviceState::Running
            };
            heard = Heard::Seen(Seen {
                state,
                output,
                input: None,
            });
        }
        match r.step(now, std::mem::replace(&mut heard, Heard::Nothing)) {
            Some(Do::Open(i)) => {
                opened.push(i);
                open = None;
                match devs[i] {
                    Dev::Refuses => heard = Heard::Refused("no".into()),
                    Dev::Hangs => {}
                    d => {
                        heard = Heard::Opened;
                        // Opened: what it shows comes after it said so.
                        let first = r.step(now, std::mem::replace(&mut heard, Heard::Nothing));
                        assert_eq!(first, None);
                        open = Some((d, now));
                    }
                }
            }
            Some(Do::Check) => {
                open = None;
                heard = Heard::Checked(check.clone());
            }
            Some(Do::Keep(_)) => return (opened, now - t0),
            Some(Do::StartOver) => panic!("nobody answered"),
            None => {}
        }
        if !r.is_trying() {
            return (opened, now - t0);
        }
    }
    panic!("it never ended: {:?}", r.phase)
}

#[test]
fn a_way_works_only_after_two_steady_seconds() {
    let t0 = Instant::now();
    let mut r = Recovery::new(facts(), Why::Stopped, &[], t0);
    // The first opens and is mute; the second calls back.
    let (opened, took) = run(&mut r, t0, &[Dev::Mute, Dev::Good], Check::Silent);
    assert_eq!(opened, [0, 1]);
    assert!(matches!(r.phase, Phase::Back { i: 1, .. }));
    assert!(took >= Duration::from_secs(6), "4 s of grace and 2 steady");
    assert_eq!(r.tried[0].outcome, Outcome::Silent);
    assert_eq!(r.tried[1].outcome, Outcome::Worked);
    assert!(!r.is_closed());
}

#[test]
fn opening_calling_back_a_little_or_stuttering_is_not_working() {
    let t0 = Instant::now();
    let mut r = Recovery::new(facts(), Why::Stopped, &[], t0);
    let devs = [Dev::For(1500), Dev::Stutters, Dev::Refuses, Dev::Hangs];
    let (opened, took) = run(&mut r, t0, &devs, Check::Silent);
    assert_eq!(opened, [0, 1, 2, 3], "each once, in order");
    let o: Vec<_> = r.tried.iter().map(|t| t.outcome.clone()).collect();
    assert_eq!(
        o,
        [
            Outcome::Unsteady,
            Outcome::Unsteady,
            Outcome::Refused("no".into()),
            Outcome::NeverOpened
        ]
    );
    assert!(matches!(
        r.phase,
        Phase::Failed {
            check: Check::Silent,
            ..
        }
    ));
    assert!(took < Duration::from_secs(40), "{took:?}");
}

#[test]
fn an_input_that_is_silent_is_a_device_that_does_not_work() {
    let t0 = Instant::now();
    let mut r = Recovery::new(facts(), Why::Stopped, &[], t0);
    assert_eq!(r.step(t0, Heard::Nothing), Some(Do::Open(0)));
    r.step(t0, Heard::Opened);
    for n in 1..200 {
        let seen = Seen {
            state: DeviceState::Running,
            output: n,
            input: Some(0),
        };
        let d = r.step(t0 + Duration::from_millis(20 * n), Heard::Seen(seen));
        assert_eq!(d, None, "at {} ms", 20 * n);
    }
}

#[test]
fn it_listens_less_and_less_often_and_starts_over_when_it_answers() {
    let t0 = Instant::now();
    let mut r = Recovery::new(facts(), Why::Stopped, &[], t0);
    let (_, took) = run(&mut r, t0, &[Dev::Refuses; 4], Check::Silent);
    assert!(r.is_listening());
    let mut now = t0 + took;
    let mut asked = Vec::new();
    let mut last = now;
    while asked.len() < 6 {
        now += Duration::from_millis(500);
        if r.step(now, Heard::Nothing) == Some(Do::Check) {
            asked.push((now - last).as_secs());
            last = now;
            assert_eq!(r.step(now, Heard::Checked(Check::Silent)), None);
        }
        assert!(
            matches!(r.phase, Phase::Failed { .. }),
            "asking opens nothing of Cantus's"
        );
    }
    assert_eq!(asked, [15, 30, 60, 120, 120, 120]);
    // A cable moved: it is asked at once; and this time it plays.
    r.listen_now(now);
    assert_eq!(r.step(now, Heard::Nothing), Some(Do::Check));
    assert_eq!(
        r.step(now, Heard::Checked(Check::Plays)),
        Some(Do::StartOver)
    );
}

#[test]
fn one_that_plays_for_the_system_is_not_tried_for_ever() {
    let t0 = Instant::now();
    let mut r = Recovery::new(facts(), Why::Stopped, &[], t0);
    let (_, took) = run(&mut r, t0, &[Dev::Refuses; 4], Check::Plays);
    assert!(!r.is_listening(), "so the card does not promise it");
    for s in 0..600 {
        let now = t0 + took + Duration::from_secs(s);
        assert_eq!(r.step(now, Heard::Nothing), None);
    }
    r.listen_now(t0 + took + Duration::from_secs(600));
    assert!(r.is_listening(), "a change of devices is worth a look");
}

#[test]
fn the_system_is_only_quoted_when_it_was_asked() {
    // An ASIO driver with no device of the system's: nothing to ask.
    let f = Facts {
        opened: asio(),
        driver: "ASIO".into(),
        device: "UMC ASIO Driver".into(),
        other: None,
        plugged: Plugged::Bare,
        ..facts()
    };
    let t0 = Instant::now();
    let mut r = Recovery::new(f, Why::Stopped, &[], t0);
    let n = r.ways.len();
    run(&mut r, t0, &vec![Dev::Refuses; n], Check::Silent);
    assert!(matches!(
        r.phase,
        Phase::Failed {
            check: Check::NotDone,
            next: None,
            ..
        }
    ));
    assert!(!r.is_listening());
}

#[test]
fn on_asio_nothing_is_opened_until_it_is_known_to_be_there() {
    let on_asio = |plugged| Facts {
        opened: asio(),
        driver: "ASIO".into(),
        device: "UMC ASIO Driver".into(),
        other: None,
        plugged,
        ..facts()
    };
    let t0 = Instant::now();
    let mut r = Recovery::new(on_asio(Plugged::Unknown), Why::Stopped, &[], t0);
    assert!(r.is_trying() && r.ways.is_empty());
    assert_eq!(r.step(t0 + OPENING, Heard::Nothing), None);
    assert!(matches!(r.phase, Phase::Finding { .. }));
    // Found: from here on, like any other.
    let mut there = r.clone();
    there.found(on_asio(Plugged::Yes), t0 + OPENING);
    assert_eq!(
        there.step(t0 + OPENING, Heard::Nothing),
        Some(Do::Open(0)),
        "as it was"
    );
    // Never told: its driver is not loaded on a guess, and the system cannot be asked.
    for s in 0..60 {
        let now = t0 + OPENING + Duration::from_millis(100 + 500 * s);
        assert_eq!(r.step(now, Heard::Nothing), None);
    }
    assert!(r.is_failed() && r.tried.is_empty());
}

#[test]
fn stopped_by_the_user_it_does_nothing_more() {
    let t0 = Instant::now();
    let mut r = Recovery::new(facts(), Why::Stopped, &[], t0);
    assert_eq!(r.step(t0, Heard::Nothing), Some(Do::Open(0)));
    r.cancel(t0);
    assert!(r.hidden && !r.is_listening() && r.is_closed());
    r.listen_now(t0);
    for s in 0..300 {
        assert_eq!(
            r.step(t0 + Duration::from_secs(s), Heard::Nothing),
            None,
            "{s} s"
        );
    }
}

#[test]
fn the_other_driver_found_late_is_one_more_way() {
    let t0 = Instant::now();
    let f = Facts {
        other: None,
        ..facts()
    };
    let mut r = Recovery::new(f, Why::Stopped, &[], t0);
    assert_eq!(r.ways.len(), 3);
    r.add_other(asio());
    r.add_other(asio());
    assert_eq!(r.ways.len(), 4);
    assert_eq!(r.ways[3].way, Way::Driver("ASIO".into()));
    let (opened, _) = run(&mut r, t0, &[Dev::Refuses; 4], Check::Silent);
    assert_eq!(opened, [0, 1, 2, 3]);
}

/// The system's default may be another device when a driver asks to be restarted: the settings
/// are opened as they are, and the other driver is the old one's.
#[test]
fn a_restart_asked_for_follows_the_systems_default() {
    let mut f = facts();
    f.follow = true;
    assert_eq!(
        ways(&f, &[])[0].open.device.as_deref(),
        Some(UMC),
        "one named in the settings is that one"
    );
    f.opened.device = None;
    f.opened.input_device = None;
    let w = ways(&f, &[]);
    assert_eq!(w[0].open, f.opened);
    assert!(w.iter().all(|w| w.open.device.is_none()), "{w:?}");
    assert!(!w.iter().any(|w| matches!(w.way, Way::Driver(_))));
    // An input left to the system follows too, beside an output that is named.
    f.opened.device = Some(UMC.into());
    let w = ways(&f, &[]);
    assert_eq!(w[0].open.device.as_deref(), Some(UMC));
    assert_eq!(w[0].open.input_device, None);
}

/// The system's word on a driver that hung, minutes late.
#[test]
fn an_answer_that_comes_late_still_counts() {
    let t0 = Instant::now();
    let mut r = Recovery::new(facts(), Why::Stopped, &[], t0);
    let (_, took) = run(&mut r, t0, &[Dev::Refuses; 4], Check::Silent);
    let now = t0 + took + Duration::from_secs(3);
    assert_eq!(r.step(now, Heard::Checked(Check::Silent)), None);
    assert_eq!(
        r.step(now, Heard::Checked(Check::Plays)),
        Some(Do::StartOver)
    );
    r.cancel(now);
    assert_eq!(r.step(now, Heard::Checked(Check::Plays)), None);
}

/// The owner's interface, plugged in again, was refused for up to 49 s and then played: it is
/// opened only as it was, asked again soon, and opened when it answers.
#[test]
fn one_plugged_in_again_is_opened_as_it_was_and_asked_again_soon() {
    let t0 = Instant::now();
    let mut r = Recovery::new(facts(), Why::Returned, &[], t0);
    assert_eq!(r.ways.len(), 1, "no longer buffer, no other rate or driver");
    assert_eq!(r.ways[0].way, Way::Again);
    r.add_other(asio());
    assert_eq!(r.ways.len(), 1);
    let refused = Check::Refused("0x80010106".into());
    let (opened, _) = run(&mut r, t0, &[Dev::Refuses], refused.clone());
    assert_eq!(opened, [0]);
    // Asked after 2 s, 4 s and 8 s.
    let t1 = r.wakes_at().unwrap() - LISTEN_RETURNED;
    for (at, answer) in [(2, &refused), (6, &refused), (14, &Check::Plays)] {
        let at = t1 + Duration::from_secs(at);
        assert_eq!(r.step(at - Duration::from_millis(1), Heard::Nothing), None);
        assert_eq!(r.step(at, Heard::Nothing), Some(Do::Check));
        let next = r.step(at, Heard::Checked(answer.clone()));
        assert_eq!(next, (*answer == Check::Plays).then_some(Do::StartOver));
    }
}

#[test]
fn one_plugged_in_again_that_plays_for_the_system_by_now_is_opened_at_once() {
    let t0 = Instant::now();
    let mut r = Recovery::new(facts(), Why::Returned, &[], t0);
    assert_eq!(r.step(t0, Heard::Nothing), Some(Do::Open(0)));
    assert_eq!(r.step(t0, Heard::Refused("no".into())), None);
    assert_eq!(r.step(t0, Heard::Nothing), Some(Do::Check));
    assert_eq!(
        r.step(t0, Heard::Checked(Check::Plays)),
        Some(Do::StartOver)
    );
}
