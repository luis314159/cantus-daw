# Round 51 — the units' faces: audit, mock-ups, the polish pass, the build and three features

**Branch:** `r51/faces` (from master `7121d095a`). **Status:** the owner approved all five A
directions on 19/12 and the polish pass after them; the five faces are **built in code**
(section «Built», at the end), shot beside their boards, with three features he approved on
20/12 (Δ listening, Fluctus's trigger and draw tools, dotted/triplet Sync — already there). The
sections before «Built» are the design record as it was written, design first (memory:
*feedback-design-first*), then built to the approved board and diffed against it (ADR 0190's
way).

## What was looked at

Every unit with an editor of ours — 54 faces: the 42 effects and 12 instruments that
`examples/shoot_skins.rs` lists (Tabula is shot by `shoot_tabula` and Halitus is not on master;
neither is in this audit). Shot with `shoot_skins --quick --drawn` (Slate Lapis, 100 %) and, for
the 14 lowest, the full run (Slate and Paper, 100 % and 200 %).

How each is drawn today: every unit wears its ADR 0074 sheet (`kit/skin/{dynamics,modulation,
tone,instruments,side*,fides,arcus}.rs`: material, display look, knob and switch shape, plate,
ornaments, accent). The composition is one of two kinds:

- **Round 32's card grid** — a display (or two) on top and a row of titled cards with small
  knobs: Aequalis, Comprimo, Terminus, Multiplex, Sibilus, Porta, Culmen, Tonsor, Impetus,
  Discrimen, Fervor, Spatium, Latitudo, Speculum, Tonus, Aula, Delay, Flexus, Phasis, Tremor,
  Vibrans, Anulus, Translatio, Fluctus, and the instruments' frame (Unda, Calor, Modulus,
  Exemplar, Gravis, Lamina, Organum, Fides, Pulsus).
- **A composition of its own** (ADR 0190 and the side rounds): Concentus, Fragor, Tympanum,
  Chorda, Arcus, and the side units (Cribrum, Lapsus, Vetus, Libra, Saltus, Arca, Rota, Loquax,
  Fractus, Caelum, Vinculum, Lenis, Cedo, Purus, Comparatio, Nitor).

## The audit

Scored 1–5 on five lenses on the 100 % shot beside the references (FabFilter, Soundtoys, FL's
own plug-ins, Arturia; `research/ui/plugin-instrument-uis.md`, `research/fabfilter/`):
**C** composition, **P** personality, **K** controls, **D** display, **L** legibility and space.
The full table, with each face's main fault, is in `tools/design/r51faces/audit.py` and on the
page; the overview is `docs/round51/faces/00-auditoria.jpg`.

| # | Unit | /10 | Main fault |
|---|---|---|---|
| 1 | Vibrans | 3.6 | two sines on a pale LCD; the same silhouette as five siblings; five knobs in empty space |
| 2 | Tremor | 4.0 | stained paper muddies the curve; small knobs; nothing of the amp it recalls |
| 3 | Fluctus | 4.4 | one curve fills two thirds of the window without the sound it shapes |
| 4 | Impetus | 4.8 | an unreadable grey sawtooth display; Attack and Sustain do not lead |
| 5–13 | Anulus, Aula, Delay, Discrimen, Nitor, Phasis, Speculum, **Tonsor**, Translatio | 5.2 | (tied; see the table) |
| 14–16 | Exemplar, Flexus, Saltus | 5.6 | |
| … | | | |
| 52–54 | Concentus, Fragor, Tympanum | 8.8–9.2 | round 49's approved faces |

Tonsor was taken from the nine tied at 5.2 because its display never shows what a clipper does
to the wave; the others are the next batch.

**Findings across the house**

1. **One silhouette for about 20 units** — round 32's "display on top, a row of cards with small
   knobs". Six modulation units also repeat "two LFO cycles". This, more than colour, is why
   they read as plain; ADR 0190 already asks that no two units share a silhouette.
2. **Small knobs** (Ø ≈ 28 px at 100 %) in cards with much air; the research asks ≥ 36 and one
   or two heroes per face.
