# Tonsor — build sheet (round 51, polish)

Board: `tonsor-slate.png` (and night, paper, es, paper-es; `tonsor-delta.png` = difference heard). Drawn
by `tools/design/r51polish/tonsor.py`: where this sheet and the script differ, the script is right.
Views to change: `tonsor.rs`, `tonsor_blade.rs` in `crates/cantus-ui/src/views/fx/`. The engine
publishes everything needed.

## Coordinates

Points of a 1000 × 640 window. Change `Map::window(body)` to **`board::Map::of(body)`** and use every
number as written.

## The card and the scope

| Part | Rect or place |
|---|---|
| Card | 16,40 968×336 r 7 |
| Scope | 25,49 655×318 r 4.5 |
| Wave | x 71–620, middle y 183; full scale (0 dBFS) = 72 pt, drawn up to 1.36 × full scale, then cut |
| Grid | a line every 50 ms counted from the right edge; ±0, ±6, ±12 dB |
| Legend | baseline 69: Out, Taken off, In; at the right end "50 ms a division" |
| Blade | steel line at ± ceiling, 1.5 wide, dark line 1.2 under it |
| Ceiling handle | from x 623 to 674, 9 above and 27 below the blade; value mono 12.5, unit 11 under it; its name 16 above the blade |
| Cut, 5 s | hangs from y 301 to 345, x 71–620; seconds' words baseline 361 |

| What it shows | Reading |
|---|---|
| Wave | `host.pairs()`: per column of 64 samples the **real** high and low of input (after Drive) and output. `Wave::fill` clamps them at 0 today; keep them as they are, or a wave that stays on one side is drawn wrong |
| Red | between input and output: what was taken off |
| Cut of 5 s | `max(tel::REDUCTION, tel::GUARD)` in 330 columns, the largest per column. The column comes from `tel::SAMPLES`, **not from the clock of the screen**: `index = unwrapped samples · 66 / sr`; the counter wraps at 2²⁴, so add the wrapped difference |
| Its scale | the first of 3, 6, 12, 24 dB that holds the largest cut drawn |

The reduction is held about 50 ms by the unit, so no cut is lost at 20 frames a second or more. Columns
skipped between two readings take the later one.

## The curve, the numbers, the meters

| Part | Place |
|---|---|
| Curve | pane 690,49 172×172; plot 725,76, side 124; −24 to +6 dB both ways; title baseline 67 |
| Its red | between the straight line and the curve; dashed line up to where the knee begins |
| Its dot | r 4 at the input peak of now |
| Numbers | baselines 242, 267, 292, 317; names x 692, values end 840, units 844: cut now, clipped, overs, guard — `tel::REDUCTION`, `Rates` (from `CLIPPED`, `OVERS`), `tel::GUARD` |
| Meters | In 874, Out 914, Cut 951; y 50, 12×258; 45 segments, one a dB, −42 to +3; Cut hangs from 0. Names baseline 324 |
| Listen to difference | key 689,334 286×34 |

## The controls

Three boxes, y 396, 208 high, title set in the top edge: Input 16 (250 wide), Shape 278 (416), Output
706 (278). Names baseline 424, centres y 495, wells y 562, 22 high.

| Control | Place |
|---|---|
| Drive (hero) | c 96 r 47, −12 to +24 dB, arc from 0 dB; well 88 |
| Gain match | bat switch c 208: On above, Off below |
| Curve | bat c 362, three ways: lever at −138°, −90°, −42°; words at c∓36 baseline 481 and above at 457 |
| Knee | c 518 r 31, 0–12 dB; well 74 |
| Oversampling | column 598,442 64×142, 16× at the top, 1× at the foot; the chosen lit |
| Ceiling | c 768 r 38, −24 to 0 dB, arc from 0; well 80 |
| True peak | bat c 855, as Gain match |
| Output | c 931 r 25, ±24 dB, arc from 0; well 70 |

