# Round 48 — `desk`: the tokens, the knobs, the mixer (ADR 0184)

*Deliveries 1 and 2 of 5. The mixer's strips and window, the Appearance rows and the frame
budget follow.*

## Built

- **Before** (`desk/before/`): the mixer, wide and compact, and the rack, in Calm, Night and
  Paper, dressed as board 4 dresses them (`examples/shoot_desk.rs`).
- **The desk's tokens** (`kit/desk_tokens.rs`, with `kit/oklab.rs`): the 215 of
  `design/desk-tokens.md`, derived from any theme, kept per theme and per track colour.
- **The calm knob** (`kit/knob_calm.rs`): `KnobFinish::Calm`, the default on dark and light;
  Ø28 wide and large, Ø20 compact, on its plate; every state of board 1, the value pill too.
- **The plain mini knob**: the rack's rows and the mixer's sends, while the desk's are calm.
- **Track colour**: `look.desk.track_colour` in `settings.json`, 10 % by default. Nothing paints
  with it yet: the mixer's bodies take it in delivery 3, the headers and the keys in wave 2.

## The board beside the app

`desk/knobs-board-{calm,night,paper}.png`: the app's row over the board's, 2×, for the wide
knob, the compact one and the mini. Differences, each on purpose:

| What | Board | App | Why |
|---|---|---|---|
| An automated mini knob | violet pointer and arc | the same and a dot at six o'clock | ADR 0109: never colour alone |
| A modulator's swing | drawn both ways from the value | drawn as the modulator's depth goes | it is the parameter's, not a sample |
| Sends on a strip | Ø17 | Ø11 wide, Ø14 large, in the rows there are | their rows are 14 pt; board 4 shows no sends |

## Tokens

All 215 land within ±2 a channel in the three looks (76 of the 645 values differ by 1 or 2:
the rounding of a mix of a mix). The kit's ambers come from the rule, not from constants.

## Marks at rest

| Unit | Before | Target | Now |
|---|---|---|---|
| Pan knob, centred | 3 | ≤ 1 | 1 |
| Rack knob | 4 | 1 | 1 |

Counted on the pictures by eye.

## Run

Windows, at the head of deliveries 1–2: `desk_tokens` 4, `desk_calm_e2e` 3, `desk_knobs_e2e` 1,
`looks_e2e` 5, `owner_look_e2e` 7, `mixer_desk` 38, `mixer39_e2e` 4, `mixer_bands_e2e` 6,
`mixer_targets` 1, `mixer_vca` 3, `typed_values_e2e` 4, `rack_foot_e2e` 1, `final_look` 9,
`kit_lint` 4, `kit_tokens` 2, `kit_gallery` 6, `kit_alloc` 1, `kit_parts` 10, `slate_budget` 1
(1 ignored), `appearance_tiles_fit` 3, `appearance_settings_e2e` 1, `slate_window_golden` 6,
and `--lib` for `kit::`, `views::mixer`, `views::owner_look`, `settings`, `i18n` 210 (1 ignored):
each green on its last run. At the very last edit only `desk_tokens`, `desk_calm_e2e`,
`looks_e2e`, `owner_look_e2e`, `mixer_desk` and `slate_window_golden` were run again. Clippy `-D warnings` on the library and the new tests. Not run: the whole cantus-ui
suite, Linux, the frame budget (delivery 5).

The contrast test was seen to fail: a copy with the words' floor at 7:1 and the approved values
at ±0 failed on both counts.