3. **Contrast is not the problem.** Labels measure 5.4–6.8:1 and values ≈ 9.5:1 on today's Slate
   shots (`contr.py`-style crops: 99th-percentile luminance against the crop's median). The mocks
   put labels at 8.8–12.7:1, dim words ≥ 5.3:1, traces ≥ 3:1.
4. **To check in the app:** at 100 % the 1000-px editors' shots cut the right edge and the
   footer by ~8 px; their 200 % shots do not. It may be the shot only.

## The mock-ups

Each mock keeps the unit's real shell (header and footer from its 200 % shot, halved) and
redraws the body at the window's own size (1000 × 640), in Slate Lapis at 100 %; each unit
keeps its skin (memory: *feedback-plugin-personality*). Files in `docs/round51/faces/`:
`<unit>-A.png`, `<unit>-B.png`, `<unit>-sheet.jpg` (today | A | B), `<unit>-details.jpg`
(crops from a 2× render). Only parameters the unit has today appear, except Fluctus A's shape
library, marked new (it would be curve presets).

| Unit | A (recommended) | B |
|---|---|---|
| Vibrans | **Cinta de tono** — one held note: the wobble, its rise and its depth in one ribbon, with dimensions; Depth and Rate as two hero rings | **Afinador** — a tuner's needle swinging ±depth round the note, the two rings either side |
| Tremor | **Amplificador** — chart paper in a chrome window, a black engraved plate with four big dials, a rotary mode selector, a pilot jewel beating at the rate | **Carta limpia** — today's order with a clean chart, bigger dials, the shapes drawn large |
| Fluctus | **Editor con audio** — the curve over the sound (before as an outline, after as a fill) on a note-value grid, a shape library, the point's chip | **Un botón** — one big Depth, large shape buttons, the curve smaller |
| Impetus | **Dos perillas** — Attack and Sustain as two big chicken heads over printed scales, one hit under glass above | **Golpe** — drag the peak for Attack and the tail for Sustain |
| Tonsor | **Navaja** — the wave is the picture: in (ghost), out, the tops it took in red, a ceiling you drag; the curve as an inset; three printed legend boxes | **Curva y medidor** — today's two displays made to speak: a level histogram on the curve, real meters, bigger caps |

### How each new element maps onto the kit

Everything is vectors the kit already paints or a small variant of a sheet's enum:

| Mock element | Kit |
|---|---|
| Value ring knob (Vibrans, Fluctus) | `KnobShape::Arc` — larger radii for the heroes (r 44–92) |
| Graduated dial (Tremor) | `KnobShape::Dial` (fluted edge = the shape's existing knurl ring) |
| Silver cap on a knurled skirt (Tonsor) | `KnobShape::Cap` |
| Chicken head on a light skirt (Impetus) | `KnobShape::ChickenHead` — the skirt lighter than today's so the head reads (sheet colours) |
| Printed scale numbers in the parameter's units | new: a knob option for labelled scale points (the kit's tick ring plus text) |
| Bat toggle, 2 and 3 positions | `SwitchShape::Bat` — the 3-position form is new |
| Rocker (Tremor's Free/Sync) | `SwitchShape::Rocker` |
| Rotary mode selector (Tremor) | a stepped `Dial` with printed positions (new small painter) |
| Pilot jewel | `led` + the light recipe's glow rings |
| Lamp buttons (Impetus) | `SwitchShape::Lamp` in a segmented row |
| Screen-printed legend boxes (Tonsor) | `Plate::Legend` |
| Backlit LCD (Vibrans) | `Display::Lcd` with a negative (lit) ground — a new variant of the look |
| Chart paper, chrome bezel (Tremor) | `Display::Paper` without the stain tile; the bezel is a gradient-filled rounded rect |
| Vinyl covering, carbon, weave | `Material::{Tolex, Carbon}` procedural tiles (`skin/textures.rs`) |
| Value wells | `kit::well` |
| Floating chips on displays | the canvas's label plates (`canvas::Ink`) |
| Dimension brackets, handles, filled regions | `canvas` lines, circles and filled paths |

The one soft drop shadow under knobs is the light recipe's shadow rings. No bitmaps.

## The polish pass (19/12)

The owner approved Vibrans A, Tremor A, Fluctus A, Impetus A and Tonsor A. The coordinator's
review at native size asked for four fixes, Tremor kept as is, and every A drawn in Paper and
Night. The sheets are `docs/round51/faces/<unit>-pulido.jpg` — rows: today | approved A |
polished A (Slate Lapis), then today | polished A in Paper, then in Night — and
`<unit>-pulido-200.jpg` (crops of 2× vector renders). The boards: `<unit>-A.png` (polished,
Slate), `<unit>-A-paper.png`, `<unit>-A-night.png`; the approved ones are kept as
`<unit>-A-aprobada.png`. The first pass's `<unit>-sheet.jpg` and `-B.png` are unchanged.

| Unit | What changed |
|---|---|
| Vibrans A | The lower half is no longer a row of cards: the same indigo glass carries on under the ribbon as one darker pane, and each control sits under the part of the picture it draws — Rise under the rise bracket, Rate under one cycle, Depth under the depth arrow, a small notch on the glass edge marking each spot. Rate and Depth are big dials (r 50) inside printed scales with numbers (0.1 / 0.5 / 5 / 20 Hz; 0 / 25 / 75 / 100 ct) and glyphs that repeat the ribbon's marks; Clock, Shape and Stereo at the left under «Motion», Mix and Output at the right; section names engraved with printed rules, no boxes. |
| Tremor A | Unchanged in Slate (within 5/255 at two rocker edges). Drawn in Paper and Night. |
| Fluctus A | A real shape library (see below): Factory \| Mine tabs, groups, tiles that are small displays (beat grid, gradient fill under the curve, the name on a dark band, the chosen one ringed and glowing), «Save shape» at the foot, the rail scrolling. The chosen point's settings left the pop-up for a strip above the glass (point, level, position, segment kind, tension, and the Before/After legend), so nothing covers the curve; the point keeps a halo and its number. The tempo readout moved into Cycle as «At 120 BPM — 500 ms» (it replaces the loose «on the song's tempo»). |
| Impetus A | The middle is two named cards: **Timing** (Speed, Length) and **Band** (Full / Highs / Lows lamps, Detect from, Crossover dimmed until a band is chosen). Output moved to the top right beside an in/out meter, so the loose «OUT» is gone; the history glass is narrower («Gain, 2 bars»). The hit's legend gained «Change» for the filled regions. |
| Tonsor A | The curve left the scope for its own box beside it (with «Soft · knee 3 dB»), the numbers under that box, so the wave has the whole scope. The input is a faint grey body behind the orange output (and an «In» swatch you can see); the grid sits on the dB marks with a brighter zero line. The red «taken off» is a step stronger (0.7) to clear 3:1. |

### Paper and Night

Displays stay dark in every theme (scope, glass, meters, shape tiles), as they do in the app
today; the plates and coverings change.

- **Vibrans** — Paper is a *positive* LCD: a pale lavender ground, traces and ink in deep indigo
  (`#5a45d0` left, `#c23a52` right), the lower pane a lavender grey. Night deepens the indigo.
- **Tremor** — Paper: a fawn covering (`#c8b48e`), a champagne brushed plate (a fine line grain)
  with engraving in dark ink, the black dials kept, the chrome bezel given a dark edge line and a
  softer shadow so it holds on a light ground, whiter chart paper (`#faf8f0`), the accent
  darkened to `#137a57` (lit words `#0a5e43`). Night: darker covering and plate; the chart paper
  a step dimmer (`#e3decd`) — not so dim that the right trace drops under 3:1.
- **Fluctus** — Paper: a light weave in warm greys, dark ink, the accent `#c0307a` on the plate
  (the bright pink stays inside the glass and the tiles).
- **Impetus** — Paper: a light olive covering (`#cfcdb8`), dark printed scales, the arcs in
  `#4d7a00` (Attack) and `#7d45b8` (Sustain); the lit lamp stays lime with dark text.
- **Tonsor** — Paper: the carbon becomes a light composite weave (`#d2cec9` / `#c6c1bb`) with
  dark printed legends and dark ink; the accent on the plate `#9a4704` (words `#963f00`); the
  silver caps keep their dark skirts.

### Contrast and 200 %

`tools/design/r51faces/contrast.py` checks every unit's pairs in all three themes (312 pairs)
and writes `docs/round51/faces/contrast.md`: **all text ≥ 4.5:1 and all non-text ≥ 3:1**.
Lowest: text 4.77 (Vibrans Paper, labels on the lower pane), non-text 3.03 (Tremor Night, the
right trace on the dimmed paper) and 3.05 (Tonsor Paper, the knob arc on the light weave). Nine
fixes came out of it: Vibrans' printed rules, Tremor Paper's dim words and Night's paper,
Fluctus Paper's ring round the chosen tile, Tonsor Paper's accent and dim words, Tonsor Night's
legend lines and the red «taken off». Pairs listed but not gated («decor»): a card's edge on
its covering, a black knob body on a dark plate, a ring's unfilled track — what identifies those
controls is gated instead (marks, arc against track, pointer against body).

At 200 % the boards were rendered again from their SVG at 2× (the `-pulido-200.jpg` sheets show
crops in all three themes): nothing clips or collides, the smallest text is 9.5 px at 100 %
(19 px at 200 %), hairlines stay ≥ 1 px. The real check at 200 % is the app's own text
rendering, after the build.

### Fluctus's shape library (a new feature)

- **What a shape is:** the curve only — its points (position in the cycle, level), each
  segment's kind (curve, S-curve, hold, stairs, pulse, wave) and its tension. Not Depth, Smooth,
  Length, Offset or Output: those stay in the unit's presets. Clicking a tile replaces the curve
  as one `Command` with its exact inverse (ADR 0004), so undo brings the old curve back.
- **Factory shapes (12), in three groups:** *Pump* — Pump 1/4, Pump soft, Pump hard; *Gate* —
  Gate 1/8, Gate 1/16, Trance gate; *Motion* — Swell, Fade out, Stutter, Wave, Ramp up,
  Bounce. The board shows eight; the rail scrolls. They ship inside the app as data beside the
  factory presets (no download).
- **The user's own shapes: yes.** «Save shape» stores the current curve under *Mine* with a
  name; a tile's ⋯ menu renames, duplicates or deletes it. They live as one small JSON file
  each in the user's data folder, `presets/fluctus/shapes/<name>.json` (with a format version),
  beside the preset catalogue's user presets, and the preset browser lists them as «Fluctus
  shape», searchable. A project saves the curve itself, never a reference to a shape file, so a
  project opens the same on a machine without that file.
- **Model:** if today's curve has no per-segment kind or tension, adding them is a schema bump
  with a migration (every old curve becomes «curve» segments, tension 0); to be confirmed
  against `cantus-project` before code.

### New kit variants the polished boards need

| Element | Kit |
|---|---|
| Positive LCD (Vibrans, Paper) | `Display::Lcd` gains a positive form beside the lit negative one |
| One glass pane under a display, no cards (Vibrans) | a panel painter: the display look's ground, darker, with section headers |
| Engraved section name with printed rules | `Plate::Engraved` header with rule lines (text + two lines) |
| Notch on a glass edge pointing at a control | a small filled triangle — `canvas` path |
| Hero dial inside printed numbered scale | the knob option for labelled scale points (listed above) at r 50 |
| Glyphs that tie controls to the picture (rise ramp, one cycle, depth arrow) | three small icon painters in the unit's icon set |
| Shape tile (Fluctus) | a tile painter on `Display::Glass`: grid, gradient-filled curve, name band, chosen ring + glow — reusable by any preset library |
| Library rail with tabs and a scroll thumb | `segmented` + the kit's scroll area |
| Point strip (Fluctus) | a toolbar row of label/value wells and icon buttons — existing parts |
| Thin segment meter beside a knob (Impetus) | the kit's meter, narrow |
| Light brushed champagne plate (Tremor, Paper) | the plate fill plus a fine line grain — a new `Material` variant if brushed metal is not there yet |
| Light composite weave (Tonsor, Paper), fawn covering (Tremor), light olive (Impetus), light weave (Fluctus) | `Material::{Carbon, Tolex}` with the theme's two tones — palette, not new code |
| Chrome bezel on a light ground | the bezel's gradient plus a dark edge line in light themes |

## What is weak (honest)

- **Composition is mine, finish is an approximation.** Text and strokes are rendered by a
  browser (Edge) from SVG, not by the kit; the build must be diffed against these boards.
- **Paper and Night were mocked only for the five A boards** (19/12); the colours are mine, not
  yet the sheets' — each must land in its `skin/*.rs` per theme.
- **Vibrans B and Impetus A shared a "hero | middle | hero" layout**; with the A boards
  approved this no longer arises.
- **Fluctus A's shape library is a new feature** (curve presets), not only a face.
- **Spanish strings were not laid out**; long words (*Intensidad*, *Sobremuestreo*) need checking
  on the 1000-px windows.
- Would they beat the references? A, for Vibrans, Tremor, Impetus and Tonsor, is in the class of
  FabFilter/Soundtoys at 100 %; the knobs are cleaner than today's but simpler than Soundtoys'
  photographic ones (by design: no bitmaps). Fluctus A's tiles now stand beside LFO Tool's and
  ShaperBox's; the curve editor itself is still simpler than ShaperBox's (no multi-band, no
  per-segment drawing tools).
- **What I would still improve (after the polish):** Vibrans' bottom has air under Clock/Shape
  and the cycle bracket sits close to the rise handle; Impetus' middle is clearer but still the
  densest part of the five; Tonsor's «Cut now» shows 6.3 dB while the drawn wave is cut less (a
  demo signal, not a fault of the face); the Night looks are near Slate by design (a darker
  step), so they test the palette more than the composition; Tremor's Paper bezel would gain
  from a real chrome highlight once drawn by the kit.

