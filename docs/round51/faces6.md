# Round 51 — the units' faces, sixth batch: Cribrum, Fervor, Lapsus, Lenis, Loquax, Purus, Aequalis, Libra

**Branch:** `r51/faces` (design only, no Rust).

**Status:** approved by the owner on 2026-12-21. Each unit has two directions, A and B, with A recommended. The page for him is `docs/round51/faces6/preguntas.html`.

**Approved, 2026-12-21:** all eight A faces, in his words «Apruebo … el lote 6, dale». All eight stand at 10, with nothing known left to change on the boards. They go to code as drawn; the next work is batch 7 (`docs/round51/faces7.md`).

The bar is his: «buscamos un 10; aceptaríamos un 9 o 9.5 si y solo si no sabemos qué más cambiar».

## What was looked at

The next eight in the first batch's audit (`tools/design/r51faces/audit.py`):

- Cribrum, Fervor and Lapsus at 6.4/10;
- Lenis, Loquax and Purus at 6.8;
- Aequalis and Libra at 7.2.

Today's faces were shot with `shoot_skins --drawn` (Slate and Paper, at 100 % and 200 %) and `--drawn --night`, from a copy of the shooter already built in this worktree.

| Unit | Window | Main fault today (the audit's note) |
|---|---|---|
| Cribrum | 1120 × 800 | sound |
| Fervor | 1100 × 640 | curve and harmonics clear |
| Lapsus | 1180 × 720 | sound |
| Lenis | 1340 × 900 | good hardware; a tiny control strip |
| Loquax | 1340 × 900 | mic and bands with character; small controls |
| Purus | 1340 × 940 | a good bench; tiny controls |
| Aequalis | 1180 × 640 | the house's best display |
| Libra | 1180 × 600 | a balance with character |

## The way it was done

It follows the fifth batch (`docs/round51/faces5.md`), with its generators copied to `tools/design/r51faces6/` and batch 2's `measure2.py` imported read-only:

- Each board keeps the unit's real shell (header and footer from its 200 % shot, halved) and redraws the body as SVG at the window's own size, with elements the kit can paint.
- Each unit has A and B in Slate Lapis, and A also in Paper and Night, with two sheets: `<unit>-sheet.jpg` and `<unit>-200.jpg`.
- Each keeps its own ADR 0074 skin and colours, and a silhouette no other unit or approved face has (ADR 0190).
- **Built in from the start (batch 5's lesson):** before any pass was scored, its A was compared with today's 200 % shot control by control and mark by mark: value arcs from the default, the kit's default notches, turns from the ranges in cantus-core, switch states, lamps, menus, modulation rings, section colours, and every readout, legend, scale and count.
- Builders drew in four forks: Cribrum + Fervor, Lapsus + Libra, Lenis + Purus, and Loquax + Aequalis. The review, the calibration, this file and the page are mine.

## The passes, the measure and the review

Scores use the audit's five lenses: C composition, P personality, K controls, D display, and L legibility and space. Each runs 1–5; the score /10 is the sum ÷ 2.5.

Every pass was measured in Slate, Paper and Night (`python -I common6.py <unit>`): no word or box over drawn data; every knob at least 36 px visible; no text under 11 px; the densest 200 × 200 window judged earned or not.

**The mark-by-mark comparison, built in.** Every builder compared its A with today's 200 % shot before scoring any pass. On its own first check, each unit recovered something it had lost: section names, switch states, value arcs from defaults, notches, turns, and readings such as Fervor's THD and Match or Purus's notch width and depth. What still differs from today on purpose is listed, with its reason, in each unit's last «What is left».

**My review (2026-12-21), at 100 % and 2× beside today's shots.** It withdrew four of the eight 10s:
- **Cribrum (9.6):** Mix was drawn as large as Resonance, giving three heroes. It now matches Spread and Output (46 px), and Cutoff and Resonance lead alone.
- **Fervor (9.2):** the transfer's axes were named in confusing places (an «IN» floating at mid-height, two «OUT»s). Each axis is now named once, at its own end.
- **Lapsus (9.6):** the SLIP lane was nearly empty before the tape stop, and the NOW lane's editing room read as empty. The straight joins are now drawn in the same ink, and a faint beat grid marks the room.
- **Aequalis (9.6):** the link from the band editor to its band was only a small triangle. The strip now rises into a tab in band 5's colour under its frequency, joined to the axis marker.

Libra, Lenis, Purus and Loquax held, and my spot check of Libra and Loquax against today found nothing missing.

**After the fixes, I re-measured all eight (measure2, Slate, Paper and Night).**
- Covered data: none, except Aequalis's four band numbers on their own handles, as on today's face.
- Smallest text: 11 px. Contrast: 666 pairs, none below the bar.
- Every knob at least 38 px visible. Lenis's two 16–30 px items are its input/output sockets, not knobs.
- Heroes:
  - Cribrum: Cutoff 88 and Resonance 72;
  - Fervor: Drive 83;
  - Lenis: Depth 124;
  - Purus: Output 64;
  - Loquax: Mix 60 and Formant 54;
  - Aequalis: Freq, Gain and Q 54;
  - Libra: Balance and Width 60.
- Lapsus's controls are its 36 drawn pads and the lanes' handles, so its knobs stay at 40.
- The densest windows are each unit's own controls (Lapsus's keyboard 33 against a median of 8; Loquax's band card 25 against 8.5), judged earned.

**The coordinator's look (2026-12-21).**
- **Purus:** Room removal is off in today's state, with Reduction set to +12.0 dB. The glass said «taken down 0.0 dB» and drew the after-line on the before-line: true, but it contradicted the knob. The after-tail now always shows the Reduction that is set, dashed while the module is off, with its legend «when on» and the caption «Off: would take the tail down 12.0 dB».
- **Libra:** the beam's tilt was checked and is right. Its left end and pan hang about 10–12 px lower than the right, the heavier side down, by the law of today's `libra_balance.rs` (12° at full balance, so 1.2° at L 10). The correlation strip fills from 0 to +1.00, as today. Nothing changed.

All eight A's stand at 10 (C P K D L = 5 5 5 5 5), with only build notes left. None needs a decision from the owner, so the page asks no question.

<!-- generated by doc6.py: start -->

### Summary

| Unit | Today | Pick | Final | C P K D L | Passes |
|---|---:|---|---:|---|---:|
| Cribrum | 6.4 | A | **10.0** | 5 5 5 5 5 | 5 |
| Fervor | 6.4 | A | **10.0** | 5 5 5 5 5 | 5 |
| Lapsus | 6.4 | A | **10.0** | 5 5 5 5 5 | 6 |
| Lenis | 6.8 | A | **10.0** | 5 5 5 5 5 | 4 |
| Loquax | 6.8 | A | **10.0** | 5 5 5 5 5 | 4 |
| Purus | 6.8 | A | **10.0** | 5 5 5 5 5 | 5 |
| Aequalis | 7.2 | A | **10.0** | 5 5 5 5 5 | 6 |
| Libra | 7.2 | A | **10.0** | 5 5 5 5 5 | 4 |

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

### Cribrum

- **Fault today:** «What passes» is good, but the movement lives in three cards with a bar and a separate panel: nothing shows what moves the cutoff or how far; Filter A and B take turns behind tabs; small knobs in generic cards
- **A «Criba»:** «Sieve»: the three movers (LFO, Follower, Curve) in a column at the left, each its picture over one bar and what it adds now; a lead from each to its row over the response — the cutoff reach it gives (the LFO both ways, the follower and the curve upward) — and the sum brighter, a thread down to A's handle; under the glass the chosen mover's settings and its depth onto cutoff, resonance and vowel; the deck shows both filters at once (A's Cutoff and Resonance the heroes) and Output with the routing drawn A → B
- **B «Bastidor»:** «Rack»: a two-filter rack — two modules side by side, each its own small response window and knobs; the movers as three tabs over one LFO window
- **Why A:** A shows at a glance what moves the filter and how far, beside what sounds; B is tidy but parts the movement from its effect and repeats the display

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 4 | 8.0 | First board: the movers in a column with leads into the glass, their reach as rows over the response, the chosen mover's settings under the glass, both filters at once in the deck |
| 2 | 5 5 4 4 4 | 8.8 | each row's range printed at its left, after its name (LFO 297 Hz – 2.7 kHz, Follower and Curve 900 Hz – 1.6 / 1.8 kHz, All 268 Hz – 10.5 kHz); the axis's unit on its top label («+12 dB»); «as set» dashed and named; B's own response faint in amber, as today; a «passes / held back» key for the bars; the settings' knobs at 76 px steps, «Depth onto» clear of Edge; the filters' loose notes dropped (the dimmed keys and knobs say it); Output 298 px wide with Mix the larger knob |
| 3 | 5 5 5 5 5 | 10.0 | «WHAT PASSES» back on the glass's head, «MOVEMENT» over the movers' column (today's card names); the curve's lane 330 px wide with today's six segment shapes drawn on their keys («Segment from point 1»); the follower's In meter without the unexplained line; the knobs' tracks are circles dashed to 270° (they render as before; measure2 sees them): every knob ≥ 43.6 px visible, Cutoff 87.6, Resonance 71.6, Mix 67.6; words over knobs 6 px higher: the notches clear them; the chosen mover's plate a deeper steel (amber 6.1:1, its line 5.7:1); off words 4.5:1 and up; Paper's leads, edge and amber the dark amber (≥ 3:1 on the weave); B's key 94 px for «Encendido»; the bars' key moved 22 px left; the strips' knobs spread to their ends (no empty right quarter); Measured in Slate, Paper and Night: covered none, smallest text 11 px, 19 knobs 43.6–87.6 px, densest 200 × 200 21 items against a median of 9 (the depth knobs over the filter's head), earned |
| 4 | 5 5 4 5 5 | 9.6 | Review (the coordinator, 2026-12-21) — row 3's 10 withdrawn: Mix in Output was drawn about as large as Resonance (68 px): three heroes, the hierarchy blurred |
| 5 | 5 5 5 5 5 | 10.0 | Mix at the secondary size (R 21: 45.6 px visible, as Spread and Output), top right of Output, over Output's knob: the card's three knobs one size, Cutoff (87.6) and Resonance (71.6) the only heroes; measure2 and the contrast pairs re-run in Slate, Paper and Night (numbers in the report) |

What is left:

- Differs from today on purpose: both filters at once instead of the A | B tabs; the movers' depth arcs in the skin's movement amber (today cyan); the reach as rows per mover (today one bar through A's handle and «Cutoff reach» in the LFO's panel); «Spread» is the locale's short form
- New strings: «adds now», «set 900 Hz», «passes», «held back», «All»
- For code: the rows and dots from the telemetry's moved cutoff; the leads are drawing only (a click on a mover chooses it, as today's cards); Night's bloom with the kit's glow rings

### Fervor

- **Fault today:** the curve and harmonics read well, but Drive is one more knob on the plate and nothing ties what goes in to what comes out; the models a vertical list; small knobs
- **A «Proyección»:** «Projection»: the transfer drawn as the textbook does — the input sine under the curve (time running down), the curve, the output wave to its right (time running across), dashed projections from each peak through the curve (the peaks today's two balls); the seven models a row of keys, each its own transfer; the harmonics in their own VFD; Drive the hero, under the input it scales
- **B «Cabezal»:** «Amp head»: a row of big chicken heads under a small VFD with the curve and the harmonics side by side; the model a rotary selector
- **Why A:** A explains saturation at a glance — what goes in, the curve and what comes out, joined — and keeps everything in sight; B has character but parts the curve from what it does again

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 4 4 | 8.4 | First board: the projection (input under the curve, output to its right, the peaks projected), the models a row of drawn keys, the harmonics' VFD, the deck |
| 2 | 5 5 5 4 5 | 9.6 | the curve's IN axis spans ±0.6 (the input's range), OUT ±1.35: the knee fills the square, the output's asymmetry from the +15 % bias reads (+1.04 against −1.31); the deck under the names (knobs' words 8 px below each title); Drive 84 px visible; the harmonics' head spaced by its words' widths |
| 3 | 5 5 5 5 5 | 10.0 | «MODEL» before the keys (the keys' names in condensed, as the legend); «CURVE» on the window's corner; the loop dropped: the input and output waves show the signal through the curve, with its peaks; Spanish measured: every word fits («Válvula», «Pliegue», «PICO DE ENTRADA», «Igualar», «Medio»); measure2 and the contrast pairs in Slate, Paper and Night (numbers in the report) |
| 4 | 5 5 5 4 4 | 9.2 | Review (the coordinator, 2026-12-21) — row 3's 10 withdrawn: the transfer's axes were named in confusing places: an «IN» at mid-height on the box's right edge beside a projection, a second «IN ↓» under it, «OUT» both in the box and as «OUT, as it plays» |
| 5 | 5 5 5 5 5 | 10.0 | each axis named once at its own end: «OUT →» where the vertical axis meets the output wave (top), «IN ↓» where the horizontal axis meets the input sine (left, beside it); the box's «OUT», the mid-height «IN» and its tick gone; the projections unlabelled; read at 2× in the three themes: no word on a line, nothing names two things; Spanish: «SALE →», «ENTRA ↓» fit; measure2 and the contrast pairs re-run (numbers in the report) |

What is left:

- Differs from today on purpose: the models a row (today a column); the loop of the signal over the curve is gone (the waves show it); the harmonics' bars and readings are today's measure (the static curve alone gives THD 4.5 % and bars within 4 dB: emphasis and the filters are in the unit, not in the curve); the dB scale labelled every 40
- New strings: «OUT →» / «IN ↓» use sat.axis.*; «Tape: …» joins sat.words and sat.how
- For code: the input and output waves from the peak meter (a sine at the peak, not the music); the projections follow the drive; Night's bloom with the kit's glow

### Lapsus

- **Fault today:** a sound timeline and a bank of 36 pads, but a generic window: the timeline shows the curves, not what happens to the sound; small pads; the rest cards of small knobs
- **A «La cinta»:** «The tape»: the banks as a pad deck down the left (the 36 drawn in six named rows, the bank switch over them, the keyboard with its two ranges under them); on the right one VFD read top to bottom as the sound travels — the song as it comes, the slip (a line from every 32nd you hear to the moment of the song it is read from), what you hear (re-read and faded, from the unit's law) — over the two curves you edit, time (how far behind, now at the top) and level, the playhead and the slip's speed through all of it; one deck under both: pattern, joins, notes, output
- **B «Platos»:** «Decks»: the time as a turntable from above, the platter slowing as the tape stops, its lag an arc behind the mark, beside both banks as rows of big pads; the deck at the foot
- **Why A:** A shows what Lapsus does to the sound (where each moment is read from, and how it sounds) and keeps the curves at hand; B's platter says less than the slip and edits nothing

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 4 4 | 8.4 | First board: the pad deck of drawn banks down the left; on the right the VFD with the song (IN), the slip and what you hear (OUT) over the time and level lanes; one deck under both |
| 2 | 5 5 4 5 4 | 9.2 | the handles drawn as part of the curves they move (measure2 had counted them as boxes); the soft knobs with their cap: 40 px visible; the speed readout inside the screen, left of the playhead, in the reading area above the diagonal; the notes' knobs named «Time note» and «Volume note» (today's labels) instead of a caption over «Time» / «Volume»; the time lane 128 → 102 px, the strips 52 → 62 px each; the slip explained: «Read as it comes» where nothing slips (ticks at the edges, no grey lines) and «Read late: the tape slows» over the fan |
| 3 | 5 5 5 5 4 | 9.6 | Compared with today's 200 % shot control by control: the banks' switch, the two playing names, the 36 pads with the playing one lit, the six row names, the keyboard with its two ranges and the two playing keys (A2 = volume note C1 + 21, D#4 = time note C4 + 3); TIME and LEVEL with their names and lengths, 120 BPM, the ruler, NOW / 1 BAR, «Before the cycle: silence», the playhead's marker and its dots, the speed and the beats, 100 % / 0 %; Length ¼ … 4 (1), Points / Pencil, Grid 1/4 … 1/32 (1/16), Copy, Paste dimmed; Crossfade, Smooth; Off / Switch / Hold (Hold), Restart on note (off), Time note C4, Volume note C1; Ahead, Mix, Output — all on A; arcs from each default (only Output moves, +3.1 dB from 0); the default notch on Crossfade (2 ms), Smooth (1 ms), Time note (C4), Volume note (C1) and Output (0 dB), none on Ahead and Mix (their defaults are ends); turns from cantus-core (Crossfade 0.10, Smooth 0.05, Time note 0.65, Volume note 0.26, Output 0.565); the volume bank's lit pad in ice, not amber (B); Spanish measured: the row names' column 76 px (pads 46 → 44) so «Malabares» (70) and «Velocidad» (67) fit; the lane labels' column 64 px for «1 compás» (59); the level head «22 Apaga el último tiempo · 1 compás» (204 px) ends before «120 BPM»; «Nota volumen» (72) and «Nota tiempo» (64) 78 px apart; «Reinicio con nota» (89) in its 136-px key |
| 4 | 5 5 5 5 5 | 10.0 | My review: the lit white key (A2) was ice on white at 1.7:1 — now a deeper ice (#2f7fd0), 3.6:1 off the white keys; the banks card had 40 empty px at its foot — the pad rows breathe (7 px) and the keyboard is 58 px tall; the disabled Paste's word held at 4.5:1 on its key (the app's round-45 rule; it read 2.9:1 on Paper); Measured in Slate, Paper and Night: covered none; smallest text 11 px; the seven knobs 40.1 px visible; densest 200 × 200 the keyboard (33 items against a median of 8: its keys count as boxes) — the control itself, earned; every contrast pair in pairs() at its bar (text ≥ 4.69:1, marks ≥ 3.54:1) |
| 5 | 5 5 5 4 5 | 9.6 | Review (the coordinator, 2026-12-21) — row 4's 10 withdrawn: in the SLIP lane «Read as it comes» sat over an almost empty band (only faint ticks at its edges), so the bend at the tape stop had nothing straight to read against; the NOW lane's dark room above the diagonal read as empty, not as space to draw in |
| 6 | 5 5 5 5 5 | 10.0 | SLIP: every 32nd of the first three bars and a quarter is joined straight down, in the same amber as the slanted joins and dimmer (50 %: 3.4:1 on the screen), so the eye sees straight lines turn into a fan at the tape stop; the joins part round the two words they pass (measure2: none over a word); NOW lane: a faint dashed line at one, two and three beats behind (a grid, outside the data), so the room above the diagonal reads as depth you draw in — it is where a reverse or a repeat goes; Measured in Slate, Paper and Night and viewed in full: covered none; smallest text 11 px; the seven knobs 40.1 px visible; densest 200 × 200 the keyboard (33 against a median of 8, earned); every contrast pair at its bar |

What is left:

- for code: «IN», «OUT», «SLIP», «Read as it comes», «Read late: the tape slows» and the level's percentage are new strings; the IN strip is the cycle's input the unit already keeps, OUT is it read through the curves; Night's bloom with the kit's glow rings
- differs from today on purpose: the banks moved to the left as a pad deck; the cycle's input is the IN strip instead of a hatch inside the time lane; the time lane is shorter (the strips took its height); the knobs' labels say «Time note» / «Volume note» without the «First notes» caption

### Lenis

- **Fault today:** a fine bench, but a strip of ten tiny knobs in cards under it, and a screen that never says why a peak is cut
- **A «Banco»:** «Bench»: the whole window is the instrument; the screen shows why each peak is cut — the spectrum in, the outline the detector judges it against (Sharpness sets its width), the threshold over it (Selectivity sets its height), what is shaved off each peak hatched rose between in and out, the cut per frequency above and the focus curve below on one axis, the most-cut ring named with its numbers; the heroes on the enamel at full size (the turned Depth dial, Sharpness, Selectivity) beside the readouts and lamp keys; Time, Focus, the focus band and Output printed sections of the same panel, every knob 44 px
- **B «Esfera»:** «Dial»: Depth as a big clock face in the middle, the spectrum a slim strip above, the rest round it
- **Why A:** A shows the whole law (outline, threshold, the shaved part) where it acts and keeps every control at a good size; B hides the why in a strip

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 4 4 | 8.4 | First board: the whole window the instrument; the screen shows the outline and the threshold the detector judges each peak by and what is shaved off; the heroes on the enamel; the deck printed on the same panel |
| 2 | 5 5 5 4 4 | 9.2 | Output's section re-spaced (wells 6 px apart), Depth's title over the dial's 50, the emblem narrowed; the spectrum's fine structure seeded and irregular; the resonances raised to today's height (most cut 5.7 dB, today's shot 4.8) |
| 3 | 5 5 5 5 4 | 9.6 | the most-cut ring named in the empty headroom with a leader to its tip, its numbers from the law («2.9 kHz rings 15.4 dB over the outline: 5.7 dB of it taken off» — depth 0.5 × the soft gate 11.4/15.4 × 15.4); the shaved part a solid rose under its hatch; the focus curve parted under each band's handle, its tint outside the data: nothing over data; value arcs a darker teal per theme (3:1 on the enamel; 2.29 before) |
| 4 | 5 5 5 5 5 | 10.0 | the heading's rule starts after «Off»; the deck's knobs 44 → 50 px, the badge lower; Compared with today's 200 % shot, mark by mark: the legend (Spectrum in / out, Focus) and the frame's numbers; Cut per frequency with its scale; From / To; dBFS 0 … −72; Twice / As set / Left alone; the six band handles, band 1 picked; Depth 0 · 50 · 100 and 50 %; Most cut and Latency in seven segments; Quality (Standard lit), Curve (Soft lit), Listen (What is removed), Channels (Linked lit); the sockets and their lamps; the badge and the model; Sharpness, Selectivity, Attack, Release, From, To, the focus band's switch (off), its six keys, Frequency, Amount, Width, Mix, Output — every turn from cantus-core's ranges, arcs from the defaults (From, Output and Depth move), the default notch wherever the default is not an end (Depth, From, To and Mix have none); Measured (measure2) in Slate, Paper and Night: nothing over data; smallest text 11 px; Depth 124 px, Sharpness and Selectivity 54, the deck's nine knobs 50; the two BNC sockets read 16–30 px but are sockets, not knobs; densest 200 × 200 the focus band's keys and knobs (24 items against a median of 4.5), earned; contrast 30 pairs × 3 themes, none under the bar |

What is left:

- What differs from today on purpose: the deck's cards are printed sections of the instrument; Sharpness and Selectivity moved from the deck to the heroes' column; the Width's unit reads «oct» (the parameter's unit) where today's card spells «octaves»; Paper keeps the instrument as it is (today too), only the bench round it follows the theme
- New for the code: the detector's outline in the meter (one array beside the spectrum and the reduction), the threshold drawn from Selectivity, the most-cut ring's note; new strings «What is shaved off», «Outline», «Threshold» and the ring's sentence

### Loquax

- **Fault today:** a microphone and a bank with character, two needles at the right and four lines repeating the knobs; under them nine cards of small knobs in three rows, with no order between what is the voice's and what is the carrier's
- **A «La costura»:** «The seam»: one phosphor glass split by a seam that is the frequency axis — above it what each band says now (the vocoded output, green cells lit from the seam up, the peak held), the band levels as short bars to draw across the columns and the formant's ticks along the top; below it, mirrored, what the carrier gives each band (violet); at the left the microphone rises from the seam into the voice's half with its needle and lamps (consonant, hold), the carrier hangs below (the robot's note on a small keyboard, its needle and lamp); the deck follows the seam: Voice (followers, character with Formant the hero, consonants), Carrier (where from, who speaks, through, the oscillators with their wave), its voices (unison, envelope, robot), Bands with Output (Mix the second hero)
- **B «Rack del 70»:** «70s rack»: a vocoder rack's front — sixteen band faders with their LED ladders lit by the voice as the hero, the microphone plugged into the panel, the knobs in two rows
- **Why A:** A shows what a vocoder does — the voice above, the carrier below, each band on the seam — and orders the knobs the same way; B is handsome but hides the carrier and leaves half the controls out

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 5 4 | 8.8 | First board, scored after the mark-by-mark comparison with today: the glass split by the seam (the frequency axis), the vocoded output above in green cells with the peak held, the band levels as bars across the column tops, the formant's ticks, the carrier's share of each band mirrored below in violet (from the saw's harmonics of C3 and 4 % noise); the microphone rising from the seam with the voice's needle (−14 dB), Consonant and Hold lamps; the carrier's keyboard with C3 lit, its needle (−1 dB), the Robot lamp, «The synthesiser, played by notes», «Robot drone C3»; the deck in four columns following the seam, every one of today's 34 controls on it; Comparison findings fixed before the score: arcs from each parameter's default (Mix from 0 % draws its full arc as today, Bands from 32; the rest sit at their defaults and draw none), the kit's notch at every default that is not an end, turns from cantus-core's ranges (Note 24–96 at C3, Gate −80…0 dB at −45, the envelope's and followers' log ranges), today's states (Carrier Synthesiser, Who speaks This track, Hold Off, Slope Order 6, When Consonants, Robot On) |
| 2 | 5 5 5 5 4 | 9.6 | Carrier column: Carrier, Who speaks (with Through, «how much carrier passes»), Oscillators with one cycle of their wave (saw 100 %, pulse 0 %, 4 % noise); Bands column: Bands, Slope, Output (Mix the second hero, 60 px, Output) — no hole left; The needles name themselves; beside the voice's only «This track», as today's caption; Spanish from the locale: Directa, Anchura, Desplazar, Inclinación, Corte, Cadena lateral, Ambas, Apagado/Encendido, Consonantes, Zumbido del robot; the Robot rocker 132 px and Note/Gate moved so «Encendido» clears the Note knob; Chicken heads with their pivot screw; small knobs 38 px, Formant 54, Mix 60; the carrier's controls in its violet (Paper's darker, ≥ 3:1); Night its own: the lit cells bloom (SVG blur here, the kit's glow rings in code) |
| 3 | 5 5 5 5 5 | 10.0 | The bank's edge ticks dropped: each cell is 3 dB, the peak held, and the needles read the totals; Measured in Slate, Paper and Night (measure2): nothing over data, smallest text 11 px, every knob 38 px visible or more (Formant 54, Mix 60); the Spanish board read at 2× — every word inside its slot |
| 4 | 5 5 5 5 5 | 10.0 | My review, trying to withdraw the 10: compared once more with today's 200 % shot control by control and mark by mark (34 controls, 3 lamps, 2 needles, the band levels, the formant's ticks, «Bands 16», the carrier's words); viewed in full at 100 % in Slate, Paper and Night and the deck and glass at 2× (no line through a word); nothing found to change |

What is left:

- on purpose, differing from today: the carrier's share of each band (violet, below the seam) is a new reading — the engine would send the carrier's band levels beside T_BANDS; today's four lines (BANDS 16 · order 6, RANGE, FOLLOWERS, FORMANT) repeated knobs — only «Formant +0.0 st» stays, as the ticks' legend, and «Bands 16 · order 6»; the needles moved from the right to the left column, beside what they measure; the carrier's sections carry its violet, the voice's the green; the oscillators' one cycle is new, from Saw, Pulse, Width and Noise
- for code: the band-level bars drag as today (one stroke, one undo); the cells' bloom at night with the kit's glow rings; the microphone follows `obj` (tube, desk microphone) as today

### Purus

- **Fault today:** a fine bench whose module plates hold only pictures and keys, its eighteen controls in a strip of tiny knobs under it
- **A «Cajones»:** «Drawers»: the spectrogram a wide window across the top (heard warm, taken out blue, the hum's harmonics marked); under it three full-width drawers, one per repair, each the same instrument — its bat lever and lamp, its name and what it does now, its own picture from its law (the hum's comb of notches with the first magnified, its width and depth; the clicks' last six seconds and how a click is rebuilt; the room's tail before and after with the early reflections kept), its keys, and every knob at full size in one row; the bench's Output by the engraved plate
- **B «Una pantalla»:** «One screen»: one big spectrogram with the three repairs as overlays, the knobs in one deck
- **Why A:** A puts every control beside what it does, each repair with its own picture and full-size knobs; B crowds the three into one picture and leaves the knobs far from it

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 4 4 | 8.4 | First board: the spectrogram across the top, three full-width drawers (hum, clicks, room) each with its bat lever, lamp, name, what it does now, its own picture, its keys and its knobs at 50 px in one row; the bench's Output (64 px) by the engraved plate |
| 2 | 5 5 4 5 4 | 9.2 | the hammered enamel a fine dimpled grain (was speckle); the bat levers on hex nuts, 30 px; the room's keys stacked (Set by hand, Estimated, Hear) so every word sits in its key; the hum's picture in two lanes with one scale each (the notches 0 … −40 dB over the hum as heard), the harmonics ×1 … ×8; the first notch magnified with its width and depth in words; the room's tail: before, after and the early part kept in its legend, today's «The tail taken down 0.0 dB» on the glass; «Early» (the locale's short form) so Smoothing and it keep apart; the spectrogram's rows finer, the hum's rows thin lines |
| 3 | 5 5 5 5 5 | 10.0 | knob rows 102 px apart, every scale inside its drawer; the magnifier's width a bracket at −3 dB across the notch, its zoom computed (×15), the stray line gone; the waveform irregular, from the four phrases; the spectrogram's duplicate hum reading dropped (the hum drawer says it); value arcs in a darker blue per theme (3:1 on the drawers: 2.66 before); Night's status words darker (4.1 → 4.5:1 and over); Compared with today's 200 % shot, mark by mark: the three modules' levers (hum on, clicks and room off), lamps, names and statuses; 50 Hz lit, 60 Hz, Gentle, Set by hand lit, Estimated, the three Hear keys; the spectrogram's legend, scale, hum markers and «Six seconds ago / Now»; «Clicks rebuilt» and «0 rebuilt in all»; the room's tail, «Decay 0.80 s, set by hand», before / after / early reflections kept, «The tail taken down 0.0 dB»; today's loupe words «Each click rebuilt from the music around it»; the plate, the model, «Latency 0.0 ms», the ruler, the screws; all 19 knobs with their values, turns from cantus-core's ranges, arcs from their defaults (only Frequency moves: Followed), the default notch wherever the default is not an end |
| 4 | 5 5 5 5 5 | 10.0 | Review (mine): «none yet» dropped; viewed in full at 100 % in Slate, Paper and Night, the drawers and the comb at 2×: no line through a word, nothing touching; Measured (measure2) in the three themes: nothing over data; smallest text 11 px; 18 knobs at 50 px visible and the bench's Output at 64; densest 200 × 200 the spectrogram's scale and legend corner (21 items against a median of 6), earned |
| 5 | 5 5 5 5 5 | 10.0 | the coordinator's look (2026-12-21): Room removal is off in today's state (its lamp dark) with Reduction set to +12.0 dB, so the glass said «taken down 0.0 dB» with the after-line on the before-line while the knob read 12 — true but contradictory at a glance; the after-tail now always shows the Reduction that is set (dashed while the module is off, solid when on), its legend «when on», the caption «Off: would take the tail down 12.0 dB»; measure2 re-run in Slate, Paper and Night |

What is left:

- What differs from today on purpose: the tuning fork and the room's sound-wave pictures give way to the hum's comb (with its magnified notch) and the tail plot; the spectrogram is shorter (236 px) and wider, the tail moved into the room's drawer; the hum's «Hum 50.01 Hz, Followed» is printed once, in its drawer; the cards' «Early reflections» reads «Early» (the locale's short form)
- New strings for the code: «The notches», «As heard», «The last six seconds», «early kept», «width … Hz», «depth … dB»; the magnifier's zoom is computed from the two scales
- In code: the spectrogram, the needles and the tail come from the meters; Night's glow with the kit's rings
- new strings: «when on» and «Off: would take the tail down … dB» (Spanish «al encender», «Apagado: bajaría la cola … dB»)

### Aequalis

- **Fault today:** the house's best display, but four cards of small knobs under it: the band, its dynamics, the analyser (six switches and a menu) and the output; a band's numbers sit far from its dot, and the analyser's legend covers the spectrum in its corner
- **A «La pestaña»:** «The tab»: today's display kept whole (every band's curve and dot, the analyser with in, out, key and collisions, the zones, both scales), the rest lifted: under the glass one strip, the selected band's editor, joined to its dot by a tab that stands under the band's frequency — the head (power, name, shape with ‹ ›, •••, St/L/R/M/S, Solo, Dynamic, Gain–Q), Freq, Gain and Q as heroes in the band's colour, its Dynamics in the same strip (above/below, Key, five knobs, the last seconds with the threshold); the analyser's legend is its toggle (In, Out, Key) in the glass's empty corner; Freeze, Grab, Collisions and the settings in the tool row; Piano by the axis it opens; Output at the left so the tab reaches any band from 80 Hz to 20 kHz
- **B «Consola»:** «Console»: the curve small across the top and a desk channel's EQ under it — one column per band (its colour stripe, shape, Freq, Gain and Q stacked), Output at the end
- **Why A:** A keeps what makes Aequalis good and puts each band's numbers right under its dot; B is clear but hides the analyser and does not scale to 24 bands

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 5 5 4 | 8.8 | First board, scored after the mark-by-mark comparison with today: today's display kept whole (six band curves with their fills, the numbered handles, the selected two ringed, band 5's dynamic reach dashed with its arrow and the bar at −3 dB now, band 6's S badge, the sum, the zones, ±18 dB and dBFS scales, the analyser's in fill, out line, key dashes and the collisions hatched with their edge); under it one strip for the selected band joined to its dot by a tab: power, «Band 5 +1», ‹ Bell ›, •••, St/L/R/M/S, Solo, Dynamic, Gain–Q, Freq/Gain/Q heroes in the band's colour, its Dynamics (‹ Above threshold ›, Threshold, Range, Ratio, Attack, Release, Key, the last seconds with the threshold dashed, −3.0 dB now); the analyser's In/Out/Key as legend toggles; Freeze, Grab, Collisions and its settings menu in the tool row; Output; Comparison findings fixed before the score: every arc from its parameter's default (Freq from 1 kHz, Q from 1.00, Threshold from −24, Range from −6, Attack from 10 ms, Release from 120 ms; Gain, Ratio, Output and Scale at their defaults draw none), the kit's notch at each default that is not an end, every turn from cantus-core's ranges (Freq 10 Hz–30 kHz log, Q 0.025–40 log, Ratio 1–20 log, Attack 0.1–300 ms log, Release 5–3000 ms log), today's switch states (Solo off, Dynamic on, Gain–Q off, Key off, Piano off, Freeze and Grab off, Collisions on, Auto off), the band's ••• and power |
| 2 | 5 5 5 5 4 | 9.6 | Output moved to the deck's left: the strip runs 178…1162, so its tab stands under any band from about 80 Hz to 20 kHz (only a band under 80 Hz sees its tab stop at the strip's start, the leader then slanting); In/Out/Key moved into the glass's top-left corner, where nothing is drawn (curves under +6 dB, spectra under −50 dBFS there); Piano to the axis row's left end, by the keyboard it opens; the tool row then holds «Collisions»/«Colisiones» in full and the settings menu whole in Spanish (272 px for 206); Pills print their words in capitals, as today's; band inks per theme (Paper's darker, every curve ≥ 3:1 on the light glass); «now» in its own ink |
| 3 | 5 5 5 5 5 | 10.0 | The analyser's dBFS scale in a 40-px gutter of its own at the glass's right edge (20 kHz ends at its rule): no curve crosses a scale word; Small knobs r 17 → 19: 38 px visible (Threshold … Release, Gain, Scale); heroes 48 px; Night its own: the sum blooms on the glass (SVG blur here, the kit's glow rings in code); The out line a paler amber, told from band 1's orange at a glance (Paper a darker brown) |
| 4 | 5 5 5 5 5 | 10.0 | My review, trying to withdraw the 10: Freq, Gain and Q stood only a step over the small knobs (48 against 38 px): r 24 → 27, 54 px visible, the strip re-spaced (heroes 82 apart, Dynamics 2 px to the right); compared once more with today, mark by mark — nothing else missing; measured in Slate, Paper and Night |
| 5 | 5 5 5 4 5 | 9.6 | Review (the coordinator, 2026-12-21) — row 4's 10 withdrawn: the tab linking the strip to its band was only a small triangle and a short dashed stub under the axis; the strip showed no tab, so nothing said at a glance that the editor belonged to band 5 at 6.2 kHz — the whole point of A, Pro-Q's speed |
| 6 | 5 5 5 5 5 | 10.0 | The strip's top edge rises into a tab at the band's x — an ear 30 px wide up to just under the axis words (y 466, their baseline 465) — filled in the band's colour with its number (ink chosen by contrast: dark on Slate's and Night's red, white on Paper's); the band's axis marker enlarged in its colour and joined to the tab by a solid 2-px line, broken round any axis word it would cross (checked on a band at exactly 1 kHz: the line stops above «1k» and resumes under it); The ear ends 8 px into the strip, clear of the row under it (the dynamics' ‹ Above threshold › 5 px below); new contrast pairs: the number on the band's colour, the tab and line on the plate and on the case — all pass in Slate, Paper and Night; Measured (measure2) in the three themes and viewed in full at 100 % and the tab at 2× |

What is left:

- the four handle numbers count as «over data» in measure2: each sits on its own grip, which hides the curve under it (today's too) — the grips are the curves' handles, earned
- at the extremes: the tab stands under its band from about 61 Hz to 20 kHz (band 1 at 70 Hz included); a band under ~61 Hz sees its tab stop at the strip's start (x 197) and the line slant from its marker to it; a band above 20 kHz cannot be (the axis ends there)
- on purpose, differing from today: the floating «Band 5 Bell · Dynamic 6.2 kHz…» readout is gone (the strip under the dot says the same); the mini display's «Threshold −34.0 dB» word is gone (the knob beside it says it); Pre/Post/Key are the legend (In/Out/Key) in the glass's empty corner; the phase modes in the locale's short forms; Piano by the axis; Output at the deck's left; one Dynamic switch (today's card lamp sets the same fx.eq.dyn); the dBFS scale in its own gutter
- for code: the tab follows the selected band while it is dragged; Night's bloom with the kit's glow rings

### Libra

- **Fault today:** a balance with character, but the controls in a row of small cards far from what they move; the tuner and the goniometer squeezed beside the balance; small knobs
- **A «Fiel»:** «True»: a triptych — in the middle the balance, wide on its glass (the beam tilting with the balance, the arms as long as the width, each pan holding its channel's level and delay, the correlation along the foot); each pan hangs over its card, Left and Right, each with its delay, its polarity and the moment its transient arrives beside the other side's (the two microphones lined up); between them the shared corrections: the operation, balance and width (the heroes), the delays' unit; the tuner tall on the left (the note large, a ±50-cent needle, the reference A on the glass), the goniometer and the output (gain, DC, mute) on the right
- **B «Tira»:** «Strip»: a utility channel strip across the window, one long meter bridge over a row of modules
- **Why A:** A puts each control under what it moves (each side's delay under its pan, with its transient's arrival) and gives the balance, the tuner and the goniometer room; B is tidy but loses the balance, Libra's personality

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 5 5 4 4 4 | 8.8 | First board: the triptych — the tuner tall on the left, the balance wide with each pan over its channel's card (delay, polarity, the arrival of its transient), the shared corrections between them, the goniometer and the output on the right |
| 2 | 5 5 4 5 4 | 9.2 | the pivot lowered so the pointer's scale sits inside the glass; the «L 10» on the glass dropped (the Balance well holds it: words that earned nothing); the value arcs green, as today's (the skin's amber kept for the goniometer's ticks and the balance's brass); Gain r 28 → 24 so Balance and Width lead; the goniometer 212 → 238 px tall, DC and Mute lower; the arrival scopes' «0 ms» and «2 ms» anchored inside their glass |
| 3 | 5 5 5 5 4 | 9.6 | Compared with today's 200 % shot control by control: the tuner (A4, −8 ct, 438 Hz, the ±50 scale with −50 / −25 / 0 / +25 / +50, the in-tune band, the needle's pivot, Reference A 440 Hz); the balance (L · C · R scale and pointer, Left / Right with level bars, «Level −13 dB», «Delay 0.0 ms», the stand, the correlation −1 … +1 and «Correlation +1.00»); the goniometer (M, L, R, the cloud, the balance tick, the two width ticks); Stereo … Side (Stereo lit), polarity Left / Right (off), DC (on), Mute (off), Delay Left 0.0 / Right 0.6 ms, shown in ms (today's Samples key, off), Balance L 10, Width 85 %, Gain −3.0 dB — all on A; arcs from each default: Balance from centre (0.50 → 0.45), Width from 100 % (0.50 → 0.425), Gain from 0 dB (0.50 → 0.458), Delay Right 0.006 of its 100 ms; default notches on Balance, Width and Gain, none on the delays (their default is an end); Spanish measured: «Intercambiar» needs 71 px — the operation keys 3 + 3 + 1 as today (88-px keys); «Mostrados en» (93 px) — the unit's keys start 120 px in; the deck 14 px taller (the balance's glass 218 → 204, its chains 62 → 50) so the heroes and the delays' unit both fit; the correlation clear of the right pan's words |
| 4 | 5 5 5 5 5 | 10.0 | My review: the tuner's glass held a 90-px hole over its needle — the note 52 → 60 px and the reference A moved onto the glass (as today's display holds it), drawn as a field with ▲▼ to show it drags; the goniometer's amber ticks named on its glass («balance, width as set»); the heroes made to lead: Balance and Width 60 px visible, the delays and Gain 44 (they were 52 against 48); the lit keys' words dark on the green, as today's «Stereo» (white read 3.5:1); Measured in Slate, Paper and Night: covered none; smallest text 11 px; knobs visible Balance and Width 60, Delay Left, Delay Right and Gain 44; densest 200 × 200 the operation keys (20 items against a median of 5), all today's controls, earned; every contrast pair in pairs() at its bar (text ≥ 4.73:1, marks ≥ 3.14:1) |

What is left:

- for code: «When it arrives», «balance, width as set» and the operation's card title over the image are new or moved strings; the arrival scopes come from the delays as set (a fixed transient drawn at each side's delay), not from the signal
- differs from today on purpose: the tuner, the balance and the goniometer are three panels instead of one glass; the polarity keys sit in each side's card; «Shown in: Samples» is a two-way «Delays in: ms | Samples»; DC and Mute sit with the output; the pans' two lines of words are one
<!-- generated by doc6.py: end -->

## Contrast and Spanish

- `tools/design/r51faces6/contrast6.py` checks every unit's `pairs()` in the three themes and writes `docs/round51/faces6/contrast.md` (text 4.5:1, non-text 3:1; «decor» listed, not gated).
- Labels were looked up in Spanish (`crates/cantus-ui/locales`) and measured at the board's size with the real fonts.

## Reproduce

Run these from `tools/design/r51faces6`:

```
shoot_skins <shots> --drawn cribrum fervor lapsus lenis loquax purus aequalis libra
shoot_skins <shots> --drawn --night cribrum fervor lapsus lenis loquax purus aequalis libra
set R51F6_SHOTS=<shots>  R51F6_WORK=<scratch>
python -I -c "import sys; sys.path.insert(0, '.'); import <unit>; <unit>.main()"   # boards and sheets, one unit
python -I common6.py <unit>     # measure2's checks, three themes
python -I contrast6.py          # contrast.md
python -I page6.py              # preguntas.html
python -I doc6.py               # the generated tables in this file
```
