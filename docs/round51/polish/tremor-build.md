# Tremor — build sheet (round 51, polish)

Board: `tremor-slate.png` (and night, paper, es, paper-es; `tremor-pan.png` = Auto-pan, synced, with
swing). Drawn by `tools/design/r51polish/tremor.py`: where this sheet and the script differ, the script
is right. Views to change: `tremor.rs`, `tremor_amp.rs` in `crates/cantus-ui/src/views/fx/`. **One
telemetry reading is added, and one bug is fixed** (below).

## Coordinates

Points of a 1000 × 640 window. Change `Map::window(body)` to **`board::Map::of(body)`** and use every
number as written.

## The chart

| Part | Rect or place |
|---|---|
| Chrome | 16,40 968×258 r 9; dark rim 5 inside it |
| Paper | 24,48 952×242 r 3; both ends shaded over 34 pt, a 9 pt shadow under the top edge |
| Plot | x 76–904 (two cycles), y 86 (full) to 264 (silence); height = the gain, linear |
| Fine ruling | 40 columns, 10 rows, 0.7 wide |
| Level lines | 0, −3, −6, −12 dB, −∞ at y = 264 − 178·10^(dB/20); words end x 68, "dB" between the last two |
| Pan lines | R at the top, C in the middle, L at the foot |
| Time lines | the start and the half of each cycle, **where swing leaves them**: c ≤ 1 → c(1+s), else 1+s+(c−1)(1−s), s = swing/2 when synced. Ticks 266–270, words baseline 282, "ms" 3 pt after the last; from 10 000 ms on, seconds with one decimal |
| Title row | baseline 68: legend from x 76, title centred at 490, rate ends at 904 |
| Dip | pointer at x 908–914 on the dip's own height; name 9 above it, value 4.5 below, x 919 |

| What it shows | Reading |
|---|---|
| Two bodies and lines | `movement_at`, 721 points: left green 2.6 wide over right amber 1.8. Filled to the floor (0.50→0.20 and 0.42→0.16 opacity); in Auto-pan filled to the middle at 0.16 |
| The pens | `place_at` (below): one line over the plot, a mark on top of it, a disc on each curve: r 5.4 left, 4.6 right, with a 1.6 paper ring. Full of ink while sound passes, hollow with `tel::IN_PEAK` ≤ −120 |
| Jewel | brightness 0 to 1 = the left gain now, from **`tel::MOD_L`** and Depth: 1 − depth(0.5 − 0.5·m); in Auto-pan 0.5 + 0.5·depth·m. Not from a phase put through the curve again |
| Rate | `rate`, or note value and `tel::TEMPO` |
| Dip | 1 − depth in dB: one decimal under 10 dB, none above |

## The bug: the playhead stands where the unit is not

`tel::PHASE_L` already carries Start and Swing. The curve is drawn from the start of the song's cycle, so
it carries them too. Today the head goes to x = PHASE_L of the first cycle: both are counted twice.
Measured on the board's port of the law (Depth 80 %, sine):

| Setting | Level given | Level drawn under the head |
|---|---|---|
| Start 0°, no swing | the same | the same |
| Start 90° | 0.32 | 0.88 |
| Sync 1/8, swing 40 % | 0.59 | 0.25 |

The jewel has the same fault (`movement_at(ts, PHASE_L)`), and so has the Classic face
(`modfx::movement_with`, line 513). The other units that share it draw no offset: they are right.

### The reading to add

In `cantus-dsp/src/tremor.rs`: `pub const T_CYCLE: usize = tel::OWN;` = the cycle's number, the second
value of `phase_at(cycles)` that is thrown away today, `rem_euclid(1 << 24)` as f32 (exact). Slot 10 is
free. No sound changes; 2²⁴ is even, so the pairs of swing stay right through the wrap.

### Where the pens go

In `tremor.rs`, used by both faces:

```rust
/// Where the unit is on the chart (0 … 2 cycles), and the even cycle the chart starts at.
pub fn place_at(ts: &TremorSettings, tel: &[f32; 64]) -> (f64, f64) {
    let (p, n) = (f64::from(tel[tel::PHASE_L]), f64::from(tel[T_CYCLE]));
    let synced = matches!(ts.lfo.rate, Rate::Beats(_));
    let s = if synced { f64::from(ts.lfo.swing.clamp(0.0, 1.0)) * 0.5 } else { 0.0 };
    let pair = (n * 0.5).floor() * 2.0;
    let q = if n - pair < 0.5 { pair + p * (1.0 + s) } else { pair + 1.0 + s + p * (1.0 - s) };
    let c = q - ts.lfo.offset;
    let base = (c * 0.5).floor() * 2.0;
    (c - base, base)
}
```

