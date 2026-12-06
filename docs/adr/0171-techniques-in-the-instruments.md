# ADR 0171 — The techniques in the instruments: the plucked string, Arcus's harmonic and col legno, MIDI 2.0's ids, the hosted map

**Status:** Accepted (round 45, the `roll` builder) · **Date:** 2026-12-05 · **Builds on:** ADR
0170 (the playing profile), ADR 0158 (the note's articulation), ADR 0157/0162 (Arcus) ·
**`DSP_VERSION`:** unchanged (no shipped sound moves: every technique is gated on the note)

## Context

ADR 0170 gives a note its techniques. The owner, a guitarist, asked that a written palm mute, dead
note and strum *sound* as meant, and the brief asks the same of a violin's harmonics and col legno
on Arcus. Each instrument must answer the techniques its profile offers, without moving a sample
of any note that has none.

## Decision

### Delivery

`InstrumentUnit::note_tech(id, NoteTech)` is handed just before a note's note-on, on the audio
thread (`NoteTech` is `Copy`: no allocation), from the one place a clip's event becomes a
note-on (`processor::fire`) and from the note effects' path (`notefx::Msg::tech`). Its default
hands the bowed view (`NoteTech::art`, ADR 0158's articulation and bow) to `note_art`, so every
unit that read articulations reads them exactly as before; a unit that plays more overrides it.

### The plucked string (Exemplar)

Exemplar's `note_tech` turns the techniques into a `Pluck` (`exemplar_art.rs`) held for that note.
Each layer the note starts gets a **plucked-string stage** (`Guit`) run after the voice's filter,
and a pitch gesture on the layer's existing glide. A note without techniques gets neither: its
layers run the code they ran before (`guit.on` false), bit for bit.

- **Palm mute** — the palm on the strings at the bridge damps the upper partials first and stops
  the string within a third of a second: a one-pole low-pass at 13 times the fundamental
  (500–2 500 Hz) and an exponential damping (τ 0.16 s).
- **Dead note** — the fretting hand mutes the string: what the pick set going dies within
  milliseconds (low-pass 700 Hz, τ 8 ms, the body at 0.4) under the pick's scrape over a damped
  string — noise low-passed at 1.1 kHz, decaying in 8 ms. A pitchless thump: its periodicity at
  the note's period 0.10 (the open string's 0.98).
- **Natural harmonic** — the note sounds its written pitch with no pick transient (a 4 ms onset:
  the touching finger takes it) and the touched string's faster loss (τ 0.5 s), and a tilt takes
  0.85 of what lies under twice its pitch out (a one-pole high-pass mixed in): a recorded
  12th-fret harmonic is brighter than a plucked note at its pitch, not purer.

The constants are one struct, `GuitK` (`exemplar_art.rs`), each tied to a measurement in its
comment; a build with the `tune` feature reads `CANTUS_GUIT` over them, so a tuning round tries
values without rebuilding (`pulsus_measured_onset.rs`'s precedent) — never a distributed build.
- **Hammer-on, pull-off, slide** — a connected note has no pick attack: its layers start 8 ms
  (hammer-on, slide) or 5 ms (pull-off) into the sample, with a short onset ramp and a softer
  level; the note it connects from ends within 4 ms — the note on its string when the notes say
  their strings, else by the gesture: a hammer-on's nearest note under it (within an octave), a
  pull-off's nearest over it, a slide's at its start; never a note starting with it (a double
  stop hammered on) nor one on another said string (review A-M3). A slide glides from the note
  before (or `slide` semitones away, at most two octaves) over 30 ms + 9 ms a semitone (at most
  160). A release sample plays none of these (review A-L1); a slur on Arcus takes the new note's
  harmonic and wood (review A-M4).
- **Bend and released bend** — the pitch rises by the bend (default a whole tone) over 110 ms a
  whole tone (50–220 ms), or starts bent and falls.

Measured against recorded guitars and a violin (CC0/CC BY: `F:\projects\cantus-refs\roll\SOURCES.md`),
each technique against the same player's plain note and ours against ours, so each instrument's
own colour cancels (`tools/roll/measure.py`; `docs/round45/roll.md` gives the numbers and the
tolerances).

### Arcus: the harmonic and col legno

- **Harmonic: a touch node on the string.** A finger touching the string lightly at `L/n` leaves
  the bridge-to-node segment vibrating as the string stopped there (`Bowing::touched`): the bow,
  where it was on the whole string, sits at `β·n^0.8` of that segment (a little nearer the
  bridge than `n·β`, as a player draws a harmonic), its force keeping its place in the region the
  new contact has, and no vibrato (a node cannot be rocked). **The attack is bowed with the
  touched bowing too**: bowed with the stopped string's attack force it was noise for its first
  100 ms (3.3 times as bright as arco, periodicity 0.10) before settling; now 1.03 as bright as
  arco (the recording 1.03) and periodic (0.89, arco 0.82). The constants are `HarmK`
  (`arcus_voice.rs`; a `tune` build reads `CANTUS_ARCH`).
- **Col legno: the stick's wood contact.** *Battuto*: the stick strikes the string — a short,
  hard velocity impulse at the bow point (the contact of wood on gut/steel, ~1 ms) and no bow
  after it: the string rings briefly, damped by the stick's rebound, with the wood's click.
  *Tratto*: the wood drawn across the string — a small contact area and no rosin: a low static
  friction (μs ≈ 0.25 against rosin's 0.8) and little force, so the string barely enters
  Helmholtz motion and the sound is airy and thin.

Both are gated on the note's technique: a note without them runs Arcus's code unchanged, every
Arcus golden and the null corpus unchanged (the coordinator's condition, round 45).

### MIDI 2.0 ids

A technique the MIDI 2.0 orchestral articulation profile has keeps its code as its `TechId`
(`classification << 8 | subclass << 4 | variation`), so `NoteTech::midi2()` is the Note On's
attribute type and data with the direction (bits 7–6) and the string (bits 2–0) filled — what an
export (VST3 Note Expression, CLAP, a MIDI 2.0 host) sends. Cantus's own range
(`0x8000`–`0xBFFF`) goes out only to receivers that declare it (`0x1A`–`0x1F`, a later round).

### The hosted map

A hosted instrument's map (ADR 0170, `Track::tech_map`) reaches the engine in the snapshot (an
`Arc`); before each clip note-on the track sends the messages of the first entry the note holds,
else the map's default — a key-switch pressed and released, a CC, a program change — **only
when they differ from the last sent** (Reaticulate's and Cubase's behaviour: a key-switched
library keeps its state). After a stop, a seek or a reset the next note sends again.

## Consequences

- No golden hash moves; `DSP_VERSION` stays.
- A hosted library's techniques are a map the user makes; importing Cubase's, Logic's and Studio
  One's maps is `roll-views`'s (ADR 0172).

## What the tests hold

Exemplar: a note without techniques bit-identical to before at every block size; each technique
measured (the palm mute shorter and darker; the dead note short and without a period, 0.2 at
most; the harmonic as bright against a plucked note as the recording, within 25 %; a slide's and
a bend's pitch path; a hammer-on without the pick's transient). The hosted map: the messages
sent once per change, nothing sent without a map, no allocation (`rt_memory.rs`); its editor's
window, learning and undo steps end to end. Arcus: a note without the techniques bit-identical;
the harmonic's partial, steady from its attack; col legno's short, noisy note. The end-to-end tests through
`CantusApp::assemble`.

## Amendment — the first integrated review (round 45, `fix-engine`, 2026-12-06)

- **Only a hosted instrument plays a map (A-H4).** The snapshot compiles `Track::tech_map` only
  for `InstrumentSpec::External`: a map left on a track swapped to a native instrument sent its
  key-switch notes into it. A new unit for the track (a restarted plug-in) has heard nothing:
  the next note sends again.
- **"Only when they differ" holds across edits (A-M1).** Every compile makes a new `Arc`, so the
  slot compared by pointer re-sent the messages after any edit (offline and live then
  differed). The slot now compares the map by what it says (two small `Vec`s, no allocation);
  it still takes the new snapshot's `Arc`, so the one it lets go of is always the old
  snapshot's — never the last owner on the audio thread (A-H3: a vanished track's slot kept its
  map, and the next track in that slot freed it there; the slot now lets go of it while the old
  snapshot holds it, `rt_memory.rs` counts it).
- **Live notes and the map (A-M2).** A track with a live key-switch zone (ADR 0172) sends its
  map for the zone's choice before each live note — keyboard, MPE or through note effects —
  once per change, as a clip's notes do. A track without a zone sends nothing for live notes,
  so a player's own key-switches on the library are left alone.
