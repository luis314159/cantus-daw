# Round 51 — the units' faces, second batch: Aula, Anulus, Translatio, Phasis, Delay, Speculum, Discrimen, Nitor

**Branch:** `r51/faces` (design only, no Rust). **Status:** the owner approved the recommended
direction (A) of all eight on 2026-12-20 («Sigue tus recomendaciones pero buscamos un 10, sigue
mejorándolos. Aceptaríamos un 9 o 9.5 si y solo si no sabemos qué más cambiar»). Each A was then
taken through passes until it scored 10 or until nothing more was known to change. The page for
him is `docs/round51/faces2/preguntas.html`.

## What was looked at

These are the eight units tied at 5.2/10 in the first batch's audit (`docs/round51/faces.md`,
`tools/design/r51faces/audit.py`). Tonsor, the ninth, was taken into the first batch. Today's
faces were shot with `shoot_skins --drawn` (Slate and Paper, 100 % and 200 %) and
`--drawn --night`.

| Unit | Window | Skin kept (ADR 0074 sheet) | Main fault today |
|---|---|---|---|
| Aula | 1000 × 640 (A: 1100) | brushed brass plaque, gold + slate blue, glass, soft knobs, lamps | generic: IR, a text list, small knobs in cards |
| Anulus | 1000 × 640 | modular module in walnut, scope gold + orchid, its ring knob, rockers, legend | «two LFO cycles» again; small knobs |
| Translatio | 1100 × 640 | anodised lab rack with ears and vents, phosphor green + coral, chicken heads, lamps | Anulus's silhouette; a spectrum with no scale |
| Phasis | 1240 × 640 | 70s stomp box, orange powder coat, VFD teal, rubber knobs, pills | the family's silhouette; a half-empty Stages card |
| Delay | 1000 × 640 | tape echo at night: oxblood vinyl, coral → rust phosphor, skirted knobs, rockers, engraved plate | a column of readouts like a form; four knobs |
| Speculum | 1000 × 640 | grey-green enamel bench, LCD, value rings, pills | a pale sage LCD everywhere; no hierarchy |
| Discrimen | 1000 × 640 | printed lab card, dual-beam scope magenta + teal, numbered dials | bars without hierarchy; generic cards |
| Nitor | 1320 × 690 | pearl lacquer with a rose blush, the corona and its sun, cap knobs | a large empty dark area; tiny words; small knobs |

## The way it was done

- It follows the first batch (`docs/round51/faces.md`). Each board keeps the unit's real shell:
  the header and footer from its 200 % shot in the same theme, halved.
- The body is redrawn as SVG at the window's own size, with elements the kit can paint. It is
  rendered by Edge with the app's fonts (`tools/design/render.py`).
- Each unit has A and B in Slate Lapis. The pick (A) also has Paper and Night versions.
- Each unit has two sheets:
  - `<unit>-sheet.jpg` shows Slate today | A | B, then Paper and Night beside today's.
  - `<unit>-200.jpg` holds crops of 2× vector renders.
- Displays stay dark in every theme, as they do in the app.
- Each unit keeps its own skin and colours; none shares a silhouette with another unit or with
  the approved faces (ADR 0190).

| Unit | A — silhouette (pick) | B |
|---|---|---|
| Aula | a response editor whose handles are the time controls, over brass room plates and one row of knobs | a waterfall with a room carousel |
| Anulus | four tall modules in a walnut case beside a tall lab scope (the mirror, and in × carrier = out) | the mirror full width over a keyboard |
| Translatio | a 19" rack: a phosphor spectrum, a slide-rule tuning dial with a red needle, a rack row | before/after spectra joined partial to partial |
| Phasis | a sweep map (time × frequency) beside the response now on the same frequency axis, the stomp plate below | a literal stomp box with a side panel |
| Delay | the echoes on the bar's beat grid (left over right, each repeat a hit whose highs the tone smooths), an engraved deck: note dial + feel keys, Feedback, Tone, Mix, Sides | a note-value key matrix, the echoes, a knob column |
| Speculum | a spectrum hero over a spectrogram on the same axis, a meter bridge, a settings strip | a bench meter: goniometer and needle loudness |
| Discrimen | two lanes (transient over body), each with its controls beside it | one split hit over mirrored channel strips |
| Nitor | the sun kept, a spectrum strip on its glass, the exciter's knobs under their frequencies, facets, a low-end panel | the spectrum full width over the sun |

## The passes and the scale

Scores use the audit's five lenses: C composition, P personality, K controls, D display, and
L legibility and space. Each lens runs 1–5; the score /10 is the sum ÷ 2.5. Every pass was
judged at 100 % and on the 200 % crops, in Slate, Paper and Night, beside FabFilter, Soundtoys,
FL and Arturia and beside the approved boards.

The faces already approved were scored on the same scale as a calibration (table below):
Concentus, Fragor and Tympanum keep their audit scores, and the five r51 A faces were scored by
me on their boards.

The passes are recorded in each unit's module (`PASSES`). Builders did them in three forks
(Aula + Speculum, Anulus + Translatio, Phasis + Discrimen), and I did Delay and Nitor; the
calibration and the final review are mine.

**How all eight first reached 10 (later withdrawn in part by the measured review below):**
- **The 9.6 plateau.** For several passes the units sat at 9.6, with the L lens at 4 for the
  same reason: axis, scale and chip captions were at 9.5–10 px at 100 %, the house minimum
  (ADR 0175). I first wrote that down as a house-wide trade-off.
- **The lift.** Speculum's fourth pass then lifted every word to 11 px or more without crowding
  anything. From then on, «nothing more known to change» was no longer true for the others.
- **The last pass.** Each unit got the same final pass: every word, number and unit ≥ 11 px,
  section names 11.5–12 px, widths measured with the real fonts. Redundant captions were merged
  or dropped rather than shrunk; for example, Aula's «stretched 110 %» went because the Stretch
  knob already shows it, as did Phasis's Range values, which the Low and High wells show.
- **The check.** Each was looked at again at 100 % and 200 % in the three themes.

**The measured review (2026-12-20).** The coordinator reviewed Delay's and Nitor's sheets and
could still name changes: a summary box on Delay's echoes, Nitor's exciter knobs reading about
25 px, a dense low-end column and a small «What it does» strip. So every unit was re-checked
with `tools/design/r51faces2/measure2.py`, in Slate, Paper and Night, on three questions:

1. **Covered data.** Does any word, chip or readout box lie over drawn data?
   - Each module wraps its data (curves, bars, bursts, traces) in `data_open`/`data_close`.
   - Text boxes are measured with the real IBM Plex fonts.
   - A filled box covers data only if it is drawn after it.
