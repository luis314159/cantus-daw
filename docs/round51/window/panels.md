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
`docs/round51/window/built/panels-<case>-<look>-<pct>[-es].png`, made by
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
screens). What each screen adds to the whole window (1600 × 900, `each_panel_costs_what_it_draws`):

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

## Scores (out of 10)
- 8 · Settings › Appearance — **9.5**: to the board; open: the section titles are the kit's
  Section weight, a step lighter than the board's bold.
- R3 · Logo and icon — **9.5**: everything the board and the request ask; open: an SVG's
  embedded pictures and text are not drawn (the renderer is built without them — refused with
  a sentence instead of shown blank).
- 9 · Routing matrix — **9.5**: open: in a short pane the strips block scrolls under its
  titles (as before).
- 10 · Session view — **9.5**: open: the queued outline pulses rather than dashes (by design).
- 11 · Dialogs — **9**: the pattern and the two dialogs done; the other dialogs follow it next
  (listed above).
- 12 · Menus — **9**: the painter does it for every menu; open: Undo/Redo icons and the clip
  menu's order wait for their files' owners (above).

## Commits
See `git log fe47e550d..r51/w-panels`.
