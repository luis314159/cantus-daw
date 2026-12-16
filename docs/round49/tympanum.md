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

## Differences from the boards, and why (honest list)

Kit view
- **Paper's ground** is the theme's (Slate Lapis light: a cool light blue), not the board's warm
  cream. A skin sheet carries one tint for both themes; the cream would turn the Night deck brown.
  Brass is dark bronze there, as on the board.
- **The kits list scrolls** where the board shows every kit at once (Muldjord, Crocell,
  *Install from a file…*): the rows are the classic ones and a list that does not fit scrolls.
- **The piece panel is a few points tighter** than the board (rows 22, not 24) so it reads whole at
  the Kit view's least size with a long Spanish "Heard by".
- **Live dots** (green, on a sounding piece) show only when the engine sounds one; the demo shots
  have no engine.
- **The painted name** is the board's size class again (cap 0.09 of the head radius, at most 0.98
  of it wide, inside the printed ring at 0.71, a hair under the head's centre) in IBM Plex Sans
  Regular; the board's lettering is a little rounder and slightly larger on the 200 % picture.
  The first cut was 1.5x too big, SemiBold and crossed the ring (review finding 3).

Mixer view (review finding 2: the first delivery kept classic strips and did not say so)
Built to the board, every control keeping its path (`Strip.stage`, additive in `inst_mixer*.rs`):
brass group headings centred over bracket rules; a brass fader cap (in the place of the desk's
default: a design chosen in *Faders* reaches this mixer too); the level as `0.0 dB`; the
Out cell a one-line pill (`Own strip 2`, `Main`); the bleed a brass bar under `Bleed 100 %`; the
small picture fitted close on the kit (`scene::framed`, a per-thread frame override) with a pin on
every mic, the chosen one in brass. Still different from the board:
- the pill says `Main`, not `Main 1`: the number the board shows is not in the engine's Out cell
  for a strip on the main bus (`OutCell.number` is `None` there);
- the board's strips are 80 points wide with the ø / pan / delay rows labelled differently (`Bleed`
  word over each strip, pan value "32 L"); the build keeps the desk's 72-point strips, ø, pan
  knob and `Delay 0 ms` cell, because those are the shared desk's controls and Chorda's mixer uses
  them (changing their form here would change Chorda's);
- the group heads' bracket ends are plain ticks, not the board's small hooks; in a run of one
  strip the word is untracked (it does not fit tracked: *OVERHEADS*, *PLATILLOS*);
- the board selects Snare Top; the demo shot selects Hi-hat (the shot's own mic);
- the Ambience strip keeps the classic knobs and its Out is the same pill.

## Review round (integrated tree) — what changed

1. `kit_lint`: the stage sheet's colours are named once through `kit::color::paint` (the colour
   machinery file), no `Color32::from_rgb` in `kit/skin/tympanum_stage.rs`. `kit_lint` passes.
2. Mixer: see above.
3. Painted name: size, weight, inside the ring; a test holds every point inside 0.71 of the radius.
4. `scene/head_name.rs`: each letter is cut at its own heights, consecutive bands on one straight
   edge pair are joined, heights closer than 6 font units are one cut, and the quads are cached by
   name in head-local coordinates. STUDIO MAPLE: 4 838 quads before; a test bounds the count
   (<= 500, a 32-letter name <= 1 400) and that no band is a sliver.
5. `tympanum_row.rs`: one layout slot per track, its key stored inside and the slot replaced when the
   key (kit words, scale, width, pieces' sizes) changes: a resize leaves nothing behind and two
   kits of the same name and count no longer share a layout.
6. Per-frame allocations: `face::words(def)` makes the painted name (`Arc<str>`, and `Subject::Kit.name`
   is now `Option<Arc<str>>`), the tag line, the pieces' names and keys once per kit, language and
   face; the row, the mixer's bars and the stage tag read them; the bars' figures are a constant
   table; the piece tile's hint builds its text only when shown.
7. Tests: `the_name_reaches_both_pictures` (the stage's scene carries the name; the vector and the
   photographic pictures differ with and without it; Classic's scene carries none);
   `choose_face` finds the ⋯ key by its help name, clicks it and checks the menu opened.
8. `fx_lint` `ON_THE_KIT` names every `views/inst/tympanum*.rs`.
9. `tests/tympanum_face_budget.rs` (new): an idle window asks for no repaint the bare window does
   not (Kit and Mixer, both faces, with the bare window as the reference), and a frame allocates
   no more than the Classic face's beside it and settles (worst frame <= 2x the typical + 100).
   Display checker on the Kit and Mixer views at 100 / 125 / 200 %, Night and Paper, en and es:
   see the report.

## Tests

- `tests/tympanum_face_e2e.rs`: through `CantusApp::assemble` — the editor opens on the new face;
  the model 7 switch is changed on it (one command), then every hover name the Classic editor says
  (Kit and Mixer, baked pieces row included) must be said by the new face, plus a named inventory;
  the ⋯ menu's *Classic* and *Proscenium* are chosen by pointer and kept in `settings.json`; the
  painted-name rules; the name reaches both pictures.
- `scene/head_name.rs` unit tests (hole kept, fits and centred, inside the ring, quad bound);
  `tympanum_face.rs`, `tympanum_row.rs`, `tympanum_face_mixer.rs` unit tests.
- The existing editor suites stay green (see the report); `instruments_scale_e2e` no longer
  requires three painted cards of a face that has none by design.
- Clippy `-D warnings` on `cantus-ui --all-targets`.

## Not verified / open

- The Linux/WSL check was not run.
- The display checker's 200 % shots are taken on the harness's 1920 x 1080 canvas, where the editor
  is taller than the window: the kits list's last row and *Show mics* at the edge read as cut
  there (the window clips them); the review's own scale tests (`instruments_scale_e2e`) hold the
  real editor whole at 100 / 150 / 200 %.
- Frame budget: held relative to the Classic face and idle, not against the 60 Hz timing budget.
- Files over ~900 lines: `tympanum_cards.rs`, `tympanum_strips.rs`, `tympanum_stage.rs`.
