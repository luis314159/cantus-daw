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
7. **A strum reads as one chord** (`cantus-score/src/build.rs`, `unspread`): notes with a
   stroke's direction started within a thirty-second of the first read at its start. The e2e
   found the strum tool's spread chord written as two chords tied over, on the staff and the
   tab alike.
8. **Passages** — `samples::guitar()` (every technique, in the golden passages: new
   `guitar-wrap.txt`, `guitar-a4.txt`; the other goldens unchanged) and `samples::bass_tab()`.

## Tests (Windows; clippy `--all-targets -D warnings` clean on cantus-core, -score, -project, -ui)

- `cantus-core`: lib 687 (new: `notation::the_tab_staff_follows_the_instrument_until_chosen`,
  `tab::a_hammer_on_stays_on_the_string_it_comes_from`); the undo fuzz 23 (schema 96's field).
- `cantus-project`: all 39 binaries green; `format` 91 (new: `schema_96_keeps_each_parts_tab_staff_choice`;
  the newest-fixture tests read `v96.cantus`; every older fixture loads).
- `cantus-score`: `tab_staff` 10 (the strings, the lane's frets centred under their heads with
  their lines cut and nothing touching; the staff's beam groups flat under the tab, every stem
  below the numbers; the techniques in tab form once; the staff alone; a bass as tab alone and
  a click on a number; the PDF read back by lopdf; the W3C's 71e and MuseScore's two tab exports
  round-tripped; Cantus's own linked tab; a strum's spread as one chord), `engraving` 5 (the new
  `guitar-*` goldens; every other golden unchanged), `musicxml_tech` 8, `musicxml_roundtrip` 6,
  `musicxml_tech_review` 5, `pdf` 3, lib 33.
- `cantus-ui`: `tab_staff_e2e` 3 (through `CantusApp::assemble` and the roll's own `show`: the
  brush and the strum, the score as the PDF engraves it, the PDF exported and read by lopdf;
  the choice one undo step, saved, carried by MusicXML and back through the import; the open
  lane under the roll); lib 729, `roll_views` 9 (two assertions moved: the bend's amount is the
  tab's `full`, and the linked tab writes each hammer-on and pull-off twice, as MuseScore's
  file does), `roll_fix_ui` 32, `roll_techniques_e2e`, `score` 14, `agent_tools` 14,
  `app_flows` 74.
- **Not this branch's (it touches no piano-roll file):** `fix2_model::a_quick_double_click_on_empty_grid_draws_a_note_and_opens_no_menu`
  (looks for the old `pr-note-art-menu`; this branch does not touch the piano roll) — for
  `int-fix`.

## The shots for the owner

`docs/round45/tab-staff/` (`cargo run -p cantus-ui --example shoot_tab_staff -- <dir> es`):

- `guitar-pane-{night,paper}-{100,125}-es.png` — the Score pane with a guitar part «Pentagrama +
  tablatura» (the field *Notación* in the toolbar): palm mutes, a dead note, H and P, a
  strummed E minor down and up, a full bend, a slide, `<12>`, sixteenths, a held note with
  vibrato tied over the bar (`(3)`).
- `bass_tab-pane-{night,paper}-{100,125}-es.png` — a four-string bass «Solo tablatura».
- `guitar-a4-layout.png` — the guitar's A4 page as the PDF lays it out; `guitar-a4.pdf` the PDF
  itself.

Looked at before handing over: nothing collides, every number is centred on its line with a
gap cut in it, stems start below the last line clear of every number, the beams are the
staff's groups, the bracket and the bar lines join both staves. One thing for the owner's eye:
on the four-string bass the small TAB clef stands close to the time signature (0.9 space).

**Pregunta para el dueño:** «En la partitura y el PDF, la guitarra se escribe ahora con su
pentagrama y la tablatura con ritmo debajo (como Guitar Pro): números en las cuerdas, plicas y
barras debajo, P.M., bends, ligados y rasgueos en forma de tablatura. ¿Te gusta así por defecto,
o prefieres otra separación entre pautas, otro tamaño de los números, o las letras H/P junto a
los arcos en vez de encima de la tablatura?»

## Verified only in emulation

- The PDF is read back by lopdf (its text: the numbers, `<12>`, `(3)`, P.M., `full`); the
  page picture is the display list the PDF writes, drawn by Cantus's own painter. No other
  PDF renderer, no printer: rendering the PDF with pdfium (a downloaded wheel) was refused by
  this session's permissions, so the owner's reader is the checklist's item.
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

- **Touched outside my own files** (each line marked `r45:tab-staff`): `cantus-core/src/tab.rs`
  (roll-views': the hammer-on clause and `TabNote::legato`), `cantus-score/src/layout/
  techmarks.rs` (roll-views': `guitar_words`), `musicxml.rs`, `musicxml_in.rs`,
  `musicxml_tech.rs` (roll-views' lines: the linked tab, the tie twin), `layout/system.rs`,
  `columns.rs`, `notes.rs`, `sky.rs`, `draw.rs` (round 32's), `cantus-ui/src/score.rs`,
  `views/score_bar.rs`, `views/score_paint.rs` (small, marked), `tests/roll_views.rs`
  (the bend's amount is now the tab's `full`), the shared `undo_invariants.rs`,
  `beta-checklist.md`, `DEVELOPING.md`.
- **Schema 96** was the polish builder's reserved number, unused; the newest-fixture tests in
  `format.rs` now read `v96.cantus`. If another branch lands a 96, renumber this one.
- `cantus-ui` gains `lopdf` as a dev-dependency (already in the tree through cantus-score).
- The roll-views e2e's MusicXML now carries a linked tab staff for a guitar part (its old
  assertions still hold).
