# The docked mixer's spare width: three answers

**Status:** option A approved by the owner on 2026-12-24 and built (ADR 0199); B dropped; C left
for later. · 2026-12-24, updated 2026-12-25 · **Boards:** `mezclador-espacio-*.png` · **Script:** `tools/design/r51window/mixer_fill51.py`

Under the arrangement the mixer opens in Compact, 32 pt a strip, with its empty strips folded
(ADR 0198). Nine tracks use about 400 of 1 630 pt and the rest is blank. Filling the blank with
empty strips is what ADR 0198 removed, so none of these answers does that.

## What the pictures are

The window round the mixer is the app's own shot (`built/integrated-window-playing-*-100-es.png`)
with the track counts written over it. The mixer is drawn with `mixer51.py`'s approved parts: the
slot, the meters, the knob, the plates, the wells, the Wide strip whole. The song is the shot's
nine tracks, with inserts, two returns (Sala, Eco) and levels added so there is something to show.
The inspector's Inserts, EQ and Sends are drawn folded so they agree with the strip.

| Picture | What it shows |
|---|---|
| `mezclador-espacio-comparacion.png` | Today, and A, B, C side by side with 4, 9, 24 and 60 tracks |
| `mezclador-espacio-A-9-calm / -night / -paper.png` | A, the picture's song |
| `mezclador-espacio-A-4-*`, `A-24-*`, `A-60-*` (three looks) | A at the other sizes |
| `mezclador-espacio-A-12-calm.png` | A in its roomy Wide step |
| `mezclador-espacio-A-anchos.png` | A's six widths at 1:1, the counts, when it changes |
| `mezclador-espacio-B-{4,9,24,60}.png` | B |
| `mezclador-espacio-C-{4,9,24,60}.png` | C |

## Recommendation: A

| | What it does | Score | What holds it back |
|---|---|---|---|
| **A** «Ancho automático» | Every strip widens in steps and shows its inserts, EQ and sends | **9** | From 9 to 10 tracks the strip changes shape (the inserts go from beside the fader to above it, the fader gets shorter); opening the browser can move it a step; up to a quarter stays blank just after a step |
| **B** «El canal al lado» | Compact strips; the chosen channel's inserts, EQ and sends beside them | **7** | It repeats the inspector, which is open in this same window; it shows one channel, so no comparison across the desk; with 4 or 9 tracks a gap stays between the strips and the card |
| **C** «El mezclador ocupa lo justo» | The mixer hugs its strips, the piano roll takes the rest | **7.5** | The mixer itself shows nothing more; its title row loses the three width keys to a menu; the piano roll is cramped from 24 tracks; the dock's border moves with every track |

A answers the complaint where it is: the space goes to the mixer, it shows every channel's
effects and sends at once, and it needs no new panel. C is a good *window layout* and does not
exclude A; it could be offered later among the layouts.

What the others do (from `research/ui/`): FL keeps fixed layouts and gives the chosen track a
panel at the right; Live lets every strip be dragged from 18 to 250 px, a dB scale appearing when
wide; Studio One has Narrow and Normal, expands one strip on a double click, and its v8 Channel
Overview lays the chosen channel out in cards along the bottom. None of the notes describes a
desk that picks its width from the number of tracks. B is FL's and Studio One's answer; Cantus
already has a small one, the inserts panel (`DeskPrefs::inserts`), off by default.

## A · the exact rule

Six fixed widths, two for each of the three layouts that already have a button:

| Step | Layout | Master + gap | What shows |
|---|---|---|---|
| 168 | Large | 150 | beside the fader: inserts with their kind, the EQ curve, up to four sends with bar and dB |
| 124 | Large | 150 | the same, without the kinds |
| 90 | Wide | 99 | round 51's Wide rows, unit names in full, a send's value; *polarity and swap at the knob's sides* |
| 62 | Wide | 99 | round 51's Wide, unchanged |
| 46 | Compact | 60 | Compact's rows, the name across, knob Ø24 |
| 32 | Compact | 60 | Compact as built, unchanged |

    needs(step) = master + strips × step + 40 + used returns × step + empty dock places × 32

