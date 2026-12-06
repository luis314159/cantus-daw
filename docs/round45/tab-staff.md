# Round 45 — `tab-staff`: the rhythmic tablature staff in the score (ADR 0172's amendment, schema 96)

Builder `tab-staff`, branch `r45/tab-staff` from `r45/integration` 208678ba2. The owner's
decision (2026-12-06): the tab lane stays under the piano roll as the default view for guitar
and bass, **and** the engraved score and its PDF get a rhythmic tablature staff, as Guitar Pro
writes one, as a score setting. The decision and its rules are ADR 0172's amendment
(`docs/adr/0172-other-views-of-the-same-notes.md`, *the rhythmic tablature staff*).

## What was built

1. **The setting** — `ScoreSettings::tab_staff: Option<TabStaff>` (`cantus-core/src/notation.rs`,
   schema 96): *Staff* · *Staff + tablature* · *Tablature only* («Pentagrama» · «Pentagrama +
   tablatura» · «Solo tablatura»), the field **Notation** («Notación») in the score panel's
   settings row beside *Clef* and *Staves*, offered only for a fretted part (whose *Split*
   field it replaces: a guitar's hands never split). `None` follows the instrument:
   «Pentagrama + tablatura» for a fretted part. One `SetTrackScore`, one undo step; migration
   95→96 (writes nothing), `fixtures/v96.cantus` (the first track «Solo tablatura»), the undo
   fuzz's score-settings arm draws it.
2. **The tab staff** — `cantus-score/src/layout/tab.rs` and `tabmarks.rs`: N lines for N
   strings from the part's tuning, 1.5 spaces apart, Bravura's TAB clef, the time signature
   aligned with the staff's; the tab lane's fingering (`Part::places`, also used by MusicXML
   now); numbers centred on their lines under their noteheads with the line cut round them
   (`Item::Fret`, selectable, hit like a head); `x`, `<12>`, `(3)` for a tied continuation;
   the staff's rhythm and beam groups under the tab (stems down below every number, flat
   beams, flags, dots, a half note's short stem, rests in the middle, tuplet numbers); P.M.
   with its dashes, a bend's curved arrow with `full`/`½`, slides as lines, H/P arcs with
   their letters, vibrato's wave, strum arrows, A.H., T. The staff leaves those words to the
   tab when both are shown. The staff and its tab are joined by a bracket with the bar lines
   through both; systems break together (the tab is one more staff of the system, stacked by
   skylines, each staff its own height).
3. **The fingering rule's clause** (`cantus-core/src/tab.rs`, roll-views' file, marked
   `r45:tab-staff`): a single note hammered on, pulled off or slid from the note before stays
   on that note's string where it can — the lane and the staff agree, and an H/P arc joins
   two numbers of one string.
4. **The PDF and the screen** — `Item::Fret` drawn by the PDF writer (the regular face, as
   text: a reader finds the numbers), the score pane's painter (in the selection's colour when
   selected), the reference rasteriser. Under the piano roll, while the tab lane is open, the
   staff there leaves the tab staff out (the lane is the tab); the Score pane, the PDF,
   printing and MusicXML keep it.
5. **MusicXML's linked tab staff** — written: `<staves>2`, `<clef number="2">` TAB,
   `<staff-details number="2">` with `<staff-lines>` and the tuning, the staff's voices again on
   staff 2 with `<string>`/`<fret>`; «Solo tablatura» one TAB staff; read: the choice
   (`InPart::tab_staff`), kept by the import; a tied continuation on the tab is no longer read
   as a second note.
6. **Glyphs** — `6stringTabClef`, `4stringTabClef`, `bracketTop`, `bracketBottom`,
   `guitarVibratoStroke`, `arrowheadBlackUp/Down` appended to the generated table
   (`tools/score/gen_bravura.py`, a rename for the names that start with a digit).
7. **Passages** — `samples::guitar()` (every technique, in the golden passages: new
   `guitar-wrap.txt`, `guitar-a4.txt`; the other goldens unchanged) and `samples::bass_tab()`.

## Tests (Windows; counts below)

TESTS-HERE

## The shots for the owner

SHOTS-HERE

## Verified only in emulation

- The PDF is read back by lopdf (its text) and rendered by pdfium (`tools/score/pdf_png.py`);
  no printer, no other PDF reader was used.
- MusicXML: Cantus's export is read back by Cantus, and MuseScore's and the W3C's files are
  read by Cantus; opening Cantus's linked tab in MuseScore 4 or Guitar Pro 8 is the
  checklist's item (Ronda 45, `tab-staff`).
- Gould's *Behind Bars* was not at hand: the conventions followed are the ones the guitar
  chapter is known for and Guitar Pro and MuseScore draw; the page numbers are the owner's to
  check (ADR 0172's amendment says so).

## Left (owner only)

- His eye on the sheet below (the question in Spanish) and on the checklist's Ronda 45
  `tab-staff` items: a real guitar part in the panel, the PDF in his reader and on paper,
  Cantus's MusicXML opened in MuseScore 4 and Guitar Pro 8, a Guitar Pro or MuseScore tab
  imported.
- The tablature section's page numbers in his copy of *Behind Bars*.

## Notes for the integrator

NOTES-HERE
