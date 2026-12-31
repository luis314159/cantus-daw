# Round 51 · the main window · the panels builder

Branch `r51/w-panels`, worktree `C:\projects\daw-r51\w-panels`. Screens 8–12 and the owner's
request R3, built to the boards the owner approved on 2026-12-21.

## What was built

### 8 · Settings › Appearance, «Ajuste con vista» (`ajustes-A-*`)
- **Four tabs**: Look · Colours · Themes · Logo and icon (`views/appearance.rs`, `Tab::Logo`).
- **One naming** for the theme's knobs, in full, both locales: Hue, Saturation, Brightness,
  Contrast, Text; Depth, Roundness, Text size. The `.short` forms (SAT, BRIGHT, ROUND, CONTR,
  DEPTH, TEXT) are gone from `workspace.{en,es}.txt`, so nothing abbreviates them.
- **The desk's calm knob** (Ø28 body, `KnobSize::M` through `knob_slate::desk_next(Flat)`), its
  name above and its value in a well under it (`appearance_panels::knob_unit`, 90 × 88 pt).
- **A live miniature of the window** beside the knobs (`appearance_look::paint_window`): the top
  bar, browser and inspector tiles, six tracks' heads and clips in the sections' hues, fourteen
  strips tinted 10 % with their meters, painted with the tokens being edited — a knob turned
  shows there in the same frame. Below the knobs when the page is narrower than 794 pt.
- **The meaning colours as a 3 × 4 grid** of 28-pt swatches, board 8's order and names.
- **Mode, Density and the other short choices as chips** (`kit/chips.rs`, new): each its own key,
  the chosen one on the toolbar's lit key (`toolbar.key_on` = toolbar mixed 24 % to the
  selection, as `resolve.py` computes it), never a hex.
- The window opens 900 × 700 (was 600 × 680) so the board's two columns fit.

### R3 · Logo and icon in one place, with the user's own (`peticion-logo-*`)
- The ten logos, the logo's colours and the taskbar icon's colour moved into **Logo and icon**
  (`views/appearance_logo.rs`); Themes keeps saving/sharing themes, the faders' cap and the
  desk's knob.
- **Your logo** (`kit/logo_own.rs`): *Upload image…* (or a picture dropped on the tab) is read,
  decoded and judged **on a worker**; a good one is copied into the settings folder as
  `own-logo-<hash>.<png|svg>` (never into a song; the newest four kept so the page's undo can
  go back); `appearance.json` names it (`Appearance::own_logo`, a new optional field — no
  schema change, settings only).
- **Validation**: PNG by its signature, SVG by its text; square within 1 %; a raster from
  256 px; at most 8192 px and 32 MB (refused before decoding); an SVG must draw something
  (resvg here draws no text and no embedded pictures). Each refusal says which, in both
  languages.
- **Worn by** the window's and the taskbar's icon (`window_icon.rs`: `want_own`, rendered at
  the sizes the monitor asks for — an SVG at the exact size, a PNG from a 512-px master halved
  by a box filter and finished bicubic) and by **the splash** (`boot::remember_logo` writes it
  to the splash cache). Read again on a worker at start (`logo_own::current`); until it is
  read, or if it cannot be, Cantus's logo is worn and the tab says why.
- **Remove** goes back to Cantus's. A Cantus tile clicked keeps the user's picture in its tile
  (not worn); its tile clicked wears it again.
- **With the user's own logo** the logo's colours read Original and the icon's colour is off,
  with the board's sentence saying so.
- **Preview**: the taskbar (light or dark as Windows has it) at 16, 24, 32 and 48 px, and the
  next splash drawn by the splash's own painter (`boot::paint_preview`).
- TRADEMARKS.md: the Cantus name stays in About, the window's title and on the splash.
- Icon colour: the board's five chips (Automatic, Original, From the theme, Graphite, *Other…*);
  the shipped colours (Amber … Silver) and the colour picker moved into *Other…*'s popup, so
  nothing round 25 shipped is lost; a chosen shipped colour names the chip («Copper…»).

### 9 · Routing matrix, «Matriz con leyenda» (`matriz-A-*`)
- Impossible cells (a strip to itself, a loop) a **faint dot** in the placeholder ink, the
  hatching and the diagonal gone; cells are the ink's wells with the panel between them.
- **A legend** at the toolbar's right: output, send (the arc is its level), sidechain, not
  possible — as many as fit, the first first.
