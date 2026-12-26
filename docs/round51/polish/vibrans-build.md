# Vibrans — build sheet (round 51, polish)

Board: `vibrans-slate.png` (and night, paper, es, paper-es; `vibrans-sync.png` = synced, triangle, Mix
60 %). Drawn by `tools/design/r51polish/vibrans.py`: where this sheet and the script differ, the script
is right. Views to change: `vibrans.rs`, `vibrans_ribbon.rs` in `crates/cantus-ui/src/views/fx/`. The
engine publishes everything needed.

## Coordinates

Points of a 1000 × 640 window. Change `Map::window(body)` to **`board::Map::of(body)`** and use every
number as written.

## The card and the LCD

| Part | Rect or place |
|---|---|
| Card | 16,38 968×566 r 7 |
| Title | accent mark 28,48 3×11; words from x 38, baseline 58 |
| Note heard | well 838,43 134×21: name from x 850, Hz ends at 962; "Note heard" ends at 828 |
| Legend | right to left before it: Left, Right, and Dry when Mix < 100 % |
| LCD | 28,68 944×292 r 4 |
| Plot | x 80–956, middle y 217, ±105 pt |
| Cents | five lines; ±50 with Depth up to 48 ct, else ±100; words end x 70; "cents" baseline 90 |
| Seconds | words baseline 349, counted **from the note** |

### Its time

`f` = the rate in Hz (synced: from `tel::TEMPO`), `rise` in seconds.

- `total = max(1.4, (rise + 0.12)/0.62, rise + 0.12 + 1.75/f)`; the note starts 8.5 % in (`lead`).
  Today's 4 s limit goes: with it, a slow cycle does not fit in the picture.
- Step of the words: the first of 0.1 0.2 0.25 0.5 1 2 5 10 20 30 60 s that gives 7.2 or fewer.
- The measured cycle goes crest to crest: starts (n/2)/f after the note (triangle: + 0.25/f), 7 pt or
  more past the rise's end, and of those the one whose middle is nearest x 492, over the Rate knob.

### What it shows

| Part | Reading |
|---|---|
| The ribbon | `pitch_at` left and right × the rise × Depth. Edges: left violet 2.8, right amber 1.8. Between them a surface, a polygon from each crossing to the next: violet where the left is above, amber where the right is |
| Envelope | the rise's cone, 1 wide at 0.55, filled at 0.07 |
| Dry line | white at 0 ct, 2.2 wide, opacity 0.25 + 0.75(1 − mix), only when Mix < 100 %; the ribbon's opacity is 0.30 + 0.70·mix |
| Note line | dashed at the note; "Note on" **ends** 8 before it, baseline 314, where the ribbon is flat |
| Playhead | below |
| Note heard | `T_PITCH`; "—" with none |

**The playhead** turns inside the measured cycle: the place in it whose phase is `tel::PHASE_L`. A bead
a channel: left r 4.8 at `pitch(PHASE_L)`, right r 4 at `pitch(PHASE_R)`, both at full Depth. While
`T_RISE` < 1 it rides the rise instead, at `T_RISE · rise` after the note, beads on the ribbon. The LFO
does not start again at the note, so during the rise the height is right as an envelope and not as a
phase; correcting the drawing to the phase would make the ribbon jump at each note. **Decided: leave it.**

### The measures

One line of words, baseline 90, over marks at y 100. Value mono 12, name and unit sans 11.

| Measure | Words | Marks |
|---|---|---|
| Rise | Rise 400 ms | note to end of the rise, and a thin line down to the handle |
| One cycle | **One cycle 182 ms**; synced "One cycle 1/8 288 ms"; from 10 000 ms on, seconds with one decimal | over the shaded cycle, 1.3 wide |
| Depth | Depth ±35 ct | arrow from crest to trough at x 680 (or 22 past the cycle if they meet) |

