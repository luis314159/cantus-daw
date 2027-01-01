# third_party — patched crates

Three crates from crates.io, vendored **with a small patch** and wired in through
`[patch.crates-io]` in the workspace `Cargo.toml`. cpal and asio-sys are Apache-2.0
(`LICENSE` in each folder; asio-sys's crate ships without the file, so the Apache-2.0 text
from cpal, the same project, is copied beside it); jack-sys (round 30) is MIT OR
Apache-2.0. Every change is marked `CANTUS PATCH` in the source. jack-sys's first commit
(`third_party/jack-sys: … unchanged`) holds it as published, as the first commit of this
folder does for the other two.

| Crate | Version | Upstream |
|---|---|---|
| `cpal` | 0.18.2 (crates.io, checksum `6f02e8d0…681f1`) | <https://github.com/RustAudio/cpal> |
| `asio-sys` | 0.4.0 (crates.io, checksum `477f1cf5…021b9`) | same repository, `asio-sys/` |
| `jack-sys` | 0.5.1 (crates.io, checksum `6013b761…fc86ab`; MIT OR Apache-2.0, both files in its folder) | <https://github.com/RustAudio/rust-jack>, `jack-sys/` (round 30) |
| `egui-baseview` | 0.7.2 (crates.io, checksum `f197eade…fdaf`; MIT OR Apache-2.0, both files in its folder) | <https://codeberg.org/BillyDM/egui-baseview> (fx side round, wave C) |

