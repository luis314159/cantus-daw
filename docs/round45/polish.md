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

As the first session left it: every item below was closed in the second half (the section
after this one).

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

## The second half (the second and third `polish` sessions, 2026-12-06)

The first session handed back at sweep 2 (`5fa702b21`). The second worked the checker's
findings down with six helpers, one family of units each, and closed the round's gaps; it
handed back at `7f6e8bc23`, clean but not yet verified. The third verified it, ran sweep 4,
fixed its residual, extended the font rule to Medium and settled Unda's and Pulsus's short
forms, and ran sweep 5.

### Commits

| Commit | Session | What |
|---|---|---|
| `45604d035` | 2nd (helper) | Fractus, Lenis, Cedo, Vinculum, Arca, Organum, Comparatio, Loquax, Fragor, Tonsor, Discrimen, Tonus, Purus, Pulsus: contrast and crossed words cured in their painters |
| `32d2d394f` | 2nd (helper) | Aula, Lapsus, Cribrum, Impetus, the limiter, the gate, Culmen, Nitor, Comprimo, Multiplex, Calor, Libra, Tabula: idle keys and resting controls on what they sit on |
| `e8dc1e88e` | 2nd (helper) | The modulation family, Fervor, Latitudo, Spatium, Caelum, Unda, Modulus, Saltator: inks derived from what they sit on |
| `219140504` | 2nd (helper) | Comprimo, Multiplex, Nitor, Cribrum, second pass |
| `fb7736ae3` | 2nd (helper) | Arca, Cedo, Purus: the hammered material's dimples softened (0.20 → 0.16; six gallery goldens re-blessed, 7.8–8.2 % of pixels, worst 9 levels) |
| `219c55fee` | 2nd (helper) | Latitudo's band tags on a solid plate, display words on translucent plates with a margin (`PLATE_WORD`), Unda's Play view |
| `2fb7c3bf3` | 2nd (helper) | Concentus's tests: an unused import (clippy) |
| `a614455e3` | 2nd (helper) | Fifteen effects' empty bands shared (ADR 0175 rule 3) |
| `dc769be2e` | 2nd (helper) | The instruments' Macros card as wide as its macros (`shell::fit_macros`); the before/after sheets `bandas-efectos.png`, `bandas-instrumentos.png` |
| `0b81167df` | 2nd | The round's gaps: figures that tell their pointer (bipolar ±, factors ×), small SemiBold steps to a weight whose accents stand clear, one disabled ink, lamps and segmented words held as painted, the picker's one number rule, *Sostenido* and *Retención*, ADR 0175 §6 |
| `7f6e8bc23` | 2nd | Sweep 3's residual: a lit lamp's word on its lens band, action keys' words on their ramp, `Ink::word` at 4.6, the look's dim inks held in unit skins, Tympanum's cell names into the gaps, Vetus's «AL TEMPO» whole, Rota's ring names at 60°, Exemplar's scrolled «Loop» exempted |
| `5b036626f` | 3rd | `7f6e8bc23` verified; sweep 4's residual (Chorda's model rows, Tympanum's articulation keys); segmented words on one baseline; the font rule for Medium and `design::strong_font`; Unda's and Pulsus's short forms, the glossary's *Short forms*; `kit_gallery` re-blessed |
| `9137400e6` | 3rd | Sweep 5's residual: the header gives up the preset well's spare width (down to what its name needs, measured), then the swap key's word, then the well's least; the channel's pitch-bend chip *PB* |
| (this commit) | 3rd | This section; the font sheets `fuentes-acentos.png`, `fuentes-titulos.png` |

### The sweeps

