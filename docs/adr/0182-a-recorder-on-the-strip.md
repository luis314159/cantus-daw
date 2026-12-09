# ADR 0182 — A recorder on the strip (Memoria): always listening, takes kept in the project

**Status:** accepted (round 47, `recorder`; named **Memoria** by the owner on 2026-12-08 —
`docs/round47/owner-answers.md` R1 — and kept in one place, `strip_recorder.name` and `picker.dev.recorder.name`)
· **Date:** 2026-12-08 · **Schema:** 102 · **Builds on:** ADR 0004 (commands), ADR 0022
(the effect contract and its memory path), ADR 0025 (audio clips, recording, recovery),
ADR 0074 (unit faces), ADR 0149 (stable effect ids), ADR 0180 (made clips: *Crear…*),
ADR 0181 (inserts with no fixed limit) · **Serves:** BACKLOG §6m item 48

> Measurements, tests and what was verified only with the fake input:
> `docs/round47/recorder.md`. Pictures: `docs/round47/recorder/`.

## Context

The owner (2026-12-05): *"un plugin en un canal que pueda grabar una entrada, escucharla
después y exportarla al arrangement"*. FL Studio's Edison is the reference: an insert that
records what reaches it, shows it, edits it a little and drags it out. Ours should do more:
keep the take you did not arm (always listening), place a take back on the song **where it
was played**, and hand it to the made-clip generators (item 47, ADR 0180).

