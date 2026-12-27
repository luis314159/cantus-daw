# Fluctus — as built (round 51, polish)

The face of `fluctus-build.md` in code, on branch `r51/p-fluctus`. Not compiled and not run when this
was written: read as a compiler would, `rustfmt --check` clean.

| File (`crates/cantus-ui/src/…`) | What it holds |
|---|---|
| `views/fx/fluctus_editor.rs` | what the face remembers, the readings of a frame (`Editor::hear`, `Now`), rest, the cloth |
| `views/fx/fluctus_sound.rs` | one cycle of the sound, before and after; which cycle the head is in |
| `views/fx/fluctus_level.rs` | the two lines: the shape as drawn, the level the unit gives |
| `views/fx/fluctus_glass.rs`, `fluctus_draw.rs` | the glass; the pointer's work on it |
| `views/fx/fluctus_strip.rs`, `fluctus_shelf.rs`, `fluctus_controls.rs` | the chosen point, the library, the three cards |
| `views/fx/fluctus_parts.rs` | cards, wells, keys, the point's disc |
| `kit/skin/textures.rs` | `Tile::Cloth`, a tile of its own |
| `kit/skin/boards_fluctus.rs` | the palette, generated (`python tools/design/r51faces/gen_rust.py fluctus`) |

**The two faults** each have their failing test in a commit before the fix:
`the_head_never_jumps_back` and `a_restart_leaves_the_rest_of_the_cycle_as_it_was`. The engine and
the sound are untouched, and no reading was added.

## What differs from the board, and why

- **The level is placed at the end of each step** when there is Smoothing, not at its middle: that is
  where the engine's glide has run, and it is within 1 % of the DSP. Both lines are thinned to a
  thousandth of the height before they are drawn.
- **Output is undone when the sound is taken**, not when it is drawn: turning it while the song is
  stopped does not move a picture of what was heard before.
- **In silence the pairs are not taken.** They go on arriving as zeros and would wipe the cycle; the
  picture stays as last heard. Bypassed, it is cleared.
- **The tempo** is the host's while the unit tells nothing; before, 120 was assumed.
- **The lines' tip has a key of its own**, `fluctus.lines_tip`: Classic still reads
  `fluctus.curve_tip`. It shows within 5 points of either line and over the title and legend.
- **Out of use means out of use**: Tension on a Hold segment, Sensitivity and the field outside Audio
  take no hand, and their tips say why (three strings more than the sheet's).
- **Depth's modulation rings run inside its value ring**; outside there is no room four points clear of
  the name. Two fit clear of the light; a third touches it.
- **The chosen point is drawn over its neighbours**, so its number is always read.
- **Mine** shows four rows; its scroll bar stands between the tiles and the glass.
- **In another DAW** the field's place holds two keys in Audio, its own input and the sidechain.
- **Night's bloom** is the brush's glow line, not a blur; the cap's glint of two radial washes is one
  ramp; the field's corners are the kit's 3.5, not 4.
- **Classic** is as it was, except that Spanish writes its title's note value as the rest of the
  interface does (1/4P). `modfx::DIV_NAMES` had no other reader and is gone.

## Two faults of the hand, mended in both faces

Classic had the same two in code of its own; both now take what is under the press with
`fluctus_curve::grab`. The failing tests came first (`fluctus_face/gestures.rs`, `fx_fluctus.rs`).

- **A point taken off its centre keeps its distance** from the pointer for the whole drag. In the second
  cycle it stays in the cycle it was taken in and stops at its ends; it used to jump from one end of the
  curve to the other there.
- **A held segment does not bend**: the drag changes nothing and opens no step of undo, the pointer turns
  to "not allowed" and, in the new face, the tip says why. Over a segment that bends the pointer shows up
  and down.

The grid is as it was: a point that stands off it lands on it as soon as it moves (Shift: off the grid).

## What only a picture can tell

- The cloth at 75 %, 100 % and 200 %, above all in Paper: woven, never a moiré.
- Two lines at Depth 45 % and one at 100 % with no Smoothing.
- The floor's word in the place of 50 % (Depth 50) and beside 0 % (Depth 90).
- Offset 25 % in both languages: Beat / Pulso, Start / Inicio, clear of the ruler; at 2 % and 98 % too.
- PROFUNDIDAD over its ring and SENSIBILIDAD beside DISPARO, whole.
- "1/4D · 726 ms at 124 BPM" clear of CICLO; the empty shelf; the field dim and lit.
- One and two sources of modulation on Depth and on a small ring.
