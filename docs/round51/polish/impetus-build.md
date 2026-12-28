# Impetus — build sheet (round 51, polish)

Board: `impetus-slate.png` (and night, paper, es, paper-es; `impetus-split.png` = Lows only, keyed from
another strip, difference heard). Drawn by `tools/design/r51polish/impetus.py`: where this sheet and
the script differ, the script is right. Views to change: `impetus.rs`, `impetus_knobs.rs` in
`crates/cantus-ui/src/views/fx/`. **One small telemetry addition is needed** (below).

## Coordinates

Points of a 1000 × 640 window. Change `Map::window(body)` to **`board::Map::of(body)`** and use every
number as written.

## The glass

Bezel 16,40 780×264 r 8. Two windows, one set of level lines through both.

| Part | A test hit | Live, 3 seconds |
|---|---|---|
| Window | 23,47 458×250 r 4 | 487,47 302×250 r 4 |
| Plot x | 71–469; the hit starts at **85** | 499–777 |
| Heading and legend | baseline 66 | baseline 66 |
| Level | y 80 (top) to 200 (zero), height ∝ √(v/full) | the same |
| Row of names | baseline 217 | baseline 217 |
| Gain | middle y 250, ±24 pt | the same |
| Time | ticks 278–281, words baseline 292 | the same |

- `full` = 1.06 × the largest of 1.0 and every peak drawn in either window.
- dB lines: 0, −24, −12, −6, +12, +24, +6 in that order of importance; one is drawn if it is 11 pt or
  more from those already drawn, 9 pt from the zero line and 3 from the top.
- Gain scale: the first of 6, 12, 18, 24 that holds the largest gain drawn in either window.
- Test hit's time axis: x ∝ √(ms/400). Marks 0 10 50 100 200 400 ms.

### What each part shows

| Part | Reading |
|---|---|
| Test hit, grey body | `hit_sample`: a clean level, 1 ms raised-cosine rise from 0, times `0.50·e^(−t/16 ms) + 0.38·e^(−t/140 ms)`; no wave under it, no noise |
| Its lime line | that level × the gain of the real `Diff` + `gain_db`. Output left out; band taken as Full (it stands for what the chosen band hears) |
| Lime / violet areas | what is added / taken away, between the two |
| Gain row | the same gain in dB, lime up, violet down |
| ATTACK +n dB | rise of the peak, out over in |
| SUSTAIN −n dB | the extreme gain past 3/8 of the axis (56 ms) |
| Speed, Length marks | the parameters; faint tint from the start of the hit to each |
| Live, grey body | the history's input peak, a column per 512 samples (281 columns at 48 kHz) |
| Live, lime line | **the output peak per column — not published today** |
| Live, gain row | the history's largest and smallest gain per column |
| Gain, most / least | `tel::GAIN_MAX`, `tel::GAIN_MIN`: now, held about 50 ms |

The hit is 241 points at t = 400 ms·(k/240)²; compute it when a parameter changes, not each frame.

### The telemetry to add

Today a history column is [input peak, largest gain, smallest gain] in slots 16–63: 3 × 16, all full.
The output must be measured, not inferred: input × gain is wrong when a band is split (the gain
acts on that band only) and at a leap (the peak and the gain extreme may be different samples).

Publish **4 readings × 12 columns** for Impetus, the fourth being the larger of |L| and |R| after the
shaping, **before** Output's gain and **before** the Δ swap. It fits the same 48 slots; 12 columns
last 128 ms at 48 kHz, 64 ms at 96 kHz, longer than a frame. `dynfx_meter`'s layout is shared: make
the size a parameter or give Impetus its own; the other units' columns must not move. No sound changes.

## Output plate

806,40 178×264 r 6. Meters x 820 and 864, y 60, 12×156, 31 segments; height = 1 − (min(48, −dB)/48)^0.72;
top segment red, next four yellow. Scale words centred between them. Output knob c 929,127 r 26, well
894,181 70×22. Listen to difference: key 820,254 150×34.

## The controls

