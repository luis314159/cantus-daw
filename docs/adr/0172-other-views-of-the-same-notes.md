# ADR 0172 — Other views of the same notes: tablature, the drum grid, the score's techniques

**Status:** Accepted (round 45, the `roll-views` builder, under the owner's mandate of
2026-11-22) · **Date:** 2026-12-05 · **Builds on:** ADR 0170 (one adaptive piano roll, the
playing profile, `NoteTech`), ADR 0075 (the score, MusicXML) · **Schema:** 94 (a track's
tablature tuning, drum names, *All rows*, live techniques)

## Context

BACKLOG §3e asks for "other views of the same notes, not other editors": a guitarist reads
tablature, a drummer named rows, an arranger a score with its marks — and each edit in one is
the same edit in the others. ADR 0170 gave every note its techniques (`NoteTech`) and each
instrument a playing profile; this ADR is how the other views read and write them, how the
techniques travel in MusicXML, how an agent reads and sets them, and how a player chooses them
while recording.

## Decision

### Tablature (`cantus_core::tab`, `views/tab_view.rs`)

- **A lane under the roll, on the roll's own time axis** (its zoom and scroll), carved between
  the roll and the staff: a note and its fret number stand one above the other. Each string a
  line, its name at the left beside *TAB*; each note its fret at its start with a faint bar for
  its length. The lane is offered for a fretted part (a plucked profile, or any track whose
  score settings name a tuning) and opens by itself there; a lamp in the roll's toolbar shows
  or hides it. The engraved staff stays the place for rhythm; the lane is for *where*.
- **The tuning** is the track's (`ScoreSettings::tab`: open strings from string 1, MusicXML's
  numbering, and a capo — frets counted from it, as Guitar Pro and MuseScore show them), or the
  standard one for the profile's strings (six: E A D G B E; four and five: a bass). Presets:
  standard, drop D, half step down, DADGAD, open G, seven-string, four- and five-string bass.
