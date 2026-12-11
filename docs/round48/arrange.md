# Round 48 — `arrange`: the calm arrangement (ADR 0186)

Builder: `arrange` (branch `r48/arrange`, worktree `C:\projects\daw-r48\arrange`). No schema. The
specification: board `5v2-arrangement`, ideas A1–A8 and B1–B5 of `design/desk-v2-ideas.md`.

## What was built

- **The calm dress**, the arrangement's default look: the headers, the clips, the notes, the
  grid and the drag of the board. Round 47's is whole behind Settings ▸ Appearance ▸
  *Arrangement* ▸ *Classic*. `views/arrangement_calm.rs` (headers), `_clip`, `_notes`, `_grid`,
  `_words`; `views/arrangement_look.rs` (the choices).
- **Four rows in Settings ▸ Appearance**, each choice drawn by the arrangement's own painters:
  *Arrangement* (calm · classic), *Track buttons* (when on · on hover · always), *Header meters*
  (thin · off · wide), *Row height* (24 · 32 · **44** · 56 · 64 · 96). In both languages; a
  settings file from before opens calm.
- *Track colour* (`desk`'s) on the headers: one accessor, the mixer's.

## The gate: the board beside the app

`arrange/board-{calm,night,paper}.png`: the board at the left, the app at the right, the ten rows
of both at 1:1; `arrange/states.png`: the eight headers, the board's row and the three looks;
`arrange/{drag,tall,hover}-*.png`. Before: `arrange/before/`.

### Differences, and why

| What | Board | App | Why |
|---|---|---|---|
| The ruler | the sections over the bar numbers | the numbers over the sections, the loop band and the gold numbers kept | no idea of the board's list changes it; their gestures (loop, selection, markers) live there |
| The lifted phrase | bars 5–8 | bars 3–6 | the brief: counted from the sections' starts (*Estrofa* starts at bar 3); without sections, bars 5–8 |
| The comp | one clip | its three windows, joined, a seam and a bow where each meets the next | a comp is its windows in the model; they say one name and one gain together |
| The automation's row | a track of its own | a lane under its track, as tall as a row | ADR 0027: automation lives in lanes |
| «Tympanum · Kit» | instrument · preset | «Tympanum» until a preset is chosen in this session | the project does not keep the preset's name; inventing one would lie |
| The playhead's cap | a 9 × 5 triangle | the app's pentagon, in the same ink, and a hollow one where play started | the cap is dragged |
| Chord names | shown | not drawn | MOTOR |
| The words' edges | Penpot's rasteriser | the app's | a little bolder there |
| A hovered clip | no mark | round 39's edge light and loop corner | they are today's trim and loop gestures |

### The colour of a track

The violet and the rose were at first deeper than the board's: the clips were given
`kit::color::track_mark`'s colour (the safe band: lightness 0.56–0.64 in a dark theme), and the
mixer's bands `Desk::hue`'s — the user's own colour, moved only until a band's ink reads on it. The
arrangement now wears `Desk::hue` too: one colour in the mixer, the headers and the clips. With the
colours board 4 is dressed in (`shoot_desk.rs`), the clips land on the approved values in Calm,
Night and Paper, **±2 a channel** (`the_desk_s_colours_land_on_the_approved_clips`). In Paper a
clip takes its band's colour at the depth and strength of the theme's own hues (`Desk::deep`): a
band there is at 6.2:1 under white words and more vivid than the approved clips, which are large.

## Where what a header showed went

| Round 47's header | Calm |
|---|---|
| The capsule of M, S, record, automation | four places at 73, 54, 35 and 16 points from the edge; the click area 18–19 × 22 (was 18 × 16) |
| The type's icon (a click swaps the instrument) | the same click, in the number's column; drawn under the pointer |
| «…» (the menu) | the same click, left of M; drawn with the pointer on it. A right-click, as before |
| The monitor key, the takes' disclosure | the same, at the second line's end; drawn under the pointer, or at rest where the input is always heard or the takes are open |
| The armed track's input bar | the header's meter |
| The level in words on a wide header | a tall row's (64, 96) line; the inspector |
| A silenced track's amber mark on M | its name steps back, its meter is out, its clips at 30 % |
| The tinted lane of the chosen track, of an armed one | the header's outline; its red dot |
| «(muted)» after a clip's name, the hatch | the speaker (its own mute) and 30 % of its hue |
| «×3» in a linked clip, the dashed copies | the chain; the copies underlined under the pointer, or while one is chosen; «3 copias enlazadas» on its strip |
| «▸» before a clip's name | gone: a right-click, as before |
| «Warp» in an audio clip's strip | under the pointer; at rest its markers' ticks |
| The lit top of a playing clip | gone: playing redraws nothing but the playhead and the levels |

A header at rest shows four marks — the edge, the number, the name, what it plays — and those
of its states that are on; round 47's showed seven.

## How near the board

Pixels that differ from board 5 by more than 12 levels, ten rows of 856 × 440
(`tools/shots/beside.py`, `--crop=20,136,856,440` at rest, `916,136` playing, `--shot=0,76`):

| | Calm | Night | Paper |
|---|---|---|---|
| with the drag (the board's *En reposo*) | 13.2 % | 14.1 % | 15.6 % |
| playing (*Sonando*) | 10.1 % | 10.9 % | 10.3 % |

What is left: the words (the board's names of instruments and presets are others, and its
rasteriser), the waveform (the fixture's own sound), the ruler, the chosen track (a drag chooses
the dragged clip's; the board keeps Acordes) and the lit states the board shows once (Bajo's S).

## Classic

`--classic` with the fixture of the *before* pictures: rest, playing and rows of 56 are the same
bytes in Calm and Night. The others were compared and the cause of each looked at: in Paper the
fixture's track colours changed on purpose after those pictures (the raw ones of `shoot_desk.rs`;
before that change all twelve panel shots were the same bytes); the drag's fixture now frees the
bar the clip lands on, so its clip is seen; the window's differ in the CPU and memory readout.

## Goldens

`slate_window_golden`: the arrangement's and the piano roll's windows, 183 235 pixels in Night
(19.88 %) and 186 464 in Paper (20.23 %), all inside the arrangement's pane (x 0–999, y 100–331);
blessed once, on the tree with `desk` merged. The mixer's did not move.

## What it costs

`tests/arrange_frame.rs`, both dresses timed in turns in one test: ten tracks, calm 0.54 ms
against classic's 0.60 (0.91×); two hundred, 1.86 against 2.02 (0.92×). Playing changes nothing
of the lanes but the playhead and the levels.

## Tests

New: `views/arrangement_calm_tests.rs` (six, the presets' contrast among them: headers at each
*Track colour* and touch, badges, meter, clips and muted clips at each *Clip colour*, the
automation's line, the drag's line, the pills), units in `arrangement_look.rs`,
`arrangement_calm_grid.rs` and `arrangement_calm_notes.rs`, `tests/arrange_look_e2e.rs` (eight,
through `CantusApp::assemble`), `tests/arrange_frame.rs` (two), four rows in
`appearance_settings_e2e`.

Of the tests there were, none of a gesture was touched. Changed:

- `el_views_e2e` (a clip's strip, playing light and hatch) and `app_flows` (a clip's state in
  words): they measure round 47's drawing and now ask for Classic. The calm dress's states have
  their own (`a_muted_clip_steps_back_and_says_whose_mute_it_is`).
- `arrangement_legibility` measures Classic's grid and clips; the calm ones have theirs.
- `owner_look_e2e` (*Clip colour*): runs in both dresses.
- `appearance_settings_e2e`: up to 80 turns of the wheel to find a row, for 40; the page is
  longer.
- `slate_window_golden`: blessed (above).

### What was run

On Windows, all green, on the tree with `desk` merged: `cantus-ui --lib` (791, 2 ignored),
`arrange_look_e2e` (8), `arrange_frame` (2), `appearance_settings_e2e` (1),
`appearance_tiles_fit` (4), `owner_look_e2e` (7), `slate_window_golden` (6), `desk_calm_e2e` (3),
`kit_lint` (4), `looks_e2e` (5), `app_flows` (74), `el_views_e2e` (6), `lo_arrange_e2e` (1),
`quick_gestures` (23); clippy with `-D warnings` on the library, the example and the tests this
branch wrote or changed most. Before that merge, some thirty more of the arrangement's binaries
(automation, clipboard, comping, warp, links, freeze, recording, tempo, ripple, keyboard, frame
budgets) were green and have not been run since.

Not run: the whole suite, Linux, the display checker (`check_displays.py`), a screen.

## Found and not touched

- The header's meter reads the track's own level, not its strip's, as round 47's did.
- *Row height* is the base that Ctrl+Alt+wheel moves; a track's own height (its menu's) is the
  song's, and stays.
- An automation lane's header says the parameter and the device («Corte · Calor»), not the
  track it drives as the board's does («Pad › Corte»): it lies under that track.
- The phrase's lift is faint in Paper, as the board's.

## For the owner's eyes

The «Ronda 48 — el arreglo en calma» item of `docs/beta-checklist.md`: the screen at his scale,
the row height, thin or wide meters, whether the icon and the monitor key are missed at rest.