The three small drawings under Curve were tried and **left out**: at that size they look the same, and
the large curve already shows the chosen one.

**Card and body**: the twill is a new texture tile (20 × 20 pt, 4 × 4 cells, two over two), made in
`carbon()`; today's `Tile::Carbon` stays for whoever uses it.

## New strings

| Key | English | Spanish |
|---|---|---|
| `face.tonsor.division` | 50 ms a division | 50 ms por división |
| `face.tonsor.now` | now | ahora |

Everything else exists. "Cut" on the strip is `face.tonsor.m_cut`; box titles are `face.tonsor.input`,
`.shape` and `tonsor.card.output`. The badge **keeps** `face.tonsor.delta_badge` (You hear what is
taken off / Oyes lo que se quita); the board's wording there is a stand-in, and it fits.

## Tests that change

- `tonsor_face_e2e`: `hits.os` is now a **vertical** column, 16× at the top: a click on part k is
  at height (4 − k + 0.5)/5; the middle is still 4×. The three `hits.curves` are the words with
  the lever's part between them. `delta_box` is the card. The handle's drag has the same sense and
  0 dB rests at y 111.
- New: a wave all above zero is drawn above the middle line; the 5 s strip fills in the same
  columns whatever the frame rate, and through the counter's wrap.
- `faces_words_fit` (tonsor), `boards_tests::tonsor_inks_hold`: new places, new tokens.
- `fx_tonsor.rs` (the law, the transfer): unchanged.

## Edge cases, decided

- **Ceiling 0 dB**: the handle's top is 16 pt clear of the legend; its name stays above it.
- **Ceiling −24 dB**: the two blades are 9 pt apart; the handle may cover both.
- **Drive +24**: the wave is cut at 1.36 × full scale, the red goes to the edge of the plot.
- **Knee 0**: no dashed line; Hard has a corner.
- **True peak off**: the handle says dBFS, Guard reads 0.0 dB, the latency in the header changes.
- **Nothing reaches the ceiling**: strip flat, numbers 0; `tonsor.idle` in the strip, baseline 327,
  centred.
- **Gain match on**: Out meter and the sound come down by Drive; the wave does not (it is drawn
  before Output and match, as `pairs()` reports it).
- **Difference on**: key lit, badge in the place of "50 ms a division"; the picture is unchanged.
- **Silence**: the wave is the middle line, the strip runs out to flat in five seconds.
- **Stopped or bypassed**: the last picture holds for the frame's stale time, then as silence. Bypass
  changes only the header's lamp; the controls work.

## Every word

Example values are the board's state. "from" is the SVG anchor. Header and footer are the frame's.