**Auto takes the widest step whose `needs` is at most the desk's width.** If not even 32 fits,
it stays at 32 and scrolls, as today. `strips` counts what the middle shows: a folded group is
one, and group gaps are added. An empty strip is always 32, also when it shows. 40 is the column with «+N» and the add key. If the inserts panel is
open, its width comes off the desk's.

How many tracks each step holds, with two returns and one empty dock place, in a 1920 window:

| Desk | 168 | 124 | 90 | 62 | 46 | 32 |
|---|---|---|---|---|---|---|
| Inspector open (1 622 pt) | 6 | 9 | 14 | 21 | 30 | 44 |
| Inspector closed (1 906) | 8 | 11 | 17 | 25 | 36 | 53 |
| Inspector and browser (1 322) | 4 | 6 | 10 | 16 | 23 | 35 |

With the inspector open the blank share is 24 % at 4 tracks, 2 % at 9, 18 % at 24 and none at 60. From
4 tracks up it never passes 27 % (31 tracks). With 1–3 tracks 35 to 55 % stays empty: a
168-pt strip is the limit, because a wider one would only stretch what it shows.

**Fixed steps, not a continuous width.** A continuous width would leave no blank, but every
added track would move every fader. With steps, a song growing to 44 tracks moves five times.

**The rule keeps no history.** The same song in the same window always gives the same desk, so
undo puts the strips back exactly where they were.

### Large, docked, is a new arrangement of its rows

