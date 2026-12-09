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

**The look** (§6; the owner's word came on 2026-12-08, below): the mock-ups in
`docs/round47/inserts/` — the panel growing slot by slot (*Grow*) with two-line (A) or
labelled (B) input rows, and the
original ten slots. Both are settings in Settings ▸ Appearance with live previews
(`views/appearance_shows_inserts.rs`); the default is **Grow + two lines (A)**;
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
`audio_setup/{names,apply}.rs`, `examples/shoot_inserts.rs`. The whole-words pass (below):
`kit/shell.rs`, `views/fx/{saturator,discrimen,frame}.rs`, `tests/ux_sweep/mod.rs`.

## The whole-words sweep (the integrator's third ask)

`ux_whole_words` failed with 40 cuts in Spanish on Fervor, Translatio and Discrimen. The
cause was the sweep, then the faces: `Rig::reset` never reset the project, and every effect
view added its unit to Bombo. Under the old cap of ten, every view after the strip filled
opened the tenth insert, so these three faces were never looked at. Now each effect view
opens its face on the first track's chain as the demo opens it (`Rig::home_chain`), and
`EffectAt("translatio", 12)` keeps a face past ten as its own case. The faces keep their
looks; only the room changed:

- **Fervor**: the tone, crush and output cells are as wide as their whole words
  (`controls::fit_width`), and the output column is as wide as the channel switch's three
  words (`segmented::label_need`). The window is 1100 wide (`frame::designed_size`).
- **Discrimen**: the parts' cells are as wide as «COMPRESIÓN» and «INCLINACIÓN». The
  detection card gives them its spare room, so the window keeps its size.
- **Translatio**: the window is 1100 wide. The shell's dimmed context now gives way to a whole
  preset name where the name, its context and the preset don't fit together
  (`kit::shell::give_way`). Before this, insert 12 read «Predetermin…».

The before and after pictures (Spanish, Night, 100 %) are `inserts/face-*.png`.

## The look, as the owner chose it (2026-12-08)

His answers are in `owner-answers.md`, and ADR 0181 §6 has the full account:

- **N1, the slots**: *Grow with the chain* (A) is the default and *Ten slots* (B) is a setting.
  His third option, *Inspector only*, is also a setting. With it the panel keeps its head, its
  input row and its output, and where the slots began, one row says «3 inserts, in the
  inspector». A click on that row shows the inspector.
- **N2, the input row**: two lines (A) is the default; labelled (B) and one line (C) are
  settings, and the Appearance tiles follow his order.
- **N3, the words**: as recommended, and already built.

The pictures are in `inserts/looks/`: every look in both languages, both themes, at 100 and
150 %. The panel is `panel-3-<slots>-<row>…`; the inspector with each row look is
`inspector-3-inspector-<row>…`. The Settings rows are `inserts/settings-*`. Two new
end-to-end tests cover this:

- `inserts_looks_e2e.rs`: each look is chosen by its preview, reads as it says, and is kept
  across a restart.
- `inserts_mouse_e2e.rs`: an 11th and a 12th insert are added with the panel's empty slot and
  the picker. The real engine plays through both (muting either one silences the strip), and
  Ctrl+Z takes each one back in one step. It passed 10 of 10 loops.

## The Appearance page fits (the integrator's fourth ask)

At 125 % on a 1920-wide screen the third tile of a look row (the top bar's numbers, the input
row, the insert slots…) ran past the page's right edge, cut; on a 1366-wide screen more did.
The cause was egui's, and it cascaded: a wrapping row inside a column inside a row has no
right edge to wrap at, and once one row ran past the page, egui widened the room it gives
every row after it, so the notes under them were laid wider than the page too.

- **Tiles wrap** (`appearance_preview::laid`, shared by `tiles` and the knob combinations):
  the tiles go on as many lines as the page's width holds. A tile wider than all the room
  there is (a wide title-bar tile at 200 % on a 1366 screen) puts its row in a sideways
  scroll.
- **The page's width is the page's**: Settings lays each page `within_page` of its own
  width. Tiles, notes (`wrapped`) and segmented choices measure their room from it, not from
  the room egui has widened.
- **Segmented choices fit** (`segmented_fit`, used by every segmented choice of the Settings
  pages): narrower where the page is, never narrower than their words. When the words can't
  all fit on one line, they go on two or more lines, as even as they can be, with one
  choice across them (Arcus's *Held by*: six words, cut at every size before). They scroll
  only when not even one word fits.
- The picker-cards row's tiles are taller (`CARD`, 164 × 96), so «Comprimo» on the card
  reads whole.
- `shoot_polish --tall` drags the Settings window to the screen's foot. With
  `CANTUS_SHOT_H`, the whole page is judged at a user's width, with no scroll edge cutting a
  word. A Settings case is judged in its own window. The checker now reads a «…» written
  inside a note ("C D E… o Do Re") as the note's own words.
- Test `appearance_tiles_fit`: it failed on the old one-line layout, with tiles of most rows
  past the page. Through `CantusApp::assemble`, at 1366 and 1920 × 100/125/150 % in English
  and Spanish, every tile lies inside the page, and nothing laid on the page runs past its
  right edge (`take_spill`). Some row wraps, and at 1366 × 200 % a row scrolls inside the
  page.
- Two rows that weren't tiles also ran past the page at 1366 × 150 %, and were shapes the
  checker can't see. The rudiments row now puts its preview under the choice, and the
  taskbar icon's colours go as many to a line as the page holds.
- Two older tests assumed one line per row, so the page is longer now.
  `appearance_settings_e2e` looks 520 pt below a row's name for its tiles (it was 260; four
  wide tiles go one to a line). `looks_e2e` gives a word up to 200 wheel turns to come into
  view (it was 60).
- The display checker ran on 24 whole-page shots of Settings ▸ Appearance: 1920 and 1366 wide
  × 100/125/150 %, en/es, night/paper. It found 0 cuts and 0 collisions. With the tiles fixed
  but nothing else, it still found 28 to 30 cuts per width: Arcus's *Held by* and the
  picker card's «Comprimo». What remains is in the previews' own pictures: 66 contrast findings (the card's
  «CANTUS» vendor, a curve's red numbers, the «Default» tag) and 12 crossed findings
  («−3.2 dB» on its curve). They were already there, and none is a cut. Pictures:
  `docs/round47/inserts/appearance-fit-{1920-es-125,1366-paper-es-150,1366-en-100}.png`
  (the window, at half size).

## Left

- ~~**`slate_window_golden` needs blessing on the integrated tree.**~~ Blessed by the
  integrator in `3ab7a3610`. The owner's A, two lines,
  makes the inspector's input row one line taller in all six windows (3.2 % of pixels at
  night, 5.7 % on paper). It isn't blessed here, as the integrator asked.
- ~~**`tools/test/ui-batches.sh`** is the integrator's to run on the integrated tree.~~ Run
  in the whole suite (`docs/round47/integration.md`).
- **His interface** (owner-only): the *Ronda 47* checklist items, never ticked here.
- ~~`get_mixer` reports a strip on a device output as going to the master~~: fixed by the
  integrator — `output` reads `{"device": "3-4"}` (`tools_device_out.rs`).
- CoreAudio's per-element names and JACK's aliases are not read (cpal does not expose them).
