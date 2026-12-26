# Fluctus — build sheet (round 51, polish)

Board: `fluctus-slate.png` (and night, paper, es, paper-es; `fluctus-audio.png` = Mine, Audio from
another strip, Offset 25 %, the line tool). Drawn by `tools/design/r51polish/fluctus.py`: where this
sheet and the script differ, the script is right. Views to change: `fluctus.rs`, `fluctus_editor.rs` in
`crates/cantus-ui/src/views/fx/`. The engine publishes everything needed; **two bugs of the picture are
fixed** (below).

## Coordinates

Points of a 1000 × 640 window. Change `Map::window(body)` to **`board::Map::of(body)`** and use every
number as written.

## The editor card

16,40 968×396 r 7.

| Part | Place |
|---|---|
| Library | tabs 28,50 170×26. Factory: heads baseline 95, 177, 259; tiles (tops 102, 184, 266, 327) 80×39 at x 28 and 118, first of each group 7 under its head, pitch 61; names under them, 53 below the tile's top. Mine: from y 90, pitch 64 |
| Save shape | a solid key 28,400 170×28 |
| Point strip | 210,50 762×34; words baseline 71, wells y 56, 22 high. From the left: Point, disc r 9, Level (58), At (54). From the right end: Tension (62), six segment keys (192), Segment. A rule in the middle of what is left |
| Glass | 210,90 762×338 r 5 |
| Title row | baseline 111, keys y 96, 22 high: title x 222, Before, After; from the right end Grid keys (36 34 34 38 38 42 48), Grid, four tools (112) |
| Plot | x **266–958** (two cycles), y 138 (100 %) to 400 (0 %); level words end x 250; time words baseline 420, ticks 402–405 **under** the points |

"Draw" goes from the row; the tools' hints keep their words.

### Two lines, one truth each

This was tried three ways: one line and a dashed floor (it goes to 0 % while the sound stops at 10 %); the
line cut at the floor (false between the two: with Depth at 45 % and the point at 80 %, the unit gives
91 %); and the one **kept**:

- **Fine line, 1.3 wide, 0.70**: the shape as it is drawn. The points sit on it; it is what is edited.
- **Bold line, 2.6 wide**, on a dark one of 5 at 0.55: **the level the unit gives**, the shape through
  Depth and Smoothing. The After sound lies under it, the playhead's bead rides on it, it never goes
  under the floor. With Depth at 100 % and Smoothing at 0 both lines are one.

The bold line is the engine's own law, over one cycle of `span` ms, in n = 1600 steps:

```
k = 1 if smooth = 0, else 1 − e^(−span / n / smooth)
level += ((1 − depth·(1 − curve(phase))) − level)·k
```

Run it three cycles and keep the last, so that it starts as it ends: the first point of the picture is the level
of the cycle's end. Only with k > 0.6, a step larger than
0.1 is drawn upright. Work it out when a parameter or the tempo changes, not each frame. Classic draws
the same two things already (`level_at`), without the smoothing.

### What the rest shows

| Part | Reading |
|---|---|
| Before | `Sound::before`, 192 columns, **standing on the floor of the plot**, its loudest = 100 %. Contour 1 wide; what is taken away filled at 0.30 between Before and After |
| After | `Sound::after` ÷ Output's gain, on the same scale, pink 0.62 at the top to 0.16 at the foot. Undoing Output keeps it under the curve |
| Floor | 1 − Depth: pink word and pointer on the scale and a dashed line, with Depth > 0 and < 100 %. It takes the place of 100, 50 or 0 % when nearer than 6 % |
| Points | r 5 in the first cycle; hollow r 4.2 in the second. The chosen one: white disc r 9 **with its number inside**, halo r 12; hollow r 6.4 in the second |
| Mark on the time line | with Offset ≠ 0 only: Beat in Sync, Start in Notes and Audio, at phase = Offset, in both cycles; its word once, 24 pt clear of the ruler's |
| Playhead | line and mark, cyan; the bead's height is **`T_LEVEL`**. Sync: while the song plays, in the song's cycle. Notes and Audio: whenever blocks arrive with `tel::IN_PEAK` > −120, in the first cycle |

## Bug 1: with an Offset the playhead jumps back