## Reproduce

```
cargo build -p cantus-ui --example shoot_skins        # through tools/build/slot.sh
shoot_skins <shots> --quick --drawn                   # every unit, Slate 100 %
shoot_skins <shots> --drawn vibrans tremor …          # Slate and Paper, 100 and 200 %
shoot_skins <shots> --drawn --night vibrans tremor …  # Night too (the polish rows)
set R51_SHOTS=<shots>  R51_WORK=<scratch>
python tools/design/r51faces/{vibrans,tremor,fluctus,impetus,tonsor}.py
python tools/design/r51faces/audit.py ; python tools/design/r51faces/page.py
python tools/design/r51faces/contrast.py              # the per-theme contrast table
```

Needs Pillow and numpy, and Edge for `tools/design/render.py`.

## Built (20/12)

Each face is ADR 0190's *a composition of its own*: the face with nothing chosen, *Classic*
in the ⋯ menu (kept in `settings.json`), the kit only (hand-drawn parts in `kit/board.rs`, the
palettes generated from the boards' Python by `tools/design/r51faces/gen_rust.py` into
`kit/skin/boards*.rs`), both locales, hover help on every new control, double-click to type,
Shift to drag fine, the right button to learn. Displays stop at rest (ADR 0106): they draw the
analyser's pairs and the telemetry, which stop with the audio.