| Control | Place |
|---|---|
| Hero plates | 16,314 and 650,314, 334×290 |
| Attack, Sustain | c 142,455 and 858,455, r 74, 21 ticks, arc from 0 at the top; wells 104×30 at y 560, value mono 20 in the control's own colour |
| Ways | Softer/Harder and Shorter/Longer beside the wells, 62 pt from the centre, baseline 579 |
| Speed, Length | c 294,455 and 706,455, r 26; wells 74×22 at y 501 |
| Middle plate | 360,314 280×290 |
| Band | three keys from 376,352, 28 high, gap 6 |
| Crossover | c 500,455 r 26; well 74×22 at y 501 |
| Detect from | field 376,560 248×30 r 4; lamp r 3.6 at 391,575 lit by `tel::KEYED` |

Scale words are 14.5 pt (hero 19) past the knob, plus their own half size, and 6 pt clear of the
next one. **One law of colour**: lime adds, violet takes away, whichever knob does it; Speed takes
Attack's colour of the moment, Length takes Sustain's.

## New strings

| Key | English | Spanish |
|---|---|---|
| `face.impetus.test_hit` | A test hit | Golpe de prueba |
| `face.impetus.live` | Live, 3 seconds | En vivo, 3 segundos |
| `face.impetus.most_least` | Gain, most / least | Ganancia, máx. / mín. |
| `face.impetus.gain_short` | Gain | Gan. |
| `face.impetus.now` | now | ahora |
| `face.impetus.softer`, `.harder` | Softer, Harder | Suave, Duro |
| `face.impetus.shorter`, `.longer` | Shorter, Longer | Corto, Largo |

`face.impetus.hit` retires. The badge on the live window **keeps** `face.impetus.delta_badge` (You hear
only the change / Oyes solo el cambio); the board's own wording there is a stand-in, and it fits.

## Tests that change

- `fx_impetus.rs::the_hit_drawn_is_the_hit_played`: new hit, new length and point count, onset at 0.
  Hold instead: the drawn gain equals `Diff` + `gain_db` run sample by sample on the same level.
- `fx_impetus.rs::the_history_keeps_every_column` and `dynfx_meter`'s own tests: the 4 × 12 layout.
  Add: with band Lows, the published output peak equals the block's real peak before Output.
- `impetus_face_e2e`: `hits.*` keep their names; `delta_box` is now the output plate and still holds
  the key; "Change" is still on the glass.
- `faces_words_fit` (impetus), `boards_tests::impetus_inks_hold`: new places, new tokens.
- Golden hashes do **not** move: telemetry only.

## Edge cases, decided

- **Attack and Sustain 0 %**: the lines coincide, no areas, gain row flat, no ATTACK/SUSTAIN readings;
  `impetus.idle` goes in the test hit's gain row, baseline 241, centred.
- **Speed and Length close** (50 ms and 20 ms): the second name waits 12 pt past the first; it moves
  to the left of its mark at the right edge. Length over 400 ms: its mark stays at the edge.
- **Gain over ±24 dB**: the unit clamps there; so does the scale.
- **Band Full**: Crossover dimmed (scale, name, value), still turnable; its tip says why
  (`impetus.xover.idle`). Lows: arc from the left. Highs: arc from the right.
- **Detect from a strip**: its name cut with an ellipsis at x 598; lamp dark when nothing arrives.
- **Difference on**: key lit, badge on; the live picture still shows in and shaped output.
- **Silence**: the live window is flat and `0.0 / 0.0 dB`; the test hit stays, it needs no sound.
- **Bypass**: only the header's lamp changes; controls work, the live window runs out to flat.
- **Other sample rates**: a column is always 512 samples; keep three seconds by count of columns.

## Every word

Example values are the board's state. "from" is the SVG anchor. Header and footer are the frame's.

