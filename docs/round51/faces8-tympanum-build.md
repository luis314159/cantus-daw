# Round 51, faces batch 8 — Tympanum's polished *Proscenium* in code

**Branch:** `r51/f8-tympanum` (built without cargo: nothing here has been compiled, tested or
shot yet — the batch-6 build does that).

**The measure:** `docs/round51/faces8/tympanum-A.png` (and `-A-paper`, `-A-night`, `-A-es`),
its code `tools/design/r51faces8/tympanum.py`, and the Tympanum section of
`docs/round51/faces8.md`.

**Not touched:** the stage (the arch, curtain, moulding, footlights, the room chip, *Show
mics*, the kit picture and its scene), the drums and cymbals, the sound. No DSP, no
cantus-core or engine change, no parameter or default changed. The classic face (⋯ menu)
draws exactly as before: every change is behind `face::on()` or lives in the new face's own
files (`tympanum_console.rs` is the new face's alone).

## What was built, by the board's «for code» notes

| Note | Where | What |
|---|---|---|
| The console 10 px taller | `tympanum_face.rs` | `CONSOLE` 67 → 77, `LIP_ROW` 128 → 118: the row gives the 10, the picture keeps its rect (its unit test now says console top 582, picture bottom 464, row 118 tall). |
| Sound knobs at 43 | `tympanum_piece.rs`, `tympanum_face_parts.rs` | `face_parts::knob`: the stage's footlight knob (the kit's 44-pt ring, `KnobSize::Ml`, drawn at a style scaled to 43/44), its name over it (Regular 11.5, ink 1, baseline 10 under the cell's top), its centre 37 under it, its value in a well 24 under the centre (18 tall, `min(cell − 6, 58)` wide). Cells as wide as their words (at least 48), the room left shared — the board's `knob_cell` law. |
| Kit knobs at 41 | `tympanum_console.rs` | The same knob at 41; wells 17 tall at `top + 57`, `min(cell − 4, 56)` wide; cells `max(word + 10, 52)` plus a share of what is left. |
| Sliders: 4-px track, 14-px thumb | `face_parts::slider` | Track in `bar_track`, the value's brass fill from the parameter's default (at its default a slider shows no fill, as a knob's arc), thumb lit from above (the stage sheet's head white to chrome) with its ring in ink 1 (dark themes) or ink 3 (Paper), the accent under the hand. Used by Feel's Timing and Strength, the pedal's Openness and the piece's *From centre* and *Spread*. |
| Values in wells | `face_parts::value_well` | The theme's well with its edge; the number in the board's mono at 500 (`Words::mono_strong`'s lettering), its unit Regular 11 in ink 3, 3.5 pt after it, the pair centred on one baseline. |
| Real switches | `face_parts::switch`, `switch_row` | 30 × 16, bordered: on, brass with the thumb in the deck's ground; off, the raised ground, its edge and thumb in ink 3; the focus ring. The models 7 and 6 (kits column) and the console's two toggles. |
| The kit list on two lines | `tympanum_kits.rs` (`recorded_row_stage`) | Each recorded kit 50 tall: its name across the row (SemiBold from 12.5, a size down to 11 before it would be cut, then what follows its comma joins the second line); under it its licence and at its right the same button every row (*Get · size*, never shortened to the size), *On disk*, *Open the page*, or the download's bar, progress and cancel. |
| `tympanum.damp.short` = «Amortig.» | `locales/areas/face_tympanum.{en,es}.txt`, `tympanum_piece.rs` | The Sound cell names Damping with the short key on the new face (English «Damping»). |

What else the board changes, built the same way:

- **The row** (`tympanum_row.rs`): the discs on one line 44 under the row's top (the board's
  `ROW_CY` 537), not round 49's bow; names SemiBold 12.5 for every piece (were 11.5/12),
  their baseline 15 under the disc (17 for the chosen one, clear of its ring); keys Regular
  11 (were 10), 13 under the name. The row's fit measures the new sizes.
- **The piece's panel** (`tympanum_piece.rs`, new face only): *Hear* level with the name
  (y + 1); articulation rows 21 apart, their note name and number in the board's mono
  (`Words::mono`'s, 400) ending 30 and 0 from the right; the modelled/recorded note at 11 with
  its lines 14 apart; *Where it is struck* without its rule, the head 84 across (was 96),
  *From centre* and *Spread* each a name over a slider with its value in a well at its end
  (rows 36 apart, label baselines +14 / +50, slider centres +28 / +64), *Last hit* at +87
  (its value SemiBold 12 at the right); *Sound* with its rule running on from the heading;
  *Heard by* at 11.5 in ink 1, broken only between the mics' names, lines 15 apart; *Open the
  mixer ›* SemiBold 12.
- **The struck sliders are real sliders now** (they were drawings): `cards::bar_input` on
  `p{n}.pos` and `p{n}.spread`, one undo step a drag — a drawn slider that does not move would
  be a lie on the face.
- **The kits column** (`tympanum_kits.rs`, new face only): «Kits» at 19; a heading's note at
  11 (`face::NOTE`, all programme headings), and under its heading when the two do not fit side
  by side (Spanish «MODELADOS», «GRABADOS») — the rows move down 15; modelled kits' name
  baseline 16 and line 32 under the row's top (lit 14, unlit 13, SemiBold, never under 11; the
  line at 11), the brass bar 34 tall; the recorded heading 4 under the last modelled kit; the
  models' rows 25 apart with a rule over them (r.bottom − 84), the list ending 7 over them;
  the foot's baseline 11 over the console, *Kits on disk* 11.5, *Manage…* SemiBold 12 in ink 1
  (the accent under the hand).
- **The Generated · Hybrid row** (`tympanum_voice.rs`): its progress and on-disk lines at 11
  on the new face (were 10).
- **The stage's tag** (`tympanum_stage.rs`, the pill over the picture's floor — the board
  re-sets it, the picture stays): its words at 11 (were 10.5), the pill 25 tall, 24 wider than
  its words, its foot where it was.