In Sync, `PHASE_L` carries Offset, but the cycle it is drawn in (`cyc`, line 1331 on) comes from the song
alone. With Offset at 25 %, for the last quarter of every cycle the head is drawn one whole cycle away.
Take the cycle from both:

```rust
/// Which of the two cycles drawn the phase `ph` is in, `cycles` the song's place in cycles.
pub fn side_of(cycles: f64, offset: f32, ph: f32) -> usize {
    let _ = (offset, ph); // what the code does today; the fix:
    (cycles.floor() as i64).rem_euclid(2) as usize
    // ((cycles + f64::from(offset) - f64::from(ph)).round() as i64).rem_euclid(2) as usize
}
```

`round` also forgives the few samples between the transport's reading and the telemetry's. The failing
test, first (not compiled yet):

```rust
/// The head goes on along both cycles with any Offset: it never jumps back.
#[test]
fn the_head_never_jumps_back() {
    for offset in [0.0f32, 0.02, 0.25, 0.5, 0.98] {
        for i in 0..400 {
            let cycles = (f64::from(i) + 0.5) / 100.0;
            let at = cycles + f64::from(offset);
            let ph = at.fract() as f32;
            let head = side_of(cycles, offset, ph) as f64 + f64::from(ph);
            assert!((head - at.rem_euclid(2.0)).abs() < 1e-4, "{offset} at {cycles}: {head}");
        }
    }
}
```

## Bug 2: a restart smears the sound

`Sound::feed` places every pair by counting back from the phase now. In Notes and Audio a start breaks that
count: what sounded before it lands in columns where it never was. In those modes take only the
newest `(PHASE_L − offset).rem_euclid(1) · span` pairs. Test: a cycle started again half-way by a hit
leaves the columns of the second half as they were. If the cycle has gone round since the start, the
rule takes fewer pairs than it could: some columns wait for the next reading, none is false.

## The controls

Three cards, y 444, 160 high: 16 (330 wide), 354 (446), 808 (176). **No titles.** Names baseline 466,
centres y 520, wells y 574, 22 high.

| Control | Place |
|---|---|
| Depth (hero) | c 112 r 37, ring 5 wide at r + 8; well 92, value 14 |
| Smoothing | c 260 r 27, ring 3.6 at r + 6; well 72 |
| **Cycle** | name x 370; "484 ms at 124 BPM" ends x 656. Keys 370,475 286×28: 51 51 51 51 82. The parameter stays `div`, its name in hints, automation and learning stays Length |
| Trigger | name baseline 526; keys 370,535 192×28 |
| Sensitivity | name ends x 656; well 574,535 82×28 |
| Source | field 370,572 286×24, **always there**; in Sync and Notes dim and not to be clicked |
| Offset | c 728 r 27; well 72 |
| Output | c 896 r 27, arc from 0 dB with its rest marked; well 72 |

Background: a small woven cloth, cell 8 × 8 pt (one thread over, one under), a new texture tile;
`Tile::Carbon` stays for the others.

## New strings

| Key | English | Spanish |
|---|---|---|
| `fluctus.beat` | Beat | Pulso |
| `fluctus.start` | Start | Inicio |
| `fluctus.at_time` | {} ms at {} BPM | {} ms a {} BPM |
| `fluctus.lib.none_short` | No shapes of your own yet | Aún no tienes formas propias |
| `modfx.dotted` | D | P |

- `fluctus.card.cycle` (Cycle / Ciclo) is the name over the length keys.
- `fluctus.lib.none`, the long one, becomes the hint over the empty shelf. `fluctus.at_tempo` goes.
- `fluctus.curve_tip` says which line is which. English: "The fine line is the shape you draw; the
  bold one, the level it gives with Depth and Smoothing". Spanish: "La línea fina es la forma que
  dibujas; la gruesa, el nivel que da con Profundidad y Suavizado".
- `modfx.dotted` is shared; see `tremor-build.md`.

## Tests that change

- `fluctus_face_e2e`, `the_trigger_and_the_draw_tools…`: "only Audio says where it listens" becomes: the
  field is always there and a click on it opens the list only in Audio. The other hits keep their
  senses; `has("Level over two cycles")` needs Depth > 0, since at 0 the title gives its place to
  `fluctus.idle`: set the depth in the rig first.
