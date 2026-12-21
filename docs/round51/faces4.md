# Round 51 — the units' faces, fourth batch: Comprimo, Multiplex, Comparatio, Fides, Fractus, Lamina, Pulsus, Rota

**Branch:** `r51/faces` (design only, no Rust).

**Status:** the owner approved this batch on 2026-12-21 («Si, dale»). Each unit has two directions, A and B, with A recommended. Each A was taken through passes, then through a review that tried to withdraw its 10, then through more passes. The page for him is `docs/round51/faces4/preguntas.html`.

**Approved, 2026-12-21:** the owner approved all eight A faces and both recommendations: Multiplex's curtains with the 2-s hold line replace the history lanes, and a Fractus lane's name opens its module in place of the four pages. His words: «Me gusta como se ve, apruebo todas tus recomendaciones; solo trabajemos en los que la puntuación aún no alcanza nuestro estándar o ya encontraste puntos a mejorar». All eight stand at 10, with nothing known left to change on the boards, so the next work is batch 5 (`docs/round51/faces5.md`). These faces go to code as drawn.

The bar is his: «buscamos un 10; aceptaríamos un 9 o 9.5 si y solo si no sabemos qué más cambiar».

## What was looked at

These are the eight lowest left in the first batch's audit (`tools/design/r51faces/audit.py`):

- Comparatio, Fides, Fractus, Lamina, Pulsus and Rota, each at 6.0/10;
- Comprimo and Multiplex, each at 6.4. These are the most-used mixing units.

Fides, Lamina and Pulsus are instruments; the other five are effects.

Today's faces were shot with `shoot_skins --drawn` (Slate and Paper, at 100 % and 200 %) and with `--drawn --night`. The shooter was the build of `r51/faces` at 13:40 that day, copied out of the target folder, so that running it never held a file the batch-2 coder's build needed.

| Unit | Window | Skin kept (ADR 0074 sheet) | Main fault today |
|---|---|---|---|
| Comprimo | 1260 × 780 | a 70s FET rack: black anodised, rack ears, screws, a backlit amber VU, history and transfer on cream chart paper, skirted knobs, bat toggles, badge | strong character but very dense: four displays and twenty-odd small knobs |
| Multiplex | 1040 × 640 | smoked violet glass, the bands violet and cyan on phosphor, value rings, engraved condensed capitals, rules | a rich display, but thirteen small knobs packed into the band editor |
| Comparatio | 1400 × 900 | walnut cheeks round a smoked console, VFD, skirted knobs, lamps, legend, screws; your mix rose, the reference blue | a lot of small text, tiny knobs in a bottom deck |
| Fides | 1040 × 680 | a luthier's bench: rosewood, copper strings and bars, teal for what rings, the instrument on plan paper, capped knobs, pills | paper and bars fine; generic cards of text segments and small knobs |
| Fractus | 1340 × 720 | the scope display (bezel, graticule, sheen), cap knobs, lamps, condensed caps with mono values, stripe; pink steps, green grains | a clear sequencer with tiny controls spread over four pages |
| Lamina | 1040 × 680 | a 70s keyboard's burgundy lacquer, rose and brass, skirted knobs, rockers, the tines and pickup behind glass | large displays with little in them |
| Pulsus | 1040 × 680 | dark carbon, lamp keys in 808 yellow with an orange second voice, the hit on a yellow VFD, soft knobs, screen-printed legend | the pads are fine; the rest is generic cards |
| Rota | 1260 × 700 | a walnut cabinet, phosphor, dial knobs, rockers, badge, screws; horn and drum in their colours | a fine cabinet, but much empty dark space and small knobs |

## The way it was done

This batch follows the third (`docs/round51/faces3.md`):