2. **Knob size.** What is each knob's *visible* diameter?
   - It is the outermost disc or ring standing ≥ 1.4:1 off the plate, sampled round it in the
     100 % render.
   - A dark skirt on a dark plate does not count.
   - Every knob must be ≥ 36 px, with one or two heroes.
3. **Density.** Which 200 × 200 window is the densest, measured against the median cell, and is
   that density earned?

Seven of the eight had real findings, now fixed; each unit's pass table gives the numbers.
- **Covered data:**
  - Delay's Time chip lay on the feedback envelope, and its summary box sat in the right lane.
  - Anulus's chips lay on the LFO swing tint.
  - Speculum's spectrogram chip lay on the spectrogram.
  - Phasis's High/Low tags lay on the glow.
  - Discrimen's «Under sensitivity» chip, and the glass reflection, lay over the traces.
- **Knobs that only showed their cap:**
  - Nitor, Aula, Speculum and Phasis on the dark themes, and Discrimen on Paper.
  - Each now has a lit rim of 3:1 or more on its skirt, added to the contrast pairs.
  - Nitor's knobs also grew, with Sub as the low end's hero.
- **Density:**
  - Speculum's bridge lost a redundant row.
  - Nitor's low end lost a header line and five key letters.
  - Discrimen's lane card lost two redundant marks.
- **Translatio** measured clean.

**After the review:** every A measures no covered data, every knob ≥ 36 px visible, and no text
under 11 px, in all three themes. The only exceptions are two things that are not knobs:
Anulus's LFO lamp, and Nitor's sun, which the tool reads through its glow (by hand it is 148 px).
Contrast is 690 pairs, none below the bar.
- **At 10 (6):** Anulus, Translatio, Phasis, Delay, Discrimen and Nitor. Their lists hold build
  notes only, or a density judged earned and written down.
- **At 9.6 (Aula and Speculum).** Each list ends in a trade-off whose net gain is not known. It
  is put to the owner on the page rather than guessed:
  - Aula: give the Tone inset a view of its own, at the cost of seeing both at once.
  - Speculum: widen the loudness bridge, at the spectrum's cost.

The calibration faces keep K 4 and L 4 for small text and small knobs, so the new faces are
measurably ahead of them on exactly those two lenses. The same measured review would lift them,
and it belongs to the round that builds them.

<!-- generated by doc2.py: start -->

### Summary

| Unit | Today | A final | C P K D L | Passes |
|---|---:|---:|---|---:|
| Aula | 5.2 | **9.6** | 5 5 5 4 5 | 7 |
| Anulus | 5.2 | **10.0** | 5 5 5 5 5 | 6 |
| Translatio | 5.2 | **10.0** | 5 5 5 5 5 | 6 |
| Phasis | 5.2 | **10.0** | 5 5 5 5 5 | 8 |
| Delay | 5.2 | **10.0** | 5 5 5 5 5 | 9 |
| Speculum | 5.2 | **9.6** | 5 5 5 5 4 | 5 |
| Discrimen | 5.2 | **10.0** | 5 5 5 5 5 | 8 |
| Nitor | 5.2 | **10.0** | 5 5 5 5 5 | 7 |

Calibration, the same lenses on the faces already approved:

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

### Aula

