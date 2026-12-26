# Round 51 — the units' faces, fifth batch: Sibilus, Terminus, Spatium, Latitudo, Calor, Gravis, Modulus, Unda

**Branch:** `r51/faces` (design only, no Rust).

**Status:** approved by the owner on 2026-12-21. Each unit has two directions, A and B, with A recommended. The page for him is `docs/round51/faces5/preguntas.html`.

**Approved, 2026-12-21:** all eight A faces and both recommendations: Spatium's vault replaces today's Tail window and its curve/EQ tabs, and Unda's Partes and Grana pictures move from Edit into Play. His words: «Sí, apruebo el lote 5 y tus recomendaciones». With its question answered, Unda goes to its final 10. All eight stand at 10, with nothing known left to change on the boards. These faces go to code as drawn; the next work is batch 6 (`docs/round51/faces6.md`).

The bar is his: «buscamos un 10; aceptaríamos un 9 o 9.5 si y solo si no sabemos qué más cambiar».

## What was looked at

These are the next lowest in the first batch's audit (`tools/design/r51faces/audit.py`), all at 6.4/10: four mixing effects (Sibilus, Terminus, Spatium, Latitudo) and four instruments (Calor, Gravis, Modulus, Unda). Cribrum, Fervor and Lapsus, also at 6.4, go to batch 6.

Today's faces were shot with `shoot_skins --drawn` (Slate and Paper, at 100 % and 200 %) and `--drawn --night`, from a copy of the shooter already built in this worktree.