The measure is of a time, so it carries the name of a time; the frequency is under the Rate knob. Words
keep 22 pt from each other and inside 80–956: push them apart as `measures()` does.

Handle: r 5 white, ring 2.4, halo 8.5, at the end of the rise and the top of the depth; the area to grab
stays 20×20. Its milliseconds a point come from `min(total, 4 s)`, or a slow cycle would make it wild.

## The controls

Lower glass 28,368 944×228 r 4, notches over x 330, 492, 680. Heads baseline 391 centred on 40–264,
288–746, 770–960. Names baseline 414, centres y 494, wells y 576, 24 high.

| Control | Place |
|---|---|
| Clock | name x 40; keys 40 and 104, y 424, 60×28 |
| Shape | name x 40 baseline 508; keys 40 and 104, y 520, 60×68 |
| Stereo | c 218 r 26; well 72, "30°" as one number |
| Rise | c 330 r 26; well 78 |
| Rate | c 492 r 40, logarithmic 0.2–15 Hz, or the 17 note values; well 96×26, value 16 |
| Depth (hero) | c 680 r 50; well 112×30, value 20 |
| Mix | c 813 r 26; well 72 |
| Output | c 914 r 26, arc from 0 dB; well 78 |

## New strings

| Key | English | Spanish |
|---|---|---|
| `face.vibrans.cycle` | One cycle | Un ciclo |
| `face.vibrans.dry` | Dry | Directo |
| `face.vibrans.heard` | Note heard | Nota que suena |
| `modfx.dotted` | D | P |

`modfx.dotted` is shared; see `tremor-build.md`. The rest exists.

## Tests that change

- `vibrans_face_e2e`: the same hits and senses. `r.drag(handle, (60, −40))` still grows both.
- New, on `Geo` (made testable): for rates 0.2–15 Hz, all note values at 20–300 BPM and rises 0–2 s,
  the measured cycle is whole inside the plot and starts after the rise; the three measures never
  overlap, in both languages.
- New: with `T_RISE` = 1 the head's place in the measured cycle has the phase injected, for phases
  0, 0.25, 0.5, 0.75 and both shapes.
- `the pitch drawn is the pitch played` (`fx_vibrans`): unchanged.
- `faces_words_fit` (vibrans), `boards_tests::vibrans_inks_hold`: new places, new tokens; the `chip`
  tokens go, no words lie on the ribbon.

## Edge cases, decided

- **Depth 0**: a flat line, no measures, no beads; `vibrans.idle` centred over the plot, baseline 90. The
  handle stays, at 0 ct, to pull the depth up.
- **Rise 0**: no rise measure; the ribbon starts at once; the handle on the note line.
- **Stereo 0°**: one line, no surface, one bead.
- **180° and 15 Hz**: the ribbon is dense; it is what happens. Do not thin it.
- **8/1 at 20 BPM**: 170 s across, one cycle 96.0 s, the rise a few points wide.
- **Depth under 2 ct**: the arrow without points.
- **No note heard, or silence** (`tel::IN_PEAK` ≤ −120): no playhead, "—" in the well; the ribbon stays,
  it is the setting.
- **Stopped or bypassed**: the head holds for the frame's stale time and goes. The controls work.

## Every word

Example values are the board's state. "from" is the SVG anchor. Header and footer are the frame's.

