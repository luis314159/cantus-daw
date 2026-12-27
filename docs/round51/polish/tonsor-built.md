# Tonsor — as built (round 51, polish)

The face of `tonsor-build.md` in code, on branch `r51/p-imptons`. Not compiled and not run when
this was written: read as a compiler would, `rustfmt --check` clean.

| File (`crates/cantus-ui/src/…`) | What it holds |
|---|---|
| `views/fx/tonsor_blade.rs` | the readings of a frame (`Now`, `Strip`, `Wave`), rest, the ground and the card |
| `views/fx/tonsor_scope.rs` | the wave, the five seconds, the curve, the numbers, the meters |
| `views/fx/tonsor_controls.rs`, `tonsor_knobs.rs` | the ceiling's handle, the boxes, the bats, the column, the Δ key; the knobs |
| `views/fx/board_parts.rs` | what this face and Impetus's share: keys, wells, metal, a line's ends, `Pulse` |
| `kit/skin/boards_tonsor.rs` | the palette, generated (`python tools/design/r51faces/gen_rust.py tonsor`) |
| `kit/skin/textures.rs` | `Tile::Twill`, a new tile; `Tile::Carbon` untouched |

Classic, `transfer()`, the inspector's picture and the sound are as they were.

## What differs from the board, and why

- **Two times, two panes.** The board had the wave (a third of a second) and the cut (five seconds) in
  one frame over one axis, so the wave read as five seconds too. Each has its own pane now, and the
  wave its own times under its lines: −300, −200, −100 ms, now (every 50 ms at 96 kHz and over). The
  wave's middle is 3 pt higher and the strip 8 pt shorter; the board's script draws it so, its
  pictures are from before.
- **The chosen word in Paper** is `#733100`, not `#823700`: 4.28:1 over the twill's dark threads.
- **The cut of now** is `max(REDUCTION, GUARD)`, as the script draws it and the strip and the meter
  need; the sheet's table says `REDUCTION` alone. One number in three places, or they contradict.
- **Nothing cut**: the strip's half line is left out while `tonsor.idle` stands there, because it
  would run through the words.
- **The wave's first point or two** are not drawn once the analyser's buffer is full: the unit's
  latency leaves them with no output to compare. The trace starts about 2 pt to the right of the grid.
- **Strip gaps**: columns skipped between two readings take the later one, as the sheet says, up to a
  quarter of a second. Past that (the editor was not drawn) only the last four take it — the 50 ms
  the unit holds — and the rest stay empty, since nobody read them.
- **Rest**: bypassed, the picture goes to silence at once (the unit publishes nothing while bypassed,
  so what is there is old). Stopped, 250 ms and 16 frames after the last block. The frame's own meter
  empties with it.
- **The modulation ring** runs between the scale's marks and its figures (r + 12.5); two sources reach
  the figures' ring.
- **The levers' tip** is a radial light drawn in rings, not SVG's offset gradient; **Night's bloom** is
  the brush's glow line, not a blur.
- **The twill in Paper**: threads up to 5/255 from the board (one tile, tinted by two tokens).
- The badge keeps `face.tonsor.delta_badge`, as the sheet decides.
- `face.tonsor.sample` is retired: the True peak lever now says On and Off.

## The ceiling while oversampled

At 2× and over with True peak off, the output passes the ceiling, and the wave shows it: only what the
curve changes is band-limited, so the top of the band goes round the clip (+2.4 dB in the end-to-end
test's song, a hard ceiling 18 dB into it). At 1× nothing passes it. The sound was not touched.

## Left for whoever integrates

`kit/board.rs` keeps `bat`, `BatInk` and `legend_box`, which no face uses now. They were left because
other branches build on that file; remove them once those are merged.

## What only a picture can tell

- The twill at 75 %, 100 % and 200 %: no moiré, no seam every 20 pt.
- The handle over the upper blade at 0 dB (its name clear of the legend) and at −24 dB.
- The bat levers' three positions of Curve, and their light in Paper.
- Knurl on Output (r 25) at 75 %: ridges, not a grey ring.
- Spanish at 75 %: TRANSICIÓN beside SOBREMUESTREO; PROTECCIÓN TP before its number.
- Night: the trace's bloom does not wash the red.
