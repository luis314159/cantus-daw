//! A device that comes back (the owner's UMC404HD, 2027-01-01): for some seconds Windows
//! refused every device to a thread in a single-threaded COM apartment (RPC_E_CHANGED_MODE),
//! and the threads that open devices are in one. The patched cpal asks again from a thread in
//! the multithreaded apartment (`third_party/README.md`, `host/com.rs`).
//!
//! `ask_for_mta` does what Windows did then: it asks the calling thread for that apartment.
#![cfg(windows)]

use cpal::cantus_apartment::{
    ask_for_mta, asked_again, enter_sta, off_the_apartment, pretend, Pretend,
};
use cpal::{Error, ErrorKind};
use std::cell::Cell;
use std::sync::{Mutex, MutexGuard};

static ONE: Mutex<()> = Mutex::new(());

/// The count is the process's: one test at a time.
fn one() -> MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

/// On a thread of its own, in a single-threaded apartment, as a window's is.
fn in_sta<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|s| {
        s.spawn(|| {
            enter_sta();
            f()
        })
        .join()
        .unwrap()
    })
}

#[test]
fn what_windows_refuses_an_apartment_is_asked_again_off_it() {
    let _one = one();
    in_sta(|| {
        let refused = ask_for_mta().expect_err("a single-threaded apartment is refused");
        assert!(
            refused.to_string().contains("-2147417850"),
            "the owner's own error: {refused}"
        );
        let before = asked_again();
        let calls = Cell::new(0);
        let got = off_the_apartment(|| {
            calls.set(calls.get() + 1);
            ask_for_mta().map(|()| 7)
        });
        assert_eq!(got.expect("granted off it"), 7);
        assert_eq!(calls.get(), 2, "refused here, granted there");
        assert_eq!(asked_again(), before + 1);
        // This thread is where it was.
        assert!(ask_for_mta().is_err());
    });
}

#[test]
fn nothing_else_is_asked_twice() {
    let _one = one();
    in_sta(|| {
        let before = asked_again();
        let calls = Cell::new(0);
        let call = |r: Result<u8, Error>| {
            off_the_apartment(|| {
                calls.set(calls.get() + 1);
                r.clone()
            })
        };
        assert_eq!(call(Ok(1)).unwrap(), 1);
        let gone = Error::new(ErrorKind::DeviceNotAvailable);
        assert_eq!(
            call(Err(gone)).unwrap_err().kind(),
            ErrorKind::DeviceNotAvailable
        );
        assert_eq!(calls.get(), 2, "once each");
        assert_eq!(asked_again(), before);
    });
}

/// Windows does `what` while this lives.
struct Pretending(Pretend);

impl Pretending {
    fn start(what: Pretend) -> Self {
        pretend(what, true);
        Self(what)
    }
}

impl Drop for Pretending {
    fn drop(&mut self) {
        pretend(self.0, false);
    }
}

/// The formats are asked for through `cpal::Device`, as the engine does. The first mend was on a
/// method that `cpal`'s own dispatch never called: the interface came back without its input
/// (the owner's second test of the cable, 2027-01-01). Opens no stream; a machine with no
/// device (a runner) has nothing to ask.
#[test]
fn every_question_the_engine_asks_is_asked_again() {
    use cpal::traits::{DeviceTrait, HostTrait};
    let _one = one();
    in_sta(|| {
        let host = cpal::default_host();
        let all = || {
            let listed = host.devices().into_iter().flatten();
            listed
                .chain(host.default_output_device())
                .chain(host.default_input_device())
        };
        // Those that answer with Windows as it always is.
        let formats = |d: &cpal::Device| {
            let one = if d.supports_input() {
                d.default_input_config().map(|_| ())
            } else {
                d.default_output_config().map(|_| ())
            };
            one.map_err(|e| e.to_string())
        };
        let ranges = |d: &cpal::Device| {
            let one = if d.supports_input() {
                d.supported_input_configs().map(|_| ())
            } else {
                d.supported_output_configs().map(|_| ())
            };
            one.map_err(|e| e.to_string())
        };
        let mut asked = 0;
        for (i, usual) in all().enumerate() {
            let name = usual.to_string();
            if formats(&usual).is_err() || ranges(&usual).is_err() {
                continue;
            }
            // New ones: a device keeps the client it was once given.
            let _refusing = Pretending::start(Pretend::Refused);
            let before = asked_again();
            let new = || all().nth(i).expect("still there");
            assert_eq!(formats(&new()), Ok(()), "{name}");
            assert_eq!(ranges(&new()), Ok(()), "{name}");
            assert_eq!(asked_again(), before + 2, "{name}: refused here, twice");
            asked += 1;
        }
        println!("{asked} devices asked");
    });
}