<!-- words -->
| x | baseline | from | type | colour | English | Spanish |
|---|---|---|---|---|---|---|
| 38.0 | 58.0 | start | sans 11.5/600 +0.13em | LABEL | PITCH ON A HELD NOTE | TONO DE UNA NOTA SOSTENIDA |
| 850.0 | 58.0 | start | mono 13/600 | INK | A4 | = |
| 909.9 | 58.0 | start | mono 12/500 | DIM | 440.3 | = |
| 949.1 | 58.0 | start | sans 11/400 | DIM | Hz | = |
| 828.0 | 58.0 | end | sans 11.5/400 | DIM | Note heard | Nota que suena |
| 740.4 (es 717.0) | 58.0 | end | sans 11.5/400 | LABEL | Right | Derecho |
| 675.5 (es 635.7) | 58.0 | end | sans 11.5/400 | LABEL | Left | Izquierdo |
| 70.0 | 326.0 | end | mono 11/500 | AX | −50 | = |
| 70.0 | 273.5 | end | mono 11/500 | AX | −25 | = |
| 70.0 | 221.0 | end | mono 11/500 | AX | 0 | = |
| 70.0 | 168.5 | end | mono 11/500 | AX | +25 | = |
| 70.0 | 116.0 | end | mono 11/500 | AX | +50 | = |
| 70.0 | 90.0 | end | sans 11/400 | AX | cents | = |
| 146.9 | 349.0 | start | mono 11/500 | AX | 0 | = |
| 156.7 | 349.0 | start | sans 11/400 | AX | s | = |
| 265.4 | 349.0 | start | mono 11/500 | AX | 0.2 | = |
| 288.4 | 349.0 | start | sans 11/400 | AX | s | = |
| 390.6 | 349.0 | start | mono 11/500 | AX | 0.4 | = |
| 413.6 | 349.0 | start | sans 11/400 | AX | s | = |
| 515.7 | 349.0 | start | mono 11/500 | AX | 0.6 | = |
| 538.7 | 349.0 | start | sans 11/400 | AX | s | = |
| 640.8 | 349.0 | start | mono 11/500 | AX | 0.8 | = |
| 663.8 | 349.0 | start | sans 11/400 | AX | s | = |
| 766.0 | 349.0 | start | mono 11/500 | AX | 1.0 | = |
| 789.0 | 349.0 | start | sans 11/400 | AX | s | = |
| 891.1 | 349.0 | start | mono 11/500 | AX | 1.2 | = |
| 914.1 | 349.0 | start | sans 11/400 | AX | s | = |
| 146.5 | 314.0 | end | sans 11/600 +0.11em | AX | NOTE ON | NOTA |
| 242.1 (es 233.2) | 90.0 | start | sans 11/600 +0.09em | AX | RISE | SUBIDA |
| 277.3 (es 286.3) | 90.0 | start | mono 12/500 | L_INK | 400 | = |
| 302.1 (es 311.1) | 90.0 | start | sans 11/400 | AX | ms | = |
| 439.3 (es 443.7) | 90.0 | start | sans 11/600 +0.09em | AX | ONE CYCLE | UN CICLO |
| 512.5 (es 508.0) | 90.0 | start | mono 12/500 | L_INK | 182 | = |
| 537.3 (es 532.8) | 90.0 | start | sans 11/400 | AX | ms | = |
| 639.7 (es 615.1) | 90.0 | start | sans 11/600 +0.09em | AX | DEPTH | PROFUNDIDAD |
| 686.2 (es 710.8) | 90.0 | start | mono 12/500 | L_INK | ±35 | = |
| 711.0 (es 735.6) | 90.0 | start | sans 11/400 | AX | ct | = |
| 152.0 | 391.0 | middle | sans 11.5/600 +0.17em | LABEL | MOTION | MOVIMIENTO |
| 517.0 | 391.0 | middle | sans 11.5/600 +0.17em | LABEL | VIBRATO | = |
| 865.0 | 391.0 | middle | sans 11.5/600 +0.17em | LABEL | OUTPUT | SALIDA |
| 40.0 | 414.0 | start | sans 11.5/600 +0.11em | LABEL | CLOCK | RELOJ |
| 70.0 | 442.1 | middle | sans 11.5/600 | ON_INK | Free | Libre |
| 134.0 | 442.1 | middle | sans 11.5/600 | LABEL | Sync | Tempo |
| 40.0 | 508.0 | start | sans 11.5/600 +0.11em | LABEL | SHAPE | FORMA |
| 70.0 | 579.0 | middle | sans 11/600 | ON_INK | Sine | Seno |
| 134.0 | 579.0 | middle | sans 11/600 | LABEL | Triangle | Triángulo |
| 218.0 | 414.0 | middle | sans 11.5/600 +0.11em | LABEL | STEREO | ESTÉREO |
| 184.9 | 531.1 | middle | mono 11/500 | SCALE | 0 | = |
| 218.0 | 452.0 | middle | mono 11/500 | SCALE | 90 | = |
| 254.4 | 534.4 | middle | mono 11/500 | SCALE | 180 | = |
| 206.3 | 580.5 | start | mono 13/500 | INK | 30° | = |
| 330.0 | 414.0 | middle | sans 11.5/600 +0.11em | LABEL | RISE | SUBIDA |
| 296.9 | 531.1 | middle | mono 11/500 | SCALE | 0 | = |
| 330.0 | 452.0 | middle | mono 11/500 | SCALE | 1 s | = |
| 366.4 | 534.4 | middle | mono 11/500 | SCALE | 2 s | = |
| 309.2 | 580.5 | start | mono 13/500 | INK | 400 | = |
| 335.8 | 580.5 | start | sans 11/400 | DIM | ms | = |
| 492.0 | 414.0 | middle | sans 12/600 +0.11em | LABEL | RATE | VELOCIDAD |
| 445.7 | 544.3 | middle | mono 11/500 | SCALE | 0.2 | = |
| 427.8 | 484.0 | middle | mono 11/500 | SCALE | 0.5 | = |
| 501.4 | 438.3 | middle | mono 11/500 | SCALE | 2 | = |
| 547.0 | 473.9 | middle | mono 11/500 | SCALE | 5 | = |
| 536.7 | 542.7 | middle | mono 11/500 | SCALE | 15 | = |
| 463.0 | 581.6 | start | mono 16/500 | INK | 5.50 | = |
| 504.6 | 581.6 | start | sans 14/400 | DIM | Hz | = |
| 680.0 | 414.0 | middle | sans 12.5/600 +0.13em | INK | DEPTH | PROFUNDIDAD |
| 629.9 | 548.1 | middle | mono 11/500 | SCALE | 0 | = |
| 612.5 | 470.1 | middle | mono 11/500 | SCALE | 25 | = |
| 680.0 | 428.0 | middle | mono 11/500 | SCALE | 50 | = |
| 747.5 | 470.1 | middle | mono 11/500 | SCALE | 75 | = |
| 733.4 | 551.4 | middle | mono 11/500 | SCALE | 100 | = |
| 658.8 | 583.0 | start | mono 20/500 | INK | 35 | = |
| 686.0 | 583.0 | start | sans 18/400 | DIM | ct | = |
| 813.0 | 414.0 | middle | sans 11.5/600 +0.11em | LABEL | MIX | MEZCLA |
| 779.9 | 531.1 | middle | mono 11/500 | SCALE | 0 | = |
| 813.0 | 452.0 | middle | mono 11/500 | SCALE | 50 | = |
| 849.4 | 534.4 | middle | mono 11/500 | SCALE | 100 | = |
| 794.6 | 580.5 | start | mono 13/500 | INK | 100 | = |
| 821.2 | 580.5 | start | sans 11/400 | DIM | % | = |
| 914.0 | 414.0 | middle | sans 11.5/600 +0.11em | LABEL | OUTPUT | SALIDA |
| 877.6 | 534.4 | middle | mono 11/500 | SCALE | −24 | = |
| 914.0 | 452.0 | middle | mono 11/500 | SCALE | 0 | = |
| 950.4 | 534.4 | middle | mono 11/500 | SCALE | +24 | = |
| 893.9 | 580.5 | start | mono 13/500 | INK | 0.0 | = |
| 920.5 | 580.5 | start | sans 11/400 | DIM | dB | = |
<!-- /words -->

