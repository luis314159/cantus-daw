//! What a recovery says: only what was seen, only what applies, and nothing of the user.

use super::*;
use crate::audio_setup::demo;
use crate::audio_setup::recover::{Do, Facts, Heard};
use std::time::{Duration, Instant};

fn facts(key: &str) -> Facts {
    let out = format!("Speakers ({key})");
    Facts {
        key: key.into(),
        opened: AudioSettings {
            device: Some(out.clone()),
            input_device: Some(format!("Line ({key})")),
            sample_rate: Some(48_000),
            buffer_frames: Some(128),
            ..Default::default()
        },
        device: out,
        input: Some(format!("Line ({key})")),
        driver: "WASAPI".into(),
        ran_buffer: 480,
        ran_rate: 48_000,
        own_rate: Some(48_000),
        plugged: Plugged::Yes,
        ..Default::default()
    }
}

/// A recovery where every way was refused with `error` and the system said `check`.
fn failed(key: &str, error: &str, check: Check) -> Recovery {
    let now = Instant::now();
    let mut r = Recovery::new(facts(key), Why::Stopped, &[], now);
    let mut heard = Heard::Nothing;
    for _ in 0..40 {
        match r.step(now, std::mem::replace(&mut heard, Heard::Nothing)) {
            Some(Do::Open(_)) => heard = Heard::Refused(error.into()),
            Some(Do::Check) => heard = Heard::Checked(check.clone()),
            _ => {}
        }
        if r.is_failed() {
            return r;
        }
    }
    panic!("{:?}", r.phase)
}

fn words(r: &Recovery, scan: Option<&Scan>) -> String {
    let mut s = format!("{}\n{}\n", title(r), body(r));
    for x in steps(r, scan) {
        s.push_str(&format!("{}: {}\n", x.what, x.how));
    }
    s
}

#[test]
fn windows_is_only_quoted_when_it_was_asked_and_heard_nothing() {
    crate::i18n::default_thread_locale(crate::i18n::Locale::En);
    let layer = system_layer();
    let says = format!("{layer} gets no sound from");
    let name = "UMC404HD 192k";
    assert!(title(&failed(name, "no", Check::Silent)).contains(&says));
    for c in [Check::Plays, Check::NotDone, Check::Refused("no".into())] {
        let r = failed(name, "no", c.clone());
        assert!(!words(&r, None).contains(&says), "{c:?}");
        assert!(title(&r).contains(name), "{c:?}");
    }
    // Not asked: the system is not named at all.
    assert!(!words(&failed(name, "no", Check::NotDone), None).contains(&layer));
}

#[test]
fn the_steps_are_the_ones_that_apply() {
    crate::i18n::default_thread_locale(crate::i18n::Locale::En);
    let has = |r: &Recovery, scan: Option<&Scan>, w: &str| words(r, scan).contains(w);
    let umc = failed("UMC204HD 192k", "no", Check::Silent);
    assert!(has(&umc, None, "USB cable") && has(&umc, None, "Switch the interface off"));
    // The system plays through it: the cable is not to blame.
    let plays = failed("UMC204HD 192k", "no", Check::Plays);
    assert!(!has(&plays, None, "USB cable"));
    // The computer's own audio has no cable and no switch.
    let own = failed("Realtek(R) Audio", "no", Check::Silent);
    assert!(!has(&own, None, "USB") && !has(&own, None, "interface off"));
    assert!(has(&own, None, "Restart the computer"));
    // Another program holds it: that comes first.
    let held = failed(
        "UMC204HD 192k",
        cantus_engine::devices::BUSY_TAG,
        Check::Refused("x".into()),
    );
    assert_eq!(
        steps(&held, None)[0].what,
        "Close the program that is using it"
    );
    // ASIO only where its own driver is installed, on Windows.
    let scan = demo::scan(true);
    assert_eq!(has(&umc, Some(&scan), "UMC ASIO Driver"), cfg!(windows));
    for none in [
        Scan {
            asio: Vec::new(),
            ..Scan::of(
                scan.drivers.clone(),
                scan.outputs.clone(),
                scan.inputs.clone(),
                Vec::new(),
            )
        },
        Scan::default(),
    ] {
        assert!(!has(&umc, Some(&none), "ASIO"));
    }
    assert_eq!(has(&umc, None, "Behringer’s page"), cfg!(windows));
}

#[test]
fn every_word_is_in_both_languages() {
    for loc in crate::i18n::Locale::ALL {
        crate::i18n::default_thread_locale(loc);
        for key in [
            "UMC204HD 192k",
            "Realtek(R) Audio",
            "WH-1000XM4",
            "LG (NVIDIA)",
            "VB-Cable",
        ] {
            for c in [
                Check::Silent,
                Check::Plays,
                Check::NotDone,
                Check::Refused("device busy".into()),
            ] {
                let w = words(&failed(key, "no", c), Some(&demo::scan(true)));
                assert!(!w.contains("audio_recover.") && !w.contains('{'), "{w}");
            }
        }
    }
    crate::i18n::default_thread_locale(crate::i18n::Locale::En);
}