- **The console** (`tympanum_console.rs`, rewritten): the groups laid one after another as
  wide as their words (the board's flow; round 49 used fixed shares 0.377/0.789), the Kit's
  knobs sharing what is left. Heads: name SemiBold 15 at baseline +32, note 11 at +49. Feel:
  Timing/Strength at baselines +25/+52, sliders 92 long, wells 46 × 18 at 8 after them;
  *Never the same hit twice* a switch with its words on two lines (split where the halves are
  closest in width). Pedal: Openness slider 96 with its fill from 0 (the hat's opening as
  today: drawn, not a control), its well, the four openings under it as keys with 4-pt corners
  (the board's buttons, were pills) from the group's text to the well's end, at 11.5 (11 when
  one word would not fit); *Foot chick when it closes* on two lines. The sliders shrink (to
  56) before the Kit's knobs would lack their room (the least window, Spanish).

## Where the code departs from the board, and why

- **The console's Kit knobs:** name baseline +12 and knob centre +38 (the board: +13 and
  +35). At the board's places the Tune and Ring default notches (straight up) sat on the
  names' baseline — under the ink. Moved, the notch stands 2.5 clear (0.2 em of 11.5 is 2.3,
  batch rule 8) and the knob's foot, where its track opens, is still 3 over its well.
- **Weights:** the board draws its labels at 500. The code keeps the weights today's face
  already sets for them (names Regular, the openings' keys Medium); the board's 600 (kit names,
  *Manage…*, *Open the mixer*, *Last hit*'s value) is SemiBold. The shots should confirm the
  labels read as the board's; if not, it is one `W::` per call.
- **Slider thumbs** take the stage sheet's head white and chrome (`HEAD_HI` → `CHROME_HI`)
  for the board's white-to-grey radial: no literal colours in views.

## Strings

| Key | English | Spanish | File |
|---|---|---|---|
| `tympanum.damp.short` | Damping | Amortig. | `locales/areas/face_tympanum.{en,es}.txt` |

No other string added; every other word on the face is an existing key.

## The e2e cases added (`tests/tympanum_face_e2e.rs`, unbuilt, written to compile)

- `the_polished_face_s_sliders_and_knobs_move_their_values_in_one_step` — on the boot path
  (`CantusApp::assemble`): the snare's *From centre* row (exposed as
  `tympanum::face::struck_slider_rect`) dragged from the bar's start to its end puts `p1.pos`
  past 0.9 and one undo takes it back to 0; the console (exposed as
  `tympanum::face::console_rect`) stands under the picture and names Timing, Strength, the
  openings, Tune, Ring and Level on the help line; *Ring* dragged up 40 turns `ring` past 1.1
  and one undo takes it back to 1.
- `damping_has_its_short_spanish_name_on_the_polished_face` — `tympanum.damp.short` is
  «Amortig.» in Spanish (equal to `make.damping`), «Damping» in English.
- The existing cases still hold the rest: every control of the classic face is named on the
  new one, the model 7 switch clicks on both (`model_7_switch_rect` is the same rect id).

## What I could not verify without a build

- That it compiles and passes clippy with `-D warnings` (reviewed by hand: types, borrows,
  imports; `rustfmt` run on every file).
- `cards::knob_input` is a pure extraction of `knob_at`'s gesture (same id, same drag, same
  double-click, same learn menu) — the classic cells call it now; their drawing is unchanged.
