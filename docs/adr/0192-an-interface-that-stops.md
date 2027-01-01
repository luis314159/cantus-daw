# ADR 0192 — An interface that stops: Cantus brings it back, and says what to do when it cannot

**Status:** accepted (round 50) · **Date:** 2026-12-16 · **Schema:** none · **Extends:** round 20's audio
setup (an interface chosen by a person and remembered), ADR 0025 (recording), ADR 0106 (at rest)

## Context

On 2026-12-14 the owner's interface stopped calling back. Windows got no sound from it either; a
power cycle brought it back. Cantus could say "not responding" and had restarted the device
once, the same way (round 37's `auto_restart`); then it was the user's to find out whether the song,
the program, the driver or the cable was at fault. The owner approved the three states of
`docs/round50/design/audio-stops` on 2026-12-16.

## Decision

1. **A recovery replaces the single restart.** `audio_setup::recover` is a state machine with no
   device and no clock in it: it is handed what is known, what was heard and the time, and answers
   with what to do next. `recover_run` carries it out once a frame; `recover_open` opens devices.
2. **The ways, in this order, each opened once:** the same again; a buffer of 512, or the next the
   driver takes above the one that stopped; the rate the device itself runs at, when it is not the
   one in use; the interface's **other driver**. Our audio library opens WASAPI shared and
   event-driven only, with no exclusive and no polling mode, so "the other mode" of an interface is
   WASAPI when it was on ASIO and its own ASIO driver when it was on WASAPI.
3. **Never** another interface, never the system's default in its place (`start_exactly` refuses
   what `start` falls back from) — with one exception: a driver that **asked to be restarted** while
   the settings leave the device to the system. That is how Windows says that its default is another
   one now (headphones plugged in), so the settings are opened as they are and the new device is
   followed. An **input** that is no longer there (a microphone of its own, unplugged) does not keep
   the output closed: it opens without one, and the popover says so. And never an ASIO driver unless the interface was just seen
   plugged in: some crash without it. An ASIO driver's name is not its interface's, and a normal
   session has never listed the devices, so one that ran on ASIO is **looked for first**: the list is
   asked for and nothing is opened until it arrives. There: it goes on. Gone: it was unplugged, and
   it is waited for as any interface is, by the name the system gives it (listed since it was opened,
   or remembered). No list in twelve seconds: its driver is not loaded, and the card says why. Only a
   driver with nothing to plug in is opened without being seen: a wrapper (ASIO4ALL, FlexASIO), or
   one that matches no device the system ever listed, while no interface has left since it was opened.
   The same rule holds outside a recovery: a driver chosen in the popover or in Settings, and the one
   the settings name at start, waits for its interface when the system does not list it.
4. **A way works when the device calls back for two seconds without half a second of silence.**
   Until then nothing is said to work and the engine is not handed to the program. One that does
   not is given up at eight seconds, one that does not open at twelve.
5. **The take comes first.** A recording under way is finished, written and put in the song before
   the device is closed. The song is not otherwise touched: the engine is replaced under it, at the
   same playhead.
