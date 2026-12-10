# Round 48 — `drum`: the drum grid's calm rows, its note colours, and Settings' narrow page

Builder: `drum` (branch `r48/drum`, worktree `C:\projects\daw-r48\drum`). ADR 0185, no schema.
BACKLOG §6o item 58. The specification: `docs/round48/design/drum-grid/`.

## What was built

- **The calm rows** («Filas serenas», `A-final-*`): the grid's default look. Round 47's grid is
  whole behind Settings ▸ Appearance ▸ *Drum grid* ▸ *Classic* (one branch in the roll's `show`;
  the hit test, tools, drags and commands are the roll's own in both). `views/drum_grid_calm.rs`,
  `drum_grid_notes.rs`, `drum_grid_rows.rs`, `drum_grid_bar.rs`.
- **The four colourings** (`kit/note_colours.rs`): forty-two colours derived from the theme, kept
  per theme with a 128-step ramp a family; Settings ▸ Appearance ▸ *Note colours*, Jewel the
  default.
- **The chosen row**, **M and S** on each row, **Fold** for every piece (ADR 0185 §4–6).
- **Settings**: the two rows with live pictures (`views/drum_grid_look.rs`), and **the narrow-page
  rule for every row of tiles** (`appearance_preview::labelled`): the name above, one to a line,
  where a tile does not fit beside the labels' column.

## The gate: the board beside the app

`docs/round48/drum/board-{calm,night,paper}.png` — the board at the left, the app at the right,
the same groove, the hi-hat chosen, 1280 × 820 at 100 %. Before: `before-grid-*.png`.
The colourings: `colours-calm.png`, `colours-paper.png`. Settings: `settings.png`.

Share of the 1280 × 820 pixels that differ by more than 12 levels in a channel: **Calm 7.3 %,
Night 9.1 %, Paper 6.4 %** — nearly all of it the vertical lines (the board's bar 1 stands two
points to the right of the app's), the words' edges (the board's letters are Penpot's, the app's
its own rasteriser's) and the toolbar's spacing. The display checker (ADR 0175) over 168 shots
of the calm grid (three looks, English and Spanish, 100 % and 150 %): **nothing under 4.5:1,
crossed, cut or colliding.** The classic look against the same shot before this round: see
*Tests*.

### On purpose

| Difference | Why |
|---|---|
| A 6-pt scroll bar along the top of the ruler; the vertical bar is 10 pt, not 6 | The board draws no horizontal bar; its thumb scrolls and its ends zoom (a gesture of today's grid). It stays at the top, where it was, as thin as the board's own vertical one |
| The pencil has its chevron | The chevron lists the other six tools |
| «Plegar» is lit | On a kit round 47's *Fold* did nothing (it folds a keyboard to a key). It now folds every piece onto one row, and every piece is folded on the board's groove |
| The clip's field shows the track's colour; the toolbar's fields are as wide as their words | The roll's own toolbar parts, shared with the keyboard's |
| The lanes' +, ×, pencil, line and curve in the left cells | Round 47's keys; the board's lanes have none |
| The two lanes are of one height (94 pt; the board's are 84 and 100) | The lanes share the area under the splitter, which the user drags |
| The grid starts on the headers' edge (the board's bar 1 is 2 pt in) | The notes are drawn at their time, not at a margin |
| The chosen row's ring is one crisp pixel of the token's colour | The export drew a 1-px line across two pixels, at half strength |
| A grace note stands where it sounds (the flam's 30 ms), as tall as it is loud | Round 47's *Where they sound*; the board's is one drawn stroke |
| Past the clip's end the grid and the lanes keep their veil | «Not part of this clip», as everywhere in the roll |
| The mark at the far left is the piano roll's, not a key | The board's «layout key» says nothing it would do |

## Where each of round 47's controls went

| Round 47 | Now |
|---|---|
| The panel's mark, the clip's field and its menu | The same place |
| The seven tools | *Dibujar*: the chosen one and a chevron that lists them; P B E D T C Y and 1–7 as before |
| *Técnica* (the brush: flam, drag, ruff, roll…) | «⋯» ▸ Dibujar ▸ *Técnica* ▸ |
| *Golpe* (the stroke brush) | «⋯» ▸ Dibujar ▸ *Golpe* ▸ |
| *Repetir* and its card | *Dibujar* |
| The grid, *Imán* | *Ajuste* (Imán in «⋯» too) |
| *Fantasmas*; whose they are | *Vista*; the names in the key's tip |
| *Sin tonalidad* (the key) | *Vista* |
| *Escala*, *En tono* | «⋯» ▸ Tono |
| *Plegar* | *Vista*: now every piece at once |
| *Cuantizar*, the count | At the right |
| *Partitura*, *Tablatura* | «⋯» |
| «No» (techniques live) | «⋯» ▸ Dibujar ▸ *En vivo* ▸ |
| *Por pieza*, *+ Fila*, *Todas las filas* | «⋯» ▸ Filas (*Todas* in its first band) |
| *Nombres GM*, the expression and technique maps | «⋯», as they were |
| Zoom to the notes | «⋯» ▸ Vista |
| A row's key: a click plays it; its mark folds it; a head's click folds | The header: the same, and a click **chooses** the row |
| The legend («Pe», «Ab», «Ar») | Glyphs: the ring, the pedal, the rim's arc…; a stroke with no drawing keeps its letters |
| Each row's swing and humanise, two columns; its card | One column, a value only where one is set («—» under the pointer); the same card |
| The rows' height | «Filas»: the number is now how many rows there are; a click opens the heights |
| Rudiments, in both looks | Drawn by round 47's painter in the note's own colour; a roll's ticks in its letters' |
| The strokes' letters on notes | At the note's foot, in capitals |
| The row's name printed inside its notes | Gone (the header says it), as drawn |
| The hi-hat's lane and its scale | The same lane; the scale at its left |
| The velocity lane | The chosen row's notes (and the selected ones); every note's with none chosen |
| Muted notes, selected notes, the note under the pointer | An outline struck through; a ring in the text's ink; a light ring |

## Undefined by the design, and what was chosen

1. **What M and S do.** The row's notes of this clip muted, or every other row's (`Note::muted`,
   one undo step). ADR 0185 §5 says what that costs.
2. **What «the chosen row» is.** A header clicked, or a note clicked, drawn or dragged. At the
   start none is: the lanes show every note, each in its family's colour, and say «Todas las
   filas». A click on the row's name beside the lanes goes back to that.
3. **The hi-hat's lane with another row chosen** keeps the hi-hat's colour (it edits the hi-hat);
   any other controller's takes the chosen row's.
4. **Which notes are ghosts:** velocity under 50.
5. **A row with both swing and humanise:** «58 % · 6 ms», captioned «SWING · HUM.»; the card says
   all of it.
6. **A letter on a soft note** stands on the note's body, not its fill: in the family's edge colour
   there, at 4.5:1.
7. **Where a theme's selection tint is clear** (Slate and others) the chosen row's band is 16 % of
   the selection's colour.
8. **A family for every key:** the piece's; Tambourine, cowbell and hand percussion, and a kit's
   own unnamed keys, are the sixth (*output*).

## Tests

Windows, in this worktree's target, `cargo test -p cantus-ui` by name:

| What | Passed / failed |
|---|---|
| `--lib` (the whole; `note_colours` 4 of them) | 778 / 0 (2 ignored) |
| `drum_look` (new: the calm rows through `assemble` and the roll's `show`) | 7 / 0 (1 a measurement) |
| `drummer_grid_ui` (round 47's; its column test now states the classic look, its other three run in the calm rows) | 4 / 0 |
| `drum_grouped`, `roll_fix_ui`, `roll_views`, `drummer_e2e`, `drummer_record`, `drum_song_e2e`, `roll_techniques_e2e` (untouched) | 6, 32, 9, 3, 3, 6, 4 / 0 |
| `appearance_tiles_fit` (its sideways-scroll test replaced by the owner's rule), `appearance_settings_e2e` (two rows added), `appearance_look`, `looks_e2e`, `owner_look_e2e`, `settings_scroll`, `themes_whole_words`, `themes_e2e` | 4, 1, 5, 5, 7, 2, 1, 4 / 0 |
| `app_flows`, `agent_tools`, `clipboard`, `quick_gestures`, `notefx_flows`, `tab_staff_e2e`, `text_fields`, `mpe`, `score`, `views_nav` | 74, 14, 23, 23, 11, 3, 7, 6, 14, 5 / 0 |
| `tympanum_e2e`, `tympanum_pick_e2e`, `tympanum_views_e2e`, `tympanum_words`, `pack_drums`, `pad_track_e2e` | 11, 2, 8, 2, 7, 1 / 0 |
| `kit_lint`, `fx_lint`, `locale_isolation`, `ux_whole_words`, `button_words`, `frame_budget`, `slate_budget`, `views_budget`, `slate_window_golden` | all passed / 0 |

- **Contrast**, all twenty-nine presets, every velocity, family and colouring, on and off the
  chosen row: a note's edge ≥ 3:1 on the grid, a letter ≥ 4.5:1 on the note, the lanes' caps and
  the headers' marks ≥ 3:1. The forty-two colours land on the approved values in the three looks,
  ±2 a channel. (Paper's `velocity.soft` as approved is 2.3:1 on the grid: it is kept, and held
  at 3:1 from velocity 50 up, where a note is drawn solid.) No theme had to keep the classic
  drawing.
- **A frame of the roll** (`drum_look -- --ignored`, the two looks timed by turns, the other
  builder compiling beside it): calm rows against classic **0.6× at 20 notes, 0.7× at 320,
  0.7× at 2 000** (0.4, 0.5 and 0.7 ms).
- `cargo clippy` (`--lib`, the example and the four tests changed, `-D warnings`): clean.
  `rustfmt --check` on every file changed.
- **Round 47's grid is untouched**: the *Classic* look drawn now is, to the pixel, the shot taken
  before this round, in the three looks (the PNGs are byte for byte the same).
- Not run here (the integrator's): the whole suite, Linux.

## Found, and not touched

- At the smallest window (960 × 600 px at 200 %) Appearance's rows of **buttons and choices** — not
  its tiles — still run up to 63 points past the page: round 47's and before. The owner's decision
  was the rows of tiles.
- In the lanes' cells the chosen tool's glyph (pencil, line, curve) is dark on a faint blue: round
  31's, the keyboard's too.
- In the *Repeat* card the *Triplet* key stands 8 points past its column (round 47's card).
- The note colours' formulas were in `notes.py`, which `docs/round48/design/scripts/` does not
  carry (it was read in `C:\projects\daw-r47\design\scripts`); they are now
  `kit/note_colours.rs`.

## Left (the owner's eyes)

- Whether the velocity lane showing one row is what he wants at once, or only on request.
- Whether M and S should be a row's on the whole track.
- What of the «⋯» menu he uses enough to want back in the row.
- The four colourings in a long session, and the calm rows at his own scale.
  `docs/beta-checklist.md`, *Ronda 48 — la rejilla de batería serena*.
