# ADR 0181 — As many inserts as a strip needs, and an input row with room

**Status:** Accepted (round 47, `inserts`; §1–§7 built; §6's looks as the owner chose them on
2026-12-08, provisional for the design-first redesign, BACKLOG §6o item 59) ·
**Schema:** 101 · **Date:** 2026-12-08 · **Extends:** ADR 0005 (the audio thread), ADR 0107
(slots provisioned off the audio thread), ADR 0021 (DAWproject), ADR 0176 (a strip's input) ·
**Stands beside:** ADR 0177 (a new look is a setting) · **Owner:** BACKLOG §6l item 56; his
question I0 (`docs/round46/owner-answers.md`): *"cuantas inserciones se pueden poner en un
canal? fl studio 26 admite ilimitados, despues de un punto agregas slots nuevos uno por uno"*.

## Context

A chain held ten inserts. `cantus_core::model::MAX_INSERTS = 10` capped the add command, the
key routing, DAWproject's reader, the MCP tools and every menu; the engine held fixed arrays of
ten per chain (`MAX_EFFECTS_PER_TRACK`) in the strip and master states, the plan, the profiler
and the scene's ramps. FL Studio's 2026 mixer adds slots as they are needed (its manual: "up
to 25 per track"); Bitwig, Studio One, Logic and REAPER have no small limit. The owner asked
for FL's behaviour and found the input row unworthy (eight empty slots, «Ent 1» unnamed, the
pickup an icon without a word, the clock a bare «5.0 ms»).

Two things the round found:

- **The ten were already passed.** The schema-72 fixture (the effects side round) holds a strip
  with twenty inserts, written straight into the model; nothing on load enforced ten.
- **An older build mishandles a long chain.** beta.22's engine plays a chain's first ten and
  drops the rest without a word (`take(MAX_EFFECTS_PER_TRACK)`), and its channel sheet indexes
  `[Rect; 10]` by insert — an index out of bounds on the eleventh.

## Decision

### 1. No fixed length in the model; a sanity bound only

`MAX_INSERTS` is **256**, a sanity bound, never a taste: the add command refuses the 257th
(`TooManyInserts`), the same check every door already makes, so the menus, the clipboard, the
keys, the agent's units and the MCP schemas follow without a change of their own. Why a bound
at all: a chain's room is held by every strip slot (§2), so 256 bounds the worst case at
≈ 5.6 MB of per-insert state, and no real chain comes near it (FL stops at 25). Every string
that said "ten" now says the bound (`inserts.full`, `routing.refusal.no_room`, `effect.full`,
`get_project`'s description).

### 2. The engine's room for chains, made off the audio thread

Every per-insert array of a strip or the master (bypass, mix, key, key-before, the note source,
the listener, the dry line, the low-latency switch, and the vector its units sit in) is a
boxed slice sized when it is built (`chain_room.rs`). Every strip slot (256) and the master
start with **ten places** (`START_CHAIN`) — a song of chains of ten or fewer costs exactly what
it did. When a snapshot holds a longer chain than the engine has room for:

- the application's handle sends `EngineMessage::ChainRoom` **ahead of the snapshot**: room for
  every slot, sized `room_for(longest)` (the next power of two, so a chain grown one insert at a
  time asks a few times, not each time);
- the processor swaps it in **between passes**, moving what each chain holds into the new boxes
  (copies and swaps, allocation-free), and hands the old room back
  (`EngineEvent::GarbageChains`), dropped on the UI thread;
- a snapshot that arrives without its room (a full queue) **waits, the one before it playing
  on**, and the engine asks once (`EngineEvent::ChainNeed`) — as a snapshot waits for its slots
  (ADR 0107). Offline renders, freezes, stems and listening forks provision it in
  `hold_parts_for`.

One room for every slot, not per strip: strips move between slots as songs change, so each
slot holds the longest chain the song has; one 32-insert chain costs every slot 32 places,
≈ 0.7 MB in all. The room never shrinks while the engine lives (a chain may grow again).

What stays fixed, independent of a chain's length: the project-wide listener and late-insert
pools (257 × 10), the plan's starting room (compiled off the thread when the topology
changes) and the compensation pool (192 lines, an existing global limit).

**The profiler has a place for every insert** (the CPU per insert the panel and the dropout
line show must not lie past ten). Its node table is as long as the chains' room —
`profile::nodes_for(cap)`, every strip slot's and the master's `cap` inserts each a node — and
the room message carries it: `ChainRoom` holds a `Profiler` and one `SlotProfile` per pool slot
(the callback's and the fourteen workers'), built at the room's size off the audio thread.
`take_room` has each adopt its longer room between passes, carrying this block's charges and
the totals to their new places (allocation-free), and the old ones go back in the box; a slot
the pool has not made yet is made at the chains' room when it is (`set_workers`), and a
listening fork sizes its own when it copies the room. ≈ 1.7 MB more at 32 places.

### 3. Schema 101: an older Cantus refuses a long chain instead of mis-playing it

The file's shape does not change (a chain was always a list), but an older build would play
ten and crash its inspector on the eleventh (Context). The schema is 101 with a migration that
writes nothing, so beta.22 and earlier say *"saved by a newer Cantus"* and stop.
`fixtures/v101.cantus` holds a strip of twelve inserts.

### 4. Every door past ten

- **Commands and undo:** insert, move, bypass, mix and remove at any place of a long chain,
  each exact under undo (`cantus-core/tests/long_chains.rs`; the undo fuzz grows one chain past
  thirty among the general generator's commands).
- **DAWproject:** a Cantus chain of 32 goes out valid against the official schema and comes back
  whole, in order. A file from another application (the format's own README example, Bitwig
  Studio 5.0, with fourteen devices on a channel and eleven on the master) is read device by
  device past the tenth: the built-in equaliser becomes the strip's EQ and every other device
  is named in the report — as before this round, DAWproject's plug-in and built-in devices are
  not hosted on import (ADR 0021), so no outside file makes a chain; none is cut by a count.
- **The exported CLAP/VST3 builds** (ADR 0020) carry one effect each (Tabula's board has its
  own pedals): no strip chain, nothing to change.

### 5. A strip's input and offset for agents

`set_track` lives in `cantus-ai`, which knows no audio device; a strip's inputs are the
device's. So the input well has two tools of its own in `cantus-ui` (`ai_tools_inserts.rs`),
and `set_track` reaches the same plan through the host (`ToolHost::strip_input`, which only
the application answers): its `input`, `share` and `offset_ms` set the input and offset of the
strip the track plays through, in the call's one undo step (not together with `strip_id`:
route first):

- `get_strip_inputs` — the device and its channel count, the strip's input, the pickup, its
  offset, and every input in **the input well's menu order** (stereo pairs first, then each
  channel; ADR 0176 §2), each with its index, label and the strip that already records it;
