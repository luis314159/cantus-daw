# Round 51, faces batch 8 — Concentus «La rueda», polished: the build

**Branch:** `r51/f8-concentus` (written without building; the integration build compiles,
tests and shoots it). **Measure:** `docs/round51/faces8/concentus-A{,-paper,-night}.png`,
`tools/design/r51faces8/concentus.py`, the «Concentus» section of `docs/round51/faces8.md`.

The wheel, the model flank and the correlation arc are untouched (`concentus_wheel_dial.rs`
and the keys in `concentus_wheel_side.rs` are as built in round 49).

## What was built, against the board

| Board (pass 3 and «What is left: for code») | Code |
|---|---|
| The foot on one rhythm: titles 513, names 531, discs 38 px (48.4 with the track) centred 567, values 605 | New `views/fx/concentus_wheel_foot.rs`: `TITLE_Y`, `NAME_Y`, `KNOB_Y`, `VALUE_Y`; disc r 19, track r 22.5 × 3.4; knob centres 262 · 412/500/588 · 740/826/912 (the board's); cells 86 × 94 from y 518 (the closest pair, Output's, stand 86 apart). The value is typed where it reads (`foot_value`, on the 605 baseline). |
| The kit's Arc knob, the value's arc from the default, the default's notch; Width at 100 % and Tone at 9 kHz show no arc | `knob()` draws `kit/knob.rs paint_track`'s rules at the board's size: track over the travel, notch at a default that is no end (25 → 30 pt out, 1.6 wide), arc from the default in the unit's accent (a step deeper while dragged), flat disc on its shadow with a 1.1-pt rim, pointer 0.30 → 0.80 r. Today's arc from the start of the travel is gone. Hover lightens the disc 5 %, as the hub does; modulation rings, the live dot and the focus ring are `board::marks`. |
| Delay on its log travel | Delay is logarithmic in `cantus-core` (1 … 30 ms); the knob draws the cell's own `KnobLook` position, so 3.5 ms of 1 … 30 sits where the board puts it, as Rate and Tone. |
| The greyed fixed knobs' track at 1.6:1 or more (the live one ≥ 2:1) | `Ink::of`: `track = ensure_contrast(knob_track, card, 2.0)`, `track_fixed = ensure_contrast(mix(track, card, 0.35), card, 1.6)`. A fixed knob keeps its disc, loses its arc, its pointer, name and value in the neutral grey held at 4.5:1 (as today), its notch at 60 %. |
| Names 12 / 500, values mono 12.5 / 500, units sans 11.5 / 500 | `Words::new(12).weight(Medium)` (giving way to the locale's `.short` in 62 pt: «Barrido» for «Profundidad», «Velocidad» whole); `Words::mono_strong()` 12.5; unit `weight(Medium)` 11.5, 3.5 pt after the number (the kit's gap), the pair centred. |
| «Fixed by the model» | 11.5 / 500 (was 10), 16 pt from the card's right edge, on the titles' 513. |
| The cards and the mono check edged in the wheel's steel: the bezel's gradient at 1.2 px | `steel_card()`: the card's ground, then `pal.bezel[0] → pal.bezel[3]` (the bezel's light and deep) top to bottom at 55 % (90 % on Paper), the card's ground again 1.2 pt inside it; a 1.5-pt soft shadow under. Cards at y 497, 116 high, corners 10; titles 16 pt in. |
| «MONO CHECK» on the baseline of «MODEL»; the glass under it | The head on 50 as today; the glass 774, 58, 214 × 406, corners 12. |
| Correlation and mono sum figures | 32-pt sans (the board's 400, not the condensed 34 of before) on 122 and 188; labels 11.5 / 500 on 86 and 152. |
| The 0 … −9 dB ruler with −3 and −6 | `ruler()`: a 6-pt well 790 → 972 on 204, filled to the loss (red at the thin threshold or beyond, green otherwise); marks at `SAFE_LOSS_DB` (dim) and `THIN_LOSS_DB` (red); labels «0», «−3», «−6», «−9 dB» in the 500 mono, 11 pt, on 227. |
| The ruler and the zones read the verdict's thresholds from `views/fx/concentus.rs` | New `SAFE_CORR`, `THIN_CORR`, `SAFE_LOSS_DB`, `THIN_LOSS_DB` and `verdict()` in `concentus.rs`; `mono_read` says the verdict through it; the ruler's marks and labels and the history's zones, dashed lines and zone words all read them. |
| The verdict | On 254, 13 / 600, its dot at 795. |
| The history taller, on the verdict's zones, the scale +1 / 0 / −1, the zones named inside themselves | `history()`: the well 790, 297 → 946, 434 (corners 6, the steel's deep hairline); green zone above +0.2, red below −0.2 (10 % / 12 % dark, 10 % Paper); a line a second; the thresholds dashed 3/3, the middle whole; the scale at 951 in the 500 mono; «safe above +0.2» and «thins below −0.2» 11 / 600 at 798, 15 pt under the top and 7 over the bottom, in inks held at 4.5:1 on their zone; the trace over them (green, red where it falls below −0.2); «6 s ago» and «now» on 450. |
| The model's words under the list, its name first | `models()`: «Classic II» 13 / 600 in the accent, «·» dim, the words 13 / 500, on 487, room to x 440. |
| Paper's keys as today's | The kit's `segmented_param` and `shape_keys`, unchanged; 118 wide (the board's: «Al tempo» needs 49 of 55), centred on the board's 541 and 579. |

