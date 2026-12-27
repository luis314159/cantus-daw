# Tremor — as built (round 51, polish)

The approved board (`tremor-slate.png` and its sisters, `tremor-build.md`) in code. **Written without
building**: no test here has run yet.

| File (`crates/cantus-ui/src/views/fx/`) | What is in it |
|---|---|
| `tremor_amp.rs` | what is drawn when, one reading a frame for the pens and the jewel, the covering |
| `tremor_amp_chart.rs` | the chrome, the paper, the scales, the two bodies, the pens, the dip, the title row |
| `tremor_amp_plate.rs` | the plate, the mode's pointer knob, the jewel, the rocker, the shapes, the rear plate |
| `tremor_amp_dials.rs` | the eight dials and their wells |
| `modfx_live.rs` | whether the engine speaks (shared with Vibrans) |

Colours: `boards_tremor.rs`, from `python tools/design/r51faces/gen_rust.py tremor`. The kit's old dial,
selector, jewel, rocker, bezel and chrome (`kit/board.rs`) had no other user and are gone.

## The fault

The playhead counted Start and Swing twice, in both faces, and so did the jewel. The unit now also says
which cycle it is in (`tremor::T_CYCLE`, slot 10; no sound changes) and `tremor::place_at` puts the phase
back on the chart. The test came first, in a commit of its own (`fx_tremor`,
`the_head_stands_where_the_unit_is`).

## What differs from the board, and why

1. **One unit on the time axis.** The sheet gives seconds to each word from 10 000 ms on; "5000, 10.0,
   15.0 s" would be read wrong. When the two cycles take 10 s or more, every word is in seconds.
2. **No key `modfx.dotted`.** The note values were already in both languages (`modfx.div.0` … `16`), only
   not used here. `modfx::div_word` reads them; Tremor, Vibrans, Fluctus, Phasis, Concentus and Delay share it.
3. **The tempo while it rests** is the song's, from the transport; while the engine speaks, `tel::TEMPO`.
4. **Pens and jewel wake at the second block** seen: the first may be an old reading left standing.
5. **Drawing means**: the vinyl is the kit's tile, not the board's noise; Night's bloom is two wider arcs
   and the kit's glow line, not a blur; the shadows are the kit's feathered ones.
6. **Modulation rings** stand at r+4 and out, 4 points clear of the printed words; they cross the ticks.
7. **Zero has no sign** in Output ("0.0 dB"), as on the board (`modfx::level_pill`).

## Rests

The window asks for frames while blocks come and for half a second after; then the pens and the jewel are
drawn off once and nothing more is asked. Bypassed, at once. *Classic* asks as it always did.

## What holds it

`tests/tremor_picture_e2e.rs` reads the painted vertices at 200 % through the boot path and the real
engine: the curves against `movement_at`, the pen against the song's place and `tel::MOD_L` with Start and
Swing, the jewel's brightness, rest and bypass, the lifted pen (the one state fed by hand), the dip and
the axis in words, the crowded settings in both languages, the gestures. `tremor_face_e2e` keeps the
controls and *Classic*; `boards_tests::tremor_inks_hold` the contrast.

## Only a picture can tell

- The knobs' flutes at 100 % on a 1× screen, and whether the pointer knob's bar reads as one piece.
- The chrome's inner line of light and the brushed plate's lines (0.7 wide, snapped to a pixel).
- The covering's grain on Paper.
- The jewel's halo at full level beside the word Beat.