| Unit | Window | Main fault today (the audit's note) |
|---|---|---|
| Sibilus | 1000 × 640 | a clear history; the rest generic |
| Terminus | 1000 × 640 | sound; readouts as a table |
| Spatium | 1040 × 640 | a good decay table; generic cards |
| Latitudo | 1100 × 640 | good; many small cards |
| Calor | 1040 × 680 | sound; generic cards |
| Gravis | 1040 × 680 | sound |
| Modulus | 1040 × 680 | sound |
| Unda | 1040 × 680 | sound |

## The way it was done

It follows the fourth batch (`docs/round51/faces4.md`), with its generators copied to `tools/design/r51faces5/` and batch 2's `measure2.py` imported read-only:

- Each board keeps the unit's real shell (header and footer from its 200 % shot, halved) and redraws the body as SVG at the window's own size, with elements the kit can paint.
- Each unit has A and B in Slate Lapis, and A also in Paper and Night, with two sheets: `<unit>-sheet.jpg` and `<unit>-200.jpg`.
- Each keeps its own ADR 0074 skin and colours, and a silhouette no other unit or approved face has (ADR 0190).
- Builders drew in four forks: Sibilus + Terminus, Spatium + Latitudo, Calor + Modulus, and Gravis + Unda. The review, the calibration, this file and the page are mine.

## The passes, the measure and the review

Scores use the audit's five lenses: C composition, P personality, K controls, D display, and L legibility and space. Each runs 1–5; the score /10 is the sum ÷ 2.5.

Every pass was measured in Slate, Paper and Night (`python -I common5.py <unit>`): no word or box over drawn data; every knob at least 36 px visible; no text under 11 px; the densest 200 × 200 window judged earned or not.

**The review (mine, 2026-12-21), in two rounds.**

*First, at 100 % and 2×.* I withdrew all eight of the builders' 10s:
- **Sibilus (9.6):** lit rockers outshone Threshold and the band window.
- **Terminus (9.2):**
  - the loudness table touched its panel's edge;
  - Gain was smaller than Ceiling;
  - seven rings sat at the 36 px floor;
  - the style text was squeezed.
- **Spatium (9.2):**
  - the early-reflections scope ran under Character's heading;
  - it printed 60 ms where the knob says 58.1;
  - it had dark knobs in Paper.
- **Latitudo (9.6):** the scope's points did not match the printed correlation, and it had dark knobs in Paper.
- **Calor (9.6):** Chorus and Output were crammed in a corner, and the menus drew dashes.
- **Modulus (9.2):**
  - Easy was cramped beside an empty Morph;
  - the heroes did not lead;
  - an unexplained double ring;
  - knob names in two styles.
- **Gravis (9.2):** the 808 and Synth engines were not drawn, and its knobs sat at the floor.
- **Unda (9.6):** unexplained arcs, and rings at 37 px.

*Then, mark by mark against today's 200 % shot.* This found what a look at the board alone had missed, on every unit:
- value arcs starting at the minimum instead of the parameter's default;
- the kit's default notches missing;
- knobs at the wrong turn for their value;
- switches in the wrong state;
- lost readings:
  - Sibilus's cut over time and its sibilant-peak histogram;
  - Terminus's loudness curve, clipper and selection;
  - Modulus's live loudness arcs and modulated-index frames;
  - Latitudo's lowest-correlation mark;
  - Gravis's inharmonicity readout;
  - Unda's envelope level now.

Each was restored on A without changing its direction. Gravis's 808 also had a handle off its own curve, because Knock adds to the drop; the knock is now drawn apart. What still differs from today on purpose is written in each unit's last «What is left».

The same check went back to batch 4. Fides and Lamina had lost the Macros and Modulation «•••» menus and the violet modulation rings; both are restored (`docs/round51/faces4.md`).

**After the fixes, I re-measured all eight (measure2, Slate, Paper and Night).**
- Covered data: none. Smallest text: 11 px. Contrast: 858 pairs, none below the bar.
- No knob under 40 px visible.
- Heroes:
  - Sibilus: Threshold 80, Range 64;
  - Terminus: Gain and Ceiling 76;
  - Spatium: Space and Decay 76;
  - Latitudo: Width 88;
  - Calor: Cutoff and Resonance 76;
  - Gravis: Tone and Sustain 56;
  - Modulus: Brightness and Harmonic 70;
  - Unda: Position 117.
- Densest windows are each unit's own controls (Unda's 52 against a median of 4 is the filter row and its 24 modulation sources, today's count), so I judged them earned.

All eight A's stand at 10 (C P K D L = 5 5 5 5 5), with build notes left. Two questions go to the owner, each with my recommendation:
- Spatium's vault replacing today's Tail window and the curve/EQ tabs;
- Unda's Partes and Grana pictures moving from Edit into Play.

<!-- generated by doc5.py: start -->

### Summary

| Unit | Today | Pick | Final | C P K D L | Passes |
|---|---:|---|---:|---|---:|
| Sibilus | 6.4 | A | **10.0** | 5 5 5 5 5 | 7 |
| Terminus | 6.4 | A | **10.0** | 5 5 5 5 5 | 7 |
| Spatium | 6.4 | A | **10.0** | 5 5 5 5 5 | 8 |
| Latitudo | 6.4 | A | **10.0** | 5 5 5 5 5 | 9 |
| Calor | 6.4 | A | **10.0** | 5 5 5 5 5 | 8 |
| Gravis | 6.4 | A | **10.0** | 5 5 5 5 5 | 7 |
| Modulus | 6.4 | A | **10.0** | 5 5 5 5 5 | 9 |
| Unda | 6.4 | A | **10.0** | 5 5 5 5 5 | 7 |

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

### Sibilus

- **Fault today:** a clear history in three lanes, but the rest is generic: the band's spectrum is a small card at the lower left, Threshold and Range are two knobs in a row of nine equals, detection, stereo, key and listen are cards of buttons without hierarchy
- **A «Ventana de la ese»:** «The s-window»: the band the detector hears is the hero — a lit window (its real 24 dB/oct response) on the phosphor spectrum of the last "s", its edges as grips with their values under them, what the de-esser takes hatched between input and output (the DSP's law: y = x + (g − 1)·band, g from the ∞:1 curve with a 6 dB knee, capped at Range). Across the top a broadcast meter bridge (the band's level against the threshold, the cut against Range); at the glass's left Threshold and Range as big machined caps, the key and Learn threshold; under them the history in three slim lanes on one time axis — the signal with what is left and what is taken, the cut hanging to its Range, the band's level with the threshold to drag, the classifier's sibilance and, at its end, where the s's peaked (what Learn sets it from); below, a rack unit of rockers (detection, stereo, what is turned down, hear) and five small caps
- **B «Puente»:** «Bridge»: a broadcast meter bridge — two needle meters (the band's level with the threshold's red mark, the cut with Range marked) over a band strip and the rack's rockers and caps
- **Why A:** A shows in one picture where the detector listens and what it takes, with the threshold to drag on the last 10 s; B is showy, but two needles say less than the spectrum

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 5 4 | 8.4 | First board: the band window as the hero, the heroes at its left, the meter bridge at its right, the ribbon and the lower unit of rockers and caps |
| 2 | 4 5 5 5 4 | 9.2 | The glass's axis, the ribbon on its own range (−20 … −60 dB, two labels), the small caps without end words over their wells, the caption under the rockers dropped (the spectrum shows it); «centre 7.1 kHz» back on the glass, clear of the edge grips; the edge values in wells under their grips; Paper's shell in Paper; the dim ink on the brushed plate 5.0:1; Spanish measured with the real fonts: the processing bank widened for «Banda completa» |
| 3 | 5 5 5 5 5 | 10.0 | Self-review — the 10 withdrawn for the silhouette: the meters became a broadcast meter bridge across the top (the band's level against the threshold, the cut against Range — two bars, each on its own scale, its mark over it), Threshold and Range beside a wider glass, the key named and Learn threshold full width; «Hear» widened, its words 3 px clear of their lamps; Every control of today's face is on A: detection, processing (as «What is turned down»), stereo, listen, key, learn, threshold, range, both edges (grips and wells), attack, release, lookahead, link, sensitivity; events, average, deepest, cut now, centre; measure2 in Slate, Paper and Night: covered none; smallest text 11 px; Threshold 84, Range 64, the five caps 48 px; densest window 22 items at (40,198), the heroes column, against a median of 7 — earned |
| 4 | 4 5 5 5 5 | 9.6 | Review (the coordinator, 2026-12-21) — row 3's 10 withdrawn: the four «on» rockers were near-white plates in Slate (near-black in Paper), the brightest things on the face, seen before Threshold and the lit window |
| 5 | 5 5 5 5 5 | 10.0 | An «on» rocker is the bank's own metal pressed in (shaded at its top, a trace of cyan), its lamp and its edge lit, its word at full ink; the brightest things are now the glass, the bridge and the caps; The lamp and edge against the pressed key ≥ 3:1 and its word ≥ 4.5:1 in Slate, Paper and Night; measure2 re-run: covered none, smallest text 11 px, knobs 84 / 64 / 48 px, densest 22 against 7 |
| 6 | 5 5 5 4 5 | 9.6 | Review (the coordinator, 2026-12-21) against today's 200 % shot, mark by mark — row 5's 10 withdrawn: the cut over time, the count in the last 10 s and the histogram of the sibilants' peaks were lost; the average cut was not the drawn events'; the defaults' notches were missing |
| 7 | 5 5 5 5 5 | 10.0 | The ribbon is today's history again, in three slim lanes on one time axis, each on its own scale: the signal (what is left, what is taken), the cut hanging from 0 to its Range, the band's level with the threshold to drag; the classifier's sibilance along its foot; Both counts: «events» (since the reset) and «last 10 s» (the rate now), as deesser.rs keeps them; Where the s's peaked, a small histogram on the level's own scale at the lane's end: what Learn sets the threshold from; One passage behind every lane: the cut is the unit's curve × the classifier, let go at 40 ms; the events counted as the DSP counts them (on over 1 dB, off under 0.25); the average 5.2 dB and the deepest 6.0 are those eight events'; Every cap's arc from its default and the kit's notch where the default is not an end; the edges' defaults (5 and 12 kHz) marked on the axis; measure2 in Slate, Paper and Night: covered none; smallest text 11 px; Threshold 80, Range 64, the five caps 46 px; densest window 24 items at (80,158), the heroes column, against a median of 8 — earned |

What is left:

- nothing on the board I would change; still different from today, on purpose: the band's edges are grips with their values in wells, not two knobs; the threshold's number stands on its knob, not on the lane; the split's response is the hatched bite, not a curve of its own; what is left is ice-cyan, the unit's accent, not a second green
- for the code: every lane from the unit's own columns, Night's bloom as the kit's glow rings
- new strings: «What is turned down» (today «Processing»), «taken», «what the detector hears», «where the s's peaked»

### Terminus

- **Fault today:** sound but tabular: loudness as nine boxed readouts in a column, the history a waveform with reduction boxes over it, the target one more knob, and Gain and Ceiling — what you touch in a limiter — the same size as the seven others
- **A «El techo»:** «The ceiling»: the ceiling is the horizon of the picture and the signal crosses it — the song enters at Gain (left, with the DC filter that acts before it), meets the red line in the glass, and the line lands in the Ceiling ring (right, with true peak): two equal heroes. In the glass the output under the line and, over it hatched red, exactly what the limiter takes, with what the clipper takes first in amber at each peak's top; under it, on its own LUFS scale, the short-term loudness along the song with the target dotted; the selection shaded through both and each bar's cut printed; the reduction now and the output peaks beside it. Under it the delivery as a loudness ruler (the platform's target a lit mark, the over in red up to the integrated, short-term and momentary as pointers) with the verdict, the platform, the target and one table (now, highest, the song, the selection). On the deck Style with its engine's words in one line, the output, and seven rings with their names and values beside them
- **B «El objetivo»:** «The target»: the target as a big round loudness dial (integrated needle, target mark, the over in red) between Gain and Ceiling, a slim history strip and the settings under it
- **Why A:** A shows the limiter's work where it happens — at the ceiling — and the delivery at a glance; B gives a lot of room to one number and leaves the history a strip

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 4 | 8.0 | First board: the ceiling as the horizon, the output under it and the cut over it, the delivery ruler, Gain and Ceiling as the heroes |
| 2 | 4 5 4 5 5 | 9.2 | The hits with their real decay: what is cut has body over the line; the dB scale zoomed to +8 … −16, where the limiter works; The table under the ruler clear of Reset / Pause / On play; M and S named by their pointers; The seven small rings grown (28.8 → 36.8 px of disc); the meter's scale inside its glass; Spanish measured: the platform's rule in two lines, wider menus |
| 3 | 5 5 5 5 5 | 10.0 | Self-review — the 10 withdrawn for the silhouette and the heroes' place: the red ceiling line runs out of the glass into the Ceiling ring, Gain under it driving the song into it; the deck full width, its output in two rows, the seven rings in one; Units in the hero wells (dBTP, dB); Every control and reading of today's face is on A: Live / Song, Follow, Whole song, Forget, each bar's cut, the target and platform, Reset / Pause / On play, integrated / short-term / momentary (now and highest), range, true peak, the song and the selection, style, true peak, DC filter, delta, hear, dither, shaping, trigger and the nine settings; measure2 in Slate, Paper and Night: covered none; smallest text 11 px; Ceiling 68.8, Gain 52.8, the seven rings 36.8 px; densest window 26 items at (680,318), the ruler and its table, against a median of 14 — earned |
| 4 | 5 5 4 5 4 | 9.2 | Review (the coordinator, 2026-12-21) — row 3's 10 withdrawn: the loudness table's last row touched the panel's edge; Gain 52.8 px beside Ceiling's 68.8, though it is the control a limiter is played with; the seven small rings at the floor (36.8 px); the style's two lines squeezed between the pills and the knob names |
| 5 | 5 5 5 5 5 | 10.0 | Gain and Ceiling two equal heroes on the signal path (76 px each, their ranges printed): Gain at the glass's left where the song enters, Ceiling at its right where the red line lands; the DC filter under Gain and true peak under Ceiling, where each acts; The table: its heading and four rows 15 px apart, the last 12 px clear of the panel's foot; The seven rings 42.8 px, each with its name and value at its right; The style's words in one line, 13 px under the pills and 23 px over the rings (the full words in its tooltip); My own: chosen pills are the bank's tone tinted, with a lit edge and full-ink word — six solid salmon plates had outshone the red line; measure2 in Slate, Paper and Night: covered none; smallest text 11 px; densest window 25 items at (740,238), the meters' foot, the ruler's end and the table, against a median of 12.5 — earned |
| 6 | 5 5 4 4 5 | 9.2 | Review (the coordinator, 2026-12-21) against today's 200 % shot, mark by mark — row 5's 10 withdrawn: the loudness over time and its target line, the clipper's marks and the selection's shade were lost; Follow and On play drawn on (today off); Shaping not reading as disabled; the defaults' notches missing |
| 7 | 5 5 5 5 5 | 10.0 | The glass in two regions, one scale each: dB above, a loudness lane below on LUFS (short-term along the song, the target dotted at −14), a rule between them; The clipper drawn from its law (25 %: its threshold 4.5 dB over the ceiling, straight to 70 % of it, then a tanh knee): amber at each peak's top, the hatched cut under it is what is left to the limiter; the bars' cuts recomputed after it; The selection, bars 5–8, shaded through both regions between two edges; The meters as today's: two reductions and two outputs with their held marks and the held numbers; Follow and On play off; Shaping disabled (no well, a dashed edge, faded word and chevron) while Dither is off; Every ring's arc from its default and the kit's notch where the default is not an end (Ceiling, Lookahead, Attack, Release, Link transients); every turn from the range in cantus-core; measure2 in Slate, Paper and Night: covered none; smallest text 11 px; Gain and Ceiling 76, the seven rings 40.8 px; densest window 27 items at (740,238), the meters' foot, the ruler's end and the table, against a median of 13 — earned |

What is left:

- nothing on the board I would change; still different from today, on purpose: Gain's bar on the glass is the Gain hero, the target's knob is its mark on the ruler and its well, the M / S / I bars are the ruler's pointers and the table, the five largest reductions' boxes are a figure for every bar (a click still moves the playhead), the reduction's own lane is the cut drawn over the ceiling
- for the code: every trace from the telemetry (the board's song is made up, its reduction one pole of the release; today's demo prints −5.7 dB, the board its own −4.9), Night's bloom as the kit's glow rings
- new strings: «cut», «clipped», «loudness», «Highest», «The song», the style's one-line words

### Spatium

- **Fault today:** a good octave table, but ten equal generic cards; the decay curve shares one glass and two scales with the post EQ, and the tail sits in another glass with another axis
- **A «Bóveda»:** «The vault»: the decay by frequency the hero — lows to highs across, time rising from the strike at the floor; the late field fills it in six fading slices of 10 dB, so the roof (−60 dB) is the decay curve itself, its bands 1 and 2 as handles with their numbers on badges, the room without the bands dashed, the measured octaves as rings; the pre-delay a hatched floor, the early reflections a cyan sill, both named and dragged at the right edge; under it on the same axis the octave table and the post EQ's own lane; Space and Decay the two 76 px heroes at the left (the room's own decay a cyan mark on Decay's scale), Pre-delay under them; one deck — Decay band, Early reflections under its taps, Character under early against late, Ducking, Output
- **B «Planta»:** «Floor plan»: the room from above — source, listener, the four first reflections by the image-source method, the sound going out in rings — over the octave table, the knobs in two side columns
- **Why A:** A shows at once what Spatium does best (how long each frequency lasts) and puts pre-delay, early reflections, decay and measurement in one picture; B says «room» but not the decay by frequency, and hardly moves when the bands do

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 5 4 | 8.8 | First board: the vault over the octave table and the post EQ on one frequency axis; Space and Decay the heroes; one deck of fifteen knobs. The curves are the model's own law (cantus_dsp::spatium_model ported: room interpolation, brightness, bands), checked against today's table: 4.46 4.14 3.14 2.54 2.20 1.37 1.23 1.18 s, equal within 0.01 |
| 2 | 5 5 4 5 5 | 9.6 | handles are now a dot on the curve and a numbered badge on a stem clear of it: covered none; the early and pre-delay handles split into a half diamond above and one below their line, each named in the margin; the legend in the clear corner over the highs, four rows; the deck 12 px taller, its knobs 37 → 40 px; the heroes' words clear of their scales |
| 3 | 5 5 5 5 5 | 10.0 | the chosen band's badge (2) repeated on its deck card; Spanish measured with the real fonts (spanish()): «Estante grave» needed 102 px of a 94 px menu → 106; «Concierto» filled its well → 88 px; every other word fits; measure2 in Slate, Paper, Night: covered none, smallest text 11 px, knobs 40, 48 and 76 px; contrast pairs: none below |
| 4 | 5 5 4 5 5 | 9.6 | Review (mine) — the 10 withdrawn |
| 5 | 5 5 5 5 5 | 10.0 | two headings on that card, Early reflections (Level, Size, cyan) and Character (Distance, Character, Brightness), a rule between; the taps' glass spans both because both shape it (Distance its level, Character its spacing) and prints what is heard, −4.4 dB over 60 ms; Sync level with the pre-delay knob; the room's own decay named in full; inventory against today's face: Style ×4, Freeze, the room's decay, Space, Decay, Pre-delay and its sync, Distance, Character, Brightness, Width, Mix, L / R / Corr, Curve, EQ, Auto gain and its gain, both curves and their handles, the octave table's three rows, the measured decay, the band's shape, readout, Remove and three knobs, Early level and size and what is heard, the key, the reduction and four ducking knobs — all on A; measure2 in Slate, Paper, Night re-run: covered none; smallest text 11 px; densest 200 × 200 the corner of the EQ lane, the ducking card and the output (30 against a median of 11) |
| 6 | 5 5 5 4 4 | 9.2 | Review (the coordinator, 2026-12-21) — the 10 withdrawn |
| 7 | 5 5 5 5 5 | 10.0 | the taps' glass kept inside Early reflections (156 px); Character has its own: the early level as heard (−4.4 dB) against the late field's (−1.6 dB), which is what Distance moves (er_level_db, late_level_db); one number for the early window: 58.1 ms, what today's face prints under What is heard (er_end_ms × size), in the taps, on Size and at the vault's edge; Paper's knobs are the kit's own: a near-white body, the indigo dot (cyan on the early pair), a slate rim that holds the visible size (40, 48 and 76 px) and 3:1 on the plate; found on the way: every arc now starts at the parameter's default, as the app's do (Space 0.50, Decay 1.6 s, Distance 35 %, Mix 25 %…) — Decay's no longer runs from its foot; the words taken from the locales where they exist (Reflexiones tempranas, EQ posterior, tempranas, medido, sala: {s}, Al tempo, AUTO): the card 24 px wider and the vault's margin 16 px, so that they fit whole; measure2 in Slate, Paper, Night: covered none; smallest text 11 px; 17 knobs at 40, 48 and 76 px; densest 200 × 200 30 against a median of 11; contrast pairs: none below |
| 8 | 5 5 5 5 5 | 10.0 | accepted by the coordinator (2026-12-21); then compared mark by mark with today's 200 % shot, two marks had gone and are back: what the engine's filters reach, dotted (they stop at 1.26 s where band 2 asks for 1.08 — the one place it says something the table does not), named in the legend; and the kit's small mark at every knob's default; measure2 in Slate, Paper, Night: covered none; smallest text 11 px; 17 knobs at 40, 48 and 76 px; densest 200 × 200 30 against a median of 11.5; contrast pairs: none below |

What is left:

- nothing on the board I would change; for the code: dragging the roof between handles moves Decay, the time axis steps to 10 or 30 s for long halls, clicking the EQ lane chooses an EQ band and the Decay band card becomes that band's (as today's tab does), Plate and Spring hide the cyan sill (their early reflections are 40 dB down)
- new strings for the code: Decay by frequency / Caída por frecuencia; Decay band / Banda de caída (today's has the number in it, here the badge says it); 60 dB down / 60 dB menos; without the bands / sin las bandas; each slice, 10 dB / cada franja, 10 dB; Time / Tiempo; late / tardía
- PREGUNTA: today's Tail glass (the envelope over time and its Spectrum view) and the Decay curve / Post EQ tabs give way to the vault, which draws the tail by frequency and time with both curves always in sight. Recommended: yes; the measured decay stays as the rings, the table row and 3.19 s.

### Latitudo

- **Fault today:** a good scope and a good curve over six cards of twenty-two small, equal knobs; the width by frequency looks like an EQ, not like an image that opens
- **A «El río»:** «The river»: the stereo image by frequency the hero, a river from above — lows to highs across, the left speaker one bank and the right the other (100 %, dashed), as wide as the image at each frequency: shut to a line under the mono crossover, narrow in the lows, past the speakers in the highs (orange: more side than the source had); streamlines where a sound panned 25, 50 and 75 % lands; the bands' levels, the two crossovers and the mono line its handles; at its mouth, on the same centre line, the vectorscope; under it on the same axis the correlation by band and the mid and side tone; Width the one 88 px hero, the rest one deck of two rows with the bands in the river's order, Output and Haas under the scope
- **B «Goniómetro»:** «Goniometer»: the vectorscope the hero in the middle of the rack, the dials either side, a slim strip of width by frequency under it
- **Why A:** A shows what Latitudo does that others do not (how wide each register is, where it shuts, where it passes the speakers) with the handles on it; B only measures — a scope names no frequency and takes no drag

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 4 4 | 8.4 | First board: the river and the scope on one centre line; the widths from the unit's own law (cantus_dsp::latitudo_view ported: the Linkwitz–Riley bands and the mono high-pass): 42 % at 120 Hz, 115 % at 1 kHz, 155 % at 15 kHz, today's curve |
| 2 | 5 5 5 5 4 | 9.6 | the scope at one scale both ways, its numbers on the lower diagonal, clear of the points; a legend on the river's heading row: orange, past the speakers; the streamlines, 25, 50, 75 %; the deck: Width at 88 px with 0 / 100 / 200 printed, twenty 40 px dials in two rows, the bands as Low, Cross, Mid, Cross, High — the river's order; Level 44 px and Haas under the scope; measure2 in Slate, Paper, Night: covered none, smallest text 11 px, knobs 40, 44 and 88 px |
| 3 | 5 5 5 5 5 | 10.0 | the Listen rocker 128 → 135 px; every other Spanish word fits (spanish()); Paper's brushing at less than half its strength; contrast pairs in the three themes: none below |
| 4 | 5 5 5 4 5 | 9.6 | Review (mine) — the 10 withdrawn |
| 5 | 5 5 5 5 5 | 10.0 | Width's caption «× every band»: 70 × 1.15 = 80, 135 × 1.15 = 155; the legend joins the two meanings, which are one: «past the speakers: more side» (over 100 % the side is louder than in the source); the side's level (−9.0 dB) had gone from the scope: back in its corner; «80 %» had the speaker line through it: it hangs under its bar, over clear ground; Paper's brushing down again (0.13 → 0.07); inventory against today's face: the scope with corr, side and balance; the width curve with its three levels, two crossovers and mono line; the correlation by band; the tone lane with four handles and 6 / 12 dB/oct; Width, Mid, Side, Rotation, Balance; Low, Mid, High and the two crossovers; Output, Stereo / Mid / Side, L ↔ R, Ø L, Ø R; both tones' four dials; Mono below and its slope; Haas's delay, amount, mode and its hint — all on A; measure2 re-run in Slate, Paper, Night: covered none; smallest text 11 px; densest 200 × 200 the Output card (39 against a median of 9.5): nine keys of two real switches and the polarity, and Haas's heading — no key under 41 × 23 px |
| 6 | 5 5 5 4 5 | 9.6 | Review (the coordinator, 2026-12-21) — the 10 withdrawn |
| 7 | 5 5 5 5 5 | 10.0 | the demo signal was right, my window was not: read with the meters' own 300 ms memory (METER_MS) it gives +0.777 and −9.02 dB, today's +0.78 and −9.0; the cloud is now drawn from that same memory, and its own correlation is 0.783, its side −9.1 dB; Paper's dials are the kit's own: a white body with a dark index line, a grey-green rim that holds the visible size (40, 44 and 88 px) and 3:1 on the plate; the words taken from the locales where they exist (Tone / Tono, Mono slope / Pendiente mono, Listen / Escuchar, Below / Por debajo); the only short forms left are today's CORR and BAL; the low shelves' corners start their arcs at 150 Hz, the parameter's default; measure2 in Slate, Paper, Night: covered none; smallest text 11 px; 22 knobs at 40, 44 and 88 px; densest 200 × 200 39 against a median of 9.5 (the Output card's keys); contrast pairs: none below |
| 8 | 5 5 5 5 4 | 9.6 | Review (the coordinator, 2026-12-21), mark by mark against today's 200 % shot — the 10 withdrawn |
| 9 | 5 5 5 5 5 | 10.0 | M and S back, 12 px on 16 px discs, on short stems: the mid's above the curves, the side's below, so at 7.5 and 8 kHz both read whole; the triangle is the lowest correlation of the last three seconds, the thin line the input's own (stereo_scope.rs, both on Corr; the line on Bal too): back with today's positions (0.59, 0.60), and named under the bars, which today leaves to the hint; Haas off: Amount dimmed whole — name, scale, body, index line, value — its words still 4.8:1 or more on the plate in the three themes; found in the same comparison and brought back: the scope's polar outline (where the energy points), its zoom that follows the level and its −12 ring, the newest points brightest, L and R in the balance bar and the bars' quarter lines, 12 dB/oct in full, the mark at each dial's default; the scope's glass 16 px taller for the two names; Output and Haas closed up under it; measure2 in Slate, Paper, Night: covered none; smallest text 11 px; 22 knobs at 40, 44 and 88 px; densest 200 × 200 39 against a median of 10.5 (the Output card's keys); contrast pairs: none below |

What is left:

- nothing on the board I would change; for the code: the band bars drag up and down, the tabs sideways, the mono line dims the hatch when off
- new strings for the code: Width by frequency / Anchura por frecuencia; past the speakers: more side / fuera de los altavoces: más lateral; panned 25, 50, 75 % / paneo 25, 50, 75 %; mono below {hz} / mono bajo {hz}; Cross / Cruce; Low at / Graves en; High at / Agudos en; Low / Graves and High / Agudos in sentence case (today's short forms are GRAVE and AGUDO); Level / Nivel; Delay / Retardo and Amount / Cantidad under Haas; × every band / × cada banda

### Calor

- **Fault today:** the filter and the cards are sound, but six generic cards of equal knobs: neither Cutoff nor Resonance leads, nothing says the path the sound takes, and the envelope is not drawn
- **A «Cadena»:** «Chain»: one brushed panel with no cards, printed as a 70s polysynth's: an orange path runs from VOICE CARDS through FILTER and AMP, turns back under the envelope and ends in CHORUS and OUTPUT; three scopes on it — the sixteen voice cards (lamp, key, their three oscillators' tuning), the filter's response from the DSP's law (the cutoff its handle, the newest voice's cutoff a ring, the bass it loses measured), the amplifier's envelope — and under each its own controls; Cutoff and Resonance the heroes
- **B «Latiguillos»:** «Patch cords»: five modules joined by orange cords, each with its knobs; the filter's curve small
- **Why A:** A says the path in one printed line and keeps the filter large; B's cords cannot be moved (the order is fixed), so they promise what the synth does not do, and its curve is small

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 3 | 7.6 | First board: one panel, three scopes over their controls, Cutoff and Resonance at 76 px |
| 2 | 5 5 4 5 4 | 9.2 | the path printed in orange, 2 px, turning down the right edge into Chorus and Output — the silhouette; the grain fine and faint; the curve stops at the floor; contrast: the panel darker, the legend lighter (Slate 4.1 → over 4.5:1), the knob rims 3:1, Paper's legend and source hues darker |
| 3 | 5 5 5 5 5 | 10.0 | every knob at its real turn and default (inst/analog.rs ranges): an arc only where the value has left its default, as the kit; the modulation ring on the cutoff kept (the Brightness macro's); small knobs 36 → 38–40 px; the inline Mix and Gain without ticks, clear of their rockers; the bars named under their scope; the whole board drawn in Spanish (calor-A-es), nothing collides; measured in Slate, Paper and Night: covered none; smallest text 11 px; knobs 76 heroes, the rest 38–40; densest 200 × 200: 40 items at (760,358), Chorus and Output with their two rocker rows and four envelope wells, against a median of 16 — all today's controls, earned |
| 4 | 5 5 5 5 5 | 10.0 | Own review, trying to withdraw the 10: inventory against analog.rs play() — model, cutoff, resonance, env, drive, bass comp, key, slope, circuit, condition with its word and seed, re-roll, calibrate, the four amp times, glide, unison, detune, chorus and mix, quality with its CPU line, gain, the macro, sixteen sources, the keyboard: all on A; pictures against the law: the passband at −3.8 dB is bass_loss_db(62 %, 50 %); the peak and the 24 dB slope are va_response's ladder |
| 5 | 5 5 5 5 5 | 10.0 | From the 200 % crops: the curve ends exactly where it crosses the floor (it had a hook); the readout's last line lifted off the 0 dB line; re-measured in three themes, the numbers of pass 3 |
| 6 | 5 5 5 5 4 | 9.6 | Review (the coordinator, 2026-12-21) — pass 5's 10 withdrawn: Chorus and Output squeezed into the lower right corner while the panel stood empty under both heroes; Mix and Gain named at the side; the Macros and Modulation menus drawn as dashes |
| 7 | 5 5 5 5 5 | 10.0 | The deck on two rows across the panel: Condition, the heroes and the envelope; under them the voice, the filter's four knobs, the chorus and the output, one pitch per section; the heroes flank Slope and Circuit, so nothing stands empty; the amplifier's column 260 → 316 px; Chorus and Output side by side, about 150 px each: Mix and Gain with their name above and their value in a well; the printed path comes back under the envelope and enters them in the sound's order; the menus as three round dots; every small knob 40 px; the screws clear of the wells; measured in Slate, Paper and Night: covered none; smallest text 11 px; knobs 76 heroes, the rest 40; densest 200 × 200: 40 items at (720,358), the envelope's wells over Chorus and Output, against a median of 16, today's controls; Spanish re-drawn, nothing collides |
| 8 | 5 5 5 5 5 | 10.0 | Accepted by the coordinator, then compared with today's 200 % shot mark by mark; brought back: the scope's own dark teal glass and its ticked axis (the board had browned it), the input's two channels and clip lamp, the default's notch on every knob, «Quality» over its rockers, «Seed #1», +0.0 dB as today prints; measured again in Slate, Paper and Night: covered none; smallest text 11 px; knobs 76 heroes, the rest 40; densest 200 × 200: 41 items at (720,358) against a median of 16; Spanish re-drawn |

What is left:

- nothing more known on the board; for the code: with SVF the Slope rockers become the morph's middle, with Sallen-Key they go (as today); the bars come from the engine's card trims (the board's are seeded stand-ins); new short Spanish strings (Pend., Sost., Liber., Portam., Desafin., Gan., the quality words); «bars: …» and «the newest voice now» new in both languages; Night's bloom with the kit's glow rings

### Gravis

- **Fault today:** the window's best idea — the string from above, to scale — gets a third of it as a wire diagram; the partials sit in a separate bar chart that does not say what silences them; four cards of eleven equal knobs
- **A «El bajo»:** «The bass»: the whole instrument from above across the window, its length to scale — body, bridge, both pickups, the pluck, the frets and the nut — with the sounding string lit from the bridge to the finger in the shape the pluck gives it; the pluck (red) and the pickups (blue) are handles. Under it what the pickups hear: the 24 partials computed, the pluck's and each pickup's notches marked, over Bridge level, Neck level and Tone (a hero); right, the amplifier's plate: Strings, Playing, Length (the note's decay and Sustain, the other hero), Output, every choice of four a column of pilot lamps. The engine switch re-lays the glass and the plate for 808 (the hit as it plays with the pitch falling onto the note, two handles; Tone, Envelope, Pitch) and Synth (the filter as set and as it stands in the accent, with the wave's harmonics through it; Oscillators, Filter, Accent), both drawn as extra boards; the selectors, Output, Macros and the keyboard never move
- **B «Escalera»:** «Ladder»: the 24 partials as a ladder over the whole window, the controls in a column; the bass a thin line
- **Why A:** A shows at a glance where it is plucked, where each pickup listens and which partials that silences, on an instrument anyone recognises; B shows the partials larger but loses the bass, crowds eleven small knobs and has no hero

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 4 4 | 8.4 | First board: the instrument from above across the window (length 0.862 px a mm, width ×1.74), the sounding string cornered at the pluck, the 24 partials from gravis_string's law, the amplifier's plate on one grid, the engine as the first switch |
| 2 | 5 5 5 4 5 | 9.6 | the axis righted and the plot 42 → 66 px tall (its legend moved to the title's line); the pickguard dropped; title and facts to the free corner over the neck; a tight scale for the macro; the hero cells' labels raised 4 px; Paper's Tolex grain at 22 % |
| 3 | 5 5 5 5 5 | 10.0 | the hole became the note's decay to scale (T60: held 6.00 s, let go 150 ms), so all four groups start with one 98-px block; filled triangle = bridge, outlined = neck, on the bass, in the comb and by the two level knobs; the top tick names its unit (0 dB); the Macros and Modulation menus (•••), dropped by mistake, are back under their titles; Paper's source colours darkened to pass 3:1 (they were not in the pairs); own review: inventory against views/inst/bass.rs and bass_edit.rs complete (engine, mode, now playing, technique, hardness, mute, noises, type, brightness, tone, buzz, sustain, let go, drive type, drive, sub, glide, macro, ten sources, keyboard) plus the two pickup levels brought from Edit; B 4.0e-4 and +34 ct match today's readout; measure2: covered 0, smallest text 11, 14 knobs 36–52 px; every pair of ink and ground passes in three themes; Spanish measured to fit (comb title «LO QUE SE OYE») |
| 4 | 4 5 4 5 5 | 9.2 | the coordinator's review, 2026-12-21: both 10s withdrawn |
| 5 | 5 5 5 5 5 | 10.0 | 808 drawn (trap_long): the voice's own recurrence on today's square-root clock, the pitch law with its two handles, harmonics 2–8 re the fundamental, the envelope held and let go; every Play control of that engine; Synth drawn (acid): the diode ladder's response as set and 60 ms into an accented note (280 → 415 Hz), a saw's harmonics through it, the accent sweep's switch and charge, the wave and its unison voices; every Play control of that engine; Strings leaves the Mode switch when the engine is not String, as today; knobs 36 → 42 px, macros 40, heroes 52 → 56; labels of every size on one baseline; Glide at its real turn (0.54, was 0.45) |
| 6 | 5 4 4 4 5 | 8.8 | the coordinator's review against today's 200 % shots, 2026-12-21 |
| 7 | 5 5 5 5 5 | 10.0 | 808: the drop drawn alone in red with its handle on it; the knock's share apart, a light wedge over it, named in the legend (+4.8 st, gone in 8 ms); the time handle where the drop lands, at 40 ms, as the words say (today's stands at the −20 dB knee, 13 ms, labelled 40 ms); macro knobs without the track and with a 2.8 px scale inside a 51 px band; Material::Tolex back: a pebbled vinyl lit from the upper left, measured against today's shots — plates σ 4.4 / 4.6 / 4.4 grey levels in Slate / Paper / Night (today 4.4 / 4.6 / 4.4), the case σ 13.2 / 13.4 / 11.7 (today 13.1 / 13.5 / 13.3); it only shades, contrast pairs unchanged; every knob as the kit paints it: the track, the value's arc from the default in the pilot's blue, the default's notch where it is not an end (Hardness 50 %, Brightness 45 %, Sustain 6 s, …), on the three engines; the facts line has «B 4.0e-4» again, the board its frets 17, 19 and 21; compared once more with today: what still differs is listed in the coordinator's reply |

What is left:

- nothing I know to change: three engines measured in Slate, Paper and Night

### Modulus

- **Fault today:** the graph, the spectrum and the morph pad sit in three separate cards: small operators in a sea of green, a spectrum that does not say which operator makes what, a tiny morph pad
- **A «Algoritmo»:** «Algorithm»: one tall liquid-crystal screen that is the patch — the operators as big rings (letter and ratio inside) wired in the algorithm, each wire's index on it, the carriers' levels into OUT, the spare ones on a shelf — and under them on the same glass the partials those wires make (solid from A, hollow from C, by Bessel's law); beside it Easy first and widest, Brightness and Harmonic the heroes, then the morph square with its X and Y and the voice on one grid; Grid puts the matrix in the graph's place
- **B «Tabla DX»:** «DX table»: the operators as a table on the LCD (ratio, into, index, level, envelope), the spectrum a strip, Easy and Morph beside it
- **Why A:** A shows at a glance who modulates whom and what is heard for it; B is exact but must be read, repeats the Edit view and leaves out the voice and the square

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 5 4 4 5 3 | 8.4 | First board: the graph over its partials on one screen, the morph square, Easy and the voice |
| 2 | 5 5 4 5 4 | 9.2 | the right side re-spaced; the section's name is the first cell of the Modulation grid, so its fifteen sources close two rows of eight; OUT light on a dark bar; LCD inks darkened and the night screen lifted (ratio on a carrier 3.4 → over 4.5:1) |
| 3 | 5 5 5 5 5 | 10.0 | the corner keys stand outside the pad's travel: the puck covers none; small knobs 40 px; Gain at its real turn (−48…12 dB); Grid drawn (modulus-A-grid): the matrix in the graph's place, from ↓ to →, the same four numbers; the whole board drawn in Spanish with the locale's short forms (modulus-A-es); measured in Slate, Paper and Night: covered none; smallest text 11 px; knobs Brightness and Harmonic 54, Morph X/Y 52, the rest 40; densest 200 × 200: 37 items at (800,378), Easy and the voice, against a median of 11 — all today's controls, earned |
| 4 | 5 5 5 5 5 | 10.0 | Own review, trying to withdraw the 10: inventory against fm.rs play() — algorithm menu and its steps, DX7, Graph/Grid, the graph with its spares, the spectrum with Carson's edge, the voice rate and the guard, the pad and X/Y, seven Easy macros and Bake, Poly/Mono/Legato, glide, transpose, tune, gain, two macros, fifteen sources, the keyboard: all on A; the partials against the law: A at 262 Hz with J0(1.40) = −4.9 dB and pairs round 3.66 kHz, C's harmonics from J_n(2.20), 4 dB lower |
| 5 | 5 5 5 5 5 | 10.0 | From the 200 % crops: MORPH X and Y lifted 6 px off their rings; re-measured in three themes, the numbers of pass 3 |
| 6 | 4 5 4 5 5 | 9.2 | Review (the coordinator, 2026-12-21) — pass 5's 10 withdrawn: Morph took 260 px with empty space round its knobs while the seven Easy knobs were crammed; the heroes (54 px) did not lead Morph X/Y (52); B's double ring unexplained; the voice's names at the side, Easy's above; the menus drawn as dashes; on B the voice-rate line over the frequency axis |
| 7 | 5 5 5 5 5 | 10.0 | Easy leads the right side: Brightness and Harmonic 54 → 70 px, Detune beside them, the envelope's four on a 112 px pitch; Morph X/Y, Glide, Transpose, Tune and Gain at 40 px on one grid of two rows, every name above; the square 216 → 200 px beside its X and Y; B's double ring named on the glass: «selected» (the operator whose pages Edit shows); round dots; Modulation's menu is the grid's sixteenth place, which closes its two rows; B: the spectrum strip taller, its words clear of the axis; measured in Slate, Paper and Night: covered none; smallest text 11 px; knobs 70 heroes, the rest 40; densest 200 × 200: 36 items at (800,378), the voice and the morph knobs, against a median of 13; the Grid and Spanish boards re-drawn, nothing collides |
| 8 | 5 5 5 4 5 | 9.6 | Review (the coordinator, 2026-12-21), mark by mark against today's 200 % shot — pass 7's 10 withdrawn: no loudness arc on the operators, no frame on the two indices, Bake drawn live with nothing to bake, «Auto» lost from the line under the spectrum, Modulation's menu posing as a sixteenth source |
| 9 | 5 5 5 5 5 | 10.0 | Each operator's blue arc, as fm_graph.rs draws it: how loud it is in the newest voice, clockwise from the top (A 82, B 35, C 74, D 50 %), keyed «loudness now»; the two indices framed in the modulation's violet, as today where a source reaches a number, and the source named beside it (by Tine, by Bark: the preset's macros); Grid the same, its sources named under it; Bake disabled while the seven are at 0: flat, no bar, its word dim at 4.5:1; the line reads «Voice rate ×2 · Auto · Show · nothing folds back»; Modulation's menu under its heading, the sources 8 + 7, the real count; found besides: the carriers' levels are numbers to drag, so they are boxes on their wires again; Nyquist's word and line; the default's notch on every knob; +0 st, +0 ct, 0.0 ms as today prints; measured in Slate, Paper and Night: covered none; smallest text 11 px; knobs 70 heroes, the rest 40; densest 200 × 200: 35 items at (800,378) against a median of 12; blue and violet marks over 3:1 and their words over 4.5:1 on the LCD's dark end; Grid and Spanish re-drawn, nothing collides |

What is left:

- nothing more known on the board; for the code: the bars are drawn at the strike (full indices) — today's analysis of the sounding patch can feed them, told apart by carrier only while the stacks share no modulator; the default's notch and the loudness arc are the kit's and the graph's own; new strings: «C4 at the strike», «A from B», «index», «by …», «selected», «spare», «loudness now»

### Unda

- **Fault today:** the 3-D table is the window's best thing but only a backdrop: the frame that sounds is lost among the rest, the warps are not seen, oscillators 2 and 3 hide behind a digit, fifteen knobs share three equal cards
- **A «Sacar el cuadro»:** «Pull the frame out»: cyan is what you set, magenta what sounds now. A column with the three oscillators as tabs (switch, table, their cycle drawn small), Position as one big ring with its frame inside, then Warp 1, Warp 2, Detune, Level; the tab opens onto the glass — the 25 frames in perspective and, pulled to the front, the cycle that sounds after its warps (dashed: before) — over one strip of filter and amp envelope. What moves a control is named beside it by its own chip from the Modulation row, with one arc in that colour. With Partes the glass shows each partial where it sounds and the harmonic it left (Tilt, Odd / even, Stretch, Level); with Grana, the cloud of grains over time (Density, Length, Spray, Level); nothing else moves
- **B «Tira de cuadros»:** «Frame strip»: one flat cycle over the window, the 25 frames as thumbnails under it, fifteen equal rings in a row
- **Why A:** A shows the whole table, where you are in it and the exact wave that leaves it, with all three oscillators in sight; B draws one cycle larger but loses the landscape, the hero and the other oscillators

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 4 5 | 8.8 | First board: the left column (oscillator tabs, Position, four rings) opening onto the glass; 25 frames computed from unda_factory::vocal, the sounding one pulled to the front; filter from magnitude_db, envelope from the DSP's curve |
| 2 | 5 5 5 4 5 | 9.6 | Position 10 px down; Cutoff's arc from the bottom; waves 33 → 40 px tall, every point drawn; the farthest frame 2.6 → over 3:1; the macros' reach in its own pale colour (it shared the LFOs' purple); the count of routes back on its source instead of a dot; a board with Bend + at 45 % to show the cycle bend against its dashed original |
| 3 | 5 5 5 5 5 | 10.0 | chips 20.4 px; the tab's drawing 44 px and the filter's menu 176 px, so the Spanish fits (Deform. 1, Desaf. in the locale's short forms); the Macros and Modulation menus (•••), dropped by mistake, are back under their titles; own review: inventory against views/inst/wavetable*.rs complete (3 oscillators, table menu, 3D / 2D, position, two warps, detune, level, the filter's switch, type and five knobs, the envelope's five, two macros, 24 sources, keyboard); measure2: covered 0, smallest text 11, 17 knobs 37–117 px; every pair of ink and ground passes in three themes |
| 4 | 5 5 4 5 5 | 9.6 | the coordinator's review, 2026-12-21: the 10 withdrawn |
| 5 | 5 5 5 5 5 | 10.0 | each modulated ring keeps one outer arc, in its source's colour, with that source's own chip beside it and its depth: LFO1 ±25 % under Position, ENV2 +15 % by Cutoff; a macro's reach is drawn only while the macro is off zero or under the pointer (both stand at 0 % here), so no unexplained arc is left; rings 37 → 41 px, macros too; Partes drawn (stretched_bells): 24 partials at k^1.035 against the whole harmonics, and four periods that do not repeat; Grana drawn (grain_cloud): the engine's own scheduler — hash, jitter, spray — over three seconds, and what the grains add up to; the filter's hertz on their own line (a low cutoff ran through «10k»); a filter switched off drawn grey; every ring at its parameter's real turn (Cutoff 0.743, Attack 0.669, Release 0.727, Level 0.889) |
| 6 | 5 5 4 5 5 | 9.6 | the coordinator's review against today's 200 % shots, 2026-12-21 |
| 7 | 5 5 5 5 5 | 10.0 | every ring's arc from its default, the default's notch where it is not an end, on all three engines (Detune 20 ct, Cutoff 2 kHz, Resonance 10 %, Attack 2 ms, Decay 600 ms, Sustain 100 %, Release 120 ms, Density 30 Hz, Length 80 ms, Spray 20 ms); the envelope names its corners A, D·S and R again; the mark at its left edge is today's: the newest voice's envelope level now (tel::ENV), in magenta, with its value, in a lane of its own — it replaces the dot I had put on the curve, which guessed at a time the telemetry does not give; compared once more with today: what still differs is listed in the coordinator's reply |

What is left:

- PREGUNTA: today Play always shows the table, whatever the engine; the Partes and Grana pictures live in Edit. I recommend Play shows the engine's own picture — the partials where they sound, the grains over time — with the 3D / 2D switch becoming «Partials | Table» or «Grains | Table» to get the table back. Approve that, or keep the table in Play?
<!-- generated by doc5.py: end -->

## Contrast and Spanish

- `tools/design/r51faces5/contrast5.py` checks every unit's `pairs()` in the three themes and writes `docs/round51/faces5/contrast.md` (text 4.5:1, non-text 3:1; «decor» listed, not gated).
- Labels were looked up in Spanish (`crates/cantus-ui/locales`) and measured at the board's size with the real fonts.

## Reproduce

Run these from `tools/design/r51faces5`:

```
shoot_skins <shots> --drawn sibilus terminus spatium latitudo calor gravis modulus unda
shoot_skins <shots> --drawn --night sibilus terminus spatium latitudo calor gravis modulus unda
set R51F5_SHOTS=<shots>  R51F5_WORK=<scratch>
python -I -c "import sys; sys.path.insert(0, '.'); import <unit>; <unit>.main()"   # boards and sheets, one unit
python -I common5.py <unit>     # measure2's checks, three themes
python -I contrast5.py          # contrast.md
python -I page5.py              # preguntas.html
python -I doc5.py               # the generated tables in this file
```

## Built

**The 5-point header offset, decided (shared, every batch):** the app frame's header is 33 points
and its footer 29, where the boards' shell drew 38 and 24 — the body between them is the same 578
points either way. A face is laid against that body (`Map::window`, `Map::window_of`,
`Map::instrument`), so it keeps every distance to the body's edges that its board has, and reads
5 points higher than the board only against the window's top. Moving the content down by 5 would
push its last row into the footer's strip, so the layout stays body-relative and the shell is not
changed; the sheets' first rows show the difference as it is.

| Face | Built in | /10 | Accepted |
|---|---|---:|---|
| Sibilus «The s window» | `deesser_window.rs`, `deesser_glass.rs` | 9.8 | the coordinator, 24/12, after the second pass |
| Terminus «The ceiling» | `limiter_ceiling.rs`, `limiter_glass.rs`, `limiter_delivery.rs` | 9.8 | the coordinator, 24/12 |
| Spatium «The vault» | `space_vault.rs`, `space_vault_glass.rs` | 9.8 | the coordinator, 24/12, after the second pass |
| Latitudo «The river» | `stereo_river.rs`, `stereo_river_glass.rs` | 9.8 | mine, 25/12, after the kit pass (was 9.7: readout weight, Listen shrink) |
| Calor «Voice cards» | `analog_chain.rs`, `analog_chain_glass.rs` | 9.8 | mine, 25/12, after the second pass (was 9.7) |
| Gravis «The bass from above» | `bass_amp.rs`, `bass_amp_glass.rs` | 9.8 | the coordinator, 24/12 |
| Modulus «The algorithm» | `fm_algo.rs`, `fm_algo_glass.rs` | 9.8 | mine, 25/12, after the second pass (was 9.6) |
| Unda «The frame» | `wavetable_front.rs`, `wavetable_front_strip.rs` | 9.8 | mine, 25/12, after the third pass (was 9.6) |

**Sibilus — the s window (built, A).** The band window draws the real "last s" spectrum against
the band. Its scale follows the signal: 54 dB tall, its top the peak plus 3 dB rounded up to a
12 dB step within −12…+12 dB, rising at once and falling only after 3 s below it, so a loud s keeps
its peak and its taken area inside the glass (`sibilus_face_e2e`
`a_loud_s_keeps_its_peak_inside_the_band_window`). The first build clipped every level above
−12 dB to the top edge. The demo voice gained a voiced body (150 Hz harmonics shaped by formants
at 500 Hz and 1.7 kHz) under its s bursts; that is demo data only, with no DSP change. The rocker
paddles take their word's width plus an equal share, so «Removed» keeps its neighbours' margin.
Left: the board's idealised gentle curve against the real voice; the Spanish LIBERACIÓN /
ANTICIPACIÓN pair is tight at 100 %.

**Terminus — the ceiling (built, A).** The song's history under the ceiling, with the cuts per
bar, loudness against its target, the delivery ruler, the verdict and the readings table. Every
value is real: the history, the integrated, short and momentary loudness, range, true peak and
the selection's bars. The ceiling, the target and the ruler drag; a cut moves the playhead.
Left: Dither and shaping read the classic «Off» / «Flat» where the board is lowercase; the rule
line says «Plays at −14 LUFS» without the platform's name; the cut spikes are as thin as the real
demo makes them.

**Spatium — the vault (built, A).** The vault replaces the Tail glass and the Decay curve /
Post EQ tabs. Decay by frequency is drawn as six fading 10 dB slices under the −60 dB roof, on a
√-time axis that steps to 10 or 30 s. It shows the curve without the bands (dashed), the engine's
achieved decay (dotted, from telemetry `ACHIEVED` or the local fit) and the measured decay as
rings. Under the same axis are the octave table (Curve / Engine / Measured) and the post-EQ lane.
Everything comes from the model's own law and the editor's existing capture, so nothing new was
needed from the engine. The glass is the editor: the roof for Decay, a handle for a band, the sill
for early size, the floor for pre-delay; double-click adds a band; a click on the lane chooses a
band and the card becomes its card. Plate and Spring hide the sill. Second pass: the knob names
keep the board's 7 pt gap, and the readouts keep a full mono space between number and unit.
Left: the Spanish margin says «refl.» (no room for «tempranas» with the time).

**The display checker's gap between words** (`tools/shots/check_displays.py`, Spatium's second
pass). Before, two words were flagged only when their boxes overlapped by 2 px each way, so words
that touched passed. Two new kinds are now measured ink to ink:
- *crowded*: neighbours on one line closer than 0.2 em, or a number and its unit closer than
  0.1 em and 1.5 px;
- *glued*: a digit and its unit inside one word closer than 0.06 em.

The thresholds were measured on 23 earlier faces (216 shots): the boards keep words at 0.28 em at
the least. *crowded* finds none on them. *glued* finds two real ones: Impetus's «+60%» / «−40%»
heroes, and Aequalis's «100%». It cannot see the kit's own 2 pt hair between a value and its
unit, which renders as close as a glued pair at small sizes: «120ms» on Aula, Delay, Impetus and
Exemplar, where their boards print «120 ms». That is one line in `kit::text` (`job()`, the
`2.0 * k` offset), left for the final pass.

**Latitudo, Calor, Gravis, Modulus, Unda (built, A).** Their builders' reports hold the detail;
the passes that took them to the bar:
- Latitudo: the width readouts and correlations in the board's 600 (SemiBold); Listen's keys give
  way (word width plus an equal share) instead of setting their words at 10.
- Calor: the AMP rule drawn once at its joints; the CPU line «2.2 % · 460 ns» with its box's
  margin; the decimal point in Spanish too (the board's); the heroes' labels clear of their ticks.
- Gravis: the string type's learn name kept as the table's key («Roundwound»); a macro typed «35»
  is 35 %.
- Modulus: the ticks clear of their labels (the «ticked» rule was made for it); the Spanish macro
  names Garra/Varilla; the macro panel's margin in every preset; the Grid view's key.
- Unda: fills through `Brush::between_soft`, the cycle closed, chips at 11 in columns with pages,
  the oscillators' names always at 12 (the drawing gives way); its densest cloud costs about what
  the table costs (16.9 ms against 14.5).

## The kit pass (25/12)

One commit each; the faces-b branch takes them by cherry-pick.
- `2ee171d1e` IBM Plex Mono SemiBold (IBM/plex at 73100777…, Version 2.005, sha256
  f04d7c48…, beside the notice), as its own weight: `Words::mono_semibold()` is the boards' 600,
  `mono_strong()` stays their 500, nothing outside the faces moves. The 600 spots then moved to
  it face by face (Calor, Gravis, Latitudo, Modulus, Unda, Comprimo, Porta, Saltus, Fractus,
  Tonus, Multiplex; Delay's and Fractus's other 600s are on unchosen options or are segment
  digits; Discrimen's already reached it through the kit).
- `1f08b7c35` a value's unit 3.5 pt after its number (`kit::text::UNIT_GAP`, was a 2-pt hair).
  The goldens moved only there (`70a7db94a`: «2.40 kHz», «−12.5 dB», the window's one «−16.0 dB»).
- `d55f0afb5` Impetus writes «+60 %».
- `cb073cca7` a cell with no unit of its own reads typed words through its readout: «35» in a
  macro is 35 % on every face, with or without `.unit("%")`.

The verification build: notices, clippy `-D warnings` (ui, dsp, engine, all targets), engine
null tests and rt_memory, i18n and every face's e2e green; the display checker over the 35 faces
at 100 % and 125 % (280 shots). 125 % had not been checked before: it found 44 «ticked» (labels
2–3 px over their knob's default tick) and real «crossed» words (Discrimen's caption on its
rule, Lamina's lead line through «desplazamiento» and «RUEDA» at its chip's edge, Porta's Paper
words at the moulding). Each is fixed in its face (`2d03c5f37` … `2bfaf3635`) and verified in the
next build. «crossed» no longer counts a paper's grain (`9cc169759`: 71 findings on Discrimen's
Paper and 3 on Speculum's were specks, not lines).
