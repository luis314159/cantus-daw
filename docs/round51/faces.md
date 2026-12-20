# Round 51 — the units' faces: audit and the first mock-ups (design only)

**Branch:** `r51/faces` (from master `7121d095a`). **Status:** waiting for the owner's answers in
`docs/round51/faces/preguntas.html`. No production code was written; the owner's rule is design
first (memory: *feedback-design-first*), then build to the approved board and diff the build
against it (ADR 0190's way).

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

## What is weak (honest)

- **Composition is mine, finish is an approximation.** Text and strokes are rendered by a
  browser (Edge) from SVG, not by the kit; the build must be diffed against these boards.
- **Paper and Night were not mocked.** The colours come from each sheet, so they follow, but
  Tremor's chrome window and Tonsor's carbon need a Paper look of their own before code.
- **Vibrans B and Impetus A share a symmetric "hero | middle | hero" layout.** If both are
  chosen, one must change (ADR 0190's rule: no two silhouettes alike).
- **Fluctus A's shape library is a new feature** (curve presets), not only a face.
- **Spanish strings were not laid out**; long words (*Intensidad*, *Sobremuestreo*) need checking
  on the 1000-px windows.
- Would they beat the references? A, for Vibrans, Tremor, Impetus and Tonsor, is in the class of
  FabFilter/Soundtoys at 100 %; the knobs are cleaner than today's but simpler than Soundtoys'
  photographic ones (by design: no bitmaps). Fluctus A is close to LFO Tool/ShaperBox but its
  shape tiles are plain.

## Reproduce

```
cargo build -p cantus-ui --example shoot_skins        # through tools/build/slot.sh
shoot_skins <shots> --quick --drawn                   # every unit, Slate 100 %
shoot_skins <shots> --drawn vibrans tremor …          # both themes, 100 and 200 %
set R51_SHOTS=<shots>  R51_WORK=<scratch>
python tools/design/r51faces/{vibrans,tremor,fluctus,impetus,tonsor}.py
python tools/design/r51faces/audit.py ; python tools/design/r51faces/page.py
```

Needs Pillow and numpy, and Edge for `tools/design/render.py`.