The first commit that added this folder holds both crates **unchanged**, so
`git diff <that commit> -- third_party/` is exactly the patch. Drop the folder and the
`[patch.crates-io]` lines once upstream carries the same fixes (checked 2026-10-06: cpal's
`master` has a new duplex API for ALSA/JACK/WebAudio, nothing for ASIO's buffer cycle).

## Why

Round 19 and the owner's tests in round 20 found Cantus's ASIO path failing:

1. **Duplex stall.** cpal's ASIO host starts the driver (`ASIOStart`) when the *first*
   stream is built. Building the second direction then calls `ASIOStop`,
   `ASIODisposeBuffers`, `ASIOCreateBuffers` (both directions) and `ASIOStart` again on a
   driver that has already streamed. Realtek's ASIO driver stops calling back a few buffers
   after that cycle (round 19). It also did all of this **while holding the streams' mutex**
   that the buffer-switch callback takes, and `ASIOStop` waits for the callback in
   progress: a driver whose stop waits on its callback thread could deadlock or hang there.
2. **Finding one driver loaded all the others.** `Host::output_devices()` loads every
   installed driver in turn to read its channels, so opening *Realtek ASIO* first loaded
   *ASIO4ALL v2*, and opening a driver after loading one whose interface is unplugged (the
   UMC's) crashed a process (round 19).
3. **The SDK at build time.** asio-sys's build script downloaded the SDK itself when
   `CPAL_ASIO_DIR` was unset (a proxy answering with its own page broke it) and failed the
   whole build without the SDK or libclang, so ASIO had to be an opt-in feature — and a
   default build had no ASIO at all.

## What changed

### cpal (`src/host/asio/`)

- **`stream.rs` — buffers created once, before the first start.** Building a stream on a
  driver that is not running only *records* the direction (channels, buffer size, with
  null buffer pointers). `Stream::play()` creates the buffers of **every recorded
  direction in one `ASIOCreateBuffers`** and then calls `ASIOStart` once
  (`start_driver`). So `build output → build input → play → play` (what Cantus does) never
  stops or rebuilds a running driver. Both directions share one buffer size (one
  `ASIOCreateBuffers` has one); without a fixed size it is the driver's preferred size
  (`ASIOGetBufferSize`), read before creation.
- **A direction added to a running driver** (a stream built while another plays) keeps
  cpal's behaviour — stop, rebuild both, restart — but the driver is stopped **before**
  the streams' mutex is taken (`get_or_create_stream`), so the callback never waits on a
  lock held across `ASIOStop`.
- Building a stream no longer starts the driver by itself; `play()` does (cpal's contract
  already says a stream may need `play()` to start).
- `CPAL_ASIO_TRACE=1` prints each step (recorded, `ASIOCreateBuffers`, `ASIOStart`, the
  first buffer callback, every driver message with the stream's state) with a timestamp:
  how the duplex behaviour was diagnosed, kept for the next driver that misbehaves.
- **`stream.rs` — a reset request before the first buffer is part of starting.** cpal
  ignores `kAsioResetRequest`/`kAsioResyncRequest` only while a stream is `Starting`.
  ASIO4ALL v2 sends a reset request ~0.7 s after `ASIOStart`, before its first buffer
  (~1.1 s), then streams steadily; cpal passed it on as `StreamInvalidated`, which an app
  must treat as "rebuild the stream" — and reopening only made it happen again. Requests
  that arrive before the stream's first buffer callback are now ignored (and traced).
- **`mod.rs`, `device.rs` — one driver at a time.** `HostTrait::device_by_id` on the ASIO
  host loads only the driver its id names (`Devices::named`) instead of walking every
  driver; Cantus finds ASIO devices with it. Driver-load failures during enumeration are
  traced instead of silently skipped. A device found this way **keeps its driver loaded**
  while it lives, so building its streams does not unload and reload it (loading ASIO4ALL
  takes 6–13 s on this machine; it was loaded twice).
- **`device.rs` — a driver that refuses every rate.** Realtek's ASIO driver answers
  `ASIOCanSampleRate` with an error for every rate, the one it runs at included, which left
  the device with no configuration (so no input). The driver's current rate is kept.
- **`mod.rs` — `is_available()`** returns `asio_sys::SDK_LINKED`: a build without the SDK
  (below) does not offer an ASIO host that can never load a driver.

- **`src/host/mod.rs`** — `#[allow(dead_code)]` on `frames_to_duration` (unused in a
  Windows build without `asio`; a path dependency's warnings are not capped and CI denies
  warnings).

### asio-sys

- **`build.rs` — the SDK is looked for, never downloaded.** `CPAL_ASIO_DIR` (must hold the
  SDK), else `%LOCALAPPDATA%\cantus-build-tools\asiosdk-2.3.4\ASIOSDK` (where `cargo run
  -p xtask -- asio-sdk` puts it after checking its SHA-256). libclang from `LIBCLANG_PATH`,
  else `C:\Program Files\LLVM\bin`. Without either the crate builds its **stub bindings**
  (which load no driver), prints a `cargo:warning` saying so and how to fix it, and
  rebuilds by itself once the SDK appears in the cache. `ASIO_SYS_REQUIRE_SDK=1` turns that
  into a hard error — release builds set it.
- **`build.rs` — only the host-side SDK files are compiled** (round 26): `common/asio.cpp`,
  `host/asiodrivers.cpp` and `host/pc/asiolist.cpp`, Steinberg's, under the SDK's dual
  licence (Cantus takes its GPL-3.0 option). Upstream compiled every `.cpp` in `common/`,
  `host/` and `host/pc/`, which included the driver side — `combase.cpp` and
  `dllentry.cpp` (Microsoft sample code, "All Rights Reserved", no licence), `register.cpp`,
  `debugmessage.cpp` — none of which a host calls (`asiodrvr.cpp` was already left out).
  Proved on this machine: the app links with `--features asio`, `cantus --audio-drivers`
  says `WASAPI, ASIO` and `asio sdk: linked`, and the `enumerate` example loads the
  installed software drivers (ASIO4ALL, FL Studio ASIO) and reads their formats.
- **`src/lib.rs` — `SDK_LINKED`**: whether the real SDK is linked (`cfg(asio_sdk)`).
- **`src/bindings/mod.rs` — `Driver::is_running()` / `has_buffers()`**, which the cpal
  patch needs to stop a running driver before taking its lock; `trace()` (the same
  `CPAL_ASIO_TRACE=1`): loading, `ASIOInit`, `ASIOStart`, whether the driver uses
  `ASIOOutputReady`, every `asioMessage`, and the first buffer switches step by step (the
  thread, entering, the callbacks done, `ASIOOutputReady` done) — how a driver that stops
  calling back is told from a host that blocks it.
- **Round 47 (ADR 0181) — the channels' own names**: asio-sys's
  `Driver::channel_names(is_input)` (each channel's `ASIOGetChannelInfo` name, under the
  driver's lock) and cpal's `asio::Device::input_channel_names()`, read from the driver the
  device keeps loaded (`device_by_id`) — never loading one. The engine reads them when the
  input opens, so the input menus say «Ent 1 · Analog In 1» as the interface names it.

## Evidence (this machine, Windows 11, 2026-10-06)

`docs/round21/asio.md` has the full runs. In short:

- Unpatched cpal 0.18.2 (a probe built from crates.io), asking for *Realtek ASIO*: the
  enumeration loads *ASIO4ALL v2* first, Realtek's driver then fails to load, and the walk
  goes on to load *UMC ASIO Driver* with no UMC attached — the device is never found.
- Engine on unpatched cpal, *ASIO4ALL v2* duplex: `started in 10.26 s`, no callback after
  0.8 s, and *"audio output lost: Stream reset was requested by the ASIO driver"*.
- Patched, same: one load, one `ASIOCreateBuffers: 2 in + 2 out`, one `ASIOStart`, the
  start-up reset request traced and ignored (`buffers flowing false`), 60 s with 5 033
  callbacks in each direction, longest gap 69 ms.

## Offered upstream

The patch is meant for RustAudio/cpal as two pull requests:

1. *asio: create both directions' buffers in one ASIOCreateBuffers before the first
   ASIOStart; stop a running driver before taking the streams lock* (`stream.rs`).
2. *asio: ignore reset/resync requests before the first buffer* (ASIO4ALL's start-up
   request).
3. *asio: `device_by_id` loads only the named driver and keeps it loaded; a driver that
   refuses every rate keeps its current one; `is_available` follows the SDK* plus
   *asio-sys: do not download the SDK in build.rs; build stubs with a warning when it is
   missing* (the last may be a feature flag upstream, since it changes behaviour).

Text for the first, ready to paste:

> **ASIO: duplex streams restart a running driver.** Building an input stream after an
> output stream (or the reverse) on the same ASIO driver stops the running driver,
> disposes its buffers, creates both directions and starts it again. Several drivers
> (Realtek ASIO here) stop calling back after that cycle; others take seconds. This defers
> `ASIOCreateBuffers`/`ASIOStart` to `Stream::play()`: building only records the
> direction, and the first `play()` creates every recorded direction in one call and starts
> the driver once. Adding a direction to a running driver still rebuilds it, but the driver
> is now stopped before the streams mutex is taken, since the buffer callback takes that
> mutex and `ASIOStop` waits for the callback in flight.

## Round 30 (ADR 0065): Linux

### cpal (`Cargo.toml`, `src/host/pipewire/stream.rs`)

pipewire-rs is asked for 0.3.49's API instead of 0.3.53's: from 0.3.50 it reads the
stream's time with `pw_stream_get_time_n`, absent from 0.3.48 (Ubuntu 22.04, which the
release links against); with 0.3.49 it uses `pw_stream_get_time`, which every version has.
cpal uses nothing newer.

Cantus's Linux build is made on Ubuntu 22.04 (PipeWire 0.3.48) with PipeWire 1.0.5's
headers, and runs on systems as old: `pw_buffer.requested` exists only from 0.3.49, and
reading it from an older library reads past its struct. The patch reads it only when
`pw_get_library_version()` is 0.3.49 or later (checked once, when PipeWire is initialised),
and takes 0 — "no suggestion", as PipeWire documents it — as the whole buffer rather than
an empty one (upstream wrote no samples then).

### jack-sys (`build.rs`)

Upstream's build script asks pkg-config for `jack` and fails the build on Linux without
it — also with `dynamic_loading`, where JACK is `dlopen`ed and nothing links it (and the
pkg-config answer would add `-ljack` to the link). The patch asks only when
`dynamic_loading` is off. With it, building Cantus needs no JACK package at all; the
binary has no `NEEDED libjack` (`readelf -d`).

## The fx side round, wave C (ADR 0143 phase B): egui-baseview

The exported plug-ins' windows are egui through egui-baseview. baseview passes the
system's drag-and-drop to the window handler, and on Windows its OLE drop target accepts a
drop only when the handler answers `EventStatus::AcceptDrop`; egui-baseview 0.7.2 answered
every drag event as handled and passed none to egui, so no file could be dropped on a
plug-in's window (the owner asked for a reference dropped onto Cantus Comparatio's, as it is
in Cantus).

### egui-baseview (`src/drop.rs`, `src/window.rs`, `src/lib.rs`)

- **`drop.rs` (new)**: `drop::input` turns `DragEntered`/`DragMoved` into the files hovering
  (`RawInput::hovered_files`) and the pointer, `DragDropped` into the files dropped
  (`RawInput::dropped_files`, each a `DroppedPath`) and the pointer, `DragLeft` into none
  hovering — what egui-winit gives egui — and returns the status to answer: `AcceptDrop(Copy)`
  for files, `Ignored` otherwise.
- **`window.rs`**: `EguiWindow::on_event` calls it first and returns its status, with a
  repaint asked for.
- **`lib.rs`**: `pub mod drop`.

The first commit of `third_party/egui-baseview/` is the crate as published, unchanged
(5b068553); the next holds the patch, marked `CANTUS PATCH`. Tested in
`crates/cantus-plugins/tests/comparatio.rs` (`a_file_dropped_on_the_plug_in_s_window_is_compared`:
baseview's events through `drop::input` into the editor running against the plug-in). Only a
real host shows that its own window lets the system's drop reach ours. Worth offering
upstream.


## eframe 0.36.1 — several windows (ADR 0148)

| Crate | Version | Upstream |
|---|---|---|
| `eframe` | 0.36.1 (crates.io; MIT OR Apache-2.0, both texts in its folder) | <https://github.com/emilk/egui>, `crates/eframe/` |

The commit `third_party/eframe: eframe 0.36.1 as published … unchanged` holds it as
published; the next one is the patch, every change marked `CANTUS PATCH`:

1. **Each due window painted in turn on Windows** (`src/native/run.rs`,
   `check_redraw_requests`). eframe asked the system to repaint a window
   (`request_redraw`, a `WM_PAINT`), and Windows hands `WM_PAINT` to the *first* window of
   the thread that needs one: a window that asks for its next frame during its own paint —
   any egui animation, a drag, a meter — was the only one ever painted. Measured with a
   throw-away spike on the owner's laptop (three windows, vsync on): the animating window at
   125 passes a second, the main window and the third at **0.7**; with vsync off 1 952
   against 0.7. Now each due window is painted directly, once per turn, as eframe already
   did for invisible windows: all three at ~110 when all animate; one at 120 while the
   others stay at rest. Linux and macOS keep upstream's path.
   **Painted in `about_to_wait`, never after an event** (2026-11-18): the first version
   painted from `check_redraw_requests`, which runs after *every* event, so each event of
   a 1 000 Hz mouse waited one vsync — 48 handled a second against beta.14's ~1 180, and
   moves and clicks reached the interface seconds late (the owner: "unusable"). The due
   windows are now collected there and painted once the queue is empty, each once, in
   turn (the control flow `Poll` while any is due). `tools/perf/input_flood.ps1` measures
   it: input events handled a second, and how long input keeps arriving after the moves stop.
2. **Each window's winit handle** (`src/native/cantus_windows.rs`, `eframe::window_of`,
   synced in `glow_integration.rs` after each pass's viewport output): Cantus reads a
   window's place and screen, places it in physical pixels, and owns a plug-in's editor by
   the window that opened it. The register is **cleared in `save_and_destroy`**
   (2026-12-31): it holds each window by an `Arc`, and while it did, the main window outlived
   the application's end, so winit's loop waited for one more event (a mouse move) and the
   window stayed on the screen after Alt+F4. Measured with a posted `WM_CLOSE` and the mouse
   still: only at the next event before, 1.4 to 2.0 s after (the session is saved in between).

No upstream report of (1) was found (2026-11-17); offer both upstream with the spike as the
test, and drop the folder and its `[patch.crates-io]` line once eframe carries them.

## Round 52: a device just plugged in again (WASAPI)

### cpal (`src/host/com.rs`, `src/host/wasapi/device.rs`, `src/lib.rs`)

For a while after an interface is plugged in again (a Behringer UMC404HD on Windows 11 build 26300:
up to 49 s), `IMMDevice::Activate` answers `RPC_E_CHANGED_MODE` for **every** device when the calling
thread is in a single-threaded apartment. cpal puts each thread it is called from in one
(`com_initialized`), and a window's thread is in one already.

- **`com.rs` — `off_the_apartment(f)`** runs `f`; when it fails with that code it runs it once more
  on a new thread of the multithreaded apartment, which is then kept for the life of the process
  (`CoIncrementMTAUsage`), since what was made there outlives the thread. Any other result, good or
  bad, is returned as it was: nothing changes while nothing is refused.
- **`device.rs`** — the four questions about a device's formats and the building of both streams go
  through it. The questions in `Device`'s **own** methods, not in `DeviceTrait`'s: the two have the
  same names, and `platform/mod.rs` calls the own ones. The first mend was in the trait's, where
  nothing called it, and the interface came back without its input (the owner's second test).
- **`device.rs`, `stream.rs` — a default that moves while it is opened.** A stream on the system's
  default hears it change only once it listens, and an interface being plugged in lists its endpoints
  one by one: the owner's came back on OUT 3-4 and stayed there when OUT 1-4, his default, was
  listed. The device now keeps the default's id from when it was made, and the stream compares it once it
  listens: if it moved, it says so, as for any later change (`StreamInvalidated`).
- **`lib.rs` — `cpal::cantus_apartment`** (hidden) lets Cantus log how many calls were asked again,
  and test it: `pretend` has every device refuse the apartment, or the default move.

The cause inside Windows is not known, only its answer: with the interface at rest both apartments
open every device, and the fault could not be made again by hand. It may be worth an issue upstream.
