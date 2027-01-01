# ADR 0176 — A strip's input, by mouse, at a glance

**Status:** Accepted (round 46, `input-well`; the owner approved the look, §3 (A) and §4 (the offset) on 2026-12-07) · **Schema:** 97 ·
**Date:** 2026-12-06 · **Extends:** ADR 0025 (recording audio), ADR 0118 (record before or
after the effects), ADR 0018 / 0022 (delay compensation) · **Stands beside:** ADR 0024 (the
hand-drawn kit), ADR 0177 (a new look is a setting) · **Owner:** BACKLOG §6l.F item 43, asked
2026-11-20 and again 2026-12-04; `docs/round45/fl-answers.md` items 1 and 10; mock-up m1.

## Context

Putting a microphone on a mixer strip took four actions in three menu levels (right-click ▸
*Recording* ▸ *Input* ▸ the input), and only on a strip that already had a track; no strip
showed its input. FL Studio has the input menu at the top of every insert's panel, always in
sight, with the recording pickup (before or after the effects) left of it, the track delay
(FL: "an accurate time-offset delay for the selected track", grey when none, orange when
plug-in delay compensation set it, blue when set by hand) right of it, and the output at the
panel's foot. The owner: *"Configurable si el user así lo quiere, por default sin, y que salga
en el inspector del channel seleccionado así como en FL Studio."*

## Decision

### 1. The selected strip's input, always: one row

At the top of the insert panel (`views/mixer_inserts.rs`) and under the source in the
inspector's channel sheet (`inspector_record::input_row`), one row, `input_well::row::show`:

- **the pickup** — a drawn diagram: the signal as a line through a box (the effects) and the
  take's dot before or after it (red while armed). A click flips the recording track's
  `RecordTap` (ADR 0118; *before* is the default). Dimmed, with a tip saying why, on a strip
  that records nothing yet.
- **the input** — the input's name (the interface's channel name when set, else *In 1*,
  *In 1-2*), its level along the well's foot while armed; *(none)* in the quiet ink; a
  chevron. A click opens §2's menu.
- **the delay compensation** — a clock and the strip's own plug-in delay in ms: grey at 0,
  in the automation hue when the strip's effects delay it (FL's orange: compensated
  automatically). Its tip: what the strip's effects delay it by, what it waits for, and how
  far a take recorded here is moved back (the input and output latency, the plug-ins, the
  user's offset; after the effects, also the strip's own lateness). The numbers are the
  engine's: `Meters::strip_own` and `strip_wait` (frames, per strip, published with the
  meters from the processor's `strip_post` / `strip_arrive`).
- **the output** — at the insert panel's foot (FL's place), a field and its list: the master
  and every strip the routing allows. The inspector keeps its *Routing* section's output.

The master and a VCA have no row.

**A strip's input** is its *recording track's* (`input_well::rec_track`): the first track on
the strip with an input, else its first audio track. A strip has no input of its own; no
schema change for §1–§2.

### 2. One menu, grouped as FL's

