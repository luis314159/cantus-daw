# ADR 0197 — The ruler: the sections on top, the bars under them, the loop in the bars' row

**Status:** accepted (round 51) · **Date:** 2026-12-21 · **Schema:** none · **Extends:** ADR 0186
(the arrangement's v2), round 39's ruler (`des-arrange`, *Ruler and top lanes*), ADR 0060 and
0113 (markers and sections)

*Numbered on the `r51/w-desk` branch; the integrator renumbers it if another branch took 0197.*

## Context

Round 39 drew the ruler top to bottom as the loop lane (8 pt, where a drag makes the loop), the
punch lane while punch is on, 16 pt of bar numbers at 11 pt Medium in the readout's gold, and the
sections and markers lane (20 pt) at its foot. The audit of 2026-12-21 against FL's playlist found
the numbers too small to lead, the loop a thin line at the top that had to be searched for, the
playhead a white line with no place written, and the song's end unmarked. The owner approved
board A «Regla que guía» (`docs/round51/window/arreglo-A-*.png`, `tools/design/r51window/arrange51.py`)
on 2026-12-21.

## Decision

1. **The order is sections, then bars.** The sections and markers lane (18 pt, was 20) is the
   ruler's top; the bars' row (28 pt, was 24) is under it, the loop lane its top 8 pt, then the punch
   lane while punch is on, then the numbers. `TimelineGeometry::markers` is the top lane;
   `loop_lane_bottom` is the markers' bottom plus 8. Every hit test of the loop lane asks
   `in_loop_lane` (from the markers' bottom to `loop_lane_bottom`) rather than "the ruler's top 8".
   The corner over the headers follows: the sections' header on top, the add key and the count
   beside the bars.
2. **Sections are chips** in their own colour, or the families' in turn (tone, modulation,
   dynamics), at 22 %, a 2-pt edge at their start, the name Medium 12 in ink 1; the length (ink 2,
   11 pt) only where the chip has 48 pt to spare after it.
3. **The bars' row reads at 11 pt:** numbers Regular 11 in ink 1 (the playing bar Medium), a
   numbered bar's tick 15 pt, beats 6 pt in ink 3, beats named at 11.
4. **The loop is a band** over the bars' row, the accent at 16 %, 2 pt along its top and its two
   ends solid; off, the quiet 5-pt band as before, so it can still be found.
5. **The playhead is the accent**, 1.5 pt (held at 4.5:1 on the lanes), and its tab at the bars'
   row's top writes its place, bar.beat.sixteenth. The tab's words are measured again only when
   the place changes.
6. **The song's end:** after it the lanes are a step quieter (45 %, was 35), a 2-pt line in ink 3
   runs through the ruler and the lanes, and «End» stands beside it in the top lane.

## Consequences

- The ruler is 46 pt with the sections shown (was 44), 28 without them.
- A drag at the very top of the ruler now lands in the sections lane (a section's own gestures), not
  the loop: the loop lane moved down with the bars. The hint (`arrange_look.ruler_tip`) says so.
- The bar numbers leave the readout's gold for the words' ink (the board); Slate Lapis's gold stays
  on the clock and the master's band.
- Round 48's v2 is otherwise whole: headers, clips, meters, mute with identity.

## What the tests hold

- `tests/arrange_look_e2e.rs`, `the_ruler_guides_…`: through `CantusApp::assemble`, the sections on
  top, the loop lane at the top of a 28-pt bars' row, a drag there makes the loop of bars 2–4, a drag
  lower selects time and keeps the loop, the tab says «1.1.1», «End» in the top lane.
- `arrangement_calm_tests`: the playhead at 4.5:1 on the lanes in every preset.
- `tests/slate_window_golden.rs`, re-blessed on purpose (`c86ee5c5f`).
- `tests/views_budget.rs`: the arrangement's allocations a frame unchanged (71).