Draw the curves with `movement_at(ts, base + c)`. `base` only matters to Random, which then shows the
steps that are playing; for the other shapes the picture does not change, so do not rebuild it.

### The failing test, first

In `crates/cantus-ui/tests/fx_tremor.rs`. Not compiled yet: it is written against today's signatures. To
see it fail, let `place_at` first return what the code does today, `(f64::from(tel[PHASE_L]), 0.0)`:
the first case fails only at the last line (the head never reaches the second cycle), the other three at
the level.

```rust
/// The level drawn under the head is the level the unit gives there, with Start, with Swing
/// and with both.
#[test]
fn the_head_stands_where_the_unit_is() {
    let cases: [&[(&str, f32)]; 4] = [
        &[("sync", 0.0), ("rate", 3.0)],
        &[("sync", 0.0), ("rate", 3.0), ("offset", 90.0)],
        &[("sync", 1.0), ("div", 11.0), ("swing", 0.4)],
        &[("sync", 1.0), ("div", 11.0), ("swing", 0.4), ("offset", 200.0)],
    ];
    for case in cases {
        let mut spec = EffectSpec::new(EffectKind::Tremolo);
        for (k, v) in [("mode", 0.0), ("depth", 0.8), ("shape", 0.0), ("spread", 0.0)] {
            spec.set(k, v);
        }
        for (k, v) in case {
            spec.set(k, *v);
        }
        let ts = cantus_engine::fx::tremor::settings(&spec);
        let mut d = cantus_dsp::tremor::Tremor::new(48_000.0);
        d.set(&ts);
        d.reset();
        let mut both = [false; 2];
        for block in 0..400 {
            let (mut l, mut r) = ([1.0f32; 480], [1.0f32; 480]);
            d.process(&mut l, &mut r);
            let mut t = [0.0f32; 64];
            d.telemetry(&mut t);
            let (c, base) = tremor::place_at(&ts, &t);
            assert!((0.0..2.0).contains(&c), "{case:?}: {c}");
            both[c as usize] = true;
            let drawn = 0.5 + 0.5 * tremor::movement_at(&ts, base + c).0;
            assert!((drawn - l[479]).abs() < 5e-3, "{case:?}, block {block}: {drawn} vs {}", l[479]);
        }
        assert_eq!(both, [true; 2], "{case:?}: the head reaches both cycles");
    }
}
```

And one more in `tremor_face_e2e`: a new `Hits::head: Pos2`; with injected telemetry of the first and
the second cycle it lands in the left and in the right half of `hits.chart`.

## The plate

16,308 968×206 r 6, brushed, four screws 11 in from the corners; rules at x 214 and 690, y 324–502.
Names baseline 336, dial centres y 408, wells y 480, 22 high.

| Control | Place |
|---|---|
| Mode | c 115,416 r 27, places at ±0.85 rad from the top; words centred at x 65 and 167 baseline 386, and 115 baseline 369 |
| Jewel | c 115,465 r 10; its name **Beat** centred at 115, baseline 495.5, on the row of the wells |
| Clock | rocker 224,353 56×104, Free over Sync; "120 BPM" centred at 252, baseline 495.5 |
| Speed | c 366 r 38; well 84 |
| Intensity (hero) | c 506 r 50; well 96, value 14 |
| Stereo | c 632 r 28; well 74 |
| Shape | six keys 48×52 from 704,350, pitch 54×58, three a row; the chosen one's name in a well 156 wide at 782 |
| Edge | c 925 r 28; well 74 |

Speed's scale is logarithmic, 0.05–20 Hz; synced, the 17 note values with 8/1, 1/1, 1/4, 1/8, 1/32
printed. **Clock and Edge change places**: the clock stands beside the speed it sets, the edge beside the
shapes it softens. Random's key is drawn as four steps; one step alone reads as a flat line.

## The rear row

16,522 968×82 r 6, rules as above. Dials r 18, y 563, at c − 48; name from c − 8 baseline 554; well 76 at
c + 30, y 564.

| Crossover c 115 | Swing c 333 | Start c 571 | Output c 837, arc from 0 |
|---|---|---|---|

**Degrees are part of the number**: "90°", mono, the number's size and ink, no gap (Stereo, Start).

## New strings

| Key | English | Spanish |
|---|---|---|
| `face.tremor.dip_name` | Dip | Valle |
| `face.tremor.both` | Left and right | Izquierdo y derecho |
| `face.tremor.side_r` | R | D |
| `face.tremor.side_c` | C | C |
| `face.tremor.side_l` | L | I |
| `modfx.dotted` | D | P |

