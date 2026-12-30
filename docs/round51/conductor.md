# The conductor's score (public issue #4, BACKLOG §6p.1)

Branch `r51/conductor`. First leg: the engraver's side, the pictures for the owner, and this
plan. **Second leg (below): what does not depend on the look**, compiled and tested. The bar,
the menus and the margin wait for the owner's word on the pictures, so a user still has no way
to reach the new scopes. The decisions are in ADR 0202.

Pictures: `docs/round51/conductor/`. The music in them is engraved by the real engraver
(`cargo run -p cantus-score --example conductor_png`); the toolbar, menus and colours around it
are painted over in Python (`compose.py` there) after the built toolbars of round 51.

## The second leg

- `cantus-score`: `build::Builder` (an edit reads again only the parts it touched),
  `Page::visible`, `SystemMap::ink`, `DisplayList::notes_in` (the notes in a box),
  `source::Names` (each drawn note's place in the project; it also fixes a fault of today's
  score, where a click on the right half of a split clip took the left half's hidden note), and
  slurs in MusicXML, written and read.
- `cantus-ui`: `score_scope.rs`, `score_select.rs`, `score_job.rs` and what the pane, the bar
  and `app.rs` need for them. `tests/score_conductor.rs` holds it through
  `CantusApp::assemble`.
- `cantus-core/tests/undo_invariants.rs`: the fuzz draws a batch of `SetNotes` over several
  clips.

## The review of the second leg, finding by finding

An independent reading found eight faults and left two questions. All were true.

| | Fault | Test that fails without the fix |
|---|---|---|
| 1 | A score seen, left for one track and asked for again kept the track's picture | `a_score_seen_before_is_drawn_again` |
| 2 | An empty score kept the keys after a press elsewhere; it said nothing | `an_empty_score_says_so_and_lets_the_keys_go` |
| 3 | An edit reached notes of tracks the score no longer showed | `only_what_the_score_shows_is_edited` |
| 4 | A click on a linked copy took its sibling's track and clip | `a_linked_note_is_taken_where_it_is_clicked` |
| 5 | The keyboard's move to the area already focused left the score its keys | `the_arrows_are_the_scores_only_while_it_has_the_focus` |
| 6 | A job that failed took the newer one waiting with it. **Only a development build can show it**: the released one ends on a panic | `a_failed_job_does_not_take_the_next_with_it` |
| 7 | A piano's brace and its section's bracket were drawn on each other | `a_brace_inside_a_section_stands_within_its_bracket` |
| 8 | Linked clips that share ids with an unlinked one lit up apart | `linked_clips_sharing_ids_with_another_stay_a_pair` |
| – | One `<voice>` number on both staves of a part put the left hand under the right hand's slur | `a_voice_number_used_again_on_the_other_staff_is_another_line` |
| – | Cut, duplicate and quantize over several staves did one clip's part in silence | `edits_take_every_staff_or_none` |

Duplicate, quantize and delete now take every chosen note shown. Cut and copy hold one clip's
notes, as the clipboard does, and say so when there are more.

Each test was run with its fix undone, and fails. `score_conductor` 16, `score` 14,
`score_fonts` 2, `graphics_options` 6 and `about_community` 3 pass with the fixes.

An orchestra of 24 parts by 200 bars, six runs of a development build: 240 to 291 ms to
engrave, 0.9 to 1.1 ms a still frame (246 to 320 times less), 20 to 29 ms the frame after an
edit (9 to 14.7 times less). The test asks for 40 and 4.

For the MusicXML question the outside files are MuseScore's `testVoiceMapper2` (Sibelius 7's
numbering) and the W3C suite's `43i`. Neither holds a slur, so the tests add one `<slur>` to
each in the form of the W3C's `33c`: the voices are from outside, the slur is not.

## The third leg: the interface, compiled and tested

The pane is written as the pictures show it (`views/score_bar.rs`, `score_menus.rs`,
`score_part.rs`, `score_margin.rs`, `score_drag.rs`, `score_empty.rs`, `score_view.rs`); the
view is kept with the song (schema 111). Clippy with `-D warnings` is clean at 80cf9dda8 plus
the picture tool's repair. Of the 29 tests of `score_conductor`, 26 passed at the first run:

| Test | Fault | Correction |
|---|---|---|
| `view::the_bar_chooses_what_the_score_shows` | The program: the bar is drawn before the staves, so it went on saying *Drawing…* after they landed, until something else moved | A new picture asks for one more frame; one part says nothing meanwhile |
| `view::the_part_panel_sets_how_a_part_is_written` | The program: the menu round the *Name* field took Enter, Space, Home, End and the arrows, so the name was never kept and a space could run the lit row | `menu_keys::typing`: while that field is typed in, those keys are its own |
| `view::the_bars_are_numbered_over_a_score_scrolled_down` | The test, as far as reading tells: at 340 points the score almost fitted, so its top could not be scrolled away | The window of the test is 240 points tall |