### Beyond the board, from the batches' rules

- **Bypass (rule 6, ADR 0106).** `concentus::editor` reads no telemetry while the unit is
  bypassed (Vinculum's way): the engine keeps the last block's numbers and they held the
  figures and the verdict up and drew the history flat. `mono_read` now returns `None` when
  nothing is read: the wheel's two figures stand in («—» in the dim ink), the ruler and the
  correlation arc are empty, no verdict is said and the history holds. The classic cards read
  «nothing» as they always did (+1, 0 dB, safe). The trace's colour follows the verdict's
  −0.2 zone (it turned red at any negative value before).
- **Margins.** Every word and mark is 16 pt inside its card or glass.

### The reading pass (before the first build)

- **Margins:** the glass moved from 774 to 770 so it ends 16 pt from the window's edge
  (984, as the Output card); everything inside follows it (the history's well 786 → 942).
- **Words whole:** «Correlación, últimos seis segundos» needs 185.2 pt in the kit's sans
  at 500 (the kit sets 500 in its SemiBold) and the glass gives 182; the column's three
  labels are set in the regular (179.3). Measured with the bundled fonts (PIL): the foot's
  names at 12 (Velocidad 55.2 of 62; Profundidad 69.1 gives way to Barrido 41.4), the longest
  values (−24.0 dB 55.5, 19.9 kHz 54.0, Abierto 52.5 of the 78 a cell allows), the verdicts
  (Casi seguro en mono 124.5 of 150), the zone words (adelgaza bajo −0.2 96.2 of 140),
  «Fixed by the model» 101.4 of 158, the caption's longest Spanish line ending near 268 of 440.
- **No word on a grid line:** the history's second lines stop 6 pt under «safe above +0.2»
  and 13 pt over «thins below −0.2» (they crossed both).
- **Nothing moves in silence (ADR 0106):** the face reads the unit only while it sounds (IN
  or OUT peak over −150 dB, Flexus's rule); silent, it shows the last readings heard, held —
  the wheel's voices stop, the figures and the verdict stay, the history takes no point. The
  meter reads the block as it is. Bypassed, the held readings are let go.
- **Accepted limit:** one modulation ring clears the knobs' names by 4.9 pt; a second ring
  over a knob's top passes 1.9 pt under a name's descender («Delay», «Depth», «Output») —
  accepted, as on Arcus (the board's rhythm leaves no more room).

## Strings added (both locales, `locales/areas/face_concentus.{en,es}.txt`)

| Key | English | Spanish |
|---|---|---|
| `face.concentus.zone.safe` | safe above | seguro sobre |
| `face.concentus.zone.thin` | thins below | adelgaza bajo |
| `face.concentus.ago` | 6 s ago | hace 6 s |
| `face.concentus.now` | now | ahora |

Each zone word is followed by its threshold, written from the law («safe above +0.2»,
«adelgaza bajo −0.2»). Everything else is an existing key.

## Not verified without a build

- That it compiles and is clippy-clean under `-D warnings` (files are rustfmt-clean with the
  workspace's `max_width = 100`).
- The look at 100, 125 and 200 % in Slate, Paper and Night: the shoot and
  `python tools/shots/check_titles.py`. Points to look at: the top default notches (Output,
  Rate, Delay) against their names' descenders (3.2 pt by the numbers, 0.2 em = 2.4); the disc
  gradient and rim derived from the card (`shade` +0.06/−0.025 dark, +0.045/−0.07 light, rim
  half-way to the dim ink) against the board's DISC colours; the steel hairline's alpha.
- The kit's LFO keys stay 22 pt tall (the board drew 26 and 30): `segmented_param` and
  `shape_keys` have the kit's fixed row; only their width and centres follow the board.
- The heads keep the face's `Words::section` (11 pt condensed, 2.4 apart) as «MODEL» and
  «MONO CHECK» do; the board's own redraw set them in the 11.5 sans.
- The frame budget (`concentus_face_budget.rs`): the new words go through the kit's cached
  text path and the wheel's one reused buffer; no per-frame allocation is expected.

## End-to-end and unit cases added

- `tests/concentus_face_e2e.rs`, `the_polished_wheel_reads_on_one_rhythm_and_nothing_while_bypassed`
  (boot path: `CantusApp::assemble`, Concentus inserted and opened, the screenshots' feed):
  the caption under the list with «Classic II» first on its words' line; each of the seven
  names in its cell and centred, on one line; the values on one line, the board's rhythm
  apart (±2 px); the unit 3.5 pt after its number; «Fixed by the model» on two cards; the
  ruler's labels, the history's scale, zone words and ends inside the glass, safe above thins;
  a verdict while it plays; bypassed, no verdict and two stand-ins; undone, the verdict again.
  Each test keeps its settings in a folder of its own (`own()`; `CANTUS_DATA_DIR` set once
  for the shared caches), so the first one's face and `settings.json` reach no other test;
  no mutex.
- `views/fx/concentus.rs`, `the_verdict_turns_where_the_wheel_marks_it`: the verdict turns at
  each threshold, the marks stand inside the ruler and the history in order, the history
  holds six seconds.
- The existing end-to-end case drives the moved foot (its hits) unchanged.
- Reading pass: the layout case is now `the_polished_wheel_reads_on_one_rhythm` (the
  screenshots' feed, no bypass); new `the_mono_check_reads_what_the_engine_runs_and_holds_in_silence`
  plays a band's part through `EngineHandle::manual`, looped first in one Batch
  (SetLoopRegion 0..content_end, SetLoopEnabled), judged by the last bar's peak (96 000
  samples) against 1e-3: playing, the figure is the unit's correlation and the history grows;
  bypassed while it plays on, two stand-ins, no verdict, the history holds; back, it reads
  on; stopped and silent, the history and every word of the glass hold over 20 frames of
  running blocks.

## After the merged build (the coordinator's findings)

- The ruler's end is drawn as «−9» then «dB» the kit's `UNIT_GAP` (3.5 pt) after it, in the
  board's mono 500; as one string the kit split it and it read «−9dB». The e2e case finds
  both words and checks the gap. The foot now uses the kit's `UNIT_GAP` too.
- The hub reads «50 %»: the number at 30, its unit at 18, the kit's gap between (as Fragor's
  Mix); the board states «Mix 50 %».
- The foot's knobs are centred on 568, a point under the board's 567, so a default's notch
  (Output's) clears «Output»'s descender by the display checker's 0.19 em; names (531) and
  values (605) stay on the board's lines, the value 4 pt under the disc's shadow.
- The dial's dark glass had a hard, stepped rim against the steel (the radial gradient's
  mesh has no feather). Now a feathered disc in the glass's edge colour lies under it and the
  gradient ends a point inside, so the edge blends into the steel. The board had no edge of
  its own there: it embeds today's 200 % shot halved, so the step was in its source too,
  softened by the halving.
