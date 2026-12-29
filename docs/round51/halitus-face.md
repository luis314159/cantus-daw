# Round 51 — the face of Halitus, the saxophone: a design, no program code

**Branch:** `r51/halitus-face`, from `r51/integration` (`9b60d5027`). Pictures and scripts only: nothing under `crates/` changed, nothing was built with cargo. The boards are in `docs/round51/halitus-face/`, the scripts in `tools/design/r51halitus/`.

The saxophone itself is the picture; there is no person in it. When a note sounds, its real fingering is on the instrument, the tube opens along the breath's way as far as the first open hole, and the sound leaves there.

## Boards

| File (each at `-100` and `-200`) | What |
|---|---|
| `tocar-noche-alto-reposo`, `tocar-papel-alto-reposo` | Play, alto at rest |
| `tocar-noche-alto-sonando`, `tocar-papel-alto-sonando` | Play, alto, A4 (written F♯5) at *f*, «Alto de balada» |
| `tocar-noche-tenor-sonando`, `tocar-papel-tenor-sonando` | Play, tenor, C3 (written D4) at *mf*, «Tenor ahumado» |
| `editar-noche-alto-sonando`, `editar-papel-alto-sonando` | Edit |
| `gestos` | a sheet, not a state of the window: what the hand can take hold of |

## What each part shows, and from what

| Part | Shows | Source that exists today |
|---|---|---|
| Lit touches, moved cups | the fingering of the note sounding | `tel::KEY`, `tel::INSTRUMENT`, and the fingering table below |
| The breath in the tube | from the mouthpiece to the first open hole; wide where the pressure swells, narrow where it stands still (one belly in the first register, two in the second) | computed from the note and the bore |
| Its brightness and width | the dynamic | `tel::DYNAMIC`, 0 (*pp*) to 4 (*ff*) |
| Sparks in it | the breath's noise | `aire` |
| Light round a cup's rim, or in the bell's mouth | where the sound leaves: the first open hole, less at each one after it, the bell for the lowest note | the fingering |
| Big note, «escrita», the dynamic's mark, the finger chart | the note heard, the note a player reads, how loud, the fingering as teachers write it | `tel::KEY`, + 9 (alto) or + 14 (tenor); `tel::DYNAMIC` |
| «La caña» | the mouthpiece cut open: between the two brass lines, how far the reed swings at this dynamic | `reed_cycles.json`, five dynamics for each instrument |
| «Abertura» (Edit) | the reed's opening over one period, and for how long it is shut | the same table; the period from `tel::KEY` |
| «Vibrato» | the pitch over the note's first second and a half: straight for 0.25 s, then growing over 0.4 s | the player's own `vib_wave`, `vib.depth`, `vib.rate` |
| The hairpin | the dynamic, on a crescendo's own sign | `tel::DYNAMIC` |
| The keyboard | the key sounding; a brass line over the keys the instrument reaches, the others dimmed | `tel::KEY`, `Instrument::range()` |

At rest there is no breath, no lit key and no note: the instrument, the curtain and the finger chart with nothing held, so nothing jumps when a note comes. The mouthpiece keeps only the place its turbulence would reach, with its handle. A folded note writes the existing «Llevada por octavas a su registro» under the finger chart (not on a board).

**What is not a measurement of the note.** The telemetry carries no breath envelope, no reed and no vibrato phase. The ribbon's shape is a cone's standing wave, with the fall along the bore flattened (1/r drawn as r to the −0.25) or only the neck would shine. The reed's cycle is the reference model's (`modal_sax.py`, v31) at one note for each instrument, held steady, without noise or wander. The reed's opening is drawn wider than to scale.

## What each gesture moves

| Hold | Drag | Control |
|---|---|---|
| the tube | along it | plays the note whose first open hole is there, through the same path as the on-screen keyboard; Shift adds the octave key |
| the mouthpiece | along the cork | `fine`; the picture moves ±3 px over ±100 cents, not to scale |
| the bell | up and down | `gain` |
| the end of the turbulence | into the mouthpiece | `aire` |
| the dot on the vibrato's wave | up and down, sideways | `vib.depth`, `vib.rate` |
| a tile, a switch, a knob, the die | as in every face | `inst`, `legato`, `dyn.src`, `bend`, `transpose`, `seed`, … |

The hairpin is read only. Every other control has its knob too, so no gesture is the only way to a control. One drag is one undo step.

## The fingerings

Alto and tenor share them by the written note. The source is the band-method chart at <https://lhsbandofgold.org/wp-content/uploads/2020/10/Fingering-Chart-Saxophones.pdf> (its E♭ alto and B♭ tenor pages, first fingering of each note), compared by eye with the table in `fingering.py`. Written F♯4 and F♯5 are the middle finger's; B♭4 the side key; F6 the palm key.

Two checks:

- `fingering.py`: for all 64 notes, the linkages close and open the cups so that the first open hole down the bore gives that note.
- `check_bore.py`: the way down the drawn bore to that hole against c / 2f, for the 16 notes of the first register. A straight line of slope 1.07 (alto) and 1.05 (tenor), residue 1.9 cm and 3.1 cm rms. The worst are the alto's low B♭ (4.2 cm) and the tenor's low C♯ (6.7 cm): those holes were placed from photographs, not measured on an instrument.

## How it would be built

The picture is rendered beforehand (our own model, `sax_model.py` and `sax_build.py`, lit in Mitsuba 3; no photograph and no generated image in it). From below:

1. the curtain with the instrument's shadow, half size;
2. the instrument at rest, 884 × 1052;
3. a piece for every key that has moved, from one sheet;
4. the breath: a dark strip and a light one along 97 points of the bore;
5. the keywork over the breath;
6. lit touches, light at the holes, sparks, words.

