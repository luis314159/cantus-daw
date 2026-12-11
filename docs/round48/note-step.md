# Round 48 — `motor`: a step's chance, repeat, pan and fine pitch (ADR 0188)

## Built

- **The note** carries its chance, its repeats, its pan and its fine pitch (`Note::step`, schema
  104, `fixtures/v104.cantus`): not written where all four are ordinary. One command over a
  selection, one undo step, named in the history; copies, splits, glues, transposes and takes keep
  it.
- **Heard**: chance as a pure draw that an export repeats to the bit and a loop varies; repeats as
  strikes that swing and humanise one by one; pan and cents in the voice itself where the instrument
  has a place for them (ADR 0188's table).
- **The rack's lane**: *Probabilidad*, *Repetición*, *Paneo* and *Tono fino* beside *Velocidad* and
  *Liberación*, and only what the channel's instrument plays. Pan and pitch stand on a middle line
  that catches; a number only where it is not the ordinary one (`60 %`, `×3`, `I40`, `+12`). The
  step shows a 7-pt notch, or 2–4 blocks.
- **The piano roll and the drum grid**: the same four, as rows of the lanes' **+** (only what
  plays). From a selection, all of it; right click gives back the ordinary value; the **×** hides
  the row and touches nothing. The drum grid's row shows the chosen row's notes, as its velocities.
- **MCP**: `chance`, `repeat`, `pan`, `fine` on a note, written by `add_notes` and `replace_notes`,
  read by `get_clip_notes`.
- **Files**: MIDI plays the repeats and the cents (as a bend); DAWproject's report says how many
  notes lose theirs; the score keeps them and does not engrave them.
- **The lane's stroke** (a review's finding): only the left and the right button draw, and the
  pitch is the one that was pressed on. Two tests failed first.

## What differs from the brief, and why

| What | Brief | Built | Why |
|---|---|---|---|
| The draw's seed | the note's voice tag | the note's id, with where it is heard | a tag is told apart per copy anyway; the place does it, and all of a note's strikes draw once |
| MIDI | a warning about chance, if there is a place | none | a MIDI export has no report; and a track through note effects writes what is played, without cents |
| Tympanum's pan and pitch | the voice's | the piece's, in the modelled kits | a modelled drum is one ringing body: its next stroke moves what still rings |
| A hosted instrument on *Automatic* | what it plays | both are offered | a plug-in does not say whether it obeys |

## Found

- A note's **expression curve began off its note** on a humanised or swung drum row (ADR 0080 with
  ADR 0183): compiled at the written tick. Fixed; songs without one are unchanged.
- The integrated review, of this: a connected or gone-back-to note has its own pan and pitch, Gravis's
  strings each their own, a MIDI file's MPE zones the drawn bends first. Fixed, with tests.
- And of the kits' rows: a solo left by another instrument shows in every kit; one mask holds a pad's
  own mute too (roll, rack, DAWproject, MCP); a frozen kit's naming is guarded. Fixed, with tests.

## What ran, on Windows

| Where | What | Result |
|---|---|---|
| `cantus-core` | `--lib`; the undo fuzz's `note_steps` | 766; 1 |
| `cantus-project` | `--lib`, `step_file`, `drummer_file`, MIDI and DAWproject files | all green |
| `cantus-dsp` | `--lib`, Pulsus, Firmus, Exemplar and Tympanum | all green |
| `cantus-engine` | `--lib`; `note_step` (13), `rt_memory`, MPE, note effects, drummer, null tests, the instruments' contract, modulators, linked clips | all green |
| `cantus-ai` | `tools_step`, `tools_tuning` | all green |
| `cantus-ui` | `--lib` 793; `note_step_e2e` 6, the rack's, the grid's, the drummer's, the roll's and the kit's own | all green |
| Workspace | `cargo check --all-targets` | green |
| The six crates | `clippy --all-targets -D warnings` | green, but for one line of the desk's (`owner_look_desk.rs`), already mended on r48/integration |

Not run: the whole suite; Linux; a real plug-in, controller or sound card (`docs/beta-checklist.md`,
Ronda 48).

## Pictures

`motor/board-lane-{chance,repeat,pan,fine}-{calm,night,paper}-es.png`: the bass's lane and the
harp's, open on the four. `motor/board-2x-calm-es.png`: one of them at twice the size.
`motor/roll-calm-es.png` and `motor/grid-calm-es.png`: the piano roll's rows and the drum grid's.
