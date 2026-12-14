# Round 49 — Concentus: "La rueda"

The approved board `design/concentus-A-calm` (with `-A-paper` and `-A-calm-free`) built as
Concentus's own face (ADR 0190). The face before stays, one click away: ⋯ → Face → Classic.

## What was built

- **The wheel** (`views/fx/concentus_wheel_dial.rs`): each voice's delay drawn round a large
  dial, two LFO cycles to one turn, with the fill to the 0 ms ring, the playhead and each
  voice's head while the unit reports telemetry. **Mix is the hub** (drag, typed value, menu,
  keyboard focus, reset as any knob). The correlation arc stands on the right.
- **Models** (`concentus_wheel_side.rs`): the eight step down the left flank, a radio each,
  with the model's words below. The mono column (correlation, mono sum, history) is at the
  right.
- **LFO, Voices and Output** panels at the foot. A model that fixes the LFO or the voices
  greys them and says so.
- **The face choice:** `⋯` → Face → The wheel / Classic, stored in `settings.json`'s
  `unit_views`. With "Units wear their own faces" off, the plain editor shows as before and
  the rows are not offered.
- **The sheet:** two new sheets for the wheel (dark and paper) in `kit/skin/modulation.rs`;
  Classic keeps the old one.

## Pictures

In `docs/round49/concentus/` (`concentus-slate-100/200.png`, `-paper-`, `-night-`) and, in Spanish,
`docs/round49/concentus/es/`. Compared with the board by eye: same composition, proportions and
colours. Where it differs: the correlation arc on the right sits a little under the bezel (the
dial scales by the body's height, the window chrome is a few px taller than the board's), and
Mix reads "50%" (the kit's formatter) where the board shows "62 %".

## What differs from the board, and why

- The board's light (300) condensed figures are Regular: Plex Condensed Light is not bundled.
- Cells are the kit's (label above, value below, as drawn in Slate). Themes without the
  recessed cell show the kit's pill layout.
- The bezel is vector gradient rings, not a cached picture: a 900 px layer does not fit the
  font atlas well.
- The composition scales to fit and stays centred in a window of another shape (maximised).
- Paper has its own warm sheet; a fourth voice has a hue of its own (not drawn on the board).
- With Mix at 0 the dial says so on a small plate low in the glass.
- Shape keys are 22 px high (24 on the board); the mono column's figures use a typographic
  minus, the cells keep the kit's hyphen.

## Changes outside the builder's files (small, additive)

- `views/fx/controls.rs`: `Cell::own_face(OwnFace)`, for a knob that paints itself (the hub).
- `views/fx/unit_view.rs`: `epoch()`, bumped when the face choices change.
- `kit/skin.rs`: the sheets digest includes that epoch (the picker's thumbnails follow the
  chosen face); `WheelMetal` / `WHEEL_METAL` re-exported.
- `tests/fx_concentus.rs`: one expected string is now two lines.

## Tests

- `tests/concentus_face_e2e.rs`, through `CantusApp::assemble` and real frames with pointer
  events: all eight model keys choose their model, one undo each; the probe inventory of the
  wheel (Mix, Sync, Shape, Rate, Voices, Delay, Depth, Width, Tone, Output and the eight model
  radios) equals Classic's; the hub drags Mix and undoes; the foot knobs drag and undo; Sync and
  Shape click; the ⋯ menu's Classic row is kept in `settings.json`, the next start wears it,
  "The wheel" restores it; with "Units wear their own faces" off no face rows are offered.
  Green.
- `fx_concentus`, `fx_lint`, `skins`, `skins_body` green; lib tests of `kit::skin` (the contrast
  floor of both new sheets in every theme preset, distinct hue and material among units) and
  `views::fx::concentus` green (41).
- `cargo clippy -p cantus-ui --all-targets -- -D warnings` clean; rustfmt per file.

## Not verified

- The frame budget in release (`mod_faces_budget`) was not run; the dial's static body is
  vector paint each frame, only the traces and heads change (240 points x voices).
- Linux/WSL check, real screen reader (AccessKit names are the same widgets as before), 75 %
  and the smallest window, the Free-voices and synced-rate states by eye beyond the unit tests.
- Merge: `controls.rs` (OwnFace), `unit_view.rs` (epoch) and `skin.rs` (digest, re-export) are
  shared files touched additively; fragor and tympanum may touch the same lines of `skin.rs`.
