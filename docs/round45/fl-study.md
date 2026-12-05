# Round 45 — the owner's FL Studio screenshots, measured against Cantus (`fl-study`)

BACKLOG §6l.G item 44. Words only: the pictures stay outside the repository (`docs/BETA.md`).
The crops, the measuring scripts and the eight mock-ups are in
`F:\projects\cantus-work\fl-research\r45\` (`crops\`, `scripts\`, `mocks\`); every mock-up
puts Cantus today beside the proposal and FL's picture, and **waits for the owner's word
before anyone codes it** (memory `feedback-desk-restraint`). Each unit keeps its own skin
(`feedback-plugin-personality`); where two looks are both good, the proposal is a setting with
the owner's pick as the default (`feedback-configurable-looks`).

## 1. What was measured, and how far to trust it

- **The pictures** (`C:\Users\luis1\Downloads\fl_fotos\`): 24 files, **16 distinct** —
  `mixer_routing.png` is there three times and `mixer_routingicons.png` twice (same MD5).
  `diagram.svg` is not FL: it is a guitar tab of the carol *Campana sobre campana*, left out.
  The "six general views" (`fl_studio1–6.jpeg`) are a marketing carousel of FL's plug-ins
  (Harmor, Transporter, Emphasis, Kepler Exo, LuxeVerb, Transmitter); the "two others" are an
  overview of the whole window (`ImageLineFLStudio_01-….jpg`, reduced to 1000 px) and
  Soundgoodizer (`Screen-Shot-2019-08-06….webp`).
- **FL's scale is unknown** for most pictures (manual images, some annotated, some JPEG). So
  the items use **ratios and counts** (share of a column, saturation spread, clicks), and
  pixel sizes only inside one picture.
- **Cantus's side:** the review renders of 2026-12-03 (1920 × 1080 at 125 %, Night EN, the
  default Slate Lapis Calm), copied to `r45\cantus\`, and the window goldens of this tree
  (1280 × 720 at 100 %). Nothing newer covers the mixer, the picker and the units at 125 %.
- **Method:** pixel samples and WCAG ratios with `r45\scripts\sample.py` and `hsv.py`; equal
  perceived weight in OKLCH (`mocklib.py`); clicks counted from the code and the strings
  (`views/route_menu.rs`, `mixer_routehere.rs`, `inspector_mini.rs`, `controllers.rs`,
  `locales/areas/routing.en.txt`, `controllers.en.txt`).

## 2. The items

Priority: **P1** the owner asked or it breaks a written rule; **P2** a clear win at small cost;
**P3** an idea worth his look. "Mock" names the file in `r45\mocks\`.

### The mixer

**FL-1 — An input on every strip, one menu away** (`mixer_externalaudio.png`; §6l.F item 43;
P1; mock `m1-input-well.png`, reference `m1-input-well-fl-ref.png`).
- FL: the input menu sits at the top of every insert's panel, always visible: **2 clicks** (open,
  pick), on any insert, a track or not.
- Cantus: right-click ▸ *Recording* ▸ *Input* ▸ the input — **4 actions**, three menu levels,
  and only on a strip that already has a track. No strip shows its input.
- The mock: a 30-px row under each header (at 125 %): the arm dot left of a 54-px well
  (*In 1*, *In 5-6*, *—* on an instrument's strip, *+ In* on an empty strip), a 2-px input
  meter under it while armed, and the menu grouped as FL's: a band "*<driver> · stereo*" over
  the pairs, "*<driver> · mono*" over the channels, an input already taken shown dim with its
  strip, *(none)* and *Channels & routing…* at the foot. Strip 11 shows the result of a pick
  on an empty strip: an armed audio track named after its input.

**FL-2 — Record arm on the strip itself** (`mixer_externalaudio.png`, `mixer_routingicons.png`;
§6l.F item 43; P1; in mock m1). FL draws an arm ring (~10 px) on every strip, above the send
row: 1 click. Cantus arms a strip only from its menu (right-click ▸ *Recording* ▸ *Arm*,
3 actions) and only with a track on it.

**FL-3 — Pickup, latency and output beside the input** (`mixer_externalaudio.png`,
`mixer_routing.png`; §6l.F item 43; P2). FL's panel reads as one unit: *pickup* (record before
or after the insert's effects, the icon left of the input), delay compensation (the clock icon,
right of it) and the output menu at the panel's foot. Cantus has the output at each strip's
foot (*→ Drum bus*, *Master*: parity), the plug-in delay only in the status bar
(*plug-in delay 13.8 ms*), and no pickup choice. §6m item 48's recorder answers "pre or post"
by its slot; a track's own pickup is a separate decision (ADR 0025's freeze/render path in
mind) — a question for the owner below.

**FL-4 — Dry/wet on every insert row** (`effects_pluginbank.png`, `mixer_intro.png`; §6l; P2;
mock `m2-insert-mix.png`).
- FL: each slot row (33 px in its picture) carries ▸ menu, the name, a 26-px mix knob and the
  on LED: **1 drag** to change an effect's mix. A filled slot's row is darker than an empty one
  (1.52:1 between the two grounds; the name 6.78:1 against the empty *Slot 2* at 1.78:1).
- Cantus: the inspector's insert row is the same height (32 px at 125 %) and has the number,
  the name, its tag, the key and its level, the lamp — but the mix is behind ▸ in the mini
  view: **2 clicks and a drag**.
- The mock: a 20-px knob before the lamp; its arc only when the mix is not 100 % (the default
  stays silent, FL's own rule), and then the value beside it (*60 %*).

**FL-5 — Strip headers of equal weight** (`mixer_intro.png`; §6j; P2; mock
`m3-header-weight.png`).
- FL: the coloured number bands share **one saturation, 0.33–0.35, and one value, 0.69–0.77**,
  across all eleven hues sampled; only the hue changes. The band is 20 px; the name sits on the
  strip's own grey.
- Cantus: the whole 46-px header (37 px at 100 %) is coloured, and the unselected headers range
  **OKLCH L 0.367–0.471 and chroma 0.035–0.088** — Percussion's red (C 0.088) weighs 2.5 times
  Hats' ochre (C 0.035). Names hold 4.50–4.58:1, the selected header's dark name 4.51:1 (all
  pass).
- Two proposals: **A**, the same header with every colour at one OKLCH lightness and chroma (its
  hue kept, the selected one as today); **B**, FL's way: colour only on a 20-px number band, the
  name on the strip's ground. A is the smaller change; B is the calmer window.

**FL-6 — Where the selected strip goes, read along one row** (`mixer_routingicons.png`,
`mixer_sidechain.png`; §6l; P3; no mock).
- FL: with a strip selected, every other strip shows its relation in the same row: ▲ (not
  routed — **1 click** routes it), a knob with a lit ring (a send, turned in place), a dark knob
  (a sidechain), a green ▼ on the selected one; selecting a destination shows what feeds it.
- Cantus: the cables from the selected strip, *N routes* under it, the send rows with their
  small knobs on the source. Routing takes **2 clicks** (a port or the ▼ chip, then the strip)
  or 1 drag. Cantus is ahead on what it says (pre/post, loops refused with the reason, names);
  FL is ahead on the scan: one row, one click.
- Idea: in the click-to-route mode (`routing.arm.*`), draw FL's four states on every strip's
  jack row until the click.

**FL-7 — Sidechain the selection in one menu row** (`mixer_mixerrouting_menu.png`; §6l; P2).
FL's strip menu has *Track Routing ▸* with two banded groups — *Selected tracks to this track*
(route, route only, sidechain, sidechain only, *Create submix…*) and *This track to selected
tracks* (the same four). Cantus has *Route the selected strips here*, *Send the selected strips
here* and *Route the selected to a new bus*, but no row that keys the selection into this
strip (today an Alt-drag per strip: **n gestures against 3 clicks** for n strips) and none that
sends this strip to the selection.

### The units (§6h)

**FL-8 — Words out of the data** (`fruity_limiter.png`, `Maximus.png`; §6h; P1 — it is
round 44's "Moved to round 45" item 1 and ADR 0175's first rule; mock `m5-graph-margins.png`).
FL's two limiters put **no word on a trace**: Maximus's scales live in 12-px margins, its
lines carry no labels. Terminus's History has **15 on the trace**: five boxed per-bar
gain-reduction tags, *GAIN REDUCTION*, *CEILING −1.0 dBTP*, *TARGET −14.0 LUFS* and seven scale
chips over the right edge. The mock: the per-bar figures in a 24-px lane of their own above
the trace, the scale in a 64-px right margin, the ceiling's and the target's values in that
margin at the height of their lines, in their lines' colours.

**FL-9 — Knobs that fill their column, a colour per section** (`fruity_limiter.png`,
`Maximus.png`; §6h; P2; mock `m4-culmen-knobs.png`). Fruity Limiter's knobs are ~64 px in
~82-px columns (**78 %**), Maximus's ~64 in ~80; each section has its own arc colour (GAIN
violet, SAT red, COMP cyan, ENVELOPE grey, GATE khaki). Culmen's FULL row: ten knobs of
**28 px in 66-px columns (42 %)**, all with the same blue dots. The mock: 40-px knobs (61 %),
ABOVE in coral, BELOW in sea-green, RESPONSE in blue — colours from Culmen's own band family —
arcs only away from the default, labels and values as today. Culmen's dotted scale ring should
stay when this is built (the mock simplifies it). The same measure fits Comprimo's and
Multiplex's dense rows.

**FL-10 — The one knob is the hero** (Soundgoodizer `.webp`; §6h; P2; mock `m7-nitor-hero.png`).
Soundgoodizer's knob with its ring spans ~305 of a ~425-px face (**72 %**), the amount read
from a 32-segment ring. Nitor's *Amount* knob is **96 px in a 1630-px face (6 %)**, smaller than
the four zone labels around it; the zone arcs read first, and a ~150-px band under the dial
stays empty. The mock: the knob at 170 px with a 32-segment ring from Nitor's pink to its gold,
the value (*35 %*) and its name under it; the zones, ticks and words untouched.

**FL-11 — The picker shows each unit's face** (the overview `.jpg`, *Plugin database*; §6h and
§6j; P2; mock `m8-picker-faces.png`). FL lists each plug-in with a picture of its own face
(the earlier study's lesson 17). Cantus's *Add an effect* cards draw one glyph per category:
the six Dynamics cards share the same diagonal line on the same brown. The mock puts each
unit's real editor, from the review renders, under the same name band (a dark foot keeps the
big name at 4.5:1). Seen in passing: *Sibilus*, filed under Dynamics, is painted in EQ's teal
with a Dynamics glyph; Tonsor has no render in the set, so its card stays as today.

**FL-12 — Section labels that cost no row** (`fl_studio3.jpeg` Emphasis, `fl_studio6.jpeg`
Transmitter; §6h; P3; no mock). Emphasis notches each section's name into the panel's top-left
corner; Transmitter turns it 90° up the panel's left edge. Cantus's panels spend a ~30-px
title row each (*| FULL*, *| BANDS*): on a four-panel unit that is ~120 px at 125 %. Worth a
try on the units with empty bands (round 44's item 7).

**FL-13 — Every control in a cell, its value in a pill** (`fl_studio5.jpeg` LuxeVerb,
`fl_studio2.jpeg` Transporter; §6h; P3; no mock). LuxeVerb puts each control in its own raised
cell (~64 × 110 px) with the value in a pill above and the name in capitals below; Transporter
colours the value boxes by what they belong to (Loop A green, Loop B red). For the ~20 units
whose one-row panels leave empty bands, a grid of cells fills the panel evenly. Cantus's
grammar (name above, value with its unit below) stays: it is ahead of FL there.

### The window

**FL-14 — A calmer device title bar** (Soundgoodizer `.webp`, Emphasis, Transmitter; §6j; P3;
mock `m6-title-bar.png`). FL's wrapper title has **4 targets** (▸ menu, ⚙, minimise, close)
around *Name (Destination)*. Cantus's has **18**: ▸, the unit's logo, ‹ ★ preset ▾ ›, A, B,
undo, redo, power, ⋯, size, *Swap*, pin, minimise, maximise, close. The mock keeps 10 (the
name, the preset row, power, ⋯, minimise, close) and moves A/B, undo/redo, size, *Swap*, pin
and maximise into ⋯, showing them while the pointer is on the bar. A setting (*Title bar:
Full | Calm*), the default the owner's.

### Automation

**FL-15 — The mapping, seen where it is made** (`automation_linkmidi.png`; §6l; P3). Cantus
learns in fewer clicks (right-click ▸ *Learn MIDI controller* ▸ move: 2 clicks; FL's *Link to
controller…* adds *Accept*: 3). FL's one dialog shows port, channel and controller as three
LCD fields with *Auto detect*, the mode, the link to an internal controller, a **mapping
formula with a 64-px picture of its curve** and *Compiled ok*, a smoothing time and *Remove
conflicts*. Cantus has curve, range and takeover as columns of the Controllers pane; its look
was not in the shots (see §4).

**FL-16 — A modulator shows what it does, over time** (`peak_controller.png`; §6l; P2 once
judged). Peak Controller's face is one scope with the input's envelope (white), the controller's
output after *Tension* (orange) and the LFO (lime) on the same time axis, the live value
(*0.382*) in its corner. Cantus's *Follower* modulator lives in the inspector's Modulators
section, which no shot shows (see §4).

### Pictures with no item

- `mixer_routing.png` — the channel rack's mixer-track box on each row and *Channel Settings*'
  track box: Cantus's rack rows show their strip's number too (parity). Its insert panel's
  *External audio IN/OUT* is FL-1 and FL-3.
- `fl_studio1.jpeg` (Harmor) and `fl_studio4.jpeg` (Kepler Exo): FL's own personalities, dense
  and light; Cantus's skins already range as widely. Harmor's *info* box (the preset's author
  and notes inside the instrument) is a small idea for the instruments' frame.
- The overview's floating windows: Cantus docks by design (round 39's answers).

## 3. Where Cantus is already ahead (keep it)

- Every knob shows its value with its unit; FL's classic units show none (Fruity Limiter,
  Maximus, Peak Controller — the value only in the hint bar).
- Routing says what it does: pre/post, a loop refused with its reason, *heard twice*, names on
  every route; three cable looks.
- The strips name their inserts (*• EQ*, *• Comp ⚷*) and show a curve; FL's strips show neither.
- Terminus's and Culmen's loudness panels (integrated, short-term, range, true peak, per-bar
  history, *learn drive*) go well past Fruity Limiter and Maximus.
- MIDI learn takes one click fewer than FL's link.

## 4. What I could not judge — shots the integrator should take (1920 × 1080, 125 %, Night EN)

1. The inspector's **Modulators** section with a *Follower* (against `peak_controller.png`).
2. The **Controllers** pane with one mapping, its curve and takeover (against
   `automation_linkmidi.png`).
3. A strip's right-click menu open at **Recording ▸ Input** (to confirm the count and whether
   the inputs are grouped).
4. A strip's header menu with **five strips selected** (against `mixer_mixerrouting_menu.png`).
5. The mixer with the **Insert panel** on, and in **click-to-route** mode (a port armed).
6. **Culmen with a band chosen** (against Maximus's LOW/MID/HIGH/MASTER tabs).
7. The mixer in **Compact** at 125 % (FL's Compact pitch is 30 px in `mixer_intro.png`; Cantus's
   docked Compact is 40 px at 125 %, 32 at 100 % — close, not judged on a full window).

The blind rematch (round 44's item 8) still needs the owner's own FL captures of the same
views at a known scale: these pictures are manual and marketing images.

## 5. For the owner

The eight mock-ups, in order of value: m1 (input well), m5 (words off the trace), m2 (insert
mix), m3 (header weight, A or B), m8 (unit faces in the picker), m4 (Culmen's knobs), m7
(Nitor's knob), m6 (title bar). The questions are in the integrator's report and in BACKLOG
§6l.G item 44.
