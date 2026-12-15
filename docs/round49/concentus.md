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

In `docs/round49/concentus/`: `concentus-slate-100/200.png`, `-paper-`, `-night-`; in Spanish
`es/`; and the board beside the build, left board, right build, at 1:1:
`beside-slate.png`, `beside-paper.png`. They are the same composition and proportions, in
colours of the same families; they are **not** pixel-equal, and the honest list is below.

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

- Where the build differs from the board in the side-by-sides: the body sits ~8 px lower (the
  window's own header is taller than the board's 28 px); the preset bar, the Free/Sync switch and
  the wave keys are the kit's (tan in Paper, a flat pill in Night), not the board's; the foot knobs
  are the kit's Arc knob (a flat disc and a thin track, the value arc in the accent from the start
  of the travel, as the board's arcs run), not the board's grey-capped ones; the greyed values of a
  model-fixed card are a neutral grey of the dim ink's lightness held at 4.5:1 on the panel, which
  in Night is close to the live values' brightness (the knob's faded track says "greyed"); Mix reads
  "50%" (the kit's formatter) where the board shows "62 %"; the board's history sparkline is
  sample data, the build's is the unit's own (flat until audio plays).
- The history box and the correlation arc's track are white-ish in Paper (as the board), the
  well token in Night and Slate.

## Review fixes (integrated review, 2026-12-14)

1. Fixed cards: a neutral grey, 4.5:1 on the panel in every theme (no accent tint).
2. The foot knobs carry the value arc; Paper's wells are white.
3. The wheel's sheets have keys of their own (`fx.chorus.wheel`, `fx.chorus.wheel.paper`): the
   header's name width follows a face switch. Nothing else keyed on `fx.chorus`.
4. `sheets_digest`'s cache key holds the theme's dark/light.
5. The typed Mix field sits over the number.
6. Words are made at the window's scale rounded to eighths (`Map::tk`); geometry stays continuous.
7. The dial's static body (bezel, glass, marks, every voice's line and beads) is recorded once
   (`Brush::record`, new and additive in `kit/brush.rs`) and painted again from the kept geometry
   (`Brush::replay`) while the settings, the scale, the colours and the atlas are unchanged; Mix
   does not rebuild it. Only the hand and the heads are painted each frame. (Not a raster layer:
   a 900 px layer would thrash the 1024² atlas.)
8. The e2e test now clicks all eight model keys (0 included, from a non-zero mode).
9. `tests/concentus_face_budget.rs`: an idle wheel at 100 and 200 % asks for no repaint, and its
   frame allocates fewer times than the plain editor's (61 against 79, constant over frames).
   The display checker (ADR 0175, `shoot_polish --map`, `check_displays.py`) on `dev-concentus`
   at 100/125/200 %, the default night and paper, English and Spanish: 12 shots, 0 contrast, 0
   crossed, 0 cut, 0 collision.

## Changes outside the builder's files (small, additive)

- `views/fx/controls.rs`: the one `Face` hook (unified at the integration).
- `kit/brush.rs`, `kit/mod.rs`: `Brush::record` / `replay` and `Baked` (new, additive).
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