- **Fault today:** generic: a grey IR, a text list of rooms, a row of small knobs in four identical cards; the time controls are loose numbers
- **A (approved 20/12):** «Hall plaque»: the response is an envelope editor whose handles are pre-delay, attack, decay, gate and length; the tail's lows (gold) and highs (blue, dying sooner) drawn apart; rooms as engraved brass name plates by group; attack, decay, gate and length only as handles; below, one row of knobs (Stretch and Mix heroes at 80 px, the rest 44 px); a Tone inset with the cuts and damping; Night in smoked bronze; the window grows to 1100 × 640 (the real header and footer recomposed to the width, nothing scaled); no word, number or unit under 11 px (section names 11.5), measured with the real fonts
- **B:** «Waterfall»: a Pro-R-like frequency × level × time waterfall of the shaped tail, a room carousel, Stretch and Mix stacked at the right, the rest as label-beside-knob rows
- **Why A:** every time control sits on what it changes and the rooms stay in sight; B is showier but hides the rooms and reads slower

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 4 | 8.0 | first board: envelope editor with handles, rooms as name plates, Stretch and Mix heroes |
| 2 | 4 5 4 4 5 | 8.8 | both edges drawn over both bodies: gold and blue readable everywhere; 0 dB lowered 6 px: the Attack chip clears the title row; room tabs sized to their words; Night: smoked bronze plate, brighter gold engraving, the glass's backlight bleeding round its edge, the lit room plate glowing |
| 3 | 4 5 4 5 5 | 9.2 | a Tone inset in the empty top right: the cuts at 120 Hz and 9.0 kHz (gold, at the start) and one second later the highs pulled down by damping (blue, dashed); Night's glow made visible (a soft halo plus the line) |
| 4 | 4 5 4 5 5 | 9.2 | the Reverse key carries a swell glyph (a reversed envelope) beside its lamp |
| 5 | 5 5 5 5 4 | 9.6 | window 1000 × 640 → 1100 × 640; the shell rebuilt to the width from the real 200 % header and footer (title, preset and buttons slices moved, the empty columns stretched; no glyph scaled); attack, decay, gate and length are handles only (no duplicate knobs); pre-delay and length now round handles like the rest; the lower half is one calm row: rooms (compact plates, a «Load file…» key) then Time (Stretch hero 80 px, Pre-delay), Tone (Low cut, High cut, Damping), Space and output (Width, Mix hero 80 px, Level): one label line, one centre line, one value line; small knobs 44 px; Reverse moved into the glass's title row as a key with its swell glyph; Tone inset 256 × 112, clear of the length line |
| 6 | 5 5 5 5 5 | 10.0 | every word, number and unit ≥ 11 px, section names 11.5 px, all measured with the real fonts (was 9.5–10.5): the handle chips (captions 11, values 12, plates sized to their text), the response's dB and time axes, the Tone inset's title, legend and axis, the glass legend, the room tabs and decay times, the units in the wells, the key words; the engraved headers' rules start where the measured word ends (they were estimated); «stretched 110 %» dropped from the glass's title (the Stretch knob says it); the Reverse key moved left beside the shorter title |
| 7 | 5 5 5 4 5 | 9.6 | covered data: none before and after (the handle chips sit beside the tail, the Tone inset and legend on empty glass); the response's curves and the inset's curves now wrapped as data; knobs: on Slate and Night the rubber body stood only 1.19–1.39:1 (Slate) and 1.01–1.16:1 (Night) off the brass, so the knob the eye saw was its dark track; a satin rim (r − 0.7, 1.4 px; Slate #9a8a6c 3.2–3.7:1, Night #857455 3.6–3.8:1, in pairs() as ui) makes every knob's visible diameter its body: 44 px, heroes 80 px (Paper's body was already 9.3:1); density: the densest 200 × 200 is the room list (14 items against a median cell of 5): a chooser of five named rooms with their times, earned, kept |

What is left:

- the Tone inset is a second, small plot (256 × 112) in the response's corner; a Tone view of its own (a toggle on the glass) would read better, at the cost of not seeing both at once
- code-side: the drop target and the 1100-px default size

### Anulus

- **Fault today:** Two LFO cycles again (the modulation family's silhouette) and a partials view without a scale; small knobs in three cards.
- **A (approved 20/12):** «Module»: a walnut modular case with rails — Carrier (hero ring Frequency with its note, the wave, stereo phase), LFO (Rate with a beating lamp, clock rocker, shapes, Swing), Output (Mix hero) — beside a lab scope: the mirror on a linear axis (f → c − f, c + f, exact), the swing as a bar on the base line, and in × carrier = out.
- **B:** «Mirror»: the mirror on a log axis across the width over a keyboard (the carrier's key lit), arcs pairing the sidebands; a printed legend panel below.
- **Why A:** A silhouette no other unit has, and two exact pictures of what a ring modulator does; B is the house layout again.

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 4 | 8.0 | the approved A as first drawn |
| 2 | 5 4 5 5 4 | 9.2 | an IN/OUT level meter in a small dark window replaces the maker's plate; shape keys 42 x 30; the carrier's note centred under its readout; brushed module panels; Night of its own: darker walnut and panels, deeper shadows, phosphor bloom on the sidebands, the carrier and the three traces; legend says the input (G3) and the swing (±5 st) |
| 3 | 5 5 5 5 4 | 9.6 | brushing at half strength; the case's walnut cheeks widened (modules inset 24 px); 200 % crops reframed on module edges |
| 4 | 5 5 5 5 4 | 9.6 | the product reads down the rows as a formula: IN, × CARRIER, = OUT (Spanish fits) |
| 5 | 5 5 5 5 5 | 10.0 | every word, number and unit at 11 px or more (labels, key and rocker words, knob scales, well units, scope axis, ±196 chips, carrier chip, legend, product rows, caption, 10 ms, meter names and dB marks); module names stay 11.5 px; the level window grows to 44 px with 18 px rows and the Output module moves up 8 px to hold it; the product rows' label slot widens to 90 px so PORTADORA fits; legends spaced by the real font's widths (even gaps); Spanish measured with each string's own tracking — no misfit |
| 6 | 5 5 5 5 5 | 10.0 | measured (measure2): covered data 4 → none in all three themes — the carrier chip, the −196/+196 chips and their boxes lay over the LFO swing tint; the swing is now a range bar on the base line under the carrier, the ±196 numbers sit unboxed either side of the carrier line, and the chip reads «c = 660 Hz» (the caption's c; the note stays in the Carrier module, so the scope no longer repeats it); knobs: every knob ≥ 48 px visible (Frequency 116 and Mix 92 the two heroes); the only disc under 36 px is the LFO's lamp (23 px), a lamp, not a knob; density: densest window 24 items at (420,378) against a median of 6.5 — 9 of them are the meter's unlit LED segments; the real 15 are Output's knob and readout, the level meter and its scale: earned |

What is left:

- nothing on the board I would change; for the kit: the meter needs Anulus's in/out level as new telemetry, and Night's bloom must be drawn with the kit's glow rings and diffed

### Translatio

- **Fault today:** Anulus's silhouette (two LFO cycles + partials + three cards) and a spectrum without a clear scale.
- **A (approved 20/12):** «Receiver»: a 19" rack front — the phosphor spectrum on a clear linear Hz scale (a ghost ruler of the input, every partial moved by the same 173 Hz, up green, down coral, feedback's next turn faint), the shift tuned on a slide-rule dial with a red needle and a big pointer knob, the rest in a rack row.
- **B:** «Before and after»: two stacked spectra joined partial to partial; the controls in a column at the right.
- **Why A:** One picture of what a frequency shifter does, and a silhouette (a lab rack with a radio dial) no other unit has; B's column is cramped.

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 3 4 4 | 7.6 | the approved A as first drawn |
| 2 | 4 5 5 5 4 | 9.2 | real chicken heads: rounded back lobe, long pointer past a black bakelite skirt, white inlay, on an aluminium washer (reads on Paper too); hollow marks where the new fundamental's harmonics would fall: only the first partial lands on one; Night of its own: a darker plate and ears, the phosphor's bloom under the partials, a faint glow on the glass, the needle glowing |
| 3 | 5 5 5 5 4 | 9.6 | seven partials on a 0–2 kHz axis: the screen is full, the misfit visible on five marks; the caption is one line |
| 4 | 5 5 5 5 4 | 9.6 | legend: «Where 393 Hz's harmonics would be»; 200 % crops reframed on clear edges |
| 5 | 5 5 5 5 5 | 10.0 | every word, number and unit at 11 px or more (labels, lamp-key words, dial numbers, ← DOWN / UP →, SIDEBAND REJECTION 69 dB, legend, caption, +173 chip, screen axis, the swing note, well units); stripe titles 11 → 11.5 px; the caption's plate dropped — the screen's grid now starts under the caption row, so Night shows no dark box; Clock keys widened to 68 px (AL TEMPO fits) and Shape keys re-centred under them; the Feedback rule moved 2 px so REALIMENTACIÓN fits at 11.5 px; legend spaced by the real font's widths; the Spanish legend is laid out and measured against the Spanish rejection readout (no overlap) |
| 6 | 5 5 5 5 5 | 10.0 | measured (measure2), data wrapped (ghost ruler, feedback turn, harmonic marks, shifted partials, arrows, the dial's swing band and needle): covered data none in all three themes — the +173 chip is now drawn after the data and sits on clear glass, the caption over the grid only; knobs: chicken heads measured by the tool through their aluminium washer — Shift 81 px (the hero with the tuning dial), Feedback/Mix/Output 69, Swing/Rate 57; none under 36; density: densest window 25 items at (480,398) against a median of 5.0 — the LFO's Clock and Shape keys (8 keys, each counted twice with its lamp window); the real 17 are three choices of one LFO in their standard sizes, 4 px apart or more: earned |

What is left:

- nothing on the board I would change; for the kit: Night's bloom must be drawn with its glow rings and diffed

### Phasis

- **Fault today:** the family silhouette (two LFO cycles + cards), a half-empty Stages card; the sweep and the notches never meet in one picture
- **A (approved 20/12):** «Barrido» — a sweep map (time across, frequency up, notches as teal lanes on an amber glow) linked on one frequency axis to the response now; Low/High bound lines through both; one stomp plate with Rate and Feedback as heroes and a stepped Stages rotary
- **B:** «Pedal» — a literal orange stomp box: VFD response window, three huge rubber knobs, stages rotary, a footswitch for Classic/Lamp vibe; the rest on a side panel
- **Why A:** A shows what a phaser does (notches sweeping, and where they are now) in one linked picture; B is charming but its display says less and half its face is decoration

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 4 | 8.0 | the approved A as first drawn: sweep map linked to the response now, one plate |
| 2 | 4 4 5 5 4 | 8.8 | sweep map in vectors: each level band is the fc curve shifted (exact, not traced); Night: amber spill round the bezel, phosphor bloom on notches and curve, glowing arcs and lit pills, darker plate; one vertical Classic / Lamp vibe switch; «Stepped shapes only» under Edge |
| 3 | 5 5 4 5 5 | 9.6 | readout joins the legend («0.30 Hz · 2 cycles shown»); notch tags inside the glass; Range rule printed in Notches, Low–High span lit; response pane −30 … +6 dB: the curve fills it; burnt-orange speckled powder-coat plate (Slate); Mix larger, Edge / Stereo r 20; bands at 1 dB |
| 4 | 5 5 5 4 5 | 9.6 | off controls' knobs recede to 55 % in every theme, their words stay at full contrast; 200 % crops no longer cut the readout or Range |
| 5 | 5 5 5 4 4 | 9.2 | checked the map against the response: lanes and response share one fc(t) and notches = fc·tan((2k−1)·90°/N); measured on the board, the left lanes cross the playhead at y 132 / 195 = 5.2 kHz / 895 Hz, the response notches at y 132.2 / 195.5 (within a pixel); rings on the left lanes where they cross the playhead, so the match reads at a glance; integrator's rescore of L on the house text rule |
| 6 | 5 5 5 5 4 | 9.6 | right lanes a quiet ghost (1 px, 40 %, no dash) passing under the left lanes; left lanes cased in near-black, so the ghost breaks where they cross and the eye follows the left; legend «Left» · «Right: 90° ahead» (the right lane peaks a quarter cycle earlier); judged calm at 100 % and 200 % in Slate, Paper and Night |
| 7 | 5 5 5 5 5 | 10.0 | every word, number and unit at >= 11 px (A only; B keeps its sizes): Hz and time axes, the response's dB axis, the legend, notch tags, Low/High tags, knob scale numbers, units, pills, captions under values; section names and glass headers at 11.5 px; re-spaced: legend steps from measured widths (Spanish «Derecha: 90° adelante» fits), notch gutter 74 px, knob numbers set further out for their size; Range's «100 Hz – 3.5 kHz» dropped (the Low and High wells say it); the rule's span «20 Hz … 20 kHz» printed instead; checked in the SVGs: no font-size under 11 in any theme; 200 % crops cut nothing |
| 8 | 5 5 5 5 5 | 10.0 | measured with measure2 in all three themes. Covered data: the HIGH/LOW tags sat on the glow and lanes (4 words, 2 boxes); they are now in a tag column left of the frequency labels, on the lines they name -> none. The glow bands now end at the map's edge (before, their shapes ran outside it under the clip); knobs: visible 0 px on every knob (dark rubber on the dark plate) -> a 1.4 px lit rim (4.5:1 on the plate, in pairs()); visible now 84 Rate, 84 Feedback, 64 Stages, 56 Mix, 44 Low, 44 High, 40 Edge, 40 Stereo, 40 Output, 40 Intensity (36 before: r 18 -> 20); off knobs keep their lit rim; density: 20 items in the Sweep cluster (Clock, six shape keys, Edge, Stereo) against a median of 3.5: earned (one selector and its two modifiers), left as is |

What is left:


### Delay

- **Fault today:** a column of readouts like a form beside the echoes; four small knobs in three cards; the note a drop-down
- **A (approved 20/12):** «Tape echo»: the echoes on the bar's beat grid, left over right, cooling coral→rust per repeat, time and feedback as handles, what is heard in a strip under the ruler, off the echoes; an engraved deck with the note dial (base) + feel keys, Feedback, Tone, ping-pong, Mix
- **B:** «Note grid»: the 27 note values as a key matrix at the left, the echoes in the middle, a knob column at the right
- **Why A:** the echo explained on the bar, the note the main gesture; B's screen is narrow

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 3 | 7.6 | First drawing: echoes on the beat grid, the deck below. |
| 2 | 4 4 4 4 4 | 8.0 | Bar.beat on every grid line, «BEAT» in the gutter; dB gutter 0 / −20 / −40 for both lanes; Screen 284 px, deck 250 px: titles clear the scales; Mix as a knob like Tone; Sides as a vertical rocker with its one line |
| 3 | 4 4 4 5 4 | 8.4 | Each repeat drawn as the hit it is, its fine ripple (the highs) smoothed a little more at each pass; Echoes clipped to the screen; Paper: a soft light grain; Rockers are hardware: dark in every theme; Night: deeper vinyl, the phosphor blooms |
| 4 | 5 4 5 5 4 | 9.2 | A brushed nickel band on the heroes' skirts (FL's calm silver); Screen words 10–10.5 px; B: no chips colliding in its narrow screen |
| 5 | 5 4 5 5 4 | 9.2 | Titles up 6 px so 1/4 and 50 are printed; Sides' line at 10 px |
| 6 | 5 5 5 5 4 | 9.6 | The screen became a phosphor tube's window: a nickel trim (the knobs' metal) round a deep black bezel, rounded glass, one soft reflection; the screen 3 px further in |
| 7 | 5 5 5 5 5 | 10.0 | Every word at 11 px or more (Speculum showed the 10 px floor is not a wall): the beat and seconds rulers, the dB gutter, the chips, the legend, the knob scales, rocker and key words, units in the wells; captions 11.5 px, section names 12 px; «BEAT» set tight at the gutter's edge so it clears 1.1; Knob scale labels set out by their own width, clear of the ticks; Sides' two lines became one: «Repeats cross sides»; Checked at 100 % and 200 % in Slate, Paper and Night: nothing touches |
| 8 | 4 5 5 4 5 | 9.2 | Review (the coordinator, 2026-12-20) — row 7's 10 withdrawn: the summary box (repeats heard, tail, tone per repeat) sat in the right lane at 1.5–3.0 s, where longer echoes are drawn, and the colour legend sat in the upper lane; MAKES «375 ms at 120 BPM» read as a form field; Measured with measure2: the Time chip's box hid 83 points of the feedback envelope |
| 9 | 5 5 5 5 5 | 10.0 | What is heard moved to one strip inside the glass under the seconds ruler (repeats heard, tail, tone per repeat, then the colour legend), widths measured with the real fonts; the lanes gave up 30 px; The Time and Feedback readings sit under the envelope with a leader from their handles: measure2 finds no data under any word or box in Slate, Paper or Night (was 83 points); MAKES removed: the time it makes is the Time handle's reading; Clock and Feel re-centred; Knobs measured: Note value and Feedback 92 px (visible 84), Tone and Mix 56 (visible 51); densest 200 × 200 = 15 items (the Repeats section) against a median of 5 — earned, it holds the hero and its scale |

What is left:

- Nothing more known to change in the design; in code, the kit's Night bloom is diffed against this board

### Speculum

- **Fault today:** a pale sage LCD fills the window: four equal panes, thin black traces, no hierarchy; loudness is a table of small text
- **A (approved 20/12):** «Meter bridge»: the spectrum is the hero (average filled, held peak red) over a spectrogram on the same axis; a right-hand bridge with integrated loudness as the big number, a LUFS column with the target, the other readings, peak/RMS, vectorscope and correlation; the views as the bench's pill push-buttons, each LCD in its moulded bezel; one settings row in one rhythm (44-px rings, Target the 54-px hero); a backlit dark LCD, silk-screened names; no word under 11 px; Night's LCDs glowing inside the glass
- **B:** «Bench instrument»: a racked bench meter — a big round goniometer under a correlation arc, a needle loudness meter with the target, a smaller spectrum
- **Why A:** real hierarchy with every reading kept in sight; B spends half the window on the vectorscope

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 3 4 3 4 | 7.2 | first board: spectrum hero over a spectrogram on one axis, a loudness bridge, a backlit LCD |
| 2 | 4 4 4 4 4 | 8.0 | silk-screened section names with rules and four screws on the enamel (a bench instrument); displays taller; the strip one row; spectrogram darker: olive ground, lime only on the hits; Night: its own near-black green enamel, lime-tinted printing, a glow line round the LCDs |
| 3 | 5 4 4 5 5 | 9.2 | floor −72 dB chosen: the spectrum fills its pane, the summary line says so; strip rings at 36 px, labels clear above, Target a cell like Average and Slope; Night's LCDs glow (a soft lime halo and a line); the printed rule starts where the words end, measured |
| 4 | 5 5 5 5 5 | 10.0 | every word ≥ 11 px: the pane's axes, the meter scale, the bridge's rows, chips, legend, summary line and the strip (was 9.5–10, the house minimum, which held L at 4); the strip in one rhythm (label line, control line): rings 36 → 44 px, discs a step lighter than the enamel on Slate and Night; Target the one hero at 54 px, set apart by its gap; FFT trimmed to 2k–16k and Floor widened so no segment word touches its edge; the view tabs became the bench's pill push-buttons (one lit lime): calmer than the segmented bar; both LCDs sit in a moulded bezel in the enamel's colour (the display's frame); Night's glow moved inside the glass so it does not paint the bezel. Both kept: they read calmer, not busier |
| 5 | 5 5 5 5 4 | 9.6 | covered data: the «SPECTROGRAM · LAST 6 s» chip (149 × 18 px) sat on the spectrogram's cells; it left them for a time axis in the gutter («now» / «−6 s», like the dB axis); the −72 label, crowding it, went (the floor is named in the summary line); now none; knobs: the measuring tool does not see a ring knob (two concentric shapes), so measured by hand: the track ring stands 1.47–1.67:1 off the enamel (visible 47.4 px, Target 57.4 px), but the disc only 1.25–1.48:1 on Slate and Night; a satin rim on the disc (Slate #7d8970 3.4–3.7:1, Night #6f7b5e 3.7–3.9:1, in pairs() as ui). Target's arc now runs from the minimum (a level, not a trim), so the one hero reads lit instead of a bare track; density: the densest 200 × 200 was the bridge's readings (22 items, median 5); the Target row went (the red mark, the strip's Target and «under the target» already say it) and the rows re-spaced 25 → 32 px: now 19 items at the bridge's head, median 4.5 — the readings are the instrument's output, earned |

What is left:

- the bridge is still the densest place (19 items, 4.2× the median) and its peak/RMS column is tight at 102 px; a wider bridge would give it air at the spectrum's cost

### Discrimen

- **Fault today:** teal and pink bars without hierarchy (the body hides the hit), a readout column like a form, generic cards with small dials
- **A (approved 20/12):** «Dos carriles» — the dual-beam scope as two lanes (transient above, body below the dividing line), each lane's Gain/Comp/Tilt/Solo beside it; Sensitivity shown by which hits count, Length as a shaded window and a bracket; Detection and Output with meters at the foot
- **B:** «Mesa partida» — one large split hit on top; mirrored Transient and Body strips with Detection and Output on the dividing line
- **Why A:** A ties each part to its controls row by row and draws Sensitivity and Length on the hits; B is tidy but one hit says less and the body is thin on a linear scale

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 3 4 4 4 | 7.6 | the approved A as first drawn: two lanes, each lane's controls beside it, Detection foot |
| 2 | 5 4 5 5 4 | 9.2 | each lane card gets its peak meter in the lane's colour (fills the corner); CH1 / CH2 tags on the glass and on the cards (dual-beam scope); «Hits taken 3 of 4» shows Sensitivity at work; printed cards: fibre and corner marks; Gain r 42 |
| 3 | 5 4 5 5 5 | 9.6 | Night: beams bloom, scope light on the card, darker cards; meter scale «dBFS −48 … 0» |
| 4 | 5 5 5 4 5 | 9.6 | graticule ticks on each beam's centre; tube glass: reflection and inner rim; printed model line under the meters |
| 5 | 5 5 5 5 5 | 10.0 | beam edges only where the part has level; the floor is a quiet line |
| 6 | 5 5 5 5 4 | 9.6 | integrator's rescore on the house text rule, no drawing change |
| 7 | 5 5 5 5 5 | 10.0 | every word, number and unit at >= 11 px (A only; B keeps its sizes): scope axes, chips, legend, CH tags, «Under sensitivity», lane PEAK and dBFS, knob scale numbers, units, pills, Solo, the latency note, In/Out and their scale; section and lane names at 11.5 px; re-spaced: chips sized for the larger captions, legend moved right, lane meter re-spaced; merged: the meter scale is «−48 · −24 · 0 dBFS» (−12 and the loose «dBFS» dropped); the model line shortened to «TRANSIENT / BODY SPLITTER» so it clears Output's well; checked in the SVGs: no font-size under 11 in any theme; Spanish captions measured with the real fonts fit |
| 8 | 5 5 5 5 5 | 10.0 | measured with measure2 in all three themes. Covered data: the «Under sensitivity» chip on the transient lane (81 + 123 points) and the glass reflection drawn over the traces (5 113) -> the caption moved to the dividing strip beside its hollow mark, the reflection under the traces -> none. LENGTH, COMP and HITS TAKEN measured clear; knobs: Slate and Night 84 / 44 / 52 px visible; Paper 54 / 28 / 33 (silver skirt on the light card) -> the skirt's edge 1.4 px, #5d6168 on Paper (in pairs()): now 85 / 45 / 53; density: 21 -> 20 items in the transient lane card against a median of 6.5 (the card's CH tag and Gain's ±12 numbers dropped); earned: one lane's whole control set; the body lane's fill lightened (edges 0.5, centre 0.14, was 0.75 / 0.35): the body is most of the sound, and its long block no longer outweighs the hits; its lit edges carry it |

What is left:


### Nitor

- **Fault today:** a large empty dark area; tiny words; twelve small knobs in a strip; nothing shows what it does
- **A (approved 20/12):** «Sun and spectrum»: the sun kept, a spectrum strip on the same glass (tone, sub, lift, harmonics), the exciter's knobs under their frequencies, large character facets, a low-end panel with keyboard, low band and crossover handle
- **B:** «Spectrum»: the spectrum across the top, the sun in the lower middle, small knob rows at the sides
- **Why A:** keeps the approved sun and fills the void with the effect; B demotes the sun

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 5 4 4 3 | 8.0 | First drawing: the sun kept, a spectrum strip on its glass, facets, a low-end panel |
| 2 | 4 5 4 5 4 | 8.8 | Readouts stacked under a rule; «G1 49.0 Hz»; Frequency notches as small triangles on the exciter plate's edge; Colour gets its value well; Night: the traces and the corona bloom |
| 3 | 4 5 5 5 4 | 9.2 | Up-to chip narrower, inside its display; Air under 11 kHz (the middle of its band); Exciter's two helper lines removed (the triangles say it) |
| 4 | 5 5 5 5 4 | 9.6 | Amount as one calm rose arc with eleven scale marks; the rays alone are the harmonics |
| 5 | 5 5 5 5 5 | 10.0 | Every word at 11 px or more (Speculum showed the 10 px floor is not a wall): the spectrum's Hz and dB axes, its legend and «WHAT IT DOES», the band names (11.5), the facets' lines (wrapped at 41), the low band's axis, the keyboard's letters, every caption and unit; headings 12 px; The crossover reading as a two-line chip «UP TO / 100 Hz» out where the bass has fallen away, a rose leader from the handle; «Sub» set left of its crest; Checked at 100 % and 200 % in Slate, Paper and Night: nothing touches |
| 6 | 4 5 3 4 5 | 8.4 | Review (the coordinator, 2026-12-20) — row 5's 10 withdrawn, measured with measure2: the exciter's knobs show 25 px (a dark skirt on a dark plate leaves only the silver cap), the low-end and output knobs 27 px; the low-end column is the densest region (21 items per 200 × 200 against a median of 6.5); «What it does» is a 108 px strip for the face's main explanation |
| 7 | 5 5 5 5 5 | 10.0 | A lit rim on every knob's skirt (4.2:1 Slate, 4.1:1 Night against the plate; Paper's dark skirt already stands 16:1): visible diameters now exciter 48 px (was 25), low end 48 px with Sub the hero at 56 px in gold (was 27), Mix and Output 52 px (was 27); the sun stays the face's hero at 148 px (measured by hand: the tool sees its glow); The corona drawn 12 % smaller (sun 74, ring 134) so «What it does» grows from 108 to 170 px tall: the sub, the lift, the tone and the harmonics now read at a glance; Low end: «Sub follows» inline with its pills; the keyboard prints only C and the tuned G; Sub and Lift on the tonic (gold) on the first row, wells aligned; Bass harmonics and Tight below; densest window now 18 items (was 21); measure2: no word or box over data in Slate, Paper or Night |

What is left:

- The low end stays the densest region (18 against a median of 6.5); earned — it is a second instrument (key, mode, the band and its crossover, four knobs, two live readings). Folding the Key menu into the keyboard was weighed and kept apart: the menu says where the key comes from
- In code, the kit's Night bloom is diffed against this board
<!-- generated by doc2.py: end -->

## Contrast and Spanish

- `tools/design/r51faces2/contrast2.py` checks every unit's `pairs()` in all three themes and
  writes `docs/round51/faces2/contrast.md`. Text must reach 4.5:1 and non-text 3:1; «decor»
  pairs are listed but not gated. No pair falls under the bar.
- Every label on each A was looked up in Spanish (`crates/cantus-ui/locales`) and measured at the
  board's size; the slot holds it. The tightest are Realimentación (Phasis, Translatio),
  Compresión beside Inclinación (Discrimen) and Amortiguación (Aula).

## For the build (what each face asks of the code)

- **Aula A** grows the window to 1100 × 640. Attack, Decay, Gate and Length become handles only.
- **Anulus A** has an in/out level meter, which needs new telemetry: the unit does not send its
  levels today.
- **Delay A** splits the note into base and feel on the face (the same `note` parameter:
  base × 3 + feel).
- **Nitor A** shows the crossover as a handle on the low-band display, and «Tight now» and
  «Sub now» readouts.
- **The Night blooms** (Delay, Nitor, Anulus, Translatio, Speculum, Aula) are SVG blurs here; the
  kit draws them with the light recipe's glow rings.
- **ADR 0106** applies to every display: it stops at rest.
- **Each face** keeps today's composition as *Classic* in the ⋯ menu (ADR 0190).

## Reproduce

```
shoot_skins <shots> --drawn aula anulus translatio phasis delay speculum discrimen nitor
shoot_skins <shots> --drawn --night aula anulus translatio phasis delay speculum discrimen nitor
set R51F2_SHOTS=<shots>  R51F2_WORK=<scratch>
python tools/design/r51faces2/<unit>.py         # boards and sheets, one unit
python tools/design/r51faces2/contrast2.py      # contrast.md
python tools/design/r51faces2/page2.py          # preguntas.html
python tools/design/r51faces2/doc2.py           # the generated tables in this file
```

## Built (21/12)

Each of the eight is built in code the way the first five were (`docs/round51/faces.md`,
«Built» and «Polish»): ADR 0190's *composition of its own*, the default face, with the face
it replaces kept as *Classic* in the ⋯ menu (kept in `settings.json`); the kit only (no stock
widget, no literal colour — every ink from `kit/skin/boards_<unit>.rs`, generated from the
approved board by `tools/design/r51faces2/gen_rust2.py`); every knob through the kit's cell
(drag, wheel, keys, double-click to type, Shift fine, reset, the right button's menu, learn,
modulation); hover help on every new control; both locales; the displays stop at rest (ADR
0106). One builder per face, two at a time on the one build slot; the coordinator's groundwork
first (`085f6f14e`) and the shared fixes last.

| Unit | Face (code) | Beside its board | Score C P K D L | /10 |
|---|---|---|---|---:|
| Delay | `views/fx/delay_tape.rs` | `built/delay.jpg` (+ Free, triplet) | 4.5 4.5 5 4.5 4.5 | 9.2 |
| Anulus | `anulus_module.rs`, `anulus_scope.rs` | `built/anulus.jpg` | 5 4 5 5 4 → 5 5 5 5 4 | 9.6 |
| Translatio | `translatio_rack.rs`, `translatio_screen.rs` | `built/translatio.jpg` | 5 4.5 5 5 4.5 → 5 5 5 5 4.5 | 9.8 |
| Phasis | `phasis_sweep.rs`, `phasis_law.rs` | `built/phasis.jpg` (+ lamp vibe) | 5 5 5 5 4.5 | 9.8 |
| Speculum | `speculum_bridge.rs`, `speculum_glass.rs`, `speculum_smooth.rs` | `built/speculum.jpg` (+ on a song's master, the five other views) | 5 5 5 5 4.5 | 9.8 |
| Discrimen | `discrimen_beams.rs`, `discrimen_lanes.rs` | `built/discrimen.jpg` | 5 4.5 5 5 5 | 9.8 |
| Aula | `aula_plaque.rs`, `aula_glass.rs` (window 1100 × 640) | `built/aula.jpg` (+ reverse, plate) | 5 4.5 4.5 4.5 4.5 → 5 4.5 5 5 4.5 | 9.6 |
| Nitor | `nitor_sun.rs`, `nitor_glass.rs`, `nitor_lowend.rs` | `built/nitor.jpg` | 5 4.5 5 4.5 4.5 → 5 5 5 4.5 4.5 | 9.6 |

(The arrows are the shared fixes below: Anulus's and Translatio's Slate covering was darker
than the board until the palette's room was taken from the installed theme.)

### What each face reads, and what is left

- **Delay** — the echoes on the song's beat grid, left over right, each repeat a hit cooling
  coral → rust by Tone's real loss per pass; the Time handle drags across (synced: the
  nearest base note, the feel kept; free: `time_ms`), the Feedback handle up and down on the
  third repeat, one undo each; the strip under the seconds (repeats heard to −60 dB, tail,
  tone per repeat at 8 kHz, legend) computed from the parameters. The Note dial is the base
  and the Feel keys the feel of the one `note` parameter (base × 3 + feel); a Feel key while
  Free turns Sync on at the nearest note, as one step. **New telemetry** (`cantus-dsp`
  `delay::tel`: blocks, input, each side's echo, tempo — held peaks, written only, zeroed on
  reset/skip): the dry hit lights with the input, each repeat glows with the input one
  repeat-time ago, a thin meter per lane. Left: Night's scale numbers a little less pink than
  the board's, «1/4» not singled out in coral on the scale, the live lane meters (not on the
  board) to be judged by the owner.
- **Anulus** — the walnut case (Carrier, LFO, Output) beside the lab scope. Measured: the
  input partials (a Hann FFT of the analyser's input, the top 12 peaks, parabolic
  interpolation, re-measured only when new pairs arrive) and the IN row; computed: the
  sidebands n·c ± f from those partials and the carrier's harmonic series, × CARRIER, = OUT,
  the swing bar. The IN/OUT meter reads the unit's existing `IN_PEAK`/`OUT_PEAK` (faces2.md's
  «new telemetry» was not needed); a DSP test pins them. Left: the real six-harmonic IN trace
  is busier than the board's drawn curve; «10 ms» and «1 k» set with the kit's narrow
  number/unit gap.
- **Translatio** — the 19" rack: the phosphor spectrum (measured input partials, every
  partial moved by the real shift, feedback's next turn, the hollow harmonic marks, the
  rejection from telemetry or the filter's design value at rest), the slide-rule dial with
  its red needle (click to tune, drag, Shift fine; a live pointer while the LFO swings), the
  chicken-head Shift, the rack row; the LFO group dims with a word when Swing is 0. Left: the
  down partials drawn at their real level (the board drew them at 94 %); partials shifted
  below 0 Hz drawn folded where they are heard; Rate's arc from its real default.
- **Phasis** — the sweep map and the response share the DSP's own law: a TPT allpass
  cascade, `tan(π f_k/fs) = tan(π fc/fs)·tan((2k−1)π/2N)` (`phasis_law.rs`, 4 tests), and
  with feedback the notch is the response's real minimum — so at the board's moment the
  upper notch reads 5.04 / 6.1 kHz where the board drew the analog 5.2 kHz. The playhead is
  the LFO's real phase; the lamp vibe now sends `PHASE_L/R` as the classic does (telemetry
  only, a DSP test). At rest when the phase and the stages hold for 0.25 s (a stopped song's
  units still run blocks). Left: the powder coat uses the kit's `TolexFine` (no speckle tile
  yet); shape keys 4–6 use `modfx::shape_glyph`.