- **Column names at 60°** (`kit::text::paint_along`, new), the last ones running over the bar's
  corner instead of being cut.
- **A crosshair**: the hovered row lit across its head and its cells (highlight 10–13 %), the
  column's name in the highlight, the cell itself at 30 %.
- **The footer** spells out the cell: «2 Palmas → 15 Delay · send 0.0 dB · Send, post-fader ·
  Drag: level · …», or at rest what each gesture does.
- **Two titled blocks**: «Mixer strips» over the strips (in the corner), «Tracks» in the band.

### 10 · Session view, «Escenas que se leen» (`sesion-A-*`)
- **Empty slots blank**; under the hand an outline, «+ clip», and the launcher's stop square.
- **Armed track**: a record ring in each empty slot.
- **Playing clip**: a progress ring at the title's right and a lit edge (`meters.low`).
  **Queued**: an outline that pulses in the highlight (record-queued in the record colour).
- **Heads as the desk's**: the colour's 3-pt band, the name, unboxed M and S, a record dot;
  *Back to arrangement* shows only while the session holds the track (or under the hand).
- **Stop keys in each column's colour**, the square lit in it while the column plays.
- **Scenes**: tempo and metre where set; the playing one on the lit key with a green edge.

### 11 · Dialogs, «Primero lo que importa» (`dialogos-A-*`)
- The pattern in the kit (`kit/dialog_parts.rs`, new): `lead`, `tiles`, `cards` (word,
  consequence, the recommended marked), `details` (folded), `footer` (Esc and the secondary at
  the left, Cancel and the primary at the right, Esc presses Cancel).
- **Prepare to record** (`views/record_bar.rs::ask`): one sentence; tiles for strips to render,
  the new MB, what stays live; Master and Mix controls as cards; under Details each live
  strip's reason, what stays locked, the failure choice (as cards) and what the mode does not
  shorten.
- **Mastering assistant** (`views/mastering_draw.rs`): one sentence; Platform · Style · Listen
  side by side; the numbers as now → proposed tiles with the target; the chain as cards in their
  units' hues; Compare as chips; the full table, the octave chart and the sources under
  Details; the footer pinned: *Listen again*, Cancel, *Apply to the master* (or *Listen and
  propose* before). Warnings (short of target, what Apply removes, a moving master) stay out
  of the fold.
- **To follow later** (same parts, not converted this round): Export, Record options, Packs and
  the content window, Stems, Audio to MIDI (transcribe), Modulators' bake, Clip make, Grooves'
  save, Dance import, Warp's quantise, the unsaved-changes and recovery dialogs, the template
  and layout names, Interop's import/export, the plug-in scan.

### 12 · Menus, «Menú que enseña» (`menus-A-*`)
- In the kit's painters (`kit/menu_slate.rs`, `kit/menu.rs`), so every menu gets it:
  - **`Check::Icon(name)`**: the app's own icons (the icon family's drawings) in the check
    column, which grew to 32 pt.
  - **`Check::Danger`**: the eraser and the words in the destructive red, 4.5:1 on the sheet and
    on the hover's pill.
  - **`Item::Info`**: a line that tells, in the secondary ink, never lit, never chosen.
  - **By key, in every menu**: well-known actions get their icon (`menu.cut` → slice,
    `menu.select_all` → select, `menu.undo`, `menu.redo`, the views…) and any `…delete`,
    `…remove`, `…erase`, `delete_*`, `remove_*` key is destructive (`kit::menu::auto_check`).
  - Shortcuts at the right in ink 2, section titles, the submenu arrow, the hover in the accent
    tint were already the Slate menu's (round 39/43) and stay.
- The ARA section of a clip's menu: its status lines are `Item::Info`, *Open* wears the
  plug-ins icon.

## Shots beside the boards
`docs/round51/window/built/panels-<case>-<look>-<pct>-es.jpg` (the boards are in Spanish; pass 2 added `dlg-<dialog>` for every dialog, three looks at 100 %), made by
`cargo run -p cantus-ui --example shoot_panels51 -- <dir> [cases] [--look=…] [--zoom=…] [--es]`
and `python tools/design/r51window/beside.py <dir> <out>` (the board left, the app right).

## Differences from the boards that remain, and why
- **Settings**: the page keeps its line «Changes below apply to Dark mode (…)» (it says which
  mode the knobs edit — the board has no room for it, the page does). The Form knobs show no lit
  arc at 100 % because 100 % is their default (the board drew them at 0.6 of the way).
  *Reset all* stays under the swatches.
