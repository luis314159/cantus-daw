# Round 49 — Tympanum: the Proscenium face

Builder `tympanum`, branch `r49/tympanum`. The approved boards `docs/round49/design/tympanum-A-calm`,
`-A-paper` (Kit) and `-A-mixer` (Mixer), ADR 0190. The Matrix view is unchanged.

## What was built

The editor opens on the **Proscenium** face by default; **Classic** is the round-40 editor, kept as it
was and chosen from the ⋯ menu (`face.band`, radio rows `face.tympanum.new` / `face.classic`; the choice
is `settings.unit_views["tympanum"]`, `proscenium` or `classic`; Classic also takes the old skin sheet
back). Every control keeps its parameter, ids, hover help, menu (Modulate / MIDI learn / automate) and
double-click reset: the new face calls the classic code's own controls (`cards::knob_at`, `bar_input`,
`switch_input`, `openness`, `stop_input` were cut out of the card builders so the console and the cards
share them).

- **The stage** (`tympanum_face.rs`, `tympanum_stage.rs`): the picture is the kit between an arch and a
  lip, with curtain shading, moulding and footlights (static brass paths; no bitmaps). Room chip and
  *Show mics* are pills on the picture; the kit tag is one line at its foot (recorded kits and kits with
  no painted name lead the line with their name).
- **Painted name** (`scene/head_name.rs`, `scene/kit.rs`, `chorda_scene_px_kit.rs`): a modelled kit's
  name is flat geometry on the bass drum's head, in the 3-D picture itself: IBM Plex Sans SemiBold
  outlines (skrifa) trapezoidated into quads that follow the head's plane, so it is in the Drawn
  renderer, in the Photographic one, in every room, with the camera and in the mixer's small picture.
  Recorded kits and the Classic face: no name (`face::painted_name`).
- **The pieces row** (`tympanum_row.rs`): the pieces as discs at their true sizes (22" kick … 8" splash)
  in a row; a hover/click is the whole column. It fits 8, 6, 5, 4 per scale step and then scrolls, so a
  kit with other pieces or more of them still reads (ids unchanged: `("tile", idx)`).
- **The console** (`tympanum_console.rs`): Feel, Hi-hat pedal and Kit in one low band (no cards).
- **Right panel** (`tympanum_piece.rs`): the piece's name large, headings in tracked brass capitals
  over rules, the struck head drawn with the same disc painter, "Heard by" under it.
- **Kits list** (`tympanum_kits.rs`): no card; underlined tabs (the same ids, now with the help name
  *Kits*); the brass edge marks the chosen kit. Get / downloading / on disk / hybrid / baked pieces
  (model 7) / own kits are the classic rows, painted on the wall.
- **Mixer** (`tympanum_mics.rs`, `tympanum_face_mixer.rs`, `tympanum_strips.rs`, additive
  `Strip.head` in `inst_mixer*.rs`): the stage in small with the mics, the mic's card on the wall,
  "what it hears" as bars each over its piece's disc, and every channel headed by its piece's disc.
- **Skin** (`kit/skin/tympanum_stage.rs`): `inst.tympanum.stage`, brass on blue-black (Night) / the
  theme's light ground (Paper), the footlight knob (black dome, brass rim, brass arc). The face's own
  parts paint the theme's choice marks in the sheet's brass (`face::brassed`).

## Pictures (this folder)

`docs/round49/tympanum/`: `tympanum-slate-{100,200}.png`, `tympanum-paper-{100,200}.png` (Drawn);
`photo/…` (Photographic, Slate, Night, Paper); `m/` (kit and mixer, 1280 × 720); `es/` (Spanish);
`s/` (model 7: the baked pieces row); `r/` (the room card open); `j/` (Jazz Birch, Hybrid); `i/` (a
kit installing). Compared with the boards by eye and with `beside.py`.

## Differences from the boards, and why

- **Paper's ground** is the theme's (Slate Lapis light: a cool light blue), not the board's warm cream.
  A skin sheet carries one tint for both themes; the cream would turn the Night deck brown. Brass is
  dark bronze there, as on the board.
- **The kits list scrolls** where the board shows every kit at once (Muldjord, Crocell, *Install from
  a file…*): the rows are the classic ones and a list that does not fit scrolls, as before.
- **The piece panel is a few points tighter** than the board (rows 22, not 24) so it reads whole at the
  Kit view's least size (1180 × 640) with a long Spanish "Heard by".
- The board's tiny hi-hat / kick *live dots* (green) appear when the engine sounds a piece (the demo
  shots have no engine: none lit).

## Tests

- `tests/tympanum_face_e2e.rs` (new): through `CantusApp::assemble` — the editor opens on the new face;
  the model 7 switch is changed on it (one command, model 3), then every hover name the Classic editor
  says (Kit and Mixer views, struck drums on, the baked pieces row included) must be said by the new
  face, and a named inventory (the Feel / pedal / Kit / piece controls, the kits list, the bake row, the
  switches) is checked; the ⋯ menu's *Classic* and *Proscenium* are chosen by pointer and kept in
  `settings.json`. The second test holds the painted name: a modelled kit on its own face only.
- `scene/head_name.rs` unit tests (O has a hole, the name fits the head and is centred, reads left to
  right); `tympanum_face.rs`, `tympanum_row.rs`, `tympanum_face_mixer.rs` unit tests (layout never
  overlaps, the row fit, the mixer's band places).
- Existing suites that cover the editor, run green: `tympanum_views_e2e`, `tympanum_e2e`,
  `tympanum_bake_*`, `tympanum_kit_change_e2e`, `tympanum_pick_e2e`, `tympanum_hybrid_e2e`,
  `tympanum_install_e2e`, `tympanum_words`, `instruments_scale_e2e`, `instruments_narrow_e2e`,
  `inst_faces`, `skins*`, `scene_*`, the `cantus-ui` lib tests. Two existing tests were adapted:
  `instruments_scale_e2e` (a face with no cards is not required to paint three) and the Subject::Kit
  constructors in the scene tests (new field `name`).
- Clippy `-D warnings` on `cantus-ui --all-targets`.

## Not verified / open

- The display checker (ADR 0175: `shoot_polish --map dev-tympanum`, `check_displays.py`) was run on the
  Kit view at 100 %, Night and Paper, English and Spanish: 0 contrast, crossed, cut or collision
  findings (it first found Paper's brass at 4.3–4.47:1 on the wall; the light brass is now l 0.19).
  The mixer view and 125 % / 200 % were shot and looked at (the scale tests hold them) but not
  mapped. The per-preset contrast sweep (`skin::contrast_failures`) passes in the `skins*` tests.
- Frame budget: not measured with the budget harness; the static pieces (arch, moulding, footlights,
  name quads) are cached geometry and the row/console add no per-frame allocation by construction.
- Real hardware: nothing here needs a device.
- Files over ~900 lines: `tympanum_cards.rs` (1 015), `tympanum_strips.rs` (1 019) and
  `tympanum_stage.rs` (1 131) grew from 889 / 992 / 1 049; splitting them is a mechanical follow-up.
