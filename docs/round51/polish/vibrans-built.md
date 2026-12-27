# Vibrans — as built (round 51, polish)

The approved board (`vibrans-slate.png` and its sisters, `vibrans-build.md`) in code. **Written without
building**: no test here has run yet.

| File (`crates/cantus-ui/src/views/fx/`) | What is in it |
|---|---|
| `vibrans_ribbon.rs` | what is drawn when, one reading a frame for the beads and the note, the card, the handle |
| `vibrans_ribbon_geo.rs` | where the note lies: the time, the measured cycle, the arrow, the two channels' curves |
| `vibrans_ribbon_lcd.rs` | the LCD: scales, the ribbon and its surface, the measures, the beads |
| `vibrans_ribbon_glass.rs` | the lower glass: keys, the six knobs, their wells |
| `vibrans_ribbon_tests.rs` | the geometry's law over every rate, note value, tempo and rise |

Colours: `boards_vibrans.rs`, from `python tools/design/r51faces/gen_rust.py vibrans` (the generator now
also takes a tuple of numbers, for `FOP`). The kit's `notch` and `scale` had no other user and are gone.
Shared with Tremor: `modfx::Live`, `tempo_now`, `div_of`, `div_word`, and the tests' `mod_picture/rig.rs`.

## What differs from the board, and why

1. **A hair more time across in seven corner cases.** With a rise near 2 s and a cycle of about 0.8 s the
   sheet's formula left the measured cycle's end up to a point outside the plot. The span then grows by
   what is missing (under 1 %).
2. **The depth's arrow may stand before the cycle.** When the cycle ends at the picture's edge, "22 past
   it, at most 948" put the arrow on the cycle's end mark; there it stands 22 before it, still at full depth.
3. **No key `modfx.dotted`**: the note values were already in both languages (see `tremor-built.md`).
4. **The tempo while it rests** is the song's, from the transport (it was a fixed 120).
5. **Beads and note wake at the second block** seen: the first may be an old reading left standing.
6. **The handle holds its values unrounded** while dragged. A point is less than a cent, and today a slow
   drag upward was rounded away and never moved. A double-click on it sets rise and depth
   to their defaults in one undo step (*Classic* is as it was).
7. **Drawing means**: blurs are feathered shapes and fading rings; the dome's light is a gradient down it.
   Glow only in the dark rooms.
8. **Modulation rings** stand at r+4 and out; they cross the printed marks, not the words.
9. **Zero has no sign** in Output (`modfx::level_pill`).

## Rests

The window asks for frames while blocks come and for half a second after; then the beads and the note are
drawn off once and nothing more is asked. Bypassed, at once. *Classic* asks as it always did.

## What holds it

`tests/vibrans_picture_e2e.rs` reads the painted vertices at 200 % through the boot path and the real
engine: the edges against `pitch_at` in cents and seconds, the surface's colour on both sides of a
crossing, the dry line's strength, the beads against the song's beat, `PHASE_L` and `T_RISE`, the note
named against `T_PITCH`, rest and bypass, the crowded settings in both languages, the gestures, the
handle. Silence is the one state fed by hand. `vibrans_ribbon_tests.rs` sweeps the geometry and the
measures' words; `boards_tests::vibrans_inks_hold` the contrast; `fx_vibrans` still holds the pitch drawn
to the pitch played.

## Only a picture can tell

- The ribbon at 15 Hz and at 180° (dense on purpose), and the two surfaces' weight on Paper.
- The knob's dome and its dot at 100 % on a 1x screen.
- The notches where the two glasses meet, and Night's glow round the lit keys.
- The rise's thin line down to the handle beside the note's dashes when the rise is a few points wide.
