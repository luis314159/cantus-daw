# Round 47 — `inserts`: as many inserts as a strip needs, an input row with room, a strip straight to the interface

Branch `r47/inserts` · ADR 0181 · schema 101 (`fixtures/v101.cantus`) · locale areas
`inserts.*`, `input_well.*` · BACKLOG §6l item 56 (the owner's question I0) and its addition of
2026-12-08 («Añádelo»: a strip's output to the interface's outputs) · pictures in
`docs/round47/inserts/`.

## What was built

**No fixed chain length** (ADR 0181 §1–§2). `MAX_INSERTS` is 256, a sanity bound: the add
command refuses the 257th, and every door that said ten (the menus, the clipboard, the keys,
the agents' units, DAWproject, the MCP schemas, the strings) follows it. The engine's
per-insert state lives in boxes sized off the audio thread (`chain_room.rs`): ten places per
slot to start (a song of chains of ten or fewer costs what it did), a longer snapshot sent
behind `EngineMessage::ChainRoom` and adopted between passes, the old room handed back to the
UI thread to drop; a snapshot without its room waits, the one before it playing on, and asks
once. Offline renders, freezes, stems and forks hold their room up front.

**Schema 101** (§3). A project with a chain past ten does not open in an older Cantus, which
would play ten and index ten tiles; the migration writes nothing. `fixtures/v101.cantus` holds
a twelve-insert strip (two latent, one bypassed, one at half mix) and that strip on the
interface's outputs 3-4.

**The profiler** (§2) times and blames every insert in its own place, at any length — its room
carried by `ChainRoom`, allocation-free.

**The interface's own channel names** (§5b): ASIO's `ASIOGetChannelInfo` names for inputs and
outputs, read from the driver the device already holds (CANTUS PATCH in asio-sys and cpal;
never loading a driver), carried by the handle; the user's names from *Channels & routing…*
first; WASAPI, CoreAudio, ALSA, JACK, PipeWire name none here — «Ent n» / «Sal n».

**Agents** (§5): `get_strip_inputs` / `set_strip_input` (the input well's grouped list; an input
by index or name, `offset_ms`, one undo step), `set_track`'s input and offset through
`ToolHost::strip_input`, `get_strip_outputs` / `set_strip_output`; the insert tools' schemas at
the bound. The tools-list golden re-blessed on purpose each time (only those tools added).

**A strip straight to the interface's outputs** (§7, the owner's addition): a strip may play
into a stereo pair or a mono channel of the interface besides the master or another strip.
- The model: `MixerStrip::device_out`, `SetStripDeviceOut` (exact inverse, undo-fuzz arm);
  `SetStripOutput` leaves a device output, so every older routing path — the mixer's *Output*
  submenu, the desk's Ctrl gesture, a cable's drag, the matrix, the recorder's send, MCP
  `set_strip` — routes the strip where it says, one undo step.
- The engine: the strip's sum added at its channels after the master strip and the click,
  several strips summing; delay compensation lands it with what the master plays (its chain's
  latency), the master waiting for a later one; a device without the output plays it on the
  master and counts it (`outputs_fallen`); only the device's processor plays device outputs —
  a mixdown, a stem, a freeze, a fork play the strip on the master, whatever pair it names;
  outputs 1-2 kept aside past the callback's routing, so the master's pair and the **cue**
  carry the master's mix without them. Allocation-free.
- The menu, at the insert panel's foot and in the inspector (`views/strip_outs.rs`, today's
  kit; the panel's look waits for its redesign), and in the mixer's right-click *Output*
  submenu: *Master*, the strips, then the interface's pairs and channels by name, the one
  played ticked, a taken one dimmed with the strip that takes it (sharing sums). The panel's
  list is fitted to the window and scrolls (a 32-output interface: ~50 rows), as the input
  row's input list now is — `docs/round47/inserts/output-menu-32-{en,es}{,-paper}-200.png`.

**The look** (§6, pending the owner's word): the mock-ups in `docs/round47/inserts/` — the
panel growing slot by slot (*Grow*) with two-line (B) or labelled (A) input rows, and the
original ten slots. Both are settings in Settings ▸ Appearance with live previews
(`views/appearance_shows_inserts.rs`); the default is the recommended **Grow + Lines (B)**;
*Ten slots* and *One line* stay choices.

## Tests (Windows; see the round's report for the counts of the last run)

- Core: `long_chains.rs`; the undo fuzz with chains past ten and the device-out arm;
  `device_out_routes.rs` (3: `SetStripOutput` and the plans leave the device, the inverse
  puts it back, the gesture not "already there"); `snapshot::tests::every_strip_with_audio_keeps_its_device_output`.
- Project: `long_chain_file.rs` (the v101 fixture; a device output saves and opens, an older
  file has none), `dawproject_long_chain.rs`.
- Engine: `long_chains.rs` (32 inserts at every block size to the bit, offline = real time,
  pool = serial, grown while playing, a lost room asked once); `rt_memory.rs`
  (`thirty_two_inserts_never_allocate`, growing ten → eleven while playing,
  `strips_into_device_outputs_never_allocate`); `profile.rs` (the 20th of 32 blamed at 20,
  a majority check — RELEASING L3); `device_outs.rs` (8: null, the sum to the sample,
  compensation, the fallback, the mixdown for every pair and channel through the master's
  chain to the bit, outputs 1-2 when the master moves, the cue without them); `stems.rs`;
  `input_names.rs`.
- AI: `tools_device_out.rs` (`set_strip`'s `output` off a device output, one undo step).
- UI: `inserts_outputs_e2e.rs` (through `CantusApp::assemble` on a fake eight-output
  interface: the menu, the command, the engine, the fallback, the MCP tools);
  `inserts_agent_inputs.rs`; `inserts_long_e2e.rs`; `views/mixer_menu_outs_tests.rs` (3: the
  *Output* submenu's rows and ticks, every menu route, the desk's gesture); the looks'
  defaults (`owner_look_more`), i18n.
- Shots: `cargo run -p cantus-ui --example shoot_inserts -- <dir> panel|inspector|output-menu
  [--outs=32] …`.

## Verified only in emulation

- Every device output ran on a fake interface (`EngineHandle::set_fake_outputs`, 8 or 32
  outputs) or a processor played by the test at 2–10 channels; no real driver was opened.
- The driver's channel names for outputs (the ASIO patch) are compiled and linted, not read
  from a real interface; the input names likewise. The KATANA's driver is installed here with
  its amp unplugged and was never opened.
- The owner's checks are in `docs/beta-checklist.md` (*Ronda 47*): the channel names of his
  interface, and a strip straight to its outputs 3-4 heard there in time with the master.

## Files outside the brief's list

`cantus-core`: `audio.rs`, `lib.rs`, `model.rs`, `snapshot.rs`, `command.rs` (`SetStripDeviceOut`,
`SetStripOutput` leaving a device output), `routing.rs` (`route_check`), `freeze_guard.rs`
(the new command's arm, before this pass). `cantus-engine`: `processor.rs`, `processor_outs.rs`
(new), `processor_snap.rs`, `graph/master_run.rs`, `listen_fork.rs`, `devices.rs`, `backend.rs`,
`routing.rs`, `messages.rs`; `tests/stems.rs`, `tests/rt_memory.rs`. `third_party/cpal`'s
ASIO `device.rs` and `asio-sys` (CANTUS PATCH). `cantus-ui`: `views/input_well_row.rs`,
`views/mixer_parts.rs`, `views/inspector_sends.rs`, `views/owner_look_more.rs`,
`audio_setup/{names,apply}.rs`, `examples/shoot_inserts.rs`.

## Left

- **The owner's word on the look** (§6): Grow + Lines is the default until he picks; then the
  e2e that adds an 11th and a 12th insert by mouse, hears them and undoes them, the look built
  to his pick, `tools/test/ui-batches.sh`, and `slate_window_golden` re-blessed if the
  inspector's «n / 10» → «n» moves it.
- **His interface** (owner-only): the *Ronda 47* checklist items — never ticked here.
- `get_strip` reports a strip on a device output as going to the master (its `output`); the
  device output is in `get_strip_outputs`.
- CoreAudio's per-element names and JACK's aliases are not read (cpal does not expose them).
