# ADR 0190 — A composition of its own for each unit: the three pilots

**Status:** accepted (round 49) · **Date:** 2026-12-13 · **Schema:** none · **Extends:** ADR 0074
(a skin for each unit), ADR 0024 (the hand-drawn kit), ADR 0127 (colourways), ADR 0130 (views) ·
**BACKLOG:** §6o item 63

## Context

ADR 0074 gave each unit its colours, material and display, but every editor kept the same
composition: cards in a grid. The owner asked (2026-12-08 and 2026-12-11) for units that look as
original as FL Studio's and FabFilter's, so that no two share a silhouette. Each pilot was drawn
in two directions first and the owner chose (2026-12-13).

## Decision

1. **Concentus is a wheel** (*La rueda*): one large dial; the voices' delays go round it (two LFO
   cycles make a turn), Mix is its hub, the eight models step down its left flank, correlation is
   an arc on its right.
2. **Fragor is an amp head over a rug** (*Cabezal*): the twelve harmonics are twelve valves in one
   glass window, every global control on a panel under it — **brass** by default, **nickel** a
   choice — and the pedals on the rug below. The head stays oxblood in every room. An **In and an
   Out end** beside the chain is a choice, off by default.
3. **Tympanum is a proscenium** (*Proscenio*): the kit on a stage under an arch, the twelve pieces
   seen from above at their true relative sizes in place of the tiles, no cards, and the kit's name
   painted on the bass drum's head.
4. **The face a unit wore before stays**, per unit, as its *view* (`settings.json`'s `unit_views`,
   `{"concentus": "classic"}`), chosen in the unit's ⋯ menu under *Face*; *Units wear their own
   faces* off shows it too, in the plain look. No new setting, no schema change. Fragor's panel and
   ends are views of their own (`fragor.panel`, `fragor.ends`).
5. **Behaviour is untouched**: the same parameters, commands, menus, keyboard and screen reader;
   the exported CLAP/VST3 windows show the same faces.

## Consequences

- `views::fx::unit_view::face` names the choices; each editor asks it which composition to draw
  and its sheet file which skin to wear.
- A new face is done when it matches its approved board (`docs/round49/design/`) or differs on
  purpose with the reason written, passes the display checker (ADR 0175) and keeps the frame budget
  with three editors open.

## What the tests hold

For each pilot, an end-to-end test through `CantusApp::assemble` that opens the editor the way a
user does, finds every control of its inventory on the new face and on *Classic*, changes one, and
chooses the other face from the ⋯ menu; and the views' defaults.