<!-- words -->
| x | baseline | from | type | colour | English | Spanish |
|---|---|---|---|---|---|---|
| 63.0 | 150.4 | end | mono 11/400 | G_DIM | 0 | = |
| 63.0 | 97.2 | end | mono 11/400 | G_DIM | +12 | = |
| 63.0 | 177.2 | end | mono 11/400 | G_DIM | −12 | = |
| 63.0 | 190.6 | end | mono 11/400 | G_DIM | −24 | = |
| 63.0 | 166.1 | end | mono 11/400 | G_DIM | −6 | = |
| 63.0 | 217.0 | end | sans 11/600 +0.04em | G_DIM | GAIN | GAN. |
| 63.0 | 230.0 | end | mono 11/400 | G_DIM | +18 | = |
| 63.0 | 278.0 | end | mono 11/400 | G_DIM | −18 | = |
| 63.0 | 254.0 | end | mono 11/400 | G_DIM | 0 | = |
| 154.7 | 217.0 | start | sans 11/600 +0.06em | LIME | SPEED | RAPIDEZ |
| 378.8 | 217.0 | start | sans 11/600 +0.06em | VIOLET | LENGTH | DURACIÓN |
| 85.0 | 292.0 | middle | mono 11/400 | G_DIM | 0 | = |
| 145.7 | 292.0 | middle | mono 11/400 | G_DIM | 10 | = |
| 220.8 | 292.0 | middle | mono 11/400 | G_DIM | 50 | = |
| 277.0 | 292.0 | middle | mono 11/400 | G_DIM | 100 | = |
| 356.5 | 292.0 | middle | mono 11/400 | G_DIM | 200 | = |
| 469.0 | 292.0 | end | mono 11/400 | G_DIM | 400 ms | = |
| 93.0 | 267.0 | start | sans 11/600 +0.06em | LIME | ATTACK | ATAQUE |
| 145.3 (es 146.4) | 267.0 | start | mono 11.5/500 | G_INK | +14.4 dB | = |
| 362.4 (es 346.3) | 241.0 | start | sans 11/600 +0.06em | VIOLET | SUSTAIN | SOSTENIDO |
| 420.7 | 241.0 | start | mono 11.5/500 | G_INK | −7.1 dB | = |
| 35.0 | 66.0 | start | sans 11.5/600 +0.10em | G_DIM | A TEST HIT | GOLPE DE PRUEBA |
| 430.2 (es 429.8) | 66.0 | start | sans 11.5/500 | #dfe3d6 | Change | Cambio |
| 377.5 (es 364.3) | 66.0 | start | sans 11.5/500 | #dfe3d6 | Out | Salida |
| 332.4 (es 289.9) | 66.0 | start | sans 11.5/500 | #dfe3d6 | In | Entrada |
| 499.0 | 66.0 | start | sans 11.5/600 +0.10em | G_DIM | LIVE, 3 SECONDS | EN VIVO, 3 SEGUNDOS |
| 777.0 | 217.0 | end | mono 11.5/500 | G_INK | 0.0 / −5.0 dB | = |
| 499.0 | 217.0 | start | sans 11/500 | G_DIM | Gain, most / least | Ganancia, máx. / mín. |
| 499.0 | 292.0 | start | mono 11/400 | G_DIM | −3 s | = |
| 591.7 | 292.0 | middle | mono 11/400 | G_DIM | −2 s | = |
| 684.3 | 292.0 | middle | mono 11/400 | G_DIM | −1 s | = |
| 777.0 | 292.0 | end | mono 11/400 | G_DIM | now | ahora |
| 826.2 | 233.0 | middle | sans 11/600 +0.04em | LABEL | IN | ENT. |
| 870.2 | 233.0 | middle | sans 11/600 +0.04em | LABEL | OUT | SAL. |
| 848.0 | 69.0 | middle | mono 11/500 | DIM | 0 | = |
| 848.0 | 100.0 | middle | mono 11/500 | DIM | −6 | = |
| 848.0 | 122.0 | middle | mono 11/500 | DIM | −12 | = |
| 848.0 | 158.3 | middle | mono 11/500 | DIM | −24 | = |
| 848.0 | 216.0 | middle | mono 11/500 | DIM | −48 | = |
| 929.7 | 69.0 | middle | sans 11.5/600 +0.12em | LABEL | OUTPUT | SALIDA |
| 893.1 | 166.9 | middle | mono 11/500 | SCALE | −24 | = |
| 929.0 | 85.8 | middle | mono 11/500 | SCALE | 0 | = |
| 964.9 | 166.9 | middle | mono 11/500 | SCALE | +24 | = |
| 905.1 | 196.6 | start | mono 13/500 | INK | −2.8 | = |
| 939.3 | 196.6 | start | sans 11/500 | DIM | dB | = |
| 834.8 (es 833.8) | 276.3 | start | sans 15/600 | LABEL | Δ | = |
| 851.9 (es 850.8) | 275.2 | start | sans 11.5/600 | LABEL | Listen to difference | Escuchar diferencia |
| 143.5 | 343.0 | middle | sans 15/600 +0.20em | LABEL | ATTACK | ATAQUE |
| 66.5 | 534.8 | middle | mono 12/500 | SCALE | −100 | = |
| 45.1 | 419.2 | middle | mono 12/500 | SCALE | −50 | = |
| 142.0 | 361.3 | middle | mono 12/500 | SCALE | 0 | = |
| 238.9 | 419.2 | middle | mono 12/500 | SCALE | +50 | = |
| 217.5 | 534.8 | middle | mono 12/500 | SCALE | +100 | = |
| 116.0 | 582.0 | start | mono 20/500 | ACC_T | +60 | = |
| 155.0 | 582.0 | start | sans 14/500 | #b4dc65; Paper #456218 | % | = |
| 80.0 | 579.0 | end | sans 11/600 +0.08em | DIM | SOFTER | SUAVE |
| 204.0 | 579.0 | start | sans 11/600 +0.08em | DIM | HARDER | DURO |
| 294.7 | 402.0 | middle | sans 11.5/600 +0.12em | LABEL | SPEED | RAPIDEZ |
| 261.4 | 491.6 | middle | mono 11/500 | SCALE | 1 | = |
| 328.2 | 493.2 | middle | mono 11/500 | SCALE | 50 | = |
| 269.4 | 516.5 | start | mono 13/500 | INK | 10.0 | = |
| 303.6 | 516.5 | start | sans 11/500 | DIM | ms | = |
| 500.7 | 342.0 | middle | sans 11.5/600 +0.12em | LABEL | BAND | BANDA |
| 405.3 (es 402.1) | 370.2 | start | sans 11.5/600 | #1a220c | Full | Toda |
| 484.8 (es 480.1) | 370.2 | start | sans 11.5/600 | LABEL | Highs | Agudos |
| 570.9 (es 566.0) | 370.2 | start | sans 11.5/600 | LABEL | Lows | Graves |
| 500.7 | 402.0 | middle | sans 11.5/600 +0.12em | DIM | CROSSOVER | CRUCE |
| 465.8 | 493.2 | middle | mono 11/500 | SCALE_DIM | 40 | = |
| 534.2 | 493.2 | middle | mono 11/500 | SCALE_DIM | 8k | = |
| 480.4 | 516.5 | start | mono 13/500 | DIM | 200 | = |
| 506.8 | 516.5 | start | sans 11/500 | DIM | Hz | = |
| 500.7 | 551.0 | middle | sans 11.5/600 +0.12em | LABEL | DETECT FROM | DETECTAR EN |
| 388.0 | 579.2 | start | sans 12.5/500 | INK | Its own signal | Su propia señal |
| 859.5 | 343.0 | middle | sans 15/600 +0.20em | LABEL | SUSTAIN | SOSTENIDO |
| 782.5 | 534.8 | middle | mono 12/500 | SCALE | −100 | = |
| 761.1 | 419.2 | middle | mono 12/500 | SCALE | −50 | = |
| 858.0 | 361.3 | middle | mono 12/500 | SCALE | 0 | = |
| 954.9 | 419.2 | middle | mono 12/500 | SCALE | +50 | = |
| 933.5 | 534.8 | middle | mono 12/500 | SCALE | +100 | = |
| 832.0 | 582.0 | start | mono 20/500 | SUS_T | −40 | = |
| 871.0 | 582.0 | start | sans 14/500 | #caa6e2; Paper #653f8a | % | = |
| 796.0 | 579.0 | end | sans 11/600 +0.08em | DIM | SHORTER | CORTO |
| 920.0 | 579.0 | start | sans 11/600 +0.08em | DIM | LONGER | LARGO |
| 706.7 | 402.0 | middle | sans 11.5/600 +0.12em | LABEL | LENGTH | DURACIÓN |
| 671.8 | 493.2 | middle | mono 11/500 | SCALE | 20 | = |
| 740.2 | 493.2 | middle | mono 11/500 | SCALE | 1k | = |
| 685.3 | 516.5 | start | mono 13/500 | INK | 220 | = |
| 711.7 | 516.5 | start | sans 11/500 | DIM | ms | = |
<!-- /words -->

