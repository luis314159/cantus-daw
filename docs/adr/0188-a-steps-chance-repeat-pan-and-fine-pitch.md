# ADR 0188 — A step's chance, repeat, pan and fine pitch

**Status:** accepted (round 48, `motor`) · **Date:** 2026-12-11 · **Schema:** 104 (with ADR
0189) · **Builds on:** ADR 0004 (commands), ADR 0005 (the audio thread), ADR 0069 (note
effects), ADR 0080 (per-note expression), ADR 0183 (humanise, a pure function), ADR 0187 (the
rack's lanes) · **Serves:** BACKLOG §C 18

## Context

The owner's board 6 draws, under a row of the rack, a lane of each step's chance, repeats, pan and
fine pitch; round 48's first phase left them out because nothing under them existed. They are a
note's properties, not the rack's: the piano roll and the drum grid edit the same notes, and an
export must play what was heard.

## Decision

### 1. The model

`Note::step: Option<NoteStep>` (`cantus-core/src/note_step.rs`): chance 0–100 %, repeat 1–8, pan
−100…100, fine −100…100 cents. All four at their defaults is `None`, which is not written, so a
song without them is the same file and the same samples as before. `Command::SetNoteSteps` sets
them over any notes of a clip, its inverse the old values; it carries which property it was for,
so the history says «ajustar probabilidad». Whatever copies a note copies its step; both halves of
a split keep it. A hand-edited value out of range is brought into it on load.

### 2. Chance is a pure function

A note plays when a hash of a fixed seed, the note's id, the tick it is heard at and **the pass of
the loop** falls under its chance. Nothing is drawn from a generator, so the render is the same at
any block size, on any number of workers, each time. Consequences, each with its test:

- **The pass** is how many times the transport has wrapped since it last started or was moved. An
  export never wraps: pass 0. So an export is bit-identical each time, and **is** the first pass.
- **A play started mid-song** is also pass 0: from bar 5 it plays what the export plays from bar
  5. Stopping or moving the cursor and playing again begins the passes again. (The other rule, a
  fresh draw at each press of Play, would make the song heard differ from the song exported.)
- **A looped pattern** varies from pass to pass, and the same loop played again varies the same
  way.
- **Two notes that share an id** (linked clips, a loop inside a clip) draw apart because they are
  heard at different ticks. A repeated note draws once: all its strikes, or none.
- **A note left out is left out whole**: no note-off, no expression, no look-ahead; the voice's
  round robins count on without it. The track keeps the notes it left out (`graph/chance.rs`, 64 at
  a time, fixed), so that an edit under one sends no stray note-off either.
- **Through note effects** the draw is at the effect's input: an arpeggio is given the notes that
  play. A bake, a frozen track and a modulator's note gate are pass 0.

### 3. Repeat is compiled

The note becomes its strikes when the song is compiled, before groove and humanise, so each strike
swings and is humanised as a note on its own tick. The first keeps the note's voice tag; the others'
are drawn from it. A drawn expression curve is cut among them.

### 4. Pan and fine pitch go to the voice

`InstrumentUnit::note_step` hands a unit a note's pan and cents just before its note-on; a unit that
returns `false` is sent the same thing as expression just after it (ADR 0080's road, and CLAP's and
VST3's `pan` and `tuning`). A fine pitch is **added** to a bend drawn by hand, in the compiled curve.

| Instrument | Pan | Fine pitch |
|---|---|---|
| Pulsus, Exemplar, Tympanum, Unda, Calor, Modulus | yes | yes |
| Firmus, Gravis, Fides, Arcus | no: one mono sum or a room | yes |
| Lamina, Organum, Chorda, the dancer | no | no |
| CLAP, VST3 (note expression or automatic) | yes | yes |
| A plug-in sent MPE | no | yes |
| A plug-in with expression off, an outboard instrument | no | no |

`StepProp::plays_on` is that table, and a lane's chooser **does not offer** what it says no to.
*Automatic* on a hosted instrument is offered both: whether a product honours them is its own.

Tympanum's modelled pieces are one resonating body each, so a pan is the **piece's** place from that
stroke on (an equal-power glide of 5 ms, at once on a silent piece), and a fine pitch retunes a piece
still ringing.

Where one voice plays connected notes, each has its own pan and pitch and none of the last one's;
and a note the voice goes back to has its own again (`cantus_dsp::held_steps`; a unit told by
expression is told again by its track, `InstrumentUnit::one_voice`). Gravis's *Strings* mode, a
voice a string, retunes the note's own string alone.

### 5. Where it is edited

The rack's lane, with a notch of 7 pt on a step that may not play and 2–4 blocks on one that
repeats; rows of the same four in the piano roll and the drum grid (the lanes' **+**), and the MCP
tools' notes (`chance`, `repeat`, `pan`, `fine`, read and written).

### 6. Files

MIDI plays repeats as the notes they are and a fine pitch as a bend (MPE files: a track with
expression drawn by hand takes a zone before one that only has this), and writes every
note whatever its chance; there is no place to warn in a MIDI export, and a track through note
effects writes no fine pitch. A pan has no note-wise MIDI message: it is left out. DAWproject has
none of the four and its report says how many notes lose them. The score keeps them on the note and
does not engrave them.

## Found on the way

A note's expression curve (ADR 0080) was compiled at the note's written tick, while a humanised
row's note is heard a few milliseconds off it: a bend began before or after its note. It now begins
with it. A song with no humanised row is unchanged.

## What the tests hold

`cantus-core/src/note_step_tests.rs`, the undo fuzz's own stream (`tests/undo_invariants.rs`),
`cantus-engine/tests/note_step.rs` (every instrument to the bit without a step; pan and cents
measured; repeats as the notes written out; chance whole, exported, looped, from mid-song, under an
edit, through an effect; any block and any worker the same), `rt_memory.rs` (no allocation),
`cantus-project/tests/step_file.rs` (every fixture), `cantus-ui/tests/note_step_e2e.rs` (each of the
four set in the rack, heard, undone, saved, opened), `rack_look.rs`.
