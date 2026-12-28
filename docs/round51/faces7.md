# Round 51 — the units' faces, seventh batch: Caelum, Cedo, Organum, Vetus, Vinculum, Arca, Chorda, Arcus

**Branch:** `r51/faces` (design only, no Rust).

**Status:** approved by the owner on 2026-12-21. Each unit has two directions, A and B, with A recommended. The page for him is `docs/round51/faces7/preguntas.html`.

**Approved, 2026-12-21:** all eight A faces, in his words «Apruebo el lote 7, dale, mejoremos más». All eight stand at 10, with nothing known left to change on the boards. They go to code as drawn; the next work is the last pass, batch 8, which polishes Concentus, Fragor and Tympanum (`docs/round51/faces8.md`).

The bar is his: «buscamos un 10; aceptaríamos un 9 o 9.5 si y solo si no sabemos qué más cambiar».

## What was looked at

The next eight in the first batch's audit (`tools/design/r51faces/audit.py`), all faces that already had character:

- Caelum, Cedo, Organum, Vetus and Vinculum at 7.2/10;
- Arca and Chorda at 7.6;
- Arcus at 8.0.

Today's faces were shot with `shoot_skins --drawn` (Slate and Paper, at 100 % and 200 %) and `--drawn --night`, from a copy of the shooter already built in this worktree.

| Unit | Window | Audit's note |
|---|---|---|
| Caelum | 1340 × 900 | a fine astrolabe; small controls |
| Cedo | 1340 × 900 | a machine with character; small controls |
| Organum | 1040 × 680 | drawbars with character |
| Vetus | 1120 × 800 | a cassette with character |
| Vinculum | 1340 × 900 | a rack with character; a tiny lower band |
| Arca | 1320 × 740 | an amp with character |
| Chorda | 1119 × 680 | the piano's scene |
| Arcus | 1040 × 680 | the cello's scene |

## The way it was done

It follows the sixth batch (`docs/round51/faces6.md`), with its generators copied to `tools/design/r51faces7/` and batch 2's `measure2.py` imported read-only:

- Each board keeps the unit's real shell (header and footer from its 200 % shot, halved) and redraws the body as SVG at the window's own size, with elements the kit can paint.
- Each unit has A and B in Slate Lapis, and A also in Paper and Night, with two sheets: `<unit>-sheet.jpg` and `<unit>-200.jpg`.
- Each keeps its own ADR 0074 skin and colours, and a silhouette no other unit or approved face has (ADR 0190).
- **Built in from the start:** before any pass was scored, its A was compared with today's 200 % shot control by control and mark by mark: value arcs from the default, the kit's default notches, turns from the ranges in cantus-core, switch states, lamps, menus, modulation rings, section colours, and every readout, legend, scale and count.
- **Chorda and Arcus keep their scenes.** The owner approved the pianos (round 40: «¡Van increíbles los pianos!», Drawn the default look) and Arcus's musicians (hands measured, never eyeballed). The boards place today's scene render, cropped from today's shot, untouched; what changes is everything round it.
- **Vetus's tags stay a user setting**, as the owner chose in round 44: the proposed placement (in the legend) is the default, and the on-curve placement is an option.
- Builders drew in four forks: Caelum + Cedo, Vetus + Vinculum, Organum + Arca, and Chorda + Arcus. The review, the calibration, this file and the page are mine.

## The passes, the measure and the review

Scores use the audit's five lenses: C composition, P personality, K controls, D display, and L legibility and space. Each runs 1–5; the score /10 is the sum ÷ 2.5.

Every pass was measured in Slate, Paper and Night (`python -I common7.py <unit>`): no word or box over drawn data; every knob at least 36 px visible; no text under 11 px; the densest 200 × 200 window judged earned or not.

**The mark-by-mark comparison, built in.** Every builder compared its A with today's 200 % shot before scoring any pass. What still differs from today on purpose is listed, with its reason, in each unit's last «What is left». Examples: Organum's rotor seen from the front, because Rota's approved A uses the view from above; Arca's cabinet drawn once instead of a thumbnail plus a speaker; Chorda's lid, listening position and mics drawn as controls instead of thin sliders.

**My review (2026-12-21), at 100 % beside today's shots.** It withdrew one 10. Arcus (9.6): drawn at real length, the four instrument silhouettes left the violin and viola about 12–15 px tall, specks in half-empty tiles. Each silhouette now fills its tile, and the length is given in words (1.23 m, 1.80 m, 0.60 m, 0.67 m). The other seven held.

The scenes are untouched: Chorda's piano and Arcus's cello are today's renders, cropped from today's shot, with today's overlays on them. Chorda's inventory was checked control by control against today. Arcus has no Section choice on its face because cantus-core has no section parameter yet (decision-arcus-sections stands for when it does).

**After the fixes, I re-measured all eight (measure2, Slate, Paper and Night).**
- Covered data: none. Smallest text: 11 px. Contrast: 564 pairs, none below the bar.
- Every knob at least 38 px visible. Vinculum's 28 px item is its jewel lamp, not a knob.
- Heroes:
  - Caelum: the astrolabe (332 px across, its pointers dragged), Amount and Decay 62;
  - Cedo: Cycle and Depth 64;
  - Vetus: Character 104;
  - Vinculum: Threshold 112, Make-up 84;
  - Arca: Gain and Master 62;
  - Chorda: Hardness 53;
  - Arcus: Dynamic.
- Organum's controls are its nine drawbars, with dials at 40.
- The densest windows are each unit's own controls (Organum's drawbar shafts, 36 against a median of 17; Chorda's keyboard under the scene's menus, 37 against 10), judged earned.

**A correction after the approval (2026-12-21), found in batch 8.** The scene renderer frames the instrument by pixel size. A scene cropped from the 200 % shot, halved, therefore shows a closer framing than a 100 % window does. Chorda's and Arcus's boards had used that crop, so the piano was drawn visibly closer than a user sees it. Both boards now place the scene cropped from today's **100 %** shot, pixel for pixel (mean difference 0.0 against the shot), in each theme. Nothing else changed; re-measured clean in Slate, Paper and Night (commit 692e163c1).

All eight A's stand at 10 (C P K D L = 5 5 5 5 5), with only build notes left. None needs a decision from the owner, so the page asks no question.

<!-- generated by doc7.py: start -->

### Summary

| Unit | Today | Pick | Final | C P K D L | Passes |
|---|---:|---|---:|---|---:|
| Caelum | 7.2 | A | **10.0** | 5 5 5 5 5 | 3 |
| Cedo | 7.2 | A | **10.0** | 5 5 5 5 5 | 3 |
| Organum | 7.2 | A | **10.0** | 5 5 5 5 5 | 4 |
| Vetus | 7.2 | A | **10.0** | 5 5 5 5 5 | 3 |
| Vinculum | 7.2 | A | **10.0** | 5 5 5 5 5 | 3 |
| Arca | 7.6 | A | **10.0** | 5 5 5 5 5 | 4 |
| Chorda | 7.6 | A | **10.0** | 5 5 5 5 5 | 4 |
| Arcus | 8.0 | A | **10.0** | 5 5 5 5 5 | 6 |

Calibration, the same lenses on faces already approved:

