# Round 50 — notes: the notes of one track play another

Branch `r50/integration`. The decision is ADR 0191, the boards `design/notes-A` and
`design/layer`, the user's page `docs/manual/en/layers.md`. Pictures of what was built: `notes/`.

## What a user gets

- **Notes from**, in the inspector under the instrument: another track's notes, taken as written,
  after that track's note effects, or as its plug-in generates them, transposed up to ±48
  semitones. A track that would make a loop is grey and says why.
- **A blue note with the source's name** in the track's header; a click opens the same list.
- **Add a layer…** in the track's menu: choose an instrument, and a track that takes the notes is
  made below. One undo step.
- **An armed track records what it receives**, and then keeps those notes as its own.
  **Write the notes it receives**, in the same menu, does it without playing.
- A muted source still gives its notes.

## Where it is

| Crate | What |
|---|---|
| `cantus-core` | `notes_from.rs`, `SetTrackNotesFrom`, the loop check, freezing's rules |
| `cantus-engine` | `graph/feed.rs` (the feed), `graph/feed_run.rs` (writing and playing it), `processor_feeds.rs` (who follows whom), the plan's order |
| `cantus-host` | `note_out.rs`, and the notes read out of CLAP, VST3 and the isolated process (bridge protocol 8) |
| `cantus-project` | schema 105, its fixture, the DAWproject report |
| `cantus-ai` | `set_track`'s three fields |
| `cantus-ui` | `notes_from.rs`, `views/notes_from.rs`, the header's mark, the recording, the bounce |

## What differs from the board

- The rows stand with the track's own (*Instrument*, *Notes from*, *Takes*, *Transpose*): the
  inspector has no separate Instrument section today.
- *Transpose* is the kit's slider row, as every other number there.

## Found on the way

- An insert that hears a track got its place in the plan by the track's number, wrong whenever
  another track was keyed (ADR 0154). Corrected.
- The bridge to isolated plug-ins had grown without its protocol number: now 8, so a helper from
  another build is refused.
- An expression told ahead of its sample held back what a plug-in generated in that stretch for a
  track that takes only the generated notes. Corrected, with its test.
- The header, the song's line and a folder said "1 tracks": one thing reads in the singular now.

## The review, and what it found

Three readers went over the round's whole tree on 2026-12-17: the interface and the recording, the
engine, the core and the host, and the recovery of the interface with Monitor. They found 30 faults:
10 in each part. All are corrected, each with its test, except two in the engine that have none (an MPE key played into a follower on Firmus or Pulsus, and the room kept in the ring for
received controllers). The ones a user would have met first:

- With a latency in the mix, a loop's takes lost or repeated the notes of the seam, a slot's
  recording lost its first beat, and *Overdub* wrote the source again on every lap.
- A note cut short behind the playhead, or an instrument swapped under an arpeggio, left its layers
  sounding.
- Taking a track off its source ended the notes the player held there, and left the pedal down.
- A bounce of a strip with only layers said there was nothing in it; an armed source kept its layer
  from being bounced.
- The header's mark swallowed the right click, the drag and Ctrl+click.
- With the device left to the system, plugging in headphones left Cantus on the old output; a
  microphone unplugged left it with no output at all.

## Tests

| Where | What it holds |
|---|---|
| `cantus-engine/tests/notes_from.rs` (22) | a follower equals the same notes written in it, **to the bit**: block sizes, offline and live, one thread or several, a loop, a seek, a stop, a chain of layers, a muted source; bends, pedal and curves; the keyboard; what an armed follower reports |
| `cantus-host/tests/notes_from_hosted.rs` | a real CLAP that makes notes of its own plays another track, live, at three block sizes and in a render |
| `cantus-sandbox/tests/bridge.rs` | the notes a CLAP and a VST3 send out are the same in process and isolated |
| `cantus-host` unit tests | CLAP, VST3 and MIDI notes from the formats' published layouts |
| `cantus-ui/tests/notes_from_e2e.rs` (6) | through `CantusApp::assemble`: the list, the mark, the layer, writing, recording |
| `cantus-ui/tests/notes_from_record_e2e.rs` (4) | an armed layer around a loop, merged, punched and into a slot, with a latency in the mix |
| `cantus-ui/tests/notes_from_review_e2e.rs` (5) | a layer's bounce and a strip's, heard; the mark as a part of its header |
| `cantus-ai/tests/tools_notes_from.rs` | the same through an agent |

## Not verified

- A commercial plug-in that generates notes: only the repository's own test plug-ins. The steps
  are in `docs/beta-checklist.md`.
- Per-note curves are kept by *Write the notes it receives*, not by a recording.