- `set_strip_input` — the input by index or by name (its label, "1", "1-2", "In 1-2", or
  "none") and/or `offset_ms` (±100), one undo step. An input the device does not have is
  refused with what it has; one another strip records is refused unless `share=true` (the menu
  lets two strips record one input — ADR 0176 — an agent is asked to mean it); on a strip with
  no audio track an input makes one there, as the menu does.

### 5b. The interface's own channel names

The input menus read the user's own names from *Channels & routing…* where set, else the
**driver's**: ASIO's `ASIOGetChannelInfo` names, read when the input opens from the driver the
device already holds (a CANTUS PATCH in asio-sys and cpal; never loading a driver to read
them), carried by the handle as data (`EngineHandle::input_channel_names`). WASAPI names no
single channel; cpal's CoreAudio, ALSA, JACK and PipeWire hosts give none either — there the
menus say «Ent n», never an invented name.

### 6. The look (the owner's answers, 2026-12-08)

Mock-ups in `docs/round47/inserts/`, his page in `cantus-work/r47/preguntas.html`, his
answers in `docs/round47/owner-answers.md`. Each look is a setting (`MoreLooks::insert_slots`,
`MoreLooks::input_row`) with a row in Settings ▸ Appearance, each choice a live preview drawn
with the panel's own pieces (`appearance_shows_inserts.rs`), the tiles in his order:

- **N1, the slots**: **A, *Grow with the chain*** by default (the inserts and one empty slot
  that moves on as the chain fills); **B, *Ten slots*** (the panel before round 47) as a
  setting; and his third option, ***Inspector only*** (`Slots::Inspector`): the panel shows
  no slots — the head, the input row and the output stay — and where the slots began, one
  row says how many inserts the strip has and where («3 inserts, in the inspector»), with a
  chevron. A click on it shows the inspector, whose list is always there.
