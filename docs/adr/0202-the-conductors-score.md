# ADR 0202 — The conductor's score: several tracks on one page

**Status:** accepted (round 51; the look approved 2026-12-29) · **Date:** 2026-12-29 ·
**Schema:** 111 · **Extends:** ADR 0075 (the score), ADR 0172 (techniques in notation)

*Numbered on the `r51/conductor` branch; the integrator renumbers it if needed.*

## Context

A user asked for it (public issue #4): the tracks of an arrangement stacked as a conductor
reads them; more than one voice, slurs and expression that agree with the Techniques lane; and
notes selected and nudged across the staves together, heard as they move. The engraver already
set several parts as one system, but only for the song's MusicXML. On screen the score was one
track's, its selection one clip's, and every edit engraved it again on the interface's thread.

## Decision

1. **A scope names a choice, not a list of tracks**: a clip, a track, the selected tracks, a
   folder, the song (`score::Scope`; `score_scope::Source` is what the pane follows). It is
   resolved each frame, so moving a track into the folder changes the score. A folder that is
   gone, and a selection of one track, fall back to the selected track's part.
2. **Several parts are arranged by section** (`cantus_score::conductor`): from the part's name,
   else its instrument; brackets and joined bar lines, short names on later systems. The song's
   order is the default, an orchestra's on request.
3. **Drum kits are left out of a score of several tracks** until there is a percussion staff: a
   kick is no low C. The song's **MusicXML keeps them**, as it did before: a file for another
   program must not lose a track without a word.
4. **Slurs come from the Legato technique**, which is what sounds joined; there is no second
   thing to keep in step. In MusicXML they are `<slur>`s, and another program's `<slur>`s are
   read as Legato on every note after the first, unless the note says how it is struck or
   joined. A slur inside a longer one, and two that meet on a note, come back as one: Legato
   cannot tell them apart.
5. **The score has a selection of its own**, notes over any of its tracks and clips
   (`score_select`). `selected_notes` keeps its meaning everywhere else, notes of the selected
   clip, and is the part of the selection inside it. When it is changed elsewhere, the score's
   list lapses. **Nothing the score does not show is ever edited from it**: a note of a track
   out of the scope, or out of its clip's window, is not among the chosen ones.
6. **An edit of the selection is one `Batch` with one command per clip**: one undo step, no new
   command. If one note cannot follow (the keyboard's range, the edge of what its clip shows, a
   frozen track) none moves, so a chord stays a chord. Delete, duplicate and quantize take
   every chosen note the same way. Cut and copy hold the notes of one clip, as the clipboard
   does; over several clips they say so and do nothing.
7. **What moved is heard**: each track's first chord, at most sixteen notes in all, shared out
   so that no track is silent. A key held down stops each step's notes before the next.
8. **A drawn note has a name of its own** (`source::Names`). The halves of a split clip, and a
   linked copy made unique, hold the same note ids for different notes; a click has to find the
   right one. Where ids do not clash the name is the id. **Each placed clip names its own
   notes**, linked siblings too: a click on the violas' copy is on the violas' track. The
   siblings light up together, are edited once, and a move is allowed where any copy on the
   page can show it.
9. **Two parts or more are engraved on a thread**; one part still is in the frame that needs
   it. The last engraving stays until the next lands, with the selection and the playhead drawn
   live on it. The thread takes only the newest job waiting, reads again only the parts that
   changed (`build::Builder`), and a result of another scope is dropped. A result the project
   has already moved past *is* shown if it is newer than the picture there: otherwise holding a
   key down would freeze the score until it was let go. A job that fails says so once and does
   not take the newer one waiting with it.
10. **The painter skips systems out of sight** (`Page::visible`).
11. **The keys are the score's only while the last press was in it.** A press anywhere else, or
    the keyboard's own move to another area, gives them back, even when the score is empty.
12. **Names leave the staves their room.** One line up to twenty spaces, then two, then an
    ellipsis; when the full names take more than 13 % of the width, the first system shows the
    short ones, as the later ones do.
13. **What the pane shows is kept with the song**: `Project::score_view`, the source and the
    order of the parts, schema 111 (110 was the newest on every branch of the round).
    - *Why not the workspace.* A folder is one song's. Kept in the workspace, *Folder* could
      come back but not which folder, and one song's orchestral order would open the next. The
      pane's size and *Follow* are in neither today: they last as long as the session. A
      track's tab lane (schema 95) is the precedent for a view kept in the song.
    - *It is no edit.* Choosing another source or order adds no undo step and does not mark
      the song as changed. The choice lives in the interface, is written into the copy being
      saved (`score_scope::as_saved`) and is read when a song is put in place. So a song
      closed without saving opens as it was last saved.
    - *Older songs* show the selected track's part, as they did. That default is not written:
      a song that never used the pane saves the same bytes but for the schema's number.
    - *Older builds.* Beta.24 reads up to schema 106 and refuses the file, saying a newer
      Cantus saved it. It would refuse any song of this release for schemas 107 to 110, so
      this one costs its users nothing more.
14. **Dragging notes is one gesture**: the note held moves by steps of the staff, the others by
    the same semitones, live, merged into one undo step. Brought back or Esc, no step is left.
15. **A level one long note holds is written.** ADR 0075 writes a level one step away only when
    the next attack confirms it, so that an accent in a run writes nothing. A part that came
    down to *p* on a whole note before its rests, or on the last note, therefore said nothing.
    One step is now also written when the note lasts three quarters of a bar, or half a bar
    with a bar of silence (or the end) after it, and lies eight of velocity or more from the
    note the marking in force was written for. A short note before a rest still writes nothing:
    a plucked line would fill with markings.

## Consequences

- Legato notes gain slurs in every score, on screen and in the PDF.
- Every score's engraving changed a little, and its goldens with it: the tempo stands over the
  time signature; a dynamic is centred under its note, clear of the bar line, level with its
  neighbours, and midway between a keyboard's staves; *pizz.* and *arco* are upright; a slur's
  tips end in the white between two lines; the octave treble clef is chosen only above what a
  flute reads on ledger lines.
- For some 0.3 s after an edit, an orchestra's picture shows the notes where they were. A click
  is resolved through the picture's own names, and a note deleted since is no note.
- Still missing from the issue: choosing a note's voice by hand (a schema change), hairpins,
  written text and a percussion staff.

## What the tests hold

- `cantus-score`: the builder gives the score a whole build gives, after every kind of edit; a
  window's ranges hold every item whose ink is in it; a box takes heads over the staves; names
  over split, linked and unique copies; slurs read from the W3C suite's `33c-Spanners-Slurs`,
  written, and read back with Cantus's own words taken out; a voice number that both staves of
  a part use, on MuseScore's `testVoiceMapper2`, and one line that changes staff, on the W3C
  suite's `43i`.
- `cantus-ui/tests/score_conductor.rs`, through `CantusApp::assemble`: the scopes; clicking on
  three staves and the arrow keys, one undo step a press, each track sounding; refusals whole;
  the piano roll's Delete; linked and split clips; the last picture staying; and a frame of 24
  parts by 200 bars against the engraving timed beside it.
- The undo fuzz draws a batch of `SetNotes` over every clip.