| Face | C P K D L | /10 |
|---|---|---:|
| Concentus (r49) | 5 4 4 5 4 | 8.8 |
| Fragor (r49) | 5 5 4 4 4 | 8.8 |
| Tympanum (r49) | 5 5 4 5 4 | 9.2 |
| Tonsor A (r51) | 4 5 5 5 4 | 9.2 |
| Tremor A (r51) | 5 5 5 4 4 | 9.2 |
| Vibrans A (r51) | 4 4 5 5 4 | 8.8 |
| Impetus A (r51) | 4 5 5 4 4 | 8.8 |
| Fluctus A (r51) | 4 4 4 5 4 | 8.4 |
| Delay A (r51, 2.º lote) | 5 5 5 5 5 | 10.0 |
| Aula A (r51, 2.º lote) | 5 5 5 4 5 | 9.6 |
| Speculum A (r51, 2.º lote) | 5 5 5 5 4 | 9.6 |
| Flexus A (r51, 3.er lote) | 5 5 5 5 5 | 10.0 |
| Culmen A (r51, 3.er lote) | 5 5 5 5 5 | 10.0 |
| Comprimo A (r51, 4.º lote) | 5 5 5 5 5 | 10.0 |
| Pulsus A (r51, 4.º lote) | 5 5 5 5 5 | 10.0 |
| Terminus A (r51, 5.º lote) | 5 5 5 5 5 | 10.0 |
| Gravis A (r51, 5.º lote) | 5 5 5 5 5 | 10.0 |
| Aequalis A (r51, 6.º lote) | 5 5 5 5 5 | 10.0 |
| Purus A (r51, 6.º lote) | 5 5 5 5 5 | 10.0 |

### Caelum

