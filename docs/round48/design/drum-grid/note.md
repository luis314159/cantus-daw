# Item 58: the drum grid, two directions

Round 47, 2026-12-09. These are proposals in Penpot (page **02 Drum grid**) for the owner to
choose between. No code has been written. Both boards are 1280 × 820 at 1×, the size of the
`shoot` captures. They hold the same content as `docs/round47/drummer/built/grid-night-es-100.png`:
9 rows, 2 bars at 1/16, 31 notes, the hi-hat chosen, and swing and humanise on three rows. That
way the comparison is like for like.

Each board is built from the design system:
- instances of the 01 Components (dropdowns, toggles, the pencil key, the Cuantizar key,
  segmented controls, the lamp toggle and tabs);
- art drawn from the kit's tokens;
- every colour bound to a token, so the theme switch restyles the whole board.

The PNGs are exported in three looks:
- the default dark look, Slate Lapis Calm. The `*-night` files use it, because it is the look of
  round 47's "night" shots;
- Paper;
- Lapis Night (Intense), the navy look.

| File | What |
|---|---|
| `A-night.png`, `A-paper.png`, `A-lapis-night.png` | Direction A, "Filas serenas" |
| `B-night.png`, `B-paper.png`, `B-lapis-night.png` | Direction B, "Pads y pasos" |
| `compare.png` | Today's grid, A and B, beside FL Studio's Channel rack, Bitwig's track headers and Ableton's MIDI clip view (from `research/ui/screenshots`) |

## What today's grid gets wrong (grid-night-es-100.png)

- **Row keys.** They are bright white bevelled keys, the loudest thing on the screen, louder
  than the notes they label.
- **Feel columns.** Two columns hold 18 wells with a dash in them; only three rows have a
  value. It costs 176 px of width to say almost nothing.
- **Note blocks.** Every note is the same block in one colour, so velocity is only visible in
  the lane below, and only for the row the lane shows.
- **Toolbar.** One flat line of 17 controls with no grouping. The "No" dropdown has no caption.
  "Pe / Ab / Ar" are cryptic two-letter abbreviations.

## Direction A: "Filas serenas" (calm rows)

This is the smallest change that fixes the problems above. It keeps the piano-roll grid that
users already have.

- **Row header.** A dark row on the panel colour, with:
  - a 3-px hue mark per instrument family (cymbals, toms, hi-hat, snare, kick);
  - the name in Control type;
  - a fold chevron only on rows that have articulations;
  - small M and S keys.
  The chosen row gets a lapis edge and a tinted band that runs through the grid. Rows are
  40 px on the 4-px grid; they are 44 today.
- **Articulations.** The chips become 14-px glyphs (open ring, pedal, rim arc), not letters.
- **Feel column.** One 80-px column, "Swing · Hum.", replaces the two. It shows a value pill
  with a tiny caption saying which feel it is, and only where a value is set. Editing stays in
  the row's card (the Card component).
- **Notes.** Each block is outlined in its row's hue and filled from the bottom in proportion
  to its velocity, so velocity is readable on every row at once. Ghost notes are outline only.
  Flams keep their grace stroke and rolls their ticks.
- **Grid.** Shading alternates by beat. Bar lines are stronger than beat lines, which are
  stronger than step lines.
- **Toolbar.** Three captioned clusters:
  - DIBUJAR: the pencil, Repetir;
  - AJUSTE: the grid, Imán;
  - VISTA: Fantasmas, Plegar, the scale.
  Cuantizar and the note count stay on the right. "En tono", "Partitura", "No" and "Todas las
  filas" move into the "…" menu.
- **Lanes.** The velocity and hi-hat lanes keep their place. The left column says which row they
  edit. The ABIERTO / MEDIO / CERRADO scale moves to the left so it no longer sits on the curve.

Why: it removes noise without moving anything a user has learned. It is the lower-risk build.
It changes only the painter and the toolbar grouping; the interaction model is untouched.

## Direction B: "Pads y pasos" (pads and steps)

This is a bolder change. The grid becomes a step sequencer in the spirit of FL's Channel rack
and hardware drum machines, while keeping every feature of today's grid.

