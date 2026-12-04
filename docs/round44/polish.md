# Round 44, polish (part 2) — the builder's report

Branch `r44/polish` (worktree `F:\projects\daw-r44\polish`), born at `31019b46b` (the private
master and `r43/integration`, beta.19's candidate; the integrator's word). The list is round
43's *Moved to round 44* (`docs/round43/polish.md`). Every picture is the CPU renderer's
(`examples/shoot_polish`, 1920 × 1080 at 125 %); nothing here has been seen on a real screen.

## How the owner chose

Each change was first a Python mock-up on a real 125 % capture (the scripts stay in the
session's scratchpad: they paint over a shot with the app's own fonts). A review page held
all of them, before and after, in Night, Paper and English, with a verdict and a comment per
proposal and a JSON of the answers; the owner returned it on 2026-12-03:

| Proposal | Verdict |
|---|---|
| 1. Units and whole labels (Multiband, Culmen, Latitudo) | approved; Multiband and Culmen with changes: no *rodilla*, *ratio* for *proporción* |
| 2. Tags off the curves (six units) | approved; Vetus "configurable, the proposed one by default" |
| 3. Empty cards (Aula, Nitor, Tremor) | approved |
| 4. Editors taller than the screen | choice **B**: the display gives up height, words and controls stay their size |
| 5. The Audio page's figures | approved |

And three answers by question: knee is **Transición**, lookahead stays **Anticipación**,
ratio is **Ratio**; release is **Liberación** (already in thirty places).

## 1. Every value with its unit, every label whole

- **The kit.** `controls::param_cell` (a cell of its own width and, under a group's caption,
  a shorter word: the help line keeps the full name), `controls::fit_width` (the width a
  cell needs for its whole label in the language shown), `controls::group_caption` and
  `caption_over` (small caps in the dim ink, a hairline each side, over a group of cells).
- **Multiband.** Above / Below / Response / Key over the cells; "Threshold, Ratio, Range"
  under Above and Below; each small cell as wide as its label; values `-34.0 dB`, `6.0 dB`
  (a knee has no sign), `4.5 kHz`. The band card grew one caption's height (14 pt).
- **Culmen.** The same groups on the band card; on the brickwall, Fast and Slow under
  Stereo link, Clipper and Lookahead whole; `Estéreo` whole in its segment (the column is
  156 pt). The window is 1240 wide (was 1180).
- **Latitudo.** The tone cards: Low and High over Corner and Gain, `110 Hz`, `+1.5 dB`,
  `8.0 kHz` in the face's mono; the widths Low / Mid / High; Low cross and High cross;
  Haas's Delay and Amount; the polarity switches `L ↔ R`, `Ø L`, `Ø R` (Ø is the sign every
  console prints for polarity). The window is 1100 wide (was 1000).
- **Spanish words.** `GLOSSARY.md` now holds ratio, release, lookahead and knee; the test
  `spanish_says_one_word_per_concept` refuses *rodilla*, *relajación*, *proporción* and a
  Spanish *lookahead*. About fifty strings changed with them (`kit.param.*`, Comprimo,
  Vinculum, Tabula, Tonsor, the saturator's shapes, Calor's envelope, the FM operators).

## 2. Tags off the curves

The rule: a **level** is read in its scale's gutter, a **frequency** on the axis row, a
**curve's name** in the display's legend; nothing sits on the data.

- **De-esser.** A 40-pt gutter at the right holds `0 dB` and the cut's floor; the band's
  edges are accent plates on the frequency axis (an axis mark they would meet steps
  aside); the last event's centre joins the CUT / RANGE legend.
- **Vetus.** The tape's band and the noise floor are named beside LO QUE SALE, each after a
  stroke of its own line; the floor's level is a plate on the level scale.
- **Comparatio.** ▲ More in your mix and ▼ More in the reference join the header's legend.
- **Multiband.** A band's live gain shows on the curve only while the band is touched (the
  band list under the display reads all four); mid and side are a legend in the gain pane's
  corner, drawn thick and thin as their curves are.
- **Caelum.** Each tube's figure sits in the dark of the tube, over the set decay's dotted
  line when they would meet.
- **Anulus.** The input is named on the frequency axis, where its 1k mark was.

**Configurable** (the owner's word for Vetus, held for all six so the setting means one
thing): Settings ▸ Appearance ▸ *Tags on the units' displays* — *Clear of the curves*
(default) or *On the curves*, `LookSettings::display_tags`. The old placement is kept as it
was behind it.

