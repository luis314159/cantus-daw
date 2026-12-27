# Round 51, faces batch 8 — Fragor «Cabezal», polished: the build

**Branch:** `r51/f8-fragor` (worktree `C:\projects\daw-r51\f8-fragor`). Written without cargo; the
batch-6 build compiles, tests and shoots it.

**The measure:** `docs/round51/faces8/fragor-A*.png`, `tools/design/r51faces8/fragor.py`, the
«Fragor» section of `docs/round51/faces8.md`.

Only the head changed. The pedalboard (rug, cables, pedals, tapes), the brass default, the oxblood
head, the In/Out ends off by default and the rug and covering at half strength are as built in
round 49.

## What was built, note by note

| The board's note | Where | What the code does |
|---|---|---|
| The strip is 104 px tall, the glass gives 22 px, the case grows 10 px into the rug's empty top edge (`fragor_amp.rs` map) | `fragor_amp.rs` | New constants: `CASE_BOTTOM` 350 (was 340), `PANEL_TOP` 236, `PANEL_H` 104 (was 258 … 332), `GLASS_BOTTOM` 228 (was 252). The case, the piping and the lower chromed corners follow `CASE_BOTTOM`. `fragor_choice.rs` starts the board under the head at `CASE_BOTTOM` (was 344). The rug stays at 356. |
| The glass gives its 22 px | `fragor_glass.rs` | The pane runs 66 … 228. The cycle's plot is 100 … 204 (was 94 … 222). The valves stand 96 … 204: wall top 113, dome top 96, base 204, socket 201 … 210, column foot 198. The dB scale's 0/−72 are at 112/196 (were 108/217). The numbers and the cycle's legend sit on one line under both halves (218/221). The pane's divider, glint and glow follow. |
| The four pointer knobs (`fragor_panel.rs` `head_knob`) at 1.35× on a new round bakelite collar, 39 px visible; name at +14, knob at +56, value at +98; the notch 7 px clear of the name | `fragor_panel.rs` | `Chicken` gains `px`, `scale` and `collar`. `PANEL_KNOB`: the panel's whole height, name centre +9.5 (its baseline +14), knob +56, value centre +93.5 (its baseline +98), 12.5 pt, scale 1.35, collar on. `head_knob` draws everything at `scale`. Its dots grow 0.85× and its strokes 0.9× of that, as the board's. The notch is 24 … 25.5 (it ends at 257.6, 7.6 pt under the name's baseline 250). The collar is a 14.5 × scale disc (39 pt) with its shadow, a black rim, an inner ring and the pivot's hub. `END_KNOB` (the ends' units on the rug) keeps scale 1, no collar, the round-49 drawing to the pixel. Gate 232, Input 304 (was 302), Mix 812, Output 888. |
| Scales at 11–11.5 px | panel, glass, ends | The meters' −60/−30/0 are 11.5 (mono at 500). The harmonics' dB scale is 11. The ends' needle scale is 11 (was 10). Names and values are 12.5. |
| The strip's lower brass a step lighter, the units' ink darker: units and scales 4.56:1, values 5.81:1; theme or skin palette entries, no literal colours | `kit/skin/fragor_head.rs` | `Panel` gains `value` and `dim`. Brass's lower end is hsl(41.9, 0.403, 0.533), the board's #b89b58 (it was hsl 41.0 0.398 0.518). Values: hsl(32.3, 0.394, 0.129), the board's #2e2214, 5.81:1. Units and scales: hsl(36.6, 0.441, 0.182), #43331a, 4.56:1. Names keep `ink`, 6.8:1 on the lower end and 9.9:1 on the top. Nickel gets the same three steps in its blue-grey (value 5.85:1, units 4.71:1). `panel_style` gives the kit's cell `text` = value and `text_dim` = units. The knobs' and meters' units are set through `kit::text::with_unit_ink`. New collar colours: `COLLAR_TOP`, `COLLAR_RING`, `HUB`, `HUB_EDGE`; the collar's foot is `KNOB_BOTTOM`. The skin test checks every step on both ends of both metals and that the steps stay in order. |
| The glass legend «shapes the sound» (es «dan forma al sonido»): the cap and dot mark the strongest three harmonics and any within 6 dB of the strongest, the code's rule | `fragor_glass.rs` | The legend runs right to left from x 1072, over the scale. First the new words with a cap-and-dot mark drawn like a valve's (2 pt cap, 2.4 pt dot, in `light`), then Even and Odd as before. The rule itself is unchanged (`dominant`). |
| The cycle's zero line | `fragor_glass.rs` | The middle line is drawn a step stronger than the graticule (grid mixed 23 % toward the label ink, the board's #3d3022 → #5a4630), and named «0» at its left, 11 pt. |
| The wordmark ends 12 px before its separator | `fragor_panel.rs` `nameplate` | The jewel is at 368 (was 364), on the panel's middle row (290). The wordmark is right-anchored at jewel + 96 = 464, 12 pt before the rule at 476. Its size fits it to the place the board gives it (jewel + 18 … + 96), clamped 27 … 30 pt, so it never shrinks below the board's 27. The swash under it grows with it. |
| The nickel panel and the ends inherit the same strip | panel, ends | The nickel panel is the same metal at 236/104. With the ends on, the narrower panel (240 … 900) and its two cloth wings also take 236/104: screws 10 pt in, the weave rows by the same rule. The slide, toggle and nameplate keep their x. |

The strip's other parts, by the board's coordinates:
- **Meters:** 18 pt in from both ends of the panel (54 … 176 and 962 … 1086; the Out meter was 960 … 1078). The word and the reading on one line (261.5). The reading is 12.5 mono at 600 in the value ink, its «dBFS» a size down in the units' ink. The well is 22 pt. Twenty 12-pt LEDs. The scale is on 318.
- **Slide:** the name on the knobs' names' line. A 22-pt track, a 34-pt handle. The rates at 12.5: the chosen one mono at 600 in the names' ink and underlined, the others mono at 500 in the units' ink.
- **Toggle:** a 13-pt chrome boss on 291 with the longer lever of the board. Stereo/Mono at ∓26 on 290.5, 12.5: the chosen side in the names' ink, the other in the units'.
- **Rules:** 192, 344 (was 342), 476, 764, 936, 14 pt short of the panel's edges.

## The earlier batches' lessons, as applied

- **Signs (3):**
  - The head's In and Output values are now «+0.0 dB» / «−3.5 dB» (`db_unit`, through `modfx::db_pill`). The default readout wrote a hyphen.
  - The gate's value uses a true minus, Classic included.
  - The meters' readings and scales, the cycle's level, the harmonics' dB scale and the ends' needle meters and readings all use U+2212.
- **Units (8):** the head's Mix value is «100 %» (`pct_unit`), so the kit sets the unit 3.5 pt after its number, a size down, in the units' ink. Classic keeps «100%».
- **Text (7):** nothing on the head is under 11 px, a value's unit included. A unit is set at Label 11 × px / Value 12, so every value carrying a unit is at least 12 pt: the cycle's level («−12 dBFS») and the ends' values and readings were raised from 11 to 12.
- **Bypass (6):** unchanged. The meters fall to «–» and the peak dot goes when the telemetry stops. The cycle and the harmonics are a computed picture of the circuit, not a reading.
- **The kit (8):** values in mono at 600 (`Type::Value`, the kit's `mono_semibold`), scales and unchosen steps in mono at 500 (`Type::Scale`, `mono_strong`). No literal colours, no stock widgets, no `FontId::new`.

## Strings added

| Key | en | es |
|---|---|---|
| `face.fragor.shapes` | shapes the sound | dan forma al sonido |

Both are in `locales/areas/face_fragor.{en,es}.txt`.

## What I could not verify without a build

- **Compilation and clippy.** I read every API I call (`Brush::circle/circle_stroke/radial`, `kit::text::{measure_face, with_unit_ink}`, `Face`, `Weight`, `Cell::format`, `modfx::db_pill`). rustfmt passes with the repository's config.
- **The vertical placement of words by `CENTER_CENTER`.** I assumed the galley's centre is near the cap's centre, as round 49's places imply (today's name at centre 266 reads with its baseline near 270). Each row's centre is the board's baseline minus 0.375 em. A shot should confirm the names' baseline at 250 and the values' at 334 (6 pt above the panel's foot, as on the board).
- **The wordmark's fitted size.** It depends on Plex Condensed SemiBold's width at 27 pt (about 72 pt expected, so about 29 pt after fitting). If the board's look is wanted at exactly 27 pt, set `MARK_PX.1` to 27: the word then stays right-anchored at 464.
- **The collar's look.** It is a vertical gradient (`Fill::V`), not the board's off-centre radial. A radial would be clipped to a square by `Brush::radial`.
- **At 125 %:** the notch-to-name clearance (7.6 pt at 100 %) scales with the window.
- **`check_titles.py` and the display checker:** not run (they need shots).
- **The ends' units on the rug:** they now draw values in the value ink and units in the units' ink, at 12 pt. I checked this only by reading.

## The end-to-end cases (`crates/cantus-ui/tests/fragor_face.rs`)

- `the_head_keeps_every_control_and_the_face_is_the_users` (on `CantusApp::assemble`):
  - the knob drags move to the new centres (y 292; Input at x 304);
  - the slide is clicked on its track (y 290), the toggle on its words' line (y 291).
- `the_head_paints_in_every_state`: the glass's new legend is among the words required in both languages: «shapes the sound» and «dan forma al sonido».
- New: `the_polished_head_reads`. Run in en and es, brass and nickel, with and without the ends, at 100 % and 200 %. For every word on the head (under the header, above the case's foot at 350):
  - set at 11 pt or more, units included;
  - no hyphen before a digit;
  - no word's rectangle over another's;
  - and the legend is painted.

## Reading pass (before the first build)

Fixed in `f50177e97`:
- **Bypass:** the head reads silence.
  - Both meters show «—» and their LEDs go dark.
  - The cycle loses its peak dot and is drawn at the rest level.
  - The tubes and the pedals' lamps go to rest.
  - Done with `host.bypassed()`, in `fragor_choice.rs` `head_body`.
- **One frame of data:** the cycle's «dBFS» label now names the level its curves were computed at. Before, a newer level could still be computing (`fragor_view.rs` `shown`).
- **Modulation rings:** on the panel the first ring sits 3.5 pt past the dots, at 33.9 pt (it was 35.1). Its foot clears the value's box by 4.4 pt and its top sits 7.6 pt under the name. The ends' knobs are unchanged.
- **Double-click on the slide and toggle:** it now sets their default (it toggled twice before).
- **e2e:** new `the_bypassed_head_reads_nothing`.

Left as the board has them, for the owner's eye:
- **Glass margins:** the right one is 10 pt (the dB scale ends at 1090) and the cycle's «0» is 7 pt in.
- **The panel's bottom row:** it has three baselines, 322 for the scales, 328 for the rates and 334 for the values.
- **Meters and tubes:** after a note they fall or settle to rest; they do not hold.
- **Two neighbouring rings:** when both Gate and Input are modulated, their rings come 2.2 pt apart.

## The coordinator's rulings (after the reading pass)

Code in `eb3dffd19` and `bc390c42c`. Still no cargo here: the two new e2e cases have not
run yet.

1. **A double-click is one undo step.** It now folds the way batch 7's Arcus pads do (`fragor_panel.rs` `stepped`).
   - A click is a step of its own, left open under its key. A new click first closes any step an earlier click left open.
   - The double-click's reset joins that step and closes it. So one undo returns the value from before the first click.
   - An arrow key's step stands alone.
   - e2e: `a_double_click_on_the_slide_and_the_toggle_is_one_step`, on `assemble`.
     - It uses its own 60 fps clock. `shoot_events` moves a quarter second per frame, so it can never make a double-click.
     - Before each double-click it waits 1 s, so egui does not count a triple.
     - Slide: 8x by a click, then a double-click on 2x. Result: 4x, one step, and undo gives 8x.
     - Toggle: Mono by a click, then a double-click on its boss. Result: Stereo, one step, and undo gives Mono.
2. **One baseline at the panel's foot, 334** (`BASE` 98 under the panel's top).
   - Scales, slide rates and knob values all sit on it. `on_base(px)` places each size's centre so its baseline lands there.
   - The chosen rate's underline is at 336.5.
   - The meters' scales move down from 322 to 334, which leaves 24 pt under the LEDs. A picture should confirm this gap reads well.
3. **Glass margins of 16 pt, with the type kept.**
   - The cycle's «0» starts at 56.4, 16.4 pt in from the pane's inner edge (40). The plot starts at 67 and its title at 56.
   - The dB scale ends at 1084, 16 pt from 1100. The valves' grid ends at 1058, which is 6 pt before «−72» and 3 pt past the last valve's wall (1055).
4. **Accepted limit: Gate's and Input's rings come 2.2 pt apart when both are modulated.** Each knob's rings keep their spacing, so the outer rings of the two neighbours nearly meet. It is legible at 100 %, and moving the knobs apart would break the board's rhythm.
5. **At rest, nothing repaints.** Every frame request on the head was read and made to stop once it settles:
   - **Meters.** They fall 1.5 dB a frame and ask for a frame only while one is still above its reading. From −9 to −90 that takes 54 frames. Before, they asked for none and fell only when something else drew a frame.
   - **Valves.** `warm` eases toward its target, then snaps onto it within 1e-3 and asks for nothing.
   - **Pedals' lamps.** They were eased for ever: every frame moved them a little, and that move was what asked for the next frame. They now snap within 1e-3.
   - **Cables.** They ask only while the signal flows (level > 0.01).
   - **Glass.** It asks while its picture is being made, and now also while one is still owed.
     - Before: a level that changed within the quarter second between pictures asked for nothing, so the glass could rest on the note's picture.
     - Now: it asks until that picture is made, then stops.
   - **An editor whose telemetry the engine does not fill** (ADR 0161: all zeros). This read 0 dBFS, kept the cables flowing and the meters up for ever.
     - `fresh()` now reads a report with no block counted as silence.
     - The bypass uses the same `silence()`.
   - How it is known:
     - every `request_repaint` in `fragor*.rs` was read: there are five, all listed above;
     - plus the e2e case `the_head_rests_completely_after_a_note`. A note must move the head; after its silence, the frames run until ten in a row ask for none (counted in frames, never milliseconds, because the picture is made on a thread). Then thirty more frames must ask for none.
     - The same case covers the zero-filled telemetry.
   - Not known: whether the real engine keeps sending fresh blocks after the transport stops, or holds the last ones. If it holds them, the meters would hold too. Only the app can show this, and it is shared by every face that reads `BLOCKS`.

## After the merged run (`e16543915`)

- **The clock.** The test's 60 fps clock dropped each frame's output with its textures still pending, and epaint panicked in the double-click case. It now clears them.
- **`curves`.** The key is cloned on the path that runs without a worker thread (E0382), the same line as r51/faces `bd6783a1f`.
- **Display checker, Spanish at 200 %: «POLARIZACIÓN» sat 2 px over a mark.**
  - The mark was not a knob tick. It was the tip of a ray of the round pedal's burst, at 240°, behind the word's plate.
  - The upper rays now end 2 pt inside the art's top. By the shot's scale (u ≈ 1.3 px), the tip moves about 4 px lower, to roughly 6 px under the ink.
- **The coordinator's three faults in the 200 % Slate picture, each against the approved board:**
  1. **Square shading on the footswitches.** The board had it too, faintly at 100 %: its pedals are today's own render.
     - Cause: an off-centre radial whose radius (1.45 × the dome's) was clipped to the dome's square.
     - The dome is now a disc with a vertical shade. Its highlight is a glow whose radius ends 0.5 pt inside the disc.
     - The pilot jewel's lens had the same fault, with its square corners showing on the bezel. It is fixed the same way.
     - The LEDs' halos, the jewel's halo and the valves' glows are centred and end transparent within their clip, so they were left alone. Screws and jacks use no radial.
  2. **«In / Out» on the glass's edge.** The board did not have it.
     - The board's legend sits 3 pt over its pane (baseline 225, pane 228). The code insets the pane 4 pt (inner edge 224) but kept the board's baseline.
     - Now the legend and the valves' numbers share one baseline at 221, 3 pt over the inner edge. The numbers move up 1.1 pt and keep 3.3 pt under their sockets.
  3. **The green pedal's rays past its sides.** The board had it too: the horizontal rays lie along the horizon and run out of the case in fragor-A.png.
     - Each ray now ends at the art's sides, so the low ones stop where the horizon line does. The upward rays keep their length.
- `pedal_draw.rs` and `pedal_art.rs` are shared with Tabula's board, which shows the same pedals, so the fix reaches it too.