6. **The window never waits.** Devices are opened and closed on a thread of their own that lives as
   long as the program (WASAPI's objects must not outlive their COM apartment). A driver that never
   returns costs that thread, not the window. An ASIO driver belongs to the thread that loaded it,
   the interface's, so that one way can still hold the window while it opens, as it does when the
   user chooses it; its trial is timed from when it opened. A driver that hangs keeps the one thread
   it took: the system is not asked again until it has answered, or the user says *Try again*.
   While the device is closed nothing can be recorded, and it says so; what stands in for the engine
   keeps its rate and its frozen renders.
7. **The way that worked is remembered** in the interface's own profile (`settings.json`), as if
   it had been chosen by hand. Nothing of it goes into the song.
8. **Stopped again within a minute, the list goes on** from where it was; after that it is a new
   stop and starts at the first way. A driver that asks to be restarted has not stopped: it is opened
   as it was every time it asks, and its buffer is left alone.
9. **When nothing works, the system is asked.** A plain shared stream of silence on the same output,
   with none of Cantus's engine. The title says "Windows gets no sound from it either" only when
   that stream was opened and never called back. If the system plays it, that is what it says. On
   Linux and macOS the system's own layer is named.
10. **The steps are the ones that apply**: no USB cable for the computer's own audio, no ASIO where
    none is installed for that interface, the maker's page when its ASIO driver was already tried.
11. **It keeps listening** — the same plain stream after 15 s, 30 s, 60 s and then every 2 minutes,
    and at once when the list of devices changes — and opens the interface by itself when it answers.
12. **The report** (*Copy report*, in English, as bug reports are) holds the version, the system,
    the audio equipment, the ways tried and their errors. Never the song, a file's name, the user's
    name or folders: they are taken out of the drivers' own words too.
13. **The user rules**: ✕ stops it at any moment, and a device changed by hand ends it.

## Consequences

- The card is drawn over the corner and is not modal: the song is edited meanwhile. The audio chip
  and its popover say the same and offer the same.
- A device that stops while nothing moves on screen is noticed at the next drawn frame: a program at
  rest draws none (ADR 0106 is kept). While it plays or records, frames never stop.
- Finishing a take no longer waits two seconds for a device that is known to be dead.
- What only a real interface can confirm is in `docs/beta-checklist.md`.

## What the tests hold

- `audio_setup/recover_tests.rs`: the order, nothing twice, the ASIO rule, what steady means, the
  listening, the cancel — with a made-up clock.
- `audio_setup/recover_text_tests.rs`: the words of each state, the steps per device and system, and
  a report made from a hostile set of errors with nothing of the user's in it.
- `cantus-engine/src/device_check.rs`: the plain stream's verdicts and `start_exactly`.
- `audio_setup/recover_open_tests.rs`: a driver that hangs, and ASIO kept off the opening thread.
- `tests/audio_recover_e2e.rs`: through `CantusApp::assemble`, with the real engine and recorder: a
  device that stops in the middle of a take, the take on disk before anything is opened, the song
  otherwise the same, the profile written, the engine that proved itself playing; the system's new
  default, a driver that asks again and again, a slow one, the last block's notes in the take.
- `tests/audio_setup_flows.rs`: the demo studio's flows — unplugged meanwhile, a device chosen by
  hand, the speakers; and the ASIO driver whose list of devices comes late with its interface (it is
  opened), without it (never loaded, waited for), or never (never loaded), and a wrapper's.

## An interface plugged in again (2027-01-01)

The owner unplugged a UMC404HD from a release candidate and plugged it in again, three times. Once
it played by itself, once after *Restart audio*, and once not at all: for 49 seconds Windows listed
the interface and refused to open it, and the computer's own audio with it. The log names the
refusal: `RPC_E_CHANGED_MODE` ("cannot change thread mode after it is set"). FL Studio, open at the
time, showed the same words. Cantus had made one attempt, had said the interface was back, and had
stopped waiting for it.

1. **A call refused for its apartment is made again from the other one.** The patched cpal repeats
   it on a thread of the multithreaded apartment (`third_party/README.md`, round 52). Every opening
   takes that road: at start, by hand, in a recovery.
2. **The return of an interface is a recovery of its own** (`Why::Returned`), not one attempt on the
   window's thread: opened off it, and back only after two steady seconds like any other.
3. **Only as it was.** What it lacks is a moment. Going down the list could end with a longer buffer
   that worked because the moment had passed, and keep it in the interface's profile.
4. **Asked again after 2 s, 4 s, 8 s** and so on up to two minutes, and when the list of devices
   changes. Meanwhile the card says it is connected but not ready yet.
5. **A take on another device is not cut**: the interface is opened when the take ends.
6. **An output listed before its input** is opened again when the input is listed too.
7. ***Restart audio* with nothing open** is a recovery as well, so one refusal does not end it.

**The second test of the cable**, the same day, on the sixth candidate: the sound came back by itself in
3 seconds, on OUT 3-4 instead of OUT 1-4, and without the input, which Windows had refused with the
same words. Everything was right only when the device was opened again, 20 seconds later. Two faults:

8. **Point 1 did not cover the questions about a device's formats.** They were mended in a method that
   `cpal`'s own dispatch never calls, and the test called the mend directly. It asks now through
   `cpal::Device`, as the engine does, with Windows' refusal made where Windows makes it.
9. **The system's default moved while it was being opened.** Endpoints return one by one, so the default
   is for a moment whichever came first; a stream hears a change only once it listens. It now
   compares, at that point, with the default it was made for, and asks to be opened again.
10. Point 6 holds for the system's default input too, not only for one chosen by name.

Tests: `tests/audio_recover_e2e.rs` (the refusals, then the return; the take that goes on),
`tests/audio_setup_flows.rs` (the late input, *Restart audio*), `recover_tests.rs`, and
`cantus-engine/tests/wasapi_apartment.rs` for the apartment. What no test here can make is Windows'
own refusal: the owner's interface is the proof, in `docs/beta-checklist.md`.
