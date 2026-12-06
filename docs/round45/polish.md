# Round 45, polish — the builder's report

Branch `r45/polish` (worktree `C:\projects\daw-r45\polish`), born at `r45/contract`
(`7b634ccec`). The list is round 44's *Moved to round 45* (`docs/round44/polish.md`), the
private reviews `review2-*.md` and `review3-*.md`, and the brief's small debts. The owner's
answers to the FL study (`docs/round45/fl-answers.md`, 2026-12-05) changed three things on the
way: the strip icons, Culmen's face and Nitor's face went to the `looks` builder; taking the
words off the graphs became a **setting** (the original layout the default); every new look is
a setting with the original kept.

Every picture is the CPU renderer's (`shoot_polish`, 1920 × 1080); nothing here has been seen
on a real screen.

## 1. The rules, written (ADR 0175)

`docs/adr/0175-the-units-display-rules.md`. Each unit keeps its own skin; what every unit
shares is five rules, measured on the pictures:

1. no curve, guide, tick, border or fill edge makes a word illegible (in the unit's own
   layout — the default; taking every word off the data is the *Beside the graph* setting);
2. text at 4.5:1 and marks at 3:1, on the glyph's body (the ink as painted against what it
   sits on), in every theme and colourway; a control drawn disabled because it is disabled
   is exempt and its help line says why;
3. no cut, covered or needlessly elided figure, no two words overlapping;
4. one word per concept in each language (`GLOSSARY.md`, the i18n test);
5. every value with its unit.

