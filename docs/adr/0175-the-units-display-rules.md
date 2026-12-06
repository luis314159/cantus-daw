# ADR 0175 — The units' display rules, measured; words beside the graph; the light ring

**Status:** Accepted (round 45, `polish`) · **Date:** 2026-12-05 · **Stands beside:** ADR 0024
(the hand-drawn kit), ADR 0074 (each unit's own skin), ADR 0113 §4 (the track's icons).

## Context

Rounds 43 and 44 reviewed every view and every unit three times (`docs/round44/polish.md`
§7–8; the private reports `review2-*.md` and `review3-*.md` beside the FL study). The views
and the kit converged; the units did not. Twelve effect editors and five instruments came out
of round 44's second review **pixel-identical** to the first: each unit paints its own display
(`views/fx/**`, `views/inst/**`), and a fix in the kit does not reach a scale label a unit
draws itself. What was left was the same few defects in many places — a scale label on its
own curve, an unlit lamp's word at 3.65:1, a guide through the readout it guides to, a word
cut or abbreviated where the whole one fits, two Spanish words for one concept.

Each unit keeps its own skin and colours (the owner, 2026-12-01: never one uniform family).
What every unit shares is not a look but a **set of rules**, written once and **measured on
the pictures**, so a unit cannot drift from them without a number saying so.

## Decisions

### 1. The rules every unit's display follows

1. **No curve makes a word illegible.** In a unit's own layout (the default — the owner,
   2026-12-05: *the original stays the default*), a word or figure on a display is not
   crossed by a curve, guide, grid line, tick, zone border, fill edge or playhead that cuts
   its glyphs; where one must pass, the word sits on its own plate. A **level** is read in
   its scale's gutter, a **frequency** on the axis row, a **curve's name** in the display's
   legend (round 44 §2); a tick stops 2 pt short of its label; a guide stops at the readout
   it guides to. Taking every word off the data is a **setting** (§3), not this rule.
2. **Text at 4.5:1, marks at 3:1, on the glyph's body**, in every shipped theme and in each
   unit's own colourway. The reading is the ink **as painted** against what the word **sits
   on** (the same frame painted without its words) — not the brightest anti-aliased pixel,
   which under-reads a thin glyph by up to 0.6:1 (round 44's review, round 2). An unlit lamp's
   word, a disabled-looking switch that still works, a placeholder and a vendor tag are text.
   A control drawn disabled because it *is* disabled is exempt and says why in its help line.
3. **No cut figure.** No word or number is clipped by its box or covered by another shape; no
   figure is elided («…») where the whole one fits at the same size; two words never overlap.
   Where a word truly does not fit, the layout gives room (rule B of round 44, §4) before the
   word gives letters.
4. **One word per concept.** One concept has one word in each language, and one word names
   one concept (`GLOSSARY.md`; the test `spanish_says_one_word_per_concept`). A unit's short
   label is the glossary's word, shortened only where the whole word does not fit, and
   never into a letter that means something else (Spanish *I* is *izquierda*; short-term
   loudness is *C*, not *S*). Signs are one glyph: `×` for a factor, `→` for a route.
5. **Every value with its unit** (round 44 §1): `24 dB/oct`, `−16 dB`, `12 dB/oct` on a
   filter's slope; the unit dimmed (`text::unit_ink_on`) but held at 4.5:1.

### 2. The checker

`tools/shots/check_displays.py` measures rules 1–3 on the pictures. `shoot_polish --map`
writes beside each shot its **map** (every word the frame painted, glyph by glyph: its ink box
in pixels, its ink as painted, the clip it was painted in; and the region judged — a unit's
window or the whole screen, `raster::keep_shapes`) and the **ground** (the same frame painted
without its words, `raster::take_ground`). For each word inside the region:

- **contrast**: each glyph's ink composited on the median of the ground under its box;
  the word's reading is its worst glyph; under 4.5:1 fails;
- **crossed**: a sharp edge in the ground under the word's glyphs (two adjacent pixels at
  1.6:1 or more, three such pixels or more) — a line, a tick or a fill's edge under or over
  the word; a smooth gradient or glow does not count, nor does a grid line fainter than
  1.6:1 (a scale's faint grid behind its own labels);
- **cut**: a glyph partly outside its clip, or a glyph whose pixels in the shot do not differ
  from the ground (painted, then covered), or a «…»; a glyph wholly outside its clip is
  scrolled out of view and a word half or more covered lies under the unit's window (the desk
  behind it): neither is judged;
- **collision**: two judged words' glyph boxes overlapping.

Only words wholly inside the unit's window (its area less 10 px, the shadow) are judged.