<!-- words -->
| x | baseline | from | type | colour | English | Spanish |
|---|---|---|---|---|---|---|
| 63.0 | 115.0 | end | mono 11/400 | AXIS | 0 | = |
| 63.0 | 151.0 | end | mono 11/400 | AXIS | −6 | = |
| 63.0 | 169.0 | end | mono 11/400 | AXIS | −12 | = |
| 63.0 | 187.0 | end | mono 11/400 | AXIS | −∞ | = |
| 63.0 | 205.0 | end | mono 11/400 | AXIS | −12 | = |
| 63.0 | 223.0 | end | mono 11/400 | AXIS | −6 | = |
| 63.0 | 259.0 | end | mono 11/400 | AXIS | 0 | = |
| 653.0 | 121.0 | middle | mono 12.5/600 | #1d1309 | −0.5 | = |
| 653.0 | 136.0 | middle | sans 11/600 | #3d2914 | dBTP | = |
| 674.0 | 99.0 | end | sans 11/600 +0.04em | STEEL | CEILING | TECHO |
| 90.0 | 69.0 | start | sans 11.5/500 | S_INK | Out | Salida |
| 141.8 (es 154.5) | 69.0 | start | sans 11.5/500 | S_INK | Taken off | Recortado |
| 223.9 (es 241.9) | 69.0 | start | sans 11.5/500 | S_INK | In | Entrada |
| 620.0 | 69.0 | end | sans 11/500 | AXIS | 50 ms a division | 50 ms por división |
| 63.0 | 305.0 | end | mono 11/400 | AXIS | 0 | = |
| 63.0 | 349.0 | end | mono 11/400 | AXIS | −6 | = |
| 629.0 | 305.0 | start | sans 11/600 +0.04em | #ff9a8c | CUT | CORTE |
| 71.0 | 361.0 | start | mono 11/400 | AXIS | −5 s | = |
| 180.8 | 361.0 | middle | mono 11/400 | AXIS | −4 s | = |
| 290.6 | 361.0 | middle | mono 11/400 | AXIS | −3 s | = |
| 400.4 | 361.0 | middle | mono 11/400 | AXIS | −2 s | = |
| 510.2 | 361.0 | middle | mono 11/400 | AXIS | −1 s | = |
| 620.0 | 361.0 | end | mono 11/400 | AXIS | now | ahora |
| 776.0 | 67.0 | middle | sans 11.5/500 | S_INK | Soft · Knee 3 dB | Suave · Transición 3 dB |
| 729.0 | 213.0 | middle | mono 11/400 | AXIS | −24 | = |
| 774.6 | 213.0 | middle | mono 11/400 | AXIS | −12 | = |
| 719.0 | 154.4 | end | mono 11/400 | AXIS | −12 | = |
| 824.2 | 213.0 | middle | mono 11/400 | AXIS | 0 | = |
| 719.0 | 104.8 | end | mono 11/400 | AXIS | 0 | = |
| 692.0 | 242.0 | start | sans 11/600 +0.02em | DIM | CUT NOW | CORTE AHORA |
| 840.0 | 242.0 | end | mono 12.5/600 | RED_T | 5.2 | = |
| 844.0 | 242.0 | start | sans 11/500 | DIM | dB | = |
| 692.0 | 267.0 | start | sans 11/600 +0.02em | DIM | CLIPPED | RECORTADO |
| 840.0 | 267.0 | end | mono 12.5/500 | INK | 18.0 | = |
| 844.0 | 267.0 | start | sans 11/500 | DIM | % | = |
| 692.0 | 292.0 | start | sans 11/600 +0.02em | DIM | OVERS IN | SOBREPICOS |
| 840.0 | 292.0 | end | mono 12.5/500 | INK | 42 | = |
| 844.0 | 292.0 | start | sans 11/500 | DIM | /s | = |
| 692.0 | 317.0 | start | sans 11/600 +0.02em | DIM | GUARD | PROTECCIÓN TP |
| 840.0 | 317.0 | end | mono 12.5/500 | INK | 0.10 | = |
| 844.0 | 317.0 | start | sans 11/500 | DIM | dB | = |
| 900.0 | 72.5 | middle | mono 11/500 | DIM | 0 | = |
| 900.0 | 106.5 | middle | mono 11/500 | DIM | −6 | = |
| 900.0 | 140.5 | middle | mono 11/500 | DIM | −12 | = |
| 900.0 | 208.5 | middle | mono 11/500 | DIM | −24 | = |
| 900.0 | 276.5 | middle | mono 11/500 | DIM | −36 | = |
| 880.0 | 324.0 | middle | sans 11/600 | LABEL | IN | ENT. |
| 920.0 | 324.0 | middle | sans 11/600 | LABEL | OUT | SAL. |
| 957.0 | 324.0 | middle | sans 11/600 | LABEL | CUT | CORTE |
| 769.6 (es 768.5) | 356.3 | start | sans 15/600 | LABEL | Δ | = |
| 786.6 (es 785.5) | 355.3 | start | sans 12/600 | LABEL | Listen to difference | Escuchar diferencia |
| 32.0 | 400.2 | start | sans 12/600 +0.14em | LABEL | INPUT | ENTRADA |
| 96.9 | 424.0 | middle | sans 12.5/600 +0.14em | LABEL | DRIVE | EMPUJE |
| 45.3 | 549.7 | middle | mono 11/500 | SCALE | −12 | = |
| 48.6 | 451.6 | middle | mono 11/500 | SCALE | 0 | = |
| 146.7 | 448.3 | middle | mono 11/500 | SCALE | +12 | = |
| 146.7 | 549.7 | middle | mono 11/500 | SCALE | +24 | = |
| 70.9 | 577.9 | start | mono 14/500 | INK | +4.0 | = |
| 107.5 | 577.9 | start | sans 11/500 | DIM | dB | = |
| 208.2 | 424.0 | middle | sans 11.5/600 +0.04em | LABEL | GAIN MATCH | IGUALAR NIVEL |
| 208.3 | 457.0 | middle | sans 11.5/600 +0.05em | DIM | ON | SÍ |
| 208.3 | 541.0 | middle | sans 11.5/600 +0.05em | ACC_T | OFF | NO |
| 294.0 | 400.2 | start | sans 12/600 +0.14em | LABEL | SHAPE | FORMA |
| 362.6 | 424.0 | middle | sans 11.5/600 +0.10em | LABEL | CURVE | CURVA |
| 326.0 | 481.0 | end | sans 11.5/600 +0.05em | DIM | HARD | DURA |
| 362.3 | 457.0 | middle | sans 11.5/600 +0.05em | ACC_T | SOFT | SUAVE |
| 398.0 | 481.0 | start | sans 11.5/600 +0.05em | DIM | ANALOG | ANALÓGICA |
| 518.6 | 424.0 | middle | sans 11.5/600 +0.10em | LABEL | KNEE | TRANSICIÓN |
| 481.9 | 535.1 | middle | mono 11/500 | SCALE | 0 | = |
| 518.0 | 448.9 | middle | mono 11/500 | SCALE | 6 | = |
| 555.8 | 536.8 | middle | mono 11/500 | SCALE | 12 | = |
| 498.0 | 577.5 | start | mono 13/500 | INK | 3.0 | = |
| 524.4 | 577.5 | start | sans 11/500 | DIM | dB | = |
| 630.2 | 424.0 | middle | sans 11.5/600 +0.04em | LABEL | OVERSAMPLING | SOBREMUESTREO |
| 630.0 | 462.0 | middle | mono 12/500 | LABEL | 16× | = |
| 630.0 | 489.6 | middle | mono 12/600 | #1e1206; Paper #ffffff | 8× | = |
| 630.0 | 517.2 | middle | mono 12/500 | LABEL | 4× | = |
| 630.0 | 544.8 | middle | mono 12/500 | LABEL | 2× | = |
| 630.0 | 572.4 | middle | mono 12/500 | LABEL | 1× | = |
| 722.0 | 400.2 | start | sans 12/600 +0.14em | LABEL | OUTPUT | SALIDA |
| 768.9 | 424.0 | middle | sans 12.5/600 +0.14em | LABEL | CEILING | TECHO |
| 723.6 | 543.4 | middle | mono 11/500 | SCALE | −24 | = |
| 768.0 | 441.9 | middle | mono 11/500 | SCALE | −12 | = |
| 809.1 | 540.1 | middle | mono 11/500 | SCALE | 0 | = |
| 742.9 | 577.9 | start | mono 14/500 | INK | −0.5 | = |
| 779.5 | 577.9 | start | sans 11/500 | DIM | dB | = |
| 855.1 | 424.0 | middle | sans 11.5/600 +0.02em | LABEL | TRUE PEAK | PICO REAL |
| 855.3 | 457.0 | middle | sans 11.5/600 +0.05em | ACC_T | ON | SÍ |
| 855.3 | 541.0 | middle | sans 11.5/600 +0.05em | DIM | OFF | NO |
| 931.6 | 424.0 | middle | sans 11.5/600 +0.10em | LABEL | OUTPUT | SALIDA |
| 895.8 | 534.2 | middle | mono 11/500 | SCALE | −24 | = |
| 931.0 | 454.9 | middle | mono 11/500 | SCALE | 0 | = |
| 966.2 | 534.2 | middle | mono 11/500 | SCALE | +24 | = |
| 911.0 | 577.5 | start | mono 13/500 | INK | 0.0 | = |
| 937.4 | 577.5 | start | sans 11/500 | DIM | dB | = |
<!-- /words -->