The same matrix every time: 56 units × Slate Lapis Calm (night) and Slate Lapis Paper (paper) ×
English and Spanish × 125 % and 100 % = 448 shots; words wholly in the unit's window; the
exemptions of `tools/shots/display_exempt.tsv` (two: Purus's printed rule, Exemplar's scrolled
«Loop»). A control drawn in the theme's one disabled ink because it does nothing now is
counted apart (rule 2's exemption).

| Sweep | Commit | Theme | Contrast | Crossed | Cut | Collision | Disabled (apart) |
|---|---|---|---:|---:|---:|---:|---:|
| 2 | `5fa702b21` | night | 621 | 113 | 4 | 0 | — |
| 2 | | paper | 791 | 104 | 4 | 0 | — |
| 3 | `0b81167df` | night | 32 | 4 | 4 | 0 | 160 |
| 3 | | paper | 18 | 4 | 4 | 0 | 160 |
| 4 | `7f6e8bc23` | night | 8 | 0 | 0 | 0 | 160 |
| 4 | | paper | 0 | 0 | 0 | 0 | 160 |
| 5 | `5b036626f` | night | 0 | 0 | 9 | 0 | 160 |
| 5 | | paper | 0 | 0 | 9 | 0 | 160 |
| **6** | `9137400e6` | night | **0** | **0** | **0** | **0** | 160 |
| **6** | | paper | **0** | **0** | **0** | **0** | 160 |

Sweep 3 is as judged that day (re-judged with `7f6e8bc23`'s «Loop» exemption it reads 2
crossed a theme). Sweep 3 → 4 is `7f6e8bc23`'s work. Sweep 4's eight were one cause in two painters: a list row
lit by a 6 % lift of the ink, with the dim ink held on the plain card only — Chorda's model
rows («The modelled grand · today's model», 4.17:1) and Tympanum's articulation keys («38»,
4.13:1). Both now hold their dim inks on the row's ground as painted.

Sweep 5 measured the third session's first commit (the Medium rule, the Spanish short forms).
Its 18 cut words were two causes. Sixteen were the new chip «INFL MPE», too long for a chip:
the channel's pitch bend is now *PB* (as its aftertouch is *AT*) and MPE's bend keeps *INFL*.
Two were Translatio's preset «Prede…» in Spanish at 100 %. With the titles in Regular, the
name and its context fitted at the header's first squeeze. That squeeze took the preset well
to its least (80 pt) while the swap key kept its word. The header now gives up the well's
*spare* width first, down to what its name needs (measured, `shell::preset_w`), then the swap
key's word, and only then the well's least. A test walks a Translatio-like header through
70 widths.

Sweep 6 measured `9137400e6`: no finding in either theme, language or zoom
(`docs/round45/polish/checker-sweep6.txt`; the command is in §2).

### Each item's state

- **Item 1, words crossed by curves and guides** — done: 0 crossed since sweep 4.
- **Item 2, contrast in the units' own painters** — done: 0 contrast findings in both themes since sweep 5.
- **Item 3, the mixer and Paper's small inks** — done in the first session; paper 0 since sweep 4.
- **Item 4, small SemiBold (the fused «í»)** — done: `design::role::legible` (second session,
  SemiBold) and, at the integrator's decision, Medium too (third session): measured with
  `examples/accent_gap.rs` and `tools/fonts/accent_gap.py` on the bundled files through egui's
  rasteriser — Barlow SemiBold fuses the «i» at 10.5–14, 16.5–18 and 19–19.5 px, Medium at
  10.5–14 px, Regular only under 9 px; Sofia's 600 and 500 at 11–12.5 px. Slate's section
  titles are Regular at 100 % and 125 %; its titles (13 pt) and controls (12 pt) are Regular at
  100 % and Medium at 125 %; the strong text style follows the window's density
  (`design::strong_font`). Checked on the pixels: «Piano» at 100 % keeps one clear row between
  the «i»'s dot and its stem; «Orígenes» at 125 % one clear row, at 100 % (11 px Regular) a
  row at 35 % of the stem's peak (clear by the measure's 45 %, close to the eye). Pictures:
  `docs/round45/polish/fuentes-acentos.png` (the words at 4×, night and paper, 100 % and
  125 %) and `fuentes-titulos.png` (the picker and the roll's bar at real size). Its size on
  the units' shots, sweep 4 against sweep 5 (night, 112 shots a zoom): at 100 % 0.62 % of the
  pixels changed (median; at most 1.22 %, Saltator in Spanish), at 125 % 0.22 % (the
  segmented baseline, the Spanish short forms, the row inks; no title changes weight there).
- **Item 5, Tympanum's stage** — done in the shots; the app's first frames are for a real
  screen (below).
- **Item 6, Spanish, one word per concept** — done: *Sostenido* (sustain, the pedal *Pedal de
  sostenido*), *Retención* (hold; Unda's, Exemplar's and the gate's *Mantenimiento* too),
  Unda's rate *Velocidad* (the glossary's word), Pulsus's shaper sustain *Sostenido* (was
  *Cola*), the chips *AT* (was *POST*, against the label *Aftertouch*) and *INFL MPE* (two chips
  said *INFL*). Unda's and Pulsus's short forms in both languages in their label's case and one
  per concept (*ENV→CRT* is *Env.→corte*, *TECLA* is *Seguimiento*, *BAJADA · T. BAJADA* is
  *Bajada · T. de bajada*, *BORDON* is *Bord.*, the choke group *Gr. corte* apart from the
  filter's *Corte*); `GLOSSARY.md` has the rows and a *Short forms* section, and the i18n test
  holds them.
- **Item 7, layout** — done by the second session: the picker's category counts (one number,
  in the left column), spare room shared in one-row panels, the Macros card as wide as its
  macros (`bandas-*.png`). Unda's «Deformación 1/2» whole where they fit.
- **The figures that contradicted their controls** (the family reviews) — done by the second
  session: a bipolar share carries its sign, a factor its ×; Concentus's model-fixed knobs in
  the disabled ink at the model's values; Vetus's Nyquist and band say Character aged them;
  Rota's microphones on their ring.
- **Item 8, the blind rematch against FL** — the owner's (below).

### Tests (the third session, Windows, `cantus-ui` only)

- `cargo test -p cantus-ui --lib`: at `7f6e8bc23` 697 passed, 2 ignored; at the end 700 passed, 2 ignored.
  New: `design::tests::a_medium_steps_to_regular_where_its_accents_close`,
  `shell::tests::a_preset_is_not_cut_while_the_swap_key_keeps_its_word`,
  `i18n::tests::unda_and_pulsus_short_forms_are_in_their_label_s_case_and_say_one_thing`; the
  glossary test refuses *mantenimiento*.
- `cargo clippy -p cantus-ui --all-targets -- -D warnings`: clean at `7f6e8bc23` and at the end.
- The golden-holding binaries, all green at the end: `kit_gallery` 6, `mixer_desk` 38,
  `desk_knobs_e2e` 1, `picker` 15, `owner_look_e2e` 7, `appearance_settings_e2e` 1,
  `appearance_look` 5, `themes_e2e` 4, `frame_budget` 19 (8 ignored), `theme_turns_everywhere` 1,
  `fx_frame` 5, `kit_parts` 10 (the header's `Preset` gained its measured width).
  (`looks_e2e` is the `looks` builder's and not on this branch.)
- **Goldens re-blessed on purpose**: `kit_gallery`, 36 sheets — segmented 3.2–4.1 % of pixels,
  worst 170–226 levels (every word of an underlined control 2 pt up, onto one baseline; at
  `7f6e8bc23` the chosen word alone sat higher); `led_button` 0.26–1.21 %, worst 27–50 (the one
  disabled ink); the skin switches 0.23–1.02 %, worst 22–48 (the disabled ink, the lamp's word
  on its lens band). No golden moved by the Medium rule: the gallery is set in Plex.
- No failure was intermittent; nothing quarantined.

### The residual (one reason per line)

- The checker: nothing (sweep 6, 448 shots).
- Exempt: Purus's cutting-mat numbers along its face's top (the material's print, not
  information).
- Exempt: Exemplar's «Loop» at the Edit view's scrolled edge under the pinned Macros band
  (scrolled content at a viewport edge, not a line through a word).
- Not measured: the other 27 themes (the checker ran the default pair); every ink cured here is
  derived from what it sits on, so it holds by construction, and `segmented`'s, `knob_slate`'s
  and the lamps' tests run every theme.
- Seen only on the CPU renderer: every picture here; the owner's own screen is the judge of the
  titles at 100 % in Regular.

## Left (owner only)

- **Item 8**, the blind rematch against FL: the FL pictures given are manual and marketing
  images; it needs the owner's own FL captures at a known scale.
- **The titles at 100 % in Regular** (the Medium rule): whether Slate's titles and controls
  still read as titles at 100 % on his screen (`fuentes-titulos.png`); the alternative is a
  point more for the Medium roles at 100 %, which would change every view's layout.
- **The short forms by eye**: Unda's and Pulsus's Spanish short forms (*Env.→corte*,
  *T. de bajada*, *Gr. corte*, *PB*) are measured to fit; whether they read well is his call.
