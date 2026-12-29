# ADR 0202 — The conductor's score: several tracks on one page

**Status:** proposed (round 51; the look is with the owner) · **Date:** 2026-12-28 ·
**Schema:** none · **Extends:** ADR 0075 (the score), ADR 0172 (techniques in notation)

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
   list lapses.
6. **An edit of the selection is one `Batch` with one command per clip**: one undo step, no new
   command. If one note cannot follow (the keyboard's range, the edge of what its clip shows, a
   frozen track) none moves, so a chord stays a chord.
7. **What moved is heard**: each track's first chord, at most sixteen notes in all, shared out
   so that no track is silent. A key held down stops each step's notes before the next.
8. **A drawn note has a name of its own** (`source::Names`). The halves of a split clip, and a
   linked copy made unique, hold the same note ids for different notes; a click has to find the
   right one. Where ids do not clash the name is the id.
9. **Two parts or more are engraved on a thread**; one part still is in the frame that needs
   it. The last engraving stays until the next lands, with the selection and the playhead drawn
   live on it. The thread takes only the newest job waiting, reads again only the parts that
   changed (`build::Builder`), and a result of another scope is dropped. A result the project
   has already moved past *is* shown if it is newer than the picture there: otherwise holding a
   key down would freeze the score until it was let go.
10. **The painter skips systems out of sight** (`Page::visible`).

## Consequences

- Legato notes gain slurs in every score, on screen and in the PDF.
- For some 0.3 s after an edit, an orchestra's picture shows the notes where they were. A click
  is resolved through the picture's own names, and a note deleted since is no note.
- Still missing from the issue: choosing a note's voice by hand (a schema change), hairpins,
  written text and a percussion staff.

## What the tests hold

- `cantus-score`: the builder gives the score a whole build gives, after every kind of edit; a
  window's ranges hold every item whose ink is in it; a box takes heads over the staves; names
  over split, linked and unique copies; slurs read from the W3C suite's `33c-Spanners-Slurs`,
  written, and read back with Cantus's own words taken out.
- `cantus-ui/tests/score_conductor.rs`, through `CantusApp::assemble`: the scopes; clicking on
  three staves and the arrow keys, one undo step a press, each track sounding; refusals whole;
  the piano roll's Delete; linked and split clips; the last picture staying; and a frame of 24
  parts by 200 bars against the engraving timed beside it.
- The undo fuzz draws a batch of `SetNotes` over every clip.
