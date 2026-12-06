# Round 45 — `fix-ui`: the piano roll's first review, the UI side

Builder `fix-ui`, branch `r45/fix-ui` from `r45/integration` 67113be92. The findings are
`docs/round45/review-roll-1.md`'s rows owned by `fix-ui`; the design decisions are the
integrator's (under the owner's mandate: *"el piano roll dinámico necesita una calidad
excelente"*). Each finding has a test that reaches it the way a user does —
`CantusApp::assemble`, the roll's own `show`/`interact` fed pointer and key events frame by
frame (`crates/cantus-ui/tests/roll_fix_ui.rs`), the app's own actions — written to fail on
the tree as it was.

## The findings

| Id | What it was | What it is now | Test |
|---|---|---|---|
| B-H1 | The drum grid shrank to one row after the first note; rows moved under a Delete stroke; the arrow keys and the fit on open used the full kit's axis. | A pad kit (Pulsus, at most 16 named keys) shows every pad, as before. Of a larger kit, a part using fewer than four pieces shows the kit's standard pieces (kick, snare, hi-hat closed and open, the toms, crash, ride) and the used ones; four or more, its used rows; *All rows* the whole kit; **+ Row** adds any piece of the kit as a row (standard pieces first). While a button is held the rows stay put (the axis catches up on release). `axis_for` is the one axis: the screen, `note_axis` (arrow transpose) and the fit on open. | `b_h1_*` (3) |
| B-H2 | The brush followed the user to every track and stamped techniques the target does not play (a hidden field on a piano). | The brush is remembered **per playing family** (`RollPrefs::brushes`, in the settings): a guitar's palm mute stays with plucked tracks; on a track whose profile does not offer it nothing is stamped and the field shows that family's own choice (*None* by default). | `b_h2_*` |
| B-H3 | No way to take a technique away; the per-note menu was the bowed one for every instrument; `set_art` wiped a strummed note's direction and string. | A per-note **Techniques** menu built from the track's profile: each group's techniques as check rows (a checked one, clicked, goes), the direction (the bow's words for bowed strings, the pick's for the rest), the string for a bowed string or a bass (a guitar's six are chosen in its tab lane with Alt+↑/↓, which keeps the menu on a laptop's screen at 125 %), *Remove techniques*, and a value field for each technique the note holds that takes one (a bend's cents, a slide's semitones, a harmonic's partial — clamped to its range). It never calls `set_art`: the direction and the string are only changed by their own rows. A lane stroke that starts on a note holding the brush's technique takes it away (FL's paint tools' toggle), one undo step a stroke. | `b_h3_*` (2), `piano_roll_art` unit tests (2) |
| B-M1 + A-L4 | The paste report was the status line only, and only in the roll; the arrangement's paste and a clip moved to another track kept techniques the target does not play. | `keep_across_tracks` applies `PlayProfile::keep` to every clip pasted, copied or moved onto another track (a moved clip gets a `SetNoteTech` after its move, in the same undo step; a linked clip that would lose something is made unique first, and a source left alone in its group is unlinked too — review 2, N5). The report is a card in the window's card stack (the first left-out technique's mark, *Pasted without some techniques*, its list) for eight seconds, as well as the status line — in the roll and in the arrangement. | `b_m1_*` (2) |
| B-M2 | Gravis had no tablature. | The tab lane takes the profile's own tuning (`PlayProfile::default_tuning`, `fix-engine`'s `fretted_bass`): Gravis's String engine is a bass of its 4–6 strings in its tuning; its 808 and Synth engines are not fretted. A note moved to another string in the tab (its number clicked, `Alt+↓`) sounds from that string: Gravis reports it through the real engine (`fix-engine`'s named string). | `b_m2_*` (2) |
| B-M3 | Strumming a selection of several chords collapsed them into one. | `chords()` groups the selection into the chords a guitarist strikes (notes starting while the first sounds and within half a beat of it); each is strummed on its own. | `b_m3_*` |
| B-M4 | Unbuilt: the drawn strum line, accent and humanise controls, editable technique values, the live zone's keys hidden. | *Draw a strum line* (the strum menu) arms a line: dragged over a chord, up the screen it strums down, down the screen up, its lean across time sets the spread; Esc leaves it. Accent and humanise are rows beside the spread (kept in the settings). Values from the note's menu (B-H3). The live zone's keys and a hosted map's key-switch range are greyed on the roll's keyboard. | `b_m4_*` (2) |
| B-M5 | Holding X for a dead note raised the typing keyboard's octave. | Over the grid with Draw or Paint, on a track that plays a dead note, the roll holds X (as it holds M); the typing keyboard does not see it. Documented in the keymap and the shortcuts text. | `b_m5_*` |
| B-L1 | M could stop muting a mixer strip after the roll closed. | The roll's held keys count only while the roll was drawn this pass or the last, for the track being edited. | `b_l1_*` |
| B-L2 | A typed 0/1/2 in the tab waited for a repaint. | A digit waiting for a second asks for the frame its wait ends in. The typing path has e2e tests (a lone digit, two digits = the 12th fret). | `b_l2_*` |
| B-L3 | Live techniques were applied to every armed track. | A recorded note remembers the track whose zone or pedal chose its techniques; only that track's take carries them. | `b_l3_*` |
| B-L4 | The pedal menu's label was blank for a hosted map's own technique. | `pedal_label` names it by its map. | `live_tech` unit test |
| B-L5 | The brush, the strum settings and the tab lane were lost on restart; one switch closed every track's lane. | Brush per family and strum settings in the settings; each track's tab lane in its score settings (**schema 95**: `ScoreSettings::tab_open`, a no-op migration, `fixtures/v95.cantus`, the undo fuzz's score-settings arm draws it). | `b_l5_*` (2), `format::schema_95_*` |
| B-L6 | Tab numbers overlapped when zoomed out. | A number that would run into the one before it on its string is a dot instead (a selected note always keeps its number). | `b_l6_*` |
| A-H2 (UI) | The UI cleared its live state at record start while the engine kept its latch. | The engine's `LiveChoice` events (`take_live_choices`, `fix-engine`) are synced into `LiveTech` every frame outside a take (inside one, the zone's keys and pedal come in time order with the notes) and once more at record start; `clear_take()` keeps each track's latch and pedal; MPE notes (recorded by channel) take the live track's choice. | `a_h2_*`, roll_views' `a_latch_chosen_before_record_is_what_the_take_carries_through_the_engine` (the real engine), `live_tech` unit test |
| C-3 (UI) | The Expression Map's "skipped" message named only combined articulations. | Built from `Imported::left_out`: one line per reason (combined articulations, a full map, a channel switch, a pressure or pitch-bend message) with its count and slots, on a card titled with what came in. | `tech_import` unit test |
| C-9 | Spanish: «Ataque», «Ligado», «Tab», «Chop (golpe)», «Sin». | «Golpe» (the stroke group), «Mano izquierda» (the connection group: hammer-on, pull-off, slide — not «Enlaces», which is a linked clip), «Tablatura», «Chop», «Sin cejilla»; the pick's direction «Hacia abajo / Hacia arriba» under «Púa». GLOSSARY.md rows and the one-word test refuse the old words. | `i18n` tests |