- New: `side_of` and the restart, above. New: the bold line equals the DSP's level on a constant 1,
  within 1 %, for Depth 45 and 100 %, Smoothing 0, 2 and 50 ms. New: with Output at +12 dB, After is
  still under the bold line.
- `faces_words_fit` (fluctus), `boards_tests::fluctus_inks_hold`: new places, new tokens. The point's
  number stands on its own white disc: a rule against words on lines must let it be.

## Edge cases, decided

- **Depth 0**: the bold line at 100 %, the fine one as drawn, no floor; `fluctus.idle` takes the place of
  the title and the legend. The shape can still be edited.
- **No points**: the strip says `fluctus.no_point`; bold at 100 %.
- **16 points**: all numbered by place, only the chosen one shows its number.
- **Hold segment**: Tension dim, not hidden.
- **A length that is not on the keys** (4/1, 1/4D…): no key lit; its name comes before the time: "1/4D ·
  726 ms at 124 BPM".
- **Smoothing 50 ms on 1/16**: the bold line hardly moves; it is what is heard.
- **Notes and Audio, first cycle after a silence**: the bold line shows the cycle repeated, not the first
  one, whose starting level cannot be known.
- **Silence**: Before and After stay as last heard, as today; no playhead in Notes and Audio.
- **Stopped or bypassed**: no playhead after the frame's stale time; everything can be edited.

## Every word

Example values are the board's state. "from" is the SVG anchor. Header and footer are the frame's.