## 3. No empty cards

The rule: a card is as big as what it holds; in a column beside the display, the last card
shows something that grows with the room — a list, a meter — never bare ground.

- **Aula.** Cantus's fifteen responses as a list, each with its decay (the middle band's
  RT60 from `aula_gen::FACTORY`); the one playing in a well framed in the unit's gold (its
  name held at 4.5:1 on the well in every theme). Where the card is too short for the list,
  the field and its popup list come back.
- **Nitor.** 1320 × 690 (was 1240 × 820): its three cards in one row.
- **Tremor.** `modfx::mode_strip`: the modes as keys across the top, what the chosen one
  does after them; the display the whole width.
- **Concentus.** The mono check's card ends in the correlation's last six seconds, a
  fixed ring of 120 points (no allocation in a frame).
- **Discrimen.** *The parts now* ends in the transient's and the body's levels, two meters
  that grow with the card.
- **Loquax.** Its right column's empty foot is gone with rule B (§4).

## 4. Editors taller than the screen — rule B

`fx::give_height`: an editor taller than the workspace keeps the scale chosen for it; the
window gives up height — the display, laid out from what is left, shrinks; the cards do
not — down to 70 % of its design (`MIN_HEIGHT_SHARE`). Only past that, or when it is too
wide too, does `Shell::fit_within` draw it smaller as before. A window that gave height sits
wholly inside the workspace. Purus's and Comparatio's consoles had floors that would not
give (520 and 640 pt): now 440 and 560.

At 1920 × 1080 and 125 %: Loquax, Purus, Caelum, Comparatio, Tabula, Vetus, Saltus, Cribrum
and Fragor all open with their words at full size and every card whole.

## 5. The Audio page's figures

- The buffer: `256 samples · 5.3 ms per buffer`.
- The scale: `Round trip now: 10.7 ms` when the device reports it, `With this buffer ≈ 10.7 ms
  round trip` when it is an estimate of a buffer not running yet (the FL comparison: two
  "round trip" figures on one page read as a contradiction).