`modfx.dotted` is the letter of a dotted note value, shared with Delay, Vibrans and Fluctus: today
`DIV_NAMES` writes "1/8D" in Spanish too. Add `modfx::div_word(i)` over it and use it in `div_pill`.
`face.tremor.dip` goes. Unchanged: `face.tremor.beat` (Beat / Pulso), `tremor.bottom.level` (Silent).

## Tests that change

- `tremor_face_e2e`: no change of sense; `hits.shapes` are three by two, still in the order of
  `Shape::ALL`; `hits.clock` and `hits.edge` have changed places.
- `fx_tremor`: the new test above. `the_movement_drawn_is_the_movement_played` stays.
- `tremor_tests.rs` (DSP): `T_CYCLE` is the second value of `Lfo::phase`, the same at every block size.
- `faces_words_fit` (tremor), `boards_tests::tremor_inks_hold`: new places, new tokens. A test that looks
  for "1/8D" in Spanish must expect "1/8P".

## Edge cases, decided

- **Depth 0**: flat lines at full; no dip; `tremor.idle` takes the title's place. No jewel beat.
- **Depth 100 %**: the dip says Silent instead of −∞ dB.
- **Stereo 0°**: one curve, one pen, "Left and right". Harmonic ignores Stereo here, as today: its two
  curves are the lows and the highs of the left channel.
- **Auto-pan under 12 %**: one tag, "±5 %", at the centre; from 12 % up, one tag a side.
- **8/1 at 20 BPM**: the axis reads seconds.
- **Edge with a sine or a triangle, Swing with Free, Crossover out of Harmonic**: dim, still readable,
  the reason in the hint as today.
- **Silence**: the pens go on (the LFO does) and are hollow; the jewel is dark.
- **Stopped or bypassed**: the last picture holds for the frame's stale time, then no pens and a dark
  jewel. The controls work.
- **Before `T_CYCLE` exists** (a host with an older engine): it reads 0; the pens stay in the first pair,
  in the right place for Start.

## Every word

Example values are the board's state. "from" is the SVG anchor. Header and footer are the frame's.