<!-- words -->
| x | baseline | from | type | colour | English | Spanish |
|---|---|---|---|---|---|---|
| 70.5 | 67.1 | middle | sans 11.5/600 | ON_INK | Factory | Fábrica |
| 155.5 | 67.1 | middle | sans 11.5/500 | LABEL | Mine | Mías |
| 28.0 | 95.0 | start | sans 11/600 +0.12em | DIM | PUMP | BOMBEO |
| 68.0 | 155.0 | middle | sans 11/500 | LABEL | Pump | Bombeo |
| 158.0 | 155.0 | middle | sans 11/500 | LABEL | Pump soft | Bombeo suave |
| 28.0 | 177.0 | start | sans 11/600 +0.12em | DIM | GATE | CORTE |
| 68.0 | 237.0 | middle | sans 11/500 | LABEL | Gate | Corte |
| 158.0 | 237.0 | middle | sans 11/500 | LABEL | Trance | = |
| 28.0 | 259.0 | start | sans 11/600 +0.12em | DIM | MOTION | MOVIMIENTO |
| 68.0 | 319.0 | middle | sans 11/500 | LABEL | Swell | Crescendo |
| 158.0 | 319.0 | middle | sans 11/500 | LABEL | Fade out | Desvanecer |
| 68.0 | 380.0 | middle | sans 11/500 | LABEL | Stutter | Tartamudeo |
| 158.0 | 380.0 | middle | sans 11/500 | LABEL | Wave | Onda |
| 91.5 (es 83.0) | 418.2 | start | sans 11.5/600 | LABEL | Save shape | Guardar forma |
| 224.0 | 71.0 | start | sans 11/600 +0.08em | LABEL | POINT | PUNTO |
| 278.3 (es 281.3) | 71.0 | middle | sans 11/600 | #1a1016 | 1 | = |
| 302.3 (es 305.3) | 71.0 | start | sans 11/600 +0.08em | LABEL | LEVEL | NIVEL |
| 364.1 (es 367.3) | 71.4 | start | mono 12.5/500 | INK | 0 | = |
| 374.6 (es 377.8) | 71.4 | start | sans 11/500 | DIM | % | = |
| 417.5 (es 420.7) | 71.0 | start | sans 11/600 +0.08em | LABEL | AT | EN |
| 463.4 (es 467.3) | 71.4 | start | mono 12.5/500 | INK | 0 | = |
| 916.2 | 71.4 | start | mono 12.5/500 | INK | −0.60 | = |
| 842.8 | 71.0 | start | sans 11/600 +0.08em | LABEL | TENSION | TENSIÓN |
| 568.4 (es 583.4) | 71.0 | start | sans 11/600 +0.08em | LABEL | SEGMENT | TRAMO |
| 250.0 | 404.0 | end | mono 11/400 | G_DIM | 0 % | = |
| 250.0 | 273.0 | end | mono 11/400 | G_DIM | 50 % | = |
| 250.0 | 142.0 | end | mono 11/400 | G_DIM | 100 % | = |
| 266.0 | 404.0 | middle | sans 11/600 | #1a1016 | 1 | = |
| 250.0 | 377.8 | end | mono 11/500 | PINK | 10 % | = |
| 266.0 | 420.0 | middle | mono 11/400 | G_DIM | 0 | = |
| 439.0 | 420.0 | middle | mono 11/400 | G_DIM | 1/8 | = |
| 612.0 | 420.0 | middle | mono 11/400 | G_DIM | 1/4 | = |
| 785.0 | 420.0 | middle | mono 11/400 | G_DIM | 3/8 | = |
| 958.0 | 420.0 | middle | mono 11/400 | G_DIM | 1/2 | = |
| 222.0 | 111.0 | start | sans 11/600 +0.06em | G_DIM | LEVEL OVER TWO CYCLES | NIVEL EN DOS CICLOS |
| 403.2 (es 384.3) | 111.0 | start | sans 11.5/500 | G_LABEL | Before | Antes |
| 466.7 (es 443.2) | 111.0 | start | sans 11.5/500 | G_LABEL | After | Después |
| 708.0 | 111.0 | middle | sans 11/500 | G_LABEL | Off | No |
| 743.0 | 111.0 | middle | sans 11/500 | G_LABEL | 1/4 | = |
| 777.0 | 111.0 | middle | sans 11/500 | G_LABEL | 1/8 | = |
| 813.0 | 111.0 | middle | sans 11/500 | G_LABEL | 1/16 | = |
| 851.0 | 111.0 | middle | sans 11/600 | #1a1016 | 1/32 | = |
| 891.0 | 111.0 | middle | sans 11/500 | G_LABEL | 1/8T | = |
| 936.0 | 111.0 | middle | sans 11/500 | G_LABEL | 1/16T | = |
| 681.0 | 111.0 | end | sans 11/600 +0.06em | G_DIM | GRID | REJILLA |
| 113.0 | 466.0 | middle | sans 13/600 +0.16em | LABEL | DEPTH | PROFUNDIDAD |
| 97.0 | 589.9 | start | mono 14/500 | INK | 90 | = |
| 116.8 | 589.9 | start | sans 11/500 | DIM | % | = |
| 260.7 | 466.0 | middle | sans 11.5/600 +0.12em | LABEL | SMOOTHING | SUAVIZADO |
| 239.3 | 589.5 | start | mono 13/500 | INK | 2.0 | = |
| 265.7 | 589.5 | start | sans 11/500 | DIM | ms | = |
| 370.0 | 466.0 | start | sans 11.5/600 +0.12em | LABEL | CYCLE | CICLO |
| 656.0 | 466.0 | end | sans 11/500 | DIM | 484 ms at 124 BPM | 484 ms a 124 BPM |
| 395.5 | 493.1 | middle | sans 11.5/500 | LABEL | 1/16 | = |
| 446.5 | 493.1 | middle | sans 11.5/500 | LABEL | 1/8 | = |
| 497.5 | 493.1 | middle | sans 11.5/600 | ON_INK | 1/4 | = |
| 548.5 | 493.1 | middle | sans 11.5/500 | LABEL | 1/2 | = |
| 615.0 | 493.1 | middle | sans 11.5/500 | LABEL | 1 bar | 1 compás |
| 370.0 | 526.0 | start | sans 11.5/600 +0.12em | LABEL | TRIGGER | DISPARO |
| 402.0 | 553.1 | middle | sans 11.5/600 | ON_INK | Sync | Tempo |
| 466.0 | 553.1 | middle | sans 11.5/500 | LABEL | Notes | Notas |
| 530.0 | 553.1 | middle | sans 11.5/500 | LABEL | Audio | = |
| 656.0 | 526.0 | end | sans 11.5/600 +0.06em | DIM | SENSITIVITY | SENSIBILIDAD |
| 587.2 | 553.5 | start | mono 13/500 | DIM | −24.0 | = |
| 629.2 | 553.5 | start | sans 11/500 | DIM | dB | = |
| 382.0 | 588.2 | start | sans 12/500 | DIM | Its own input | Su propia entrada |
| 728.7 | 466.0 | middle | sans 11.5/600 +0.12em | LABEL | OFFSET | DESFASE |
| 717.5 | 589.5 | start | mono 13/500 | INK | 0 | = |
| 728.3 | 589.5 | start | sans 11/500 | DIM | % | = |
| 896.7 | 466.0 | middle | sans 11.5/600 +0.12em | LABEL | OUTPUT | SALIDA |
| 872.1 | 589.5 | start | mono 13/500 | INK | +1.0 | = |
| 906.3 | 589.5 | start | sans 11/500 | DIM | dB | = |
<!-- /words -->

