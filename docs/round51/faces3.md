# Round 51 — the units' faces, third batch: Flexus, Saltus, Exemplar, Porta, Tonus, Culmen

**Branch:** `r51/faces` (design only, no Rust). **Status:** the owner approved direction A for all
six on 2026-12-20 («Sigue tus recomendaciones y mejora lo que mencionas»), Saltus's Octave keeping
its empty upper half as recommended. The improvements named then were made in one more pass each:
Culmen's brand plate removed (the Hear column on one grid), Saltus's small rings 40 → 48 px
visible, Porta's small knobs 38 → 44 px. The page for him is `docs/round51/faces3/preguntas.html`.
The bar is his: «buscamos un 10; aceptaríamos un 9 o 9.5 si y solo si no sabemos qué más
cambiar».

## What was looked at

These six are the next in the first batch's audit (`tools/design/r51faces/audit.py`): Flexus,
Saltus and Exemplar at 5.6/10, Porta, Tonus and Culmen at 6.0. Today's faces were shot with
`shoot_skins --drawn` (Slate and Paper, 100 % and 200 %) and `--drawn --night`, through the
build slot.

| Unit | Window | Skin kept (ADR 0074 sheet) | Main fault today |
|---|---|---|---|
| Flexus | 1000 × 640 | 70s stomp box, violet lacquer, CRT violet comb with the zero in lime, skirted knobs, bat toggles, badge, screws | the modulation family's silhouette («two cycles»); a comb that reads like noise; an Envelope card greyed most of the time |
| Saltus | 1260 × 800 | stage harmoniser at night: graphite anodised, chartreuse VFD (voice 1), lilac (voice 2), bodiless value rings, pills, printed legend | a vast, mostly empty display (a floating staff, arcs high over a dim keyboard); small knobs in four cards |
| Exemplar | 1040 × 680 | grey-violet anodised case, violet phosphor zones and waveform, teal loop points, value rings, pills | a grid of 24 equal small knobs for the zone; a cramped map; nothing leads |
| Porta | 1000 × 640 | mahogany door in a wooden case, LCD with a green (open) and amber (shut) pilot, soft rubber knobs, bat toggles, engraved name, screws | very dense: three LCD graphs compete with the wood, twelve small knobs, two lines of style text |
| Tonus | 1000 × 640 | vocal booth glass, magenta behind smoked glass, the pitch on chart paper, teal the sung pitch, soft knobs, lamps | the note panel floats; a cramped keyboard card and two small knobs; half the controls hidden behind «More» |
| Culmen | 1240 × 720 | mastering rack: deep sapphire lacquer, rack ears, VFD, LED-ring encoders, lamp keys, badge, wide light capitals | rich but cramped: three displays, a loudness table, two dense rows of small knobs |

## The way it was done

- The second batch's way (`docs/round51/faces2.md`), with its tools imported read-only:
  `tools/design/r51faces3/common3.py` keeps each unit's real shell (the header and footer from its
  200 % shot, halved; Exemplar's header is its 28-px title row) and redraws the body as SVG at the
  window's own size, rendered by Edge with the app's fonts.
- Each unit has A and B in Slate Lapis; the recommended one also in Paper and Night. Displays stay
  dark in every theme. Saltus's A is also drawn in its other three modes and Porta's A in its two
  other views.
- Each unit has `<unit>-sheet.jpg` (Slate today | A | B, then Paper and Night beside today's) and
  `<unit>-200.jpg` (crops of 2× vector renders).
- Each keeps its own skin and colours; no silhouette is shared with another unit or with the
  approved faces (ADR 0190).
- Builders drew in three forks (Flexus + Culmen, Saltus + Porta, Exemplar + Tonus); the review
  between passes, the calibration and the page are mine.

## The passes, the measure and the review

Scores use the audit's five lenses (C composition, P personality, K controls, D display, L
legibility and space; 1–5 each, /10 = sum ÷ 2.5), calibrated against the second batch (six at
10, Aula and Speculum 9.6) and the approved round-49/51 faces (8.4–9.2).

Every pass was measured with `tools/design/r51faces2/measure2.py` in Slate, Paper and Night
(`python common3.py <unit>`): no word or box over drawn data; every knob ≥ 36 px *visible*; no
text under 11 px; the densest 200 × 200 window judged earned or not.

**The review (mine, after the forks' first "final" pass).** All six measured clean, but at 100 %
I could still name changes, so each went through one more pass:

- **Inventory:** every control of today's face must be on the new one (ADR 0190's end-to-end test
  finds each). Culmen's A had lost the per-band Stereo / Mid / Side choice and showed no band
  on/solo; Porta's key-filter slope was only a readout; Exemplar's SOFT and FIT were not found;
  Tonus's A4 and Transpose read as printed text, not fields.
- **Words that earn nothing:** Flexus's «The LFO sweeps the comb.», Culmen's «SELECTED», Saltus's
  voice captions repeating the strips' level and balance, Porta's «RANGE 40 dB» repeating its
  knob.
