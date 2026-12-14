# ADR 0186 — The calm arrangement: its headers, its clips and its grid

**Status:** accepted (round 48, `arrange`; the owner approved the board on 2026-12-10) ·
**Date:** 2026-12-10 · **Schema:** none (preferences of the app) · **Builds on:** ADR 0024 (the
kit), ADR 0027 (automation lanes), ADR 0037 (linked clips), ADR 0058 (comps), ADR 0061 and
0070 (warp, fades, gain envelopes), ADR 0111 (the themes), ADR 0177 §7 (Appearance's previews),
ADR 0184 (the desk's tokens and *Track colour*), ADR 0185 §7 (the narrow page)

> The specification: `docs/round48/design/desk/5v2-arrangement-{calm,night,paper}.png`,
> `desk-v2-ideas.md` (A1–A8, B1–B5) and `desk-tokens.md`. What was built, the board beside the
> app, every difference and where each control went: `docs/round48/arrange.md`.

## Context

The arrangement's headers were saturated slabs with a capsule of four buttons on each (seven
marks a header at rest; FL's has three), neighbouring hues read as one brown mass, notes as
dashes, the empty lanes' fence was busier than the clips, and a muted clip lost its colour
whether its track or itself was muted. The owner approved board 5 v2.

## Decision

### 1. Two dresses

`ArrangeLook::dress` (`settings.json`, `look.arrange`): **Calm**, the default, or **Classic**,
round 47's whole. One branch at the head of each painter (`head::rects`, `head::track`,
`head::folder`, the clip's chrome and content, the grid's inks) picks; the hit tests, the
drags, the tools and the commands are the view's own in both. `arrangement_look.rs` holds the
choices and their Settings rows, `arrangement_calm*.rs` the calm painters. Classic draws the
pixels it drew.

### 2. A header

Its ground is `Desk::face` at the user's *Track colour* — the mixer's preference, read in one
place — with a 3-pt edge in the track's colour; chosen, it lifts its own colour and takes a
1-pt outline in the highlight. Two lines: the name, and what the track plays («Fides · Sub»,
«Input 1 · mono», «Comp A»); the sample rate is the project's and goes. The preset is the one
this session set the instrument from: the project does not keep its name.

Four places, measured from the header's right edge (73, 54, 35 and 16 points), hold M, S,
record and automation. A lit one is a badge in its place, so it lights under the pointer that
clicked it and two never collide; the others are glyphs under the pointer. `Track buttons`:
*when on* (default), *on hover* (a lit one at rest is its coloured glyph), *always*. A state is
never hidden. Automation is lit where the track has any, its lanes shown or not.

What a header showed at rest and no longer does is under the pointer: the type's icon (the
instrument's chip, in the number's column), the monitor key and the takes' disclosure (shown
at rest where they say something). The folder's rows, the automation lanes' headers (a row of
the same height, the theme's automation edge) follow.

**Round 49 (the owner, 2026-12-13):** the type's icon stays at rest too. *Instrument icons*
(Settings ▸ Appearance) is *Always* by default; *On hover* is the paragraph above. Held by
`the_instrument_icon_stays_on_the_header` (`tests/arrange_look_e2e.rs`).

### 3. The level in a header

`Header meters`: 3 pt (default), off, 6 pt, at the right edge, in `meter.header`. Nothing at
rest. A track muted, or silenced by another's solo, shows none. A block over full scale while
the song plays leaves a 2-pt red mark until it is clicked: view state, never the project's.

### 4. A clip

Its body and its name's strip are `Desk::clip` of `Desk::hue` — the colour the mixer's band
wears, so a track has one colour everywhere; in a light theme, at the depth of the theme's own
hues (`Desk::deep`), where the approved clips are. A kit split over neighbouring tracks of one
colour steps its lanes' lightness. The name is as typed, 11 pt, kept on screen. **Muted** — the
clip, its track, or by another's solo — it keeps 30 % of its hue; only its own mute has the
speaker. Every clip names itself: round 37's rule that hid a name the clip above already said
is the classic dress's.

**What differs from its default is drawn, and only that:** fades as their curves, the gain in
the strip, the gain line where it is not flat, a warp's markers as ticks, a comp's seams as
bows. The handles come under the pointer. A comp's windows that meet say their name once, over
the run — «Voz · Comp A · 3 de 5 tomas» — and a click there opens the comps' menu. A linked
clip has a chain (Ctrl+click: every copy) and its copies are underlined while the pointer is
on one; a repeating clip, notches.

*Clip colour* (ADR 0177; a dark theme's) still works: 20, 40 or 55 % of the track's colour in
a calm body in place of the design's 30.

### 5. Notes

From six points a beat: a kit's hits are ticks that stand on their row's foot, as tall as they
are loud (one row a pitch in use); notes are 3-pt bars with round ends, the clip's own pitches
over its height — by rank where two notes a third apart would meet. Farther out, round 39's
contour and pulse. A clip of more than 2 000 notes draws them square.

### 6. The grid and the drag

The lanes' ground is the theme's deepest (`ink`), as the board's. Bar lines are the theme's
own; a beat's 40 % of the way, from 14 points a beat. Every other four bars lift, counted
again from each section's start and end, in the song's own bars (its metres). The chosen
track's and an armed one's lanes are no longer tinted: the header says it. A drag leaves a
dashed gap, rides three points up, and says where it lands and how far it went in the ruler;
its line runs through the lanes in the accent, so the playhead takes the words' ink.

### 7. The row height

`Row height`: the height the arrangement's rows open at — 44 by default — among the heights a
track's menu already offers, which gain 56. It sets the base the zoom (Ctrl+Alt+wheel) moves,
never a track's own height, which is the song's.

## Consequences

- Every theme, shipped or a user's, has the calm dress without saying a colour.
- A settings file from before opens calm, at 44, with thin meters.
- The bar lines no longer reach round 39's 3:1 on the lanes in the calm dress: the owner
  approved the board's. Classic keeps them, and the legibility test holds Classic to it.
- An automation lane is as tall as a row (44, was 36).
- Two dresses to keep. What they share — geometry, input, commands — is one.

## What the tests hold

- `arrangement_calm_tests.rs`: in every preset, for the theme's hues and a wheel of others:
  words at 4.5:1 and marks at 3:1 on the headers at each *Track colour* and touch, the badges
  and their letters, the meter, the clips (a kit's lanes, muted, silenced, at each *Clip
  colour*), the automation's curve, the drag's line; a lit button is never hidden; a header's
  parts never meet, at every height and width; the approved clips' colours, from the colours
  board 4 is dressed in, within two levels a channel in Calm, Night and Paper.
- `arrangement_look.rs`, `arrangement_calm_grid.rs`, `arrangement_calm_notes.rs`: the old
  settings file; the phrases through sections and metres; the notes inside their clip.
- `tests/arrange_look_e2e.rs`, through `CantusApp::assemble`: *Track colour* on the headers,
  the buttons lighting where they are clicked, each setting, the row height over a restart,
  the mark of a track that went over, the copies, the comp's menu.
- `tests/appearance_settings_e2e.rs`: every choice of the four rows reaches what the painters
  read, and is kept.
