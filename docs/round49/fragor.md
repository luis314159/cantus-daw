# Round 49, the Fragor builder: the head (Cabezal)

Branch `r49/fragor`. Boards: `docs/round49/design/fragor-A-calm`, `-A-paper`, `-A-calm-nickel`,
`-A-calm-ends`, `-A-paper-ends` (ADR 0190).

## What was built

- **The head** is Fragor's window by default. An amplifier head (tolex, piping, leather
  handle, chromed corners) holds the sound window (the one-cycle scope and the twelve valves of
  harmonics, in glass with a brass border) over a **brass panel by default, nickel as a choice**,
  with every global control: the In and Out LED meters, Gate, Input, the oversampling slide, the
  channels toggle, Mix, Output, and the Fragor nameplate with its jewel. The knobs are
  bakelite pointer ("chicken head") knobs. Under the head the pedals stand on a rug, each with
  its tape (its place in the chain, what it is, the slot parameter's own control), the track's
  In and Out jacks at its two ends. The pedals are exactly today's (`pedal_draw`).
  The head is **oxblood in every room**; the owner's Cream and Steel colourways keep working on
  the new composition (Cream: its own tolex; Steel: a steel head whose panel is nickel, so the
  panel rows are greyed there).
- **The ends** (option, off by default; menu row `face.fragor.ends`, view `fragor.ends`): the In
  unit (Gate, Input, input meter as a needle VU) and the Out unit (Mix, Output, output meter)
  stand beside the pedals; the panel keeps the slide, the nameplate and the toggle between
  two wings of woven cloth. Every control is in one place only. Built last, as asked: the
  owner may still change this board.
- **The ⋯ menu**: band `face.band` with two radios, *Amp head* and *Classic* (like Vetus); on
  the head a *Panel* band (Brass, Nickel) and the ends switch; then the colourways. Choosing
  Classic shows `views::fx::unit_view::face::classic("fragor")`, today's board, unmoved
  (`classic_body` is the old code). With *Units wear their own faces* off, the Classic board
  shows and the face rows are not offered.
- Every control keeps its parameter, menu (Modulate, MIDI learn, automate), keyboard focus,
  AccessKit name, hover help and double-click reset: the knobs are `controls::Cell`s with a
  drawing hook, the slide and toggle use `stepped_offer`.

## Files

New: `src/kit/skin/fragor_head.rs` (palettes: panels, glass, heads per colourway, the rugs),
`src/views/fx/fragor_amp.rs` (map, type, case, hardware), `fragor_panel.rs` (the panel and
its knobs), `fragor_glass.rs` (the window), `fragor_rug.rs`, `fragor_ends.rs`,
`fragor_choice.rs` (the choice and the menu), `tests/fragor_face.rs`.
Edited in my own files: `fragor.rs` (the stage: the board and the rug share `board_ui`),
`fragor_view.rs` (`shown`), `pedal_draw.rs` (`empty_slot_in`), the two locale files.

**Outside my files, small and additive:**
- `views/fx/controls.rs`: `Cell::face(Face{size, value, paint})`, a hook so a cell paints
  with another drawing and size (the head's knob); with none, nothing changes.
- `kit/skin.rs`: `pub mod fragor_head` and `textures` made `pub(crate)` (the head's tolex).

## Pictures

`docs/round49/fragor/shots/`: `fragor-slate-100|200.png`, `fragor-paper-100|200.png` (the
`shoot_skins` shots, the window as the board is, with the shell's 8-point margin) and `es/`
(Spanish). `cmp-calm.png` and `cmp-paper.png` are the board beside the shot
(`tools/shots/beside.py`; refreshed in the integrated tree: the pedals fill the rug as the
board's do, 192 x 324 against 194 x 325). The percentage `beside.py` prints counts the margin
shift and is not meaningful for this face. The display checker's 48 shots are not kept (regenerate: `shoot_polish <dir> --map
--views=fragor.ends=on,fragor.panel=nickel --tag=x [--paper|--theme=theme.slate_lapis_night] dev-fragor`,
then `tools/shots/check_displays.py <dir>`).

## Review pass (integrated tree)

1. **Picker thumbnails**: `picker_thumbs::look_key` now hashes `unit_view::digest()`, a
   content digest (order-free FNV) of every unit's chosen view, instead of Tympanum's alone;
   test `the_look_key_follows_every_units_view` (Fragor head/Classic/nickel/ends, Vetus,
   Tympanum; any order).
2. **Spanish**: the ends are headed *Entra* / *Sale* (new keys `face.fragor.end.in|out`, as
   the meters say); the knobs stay *Entrada* / *Salida*; the Classic board's jacks keep theirs.
3. `the_head_paints_in_every_state` really switches language, and for English/Spanish x three
   colourways x ends on/off x 100/200 % asserts that the face's words are painted, that every
   text above the footer and the three pedals lie inside the window, and that pedals do not
   overlap.
4. **Static bodies tessellated once**: `Brush::mark/retain/replay` (kit/brush.rs, additive)
   and `fragor_retain.rs`: the case, the brushed plates, the wings, the ends' coverings and
   the rug are built once per key (scale, origin, palette, ppp, atlas) and copied after. The
   12 valves are not retained: their fill follows the signal.
5. Tape words shrink in whole points (`floor`).
6. The ⋯ menu's rows are cached in `State` and rebuilt only when what they show changes.
7. **Display checker** (ADR 0175, `shoot_polish --map --views=...`, a new option) on the head
   brass/nickel, with/without ends, Calm/Night/Paper, en/es, 100/125/200 %: 48 shots, contrast 0,
   cut 0, collision 0. It found INPUT/OUTPUT touched by the default notch at 125 % (notch
   shortened, names 1 point higher) and the *Fragor* wordmark crossed by its own swash (the
   board's design; exempted in `tools/shots/display_exempt.tsv`, 32 lines).
   `tests/fragor_face_budget.rs`: an idle head (telemetry of silence; with and without ends, at
   100 and 200 %) asks for no repaint, and allocates 93 a frame warm against Classic's 152.

## After the review: the owner's words (2026-12-14)

- **The rug's pile** is half as strong (0.10 → 0.05), and so is **the covering's grain** on the
  head and the ends (0.55 → 0.275): between the board's plain cloth and leather and the first
  build's.
- **The pedals' letters** are the board's size and weight and grow with the case
  (`Enclosure::print`, `fragor_rug::PRINT`): before, a pedal over 100 % kept the kit's size.
  The knobs' words stand centred on their knobs; where one would not fit (Spanish
  «Polarización») all of that pedal's step down together, and the test refuses a cut word.
  Tabula's board and Classic keep their letters.

## Where it differs from the board, and why

- The rug and the covering keep some grain, where the board's are plain (above). In Paper the
  ground round the head is the colourway's tan, the board's a paler cream.
- Pedals stand at the board's size by default. The three sizes of the pedal menu (Compact,
  Standard, Large) grow from it as far as the rug has room (they are room-limited at 100 %).
- Windows other than the designed size (75-200 %, resized): the head is the board scaled; the
  rug takes the height left, the pedals shrink to fit (not under 55 %) and then scroll
  sideways with a scrollbar under the rug. Long names (Spanish) shrink their tape's words
  instead of cutting them.
- Another colourway's head colours are the palette's own (`fragor_head`); the shell keeps
  the colourway's sheet in both faces (the head has no sheet of its own).
- Knobs show no value arc from the default, only a default notch, as drawn on the board.
- An exported plug-in window keeps its choices for the session (no settings there).

## Tests

- `tests/fragor_face.rs` (through `CantusApp::assemble`): the head is the default with
  nothing in settings; every control (gate, input, mix, output, oversampling, channels,
  the three slot tags) is found on the head, with the ends and on Classic; each is worked with
  the pointer at the board's places; Nickel, the ends and Classic chosen from the ⋯ menu are
  kept in the settings and read again by a restart; the head paints in every colourway, with
  and without the ends, with an empty board and with the faces off.
- Unit tests in `fragor_head.rs`: every word's ink reads 4.5:1 on its ground in every
  palette, each colourway has its head.
- Run with the related suites (see the report for results).

## Not verified

- Real contrast of the new head's text/shapes under `skin::contrast_failures` is covered only
  by the palette test; no full theme sweep of the head beyond `skins*` tests.
- Spanish at 200 % and the 75 % picture were looked at, not measured.
- Nothing on a real screen or a real driver; shots are the CPU renderer's.