- **Pads.** Each row is a coloured pad in its instrument hue with its name in dark ink, like
  FL's channel buttons and Bitwig's track colours. To its left are a green lamp and an M key.
  The chosen pad has a lapis ring.
- **Steps.** Every 1/16 is a key you can see. The shade alternates every beat, as FL alternates
  groups of four. A lit key carries:
  - its row's hue;
  - a velocity bar in its upper half (higher means louder);
  - the articulation glyph below that.
  Ghost notes are outlined keys; flams and rolls are marked on the key. Long notes span several
  keys.
- **Top bar.** It is 56 high and shows:
  - the pattern name large (Hero type) under a KIT caption;
  - MODO as a segmented control (Rejilla / Pasos / Partitura): the free grid of today becomes
    one mode and the step keys another;
  - PASOS as a segmented control (8 / 16 / 32 / 64);
  - Repetir as a lamp toggle, then the note count and Cuantizar.
- **Feel.** It is no longer a column of wells: every row has two small swing and humanise knobs
  in a strip on the right, with the value beside each. Feel becomes a performance control you
  can see and turn, not a hidden setting.
- **One lane under tabs** (Velocidad / Apertura / Afinación), twice as tall as today's. Its bars
  sit on the same 28-px steps as the keys above, with each value printed.

Why: on a drum grid most notes sit on steps. Keys make the groove readable at a glance and make
painting with the mouse faster (one click per key). The feel knobs make the most musical
setting the most visible one. The cost is a larger build: a new step-key painter, the mode
switch, per-row knobs and the tabbed lane. Users of today's grid keep it as the "Rejilla" mode.

## The references (research/ui/screenshots; nothing downloaded)