## Colours

`SHELL_*`, `BAR` and `FOOT` dress the header and footer, which the frame draws: keep the unit's
present ones.

"new" = not in `kit/skin/boards_fluctus.rs`; add it through `tools/design/r51faces/gen_rust.py`, never by
hand.

<!-- colours -->
| board | Slate | Night | Paper | token today |
|---|---|---|---|---|
| PINK | #ff8cc6 | #ff8cc6 | #ff8cc6 | `acc_d` |
| CYAN | #7fd4ff | #7fd4ff | #7fd4ff | new |
| GL_T | #1f171b | #1f171b | #1f171b | `gl_t` |
| GL_B | #120d10 | #120d10 | #120d10 | `gl_b` |
| GRID | #33262d | #33262d | #33262d | `grid` |
| GRID_HI | #574450 | #574450 | #574450 | new |
| G_DIM | #b9a7b0 | #b9a7b0 | #b9a7b0 | `g_dim` |
| G_LABEL | #e8dbe1 | #e8dbe1 | #e8dbe1 | `g_label` |
| G_INK | #f6eef2 | #f6eef2 | #f6eef2 | `g_ink` |
| TAKEN | #7d6673 | #7d6673 | #7d6673 | new |
| DECK[0] | #191417 | #0f0c0e | #dcd6d9 | `deck` |
| DECK[1] | #231c20 | #171215 | #e6e1e3 | new |
| DECK[2] | #100c0e | #080607 | #cbc3c7 | new |
| CARD | #2b2328 | #1d181b | #f1ecee | `card` |
| EDGE | #080607 | #000000 | #a99da3 | `edge` |
| ACC | #ff8cc6 | #ff8cc6 | #c0307a | `acc` |
| ACC_T | #ff9fd0 | #ff9fd0 | #a8226a | `acc_t` |
| INK | #f6eef2 | #f1e9ed | #1e1519 | `ink` |
| LABEL | #e2d4db | #dacbd2 | #3a2d33 | `label` |
| DIM | #b19fa8 | #aa98a1 | #62535a | `dim` |
| WELL | #0d0a0c | #080607 | #fcf9fa | `well` |
| WELL_EDGE | #000000 | #000000 | #94868d | `well_edge` |
| TRACK | #4a3a43 | #41333b | #cdbdc5 | new |
| BODY | #2e252a | #271f24 | #2e252a | `body` |
| BTN[0] | #3a2f36 | #2d252a | #fcfafb | new |
| BTN[1] | #261f23 | #1b1619 | #e2dade | `btn1` |
| BTN_INK | #e2d4db | #dacbd2 | #3a2d33 | `label` |
| ON_INK | #1a1016 | #1a1016 | #ffffff | `on_ink` |
| GROUND | #1d171b | #120e10 | #e2dade | new |
| RULE | #110d0f | #060405 | #b9adb3 | new |
| DASH | #8d7a84 | #7f6d77 | #7d6d75 | `dash` |
| BAR | #2a2126 | #181316 | #e6dfe2 | new |
| FOOT | #1c1619 | #110d0f | #efeaec | new |
| SHELL_INK | #e6dce1 | #dfd3d9 | #30262b | new |
| SHELL_DIM | #b9a9b1 | #ab9ba3 | #55474e | new |
| SHELL_WELL | #120d10 | #080607 | #d5cbd0 | new |
| SHELL_EDGE | #080607 | #000000 | #a99da3 | `edge` |
| GLOW (number) | 0 | 2.4 | 0 | |
| SHADE (number) | 0.4 | 0.55 | 0.15 | |
<!-- /colours -->