## Colours

`SHELL_*`, `BAR` and `FOOT` dress the header and footer, which the frame draws: keep the unit's
present ones.

"new" = not in `kit/skin/boards_vibrans.rs`; add it through `tools/design/r51faces/gen_rust.py`, never by
hand.

<!-- colours -->
| board | Slate | Night | Paper | token today |
|---|---|---|---|---|
| DECK | #101019 | #08080d | #dcdbe8 | `deck` |
| CARD | #24243a | #151526 | #ecebf5 | new |
| EDGE | #08080e | #000000 | #a09fbf | `edge` |
| ACC | #a89bff | #a89bff | #5a45d0 | `acc` |
| ACC_T | #b9afff | #b9afff | #4a35c0 | `acc_t` |
| INK | #e6e6f5 | #e1e1f2 | #191a33 | `ink` |
| LABEL | #c9c9e0 | #c0c0da | #2f3052 | new |
| DIM | #a3a3c8 | #9a9ac0 | #53557b | new |
| LCD[0] | #20224c | #15173a | #f8f7ff | new |
| LCD[1] | #12132b | #0a0b1d | #e9e7f8 | new |
| LCD_EDGE | #05050a | #000000 | #8d8bb8 | `lcd_edge` |
| GL[0] | #1b1c38 | #121330 | #e4e2f4 | `gl_top` |
| GL[1] | #121327 | #0a0b1b | #d8d6ec | new |
| GRID | #2d3065 | #232655 | #d3d1ec | new |
| GRID_HI | #4a4f9c | #40458c | #a5a2d6 | new |
| AX | #a5a9e2 | #9a9edc | #4a4c8a | new |
| L_INK | #ececfa | #e6e6f6 | #1d1e45 | new |
| FACE[0] | #8f80ff | #8272ff | #7c69e6 | new |
| FACE[1] | #ffa748 | #ff9c38 | #e08a3c | new |
| WAVE | #b3a7ff | #b3a7ff | #5a45d0 | new |
| WAVE2 | #ffb35c | #ffb35c | #a84806 | new |
| WELL | #0b0b16 | #05050c | #fbfbff | `well` |
| WELL_EDGE | #000000 | #000000 | #8d8bb8 | `well_edge` |
| TRACK | #3a3a5e | #31315a | #bcbada | new |
| BODY[0] | #3b3b5c | #2f2f4e | #50507a | new |
| BODY[1] | #1b1b2e | #131322 | #262640 | new |
| RIM | #5c5c88 | #4c4c78 | #7a7aa8 | new |
| BTN[0] | #35355a | #29294a | #fbfaff | new |
| BTN[1] | #242440 | #19192f | #e3e1f1 | new |
| ON[0] | #b6abff | #ab9fff | #6a55e0 | new |
| ON[1] | #8f80f0 | #8474e6 | #4c38be | new |
| ON_INK | #14142a | #101024 | #ffffff | new |
| RULE | #6c6eb6 | #5559a0 | #7b79a8 | new |
| SCALE | #b7b9e8 | #aeb0e2 | #3a3c6a | new |
| BAR[0] | #2b2b40 | #1a1a2a | #d6d5e2 | new |
| BAR[1] | #1a1a29 | #0f0f1a | #c3c2d2 | new |
| FOOT | #1d1d2c | #0f0f19 | #eae9f3 | new |
| SHELL_INK | #dedeec | #d3d3e4 | #242540 | new |
| SHELL_DIM | #b9b9cf | #a5a5bf | #4a4b68 | new |
| SHELL_WELL | #11111c | #07070d | #d3d2e2 | new |
| SHELL_EDGE | #08080e | #000000 | #a09fbf | `edge` |
| DARK (number) | 1 | 1 | 0 | |
| GLOW (number) | 0.34 | 0.62 | 0 | |
| SHADE (number) | 0.4 | 0.55 | 0.16 | |
<!-- /colours -->
