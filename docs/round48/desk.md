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

## Frame budget

Before is the round's base (`8e06c7b72`), built and run beside it. What is counted
(`tests/frame_budget.rs`, all green):

| Scene | Triangles before | after | Allocations before | after | Draw calls |
|---|---|---|---|---|---|
| 16 strips, desk alone | 14 172 | 9 278 | 32 | 32 | 9 and 9 |
| 64 strips, desk alone | 41 549 | 27 914 | 73 | 73 | 9 and 9 |
| 64 strips, Wide | 32 678 | 24 279 | 45 | 19 | 9 and 9 |
| 64 strips, whole window | 49 166 | 37 700 | 339 | 339 | 68 and 68 |
| 64 strips, every cable (Patch) | 106 338 | 108 133 | 73 | 73 | 9 and 9 |
| 64 strips, the pointer on a strip | | | 62 | 36 | |

The song wired with 128 sends gained triangles, 25 954 to 28 351 with its cables off. Traced by
the integration's review: the scenes above run on a theme of the old kind, whose M and S keep a
box at rest, 64 triangles each. The boxes and the knobs' plates are baked into the atlas now
(`kit::baked`): 21 321. **And the scenes were not of the look that ships**, which the mixer
alone never put on; on it, after the integration:

| Scene | Triangles | Allocations | Draw calls |
|---|---|---|---|
| 16 strips, desk alone | 6 653 | 32 | 9 |
| 64 strips, desk alone | 18 483 | 73 | 9 |
| 64 strips, Wide | 15 558 | 19 | 9 |
| 64 strips, whole window | 27 203 | 336 | 68 |
| 64 strips wired, cables off | 18 920 | 73 | 9 |
| 64 strips, every cable (Patch) | 98 702 | 73 | 9 |

Time, build and tessellate, p50 in ms, three runs of each taken in turn **while another builder
was compiling on this machine**, so they say only that nothing is clearly slower:

| Scene | Before | After |
|---|---|---|
| 16 strips, desk alone | 1.41, 1.13, 1.58 | 0.90, 1.08, 0.94 |
| 64 strips, desk alone | 2.35, 2.89, 3.13 | 2.65, 3.67, 2.61 |
| 64 strips, whole window | 5.24, 4.79, 5.24 | 4.99, 4.18, 4.72 |

## Goldens

Blessed on purpose, looked at beside board 4: the mixer 515 885 / 521 254 pixels (55.98 % /
56.56 %, Night / Paper), the arrangement 300 240 / 301 659 (32.58 % / 32.73 %, its docked mixer).
The piano roll did not move.

## Run

On this branch at its last code commit:

- `cargo clippy` on the library, `shoot_desk` and the tests this branch changes, `-D warnings`: clean.
  `rustfmt --check`: clean.
- `cargo test -p cantus-ui --lib`: 781 passed, 0 failed, 2 ignored.
- `desk_mixer_e2e` 3, `slate_window_golden` 6, `frame_budget` (counted) green.
- The first 20 integration tests by name (`about` to `arcus_figure_shape`): 142 passed, 0 failed.
- A little earlier, before the last wording and tile edits: `desk_tokens`, `desk_calm_e2e`,
  `mixer_desk`, `mixer39_e2e`, `mixer_targets`, `mixer_bands_e2e`, `mixer_icon_e2e`, `mixer_vca`,
  `mixer_cables_view`, `cables39_e2e`, `owner_look_e2e`, `looks_e2e`, `inserts_looks_e2e`,
  `input_well_e2e`, `fader_cap_e2e`, `slate_budget`: green.

## Left

- **The whole `cantus-ui` suite:** 439 of its 459 test files have not run on this branch as one
  pass. A batch of 20 takes 16 minutes on the shared slot.
- Frame times measured with the machine idle.
- The fold is remembered as a choice, but an unfolded column stays open only until Cantus closes.
