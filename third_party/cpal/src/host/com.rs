//! Handles COM initialization and cleanup.

use std::{
    io::Error as IoError,
    marker::PhantomData,
    sync::{
        atomic::{AtomicU32, Ordering},
        Once,
    },
};

use windows::Win32::{
    Foundation::RPC_E_CHANGED_MODE,
    System::Com::{
        CoIncrementMTAUsage, CoInitializeEx, CoTaskMemFree, CoUninitialize,
        COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED,
    },
};

thread_local!(static COM_INITIALIZED: ComInitialized = {
    unsafe {
        // Try to initialize COM with STA by default to avoid compatibility issues with the ASIO
        // backend (where CoInitialize() is called by the ASIO SDK) or winit (where drag and drop
        // requires STA).
        // This call can fail with RPC_E_CHANGED_MODE if another library initialized COM with MTA.
        // That's OK though since COM ensures thread-safety/compatibility through marshalling when
        // necessary.
        let result = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if result.is_ok() || result == RPC_E_CHANGED_MODE {
            ComInitialized {
                result,
                _ptr: PhantomData,
            }
        } else {
            // COM initialization failed in another way, something is really wrong.
            panic!(
                "Failed to initialize COM: {}",
                IoError::from_raw_os_error(result.0)
            );
        }
    }
});

/// RAII object that guards the fact that COM is initialized.
///
// We store a raw pointer because it's the only way at the moment to remove `Send`/`Sync` from the
// object.
struct ComInitialized {
    result: windows::core::HRESULT,
    _ptr: PhantomData<*mut ()>,
}

impl Drop for ComInitialized {
    fn drop(&mut self) {
        // Need to avoid calling CoUninitialize() if CoInitializeEx failed since it may have
        // returned RPC_E_MODE_CHANGED - which is OK, see above.
        if self.result.is_ok() {
            unsafe { CoUninitialize() };
        }
    }
}

/// RAII wrapper for COM-allocated wide strings freed with `CoTaskMemFree`.
pub(super) struct ComString(pub windows::core::PWSTR);

impl Drop for ComString {
    fn drop(&mut self) {
        unsafe { CoTaskMemFree(Some(self.0.as_ptr() as *mut _)) }
    }
}

/// Ensures that COM is initialized in this thread.
pub fn com_initialized() {
    COM_INITIALIZED.with(|_| {});
}

// CANTUS PATCH (2027-01-01), from here on: a device just plugged back in may refuse a
// single-threaded apartment.
//
// For some seconds after an interface returns (a Behringer UMC 404HD on Windows 11 26300: 49 s
// once), `IMMDevice::Activate` answers RPC_E_CHANGED_MODE for every device, the computer's own
// too: something in Windows asks the calling thread for the multithreaded apartment, and the
// threads that open devices are in a single-threaded one (`com_initialized`, above, or the
// window's). Asked again from a thread that is in the multithreaded apartment, the same call
// cannot fail that way.

/// How many calls were asked again off their apartment.
static ASKED_AGAIN: AtomicU32 = AtomicU32::new(0);

/// A value handed from one thread to another.
struct Across<T>(T);
// SAFETY: what crosses is WASAPI's devices, clients and formats, which are free-threaded; cpal
// already uses each from threads that did not make it (`unsafe impl Send for Device`).
unsafe impl<T> Send for Across<T> {}
impl<T> Across<T> {
    fn take(self) -> T {
        self.0
    }
}

fn changed_mode(e: &crate::Error) -> bool {
    // The code is in the system's own words (`From<windows::core::Error>`), with or without a
    // context before them.
    e.to_string().contains(&RPC_E_CHANGED_MODE.0.to_string())
}

/// `f`, and `f` once more on a thread of the multithreaded apartment when it failed because
/// this thread is in another.
pub fn off_the_apartment<T>(f: impl Fn() -> Result<T, crate::Error>) -> Result<T, crate::Error> {
    let e = match f() {
        Err(e) if changed_mode(&e) => e,
        r => return r,
    };
    ASKED_AGAIN.fetch_add(1, Ordering::Relaxed);
    let f = Across(&f);
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .name("cpal-mta".into())
            .spawn_scoped(s, move || {
                let f = f.take();
                // What is made here outlives this thread: the apartment stays for good.
                static KEEP: Once = Once::new();
                // SAFETY: plain calls. The cookie is not kept: it is never given back.
                KEEP.call_once(|| unsafe {
                    let _ = CoIncrementMTAUsage();
                });
                // SAFETY: this thread is new, and leaves the apartment below if it entered it.
                let entered = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
                let r = f();
                if entered {
                    // SAFETY: balances the call above.
                    unsafe { CoUninitialize() };
                }
                Across(r)
            })
            .ok()
            .and_then(|t| t.join().ok())
            .map_or(Err(e), Across::take)
    })
}

/// How many calls were asked again off their apartment since the program began.
pub fn asked_again() -> u32 {
    ASKED_AGAIN.load(Ordering::Relaxed)
}

/// What a test has Windows do (`cantus_apartment`), all over the program.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pretend {
    /// Every device refuses a single-threaded apartment, as after an interface returns.
    Refused,
    /// The default device moves between choosing it and opening it.
    Moved,
}

static PRETENDED: AtomicU32 = AtomicU32::new(0);

/// For a test: have Windows do `what`, or no longer.
pub fn pretend(what: Pretend, on: bool) {
    let bit = 1 << what as u32;
    if on {
        PRETENDED.fetch_or(bit, Ordering::Relaxed);
    } else {
        PRETENDED.fetch_and(!bit, Ordering::Relaxed);
    }
}

pub fn pretends(what: Pretend) -> bool {
    PRETENDED.load(Ordering::Relaxed) & (1 << what as u32) != 0
}

/// What Windows does in those seconds, for a test: ask this thread for the multithreaded
/// apartment, and leave it as it was.
pub fn ask_for_mta() -> Result<(), crate::Error> {
    // SAFETY: a plain call, balanced when it succeeds.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        CoUninitialize();
    }
    Ok(())
}
