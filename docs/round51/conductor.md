# The conductor's score (public issue #4, BACKLOG §6p.1)

Branch `r51/conductor`, from `da54c4aa3`. This leg: the engraver's side, the pictures for the
owner, and this plan. **No interface code yet**: a user sees nothing new until the pictures are
approved and the second leg is built.

Pictures: `docs/round51/conductor/`. The music in them is engraved by the real engraver
(`cargo run -p cantus-score --example conductor_png`); the toolbar, menus and colours around it
are painted over in Python (`compose.py` there) after the built toolbars of round 51.

## What already works

| | Where |
|---|---|
| Several parts engraved as one system: shared columns, breaks and justification; staves stacked by skyline | `cantus-score::layout` |
| Every note track of the song in one PDF or MusicXML file | `Scope::Song`; not on screen |
| A piano's two hands: the split follows them, or a fixed note | `hands.rs` |
| Two voices on a staff, found from the notes: a line against a held note is the second | `voices.rs` |
| Marks from the Techniques lane: staccato, staccatissimo, spiccato, tenuto, détaché, louré, portato, accent, marcato; pizz./arco, col legno, sul pont., sul tasto, con sord., flaut.; tremolo, harmonics, bows, the guitar's | `techmarks.rs` |
| Dynamics from velocity, per part | `build.rs` |
| Click to select, ↑ ↓ to move, Delete, note input: one clip at a time | `score.rs` |

## What was missing, and what this leg wrote

Written and tested in `cantus-score` (`conductor.rs`, `layout/slurs.rs`, `tests/conductor.rs`):

- **Sections**: a part's section from its name (six languages), else from its track's
  instrument. Neighbours of one section take a bracket and share their bar lines (singers'
  stop at each staff); violins I and II a thin bracket outside it.
- **Short names** on later systems ("Vln. I", "Cb."), in the language of the name.
- **Orchestral order**, on request; the song's order is the default.
- **Slurs from Legato**. They cover what sounds joined (`note_art::tie_legato`): from the note
  before the first marked one, on to the last. A rest, a note with its own bow, or a repeated
  pitch ends one. They clear the notes and articulations and break over systems.
- **`SystemMap::items`**: a painter can skip a system that is out of sight.

Two faults the pictures showed, corrected for every score:

- *arco* (and *ord.*, *senza sord.*) was never written when the notes after a *pizz.* had no
  technique at all, and *pizz.* was said again on every system.
- A piano's dynamics went under the left hand when the right hand rested; they now stand
  between the staves.

**What changes for a user even without the new pane:** Legato notes gain slurs, and the two
corrections above, in the pane, the roll's staff and the PDF. Every older golden file is
unchanged.

Still missing:

| | Point of #4 |
|---|---|
| The Score pane showing a selection, a folder or the song; the control that picks it | 1 |
| Selecting across staves and moving them in one step, all heard | 3 |
| Choosing a note's voice by hand (divisi that cross; more than two voices). Needs a voice on `Note`: a schema bump | 2 |
| Slurs in MusicXML, written and read | 2 |
| Hairpins, written expression text, lyrics, chord symbols | 2 |
| A percussion staff: a kit is written at its MIDI pitches today | — |
| Hiding a section's empty staves; one PDF of the selection with separate parts | — |

## Decisions, with my pick

1. **Source: a four-way switch, `Pista · Selección · Carpeta · Canción`**, first in the bar,
   and beside it a field that says what is shown ("Cuerdas y piano") and opens the folders and
   the order of the parts. *Pista* stays the default. *Selección* is the arrangement's own
   track selection (`track_selection()`), so Ctrl- and Shift-click on headers need nothing new.
2. **One "Parte" field instead of six loose ones.** Clef, staves, split, transposition, grid
   and name belong to one part; with twenty staves the bar must say which. It opens a panel
   with that part's settings, and a click on a staff's name chooses the part. *Pista* uses the
   same bar, so there is one design, not two.