- **Speculum** — the meter bridge: the spectrum is the hero over the spectrogram on one Hz
  axis, the bridge beside it (integrated as the big number, the LUFS column with the target,
  momentary, short-term, true peak, range, peak/RMS, the goniometer, correlation), the views
  as pill keys, one settings row with Target the hero. Every reading is the analysis's own
  (`cantus_dsp::speculum::Analysis` on the UI thread — no new telemetry); `Analysis` lends
  its bins and the slope read-only. The curves are smoothed as band analysers draw them
  (`speculum_smooth.rs`): a Hann window in log frequency, 1/6 octave for the average and
  1/12 for the held peaks, read as **power per 1/6-octave band referred to the band at
  1 kHz** (IEC 61260-style: at a 3 dB slope every band reads its own power — a test feeds
  pink noise at a known band level; a full-scale sine still reads 0 dB); the spectrogram's
  rows smoothed the same way as they arrive; nothing worked out at rest. Two shot states:
  a Keys track fed a 32-second demo song in sections (`speculum_demo.rs`), and — the
  analyser's own job — **on the master of the demo song «heart»** (`shoot_skins --master`:
  the song rendered offline once, 32 s two thirds in measured block by block): −9.9 LUFS
  integrated, −1.1 dBTP, 1.7 LU range, correlation +0.62. Fixed on the way: the Classic
  vectorscope drew a left-only signal up the right diagonal. Left: on the Keys track the
  pad's harmonics leave a few dB of ripple in the low mids (honest at 1/6 octave); the
  header shows «Default» where the board shows the preset's name.