- **The fingering rule.** A note whose techniques name a string is played there. Every other
  note takes the **lowest position**: alone, the string where its fret is lowest — Logic Pro's
  documented rule ("each note to the string on which it is playable, at the lowest possible
  position", *Tablature settings*, help.apple.com) and what MuseScore's
  `StringData::convertPitch` does ("using the highest possible string", `libmscore/
  stringdata.cpp`, read on sources.debian.org). Guitar Pro 8's documentation says only that it
  "optimizes fingering" for keyboard input (its MIDI preferences page); its rule is not
  published, so it is not copied. Notes starting within a thirty-second of each other (a chord,
  a strum's spread) never share a string: the chord's fingering is searched whole, the lowest
  highest fret winning, then the narrowest stretch, then the lowest sum. MuseScore's
  `fretChords` resolves the same clash greedily, string by string, and leaves a "fret
  conflict" when its first pick blocks a later note; the search never does while a fingering
  exists. Why this rule: it is the one both documented tools share, a beginner reads it
  (open strings and the first position), and an explicit string — typed in the tab or read
  from a file — always wins, so a player's own fingering is kept.
- **Natural harmonics** are written at their node (`<12>`, `<7>`, `<5>`, `<4>`, `<3>`): the note
  is the sounding pitch, its partial (0 the instrument's choice, the 12th fret's) finds the
  string whose node sounds it.
- **Marks** (Guitar Pro 8's play effects; tablature books): `P.M.` and its dashes over a run of
  palm-muted notes, `x` for a dead note, `<12>`, `/` `\` for slides (in, out, between notes),
  an arc with H or P, a bend's curved arrow and its amount (`full`, `½`, `1½`), a wave for
  vibrato, T for a tap, A.H. over an artificial harmonic.
- **Editing.** A click on a number selects its note (the roll's selection, shared). Digits
  typed put the selected notes on that fret of their string — the pitch changes and the string
  is written into the note's techniques — one `SetNotes`; a second digit within 0.8 s merges
  into the same undo step (`12`). `Alt+↑/↓` moves the notes to the next string keeping their
  pitch. A click on an empty string sets a cursor; digits there write a new note of the roll's
  last length (one `InsertNotes`, written after the second digit or the moment passes), and
  the cursor steps on.

### The drum grid (`views/drum_grid.rs`)

The roll's pads mode, its rows now chosen here: a kit's notes on **named rows**, **only the
rows the part uses** by default (*All rows* shows every named key; an empty part shows the kit
to draw into). The names, first to last: the track's own drum map (`ScoreSettings::
drum_names`), the profile's (Pulsus's pads, Tympanum's and Exemplar's kits by General MIDI),
and for a hosted instrument General MIDI's 47 names when the user says it is a GM kit (*GM
names*, written into the track's map). A key the part plays that nothing names keeps a row
under its note name.

### The score's techniques (`cantus-score/src/layout/techmarks.rs`)

Engraved as Elaine Gould, *Behind Bars* (Faber, 2011) sets them: articulations at the notehead
on the side away from the stem (on the stem's side with two voices), staccato and tenuto in the
next space (louré: the dot inside the line), the accent beyond them, the marcato always over the
staff (pp. 112–117); natural harmonics a small circle over the
sounding pitch, an artificial harmonic's diamond head (pp. 375–377, 409–413); playing
techniques as italic words where they begin and their cancellation where they end — *pizz.* …
*arco*, *col legno*, *sul pont.*, *sul tasto*, *con sord.* … *senza sord.*, *ord.* (pp.
401–408); the guitar's *P.M.* with its dashed line, *H* and *P*, a bend's amount; x noteheads
for dead notes (p. 377); a chord with a direction takes the arpeggio sign with its arrowhead —
a down stroke sounds from the low string, so its arrow points up (pp. 133–135) — a single note
the bow's sign; tremolo three strokes across the stem (pp. 221–224). The Bravura glyphs are
added to the generated table (`tools/score/gen_bravura.py`, Bravura 1.482's metadata).

### MusicXML's techniques (`cantus-score/src/musicxml_tech.rs`)

Written and read with the W3C Music Notation CG's MusicXML 4.0 names: `<articulations>`
(`<staccato/>`, `<staccatissimo/>`, `<spiccato/>`, `<tenuto/>`, `<accent/>`, `<strong-accent/>`
the marcato, `<detached-legato/>` the louré — a tenuto with a staccato read as it); `<technical>` (`<up-bow/>`, `<down-bow/>`, `<harmonic>` natural or artificial,
`<snap-pizzicato/>`, `<tap/>`, `<string>` and, where tablature is written, `<fret>`,
`<hammer-on>` and `<pull-off>` — `start` on the note before, `stop` on the note that holds the
technique — `<bend><bend-alter>` in semitones with `<release/>` for the release, a negative
amount or a `<pre-bend/>` read as a release); `<slide>` (and `<glissando>` read) start and stop;
`<ornaments>` (`<tremolo type="single">3</tremolo>`, a vibrato's `<wavy-line>`);
`<arpeggiate direction>` on a strummed chord of three notes or more (a down stroke sounds
upward); the note's `pizzicato="yes"`; `<notehead>x</notehead>` for a dead note and `diamond`
for an artificial harmonic; a fretted part's `<staff-details>` (each `<staff-tuning>`, line 1 the
lowest string, and the `<capo>`). What MusicXML has no element for (palm mute, col legno, sul
ponticello, con sordino, flautando, legato, the bow's start and part, the chop) is written in
`<other-technical>` with the words players read ("palm mute", "col legno battuto") or the
technique's stored name, and read back by both. A passage's words (`<direction>` `<words>`:
*pizz.*, *arco*, *col legno*, *sul pont.*, *sul tast*, *con sord.*, *senza sord.*, *ord.*,
*P.M.* with its `<dashes>`) carry into every note until cancelled — MuseScore 4.4 writes its
playing techniques so. `<fingering>` has no place in a note's techniques and is left out.

**Tested with bytes from outside** (`crates/cantus-score/tests/outside/`, `SOURCES.md`): the W3C
CG's test suite (MIT) — `32a-Notations` (every technical element), `32d-Arpeggio`,
`71e-TabStaves` (every `<string>`/`<fret>` it gives is the fret Cantus's tuning finds) — and
MuseScore Studio's own exports (GPL-3.0; `cantus-score` is GPL-3.0-or-later) — hammer-ons and
pull-offs, guitar bends, MuseScore 4.4's technique words, articulation combinations — each
read, checked, written by Cantus and read back the same. No Guitar Pro export under a
permissive licence was found; MuseScore's files carry the same guitar elements.

### The MCP tools (`cantus-ai/src/tools_tech.rs`)

`get_play_profile` (a track's family, techniques with their group and value range, direction,
strings, tuning, key names, key-switch keys, live zone), `get_note_techniques` (each note's
words and, on a fretted instrument, its string and fret), `set_note_techniques` (one
`SetNoteTech`, one undo step; a word Cantus does not know or a technique the instrument does
not offer is refused naming what it does offer). `get_clip_notes` gives each note's `tech`
words too.

### Playing it live (`cantus-ui/src/live_tech.rs`)

`ScoreSettings::live`: a key-switch zone (keys each latching a technique until another is
pressed, one the ordinario) and a pedal (a controller at half or more holds its technique on
top) — Cubase's remote keys and Reaticulate's latching groups. While recording, the zone's keys
are taken out of the take and every note carries what was chosen at its note-on (matched by its
tick and pitch, so every armed track gets it).

### Cubase's Expression Maps (`cantus-project/src/expressionmap.rs`)

It fits: a `.expressionmap` (Steinberg publishes no schema; the layout is the files' own,
verified on real maps under the MIT licence, `crates/cantus-project/tests/outside/`) becomes the
track's `TechMap` — the first slot without an articulation the ordinario, each slot of one
articulation (or none) a technique named by the symbol's text, the slot's name or the
description (a Cantus one when the words name one not taken yet, else the track's own named
after the slot), its output messages the key-switches, controllers and programs, the
key-switches' keys hidden — and its remote keys the live zone. A slot that combines
articulations is reported, not guessed. *Expression Map…* on a hosted instrument's toolbar, one
undo step.

## Consequences

- Schema 94: four fields of a track's score settings, each defaulting to what an older track
  meant; the migration writes nothing; an older build refuses the file. `fixtures/v94.cantus`.
- The engraving of a part without techniques is unchanged (the golden display lists do not
  move); the new Bravura glyphs are appended to the generated table.
- MusicXML export now writes every technique (it wrote only the bowed view before);
  `XmlOptions::arts` is gone — the techniques ride on the part.
- The roll-views review found MuseScore's accent over a staccato lost on import (one technique
  per group); `roll` made stress its own group (ADR 0170: accent, marcato), and a tenuto with a
  staccato one stroke (louré; portato its own). MusicXML writes `<accent/>`, `<strong-accent/>`,
  `<detached-legato/>` (portato with its `<other-articulation>` word); MuseScore's
  articulation-combination file now round-trips whole.
- The engine drops the zone's keys and the pedal's controller from live input
  (`processor_livetech.rs`, the zone compiled into the snapshot as a fixed-size `LiveZone`: no
  allocation on the audio thread); a live note reaches a native instrument with the chosen
  technique (`note_tech`), so the player hears it; a hosted one hears neither the zone's keys
  nor the pedal. Recorded, neither is a note or a lane.

## What the tests hold

`cantus-core` `tab::tests` (the rule: single notes, the open E chord, no shared string, a named
string, the capo, harmonics' nodes, off the neck, crowded clusters); `notation` (the new fields'
checks); the undo fuzz's score-settings arm drawing them; `cantus-score` `musicxml_tech` (the
outside files) and `musicxml_roundtrip` (every Cantus technique round-trips with strings and
frets); `cantus-project` `expressionmap` (real maps); `cantus-ui` `live_tech` units and the e2e
`roll_views` through `CantusApp::assemble`: a guitar part read as tab, as MusicXML and as an
engraving with its marks; an edit in the tab the same edit in the roll in one undo step; a drum
part's named rows; a MuseScore file in and out; a key-switched recording; the MCP tools through
a real client; an Expression Map onto a track.

## Amendment — the first review's fixes (round 45, `fix-ui`, 2026-12-06)

- **The drum grid's rows:** a pad kit (at most 16 named keys: Pulsus's pads) shows every pad,
  as before. Of a larger kit, a part using fewer than four pieces shows the kit's standard pieces
  (General MIDI's kick, snare, hi-hat closed and open, the six toms, crash, ride — those the kit
  names; a kit naming fewer than four of them, every named key) and the used ones; four or more,
  its used rows; *All rows* the whole kit; **+ Row** adds any piece as a row before a note is on
  it. While a pointer button is held the rows do not move (the axis catches up on release). The
  roll's axis is one function (`piano_roll::axis_for`): the screen, the arrow keys' transpose and
  the fit on open all ask it.
- **The tab lane is each track's** (schema 95, `ScoreSettings::tab_open`, `None` follows the
  instrument), kept with the song as the take and pitch lanes are; Gravis's String engine is a
  fretted bass and offers it. Numbers that would run into each other when zoomed out are dots.
- **Live techniques** stay on the track whose zone or pedal chose them, and the latch chosen
  before record is what the take carries (`LiveTech::clear_take`, `LiveTech::sync` from the
  engine's `LiveChoice`).

## Amendment — the first integrated review (round 45, `fix-engine`, 2026-12-06)

- **The engine says the live choice (A-H2).** `EngineEvent::LiveChoice { track, latched,
  pedal }` (`latched` `TechId::NONE` for the ordinario) is pushed at every change of a track's
  zone latch or pedal, recording or not, and once when a track's zone first reaches the engine;
  `EngineHandle::take_live_choices()` gives them in order and `live_choice(track)` the last.
  The interface starts a take from it, so what is recorded is what was heard. A slot another
  track takes starts at the ordinario (A-L6). Through note effects the live technique reaches
  the instrument too (A-H1), and an MPE controller's notes take the zone as a keyboard's do
  (A-L5).
- **MusicXML.** *ord.*, *ordinario*, *normal*, *nat.* end sul ponticello, sul tasto and
  flautando as well as a stroke's run (a mute waits for *senza sord.*) (C-1). `<arpeggiate>` is
  written only for a fretted part's chord; a bowed chord keeps its bow mark (C-2). A wavy line
  marks every note under it, start to stop; a trill's line (beside `<trill-mark/>`) is no
  vibrato (C-6). `<string>` is read as written, 1–9 (C-7).
- **Expression Maps (C-3).** `Imported::left_out` names every slot left out or kept without
  something a map cannot send, and why (`Skip`: combined articulations, a full map, a channel
  switch, a pressure or pitch-bend message). The roll hides only the key-switch zone: the
  largest run of key-switches with less than an octave between neighbours, so one far
  key-switch never hides the playing range.
- The MuseScore files in `tests/outside/` are GPL-3.0-only (their `SPDX-License-Identifier`),
  test data that `cantus-score` (GPL-3.0-or-later) does not link (C-8).
