# Delay — build sheet (round 51, polish)

Board: `delay-slate.png` (and night, paper, es, paper-es; `delay-free.png` = clock free, both sides,
song stopped; `delay-glyphs.png` = every note glyph). Drawn by `tools/design/r51polish/delay.py`:
where this sheet and the script differ, the script is right; every shape here is a function there.
View to change: `crates/cantus-ui/src/views/fx/delay_tape.rs`. Nothing changes in the engine.

## Coordinates

Points of a 1000 × 640 window, header and footer included. The face uses `Map::window(body)` today;
change to **`board::Map::of(body)`** (28 header, 588 body) and every number below is used as written.
All pictures are 200 %.

## The screen

| Part | Rect or place |
|---|---|
| Glass | 24,46 952×316 r 7.5; black rim −1, bezel −6 (r 10.5), nickel trim −8 (r 12) |
| Time axis | x 84 (0 s) to 930 (span); `X(t) = 84 + 846·t/span`, span = `span_for` |
| Lanes | 0 dB left y 94, middle y 175, 0 dB right y 256; height of a level = 81·(1 + dB/60), zero at −60 dB |
| Grid | a line per beat (bar lines brighter), beat ticks y 70–74; dB lines at 0, −20, −40, dashed 2-4 |
| Heads' row | y 261; the heads 16 wide, foot on the tape at 279.5 |
| Tape | 84,278 846×34; trace half height = 13.5·min(1, v)^0.78, mirrored about y 295 |
| Seconds | ticks 314–317, words baseline 329; step 0.5 s up to a 3 s span, else 1 s; past a 16 s span use the first step of 2, 5, 10, 20, 50 s that leaves 60 pt or more between words |
| NOW meters | x 953, 9 wide, one per lane: y 94–173 and 177–256 |
| Strip | rule y 334.5, words baseline 352, x 40 to 960 |
| Handles | Time: disc r 6 (halo 10) at (X(time), 94). Feedback: hollow disc r 5.6 at the 3rd repeat, upper lane. Hit rects ≥ 24×24 about them |

The Feedback word waits 18 pt past Time's value when the third repeat is closer than that; its
leader bends to it.

### What each part shows, and its reading (all published today)

| Part | Reading |
|---|---|
| Grey hit at 0 | the dry sound at 0 dB; still, a law and not a meter |
| Repeat n, rust body | level left after n passes: `20·log10(feedback)·(n−1)` dB |
| Coral body inside it | the same plus `(n−1)·pass_gain(tone, sr, 4000)` in dB |
| Pale body inside that | the same plus `(n−1)·pass_gain(tone, sr, 8000)` in dB |
| Shape of a hit | falls from its level as `(1−t)^1.75` over 0.93 of the time between repeats |
| How many | `repeats_heard`, or as many as fit in the span |
| Lit part of a stem | the level that repeat carries now: `heard_at(tape, now, n·time)` in dB + the repeat's level |
| NOW meters | `tel::ECHO_L`, `tel::ECHO_R`, on the lanes' own scale |
| Tape, pale trace | the input: `tape.heard` (`tel::IN`), age = distance from 0 |
| Tape, coral trace | what feedback wrote back: max over k ≥ 1 of `heard(age + k·time)·feedback^k` |
| Strip | `repeats_heard`; repeats × time; feedback in dB; `pass_gain` at 8 kHz in dB |

Ping-pong: odd repeats in the left lane, even in the right. Both: every repeat in both lanes, and
the line from the first repeat to the play head starts at the lower lane (y 256).

## The deck

Plate 16,380 968×227 r 7; screws r 3.8 at 11 pt from each corner. Sections 32–424, 452–742, 770–968,
rules between them at x 438 and 756, y 414–591.

| Control | Place |
|---|---|
| Note value (hero) | c 122,503 r 50; well 80,569 84×22, value mono 14. The nine bases printed, the chosen one lit |
| Clock | rocker 232,430 192×32, paddle half its width; the tempo at its caption's right end |
| Feel | three keys from x 232, y 496, 60×95, gap 6; glyph's head at +36, word +62, ms +80 |
| Feedback | c 536,501 r 38, marks 0 25 50 75 95 %, arc from 0; well 84 wide |
| Tone | c 674,501 r 30, log 200 Hz–20 kHz, arc **from the open end**: it shows what is taken off; well 84 |
| Mix | c 818,501 r 30; well 72 |
| Sides | vertical rocker 884,430 84×161: Ping-pong above, Both below, each with its small picture |