- **Fault today:** strong character (the sky, the astrolabe, the tubes) but no order: a small astrolabe in a corner and six cards of 27 equal small knobs, none leading
- **A «Astrolabio»:** «Astrolabe»: the astrolabe grows into the left column's hero (Ø 330; the alidade the first voice, the fine needle the second: the angle the note in the octave, the ring the octave) with Amount the shimmer's hero knob under it; the sky on the right, each +12 st lane a band as wide as the tail's level there (from the set decay and the shimmer's climb, 48 dB), one note's climb dashed; the endless rail under it; the tubes by octave from the tank's shelf law with Decay their hero and Damping beside them; Motion, Ducking, Space and Output at 48 px
- **B «Bóveda»:** «Vault»: the sky across the window as the hero, the astrolabe a medallion in its corner; the rail, the tubes and every knob in one deck (a sketch: the long row does not fit in Spanish)
- **Why A:** A sets each instrument beside what governs it — the astrolabe with the shimmer, the tubes with the decay and damping — and gives the two most-played knobs their size; B is pretty but hides the voices in a medallion and crowds the knobs

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 4 4 | 8.4 | First board: the astrolabe the left column's hero with Amount under it, the sky right, the rail, the tubes across with Decay their hero and Damping beside them, four calm cards at the foot; Compared with today's 200 % shot before scoring: every control of today's face is on A (Space 5 + Tank, Damping 4, Shimmer 4, Shimmer tone 2, Motion 3, Ducking 4, Output 5; Infinite, Freeze, Sustain, the Input and Ducking lamps; the sky's title, its decay/pre-delay/line-length line, the lanes 0 … +48, eight seconds ago / now; the astrolabe's notes, rings, both voices and the voices' caption; the tubes' readings, 60 / 10 / 1 s, the dotted decay and the octaves) |
| 2 | 5 5 5 4 4 | 9.2 | The astrolabe's rings named where they cross the ray to the 3 (free of both needles), one above the ray and the next below, so no two names touch; The sky drawn from the tail's law: each phrase decays by the set decay and climbs a lane per 3.5 s (the mean line over the shimmer's share), the energy spread over the lanes as a Poisson share, the shimmer's high cut thinning the top; a band's width is its level over 48 dB (said on the glass); the glows as a core in a halo; the lane guides out of the data; The foot rebalanced: Motion and Ducking 68 / 70 px apart with their wells clear; the four foot cards 190 px, the knobs 48 px; Night its own: the phosphor blooms on the bands, the climb and the tubes; the brass a step dimmer; Measured (measure2) in Slate, Paper and Night: covered none, smallest text 11 px, knobs 38 / 42 / 48 px, Amount and Decay 62 px; contrast: every pair passes |
| 3 | 5 5 5 5 5 | 10.0 | The true minus on every printed number (wells, ring names); The rete drawn: the ecliptic (an offset ring) and seven star pointers, under the ring names and the needles, so the astrolabe reads as one; The rail's lamps 88 px apart and the sustain slider shortened for them; Spanish measured with the real font in every slot (Primera voz 64 / Segunda voz 68 / Nivel segunda 76 px in 78-px cells; Profundidad 67 px; Entrada 57 and Atenuación 81 px now 19 px apart); Amount's label on the row's line with the others; Review (mine, trying to withdraw the 10): compared again with today's 200 % shot — every control and reading on A, arcs from the defaults, notches at Size, Pre-delay, Diffusion, Decay, the corners, Depth, Rate, Threshold, Width and Output; the tubes' readings equal today's (6.5 … 3.9 s, from the shelf law); nothing over data; text ≥ 11 px; knobs ≥ 38 px; the densest window 21 items against a median of 7.5 (the decay card's head: the tubes' readings and Damping), earned |

What is left:

- for code: the astrolabe and the tubes are today's painters (caelum_astro.rs, caelum_desk.rs) at their new size; the sky's bands need the tank's level per lane (the model above, or telemetry), a change to caelum_sky.rs; Night's bloom with the kit's glow rings
- new strings: «one note's climb: +12 st each pass that shimmers», «a band's width: the tail's level there, 48 dB», «level» in the voices' caption

### Cedo

- **Fault today:** strong character (the beam engine that pumps with the duck, the shape on a glass) but cramped reading: the last four seconds squeezed under the shape, small knobs with none leading
- **A «Registrador»:** «Recorder»: the engine keeps its stand and reads true — the cam's profile is the drawn shape turned to the phase now, the beam lifted by the amount, the bellows squeezed by it, the gauge's index on 0 / 3 / 6 / 9 dB; the one-cycle shape on the glass beside it (its points, its curve, the playhead at 183 ms and −0.8 dB now, from the ducker's law); the last four seconds on a full-width recorder under both, twice today's length per second; one deck with Cycle and Depth the heroes
- **B «Reloj»:** «Clock»: the cycle as a dial — a turn of the hand a cycle, the duck an inward dip of the rim — with the engine small beside it and two seconds of record (a sketch)
- **Why A:** A keeps the machine (the personality), makes every part of it read a real number and gives the history the width it needs; B is a pretty idea but the shape reads worse round a dial than over time and the machine becomes decoration

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 4 4 | 8.4 | First board: the engine on the bed at the left reading the shape now, the one-cycle shape on the glass beside it, the last four seconds on a full-width recorder, one deck with Cycle and Depth the heroes; Compared with today's 200 % shot before scoring: the nameplate, the Trigger / Cycle / Reduction / Latency flags and the Beat lamp; the glass's title, its legend (drawn shape, ducked now), 0 / −3 / −6 / −9 dB, 0 … 500 ms, the points and the bend's diamond, the playhead, «CYCLE 1/4 · 500 ms»; the last four seconds with its cycle starts; Trigger (Sidechain / Tempo / MIDI), Timing «Follows the song's tempo», Cycle, Swing, Edge smoothing; Band, Crossover, Split, Lin. floor «Auto · 60 Hz · 36.8 ms»; Depth, Stereo link, Mix, Output, Listen — all on A |
| 2 | 5 4 5 5 4 | 9.2 | The flags' spacing fixed and the row set from the right edge (Trigger, Cycle, Reduction, Latency, Beat all on the bed); the nameplate widened for «DUCKING ENGINE» (Spanish «MÁQUINA ATENUADORA» 143 px in 156); The engine's rod renamed (it had overwritten Stereo link: «12000 %»); the engine 0.80 × its design, shaded (a lit edge on the beam, the A-frame and the flywheel's rim; brass boards and bolts on the bellows); the gauge's marks where the top board stands at 0 / 3 / 6 / 9 dB (the amount for each dB through the gain law); The shape's dB labels moved 12 px left, clear of the first point's ring; the true minus on every printed number (flags, wells, axes, «−0.8 dB now, 183 ms»); Spanish measured with the real font: the rocker widened to 84 px a key for «Cadena lateral» (81.5 px); the locale's short forms «Smoothing / Suavizado» and «Lin. floor / Suelo lineal»; Cycle moved right of the rocker; Measured (measure2) in Slate, Paper and Night: covered none, smallest text 11 px, knobs 44 px, Cycle and Depth 64 px; contrast: every pair passes |
| 3 | 5 5 5 5 5 | 10.0 | Swing's and Smoothing's wells 58 / 60 px with 8 px between; Review (mine, trying to withdraw the 10): compared again with today's 200 % shot — every flag, every glass mark and every deck control is on A; the readings agree with each other and with the law (the gauge's index, the beam, the bellows, the playhead and the flag all say −0.8 dB at 183 ms); nothing over data; text ≥ 11 px; knobs ≥ 44 px; the densest window 16 items against a median of 3 (the recorder's axis and the deck's Trigger), earned; P: the engine on the board is drawn simplified; in code it stays today's painter (cedo_engine.rs, the cam the shape, the beam the amount) — the board keeps its place and size |

What is left:

- for code: the engine is today's painter, unchanged, at its new place; the recorder is today's trace (cedo_trace.rs) at full width; Night's bloom with the kit's glow rings
- new strings: «−0.8 dB now, 183 ms» (cedo.d.now's reading)

### Organum

- **Fault today:** drawbars with character, but generic cards: the drawbars as vertical sliders numbered at the foot, the rotary seen from above as Rota's, percussion and vibrato as dark pill pairs, nine small knobs in three equal cards; the skin's ivory stop tabs never shown
- **A «Consola»:** «Console»: the nine drawbars hang from a walnut rail, pulled out as set, numbered 1…8 on the shaft and tipped brown, white or black as the B-3's, the registration on an ivory plate; under them on the printed chart, in the same columns, what each sounds on a C4 (its level by the drawbar law, 8 = 0 dB and 3 dB a step; the note it adds; the percussion's third; the 1′ it takes); the cabinet from the front (horn and drum turning, speed now and where it heads) over Stop · Slow · Fast as ivory tabs; percussion as the B-3's tabs over its decay; the vibrato's six-position selector with its scanner line and the manuals' tabs; three rows of numbered dials; macros, modulation and keyboard as today
- **B «Tabs»:** «Tabs»: every switch an ivory tab in one rank across the top, the drawbars wide in the middle, every dial in one row; no charts (a direction sketch: no rotary picture, no readings)
- **Why A:** A shows what each drawbar sounds right under it and gives every switch its ivory tab, as the instrument does; B is true to the B-3 but shows nothing of the sound

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 4 | 8.0 | First board: the drawbars hanging from the rail over the chart of what they sound, the cabinet from the front with the speed tabs, percussion and vibrato as tabs and a selector, three dial rows, macros, modulation, keyboard |
| 2 | 5 4 5 5 4 | 9.2 | the drawbars' columns 45 → 38 px (tips 31 wide) so the dial row gets 626 px: each dial's slot as wide as its longer label in English or Spanish, the cards' widths shared out by those needs and their titles; the chart's dB scale (0, −12, −24) clear of the first column; the scanner's sweep by its law, (span − 1) × 0.11 ms = 0.99 ms for C3, as today; the cabinet redrawn: the speaking bell flared and foreshortened by the horn's angle, the dummy arm, the drum a cylinder with its scoop's window where it faces; Spanish: «Preamp. y expresión» (the full «Preamplificador y expresión» does not fit a third of the row) |
| 3 | 5 5 5 5 4 | 9.6 | compared with today's 200 % shot mark by mark: the L and R microphones of today's rotary card were missing — drawn before the cabinet at the horn's height on dashed leads; the modulation chips carry today's gold bar (not invented colours); everything else found: the registration 88 8000 000, the nine tips and their B-3 colours, the footages, the rotary's pilot, Horn 318 → 420 and Drum 131 → 357 rpm, Stop / Slow / Fast, the percussion's pilot, its decay «to −60 dB in 1.00 s» and the dot of its level now, 2nd / 3rd, Fast / Slow, Normal / Soft, Takes the 1′, the scanner's line and span, «no manual goes through it», V1 … C3, Upper and Lower, the nine dials with their values, the violet reach of Drive, Key click and Brilliance (macros 1, 3, 4), Gain's green arc from 0 dB, every default notch, the macros' and modulation's ••• menus, the keyboard; turns from cantus-core's ranges (click −60 … +6, leak −80 … −20, levels −40 … +6, gain −48 … +12); contrast: off tab words darker (≥ 4.76:1 in every theme), Paper's dim ink, green arc and chip bars, Night's amber on the chart; the ••• keys light on Paper; each drawbar's channel recessed in the wood, its eight steps ticked, so the bars pushed in read as travel, not empty wood; the vibrato's chart 36 px tall so the selector's V3 and C1 clear it |
| 4 | 5 5 5 5 5 | 10.0 | the percussion's dot where the law puts it: the telemetry's level 0.35 is −9.1 dB, 0.15 of its fall to −60 dB in 1.00 s; self-review at 100 % and 2× in Slate, Paper and Night and in Spanish: nothing touches, nothing over data, every control of today's Play view present; measure2: covered none, smallest text 11 px, nine dials 40.1 px and four macros 38.1 px visible, densest 200 × 200 the drawbars' shafts (36 items against a median of 17: their printed steps, earned) |

What is left:

- new strings for the code: «What it sounds on a C4», «drawbar», «percussion», «dB · 3 dB a step», «taken», «Through it» and their Spanish; «Preamp. y expresión» as the Spanish card title
- for the code: the chart's columns follow the drawbars' (the same x); the percussion's hollow bar is drawn at its normal level (0 dB), Soft lowers it by perc.soft; the horn's foreshortening and the scoop come from tel::HORN_ANGLE and DRUM_ANGLE; Night's bloom as the kit's glow rings
- differs from today on purpose: the rotary seen from the front instead of from above (Rota's A owns the view from above and the half-moon); the percussion and vibrato pairs as ivory stop tabs (the skin's own switch) and the vibrato's six modes as the B-3's chicken-head selector; the registration's sound shown under the bars (new)

### Vetus

- **Fault today:** a cassette with character and its spectrum on top, Character in an almost empty column at the right, the six modules in two rows of unequal cards with small knobs and gaps
- **A «Pletina»:** «Deck»: read left to right as the sound goes — the cassette with wow and flutter drawn as pitch (the last two seconds, from the module's law); Character the hero in the middle, a big dial whose scale is the year it dates the tape (2026 at 0, a century back at 100 %), Mix and Output under it; «What comes out» with the band, the Nyquist and the floor, their words in the legend (round 44's default); below, the six modules as six columns in the signal's order, each with its bat and an arrow to the next; on every knob Character ages, a hollow mark shows where it takes the setting
- **B «Tocadiscos»:** «Turntable»: the other object, the LP on its platter, as the hero; the spectrum a strip beside it; Character, Mix and Output on a plate; the modules below
- **Why A:** A shows what Character does to each setting (the year large, the mark on each knob) and orders the modules as the signal goes; B shows off the record but leaves the spectrum small

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 4 4 | 8.4 | First board: three windows on top (the cassette with the pitch of wow and flutter, Character as a year dial, What comes out), the six modules as columns in the signal's order |
| 2 | 5 5 5 5 4 | 9.6 | the reels' packs clipped to the cassette's window; the pitch trace's scale inside its glass, its head printing the aged wow and flutter (25.7 · 8.2 ct); columns re-laid: Wow's five knobs and Sync in two rows of three, Tone's three knobs in one row, Noise's Hiss of and Mains side by side; the module row 294 px tall, the windows 420; on every knob Character ages, a hollow mark where it takes the setting (VetusSettings::aged): Bits 6.6, Rate 7.7 kHz, Wow 25.7 ct, Flutter 8.2 ct, Dropouts 51 %, Wear 48 %, Crackle 57 %, Hiss 41 %, Low edge 105 Hz, High edge 6.5 kHz, Resonance 31 %; its key under the year; today's words kept: «Converter filters», «50 Hz» / «60 Hz»; measure2 in Slate, Paper and Night: covered none; smallest text 11 px; knobs 40–44 px, Character 104 px (the two 57–76 px «knobs» are the cassette's reels); densest 200 × 200 28 items against a median of 5 (Age and Noise side by side: their knobs, wells and aged marks) — earned |
| 3 | 5 5 5 5 5 | 10.0 | compared with today's 200 % shot, mark by mark: «4.76 cm/s · speed −20 ct»; the cassette dated «Tape · 1991» with its level window; What comes out — the input faint, the output filled, the band with its two rings, the Nyquist with its dot and its fold-back hatched (Raw), the floor dashed with «−44.5», the decades and every 24 dB, the tags in the legend (round 44's default); Character 35 % with its red arc, Mix 100 % at its default (no arc), Output −2.9 dB (the notch at 0 dB); the six modules' bats (all on); Bits 8 at its default, Rounding lit, Dither off; Rate 11.0 kHz, Raw lit; Wow 18 ct, Wow rate, Drift, Flutter 5 ct, Flutter rate, Sync off; Dropouts, Wear; Crackle, Hiss, Hum, Follow, Hiss of Tape, Mains 50 Hz; Medium Tape, Low edge 60 Hz, High edge 9.0 kHz, Resonance 20 % — every arc from its default, every notch where the default is not an end, every turn from cantus-core's range (log for Rate, Wow rate, Flutter rate and the edges); Spanish drawn and measured as the app lays it out (vetus-A-es.png): «Converter filters» on two lines in both languages; Noise wider (220 px) so «Red eléctrica» fits over its keys; Sync a 76 px key («Al tempo»); the trace's aged values on a line of their own; Tone re-laid — the medium's keys beside Resonance, Low edge and High edge under them (they touched at 67 px in Spanish); the band's own scale 8 px lower so the Nyquist's longer words clear it; the pitch trace's drift re-phased so the wow swings through 0 in the two seconds shown (it had ridden above 0 the whole window and read as an offset); measure2 in Slate, Paper, Night and Spanish: covered none; smallest text 11 px; knobs 40–44 px, Character 104 px; densest 28 against a median of 5 (Age and Noise side by side) — earned; 57 contrast pairs, none below the bar |