Cantus already had a recording pass (`cantus-engine/src/recorder.rs`, `processor_rec.rs`)
that writes a track's input to WAV files off the audio thread, a crash journal for it, and an
effect contract whose units get memory built off the audio thread (ADR 0022: Comparatio's
references, Aula's response).

## Decision

### 1. A new effect kind, `EffectKind::Recorder` (`cantus-core/src/fx/strip_rec.rs`)

An insert like any other: any slot, any strip or the master, as many as wanted (ADR 0181's
chain has no fixed length; each recorder keeps its own memory, keyed by its `EffectId`). Its
keys are the face's only — **no key changes a sample**: `listen` (always listening, on),
`minutes` (1–30, default **5**), `thr` (*Arm*'s level, −40 dB), `send` (*Auto*, *Through
the strip*, *Plain clip*). Never a pedal on Tabula's board.

Its face says what it hears, from its place in the chain: «Graba: entrada», «entrada + 1
efecto», «entrada + {n} efectos» — read from the chain's index each frame.

### 2. The engine: a ring that never touches the sound

`cantus-engine/src/fx/strip_rec.rs` (the unit) and `strip_rec_ring.rs` (its memory):

- `process` leaves the block as it came, **to the bit** — the null test at blocks of 1, 17,
  64, 256 and 4096, offline and live, serial and parallel. Latency 0.
- The ring (`RecRing`) is `f32` bits in `AtomicU32`s, stereo, written by the audio thread
  with relaxed stores and published (`written`, release) at least every `GUARD` = 64 frames;
  readers (the face, the take writer) never block it and drop what a later write may have
  reached. Each publish is followed by a release fence (a seqlock's writer side), so a
  reader that copies frames and then loads `written` again (after an acquire fence) sees
  every overwrite made before the publish it reads — on ARM too; between publishes at most
  `GUARD` frames are written, and those the reader's guard drops. It is built **off the
  audio thread** through the memory path
  (`MemoryNeed::StripRec` → `EngineHandle`'s `RecStore`), so the audio thread allocates
  nothing (`rt_memory.rs`).
- **Only the live engine answers** the memory need. A render, a freeze, a stem or an
  export answers `None`, and that answer is final for that length (`refused`): a render
  never records and never asks again (it once looped its settling pass forever).
- **The song's clock**: before each block the strip tells the unit where the song is for
  the audio it hears (its lateness taken off); a mark is kept whenever that stops following
  the frames (start, stop, seek, loop wrap). A ring frame's song time is its mark's plus the
  frames since. A take's place is that time as **fractional ticks** (`RecTake::at:
  Option<f64>`), so a take sent back lands to the frame, not to the nearest tick.
- **Always listening** keeps the last `minutes` (silence too — the ring's frames are the
  strip's time). Off, it keeps 20 s, enough for a take to reach the disk while it records.
  Every recorder's memory together is capped (**2 GiB by default**, Settings ▸ Cache, 64 MB
  to 16 GB): past the cap a recorder is given fewer minutes (never less than the short
  ring), and its face and Settings show what each holds and the total.
- *Record*, *Stop* and *Arm* (start at the first sample past `thr`) are asked by the
  interface and answered at the next block's start.
- **A frozen strip records nothing**: its render plays in place of its chain (ADR 0064), so
  the recorder hears nothing. Its face says so in the slot line («Congelado: no graba»),
  *Record*, *Arm* and *Keep* are not offered, and `record`/`arm` do nothing; unfreezing
  brings it back. (Recording the render was not chosen: it is the frozen audio already.)
- **Each take's file is reserved at once**, on the caller's thread, with `create_new`
  (`TakeJob::spawn_unique`): a name taken — by another recorder begun in the same frame, or
  by another window whose unsaved project writes the same data folder's `recordings` —
  moves to `name (2).wav` and on. A take owns its file alone, so a cancelled one deletes
  only its own.

### 3. Takes kept in the project (schema 102)

`EffectSpec::takes: Option<Box<Takes>>` — a list of `RecTake` (id unique in its recorder,
name, its file as an `AudioSource` in the pool, `at`, frames, trim `first..end`, `gain_db`
set by *Normalise*). `Command::SetRecTakes` replaces the list with the exact inverse, so
keeping, deleting, trimming, normalising and renaming a take are each one undo step (undo
fuzz arm).

- **Ids**: a delete never gives an id back (`Takes::next` stays), so a selection or an MCP
  reference never names another take after one. An *undo* of a keep puts `next` back with
  the list — the exact inverse (ADR 0004) wins over "never reused": once undone nothing in
  the project names the id, and the redo that did is dropped by the next keep, so the id
  given again names only the new take. Ids are unique among the takes the project holds.
- **Takes stay in their project**: only a recorder holds takes, and an insert or a swap
  (`InsertEffect`, `ReplaceEffect`) whose takes are invalid or name a file not in the pool
  is refused (`slot_takes_fit`). A recorder copied, duplicated or pasted (also into
  another project: the clipboard outlives an open) starts with no takes — its settings
  travel, its recordings stay.
- **A take's file is in use**: `RemoveAudioSource` refuses it, and every "unused audio"
  sweep (the editor's commit, comping's flatten) skips it, so a batch of removals is never
  refused part way.
- **Load repair** (`strip_rec::repair_project`, called from `cantus-project`'s parse):
  takes on a unit that is not a recorder go; a recorder keeps the takes a command would
  accept — its file in the pool, the trim inside its file, a finite gain and place, an id
  once — and `next` moves past every id kept. The count is logged as the earlier repairs
  are. Files are written by a writer thread (`TakeJob`) from the
ring, as WAV float, the header updated every half second; saving brings them into the
project's `Audio` folder like any recording. Migration 101 → 102 writes nothing (a new kind
nothing older holds); an older build refuses the file (unknown kind), as it must.
`fixtures/v102.cantus` holds a recorder on the master with two takes (one placed at a
fractional tick, one trimmed and normalised).

### 4. Crash safety

A take being written is in the session journal (`recovery::Journal::strip_takes`) from its
first frame: its file, its recorder, where it was played. A kept take asks for an autosave
at once; the journal lets it go when an autosave or a save of that revision has landed. At
the next start the recovery offer brings back what no project file holds — onto its
recorder (one undo step) when the recovered project has it, else as a recorded clip on a
new track where it was played.

### 5. Out of the recorder

- **Play / Loop** the take or its selection through the one audition voice
  (`Voice::Recorder`), at the take's gain; a loop is laid seamless and played again.
- ***To arrangement*** places the take (or its selection) **where it was played** (a take
  never on the song's clock goes at the playhead), on a new track under the recorder's own
  track, in its colour, one undo step (`Command::Batch`):
  - *Through the strip*: the new track's strip goes into the recorder's strip
    (`SetStripOutput`; a strip added when none is free) — right for a take of the dry
    input, heard again through the same effects;
  - *Plain clip*: a track and strip of its own, to the master — right for a take that
    already holds the effects;
  - *Auto* chooses *Through* when nothing comes before the recorder, *Plain* otherwise.
  - **On the master** a take always goes *Plain* (auto and through alike): nothing plays
    into the master, and the master's take already holds the mix. A placement that cannot
    be made says why (the strip, the recorder or the take gone, its file not in the
    project, an empty trim or selection, a track gone) — never "the file is missing" for
    another cause.
- **The drag**: a take's tab dragged onto a track's lane in the arrangement lands there, at
  the tick under the pointer (snapped as the arrangement snaps); the selection goes when the
  dragged take is the one shown.
- ***Crear…***: a made clip (ADR 0180's public API, `clip_make::made_clip`, the first
  riser preset) over the take or its selection on a new track; its panel opens.
- **MCP**: `list_strip_recorders` (recorders, slot words, listening, minutes, send choice,
  takes with seconds, gain and the beat they were played at) and
  `send_take_to_arrangement` (`as` auto/through/plain, or `track_id` + `at` to lay it like a
  drag) — one undo step each; the tools-list golden updated.
- **Not an exported plug-in** (CLAP/VST3, ADR 0017): it needs what only Cantus has — the
  host strip it sits on (*Through*), the project's audio pool its takes live in, and the
  session journal that keeps a take through a crash. A DAW hosting our effects has none of
  them, and a recorder that could not keep its takes would be a different, lesser unit.
  So it has no descriptor and no plug-in id (`cantus-plugins/tests/pane_words.rs`,
  `the_strip_recorder_is_not_exported`); its choice words are in the plug-ins' string
  table only so the controllers pane and the plug-ins name every kind's choices alike, as
  Fragor's board-only pedals are.

### 6. Its look

A unit face of its own (ADR 0074, `feedback-plugin-personality`): a counter window's cyan
for the takes beside the recording red, its own pair on the palette test (no two units share
two voices within 15°). Night and Paper, both locales, in `docs/round47/recorder/`.

## Consequences

- A strip can be recorded without arming a track or starting a pass — and what was played
  before anyone pressed record is still there for the last five minutes.
- Memory: five minutes of stereo at 48 kHz is 110 MB per recorder; the cap keeps several
  recorders from taking the machine. A ring is made off the audio thread when its length
  changes; the old one's frames are kept.
- The recorder's takes are project audio: *Remove unused audio* keeps them, *Collect* copies
  them, a project moved keeps them.
- Not built: recording a take from a render (by design), editing beyond trim/normalise
  (that is the audio editor's), and a real interface verified — the owner's item in
  `docs/beta-checklist.md`, *Ronda 47*.

## What the tests hold

- `cantus-engine/tests/strip_rec.rs`: the null test (offline at every block size; live
  serial and parallel; offline = real time), what reached the slot to the sample on the
  song's clock (before and after other effects, and after a 5-ms look-ahead), a take written
  equal to its input to the bit, the ring keeping exactly the last minutes, a render never
  getting memory, a resize keeping what was held.
- `cantus-core`: `SetRecTakes` in the undo fuzz; `Takes::valid`.
- `cantus-project`: schema 102 keeps a recorder's takes and saves them as they were; older
  fixtures hold none.
- `cantus-ui/tests/strip_rec_e2e.rs` through `CantusApp::assemble` and the fake interface:
  a take recorded on the face while the song plays holds the input to the sample; *To
  arrangement* as a plain clip is one undo step and plays back, frame for frame, what was
  heard live at the same song frame; the agent tools list it and send it through the strip
  or onto a track at a position; a take's tab dragged onto a lane lands at the tick under
  the pointer; a take recorded on the master goes plain from the face (one undo step, no
  error) and through MCP as auto and as through; two recorders begun in one frame, and two
  windows sharing one data folder, write two whole files.
- `cantus-engine` `strip_rec_take`: eight takes begun together get eight files; one
  cancelled leaves the others whole; a take never writes onto a file that exists.
- `cantus-ui` lib (`strip_rec_journal` tests): a recorder pasted into another project, or
  duplicated, starts empty; an insert or swap whose takes name another project's files is
  refused; a take's file is never counted unused; a recorder on a frozen strip says so and
  does not record.
- `cantus-project/tests/schema_r47_repair.rs`: each repair from a hand-edited newest
  fixture (takes on a non-recorder, a take whose file is not in the pool, a bad trim, an id
  twice, `next` behind).