/// By hand, with an interface: the engine opens the system's devices, both ways, while Windows
/// refuses its thread; and one whose default moved while it was being opened says so.
#[test]
#[ignore = "opens this machine's sound devices"]
fn the_engine_opens_both_ways_and_hears_a_default_that_moved() {
    use cantus_engine::{AudioConfig, DeviceState, EngineHandle};
    use std::time::{Duration, Instant};
    let _one = one();
    in_sta(|| {
        let config = AudioConfig::default();
        let wait = |e: &mut EngineHandle, until: &dyn Fn(&EngineHandle) -> bool| {
            let end = Instant::now() + Duration::from_secs(4);
            while !until(e) && Instant::now() < end {
                e.poll();
                std::thread::sleep(Duration::from_millis(20));
            }
            until(e)
        };
        {
            let _refusing = Pretending::start(Pretend::Refused);
            let mut e = EngineHandle::start(&config).expect("the output opens");
            assert_eq!(e.input_error(), None);
            let both =
                |e: &EngineHandle| e.device_callbacks().0 > 10 && e.device_callbacks().1 > 10;
            assert!(wait(&mut e, &both), "{:?}", e.device_callbacks());
            println!("{}: {:?} callbacks", e.device_name, e.device_callbacks());
        }
        let asks = |e: &EngineHandle| e.device_state() == DeviceState::RestartRequested;
        {
            let _moving = Pretending::start(Pretend::Moved);
            let mut e = EngineHandle::start(&config).expect("the output opens");
            assert!(wait(&mut e, &asks), "{:?}", e.device_state());
        }
        let mut e = EngineHandle::start(&config).expect("the output opens");
        assert!(!wait(&mut e, &asks), "one that did not move plays on");
        assert_eq!(e.device_state(), DeviceState::Running);
    });
}

/// By hand, with a device: `cargo test -p cantus-engine --test wasapi_apartment -- --ignored
/// --nocapture`. Each output's stream is made on the other thread, which ends, and plays
/// silence from this one.
#[test]
#[ignore = "opens this machine's sound devices"]
fn a_stream_made_off_the_apartment_plays_from_it() {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;
    let _one = one();
    in_sta(|| {
        let mut played = 0;
        for d in cpal::default_host().output_devices().expect("the outputs") {
            let name = d.to_string();
            let calls = Arc::new(AtomicU64::new(0));
            let stream = off_the_apartment(|| {
                ask_for_mta()?;
                let own = d.default_output_config()?;
                let n = calls.clone();
                d.build_output_stream_raw(
                    own.config(),
                    own.sample_format(),
                    move |_: &mut cpal::Data, _: &cpal::OutputCallbackInfo| {
                        n.fetch_add(1, Ordering::Relaxed);
                    },
                    |_| {},
                    None,
                )
            });
            match stream {
                Ok(s) => {
                    s.play().expect("it starts");
                    std::thread::sleep(std::time::Duration::from_millis(600));
                    drop(s);
                    let n = calls.load(Ordering::Relaxed);
                    println!("{name}: {n} callbacks");
                    played += u32::from(n > 10);
                }
                Err(e) => println!("{name}: {e}"),
            }
        }
        assert!(played > 0, "no output played");
    });
}