## Colours

`SHELL_*`, `BAR` and `FOOT` dress the header and footer, which the frame draws: keep the unit's
present ones.

"new" = not in `kit/skin/boards_tonsor.rs`; add it through `tools/design/r51faces/gen_rust.py`, never by
hand.

<!-- colours -->
| board | Slate | Night | Paper | token today |
|---|---|---|---|---|
| SCOPE_T | #17120f | #17120f | #17120f | new |
| SCOPE_B | #0b0908 | #0b0908 | #0b0908 | `scope` |
| GRID | #2f241b | #2f241b | #2f241b | new |
| GRID_HI | #56412e | #56412e | #56412e | new |
| AXIS | #b39b86 | #b39b86 | #b39b86 | new |
| S_INK | #eadfd6 | #eadfd6 | #eadfd6 | new |
| ORANGE | #ff9a3d | #ff9a3d | #ff9a3d | `acc_d` |
| RED | #ff5a48 | #ff5a48 | #ff5a48 | `red` |
| STEEL | #ffe2c0 | #ffe2c0 | #ffe2c0 | new |
| BODY | #a2928a | #a2928a | #a2928a | `in_fill` |
| CARBON[0] | #1d1a19 | #100e0d | #d3cfc9 | new |
| CARBON[1] | #151312 | #0b0a09 | #c9c4bd | new |
| CARBON[2] | #2a2624 | #191615 | #dcd8d3 | new |
| CARBON[3] | #0f0d0c | #060505 | #bdb7b0 | new |
| CARD | #282322 | #1a1716 | #ebe7e2 | new |
| EDGE | #070606 | #000000 | #a39b93 | `edge` |
| ACC | #ff9a3d | #ff9a3d | #9a4704 | `acc` |
| ACC_T | #ff9a3d | #ff9a3d | #733100 | `acc_t` |
| RED_T | #ff7a6b | #ff7a6b | #a8231a | new |
| INK | #f4eee9 | #efe9e4 | #1d1815 | new |
| LABEL | #e0d5cd | #d6cbc3 | #3a322d | new |
| DIM | #ab9e95 | #a2958c | #4e4640 | `dim` |
| LEGEND | #cdbba8 | #b9a896 | #5c524b | `legend` |
| WELL | #0a0908 | #060505 | #fbf9f6 | new |
| WELL_EDGE | #000000 | #000000 | #8a8179 | `well_edge` |
| SCALE | #c4b6aa | #b3a59a | #4f463f | new |
| BTN[0] | #433b38 | #332d2a | #fbf9f6 | new |
| BTN[1] | #262120 | #1b1716 | #d8d3cc | new |
| BASE | #1a1716 | #0d0c0b | #cec9c3 | new |
| FOOT | #1b1817 | #0f0d0c | #efebe6 | new |
| SHELL_INK | #e4dbd4 | #d8cec6 | #2b2622 | new |
| SHELL_DIM | #b9ada4 | #a89c93 | #4f4741 | new |
| SHELL_WELL | #0f0d0c | #080706 | #dbd6d0 | new |
| SHELL_EDGE | #0a0808 | #000000 | #aea69e | new |
| GLOW (number) | 0 | 2.2 | 0 | |
| LEG (number) | 0.62 | 0.6 | 0.85 | |
| SHADE (number) | 0.4 | 0.55 | 0.15 | |
<!-- /colours -->