- **FL Studio, Channel rack** (`fl-studio/12-channel-rack-annotated.png`,
  `38-channel-rack-loop-starter-closeup.png`). The source of B's pads, beat-alternating step
  keys and per-row lamp and knobs. B keeps FL's legibility but uses flat keys and a calmer
  palette (the owner's "restraint over detail").
- **Bitwig, track headers** (`bitwig-studio/crop-07-bws6-track-headers.png`). The coloured
  edge per track and compact M/S keys, which both A's and B's headers take.
- **Ableton, MIDI clip view** (`ableton-live/clip-view-midi.png`). Grey, low-contrast notes and
  a velocity lane under the grid. A keeps its quiet grid, with velocity drawn in each note
  as well.
- **Logic.** `research/` has no shot of Logic's Step Sequencer or Drummer editor, and none was
  downloaded. Logic is compared from memory only: its Step Sequencer is close to B, with
  per-step velocity as bar height.

## Open questions for the owner

1. A or B, or A's grid with B's feel knobs (they combine well)?
2. In B, should "Rejilla" mode be today's grid restyled as A? That would make B a superset of A.
3. Should a row's hue come from its instrument family (as drawn), or from the user's colour per
   row, as FL does?

## Direction A chosen: four colour options for the notes (owner, 2026-12-09)

Only the notes change, together with the lanes' colour for the selected row; everything else in
A is untouched. The boards are on page 02, at y 1000 (Slate Lapis Calm) and y 2000 (Paper).
All four options are tokens now (see «The note tokens» below). «A notes 3» and its Paper twin
are bound to them. The other boards stay in hex: in options 1 and 4 a note's colour is a blend
between two tokens, set by its velocity.

The six boards were built in Penpot and exported. The offline stand-ins made while Penpot was
disconnected have been removed. Night (Intense) measures like Calm
(option 3: edge 3.56:1, letters 4.86:1).

Contrast was measured with WCAG's formula on the grid, the beat band and the selected band:
- the note's edge against the ground needs 3:1;
- the letters AB, PE and AR, and the roll ticks, against the note's fill need 4.5:1;
- the table shows the lowest value of each, Calm / Paper.

| Option | Edge against ground | Letters on the note |
|---|---|---|
| 1 One accent | 4.75 / 6.83 | 8.00 / 6.56 |
| 2 Neutral | 4.75 / 5.84 | 7.15 / 6.25 |
| 3 Deep family | 3.35 / 5.35 | 4.86 / 6.72 |
| 4 Velocity as intensity | 4.14 / 3.50 | 5.21 / 4.80 |

**1 · One accent (`A-notes-1.png`).** Every note is lapis.
- Velocity is shown twice: as the fill's height, and as its brightness, from deep lapis at soft
  to pale lapis at loud.
- The row's family colour stays only in the 3-px mark in the header.
- The grid reads as one instrument; the busiest pattern looks the calmest.
- The cost is that you cannot tell kick from snare by colour, only by row. The selected row is
  told apart by its band alone.

**2 · Neutral (`A-notes-2.png`, `A-notes-2-paper.png`).** Every note is a cool light slate, and
the selected row's notes take the accent.
- This is how FL's Channel rack keeps a busy pattern quiet. The one colour on the grid points at
  what you are editing, which is the row the lanes below show.
- Velocity is the fill's height.
- It is the most restrained option, and the closest to the owner's "calm over detail".

**3 · Deep family (`A-notes-3.png`, `A-notes-3-paper.png`).** The families stay, as jewel tones
instead of pastels: topaz, amethyst, teal, ruby and sapphire.
- Each note is a deep body of its own hue. The velocity fill is the jewel tone, under a 2-px
  bright top edge in the light family colour. The notes sit in the grid instead of glowing on
  it.
- On the selected band the bright edge runs all round the note. The jewel fill alone reaches
  only 2.45:1 on that lighter band; the edge carries the 3:1.
- The letters are white.
- In Paper the roles reverse: a pale tint body, a jewel fill and a deep top edge.

**4 · Velocity as intensity (`A-notes-4.png`).** This is my own option, built the way FL's
piano roll and Ableton's clip view colour notes.
- Notes are solid blocks. A soft note is a neutral slate; the louder it is, the more of its
  family colour it takes on, as Ableton's saturation and FL's brightness do.
- Colour alone is not exact, so each note also carries a thin velocity meter along its bottom
  edge.
- The selected row's notes get a light outline.
- It is the most "standard DAW" of the four. The grid shows the dynamics at a glance (accents
  are vivid, ghosts are grey), at the cost of colour that changes with velocity.

**My ranking: 3, 2, 4, 1.** That is why the Paper versions are 3 and 2.
- 3 answers "not pastel" and keeps the colour by family, which a drummer reads fastest.
- 2 is the calmest, and puts the only colour where the user is working.
- 4 is a close third: velocity shown as colour is a known convention, but a coarser one than
  height.
- 1 loses kick and snare telling apart for a small gain in calm.

## The owner's decision (2026-12-09): all four options, as an Appearance setting

All four options ship, chosen in Settings ▸ Appearance ▸ «Note colours» / «Color de las notas».
**Jewel (option 3) is the default.**

### The note tokens

There are 42 colour tokens in each of the three Look sets (`Look/Slate Lapis Calm`,
`Look/Slate Lapis Intense`, `Look/Slate Lapis Paper`), so the theme switch restyles them.
- **Option 1 (accent):** a note's fill blends from `soft` to `loud` by its velocity (v/127).
- **Option 2 (neutral):** `selected` is used for the chosen row's notes.
- **Option 3 (jewel):** each family has four tokens. `body` is the deep note body, `fill` the
  velocity fill, `edge` the 2-px top edge, and `ring` the outline on the chosen row.
- **Option 4 (velocity):** the fill blends from `soft` to the family's `loud`. The letters use
  whichever of `ink_dark` or `ink_light` contrasts more with the fill.

The families are the kit's hues: dynamics (cymbals), modulation (toms), tone (hi-hat), space
(snare), source (kick) and output.

In Calm and Night, the jewel amber is pushed towards orange (hue 34°, saturation 0.95). At the
fixed brightness it read as bronze.

The lowest contrasts for Jewel, measured for every family:

| Look | Fill vs. grid | Ring vs. selected band | White letters on fill |
|---|---|---|---|
| Calm | 3.35 | 5.10 | 4.86 |
| Night | 3.56 | 5.44 | 4.86 |
| Paper | 6.27 | 5.34 | 6.71 |

| Token | Slate Lapis (Calm) | Lapis Night (Intense) | Paper |
|---|---|---|---|
| `color.notes.accent.soft` | #2D4A91 | #2D4A91 | #B4C1EB |
| `color.notes.accent.loud` | #C6D6FC | #C6D6FC | #16307F |
| `color.notes.accent.edge` | #7EA2F6 | #7EA2F6 | #2443A8 |
| `color.notes.accent.ink` | #121723 | #121723 | #FFFFFF |
| `color.notes.neutral.fill` | #A9B3C4 | #A9B3C4 | #566174 |
| `color.notes.neutral.selected` | #7EA2F6 | #7EA2F6 | #2443A8 |
| `color.notes.neutral.ink` | #121723 | #121723 | #FFFFFF |
| `color.notes.neutral.ink_selected` | #121723 | #121723 | #FFFFFF |
| `color.notes.jewel.dynamics.body` | #3F2B12 | #3F2B12 | #EDD7B9 |
| `color.notes.jewel.dynamics.fill` | #A76004 | #A76004 | #864E03 |
| `color.notes.jewel.dynamics.edge` | #EBB64D | #EBB64D | #4A2F0B |
| `color.notes.jewel.dynamics.ring` | #EBB64D | #EBB64D | #864E03 |
| `color.notes.jewel.modulation.body` | #391E68 | #391E68 | #E1D5F4 |
| `color.notes.jewel.modulation.fill` | #874FE9 | #874FE9 | #6D27E7 |
| `color.notes.jewel.modulation.edge` | #B99AF5 | #B99AF5 | #40148C |
| `color.notes.jewel.modulation.ring` | #B99AF5 | #B99AF5 | #6D27E7 |
| `color.notes.jewel.tone.body` | #0F3532 | #0F3532 | #9FE7E2 |
| `color.notes.jewel.tone.fill` | #107F77 | #107F77 | #0B6760 |
| `color.notes.jewel.tone.edge` | #4FC6C0 | #4FC6C0 | #093C38 |
| `color.notes.jewel.tone.ring` | #4FC6C0 | #4FC6C0 | #0B6760 |
| `color.notes.jewel.space.body` | #541834 | #541834 | #F3D0E1 |
| `color.notes.jewel.space.fill` | #D81B73 | #D81B73 | #AF135C |
| `color.notes.jewel.space.edge` | #EC9AC6 | #EC9AC6 | #670F38 |
| `color.notes.jewel.space.ring` | #EC9AC6 | #EC9AC6 | #AF135C |
| `color.notes.jewel.source.body` | #172F4F | #172F4F | #CADBF2 |
| `color.notes.jewel.source.fill` | #1B6EDB | #1B6EDB | #1458B2 |
| `color.notes.jewel.source.edge` | #86B6F2 | #86B6F2 | #0F3466 |
| `color.notes.jewel.source.ring` | #86B6F2 | #86B6F2 | #1458B2 |
| `color.notes.jewel.output.body` | #1C350F | #1C350F | #B9E8A1 |
| `color.notes.jewel.output.fill` | #368110 | #368110 | #2B690C |
| `color.notes.jewel.output.edge` | #A3D277 | #A3D277 | #1A3C09 |
| `color.notes.jewel.output.ring` | #A3D277 | #A3D277 | #2B690C |
| `color.notes.jewel.ink` | #FFFFFF | #FFFFFF | #FFFFFF |
| `color.notes.velocity.soft` | #6E7A8E | #6E7A8E | #9AA3B3 |
| `color.notes.velocity.dynamics.loud` | #C18B1F | #C18B1F | #835F17 |
| `color.notes.velocity.modulation.loud` | #A881EA | #A881EA | #7A40DD |
| `color.notes.velocity.tone.loud` | #1BA79D | #1BA79D | #14716A |
| `color.notes.velocity.space.loud` | #E76AA5 | #E76AA5 | #BD216A |
| `color.notes.velocity.source.loud` | #5B97E4 | #5B97E4 | #2163BB |
| `color.notes.velocity.output.loud` | #4BAA1C | #4BAA1C | #347314 |
| `color.notes.velocity.ink_dark` | #121723 | #121723 | #121723 |
| `color.notes.velocity.ink_light` | #FFFFFF | #FFFFFF | #FFFFFF |

### A final (`A-final-calm.png`, `A-final-paper.png`, `A-final-night.png`)

This is direction A with Jewel as its look, on the board «A final» (page 02, y 3000). Every
colour on it is a token, so the board shows the look of the active theme. The three PNGs are
that one board exported under Slate Lapis, Paper and Lapis Night.

I did not build Paper and Night twins. A twin would have to keep its own colours in hex, while
its components (dropdowns, toggles, keys) follow the active theme anyway. The twin would then
drift away from the tokens the first time someone edits them.

What changed against «A notes 3», after checking it at 100 %:
- **Header marks.** A row header's 3-px mark is now the notes' own `edge` token, so it matches
  its notes in every look. In Paper, the pastel hue no longer sits beside deep notes.
- **Lanes.** The velocity caps, the hi-hat curve and its points are drawn in the chosen row's
  bright `edge`; the stems stay in `fill`. At 100 % the jewel teal alone was dim on the lane:
  3.37:1, against 7.94:1 now with the bright edge.
- **Amber.** The amber is richer, as described above.

Nothing else in A changed. It still has:
- 40-px rows and the feel column;
- the grouped toolbar;
- the glyphs, the ghost outlines, and the flam and roll marks.

### The Appearance row (`appearance-row-calm.png`, `appearance-row-paper.png`)

The geometry is copied from the real row: `views/appearance_preview.rs`,
`workspace_settings.rs`, and `settings-en-125.png` measured at 100 %.
- The label sits in a 150-pt column, right-aligned 6 pt in from its edge, in `text.secondary`.
- Tiles are 164 × 60 pt, with the picture 3 pt in, on `surface.panel` at radius 4.
- The name sits under each tile in 18 pt: `text.primary` for the chosen tile, `text.secondary`
  for the others.
- Tiles are 8 pt apart. The chosen tile has a 2-pt ring in `accent.highlight`; the others a
  1-pt edge in `lines.control_edge`.
- The hint line under the tiles wraps at the page.
- The page is `menu.face`, the Settings dialog's own face.

Each tile is a crop of the grid, 3 rows × 8 steps:
- the hi-hat (the chosen row, with its band) alternating loud and soft;
- the snare with one note and one ghost;
- the kick on three steps.

The words, in English / Spanish:
- the label: «Note colours» / «Color de las notas»;
- the tiles: «One accent / Un acento», «Neutral / Neutro», «Jewel / Joya» (chosen, the
  default), «Velocity / Velocidad»;
- the hint, in English: "How the drum grid colours its notes: all in the accent; neutral, with
  the chosen row in the accent; in its family's jewel colour (the default); or by velocity,
  from grey to the family colour.";
- the hint, in Spanish: «Cómo colorea sus notas la rejilla de batería: todas en el acento;
  neutras, con la fila elegida en el acento; en el color joya de su familia (por defecto); o
  por velocidad, del gris al color de la familia.».

The board shows four pages, so the wrapping rule can be seen:
1. **Wide window, English:** four tiles on one line.
2. **Wide window, Spanish:** the same; only the hint wraps at a different word.
3. **The default 888-pt window, Spanish:** 490 pt of room, so the tiles wrap two to a line
   (`appearance_preview::rows`).
4. **A narrow page, Spanish:** a proposal. Below 362 pt of page, a 164-pt tile no longer
   fits beside the 150-pt label column. There the label goes above the tiles and they wrap one
   to a line. Nothing is cut and nothing needs to scroll, since a
   tile (164 pt) is narrower than any page Settings allows (420 pt minimum). The app today
   keeps the label column at every width and moves to a sideways scroll only when a tile is
   wider than the room. At the minimum window that room is about 22 pt, so this proposal is
   for the owner to accept or not.

The tiles of options 1 and 4 change colour with velocity, so they are drawn in each look's hex.
That is why there are two boards: «Appearance · Note colours · Calm» and «… · Paper». Everything
else on them is tokens.