Two looks became settings, the original the default (the owner's rule): *Tags on the units'
displays* gains **Beside the graph** (FL's limiters: nothing on the trace — the FL study's
mock-up m5), drawn first in Terminus's History; and **Ring of light on light themes: Glow /
Crisp** (BACKLOG §6l.G item 45). Both names were sent to `looks` for its live previews.

## 2. The checker

`tools/shots/check_displays.py` reads, beside each shot, the map `shoot_polish --map` writes —
every word the frame painted, glyph by glyph (its ink box, its ink as painted, its clip; the
region judged: the unit's window) — and the same frame painted without its words
(`raster::keep_shapes`, `raster::take_ground`). Per word in the unit's window:

- **contrast**: each glyph's ink composited on the median of what lies under its box (the
  ground picture), the worst glyph the word's reading, under 4.5:1 reported — the body, not
  the anti-aliased edge, so a thin glyph is not under-read;
- **crossed**: three or more sharp edges (adjacent pixels at 1.6:1) in the ground under the
  glyphs — a line, a tick, a border or a fill's edge;
- **cut**: a glyph past its clip, a glyph that should show but does not (covered), or a «…»;
  a word half or more covered lies under the unit's window (the desk behind it) and is not
  judged;
- **collision**: two judged words' glyph boxes overlapping.

`tools/shots/shoot_units.sh <dir> [zoom…]` shoots all 56 units (43 effects, 13 instruments)
in a theme pair, English and Spanish; exemptions, each with its reason, are in
`tools/shots/display_exempt.tsv`.

**The numbers** (the default pair, Slate Lapis Calm and Slate Lapis Paper; 56 units × English
and Spanish × 125 % and 100 % = 224 shots a theme; words wholly in the unit's window):

| Sweep | Theme | Contrast | Crossed | Cut | Collision |
|---|---|---:|---:|---:|---:|
| first (the checker's first night 125 % run, the desk not yet told apart) | night 125 % only | 1 508 | 503 | 129 | 361 |
| sweep 1 (after the first fixes), as judged that day | night | 675 | 119 | 30 | 0 |
| sweep 1, as judged that day | paper | 853 | 109 | 23 | 0 |
| sweep 1, re-judged by the final checker (236 shots) | night | 873 | 131 | 40 | 4 |
| sweep 1, re-judged by the final checker (236 shots) | paper | 1 190 | 115 | 31 | 4 |
| **sweep 2 (the end of the round)** | night | **621** | **113** | **4** | **0** |
| **sweep 2** | paper | **791** | **104** | **4** | **0** |

The like-for-like comparison is sweep 1 re-judged against sweep 2: the same checker and
exemptions. (The final checker reads more words than the one of sweep 1's day: it judges the
plain displays' wells and the cells' pills, and it no longer skips some written words.) Of
sweep 2's 1 412 contrast findings, 792 are near misses at 4.0–4.5:1, 354 are at 3–4:1 and
266 are under 3:1. Most of them are in Calor's plot numbers (4.1–4.46:1), Lenis's and
Fractus's band words, Unda's axis, the modulation units' scales and Latitudo's and Caelum's
scales. The 217 crossed words are mostly Organum's drawbars (60, the numbers sit on the bars
by design), Vinculum's guides (40) and Caelum's tank (30). The cut and collision counts are
near zero. What is left goes to round 46, unit by unit: `docs/round45/polish/checker-sweep2.txt`
lists it, and the command is in §2.

## 3. Unit by unit

What round 44's reviews left (items 1–7 of *Moved to round 45*) and what the checker found,
each fixed in the unit's own painter, its skin kept:

- **Kit-wide** (reach every face that uses them): a plain display's words held at 4.5:1 on its
  well, its lit top and a hair above it (`skin::displays`, `own` looks too); a lamp key's
  word on its cap as lit and finished (±6 %: Aula «REVERSE», Lapsus «RESTART ON NOTE»,
  Libra's switches); `canvas::Ink::word` (a hue set as words, 4.5:1 on the display); the
  device header gives up the preset well's spare width before the swap key's word
  (Translatio's Spanish title no longer takes «Cambiar»).
- **Words crossed by curves and guides (item 1):** Vinculum's guides stop at its readouts;
  Arca's ticks 2 pt off their labels; Exemplar's zones outlined first and named on a plate of
  their colour, its C names on plates; Aequalis's gain and analyser scales on plates;
  Comprimo's key-EQ and response axes on plates; Spatium's time axis on plates.
- **Contrast in units' own painters (item 2):** Exemplar's seam readout (2.3 → 4.5:1 on
  Paper) and zone names; Calor's plot words painted over its fill (they were under it);
  Gravis's caption and readout; Unda's axis; Spatium's «Curve» row and post-EQ scale;
  Fractus's lanes; Caelum's tank scale; Tonsor's readouts on the lit card; Terminus's target
  tag and gain caption; Vinculum's VU numbers in the red zone; the modulation units' chosen
  mode («Classic II», «LFO»). Culmen's and Nitor's (DELTA, the dial's words) went to `looks`
  with their faces.
- **The mixer and Paper's small inks (item 3):** the numbers past the «+» take the empty
  strip's ink (1.66 → 4.5:1, one empty state, one strength); «1 soloed» and *Clear* at 4.5:1
  on the chip; a send's tag keeps its unit and drops its word first («→ −16 dB»).
- **Tympanum's stage (item 5):** the shots built a scene on the worker and drew the first
  frame before it landed; `shoot_polish` now builds scenes on the painting thread
  (`scene::set_blocking`). In the app the stage still shows its well for the frames the
  worker takes — owner-visible only on a real screen (see *Verified only in emulation*).
- **Spanish, one word per concept (item 6):** `GLOSSARY.md` gained fifteen rows (decay
  *Caída*, sag *Hundimiento*, the pitch drop and fall, rate *Velocidad*, mid/side *M/L*, the
  loudness letters *M · C · Int*, *Filtro DC*, the × sign, *pico real*, *recortador*,
  *cadena lateral*, *Al tempo*, *Automática*, *Chorus* and *rack* kept); about 120 strings
  across 40 locale files; the letters in code (`i18n::mid_letter/side_letter`, Latitudo's
  handles and scope, Aequalis's placement); Porta's pads named in Spanish; the inspector's
  Spanish strip view now shot (the Chords strip found by its track, not its English name);
  the i18n test refuses the set-aside words and a factor written with a letter x.
- **Layout (item 7):** Comparatio's missing-file words agree with the measures it keeps;
  Unda's slopes carry dB. Not done: the picker's category counts (a device under each of its
  shelves needs the grid's ids per heading — the picker's cards are `looks`' this round), the
  empty bands in one-row panels and half-empty Macros (a layout rule for the owner).

## 4. The small debts

- **One lock for every test that installs a theme.** The library's own tests now install a
  theme **per thread** (`theme::current`, `kit::tokens::installed` under `cfg(test)`): the
  app has one interface thread, and a lib test building an app on another thread no longer
  repaints a test's measure mid-paint. The dodge is gone (`session_tests.rs`'s re-measure of
  round 43, `3217c90f8`), its assertion now says the theme held through the paint; a test
  proves a theme installed on another test thread leaves this one's palette and tokens. The
  binaries in `tests/` link the library as it ships and take turns: `theme_turns.py` added
  the turn to seven more (`arcus_arm_pose`, `arcus_figure_specks`, `arcus_hand_form`,
  `arcus_hold`, `chorda_presets_e2e`, `picker_warm`, `tuning_fixes`), and
  `theme_turns_everywhere.rs` fails when a binary of two tests or more applies a theme
  without them.
- **Item 46, Tabula.** A pedal's right-click menu (its name, *Bypass*, *Duplicate*, its lane —
  *Before / Path A / Path B / After* with a split, *Split: onto path A* without — and
  *Remove*); a pedal dropped off the board is taken off; a small ✕ on the pedal under the
  pointer, the danger colour under the hand, with its help line. Each is one command —
  `RemovePedal`, `InsertPedal` (the copy, right after it, no macro maps), `SetPedalOn`,
  `MovePedal` — and one undo. `tabula.pedal.none` says «Elige…» (and «Suelta», «Toca» beside
  it), the *tú* the rest of the Spanish uses. Fragor's five circuits stand under
  `C::Guitar` first, beside Arca. `tests/tabula_gestures_e2e.rs` drives all of it with real
  pointer events through an app made by `CantusApp::assemble`.
- **Item 45, the mixer's knobs.** Two settings in Settings ▸ Appearance, a light theme and a
  dark one each keeping its own: *Knob style* (*Crisp*, *Glow*) and *Line round the light*
  (none, *Fine 1 · very soft* 1.6:1, *Fine 2 · soft* 1.9:1); the owner's defaults (his word of
  2026-12-05, *"Nítido default en modo oscuro y muy suave como default en modo light"*):
  Crisp with Fine 1 on a light theme, Crisp alone on a dark one; Glow and every line
  selectable in both. How it got there: the first *Crisp* touched only
  the arc's halo and the owner could not tell it apart; the second, on his words (*"hazlo más
  nítido; pon una línea donde iría el color de marca, rodeada con una línea"*), drew a wide
  channel round the body and he rejected it (*"no tan marcado y no tan anchote"*). The third:
  the body with a defined outline at 3:1 and one tight shadow, no dish nor halo; the light's
  track exactly where today's arc runs and as wide, the light solid and square-ended in it;
  on the track's outer edge only a **hairline** (one physical pixel at 100 % and 125 %) in a
  quiet ink a step off the strip — decorative, under 3:1 on purpose (ADR 0175 §4's
  exception); the pointer at 4.5:1. Three strengths drawn (1.6, 1.9, 2.2:1) and judged at real
  size and drawn at 375 %; 2.2 read as marked and was dropped. The mock-up — the mixer at real
  size (125 %) and drawn at 375 % (vectors, never enlarged pixels), Ultravioleta papel, Luz de
  día, Pergamino and the default dark theme as control, «Hoy · Brillo» beside «Fina 1 · muy
  suave (1.6:1)» and «Fina 2 · suave (1.9:1)» — is
  `docs/round45/polish/perillas-linea-fina.png`, the sheet he chose from. Crisp on every dark
  theme beside Glow, with the light panned: `docs/round45/polish/perillas-oscuras.png`. The
  measured size of the dark default's change, the mixer at 125 %: 0.65–0.70 % of the frame's
  pixels in each of the 15 dark themes that draw the sphere (worst 138–226 levels, at the
  knobs only); the two High contrast themes draw the classic knob and are unchanged. In all
  29 themes the crisp outline is at 3:1 on its strip and panel and the pointer at 4.5:1 on the
  body (a test; a cap whose tones span too wide for any pointer is drawn closer to its middle).
  The
  crisp sphere's still parts are one cached quad on the pixel grid, as Glow's are
  (`crisp_layer`); a preview tile draws any combination in any theme without the settings
  (`views::mixer::preview_knob`, `PREVIEW_PAN`) — handed to `looks`, which owns the
  Appearance previews.
- **The arrangement's icons on the mixer's strips** went to `looks` with the owner's answers.

## 5. The family reviews

Three read-only reviewers, one per family, on the first sweep's pictures (the default pair,
English and Spanish, 125 %), each told what the checker already listed so as to report what
numbers cannot see. Their reports are private, beside the FL study:
`F:/projects/cantus-work/fl-research/review4-{efectos,instrumentos,vistas}.md` (crops in
`review4-crops\`).

| Family | Lines | Fix | What they found most |
|---|---|---|---|
| Effects | 35 | 18 | demo tempos (128/120 BPM under a 124 song), figures that contradict their knobs, Paper contrast the night pictures did not show, Spanish double words |
| Instruments | 27 | 16 | Exemplar's Spanish short forms cut, knobs printing 0 % and 100 % at one position, «Apagado» for amounts, Arcus's two «Resonancia» |
| Views | 20 | 7 | the fused «i» (SemiBold at 125 %), «5 envíos» read backwards, the «+» marks at 1.9–2.6:1, «Saturación»/«Ganancia» for one Drive |

Acted on: the demo runs play at the song's tempo; Paper's Terminus tag, Sibilus's readouts,
Gravis's lines, Spatium's and Caelum's scales, Vinculum's VU figures; the cell pill and the
segmented words kit-wide; Exemplar's zone grid in short forms that fit; «Amortiguación»,
«Sordina», «Caída» for a ring, «Clave», «Al tempo», «Sibilancias», «{n} entrantes»,
«Saturación» for Fragor's Drive; the mixer's «+» at 3:1. The checker learnt from them too
(the desk behind a window, a written «…», the disabled ink). What is left is listed under
*Not done this round*.

## Tests

Run on Windows at the end, `cantus-ui` only (by the brief: no whole-workspace suite, no WSL
run; the integrator runs both):

- `cargo clippy -p cantus-ui --all-targets` with `RUSTFLAGS=-D warnings`: clean.
- The library's tests: 689 passed, 2 ignored. New this round:
  - the raster map and ground;
  - the theme per thread;
  - `owner_look`'s defaults;
  - the preview's knob choice taken by one knob, and the lines at their contrast;
  - the crisp outline at 3:1 and pointer at 4.5:1 in all 29 themes;
  - the i18n glossary's set-aside words and the × sign.
- Test binaries, all green:
  - the round's e2e: `owner_look_e2e` 7, `tabula_gestures_e2e` 4;
  - `kit_gallery` 6 (the new `knob_desk` goldens; the lamp keys' re-blessed in `b4abc457b`);
  - the mixer and themes: `desk_knobs_e2e`, `mixer_desk` 38, `mixer39_e2e` 4,
    `appearance_look` 5, `appearance_settings_e2e`, `themes_e2e` 4, `theme_turns_everywhere`;
  - the budgets: `frame_budget` 19, `slate_budget`, `night_budget`, `views_budget`;
  - the units: `inst_analog` 9, `inst_sampler` 16, `r41_whole` 4, `fx_fluctus` 7,
    `fx_tonsor` 8, `fx_tremor` 7, `fx_saturator` 9.
- Not run here: the whole workspace suite and the Linux check (`tools/wsl/check.sh`). Both
  are the integrator's.

## Verified only in emulation

Every picture here is the CPU renderer's. On a real screen, still to see: Tympanum's stage the
moment its window opens (the shots now build the scene before drawing; the app draws its
well for the frames the scene's worker takes); the mixer's *Crisp* knobs and their line at
the owner's own scale and monitor; the Tabula gestures with a real mouse (the e2e drives egui's events).

## Not done this round (said plainly)

- **Small SemiBold at 125 % (item 4)** — the reviewers read «Armonia», «Medlos» where the
  «í»'s dot closes on its stem. The experiment `examples/font_hinting.rs` sets the words in
  Title, Label, Section and Micro under every hinting the rasteriser offers (off, smooth
  normal — egui's —, smooth light, linear metrics off, mono) at 125 %. None of them opens the
  accent at the small SemiBold sizes. The cure is the type's (a Medium weight, or a point more
  for the small bold roles), and it would change every view's lettering. It is left for the
  owner of the type (`looks`) and not taken here.
- **Figures that contradict their controls** (the family reviews): Chorda's, Arcus's, Fides's
  and Tympanum's knobs print «0 %» and «100 %» at one pointer position (a factor or a
  bipolar value shown as a plain percentage); Concentus's greyed knobs keep values its
  *Classic* model does not use; Vetus's Nyquist mark lags its Rate; Rota's microphones sit on
  the 30 cm ring at 60 cm. Each is a unit's own model of its value, not a display rule.
- **Layout (item 7)**: the picker's category counts, the empty bands of one-row panels and
  the half-empty Macros panels — a layout rule for the owner (and the picker is `looks`').
- **Spanish still open**: *Sustain*'s four Spanish words and *Sostén* also meaning Hold in Pulsus, Unda's and
  Pulsus's capitals short forms where the whole word fits. (Note names became a setting, C D E…
  or Do Re Mi…, by the owner's answer — `looks`' this round.)

## Left (owner only)

- **Item 8**, the blind rematch against FL: the FL pictures given are manual and marketing
  images; it needs the owner's own FL captures at a known scale.
