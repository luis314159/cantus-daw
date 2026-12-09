# ADR 0183 — The drummer's tools: rudiments as techniques, each row's feel, note repeat, the hi-hat's openness

**Status:** accepted (round 47, `drummer`; the look of the rudiments on the grid — step 3 —
as the owner chose on 2026-12-08, §7: *Where they sound* by default, *The score's sign* a
setting) · **Date:**
2026-12-08 · **Schema:** 103 · **Builds on:** ADR 0004 (commands), ADR 0064 (freezing and its
key), ADR 0068 (controller lanes), ADR 0069 (grooves), ADR 0170 (techniques on notes), ADR
0172 (live techniques), ADR 0178 (the groove library), ADR 0179 (the drum grid's pieces) ·
**Serves:** BACKLOG §6n item 52

> Measurements, tests and what was verified only in emulation: `docs/round47/drummer.md`.
> What the others offer, each line with its source: `docs/round47/drummer/references.md`.

## Context

A drummer's part is more than notes on a grid: the grace before a stroke (flam, drag, ruff),
a roll held under a note, each limb's own swing and looseness, a hi-hat that opens and
closes under the foot, a pad held to repeat. FL Studio has a *Flam* tool that writes
ordinary notes and a channel's swing; Ableton writes graces as notes (*Ornament*) and has a
groove per clip; Superior Drummer and Addictive Drums have recorded flam articulations of
some kits and no tool. None keeps a flam a flam after it is written — a tempo change, a kit
swapped, a part copied to another kit leaves graces at the old spacing, on the old samples.

Cantus already had techniques on notes (ADR 0170: a note says *what* it is, the player says
*how*), Tympanum's modelled kits with their own flam, drag and roll figures, hosted kits with
technique maps, clip grooves (ADR 0069) and controller lanes (ADR 0068).

## Decision

### 1. Rudiments are techniques (`play_profile::tech::{FLAM, DRAG, RUFF, ROLL}`)

A flam, a drag, a ruff and a roll are techniques of the drum profile. A note keeps its
rudiment as written; the graces and strokes exist only in the compiled events
(`snapshot.rs compile_events` through `rudiment::play::Player`), so a tempo change, a kit
swapped or a clip copied plays them right for where they are now. The note's value sets the
grace's spacing (ms) or the roll's rate (strokes a beat). A track plays a rudiment:

- on **Tympanum**, through the kit's own figure when the piece has one and the value is the
  default (flam 91, drag 92, roll 94 on the studio snare). The figure is one event that
  starts by its lead (23 ms flam, 39 ms drag, the engine's `Figure`) so its main stroke lands
  on the note;
- on a **hosted kit whose technique map names it**, as written, its technique sent with it;
- otherwise as **Cantus's strokes**: graces 30/40/54 ms before the stroke at 0.45–0.7 of its
  velocity (flam, drag, ruff), the stroke on the grid where it was written; a roll's strokes
  at its rate through the note, the first on the note.

A track whose keys the user named in the drum grid (a hosted or plain kit) offers the
rudiments too (`play_profile_inst::track_profile`). MusicXML's grace notes and tremolos read
back as rudiments on a drum part; a grace elsewhere stays a grace.

### 2. Each row's feel is the track's (`Project::drum_feel`, `Command::SetDrumFeel`)

A `DrumFeel` per track: for each key, its swing (50–75 %, eighths or sixteenths), its
humanise (± up to 40 ms and ± up to 50 % velocity) with a seed, and the track's hi-hat map
(`HatCc`). Defaults are not stored: a row at its defaults goes, an empty feel goes.

**Why per track and not per clip.** The feel is how *this drummer* plays *this kit*: the
hat's lazy swing and the kick's push belong to the player, not to the bar. Per track, every
clip of the kit — a pattern, a session clip, a part laid by ADR 0179's song blocks, a copy —
plays with one feel set in one place, and a part moved from one clip to another keeps it.
The clip already has its own timing layer (ADR 0069's groove, applied first; the feel bends
what the groove left). The hi-hat map is a fact about the kit (which controller, which way
up), and so per track by nature. A per-clip feel would make the same groove sound different
by which clip it sits in, with nothing on screen to say why.

Humanise is a pure function of the seed, the note's id and where it is heard
(`drumfeel::humanise`, splitmix64): every render hears the same, offline equals real time,
and a looped bar varies bar by bar. A note is never moved before tick 0.

### 3. Note repeat writes real notes

`drumfeel::repeat` lays notes at one of nine rates (1–24 a beat), the velocity flat, from a
ramp or following an accent pattern; the MCP tool `repeat_notes` (through `place_notes`)
and the grid's Paint tool with a repeat rate (§7) write them — notes the user can edit,
never a hidden generator.

### 4. The hi-hat's openness is a lane (`LaneKind::Cc(4)`)

The openness lane stores 0 closed … 1 open whatever the kit. It is heard through the
track's map: Tympanum on its own openness controller (`hat.cc`), a hosted kit on its
`HatCc` (controller, value closed, value open — SD3's and a Roland TD's run the other way up),
any other track as drawn. Where the map's closed is not the lane's rest, the lane rests on
the kit's closed value (`TrackSnapshot::rest_of`): a seek's chase, a stop and a lane taken
away close the hat.

A pedal recorded into a take is stored as openness through the input map
(`drumfeel::hat_in`): the feel's map when it has one, else the kit's own. **Played live, the
same conversion** (`TrackSnapshot::live_controller`, one arm of `processor_msg.rs`): a TD
pedal into Tympanum reaches it with the openness the same pedal recorded and played back
does — the integrator's decision, so live = recorded. Tympanum gains no parameter.

### 5. A stroke that sounds early is taken up at a start (the integrated review)

A Tympanum figure starts by its lead, and humanise may pull a hit early; their events sit
before the tick they were written on. The engine took up the events at a start from the
first one at or after the playhead, so a flam on a loop's first beat was silent on every pass
after the wrap, and from play started on it; a kick on tick 0 pulled early vanished from
playback and export for about half the seeds.

Now the compile keeps, for each note-on that sounds before where it was written, its written
tick (`TrackSnapshot::pulled`, empty for any track with no feel and no rudiment). A play
start, a seek, a loop's wrap and a sync start or jump take up the events from
`first_event_due_from`: the note-ons just before the start written at or after it sound at
once, at the start. The walk back stops at the first note-on written before the start, so a
grace that leads into a stroke played from the stroke is not heard (an ornament of what came
before); the note-offs it passes end notes the start already let go. A new snapshot under a
playing transport (an edit) keeps the old lookup: what sounded is not struck again. A
grace that would fall before tick 0 is not played; a figure and a pulled note start at 0.

So a figure taken up at a loop's start plays its main stroke its lead late on each pass after
the first — better than silence; to sound it its lead before the wrap would need the wrap to
keep notes it now releases, and is left for when the owner hears it.

### 6. The freeze key holds the feel

A track's feel is in the subject of every render that holds the track (`freeze::subject_with`,
`drum_feel`, written only where there is one), and `SetDrumFeel` touches the track's source:
a frozen track refuses a feel change, and a feel changed after an unfreeze is a new key, so
the old render is not reused. A frozen track with a feel that is removed comes back, on
undo, unfrozen, then gets its feel, then is frozen again under its key (`RemoveTrack`'s
inverse) — brought back frozen before its feel, its key did not match and the undo was
refused (the drum-feel side fuzz, seed 23). In the same pass: a recorder's kept takes are left out of a
strip's and the master's key (`SetRecTakes` touches nothing, and renaming a take on a frozen
strip had made every later check refuse), and a frozen root's `delay_ms` and `device_out`
are its own live controls, out of its key as its fader is.

### 7. The grid's own controls (step 3, the owner's picks of 2026-12-08)

The feel and the repeat are no longer the assistant's only: the owner chose from the
mock-ups in `docs/round47/drummer/` and the grid has them.

- **Each row's feel — A, numbers** (`views/drum_grid_feel.rs`). On a kit the keys gain a
  column of 176 points between their names and the grid: each row's swing («58 %») and its
  humanise («6 ms · 10 %»), «—» at the default, headed *Swing · Humanise* in the corner over
  it. A click on a row opens its card: the grid the swing bends (eighths, sixteenths), the
  swing (50 … 75 %), the humanise's timing (0 … 30 ms) and level (0 … 50 %), its Variation
  (1 … 99, steppers) and *Reset the row*. Each change is one `SetDrumFeel` (the whole
  track's feel, one undo step); a folded piece's row speaks for every stroke it holds, an
  unfolded piece's head for none. A value an assistant set off the presets lights none of
  them; the column says it exactly.
- **Note repeat — as built, real notes** (`views/drum_grid_repeat.rs`). The toolbar's
  *Repeat 1/16* field opens its card: the rate (off, 1/4, 1/8, 1/16, 1/32, and *Triplet*:
  1/8T, 1/16T, 1/32T), the gate (25 … 100 % of a step) and the velocities (as played, rising
  60 → 112, falling 112 → 60), the range said beside them. On a kit the **Paint** tool's
  stroke along a row then writes a note at each step of the rate (floored on the timeline's
  beats) instead of each cell of the grid; when the stroke ends a rising or falling run's
  velocities are laid across it (`drumfeel::repeat`'s law, the assistant's), merged into
  the stroke's own undo step. Repeat off, the Paint tool paints the grid's cells as before.
  Live repeat while recording (a held pad) is not built: the card no longer claims it.
- **The hi-hat's openness — A, a lane** (`piano_roll_lanes*.rs`). On a kit, CC 4's lane is
  named *Hi-hat openness* (its hint says how Tympanum and a hosted kit hear it), offered
  first in the lanes' + menu, and its body reads *Open* at the top, *Half* in the middle
  (when it has the room) and *Closed* at the foot, as the pitch bend's reads its range.
- **How a rudiment reads — A by default, B a setting**: Settings ▸ Appearance ▸
  *Rudiments* (*Where they sound* · *The score's sign*), a snare's flam, drag, ruff and roll
  drawn live beside it in the look chosen (`drum_grid_paint::look_setting`).

The repeat rate's words were wrong for triplets (3 a beat read «1/4T»; it is 1/8T) and are
mended (`rate_words`).

### 8. Schema 103

`Project::drum_feel` (sorted by track; not written when empty) and nothing else: the
rudiments are technique ids on notes, which schema 96 already carries. The migration writes
nothing; every older fixture opens with no feel and no rudiment.

## Consequences

- A flam is a flam in the file, the score (MusicXML) and the AI's view; its graces follow the
  tempo, the kit and the copy.
- The feel is one panel's worth of numbers per track; a part with two feels needs two tracks
  (the same kit on both, or a split kit's outputs).
- Humanise changes with the note's id: a copied clip's notes (new ids) vary differently from
  the original's — a copy is a second take, not the same take twice.
- The tool count for the MCP server rose by two (`set_drum_feel`, `repeat_notes`;
  `get_play_profile` reads the feel).
- A figure taken up at a start plays late by its lead (§5).

## What the tests hold

- `cantus-core` `drumfeel::tests` (swing, humanise, repeat, the hat's map in and out, the
  pulled strokes taken up at a start, the tick-0 clamp, at 64 seeds), `rudiment::play::tests`
  (figures, graces, rolls, a map's own), `play_profile_inst::tests`.
- `cantus-core/tests/freeze_r47.rs`: the feel keyed and locked, a re-freeze after a change
  is a new key and undo restores the old; takes change no key and refuse nothing after them;
  a frozen root's delay and device output stay live; a removed frozen track with a feel
  undoes and redoes exactly.
- The undo fuzz: `drum_feels_set_and_taken_away_undo_and_redo_among_the_others`, and the four
  side fuzzes of rounds 46–47 now meet frozen sounds and check `freeze::consistent` after
  every command.
- `cantus-engine/tests/drummer.rs`: a flam through Tympanum and a hosted kit, drag and roll,
  humanise deterministic and real time = offline, swing moves its row only, note repeat to the
  sample, the openness lane through each map, a captured TD-11 pedal (Groove MIDI Dataset, CC
  BY 4.0, byte for byte) played back as played, live = recorded, a flam taken up from its beat
  and on every pass of a loop (block-size independent, an edit striking nothing twice), a
  pulled hit from its beat and the kick on tick 0 at 24 seeds, Cantus's graces not heard before
  a start.
- `cantus-ui/tests/drummer_e2e.rs` (through `CantusApp::assemble`): a flam and a roll painted
  with the technique field's brush, measured on the real-time render; a duplicated track keeps
  its feel in one undo step. `drummer_record.rs`: a pedal into a take, new and overdub.
  `drummer_grid_ui.rs` (the roll's own `show` fed pointer events): a row's numbers open its
  card and each change is one undo step, the column then says «58 %» and «6 ms · 10 %»; the
  *Repeat* card sets rate, triplet, gate and ramp, and a Paint stroke writes a run at
  sixteenths, 75 % long, rising 60 → 112, taken away by one undo; a kit's CC 4 lane reads
  *Hi-hat openness*, open over closed; Settings ▸ Appearance switches the rudiments' look.
- `cantus-project/tests/drummer_file.rs`: v103 opens with its feel and rudiments and saves
  them back; every older fixture has neither.
