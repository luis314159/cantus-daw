# ADR 0196 — Fluctus's trigger: the song, a note or a hit starts the cycle

**Status:** accepted (round 51, `faces`) · **Date:** 2026-12-20 · **Schema:** 108 → 109 (107 → 108 on its
branch; renumbered at integration after the sax branch's 107) · **Extends:** ADR 0190
(a composition of its own for each unit), ADR 0194 (Fluctus's shape library), ADR 0022
(notes into an effect slot), the side-chain routing every keyed unit shares · **Numbering:**
written on `r51/faces` after 0195; the integrator renumbers on a collision.

## Context

The owner approved the round-51 faces' «features beyond the face» (BACKLOG §6h item 3,
2026-12-20). The second: **Fluctus, the volume shaper, follows only the song**. Its cycle is a
function of the song position, which is right for a side-chain pump in a four-on-the-floor
track and wrong for everything else a shaper is used for: a gate that opens on each chord a
pad plays, a duck that follows a live kick that does not sit on the grid, a swell that starts
with each note of a lead. LFO Tool, ShaperBox, Kickstart 2, Volume Shaper and Bitwig's
Segments all let a note or a hit start the cycle again; it is the feature their users name
first.

## Decision

1. **A parameter `trigger`** (stepped 0 … 2, automatable, learnable, default 0) with three
   modes, «Sync / Notes / Audio» («Tempo / Notas / Audio»):
   - **Sync** — the unit as it was, to the bit: the cycle is the song position's.
   - **Notes** — each note-on the slot hears (its MIDI input, ADR 0022) starts the cycle at
     its offset **on the note's own sample**: the engine hands the offset in with the note
     (`FxUnit::note`), the DSP marks it in a fixed bit field, one bit per sample of the
     block (8 192: the engine's largest block), and resets the phase when the sample
     loop reaches each — any number of notes in one block, nothing dropped, nothing
     allocated (polish: the first version kept 32 and dropped the rest).
   - **Audio** — a transient in the key starts it: the side-chain when one is routed, the
     unit's own input otherwise. The detector is two one-pole followers on the key's peak
     (fast: 0.5 ms up, 10 ms down; slow: 60 ms) and a hit is the fast one over the
     sensitivity **and** half again over the slow one, then 60 ms deaf, so one drum hit is
     one start. Below −50 dBFS nothing is heard. Plain `f32` fields: nothing allocated,
     nothing locked, no look-ahead (so no latency).
   Between starts the cycle runs on at the song's tempo (120 BPM when there is none) and
   repeats, as a free-running LFO.
2. **A parameter `thresh`** — «Sensitivity», −60 … 0 dBFS, default −24 — the level a hit must
   reach in *Audio*.
3. Fluctus now **takes notes and a side-chain** (`TAKES_NOTES`, `TAKES_SIDECHAIN`): the slot
   menu offers both, as for every keyed unit. In *Sync* neither is read.
4. A retriggered cycle **rests after a whole cycle of silence** (ADR 0106; polish, which
   replaced «never at rest»): while it hears anything — a sample of input or key, a note —
   it runs free; when nothing has been heard and nothing has started it for one whole
   cycle, it **parks**: the cycle waits at its start, the level there, the detector
   cleared — the state a new unit starts in — and the unit is at rest, so the engine skips
   it. The next note, hit or sound starts it from there. While it sounds, and through any
   gap shorter than a cycle, no sample changes; only a sound that comes back after a whole
   cycle of silence *without* a note or a hit now finds the cycle at its start (before, it
   found it wherever the free-running cycle had got to — a place that depended on when the
   unit was made, so offline and live could only agree by chance).
   A strip whose insert hears a track's notes never rested (round 38: notes reach every
   insert), so *Notes* — which needs them routed — could not rest. `FxUnit` gains
   `rests_between_notes` (default `false`); Fluctus answers `true`, since parked, a note starts
   it as from new on its own sample. Such a strip may rest on a pass in which none of its
   listeners has a note due (`Listener::due_before`, what `deliver` would hand on). Every
   other listening unit keeps its strip running, as before.
5. **Draw tools** on the curve's glass, beside the grid: *Select* (as before), *Pencil*
   (freehand, thinned to at most 16 points with Ramer–Douglas–Peucker so the curve stays
   editable), *Line* (a straight segment dragged across the points it replaces) and
   *Random* (a stepped curve of held levels, in eighths, one per grid step — 2 to 16, 8 with
   the grid off — from a seeded counter: the n-th click in an open editor draws the same
   curve every time, nothing taken from the clock). Each draw is one `Command` («Draw Fluctus's curve»), one
   undo.
6. A model change: schema 109 (108 on its branch, renumbered after the sax branch's 107), a migration that writes nothing —
   an old Fluctus has no `trigger` and follows the song, as it always did.

## Consequences

- Fluctus is a gate, a ducker and a swell as well as a pump.
- The engine's note path and side-chain path, already used by other units, reach one more
  unit; no new engine mechanism.
- The detector is deliberately simple (no spectral flux): it is meant for drums and plucked
  or struck sources, which is what a shaper is triggered from. A smarter detector would be
  a later decision with its own tests.

## What the tests hold

- *Sync* at its defaults touches no sample, to the bit; the goldens do not move (no
  `DSP_VERSION` bump).
- *Notes*: the cycle starts on the note's sample (the level there is the curve's start; the
  sample before is not); the same at blocks of 1, 7, 333, 512 and 4 096, to the bit.
- *Audio*: a hit in the key starts the cycle within ten samples of its rise, once; a hit
  under the sensitivity starts nothing; block-size independent to the bit.
- A retriggered Fluctus runs while it sounds and rests after a cycle of silence; parked it
  is as good as new, and skipping its silence is processing it, to the bit
  (`a_parked_cycle_is_a_new_one_and_skipping_is_silence`, and `fx_contract`'s twins over
  random settings, *Notes* and *Audio* among them); a gap shorter than a cycle changes no
  sample. A hundred notes in one block (three on each sample) each start the cycle on
  their own sample at every split. The detector and the bit field are plain fixed fields
  (no `Vec`, no lock); `rt_memory` still counts no allocation with Fluctus in the engine.
  Through the engine (`fx_fluctus`): the riff, 7.5 s of silence and the riff again — the
  strip rests in the gap, each returning note starts the cycle on its sample, and live
  (resting, irregular blocks) equals offline at every block size.
- Through the whole engine (`fx_fluctus`): the bass's notes routed into the lead's Fluctus
  make the output exactly 0 on each note's sample, rising from nothing after it and open
  before it; *Sync* with the same curve is not; at blocks of 1, 7, 256, 1 000 and 4 096 and
  live, the same render to the bit. *Audio* on the lead's own attacks changes the sound
  from *Sync*'s, and is block-size independent and live equal to offline.
- A drawn curve is the same `shape_edits` the library's shapes use, so the undo fuzz's
  shape arm (ADR 0194) covers it; `trigger` and `thresh` are plain parameters, under the
  fuzz's parameter arms. The schema fixture loads.
- e2e through `CantusApp::assemble` and the real engine (`fluctus_face_e2e`): the trigger
  keys, the sensitivity's well and *Audio*'s source field on the face, each change one
  undo; the pencil, the line and a random curve, each one undo; and the *Notes* key
  clicked with the track's notes routed — a bar that opens only in its last tenth is heard
  in *Sync*, silent in *Notes* (each beat's note starts it again), heard again after undo.