- The chip (top bar, the dialog's foot): `ASIO4ALL v2 · ASIO · 48 kHz · buffer 256 · round
  trip 6.9 ms`.
- The status line's figure was never the round trip: it is the plug-ins' delay
  compensation, and now says so (`plug-in delay 13.8 ms`). The mock-up had called it the
  measured round trip; the code corrected it.
- One device name: a device left to the system says which one runs (`System default
  (ASIO4ALL v2)`); the pictures' settings demo uses the same interface as the top bar.

## 6. What the comparison with FL found (`ec1428a94`, `aa6918867`)

An agent compared the round's pictures with the FL Studio 2026.2 study (private, outside
the repository). Its verdict: the editors are at FL 2025-26's level; Cantus loses on the
system's discipline, not on drawing. Fixed:

- Two regressions of rule B: Comparatio's difference lane had collapsed to ~10 px with its
  scale overprinted (a 40-pt floor, the tonal labels thinned when short, a geometry test);
  Purus's room rings crossed the words "set by hand" (scaled to their place).
- Comparatio's missing-file warning, 2.62:1 on its wood: held at 4.5:1 on every console.
- The top bar's summary ("9 tracks · 16 bars") was cached without the language: a real bug,
  the line stayed English after switching to Spanish until the song changed. Keyed by the
  locale, with a test.
- A display look's dim words (titles, axes) were held at 3:1: now 4.5:1 on its ground, its
  lit top and the light the look lays over them (a phosphor's glow). Measured in the shots:
  Caelum 3.18 → 5.05, Multiplex 3.40 → 5.12, Culmen 4.26 → 5.11, Loquax 4.39 → 5.08.
- The seven units whose values are set in the mono face painted number and unit in one ink:
  every face now dims the unit (`unit_ink_on`, 4.5:1 on what the value sits on).
- A choice that reads in greyscale: in a dark look the chosen segment and a lit key stand
  2:1 (`segmented::ON_STEP`) off their neighbours (Latitudo's pill 1.86 → 2.03); tests over
  every face, colourway and shipped theme. The Slate segmented goldens re-blessed after the
  row-by-row look (only that part moved; worst channel 15).
- A row with a larger knob (Latitudo's Width, Sibilus's Threshold) set its name 13 px above
  and its value 12 px below its neighbours: `controls::RowOf` lays the smaller cells as tall,
  names on one line and values on another (geometry test at 100/125/200 %).

Group B (look changes, mocked up on real pictures; the owner, having seen group A, left
the choice to me):

- **The knob under the hand** (`knob::under_hand`): hovered or held, it is drawn 8 % larger
  (the layout does not move) with its pointer in the section's accent, 3:1 on its body; a
  unit's shaped knob keeps its printed scale in its ink. At rest the style is the one it
  was given, to the bit (test). The kit gallery's knob and cell rows re-blessed after the
  row-by-row look (only the hover and active columns moved).
- **A magnet at the default** (`knob::drag_to`, both knob widgets): a drag passing the
  default rests there within ±1.5 % of the travel; the gesture's raw position is kept for
  the drag, so the knob follows the hand out of it. Alt drags straight through (on a
  modulated parameter Alt is the depth drag, which moves no value); Shift stays fine.
- **Settings' labels at the right of their column**, beside their control (FL's form), with
  6 pt of air; the section headings stay at the left.
- **Not taken: the wider plane ladder for Night.** Applied, it broke eleven tests of the
  theme the owner approved on 2026-11-30 (Slate Lapis Calm: the deep lifted out of the
  black, every plane that carries text at Lapis Night's luminance): danger on the panel,
  the automated and modulated values, the knob's edge and the menu shortcuts fell below
  their floors. Opening the ladder means re-deriving the theme's inks, against a decision
  three days old: left as it is, with the two ladders' tokens kept for a blind judgement
  (`--tok`, in the private study folder).

## 7. The second visual review (task 6), round 1

Three independent reviewers read 288 new captures: every view and every unit, Night and
Paper, English and Spanish, at 125 %. Their reports are private (outside the repository,
with the FL study): `review2-vistas.md` (66 findings: 25 fix, 32 polish, 9 idea),
`review2-efectos.md` (100: 30 fix, 59 polish, 11 idea) and `review2-instrumentos.md`
(91: 25 fix, 62 polish, 4 idea). Each finding was checked on its picture before acting.

Fixed (`a17782861`, `f57c781b6`):

- Contrast: dialog section titles and the About page's lapis words on the raised sheet;
  the mixer's default destination, an empty strip's number and the destination tag; a
  unit's value unit on every plane of its face; an unlit lamp's word on its cap;
  Comparatio's warning on every tone of its plate; a value bar's track at 3:1 (it was
  1:1 in Night: a lone dot).
- Cut or crossed: the mixer's long destinations ("→ Bus de bat…") and its send tag; the
  browser preview's numbers; a value bar's figures under its own edge; the inspector EQ's
  bands, each laid out its own way, now alike, with the gain's unit.
- A control that contradicted its figure: Chorda's pedal bars.
- Spanish: Esquina → Corte, Hold → Retención, Punch → Pegada, Ducking → Atenuación,
  Mastering → Masterización, Anticipo → Anticipación, the limiters' links spelled out,
  Discrimen's latency.
- A long settings page shows its scroll handle at rest.

Checked and not defects: «Presets» is the glossary's Spanish word; «Groove» and «Shelf»
are kept as studio words (as «Ratio»); Aequalis's slope pill says "24 dB" by ADR 0109 (its
label says slope); the mixer's 11 12 13 · 17 · 14 15 16 is FL's docking of returns at the
right; Tympanum's empty stage in one picture was the shot taken before its kit had drawn
(the next shot of the same state shows it).

Still open from round 1 (for round 2 of the review, then a reviewer pass until nothing new):

- **Small bold text at 125 %:** the «i»'s dot and an accent close onto their stem in
  SemiBold 11 ("Equallzer", «Minima», «Melodia», «Orígenes»). Fixed in the inspector by
  setting its titles in Medium; the cure everywhere is in how the face is rasterised at
  that size, not in the words.
- **The position's legend** ("bar · beat") sits under the clock's time, not under the
  position it names: a top-bar layout change, to mock up.
- **Contrast in units' own painters:** Tonsor's clip readouts (3.1:1), Cribrum's chosen
  modulation card (1.9:1), Saltus's lit key (2.35:1), Spatium's outputs in Paper (1.8:1),
  Aequalis's tooltip head in Paper (1.66:1), and a dozen at 3.5–4.46:1 (Lapsus, Fractus,
  Caelum's tank scale, Nitor's dial, Gate's and the limiter's tags, Unda's and Calor's
  axes on their fills, Gravis's hint, Exemplar's seam in Paper).
- **Words crossed by a curve or a guide:** scale labels in Porta, Aequalis, Spatium,
  Comprimo's key EQ, Phasis and Translatio; Vinculum's threshold readout; Exemplar's
  zone border through "Pluck C6".
- **Paper's small inks:** the track headers' subtitles (3.9:1), the piano roll's chord key
  (3.88:1), the rack's unlit pads (1.2:1), the mixer's master scale, header numbers and
  "1 soloed" chip, search placeholders, the picker's vendor tags.
- **Spanish still:** L/R against I/D in meters; "1K/10K" axes; "1/8D" for a dotted note;
  Exemplar's abbreviated zone grid; Pulsus's "VEL T" and English words; Fides's two
  «PRES»; Vetus's «SINCRO» cut; Translatio's long title squeezing «Cambiar» off the
  header; our own starter pack's folder names.
- **Layout:** the picker's category counts (a unit counted in each of its categories at
  the left, once under its first in the grid); half-empty Macros panels in the
  instruments; empty bands in about twenty effects' one-row panels.

## 8. The owner's notes on beta.19 (`e78192141`) and the review's round 2

The owner, looking at beta.19 between rounds of the review:

- **The arrangement's tools** were "muy feo": now line icons of one stroke, the chosen one
  in the accent on a tint of it (his choice of three mock-ups, FL's tool bar); the scissors,
  the eraser, the magnifier and the pencil then given an object's detail ("les falta
  detalle" → "mucho mejor"). **The transport** polished the same way at his word. Both sets
  come from `tools/icons/tools44.py` and `transport44.py`.
- **The violets together**: Violet Night (Violet Paper's night) and Ultraviolet Paper
  (Ultraviolet's day), each family one tile. The theme generator no longer reproduces the
  committed themes (their `disabled` inks were tuned by hand after it): the two were
  appended without regenerating the others.
- **I/D in all the Spanish** for a stereo side (`i18n::side_left/right`, GLOSSARY), the
  typed pan reading either pair; a dotted note "1/8P".
- **The clock's legend** moved on top, beside the position it names; the time below on the
  position's baseline. **The rack's unlit steps** on Paper keep their relief with an edge
  at 1.8:1 (they read 1.2:1).
- **The top bar's numbers after FL's LCD** ("checa cómo los pone FL"; then "los 3,
  configurable, máxima calidad y detalle"): the position in a sunken glass (`kit::lcd::glass`:
  the well's edge, a light from above, a shadow inside its top edge), its legend «bar · beat
  · tick» a superscript inside over the ticks, the time beside with «min:sec»; the tempo in
  the same glass. Three faces on Settings ▸ Appearance (`ClockFace`): **Gold** (the
  readout's gold, the default), **Fine** (the clock's thin face in the light ink, as FL's)
  and **Segments** (`kit::lcd::paint`: seven-segment digits drawn as vectors, the unlit
  segments ghosts, a faint glow in a dark theme); `shoot_polish --clock=`.

Round 2 of the review (`review3-*.md`, private) on new captures: the views' fixes held
(dialog titles, About, Master, the cut destination, the preview line); three were found
worse and are fixed (`b2ae568c7` and after): the volume's unit on its fill, Pulsus's pitch
fall named like two other knobs, Caelum's two pairs both called «Corte». It also measured
contrast on a glyph's body, not its brightest pixel: several 3.9–4.4:1 readings of round
1 are the anti-aliasing of thin text whose ink is set at 4.5:1.

**Still open after round 2** — most of it inside units' own display painters, which round 1
did not reach (twelve effect editors and five instruments render exactly as before):

- scale labels drawn on curves (Porta, Aequalis, Spatium, Comprimo's key EQ, Phasis,
  Translatio) and Vinculum's guides through its readout;
- unlit lamp words at 3.65–4.0:1 (Culmen, Libra, Aula, Lapsus), Nitor's dial labels 4.0:1,
  Calor's graph labels 3.75:1, Exemplar's seam on Paper 2.3:1 and its zone border through
  «Pluck C6»;
- the mixer's strips past the "+" (17–35) at 1.66:1; Paper's "1 soloed" chip 2.78:1, search
  placeholders 3.7:1, the picker's vendor tags 3.3:1 and a cut vendor name;
- small SemiBold at 125 %: the «i»'s dot and accents close onto their stems (fixed in the
  inspector by Medium; the rest wants the face rasterised differently at that size);
- Tympanum's stage blank in the English shots in both themes (the Spanish shots, taken
  after, show the kit): a first-frame warm-up of the scene to look at in the app;
- Spanish: Exemplar's abbreviated zone grid, Calor's quality factors, Lamina's «El del
  motor», «crates»/«targets» in About, «Rack de canales», «Decaimiento»/«Caída» for one
  concept, «Ritmo»/«Velocidad» for rate, «SIDE CHAIN»/«Sidechain», «2x»/«2×»; our starter
  pack's folder names;
- the picker's category counts (left: in each category; grid: under the first), Translatio's
  long Spanish title squeezing «Cambiar» off the header, Arca's knob ticks touching their
  labels.

## Tests

- `fx_multiband`: the painted words are now the whole labels, the captions and a unit.
- The library (679 with this round's new tests), the 29 `fx_*` binaries, the kit gallery,
  the skins', themes', Vetus's and the audio settings' binaries, the units' binaries and the settings, status and top-bar binaries:
  green after each part (see the commits).

## Moved to round 45 (the owner, 2026-12-03: "cierra la ronda y pasa los pendientes a la 45")

The review did not converge in this round: what is left lives inside the units' own display
painters, unit by unit, and wants a front of its own — each unit's display redrawn against
the same rules, then a review per family. The list (with pictures and coordinates in the
private reports `review2-*.md` and `review3-*.md`, beside the FL study):

1. **Words crossed by curves and guides** — scale labels on curves in Porta, Aequalis,
   Spatium, Comprimo's key EQ, Phasis and Translatio; Vinculum's threshold guides through
   its readout; Exemplar's zone border through «Pluck C6»; Arca's knob ticks on their labels.
2. **Contrast in units' own painters** — unlit lamp words at 3.65–4.0:1 (Culmen, Libra,
   Aula, Lapsus: the kit's lamp holds 4.5:1, these paint their own); Nitor's dial labels
   4.0:1; Calor's graph labels 3.75:1; Gravis's hint and readout ~4.2:1; Exemplar's seam on
   Paper 2.3:1; Unda's axis on its fill; Terminus's and Spatium's tables and scales.
3. **The mixer and Paper's small inks** — strips past the "+" (17–35) at 1.66:1; Paper's
   "1 soloed" chip 2.78:1, search placeholders ~3.7:1, the picker's vendor tags ~3.3:1 and
   a cut vendor name; the piano roll's playhead over the ruler's «7».
4. **Small SemiBold at 125 %** — the «i»'s dot and accents close onto their stems
   («Equallzer», «Plano roll», «Orígenes», «Fase mínima», «Armonía»); the inspector's titles
   moved to Medium; the cure is how the face is rasterised at that size.
5. **Tympanum's stage** blank in the first shot of each theme (the next shows the kit): a
   first-frame warm-up to check in the app.
6. **Spanish, one word per concept** — Exemplar's abbreviated zone grid, Calor's quality
   factors, Lamina's «El del motor», «crates»/«targets» in About, «Rack de canales»,
   «Decaimiento»/«Caída», «Ritmo»/«Velocidad», «SIDE CHAIN»/«Sidechain», «2x»/«2×», Comprimo's
   «liberación como está», Purus's «Seguida», Porta's «Kick»; our starter pack's folder names;
   the inspector's Spanish strip view was never shot (the shots show the clip inspector).
7. **Layout** — the picker's category counts (a unit counted in each of its categories at
   the left, once under its first in the grid: one rule to choose); Translatio's long
   Spanish title squeezing «Cambiar» off the header; empty bands in about twenty effects'
   one-row panels and the instruments' half-empty Macros panels; the Audio page's demo
   facts (the shot's page estimates 10.7 ms while its footer shows a live 6.9 ms).
8. **Task 7**, the blind rematch against FL: it waits for the owner's own FL captures.
9. **scene_vector's fixed 2 s gates** (`the_kit_builds_within_its_budget`, `a_lid_drag_rebuilds_within_its_budget`):
   in WSL debug the kit picture took 2.30 s at afe57c51a, quiet machine, no scene code changed
   in this branch; `pack_missing`'s 8 ms frame failed only under load. Both break RELEASING L3:
   make them ratios against a reference timed beside them.