## Colours

`SHELL_*`, `BAR` and `FOOT` dress the header and footer, which the frame draws: keep the unit's
present ones.

"new" = not in `kit/skin/boards_impetus.rs`; add it through `tools/design/r51faces/gen_rust.py`,
never by hand.

<!-- colours -->
| board | Slate | Night | Paper | token today |
|---|---|---|---|---|
| GLASS_T | #171c17 | #171c17 | #171c17 | new |
| GLASS_B | #0a0d0b | #0a0d0b | #0a0d0b | `glass_b` |
| GRID | #27322b | #27322b | #27322b | `grid` |
| G_DIM | #a8ad9e | #a8ad9e | #a8ad9e | `g_dim` |
| G_INK | #f1f4ea | #f1f4ea | #f1f4ea | `g_ink` |
| LIME | #b9f04d | #b9f04d | #b9f04d | `acc_d` |
| VIOLET | #d9a3ff | #d9a3ff | #d9a3ff | `sus_d` |
| BODY | #8d9486 | #8d9486 | #8d9486 | new |
| VINYL[0] | #2b2d27 | #171813 | #c9c7b0 | new |
| VINYL[1] | #3a3d34 | #262820 | #dbd9c6 | new |
| VINYL[2] | #1a1c17 | #0b0c09 | #a9a78e | new |
| PLATE | #34362f | #22241d | #e6e5d7 | new |
| EDGE | #0b0c0a | #000000 | #8c8a76 | `edge` |
| ACC | #b9f04d | #b9f04d | #4d7a00 | `acc` |
| SUS | #d9a3ff | #d9a3ff | #7d45b8 | `sus` |
| ACC_T | #b9f04d | #b9f04d | #3d6400 | `acc_t` |
| SUS_T | #d9a3ff | #d9a3ff | #6a32a3 | `sus_t` |
| INK | #f1f4ea | #eef1e7 | #1c1e17 | `ink` |
| LABEL | #dfe3d6 | #d6dacd | #33362c | `label` |
| DIM | #a8ad9e | #a0a596 | #585c4f | `dim` |
| SCALE | #e9ecdf | #e2e5d8 | #2b2d26 | `scale` |
| SCALE_DIM | #a8ad9e | #949989 | #5a5e53 | `scale_dim` |
| WELL | #0b0c0a | #070806 | #fafaf3 | new |
| WELL_EDGE | #000000 | #000000 | #86846f | `well_edge` |
| BTN[0] | #474a40 | #383a31 | #f7f7ee | new |
| BTN[1] | #272922 | #1c1e18 | #d6d5c4 | new |
| FOOT | #24261f | #12130f | #eeeee4 | new |
| SHELL_INK | #e2e5d8 | #d6dacd | #2a2d25 | new |
| SHELL_DIM | #b9beaf | #a6ab9b | #4d5145 | new |
| SHELL_WELL | #171914 | #0b0c09 | #dcdbc9 | new |
| SHELL_EDGE | #0c0d0a | #000000 | #aeac97 | new |
| GLOW (number) | 0 | 2.2 | 0 | |
| PIN (number) | 0.26 | 0.2 | 0.34 | |
| SHADE (number) | 0.4 | 0.55 | 0.16 | |
<!-- /colours -->
