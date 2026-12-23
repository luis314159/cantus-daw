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

**After the approval: a mark-by-mark check against today (2026-12-21).** Batch 5's review compared each A with today's 200 % shot control by control and found omissions that a look at the board alone had missed. The same check then ran on all eight approved faces here, without changing a direction.

What it found:
- **Fides and Lamina:** the Macros and Modulation «•••» menus and the violet modulation rings were missing, and Lamina had a guide line through two labels.
- **Every unit:**
  - value arcs starting at the minimum instead of the parameter's default;
  - the kit's default notches missing;
  - knobs at the wrong turn for their value.
- **Wrong switch states:** Comparatio's blind test and loop; Multiplex's band switches.
- **Lost readings:**
  - Comprimo's VU peak lamp, short-term loudness mark and GR hold;
  - Rota's named microphone readout and its cm rings;
  - Multiplex's per-group colours and range lenses;
  - Fractus's step LEDs and cloud readouts;
  - Comparatio's start line and «Tonal resolution» label.

All were restored, and each is recorded as a review row and a fix row in the unit's table. What still differs from today on purpose is listed in each unit's last «What is left». Re-measured in Slate, Paper and Night: nothing over data, text at least 11 px, knobs at least 36 px, every contrast pair above the bar.

All eight A boards are at 10 (C P K D L = 5 5 5 5 5). Each list of what is left holds only build notes or a question for the owner. Two questions go to him: Multiplex's history lanes become the curtains plus a 2-s hold line, and Fractus's four pages become a lane's name opening its module. I recommend both as drawn.

<!-- generated by doc4.py: start -->

### Summary