What is left:

- differs from today on purpose: Character moved from a right column to the middle as a year dial; the modules are six columns in the signal's order instead of two rows of cards; the aged marks and the pitch trace are new readings from the module's own laws (VetusSettings::aged, the wobble)
- the legend prints today's «Noise 6.5 bits»; the aged law gives 6.6 — code prints what the engine reports
- Age's column keeps about 60 px of air at its foot (two knobs; the row's height is Noise's)
- for code: the trace from the wobble's own state (its drift is a seeded wander here); Night's bloom with the kit's glow rings; «the tape's year», «where it takes each setting», «aged» are new strings

### Vinculum

- **Fault today:** a rack with character, but the model's panel is four stepped knobs in an empty sea while the controls used most — Threshold, Make-up, the key, the high-pass, Mix and Output — sit in a strip under it at 28 px
- **A «Consola»:** «Console»: the whole window is the unit, no strip under it — the meter bridge (the reduction's VU, the screen with the transfer at the settings by the VCA's law and the reduction over eight seconds, the output's VU); one engraved console row (Model, Threshold the hero, Ratio, Attack and Release bracketed as the VCA's own, Make-up); at the foot the gain element's window, the side chain and the output. The plate keeps its charcoal in every theme, as today (Broadcast is the light colourway)
- **B «Placa»:** «Board»: the board is the face — the controls as pots on the green board with silkscreened names, the two meters stacked at the right, the screen across the foot
- **Why A:** A puts Threshold — what this compressor is played with — large in the row beside its meters instead of 28 px in a strip; B is charming but the pots on the board read as parts, not as a panel

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 5 5 5 4 4 | 9.2 | First board: the faceplate fills the window — the meter bridge (GR VU, the VFD, the output VU), one engraved console row with Threshold the hero (112 px), the gain element's window, the side chain and the output at the foot |
| 2 | 5 5 5 5 5 | 10.0 | the screen's sheen and the VU glass highlight drawn under the data; «Ratio now 4.0:1» and «Threshold −18.0 dB» moved under «Reduction 1.2 dB», clear of the curve and the crosshair; an engraved bracket «The VCA's own» over Ratio, Attack and Release (Opto and Vari-mu show their own switches there: Compress/Limit, Time); compared with today's 200 % shot, mark by mark: the mark and name, «Console VCA bus compressor», the External key (dark) and Auto release (lit) jewels; the GR VU's 20 … 0 with the red to 10 and the held peak at 4; the output VU's 40 … 0 with its red; the screen's legend, both scales, «−6 s −4 s −2 s», the threshold's triangle, the signal's point with its dotted crosshair; Model, Ratio, Attack, Release with every position engraved and the chosen one lit, their values; Threshold (its arc from the default at +24, as today), Make-up (arc from 0), the key's menu, High-pass Off, Mix 100 % (at its default: no arc), Output −1.5 dB (the default's notch at 0 dB); the ears, slots and hex screws; the VCA board; measure2 in Slate, Paper and Night: covered none; smallest text 11 px; knobs 60–84 px, Threshold 112 px (the 28 px «knob» is a jewel lamp); densest 200 × 200 22 items against a median of 6.5 (Model's positions, name and well) — earned |
| 3 | 5 5 5 5 5 | 10.0 | Spanish drawn and measured as the app lays it out (every word through the locale, measured at draw time; vinculum-A-es.png): the lamps spaced by their measured words, the meter's name and unit centred as one group, the screen's legend in two rows («Reducción de ganancia» alone on the first), a value well grows to its word («Automática»); the needle's foot hidden under the meter's band, as on a real meter (it had run through the meter's name); the meters' red figures a deeper red: 4.13 → 5.4:1 on the cream; the red zone keeps its red; «the high-pass after it» dropped: it said what the High-pass knob beside it already says; Threshold's well prints a true minus (−18.0); measure2 in Slate, Paper, Night and Spanish: covered none; smallest text 11 px; knobs 60–84 px, Threshold 112 px; densest 22 against a median of 6.5 (Model: its positions, name and well) — earned; 62 contrast pairs, none below the bar |

What is left:

- differs from today on purpose: the lower strip is gone into the faceplate (Threshold 28 → 112 px, Make-up 28 → 84 px, High-pass, Mix and Output 60–64 px); the gain element's window moved to the foot, half its size (a picture, nothing to press); the screen's legend is two rows; the stepped knobs keep no value arc, as today
- the plate keeps its charcoal in every theme as today; the theme dresses the rack round it (Broadcast is the light colourway)
- for code: Opto and Vari-mu put Compress/Limit and Time under the bracket, Vari-mu's Colour beside Make-up; the screen and the needles from the telemetry; Night's bloom with the kit's glow rings
- B is a direction sketch: it leaves out Model, the key, High-pass, Mix and Output

### Arca

- **Fault today:** an amp with character, but the facts column leaves much empty, the chassis much black, the cabinet drawn twice (thumbnail and speaker) with air round it, and the control plate a strip of small knobs with no visible tie to the valves they move
- **A «Bajo la tapa»:** «Under the lid»: the chassis with its lid off, every part standing over the knobs that drive it — the preamp valves over Gain, the tone stack's board (its three pots) over Bass, Middle and Treble, the inverter and power valves over Presence and Master, the rectifier over Sag (the supply's needle beside it), the transformers over Mix and Output; each valve glowing as it works, a copper bar under its name; the amp's facts on the chassis label; the models and oversampling along the top; on the right the cabinet front on, the miked speaker through a cut in its grille, the microphone on the cone (cap to edge), its side view (1…30 cm) and the response
- **B «Pila»:** «Stack»: the amp as a stack from the front — the head's plate with every knob in one row and its valves through the vent, the cabinet under it with the microphone; the response in a strip (a direction sketch: no cabinet menu, microphone keys or facts)
- **Why A:** A shows which knob moves which part of the circuit — one stands over the other — and wins room for the cabinet; B looks like an amp but hides the chassis and its work

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 4 | 8.0 | First board: the chassis with its parts over their knobs, the facts on the chassis label, the plate in its sections, the cabinet front on with the microphone, side view and response |
| 2 | 5 5 5 5 4 | 9.6 | the cabinet's menu on its own row, the microphone keys with their pictograms on the next; the supply's readings stacked under its needle, inside the window; the empty chassis above the tone stack's board now shows what the stack passes: the Clean model's AB763 values (cantus-dsp arca_models: slope 100k, 250 pF, 0.1 µF, 0.047 µF; treble 250k lin, bass 250k log by taper_a, middle 10k) through Yeh & Smith's transfer function — the Fender scoop, −20.7 dB at 400 Hz, at 50 / 50 / 50; the rectifier drawn with its heaters only and no effort bar: the telemetry reports none for it, and the face never states a figure the circuit does not have |
| 3 | 5 5 5 5 4 | 9.6 | compared with today's 200 % shot mark by mark, everything found: the six amps as lit legends with Clean underlined, Oversampling 2× 1.0 ms · 4× 1.1 ms · 8× 1.2 ms, AMP / Clean / «Wide and sparkling, breaks up late» / Power valves 2 × 6V6GT · 22 W / Bias Fixed, push-pull / Rectifier Valve: it sags, the supply −50 … 0 with V below idle, Now 420 V, Sag −5.5 V, the 12AX7 ×2 preamp, the 12AX7 inverter, 2 × 6V6GT, each with its copper effort bar, the transformers, «The glow: how hard each valve works», the pilot, High and Low inputs, Preamp · Tone stack · Power amp · Output with their nine knobs and values, 1×12 open back, Dynamic · Ribbon · Condenser, the cabinet, Position 30 % Cap … Edge, Side view, Distance 3.0 cm on 1 · 3 · 10 · 30, the response 0 · −12 · −24 over 100 · 1k · 10k; today's two silver cans (filter capacitors, decoration) left out; arcs from each default (Gain from 50 % down to 30 %, Output from 0 dB up to +5.4), the default notches where the default is not an end (Master and Mix rest at 100 %), turns from cantus-core's ranges; Night its own: the valves' glow wider and stronger; Paper's hammered flecks softened (they read as dirt); the valves and transformers taller (preamp 150, power 206 px) so the chassis's height is used; Spanish: the oversampling keys 88 px so «Bajo» and «Sobremuestreo» keep apart; «Alimentación» clear of the gauge's −25; «Rectif.» under its valve; contrast: the skirt's edge on Paper's enamel |
| 4 | 5 5 5 5 5 | 10.0 | the glow's legend in two lines under the amp's facts, so the chassis's foot carries only the stage names; self-review at 100 % and 2× in Slate, Paper, Night and Spanish: nothing touches, every control and reading of today present; measure2: covered none, smallest text 11 px, Gain and Master 62.1 px, the seven others 44.1 px visible, densest 200 × 200 the power section (its valves' names and effort bars over Presence, Master and Sag: 20 items against a median of 5, earned) |

