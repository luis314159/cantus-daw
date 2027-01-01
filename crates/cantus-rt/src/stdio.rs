//! A helper process's two pipes, taken off everything that prints (Windows; on Unix `dup2`
//! alone does it, in each helper).
//!
//! Cantus talks to its helpers on their standard input and output. The code they load — a
//! plug-in, a model's runtime — prints too, and a line of text in the middle of the protocol
//! ends the conversation (issue #9: Arturia's plug-ins). `SetStdHandle` alone is not enough:
//! each C library reads the standard handles once, when it starts, and keeps them in a table
//! of its own. The shared one (`ucrtbase.dll`; the system's old `msvcrt.dll` too, where
//! something brought it in) started before our `main`, with the pipes in its table, and every
//! plug-in that uses it prints there. A library loaded later asks the system, and finds NUL.

#![cfg(windows)]

use std::ffi::{c_char, c_int, CStr};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, IntoRawHandle};
use windows_sys::Win32::Foundation::{
    SetHandleInformation, HANDLE, HANDLE_FLAG_INHERIT, HANDLE_FLAG_PROTECT_FROM_CLOSE,
};
use windows_sys::Win32::System::Console::{
    GetStdHandle, SetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};

/// The C libraries a process shares, which may hold the pipes by the time `main` runs.
const SHARED_CRTS: [&CStr; 2] = [c"ucrtbase.dll", c"msvcrt.dll"];

/// Take the process's standard input and output for the protocol and give everything else NUL:
/// the system's table and each shared C library's. Once, at the start, before anything is
/// loaded and while one thread runs. A plug-in's own children do not inherit the pipes.
pub fn take_pipes() -> (File, File) {
    // SAFETY: the two standard handles are this process's own, given by the process that made
    // it. Each becomes one `File`'s and leaves every other table here; while the C libraries
    // let go of theirs (`_dup2` closes what the descriptor held) it cannot be closed.
    unsafe {
        let pipes = [
            GetStdHandle(STD_INPUT_HANDLE),
            GetStdHandle(STD_OUTPUT_HANDLE),
        ];
        let guard = |on: bool| {
            for h in pipes {
                let keep = if on {
                    HANDLE_FLAG_PROTECT_FROM_CLOSE
                } else {
                    0
                };
                SetHandleInformation(
                    h,
                    HANDLE_FLAG_PROTECT_FROM_CLOSE | HANDLE_FLAG_INHERIT,
                    keep,
                );
            }
        };
        guard(true);
        let null = nul();
        if let Ok(null) = &null {
            for crt in SHARED_CRTS {
                point_at(crt, null);
            }
        }
        // The system's table last: a C library's `_dup2` may write there too.
        if let Ok(null) = null {
            let null = null.into_raw_handle() as HANDLE; // open for the process's life
            SetStdHandle(STD_INPUT_HANDLE, null);
            SetStdHandle(STD_OUTPUT_HANDLE, null);
            SetStdHandle(STD_ERROR_HANDLE, null);
        }
        guard(false);
        (
            File::from_raw_handle(pipes[0] as _),
            File::from_raw_handle(pipes[1] as _),
        )
    }
}

fn nul() -> io::Result<File> {
    OpenOptions::new().read(true).write(true).open("NUL")
}

/// Descriptors 0, 1 and 2 of the C library `crt`, if it is in the process, made NUL.
///
/// # Safety
/// One thread runs, and the descriptors' old handles are protected from being closed.
unsafe fn point_at(crt: &CStr, null: &File) {
    type Open = unsafe extern "C" fn(isize, c_int) -> c_int;
    type Dup2 = unsafe extern "C" fn(c_int, c_int) -> c_int;
    type Close = unsafe extern "C" fn(c_int) -> c_int;
    const O_RDWR: c_int = 2;
    // SAFETY: the C library's documented functions, by their documented signatures; the
    // descriptor opened owns the one handle it is given.
    unsafe {
        let lib = GetModuleHandleA(crt.as_ptr().cast());
        if lib.is_null() {
            return;
        }
        let find = |name: &CStr| GetProcAddress(lib, name.as_ptr().cast::<c_char>().cast());
        let (Some(open), Some(dup2), Some(close)) =
            (find(c"_open_osfhandle"), find(c"_dup2"), find(c"_close"))
        else {
            return;
        };
        let open: Open = std::mem::transmute(open);
        let dup2: Dup2 = std::mem::transmute(dup2);
        let close: Close = std::mem::transmute(close);
        // A handle of the library's own: its `_close` ends it.
        let Ok(own) = null.try_clone() else { return };
        let fd = open(own.as_raw_handle() as isize, O_RDWR);
        if fd < 0 {
            return;
        }
        let _ = own.into_raw_handle();
        for std in 0..3 {
            if fd != std {
                dup2(fd, std);
            }
        }
        if fd > 2 {
            close(fd);
        }
    }
}
