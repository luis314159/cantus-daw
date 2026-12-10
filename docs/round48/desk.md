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