- **N2, the input row**: **A, two lines** (`RowLook::Lines`) by default; **B, labelled** and
  **C, one line** (round 46's) as settings.
- **N3, the words**: as recommended — «Pre FX / Post FX» in A, «Seca / Con FX» («Dry /
  With FX») in B, and «Latencia» / «Desfase» in both.

The looks stay provisional for the design-first redesign (BACKLOG §6o item 59): polished, not
reinvented.

The Appearance page holds these rows at every width (the owner's rule: nothing cut; what
doesn't fit scrolls). A row's tiles go on as many lines as the page's width holds, and scroll
sideways only when one tile is wider than all the room there is. Settings lays each page
within its own width, which egui would otherwise widen for every row below one that ran past
it. Its segmented choices go on two lines or more before they would cut a word
(`appearance_preview::{laid, within_page, segmented_fit}`).

### 7. A strip straight to the interface's outputs (the owner, 2026-12-08: «Añádelo»)

FL's insert output selector sends a strip to the master, another strip, or one of the
interface's outputs; Cantus's strip could only reach the master or a strip (only the master
picked a hardware pair, *Channels & routing ▸ main / cue*). Now:

- **The model:** `MixerStrip::device_out: Option<DeviceOut>` — a stereo pair or a mono
  channel (`first`, `stereo`; at most the 256th output) — beside `output`, in **schema 101**
  (this round's slot; the migration writes nothing, an older file has none). With one, the
  strip plays there and `output` is ignored (the snapshot carries the master as its output:
  where it falls back). `SetStripDeviceOut` has its exact inverse and its own undo-fuzz arm
  crossing `SetStripOutput`; the menu's pick is one undo step that clears the other route.
  **`SetStripOutput` leaves a device output** (its inverse a batch that puts it back), so
  every older way of routing a strip — the mixer's *Output* submenu, the desk's Ctrl gesture
  (`route_check` no longer says *already there* to a strip on a device output), a cable's
  drag, the matrix, the recorder's send, MCP `set_strip` — routes it where it says, in one
  undo step. Every strip with audio may have one — a channel, a pad's chain, a pad's or a
  named output's own strip (a Tympanum mic) — and the snapshot's `output` and `device_out`
  read the one rule (`snapshot::device_out`); a VCA has none; cycles cannot arise (an output
  is a sink).
- **The engine** (`processor_outs.rs`): the strip stays the master's input in the plan, so
  the graph and the pool are untouched. On a device that has the output, the master's gather
  leaves it out and the master's pass adds its sum there **after** the master strip and the
  click (neither the master fader nor the mix recorder touches it); several strips to one
  output sum in processing order; a mono output takes `(L + R) / 2`. Delay compensation plans
  its output edge to the master's arrival **plus the master chain's latency**, so it leaves
  with what the master plays; when it is the latest path the master waits for it. **Only the
  device's processor plays device outputs**: the backend makes it so before its callback
  starts (`prepare_device_outs`, a 64 KB buffer); every other processor — the offline
  render, the export, a stem, a freeze, a range render's fork — plays such a strip on the
  master. The output callback moves the master off 1–2 and copies it to the cue afterwards
  (`routing::route`): a strip into 1–2 is always kept aside in that buffer and added after
  the routing, so it is neither carried off with the master nor copied to the cue — **the
  cue is the master's mix without the strips on device outputs**, wherever the main pair is.
  Nothing allocates on the audio thread
  (`rt_memory::strips_into_device_outputs_never_allocate`).
- **A device without the output** (fewer channels; the processor learns its count each
  block and re-plans when it changes): the strip plays on the master, never silence, counted
  in `EngineStats::outputs_fallen`; the menus show *Out 9-10 → Master* with a tip that says
  why.
- **Names:** the user's own output names from *Channels & routing…*, else the driver's
  (ASIO's `ASIOGetChannelInfo` for outputs, the same CANTUS PATCH as the inputs', never
  loading a driver), else *Out n*.
- **Mixdown and stems:** an offline render has no interface, so a strip on a device output
  is **summed into the master** as if it went there, through the master's inserts and fader,
  whatever pair or channel it names — *Out 1-2* and *Out 1* included, which a render's two
  channels would otherwise "have" (`device_outs::the_mixdown_…`: to the bit against the strip
  on the master for stereo 1-2, mono 1, mono 2, 3-4 and 8). Its own file is the existing *Export ▸ Stems*
  strip stem (`stems::a_strip_on_a_device_output_is_its_own_stem_and_in_the_master`), so no
  new export option is needed.
- **The menu** at the foot of the insert panel and in the inspector (`views/strip_outs.rs`):
  *Master*, the strips, then *‹interface› · stereo* over the pairs and *‹interface› · mono*
  over each channel, a taken output dimmed with the strip that takes it (sharing allowed, it
  sums). In today's kit: the panel's look is paused for its redesign.
- **Agents:** `get_strip_outputs` (the same list, with kind, channels, `taken_by` and whether
  the strip has fallen back) and `set_strip_output` (an index, `"master"`, a label or the
  channels), one undo step.

## Consequences

- A chain is as long as the user needs it; the engine's cost grows only with the longest chain
  the song has, and only off the audio thread.
- Projects with long chains do not open in beta.22 or earlier (they would have mis-played).
- The profiler times and blames every insert in its own place, at any length; its memory grows
  with the chains' room (≈ 1.7 MB at 32 places, ≈ 14 MB at the 256 bound).
- A strip may leave the interface on its own outputs (§7), in time with the master; in a
  mixdown it is part of the master and its own stem.
- CoreAudio's per-element names (`kAudioObjectPropertyElementName`) and JACK's port aliases are
  not read: cpal does not expose them and this machine cannot build or test macOS. They are
  the next step when a Mac is at hand.

## What the tests hold

- `cantus-core/tests/long_chains.rs`, `undo_invariants.rs::chains_past_ten_undo_and_redo_among_the_others`.
- `cantus-engine/tests/long_chains.rs`: 32 inserts (latent past the tenth) at every block size
  to the bit; real time through the handle = offline; pool = serial; the tail heard; grown
  past ten while playing; a lost room asked once.
- `cantus-engine/tests/rt_memory.rs`: `thirty_two_inserts_never_allocate`,
  `a_chain_growing_from_ten_to_eleven_while_playing_never_allocates` (10 → 11 sent ahead,
  then 17 on the master only when asked), the profiler's room swapped in with the chains'.
- `cantus-engine/tests/profile.rs::the_twentieth_of_thirty_two_inserts_is_timed_and_blamed_at_twenty`
  (serial with the room sent as the app sends it; on the pool with it held here).
- `cantus-engine/tests/input_names.rs`; `audio_setup::names` unit test (the user's name wins).
- `cantus-project/tests/dawproject_long_chain.rs`, `long_chain_file.rs` (the v101 fixture's
  strip on outputs 3-4).
- `cantus-engine/tests/device_outs.rs`: nothing routed changes no sample; two strips on 3-4 sum
  to the sample; compensation with the master's latency and the master waiting; the fallback;
  the mixdown (every pair and channel, through the master's chain, to the bit); outputs 1-2
  past the routing; the cue without them wherever the main pair is. `stems.rs`, `rt_memory.rs`,
  the device-out undo fuzz, `cantus-core/tests/device_out_routes.rs` (`SetStripOutput` and
  the plans leave the device, the inverse puts it back), `snapshot::tests::every_strip_with_audio_keeps_its_device_output`,
  `cantus-ai/tests/tools_device_out.rs` (`set_strip`'s `output`), `views/mixer_menu_outs_tests.rs`
  (the *Output* submenu's rows and ticks, every menu route, the desk's gesture), and
  `cantus-ui/tests/inserts_outputs_e2e.rs` (through `CantusApp::assemble` on a fake
  eight-output interface: the menu, the command, the engine, the fallback, the MCP tools).
- `cantus-ui/tests/inserts_long_e2e.rs` (paste and duplicate past ten by the mixer's menus),
  `inserts_agent_inputs.rs` (the MCP tools through `CantusApp::assemble`, `set_track`'s input
  and offset in one undo step with its gain).
- `cantus-ui/tests/inserts_looks_e2e.rs` (§6 through `CantusApp::assemble`: each look chosen by a
  click on its preview in Settings ▸ Appearance; *Grow* shows one empty slot, *Ten* ten,
  *Inspector only* no slots and its row, whose click shows the inspector; the input row's
  three looks; kept across a restart); `owner_look_more`'s defaults test (Grow + Lines);
  `ux_whole_words` (every view in both languages, themes and scales, `EffectAt` past ten).
- `cantus-ui/tests/appearance_tiles_fit.rs`: through `CantusApp::assemble`, every look tile of
  Settings ▸ Appearance lies inside the page, and nothing laid there runs past its right
  edge, at 1366 and 1920 × 100/125/150 % in both languages. Some row wraps, and at
  1366 × 200 % a row scrolls inside the page. The test failed on the old layout. The display checker on `shoot_polish --tall settings-appearance`,
  at 1920 and 1366 × 100/125/150 % in en/es and night/paper, finds no cut.