Rule 4 is the i18n tests' (`spanish_says_one_word_per_concept`, the glossary); rule 5 the
units' own tests. The checker's numbers before and after round 45 are in
`docs/round45/polish.md`. The checker runs on the shots of every unit in every theme pair at
100 % and 125 %; a unit is done when it reports nothing, or each remaining line is an
exemption listed in `tools/shots/display_exempt.tsv` with its reason.

### 3. Words beside the graph — a setting (the owner's answer to the FL study, item 4)

FL's limiters put no word on the trace: the scale lives in a margin (the FL study's mock-up m5:
Terminus's History holds 15 labels on its trace, Fruity Limiter and Maximus none). The owner
chose it **as a setting, the original layout the default**. Settings ▸ Appearance ▸ *Tags on
the units' displays* (`LookSettings::display_tags`, round 44: *Clear of the curves*, the
default, or *On the curves*) gains a third choice, **Beside the graph**: a display that has a
trace gives its per-bar figures a lane of their own above it and its levels (ceiling, target)
a margin at its right, at the height of their lines. Round 45 draws it in Terminus's History
(the mock-up's subject); each other unit's display takes it as its own display is redrawn, and
until then shows its default layout under that choice.

### 4. The mixer's knobs: Crisp by default, Glow and the lines as settings (BACKLOG §6l.G item 45)

On a pale strip the mixer's sphere read as a blur: its socket's soft dish, four halo rings, no
edge, and its ring of light two wide translucent strokes (×3.2 and ×2.0 at 10 % and 20 %). The
owner chose among mock-ups on 2026-12-05 (*"Modo nítido y líneas a escoger, customizable"*;
*"Nítido default en modo oscuro y muy suave como default en modo light"*). Two settings in
Settings ▸ Appearance, **a light theme and a dark one each keeping its own** (the rows set the
kind of theme in use; a note under them says which):

- **Knob style** (*Estilo de perilla*): **Crisp** (*Nítido*) or **Glow** (*Resplandor*, round
  43's sphere: the dish, the halo, the two soft strokes).
- **Line round the light** (*Línea de la luz*): **none**, **Fine 1 · very soft** (1.6:1 on the
  strip) or **Fine 2 · soft** (1.9:1). A third strength, 2.2:1, was drawn and judged too
  marked.
- **Defaults:** a light theme Crisp with Fine 1; a dark theme Crisp with no line. Every
  combination stays selectable in both.

Crisp, drawn on the owner's words (*"hazlo más nítido; pon una línea donde iría el color de
marca, rodeada con una línea"*, then, after a wide channel he rejected, *"algo muy fino que
rodeara a donde está la luz, no tan marcado"*):

- the body as the kit lights it, with a defined outline at 3:1 on the strip and the panel, one
  tight shadow under it, no dish, no halo, no soft spot;
- the light's track where the arc always ran, hugging the body, as wide as the arc; the light
  filling it from the default to the value, solid, square-ended, no glow, held at 3:1;
- the pointer solid at 4.5:1 on every tone of the cap;
- with a line, a **hairline** on the track's outer edge (a physical pixel at 100 % and 125 %)
  in a quiet ink a step off the strip. Glow takes the line too.

**An exception to rule 2:** the hairline is decorative — a guide to where the light runs, not
information (the arc carries the value at 3:1) — so it sits under 3:1 on purpose.

The crisp sphere's still parts (shadow, body, outline, line) are one cached quad, as Glow's
are (`crisp_layer`, its corner on the pixel grid and the centre's fraction drawn into the
layer, so nothing is resampled); vectors when the atlas is full. A preview tile draws one knob
in any style, line and theme without touching the settings: `views::mixer::preview_knob`
(with `PREVIEW_PAN`, a panned value so the light shows), built on `knob_slate::choice_next`.
`looks` owns the Appearance previews.

The mock-ups, the mixer at real size and drawn at 375 % (vectors, never enlarged pixels):
`docs/round45/polish/perillas-linea-fina.png` (three light themes and the dark control, the
sheet the owner chose from) and `docs/round45/polish/perillas-oscuras.png` (Crisp on every
dark theme beside Glow).

### 5. Not here: the strip's icon

The arrangement's icons on the mixer's strips moved to the `looks` builder (the owner's answers
of 2026-12-05) and are its ADR's.

### 6. Closing the round's gaps (the second `polish` session)

**A figure tells what its pointer does.** A knob's figure and the picture beside it say one
truth. In every instrument, a share that runs below zero is bipolar and carries its sign
(`+12 %`, `−12 %`, `±0 %`); a share whose default is a nominal 1 with room above it is a factor
(`1.00 ×`): no knob reads «0 %» at its middle beside another reading «100 %» at the same
pointer (`views::inst::frame::write_param`; Tympanum's Ring and Wires through its own cells).
A control a model fixes shows the model's value in the theme's disabled ink, its help line
saying the model fixes it (Concentus's Classic models). A display that draws what plays after
another control moved it says so beside the figure (Vetus's Nyquist and tape band «aged by
Character», the knob's own Nyquist a faint dashed mark); a scale's words sit on their own ring
or line (Rota's distance rings).

**Disabled is one ink.** A unit's skin no longer tints the theme's disabled ink: a control
that cannot be used now speaks in the one ink rule 2's exemption names, in every unit (a lamp
button too, `kit::led`).

**Spare room is shared, never left as a hole** (rule 3's "the layout gives room"). A panel is
as big as its content needs, and what it does not need goes to a neighbour that can use it: a
display, a picture, a card of chips. When no neighbour can, the panel's own controls share the
room — a column of keys in a one-row panel centred on the row's knob line, a stacked list in
equal gaps, a card's cells spread in equal gaps across it. Knobs keep their size; only a tall
list of mode keys grows a step (to 44 pt at most). An instrument's Macros panel is as wide as
its macros need and the modulation chips take the rest (`kit::shell::fit_macros`). The
before/after sheets: `docs/round45/polish/bandas-efectos.png`, `bandas-instrumentos.png`.

**The picker's numbers.** A category's number says how many devices clicking that category
shows, and it is written once, in the left column. Under *All* each device stands once, under
the first of its categories, so the grid's headings name the shelf without a number.

**Accents stay open.** Barlow (Slate's face) fuses the «i»'s dot and the acute onto their stems
in SemiBold from 10.5 to 19.5 px and in Medium from 10.5 to 14 px; Sofia's 650 at 11–12.5,
15–18.5 and 23–24 px; IBM Plex is clear from 8 px in every weight (measured on the bundled files
through egui's rasteriser and hinting: `examples/accent_gap.rs`, `tools/fonts/accent_gap.py`).
A **SemiBold** role at a pixel size where its face closes its accents is set in the heaviest
weight of the face that keeps them open, Medium else Regular (`design::role::legible`, on the
painting thread's pixel density): Slate's section titles are Regular at 100 % and 125 % and
SemiBold again from 20 px. **The same rule for Medium** (the integrator's decision, the third
`polish` session): a Medium role where its face closes its accents is set in Regular — Slate's
titles (13 pt) and controls (12 pt) at 100 %, where Barlow Medium fuses the «i» from 10.5 to
14 px; at 125 % (15 and 16.25 px) they stay Medium. Sofia's 600 keeps (its 500, the lightest
file, fuses at the same sizes); Plex never steps. The one text *style* set in the strong face
(`design::strong`, a size for every density) has a font that follows the window's density,
`design::strong_font(ppp)`, which its one call site (the key map's conflicts line) uses.
A chosen segment's word sits above the hue's underline, and every segment of an underlined
control with it, so the words keep one baseline.

## Consequences

- A unit's display is judged by numbers before eyes; the reviews (one per family, at most
  three reviewers) look for what the numbers cannot see — a figure that contradicts its
  control, a layout that wastes room, a word that is right but reads wrong.
- Every exemption is listed in `tools/shots/display_exempt.tsv` with its reason, and commented
  beside its painter.
- The map costs nothing outside shots: `raster::keep_shapes` is off unless a shot asks.

## What the tests hold

- `raster`'s tests: the ground of a frame holds no word; a shot without `keep_shapes` keeps
  nothing.
- The settings': each new choice clicked through Settings ▸ Appearance in an app made by
  `CantusApp::assemble`, read by its painters and kept over a restart, its default the
  original (`owner_look_e2e`, `owner_look`'s defaults test).
- `knob_slate`'s: Crisp's outline at 3:1 on the strip and the panel and its pointer at 4.5:1 on
  every tone of the cap, in every theme; each line's ink at its contrast; a preview's choice
  is taken by one knob and leaves the settings' alone; `owner_look`'s defaults test holds the
  owner's defaults.
- The i18n test refuses the words the glossary sets aside (decay, clipper, true peak, the DC
  filter) and a factor written with a letter x.
- `theme_turns_everywhere`: a test binary that applies a theme takes turns.
- r45:polish (second session): `frame::tests::a_knob_s_figure_tells_what_its_pointer_does` (every
  instrument's bipolar shares and factors), `tympanum_cards`' Ring and Wires, Concentus's greyed
  knobs at each model's own values, `vetus_spectrum`'s Nyquist naming Character, `rota_display`'s
  microphones at the knob's distance, `segmented`'s unchosen word on its recess in every theme and
  face, `design`'s small bold stepping to a clear weight (and, third session, a Medium to Regular where its accents close, `strong_font` at the window's density), `tests/picker.rs`'s shelf numbers, the
  i18n test refusing «sostén», «sustain» and «mantenimiento» in Spanish text; Unda's and
  Pulsus's short forms in their label's case with one form per concept, and one tag per
  modulation chip (`unda_and_pulsus_short_forms_are_in_their_label_s_case_and_say_one_thing`).