- **Pictures:** Flexus's trail read as glare; its Night was Slate a step darker; Tonus's chart
  spent two octaves of paper on a sung range of one; Exemplar's inspector read a little like a
  form.

The rows after the review are each unit's last passes.

<!-- generated by doc3.py: start -->

### Summary

| Unit | Today | Pick | Final | C P K D L | Passes |
|---|---:|---|---:|---|---:|
| Flexus | 5.6 | A | **10.0** | 5 5 5 5 5 | 4 |
| Saltus | 5.6 | A | **10.0** | 5 5 5 5 5 | 7 |
| Exemplar | 5.6 | A | **10.0** | 5 5 5 5 5 | 6 |
| Porta | 6.0 | A | **10.0** | 5 5 5 5 5 | 6 |
| Tonus | 6.0 | A | **10.0** | 5 5 5 5 5 | 6 |
| Culmen | 6.0 | A | **10.0** | 5 5 5 5 5 | 5 |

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

### Flexus

- **Fault today:** the modulation family's silhouette: «the wet against the dry over two cycles» (two LFO cycles again), a «comb now» that reads like noise, three cards to choose the sweep and an Envelope card greyed most of the time; small knobs in four cards
- **A «Abanico»:** «Fan»: the tube between two knobs — one CRT, x the wet's delay against the dry (through zero −5 … +5 ms, the lime zero line), y log frequency; the notches a fan f = (2k−1)/2|τ| rushing up at zero (the jet), the reach shaded, the needle now with three fading ghosts, its notches lit and their spacing printed, the peaks the feedback rings dashed between them; Depth and Feedback flank it as heroes; one deck: Sweep led by a 3-way bat toggle showing only the live controls, Path (through zero, invert), Mix and Output
- **B «Dos cintas»:** «Two tapes»: two reels, a thumb on the second's flange, the gap the delay; a small comb; four knobs
- **Why A:** A shows exactly where the notches fall and why zero sounds like a jet, and drops the greyed card; B's reels are decoration

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 4 | 8.0 | First drawing: the fan on one CRT between Depth and Feedback; the deck below with the Sweep section led by its 3-way bat toggle |
| 2 | 5 4 5 4 5 | 9.2 | the direction words on a row of their own under the ms axis («← the wet ahead of the dry», «the wet behind the dry →»); «0 · dry» moved to the axis, in lime, under its line; the fan clipped at 20 kHz (no tips past the glass) and thinned to 20 curves; lit dots only for the audible first notches; the gutter's «…» dropped; bat words set 34 px from the nut, the chosen one lit and marked by a lamp; the badge a riveted nickel maker's plate (FLEXUS, through-zero flanger), nothing to press; an off knob keeps its lit rim (its colour dimmed, not its opacity): Delay 48 px visible; measure2 in Slate, Paper, Night: no word or box over data; knobs 88/88 heroes, 64 Mix, 60 Rate, 48 the rest; smallest text 11 px |
| 3 | 5 5 5 5 5 | 10.0 | the Sweep section drawn in all three positions of its bat: LFO (Rate, Clock, Shape, Stereo phase), Envelope (Attack, Release, Sensitivity — shown on the 200 % sheet), Manual (Position); the middle position seen end-on; the line under the bat is the mode's own words (flexus.words.*); the trail a soft gradient behind the needle; the fan 14 curves, faded by order; Feedback drawn: the peaks between the notches (k/|τ|), three dashed rose curves whose brightness follows the feedback, legended «Peaks: feedback +40 %»; the reach is named under Depth («Reach ±4.0 ms round the dry») — each hero now draws on the tube; a fine silver flake in the violet lacquer (the 70s pedal's paint), fainter on Night where it read as dust; Night's badge a darker nickel; Delay's word at full contrast while its knob recedes; Spanish measured: the title row is 539 of 572 px with «EL PEINE Y SU BARRIDO», «Picos: realim. +40 %» and the reading; every label fits its slot; measure2 in all three themes: covered none, smallest text 11 px, knobs 88 / 88 / 64 / 60 / 48 / 48 / 48 px visible; densest 200 × 200 = 16 items (Depth: its name, knob, scale, well and the reach line) against a median of 5.5 — earned, one hero and its scale |
| 4 | 5 5 5 5 5 | 10.0 | the white gradient trail replaced by three ghost needles 0.28 ms apart, fading 34/20/10 % — where the needle just was, nothing that reads as glare or a selection; the loose sentence under «Sweep by» dropped in LFO and Manual (the lever says it); kept only in Envelope, where «Playing harder sweeps further» says what the lever cannot; Night its own: a deeper lacquer (#120a1a → #0a0510, plate #0f0816) and the phosphor blooming on the fan, the needle and its lit notches (SVG blur 3.2 here; the kit's glow rings in code); measure2 and the contrast pairs re-run in Slate, Paper and Night (numbers in the report) |

What is left:

- nothing on the board I would change; for the kit: Night's bloom drawn with the glow rings and diffed, and the Spanish title «EL PEINE Y SU BARRIDO» (the English one would not fit in Spanish)

### Saltus

- **Fault today:** a vast, mostly empty display (a floating staff, arcs high above a dim keyboard); small knobs in four cards at the foot
- **A «El salto»:** «The leap»: a big keyboard across the screen, the notes heard lit; each voice's leap arcs from every note heard to where it lands — over the keys going up, under them going down — in the voice's colour, as thick as it is loud and named on the glass; heights adapt so a third reads like an octave; a strip per voice (Interval the hero ring with its printed scale; Fine, Level, Balance); each mode re-lays the same face (Harmony: scale dots and a degree ruler; Octave: three levels and the style; Pedal: heel-to-toe travel under the keys); Harmony's key, scale and source as menus on the glass; modes as the screen's pills; Sound (Engine, Formants, Throat, Reference A4) and Mix the same calm row on every mode
- **B «El pedal»:** «The pedal»: the pedal mode's treadle from the side as the hero over a printed interval scale; a smaller keyboard with its swept arc; the rest in a panel
- **Why A:** A shows what Saltus does in every mode and sets each voice beside its picture; B serves the pedal mode only

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 5 4 | 8.4 | First board: the keyboard across the screen, voice 1 over it and voice 2 under it, a strip per voice beside its half, Sound and Mix at the foot; the board shows «Octaves both ways» (both voices sound), the header's preset field painted to match |
| 2 | 5 4 4 5 4 | 8.8 | Foot re-balanced: Engine with each latency in its pill, Formants, Throat; Mix holds Dry and Output only; Each strip carries its voice's colour stripe; each voice named in the glass's corner beside its arcs; The chosen mode explained on the glass's top row; HEARD readout; Arcs taller; Interval ring gets its printed ±24 scale |
| 3 | 5 5 5 5 4 | 9.6 | Lit keys carry their note names; C named on every octave; black keys lit by their lower edge; Faint VFD mesh and a reflection on the glass; Octave ticks on the hero ring; ±24 set outside the ends; label air (gap 30); True minus everywhere; Ring tracks lifted to 3.4–3.8:1 in the three themes |
| 4 | 5 5 5 5 5 | 10.0 | A leap's side follows its direction, its colour says whose; each side's largest leap fills its half (a third reads like an octave); Harmony board: both leaps over the keys, the scale dotted on its keys, a DEGREES ruler counted from the note heard, heroes in degrees ±14, foot with Counts in / Key / Scale; Octave board: both leaps under the keys weighted by level, strips Below (One down hero, Two down) and Above (One up, Octave style); Pedal board: the leap as far as the pedal is pressed, the whole travel dashed, a heel-to-toe ruler under the keys; strips Pedal (Position hero, Heel, Toe) and Played by (choice, its line, Notes from, Glide); Footer latency follows the board's engine (Octave 0 ms, Pedal 2.7 ms) |
| 5 | 5 5 5 5 5 | 10.0 | Re-checked at 100 % and 200 % in Slate, Paper, Night: nothing over data, no text under 11 px, every knob visible (heroes 94, small 40), densest spot (a strip's Fine/Level/Balance row) earned |
| 6 | 5 5 5 5 5 | 10.0 | Review pass: the glass's voice captions keep only name and interval («Octave up · +12 st»); level and balance live in the strips alone; Inventory against fx/saltus.rs, every one of its 29 parameters on a board: Reference A4 added to Sound (ring and well, 415–466 Hz); Harmony's Counts in / Key / Scale moved onto the glass as menus so Sound and Mix are the same row in every mode (Engine now reachable in Harmony too); Harmony and Pedal footers show 2.7 ms (Mono); Measured again: all four boards × three themes, nothing over data, smallest text 11, knobs ≥ 40.4 |
| 7 | 5 5 5 5 5 | 10.0 | The owner approved A on 2026-12-20 and kept Octave's upper half empty at «One up» 0 %; The strips' small rings (Fine, Level, Balance; Octave's Two down, Pedal's Heel and Toe) r 19 → 23: visible 40.4 → 48.4 px in Slate, Paper and Night (rim ≥ 1.4:1), so they read beside the 94-px hero; the small row starts 6 px higher and its label sits 20 px over the ring (was 22) — the wells end 5 px inside the strip; Measured: all four boards × three themes, nothing over data, smallest text 11, densest window unchanged (21 against a median of 2.5, a strip's three cells: earned) |

What is left:

- Nothing more known to change on the board; in code, Night's glow drawn with the kit's rings and diffed

### Exemplar

- **Fault today:** a dense grid of 24 equal small knobs for the zone, a cramped map, a narrow sample and seam, small type everywhere; nothing leads
- **A «Estación»:** «Station»: the key × velocity map the hero over a real keyboard — zones as lit violet plates, the chosen one's key and velocity edges as handles and its root marked on the keys; under it the zone's sample (S/E, the teal loop and its fade) beside the seam magnified with its error; a calm inspector — Tune, Gain, Pan as rings, the rest as named rows in five groups; macros and modulation sources at the foot
- **B «Rack»:** «Rack»: a 90s rack sampler — a wide LCD with the map in pixels and the zone as pages, soft keys, a data wheel, a keyboard
- **Why A:** every number sits where its effect is seen and the rest reads as rows; B hides the zone in pages

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 4 | 8.0 | First board: the map the hero with handles, the sample and seam under it, an inspector of rings and named rows, macros and sources at the foot |
| 2 | 5 4 5 5 4 | 9.2 | S and E flags over the sample, L and R under it on the loop band: no flag on another; the axis below them; the seam's reading one unit: JOIN … −27.5 dB; Macros: each ring (39 px visible) with its name over it and its value beside it; Sources at 11 px in two rows inside their panel, coloured by family; Grips drawn on the zone edges they move, as Delay's and Phasis's handles sit on their curves (measure2 had counted them as boxes over the edge) |
| 3 | 5 5 5 5 5 | 10.0 | The phosphor windows carry faint scanlines (the workstations' CRTs) and the case a finer, visible grain: the skin reads at 100 %; The toolbar without its loose «Files» word (Import and Export say it): Spanish now ends at 1 002 px of 1 040; Each zone's root a teal mark on its plate's foot (the pad's, outside its keys, on the keyboard): how far each sample is stretched, at a glance; «▲ Root» in the map's head; The zone's loop settings (Mode, Direction, Fade) joined the inspector; fades as in · out pairs — the columns now balance (10 rows | 11 rows); Spanish rows measured: with the locale's short forms (Seguim., Ent. vel.) every row fits its 171-px column |
| 4 | 5 5 5 5 5 | 10.0 | Measured (measure2) in Slate, Paper and Night: no word or box over data (12 837 data points; the grips sit on the edges they move); smallest text 11 px; every ring's disc 39 px visible (Tune, Gain, Pan, both macros; the value ring round it 50 px); densest 200 × 200: the tool counts the keyboard's 99 keys as boxes (46 items); without them 26 items in the inspector's rows against a median of 12 — the zone's exact numbers, the table the map's shapes pair with (TX16Wx's way, today's behaviour), earned; Judged at 100 % and 200 % in the three themes beside Delay and Translatio: nothing touches, the map leads, the sample and its seam read as one instrument |
| 5 | 5 5 4 5 4 | 9.2 | Review (the coordinator, 2026-12-20) — row 4's 10 withdrawn: against today's Edit view, SOFT (silence softly) and FIT were missing; Follow was a printed Off; ranges (keys, velocity, random, round robin) read as one printed span, not their two controls; the inspector read a little like a form |
| 6 | 5 5 5 5 5 | 10.0 | Inventory checked against today's Edit view, all on A: Root, Low/High key, Low/High velocity, Key track, Group, Delay, Tune, Gain, Pan; VF in/out, Key fade in/out, RT decay; Round robin and its length, Random from/to, Exclusive, Silenced by, Keyswitch, Low-pass; the trigger menu (Note on), Follow and Soft as lamp keys, Remove; Fit (new, in the map's head), Drum rows, Export SFZ, Import, By note / In order, Draft … Best, and Play / Edit / Matrix in the shell; plus the loop's Mode, Direction and Fade; Every range is two wells with its word between (C0 – B0, 1 – 127, 0.00 – 1.00, 1 of 1); menus carry their chevron; every value a recessed well, its unit dimmed; Group names engraved in the accent with a printed rule to the column's end; one 26-px rhythm, 11 rows a column, 22 px between groups; Fades show a small ramp beside their in / out wells (the level across velocity, across keys; flat at 0, no fade), the way the map pairs shape and number; Spanish measured: the tightest row, Velocidad with its ramp and two wells, 168 of 171 px; Measured in Slate, Paper and Night: covered none; smallest text 11 px; every ring's disc 39 px visible; densest 200 × 200 without the keyboard's keys 35 items in the inspector against a median of 13 (was 26): the zone's whole inventory, which the review asked to keep on the face — earned |

What is left:

- Nothing more known to change on the board; in code: Fit is today's FIT, Follow and Soft today's lamps (rt_follow, offmode), the grips the map's drags; Spanish uses the locale's short forms in two rows; Night's bloom drawn with the kit's glow rings and diffed

### Porta

- **Fault today:** very dense: three LCD graphs compete with the wood, twelve small knobs in three cards, two lines of style text and three cards on top
- **A «La puerta»:** «The door»: one LCD, three lanes on one clock (the gain the door gives, the key's level with the open and close lines and the hysteresis between, the door's phase), the transfer and key filter as its other two views; the door's lamps (green OPEN, amber SHUT) over a gain meter; raised mahogany panels: Style (a stepped rotary and one line), the door (Threshold and Range heroes, Hysteresis, Ratio, Knee), Time, Key
- **B «La hoja»:** «The leaf»: a literal door swung open by the gain now, a history strip under it, the knobs at the right
- **Why A:** one picture read at a glance and two displays fewer with nothing lost; B's door says little

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 4 4 | 8.4 | First board: one LCD with gain, level and phase lanes, view tabs and soft keys; the door's lamps over a gain meter; four raised mahogany panels |
| 2 | 5 5 4 5 4 | 9.2 | Phase legend (Open, Hold hatched, Release) in the gutter beside its lane; Style's two lines say what the step does and how it detects; Bat toggle with a hex nut and its words at its ends; The lamps over a lit ten-segment gain meter; OPENS / CLOSES / RANGE named in the right gutter, the KEY readout on the tab row |
| 3 | 5 5 5 5 4 | 9.6 | Deck re-laid for Spanish: Style 206, the door 350, Time 206 (columns 102 apart), Key 186; inline wells 70; Threshold printed −80 / 0 (Range none: its words crowded Ratio); Night dims the LCD with its own darker inks; every pair ≥ 4.5:1 text / 3:1 marks in the three themes; State machine fixed: release ramps 160 ms to the range |
| 4 | 5 5 5 5 5 | 10.0 | Transfer view: in against out, open line on the diagonal, shut line Range lower, the jump up at the open line (solid arrow) and down at the close line (dashed), the band shaded, the key now a dot; words beside it say how to read the loop; Key filter view: the band the detector hears over the key's spectrum, HP and LP handles named, the parts it does not hear shaded; Both measured in three themes: nothing over data, smallest text 11, knobs ≥ 38 px |
| 5 | 5 5 5 5 5 | 10.0 | Review pass, inventory against fx/gate.rs (all 16 parameters on a board): Slope is a control (12 / 24 / 48 under HP and LP), no longer a readout; Opens on = Notes drawn (porta-A-notes): the middle lane shows the notes (a bar each, velocity as a stem), the Key panel becomes Notes (From track, Velocity, what a note does), no Learn / Hits / To MIDI clip keys; Range is the gain lane's handle (a square at its foot, named like OPENS / CLOSES), not a second readout of the knob; Transfer's gutter names the three handles (dot, ring, square) instead of repeating values; Ratio's readout dropped; OPENS above its line, CLOSES below: the two values no longer stack; Measured: four boards × three themes, nothing over data, text ≥ 11, knobs ≥ 38 |
| 6 | 5 5 5 5 5 | 10.0 | The owner approved A on 2026-12-20; the coordinator's last look: the small knobs were the batch's smallest (38 px visible); Time, Key and the inline Hysteresis / Ratio / Knee knobs r 19 → 22: visible 44 px in Slate, Paper and Night; Slope moved 8 px down to keep 9 px under the HP and LP wells; every word still inside its panel; Measured: four boards × three themes, nothing over data, text ≥ 11, knobs Threshold 82, Range 62, Style 48, the rest 44; the only discs under 36 are the OPEN / SHUT pilot lamps; densest window unchanged (26 against 7, Time and Key: earned) |

What is left:


### Tonus

- **Fault today:** the chart fills the window but the note panel beside it floats; a cramped keyboard card and two small knobs; humanise, flex, vibrato, formants, transpose and A4 hidden behind More
- **A «Cabina»:** «Booth»: the chart is the unit (sung teal, out magenta over note lanes); its left-edge keyboard is the per-note control (a lamp per key: target, removed, left alone) so the Notes card goes; targets, key and scale on the chart's head; a smoked-glass tuner window (the note big, a cents needle for sung and out, the shift, A4 and transpose); one deck: Retune (Speed the hero, Hard to natural; Amount), Expression, Vibrato (singer's and made), Voice; nothing hidden
- **B «Afinador»:** «Tuner»: a chromatic circle as the hero (scale lit, removed crossed, the needle on the sung note), a short pitch strip, the controls in one card
- **Why A:** the correction seen in time with every note one click away on its lane; B says less and leaves half the controls out

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 4 | 8.0 | First board: the chart with its keyboard as the per-note control, a tuner window, one deck |
| 2 | 5 4 5 5 4 | 9.2 | Targets (lamp keys), Key and Scale moved to the chart's head: what chooses the notes sits over the notes; the lane legend under the keyboard; the traces named by the tuner's swatches; The deck is only how it sounds: Retune (Speed hero 76 px, «Hard» … «Natural» printed at its ends; Amount 52 px), Expression, Vibrato (singer's, depth, rate), Voice (Formants keys, Throat); Tuner: ±50 at the ends only (the in-tune band marks 0); A4 and Transpose as its last rows; the note now points from its lane into the tuner |
| 3 | 5 5 5 5 4 | 9.6 | The tuner window lit: a magenta inner edge, the note's glow in every theme (stronger at night); Sheens as gradients (the hard-edged polygons showed at 200 %); Expression's knobs 90 px apart, Vibrato's 76 (Spanish short forms Prof., Velocidad fit); the head's gaps 16 px so «Menor armónica» fits |
| 4 | 5 5 5 5 5 | 10.0 | Speed's scale is its two printed ends (Hard, Natural) on the track: no tick under the title; titles of the two heroes up 4 px; Measured (measure2) in Slate, Paper and Night: no word or box over data; knobs visible Speed 76, Amount 52, the seven others 40 px (satin rim 1.4 px on the rubber); smallest text 11 px; the densest 200 × 200 is the chart's keyboard column (32 items against a median of 4): one key, its name and its lamp per lane — the per-note control itself, earned |
| 5 | 5 5 4 4 5 | 9.2 | Review (the coordinator, 2026-12-20) — row 4's 10 withdrawn: two octaves at 13 px a lane left much empty paper and drew the traces small; each key's lamp a small target; A4 and Transpose printed in the tuner, not fields |
| 6 | 5 5 5 5 5 | 10.0 | The chart shows C3 … G4 (the sung range, every pitch class in view) at 16 px a lane: the traces read a third larger, the lane names 11.5 px, the lamps 8.8 px across in a 72 × 15 key; The key column scrolls for the notes out of view: a cap at each end with ▲ / ▼ (the paper sheet grows 12 px either side to hold them, the time grid stays on the lanes); A4 and Transpose are recessed wells in the tuner (value bright, unit dimmed), the readings moved up to make room; legend, time row and deck re-laid 8 px lower; Inventory checked against tonus.rs: src, key, scale, speed, amount, human, flex, vib, vdepth, vrate, formant, throat, trans, a4 and n0–n11 are all controls on the face; Measured in Slate, Paper and Night: covered none; smallest text 11 px; knobs visible Speed 76, Amount 52, seven at 40; densest 200 × 200 the key column, 26 items against a median of 4 (the per-note control, earned; was 32) |

What is left:

- Nothing more known to change on the board; in code: the lamps' click / right-click as today's Notes card, the column's scroll (and it follows the sung note), the needle stops at rest (ADR 0106)

### Culmen

- **Fault today:** rich but cramped: three displays, loudness as a table of small numbers, two dense rows of small knobs (ten for the full band, seven for the brickwall), output and character in menus
- **A «Cumbre»:** «Summit»: the loudness first, top left, a tall column climbing to the target (the summit mark) with the integrated big, its verdict and Learn drive; beside it the gain over time the hero VFD (output over input, the brickwall marking each beat, the ceiling a line, a lane per band); three modules below — Brickwall (Drive the one big LED-ring hero, Ceiling, character as five lamp keys, the rest in a row), Bands (a module per band with its two-sided curve and reduction, the splits between; the selected band large with its thresholds, its ranges as limit lines to drag, every number of the curve in a well, Stereo/Mid/Side, and Knee, Attack, Release, Gain; on and solo lamps per band) and Hear — every control of today's face kept
- **B «Montaña»:** «Mountain»: the song's short-term loudness as a mountain with the target a flag; a console of four big encoders; the bands folded away
- **Why A:** A keeps everything in sight without crowding, Drive leads and the column says at a glance whether the target is reached; B hides the bands and the brickwall's work over time

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 3 4 3 | 7.2 | First drawing: the gain over time beside the loudness column, three modules below |
| 2 | 4 5 4 4 4 | 8.4 | the displays 306 → 282 px tall and the modules 322 → 346 px: every row inside its plate; STEREO LINK set above its pair with printed rules; the band row's name dropped — the ring and «Selected» under the Full module say whose numbers they are; the song drawn as beats over a bed (calmer, the brickwall catching each beat); the badge a sapphire enamel plate with rivets; small encoders 36 → 40 px |
| 3 | 5 5 5 5 4 | 9.6 | the loudness column moved to the top left — the summit is read first, the history beside it; Brickwall 470, Bands 488, Hear 198 px; the selected band drawn large on its own glass: both thresholds as handles, the ranges as dashed limit lines, «ABOVE −14 dB · 1.5:1» and «BELOW −36 dB · 1.6:1» as its heads, with Knee, Attack, Release, Gain beside it; the verdict shortened to «On target (+0.5 LU)» (ES 121 px), Learn drive key 104 px, the row's tracking .08 → .05 so «Anticipación» and «Liberación» keep 8 px apart; Night: the output's edge blooms like VFD phosphor; the badge's second line «MAXIMIZER» |
| 4 | 5 5 5 5 5 | 10.0 | today's controls listed from the shot and each found on A: target menu and its value (a new well beside the menu), Learn drive, Reset; the readouts Integrated + verdict, Momentary and Short-term (now as numbers too), Range, True peak, PLR, Input; the ceiling dragged on the history; the live True peak and Brickwall readings (in the legend row); band count (1/2/3 — today None/Two/Three, Spanish short «Una/Dos/Tres»), crossover way (its own menu), slope (four keys as today, named dB/oct), the splits; the selected band's Threshold, Ratio, Range above and below, Knee, Attack, Release, Gain, place; Output/1:1/Match, Delta, True peak, DC filter, Character, Dither, Noise shaping; Drive, Ceiling, Lookahead, Attack, Release, Fast, Slow, Clipper. The streaming rule under today's menu becomes its tooltip; the per-band place (Stereo / Mid / Side, fx.max.place) under the selected band's curve; an on lamp (power sign) and an S lamp on every band module's head (fx.max.on, fx.max.solo); «SELECTED» dropped — the lit frame says it; the FULL lane back under HIGH; the PREGUNTA answered in the face: Threshold, Ratio and Range above and below in six compact wells beside the curve (typed or dragged), the curve's handles and limit lines still drag them — no value hides behind a drag and no knob was added; the column's loose «−14» dropped (the scale prints it, the well holds it), so the verdict has its line; modules 104 → 86 px tall so each row of the band editor breathes; measure2 and contrast re-run in Slate, Paper and Night; the densest spot is now the Bands header (count keys, crossover menu, slope keys) with the eight on/solo lamps — 40 items against a median of 11, every one a control of today's face, earned |
| 5 | 5 5 5 5 5 | 10.0 | the badge removed (the header already carries the name; no new element in its place); Hear on one grid, 28 px between every item: Output / 1:1 / Match, Delta, True peak + DC filter as 32 px keys, then Dither and Noise shaping as capitals over 28 px menus; the first keys' tops on the band modules' (y 384), the last menu's foot on the Stereo keys' and the brickwall's wells' (y ≈ 678); measure2 and contrast re-run in Slate, Paper and Night (numbers in the report) |

What is left:

- nothing on the board I would change; for the kit: the band count keys read 1/2/3 here (Spanish «Una/Dos/Tres» short forms exist) — a wording choice for the code, not the board
<!-- generated by doc3.py: end -->

## Contrast and Spanish

- `tools/design/r51faces3/contrast3.py` checks every unit's `pairs()` in all three themes and
  writes `docs/round51/faces3/contrast.md` (text 4.5:1, non-text 3:1; «decor» listed, not gated).
- Every label was looked up in Spanish (`crates/cantus-ui/locales`) and measured at the board's
  size with the real fonts.

## Reproduce

```
shoot_skins <shots> --drawn flexus saltus exemplar porta tonus culmen
shoot_skins <shots> --drawn --night flexus saltus exemplar porta tonus culmen
set R51F3_SHOTS=<shots>  R51F3_WORK=<scratch>
python tools/design/r51faces3/<unit>.py         # boards and sheets, one unit
python tools/design/r51faces3/common3.py <unit> # measure2's checks, three themes
python tools/design/r51faces3/contrast3.py      # contrast.md
python tools/design/r51faces3/page3.py          # preguntas.html
python tools/design/r51faces3/doc3.py           # the generated tables in this file
```

## Built (22/12)

Built the way the second batch was (`docs/round51/faces2.md`, «Built»): each approved A is the
unit's default face, the face it replaces kept as *Classic* in the ⋯ menu (`unit_views`), the
kit only, every ink from `kit/skin/boards_<unit>.rs` (`gen_rust2.py --from r51faces3`), every
knob through the kit's cell, hover help on every new control, both locales, the displays
stopped at rest (ADR 0106), an e2e test through `CantusApp::assemble` and the real engine, a
`faces_words_fit` entry (Spanish and English at 75, 100 and 200 %), the display checker at 0
findings, and a sheet beside the boards in `docs/round51/faces3/built/`. No schema change and no
new command in this batch.

| Unit | Face (code) | Sheet | C P K D L | /10 |
|---|---|---|---|---:|
| Flexus | `views/fx/flexus_fan.rs`, `flexus_tube.rs` | `built/flexus.jpg` (+ Envelope, Manual, plain) | 5 4.5 5 5 5 | 9.8 |
| Saltus | `views/fx/saltus_leap.rs`, `saltus_glass.rs` | `built/saltus.jpg` (+ Harmony, Octave, Pedal beside their boards) | 5 5 5 5 4.5 | 9.8 |
| Exemplar | `views/inst/sampler_station.rs`, `_glass.rs`, `_rows.rs` | `built/exemplar.jpg` | 4 5 5 5 5 | 9.6 |
| Porta | `views/fx/gate_door.rs`, `gate_lcd.rs` | `built/porta.jpg` (+ Transfer, Key filter, Notes) | 5 5 5 5 4 | 9.6 |
| Tonus | `views/fx/tonus_booth.rs`, `tonus_chart.rs` | `built/tonus.jpg` (+ targets from MIDI) | 5 5 5 4.5 4.5 | 9.6 |
| Culmen | `views/fx/maximizer_summit.rs`, `maximizer_glass.rs`, `maximizer_deck.rs` (window 1240 × 720) | `built/culmen.jpg` (+ two bands, Delta on) | 5 5 5 4.5 5 | 9.8 |

- **Flexus** — the CRT «the comb across the sweep»: across is the wet's delay against the dry
  (−5…+5 ms through zero with the lime «0 · dry» line, else 0…5/10/15 ms), 14 orders of notches
  each side following the comb's real law `g_d + σ·g_w·z/(1−f·z)` (odd multiples of 1/2τ, or
  whole multiples with Invert or a dominant feedback), the fan's strength the real notch depth,
  the peaks dashed between them; the needle is the telemetry's `T_DELAY_MS`, held while the unit
  is silent (a stopped song's units still turn the free LFO); «Now +3.36 ms · a notch every
  298 Hz». The Sweep group shows only the live mode's controls (LFO, Envelope, Manual); Delay is
  greyed «Set by through zero». The static picture is baked once and replayed until the settings
  change. Left: the board's silver flake is the kit's `TolexFine` laid faint (no speck tile yet).
- **Saltus** — four modes each matched to its board. **New telemetry**: the chord the poly
  engine heard (engine slots 15–21, `cantus-dsp/src/saltus_chord.rs`, an iterative harmonic sum
  on the vocoder's last analysis, run only in `telemetry()` — output identical to the bit, a
  test holds it), so «HEARD A3 · C4 · E4» is real. Dragging a landing on the glass changes the
  interval. Engine pills (Harmony, Octave) and Formants/Throat (Octave Analog) are greyed with
  their reason, where the board drew them plain. Left: the boards' mono at 600 (now possible
  with the kit's strong mono, below).
- **Exemplar** — the station on the Edit view: the key × velocity map on violet phosphor (zones
  with fades, the chosen zone's bloom in glow rings, roots in teal, the keyboard under it plays
  and lights), the sample and seam screens (Find, Snap, Make loop), the inspector in engraved
  groups; the rest of today's inventory (45 zone fields, every action, SOFT and FIT) on a second
  screen in the same style. The instrument ⋯ menu gained a generic `face_of(kind)` (Tympanum
  moved onto it) and `Map::instrument()` the 28-point instrument header. Left: the second
  screen's instrument cards keep the classic card look; the ⋯ Macros/Modulation toggles do not
  fold the station's foot.
- **Porta** — the door: the glass's Level, Notes, Transfer (`transfer_db` for Down, Upward,
  Ducking, its dot/ring/square/slope dragging threshold, hysteresis, range and ratio) and Key
  filter (the input's real spectrum, HP/LP handles) views; Style as a rotary of six words.
  **Telemetry, re-used**: no slot was free, so in Notes mode (`trig = 1`) the existing hit events
  carry the note-ons with their velocity (Level mode unchanged; Classic's Hits capture now
  captures notes in Notes mode); a DSP test holds it. Left: the boards' mono semibold (now
  possible, below).

- **Tonus** — the booth: the Targets lamp keys (Scale / MIDI notes / MIDI melody) with Key and
  Scale (or the Track when the targets come from MIDI); the tuner with the note large and a
  needle each for the sung pitch and the output in cents from the target (Sung / Out / Shift);
  A4 and Transpose are real fields; the chart paper's 20 lanes (C3–G4 until a voice says
  otherwise) — the key column is the per-note control (click: target/removed, right-click: left
  alone, one undo each), scrolling with ▲/▼ and the wheel and following the voice; the deck
  (Retune, Expression, Vibrato, Voice). At rest the chart scrolls 0.25 s into a silence, then
  holds, and fills the silent stretch when the voice returns so the time axis stays true.
  «Reset notes» moved to the ⋯ menu. Left: Speed's travel is linear 0–400 ms where the board
  drew a square-root scale (a taper would be a model change); the Night glow is discs over the
  note's box rather than hugging its letters.
- **Culmen** — the summit: Loudness (the target menu and well, M and S bars to the summit mark,
  the integrated value large with its verdict, six readings, Learn and Reset, all from the
  column energies the unit sends), Gain over time (output peaks filled, input as a line, the
  brickwall's reduction from the top, the ceiling dragged on the plot, four band lanes, the Δ
  badge), Brickwall (Drive, Ceiling, Character), Hear (Output/1:1/Match, Δ, true peak, DC,
  Dither, noise shaping), Bands (count, crossover, slopes, four band modules with their real
  transfer curves and on/solo, the selected band large with Stereo / Mid / Side, thresholds,
  ratios and ranges dragged on its curve). The full band's S takes no click (the core has no
  `all.solo`); its help says so. Left: the gain picture is busier than the board's (the real
  limiter on the demo mix at 7 dB of drive); the Δ badge sits over the plot's corner.

**Shared, for the whole house:** `Words::mono_strong()` (Plex Mono Medium through the kit's
text, `Role::mono_strong`) — the boards' mono at 500–600 that Saltus, Porta and Speculum could
not reach.
