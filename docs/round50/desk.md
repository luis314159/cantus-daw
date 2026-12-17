# Round 50 — desk: an interface that stops, Monitor on the strip, the community

Branch `r50/desk`, from the brief `desk-brief.md`. Boards: `design/audio-stops`,
`design/monitor-A`, `design/about`. Pictures of what was built: `desk/`.

## 1 · An interface that stops (ADR 0192)

A recovery replaces the one blind restart of round 37 (`auto_restart`).

| Where | What |
|---|---|
| `cantus-ui/src/audio_setup/recover.rs` | the state machine: the ways, what "works" means, the listening; no device and no clock in it |
| `…/recover_open.rs` | opens devices on a thread of their own; `Script`, a made-up machine, for tests and pictures |
| `…/recover_run.rs` | once a frame on the app: the take first, then what the machine asks |
| `…/recover_text.rs` | the words, the steps that apply, the report and what is taken out of it |
| `views/audio_recover.rs` | the card |
| `cantus-engine/src/device_check.rs` | the plain shared stream behind "Windows gets no sound from it either", and `start_exactly`, which never falls back to another device |

The chip and its popover say the same as the card and offer the same; the popover's *Restart
audio* starts the same recovery.

**Never an ASIO driver whose interface is gone.** In a normal session on ASIO nobody has listed the
devices when one stops, and the driver's name (*UMC ASIO Driver*) is not the interface's
(*UMC204HD 192k*). So one that ran on ASIO is looked for first, with the card up (*Making sure it
is still connected…*): the list is asked for and nothing is opened until it comes.

| What the list says | What Cantus does |
|---|---|
| the interface is there | goes down the ways; the opening thread looks once more just before its driver is loaded |
| it is not | it was unplugged: said so, waited for, opened when it returns |
| nothing, for 12 s | its ASIO driver is ruled out and the card says why; *Try again* looks again |
| no device ever matched the driver | a wrapper (ASIO4ALL, FlexASIO) is opened as before; any other only while no interface has left since it was opened |

By the way, an interface on ASIO is now known by its own name before any scan: its channel names
and its *disconnected* card were missing until the audio setup had been opened once.

**What differs from the board, and why**

- **"Another driver mode" is the other driver.** Our audio library opens WASAPI shared and
  event-driven only: there is no exclusive or polling mode to try. The fourth way is the
  interface's own ASIO driver when it was on WASAPI, and WASAPI when it was on ASIO.
- **Step 3, *Try another driver***, is shown only when the interface has an ASIO driver here that
  was not among the ways already tried. Otherwise it says *Update its driver*, with the maker.
- **A ✕ on the card.** The board has none; the brief lets the user cancel. While it tries, ✕ stops
  it; afterwards it puts the card away.
- ***Use the speakers*** reads *Use another output* when the computer has no audio of its own, and
  is not shown when there is nothing else to play through.
- **The report is in English** in both languages, as the bug form it is pasted into.
- The card's text sizes are the kit's roles, not the board's exact points.

**Worth knowing**

- A device that stops while nothing moves on screen is noticed at the next drawn frame: at rest
  Cantus draws none (ADR 0106). While it plays or records there is always a next frame.
- An ASIO driver belongs to the thread that loaded it, so opening one still holds the window for as
  long as the driver takes, as when it is chosen by hand. Everything else is off that thread.
- An interface whose ASIO driver has nothing of its name (no word in common with what the system
  calls it) and that is unplugged is said to be disconnected, by its driver's name, and Cantus cannot
  tell when it returns: it is opened again by hand. Guessing would mean loading its driver.

## 2 · Monitor on the mixer strip

Headphones beside M and S on every strip fed by a track with an audio input, and on no other
(`views/mixer_monitor.rs`). Grey *No*, green with an A *Auto*, filled green *Yes*; a click goes
round them, a right click opens the three with what each means. Several tracks on one strip are
set together, in one undo step. The drawing is the kit's, one for each device size
(`kit/glyph_monitor_data.rs`). It is also in the strip's menu (*Recording ▸ Monitor*) and can be
learnt from a controller, as M and S: thirds of a knob are No, Auto and Yes.

**What differs from the board, and why**

- **Tracks that differ** (the board has no such strip): half of the headphones lit; the hover names
  each track's mode; the menu checks none and says so. A click sets them all to *Auto*, the mode a
  new track has and the one that cannot surprise with feedback.