Wells y 569, 22 high. Marks: tick from r+6 to r+11.5, word centred at r+15 plus its own half size.
Arc at r+3.2, 3 wide. Knob layers (skirt, nickel band at 0.80 r, fluted cap 0.72 r, dish) in `knob()`.

**Clock free**: the caption reads Time, the dial is 1–2000 ms (log, marks 1 10 50 100 200 500 2000,
arc from 0), the well has ms. The feel keys lie flat: no fill, no edge, ink = the first step from
`PLATE` to `LABEL` that reads 4.6:1; only the choice Sync comes back to has a thin outline. They stay
live (a press turns the clock on, as today).

**Glyphs**: `note()` draws all nine bases with paths, no font. 1/64–1/8 flags, 1/4 none, 1/2 open
head, 1/1 no stem, 2/1 breve, 4/1 longa; Dotted adds the dot, Triplet the 3.

## New strings

| Key | English | Spanish |
|---|---|---|
| `face.delay.strip.each` | Each repeat | Cada una |
| `face.delay.strip.tone_at` | {db} dB at 8 kHz | {db} dB a 8 kHz |
| `face.delay.lows` | lows | graves |
| `face.delay.tape` | Tape | Cinta |
| `face.delay.rec` | Rec | Graba |
| `face.delay.play` | Play | Lee |
| `face.delay.now` | Now | Ahora |

Retire `face.delay.legend`, `.cross`, `.alike`: the picture says it. The board's other words exist.
Capitals are the type's (`caps`), not the string's.

## Tests that change

- `delay_face_e2e::the_tape_echo_reads_the_parameters…`: the legend assertion becomes the strip's
  tone in dB at 8 kHz; "Each side its own" and "Repeats cross sides" become "the lit word of the
  rocker", or the parameter alone. Searches for a time in ms now also match a feel key: look inside
  the glass. The drags stay: `hits.note`, `.feel`, `.clock`, `.sides` keep their meaning, with
  `sides` now one above the other.
- `…it_rests_when_the_sound_stops`: keep as it is. The tape moves on telemetry blocks only, so with
  no new block no frame is asked. Add: after the last sound has left the span, `live` is false even
  if silent blocks keep coming.
