# Round 51 — the face of Halitus, the saxophone: the design, and the window as built

**Branch:** `r51/halitus-face`. **The window is built**: [As built](#as-built) says what it is, what differs from the boards and what is still to be confirmed. Everything after that section is the design as it was approved, before any code. The boards and the layers are in `docs/round51/halitus-face/`, the scripts in `tools/design/r51halitus/`.

The saxophone itself is the picture; there is no person in it. When a note sounds, its real fingering is on the instrument, the tube opens along the breath's way as far as the first open hole, and the sound leaves there.

This is the second pass. [What it changed](#what-the-second-pass-changed) is near the end; **a builder starts at [The parts to code](#the-parts-to-code)**.

## As built

Play and Edit in the program, for the alto and the tenor, in Slate, Night and Paper. The code is `crates/cantus-ui/src/views/inst/halitus_*.rs` (`halitus_front.rs` says how it is divided), the skin `kit/skin/halitus.rs` and `boards_halitus.rs`, the pictures `crates/cantus-ui/assets/halitus/`. No engine, telemetry, schema or `DSP_VERSION` change. *Classic* in the ⋯ menu keeps the cards.

**What differs from the boards**

| Boards | Built | Why |
|---|---|---|
| A small sax hook before the name | A saxophone, `Glyph::Saxophone`, in the skin's brass: neck, tube, bow and bell, drawn to read at 16 px | The hook was not read as a saxophone at that size. It is the first row of `kit::glyph::emblem(unit)`, which the title bar and the tray's chip ask; every other instrument still wears the kit's device mark |
| The output meter in brass | In the theme's own meter colours | The foot is the shell's, for every device window. On a light bar its bed now has a line round it, for every unit: empty, it read as a smear |
| «Halitus» alone in the title | «Halitus (track)» | The shell's, for every instrument |
| Notes as La4 | A4 until the user chooses Do Re Mi | `note_names`: letters are the default in every language |
| «Alto», «Tenor» on Edit's tiles | «Saxofón alto», «Saxofón tenor» | The whole names fit |
| No board for Slate | Night a step lighter | Made by `gen_rust.py`, looked at beside Night |
| Macros and modulation in Play | The same; not in Edit | Edit's board has none. They are in Play and in Matrix |
| The sheet's accent 47° on Plain | 51° on Matte (which has no texture either); the face's own paint keeps the boards' 47° | Tympanum's stage is a brass of 40°, not 26°: 7° from 47° on the same material. On Matte the nearest are Phasis (21°) and Speculum (27°) |
| Paper's line over the keys in the pale brass | In the darker brass of its accent | The pale one read 2.7:1 on its bed |
| A wider or taller window | More curtain round the same instrument; the reed's and the vibrato's displays grow | The picture has one size |

**Part 14, rest: one line of it is not met.** The scene itself asks for no frame and makes nothing at rest (a test counts its pictures, patches and meshes over 120 frames). But the shell asks for 60 frames a second for every open instrument editor (`frame.rs`, `ticker::moving(…, Live)`), because a note from a MIDI keyboard does not wake the interface. It is so for all the instruments, *Classic* included, and it was left alone here.

**What it costs.** Twelve pictures in the program, 1.37 MB; an open saxophone keeps 14 MB as decoded, gone with its editor. A settled frame makes 667 allocations in Play against the *Classic* cards' 497, and 526 against 505 in Edit, counted side by side in one test.

**The tests.** `halitus_face_e2e` (17, through `CantusApp::assemble` and the real engine), `halitus_face_budget` (2), `halitus` and `halitus_edit` in `faces_words_fit` (Spanish and English, 75, 100 and 200 %), and the unit tests beside the code: the fingering table against the published chart for all 64 notes, the pictures' hashes, the inks' contrast in the three rooms, and over every unit `no_two_units_share_material_and_accent`. Two corrections to the breath's own test, where the window was right: it read the keys as if none were pressed, and it held the keywork's outline to the bit, where a screen pixel is a mean that takes in the lit tube beside it. It now reads the pressed keys, and the inside of the keywork, at the same two levels.

**The signs ♯ ♭ ♮.** They sat low, in every window of the program. epaint sets a line's fonts on one baseline only when their metrics agree: it adds each face's own ascent and half the difference of the row heights, so Noto Music (ascent 1.389 em) beside Plex (1.025) put the sharp's middle at 0.178 em where the figures' is at 0.350, and one tweak could not be right for three families. `tools/fonts/music_signs.py` now writes the three signs as letters: ♯ and ♮ about the figures' middle, ♭ standing on the baseline, 0.75 em tall, 0.05 em of air on each side (0.07 before ♮, which an italic F leans over), in one file for each family's metrics (Plex, Barlow, Sofia Sans), and `design.rs` has no tweak left. They are also a little wider than Noto's at that height (♯ and ♮ 1.3 times, ♭ 1.18), or the sharp's two stems ran together at 11 px. `font_coverage` measures them beside «C♯4», «A♭5» and «F♮5» in every family's chain, at 8 sizes and 4 scales; on the old file it is red.

**What the tests cannot say**, and only a person at a screen can:

1. The picture on a real graphics card: every picture here was rasterised on the processor. Play with it at 100, 125 and 200 %, in Slate, and look for seams round the brass frame and for flicker when notes are quick.
2. A keyboard and a wind controller: that the fingering keeps up with a fast run, and that the hairpin follows the breath.
3. A saxophonist: the fingerings, above all B♭ (the side key), F♯ (the middle finger's) and the palm keys, are a band method's first choices; a player may expect others.
4. The hand: whether the tube, the mouthpiece's cork and the bell are found without reading the help line.

## Boards

| File (each at `-100` and `-200`) | What |
|---|---|
| `tocar-noche-alto-reposo`, `tocar-papel-alto-reposo` | Play, alto at rest |
| `tocar-noche-alto-sonando`, `tocar-papel-alto-sonando` | Play, alto, A4 (written F♯5) at *f*, «Alto de balada» |
| `tocar-noche-tenor-sonando`, `tocar-papel-tenor-sonando` | Play, tenor, C3 (written D4) at *mf*, «Tenor ahumado»; the Night one has the pointer on the finger chart and its hint at the foot |
| `editar-noche-alto-sonando`, `editar-papel-alto-sonando` | Edit; the Paper one with the notes named in letters, the setting's default |
| `gestos` | a sheet, not a state of the window: what the hand can take hold of |

The boards' saxophone is composed by `picture.py`'s `App` from the files the app would ship and the table `places.json`, and from nothing else.

## What each part shows, and from what

| Part | Shows | Source that exists today |
|---|---|---|
| Marks on the instrument | one for each key the player holds, the thumb's octave key included; the same number as in the finger chart | `tel::KEY`, `tel::INSTRUMENT`, and the fingering table |
| Darkened cups | the holes those keys have closed | the same |
| The breath in the tube | from the mouthpiece to the first open hole; wide where the pressure swells, narrow where it stands still (one belly in the first register, two in the second) | computed from the note and the bore |
| Its brightness and width | the dynamic | `tel::DYNAMIC`, 0 (*pp*) to 4 (*ff*) |
| Sparks in it | the breath's noise | `aire` |
| Light round a cup's rim, or in the bell's mouth | where the sound leaves: the first open hole, less at each one after it, the bell for the lowest note | the fingering |
| Big note, «escrita», the dynamic's mark | the note heard, the note a player reads, how loud | `tel::KEY`, + 9 (alto) or + 14 (tenor); `tel::DYNAMIC` |
| The finger chart | the fingering as teachers write it, a ground for each hand under its name | the fingering table |
| «La caña» | the mouthpiece cut open: between the two brass lines, how far the reed swings at this dynamic | `reed_cycles.json`, five dynamics for each instrument |
| «Abertura» (Edit) | the reed's opening over one period, and for how long it is shut | the same table; the period from `tel::KEY` |
| «Vibrato» | the pitch over the note's first second and a half: straight for 0.25 s, then growing over 0.4 s | the player's own `vib_wave`, `vib.depth`, `vib.rate` |
| The hairpin | the dynamic, on a crescendo's own sign | `tel::DYNAMIC` |
| The keyboard | the key sounding; a brass line over the keys the instrument reaches, the others dimmed | `tel::KEY`, `Instrument::range()` |

At rest there is no breath, no mark and no note: the instrument, the curtain and the chart with nothing held, so nothing jumps when a note comes. **The breath's cyan appears only while a note sounds**; at rest the window is petrol, brass and pearl. A folded note writes the existing «Llevada por octavas a su registro» under the finger chart (not on a board).

**What is not a measurement of the note.** The telemetry carries no breath envelope, no reed and no vibrato phase. The ribbon's shape is a cone's standing wave, with the fall along the bore flattened (1/r drawn as r to the −0.25) or only the neck would shine. The reed's cycle is the reference model's (`modal_sax.py`, v31) at one note for each instrument, held steady, without noise or wander. The reed's opening is drawn wider than to scale. A closed cup is drawn darker than life (its lacquer reflects 0.42 of the open one's), so that it reads as shut at 100 %.

## Names

- **Notes** go through `note_names`, and so follow the user's setting (letters unless they choose Do Re Mi) and wear the real signs ♯ and ♭. The spelling is `note_names::key_class` with the octave after it, as a player's chart spells: «Do♯3 – La♭5», «Fa♯5»; `name()` would write «Sol♯5» for the alto's top note. `halitus.notes`, which spells with `#` and `b`, is no longer used: remove it from both locales.
- **One control, one name, in both views.** «Rango de inflexión» (`halitus.bend`) and «Velocidad del vibrato» (`halitus.vib.rate`) are whole in Play and in Edit, at the window's drawn width. The short forms «Bend» and «Vel. vib.» stay for the kit's own fallback, a label wider than its place (another language, a larger font); the hint then says the whole name.

## What each gesture moves

| Hold | Drag | Control |
|---|---|---|
| the tube | along it | plays the note whose first open hole is there, through the same path as the on-screen keyboard; Shift adds the octave key |
| the mouthpiece | along the cork | `fine`; the picture moves ±3 px over ±100 cents, not to scale |
| the bell | up and down | `gain` |
| the end of the turbulence | into the mouthpiece | `aire` |
| the dot on the vibrato's wave | up and down, sideways | `vib.depth`, `vib.rate` |
| a tile, a switch, a knob, the die | as in every face | `inst`, `legato`, `dyn.src`, `bend`, `transpose`, `seed`, … |

The hairpin and the finger chart are read only. Every other control has its knob too, so no gesture is the only way to a control. One drag is one undo step.

## The fingerings

Alto and tenor share them by the written note. The source is the band-method chart at <https://lhsbandofgold.org/wp-content/uploads/2020/10/Fingering-Chart-Saxophones.pdf> (its E♭ alto and B♭ tenor pages, first fingering of each note), compared by eye with the table in `fingering.py`. Written F♯4 and F♯5 are the middle finger's; B♭4 the side key; F6 the palm key.

Three checks:

- `fingering.py`: for all 64 notes, the linkages close and open the cups so that the first open hole down the bore gives that note.
- Every key held in those 64 fingerings has its mark in `places.json` and its place in the chart. At most 8 are held at once; no two marks held together touch (1.2 pt apart at the least, before the dark line round each).
- `check_bore.py`: the way down the drawn bore to that hole against c / 2f, for the 16 notes of the first register. A straight line of slope 1.08 (alto) and 1.05 (tenor), residue 1.7 cm and 2.8 cm rms. The worst is the written low B♭, out of the bell (4.5 cm and 7.0 cm), and the tenor's low C♯ (6.8 cm): those holes were placed from photographs, not measured on an instrument.

## The skin, settled

«Club»: petrol blue, brass and pearl, one sheet for dark themes and one for light. Checked against every sheet in `kit/skin/` on `r51/integration`.

| | Halitus | Lapsus | Cribrum | Cribrum Petrol |
|---|---|---|---|---|
| Body's hue | **200°** | 174° (26° away) | 272° | 192° (8° away) |
| Accent | **47° brass** | 208° | 190° | 20° (27° away) |
| Second voice | **pearl, nearly grey** (saturation 0.20) | 36° amber | 40° amber | 84° lime |
| Material | **Plain** | Matte | Carbon | Lacquer |

- **Accent and material** (the house rule: no two faces within 20° on one material). At 40°, the first pass's brass, every one of the twelve materials is taken within 20°. At 47° on Plain the nearest seemed Tympanum's stage at 26°, 21° away. **Corrected in the build:** 26° is its second voice; its accent is 40°. The sheet is 51° on Matte, without a texture too. The new test over all the families found that, and two pairs older than it: Concentus's wheel with Tympanum, and Nitor with the electric piano. They are listed in the test by name.
- **Body and voice.** Cribrum Petrol's body is near, but its voices (20° and 84°) are 27° and 37° from the brass, so the side round's test, «one body under one voice», would pass. Lapsus's amber is near the brass, but its body is 26° away; the first pass's Paper neutrals stood at 154 to 160°, inside Lapsus's band, and were turned to 200°.
- **The breath's cyan (187°) is not a voice of the sheet.** With it the sheet would have spoken in Cribrum's own pair, cyan and amber. It belongs to the picture's paint and shows only what sounds.
- **Found on the way:** today's placeholder (48°, Brushed) is 2° from Aula (46°, Brushed), and no test sees it, because each family's test compares only its own. The new sheet cures it; part 11 asks for the test over every unit.

## The pictures the app carries

Made by `picture.py ship`, in `docs/round51/halitus-face/layers/`. PNG, the only format `cantus-ui` reads. The model is ours (`sax_model.py`, `sax_build.py`), lit in Mitsuba 3; there is no photograph and no generated image in it.

| File, one for `alto` and one for `tenor` | What | KB, alto / tenor |
|---|---|---|
| `halitus-<i>.png` | the instrument at rest, 884 × 1052, RGBA | 344 / 314 |
| `halitus-<i>-cut.png` | **the keywork's cut**: its share of each pixel, grey | 31 / 28 |
| `halitus-<i>-keys.png` | the 47 moved keys in one sheet, 512 wide, RGBA | 215 / 180 |
| `halitus-<i>-masks.png` | the same sheet: red, where the moved key replaces the picture; green, the keywork's share there | 69 / 61 |
| `halitus-<i>-noche.png`, `-papel.png` | the curtain with the instrument's shadow, 442 × 526 stretched from 221 × 263 | 28 + 19 / 29 + 19 |

**1.34 MB together** (and `crates/cantus-ui/tests/golden/halitus/ref-alto-69.png`, 341 KB, the alto fingering A4 with no light on it: part 3's test compares with it, the app does not carry it), of which the keywork's cut and masks are 0.19 MB (the first pass guessed 0.3 for the cut). `places.json` (14 KB) holds, for each instrument, the bore (97 points: x, y, half width, way along it), the holes, the bell's lip, the reed's and the cork's places, the marks of the 19 touches (two points and a radius) and the sheet's places.

**How they go together**, from below: the curtain; the picture; the bore's dark, the breath, the sparks and the light at the holes; the keywork again, which is the same picture times the cut; the marks; the words. When a key moves, its rectangle is rewritten in both textures (`set_partial`, as `kit/cache.rs` does): `picture = rest·(1−red) + moved·red`, `cut = cut·(1−red) + green`.

**Against a true render** of the same fingering, over the instrument's own pixels (levels of 255):

| Note | mean error | pixels off by more than 32 | the same with no key moved |
|---|---|---|---|
| alto C♯3 | 2.3 | 1.6 % | 15.2 % |
| alto C4 | 0.9 | 0.4 % | 3.1 % |
| alto A4 | 1.9 | 1.2 % | 8.3 % |
| tenor C3 | 1.6 | 0.9 % | 8.7 % |
| tenor A♭4 | 0.8 | 0.3 % | 3.6 % |

What is left is a key's reflection in its neighbours.

**Memory and frame, estimated and not measured:** about 14 MB decoded for the one instrument shown (two textures and the arrays a key change reads); about 1 500 triangles. A change of fingering rewrites about ten rectangles of some 60 px. The scene repaints only while a note sounds; at rest it asks for no frame.

## The parts to code

In this order; each is a commit that leaves the window working. New files are in `crates/cantus-ui/src/views/inst/` and follow Arcus's (`arcus_front*.rs`). «e2e» is a new `tests/halitus_face_e2e.rs`, its own binary, built as `arcus_face_e2e.rs` is: `CantusApp::assemble`, the real engine, the editor opened as a user opens it. The measures are the boards'; `window.py` has every coordinate.

| # | Part | Where | Its test |
|---|---|---|---|
| 1 | **Fingerings**: `of(inst, sounding)` → held, octave, moved, first open hole; from `fingering.py` | `halitus_fingers.rs`, ~170 lines | All 64 notes: the first open hole gives the note. The chart's table, written out in the test a second time from the published chart, equals it key by key |
| 2 | **Places**: `places.json` as a Rust table, written by a script beside `picture.py` | `halitus_places.rs`, generated, ~250 lines | Every touch a fingering holds has a mark; no two held together overlap; every sheet rectangle lies inside its sheet and its picture; running the script again changes nothing |
| 3 | **Pictures**: the ten PNG decoded when the instrument is first shown, the two arrays, `hold(moved)` | `halitus_art.rs`, ~260 lines; `assets/halitus/` | `hold` for the alto's A4 equals `layers/ref-alto-69.png` within 1 level; holding and letting go returns the picture at rest to the byte; only the instrument shown is in memory |
| 4 | **The switch**: Play draws this face, *Classic* in the ⋯ menu keeps today's cards | `halitus_front.rs`, `unit_view` | e2e: every control of the classic Play view is on the face; *Classic* is kept in the settings, and back; the two hold the same values and change no sample of the output |
| 5 | **The scene**: curtain, picture, bore, breath (a strip 7 wide along the bore), sparks, light at the holes, bell, keywork | `halitus_scene.rs`, ~380 lines | e2e: a note from the engine makes the pixels along its way cyan as far as its first open hole and none after it, five notes on each instrument; the cups' pixels are the same with the breath and without it |
| 6 | **The marks** on the held keys: a dark line, a white ring, the colour | in `halitus_scene.rs` | e2e: for all 64 notes the marks drawn equal the marks lit in the chart, by name, the thumb's included; each at least 7.8 pt wide |
| 7 | **The read-out**: note, «escrita», dynamic, folded | `halitus_read.rs`, ~120 lines | e2e: A4 on the alto reads «A4» and «F♯5», with Do Re Mi chosen «La4» and «Fa♯5»; no `#` or `b` in any word drawn; a note out of range shows the folded line |
| 8 | **The finger chart**: a ground for each hand, its name, its hint | in `halitus_read.rs`, ~140 lines | e2e: 19 places, each lit when its key is held and only then; the hint is told when the pointer is on it, in both languages |
| 9 | **The reed**: the cut mouthpiece, the swing at this dynamic, the turbulence with its handle; in Edit the opening too | `halitus_reed.rs` ~300 lines, with `reed_cycles.json` as a table | The table equals the JSON; e2e: the swing drawn grows from *pp* to *ff*; the handle stands where `aire` says and drags it, one undo step |
| 10 | **Vibrato, hairpin, the keyboard's range line** | `halitus_vib.rs`, ~200 lines | The curve equals `vib_wave` at 40 instants for three settings; e2e: the dot sets `vib.depth` and `vib.rate` in one step; the line spans `Instrument::range()` |
| 11 | **The skin**: the sheet `HALITUS` (47°, Plain, body 200°, pearl; built 51° on Matte), the paint for Slate, Night and Paper (`skin/boards_halitus.rs`, from `window.py`'s NIGHT and PAPER) | `kit/skin/` | The existing `no_two_instruments…` and `every_accent_reads…`; new: **no two units of any family** share a material within 20°; text 4.5:1 and marks 3:1 in every theme |
| 12 | **Gestures** of the table above | in `halitus_front.rs`, ~260 lines | e2e: each moves its control in one undo step, a double-click puts it back; a press on the tube sounds the note there and letting go stops it, also when the pointer leaves the window; each hit area lies on its part at 75, 100, 125, 150 and 200 % |
| 13 | **Edit** | in `halitus_front.rs`, ~180 lines | e2e: every control is there with the name it has in Play; nothing scrolls at 1040 × 680 |
| 14 | **Rest** | in part 4 | `idle_repaint_e2e` with the window open and no note: no frame asked for; a frame budget timed beside Arcus's, never in fixed ms |
| 15 | **Words** (below), the picker's and the inspector's small picture (`preview`) from the picture at rest | `locales/areas/halitus.*.txt` | the i18n test; no two texts touch at 75 and 200 % in both languages |

About **2 500 lines** with 600 of tests (Arcus's front is 2 640). Slate has no board: its paint is Night's a step lighter, by the way `gen_rust2.py` makes it, and must be looked at.

**New strings**, both locales (Spanish / English):

| Key | |
|---|---|
| `halitus.written` | escrita / written |
| `halitus.hand.left`, `.right` | Mano izquierda, Mano derecha / Left hand, Right hand |
| `halitus.fingers.hint` | Digitación: en color, lo que el saxofonista pulsa. La barra junto al primer círculo es la llave de octava, del pulgar. / Fingering: in colour, what the player presses. The bar beside the first circle is the octave key, the thumb's. |
| `halitus.reed` | La caña / The reed |
| `halitus.reed.opening`, `.closed`, `.period` | Abertura, cerrada, un periodo / Opening, closed, one period |
| one hint for each: the tube, the mouthpiece, the bell, the turbulence, the vibrato's dot, the hairpin | to be written with the gestures |

**Later, not in this list and nothing here leans on it:** three telemetry slots (the breath's envelope, the reed's opening, the vibrato's phase), with which the ribbon would swell as the note does.

## What the second pass changed

1. **Signs.** ♯ and ♭ from the app's own `NotoMusic-Signs.ttf`, placed as letters in the font file itself (below); no `#` or `b` on any board.
2. **Names.** The two controls carry their whole names in both views. In Play the reed's card gave 24 px to the vibrato's, and the three tuning knobs have their names above them.
3. **Pressed keys.** The marks were 9 px and pale-ringed; the six pearls' are now 13 px on the alto and 11 on the tenor, with a dark line outside. A cup that a finger has closed is dark. The octave key's mark was on the vent it opens; the model now has the thumb's plate behind the tube, and the mark is there.
4. **The finger chart** has a ground and a name for each hand, and a hint.
5. **The skin** is settled, as above.
6. **The instrument** has a second rod behind each stack, adjusting screws, needle springs, lugs across the long rods, the thumb's plate and rest, wider side keys, black rollers, cups with a dark low reflection, and a bell engraved with a flower and a spray. **Paper's curtain** is wine: a quarter darker, its pleats with half the contrast.
7. **The files** are the real ones, with the cut, and the boards are made from them.

## Drawing it again

`tools/design/r51halitus/`: `render_sax.py` (an instrument at rest, with every key moved, or fingering a note), `cover.py`, `curtain.py`, `places.py`, then `picture.py ship <folder>/ship`, `picture.py compare`, `window.py all <folder>`, `check_window.py`. The folder of the layers goes in `HALITUS_LAYERS`. `places.py` writes its table anew, so `picture.py ship` must follow it. Mitsuba 3.10 is needed for the first three (a `pip --target` folder named in `MITSUBA_LIB`; the shared environment was left as it was); no denoiser was used. `window.py` rasterises with headless Edge through `tools/design/render.py`, which now knows the music signs' font and no longer takes the semibold italic for the regular face.

## Checked on the boards

- Every board was looked at whole, and the alto and the tenor beside photographs 09 and 17 of the reference folder (those pictures are not in the repository).
- Smallest text 11 px at 100 %. The least contrast of any text against what is behind it: 6.1:1 in Night, 5.1:1 in Paper. No two texts touch (`check_window.py`; the `gestos` sheet is left out, its cards lie over the window on purpose).
- A second reader, an agent that had not seen the work, judged the first pass's earlier state: Arcus 8, this 7.5. It has not seen this one. Its first objection, the red curtain, was kept because the stage with a red curtain is already decided.

## Score

**As built: 9.4**, my own judgement, on the scale where Arcus as it is in Cantus is 8.5. The design as pictures was 9.4 (the first pass, 9.1). The built window matches the boards in Night and Paper, and Slate, which had no board, is as calm as Night. It loses a tenth to what is written under "What the tests cannot say": nobody has played it on a real screen yet. The coordinator gave the first built pictures 9.

What keeps it below 10:

1. **It has not been seen on a real screen or by a player**, and the shell keeps every open instrument at 60 frames a second, this one too.
2. **The breath's shape is computed, not heard.** A held note's picture does not swell with it. The cure is the three telemetry slots, left for later.
3. **A key's travel cannot be seen**, 2 to 3 px at 100 %. The mark and the darkened cup say it instead, and the darkening is a convention, not light.
4. **The keywork is still simpler than a real one's.** Beside the photographs the palm keys are plain leaves where real ones are open loops, the bell's guard is flatter, there are fewer posts between body and bell, and the cups are milkier than polished brass.
5. **One fixed view at one size.** Above 200 %, or in a much larger window, the picture softens; a wider window gives it more curtain, not more saxophone.
6. **Edit adds only the reed's opening.** Halitus has eleven controls on its panel, and Play already holds them all.
7. **On the tenor the marks are 11 px**, not 13: its second and third pearls stand 12 px apart.