## Tests (Windows; clippy `--all-targets -D warnings` clean on cantus-ui, cantus-core, cantus-project)

- `cantus-ui`: `tests/roll_fix_ui.rs` 21 (each finding through `CantusApp::assemble` and the
  roll's own `show`/`interact`, the tab's keys, the arrangement's drag and paste, the app's
  whole frame for the held keys, recording through `start_recording`/`ingest_note_inputs`,
  Gravis heard through the real engine); `roll_views` 9 (one new: a latch chosen before
  record, through the engine); `roll_techniques_e2e` 3; `app_flows` 74; `clipboard` 23;
  `rec_pass` 19; the library's own tests (the note menu's `picked`/`menu_items`, the live
  zone's `sync`/`clear_take`/pedal names, the Expression Map's left-out lines, the i18n
  one-word test with the new words).
- `cantus-core`: the library and the undo fuzz (23, the score-settings arm draws `tab_open`).
- `cantus-project`: every test (36 binaries), `schema_95_keeps_each_tracks_tab_lane_choice`,
  every older fixture loading.

## Verified only in emulation

- The held keys (M, X) and the strum line are driven by egui events in the tests, not a real
  keyboard and mouse; the live zone by the engine's manual processor and synthetic
  `NoteInput`s, not a MIDI keyboard (the checklist's *Ronda 45 — fix-ui* item asks the owner).

## Not done the way the method asks

- The tests were written beside the fixes, not run red on the old tree first: the harness
  they need (`point_of`, `shown_rows`, the tab lane's `body`, `art_lane`) did not exist, and a
  second build of the whole UI crate on the base tree did not fit the machine's build slots.
  Each test asserts exactly the behaviour the finding describes as broken; one finding the
  tests found beyond the review: a technique-lane stroke never painted the note under its
  press (fixed with B-H3).

## Left (the owner's)

- His eye on the shots and his hands on the checklist's item.

## The second review (`docs/round45/review-roll-2.md`)

Each item has a test in `tests/roll_fix_ui.rs` that fails on the tree as it was:

| Id | Fix | Test |
|---|---|---|
| N1 | A map row's Learn lets go by itself once its 15 s are up or the roll is no longer drawn (the B-L1 rule), and the message is played as any other. | `n1_*` |
| N2 | The brush is remembered per hosted plug-in (`hosted:<format>:<id>`); a hosted map's own techniques move, copy and paste **by name** into the target's map (`by_name`), or are dropped and said. A copy remembers its one source track's map for the paste. | `n2_*` |
| N3 | No threshold: a larger kit always shows its standard pieces, the used and the added ones. | `b_h1_*` (reworked) |
| N4 | The card and the status line come only after the paste or move is made. | `n4_*` (a frozen piano refuses) |
| N5 | A source left alone in its link group is unlinked too, in the same undo step. | `n5_w1_*` |
| N6 | The tab lane is view state: no undo step, the song not marked changed; written into the saved file (`tab_view::as_saved`, as the record mode's), read back from schema 95's field. | `n6_*` |
| N7 | A dot answers clicks on the dot only. | `n7_*` |
| N8 | An armed strum line lets go on another track or a track that does not strum, and says so. | `n8_*` |
| W1 | A move's card: «Movido sin algunas técnicas», «El clip se desenlazó». | `n5_w1_*` |
| W2 | «ritmo de rasgueos», "the selected chords". | — |
| D1 | A kit's row header is as wide as its longest name (104–260 pt). | `d1_d2_*` |
| D2 | Every Tympanum row says its piece and stroke («Base 1 · Centro»); `tympanum.art.center2` named. | `d1_d2_*` |
| T1 | The map editor and the brush field driven through `CantusApp::frame`: the brush's field and its menu, the toolbar key, Learn, the kind's segment, the › stepper, a row's ×, Add technique, the hide box, the 15 s timeout, Esc. | `t1_*` |

## ADR 0175 at narrow widths (after the second review)

- The roll's toolbar cuts no word: the clip menu is as wide as its two names, a toolbar
  word's well as wide as its word. A row too short drops a key whole, and the "⋯" menu now
  holds a view band with every key the row drops first (Snap, Ghosts, Tablature, All rows,
  GM names, Expression Map…, Technique map), each whole and checked as it stands
  (`piano_roll::more_items` / `more`). «Expression Map…» keeps its own ellipsis (a command
  that opens a dialog).
- A note's name is drawn whole or not at all («Bom…» is gone): measured only when a
  generous guess says it may not fit. The kit defines no short form for a piece's name, so
  none is used.
- Tests: `adr0175_the_rolls_toolbar_cuts_no_word_and_the_more_menu_reaches_every_key`
  (1280, 1024, 1024 and 819 points: 1280/1024 px at 100/125 %),
  `adr0175_a_notes_name_is_whole_or_not_drawn`.