What is left:

- new strings for the code: «What it passes», «Rectifier», «Inverter · power · rectifier», «Transformers» and their Spanish (Spanish short form «Hundim.» for the sag reading)
- for the code: the tone curve from the chosen model's network (each model its own stack; the top-boost Chime its two knobs); the valves' glow and effort from the telemetry as today
- differs from today on purpose: the facts column becomes the chassis's label, the cabinet is drawn once (front on, the speaker through a cut in the grille) instead of a thumbnail and a speaker, the plate's sections sit under their chassis parts, the tone stack's response is new

### Chorda

- **Fault today:** the scene (approved in round 40) between a source list whose names wrap onto two lines and a panel of thin sliders (lid, perspective, five mic bars, pedals); three cards of small knobs below — sound, but without the piano's personality
- **A «Atril»:** «Music desk»: the scene where it is, at today's size, in a lacquered frame with a gold hairline; round it everything made the piano's own — the source list as calm rows (the whole name, then licence and size on one line); the piano's panel as drawings that are the controls (the lid from the side to scale, 36° on the full stick, its tip the handle; where you listen along the stage — hammers, player, audience; the five mics as faders; the pedals and the dampers' curve from the voice's law); under the keys one lacquered fallboard with Hammer · Resonance · Output and Hardness the hero
- **B «Sala»:** «Hall»: the scene top left, the source as a strip of cards under it, the piano's panel in one wide column, the knobs in a row over the keys
- **Why A:** A keeps what the owner approved (the scene, its size and its menus) and gives the rest the piano's character with larger controls and drawings that show what they do; B loses the full source list

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 4 | 8.0 | First board: the scene in place in a lacquered frame; the source rows; the lid, the stage and the mic faders drawn; the pedals and the dampers' curve; one fallboard for the knobs |
| 2 | 5 5 4 5 4 | 9.2 | the lid drawn to scale in its own box (96 px, 36° at full stick, 18° short, closed) with its three stops named where the tip passes, the tip the handle; the source column 228 → 244 px (the piano's panel 256 → 240): a licence and its size pill on one line, no name wraps; the fallboard re-laid on one grid: section names in gold over their own knobs, Hardness the hero; the five mics as the mixer's faders lying down, one row each (name, slot, cap, value); the finishes on two lines inside the panel |
| 3 | 5 5 5 5 5 | 10.0 | the knobs' 270° track drawn as a dashed circle (renders the same; measure2 counts it): every knob 43 px visible, Hardness 53; Paper's track darkened to stand 1.9:1 off the white lacquer; the mic faders' 0 dB on the mixer's own law (views/mixer_look.rs: 0 dB at 84 % of the travel, +6 at the end); contrast: Paper's lacquer shades 6 % to its foot (was 18 %, the dim words fell to 4.25:1); Spanish measured: «pianos reales · paquetes libres» needs 151 px — the group's note on its own line; long knob names use the locale's short forms (Curva, Tabla); the list scrolls as today's: the rows clipped under a fade at the foot, Helsinki 1967 Pro showing under the fold; compared with today's 200 % shot control by control: the source (tabs, both groups, Chorda 2, previous models, five packs with their sizes, two pages, on disk, Manage…), the scene with its four menus untouched, the keys, the lid and its stops, where you listen with its three places, the five mics and their note, Open the mixer, the pedals (Sustain 40 %, Soft, Dampers) and the dampers' curve with up / half pedal / down, Hammer · Resonance · Output with every value, today's violet rings on Hardness, Sympathy, Soundboard and Decay, Gain's arc from 0 dB, every default's notch; the keyboard's octave names dropped (today's docked keys have none); measure2 in Slate, Paper and Night: nothing over data; smallest text 11 px; knobs 43 px, Hardness 53; densest 200 × 200 the keyboard under the scene's menus (37 items against a median of 10), earned |
| 4 | 5 5 5 5 5 | 10.0 | the coordinator, 2026-12-21: «scene now from the 100 % shot, as a user sees it» — the renderer frames the piano by pixel size, so the halved 200 % crop showed it larger and closer than a 100 % window does; the scene is now today's 100 % shot cropped pixel for pixel (597 × 397) in each theme, in the same frame; no 2× detail crop includes it; measure2 re-run in Slate, Paper and Night |

What is left:

- the scene is today's render, cropped from today's 200 % shot in the same theme and placed at its size: nothing on the piano or its menus changed; in code it is the scene renderer itself
- differs from today on purpose: the lid, where you listen and the mics are drawings that are the controls (today thin sliders and bars); the mics' faders follow the mixer's law (today's bar was full at 0 dB); the Recorded note sits on its own line; Soft and Dampers share a row
- new strings: «on the strings» (the dampers' curve) and the lid's degrees
- for code: the lid's tip and the stage's dot drag their parameters; the faders are the instrument mixer's own levels

### Arcus

- **Fault today:** the cello's scene (approved, with its read-out) on the left; on the right cards of small knobs with much empty air between them (Instrument, Vibrato, Body and string, Output) and no picture of what the bow does
- **A «Arco»:** «Bow»: the scene where it is, at today's size, with its read-out; beside it the instrument as the player meets it — the four instruments as silhouettes to their real lengths and the three ways of playing as keys with their marks; the bow on Schelleng's diagram (force against the contact's distance from the bridge, the wedge where the string speaks from the voice's own limits, the bow now a rosin dot) with Dynamic the hero and Contact, Force and Bow speed beside it; the vibrato drawn as the pitch over the note's first second (delay, onset, rate, depth); body and output; Macros and Modulation with their menus; the keys
- **B «Atril»:** «Music stand»: Schelleng's diagram the large hero, the scene smaller beside it (cropped, never redrawn), every knob in one row
- **Why A:** A keeps the whole scene and at last shows what the bow's and the vibrato's controls do; B shrinks the scene the owner approved

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 4 | 8.0 | First board: the scene kept in place; the instrument tiles; Schelleng's diagram from the voice's limits; the vibrato's first second; body and output; the bands and keys |
| 2 | 5 5 4 5 5 | 9.6 | the bow plate re-laid: the diagram 172 px, the four knobs a 2 × 2 with name and well beside each (Dynamic the hero), every well inside; the region names where nothing is drawn: «raucous» over the upper limit, «surface» under the lower, «it speaks» inside the wedge; «N» in the corner; the force axis 0.1 … 10 N; the read-out's repeat dropped (the scene prints it); the vibrato's knobs named with the locale's short forms (Vib rate, Vib delay; Spanish Vel. vib., Demora); Slate's knob track lighter: Dynamic and Contact measured 30 / 36 px, now 49 / 43 |
| 3 | 5 5 5 5 5 | 10.0 | the glass's inks its own in every theme (plum #eca5de, rosin #e8b45a): Paper's marks 4.3:1; Paper's silhouettes darker (#8a4f1c); the wedge drawn unclamped and clipped to its frame (the lower limit no longer pretends to flatten at the axis' floor); compared with today's 200 % shot control by control: the four instruments and the three ways to play, Dynamic 60 %, Contact ×1.00, Force ×1.00, Bow speed 100 %, Vibrato, its rate and delay, Body, its size and ring, Ring 800 ms, Gain +0.0 dB, today's violet rings on Dynamic, Contact, Vibrato and Body, every default's notch, Macros (Expression, Contact, Body, Vibrato) and Modulation (MW, AT, PB, EXPR, SUS) with their ••• menus, the keys, and the scene with its read-out untouched; measure2 in Slate, Paper and Night: nothing over data; smallest text 11 px; knobs 39–49 px, the macros 53; densest 200 × 200 the bow's 2 × 2 and the vibrato's head (34 items against a median of 9), earned; Spanish measured: every word fits (Violonchelo 65 of 66 px in its tile); read at 2×: «Bow speed» ran 3 px past the bow plate's edge — the second column 10 px left, the longest name (Bow speed) now ends 3 px inside |
| 4 | 5 5 4 5 5 | 9.6 | Review (the coordinator, 2026-12-21): drawn at real length the violin and the viola stood 12–15 px tall and the bass small too — at 100 % the four choices read as specks in half-empty tiles, the hardest thing on the plate to read |
| 5 | 5 5 5 5 5 | 10.0 | every silhouette the tile's height (31 px): the four instruments recognisable at 100 %; the real length in words under each name (1.23 m, 1.80 m, 0.60 m, 0.67 m), the size relation kept without shrinking the icon; the words 4 px nearer the silhouette: «Double bass» 68 of 70 px; Spanish «Violonchelo» 65, «Contrabajo» 62; new contrast pairs: the silhouette and the length words on the chosen and the other tiles; checked at 100 % and 2× in Slate, Paper and Night; measure2 re-run in the three themes |
| 6 | 5 5 5 5 5 | 10.0 | the coordinator, 2026-12-21: «scene now from the 100 % shot, as a user sees it» — the renderer frames the cello by pixel size, so the halved 200 % crop showed a closer framing and other light than a 100 % window; the scene is now today's 100 % shot cropped pixel for pixel (592 × 428) in each theme, its read-out on it, in the same frame (B's crop too); no 2× detail crop includes it; measure2 re-run in Slate, Paper and Night |

What is left:

- the scene is today's render, cropped from today's 200 % shot in the same theme at its size and place, its read-out on it: no figure or hand redrawn; in code it is the scene renderer itself
- no Section choice to place: cantus-core inst/arcus.rs has no section parameter yet (decision-arcus-sections is the next instrument round's)
- differs from today on purpose: Dynamic, Contact, Force and Bow speed sit on their own «The bow» plate beside the diagram (today under Instrument); the instrument choice shows each instrument's silhouette at the tile's height with its real length in words under its name
- for code: the diagram reads tel::BETA, FORCE, FMIN and FMAX (already sent) and draws the voice's own `limits`; the vibrato picture reads the instrument's VibSpec; new strings «The bow», «raucous», «it speaks», «surface»
- the lengths are numbers: no new string
<!-- generated by doc7.py: end -->

## Contrast and Spanish

- `tools/design/r51faces7/contrast7.py` checks every unit's `pairs()` in the three themes and writes `docs/round51/faces7/contrast.md` (text 4.5:1, non-text 3:1; «decor» listed, not gated).
- Labels were looked up in Spanish (`crates/cantus-ui/locales`) and measured at the board's size with the real fonts.

### Arcus: the force axis

Asked by the coordinator on 26/12/2026: does the diagram's force axis show the force the model
really uses, over its whole range? Answered from the engine's code (`crates/cantus-dsp/src/`):

- The point is `tel::FORCE`, the voice's own `bow_force()` (`arcus_render.rs` l. 180), in newtons.
- A steady bow's force is Schelleng's highest force times a place in his region:
  `force = 2·Z₀·v / ((0.8 − 0.3)·β) · k` (`schelleng_max`, `arcus_tables.rs` l. 566, frictions
  l. 538–539; `bowing()`, `arcus_voice.rs` l. 298). `k` goes from the first to the second number of
  the instrument's `place` between pp and ff, times 2^(Force), and the step adds only the hand's 3 %
  of jitter and the arm's weight (`arcus_voice_step.rs` l. 357 and 647).
- The instruments' tables: cello `arcus_tables.rs` l. 319–321, double bass l. 503–505, violin
  `arcus_upper_tables.rs` l. 136–138, viola l. 184–186; high on a violin's or a viola's string the
  force and the speed are trimmed (`arcus_upper.rs` l. 334 and 344).
- The knobs: Contact × 0.7 … 1.4, Force × 0.5 … 2, Bow speed × 0.5 … 2
  (`cantus-core/src/inst/arcus.rs` l. 84–86, read in `cantus-engine/src/inst/arcus.rs` l. 68–70).

The steady force of every note at every dynamic, in newtons (the violin's knob columns with its
cross-tunings):

| | knobs at the middle | Force end to end | Force, Contact and Bow speed end to end | axis before | axis now |
|---|---|---|---|---|---|
| Cello | 0.60 … 9.0 | 0.30 … 18.1 | 0.107 … 46.1 | 0.1 … 10 | 0.1 … 50 |
| Double bass | 1.60 … 18.5 | 0.80 … 37.0 | 0.286 … 100.8 | 0.5 … 50 | 0.25 … 110 |
| Violin | 0.059 … 2.4 | 0.051 … 4.7 | 0.018 … 9.4 | 0.05 … 5 | 0.017 … 10 |
| Viola | 0.089 … 3.0 | 0.072 … 6.1 | 0.026 … 13.3 | 0.05 … 5 | 0.024 … 15 |

- The board's axis stopped the cello at 10 N, half of what its Force knob reaches; the bass passed
  37 N, so 30 was too low and 50 left out Contact's and Bow speed's ends. Each axis now follows the
  engine, three marks or more on it, and the names take the room that is left.
- **A held note eases.** With the player on, a long note sags up to 6 dB and breathes up to 1.8 dB
  (`arcus_shape.rs`, `sag_db`, `breath_db`), speed and force together. At pp all of it is the bow's:
  the force falls to 0.4 of the table's. The axis holds that at any Force. With Contact and Bow
  speed at their ends as well, a pp note held long can pass the foot (0.044 N on the cello), and
  the loudest one can pass the top for a moment by up to 1.8 dB: the point then stands at the
  axis' edge, and the read-out keeps the true number.
- **Passing gestures** leave the axis by nature and stand at its edge too: a landing (× 1.12), a
  chop (2.5 times the highest force), a tremolo's and a spiccato's strokes and every lift, through 0.
- *Speaks* has no room between the curves at the lowest dynamics: it is not written there. From
  the default dynamic up it is, on the four instruments, 4 points or more short of the plot's
  right edge. No name is cut or laid over a curve.
- Held by `tests/arcus_face_e2e.rs`: `the_force_axis_holds_every_force_the_engine_bows_with` and
  `a_region_s_name_is_whole_in_its_region_or_not_there`. The table comes from the same formula
  computed apart, before the first build.

### Organum: two changes to the approved board

Made while it was coded; the coordinator decided both on 26/12/2026.

- **The chart's legend starts with a capital**: *Drawbar*, *Percussion* (*Barra*, *Percusión*). The
  board has them in lower case. Every other name on the face starts with a capital, so the legend
  was the odd one out.
- **The word of a key that is not lit stands level with the lit one's** (*Stop*, *Slow*, the
  percussion's keys). The board has it 1 pt lower. It follows the rule that a row has one baseline.

## A stale reading while an insert is not heard

**The fault, in every unit's face.** The engine keeps the last telemetry an insert sent, and only a
new reading replaces it (`processor_pass.rs`). An insert that is not run sends none, so its face kept
the needles up, drew its history flat and asked for frames while the song played on. Reproduced in
the assembled app with the real engine (`tests/stale_reading_e2e.rs`), in each of the four ways to
it: the insert bypassed; bypassed with latency, where it still runs and only its dry line is heard;
its strip's whole chain off; turned off by low-latency monitoring.

**The fix** is one, in `DawHost::telemetry` (`crates/cantus-ui/src/views/fx/host.rs`): an insert that
is not heard reads as nothing.

**Two gaps it left, closed on 27/12.**

- **Low-latency monitoring names every insert it turns off.** It named the first eight, so from the
  ninth on a face kept its last reading. Each report now carries one bit per place of every chain
  (`InsertSet`), written on the audio thread without allocating. A report grew by about 8 KB, to
  about 110. The monitoring popover shows eight names and how many more; its tip gives them all.
- **In another DAW a bypassed unit's face goes to rest**, every unit's, in one place:
  `PluginHost::telemetry` (`crates/cantus-plugins/src/editor.rs`). Vinculum's own guard is gone.

**What it still does not cover.** A pedal opened from its board, in its own editor, never reads the
engine: `Meters::fx_pedal` arrives and no view takes it. It was so before this round.

## What the tests say, and what has not run

**The last run, at `3ecfc81c4` (2026-12-28), is green:** `cantus-ui`'s library (907), `cantus-engine`'s
(287) and `cantus-plugins`', the instruments' and effects' engine tests, `arcus_face_e2e` (16),
`arcus_hold` (9), `faces_words_fit` (51), the shared scene's and the freeze tests, `kit_lint`, `fx_lint`,
`fx_frame`, `pane_words` and clippy on the four crates. `arcus_hold`'s counted test is red on the code
before its fix (8 poses against 0). The display checker finds 0 in Arcus's 24 last pictures, and in the
48 of Arcus and Organum before them.

**Not run on this branch,** and left for the integration's whole suite: some 45 other `cantus-ui` test
files (the earlier units' own, the Arcus figure's shape and light, the window's), Linux, and any budget
in the release profile.

What follows is the state before that run. At `98f5b18a3` (the last code is `b7aaa3605`): the eight faces' own test files, the shared scene's, the
effects' and instruments' e2e files listed in the batch's report, and clippy on every `cantus-ui`
target are green; the display checker finds 0 in the 72 pictures taken after the merge (Arcus, Chorda,
Vinculum) and found 0 in 300 before it.

- **The library's own tests were owed** (done since, above). Their run then, before the merge, was 906 of 907: Organum's
  column test failed. The test was rewritten since and compiles, but has not been run.
- Not run: Linux, the other UI test files, `cantus-plugins`, and any budget in the release profile.

## The realistic figures' arms at High

`arcus_hold_budget` fails for the Woman and the Man at High. It was run here with the **dev** build,
on a loaded machine; its ceilings are for the **release** build, so the run says nothing about them.
The same excess was there before the scene's last pass, and the code that draws those arms is the one
in master `7121d095a`.

By reading: nobody holds the instrument by default, and High is the default quality once a figure is
chosen. Only these two figures at High fill the hand sample by sample on the processor (nine samples
a pixel at 100 %), again on each frame in which the arm moves. That is work, not a cache that misses.
The build's lower optimisation is the likely reason for the size of the excess, and is not confirmed.

- **To confirm**, on a quiet machine: `CANTUS_BUDGET_ONLY=Woman,Man,High cargo test --release -p
  cantus-ui --test arcus_hold_budget -- --ignored --nocapture`.
- **The cache that missed** is mended (27/12): both arms shared one `SCRATCH`
  (`arcus_draw_flesh.rs`), so a left arm at rest was posed again on every frame the bow arm was
  drawn. Each arm keeps its own, by all it is made from; `arcus_hold.rs` counts it
  (`a_still_arm_is_posed_once`).
- **The budget has a second case**, with vibrato, where the left hand is filled again on every
  frame. The ceilings are the same ones. If it misses in release, the drawing is what changes.

## Built

Board left, app right, in the three themes, with the face's states: `docs/round51/faces7/built/`. The
app's header is 33 points and its footer 29, where the boards drew 38 and 24, so every face reads 5
points higher than its board against the window's top; why is in `faces5.md`, "Built".

| Face | Built in | /10 | Accepted |
|---|---|---:|---|
| Caelum «The astrolabe» | `fx/caelum_face*.rs`, `caelum_astro.rs`, `caelum_tail.rs` | 9.6 | the coordinator, 26/12 |
| Cedo «The recorder» | `fx/cedo_recorder*.rs`, `cedo_plate.rs`, `cedo_trace.rs` | 9.7 | the coordinator, 26/12 |
| Organum «The console» | `inst/organ_console*.rs` | 9.7 | the coordinator, 26/12 |
| Vetus «The deck» | `fx/vetus_deck.rs`, `vetus_modules.rs`, `vetus_out.rs`, `vetus_trace.rs` | 9.7 | the coordinator, 26/12 |
| Vinculum «The console» | `fx/vinculum_console*.rs` | 9.7 | the coordinator, 26/12 |
| Arca «Under the lid» | `fx/arca_lid*.rs`, `arca_valve.rs` | 9.6 | the coordinator, 26/12 |
| Chorda «The music desk» | `inst/chorda_desk*.rs` | 9.7 | the coordinator, 28/12 |
| Arcus «The bow» | `inst/arcus_front*.rs` | 9.6 | the coordinator, 28/12 |

Every face is the default of its unit; the earlier one stays as «Classic» in the ⋯ menu. No DSP,
preset or parameter meaning changed. Three units tell their faces more than they did, read-only:
Caelum the tail's level and the energy's traffic, Vetus the pitch it makes, Arca its tone stack's curve.

**Caelum.** The sky is the tail as measured: a band's width is the measured level, shared among the
steps by the shimmer's own climb. Freeze frosts the glass's corners and Infinite fills the tubes. The
themes Dawn and Aurora are in the ⋯ menu. Unlike the board: the lamps show what they read, and
«Second level» is «2nd level», so it keeps clear of its neighbour.

**Cedo.** The engine on the bed reads the shape now: the cam is the shape, the beam and the bellows
the amount. Sidechain swaps the wheel for a coil and the shape for the envelope on each hit; there
the lamp is named Hit, since the readout beside it is already Key. Unlike the board: the engine is
the app's own drawing, not the board's simplified one (the board's note asked for that).

**Organum.** The drawbars hang over what each of them sounds on a C4, and the rotary shows the
engine's own angles and speeds. Its two changes to the board are above. Swell and the rotor's
keys show the value in force when the expression pedal or the mod wheel takes their place.

**Vetus.** Every knob that Character ages carries a mark where the setting ends up. A module that is
off sleeps by its plate, its arcs and its lamps, and its words keep their ink. Unlike the board: the
medium's four keys stand in one column beside Resonance, so their names are whole in both languages.

**Vinculum.** The console, with its three gain elements (the VCA's board, the photocell, the
valves), each with its own controls in the middle of the plate. Bypassed, the face reads nothing.
Unlike the board: the input is a grey ground behind the output, so the two traces are told apart,
and the VCA's board is the app's own drawing.

**Arca.** The chassis's parts stand over the knobs they answer to; each amp shows its own valves,
and its tone stack's curve is the DSP's network. The glow is how hard each valve works. With no amp
or no cabinet it says so. Unlike the board: the centimetres are in the reading only, not on the
scale. Left: its header's band on Paper is the shared skin's.

**Chorda.** The scene as it was, in a lacquered frame; the lid, the listener, the microphones and
the pedals are controls of their own, and the pedals show what the engine does with the foot.
Unlike the board: the pictures' titles are 3 points higher, clear of their black edge, and the keys
that are not lit stand level with the lit one. The bench's white end is mended in the shared scene.

**Arcus.** The bow on Schelleng's diagram, by the voice's own limits; the vibrato's first second;
the pluck's place on the string. Unlike the board: the bow's knob is named *Speed*, the force axis
follows the engine on each of the four instruments, and *speaks* is written only where it fits
between the curves, so not at the lowest dynamics. Dynamic, Vib delay and Contact show the value in
force when the playing takes their place. Two modulations' rings are finer than the kit's and keep 4
points or more from every word, in both languages. The bow's hair and the fingertip without a player
are mended in the shared scene.

## Reproduce

Run these from `tools/design/r51faces7`:

```
shoot_skins <shots> --drawn caelum cedo organum vetus vinculum arca chorda arcus
shoot_skins <shots> --drawn --night caelum cedo organum vetus vinculum arca chorda arcus
set R51F7_SHOTS=<shots>  R51F7_WORK=<scratch>
python -I -c "import sys; sys.path.insert(0, '.'); import <unit>; <unit>.main()"   # boards and sheets, one unit
python -I common7.py <unit>     # measure2's checks, three themes
python -I contrast7.py          # contrast.md
python -I page7.py              # preguntas.html
python -I doc7.py               # the generated tables in this file
```

## Left for the kit pass

Agreed with the coordinator on 26/12/2026: these are in code several faces share, so batch 7 does
not touch them. The four that were in the shared scene (the upright's bench, the bow's hair, the
fingertip without a player, the insets) are done: `scene-fixes.md`.

- **Arca's header band on Paper** belongs to the shared skin.
- **Text size is rounded to eighths of the scale**: in a window shrunk to the screen, letters can be
  up to 11 % wider than on the board.
- **The modulation's rings** in `crates/cantus-ui/src/views/fx/board.rs` are drawn at the interface's
  scale, not the board's; about 40 faces use them.
- **What `faces_words_fit` finds on faces already accepted**, with its clip check (ac7da34a4):
  Tonus's «Natural» is cut by 1 point at its side at 75 and 100 % and by 2 at 200 %, in both
  languages. The test names it, so nothing worse passes. Lapsus, Lenis and Purus fail too, but
  those are the faces batch 6 replaces.
- **`tools/shots/check_titles.py`, to fix before the final pass over all the faces.** It divides
  pixels by points, so at `--zoom=2` its gaps come out about double. It does not compare gaps over
  1.2 em, so an uneven row passes at 125 and 200 %: Organum's did, at 1.35 against 0.90. And at
  100 % it takes a word without a capital for taller than it is, so an even row can fail.
- **One baseline to a row, in every face.** The method is `Words::put_level`, in the same `board.rs`:
  it puts the letters' feet on the exact pixel, so a name beside a larger one, or a number and its
  unit, never part by 1 px. `Words::put` centres the line's box, and its rounding is what parts
  them. Arca and Vetus use it first (02596e20f, 49d965198). The pass moves every face to it, large
  knobs included.
- **Knobs the playing overrides**: done for Arcus and Organum on 27/12, with the dot every modulated
  knob already has, at the value in force, and a tip that names the cause. The engine reports what it
  plays with (`arcus::tel::ASKED`, `CONTACT`, `OVER`; `organ::tel::SWELL`, `PEDAL`); no sound
  changed. Worth knowing: Arcus's *Velocity → dynamic* is 100 % by default, so the Dynamic knob does
  nothing under a played note until that is lowered. The tip says so at rest too. Chorda, Vetus and
  Arca hid nothing.