- The look, in the shots (`shoot_skins --drawn tympanum`, `--drawn --night`, Paper, Spanish,
  100/125/200 %): the wells' value and unit on one baseline (mono vs sans), the thumbs'
  colours on Paper, the off switches' contrast, the Sound cells in Spanish at the least window
  (Afinación / Amortig. / Bordonera / Nivel in 222 pt), the console at 1180 wide in Spanish
  (the sliders' shrink), *Heard by* on two lines, the heading notes under their headings in
  Spanish, `python tools/shots/check_titles.py` on the heads.
- `tympanum_words.rs` (no word cut at 100/150 %, Night and Paper, English and Spanish) and
  `tympanum_face_budget.rs` (allocations ≤ 1.25 × classic + 400): the new face allocates a
  few more strings a frame (the console's split words, *Heard by*'s lines, the Sound names).
- The drags in the new e2e case: egui's drag threshold and the panel's scroll at the test's
  1600 × 1000 window.
- Not on the board's state and so not changed: the baked pieces' chips (model 7 only,
  `tympanum_bake.rs`, 9–10 pt).

## Reading pass (before the first build)

Checked against `faces8-reading-pass.md`; fixed on this branch:

- Gestures: the struck sliders (*From centre*, *Spread*) and the console's sliders edit only
  once the pointer is past egui's 6-pt drag threshold (a press held still, which egui also
  calls a drag, is no edit), a whole drag one step, a double-click the default in one step;
  the knobs no longer send a zero-delta edit. New e2e case
  `the_struck_sliders_edit_only_when_moved_and_reset_on_double_click` (1 s idle before each
  click and double-click).
- Margins 16 on both sides: the piece panel, the kits column (head, sections, rows, foot,
  model switches, the install box) and the console (were 14/12 and 14/8).
- Value cells measured (Plex Mono 500): the Sound and Kit cells as wide as their name and
  their longest value («−96.0 dB», «+12.0 st», «−24.0 dB»), names and wells 6 apart
  (`face_parts::cell_widths`), name boxes no wider than their cells; Sound values at 11.5;
  the struck wells as wide as «−100 %»; the pedal's four keys 6 apart.
- A slider's thumb no longer passes its slider's room at either end (it reached 7 pt into
  the well beside it and the margin): `face_parts::travel`.
- Rest and silence: nothing on the console moves without a hit (the pedal's opening, the
  last hit and the spot change on a struck note only); no bypass on an instrument face.
- No modulation rings are drawn on this face (`KnobLook::new`); no knob is overridden by the
  model or a mode as far as the UI knows (the engine was not read).

## What the engine ignores (knob × state)

Read off `HEAD` (no build, no sound touched). States: a **modelled** kit at model 1 or 2
(every drum and cymbal plays Pulsus's measured model 5/6: `engine/inst/tympanum_cache.rs:61-73`,
`core/inst/tympanum_voicing.rs:70-130`); a modelled kit at **model 3** (engine model 7,
`engine/inst/tympanum_unit.rs:274-284`), where the studio kit's kick, snare and toms are
struck drums (tables 4–8, `dsp/pulsus_struck_kit.rs:52-54`) and its cymbals keep their tables
(plates off, `pulsus_struck_kit.rs:113`, `:595`), and the jazz kit (tables 16 on,
`tympanum_voicing.rs:56-62`) has no struck drum; a **recorded** kit (a pack:
`tympanum_unit.rs:374-421`). Unit paths: `engine` = `crates/cantus-engine/src`, `dsp` =
`crates/cantus-dsp/src`.

