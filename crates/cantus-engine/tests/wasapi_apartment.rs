//! A device that comes back (the owner's UMC404HD, 2027-01-01): for some seconds Windows
//! refused every device to a thread in a single-threaded COM apartment (RPC_E_CHANGED_MODE),
//! and the threads that open devices are in one. The patched cpal asks again from a thread in
//! the multithreaded apartment (`third_party/README.md`, `host/com.rs`).
//!
//! `ask_for_mta` does what Windows did then: it asks the calling thread for that apartment.
#![cfg(windows)]

use cpal::cantus_apartment::{ask_for_mta, asked_again, enter_sta, off_the_apartment};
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
