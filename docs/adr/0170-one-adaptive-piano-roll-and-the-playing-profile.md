# ADR 0170 — One adaptive piano roll, and the instrument's playing profile

**Status:** Accepted (round 45, the `roll` builder, under the owner's mandate of 2026-11-22) ·
**Date:** 2026-12-05 · **Builds on:** ADR 0158 (the note's articulation), ADR 0162 (the bow's
start, part and string), ADR 0164 (the chop) · **Schema:** 91 (the note's techniques), 92 (a
hosted instrument's technique map) · **Research:** `research/ui/playing-profile-verified.md`

## Context

The owner, 2026-11-24: *"que cada instrumento se pueda tocar o programar lo más cercano a lo
real de manera sencilla"* — and, as a guitarist, palm mutes, dead notes and strums must be easy.
A note's articulation was a closed list of seven string marks (`Articulation`, ADR 0158) plus a
bowed note's bow, start, part and string (ADR 0162): the same for every instrument, unable to
hold a guitar's, a wind's or a hosted library's techniques.

The research (verified, cited there) found:

- **One editor, a map per instrument, is the industry's pattern.** Cubase (Expression Maps),
  Logic (Articulation Sets) and Studio One (Sound Variations) each keep one key editor and swap
  the map with the track; FL Studio and Live have no articulation system at all. A separate
  editor per instrument would split selection, quantize, copy and paste, shortcuts and learning,
  and a part moved from the guitar to the piano would lose its edits. **Verified: one editor.**
- **Combined techniques are exclusive groups.** Cubase's sound slot holds up to four
  articulations, one per group; Reaticulate has four exclusive groups; Logic, Studio One and
  UACC carry one at a time. The MIDI 2.0 profile carries one articulation per note plus two
  fields of its own: the **direction** (down or up stroke, right or left hand) and the
  **string** (1–6).
- **Per note, not per range.** The MIDI 2.0 Note-On Orchestral Articulation Profile (M2-123-UM
  v1.0, §5.1) says a note never inherits an articulation from the notes before it; Cubase's and
  Studio One's *directions* (from here on) are a writing aid over the same per-note result.
- **The profile's codes.** The attribute type is the *classification* (`0x10`–`0x17` defined,
  `0x1A`–`0x1F` custom); the 16-bit attribute data is subclass (bits 15–12), variation (11–8),
  direction (7–6), round-robin reset (3) and string (2–0) (Figure 1, Tables 7–15). It has no
  palm mute, no dead note, no bend with an amount, no slide with a target and no hammer-on or
  pull-off of its own (only hints under grace notes).

## Decision

**One piano roll, adaptive.** The roll reads the track's **playing profile** and offers what
it lists; every other view (tablature, the drum grid, the score) edits the same notes.

### The note's techniques (`cantus_core::play_profile`)

- **`TechId(u16)`, an open set of ids.** `0x1000`–`0x1FFF` are the MIDI 2.0 profile's own
  codes, `classification << 8 | subclass << 4 | variation` — so a profile code goes out as a
  Note On attribute with no table (pizzicato is `0x11A0`: classification `0x11`, subclass `0xA`).
  `0x8000`–`0xBFFF` is Cantus's range for what the profile lacks (palm mute, dead note, bend,
  slide, hammer-on, pull-off, the chop, the bow's start and part). `0xC000`–`0xFFFF` are a
  track's **own** techniques, named in its hosted map. Ids are **stored by name**
  (`"pizzicato"`, `"palm_mute"`, `"bow.start.air"`), never by number; a profile code without
  a Cantus name is stored as `"m2:11b0"`, a track's own as `"user:3"`. The registry
  (`TECHS`) is **append only**.
- **`Group` — eight exclusive groups**, the same for every instrument so a technique keeps its
  meaning when a part moves: *stroke* (how the note is struck or drawn: sustain, legato,
  staccato, spiccato, pizzicato, tremolo, the chop, col legno, the dead note, a tap …),
  *colour* (palm mute, sul ponticello, sul tasto, con sordino, flautando), *harmonic*,
  *connection* (hammer-on, pull-off, a slide from the note before, a slide in or out), *pitch*
  (a bend, a pre-bend released, vibrato), for a bow *bow start* and *bow part*, and *accent*
  (an accent, marcato: stress, which combines with any duration — the roll-views review found
  MuseScore's accent + staccato). A note holds at most one technique per group: palm mute
  **with** a harmonic, sul ponticello **with** tremolo, a hammer-on **with** a bend, a staccato
  **with** an accent. A tenuto with a staccato is one stroke of its own (louré, portato), as
  the profile has it; the profile's accented staccato (`0x11/0x3`) is the pair, both ways
  (`NoteTech::midi2`, `NoteTech::from_midi2`).
- **`Tech { id, value: i16 }`** — a technique and its parameter, as its definition says
  (`Param`): a bend's amount in cents (Guitar Pro's ¼ tone to 3 tones, ±1200), a slide's
  target in semitones, a harmonic's partial (2–8; the 12th fret is 2). 0 is the default.
- **`NoteTech`** — `Copy`, 36 bytes: one `Tech` slot per group, the **direction**
  (`Option<Bow>`: the bow's or the pick's, MIDI 2.0's Direction field) and the **string**
  (MusicXML's numbering, 1 the highest; MIDI 2.0's String Assignment). It rides in the
  snapshot's `NoteEvent` as it is: no allocation on the way to the instrument.
- **`Note::tech: Option<NoteTech>`** replaces `Note::art`. `None` — every note without one — is
  "the instrument decides", and is not written. It is written as a list of words:
  `"tech": ["pizzicato", "dir.up", "string.2"]`, `["palm_mute", "bend=200"]`.
- **The bowed view.** `Articulation`, `Bow`, `BowStart`, `BowPart` and `NoteArt` stay as the
  **typed view** of the bowed and recorded-string profiles: `NoteTech::art()` gives the
  `NoteArt` a note held before (its stroke one of the seven articulations), `NoteTech::from_art`
  the other way, exactly. The seven articulations are techniques with the codes
  sustain `0x1000`, legato `0x1020`, staccato `0x1100`, spiccato `0x1150`, pizzicato `0x11A0`,
  tremolo `0x1200` and the chop (Cantus `0x8001`); the bow's start and part are techniques of
  their groups; the bow and the string are the note's direction and string.
- **`Command::SetNoteTech { track, clip, techs }`** replaces `SetNoteArt`: each named note's
  techniques set as given, refused whole for a note not in the clip or named twice; its inverse
  holds the old values. Its undo-fuzz arm draws every group, the direction and the string.

### The playing profile (`play_profile_inst`)

`profile_of(spec, map)` gives the track's `PlayProfile`: its family, the techniques it offers
(in the order the brush shows them), whether a note takes a direction and how many strings,
its continuous expressions, its key names (a drum's pieces; a hosted map's key-switch zone,
hidden from the roll), and its tools (the strum tool for a plucked instrument). It is computed,
never stored, from the instrument: Arcus is *bowed*; Exemplar is *recorded strings* when its
zones carry articulations, *plucked* when they play the built-in plucks or its `profile` says so,
*plain* otherwise; Chorda is the *piano* (its pedals are controllers, never techniques);
Tympanum and Pulsus are *drums* with their pieces' names; the synths are *plain*; a hosted
instrument offers what its map lists.

### A hosted instrument's map (schema 92)

`Track::tech_map: Option<TechMap>` — what the user makes (or a later import builds): for each
technique, up to three messages sent before a note that carries it (a key-switch with its
velocity, a CC and its value, a program change), a default (the ordinario) sent before a note
without one, and the track's own named techniques (ids `0xC000 + n`, a group each). Set by
`Command::SetTechMap { track, map }`, its inverse the old map. The engine sends a message only
when the technique differs from the last one it sent on the track (Reaticulate's and Cubase's
behaviour), compiled into the snapshot as fixed arrays: no allocation on the audio thread.

### Writing them

The toolbar's *Technique* field is the brush: every note drawn or painted takes it, and it stays
chosen until changed. **M** (palm mute) and **X** (dead note) held while drawing add theirs. X
is bound bare to nothing; M is the mixer's *mute the selected strip*, so the roll takes the
bare M only while the pointer is over its grid with the Draw or Paint tool, on an instrument
whose profile has a palm mute — everywhere else M mutes as before. The technique lane (the
articulation lane of ADR 0158, widened) shows every technique's mark, and with a brush a drag
paints it across the notes it crosses (a chord's notes together), one undo step a stroke. Each
note shows its techniques as marks at its right end (or, too small for them, a corner in the
technique's colour) — drawn by hand, never text. The strum tool (a plucked profile's) turns a
selected chord into a down or up strum — the strings spread in time, the first accented, a
seeded humanise, the direction and the string in each note's techniques — or fills the
selection's span with a rhythm strip of strokes (↓ ↑, a muted chuck ✕, rests), one undo step.

### Copy and paste between instruments

A pasted note keeps every technique the target's profile offers, and its direction and string
where the target takes them; the rest are dropped and **reported** (a toast naming them), never
silently. `PlayProfile::keep(&NoteTech) -> (NoteTech, Dropped)` is the one rule.

## Consequences

- Schema 91 migrates every stored `art` into `tech` word for word; every older fixture loads and
  plays to the bit (`fixtures/v91.cantus`; the migration's test reads each older fixture's
  marks back through `NoteTech::art()`). Old builds refuse a schema-91 song.
- A note without techniques plays exactly as before on every instrument; a note with only the
  seven old articulations reaches each instrument through the same `note_art` call as before.
- MusicXML, the MCP server, DAWproject and the score read the bowed view (`art()`) unchanged;
  `roll-views` (ADR 0172) widens them to every technique.
- What MIDI 2.0 cannot carry (a bend's amount, a slide's target) stays Cantus data and goes
  out as per-note controllers where a host takes them (ADR 0171).

## What the tests hold

`play_profile` unit tests (every registry name round-trips; MIDI 2.0 codes split into
classification, subclass and variation as the profile's Figure 1 lays them out; one technique
per group; `from_art`/`art()` exact for every old combination; the words' serde); the undo fuzz's
`SetNoteTech` and `SetTechMap` arms; the schema-91 migration over every older fixture (the marks
of v81–v90 read back the same `NoteArt`); `fixtures/v91.cantus` and `v92.cantus`; the bowed and
recorded-strings tests of rounds 42–43 unchanged.

## Amendment — the first review's fixes (round 45, `fix-ui`, 2026-12-06)

The integrated review (`docs/round45/review-roll-1.md`) found the brush, the note's menu and the
paste report short of this decision. Decided by the integrator under the owner's mandate:

- **The brush is per playing family**, kept in the settings (`RollPrefs::brushes`): a technique
  chosen on a guitar stays with plucked tracks; a track whose profile does not offer the
  family's brush is never stamped with it, and its field shows that family's own choice.
- **The note's menu is the profile's** (*Techniques*): each group's techniques as check rows (a
  checked one, clicked, is taken away), the direction and the string where the profile takes
  them, *Remove techniques*, and a value field for a technique that takes one (clamped to its
  `Param::range`). The bowed view (`set_art`) is no longer called by the roll: a direction and a
  string change only by their own rows.
- **A lane stroke toggles**: one that starts on a note holding the brush's technique takes it
  away from every note it crosses; otherwise it paints it on. One undo step a stroke.
- **Moving or copying clips between tracks** keeps what each target plays, as pasting does
  (`keep_across_tracks`: a `SetNoteTech` after a move, in its undo step; a linked clip is left
  whole). The report is a card in the window's stack as well as the status line.
- **The strum** strums each chord of a selection on its own (`chords`), and can be drawn as a
  line (its direction from the line, its spread from the line's lean). Accent and humanise
  are the menu's rows beside the spread; all three are kept in the settings.
- **The held keys** count only while the roll is on screen for the track being edited; X is
  the roll's there as M is, and the typing keyboard does not see it.

## Amendment — the first integrated review (round 45, `fix-engine`, 2026-12-06)

`docs/round45/review-roll-1.md`; each item has a test that failed before its fix.

- **A track's own technique carries its group (A-M5).** `OwnTech::group` was never read: every
  own technique took the stroke slot, so an own colour replaced the note's stroke. Bits 13–11
  of an own technique's number are now its group (`TechId::own(group, k)`, `TechId::group`
  reads them), so a note places it with no map at hand and the stored words keep it
  (`user:2048` is own colour 0; `user:3`, as round 45's first maps wrote, is still a stroke).
  `TechMap::check` refuses an own technique whose number and `group` disagree; the Expression
  Map import numbers them so.
- **One range check (A-L2/C-4).** `NoteTech::check` — each value as its `Param` allows
  (`Param::allows`; a partial is 0 or 2–8), a string 1 to `MAX_STRING` (9, `tab::MAX_STRINGS`) —
  is the one rule: `from_words` (the MCP server's and the UI's parse) and `Command::SetNoteTech`
  refuse what it refuses; a stored song's words are brought into range on load
  (`from_stored_words`, `repaired`), never refused whole.
- **MIDI 2.0 (C-5, C-7).** A staccato with a marcato is Martellato (`0x11/0x7`, Table 9), with an
  accent the accented staccato (`0x11/0x3`); `0x10` subclasses 0 and 1 both read as the sustain
  (§4.1); a variation Cantus does not name reads as its subclass's technique (§6.1's fallback);
  the String Assignment's 7 is "other string" — sent for a seventh string and beyond, read back
  as no string named.
- **The profile's own tuning (B-M2).** `PlayProfile::tuning`, and `default_tuning()` (it, else the
  standard one for the strings): Gravis's String engine is a fretted bass of its 4–6 strings in
  the DSP's own tuning (`gravis::string::open_strings`), with the tab and the strum tool and
  no technique or direction, since it plays none. It plays a note on the string the note
  names (the tab's) where that string sounds it (`Gravis::name_string`), so the tab never
  shows a string the bass does not play; a note naming none plays as before, to the bit.