| Control (key) | Modelled, models 1–2 | Model 3: struck drum | Model 3: cymbal, jazz kit | Recorded | Where |
|---|---|---|---|---|---|
| Timing (`timing`) | heard | heard | heard | heard | `engine/inst/tympanum.rs:350-365` (before any kit), `tympanum_unit.rs:553` |
| Strength (`humanize`) | heard | heard | heard | heard | `engine/inst/tympanum.rs:354-356`, `tympanum_unit.rs:552` |
| Never the same hit twice (`vary`) | **ignored** | **ignored** | **ignored** | heard | read only in `configure_recorded`, `tympanum_unit.rs:387` → `dsp/tympanum_rec_play.rs:157` |
| Foot's chick (`hat.chick`) | heard | heard | heard | heard | `tympanum_unit.rs:269`, `:409`; `dsp/pulsus.rs:1058`, `tympanum_rec_play.rs:355` |
| Kit Tune (`tune`) | heard | heard | heard | heard | `tympanum_unit.rs:45,53` → `pulsus.rs:894` / `:696`; `tympanum_unit.rs:412` → `tympanum_rec_play.rs:177` |
| Kit Ring (`ring`) | heard | heard | heard | **ignored** | `tympanum_unit.rs:46,54-58` (modelled pads only) → `pulsus.rs:895` / `:697`; `configure_recorded` (`:374-421`) never reads it |
| Kit Level (`gain`) | heard | heard | heard | heard | `tympanum_unit.rs:211,241` (both modes' cells) |
| Piece Tune (`p{n}.tune`) | heard | heard | heard | heard | `tympanum_unit.rs:53`, `:412` |
| Damping (`p{n}.damp`) | heard | heard | heard | heard | `tympanum_unit.rs:79-81` (the decay the strike takes), `:415-420` → `tympanum_rec_play.rs:139` |
| Wires (`p{n}.wires`, snare) | jazz kit: heard; studio: **ignored** | **ignored** | jazz snare: heard | **ignored** | r51 `tympanum-knobs` (ADR 0200): `tympanum_unit.rs` gives a measured pad the knob itself → `pulsus.rs` strike → `pulsus_measured_tick.rs` `hit` (`pulsus_measured_wires.rs`), for the one table whose wires are measured (the jazz snare, 21); the studio snare was recorded with its wires on only (a transfer failed its bar, `tympanum-knobs/study.md`); the struck snare's wires are its physics', not the knob's; a recorded kit never reads it |
| Piece Level (`p{n}.level`) | heard | heard | heard | heard | `tympanum_unit.rs:241` |
| From centre (`p{n}.pos`) | heard (tilt) | **ignored** | heard | **ignored** | `tympanum_unit.rs:66` → `pulsus.rs:898` → `pulsus_measured_tick.rs:443-448`; the struck strike (`pulsus.rs:690-699`) carries ratio, decay and gain only and takes the hit first (`:882`); `configure_recorded` never reads it. A cowbell, tambourine or percussion piece (Pulsus's voices) hears it: `tympanum_unit.rs:59-62`, `pulsus_start.rs:402,501` |
| Spread (`p{n}.spread`) | drums: heard; cymbals: **ignored** | **ignored** | jazz drums: heard; cymbals: **ignored** | **ignored** | r51 `tympanum-knobs` (ADR 0200): `tympanum_unit.rs` scatter → `pulsus.rs` strike → `pulsus_measured.rs` `strike` (a drum's table: its tilt ± `SPREAD_REACH` × spread by the hit's seed); cymbals, hats, the foot, Pulsus's voices, struck drums and a recorded kit never hear it |

The face now says so: `tympanum_def.rs` `idle_key` (this table's states), shown after the
control's words on the help line by `tympanum_cards.rs` `tip_of` (knobs, sliders and the
switch, both faces), the reasons in `face_tympanum.{en,es}.txt` (`tympanum.idle.*`); e2e
`a_control_the_engine_does_not_hear_says_so_on_the_help_line`. The board has no at-rest
look for a control, so none was invented.

Seen on the way, and corrected after: `tympanum.room.look_tip` («the picture only») is
right. The face's floor, walls and rug write the room's *look* — the text keys
`look.floor`/`look.walls`/`look.rug` (`core/inst/room_look.rs:1-15`: «read by no engine»;
`ui/views/inst/room_card.rs:36-41`). The engine's `room_geom` (`tympanum_unit.rs:449-506`)
reads the numeric `floor`/`walls`/`rug` parameters (`core/inst/tympanum.rs:229-248`, set
keys), which nothing in the interface writes (`git grep '"walls"'` finds only the core's
table and the engine): they are heard only if a song or a tool sets them. The tip stays.

The out-of-use look (the owner's ruling after this table): a control `idle_key` names is
drawn in the kit's disabled state — `State::disabled`, as the Delay's Feel keys with the free
clock — on both faces: the knob without its value arc at the state's 45 %
(`kit/knob.rs:273`), the slider without its fill and its thumb at 45 %, the switch at 45 %;
its name and its value's number in ink 3 (the board's DIM, the notes' ink: `Pal::ink3` is the
desk's `quiet`, made 4.5:1 on its ground by `kit/desk_tokens.rs:1155,1292`); the value kept and the gesture live, the help line's reason
after its words.

## Round-5 fixes (the coordinator's list, 2026-12-27, by reading — unbuilt)

- **Previous preset on the face.** The header is the same on both faces
  (`views/inst/frame.rs`); its ‹ key is drawn 14 pt square, and the e2e sweep steps 18 pt
  across, so whether it was found hung on where the sweep's grid fell (the kits list's left
  differs per face). The ‹ and › keys' *targets* (`kit/shell.rs`, the header's parts loop) now
  reach 4 pt (‹) and 3 pt (›) into the free room beside them and 1.5 pt towards the well, still
  clear of the name, the well and the tools; drawn as before. The test is unchanged.
- **Tests isolated.** Each rig reads and writes its own settings folder (`settings_dir()`),
  the face is chosen inside each test (`Rig::polished()`, through `set_unit_view`), and the
  mutex is gone: a failed test can no longer leave «classic» in a settings file another reads
  at boot (the cause of `face::on()` false and «the slider is drawn» None). The face's choice
  is per thread (`unit_view`), each test runs on its own. Left shared: the scene backend's
  process-wide default — `the_name_reaches_both_pictures` sets PerPixel for two image calls;
  a rig booting meanwhile sets it back to Vector (its settings' default), which only makes
  that test's photographic check compare two vector pictures — they differ too.
- **Notches.** Kit knobs: name baseline 11.25, centre 38.75 (were 12, 38). Sound knobs:
  name 10.5, centre 39 (were 10, 37). Each default notch 1.5 pt further from its name.
- **Cuts at 200 %.** The kits list's rows are drawn only when whole within what *shows* of its
  area (the area ∩ the editor's clip), and its scroll reaches the last row there; the Show
  mics pill stands 8 in from the clip's right when the picture runs past it.
- **Titles.** A section's note under its heading (Spanish) 16 under the heading's baseline
  (was 15): «GRABADOS» 0.44 → ≈ 0.53 em. «SONIDO»: the Sound cells' names 0.5 lower,
  0.48 → ≈ 0.52 em.
- **Clippy.** `tympanum_cards.rs`: the collapsible `if`, as on r51/faces.
- **The gold foot** (the arch's lip, 12 pt past the frame each side, `tympanum_face.rs`
  `arch`): the approved board (`faces8/tympanum-A.png`) draws it so — kept.
- **Where it is struck.** The board had the fault too (the spot right of the centre beside
  «+0 %» and *Last hit* «—»): *From centre* counts from the piece's own spot, a third of the
  way out, so the spot at rest read as a hit. On the polished face the spot is now the last
  hit's only — none while *Last hit* is a dash. The classic face keeps its spot at the offset.
  New e2e `the_struck_spot_agrees_with_from_centre_and_the_last_hit` (via
  `face::struck_head`).