**The three corrections, and the tests changed with them, have not been compiled.** They are
to be built and run in the merged tree, and the pictures taken there.

The pictures of the built pane, from `crates/cantus-ui` (files are named
`<state>-<theme>-<lang>-<per cent>.png`):

```text
shoot_conductor <dir> theme=slate,night,paper scale=1,1.5,2 lang=es
shoot_conductor <dir> theme=night scale=2 lang=en
```

The manual's four pictures are still to be taken, and its pages already point at them:
`cuerdas-night-en-200` is `docs/manual/img/score-conductor.png`, `cuerdas-night-es-200`
`score-conductor-es.png`, `parte-night-en-200` `score-part.png`, `parte-night-es-200`
`score-part-es.png`.

For the release notes, which are not this branch's (they say nothing of the score yet):

> - **A conductor's score.** The Score pane shows a track, the selected tracks, a folder or the
>   whole song, one staff over another. Choose notes over several staves with a box and move them
>   together, by mouse or keys, in one undo step, hearing them as they move. Legato notes get their
>   slurs, and the *Part* panel says how each part is written. Export what you see as MusicXML or
>   PDF. The manual's page *A conductor's score* says more, and what it does not do yet.

> - **Una partitura de director.** El panel Partitura muestra una pista, las pistas elegidas, una
>   carpeta o toda la canción, un pentagrama sobre otro. Elige notas de varios pentagramas con un
>   recuadro y muévelas juntas, con el ratón o el teclado, en un solo paso de deshacer, oyéndolas al
>   moverse. Las notas en legato llevan su ligadura, y el panel *Parte* dice cómo se escribe cada
>   una. Exporta lo que ves como MusicXML o PDF. La página *Una partitura de director* del manual
>   cuenta más, y lo que todavía no hace.

## The engraving, looked at again at 32 pixels a space

Corrected in `cantus-score`, for every score (the goldens changed with them): the tempo over
the time signature; dynamics centred under their notes, clear of the bar line, level with their
neighbours, midway between a keyboard's staves; *pizz.* and *arco* upright; slur tips in the
white; a beam lit when all its notes are; long names on two lines and short ones from the first
system when the page is narrow; the octave treble clef only above a flute's range.

## The design, second pass

`docs/round51/conductor/`: `partitura2-*.png` beside the first pass's pictures; `draw.sh` makes
them all (`compose2.py` paints what is not engraved). What the interface's leg must build:

- **The bar gives way in a set order**: the count at the right, the title, the word *Tamaño*,
  the four choices (they go into the source's field and its menu), *Seguir* and *Exportar* (into
  a `⋯` menu), the word *Parte*.
- *Archivos* becomes **Exportar**. It also holds *Import MusicXML* today, which is that
  command's only place in the program: it moves to the main File menu.
- The chosen part is its name's cell in the margin; no band runs through the music.
- The rubber band is drawn under the ink. `notes_in` finds its notes, `score_take` selects them.
- Notes being moved: the old heads pale, the new ones lit, the distance in a tag in the white
  under the staff.
- Scrolled inside a tall system: a ruler with its bar numbers at the top.
- The first engraving on its way: names, brackets and empty staves at once, and the count's
  place says *Dibujando 19 partes…*.
- Saving what the pane follows with the song or the workspace.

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
| The control that picks a selection, a folder or the song (the scopes are written) | 1 |
| Selecting with a box (click, Shift+click, moving and deleting are written) | 3 |
| Choosing a note's voice by hand (divisi that cross; more than two voices). Needs a voice on `Note`: a schema bump | 2 |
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
- Undo fuzz: no new arm while decision 6 holds; a `Batch` of `SetNotes` over several clips is
  among its draws (it was not).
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
by hand, hairpins and text; the reply to the issue must say so.

Note that the manual voice bumps the schema and touches `Note`, so it should not share a leg with points 1 and 3.

## For the reply to issue #4

To send only once the interface is merged and released, and only with the owner's word.

**Answered:** selected tracks, a folder or the whole song as one conductor's score, in the
song's order or an orchestra's; two voices on a staff, found from the notes; slurs from
*Legato* and the marks of the Techniques lane; notes chosen on several staves with clicks or a
box, moved together with the keys or the mouse in one undo step, and heard as they move; PDF
and MusicXML of what is shown.

**Still missing, to say plainly:**

- a note's voice cannot be chosen by hand, and a staff has two voices at most;
- hairpins (dynamics come from the notes' velocity), written expression text, lyrics and chord
  symbols;
- a percussion staff: drum kits are left out, and the source's menu names them;
- hiding staves that are empty in a system;
- one file with each part apart: today one exports a track at a time;
- cut and copy hold one clip's notes. Moving, duplicating, quantizing and deleting take every
  chosen note.

No dates.