- `tools/design/r51faces4/common4.py` imports batch 2's `measure2.py` and sheet painters, and the first batch's `svgkit.py`, all read-only.
- Each board keeps the unit's real shell: the header and footer from its 200 % shot, halved. The instruments' header is their 28-px title row.
- The body is redrawn as SVG at the window's own size, with elements the kit can paint. It is rendered by Edge with the app's fonts.
- Each unit has A and B in Slate Lapis, and A also in Paper and Night. Displays stay dark in every theme, as they do in the app.
- Each unit has two sheets: `<unit>-sheet.jpg` (Slate: today | A | B, then Paper and Night beside today's) and `<unit>-200.jpg` (crops of 2× vector renders).
- Each keeps its own ADR 0074 skin and colours. None shares a silhouette with another unit or with an approved face (ADR 0190).
- Builders drew in four forks: Comprimo + Rota, Multiplex + Fractus, Comparatio + Pulsus, and Fides + Lamina. The review between passes, the calibration, this file and the page are mine.

## The passes, the measure and the review

Scores use the audit's five lenses: C composition, P personality, K controls, D display, and L legibility and space. Each lens runs 1–5, and the score /10 is the sum ÷ 2.5. The scale is calibrated against the approved faces (table below).

Every pass was measured with `tools/design/r51faces2/measure2.py` in Slate, Paper and Night (`python common4.py <unit>`). Each board must meet four conditions:

- no word or box lies over drawn data;
- every knob is at least 36 px *visible*;
- no text is under 11 px;
- the densest 200 × 200 window is judged earned, or not.

**The review (mine, 2026-12-21, after each fork's first "final" pass).** I looked at every A at 100 % and on 2× crops, and withdrew all eight 10s. Each review is recorded as its own row in the unit's table, followed by a fix pass:

- **Comprimo (9.2):**
  - the Threshold knob had two pointers at different angles;
  - the engine's five knobs sat under STYLE with no name of their own;
  - Make-up's well was off the Output row's baseline;
  - Ratio's «1» crowded its well.
- **Rota (9.6):** the ramps glass did not say which curve is which.
- **Multiplex (9.2):**
  - two y-scales shared one glass (dBFS at 12 dB per line, the curtains' gain at 6 dB per line), so a hold line read as −12 dBFS when it meant −6 dB;
  - ABOVE's Range sat under BELOW's heading.
- **Fractus (9.2):**
  - the lanes had lost today's scope glass, which is the skin's display;
  - the GRAINS heading started mid-row, leaving a hole under Density.
- **Comparatio (9.6):** the stereo lane had no scale. Its demo also had today's widths filed as correlations; it now uses today's numbers and meanings.
- **Pulsus (9.2):**
  - the silhouette was today's;
  - it had no hero control (eighteen equal knobs);
  - the pads read as cards, not 808 lamp keys;
  - an empty slot earned nothing.

  Its A was redrawn as «El golpe al centro»: the VFD in the middle, with Tune and Decay as 68-px heroes on the handles they move.
- **Fides (9.6):** the Body tiles left a hole. «None» became the section's on/off lamp, and the six bodies a 3 × 2 grid.
- **Lamina (9.6):**
  - the elevation left the glass's top left empty; it is now drawn 1.25× larger;
  - the seven Modulation chips now fit in one row.

**After the fixes, I re-measured all eight (measure2, Slate, Paper and Night).**

- Covered data: none on any board. Smallest text: 11 px. Contrast: 731 pairs, none below the bar.
- Every knob is ≥ 36 px visible. The heroes are Comprimo's Threshold (84), Multiplex's Threshold and Ratio (75), Pulsus's Tune and Decay (68), Fides's Contact and Decay (60/64) and Lamina's Drive and Depth (56). The smallest are the instruments' macros at 36.
- measure2 lists three round things under 36 px. None is a knob: Comparatio's «Your mix» jewel lamp (31 px), and Rota's from-above glass rings and the hubs of its two 160-px rev counters, which are readouts.
- The densest windows are each unit's own control or display:
  - Comprimo: the key section, 33 against a median of 9;
  - Comparatio: the mix tower's scale and readings, 48 against 8;
  - Fides: the keyboard and the Body tiles, 53 against 16;
  - Fractus: the step grid, 39 against 13.5.

  Every item in them is a control or a reading of today's face, so I judged them earned.

**The coordinator's look (2026-12-21), one more pass without changing a direction.**

- **Rota:** each distance ring is named on itself, up and to the right, with the ring parted round its word; before, the four words stood in a column at the top centre.
- **Comprimo:** the edited style is marked as the kit marks an edited preset (`kit/shell.rs`): the name in italic with a gold dot after it, in place of «Punch*».
- **Fides:** the board's Release 60.0 s and Gain −17.0 dB are the real Marimba preset's (`crates/cantus-ui/src/views/inst/fides_presets.rs`, `fides.preset.marimba`). The long release lets a struck bar ring out its own decay after the key is let go, and the gain levels the preset against the others. Kept as they are.

All eight A boards are at 10 (C P K D L = 5 5 5 5 5). Each list of what is left holds only build notes or a question for the owner. Two questions go to him: Multiplex's history lanes become the curtains plus a 2-s hold line, and Fractus's four pages become a lane's name opening its module. I recommend both as drawn.

<!-- generated by doc4.py: start -->

### Summary

| Unit | Today | Pick | Final | C P K D L | Passes |
|---|---:|---|---:|---|---:|
| Comprimo | 6.4 | A | **10.0** | 5 5 5 5 5 | 7 |
| Multiplex | 6.4 | A | **10.0** | 5 5 5 5 5 | 6 |
| Comparatio | 6.0 | A | **10.0** | 5 5 5 5 5 | 5 |
| Fides | 6.0 | A | **10.0** | 5 5 5 5 5 | 6 |
| Fractus | 6.0 | A | **10.0** | 5 5 5 5 5 | 6 |
| Lamina | 6.0 | A | **10.0** | 5 5 5 5 5 | 5 |
| Pulsus | 6.0 | A | **10.0** | 5 5 5 5 5 | 5 |
| Rota | 6.0 | A | **10.0** | 5 5 5 5 5 | 7 |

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

### Comprimo

- **Fault today:** strong character but very dense: twelve cards, some twenty equal small knobs, the history and the curve apart though they tell one story, the VU cornered in a small card
- **A «Papel y aguja»:** «Paper and needle»: three rack units — the chart recorder (one strip of paper where the history runs into the transfer on the same dB scale: the output at the history's edge meets the curve at its height, the threshold one dashed line across both; IN / GR / OUT bars on that scale; Hear on the head row); the FET face (Threshold the hero with Ratio, Knee, Range and oversampling; the backlit amber VU big; Time beside its own paper, the response to a burst); and Style with its engine, the Key with its EQ and the band's numbers, Output with the loudness — every control of today's face
- **B «Rack FET»:** «FET rack»: the classic face — the VU big between Input and Output, the ratio as a bank of keys, the styles under it, Attack and Release small; the paper folded to a strip
- **Why A:** A draws in one picture what today spreads over three cards and sets each knob beside what it moves, losing nothing; B is recognisable but hides the engine, the key and the output and reads compression from a needle only

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 4 3 | 8.0 | First board: the chart recorder (the history running into the transfer on one paper), the FET face (Threshold, the VU, Time beside its burst), Style and its engine, the Key with its EQ, Output |
| 2 | 5 5 4 5 4 | 9.2 | Hear moved to the head row beside the history's own keys; the IN / GR / OUT bars 40 px apart with their names over them and their values under them, on the paper's dB scale; the style's sentence dropped (it restated the engine's five knobs); the engine's state («Custom (from Punch)») and Back to Punch beside the style keys; a legend under the paper (output, input, reduction, threshold) instead of a caption; the bar numbers moved onto the paper's empty foot; the key EQ band row complete: ‹ 2 ›, shape, Freq, Gain, Q, On, Remove (✕); measure2: the band numbers 1 and 2 lay on the curve — now at the paper's top with a leader to their dots; knobs grown: engine 36 → 44 px, key 36 → 40, output 38 → 40 (Make-up 46), Knee and Range 38 → 42, Hold and Lookahead 38 → 42; the VU 6 px right so Range's scale clears the rule |
| 3 | 5 5 5 5 5 | 10.0 | Spanish measured with the real fonts against every slot (comprimo.spanish()): Liberación | Retención needed 80 px — Time's knobs 80 apart; «Masterización» needed 101 — the style keys 312 px wide; «Compases», «Liberación auto.», «Reiniciar Int» — their keys 98, 146, 122 px; every one of 44 labels now fits; the burst paper 212 px so Lookahead's word ends 13 px inside the plate; inventory checked against today's face (every control found, see What is left): the key EQ's ⋯ menu added in the paper's free corner; measure2 in Slate, Paper, Night: covered none; smallest text 11 px; knobs Threshold 84, Ratio 52, Attack and Release 52, Make-up 46, the rest 40–44; densest 200 × 200 the Key section (32 against a median of 10): what the detector hears, every control of today's Key and Key EQ — earned |
| 4 | 5 5 5 5 5 | 10.0 | Review (mine) — the 10 held only after Night got its own: the anodised face nearly black (#0c0d10 → #060708), the VU's backlight spilling amber on the face round its bezel, the chosen style's jewel glowing wider, the papers a warmer, dimmer cream (#d8caa8) as if lit by the VU; words checked: «measured» after the auto gain's +6.0 dB says why it is a reading, not a setting; «in →» names the curve's axis; nothing restates a knob; measure2 and the contrast pairs re-run in Slate, Paper and Night |
| 5 | 5 5 4 5 4 | 9.2 | Review (the coordinator, 2026-12-21) — the 10 withdrawn |
| 6 | 5 5 5 5 5 | 10.0 | one pointer on Threshold: the amber dot gone; the skirt's index carried in across the cap on the same ray (0.30 R → R), so the hero reads by size and its wider arc, not by a second mark; the engine its own group: a printed sub-heading «ENGINE · Custom (from Punch)» with its rule over the five knobs, Back to Punch at the rule's end; the style keys take the column's full width (312 → 468 px, rows 25 → 20 px) to make the room; Output's five wells on one baseline (y 630): Make-up's knob sits 6 px higher than the four smaller ones instead of its well sitting lower; Auto gain 4 px down to keep its gap; Ratio's well narrower (60 → 54 px) and 6 px lower; Oversampling 6 px down with it — the «1» now 12 px clear of the well; Spanish re-measured: «MOTOR · Propio (desde Pegada)» and its rule fit the 312 px row; the style keys' words fit their wider keys; every label fits; measure2 in Slate, Paper, Night: covered none; smallest text 11 px; knobs 40–84 px; densest 200 × 200 the Key section (33 against a median of 9) — earned; contrast pairs re-run |
| 7 | 5 5 5 5 5 | 10.0 | the coordinator's look (2026-12-21): the edited style marked as the kit marks an edited preset (kit/shell.rs) — «Punch» in italic with a gold dot after it, not a bare asterisk (Spanish «Pegada» + dot measured: fits); measure2 re-run in Slate, Paper and Night: covered none, smallest text 11 px, knobs 40–84 px |

What is left:

- nothing on the board I would change; for the code: «feedback: really» prints the unit's own figure (today's shot 2.6:1; the board computes 2.4:1 from the law over +12 … +18 dB), the bar numbers come from the transport, the history's speed keys use the short «Entera»

### Multiplex

- **Fault today:** a rich display (spectrum with thresholds, a gain lane, four history lanes) but the band's controls are thirteen equal small knobs in a tight strip; nothing leads; the thresholds' numbers ride on chips over the curve
- **A «Cortinas»:** «Curtains»: one glass in columns, each band a column of glass between its crossovers; on top the gain lane with its own dB scale (right): from a 0 dB rail what a band takes now hangs as a pleated curtain, what it adds rises above; the hem is the device's real response (Σ wᵢ·gᵢ through Linkwitz–Riley magnitudes at the slope), with the deepest of the last 2 s dotted and a handle for each band's own gain; a dark separator, then the level region in dBFS (scale left): the spectrum, each column's thresholds (solid above, dashed below) and its level now — one scale per region; the crossovers are handles on the axis with their frequency; each column headed by its band and gain now; below, the band picked in one engraved card: on, solo, mute, place, key, its transfer (gain_db); ABOVE owns its three controls on one line (Threshold and Ratio the heroes, its Range beside them) behind a rule; right of it BELOW and KEY, each heading over its own knobs, and RESPONSE
- **B «Consola»:** «Console»: four strips, one per band, each with its transfer, a reduction meter and its rings, under a slim spectrum strip with the crossovers
- **Why A:** A shows at a glance how much each band takes and why (its level against its threshold) and keeps what is touched most to hand; B repeats twelve knobs per band and leaves the spectrum a strip without thresholds

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 5 4 4 | 8.4 | First board: the glass in band columns with the curtains hanging from a 0 dB rail on the level scale, thresholds and the level now per column, crossovers as handles under it; the band card with its transfer, Threshold and Ratio heroes (75 px) and two rows of rings |
| 2 | 5 4 5 4 5 | 9.2 | the curtains on their own gain scale, 5 dB a step of 25 px, printed at the glass's right (+6 … −18); the level keeps the left (dBFS); both meet at the rail; a legend in the valance over bands 1–3 where nothing rises: level now, threshold, lower threshold, deepest in 2 s, the curtain; each column's deepest reach in the last two seconds as a dotted hold line in its colour (today's lanes said how deep, now said where); Night its own: deeper glass and deck (#110c1c), the phosphor blooming on the hem and the thresholds; small rings r 24 → 25 (39 px visible), heroes 75 px; Spanish drawn: SOLO and SILENCIO pills 60 / 86 px, «Cad. lateral» (the locale's short form), «Activa» pill 64 px; the legend ends at 597 px in Spanish, 65 px short of band 3's column |
| 3 | 5 5 5 5 5 | 10.0 | each band's own gain a handle on the hem at its column's middle (today's point; it drags the Gain knob); Output r 25: 39 px like the rest; B: the meters' value clear of «Range»; inventory against multiband.rs and today's face: mode, slope, listen, sidechain, band count; per band used/from (the crossovers), on, solo, mute, place, key, free key, from/to, thr, ratio, range, thr_lo, ratio_lo, range_lo, knee, att, rel, la, gain; out; remove band — all on A; measured in Slate, Paper and Night: covered none; smallest text 11 px; rings 75 / 75 heroes, eleven at 39, Output 39; densest 200 × 200 the band card's two rows (24 items against a median of 7.5): the band's whole editor, earned; contrast: 111 pairs in three themes, none under |
| 4 | 5 5 5 5 5 | 10.0 | Review (mine) — tried to withdraw row 3's 10: the free key's dashed range at the glass's foot was the one mark nothing named; it now carries its word in a gap of its line («key», «llave»), in band 3's colour, inside band 3's own column (clear of the 9 kHz crossover), under the spectrum; band 4's level now, under the scale at −62 dBFS, sits on the scale's floor and clear of the key's line; the card's «2.6 kHz – 9.0 kHz» kept: the band's span where its editor is (Pro-MB's panel says the same), the chips below the glass being where it is dragged; re-measured in Slate, Paper and Night: covered none, smallest text 11 px, rings 75 / 39, densest unchanged (24 against 7.5, earned) |
| 5 | 5 5 5 4 4 | 9.2 | Review (the coordinator, 2026-12-21) withdrew the 10: two y-scales shared one glass — dBFS at 12 dB a line on the left, the curtains' gain at 6 dB a line on the right, meeting only at 0 — so the curtain zone (+6 … −18 dB) lay over the spectrum's 0 … −36 dBFS and band 1's «deepest, last 2 s» line read −12 dBFS on the left when it meant −6 dB of gain; and in the band card ABOVE's Range (10.0 dB) stood in the small row right beside BELOW's heading, so it read as BELOW's |
| 6 | 5 5 5 5 5 | 10.0 | the glass in two regions, one scale each: on top the gain lane (+9 … −13.5 dB at 4 px a dB, the rail at 0, its scale +6 / 0 / −6 / −12 at the right only, «dB» over it) with the curtains, the hem, the hold lines and the gain handles; a 4 px dark separator; under it the level region (0 … −66 dBFS at 1.9 px a dB, its scale at the left only, «dBFS» at its top) with the spectrum, the thresholds and the levels now; nothing of one region is drawn on the other's scale; band 1's −4.7 dB curtain is 19 px deep (14 px failed in pass 1, 23 px in pass 2); the IN/OUT meters on the level region's own scale (0 … −60 dBFS, their names under them); Output moved beside the gain lane, still 39 px; the band card: ABOVE owns Threshold and Ratio (75 px) and its Range (39 px) on one line, each with its value in a well, under one heading; a vertical rule; then BELOW (Threshold, Ratio, Range) and KEY (From, To) each headed over its own knobs, RESPONSE under them; the transfer 206 → 176 px to make room, the five columns 68 px apart (Spanish «Anticipación» and «Liberación» 9 px apart); re-measured in Slate, Paper and Night: covered none; smallest text 11 px; heroes 75 / 75, the twelve other rings 39; densest 200 × 200 22 items at (660, 338) against a median of 8 (the band card, earned); contrast 111 pairs, none under; the Spanish board fits |

What is left:

- PREGUNTA: today's four history lanes (each band's gain over ~10 s) give way to the curtains and a hold line of the deepest in 2 s — FabFilter's Pro-MB shows no lanes either; I recommend the face as drawn, the lanes could come back as a view if you miss them
- in code: the curtains' pleats as the kit's stripes, the bloom as its glow rings and diffed

### Comparatio

- **Fault today:** a lot of small text: four sub-displays in one glass (tonal, difference, dynamics as a loose histogram, stereo as a table), two columns of readings and four cards of small knobs; nothing leads
- **A «La diferencia»:** «The difference»: two loudness towers face each other across the console — each its short-term number big, the level column on the LUFS scale with the time the song sat at each loudness beside it (its dynamics), the integrated as a line, the readings in one list (the whole signal's stereo width and correlation among them); between them the hero glass on one frequency axis: both tonal balances, then the difference itself (rose where your mix has more, blue where the reference has) with the match EQ's suggestion drawn on it in orange, then the stereo band by band in two rows with printed scales — width (0 mono · 1 · 2) as a spread either side of the centre, correlation (−1 … +1) as a needle per side, each number in its own row; under it the big chrome selector with the loudness match beside it, the match EQ and the blind test; the reference strip (memories, overview with the loop, playback) along the foot. Paper keeps the dark console on purpose (as today): the console is the skin's object; the light console is the Ivory colourway
- **B «A ciegas»:** «Blind»: the blind test as the hero — three big keys, the trials as lamps, the chance of guessing — over a smaller difference and the two loudness readings
- **Why A:** A leads with what is really compared (the tonal difference, its correction on it) and gives every control room; B is showy but the blind test is occasional and hides the rest

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 4 | 8.0 | First board: two loudness towers (the short-term number big, the column with the time spent at each loudness beside it, the readings in a list) either side of a hero glass on one frequency axis (both balances, the difference with the match EQ on it, the stereo by band); the selector under it between the loudness match and the match EQ and blind test; the reference strip along the foot |
| 2 | 5 5 5 4 4 | 9.2 | the balances drawn 25 Hz … 20 kHz inside the glass, 16 kHz written as «16 kHz» (no loose Hz row); the selector's two words over its jewels, right and left of its axis; its detents 240° and 300°; the glass re-laid: balances 82 px, the difference 120 px (±6 dB, 10 px a dB), the frequency row once, the stereo lane with its band bars and, under them, each band's correlation (mix rose, reference blue); the whole's width and correlation on the lane's head; the integrated a dashed line across the distribution only, a tick on the column; Offset / Crossfade and Amount / Most change wells 72–76 px, 8 px apart; New test in the blind test's title row; the score and the chance on two lines; dB named on both lanes' top marks (−10 dB, +6 dB); Spanish measured: «MAYOR CAMBIO», «Nueva prueba», «Pico frente a sonoridad», «Unida a la canción» fit their cells; measure2 in Slate, Paper and Night: covered none; smallest text 11 px; knobs 49 px visible, the selector 109; contrast: every text pair ≥ 4.5:1, every mark ≥ 3:1 |
| 3 | 5 5 5 5 5 | 10.0 | Review (mine) — inventory against today's face, every control and reading on A: the two decks' lamps, short-term, integrated, momentary, true peak, loudness range and level column; the tonal balance with Thirds / Sixths; the difference with its legend and the match EQ, Send to Aequalis; dynamics (the short-term distribution, crest factor, peak to loudness, both sides); stereo correlation and width for the whole, lows, mids, highs; the references' memories 1–8, name, length and loudness, Load reference…, Remove, the overview with the playhead and the dragged loop; the selector and its jewels; the blind test's A, B, X, both answers, New test, the score; the cards' Match, Offset, Measured over, Crossfade, Playback, Ahead by, Loop start, Loop end, Amount, Most change. Nothing lost; the blind test's start line («Listen to A, B and X…») is its empty state, shown in the score's place before the first answer; the stereo lane drawn to a scale: each band's mono a centre tick and the full width (1.0) two faint brackets, so the lows' near-mono point reads as narrow, not as a glitch; the 200 % sheet's crops re-framed (the glass with its legend, the blind test whole); measure2 in Slate, Paper and Night: covered none (14 022 data points); smallest text 11 px; knobs 49.4 px visible, the selector 109 px (the 31 and 36 px rings measure2 lists are the two jewels, not knobs); densest 200 × 200 the mix tower, 44 items against a median of 8 — its loudness scale and its six readings, today's own (the deck's four, the dynamics card's crest and PLR) in one 17.5-px list: earned; contrast 39 pairs × 3 themes, none below the bar |
| 4 | 5 5 5 4 5 | 9.6 | Review by the coordinator, 2026-12-21: the 10 withdrawn |
| 5 | 5 5 5 5 5 | 10.0 | the demo's stereo set to today's: the widths are the numbers today's face prints (mix 0.01 / 0.00 / 0.11 / 0.26, reference 0.22 / 0.01 / 0.50 / 1.20 for whole / lows / mids / highs), the correlations are its needles read off the 200 % shot (mix +0.99 / +1.00 / +0.98 / +0.85, reference +0.79 / +0.99 / +0.81 / −0.35), each pair checked against ρ ≥ 1 − W, which holds for any levels; the stereo lane re-drawn as two named rows over three band columns («Lows below 200 Hz», «Mids 200 Hz – 4 kHz», «Highs above 4 kHz»): Width — a spread either side of the centre, 25 px a unit, ticks at 0, 1, 2 printed under the lows (2 1 0 1 2) and «0 = mono» under the row's name; Correlation — a −1 … +1 rule with the mix's needle above and the reference's below, «−1 0 +1» printed under the lows and «+1 = mono» under the row's name. Each number sits at its own row's end, mix then reference, so every number is a width or a correlation by where it is; the whole signal's width and correlation moved off the lane's head into each tower's readings («Stereo width 0.01», «Correlation +0.99»; the reference's 0.22 / +0.79) — per side, like the loudness readings; the tower's column 30 px shorter, the list at 16.5 px; the difference lane 96 px (±6 dB, 8 px a dB) to give the stereo its two rows; TEXT says Paper keeps the dark console on purpose: the console is the skin's object, the Ivory colourway is the light one; Spanish rendered (Paper): «Graves bajo 200 Hz», «Agudos sobre 4 kHz», «Anchura estéreo», «Correlación» fit their places; measure2 in Slate, Paper and Night: covered none (13 369 data points; Night 15 509 with its bloom); smallest text 11 px; knobs 49.4 px visible, the selector 109.2 (31.2 and 36.4 are the jewels); densest 200 × 200 the mix tower, 48 items against a median of 8; contrast 41 pairs × 3 themes, text ≥ 4.89:1, marks ≥ 3.65:1, none below the bar |

What is left:

- the mix tower is the densest window (48 items, 44 before): its scale and eight readings, all today's, now with the whole's stereo; earned, not open

### Fides

- **Fault today:** paper and bars fine but the drawing is small and the partial bars mislead (the highs look loud though the soft mallet kills them); generic cards: twelve resonators and seven bodies as text segments, equal small knobs, nothing leads
- **A «Plano»:** «Plan»: the chosen resonator drawn large on the plan paper as an elevation (the undercut marimba bar on its nodes, the tube under it, A driving B); the mallet at its strike point is a handle with its dimension line (Position), the mic at its own (Listen); under it the partials mirrored on one log axis — up, how loud each is struck and heard (what the strike point and mic allow, outlined; what the mallet's contact lets through, filled; its spectrum dashed), down, how long each rings (T60 = decay · ratio^−p, which Material tilts); exciters, resonators and bodies as drawn templates with their words («None» becomes the Body's lamp in its heading, the six bodies a 3 × 2 grid); Contact and Decay the heroes; the frame's bands (macros, modulation, keyboard) in the bench's dress
- **B «Escalera»:** «Ladder»: each partial a copper line from the strike, as thick as it is heard and as long as it rings, on a log-ratio ladder; the settings in three columns at its right
- **Why A:** A shows why it sounds as it does — where it is struck and heard, what the mallet takes away, how long each partial rings — with every control beside what it moves; B is handsome but nearly empty for a marimba (the soft mallet removes the highs) and leaves half the controls out

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 4 | 8.0 | First board: the plan with the bar, tube, mallet and mic, the mirrored ladder, the exciter card with its templates, the resonator, body and output cards, the bands |
| 2 | 4 5 5 4 4 | 8.8 | re-laid the body: the paper 12–560, the exciter card beside it, one row of resonator, body and output below; the output as rows (knob, label, well) so Gain no longer meets Release; a legend row under the plan so no caption sits on a stem; the contact drawn as its smooth envelope 1/(1+0.7u²), dashed, instead of a lobed half-sine; Material and Contact carry their scale ends (wood/metal, hard/soft); template icons centred above their words |
| 3 | 5 5 5 5 4 | 9.6 | the teal on paper darkened to #0d6660 (night 4.33 → passes 4.5 in all themes; 72 pairs green); Position and Listen read in small paper wells at their dimension lines; the hint sentence removed; the mic got grip ticks so it reads as a handle like the mallet; Night: a warm lamp pool over the drawing paper, so the plan reads as lit paper on a dark desk; the seconds lane under the ladder tightened (14 px per decade) and the ratio ticks moved clear of its labels |
| 4 | 5 5 5 5 4 | 9.6 | self-review to withdraw the 10s: inventory against views/inst/fides.rs (every exciter, resonator, body and output control, Position and Listen as handles with wells, 4 Macros, 13 sources, the keyboard) — complete; measure2 in three themes: covered 0, smallest text 11, 21 knobs ≥36 (heroes 60/64), densest 51 (keyboard) / 44 without it (the Body templates and knobs: controls, earned); Spanish widths all fit |
| 5 | 5 5 5 5 4 | 9.6 | the lit key's C label picks white or the dark ink by contrast (ink_on); both the lit and the white key labels are now contrast pairs — 78 pairs green in three themes |
| 6 | 5 5 5 5 5 | 10.0 | (coordinator's review) «None» is the body switched off, so it became the Body section's lamp in its heading (Off here: the Marimba preset has no body); the six bodies sit in a clean 3 × 2 grid of tiles 81 px wide (they were 60) — no hole; the cello's template made longer, not taller, so it stays inside its tile; the legend row re-checked word by word: five marks, five words, each mark a distinct thing in the data (filled, hollow, dashed, ×, teal); dropping «a hard strike» would leave the hollow bars unexplained, so all five stay |

What is left:

- the 13 sources stay 7 + 6: one row would need chips 27 px wide, too narrow for «PRESS» at 11 px — the real count, not a change I know how to make
- for code: turning the lamp on picks the last body (Guitar if none); BodyKind::None is the lamp off

### Fractus

- **Fault today:** a clear sequencer (ten lanes, one per module) with a grain cloud beside it, but the controls are tiny and live on four pages of cards: to touch the throw or the gate you hunt for its page; the cloud hides half its knobs
- **A «Pistas»:** «Lanes»: the lanes are the unit and its index, on today's scope glass (a metal bezel with a screw in each corner, the dark teal glass, a faint graticule, the diagonal sheen); ten lanes in the DSP's order, each block as tall as its amount, its chance (when not certain) written over it; at each row's end the lane's main setting in a well (note value, interval, bits …) so each lane says what it does; a lane's name opens its module: the deck's second row is the picked lane's module (no pages: the lanes are the tabs) beside the picked block (Amount, Chance) and Joins and Seed; the first row is the whole (Grid, Playing, Output, Mix the hero); the cloud keeps its column: grains on a pitch × time scope, the scale's notes lit as rows, Freeze on its glass, and under it CLOUD (its five knobs in one row) and GRAINS (two rows of three: pitch, the grain), all in sight
- **B «Anillo»:** «Ring»: a ring sequencer, the ten lanes as concentric rings round a clock of steps, the playhead a hand; beside it the cloud's scope and three cards (the lane picked, the grid, the cloud)
- **Why A:** A reads like a score: time left to right, modules top to bottom, each row saying what it does without opening anything, and every real control one click away (the lane's name); B is handsome but its inner rings are too short to paint blocks on, the names do not touch their rings, and Playing and the grains' knobs go hidden

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 4 4 | 8.4 | First board: the ten lanes on the scope with each row's main setting in a well at its end, the deck in two rows (the whole; the throw's module, the block picked, the events), the cloud's scope with every cloud and grain knob under it (cap knobs 40 px, Mix 48 px) |
| 2 | 5 5 4 5 5 | 9.6 | the chance in words over its block («75 % chance» / «75 % prob.») in the cell's empty top; the block picked outlined in white on its lane; the Block card names its steps; the module row drawn for every lane from today's cards (MODULES: knobs and lamp keys, widths from the words), a lane without a block shows how to paint one in the Block card; Night its own: the lit steps bloom on the scope; the scope's wells keep their dark glass in Paper; Spanish drawn: the names' column 164 px (LANZAMIENTO DE ECO clear of its key), the row ends translated (Paso, Parada, Bajo), «Vaivén clásico» fits its key; two extra boards: the filter lane picked, and Spanish |
| 3 | 5 5 5 5 5 | 10.0 | the filter's three kinds stacked as a column of keys, so its four knobs (Sweep from, Sweep to, Resonance, Sweep curve) keep 88 px apart in English, 86 in Spanish; the locale's full words in both languages; the row-end wells' units in the scope's own dim ink; the Freeze lamp off in the glass's grey; both pairs added to the contrast list (96 pairs, all pass in Slate, Paper and Night); inventory against fractus.rs: step, bars, swing, xfade, trig, quant, key, seed, mix, out; every lane module (rsize … wlvl, fcurve now too); block amount and chance; clevel, cpos, cspray, csize, cdens, cpitch, crand, cscale, cspread, crev, cwin; cfreeze on the scope — nothing missing, nothing invented; today's displays carried over: its keyboard of the lanes' keys becomes each lane's key beside its name (C3 … A3, from First key); the amounts it prints on the blocks become the blocks' height, with the picked one's number in the Block card |
| 4 | 5 5 5 5 5 | 10.0 | self-review trying to withdraw each 5: C — every row reads its job from its end well and the deck names the lane it shows; P — graphite, the scope's glass, pink steps and green grains, cap knobs, lamps and the stripe all kept; K — 40 px caps everywhere, Mix 48 px the one hero, no ring under 39.9 px visible; D — the grains are DEMO_CLOUD's law (position ± spray/2, pitch +7 ± 12 snapped to fifths), blocks are demo_pattern's; L — covered none, smallest text 11 px, densest window 39 items at (680, 218) is the step grid itself (median 15). Nothing measurable left open |
| 5 | 5 4 5 5 4 | 9.2 | Review (the coordinator, 2026-12-21) withdrew the 10: today's face puts the lanes in the Scope display — a bezel, a graticule, a sheen — and A's grid sat on a plain dark card, so the skin read weaker than today's; and the grain panel's GRAINS heading began mid-row, leaving Density (a Cloud knob) outside it with an empty hole under it |
| 6 | 5 5 5 5 5 | 10.0 | both scopes (the lanes, the cloud; B's cloud too) in today's Display::Scope: a 10 px metal bezel (its own metal in each theme) with a lit top edge and a slotted screw in each corner; the glass the shot's dark teal (#17242b → #0c1418, sampled from today's 200 % shot); a graticule every 24 px at 3.5 % and the minor ticks along its top and bottom edges; two diagonal streaks of sheen at 4.5 % laid over the cells as today's; legibility kept: the cells neutral graphite (#151518, the beats #24242a) so pink and green stand on them as before; contrast checked at the glass's lightest (its top under the sheen) for every word and mark on it — 123 pairs, none under; the grain panel re-laid: CLOUD's five knobs (Level, Position, Spray, Size, Density) in one row under its heading; GRAINS a heading across the panel's whole width, then two rows of three (Pitch, Pitch spread, Scale; Spread, Reversed, Shape) on a three-column grid; no hole; re-measured in Slate, Paper and Night: covered none; smallest text 11 px; 24 cap knobs 40 px, Mix 48 px; densest 200 × 200 39 items at (680, 218) against a median of 13.5 (the step grid itself, earned); the Spanish and filter boards fit |

What is left:

- PREGUNTA: today's four pages (Sequencer, Slicing, Colour, Cloud) go away: a lane's name opens its module in the deck, the cloud's knobs are always in sight. Recommended as drawn.
- code: the cards' labels are the locale's names without the group's word (Level under CLOUD = «Cloud level»); the long names stay for tooltips and automation lanes
- code: «Barrido desde» and «Barrido hasta» stand 9 px apart in Spanish: keep the 86 px step
- code: the sheen and graticule as the kit's Display::Scope painter (today's), not new art
- code: the Night bloom as the kit's glow under lit cells, not a blur

### Lamina

- **Fault today:** large displays with little in them: the pickup curve fills half the window over a small geometry, the tine in a mostly empty strip, the pedal as a bar; three generic cards of small knobs
- **A «Púa y pastilla»:** «Tine and pickup»: one glass read left to right as the sound travels — the tine for the key played, to scale (clamp, brass tone bar, tuning spring, the hammer at its strike point, the swing), then the pickup seen from the tip at true scale (the tip's travel, the pole piece gap mm below and offset mm across — the handle — and over it the flux law with the swing lit), then what the pickup makes of one cycle and its harmonics: the bark, computed; beside it the dampers' engagement across the pedal's travel (the half-pedal zone round the lift point, its handle) over a sustain pedal drawn at its angle; under them one lacquered rail as on the instrument: Tine, Preamp, Tremolo (its mode a three-way rocker), Output; Drive and Depth the heroes
- **B «Riel»:** «Rail»: the control rail as the hero — six big knobs under a brass nameplate — with a slim pickup strip above; no tine and no pedal
- **Why A:** A shows why it sounds as it does — where the hammer lands, how far the tip sits from the magnet and the harmonics that come of it — with every control beside what it moves; B has big knobs but says little and loses the pedal

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 4 | 8.0 | First board: the glass with the tine to scale, the pickup from the tip and what it makes; the dampers' curve and the pedal; one rail; the bands in the keyboard's dress |
| 2 | 5 5 4 5 4 | 9.2 | the detail redrawn as the same rod turned ¼: it comes down from the elevation's tip, its ghosts at ±1.6 mm and the swing arrow, the pole piece (with grips, the handle) at the gap below; «pickup» and «tuning spring» moved off the swing; «clamp» dropped (it met the hammer's stick); macro knobs r17 → r18 (36 px visible); gap and offset words moved left of the pole; «mm» sits at the +3 tick instead of crowding +2 |
| 3 | 5 5 5 5 4 | 9.6 | Night: the glass lit from within — a rose bloom behind the drawing (at most 10 %) and a rose hairline inside its edge; the glass's words checked on the bloom; the lit key's C label picks white or a dark ink by contrast; lit and white key labels added to the pairs — 71 pairs green in three themes |
| 4 | 5 5 5 5 4 | 9.6 | self-review to withdraw the 10s: inventory against views/inst/epiano.rs and epiano_pickup.rs (engine, gap/offset as the pole's handle, hardness, decay, bell, the pedal with its lift point, drive/bass/treble, tremolo mode/rate/depth, dynamics, gain; 4 Macros, 7 sources, the keyboard) — complete; displays recomputed from the DSP laws (flux, 64 mm tine at C4, clamped shape, engagement 28 % at pedal 38 % and lift 35 %, H2 −3 dB / H3 −8 dB); measure2 in three themes: covered 0, smallest text 11, 14 knobs (macros 36, small 40, heroes 56), densest 36 (keyboard) / 27 without it; Spanish fits («Alzado» as the short form of «Punto de alzado») |
| 5 | 5 5 5 5 5 | 10.0 | (coordinator's review) the elevation drawn 1.25× (5.5 px a mm): clamp, tone bar, tine, spring, hammer and pickup now fill the glass's left half; the caption and the 10 mm bar moved to suit; the close-up narrowed to 464–602 (23 px a mm, still to scale) and the dashed circle still leads into it; «pickup» moved under its coil, clear of the swing (measure2 had caught it); the seven sources in one row, 20 px tall — no hole |

What is left:

- nothing I know to change: judged at 100 % in three themes, measure2 clean

### Pulsus

- **Fault today:** pads and the hit are fine, the rest generic: five equal cards of plain knobs, loose voice and model menus, the hit's handles with their letters on the curves
- **A «El golpe al centro»:** «The hit at the centre»: the VFD in the middle of the case and, on its rails, the pad's two heroes — Tune (68 px) level with the T handle on the pitch rail, joined to it by a yellow lead, and Decay (68 px) straight under the D handle on the time rail, its lead orange; Character on the left with Pitch drop level with the P handle it moves; Voice on the right (voice and model, Level, Pan); one legend row under it — Filter, Envelope (Attack and Hold under their A and H), Shape; along the foot the pads as the 808's lamp keys, two rows of eight in the kit's order: the selected lit whole in the 808 yellow, the choke group's chips and a bus under its keys in the orange second voice (passing under Low tom, which is not in it), one «+ Pad»; the kit's model and the chain on the legend's line; Velocity, Choke and voices, Layers and Kit under the fold as today
- **B «Tira 808»:** «808 strip»: one column per pad across the window (its lamp key at the foot, Level, Tune and Decay over it), the selected pad's hit a slim VFD band on top
- **Why A:** A puts the hit at the centre and the two controls that change it most on its own rails, so what each moves is seen; the keys read as an 808's. B is very 808 but gives each pad three controls and flattens the hit

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 5 5 5 4 4 | 9.2 | First board: the pads as lamp keys (choke chips and links in the orange second voice, the empty places «+ Pad»), the chain and the kit's model under them; the hit on the VFD with its handles on the rails; the 808 front panel — one legend, bracketed sections, 18 soft knobs in two rows; the fold naming what scrolls under it; an off section (Filter Off) keeps its knobs' rims (dimmed in colour, not opacity): every knob 44 px visible in Slate, Paper and Night; measure2 in the three themes: covered none, smallest text 11 px, densest 200 × 200 22 items (the pads) against a median of 11 |
| 2 | 5 5 5 5 4 | 9.6 | the pads' rendered hits drawn solid and taller (10 px), the selected in the 808 yellow; the choke links on every gap of the hats' row (through Low tom, as today's links run); the pitch axis 20 Hz … 2 kHz for the voices that have a pitch (kick, tom, snare): the kick's drop from 106 Hz to 43.7 Hz now spans a third of the glass (was a sixth); the hats and cymbals, which have none, keep the hit and the envelope only (pitch_at returns None); Paper: the off knobs' rims mixed 20 % toward the carbon (35 % on the dark themes): 3:1 on the light carbon; Spanish measured: «AFINACIÓN», «FASE INICIAL», «SATURACIÓN», «Añadir inserto», «Apagado» fit their cells; the locale's short forms Bajada / T. bajada for the pitch's two knobs |
| 3 | 5 5 5 5 5 | 10.0 | Review (mine) — inventory against today's Edit view, all on A: the 14 pads with their names, notes, models, rendered hits, choke chips and links; + Pad; the kit's model; the chain's Add insert; the hit's readout, its handles A, H, D, P, T and both axes; Voice (voice and model with ‹ › and their menus, Tune, Decay, Level, Pan); Character (Pitch drop, Pitch fall, Click, Start phase, Tone); Envelope (Attack, Hold, Curve); Filter (‹ Off ›, Cutoff, Resonance, Env → cutoff, dimmed while off as today); Shape (‹ Soft ›, Transient, Sustain, Drive); what scrolls under the fold named; the pads' hits drawn as the grid renders them (min/max columns over each pad's own span): the kick rings, the hats hiss, the clap claps — no longer thin wedges; Night its own: the lit pad glows on the darker carbon (and the VFD blooms); measure2 in Slate, Paper and Night: covered none (13 325 data points; the handles live on the rails, off the curves); smallest text 11 px; all 18 knobs 44 px visible (the off filter's included); densest 200 × 200 the pads, 22 items against a median of 11 (each key's name, note and model): earned; contrast 27 pairs × 3 themes, none below the bar |
| 4 | 4 5 4 5 5 | 9.2 | Review by the coordinator, 2026-12-21: the 10 withdrawn |
| 5 | 5 5 5 5 5 | 10.0 | a new silhouette, «The hit at the centre»: the VFD in the middle (506 × 278), Character to its left, Voice to its right, one legend row under it (Filter, Envelope, Shape), the pads along the foot as two rows of eight lamp keys in the kit's order (Kick … Open hat, Mid tom … Claves, + Pad); two heroes at 68 px: Tune level with the T handle (y of the tail's pitch, 43.7 Hz), a yellow lead from the VFD's edge; Decay straight under the D handle (x of 360 ms on the 414-ms span), an orange lead down from the time rail; Pitch drop level with the P handle, Attack and Hold under A and H; the others 44 px, Filter and Shape 40 px; the selected pad's whole key lit in the 808 yellow (#f2d21f, dark ink, its lens white-hot, a glow ring on Night), the others with an unlit lens; the choke chips filled in the orange second voice and a bus under the group's keys with a drop into each member, passing under Low tom (not a member); one «+ Pad», no empty place; the kit's model and the chain moved to the pads' legend line; Spanish rendered (Paper): «AFINACIÓN», «CAÍDA», «TRANSITORIO», «SATURACIÓN», «Añadir inserto», «Modelo 3 · Pulsus III» fit their places; measure2 in Slate, Paper and Night: covered none (9 031 data points; Night 10 103); smallest text 11 px; knobs Tune 68 / Decay 68 px visible, Character, Voice and Envelope 44, Filter and Shape 40; densest 200 × 200 25 items at Character against a median of 13; contrast 31 pairs × 3 themes, text ≥ 6.17:1, marks ≥ 3.29:1, none below the bar |

What is left:

- Pitch fall stands left of Pitch drop (today's order is drop, fall) so that Pitch drop meets its P handle; on purpose

### Rota

- **Fault today:** a fine cut-away cabinet but mostly empty dark space: the from-above view and the ramps float in two large panels, the speed (Stop / Slow / Fast) is three small keys, twelve small knobs in six cards
- **A «Media luna»:** «Half-moon»: the organist's half-moon switch the hero (a black half disc on the walnut cheek, its paddle tipped to Slow, Stop or Fast, the notes rocker beside it); two rev counters under it, each needle at the speed now (from the ramps' law) between the slow and fast marks its knobs set; the cabinet from above in the middle (horn and drum turning, each with the arc it swept in the last 0.1 s; the two microphones as handles on the log distance rings, their angle printed); the ramps at the right with Ramp and the times; Horn, Drum, Microphones, Cabinet and Mix on the deck
- **B «Mueble»:** «Cabinet»: the cut-away cabinet kept as the hero, larger (horn and drum with their rpm), the speed as a three-way rocker over it, the knobs in two side columns, the ramps at the lower left
- **Why A:** A puts the gesture that is played (the half-moon) first and shows what it does — the needles, the swept arcs and the curves tell the same ramp; B's cut-away says neither the speed nor where the microphones are

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 4 4 | 8.4 | First board: the half-moon switch on the walnut cheek with the notes rocker, two rev counters, the cabinet from above with swept arcs and the microphones on their rings, the ramps with Ramp and the times, one deck below |
| 2 | 5 5 4 5 4 | 9.2 | the half-moon's words inside its rim, the paddle shorter, the lamp outside the chosen word; the disc R 112 → 128; the rev counters' arc 240° so the name and the speed sit in the open foot, clear of the needle and the 20 / 500 marks; the ramps' times as a table (Up, Down once; Horn and Drum rows) — 12 words → 8; the distance rings up to 3 m inside the glass; one line names the trails («where each rotor was in the last 0.1 s»); Night its own: the phosphor blooms (two faint wide strokes under the curves, the needles and the horn — the kit's glow rings), a darker walnut; measure2 in Slate, Paper, Night: covered none, smallest text 11 px, knobs ≥ 40 px |
| 3 | 5 5 5 5 5 | 10.0 | each dial prints its real range at its two ends (20 / 80 rpm, 300 / 500, 0° / 180°, 10 / 300 cm, −12 / +12 dB, 0.25 / 4 ×, 0 / 100 %, −24 / +24 dB): the organ's printed scale, now telling; knobs grown: Horn and Drum 44 → 48 px, Angle and Distance 52 → 56, Balance 44 → 48, Mix 48 → 52, Drive and Output 40 → 44; Ramp 40; the notes rocker centred under its caption, under the switch it throws; Spanish measured (rota.spanish()): «Cerrada» needed 49 px of a rocker half — Back's rocker 92 → 100; «RÁPIDO» touched the half disc's rim — the words 10 px further in; every label fits; measure2 in Slate, Paper, Night: covered none; smallest text 11 px; knobs 40–56 px, the two rev counters 160; densest 200 × 200 the ramp knob and its times (25 against a median of 6.5): the law's four time constants as the knob scales them — earned |
| 4 | 5 5 5 5 5 | 10.0 | Review (mine): the paddle 0.40 → 0.34 R, its knob clear of the chosen word; inventory against today's face: Stop / Slow / Fast, the horn's and drum's rpm, the from-above microphones (angle and distance by drag), the ramps with their up and down times, Horn and Drum slow / fast, Ramp, Switched by notes, Angle, Distance, Balance, Back, Drive, Mix, Output — all on A; the cut-away picture (a picture, no control) is B's hero instead; pictures checked against the law: the trails are rpm × 0.1 s (horn 44 rpm → 26°, drum 144 → 86°), the needles and the ramps' dots the same first-order lag at 1.5 s; both rotors turn the same way, as the model's angles do |
| 5 | 5 5 5 4 5 | 9.6 | Review (the coordinator, 2026-12-21) — the 10 withdrawn |
| 6 | 5 5 5 5 5 | 10.0 | a legend inside the glass, in the clear band above 500 rpm between «rpm» and «now · 1.5 s»: a solid swatch «down to Slow», a dashed one «up to Fast» — no data under it (measure2 covered none); Spanish measured for it: «baja a Lento» + «sube a Rápido» need 186 px of the 192 before «ahora»; measure2 in Slate, Paper, Night: covered none; smallest text 11 px; knobs 40–56 px, the rev counters 160; densest 200 × 200 the Ramp knob and its times (25 against a median of 7) — earned; contrast pairs re-run |
| 7 | 5 5 5 5 5 | 10.0 | the coordinator's look (2026-12-21): the distance rings named on themselves — each word sits on its own ring up and to the right (clear of the cabinet), the ring parted round it — instead of a column at the top centre; measure2 re-run in Slate, Paper and Night: covered none, smallest text 11 px |

What is left:

- nothing on the board I would change; for the code: the trails and needles follow the rotors' angles and speeds from the engine (they stop at rest, ADR 0192), the microphones drag on the glass as today, the half-moon takes a click on either side and the middle; the legend swaps its words when the switch goes to Fast (the solid curves then rise)
<!-- generated by doc4.py: end -->

## Contrast and Spanish

- `tools/design/r51faces4/contrast4.py` checks every unit's `pairs()` in all three themes and writes `docs/round51/faces4/contrast.md`. Text needs 4.5:1 and non-text 3:1; «decor» pairs are listed but not gated.
- Every label was looked up in Spanish (`crates/cantus-ui/locales`) and measured at the board's size with the real fonts.

## Reproduce

Run these from `tools/design/r51faces4` with `python -I`:

```
shoot_skins <shots> --drawn comparatio fides fractus lamina pulsus rota comprimo multiplex
shoot_skins <shots> --drawn --night comparatio fides fractus lamina pulsus rota comprimo multiplex
set R51F4_SHOTS=<shots>  R51F4_WORK=<scratch>
python -I -c "import sys; sys.path.insert(0, '.'); import <unit>; <unit>.main()"   # boards and sheets, one unit
python -I common4.py <unit>     # measure2's checks, three themes
python -I contrast4.py          # contrast.md
python -I page4.py              # preguntas.html
python -I doc4.py               # the generated tables in this file
```
