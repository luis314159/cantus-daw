# Round 46 — `input-well`: a strip's input, by mouse, at a glance

Branch `r46/input-well` (from `r46/contract` 20237c0c9). ADR 0176, schema 97. BACKLOG §6l.F
item 43; the owner's answers in `docs/round45/fl-answers.md` items 1 and 10; mock-up m1.

## What was built

1. **The selected strip's input, always** (FL's insert panel). The row is
   `views/input_well_row.rs` (`row::show`), painted in two places: at the top of the insert
   panel (`views/mixer_inserts.rs`) and, full width, under the source in the inspector's
   channel sheet (`inspector_record::input_row`, one marked call in `inspector_channel.rs`).
   It holds:
   - **The pickup.** A drawn diagram: a line through a box (the effects) with the take's dot
     before or after it, red while armed. A click flips the recording track's `RecordTap`
     (ADR 0118); before the effects is the default.
   - **The input.** The input's name, with its level along the foot while armed.
   - **The delay compensation.** A clock with the strip's own plug-in delay, from the new
     `Meters::strip_own` / `strip_wait`. A click opens the offset (item 6).
   - **The output** at the insert panel's foot (FL's place), with its own list.

   The master and VCAs have no row.
2. **One grouped input menu** (`views/input_well.rs`, `rows` / `menu`). Its layout:
   - a band *<device> · stereo* over the pairs and a band *<device> · mono* over the channels;
   - the user's channel names;
   - an input another track records from, in the quiet ink with its strip's name (still
     choosable; overlapping pairs count);
   - *(none)* and *Channels & routing…* at the foot.

   The same list is used by the panel, the inspector, the strip's well and the strip's
   right-click *Recording ▸ Input*, which an empty strip now offers too. The kit's menus gained
   `kit::menu::with_taken_rows`, additive and marked.
3. **The well on every strip.** It is a setting, off by default: Settings ▸ Appearance ▸
   *Strip input well*, "No well" or "On every strip", with a live preview painted by the desk's
   own painter (`owner_look_more::InputWell`, `appearance_shows::input_well`). When on, a new
   mixer row `Row::Input` sits under the head (Wide and Large; never Compact). It holds:
   - the arm dot, which replaces the head's own dot so there is one arm key;
   - a well: *In 1*, *In 1-2*, *—* on an instrument's strip, a bus or a return, *+ In* on a
     free one;
   - a 2-pt input meter while armed.

   No word is ever cut: a channel's own name falls back to *In 3*, *+ In* to *+*, and the
   chevron gives way first. After the integrator's review (strip 12's *Ent 3-4* was blank),
  the fallback runs to the numbers (*3-4*), then the first number (*3*), then the chevron
  alone. `every_input_says_something_whole_in_the_narrowest_well` walks all 16 channels and
  8 pairs, with and without names, at the Wide strip, 100 % and 125 %, English and Spanish. `RowSet` went from u16 to u32 because the u16 was full; old saved
   values read the same.
4. **An input picked on a strip with no audio track** (an empty strip, a bus, or a strip with
   only instruments) makes an audio track on that strip, in one `InsertTrack` (one undo step).
   The track is armed, monitors on *Auto*, is named after the input and gets a mic icon. It is
   placed in the arrangement where the desk's order puts it. The instrument's own track is left
   untouched (ADR 0176 §3).
5. ***Add inputs…*** in the desk's ▾ menu (a tick list that stays open) and in the
   arrangement's add-track menu (its tick list replaces the list in place). Tick inputs, then
   *Add n audio tracks*. Each input gets one strip and one armed audio track, named after it.
   Free strips are used first, in desk order, and new strips are added after them. It is one
   `Command::Batch` (`cmd.add_inputs`).