- **Discrimen** — **new telemetry** (`cantus-dsp/src/discrimen_scope.rs`): scope columns at
  375 a second (transient, body and input peaks in 0.75 dB steps and the mask, packed in one
  f32, a ring of 48 in slots 16–63), onsets heard/taken (slots 11–15), the input peak (slot
  10); written into fixed arrays, the audio path untouched. The sweep is a run of the unit's
  own columns, triggered, held until the next complete one; «Hits taken 3 of 4», «Under
  sensitivity», Length's window, the lane cards with their peak meters. Left: the transient
  beams decay with the real mask, not the board's sharp triangles; the demo's body Comp at
  65 % so the reading is not 0.0 dB; the fibre is the kit's tile laid faint.
- **Aula** — the response is an envelope editor: pre-delay, attack, decay, gate and length
  are round handles (drag with undo, Shift fine, double-click resets, the menu types,
  automates, modulates; gate below the floor turns it Off), chips beside the tail; lows
  (gold) and highs (blue) measured from the shaped preview response (`aula_shape::bands`,
  `Outline.lows/highs` — the picture only, playback untouched); the Tone inset (the real cut
  response at the start, the damping law at 1 s) in the same view, as the owner chose; rooms
  as engraved plates with their times, «Load file» and the drop target; Stretch and Mix
  heroes. The window is 1100 × 640 (Classic lays out at that width too). Left: the preview is
  computed at 12 kHz, so the highs reach only 6 kHz and the blue dies only a little sooner
  than the gold — true to this response, quieter than the board; a faster band split would
  cost the drag.