- **Logo and icon**: *Remove* shows only when there is a logo of the user's to remove. The
  splash preview is the real splash painted small (name in capitals, version, progress), not
  the board's simplified card. The icon colour's fifth chip is *Other…* (the board's
  «Propio…»), because it also holds the eight shipped colours round 25 shipped (see above).
- **Matrix**: the legend's send arc is drawn in the secondary ink (the board's is the same);
  the faint dot is the placeholder ink — deliberately under 3:1 (the board's «lo imposible se
  calla»); the footer gives the gesture list the cell really has (our grammar: drag for the
  level, double-click for 0 dB…), not the board's sample text (click: remove · wheel: level),
  which is not what the matrix does.
- **Session**: a queued clip's outline pulses (twice a second) where the board, a still
  picture, draws it dashed. Under the hand an empty slot also shows its launcher's stop
  square at the left, so a press there (which stops the track) is never invisible. *Back to
  arrangement* shows only while the session holds the track; the board has no key for it.
  The header «ESCENAS» is round 33's.
- **Dialogs**: values keep the app's decimal point («−16.2») where the board writes Spanish
  commas; the mastering window keeps its own title bar (movable, resizable) and is taller than
  the board's because its body scrolls under a pinned footer.
- **Menus**: *Undo* and *Redo* have no icon in the Edit menu: their words are built
  («Undo “Move clip”»), so the painter cannot know them by key. The one-line change is in
  `views/transport_menus.rs` (the editors builder's file): give those two rows
  `Check::Icon("undo")` / `Check::Icon("redo")`. Asked of the coordinator. The board's clip
  context menu lives in `views/arrangement_menus.rs` (the desk builder's): its rows get the
  automatic icons and red by key already; its order (destructive last) and its information
  line are that file's to change.

## Tests
- `tests/panels51_e2e.rs` — 11, all through `CantusApp::assemble` (`paths_rig`), with real
  clicks, drags, keys and a file drop:
  - `appearance_has_four_tabs_and_names_its_knobs_in_full` — the tabs, the full names, no short
    form, a knob dragged by the hand changes the look; Themes holds no logo; Logo and icon
    holds the upload, the rows and the preview.
  - `a_png_logo_is_uploaded_worn_kept_and_removed` — a real 512-px PNG through *Upload image…*:
    copied into the settings folder, worn by the window's icon (given it as `App::ui` does),
    the tint locked at Original, the splash cache written; a restart over the same folder
    wears it again; *Remove* goes back to the mark.
  - `an_svg_logo_is_drawn_at_every_size` — a real SVG, rendered at 16/24/32/48.
  - `a_picture_dropped_on_the_tab_is_uploaded` — a PNG dropped from the system.
  - `bad_pictures_are_refused_with_their_reason` — 600 × 300, 128 px, a cut PNG, text named
    `.png`, an SVG of text only: each refused with its sentence, nothing worn.
  - `the_matrix_footer_spells_out_the_cell_under_the_hand` — the legend and block title; the
    footer at rest, on a strip's own cell (the reason), and on a send made by a click (its
    level).
  - `the_session_slots_are_blank_and_its_heads_are_the_desk_s` — blank at rest, «+ clip»
    under the hand, the record dot arms, the bare M mutes.
  - `prepare_to_record_reads_first_what_matters` — the sentence, the cards (a click chooses,
    a disabled one does not), Details unfolds, Esc cancels.
  - `the_mastering_assistant_has_its_footer` — the three choices, the footer, Cancel closes.
  - `a_menu_says_delete_in_the_destructive_red` — Edit opened from the top bar: Delete
    painted in `danger_ink`, Copy not.
  - `each_panel_costs_what_it_draws` — triangles and meshes per screen (below).
- Unit: `kit::logo_own` (3: decode and render, refusals, the copies kept by content), 
  `kit::chips` (the lit word ≥ 4.5:1 and the unchosen word ≥ 4.5:1 in every preset),
  `window_icon` (3, unchanged, green with the own-logo path).
- Existing, run green after the change: `kit_lint`, `kit_tokens`, `appearance_look`,
  `appearance_tiles_fit`, `appearance_settings_e2e`, `settings_scroll`, `routing_matrix`,
  `session_view`, `record_mode`, `topbar_menus_sizes`, `menus_audit` (57 tests); `frame_budget`,
  `views_budget`, `slate_window_golden`, `desk_tokens` (31); the library's tests of the
  touched modules and i18n (144, among them `every_locale_has_every_english_key`).
- Clippy `-D warnings`-clean on the library, the e2e test and the shooter; rustfmt on every
  file touched.

## The frame budget
`frame_budget`, `views_budget` and the golden stay green (none of their scenes is one of these
screens). What each screen added to the whole window after pass 1 (1600 × 900; superseded by pass 2's table below, measured with allocations and against the round's base):

| Screen | Triangles | Meshes (draw calls) | Over the window alone |
|---|---|---|---|
| Settings › Appearance, Look | 25 538 | 138 | +5 350 tri, +67 meshes |
| Settings › Appearance, Logo and icon | 24 396 | 117 | +4 208 tri, +46 meshes |
| Routing matrix | 28 437 | 81 | +8 249 tri, +10 meshes |
| Session view | 19 109 | 67 | −1 079 tri, −4 meshes (blank slots draw nothing) |
| Prepare to record | 23 297 | 93 | +3 109 tri, +22 meshes |
| Mastering assistant (before listening) | 22 132 | 91 | +1 944 tri, +20 meshes |

The Look tab's 67 meshes come from the kit's layer atlas (eight calm knobs, the icons)
alternating with the font texture, one mesh per change; it is open only while the look is
being tuned. Allocations were not counted for these screens (their scenes are not in
`frame_budget`'s counting binary); a *before* of the same scenes was not measured.

No schema change, no new command (these are settings, kept in `appearance.json`).

## Pass 2 (the coordinator's review, 2026-12-22)

### Every dialog in the pattern
`kit/dialog_parts.rs` grew `footer_with` (any key may be left out: no Cancel means no Esc, as
a question that must be answered; no primary, a dialog that ends with Close) and the keys'
rects (tests find them). `interop::form::band` became the board's quiet section title, so every
dialog drawn with the form parts lost its bars at once. Then, dialog by dialog:

| Dialog | File | What changed |
|---|---|---|
| Save changes? | `views/unsaved.rs` | one sentence; *Don't save* at the left, Cancel and Save at the right |
| Recover your work | `views/recovery.rs` | what happened in one sentence; the autosave and the takes as tiles; the file and *Discard*'s note folded; *Discard* left, *Restore* right (no Cancel: closing keeps it for later, as before) |
| Save as template | `views/template_name.rs` | footer |
| Save layout | `app.rs` (`layout_name_dialog`) | footer |
| Quantise audio | `views/warp_quantise.rs` | its sentence first; footer |
| Save groove | `views/grooves_save.rs` | what is saved (hits, bars) first; footer |
| Import moves (dance) | `views/dance_import.rs` | what *Use* does under the title; footer; the failure dialog's footer |
| Export | `views/export_dialog.rs` | one sentence; the status on its own line; footer (Stop alone while it renders) |
| Convert to MIDI | `transcribe_view.rs` | *What* as three cards with what each gives; quiet section titles; lines wrap instead of «…»; status line; footer |
| Separate stems | `stems_ui_view.rs` | parts and quality as cards (what each gives, the recommended marked); footers for ready, running (Cancel the run at the left, Hide) and done |
| Export MIDI | `views/interop.rs` | one sentence; what to write and how the notes are written as cards; the resolution and the notes on each way folded; footer |
| Import MIDI | `views/interop.rs` | where it lands in one sentence; tracks, notes and tempo as tiles; the tempo choice as cards; footer |
| Import report | `views/interop.rs` | footer |
| Content (packs) | `views/samples_content.rs` | the download, on disk and files as tiles; who made it folded; quiet section titles |
| Make… (clip make) | `views/clip_make_panel.rs` | the status on its own line; footer with *Listen* at the left |
| Prepare to record, Mastering assistant | (pass 1) | — |

Not converted, with the reason:
- **Record options** (`views/record_options.rs`) is the top bar's popover under the record key, in
  the inspector's row grammar, not a dialog; it has no title, choices or keys of a dialog. It is
  the top bar's (editors builder's area).
- **Modulators' bake** and **the plug-in scan** have no dialog: bake is a menu action that runs in
  one undo step; the scan runs in the background and says what it found on the status line.
- Not on the list but drawn with the same parts: the demo picker and the keymap window keep their
  look (their bars are gone with `form::band`).

`tests/dialogs51_fit.rs`: one test per dialog (17), each opened as the app opens it through
`CantusApp::assemble`, in English and Spanish: the sheet is whole in the window and none of its
own words is shortened or runs out of it. All green.

### Menus
- **Key names in the interface's language** wherever a shortcut is shown (`keymap::key_word`,
  used by `Binding::display`): Supr, Inicio, Fin, RePág, AvPág, Insert, Retroceso, Intro,
  Espacio, Esc and the arrows in Spanish; the keymap file keeps English. Unit test over the es
  locale (`keymap::tests::keys_read_in_the_interface_s_language`).