- `faces_words_fit` (delay) and `boards_tests` (delay's inks): new places and the new tokens below.
- `delay_window_e2e` wears Classic: untouched.
- New: strata heights against `pass_gain`; the glyph of each base differs from its neighbours'.

## Edge cases, decided

- **Feedback 0 %**: one repeat; the Feedback handle rests on the middle line under the third
  repeat's time; EACH REPEAT reads `−∞ dB`; no decay line.
- **Feedback 95 %**: draw only what fits in the span; the strip still tells the real count.
- **Tone 20 kHz**: the three bodies almost join; that is right. Tone 200 Hz: pale and coral are gone
  by the second repeat; skip a body at or under −59 dB.
- **Mix 0 %**: `delay.idle` takes the place of the three colour chips, right end of the strip.
- **Time longer than the unit holds**: `delay.tempo.held` in the same place; the picture uses the
  held time, the note dial keeps the note.
- **Tape longer than the memory** (`KEEP_S` 16.5 s): bare oxide past it; no invented history.
- **Repeats closer than 6 pt**: no dots on the stems; bodies and stems as usual.
- **Silence, song stopped**: bare oxide, dark meters, stems unlit; the hits stay (they are settings).
- **Bypass**: only the header's lamp changes; controls work and the live parts empty as in silence.
- **Strip too long** (Spanish, tails over 100 s): the gaps go from 20 to 12 pt before anything is cut.

## Every word

Example values are the board's state. "from" is the SVG anchor. Header and footer are the frame's.

<!-- words -->
| x | baseline | from | type | colour | English | Spanish |
|---|---|---|---|---|---|---|
| 84.5 | 64.0 | middle | mono 11/500 | PH_INK | 1.1 | = |
| 225.5 | 64.0 | middle | mono 11/500 | PH_DIM | 1.2 | = |
| 366.5 | 64.0 | middle | mono 11/500 | PH_DIM | 1.3 | = |
| 507.5 | 64.0 | middle | mono 11/500 | PH_DIM | 1.4 | = |
| 648.5 | 64.0 | middle | mono 11/500 | PH_INK | 2.1 | = |
| 789.5 | 64.0 | middle | mono 11/500 | PH_DIM | 2.2 | = |
| 930.5 | 64.0 | middle | mono 11/500 | PH_DIM | 2.3 | = |
| 32.0 | 64.0 | start | sans 11/600 | PH_DIM | BEAT | PULSO |
| 75.0 | 98.1 | end | mono 11/400 | PH_DIM | 0 | = |
| 75.0 | 125.1 | end | mono 11/400 | PH_DIM | −20 | = |
| 75.0 | 152.1 | end | mono 11/400 | PH_DIM | −40 | = |
| 75.0 | 260.1 | end | mono 11/400 | PH_DIM | 0 | = |
| 75.0 | 233.1 | end | mono 11/400 | PH_DIM | −20 | = |
| 75.0 | 206.1 | end | mono 11/400 | PH_DIM | −40 | = |
| 75.0 | 179.0 | end | sans 11/500 | PH_DIM | dB | = |
| 41.0 | 139.0 | middle | sans 13/600 | PH_INK | L | I |
| 41.0 | 220.0 | middle | sans 13/600 | PH_INK | R | D |
| 75.0 | 299.0 | end | sans 11/600 | PH_DIM | TAPE | CINTA |
| 99.0 | 273.0 | start | sans 11/600 +0.06em | PH_DIM | REC | GRABA |
| 203.8 | 273.0 | start | sans 11/600 +0.06em | PH_INK | PLAY | LEE |
| 84.0 | 329.0 | middle | mono 11/400 | PH_DIM | 0 | = |
| 225.0 | 329.0 | middle | mono 11/400 | PH_DIM | 0.5 s | = |
| 366.0 | 329.0 | middle | mono 11/400 | PH_DIM | 1.0 s | = |
| 507.0 | 329.0 | middle | mono 11/400 | PH_DIM | 1.5 s | = |
| 648.0 | 329.0 | middle | mono 11/400 | PH_DIM | 2.0 s | = |
| 789.0 | 329.0 | middle | mono 11/400 | PH_DIM | 2.5 s | = |
| 930.0 | 329.0 | middle | mono 11/400 | PH_DIM | 3.0 s | = |
| 83.0 | 87.0 | start | sans 11/600 +0.08em | PH_DIM | DRY | SECO |
| 201.8 | 87.0 | start | sans 11/600 +0.08em | PH_DIM | TIME | TIEMPO |
| 240.0 (es 256.6) | 87.0 | start | mono 12/500 | #ffffff | 1/8D · 375 ms | 1/8P · 375 ms |
| 409.2 | 87.0 | start | sans 11/600 +0.08em | PH_DIM | FEEDBACK | REALIM. |
| 480.7 (es 467.4) | 87.0 | start | mono 12/500 | #ffffff | 42 % | = |
| 966.0 | 87.0 | end | sans 11/600 | PH_DIM | NOW | AHORA |
| 40.0 | 352.0 | start | sans 11/600 +0.05em | PH_DIM | REPEATS HEARD | REPETICIONES OÍDAS |
| 140.9 (es 172.3) | 352.0 | start | mono 11.5/500 | PH_INK | 8 | = |
| 167.8 (es 199.2) | 352.0 | start | sans 11/600 +0.05em | PH_DIM | TAIL | COLA |
| 200.6 (es 235.8) | 352.0 | start | mono 11.5/500 | PH_INK | 3.00 s | = |
| 262.0 (es 297.2) | 352.0 | start | sans 11/600 +0.05em | PH_DIM | EACH REPEAT | CADA UNA |
| 347.3 (es 362.9) | 352.0 | start | mono 11.5/500 | PH_INK | −7.5 dB | = |
| 415.6 (es 431.2) | 352.0 | start | sans 11/600 +0.05em | PH_DIM | TONE PER REPEAT | TONO POR REPETICIÓN |
| 526.4 (es 571.3) | 352.0 | start | mono 11.5/500 | PH_INK | −5.8 dB at 8 kHz | −5.8 dB a 8 kHz |
| 932.1 | 352.0 | start | sans 11/500 | PH_INK | 8 kHz | = |
| 878.1 | 352.0 | start | sans 11/500 | PH_INK | 4 kHz | = |
| 829.1 (es 819.6) | 352.0 | start | sans 11/500 | PH_INK | lows | graves |
| 229.0 | 402.0 | middle | sans 12/600 +0.16em | ENGRAVE | TIME | TIEMPO |
| 598.0 | 402.0 | middle | sans 12/600 +0.16em | ENGRAVE | REPEATS | REPETICIONES |
| 870.0 | 402.0 | middle | sans 12/600 +0.16em | ENGRAVE | OUTPUT | SALIDA |
| 122.7 | 421.0 | middle | sans 11.5/600 +0.12em | LABEL | NOTE VALUE | FIGURA |
| 67.1 | 561.8 | middle | mono 11/500 | SCALE | 1/64 | = |
| 44.7 | 522.3 | middle | mono 11/500 | SCALE | 1/32 | = |
| 49.0 | 476.7 | middle | mono 11/500 | SCALE | 1/16 | = |
| 80.5 | 445.0 | middle | mono 11.5/600 | ACC_T | 1/8 | = |
| 122.0 | 437.3 | middle | mono 11/500 | SCALE | 1/4 | = |
| 163.3 | 445.1 | middle | mono 11/500 | SCALE | 1/2 | = |
| 192.1 | 477.9 | middle | mono 11/500 | SCALE | 1/1 | = |
| 196.2 | 521.7 | middle | mono 11/500 | SCALE | 2/1 | = |
| 175.2 | 560.2 | middle | mono 11/500 | SCALE | 4/1 | = |
| 105.2 | 584.9 | start | mono 14/500 | INK | 1/8D | 1/8P |
| 232.0 | 421.0 | start | sans 11.5/600 +0.12em | LABEL | CLOCK | RELOJ |
| 424.0 | 421.0 | end | mono 11/500 | DIM | 120 BPM | = |
| 280.0 | 450.0 | middle | sans 11.5/600 +0.06em | ROCK_DIM | FREE | LIBRE |
| 376.0 | 450.0 | middle | sans 11.5/600 +0.06em | ROCK_LIT | SYNC | TEMPO |
| 232.0 | 487.0 | start | sans 11.5/600 +0.12em | LABEL | FEEL | TIPO |
| 262.0 | 558.0 | middle | sans 11.5/600 | LABEL | Straight | Normal |
| 262.0 | 576.0 | middle | mono 11/500 | #d3b6ba; Paper #56383e | 250 ms | = |
| 328.0 | 558.0 | middle | sans 11.5/600 | KEY_ON | Dotted | Puntillo |
| 328.0 | 576.0 | middle | mono 11/500 | KEY_ON | 375 ms | = |
| 406.3 | 535.0 | middle | sans 11/600 | LABEL | 3 | = |
| 394.0 | 558.0 | middle | sans 11.5/600 | LABEL | Triplet | Tresillo |
| 394.0 | 576.0 | middle | mono 11/500 | #d3b6ba; Paper #56383e | 167 ms | = |
| 536.7 | 421.0 | middle | sans 11.5/600 +0.12em | LABEL | FEEDBACK | REALIMENTACIÓN |
| 494.6 | 546.4 | middle | mono 11/500 | SCALE | 0 | = |
| 481.2 | 478.2 | middle | mono 11/500 | SCALE | 25 | = |
| 543.2 | 447.0 | middle | mono 11/500 | SCALE | 50 | = |
| 595.1 | 492.6 | middle | mono 11/500 | SCALE | 75 | = |
| 579.1 | 548.0 | middle | mono 11/500 | SCALE | 95 | = |
| 521.0 | 584.9 | start | mono 14/500 | INK | 42 | = |
| 540.8 | 584.9 | start | sans 11/500 | DIM | % | = |
| 674.7 | 421.0 | middle | sans 11.5/600 +0.12em | LABEL | TONE | TONO |
| 634.9 | 544.0 | middle | mono 11/500 | SCALE | 200 | = |
| 639.6 | 464.9 | middle | mono 11/500 | SCALE | 1k | = |
| 716.8 | 473.6 | middle | mono 11/500 | SCALE | 5k | = |
| 713.1 | 544.0 | middle | mono 11/500 | SCALE | 20k | = |
| 650.5 | 584.9 | start | mono 14/500 | INK | 4.5 | = |
| 678.8 | 584.9 | start | sans 11/500 | DIM | kHz | = |
| 818.7 | 421.0 | middle | sans 11.5/600 +0.12em | LABEL | MIX | MEZCLA |
| 782.2 | 540.7 | middle | mono 11/500 | SCALE | 0 | = |
| 818.0 | 455.3 | middle | mono 11/500 | SCALE | 50 | = |
| 857.1 | 544.0 | middle | mono 11/500 | SCALE | 100 | = |
| 803.0 | 584.9 | start | mono 14/500 | INK | 20 | = |
| 822.8 | 584.9 | start | sans 11/500 | DIM | % | = |
| 926.7 | 421.0 | middle | sans 11.5/600 +0.12em | LABEL | SIDES | LADOS |
| 926.0 | 493.2 | middle | sans 11/600 +0.03em | ROCK_LIT | PING-PONG | = |
| 926.0 | 573.8 | middle | sans 11/600 +0.03em | ROCK_DIM | BOTH | AMBOS |
<!-- /words -->

## Colours

`SHELL_*`, `BAR` and `FOOT` dress the header and footer, which the frame draws: keep the unit's
present ones.

`mix()` of these gives every shade in the script. "new" = not in `kit/skin/boards_delay.rs`; add it
through `tools/design/r51faces2/gen_rust2.py`, never by hand.

<!-- colours -->
| board | Slate | Night | Paper | token today |
|---|---|---|---|---|
| SCREEN | #120709 | #120709 | #120709 | `screen` |
| GLASS_HI | #210d11 | #210d11 | #210d11 | new |
| GRID | #36191e | #36191e | #36191e | new |
| GRID_HI | #5a2a32 | #5a2a32 | #5a2a32 | `grid_hi` |
| CORAL | #ff7d8e | #ff7d8e | #ff7d8e | `coral` |
| RUST | #c96f4e | #c96f4e | #c96f4e | new |
| HOT | #ffd3d8 | #ffd3d8 | #ffd3d8 | new |
| PH_INK | #f6dfe1 | #f6dfe1 | #f6dfe1 | `ph_ink` |
| PH_DIM | #c79aa0 | #c79aa0 | #c79aa0 | `ph_dim` |
| DRY | #eadadb | #eadadb | #eadadb | new |
| OXIDE[0] | #4a2a20 | #4a2a20 | #4a2a20 | new |
| OXIDE[1] | #38201a | #38201a | #38201a | new |
| OXIDE[2] | #241310 | #241310 | #241310 | new |
| ROCK | #1c1013 | #1c1013 | #1c1013 | `rock` |
| ROCK_DIM | #b9979c | #b9979c | #b9979c | `rock_dim` |
| ROCK_LIT | #ffb3bd | #ffb3bd | #ffb3bd | `rock_lit` |
| VINYL[0] | #3b2226 | #190c0f | #dbc8c8 | new |
| VINYL[1] | #4d2e34 | #2a171b | #e8dada | new |
| VINYL[2] | #261418 | #0b0506 | #bfa8a9 | new |
| PLATE | #26161b | #13090b | #f0e6e5 | `plate` |
| PLATE_EDGE | #0c0507 | #000000 | #a68e90 | `plate_edge` |
| ENGRAVE | #e6c9cc | #d9bcc0 | #5a2f36 | `engrave` |
| LABEL | #ecd6d8 | #e4cdd0 | #3d2227 | `label` |
| DIM | #bf9ca1 | #b0919a | #6b4a50 | `dim` |
| INK | #fbeff0 | #f6eaeb | #24100f | `ink` |
| ACC | #ff7d8e | #ff7d8e | #b3263e | `acc` |
| ACC_T | #ff9aa7 | #ff8d9c | #9e1d33 | new |
| WELL | #0d0608 | #080304 | #fcf9f8 | `well` |
| WELL_EDGE | #000000 | #000000 | #9c8487 | `well_edge` |
| SKIRT | #1b1215 | #170d10 | #1f1518 | new |
| SCALE | #cfaeb2 | #c0a0a5 | #5a3a40 | `scale` |
| RULE | #6a3d45 | #55303a | #b89a9e | `rule` |
| KEY | #36222a | #2a181e | #e2d3d3 | new |
| KEY_ON | #1a0b0e | #1a0b0e | #ffffff | `key_on_ink` |
| SCREW | #a8989a | #8a7c7e | #8d8283 | `screw` |
| BAR[0] | #53323a | #2c161b | #fbf5f5 | new |
| BAR[1] | #3a2227 | #1c0d11 | #ecdedf | new |
| FOOT | #3b2025 | #1e0e12 | #fbefef | new |
| SHELL_INK | #e2d9db | #d9ced1 | #2c2f3a | new |
| SHELL_DIM | #c9babd | #b7a7ab | #4c4450 | new |
| SHELL_WELL | #2a171b | #120709 | #eccfd2 | new |
| SHELL_EDGE | #160b0d | #080304 | #d3a9ae | new |
| GLOW (number) | 0 | 2.4 | 0 | |
| SHADE (number) | 0.45 | 0.55 | 0.16 | |
<!-- /colours -->