`input_well::rows` builds it when it opens: a band *<device> · stereo* over the pairs, a band
*<device> · mono* over each channel, then *(none)* and *Channels & routing…*. The device's name
is the open input device's (a test's fake device names itself). An input another track
already records from (the same channels, or overlapping: *In 1* is taken by a track on
*In 1-2*) is drawn in the quiet ink with that strip's name at the right, and stays choosable
(two strips may record one input). The panel, the inspector, the strip's well and the strip's
right-click menu all show this list (the kit's menus gained `with_taken_rows`, additive).

### 3. A strip with no audio track (the integrator's word for the owner, 2026-12-06)

An input picked on a strip with no audio track makes, in one undo step (one `InsertTrack`),
an audio track on that strip with that input, armed, monitoring *Auto*, named after the
input, placed in the arrangement where the desk's order puts it. That holds for an **empty
strip** and for a **strip with only instrument tracks**: the audio track goes beside the
instrument, which keeps playing and keeps recording notes; the strip sums both, as FL's insert
sums its input with what is routed to it. *Rejected:* setting the input on the instrument's own
track (its recording would turn from notes to audio, a surprise); a new strip of its own (the
strip the user pointed at would not get the input). A bus or a return is an empty strip for
this rule; its well shows *—*. *(none)* on an audio strip clears its track's input; by ADR 0025's rule that track,
with no input and no audio, is no longer an audio track, so the strip reads as an instrument's
again and a later pick adds a new audio track beside it.

### 4. Delay compensation: shown, and an offset by hand (schema 97)

- **Shown:** the clock's figure is the strip's own plug-in delay — what its inserts delay it,
  compensated (every other path waits): grey at 0, the automation hue above (FL's orange).
  Its tip: that delay, what enters the strip waits, and how far a take recorded now is moved
  back (`RecordLatency::total`). The numbers are the engine's: `Meters::strip_own` and
  `strip_wait`, per strip, from the processor's plan.
- **An offset by hand** (FL's blue state; Cubase's, Logic's, Pro Tools', REAPER's and Studio
  One's track delay): `MixerStrip::delay_ms`, −100…+100 ms (`STRIP_DELAY_MAX_MS`),
  `#[serde(default, skip_serializing_if = zero)]`, `Command::SetStripDelay` with its exact
  inverse (merged while dragged), `migrate_96_to_97` writes nothing, `fixtures/v97.cantus`
  plays its first strip 12.5 ms later. A click on the clock opens it: the figures, the value
  typed (`+12.5`, `-3`, `−3 ms`), a bipolar bar (a drag; a double-click puts 0 back). The clock
  shows the offset in the accent while one is set.
- **How the engine plays it** (`processor_snap::compensate`, lines marked): the offset in
  frames (`round(ms × rate / 1000)`) changes only the plan.
  - A **later** strip (+d): its output and send lines are d longer than its target asks.
    Nothing else waits, so the total latency does not change.
  - An **earlier** strip (−a): it is waited for as if it left a frames later, so every other
    path is held back by a and the total latency grows by a. Its own lines are a shorter.
  - The strip's own tap (`strip_post`), the after-effects take and the keys it feeds are
    unchanged.
  - A take is moved back by the recording latency, which includes an earlier strip's a.
  - A freeze keeps the offset (it is the output line, after the render). A stem of the
    strip is its sound without the offset (written down as a known limit).
- **0 touches nothing**: the lines are those planned before, to the bit.

### 5. The well on every strip — a setting, off by default

Settings ▸ Appearance ▸ *Strip input well*: *No well* (default) | *On every strip* (`owner_look_more::InputWell`; a new mixer row `Row::Input` under the head, never in Compact; with it the head's own arm dot gives way to the well's, one arm key), with what it changes and a
live preview (ADR 0177 §7). Shown: under the strip's head, the arm dot and a well showing
*In 1*, *In 1-2*, *—* on an instrument's strip, *+ In* on an empty one, and a 2-px input meter
under it while armed (mock-up m1).

### 6. *Add inputs…*

In the mixer's **+** menu and the add-track menu: tick several inputs (mono or pairs, grouped as
§2), get one strip and one armed audio track per input, named after it — one undo step (a
`Command::Batch`). Free strips are used first, new ones added after the last.

## Consequences

- The meters carry two more arrays of `MAX_STRIPS` `u32` (2 KB); nothing allocates.
- The strip menu's *Recording ▸ Input* is offered on an empty strip too, through the same rule.

## What the tests hold

- `cantus-ui` `views/input_well_tests.rs` (9 tests):
  - what a strip is read as;
  - the menu's order, bands, taken rows (overlapping pairs too) and the no-device case;
  - a pick on an empty strip and on an instrument's strip, one undo step each, undone exactly;
  - a pick on an audio strip keeps its monitor and trim, and *(none)* follows ADR 0025's rule;
  - the pickup flips the tap;
  - *Add inputs…* makes one strip and one armed track per input (new strips past the free
    ones), one undo step;
  - the ticks come back pairs first.
- `cantus-ui/tests/input_well_e2e.rs`, through `CantusApp::assemble` with a fake interface of
  eight inputs (`EngineHandle::attach_fake_input`):
  - **Four inputs on four strips:** two free strips from the insert panel's menu, a pair by
    *Add inputs…* in the desk menu, one from the inspector on an instrument's strip. Each is
    one undo step, undone exactly (the id counter aside) and redone.
  - The inspector's pickup puts the new track after the effects.
  - A pass through the app's record button:
    - each before-the-effects take is its own input channel, frame by frame;
    - the four takes are placed alike and the recording latency is the 5-ms look-ahead's
      240 frames;
    - the after-the-effects take is the strip's insert output to the bit (as the master
      played it, 240 frames later).
  - The offset typed in the clock's popover is one undo step.
  - The strip well's setting is chosen in Settings ▸ Appearance, the desk draws it, and it
    is kept across a restart.
  - Run five times in a row: green each time.
- `cantus-engine/tests/strip_delay.rs`:
  - 0 ms touches no sample, offline and live, and asks no latency;
  - a later strip is its own signal exactly 120 frames later at blocks of 64, 333, 512 and
    1024, and makes nothing wait;
  - an earlier lead equals a later bass, to the bit, with the latency moved by 120 frames
    (4 800 at −100 ms);
  - offline equals real time at irregular blocks;
  - an earlier strip moves a take's plug-in latency by as much, and a later one does not.
- `cantus-project/tests/schema97.rs`: every older fixture reads 0 ms; v97's offset is kept,
  and only the strip that chose writes it.
- `cantus-core/tests/undo_invariants.rs` `strip_delay_undo_and_redo_among_the_others` (marked
  `r46:input-well`): in range, clamped, refused for not-finite and for a missing strip; undo
  all and redo all exact.

## The owner's answers (2026-12-07)

I0 and I1 as built; I2 A (an audio track beside the instrument); I3 the manual per-strip
offset, built. He asked whether the input row is excellent and how many inserts a strip takes:
ten today, fixed. The answer and what follows are in `docs/round46/owner-answers.md` and
BACKLOG §6l item 56 (inserts that grow, and an input row with room).

## In the inspector's card look (2027-01-01)

Round 51's card had moved the row into a folded tile, «Pre FX · Latency», and left at the top a
grey «None», the strip's *source*. On the rehearsal of beta.26 the owner, with an interface of four
inputs open, took that «None» for the input and could not choose one. Now:

- a free strip and an audio track's strip keep the row in sight, right under the card
  (`input_well::up_front`);
- a strip nothing plays into shows no source at all;
- where an instrument or other strips already play, the tile stays and says «Input · Latency».

`input_well_e2e`'s `a_free_strip_s_input_is_in_sight_in_the_inspector` is his case.