3. **The track's colour in the margin**, one bar per part, and a faint band behind the chosen
   one: the link to the arrangement, without colouring the notes.
4. **Wrapped systems only, for now.** A long strip with the names held at the left would suit
   an orchestra taller than the pane; it comes later, with a *Vista* field of its own.
5. **The score keeps its own selection**, a list of (track, clip, note). `selected_notes` means
   one clip everywhere else (the piano roll, the clipboard, some twenty files): it stays the part of the
   selection inside the selected clip. Widening its meaning would let Delete in the piano roll
   remove notes it does not show.
6. **Moving is one `Batch` with one `SetNotes` per clip**: no new `Command`, no new undo-fuzz
   arm. If any note cannot move (0–127), none does, as today.
7. **Heard as they move**: `audition` each track's new pitches together, at most one chord per
   track and sixteen notes in all, so an orchestra's selection is not a burst.
8. **A viola's Auto clef is the alto clef, by its name.** Auto counts ledger lines and gives
   violas a treble clef today; the pictures set *Do en 3.ª* by hand. Not written yet.
9. **Kits stay out of the conductor's score** until a percussion staff exists, and the source
   menu says so. Writing a kick as a low C would be wrong.

## Cost of a big ensemble

Measured by `conductor_png cost` (optimised, the machine busy with the release suite; best of
five):

| | Build the score | Engrave it | Items |
|---|---|---|---|
| 7 parts, 200 bars | 47 ms | 43 ms | 17 000 |
| 24 parts, 200 bars | 160 ms | 134 ms | 59 000 |
| 40 parts, 200 bars | 282 ms | 231 ms | 97 000 |

Today all of it runs on the interface's thread after every edit. For one part that is a few
milliseconds; for 24 parts **each nudge would freeze the window for about 0.3 s**. So the first
delivery must include both:

- the logical score built per part and kept, so an edit rebuilds one part (some 7 ms);
- the engraving done on a worker thread, the last picture staying until the new one is ready,
  with the selected notes and the playhead always drawn live.

Scrolling and playing never engrave again. The painter still walks every item each frame; it
should skip whole systems with `SystemMap::items`.

## The tests it needs

- Through `CantusApp::assemble`: select three headers → the pane draws three parts; pick a
  folder → its tracks, in order; close the folder → the same score; delete a shown track → the
  pane falls back without a panic; save, reload → the same source.
- A box over three staves selects those notes and no others; ↑ moves them a degree in the key;
  one Ctrl+Z restores all; `auditions` holds a note of every track.
- A note at 127 in the selection: nothing moves in any clip. A looping clip's repeat moves its
  one note once. A muted or frozen track: shown, and its edits refused as in the piano roll.
- Delete in the piano roll with a wider score selection removes only its clip's notes.
- Undo fuzz: no new arm while decision 6 holds; an existing `Batch` of `SetNotes` over several
  clips must be among its draws (to check).
- Frame budget: 24 parts of 200 bars, the cached frame compared with a reference timed beside it
  (never a fixed ms: RELEASING L3–L5).
- Both locales; narrow pane (the bar folds); the pictures again from `shoot_score`.

## The smallest delivery that answers points 1 and 3

1. `Scope::Tracks(…)` for *Selección* and *Carpeta*, and `Scope::Song` on screen, through
   `conductor::arrange`; the switch, the source field, the *Parte* field.
2. The per-part build and the worker thread (above).
3. The margin's colours, the chosen part, scrolling by system, the painter skipping by
   `SystemMap::items`.
4. The score's selection: click, Shift-click, box; ↑ ↓, Ctrl+↑ ↓ and Delete in one step; heard
   together.
5. The PDF and MusicXML of what is shown.

It also brings slurs, which is part of point 2. **Point 2 would then still lack** voices chosen
by hand, MusicXML slurs, hairpins and text; the reply to the issue must say so.

Next free ADR: 0202 (the conductor's score); write it with the second leg. Note that the manual
voice bumps the schema and touches `Note`, so it should not share a leg with points 1 and 3.
