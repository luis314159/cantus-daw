# Round 48 — `desk`: the tokens, the knobs, the mixer (ADR 0184)

*Deliveries 1 to 5.*

## Built

- **Before** (`desk/before/`): the mixer, wide and compact, and the rack, in Calm, Night and Paper
  (`examples/shoot_desk.rs`).
- **The desk's tokens** (`kit/desk_tokens.rs`, `kit/oklab.rs`): the 215 of
  `design/desk-tokens.md`, derived from any theme, kept per theme and per track colour.
- **The calm knob** (`kit/knob_calm.rs`): the default finish; Ø28 wide and large, Ø20 compact,
  on its plate. **The plain mini knob**: the rack's rows and the sends.
- **The strip head and the window** (boards 3 and 4): bright heads, unboxed keys, inserts as
  lamps and names, the EQ as a line, tinted bodies, the chosen strip lifted and outlined, the
  routed tick, the fader cap *Studio — line*, the master, the quiet empty strips and their fold.
- **Appearance:** *Track colour*, *Empty strips*, *Calma*, *Bright band* and *Studio · line*, each
  with its live picture. The fader row's pictures, empty for six of its caps before, draw them all.

## The board beside the app

`desk/gate-wide-{calm,night,paper}.png` and `desk/gate-compact-{…}.png`: the app and board 4 at
1 px = 1 pt, in one picture. `desk/window-*.png`: whole windows, playing, at rest, at 0 and 18 %,
folded. `desk/knobs-board-*.png`: the knobs.

### What differs, and why

| What | Board | App | Why |
|---|---|---|---|
| Under the fader | nothing | the level, the sends, the output, the jacks' dots | functions: words in secondary ink, dots, no box |
| The selected strip's cables | none | its own hang over the strips' feet | the *Cables* key is on; no tray behind them now |
| The fader's top | 222 pt down the strip | 230 | the travel keeps the room the taller caps need |
| Compact's head | the number alone | where the desk is tall, the track's icon and name under it | a desk of numbers alone would lose the names; on a short desk it is the board's |
| Wide's head | number and name | the same; an icon the user chose too | the icon its instrument implies shows in Large and Compact |
| Master | an M key | no M | the master has no mute |
| Master | no polarity, mono, level, output | quiet glyphs and words | functions |
| Compact master | no knob | its balance knob | function |
| Arm, not armed | not drawn | a ring while the pointer is on the head | it must be reachable |
| The fader's scale | not drawn | while the pointer is on the fader or its meter | it must be readable |
| Insert names, families | «Gate», Delay violet, Sat green | «Puerta», Delay pink, Sat teal | the app's own words and families |
| Automated mini knob | violet alone | and a dot | ADR 0109: never colour alone |
| Sends' knob | Ø17 (board 2) | Ø13 wide, Ø14 large | their rows are 14 pt |

Large, which no board draws, follows the same rules: pan and width share one plate.

## Marks at rest (counted by eye on the pictures)

| Unit | Before | Target | Now |
|---|---|---|---|
| Wide strip head (band to M/S) | 11 | ≤ 6 | 5, as the board counts |
| Compact strip head | 7 | ≤ 4 | 3, or 4 with its icon |
| Pan knob, centred | 3 | ≤ 1 | 1 |
| Rack knob | 4 | 1 | 1 |

## Tokens

All 215 land within ±2 a channel in the three looks. Every preset passes 4.5:1 for words and 3:1
for marks (`tests/desk_tokens.rs`); a copy of the test with tighter floors was seen to fail.
