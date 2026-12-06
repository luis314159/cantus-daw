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
next space, the accent beyond them (pp. 112–117); natural harmonics a small circle over the
sounding pitch, an artificial harmonic's diamond head (pp. 375–377, 409–413); playing
techniques as italic words where they begin and their cancellation where they end — *pizz.* …
*arco*, *col legno*, *sul pont.*, *sul tasto*, *con sord.* … *senza sord.*, *ord.* (pp.
401–408); the guitar's *P.M.* with its dashed line, *H* and *P*, a bend's amount; x noteheads
for dead notes (p. 377); a chord with a direction takes the arpeggio sign with its arrowhead —
a down stroke sounds from the low string, so its arrow points up (pp. 133–135) — a single note
the bow's sign; tremolo three strokes across the stem (pp. 221–224). The Bravura glyphs are
added to the generated table (`tools/score/gen_bravura.py`, Bravura 1.482's metadata).