<!-- words -->
| x | baseline | from | type | colour | English | Spanish |
|---|---|---|---|---|---|---|
| 68.0 | 90.0 | end | mono 11/400 | CHART_DIM | 0 | = |
| 68.0 | 142.0 | end | mono 11/400 | CHART_DIM | −3 | = |
| 68.0 | 178.8 | end | mono 11/400 | CHART_DIM | −6 | = |
| 68.0 | 223.3 | end | mono 11/400 | CHART_DIM | −12 | = |
| 68.0 | 268.0 | end | mono 11/400 | CHART_DIM | −∞ | = |
| 68.0 | 245.6 | end | sans 11/500 | CHART_DIM | dB | = |
| 76.0 | 282.0 | middle | mono 11/400 | CHART_DIM | 0 | = |
| 283.0 | 282.0 | middle | mono 11/400 | CHART_DIM | 81 | = |
| 490.0 | 282.0 | middle | mono 11/400 | CHART_DIM | 161 | = |
| 697.0 | 282.0 | middle | mono 11/400 | CHART_DIM | 242 | = |
| 904.0 | 282.0 | middle | mono 11/400 | CHART_DIM | 323 | = |
| 916.9 | 282.0 | start | sans 11/500 | CHART_DIM | ms | = |
| 919.0 | 210.5 | start | sans 11/600 +0.06em | CHART_DIM | DIP | VALLE |
| 919.0 | 224.0 | start | mono 12/500 | CHART_INK | −12 dB | = |
| 96.0 | 68.0 | start | sans 11.5/500 | CHART_INK | Left | Izquierdo |
| 151.8 (es 181.7) | 68.0 | start | sans 11.5/500 | CHART_INK | Right | Derecho |
| 490.7 | 68.0 | middle | sans 11.5/600 +0.12em | CHART_DIM | LEVEL OVER TWO CYCLES | NIVEL EN DOS CICLOS |
| 904.0 | 68.0 | end | mono 12.5/500 | CHART_INK | 6.20 Hz | = |
| 115.7 | 336.0 | middle | sans 11.5/600 +0.12em | LABEL | MODE | MODO |
| 65.3 | 386.0 | middle | sans 11/600 +0.05em | ACC_T | TREMOLO | TRÉMOLO |
| 115.3 | 369.0 | middle | sans 11/600 +0.05em | LABEL | AUTO-PAN | AUTOPANEO |
| 167.3 | 386.0 | middle | sans 11/600 +0.05em | LABEL | HARMONIC | ARMÓNICO |
| 115.7 | 495.5 | middle | sans 11/600 +0.12em | DIM | BEAT | PULSO |
| 252.7 | 336.0 | middle | sans 11.5/600 +0.12em | LABEL | CLOCK | RELOJ |
| 252.3 | 383.0 | middle | sans 11/600 +0.05em | ACC_T | FREE | LIBRE |
| 252.3 | 435.0 | middle | sans 11/600 +0.05em | DIM; Paper LABEL | SYNC | TEMPO |
| 252.0 | 495.5 | middle | mono 11/500 | DIM | 120 BPM | = |
| 366.7 | 336.0 | middle | sans 11.5/600 +0.12em | LABEL | SPEED | VELOCIDAD |
| 319.3 | 458.7 | middle | mono 11/500 | DIM | 0.05 | = |
| 304.6 | 392.7 | middle | mono 11/500 | DIM | 0.2 | = |
| 366.0 | 353.9 | middle | mono 11/500 | DIM | 1 | = |
| 421.4 | 394.6 | middle | mono 11/500 | DIM | 5 | = |
| 409.4 | 455.4 | middle | mono 11/500 | DIM | 20 | = |
| 342.5 | 495.6 | start | mono 13/500 | INK | 6.20 | = |
| 376.7 | 495.6 | start | sans 11/500 | DIM | Hz | = |
| 507.0 | 336.0 | middle | sans 13/600 +0.16em | LABEL | INTENSITY | INTENSIDAD |
| 455.7 | 462.3 | middle | mono 11/500 | DIM | 0 | = |
| 438.2 | 383.9 | middle | mono 11/500 | DIM | 25 | = |
| 573.8 | 383.9 | middle | mono 11/500 | DIM | 75 | = |
| 559.6 | 465.6 | middle | mono 11/500 | DIM | 100 | = |
| 491.0 | 495.9 | start | mono 14/500 | INK | 75 | = |
| 510.8 | 495.9 | start | sans 11/500 | DIM | % | = |
| 632.7 | 336.0 | middle | sans 11.5/600 +0.12em | LABEL | STEREO | ESTÉREO |
| 597.3 | 446.7 | middle | mono 11/500 | DIM | 0 | = |
| 632.0 | 363.9 | middle | mono 11/500 | DIM | 90 | = |
| 670.0 | 450.0 | middle | mono 11/500 | DIM | 180 | = |
| 632.0 | 495.6 | middle | mono 13/500 | INK | 90° | = |
| 782.7 | 336.0 | middle | sans 11.5/600 +0.12em | LABEL | SHAPE | FORMA |
| 782.0 | 495.2 | middle | sans 12.5/500 | INK | Square | Cuadrada |
| 925.7 | 336.0 | middle | sans 11.5/600 +0.12em | LABEL | EDGE | BORDE |
| 890.3 | 446.7 | middle | mono 11/500 | DIM | 0 | = |
| 925.0 | 363.9 | middle | mono 11/500 | DIM | 50 | = |
| 963.0 | 450.0 | middle | mono 11/500 | DIM | 100 | = |
| 910.6 | 495.6 | start | mono 13/500 | INK | 35 | = |
| 929.2 | 495.6 | start | sans 11/500 | DIM | % | = |
| 107.0 | 554.0 | start | sans 11.5/600 +0.12em | DIM | CROSSOVER | CRUCE |
| 125.4 | 579.5 | start | mono 13/500 | DIM | 700 | = |
| 151.8 | 579.5 | start | sans 11/500 | DIM | Hz | = |
| 325.0 | 554.0 | start | sans 11.5/600 +0.12em | DIM | SWING | = |
| 348.6 | 579.5 | start | mono 13/500 | DIM | 25 | = |
| 367.2 | 579.5 | start | sans 11/500 | DIM | % | = |
| 563.0 | 554.0 | start | sans 11.5/600 +0.12em | LABEL | START | INICIO |
| 601.0 | 579.5 | middle | mono 13/500 | INK | 0° | = |
| 829.0 | 554.0 | start | sans 11.5/600 +0.12em | LABEL | OUTPUT | SALIDA |
| 843.1 | 579.5 | start | mono 13/500 | INK | +3.3 | = |
| 877.3 | 579.5 | start | sans 11/500 | DIM | dB | = |
<!-- /words -->

## Colours