- **A Compact strip has no A**: thirty points hold three keys and no fourth letter. There, green
  without a key is *Auto* and the green key *Yes*; the hover says it in words.
- The modes are named as the inspector names them.

## 3 · The community in *About*

A band after *Help and feedback*, before the credits (`views/about_community.rs`): the name, what
it was, the version, and *Missing something? Tell us on GitHub*. A name opens its GitHub page. With
nobody in the table there is no band. `tests/about_community.rs` fails when the table in code and
the *Shipped* table of `COMMUNITY.md` differ by a word. `@kurotansan` moved there from *On the way*
with 0.1.0-beta.25: **if the notes between tracks do not ship in beta.25, both must say so.**

One thing differs from the board: its heading is the dialog's own, like the sections around it, and
not the board's dark band.

## Pictures (`desk/`)

Made by `cargo run -p cantus-ui --example shoot_audio_recover -- <dir>` and
`… --example shoot_strip_monitor -- <dir>`, and looked at beside the boards.

| Files | What |
|---|---|
| `recover-*-0-finding-es` | on ASIO, making sure it is still connected |
| `recover-*-1-trying-*`, `2-back-*`, `3-silent-*` | the board's three states; `-75` and `-200` are the window's scale |
| `recover-*-3-plays-es`, `3-unfound-es` | Windows does get sound from it; the devices were never listed |
| `recover-dark-window-es`, `popover-*` | the card in the window, the chip's popover saying the same |
| `monitor-*-{large,wide,compact}-*` | No, Auto, Yes, and tracks that differ (*Palmas*); the right button's menu |
| `about-*` | the community's band |

What looking at them corrected: on a Compact strip the green key was narrower than the headphones
and the cups stuck out of it. Now M and S give them the room.

## Tests

On Windows, on this branch. Passed / failed / ignored:

| Run | Result |
|---|---|
| `cantus-core` `--lib` and `undo_invariants` | 817 / 0 / 0 |
| `cantus-project`, whole | 276 / 0 / 1 |
| `cantus-engine` `--lib` | 280 / 0 / 10 |
| `cantus-ui` `--lib`, filter `audio_setup:: i18n:: glyph mixer about docs` | 97 / 0 / 1 |
| `audio_recover_e2e` · `strip_monitor_e2e` · `about_community` (one per feature, through `assemble`) | 4 · 5 · 3, none failed |
| `audio_setup_flows` (with the ASIO driver and its late, empty or missing list) | 13 / 0 / 0 |
| `about` `at_rest_e2e` `audio_setup` `audio_setup_first` `desk_mixer_e2e` `device_ux` `kit_lint` `locale_isolation` `mixer_desk` | 92 / 0 / 0 |
| `clipboard` `controllers_review3` `controllers_review4` `gain_staging` `header_text_size` `mixer39_e2e` `mixer_bands_e2e` `mixer_targets` `mixer_vca` `recovery_flows` `topbar_menus_sizes` | 124 / 0 / 1 |
| clippy `-D warnings`: the four crates' libraries, the four test files and the examples of this work | clean |

**Not verified**

- **No real device was opened**, by order: neither the opening thread with real WASAPI or ASIO, nor
  a real interface that dies, nor the plain stream's verdict on one. The steps are in
  `docs/beta-checklist.md`, *Ronda 50*.
- **Linux and macOS were not built** (`tools/wsl/check.sh` is still to run on the merged tree).
- Neither the whole `cantus-ui` suite nor the engine's integration tests were run here.
- The browser opening a profile: the test sees the address asked for, not a browser.

## Outside this builder's files

All small and additive, marked `r50:desk`.

- `cantus-engine`: `backend.rs` and `devices.rs` (the device's own rate and the buffers it takes, and
  the mark of a test's pretend device), `recorder.rs` (finishing a take does not wait for a device
  known to be dead), `lib.rs`.
- `cantus-core`: `controller.rs`, `MappingTarget::StripMonitor`.
- `cantus-project`: **schema 106**, with 105 left to the notes between tracks as an empty step: the
  merge puts that step in its place. `fixtures/v106.cantus`.
- `cantus-ui`: `app.rs`, `i18n.rs`, `docs.rs`, `controllers.rs`, `controllers_input.rs`,
  `kit/glyph_mixer.rs`, `audio_setup/interfaces.rs`.
- `COMMUNITY.md` and the manual in both languages.