For step 5 the app needs the keywork as its own cut, which the sheet below does not hold yet: either a second picture with the body transparent, or a cover mask. Mitsuba's cover is already there (`cover.py`).

**Files, measured:** alto 335 KB at rest, 241 KB of pieces (46 of them, 512 × 399), 57 KB for its two curtains; tenor 305, 204 and 58 KB. They are in `docs/round51/halitus-face/layers/`. **1.2 MB together**; the keywork's cut comes on top, about 0.3 MB if it is a second picture (an estimate). PNG, the only format `cantus-ui` reads. Decoded, one instrument takes about 5 MB; only the one shown is loaded.

**The pieces against a true render** of the same fingering, over the instrument's own pixels (levels of 255):

| Note | mean error | pixels off by more than 32 | the same with no key moved |
|---|---|---|---|
| alto C♯3 | 1.8 | 1.4 % | 10.4 % |
| alto C4 | 0.5 | 0.4 % | 1.9 % |
| alto A4 | 1.2 | 1.0 % | 4.9 % |
| tenor C3 | 1.3 | 0.9 % | 5.9 % |
| tenor A♭4 | 0.4 | 0.3 % | 2.1 % |

What is left is a key's reflection in its neighbours. The boards are drawn from these layers, not from the true renders.

**Frame cost, estimated and not measured:** about 1 500 triangles in three textures, no picture recomposed when a note changes. The scene repaints only while a note sounds; at rest it asks for no frame.

**Code, estimated:** `halitus_front.rs` (places, gestures) 500 lines, the picture 350, the four displays 450, fingerings 160, the places' table 200 (`places.json`, 9 KB), the skin 130, tests 500: about **2 300 lines**. It follows Arcus's front (`arcus_front*.rs`, 2 640 lines).

**Skin:** «Club», petrol blue and brass, one sheet for dark themes and one for light. The petrol of Lapsus and of Cribrum's colourway is near: the house rule on accents must be checked in `skin/` before it is coded.

**New strings**, both locales: «escrita», «La caña», «Abertura», «cerrada», «un periodo». Everything else exists.

## Tests it needs

- End to end, through `CantusApp::assemble` and the real engine: a note on the keyboard lights that note's touches; a drag on the tube sounds the note under it and lets it go; every gesture of the table moves its control and undoes in one step.
- The 64 fingerings, each touch by name, against the chart's table written out in the test; the first open hole gives the note.
- Every hit area against the picture at 100, 125, 150 and 200 %, alto and tenor.
- At rest no frame is asked for (`idle_repaint_e2e`); a frame budget beside Arcus's.
- The classic panel and this face hold the same controls and touch no sound.
- Text 4.5:1 and marks 3:1 in every theme; no covered data; both locales at the narrowest window.

## Drawing it again

`tools/design/r51halitus/`: `render_sax.py` (an instrument at rest, with every key moved, or fingering a note), `cover.py`, `curtain.py`, then `places.py`, `picture.py` (`compare`, `sizes`) and `window.py all <folder>`, `check_window.py`. The folder of the layers goes in `HALITUS_LAYERS`. Mitsuba 3.10 is needed for the first three (a `pip --target` folder named in `MITSUBA_LIB`; the shared environment was left as it was); no denoiser was used. `window.py` rasterises with headless Edge through `tools/design/render.py`, where a bug was fixed: the semibold italic was taken for the regular face.

## Checked on the boards

- Every board was looked at whole at 200 %, and the alto and the tenor beside photographs 09 and 17 of the reference folder (those pictures are not in the repository).
- Smallest text 11 px at 100 %. The least contrast of any text against what is behind it: 6.5:1 in Night, 5.2:1 in Paper. No two texts touch (`check_window.py`; the `gestos` sheet is left out, its cards lie over the window on purpose).
- A second reader, an agent that had not seen the work, judged an earlier state: Arcus 8, this 7.5. Corrected from it: the torn shadow (now soft), the pale touches (now a stronger colour with a dark line round them), the dynamic written in the picture, the breath that stayed at rest, whole names for `transpose` and `fine`, the caption «Dinámica desde», the unit on the vibrato's scale, the macros' spacing, the note in Edit. It has not seen the corrected boards. Its first objection, the red curtain, was kept because the stage with a red curtain is already decided; it is darker now.

## Score

**Arcus as it is in Cantus: 8.5. This design, as pictures: 9.1.** My own judgement, on one scale; the second reader's 8 and 7.5 were for the earlier state. It is ahead of Arcus in how real the instrument looks, in size and clarity of the words, and in how much of the sound the picture tells. Behind it: Arcus is built, measured and has a room that means something.

What keeps it below 10:

1. **It is not built.** Frame cost, the look in egui's own blending and the gestures are unproven. The boards' blending was done in Python.
2. **The breath's shape is computed, not heard.** With no envelope, reed or vibrato in the telemetry, a held note's picture does not breathe with its swell. Three more telemetry slots would cure it; they are a change to the engine and are not assumed here.
3. **At 100 % a touch is about 9 px wide.** The colour makes a held one plain, but its travel cannot be seen; the finger chart does that work.
4. **The keywork is simpler than a real one's.** Beside the photographs there are fewer rods, springs and posts, the engraving is finer and sparser, and the cups are calmer than polished brass.
5. **One fixed view at one size.** Above 200 %, or in a much larger window, the picture softens; a wider window gives it more curtain, not more saxophone.
6. **The curtain is strong in Paper.** It is the brightest thing beside pale panels, and it says nothing about the sound.
7. **Edit adds only the reed's opening.** Halitus has eleven controls on its panel, and Play already holds them all.
