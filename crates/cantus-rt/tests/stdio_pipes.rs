//! Issue #9: what the C libraries print after [`cantus_rt::stdio::take_pipes`] does not reach
//! the pipe Cantus reads. In a process of its own (this program again), which is what the
//! helpers are: the libraries took the pipes before its `main`.
#![cfg(windows)]

use std::ffi::{c_int, c_void, CStr};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};

const CHILD: &str = "CANTUS_TEST_STDIO_CHILD";

/// Writes `text` to descriptor `fd` of the C library `lib`, as its `printf` ends up doing.
fn c_write(lib: &CStr, fd: c_int, text: &str) {
    type Write = unsafe extern "C" fn(c_int, *const c_void, u32) -> c_int;
    // SAFETY: the library's documented `_write`, on a buffer that outlives the call.
    unsafe {
        let m = LoadLibraryA(lib.as_ptr().cast());
        let f = GetProcAddress(m, c"_write".as_ptr().cast()).expect("_write");
        let f: Write = std::mem::transmute(f);
        f(fd, text.as_ptr().cast(), text.len() as u32);
    }
}

/// The helper: takes its pipes, prints everywhere, and answers on the protocol's.
fn child() -> ! {
    let (mut input, mut output) = cantus_rt::stdio::take_pipes();
    for lib in [c"ucrtbase.dll", c"msvcrt.dll"] {
        for fd in [1, 2] {
            c_write(lib, fd, "NOISE");
        }
    }
    println!("NOISE");
    // A child of a plug-in's own, which inherits what there is to inherit.
    let _ = Command::new("cmd").args(["/c", "echo NOISE"]).status();
    let mut asked = [0u8; 4];
    input.read_exact(&mut asked).expect("the question");
    output.write_all(b"<answer:").expect("the answer");
    output.write_all(&asked).expect("the answer");
    output.write_all(b">").expect("the answer");
    drop(output);
    std::process::exit(0);
}

#[test]
fn what_a_c_library_prints_stays_out_of_the_pipe() {
    if std::env::var_os(CHILD).is_some() {
        child();
    }
    let mut helper = Command::new(std::env::current_exe().expect("this program"))
        .args([
            "--exact",
            "what_a_c_library_prints_stays_out_of_the_pipe",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the helper");
    helper
        .stdin
        .take()
        .expect("its input")
        .write_all(b"ping")
        .expect("the question");
    let mut said = String::new();
    helper
        .stdout
        .take()
        .expect("its output")
        .read_to_string(&mut said)
        .expect("text");
    assert!(helper.wait().expect("it ends").success());
    // The test harness's own first lines come before the pipes are taken.
    assert!(said.ends_with("<answer:ping>"), "{said:?}");
    assert!(!said.contains("NOISE"), "{said:?}");
}
