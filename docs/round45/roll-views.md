# Round 45 — `roll-views`: the same notes, other views (ADR 0172, schema 94)

Builder `roll-views`, branch `r45/roll-views` from `r45/roll` at 2e6c062aa. The decision and
its sources are ADR 0172 (`docs/adr/0172-other-views-of-the-same-notes.md`).

## What was built

1. **Tablature** — `cantus-core/src/tab.rs` (the tuning, the capo, the lowest-position rule
   with chords searched whole, natural harmonics at their node), the tab lane under the roll
   (`cantus-ui/src/views/tab_view.rs`, `tab_paint.rs`): on the roll's time axis, string names
   beside *TAB*, fret numbers with their length, the techniques as tab marks (P.M. and its
   dashes, x, `<12>`, `/` `\`, H and P arcs, bend arrows with `full`/`½`, vibrato's wave, T,
   A.H.); typing frets edits the notes (one undo step, two digits merged), `Alt+↑/↓` moves a
   note to the next string, a cursor writes new notes. A tuning menu (eight presets) and a
   capo menu in the lane's header. Carved by `score_view::carve`, so the lane shows with no
   hook in roll's files.
2. **The drum grid's rows** — `views/drum_grid.rs`: named rows (the user's map, the profile's
   names, General MIDI for a hosted kit on request), only the used rows by default, *All rows*
   as a setting. Shown in the roll once roll's `Axis::build` hook lands (asked 2026-12-05).
3. **The score's technique marks** — `cantus-score/src/layout/techmarks.rs`: articulations,
   harmonics, x and diamond heads, the arpeggio with its arrow for strums, bow marks,
   tremolo strokes, the words (pizz./arco, col legno, sul pont., con sord., P.M. with its line,
   H, P, bends, vib.); Bravura glyphs added through `tools/score/gen_bravura.py`.
4. **MusicXML's techniques** — `cantus-score/src/musicxml_tech.rs`, read and written, with
   the passage's words read, a fretted part's `<staff-details>` tuning, `<string>`/`<fret>`
   from Cantus's fingering.
5. **The MCP tools** — `cantus-ai/src/tools_tech.rs`: `get_play_profile`,
   `get_note_techniques`, `set_note_techniques`; `get_clip_notes` gives each note's `tech`.
6. **Playing it live** — `cantus-ui/src/live_tech.rs` wired into `record_session.rs`: a
   key-switch zone and a pedal choose techniques; the zone's keys are not recorded; recorded
   notes carry the choice.
7. **Cubase's Expression Maps** — `cantus-project/src/expressionmap.rs` and
   `cantus-ui/src/tech_import.rs`: *Expression Map…* on a hosted instrument's toolbar.
8. **Schema 94** (`ScoreSettings::{tab, drum_names, all_rows, live}`), a no-op 92→93
   placeholder for roll's 93, the fixture block, the undo fuzz's score-settings arm drawing
   the new fields from a second generator.

## Tests (Windows; clippy `--all-targets -D warnings` clean on every crate touched)

- `cantus-core`: `tab::tests` 10 (the rule: single notes at their lowest fret, the open E chord
  0-2-2-1-0-0, a strum's named strings, no shared string, a named string kept, harmonics on
  their node, the capo, off the neck, the presets, crowded clusters); `notation` 2; the undo
  fuzz (23 tests) with the score-settings arm drawing schema 94's fields.
- `cantus-score`: `musicxml_tech` 8 (the outside files), `musicxml_roundtrip` 6 (every Cantus
  technique round-trips with strings and frets), the engraving and PDF goldens unchanged.
- `cantus-project`: `expressionmap` 3 (real maps), `format` 89 (schema 94's test; the newest
  fixture is v94), every older fixture loading.
- `cantus-ai`: all green; `mcp-tools-list.json` regenerated on purpose (+3 tools).
- `cantus-ui`: lib 696 (`live_tech` 5), e2e `roll_views` 7 through `CantusApp::assemble`
  (tab and score from a guitar part, an edit in the tab = the same edit in the roll in one undo
  step, the drum rows, a MuseScore file in and out, a key-switched recording, the MCP tools
  through a real client, an Expression Map onto a track), `agent_tools` 14, `ai_mcp_boot`,
  `app_flows` 74, `fix2_model` 8, `score` 14.
- The marks' contrast measured on the PNGs (`tools/roll_views/contrast.py`): ≥ 6.8:1 for every
  word and number, ≥ 7.7:1 for the string lines, Night and Paper at 125 %.

## Outside files

| Where | File | Source | Licence |
|---|---|---|---|
| `crates/cantus-score/tests/outside/` | `32a-Notations.musicxml`, `32d-Arpeggio.musicxml`, `71e-TabStaves.musicxml` | W3C Music Notation CG test suite, <https://github.com/w3c-cg/musicxmlTestSuite> | MIT |
| same | `testHammerPull.xml`, `testGuitarBends_ref.xml`, `testInferredTechnique.xml`, `testArticulationCombination_ref.xml` | MuseScore Studio's MusicXML tests, <https://github.com/musescore/MuseScore/tree/main/src/importexport/musicxml/tests/data> | GPL-3.0 (`cantus-score` is GPL-3.0-or-later) |
| `crates/cantus-project/tests/outside/` | `symseries-cello.expressionmap`, `symseries-horns.expressionmap` | Yves Stadler's Symphony Series maps, <https://github.com/mvy/symseries-exprmap> | MIT |

Bravura's metadata (`Bravura.json`, Steinberg, SIL OFL) and SMuFL's `glyphnames.json` were read
from `F:\projects\daw-r45\downloads\roll-views\bravura\` to regenerate the glyph table; neither
is kept in the repository (as before).

## Verified only in emulation

- Live techniques: the zone and the pedal are tested with synthetic `NoteInput`s and
  `ControlInput`s through `ingest_note_inputs` (the recording path), never with a real MIDI
  keyboard (the engine drops the zone's keys and the pedal's controller from live input, and
  the live notes reach the instrument with the chosen technique — tested through the manual
  processor) — the checklist's Ronda 45 item asks the owner.
- The Expression Map import is tested with two real maps (Symphony Series); whether a real
  library then switches as it should needs a hosted library with key-switches (checklist).
- MusicXML: the outside files are read and Cantus's output is read back by Cantus; opening
  Cantus's export in MuseScore or Guitar Pro is the checklist's item.

## Left (owner only)

- The design sheet's question (below), and his ear and eye on the checklist's Ronda 45
  roll-views items (a real keyboard for the live zone, a real library for an Expression Map,
  MuseScore or Guitar Pro opening Cantus's MusicXML).

## The design sheet (waiting for the owner)

`docs/round45/roll-views/` — 40 shots: the guitar part with the tab lane (`views-guitar-*`),
the tab with the engraved staff under it (`views-guitar-staff-*`), a bass (`views-bass-*`), a
drum part on its used rows and on all rows (`views-drums-*`, `views-drums-all-*`), Night and
Paper, English and Spanish, 100 and 125 % (`cargo run -p cantus-ui --example shoot_roll_views`).

Questions for the owner:

1. «La tablatura va debajo del piano roll, alineada en el tiempo con las notas (cada número
   justo debajo de su nota, con una barra suave para su duración), y la partitura grabada
   debajo de ella. ¿Te gusta así como vista por defecto para guitarra y bajo, o quieres además
   una pauta de tablatura grabada con ritmo (como Guitar Pro) dentro de la partitura y del
   PDF?»
2. «En la batería, ¿mostrar por defecto solo las filas que usa la parte o todas? Siempre se
   puede cambiar con "Todas las filas".»

## Notes for the integrator

- `crates/cantus-ui/src/i18n.rs` (the contract's lines) fails `rustfmt --check` (two comment
  alignments at the `roll.*.txt` includes); left untouched here.
- Note names: `drum_grid.rs` (a row nothing names), `live_tech.rs` (the zone's start key) and
  `tab_paint.rs` (the strings' letters) name notes; `looks`' `note_names` replaces them at the
  integration.
- «Charles» is Cantus's Spanish word for the hi-hat in every area (Tympanum's included); the
  drum rows use Tympanum's own keys.
