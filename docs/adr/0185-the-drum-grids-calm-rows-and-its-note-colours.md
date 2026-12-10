# ADR 0185 — The drum grid's calm rows, its note colours, and the narrow-page rule

**Status:** accepted (round 48, `drum`; the owner approved the boards on 2026-12-09 and
2026-12-10) · **Date:** 2026-12-10 · **Schema:** none (a preference of the app) ·
**Builds on:** ADR 0024 (the kit), ADR 0046 and 0111 (the themes), ADR 0068 (lanes), ADR 0172
and 0179 (the drum grid, its pieces), ADR 0175 (the display rules), ADR 0177 §7 (Appearance's
previews), ADR 0183 (the drummer's tools) · **Serves:** BACKLOG §6o item 58

> The specification: `docs/round48/design/drum-grid/` (the boards `A-final-*`, `A-notes-*`,
> `appearance-row-*`, and `note.md`). What was built, the board beside the app, every
> difference and where each of round 47's controls went: `docs/round48/drum.md`.

## Context

The owner found the drum grid noisy: the row keys — white bevelled caps — were the loudest
thing on the screen; two feel columns held eighteen wells with a dash in them; every note was
one block of one colour, so a velocity could only be read in the lane; the toolbar was a line
of seventeen keys. He chose direction A, «Filas serenas», disliked pastel notes, and asked for
the four proposed colourings as a setting with *Jewel* the default.

## Decision

### 1. The grid has two looks

`RollPrefs::drum_grid_look` (the app's settings, not the song's): **0, the calm rows** — the
default — and 1, round 47's grid (*Classic*), kept whole because the owner keeps every look
(memory `feedback-configurable-looks`). One branch in the roll's `show` picks the painters;
the notes' hit test, the tools, the drags and the commands are the roll's own in both, so a
gesture cannot differ between them. The calm painters are modules of the roll
(`views/drum_grid_calm.rs`, `drum_grid_notes.rs`, `drum_grid_rows.rs`, `drum_grid_bar.rs`).

### 2. A row has a family, and the family is the piece's

A piece's order in the kit (ADR 0179) already says what it is; its hundreds give one of six
families — cymbals, toms, hi-hat, snare, kick, the rest — each a function hue of the theme
(dynamics, modulation, tone, space, source, output). `Axis::family(lane)`, worked out when the
axis is built, never while painting. A key no piece holds takes General MIDI's.

### 3. Forty-two colours, derived

`kit::note_colours::NoteTokens::of(theme)`: no theme names one. A jewel is the theme's family
hue drawn up to 12° toward its stone (topaz 34°, amethyst 262°, teal 176°, ruby 332°, sapphire
214°, emerald 100°), at the design's saturation and **WCAG luminance** — a luminance, not a
lightness, so that white letters hold 4.86:1 on every family's fill, whatever its hue. The
accent's ramp and the neutral slate are the theme's accent and text at the design's luminances;
a theme of grey hues stays grey. They land on the approved values in Slate Lapis Calm, Night
and Paper (±2 a channel), and a mark that would not hold 3:1 on the grid is moved in lightness
until it does. `NoteSet` keeps a theme's set with a 128-step ramp per family: painting looks a
colour up.

### 4. The chosen row

A click on a row's header plays it, as before, and **chooses** it: its band is lit and the
lanes under the grid become its own — the velocity lane shows that row's notes (and any
selected), in that row's colour, and only they answer the pointer there. A note clicked,
drawn or dragged chooses its row. With no row chosen — the start — the lanes show every note,
as round 47's. It is the view's state: not the song's, not undone.

### 5. M and S on a row

The board draws them and the song had nothing under them. **M mutes the row's notes in this
clip; S mutes every other row's**; pressed again they sound: `Note::muted`, the Mute tool's own
flag, one `SetNotes` and one undo step. No engine work, no schema, every kind of kit, and what
is heard is what is saved and exported. The cost, accepted: a note drawn on a muted row later
sounds (M goes dark: the row is no longer all muted), and soloing then un-soloing sounds a note
muted by hand. A per-row mute in the engine would be a model change and is not this round's.

### 6. The toolbar

Three captioned groups and a menu. Nothing is lost: what left the row is in "⋯", the choices
of several on a page of their own. *Fold*, dead on a kit until now (it folds a keyboard to a
key), folds and unfolds every piece at once.

### 7. Every row of tiles in Settings, on a narrow page

Where some tile does not fit the page beside the labels' column, the row's name goes above and
its tiles stand one to a line (`appearance_preview::labelled`), instead of round 47's sideways
scroll in what the column left (22 points at the smallest window). The sideways scroll stays
for a tile wider than the page itself.

## Consequences

- Every theme, shipped or a user's, has the four colourings without saying a colour.
- A settings file from before opens in the calm rows with Jewel notes; what it said is kept.
- The keyboard's roll is untouched; a kit hosted or native has the calm rows alike.
- Two toolbars to keep for a kit. Their parts are shared functions (`grid_field`, `snap_key`,
  `ghosts_key`, `repeat_field`, `key_field`).

## What the tests hold

- `kit/note_colours_tests.rs`: the forty-two values in the three looks; in all twenty-nine
  presets, at every velocity, in every family and colouring, on and off the chosen row: a
  note's edge at 3:1 on the grid, a letter at 4.5:1 on the note; the lanes' caps and the
  headers' marks at 3:1; a theme's set worked out once.
- `tests/drum_look.rs`, through `CantusApp::assemble` and the roll's own `show`: the feel
  column, the chosen row and its lane, M and S, Fold, the "⋯" menu's pages, the two settings,
  a restart, an older settings file.
- Round 47's `drummer_grid_ui`, `drum_grouped`, `roll_fix_ui`, `roll_views`, `drummer_e2e`.
- `tests/appearance_tiles_fit.rs`: the narrow page, in both languages.
