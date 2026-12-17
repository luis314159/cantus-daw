//! Who opens the machine's devices, with a thread that answers when the test says so.

use super::*;

/// An opener whose thread is the test: what it is asked, and how it answers.
fn opener() -> (DeviceOpener, mpsc::Receiver<Job>, mpsc::Sender<Done>) {
    let (tx, jobs) = mpsc::channel();
    let (answers, rx) = mpsc::channel();
    let o = DeviceOpener {
        thread: Some((tx, rx)),
        ..Default::default()
    };
    (o, jobs, answers)
}

/// A dead driver that never answers: it is asked again every two minutes for as long as the
/// program is open, and that must not leave a thread behind each time.
#[test]
fn a_driver_that_hangs_is_not_asked_on_one_more_thread_every_time() {
    let (mut o, jobs, answers) = opener();
    let a = AudioSettings {
        device: Some("X".into()),
        ..Default::default()
    };
    o.open(None, &a, "X");
    assert!(matches!(jobs.recv(), Ok(Job::Open(_))));
    for _ in 0..50 {
        o.check(None, "X");
        assert!(o.poll().is_none());
        assert!(jobs.try_recv().is_err(), "nothing more is asked of it");
    }
    // It answers at last, of a way given up long ago: only now is it asked, once.
    answers.send(Done::Refused("late".into())).unwrap();
    assert!(o.poll().is_none(), "not an answer to what is asked now");
    assert!(matches!(jobs.recv(), Ok(Job::Check(d)) if d == "X"));
    answers.send(Done::Checked(Plain::Calls(40))).unwrap();
    assert!(matches!(o.poll(), Some(Answer::Checked(Check::Plays))));
    assert!(jobs.try_recv().is_err());

    // The same question asked again while it hangs: its one answer is the answer.
    o.check(None, "X");
    o.check(None, "X");
    assert!(matches!(jobs.recv(), Ok(Job::Check(_))));
    answers.send(Done::Checked(Plain::Silent)).unwrap();
    assert!(matches!(o.poll(), Some(Answer::Checked(Check::Silent))));
    assert!(jobs.try_recv().is_err(), "not asked twice");
    // *Try again* gives that thread up.
    o.check(None, "X");
    assert!(jobs.recv().is_ok());
    o.abandon(None);
    assert!(jobs.recv().is_err(), "its work is over");
}

/// An ASIO driver belongs to the thread that loaded it, and that is never the one that opens
/// Windows' devices: not even a wrapper, which has no interface to look for.
#[test]
fn no_asio_driver_is_loaded_on_the_opening_thread() {
    for key in ["", "UMC404HD 192k"] {
        let (mut o, jobs, _answers) = opener();
        let a = AudioSettings {
            driver: Some("ASIO".into()),
            device: Some("ASIO4ALL v2".into()),
            ..Default::default()
        };
        o.open(None, &a, key);
        assert!(
            matches!(jobs.recv(), Ok(Job::Asio(_, k)) if k == key),
            "{key:?}"
        );
    }
    // With nothing to be plugged in, it is said to be there without a list.
    let (jobs, rx) = mpsc::channel();
    let (tx, answers) = mpsc::channel();
    jobs.send(Job::Asio(AudioConfig::default(), String::new()))
        .unwrap();
    drop(jobs);
    work(&rx, &tx);
    assert!(matches!(answers.recv(), Ok(Done::Plugged(_))));
}