- **Nitor** — the sun is the Amount knob (148 px, eleven marks, one rose arc) in its corona;
  «What it does» is the band gains (telemetry when live) plus the lift's exact bell at the
  tonic and its octave, the sub and the harmonics from the unit's real levels; the low end:
  the Key list, the keyboard (C and the tuned note), the measured bass (an FFT of the
  analyser's pairs, sixth-octave smoothing), the crossover handle on the real `xover` with
  undo and its «UP TO» chip, «Tight now» and «Sub now» from the existing telemetry (`T_TIGHT`,
  `T_SUB` … were already sent). Left: the readings are the demo's real ones (Sub now −27 dBFS
  where the board drew −9.6); the header shows «Default» where the board shows the preset's
  name; Mix and Output 4 px higher so their wells stay in the body at 75 %.

### The second pass (22/12)

- **Shared:** every round-51 face picks its palette's room from the installed theme
  (`tokens::current()`; the unit frame's style mixed Night part of the way, so Slate faces —
  the first five too — were darker than their boards: Tremor's covering 22/31/29 against
  29/40/38, now equal); `shoot_skins` places the editor at the canvas's corner (placed for the
  first time it kept 8 points off the edges, which cut the right edge and the status strip on
  every 100 % shot — the strip itself measures as the board's: same glyphs, same 24-point band);
  `Words::mono_strong()` (Plex Mono Medium) for the boards' bold mono.
