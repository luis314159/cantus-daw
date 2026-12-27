# ADR 0199 — A docked desk is as wide as its song leaves it room for, until the user chooses

**Status:** accepted (round 51) · **Date:** 2026-12-25 · **Schema:** none (a setting,
`mixer.json`) · **Succeeds:** ADR 0198 on the docked desk's width and its folded strips'
place · **Extends:** ADR 0024 §13 (the three widths), ADR 0184 (the desk)

*Numbered on the `r51/window` branch; the integrator renumbers it if another branch took 0199.*

## Context

ADR 0198 folded a docked desk's empty strips, and left what they had filled blank: with nine
tracks the mixer used about 400 of 1 630 pt. The owner asked for a proposal and approved its
option A on 2026-12-24 (`docs/round51/window/mezclador-espacio.md`, boards
`mezclador-espacio-A-*.png`): the space goes to the strips, which then show their inserts,
their EQ and their sends.

## Decision

1. **Six fixed widths, two for each of the three layouts** (`mixer::width::Step`): 32 and 46
   (Compact), 62 and 90 (Wide), 124 and 168 (Large). Never a continuous width: a song growing to
   44 tracks moves its faders five times, not forty.
2. **`DeskPrefs::docked: Option<WidthMode>`, `None` until the user chooses.** `None` is **Auto**:
   the widest step at which everything fits (`width::pick`),

       needs(step) = master and its gap + strips × step + 40 + used returns × step
                     + empty places × 32 + the groups' gaps

   and 32, scrolled, when nothing fits. A choice — the keys Compacto, Ancho, Grande or
   Ctrl+wheel — fixes 32, 62 or 124 for that window layout. `width` stays the choice of the
   mixer on its own, which is laid out as it was.
3. **The rule keeps no history.** The same song in the same window gives the same desk, so an undo
   puts every strip back exactly where it was. The strip chosen with a track an undo takes away is
   let go with it (`validate_selection`): an empty chosen strip would keep a place of its own.
4. **It never changes under the hand.** While the pointer is over the mixer, a button is held
   anywhere, or a value, a name, a menu or a cable is held or open, the desk keeps its width *and
   its strips' places* (`MixerView::hand_on`); a track that comes meanwhile takes its place at the
   end. It waits, too, while an edge is dragged (0.15 s without a change of width ends the drag). A
   choice, another song and another window layout apply at once. The panel's height never changes
   the width.
5. **The change is one move of 0.16 s** (`width::Mover`), and none when egui's animation time is
   zero or the system asks for no animation (`cantus_rt::window::still`, Windows'
   *Animation effects*). The chosen strip is kept in sight; on the way to a width that holds every
   strip nothing scrolls, or the first strips would be pushed aside and come back.
6. **Large, docked, sets its inserts, its EQ and its sends beside the fader** (`layout::beside`).
   The stacked Large needs about 600 pt of height and a docked desk has some 514. It is so at any
   height: changing over by height would jump while the panel's edge is dragged. On its own the
   mixer keeps the stacked Large.
7. **An empty strip on a docked desk is a place, 32 pt wide at every step** (`desk::Item::Place`),
   shown or not. The folded ones are «+N» at the heads' line of one 40-pt column, the add key
   under it; ADR 0198's own column for «+N more» is gone from the docked desk.
8. **Auto is the default for everyone**, also for who has a width saved: a saved *Compact* cannot
   be told from the old default (the limit ADR 0198 names). One press fixes it, and it is kept.

9. **At 90 pt the polarity keys stand at the knob's sides**, so they never give way on a short
   desk. That row, a lower rim on the knob's plate (47 to 42) and the room the flat cap leaves
   over and under the travel (17 to 10 each) give 41 pt: the EQ's line takes up to 16 of the
   spare (12 to 28, at the docked Large's dB scale), the fader the rest (25 more).
10. **The strip says its track's mute.** The arrangement's M is the track's own (`Track::muted`), the
   strip's another (`MixerStrip::muted`), and a strip whose tracks were all muted showed nothing. Its
   M is now outlined in the mute's colour, with its words; filled is still the strip's own. In both
   mixers: a mark that only one of them had would be false in the other.
11. **An insert's name is whole at every width that says it** (`mixer_names.rs`, over measured
   widths; the review of the five themes). What follows it goes whole, the last first: on the folded
   line the next names, on a listed row the strip its key listens to and then the key. A kind too
   long for the strip gives its place to the unit's own name («Compresor de bus», *Vinculum*), and
   where neither fits to a short word (one: «Ref», for *Reference* at 62 pt). The tip has the whole
   chain, each insert by its kind. In a head, the number keeps to its own width and a return's mark
   goes before the strip's name is cut. A plug-in's name and a strip's are free text: one too long
   even alone ends in the ellipsis.

## Consequences

- Opening the browser or the inspector can move the desk a step.
- With one to three tracks 35 to 55 % of the desk stays blank: 168 pt is the widest a strip has
  anything to show in.
- While the hand is on the mixer, a strip that begins to be used keeps its 32-pt place until the
  hand leaves; its inserts show there as lamps.
- Linux and macOS have no reading of the system's wish for less movement yet: only egui's
  animation time stops the move there.
- `mixer.json` gains `docked`; a file without it loads as Auto, and an older Cantus ignores it.

## What the tests hold

- `mixer_width.rs`: the document's table at each boundary for the three desk widths, one way from 1
  to 200 tracks, groups, places and the inserts panel, Ctrl+wheel's steps, the edge and the move.
- `mixer_layout.rs`: Large's two columns never overlap and give way in order, down to 300 pt.
- `tests/mixer_auto_width_e2e.rs`, through `CantusApp::assemble`: each boundary; an undo; the move;
  nothing moves under the pointer, with a button down, while a name is typed, or on the mixer's own
  «+»; an edge dragged; a choice kept through added tracks and a restart, and a file from before;
  the mixer on its own; every control hit where it is drawn at the six widths and three heights;
  a frame's cost beside today's Compact desk, the two in turn (30 runs on a loaded PC: 1.15 times
  with nine tracks at 124 pt, held under 1.20; the same with sixty, held under 1.10).
- `mixer_names_tests.rs`: every effect at each width, in both languages and the four faces;
  `tests/mixer_names_e2e.rs`: the same on the docked desk at 62 and 168 pt, folded and listed, and
  the tip.
- `tests/slate_window_golden.rs`: the maximised mixer did not move by a pixel.