| Unit | Today | Pick | Final | C P K D L | Passes |
|---|---:|---|---:|---|---:|
| Comprimo | 6.4 | A | **10.0** | 5 5 5 5 5 | 9 |
| Multiplex | 6.4 | A | **10.0** | 5 5 5 5 5 | 8 |
| Comparatio | 6.0 | A | **10.0** | 5 5 5 5 5 | 7 |
| Fides | 6.0 | A | **10.0** | 5 5 5 5 5 | 8 |
| Fractus | 6.0 | A | **10.0** | 5 5 5 5 5 | 8 |
| Lamina | 6.0 | A | **10.0** | 5 5 5 5 5 | 7 |
| Pulsus | 6.0 | A | **10.0** | 5 5 5 5 5 | 7 |
| Rota | 6.0 | A | **10.0** | 5 5 5 5 5 | 9 |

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
| 8 | 5 5 3 4 5 | 8.8 | Review (the coordinator, 2026-12-21): A against today's 200 % shot, control by control and mark by mark — the 10 withdrawn |
| 9 | 5 5 5 5 5 | 10.0 | every turn and default from cantus-core/src/fx/compressor.rs: Threshold −26 of −80…0 (default −18), Ratio log 1…100 at 4 (= default), Knee 9 of 0…72 (6), Range 60 (= default), Attack log 0.005…250 ms at 6 (10), Release log 5…5000 at 140 (120), Hold 4 of 0…500, Lookahead 2 of 0…20, Make-up / Input / Output / Level at 0 of ±, Mix 100 % of 0…200 (= default), Dry Off, Link 100 % (= default), the engine's Feedback 40 % and Second stage 35 % from 0; arcs only away from the default; the kit's notch at every default that is not an end, over the arc so it always shows; knobs by section as today: Dynamics and the engine amber, Time sea-green (#41c8a9; Paper #1f8a70), Output blue (#71aef3; Paper #2f6fc0) — all ≥ 3:1 on the plate; Ratio's ticks at its click stops, «1» and «∞» at the ends; the engine's bat lever lit on its sub-heading (custom on), «ENGINE» lit; the band's On a bat switch lit; the band row re-spaced so «Campana» and «Act.» fit (Remove goes in the band's ⋯ menu); the VU's peak lamp (dark: no over now); OUT's short-term loudness tick in the ok green and S printed in it (Paper's text green #16663a, the tick #5fc98a on the dark well); GR's hold red; the threshold's value «−26.0 dB» under its line at the history's right end; its tick on the transfer's input axis; the readings the engine printed today: «feedback: really 2.6:1»; the burst «attack 4.9 ms · release 144 ms · 7.3 dB», its curve scaled to that depth; measure2 in Slate, Paper, Night: covered none; smallest text 11 px; knobs 40–84 px; densest 200 × 200 the Key section (32 against a median of 9.5) — earned; contrast 96 pairs, none under; Spanish all fit |

What is left:

- kept on purpose: today's history readout «GR 4.0 dB · max 10.1 dB» lives under the VU («now 4.4 · 10 s avg 5.0 · peak 10.1 dB»), the reading the needle shows; the board's moment is one instant, so GR reads 4.4 on the VU, the bar and the line (today's shot mixes 4.0 and 8.5)
- kept on purpose: today's style line («Custom (from Punch) · peak detector · 40 % feedback · …») restates the five engine knobs under it; the sub-heading keeps «Custom (from Punch)»
- kept on purpose: «Remove» in the band's ⋯ menu — the row has no room for it beside «Act.»
- the transfer's bold curve is drawn from the law (2.4:1 over +12…+18 dB) under the engine's printed 2.6:1; in code both come from the engine

### Multiplex

- **Fault today:** a rich display (spectrum with thresholds, a gain lane, four history lanes) but the band's controls are thirteen equal small knobs in a tight strip; nothing leads; the thresholds' numbers ride on chips over the curve
- **A «Cortinas»:** «Curtains»: one glass in columns, each band a column of glass between its crossovers; on top the gain lane with its own dB scale (right): from a 0 dB rail what a band takes now hangs as a pleated curtain, what it adds rises above; the hem is the device's real response (Σ wᵢ·gᵢ through Linkwitz–Riley magnitudes at the slope), with the deepest of the last 2 s dotted, its range as a bracketed lens and a dot at its own gain; a dark separator, then the level region in dBFS (scale left): the spectrum, each column's level as a bar lit past a working threshold, its thresholds (solid with the notch down, dashed with the notch up, faint at 1:1) and each threshold · ratio read at the column's top — one scale per region; the crossovers are handles on the axis with their frequency; each column headed by its band and gain now; below, the band picked in one engraved card: on, solo, mute, place, key, its transfer (gain_db); ABOVE owns its three controls on one line (Threshold and Ratio the heroes, its Range beside them) behind a rule; right of it BELOW and KEY, each heading over its own knobs, and RESPONSE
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
| 7 | 5 4 4 4 5 | 8.8 | Review (the coordinator, 2026-12-21): A against today's 200 % shot, mark by mark. Missing: the kit's default notch on every ring; today's group colours (ABOVE coral, BELOW teal, RESPONSE blue, KEY violet) on headings and arcs; today's switches (band on before its name, SOLO, MUTE, FREE KEY) drawn as lamps; each band's range lens in the gain strip; the own-gain dot put on the hem instead of at the band's gain; the level as a bar lit past its threshold; each threshold's «thr · ratio» reading; a section at 1:1 drawn faint (band 4's upper was gone) and the lower only when on or picked (bands 1–2 drew it); the notches down for the upper, up for the lower; the meters' two channels and today's green-to-yellow; the transfer's two ratios; the range values' «+»; the key bar's handles; the ghost's depths (band 3's −9.6 dB drawn −3.2); the header showed the band's gain with its own gain where today's lanes read the dynamics alone (−3.6) |
| 8 | 5 5 5 5 5 | 10.0 | every ring has the kit's default notch just outside its track (Output, the heroes, the cells; B too); the turns and arcs re-checked against cantus-core's ranges and defaults (thr −80…0 from −24, ratio 0.1…100 log from 2, range 0…60 from 12, thr_lo −90…0 from −60, ratio_lo from 1, knee 0…24 from 6, att 0.02…250 log from 10, rel 5…5000 log from 150, la 0…20 from 0, gain ±24 from 0, key_lo/hi log from 200 / 4000 Hz, out ±24 from 0) — all from the default; B's Threshold/Ratio/Range/Attack/Release were from the minimum, now from the default with the log laws; today's group colours: headings and arcs ABOVE #ed809f, BELOW #5cc6b4, RESPONSE #849ef6, KEY #bd8aef (sampled), Paper's darkened to 4.5:1; today's switches: the band's on switch before «BAND 3», SOLO and MUTE off, FREE KEY on in the key's violet; the lit thumb dark on the light track (white is 2.2:1 there); the gain lane: each band's range lens (today's reach: band 1 0…−9, band 2 +1.5…−4.5, band 3 0…−10, band 4 0…+8) with bracket ends; the own-gain dot at the band's gain (band 2 at +1.5), the picked one ringed; the hold depths read off today's ghost (−5.3, −4.4, −9.6; band 4 its side +8); legend: curtain, deepest, range, own gain, side; the level region: each band's level a bar at its column's edge, lit past a working threshold (bands 1–3), empty under −60 (band 4); thresholds with today's notches (down upper, up lower), 1:1 faint, the lower only when on or picked; each threshold · ratio read at its column's top, above the spectrum's reach (no word on data); the meters L and R in today's green to yellow; the transfer reads «4.0:1 · 1.0:1»; the ranges «+10.0» / «+12.0»; the key bar solid with a handle at each end, «key» before it; the headers read the dynamics alone (−4.7, −3.6, −1.4, +8.0) as today's lanes; re-measured in Slate, Paper and Night: covered none; smallest text 11 px; 14 rings 39…75 px; densest 200 × 200 25 items at (780, 398) against a median of 8.5 (the band card's BELOW and KEY row, earned); contrast 189 pairs, none under; the Spanish board fits |

What is left:

- kept on purpose, the approved direction: the history lanes give way to the curtains and the hold lines (owner-approved 2026-12-21); today's ghost (one dashed curve) is the per-band hold line; today's tick of the gain now is the curtain's hem
- kept on purpose: the threshold readings sit at the column's top, not on chips over the lines (no word on data), and without «dB» (the region's scale is dBFS; band 4's column is 100 px)
- kept on purpose: the band numbers head the columns above the glass (with the gain now), not chips inside the level pane; the crossovers' frequencies in wells under the glass, not on handles between the panes; Output beside the gain lane, not in its own card
- kept on purpose: the side lift filled in band 4's colour where it parts from the mid, not a thin line across the whole glass; the switches' lit thumb dark (today's white fails 3:1)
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
| 6 | 5 5 4 4 5 | 9.2 | Review by the coordinator, 2026-12-21: A against today's 200 % shot, mark by mark |
| 7 | 5 5 5 5 5 | 10.0 | turns from cantus-core's ranges (fx/comparatio.rs PARAMS): Offset −24 … +24 dB at 0 (0.5), Crossfade 1 … 500 ms log at 30 ms (0.547), Amount 0 … 1 at 0.5, Most change 1 … 12 dB at 6 (0.455); each at its default, so no value arc, as today; the kit's default notch (kit/knob.rs paint_track: at a default that is not an end) on all four knobs, white over the skirt's scale; Most change «+6.0 dB»; true peak «0.9 dBTP» as today; Reference playback as today: Its own playhead lit, Ahead by, Loop start and Loop end 0.0 s; the overview with no loop, the playhead at the end of a 0:12 reference, its beat drawn as today's overview shows it (28 hits, a quieter bar mid-way), the axis 0:00 … 0:12; three reference keys (1 lit), «Finished master · 0:12 · −13.8 LUFS»; the blind test in today's state: A lit (the mix heard), B and X unlit, both answers, New test, and the start line (en and es from the locale); the score and its lamps stay on B; «Tonal resolution» / «Resolución tonal» printed before Thirds / Sixths; viewed whole in Slate, Paper and Night; measure2 in the three: covered none (12 766 data points; Night 14 906); smallest text 11 px; knobs 48 / 49.4 px visible, the selector 109.2; densest 200 × 200 the mix tower, 48 items against a median of 8; contrast 45 pairs × 3 themes, text ≥ 4.89:1, marks ≥ 3.65:1, none below the bar |

What is left:

- kept from the approved direction, on purpose: Match, Measured over and Playback as lamp keys (today stepped knobs) — every choice in view; Ahead by, Loop start and Loop end as value fields (today knobs) — seconds over ±600 s and 0 … 3 600 s read better typed or dragged, the loop also dragged on the overview
- the balances' scale −10 / −25 / −40 dB (today 0 … −40 by 10) and the difference ±6 dB (today ±12): the match EQ's most change is 6 dB and the demo's difference stays within ±5.5; the dynamics drawn on each tower's scale instead of today's histogram (approved)
- the demo's spectra are drawn from the DSP's laws, not today's demo file: the shapes differ from today's curves, the readings are today's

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
| 7 | 5 5 4 5 5 | 9.6 | the review missed it (the coordinator, 2026-12-21): today's Macros and Modulation cards each have a ••• menu in their heading and neither board drew it, though pass 4 called the inventory complete; both are back as three round dots on a small key under each band's name (the name raised to make room), on A in the three themes and on B; the dots are a contrast pair |
| 8 | 5 5 5 5 5 | 10.0 | the modulation rings back (coordinator, 2026-12-21), today's violet at today's extents: Contact, Decay, Body mix, and Position along its own dimension line, from the strike to 50 %; on the plan's light paper it takes the light theme's violet (≥ 4.1:1; on the plate ≥ 4.6:1); every knob at its real turn and default from inst/fides.rs: Contact and Decay had their value arcs drawn from zero, Contact and Release pointed wrong; the kit's default notches back; Release reads 60.00 s as today; the sources' colours on Paper are today's darker ones: ours were 1.5–2.8:1 on the white chips and were not in the pairs; now they are; at 2×: the grid lines broken round «0.24 s» and «1.4 s», which they ran through; the Body wells lifted off the card's bottom edge |

What is left:

- the 13 sources stay 7 + 6: one row would need chips 27 px wide, too narrow for «PRESS» at 11 px
- the mallet's stick crosses the start of Position's ring: the ring starts at the strike, where the stick leaves
- for code: turning the lamp on picks the last body (Guitar if none); BodyKind::None is the lamp off; a ring on Position must follow the strike as it is dragged

### Fractus

- **Fault today:** a clear sequencer (ten lanes, one per module) with a grain cloud beside it, but the controls are tiny and live on four pages of cards: to touch the throw or the gate you hunt for its page; the cloud hides half its knobs
- **A «Pistas»:** «Lanes»: the lanes are the unit and its index, on today's scope glass (a metal bezel with a screw in each corner, its title and the grid's reading engraved on its strip, the dark teal glass, a faint graticule, the diagonal sheen); ten lanes in the DSP's order, each block as tall as its amount, its start notched, its amount and chance written when not whole (a dashed edge when not certain); the lane sounding now lit, the playhead's column lit and only the step playing bright; under the pads an LED per step and the counter; at each row's end the lane's main setting in a well (note value, interval, bits …) so each lane says what it does; a lane's name opens its module: the deck's second row is the picked lane's module (no pages: the lanes are the tabs) beside the picked block (Amount, Chance) and Joins and Seed; the first row is the whole (Grid, Playing, Output, Mix the hero); the cloud keeps its column: grains as lenses as long as their size on a pitch × time scope, grains sounding and position read at its top, the pitch the grains may take and the spray as bands, each sounding pitch at its row's end, the size as a bracket, Freeze on the bezel, and under it CLOUD (its five knobs in one row) and GRAINS (two rows of three: pitch, the grain), all in sight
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
| 7 | 5 4 4 4 5 | 8.8 | Review (the coordinator, 2026-12-21): A against today's 200 % shot, mark by mark. Missing or wrong: the default notch on the cap knobs; the blocks' amounts written (65, 40, 50 · 75 % chance, 80, 90 %), their start notch and the chance's dashed edge; the lane sounding now lit (REPEAT) apart from the lane picked (its bar); the playhead's column lit and only the step playing bright (the whole repeat block was); the LED per step and the counter under the pads; the bezels' titles and the grid's reading «Step 1/16 · Bars 1 · Swing 0 %»; the cloud's «Grains sounding 12», «Position 700 ms», the size bracket «Size 110 ms», the pitch band, the grains' pitches and its locale words («Two seconds back», «Now»); First key a knob, not a well; Crush's rate turned at 0.60 for 6 kHz (the log law gives 0.66); Spray at 550/2000 (its range is 0…1000 ms); Position, Spray and Size arcs from the minimum (defaults 120 ms, 60 ms, 90 ms); the cards' words «Jump», «Slice», «Sweep from/to/curve», «Warble» where today's say «Interval», «Reverse slice», «From», «To», «Curve», «Classic warble» |
| 8 | 5 5 5 5 5 | 10.0 | the cap knobs carry today's default notch (a bright tick past the scale); every turn and arc checked against cantus-core's ranges and defaults (step 0…6 from 3, bars from 1, swing/mix/clevel, out ±24, key 0…127 from C3, xfade 0.5…10 from 2, seed, rsize … wlvl, krate 100…48 000 log from 6 kHz, cpos 0…2000 from 120, cspray 0…1000 from 60, csize 5…500 log from 90, cdens 1…200 log from 24, cpitch, crand, cscale from Chromatic, cspread, crev, cwin) — Crush's rate, Spray and the cloud's three defaults corrected; First key a knob (C3) as today; the lanes: the bezel's strip engraved «The lanes, in time with the song» with «Step 1/16 · Bars 1 · Swing 0 %»; each block's start notched in white, its amount and chance written when not whole (over it where the cell has room, inside it in the dark when not), the gate's chance a dashed edge; REPEAT, sounding now, lit pink, the throw (picked) marked with today's bar; the playhead's column lit, only step 15 bright; under the pads a square LED per step (15 lit) and the counter «15 / 16»; rows 34 → 32.6 px to make room; the cloud: its title and Freeze on the bezel's strip; «Grains sounding 12» and «Position 700 ms» at its top; the pitch the grains may take (+7 ± 12: −5 … +19) and the spray as bands; grains as today's lenses, as long as their size (110 ms), a dot at their middle; each sounding pitch (−5, 0, +7, +12) once at its row's «now» end; «Two seconds back», «Now» and the size bracket «Size 110 ms» under it; «st» on the axis; the cards' words as today's (fractus.l.*): Interval, Reverse slice, From, To, Curve, Classic warble; B's cards had every knob at half a turn, now at their values and defaults; re-measured in Slate, Paper and Night: covered none; smallest text 11 px; 26 cap knobs 40 px, Mix 48 px; densest 200 × 200 44 items at (220, 138) against a median of 14.5 (the names and the step grid, earned); contrast 150 pairs, none under; the Spanish, filter and pitch boards fit |

What is left:

- kept on purpose, the approved direction: the four pages give way to a lane's name opening its module (owner-approved 2026-12-21); today's keyboard «The keys that play the lanes» is each lane's key beside its name; the row-end wells and the cards' value arcs are A's own
- kept on purpose: the grains' pitches once per sounding pitch at the row's end, not a chip over every grain (today's chips sit on the grains and on each other); the blocks' words in the cell's room or inside the block, not on chips over the block's top
- kept on purpose: the key reads «Freeze» (its control's name, fractus.l.freeze) with its lamp for the state, where today's writes «Frozen»
- code: the counter in today's seven-segment painter (drawn here in the mono)
- code: the cards' labels are the locale's fractus.l.* words; the long fx.fractus.* names stay for tooltips and automation lanes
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
| 6 | 5 5 4 5 4 | 9.2 | the review missed it (the coordinator, 2026-12-21): today's Macros and Modulation cards each have a ••• menu in their heading and neither board drew it, though pass 4 called the inventory complete; both are back as three round dots on a small key under each band's name (the name raised to make room), on A in the three themes and on B; the dots are a contrast pair |
| 7 | 5 5 5 5 5 | 10.0 | the modulation rings back (coordinator, 2026-12-21), today's violet at today's extents: Hardness, Drive, Depth (≥ 5.7:1 on the rail); every knob at its real turn and default from inst/epiano.rs: Decay, Rate, Dynamics and Gain pointed wrong; the kit's default notches back; the close-up's lower lead line clear of «pickup» and «+0.60 mm»; «swing» moved off the axis's «mm»; the sources' colours on Paper are today's darker ones: ours were 1.5–2.8:1 on the white chips and were not in the pairs; now they are; B: the pickup's readout moved off the curve that ran through it; two of today's readouts were missing and are back: 261.6 Hz beside C4, and the swing's ±1.60 mm |

What is left:

- nothing I know to change: both full boards read at 100 % in three themes and every label at 2×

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
| 6 | 5 5 4 5 5 | 9.6 | Review by the coordinator, 2026-12-21: A against today's 200 % shot, mark by mark |
| 7 | 5 5 5 5 5 | 10.0 | every turn from cantus-core (pads_field.rs PadField::info, the kick): Tune −24 … +24 st at 0 (0.5); Decay 0.02 … 4 s log at 0.36 (0.546); Level −24 … +12 dB at 0 (0.667); Pan 0.5; Pitch drop 0 … 48 st at 15.5 (0.323); Pitch fall 5 … 400 ms log at 40 (0.475); Click 0.35; Start phase 0 … 90° at 0; Tone 300 … 8 000 Hz log at 2.40 kHz (0.633) from its 1.8 kHz default (0.546) — the only arc, as today; Attack, Hold 0; Curve 0.5; Cutoff 20 Hz … 20 kHz log at 1 kHz (0.566); Resonance 0.1; Env → cutoff 0.5; Transient, Sustain 0.5; Drive 0.2; the kit's default notch on every knob whose default is not an end (Start phase, Attack and Hold have none, as today), dimmed on the off Filter; «+ Pad ▾» a menu as today; «0.0 ms»; «0°»; viewed whole in Slate, Paper and Night; measure2 in the three: covered none (9 031 data points; Night 10 103); smallest text 11 px; Tune and Decay 68 px visible, 44 and 40 px the rest; densest 200 × 200 24 items at Character against a median of 13; contrast 32 pairs × 3 themes, text ≥ 6.17:1, marks ≥ 3.29:1, none below the bar |

What is left:

- kept from the approved direction, on purpose: the pitch axis 20 Hz … 2 kHz for a voice with a pitch (today 20 Hz … 20 kHz, labelled 50 … 10k); the choke group in the orange second voice (today a blue chip and dashed links), as the review asked; the pads in two rows of eight in the kit's order (today a 4 × 4 grid from the bottom); the 808's bracketed legends in condensed capitals (today a bar and sentence-case labels)
- today's «HIT» section title is not printed: the VFD has no head room under the header, and its readout names the voice and its pitch
- Pitch fall stands left of Pitch drop so that Pitch drop meets its P handle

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
| 8 | 5 5 4 4 5 | 9.2 | Review (the coordinator, 2026-12-21): A against today's 200 % shot, control by control and mark by mark — the 10 withdrawn |
| 9 | 5 5 5 5 5 | 10.0 | the kit's notch at each default that is not an end (cantus-core/src/fx/rota.rs): Horn slow 40.32 of 20…80, fast 423.36 of 300…500, Drum slow 36, fast 357.3 of 250…450, Ramp 1.00 × (log 0.25…4, the middle), Angle 120 of 0…180, Distance 60 cm (log 10…300), Balance and Output 0 of ±; arcs only away from the default — Mix 100 % from 0 (its default), Output +3.6 from 0; B's dials the same (they drew arcs from 0 at their defaults); the rings «10 cm», «30 cm», «100 cm», «300 cm»; «ANGLE 120°   DISTANCE 60 cm» under the glass's front, names and values; «Switched by notes» over the rocker; «Ramps: speed since the switch» as the panel's title; measure2 in Slate, Paper, Night: covered none; smallest text 11 px; knobs 40–56 px, the rev counters 160; densest 200 × 200 the Ramp knob and its times (25 against a median of 6.5) — earned; contrast 72 pairs, none under; Spanish all fit |

What is left:

- kept on purpose: the board's moment is 1.5 s after Slow (horn 44, drum 144 rpm, the dots on the ramps mid-way) where today's shot has both settled (40 / 36 rpm, the dots at 10 s): the approved direction shows the ramp working; in code the readings are the engine's
- kept on purpose: today's top-right «HORN 40 rpm · DRUM 36 rpm» is the two rev counters
- kept on purpose: the cut-away cabinet (a picture, no control) is B's hero, as approved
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

## Built (23–27/12)

Built the way batches 2 and 3 were (`docs/round51/faces2.md` and `faces3.md`, «Built»): the
approved A is the unit's default face, the face it replaces kept as *Classic* in the ⋯ menu, the
kit only, every ink from `kit/skin/boards_<unit>.rs` (`gen_rust2.py --from r51faces4`; a colour
named after a Rust keyword takes `_c`), every knob through the kit's cell, hover help, both
locales, displays stopped at rest, an e2e test through `CantusApp::assemble` and the real engine,
a `faces_words_fit` entry, the display checker at 0 findings, a sheet in `docs/round51/faces4/built/`.

| Unit | Face (code) | Sheet | C P K D L | /10 |
|---|---|---|---|---:|
| Comprimo | `views/comp_editor/paper.rs`, `paper_chart.rs`, `paper_deck.rs`, `paper_key.rs` (window 1260 × 780) | `built/comprimo.jpg` | 5 5 5 4.5 5 | 9.8 |
| Multiplex | `views/fx/multiband_curtains.rs`, `multiband_glass.rs` (window 1040 × 640) | `built/multiplex.jpg` | 5 5 5 5 4.5 | 9.8 |
| Comparatio | `views/fx/comparatio_difference.rs`, `comparatio_glass.rs` (window 1400 × 900) | `built/comparatio.jpg` (+ blind test, loop) | 5 5 5 4.5 5 | 9.8 |
| Fides | `views/inst/fides_plan.rs`, `fides_plan_paper.rs`, `fides_plan_marks.rs` | `built/fides.jpg` (+ string, bell, pan) | 5 5 5 5 4.5 | 9.8 |
| Fractus | `views/fx/fractus_lanes.rs`, `fractus_deck.rs`, `fractus_cloud.rs`, `fractus_parts.rs` (window 1340 × 720) | `built/fractus.jpg` (+ filter lane, Spanish) | 5 5 5 4.5 5 | 9.8 |
| Lamina | `views/inst/epiano_tine.rs`, `epiano_tine_glass.rs` | `built/lamina.jpg` (+ reed, far gap, centred pole) | 5 5 5 5 4.5 | 9.8 |
| Pulsus | `views/pulsus_editor_face.rs`, `_vfd.rs`, `_keys.rs` | `built/pulsus.jpg` (+ snare, low tom, open hat) | 5 5 5 5 4.5 | 9.8 |
| Rota | `views/fx/rota_moon.rs`, `rota_glass.rs` (window 1260 × 700) | `built/rota.jpg` (+ Fast, brake) | 5 5 5 5 4.5 | 9.8 |

- **Comprimo** — paper and needle: the chart recorder (history columns, IN/GR/OUT and held
  peaks from the meter Classic read), the backlit VU with the classic ballistics and the real
  output over lamp, the transfer as set and as the feedback detector really settles («feedback:
  really N:1»), the burst (`step_response` through the real DSP), the key source and key-EQ paper
  with its band row; Dynamics, Time, Style and engine (an engine knob makes the style Custom in
  one step), Output; GR now / 10-s average / peak, crest in→out, auto gain, M/S/I loudness from
  the existing telemetry. Classic's gestures are shared, not copied (`history::gestures`,
  `transfer::curve_gestures`, `key::key_eq_gestures`). The warm editor frame costs 122
  allocations (Classic 191, limit 200). Left: the edited style's mark is upright (the kit has no
  semi-bold italic; a new font asset and its notice would be the owner's call); the demo's history
  and burst are the real DSP's, denser than the board's drawing.
- **Multiplex** — the curtains: every control of the old band editor (mode, slope, listen, key;
  per band on, solo, mute, place, key, free key, Remove; the 13 band knobs; Output) on one glass
  where thresholds, gain dots, crossovers and the free key's ends drag, a click selects, a
  double-click splits; the curtain's hem is the DSP's own `response_part_db` for mid and side,
  the hold line the band's gain plus the deepest telemetry gain of the last 2 s (the owner's
  pick, replacing the history lanes); the transfer's points drag. Classic's meter and spectrum
  falls now run on the frame's clock (deterministic rest). Left: the hem is the device's real
  Dynamic-mode response, not the board's idealised sum; band 4's «side» pill drops at 75 %; the
  Spanish «Liberación»/«Anticipación» sit 5 px apart (the board measured 9).
- **Comparatio** — the difference: the towers (short-term large, the level column on the LUFS
  scale, the short-term histogram as time at each loudness, the integrated line, eight readings,
  «never changed»/«hidden» and the match line), the hero glass (both tonal balances, the
  difference filled rose/blue from zero, the match EQ's suggestion, the stereo band by band with
  correlation needles, Thirds/Sixths), every Classic control (Match, Measured over, Playback,
  Offset, Crossfade, Amount, Most change, Ahead by, the loop, the blind test A/B/X with its score
  and chance, the memories, Load reference, Send to Aequalis, a file dropped on the console). At
  rest it hashes only what it shows (the «seconds measured» counter keeps counting while a stopped
  song's blocks run). Left: the column shows the momentary as today's face did (the board drew the
  short-term); the curves end at the analyser's top band (~16 kHz); the new face wears Walnut only
  (Ivory and Broadcast colourways stay on Classic).
- **Fides** — the plan: the resonator on plan paper with its first mode and inside nodes from the
  DSP's mode shapes (B under A), the exciter and the mic as drag handles with dimension lines and
  wells that are kit cells, the partials ladder from `fides::ladder` with the DSP's T60 law, drawn
  for the newest note (C4 at rest); the Exciter card (six templates, Contact the hero, the knob set
  following the exciter kind), Resonator (twelve templates, Decay the hero), Body (the lamp in the
  heading, six bodies), Output, macros, modulation chips, the keyboard that plays and lights. The
  ⋯ Keyboard / Macros / Modulation toggles fold the bands and the board closes over them. Left:
  Paper's 0.6-px grid is one pixel at half alpha; the other resonators' elevations follow the
  Marimba's style without a board of their own.

- **Fractus** — the lanes: ten lanes on the scope glass, each name opening its module below in
  place of the four pages (the owner's pick); blocks as tall as their amount, notched starts,
  dashed edges under 100 % chance, the playing step lit, the LED row and the seven-segment counter;
  each lane's main setting in a well at its row's end; the grain cloud's own glass with Freeze and
  all eleven cloud and grain knobs; the picked block's Amount and Chance; all 47 parameters
  reachable. Left: the spray band drawn from the position to position + spray (the DSP's law, the
  board drew ±spray/2); grain lenses one height (telemetry carries no level per grain).
- **Lamina** — the tine and its pickup: the tine's (or reed's) length for the key, the first
  mode's swing ×5, the flux (or capacitance) curve, the output cycle and its five harmonics (a DFT
  in the UI), the dampers' curve — all from the DSP's laws; the key, velocity, swing, pedal and
  dampers from the existing telemetry; the pole piece drags for offset and gap, the lift point
  along the pedal graph; the reed engine and far settings drawn in the same style.
- **Pulsus** — the hit at the centre: the pad rendered through the real DSP with its envelope and
  pitch on a log axis («Kick · 43.7 Hz = F1 +0 ct»), handles A/H/D and P/T on the rails (a drag now
  moves by how far the handle moves — it fixes the old absolute D drag that ran away), Tune and
  Decay heroes with leads, Character for every voice, the keys with choke buses, FX chips, mute and
  sample drop, the legend line with the kit's model and Add insert. Fixed on the way: Pulsus's ⋯,
  kit and size menus closed on the click that opened them (`popup_pass`).
- **Rota** — the half moon: the switch (left/middle/right sets the speed, following the unit as
  notes throw it), the rockers, eleven numbered dials; rev counters on a log 20…500 rpm scale with
  the telemetry's needles, the cabinet from above with the drum's fan and the horn's ghosts swept in
  the last 0.1 s at the engine's angles and the microphones as drag handles, and the ramps on the
  DSP's lag law with «now» read back from the rotors' rpm. Left: the rotors stand at their real
  angles, not the board's pose; the dial bodies take a vertical gradient (the kit has no
  disc-clipped radial); Cherry and Black stay on Classic.

**Every face of this batch** sits about 5 points higher than its board: the app frame's header is
33 points where the boards' shell was 38 — one shared offset, not a face's layout.

**Shared, since batch 3:** IBM Plex Sans SemiBold Italic (the published file, unmodified — the
OFL's reserved name «Plex» rules out a subset; `Weight::SemiBoldItalic`, notices regenerated,
`font_coverage` holds it) for Comprimo's edited-style mark; `Tile::Speck`, a kit speck texture
(round flecks 0.25–0.75 pt, stored as one 96² tile at 1 px/pt) measured against the atlas with
`tests/speck_atlas.rs`: the atlas got smaller (Phasis, Speculum, Flexus 63 % → 24 % of 512 rows at
1 px/pt; Discrimen no longer grows it to 1024²), meshes and allocations per frame unchanged — now
drawn on Phasis, Discrimen, Speculum and Flexus at each board's measured fine-detail contrast.