- **The Edit menu's order and section titles** («Seleccionar», Delete last) and the Undo/Redo
  icons are built in `views/transport_menus.rs`, routed by the coordinator to its owner; the
  painter already draws `Item::Band` as the board's section title and Delete in red wherever it
  sits.

### The Look tab's draw calls
`kit::brush::words_last` (new, opt-in): the kit's brushes inside it hold their words and add them
when the region is done, each in its own layer and clip. The kit's atlas and the font's texture
then alternate once for the page instead of once per knob, chip and field; each knob row also
paints its names and wells in one pass, and the swatch grid in one brush. The appearance page's
body is drawn inside it.

### Tests in pass 2
- `tests/dialogs51_fit.rs` — 17 (one per dialog), English and Spanish, the kit's own cut probe
  (what a word would say whole against what was shown) and the sheet whole in the window.
- `tests/panels51_budget.rs` — allocations, triangles and meshes per screen under ceilings a
  little above the measured values (below).
- `keymap::tests::keys_read_in_the_interface_s_language` — the keys in Spanish, the file in
  English.
- Each converted dialog's own tests, green after the change (263 in 17 binaries): `app_flows`,
  `clip_make_e2e`, `crash_recovery`, `dance_import`, `dance_import_e2e`, `dropdowns_audit`,
  `export_dialog`, `grooves_e2e`, `interop_flows`, `menus_audit`, `pack_sounds`, `record_mode`,
  `stems_review2`, `text_fields`, `transcribe_convert`, `warp_review`, `workflow`; with
  `stems_dialog_foot`, `settings_scroll`, `session_view` (after the stop-square change) and the
  library's tests of the touched modules and i18n (36).
