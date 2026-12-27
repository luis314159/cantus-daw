# Impetus — as built (round 51, polish)

The face of `impetus-build.md` in code, on branch `r51/p-imptons`. Not compiled and not run when
this was written: read as a compiler would, `rustfmt --check` clean.

| File (`crates/…`) | What it holds |
|---|---|
| `cantus-ui/src/views/fx/impetus_knobs.rs` | the readings of a frame (`Now`), rest, the vinyl and the plates |
| `cantus-ui/src/views/fx/impetus_hit.rs` | the test hit (`Hit`) and the last three seconds (`Reel`) |
| `cantus-ui/src/views/fx/impetus_glass.rs` | the bezel, the two windows, their scales, marks and words |
| `cantus-ui/src/views/fx/impetus_controls.rs`, `impetus_heads.rs` | meters, Output, Δ, the band, the field; the chicken heads |
| `cantus-ui/src/kit/skin/boards_impetus.rs` | the palette, generated (`python tools/design/r51faces/gen_rust.py impetus`) |
| `cantus-dsp/src/dynfx_meter.rs`, `impetus.rs` | a history column of four readings, twelve of them, for Impetus alone |

**The telemetry**: the fourth reading is the larger of |L| and |R| after the shaping, before Output and
before the Δ swap. The null came first (`impetus_tests.rs`): what the unit plays is its own law's, to
the bit. The other units keep 3 × 16.

Classic, `hit_response()`, the inspector's picture and the sound are as they were.

## What differs from the board, and why

- **Bypassed, the picture rests at once.** The sheet lets the live window run out to flat; the unit
  publishes nothing while bypassed, so what would run out is old.
- **The dB lines** keep the script's order (0, +24, +12, +6, −12, −24, −6), not the sheet's.
- **A stall longer than the ring** (128 ms at 48 kHz) leaves blank columns where it was: the engine no
  longer holds them, and the rest stays at its right time.
- **The dimmed scale** (Crossover with the whole band) is lighter in Slate and Night and darker in Paper
  than the board's: its figures are words, at 4.5:1 now and not 3:1.
- **`impetus.idle`** stands on the glass only with both amounts at exactly 0 %; a reading is hidden
  within half a per cent of 0.
- **The field's lamp** is a dim ring while the chosen strip sends nothing. The board draws it only lit.
- **In another DAW** (the plug-in's own sidechain) the field's place holds two lamp keys, its own signal
  and the sidechain, as there are no strips to list.
- **Crossover with the whole band** is dimmed and still turns, as the sheet decides; before, it was
  disabled.
- **The vinyl** is the kit's fine tolex tile under a light tint and a shade as deep as the board's, not
  its bump filter.
- **The heads' light** has the board's middle stop at 0.4 brought to the kit's half-way stop; **Night's
  bloom** is the brush's glow line, not a blur.
- **The modulation ring** runs between the scale's marks and its figures.
- The badge keeps `face.impetus.delta_badge`, as the sheet decides. `face.impetus.hit` is retired.

## Left for whoever integrates

`kit/board.rs` keeps `chicken` and `ChickenInk`, and `views/fx/board.rs` `delta_key` and `DeltaInk`,
which no face uses now. They were left because other branches build on those files.

`impetus.rs` was over 600 lines before this and is 648 now: Classic lives in it.

## What only a picture can tell

- The vinyl's grain at 75 %, 100 % and 200 %, above all in Paper: leather, not noise.
- The chicken heads' noses and backs at −100, 0 and +100 %: one shape, no seam where they join.
- The figures of the glass, unit included, in one mono face: +14.4 dB, 0.0 / −5.0 dB, −3 s, 400 ms.
- Speed at 50 ms with Length at 20 ms: the two names apart; Length past 400 ms: its mark at the edge.
- Spanish: SOSTENIDO and its number against the violet; the badge clear of EN VIVO, 3 SEGUNDOS.
- The rings of two modulation sources on the small heads, clear of the figures and of the names.