6. **The strip's offset by hand** (schema 97, ADR 0176 §4).
   - Model: `MixerStrip::delay_ms`, −100…+100 ms, and `Command::SetStripDelay` (exact inverse;
     merged while dragged; `freeze_guard` treats it as a mix change).
   - Engine: in `processor_snap::compensate` (marked lines). A later strip's output and send
     lines get longer. An earlier strip is waited for, so every other path is held back, and
     its own lines get shorter.
   - UI: the clock's popover shows the figures, a typed value and a bipolar bar
     (double-click for 0). The clock shows the offset in the accent while one is set.
   - Migration `migrate_96_to_97`, fixture `fixtures/v97.cantus`, and its own undo fuzz.
7. **The first start and the manual point to it.**
   - `devices.first.ready` (*Armed on input n…*) now names the strip's input menu and *Add
     inputs…*; the line is marked in `devices.{en,es}.txt`.
   - The manual's §4 has a new section *An input on a mixer strip, and several at once*, in
     English and Spanish.
8. **Fake devices tell the truth.** `EngineHandle::attach_fake_input(processor, consumer,
   channels, name)` makes the handle report the device as a real one is reported, so the menus
   list what the engine has. The cantus-ui test harness and the e2e use it.
9. **Tools** (DEVELOPING §4):
   - `examples/shoot_input_well.rs` with `--crop` and `--map`, and `tools/input-well/shots.sh`;
   - `examples/input_well_check.rs` and `tools/input-well/check.sh list | record 1,2,3-4`. They
     run on the real driver the settings name and never write the user's files. This is for the
     integrator's duplex check; I did not run it on a driver.

## Tests (Windows, all with `RUSTFLAGS=-D warnings`)

- **cantus-ui, the whole crate in batches** (`tools/test/ui-batches.sh`): 440 binaries, 3 334
  passed. The 6 failures were `slate_window_golden`: the inspector's new input row moves every
  section under it down one row, an intended change. They were re-blessed and looked at (the
  test's header says so) and now pass 6/6. **The integrator re-blesses again if another branch
  also moves these windows.**
- `input_well_e2e`: 2 tests, both green 5 runs in a row (to the sample before the effects, to
  the bit after them, every gesture one undo step).
- Lib: 739 passed, including `views::input_well` (10).
- cantus-engine:
  - `strip_delay`: 5 new tests, green;
  - `pdc`, `pdc_lazy`, `record_tap`, `recording`, `recording_latency`, `null_tests`,
    `rt_memory`: green.
- cantus-project: whole crate green.
  - `schema97` is new.
  - The newest-fixture tests now point at `v97.cantus`.
- cantus-core: whole crate green, including `strip_delay_undo_and_redo_among_the_others`.
- **Clippy** `--all-targets -D warnings` on cantus-core, cantus-engine, cantus-project and
  cantus-ui: clean.
- **rustfmt** `--check`: clean on every changed file.
- **The display checker** (`tools/shots/check_displays.py`, ADR 0175) on the 48 + 8 shots: no
  finding on this round's words. The *+ Ent* cut is gone: the well falls back to *+* and then
  drops its chevron before a word is cut. The findings that remain are on what was there
  before: the strips' M/S keys, the insert panel's empty *Slot n*, and the kit menus' band
  headings at 4.1:1. In the menu and popover shots, the rows a popup covers are reported as
  covered.

## Verified only in emulation

- Every input, take and level: a fake 8-input device driven by hand. No real interface, driver
  or microphone was used, and no ASIO driver was loaded.
- The pictures come from the CPU renderer, not a screen.
- `tools/input-well/check.sh` (list / record on the real driver) was written and builds, but
  I did not run it. It would open the driver the settings name, which may be ASIO.
- Not done: no MCP tool for the input or the offset. The mixer's **+** key still adds a strip
  directly; *Add inputs…* is in the desk's ▾ menu and in the add-track menu (the integrator's
  OK).

## Left (owner only)

- His interface in the menu (ASIO and WASAPI, his channel names), and a band recording several
  inputs at once (`docs/beta-checklist.md`, *Ronda 46 — input-well*).
- His look at the panel, inspector, menu and well pictures (`docs/round46/input-well/`), and at
  the offset popover.
