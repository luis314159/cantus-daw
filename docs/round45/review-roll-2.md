# Round 45: the piano roll's second integrated review (the delta, 2026-12-06)

Two read-only reviewers read the delta 67113be92..814ead559, which holds `fix-engine`, the second `roll` session and `fix-ui`:
- one on engine, DSP and formats;
- one on UI, reachability and words.

**First review:** every finding is fixed except A-M3 (partly), A-L4 / B-H2 (partly, through N2) and A-M2 (through E2).

**Clippy:** the integrated tree at 814ead559 is clean with `-D warnings`.

As before, the fixer confirms each finding with a failing test first.

## Engine, DSP, formats → `fix-engine`

| Id | Finding | Decision |
|---|---|---|
| E1 | A-M3 only half-works: `sampler.rs:662-665` hands Exemplar the pluck only when `Pluck::any()`, which ignores `string`. A plain tab or strummed note never tells Exemplar its string, so a hammer-on ends the wrong note. The DSP tests hide it (their `on()` helper hands any non-default pluck). | Hand the pluck when `p != Pluck::default()`. The `Guit` stage stays gated on `any()`. Test through the engine, not the DSP helper. |
| E2 | Echo tracks take the source track's live choice and, since A-M2, send their own map for it. `user:N` means a different articulation per track, and B-L3 records the echo take without it, so what is heard and what is recorded split again. | Each echo slot plays with its **own** zone's latch, or with none. Same in MPE. |
| E3 | A map stored by r45 builds before A-M5 (`OwnTech { n:0, group: Colour }`) loads, but `SetTechMap` then refuses it. | Repair on load: renumber an own technique whose bits disagree with its group, and remap that track's notes' ids the same way. Test with a hand-made schema-94 song. |
| E4 | `NoteTech::from_stored_words` does not keep its promise that "a hand edit never stops a song from loading" (`string.300`, values past i64). | Drop or clamp what cannot be read, with a warning; the load succeeds. Test with those words. |
| E5 | A `LiveChoice` dropped because the ring was full is never resent. | Remember a pending choice per slot and say it at the next block with room. |

## UI, reachability, words → `fix-ui`

| Id | Finding | Decision |
|---|---|---|
| N1 | Learn, armed in the map editor, never lets go once the roll is hidden, and later steals the next MIDI note (and note-offs, pressure and bend until then). | `heard` checks the timeout itself and disarms when the roll was not drawn in the last pass (the B-L1 rule). Test: arm, hide the roll, wait, play → the note sounds and the map is unchanged. |
| N2 | Own ids `user:N` from different hosted maps count as one technique, for the brush (keyed "hosted") and for paste/move `keep`. | The brush is remembered per hosted map (the plug-in's identity). `keep` maps an own technique **by name** into the target map; with no same-named technique it drops it and reports it. |
| N3 | The drum grid jumps at the 4th piece (the standard rows vanish). | **No threshold:** a large kit always shows the standard pieces plus the used ones plus the added ones. "Todas las filas" shows the full kit. Rows never vanish when a piece is drawn. |
| N4 | The "left out" card appears even when the paste or move is refused. | Report only after the command succeeds. |
| N5 | Making a linked copy unique leaves its source in a group of one; fix-ui.md contradicts the code. | When the source is left alone in its group, unlink it too (one undo step restores both). Correct the doc. |
| N6 | Opening or closing the tab lane is an undoable song edit and marks the song dirty. | It is view state. Persist it the way the project already keeps view state (zoom, scroll, take lanes) without an undo step, and keep schema 95's field. |
| N7 | A tab number drawn as a dot still takes clicks over its full box. | A dot's hit box is the dot's own. |
| N8 | An armed strum line blocks the whole grid on any track. | Disarm on track change (or when the profile has no strum), with the hint. |
| W1 | After a move, the card says "Pasted…" and "The copy was made unique". | Separate words for a move: «Movido sin algunas técnicas», «El clip se desenlazó». |
| W2 | `roll.strum.tip` says «ritmo de golpes» («Golpe» is now the stroke group) and still says "the selected chord". | «ritmo de rasgueos», "the selected chords". |
| D1 | The drum grid's row names are cut («Tom 1 · C…ás agudo»): ADR 0175 forbids cut words. | Give the row header the width its longest name needs (or wrap on two lines). |
| D2 | Rows named «Base 1» / «Base 2» do not say what they are. | Name them from Tympanum's piece and articulation the way the other rows are named. |
| T1 | The map editor e2e calls `map::open/add/arm/...` directly; the brush is set with `set_brush`. | Drive the real toolbar key, Learn button, ×, Kind segment, steppers, Add menu, hide checkbox, Esc and the 15 s timeout, and the brush's toolbar field, through `CantusApp::frame`. |
