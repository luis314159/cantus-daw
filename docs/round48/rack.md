# Round 48 — `rack`: the channel rack's calm rows (ADR 0187)

## Built

- **Before** (`rack/before/`): the board's own song, 64 steps, the whole window, in the three looks.
- **The rows** (RA1, RA2): lamp, two plain mini knobs, number, raised key, in one set of columns for
  channels, kits and pads; the pads' tree. A kit's row shows its pads' hits and «2 de 8»; a melodic
  channel's shows its notes. Alt+click on those shows the root's steps.
- **The steps** (RA3, RB3): velocity as the fill; beat bands from the tempo map; flam, drag, ruff
  and roll read from the notes; one playing column; Paper's lit step from the desk's tokens.
- **The head** (RA5): label and value, the Swing knob, the pattern's map where it is long.
- **The lanes** (RB1, velocity and release only): under any row, several at once. The rack had only
  Alt+wheel over a step before; it stays.
- **Settings ▸ Appearance:** *Rack rows* (Calm, Classic) and *Step colour* (Accent, Channel), with
  live pictures, in both languages. *Track colour* (ADR 0184) tints the keys.
- **Long patterns** (G8): the grid fits as many whole bars as stand at the board's step, scrolls,
  fades where it goes on, and numbers its bars.

Nothing marked MOTOR on the board is there, in any form.

## The board beside the app

`rack/gate-{calm,night,paper}.png`: the app above, board 6 v2 below, 1 px = 1 pt
(`tools/shots/rack_gate.py`). `rack/window-*.png`, `rack/long-*.png`: the whole window, and 64 steps
with a lane. `rack/tint18-*.png`: *Track colour* at 18 %, one key chosen and one under the pointer.
`rack/colour-channel-calm.png`: steps in their channels' colours, Acordes shown as steps.
`rack/settings.png`: the Appearance rows.

### What differs, and why

| What | Board | App | Why |
|---|---|---|---|
| The chosen row's ground | the panel with 18 % of the accent: blue | the panel's own colour, lifted a step past a hovered row's | the owner's rule: a chosen thing lifts its own colour, no blue tint. Its key lifts and takes the 1-pt outline, as drawn |
| Unlit steps on the chosen row | the others' colour | lifted with the row | on a lifted ground they were lost |
| The playing column on the chosen row | darker than the row | lighter, as on the others | it is light everywhere else |
| Probability, ratchets, shift, «REQUIERE MOTOR» | drawn | absent | the brief: all MOTOR out |
| «ALT+CLIC: PASOS» on Arpa's key | drawn | «PASOS» on the key of a channel shown as steps; the rest is in the hint line | it is the board's note, not a control |
| «2 de 8» with two pads open | drawn | the pads that play, of all the kit's; an open kit shows all its pads | the app has no partly open kit |
| A pad's number | none | its mixer track, if it has its own; else under the pointer | ADR 0117: it must be reachable |
| A silent channel's lamp | a dark dot | the kit's hollow ring | a dark dot on a dark row cannot be found |
| The lit lamp | a spark on it | a plain disc | at 7 pt the spark is a blur |
| The lane's number | every bar under full | a bar under 100, where the next step leaves room; any bar under the hand | the same rule, for velocities |
| Steps' width | 22 pt | 22 to 36 as the window allows | they fill whole bars |
| Under the rows | nothing | «Add a channel», the drop zone | functions |
| Past one bar | not drawn | bar numbers, a bar line, the map in the head | 64 steps |

### The design's leftovers, settled

- **Ink on a chosen key at 18 %:** it fell to 4.1:1 on yellows, greens and greys in Calm. A chosen
  face is now no lighter than its words can be read on, 4.5:1 in every preset and hue.
- **Hover against chosen at 18 %:** a hovered key is at most half way to the chosen one, which has
  its row's lift and its outline too.
- **The chosen row's blue:** first row of the table.

## Marks at rest

As `design/desk-audit.md` §5 counts (no surfaces, no words):

| Unit | Before | Target | Now |
|---|---|---|---|
| Rack row, before the steps | 8 | ≤ 6 | 5; a kit's 6 (its arrow); a pad's 5 (its tree) |
| Rack knob | 4 | 1 | 1 |

## The old look

*Classic* is round 47's code, drawn by the same painters. The board's song and 64 steps, stopped,
from the base build and from this one, in the three looks: the same files, byte for byte; so is the
whole window, but in Paper, where one digit of the top bar's memory readout differs (5 × 8 px).

## Contrast

`tests/rack_tokens.rs`, every preset, the theme's hues and a wheel of 24 more, three *Track
colours*: words 4.5:1; notes, hits, lit and silent steps, lane bars 3:1. All pass.

## Frame

`rack_look`'s ignored `frame_cost_of_the_two_looks`: the two looks in turns in one process, the
median of seven runs of 60 frames, the rack alone without the tessellation, while other builds may
have been running. *Classic* is the code before the round.

| Channels | Before (Classic) | After (Calm) |
|---|---|---|
| 16 | 2.68 ms | 0.64 ms (0.24 ×) |
| 100 | 8.57 ms | 2.95 ms (0.34 ×) |

`views_budget`'s warm frame (memory and allocations) passes as it was.

## Run

On Windows, on this branch; the items marked (a) ran before the last colour edit (the lift of unlit
steps on the chosen row, the lane's arrow), the rest after it:

- `cargo clippy` on the library, `shoot_rack` and the five tests this branch writes or edits,
  `-D warnings`: clean. `rustfmt --check` on each file: clean.
- `rack_look` 9, `rack_tokens` 3, `desk_tokens` 4, `pad_track_e2e` 1, `rack_foot_e2e` 1: green.
- (a) `cargo test -p cantus-ui --lib`: 783 passed, 0 failed, 2 ignored.
- (a) Green, by name: `appearance_settings_e2e`, `appearance_tiles_fit`, `app_flows`, `button_words`,
  `controllers_review2`, `controllers_review3`, `desk_calm_e2e`, `device_ux`, `el_views_e2e`,
  `final_look`, `frame_budget`, `fx_lint`, `idle_repaint_e2e`, `kit_lint`, `locale_isolation`,
  `looks_e2e`, `mixer_routing`, `owner_look_e2e`, `pack_drums`, `pad_user_strip_e2e`, `panels`,
  `quick_gestures`, `slate_budget`, `slate_window_golden` (no golden moved), `text_fields`,
  `ux_whole_words`, `views_budget`, `views_nav`, `workflow`.

**Tests of others that changed:**

- `rack_foot_e2e` now chooses *Classic*: it measures round 39's rows.
- `pad_track_e2e` moves the pointer over the pad's number before reading it, and checks that it is
  not written at rest: the board has no number there. The gesture is the same.
- `appearance_settings_e2e` has the two new rows, and scrolls up to 80 times for a row, not 40: the
  page is longer than 40 reach.

## Found, not touched

- **Tympanum is one melodic row** in the rack, not a kit of pads: the rack knows only Pulsus's.
- **A sampler kit's pads** have a lamp and a key that do nothing: `pad_controls` returns early
  unless the instrument is Pulsus.
- `cargo fmt --all` fails on Windows (the command line is too long): each file was formatted alone.

## Left

- The owner's eye (`docs/beta-checklist.md`, «Ronda 48 — el rack»).
- The whole `cantus-ui` suite, and Linux, on the integrated tree.
- The MOTOR phase: probability, ratchets and shift, a lane each.
