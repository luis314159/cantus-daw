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

**How all eight reached 10:**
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

**What a 10 means here:** the board has nothing left that I know how to change. What stays in
each `still` list belongs to the build, not the drawing:
- Night's glow, drawn here as an SVG blur, must be reproduced with the kit's glow rings and
  diffed against the board.
- Aula's default window grows to 1100 px.
- Anulus's level meter needs the engine's in/out level.

The approved faces in the calibration table keep L 4 for the same small text. The same pass
would lift them, and it belongs to the round that builds them.

<!-- generated by doc2.py: start -->

### Summary

| Unit | Today | A final | C P K D L | Passes |
|---|---:|---:|---|---:|
| Aula | 5.2 | **10.0** | 5 5 5 5 5 | 6 |
| Anulus | 5.2 | **10.0** | 5 5 5 5 5 | 5 |
| Translatio | 5.2 | **10.0** | 5 5 5 5 5 | 5 |
| Phasis | 5.2 | **10.0** | 5 5 5 5 5 | 7 |
| Delay | 5.2 | **10.0** | 5 5 5 5 5 | 7 |
| Speculum | 5.2 | **10.0** | 5 5 5 5 5 | 4 |
| Discrimen | 5.2 | **10.0** | 5 5 5 5 5 | 7 |
| Nitor | 5.2 | **10.0** | 5 5 5 5 5 | 5 |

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

What is left:

- nothing I know how to change; the drop target (the whole glass, shown only while dragging) and Aula's default size growing to 1100 px are code-side notes, not faults of the board

### Anulus

- **Fault today:** Two LFO cycles again (the modulation family's silhouette) and a partials view without a scale; small knobs in three cards.
- **A (approved 20/12):** «Module»: a walnut modular case with rails — Carrier (hero ring Frequency with its note, the wave, stereo phase), LFO (Rate with a beating lamp, clock rocker, shapes, Swing), Output (Mix hero) — beside a lab scope: the mirror on a linear axis (f → c − f, c + f, exact), the swing as a band, and in × carrier = out.
- **B:** «Mirror»: the mirror on a log axis across the width over a keyboard (the carrier's key lit), arcs pairing the sidebands; a printed legend panel below.
- **Why A:** A silhouette no other unit has, and two exact pictures of what a ring modulator does; B is the house layout again.

| Pass | C P K D L | /10 | What changed |
|---:|---|---:|---|
| 1 | 4 4 4 4 4 | 8.0 | the approved A as first drawn |
| 2 | 5 4 5 5 4 | 9.2 | an IN/OUT level meter in a small dark window replaces the maker's plate; shape keys 42 x 30; the carrier's note centred under its readout; brushed module panels; Night of its own: darker walnut and panels, deeper shadows, phosphor bloom on the sidebands, the carrier and the three traces; legend says the input (G3) and the swing (±5 st) |
| 3 | 5 5 5 5 4 | 9.6 | brushing at half strength; the case's walnut cheeks widened (modules inset 24 px); 200 % crops reframed on module edges |
| 4 | 5 5 5 5 4 | 9.6 | the product reads down the rows as a formula: IN, × CARRIER, = OUT (Spanish fits) |
| 5 | 5 5 5 5 5 | 10.0 | every word, number and unit at 11 px or more (labels, key and rocker words, knob scales, well units, scope axis, ±196 chips, carrier chip, legend, product rows, caption, 10 ms, meter names and dB marks); module names stay 11.5 px; the level window grows to 44 px with 18 px rows and the Output module moves up 8 px to hold it; the product rows' label slot widens to 90 px so PORTADORA fits; legends spaced by the real font's widths (even gaps); Spanish measured with each string's own tracking — no misfit |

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

What is left:


### Delay

- **Fault today:** a column of readouts like a form beside the echoes; four small knobs in three cards; the note a drop-down
- **A (approved 20/12):** «Tape echo»: the echoes on the bar's beat grid, left over right, cooling coral→rust per repeat, time and feedback as handles, what is heard in chips; an engraved deck with the note dial (base) + feel keys, Feedback, Tone, ping-pong, Mix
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

What is left:

- nothing I know how to change; the closest is the vectorscope at r56, small beside the spectrum by intent (it is the least-read panel), and the B board's rack bench meter is untouched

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

What is left:

- Nothing more known to change in the design; in code, the kit's Night bloom is diffed against this board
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
- **ADR 0192** applies to every display: it stops at rest.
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