- **Aula** — the lows and highs are measured on the response as it plays (in the engine's kernel
  build, off the audio thread; the 12 kHz preview only while a drag changes it); the gold body
  under, the blue over; the Tone inset placed where it covers the least of the response; chips
  beside their dots. Measuring that showed the built-in halls keeping their highs too long
  (`docs/round51/aula-bands.md`: T30 per octave band against Beranek and ISO 9613-1), so
  **`DSP_VERSION` 30** (26 on its branch): wood, live, the chambers and the halls split their late field with
  fourth-order Linkwitz–Riley filters and take ISO 9613-1's air by absolute time, their RT
  retuned to the surfaces' (bass ratio 1.16–1.20), their loudness on music kept; small rooms,
  plates and springs the same bits. Golden hashes of the engine's Aula at its starting preset
  (concert, cathedral, plate, spring; `tests/aula_golden.rs`), and ADR 0022 amended: Aula's
  responses are built on the store's worker and handed to the engine at a later poll (renders,
  freeze and listen stay synchronous). Before/after clips: `crates/cantus-ui/examples/aula_clips.rs`.
- **Nitor** — the demo loads «Gentle shine» from the factory list as a user does (the header names
  it, marked changed), the demo's bass held through the beat (Sub now −18 dBFS), Mix and Output
  back at the board's r 26 inside their plate. The board's Sub now −9.6 and heard +0.2 cannot be
  reached with its own ring values; the face shows the real readings.
- **Speculum** — the shots play a 32-second demo song in sections (drums, bass line, pad, a
  room, width), and a second shot puts Speculum on the master of the demo song «heart»
  (`shoot_skins --master`); the average is drawn over 1/6 octave and the held peak over 1/12
  (Hann windows in log frequency, power per band referred to the 1 kHz band — IEC 61260-1's
  convention, named in the hover help), the spectrogram rows smoothed the same way.

**What is left in this batch** (the owner's eye decides the rest): Delay's Night scale numbers a
little less pink than the board's and «1/4» not singled out; Anulus's real IN trace busier than
the drawn one; Aula's halls start with their highs a few dB above the lows for the first second
(true of these responses); Speculum's low mids ripple a few dB on a single track at 1/6 octave;
Discrimen's and Phasis's speck as the kit's faint `TolexFine` (no speck tile yet — an extra
atlas tile once made the gallery repack every frame).