`SHELL_*` and `FOOT` dress the header and footer, which the frame draws: keep the unit's present ones
(Paper's header on the board is a stand-in).

"new" = not in `kit/skin/boards_tremor.rs`; add it through `tools/design/r51faces/gen_rust.py`, never by
hand.

<!-- colours -->
| board | Slate | Night | Paper | token today |
|---|---|---|---|---|
| TRACE_L | #16614f | #16614f | #16614f | `trace_l` |
| CHART_INK | #1d2a25 | #1d2a25 | #1d2a25 | `chart_ink` |
| CHART_DIM | #3d5249 | #3d5249 | #3d5249 | `chart_dim` |
| POINTER | #f4f6f2 | #f4f6f2 | #f4f6f2 | `pointer` |
| JEWEL[0] | #eafff6 | #eafff6 | #eafff6 | `jewel_hot` |
| JEWEL[1] | #3fcf9f | #3fcf9f | #3fcf9f | new |
| JEWEL[2] | #0f5a42 | #0f5a42 | #0f5a42 | `jewel_deep` |
| TOLEX[0] | #1d2826 | #111816 | #c8b48e | new |
| TOLEX[1] | #2c3a37 | #1d2725 | #d8c6a3 | new |
| TOLEX[2] | #0f1614 | #070a09 | #a8946c | new |
| PLATE[0] | #232927 | #171c1a | #eee8da | new |
| PLATE[1] | #141817 | #0c0f0e | #dbd2be | new |
| EDGE | #000000 | #000000 | #857b64 | new |
| LABEL | #d3ddd7 | #cdd8d1 | #2b332f | `label` |
| DIM | #9fb1aa | #98aaa3 | #4b554f | `dim` |
| INK | #e8efe9 | #e3ebe5 | #1b211e | `ink` |
| ACC | #3fcf9f | #3fcf9f | #137a57 | `acc` |
| ACC_T | #3fcf9f | #3fcf9f | #09583e | `acc_t` |
| MARK | #dfe6e1 | #d0dad3 | #2a2f2c | new |
| MARK_DIM | #7f918a | #71827b | #6f776e | new |
| ARC_DIM | #5d7a70 | #56736a | #7f958b | new |
| WELL | #0a0d0c | #060807 | #fbf8ef | `well` |
| WELL_EDGE | #000000 | #000000 | #8a8270 | `well_edge` |
| RULE | #000000 | #000000 | #9a9078 | new |
| ROCK[0] | #2f3634 | #272d2c | #f7f2e6 | `rock_off0` |
| ROCK[1] | #1a1f1e | #141817 | #ddd4c0 | `rock_off1` |
| ROCK_ON[0] | #0f1312 | #0a0d0c | #c9c0aa | `rock_on0` |
| ROCK_ON[1] | #202725 | #181e1c | #e0d8c6 | `rock_on1` |
| ROCK_BG | #050606 | #030404 | #6e6754 | `rock_bg` |
| BTN[0] | #333c39 | #29302e | #f9f5ea | new |
| BTN[1] | #1d2321 | #151a18 | #ddd4c0 | new |
| BTN_ON | #0d1211 | #090c0b | #fbf8ef | `btn_on` |
| REAR | #121917 | #0a0e0d | #e6dfcd | new |
| BODY | #22282a | #1d2224 | #22282a | new |
| SCREW | #8d949c | #7d848c | #7d848c | `screw` |
| TRACE_R | #9a6312 | #82520c | #a0660f | new |
| PAPER[0] | #ece7d7 | #d3cdba | #fbf9f2 | new |
| PAPER[1] | #dfd8c4 | #cac3af | #f0ecdf | new |
| GRID[0] | #d2d6c6 | #bcbfab | #dfe4d7 | new |
| GRID[1] | #aab9ab | #97a596 | #b3c3b6 | new |
| BEZEL[0] | #eef1ee | #c4c9c4 | #f8faf8 | new |
| BEZEL[1] | #a4aba5 | #7f8680 | #aeb5af | new |
| BEZEL[2] | #676e68 | #4a514b | #616863 | new |
| FOOT | #1b2422 | #0f1513 | #e9dfc9 | new |
| SHELL_INK | #dfe7e2 | #d5ded8 | #2a2a22 | new |
| SHELL_DIM | #a9b9b2 | #9caca5 | #4a4636 | new |
| SHELL_WELL | #101716 | #080c0b | #e6dbc1 | new |
| SHELL_EDGE | #080c0b | #030504 | #99875f | new |
| GLOW (number) | 0 | 2.2 | 0 | |
| SHADE (number) | 0.5 | 0.6 | 0.18 | |
<!-- /colours -->