| Unit | Face (code) | Beside its board |
|---|---|---|
| Tremor | `views/fx/tremor_amp.rs` | `docs/round51/faces/built/tremor.jpg`, `tremor-note-values.png` |
| Tonsor | `views/fx/tonsor_blade.rs` | `built/tonsor.jpg` (Δ row) |
| Impetus | `views/fx/impetus_knobs.rs` | `built/impetus.jpg` (Δ row) |
| Vibrans | `views/fx/vibrans_ribbon.rs` | `built/vibrans.jpg` (1/4. and 1/4T rows) |
| Fluctus | `views/fx/fluctus_editor.rs`, `fluctus_library.rs` | `built/fluctus.jpg` (Audio row) |

Each sheet: Slate, Paper and Night at 100 % beside the board, a 200 % detail, the extra rows.
`tools/design/r51faces/built.py` makes them from `shoot_skins` shots (`--set key=value`,
`--tag word`, added this round). `contrast.py`: 312 pairs, none under the bar.

**Review fixes after the first sheets** (the coordinator's notes):

- **Tonsor**:
  - The scope is drawn from a fixed ring of 256 columns × 64 samples, aligned to the latency, as a joined max/min line with its area filled. Nothing is allocated.
  - The demo feeds the limiter's musical loop through the real DSP.
  - Only the ceilings and the centre carry dB labels.
  - The readout and the drawing come from the same data.
  - The curve box has dB ticks.
  - The oversampling keys are lit in the unit's orange.
- **Impetus**:
  - The INPUT AND GAIN chart is a thin input envelope with clean lift and cut areas.
  - The Change band's edge is smoothed with a follower.
  - The readout reads «+0.0 / −4.4 dB».
  - Output is the size of Speed and Length.
  - «Detect from» is the kit's drawn field.
- **Vibrans**:
  - Left and right are distinct hues.
  - DEPTH has a backing.
  - Its note is live: «A4 440.0 Hz», and «—» at rest. It comes from a YIN pitch watcher in the DSP (`cantus-dsp/src/pitch_watch.rs`), spread one lag per decimated sample over 1 024 samples. The output is bit-identical with it running, it allocates nothing, and it costs +19 % of the vibrato's block, timed beside it.
  - The polish's three notches above Rise, Rate and Depth are gone. They pointed at the knobs, not at their parts of the ribbon.
- **Fluctus**:
  - The point strip's words are at ADR 0175's minimum.
  - There is a grid selector (Off, 1/4 … 1/32, 1/8T, 1/16T).
  - The sound under the curve is quieter, so the curve leads.
  - The demo is a steady tone, so the after-sound shows the curve's shape.
  - The first point's number steps clear of the «0%» label.
- **Δ key**: it sits inside its group with the group's inner margin on both units, and the e2e tests assert it.

**The features (BACKLOG §6h item 3):**

- **Δ Listen to difference** on Tonsor and Impetus (ADR 0195, schema 108; 107 on the branch, renumbered at integration).
  - The output is wet − dry, aligned with the latency. Δ is null when off. At a neutral setting it is silence.
  - It is block-size independent and offline equals real time.
  - It shows as a key and a badge on the face, and as a lit switch in Classic («Δ Difference»).
- **Fluctus's trigger** (ADR 0196, schema 109; 108 on the branch, renumbered at integration).
  - Three modes: Sync (the default, to the bit what it rendered before — a hash measured on `e71688bfb`), Notes (sample-exact) and Audio (a two-follower onset detector, plain fields, on the side-chain or the input).
  - A sensitivity, and the source field in Audio.
  - The pencil (thinned with Ramer–Douglas–Peucker to ≤ 16 points), the line and a random stepped curve, each one undo.
  - Fluctus now takes notes and a side-chain. The engine reads neither flag: an old project has no key and no notes routed, so its graph, order and delay compensation are as before. The exported CLAP/VST3 Fluctus gains a note input.
- **Dotted and triplet Sync**: Vibrans and Tremor already had them (the seventeen note values). The faces show 1/4. and 1/4T, readable in the three themes.

**Tests:**

- The DSP tests:
  - Δ: exactness at 1×, 2× and 8×, with the guard on and off; silence at a neutral setting; block independence.
  - Trigger: Sync is null; a note starts the cycle on its own sample; a hit is block-independent.
- The engine (`fx_fluctus`):
  - The routed notes are exact.
  - Audio is block- and live-equal.
  - Sync is bit-identical to before, and so is a key or notes routed into Sync.
  - The old fixture loads in Sync.
- null_tests, rt_memory and fx_contract are green with the goldens unchanged (no `DSP_VERSION` bump).
- The undo fuzz.
- Five e2e tests through `CantusApp::assemble`, the Δ and *Notes* ones through the real engine.
- The plug-in ids: four additive lines.

**What still differs from the boards:**

- Text is the kit's, not the browser's.
- The demo sounds differ from the boards' drawings (Tonsor's loop, Fluctus's tone).
- Fluctus's tiles are drawn from the factory shapes, not hand-drawn.
- Tonsor's scope shows a musical loop where the board drew a sine.
- Vibrans' lower glass has its notches back (see «Polish» below).
- The older classic-face test files now choose *Classic* in their setup (the faces are the defaults).

## Polish (20/12)

The coordinator's list of details, then the owner's bar («buscamos un 10; un 9 o 9.5 solo si no
sabemos qué más cambiar»). Every change was checked on a shot (`shoot_skins --drawn --scales
0.75,1,2`, `--night`, `--es`). The sheets in `built/` are re-made from these shots, and there is
a new Spanish sheet: `built/espanol.jpg`, each face in Slate at 100 % beside Paper at 75 %.

**The details asked for:**

- **Vibrans**:
  - *Empty space under Clock/Shape*: Stereo moved under Shape. Every well in the lower pane sits on one line (y 576), and the small rings share one size and centre.
  - *The cycle bracket on the rise handle*: the bracket «182 ms · 5.50 Hz» starts at the first whole cycle that is at least 56 board points past the end of Rise (`Geo::of`). It moves right as Rise grows; `vibrans-slate-100-rise540` on the sheet shows Rise at 540 ms. The playhead is drawn under the marks, so the chips cover it.
  - *Notches on the lower glass*: back, drawn by the kit's `notch`. Each is an edge-coloured triangle with an accent core, above Rise, Rate and Depth.
- **Impetus**:
  - The middle is two cards with titles, TIMING (Speed, Length) over BAND (the band keys, «Detect from», a divider, Crossover). The titles are 11 pt capitals. The small knobs' names sit clear of their ticks.
  - The hit chart's scale now holds the louder of the two hits as drawn, with 12 % to spare. Before, it was the input × 1.4, so a +60 % Attack was flattened against the top.
  - Attack's and Sustain's words sit above the highest line under them, so no line crosses a word.
- **Tremor** (Paper): `kit::board::chrome` is drawn over the bezel, only where `chrome_a` is above 0 (Paper 1, Slate and Night 0). It is made of:
  - a seven-stop «horizon» gradient;
  - a specular top line and a lit bottom line;
  - a glint that fades along the top and the left from the corner;
  - the lip's shadow and its lit line around the window.

  All of it is drawn with theme tokens: no bitmaps and no literal colours.
- **Spanish**:
  - **The test**: `tests/faces_words_fit.rs` opens the five editors on the boot path (`CantusApp::assemble`, insert, open). It checks Spanish and English at 75 %, 100 % and 200 %, using the window's own paint layer. It asserts:
    - no word is elided;
    - every word is inside the body;
    - no two words' glyph rows overlap;
    - the Δ key stays inside its group's margin.

    A mutation proves it bites: with Tonsor's oversampling field put back, it failed six times («SOBREMUEST…», «OVERSAMPLI…»).
  - **Fixed**:
    - Tonsor: «SOBREMUESTREO» no longer elided; «SAL.»/«CORTE» no longer collide (the meters' names are apart).
    - Impetus: «ENT.»/«SAL.» no longer touch.
    - Fluctus: «Bombeo suave» and «REJILLA» fit; the dash of «— Antes» is clear of the tension well; «PUNTO» no longer touches the point's number, because the number now follows its word.
- **Fluctus trigger rest** (ADR 0196 updated):
  - **Resting**: in Notes and Audio the cycle *parks* after a whole cycle of silence (no input, no key, no note). A parked unit is at rest (`at_rest`), and a parked cycle is a new one: skipping equals processing silence, and the next note or onset starts it as from new. While it sounds, nothing changes, to the bit.
  - **The strip rests too**: a strip with an insert that hears a track's notes never rested (round 38). Because *Notes* needs its notes routed, the unit's rest never reached the strip. `FxUnit::rests_between_notes` (default `false`; Fluctus `true`) lets such a strip rest on any pass in which no note is due for it (`Listener::due_before`). Every other listening unit is unchanged. The engine e2e test (`fx_fluctus`) renders the riff, then 7.5 s of silence, then the riff again, with its own notes in *Notes*. In the gap the strip rests (more than 100 passes), each returning note is silent on its own sample, the render is null at blocks of 1, 7, 1 000 and 4 096, and live (resting, irregular blocks) equals offline to the bit.
  - **Notes per block**: the 32-note list is replaced by a bit field of the block's frames (`MAX_FRAMES` = 8192, the engine's largest block). Any number of note-ons in a block is taken without allocating; offsets past the end clamp.
  - **Sync**: untouched (the FNV hash test holds), and the goldens are unchanged, so there was no `DSP_VERSION` bump.

**What else changed, seen beside the boards:**

- **Fluctus**:
  - The plot starts 8 points further in, so a chosen point's 12-point halo at time 0 no longer covers «0 %». The time labels drop 3 points below that halo.
  - The point strip's words are level with the wells' numbers (a line's box centres capitals two points high), and the wells move 8 points right to make room.
  - Tension uses a true minus (U+2212), like the other readouts.
  - The depth card is titled AMOUNT, as on the board. The readouts are split into number and unit, as on the board.
- **Tremor**: the chart paper's grid stops below the title row (a 28-point band of plain paper). The display checker found grid lines under «LEVEL OVER TWO CYCLES» and «Derecho» (10 shots).
- **Tonsor**: Output sits 8 points higher, so the Δ key has the same air above it (to Output's readout) as below it (to the box).
- **Impetus**: the meters (now at 845 and 873) leave room for their names, written in tighter capitals.

**Tests** (each binary alone, through the slot):

- cantus-dsp, the fluctus tests: 15.
- cantus-engine:
  - `fx_fluctus` 10, with the Sync FNV hash and the new gap test;
  - `fx_contract` 104;
  - `null_tests` 26 (goldens unchanged, no `DSP_VERSION` bump);
  - `rt_memory` 76;
  - `notes_from` 22, `midi_fx` 5, `freeze` 45 and `pool` 6, because the strip's rest rule changed.
- cantus-ui:
  - `faces_words_fit` 1;
  - the five `*_face_e2e` (2 + 2 + 3 + 1 + 1);
  - `fx_fluctus` 7, `fx_impetus` 9, `fx_tonsor` 8, `fx_vibrans` 4, `fx_tremor` 7;
  - `skins_body` 2;
  - the lib's `i18n` and `board` tests, 25 (every English key in Spanish).
- No command changed, so the undo fuzz was not run.
- The display checker (`shoot_units.sh` on the five, zooms 1 and 2, night and paper, both languages; 40 shots): 0 contrast, 0 crossed, 0 cut, 0 collisions. The first run found the Tremor grid under its title, now fixed.

**Scores** — honest, at 100 % beside the approved board and the references. Five lenses, 1–5 each: C composition, P personality, K controls, D display, L legibility. The total is out of 10.

| Face | Before the polish | After the listed details | After the second pass | What is left |
|---|---|---|---|---|
| Vibrans | 8.5 (empty corner; bracket on the handle; no notches) | 9.5 | 9.5 | Nothing known to change. The live playhead passes behind the chips by design. |
| Tremor | 9 (Paper's bezel flat) | 9.5 | 9.5 | Nothing known to change. Paper's glint is quiet because the bezel's top is already light. |
| Fluctus | 8.5 (Spanish elided; «0 %» under a halo) | 9 | 9.5 | Sensitivity's «-24.0 dB» uses the modfx `db_pill`'s ASCII hyphen, as on every modulation unit. It is shared by 22 view files, so the change belongs in a pass over all of them, not in one face. |
| Impetus | 8.5 (cramped middle; Attack flattened) | 9 | 9.5 | Nothing known to change. |
| Tonsor | 9 (Spanish elided; Δ crowded) | 9 | 9.5 | Live peaks pass behind the ceiling chip, as they do on the board. Nothing else known. |

None reaches a 10 on our own eye. The owner's look is the 10's judge.

To reproduce the polish:

```
shoot_skins <dir> --drawn --scales 0.75,1,2 vibrans tremor fluctus impetus tonsor
shoot_skins <dir> --drawn --night vibrans tremor fluctus impetus tonsor
shoot_skins <es> --drawn --es --scales 0.75,1,2 vibrans tremor fluctus impetus tonsor
python tools/design/r51faces/built.py <dir> vibrans --extra dotted triplet rise540   # etc.
python tools/design/r51faces/built.py --spanish <es> vibrans tremor fluctus impetus tonsor
UNITS="dev-vibrans dev-tremor dev-fluctus dev-impetus dev-tonsor" bash tools/shots/shoot_units.sh <out> 1 2
python tools/shots/check_displays.py <out>/night <out>/paper
cargo test -p cantus-ui --test faces_words_fit                                       # through the slot
```