- `final_look`: two of its tests held round 39's look and were brought to the approved one — the
  meaning colours by board 8's names, and the layout dialog's buttons being the kit's dialog
  buttons (board 11's footer) as well as the audio parts'.
- `ws::wrapped` (Settings' and the dialogs' wrapped text) now breaks a word longer than its
  line (a URL in the Stems model's card) after a «/», «-», «_» or «.» instead of cutting it.

### Allocations, triangles and meshes per screen
`tests/panels51_budget.rs` (a counting allocator, this thread, the median of 30 idle frames of
the whole 1600 × 900 window; triangles and meshes once tessellated), over the window alone:

The window alone: 647 allocations, 20 188 triangles, 71 meshes a frame (the same before and
after). Each screen over it, before round 51 (`fe47e550d`) → after:

| Screen | Allocations | Triangles | Meshes (draw calls) |
|---|---|---|---|
| Settings › Appearance, Look | +504 → +531 | +4 728 → +5 326 | +59 → +18 |
| Settings › Appearance, Logo and icon (new) | — → +115 | — → +4 208 | — → +12 |
| Routing matrix | −73 → −70 | +8 083 → +8 249 | +6 → +10 |
| Session view | −39 → −39 | +4 057 → −1 079 | −4 → −4 |
| Prepare to record | +29 866 → +100 | +3 005 → +3 109 | +28 → +22 |
| Mastering assistant (before listening) | +78 → +92 | +1 742 → +1 944 | +15 → +20 |

- The Look tab: 59 → 18 draw calls over the window (the words held to the page's end, the rows
  and the swatches in one brush), for 27 more allocations a frame (the words kept).
- Prepare to record: it worked out its estimate (a hash of every strip's content) every frame;
  now only when the choices or the song change: 30 000 allocations a frame fewer.
- Session view: the blank slots draw 5 100 fewer triangles than the old squares.
- The matrix: +4 draw calls for the legend's marks and the 60° names; the mastering
  assistant: +5 for its tiles and cards.
- The Logo and icon tab's logos and taskbar icons are drawn from the kit's atlas (one quad
  each in one mesh) instead of a texture each.

## Pass 3 · Export fully in board 11 (2026-12-22)
Export had the pattern's sentence and footer over the old form. Its body is the board's now
(`views/export_dialog.rs`, `views/export_rows.rs`):
- **The numbers as tiles above the form, live:** the length with the tail (a clock; for stems
  «each of N files»); the estimated size on disk (exact for WAV, «about» for the compressed
  formats); the loudness target («−14 LUFS», «peaks at or under −1.0 dBTP» under it) or «Mixed — the level as
  mixed, not normalised»; the format summary («MP3 320 kbps» over «48 kHz · Stereo»). The old
  summary line at the bottom is gone.
- **Presets as choice cards** down the left column, each with its one-line consequence
  (Streaming, CD, Stems for mastering, Podcast, Custom). Streaming is marked Recommended; Stems
  for mastering when the scope is stems. A card's hint gives its settings in full. On the light
  looks the cards are lifted to the dialog's face (`dialog_parts::cards_at(…, raised)`), so they
  read as sheets on the side column's grey; on the dark looks they keep the tile tint.
- **«Details» folded** under the form, its line naming what it holds: the tail, the sample
  rate, MP3's bit-rate mode, and the tags (Title, Artist, Album, Year, Comment).
- **Tests:** `panels51_e2e::the_export_size_tile_follows_the_format` opens Export through the
  rig (`assemble`), clicks WAV then MP3 on the real rows and reads the tiles: the format tile
  names each, the WAV's size is more than twice the MP3's, the length reads as a clock. The fit
  test already shot Export, Stems and Convert to MIDI in both languages; it passes with the new
  bodies. Two older tests reached rows now folded: `export_options`' `rect()` opens «Details»
  when a row is not drawn, and `text_fields::esc_in_an_export_tag…` opens it before the tag.
  Every other export test is unchanged and green.

**Separate stems** gets the tiles (seconds of audio and in how many clips; 4 or 6 stems as new
tracks under the source; the model's download size, or Ready) above its choices, which were
already cards (Parts, Quality). The licence sentence in the foot now stands apart from the
rows scrolling above it. **Convert to MIDI** gets the tiles (the source's seconds and name; the
model's size, or Ready) above its three cards (Melody, Notes and chords — recommended, Drums).
Its knobs and the destination rows stay rows: they are settings, not a choice between ways.

Shots: `built/panels-dlg-{export,stems,transcribe}-{calm,night,paper}-{100,200}-es.jpg`, each
beside board 11. Tests run for this pass (all green, 148 in 11 binaries): click_paths 17,
dialogs51_fit 17, export_dialog 8, export_files 12, export_options 18, pack_sounds 19 (1
ignored, as before), panels51_e2e 11, stems_dialog_foot 1, stems_review2 25, text_fields 7,
transcribe_convert 13; clippy `-D warnings` clean on the touched targets.

Score for Export: **9.5**. Known: the form's right column is short beside the preset cards, so
at 100 % a band of the dialog stays empty under «Details»; the board has no Export sheet to say
how tall it should be, and shrinking the dialog would move it each time Details opens.

## Scores (out of 10), after pass 3
- 8 · Settings › Appearance — **9.5**: to the board in the three looks; 18 draw calls over the
  window (59 before the round). Still known: the section titles are the kit's Section weight,
  a step lighter than the board's bold (a kit-wide role, not this page's).
- R3 · Logo and icon — **9.5**: everything asked, tested with real files; known: an SVG's text
  and embedded pictures are not drawn (refused with a sentence).
- 9 · Routing matrix — **9.5**: known: in a short pane the strips block scrolls under its
  titles.
- 10 · Session view — **10**: nothing more is known to change.
- 11 · Dialogs — **9.5**: the pattern in every dialog that is one, each with a fit test in both
  languages; Export, Separate stems and Convert to MIDI now fully in the board (pass 3). Known: the dance import and Make… windows are tools more than questions; their
  body keeps its own layout under the pattern's sentence and footer.
- 12 · Menus — **9**: the painter does its part in every menu; the Edit menu's order, its
  section titles and the Undo/Redo icons wait for `transport_menus.rs`'s owner.

## Commits
See `git log fe47e550d..r51/w-panels` (pass 1: `56fae5400`, `41756a78c`, `b059d8204`; pass 2: `e661fd6de` and after).