#[test]
fn the_report_has_the_equipment_and_the_errors() {
    let r = failed("UMC204HD 192k", "0x88890004", Check::Silent);
    let s = report(&r, Some(&demo::scan(true)), &Private::default());
    for w in [
        "UMC204HD 192k",
        "WASAPI",
        "48000 Hz",
        "512 frames",
        "0x88890004",
        "UMC ASIO Driver",
        "it opened and never called back",
        crate::app::APP_VERSION,
    ] {
        assert!(s.contains(w), "{w} is missing:\n{s}");
    }
    assert_eq!(s.matches("it did not open").count(), r.tried.len());
}

#[test]
fn the_report_holds_no_name_and_no_folder() {
    let error = "cannot open C:\\Users\\ana.ruiz\\Music\\My song.cantus for ANA.RUIZ, see \
                 /home/ana.ruiz/takes/voice 3.wav";
    let mut r = failed("Ana's AirPods", error, Check::Refused(error.into()));
    r.facts.device = "Ana's studio (Ana's AirPods)".into();
    r.tried[0].outcome = Outcome::Refused("Ana's studio (Ana's AirPods) is not there".into());
    let private = Private {
        instead: vec![
            ("Ana's studio (Ana's AirPods)".into(), "(device)".into()),
            ("Ana's AirPods".into(), "(device)".into()),
            ("ana.ruiz".into(), "(a user)".into()),
        ],
    };
    let s = report(&r, None, &private);
    let low = s.to_lowercase();
    for w in [
        "ana", "ruiz", "my song", ".cantus", "voice 3", "users", "home/",
    ] {
        assert!(!low.contains(w), "{w} is in it:\n{s}");
    }
    // This machine's own: whoever runs the test, and the names given to jacks.
    let p = Private::of(&r);
    let said = p.clean(&format!(
        "{} · {} · {}",
        r.facts.device,
        r.facts.key,
        std::env::var("USERNAME")
            .or_else(|_| std::env::var("USER"))
            .unwrap_or_default()
    ));
    assert!(!said.contains("Ana"), "{said}");
    for u in ["USERNAME", "USER"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
    {
        if u.chars().count() > 2 {
            assert!(!said.contains(&u), "the account's name is in it");
        }
    }
}

#[test]
fn a_path_is_cut_and_the_rest_stays() {
    for (a, b) in [
        ("error 5 at D:\\x y\\z.wav", "error 5 at (a folder)"),
        ("\"C:/a b/c\" is gone", "\"(a folder)\" is gone"),
        ("\\\\nas\\share\\x", "(a folder)"),
        ("in /home/x/y", "in (a folder)"),
        ("48 kHz / 128 frames", "48 kHz / 128 frames"),
        ("I/O error: 0x8889", "I/O error: 0x8889"),
        ("input/output", "input/output"),
    ] {
        assert_eq!(without_paths(a), b);
    }
}

#[test]
fn a_failure_says_how_far_it_got() {
    crate::i18n::default_thread_locale(crate::i18n::Locale::En);
    let t0 = Instant::now();
    let mut r = Recovery::new(facts("UMC404HD 192k"), Why::Stopped, &[], t0);
    assert_eq!(body(&r), "Opening it again (1 of 2)");
    r.step(t0, Heard::Nothing);
    r.step(t0 + Duration::from_secs(1), Heard::Refused("no".into()));
    assert_eq!(
        body(&r),
        "Trying another way to open it: buffer of 512 (2 of 2)"
    );
    assert_eq!(title(&r), "UMC404HD 192k stopped responding");
    r.take_saved = true;
    assert!(song(&r).contains("take is saved"));
}

/// Plugged in again and refused while its system sets it up: said as what it is, with no
/// count of one way out of one.
#[test]
fn one_plugged_in_again_is_not_ready_yet() {
    let now = Instant::now();
    let mut r = Recovery::new(facts("UMC404HD 192k"), Why::Returned, &[], now);
    assert_eq!(title(&r), "UMC404HD 192k is connected again");
    r.step(now, Heard::Nothing);
    assert_eq!(body(&r), "Opening it again");
    r.step(now, Heard::Refused("no".into()));
    r.step(now, Heard::Nothing);
    r.step(now, Heard::Checked(Check::Refused("no".into())));
    assert_eq!(title(&r), "UMC404HD 192k is connected, but not ready yet");
    assert!(body(&r).contains("It can take a minute"));
    assert!(report(&r, None, &Private::default()).contains("it was plugged in again"));
}