Large today stacks everything and needs about 601 pt of height with the cables on (added up from
`mixer_layout.rs`, not run). The docked desk has 514, so by the drop order Large would lose the EQ
and the polarity and fold its inserts: at this height it shows *less* than Wide, which keeps every
row from 449. So docked, Large puts the inserts, the EQ and the sends **beside** the fader: width
is what a docked desk has. *(Built so at any height, not only where the stacked Large does not fit:
changing over by height would jump while the panel's edge is dragged.)* The fader is 266 pt long against
Wide's 148, and the layout holds down to about 300 pt. A tall mixer on its own keeps today's Large.

### When it may change, and when it must not

It may change:
- when the song or the mixer opens;
- when a track is added, removed, folded or unfolded;
- when the inspector or the browser opens or closes;
- when the window's or a panel's edge is **released**, never while it is dragged.

It must not:
- **while the pointer is over the mixer, or a button, a value or a name is held or being
  edited: it waits until the pointer leaves.** Adding a track with the mixer's own «+» therefore
  adds a strip at the same width, scrolling if it must, and the desk settles once the hand has gone;
- for a selection, playback, recording, automation, or a level or effect that changes.

The change is one short move (about 160 ms, none with reduced motion: Windows' *Animation effects*)
and keeps the chosen strip in view. While the hand stays, a strip that begins to be used keeps its
32-pt place, its inserts as lamps.

**The panel's height never changes the width.** More height goes to the fader; less drops rows in
the order they drop today.

### With Compacto / Ancho / Grande

A fourth key, **Auto**, stands before the three. While Auto is lit, a thin line under one of the
three says which layout is in use. Pressing Compacto, Ancho or Grande turns Auto off and fixes 32,
62 or 124 for that window layout, whatever is added or opened, until Auto is pressed again.
Ctrl+wheel steps the width and counts as a choice. Auto applies to the docked desk only; the mixer
on its own keeps its width.

Auto would be the docked default. A saved «Compacto» cannot be told from the old default, the same
limit ADR 0198 names: such a user would see Auto once and Compacto stays after one press.

### The dock, «+N», the add key and the cables

- **Right dock:** pinned at the right edge as now. Used returns take the strips' width, so their
  rows line up. An empty place is always 32 pt.
- **«+N» and the add key** share one 40-pt column after the last strip: «+N» on the head's line,
  the 28-pt key under it. They were two columns. When the desk scrolls, the column follows the last
  strip and the «16 ›» pill takes its place.
- **If the user chose *Show* for the empty strips,** each shows as a 32-pt place, whatever the
  step. *(The proposal counted them as whole strips: sixteen empty ones would have pushed a
  nine-track song from Large to Compact.)*
- **Cables** hang from the sockets at the foot in every step, under the blank to the dock. Large
  keeps its sockets under the fader, so a cable leaves from the same place in each strip.

## B · the rule

Strips keep the width chosen (Compact). The card stands against the dock, up to 960 pt wide; below
560 it closes (over 26 tracks with the inspector open) and its key, «Canal», goes dim.

- **Track added:** nothing moves until the strips reach the card; then its left edge gives way.
- **Inspector or browser:** the card narrows or closes.
- **Height:** the EQ takes it.
- **Width keys:** as today; Ancho and Grande leave the card less room.
- **Dock, «+N», add key:** as in A. The cables pass under the card.

It never moves a strip, which is its best quality.

## C · the rule

The mixer's width is its content's, at most 60 % of the area (980 pt here); past that it scrolls.
The piano roll or the rack takes the rest, about 640 pt at least.

- **Track added:** the border moves 32 pt, once the pointer is off the mixer.
- **Inspector or browser:** the piano roll gives the width.
- **Height:** shared by both.
- **Width keys:** a menu in the title row, since the row is too narrow for them. Ancho and Grande
  widen the mixer up to its limit.
- **Dock, «+N», add key:** the dock stands right after the add key, so the cables are short.

## The owner's answers (2026-12-24)

1. A: yes.
2. Auto for everyone: yes.
3. The browser may change the width: built as recommended; to be named to him, since the question
   he answered did not say it.

## What was built, and where it differs from the boards

ADR 0199 has the decisions and the tests. The corrections to this document are marked in italics
above; besides them:

- Compact's master with its gap is 60 pt, not 58. The table holds as it was.
- The boards draw an «M» on Large's master. The master has no mute: the row holds Ø and mono.
- At 90 the boards keep the polarity keys on a row of their own. Built, they stand at the knob's
  sides, where the plate was empty; the plate is 5 pt lower and the flat cap's overhang 7 less at
  each end. The EQ's line has up to 28 pt (was 12) at the docked Large's dB scale, the fader 25
  more, and a short desk keeps the keys. At 62 there is no room beside the knob; round 51's Wide is untouched.
- The boards light Hi-hat's M on its strip. What the song mutes is the *track* (the arrangement's
  M), not the strip, and the strip did not say it: its M is now outlined for its track's mute,
  filled for its own.
- A return says the chosen strip's send in one form on the whole desk, «→ −9 dB», with «envío»
  only where the longest level (−60 dB) fits beside it too, at the row's 11 pt.
- At 46 a short desk takes the name's line from the fader's least height (87 for 106 pt), so it
  scrolls no sooner than at 32.
- An empty place on a desk of docked Large strips is one column of its own (`Fit::of_place`): in
  Large's rows its insert key and the Route-here plate shared their points.

The built window, `built/mezclador-auto-<tracks>-<look>.png` (and `-12-calm-700`, a window 700 pt
high), scored against the boards at full size by the builder; the owner has not judged them:

| Tracks | Width | Calm | Night | Paper |
|---|---|---|---|---|
| 4 | 168 | 9.5 | 9.5 | 9.5 |
| 9 | 124 | 9.6 | 9.6 | 9.5 |
| 12 | 90 | 9.6 | 9.6 | 9.5 |
| 24 | 46 | 9.5 | 9.5 | 9.5 |
| 60 | 32 | 9.5 | 9.5 | 9.5 |

What keeps them from ten: with 4 tracks a quarter of the desk is blank past the widest strip, and
at 90 the fader has 148 pt of travel where 124 has 265 (its rows stand over it, not beside it).
