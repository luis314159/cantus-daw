# Round 51 · window · `desk`: the mixer, the docked mixer, the arrangement, the rack

Screens 1, 1b, 2 and 3 of `BUILDING.md`, built to the boards the owner approved on 2026-12-21.
Branch `r51/w-desk`.

## Built

### 1 · Mixer, Wide and Master — A «Calma que se lee» (`mixer51.py`)

- **The meter** (`mixer_look::desk_meter`): one stereo meter in a recessed well (the theme's
  meter ground, a point round the bars), 2 × 5.5 pt (Compact 2 × 4.5, the master 2 × 7, Large
  2 × 7), a held peak 1.5 pt in ink 2 on each bar, the clip lamp over the well (the well's
  colour at rest, the clip red once over). It is on **the app's own fader law**
  (`mixer_look::law`), not the board's `LAW` approximation, so a signal at the fader's level
  lines up with the cap. Round 48's were two bare 3-pt bars.
- **The fader's slot** (`desk_slot`): 4 pt cut into the strip's own colour, darkened, its lip
  under its foot; **six ticks** to its left at rest (+6, 0, −6, −12, −24, −48), 0 dB the long,
  brighter one (`desk_ticks`); **the numbers once, on the master** (`desk_numbers`, 11 pt).
  Large's strips show the same six numbers under the hand, 11 pt (were eight at 9 pt).
- **The knob's plate in the strip's own colour**, darkened (was the theme's navy plate on every
  body).
- **Under the fader:** the level in a well (40 × 18, Regular 12; Compact the strip's width ×
  16, a level of 10 dB or more whole, «−12»); the master's well at its left and its held peak
  beside it; the master's short-term loudness in gold over «LUFS short-term»; the sends'
  names at 11 pt beside their mini knobs (rows of 16); the route always «→ name», «→ Master»
  too, at 11 pt (were 10/9, and «2 routes» on a strip with sends); the returns' «6 sends in»,
  the VCAs' «n strips» and the «+n» of more sends at 11 pt.
- **The colours are functions over tokens** (`desk_tokens::Sunk`, made with each `Face`, kept
  per theme and colour): `plate`, `plate_text`, `slot`, `lip`, `zero`, `tick`. A dark theme's
  are the body taken toward the theme's deepest ground (`well` 40 % to black) — plate 40 %,
  slot 72 % — a light theme's toward black, 7 % and 28 %, as the board's `plate_of`/`slot_of`.
  No literal colour in a view.

Everything round 48 approved stays: the calm knob Ø28, M/S unboxed, inserts as LEDs and names,
the EQ line, track colour 10 %, the chosen strip lifted with its outline, *Studio — line*.

### 1b · Mixer, Compact, docked (`strip_compact51`, `master_compact51`)

- The same meter (2 × 4.5), slot and ticks, the cap 16 wide; **the level in a well at the
  foot** (Compact had no level row before: `Row::Readout` is now 18 in Compact, 20 in Wide).
- The Compact master is 54 wide (was 48): its loudness in one line at 11 pt in the level row
  (was 10 and 8 pt).
- **Empty strips fold into «+N» by default when docked** under the arrangement
  (`DeskLook::empty_docked`, `None` until the user chooses; `mixer_desk::docked`: the
  arrangement was drawn this pass or the last and the mixer is not floating). Docked and
  folding, the desk no longer paints FL's next empty strips after the last one (the 38 empty
  places that filled half the screen). With the mixer on its own, round 48's choice stands
  (shown). Settings ▸ Appearance ▸ *Empty strips* shows the choice the desk on screen follows,
  and a choice there sets both — the user's choice is kept.

### 2 · Arrangement — A «Regla que guía» (`arrange51.py`)

- **The ruler is 46 pt: the sections on top (18), the bars' row under them (28)** (were the
  loop lane on top, 24 of numbers, the sections at the foot, 20). The loop lane is the top of
  the bars' row; the corner's rows follow (the sections' header on top).
- **Sections as tinted chips**: the section's own colour, or the families' in turn (tone,
  modulation, dynamics), at 22 %, a 2-pt edge at its start, the name Medium 12 in ink 1, its
  length in ink 2 at 11 (was 10).
- **Bar numbers Regular 11 in ink 1** (the playing bar Medium), a numbered bar's tick 15 pt,
  **beat ticks 6 pt** in ink 3 (were 4 in ink 4), beats named at 11 (were 9).
- **The loop as a band** over the whole bars' row, the accent at 16 %, 2 pt along its top and
  its two ends solid (was a 5-pt band at the ruler's top); off, the quiet band as before.
- **The playhead in the accent**, 1.5 pt, its tab at the bars' row's top with its position
  bar.beat.sixteenth («5.3.1») and its point (was the words' ink, a pentagon cap).
- **After the song's end** the lanes are a step quieter (veil 45 %, was 35), the end line 2 pt
  in ink 3 through the ruler, «End» beside it in the sections' lane.
- Round 48's v2 stays whole: headers, clips, meters, mute with identity.

### 3 · Channel rack — A «Pasos en su color» (`rack51.py`)

- **A lit step in its channel's hue** (`Track::step_lit`): the hue 10 % lighter on a dark theme,
  as it is on a light one, held at 3:1 on its off steps; its edge 55 % to white (dark) or 25 %
  to black (light). Velocity is still its height. **The channel's colour is the default now**
  (`StepColour::Channel`); the accent stays a choice in Settings ▸ Appearance. A settings file
  from before round 51 that held the old default by value takes the new one once
  (`channel_rack::look::settle`, `RackLook::since`); the accent chosen again after that stays.
- **The drop zone is one quiet row** (`foot_row`): «+ Add a channel» over the channel column,
  «or drop a sound here · onto a channel, it replaces its sample» over the steps, a divider
  under it; the row takes the accent's tint while a sound is held over it. Classic rows keep
  round 39's well and dashed zone.

## The boards beside the app

`built/desk-<screen>-<look>.png` (board above, app below, 100 %), made by
`tools/design/r51window/beside_desk.py` from the shooters (`shoot_desk`, `shoot_arrange48`'s new
`board51-playing` / `board51-window-playing`), and `built/desk-mixer-2x-<look>.png` (the 2×
sheet's A strips 4–8 beside the app at 200 %). `built/before/`: the app before this branch.

### What differs, and why

| Where | Board | App | Why |
|---|---|---|---|
| Meter law | the script's `LAW` table | the app's fader law | the brief: one law for both, the real one |
| Meter zones | green to −6, yellow to 0 | green to −12, yellow-green to −3, amber to 0 | the app's README zones, unchanged |
| Numbers | «−3,1» | «−3.1» | the app writes a point in every locale (round 44) |
| Silent level | «−∞» | an empty well | the app never writes «−∞» (its test holds it) |
| Minor ticks | `fader.tick`, about 1.1:1 on the body | 2:1 on the body | the 0 dB mark carries the reading at 3:1; the others are a rhythm |
| Compact docked head | the number band alone | where the desk is tall, the icon and the name up the strip | round 48's declared difference, unchanged |
| Sections | name only | the name; the length too where 48 pt are left after it | the length was in round 48's v2; a wide chip keeps it |
| Loop off | not drawn | the quiet 5-pt band | it must be findable to switch on |
| Playhead while playing | the tab | the tab, and round 48's hollow cap where play started | that cap is a function |

## Tests

Every run on this branch, Windows, `CARGO_PROFILE_*_DEBUG=0`, by name (never `-p cantus-ui` whole):

| Run | Result |
|---|---|
| `--lib` filtered `mixer_ channel_rack owner_look arrangement desk_tokens` | 47 passed |
| `--lib` `i18n::` (every English key in Spanish) and `channel_rack` | 10 passed |
| `desk_mixer_e2e` (+1: docked, the empty strips fold until the user chooses; *Show* chosen shows them) | 4 passed |
| `desk_tokens` (+ the sunk colours in every preset: the level 4.5:1 on its well; the knob's arc, automated and modulated 3:1 on the own-colour plate; 0 dB 3:1, ticks 2:1; a lit step in its channel's hue 3:1 on its off steps) | 4 passed |
| `rack_foot_e2e` (+ the calm foot: one row, its words, the picker) | 1 passed |
| `rack_look` (the channel's colour the default; the step tests read it) | 24 passed, 1 ignored |
| `arrange_look_e2e` (+1: the ruler end to end — sections on top, a drag in the loop lane makes the loop, lower selects time, the tab says «1.1.1», «End») | 17 passed |
| `mixer_desk` (Compact has its level now) | 38 passed |
| `mixer39_e2e` (the route word, not «3 routes») | 4 passed |
| `arrange_frame`, `desk_calm_e2e`, `desk_knobs_e2e` | 2, 3, 1 passed |
| `arrange_e2e`, `lo_arrange_e2e`, `mixer_bands_e2e`, `mixer_cables_view`, `mixer_icon_e2e`, `mixer_targets`, `mixer_vca`, `owner_look_e2e`, `pad_track_e2e`, `rack_tokens`, `arrangement_header_width` | 42 passed |
| `slate_window_golden` | 6 passed after the re-bless below |
| `frame_budget` (counted scenes), `views_budget` | 20 passed (8 timing ones ignored as always), 1 passed |
| `cargo clippy -p cantus-ui --lib`, `shoot_desk`, `shoot_arrange48` and the six test files changed, `-D warnings` | clean |
| `rustfmt --check` on every file changed | clean |

**Goldens**, re-blessed on purpose and looked at beside the old (`c86ee5c5f`): the mixer 66 990 /
75 436 pixels (7.27 % / 8.19 %, Night / Paper: the meters, slots, ticks, plates, wells),
the arrangement 248 229 / 262 875 (26.9 % / 28.5 %: the ruler, and the docked desk under it
folds 11–13 into «+3 more» and paints no next strips), the piano roll's window 52 427 /
67 964 (5.7 % / 7.4 %: the arrangement above it). No golden moved when the meter's well went
square and the lamp and level well were baked.

**Not run:** the whole `cantus-ui` suite in one pass, and the WSL/Linux check.

## Frame budget

`tests/frame_budget.rs` and `tests/views_budget.rs` on the branch's base (`fe47e550d`, its
`crates/cantus-ui` checked out in place) and at the end, the same machine, other builders
compiling beside it:

| Scene | Triangles before | first build | after | Allocations before → after | Draw calls |
|---|---|---|---|---|---|
| 16 strips, desk alone | 6 653 | 7 927 | **6 679** | 32 → 32 | 9 → 9 |
| 64 strips, desk alone | 18 483 | 22 949 | **18 585** | 73 → 73 | 9 → 9 |
| 64 strips, Wide | 15 558 | 17 822 | **15 542** | 19 → 19 | 9 → 9 |
| 64 strips, whole window (playing) | 28 051 | 31 657 | **27 977** | 341 → 349 | 68 → 68 |
| 64 strips wired, cables off | 18 920 | 23 386 | — | 73 → 73 | 9 → 9 |
| arrangement (views_budget) | | | | 71 → 71 | |
| channel rack (views_budget) | | | | 79 → 79 | |

The first build drew the meter's well and lamp and the level's well as rounded vectors: 64
strips cost 4 400 triangles more. The well is square now (a 1.5-pt corner on a well that tall
is not seen) and the lamp and the level's well are baked quads: the desk is back to round 48's
count. Bytes a frame: desk 40 → 45 KB, window 234 → 244 KB. Every counted budget holds.

**Allocations, whole window, playing: 341 before, 349 at the first build, 345 now.** Pass 2
hunted the 8 with switches read once (ten probes, each its own build, then removed):

| Switched off | Whole window |
|---|---|
| nothing | 345 (349 before the tab kept its words) |
| the playhead's tab entirely | 343 |
| the tab painted but its words kept (`arrangement_slate::galley`) | 345 |
| the master's peak words, the «End» mark, the master's scale numbers | 345 each |
| the docked «+» key, the jacks' discs, docking itself | 345 each |
| the level wells' baking, the clip lamp's baking, the Compact level words | 345 each |

So the tab's paint costs nothing now; its **2** come from laying its words out again, which this
scene asks for every frame (it advances more than a sixteenth a frame while playing; at 60 fps
and 120 bpm the words change once every ~7 frames, and the median frame pays nothing). The other
**2** are in none of the new parts switched off; not found. 4 of 341 (1.2 %); `WINDOW_ALLOCS`
holds.

## Pass 2 (the coordinator's review of the beside sheets)

- **The docked «+» is the board's 28-pt boxed key** (`mixer_parts::add_button`): docked, the
  add column is 36 pt (`Desk::add_w`), the key a point of the controls' edge with a 10-pt «+»
  in ink 2 (ink 1 and a tint under the pointer).
- **The jacks at rest are the board's discs**: 2.2 pt in the strip's quiet ink (were 1.25-pt
  dots in the ring's colour). Plugged, hovered, a drop target: unchanged, as are the jacks'
  places and hit areas (`mixer_cables_view`, `cables39_e2e` green).
- **Compact's Monitor headphones have a line of their own** under M and S (`Wants::monitor`,
  `MONITOR_LINE` 14 pt) when a strip on the desk shows them; every strip's M and S stay on the
  row's first line, level. Three keys in 30 pt touched («MS» and the headphones together).
  Held by `strip_monitor_e2e` (M and S at least 2 pt apart in every mode, the headphones under
  them in Compact) and `mixer_layout`'s `compact_s_headphones_get_a_line_of_their_own`.
- **Compact's insert dots** are drawn — in the Chain row just above the knob's plate, under the
  icon and the name (round 48's tall head, kept as declared). The docked shot's song has no
  inserts on its tracks, so none show there; `mixer-compact-*` (the board's song) shows them.
  On a short desk the head is the board's: the band, then the dots.
- **The Wide EQ line is the strip's real curve**: `eq_line` draws the response of the strip's
  EQ and its EQ inserts; the shot's song adds EQ inserts at their defaults, flat, so the line is
  flat. The board's curve is an illustration.
- **Section chips** keep their length only with 48 pt to spare after it (were: whenever it fit);
  on the board's chips, and most others, the name stands alone.
- **The rack's foot** at the board's places: «Add a channel» where the name plates begin, its
  «+» 17 pt before them.
- **The clip's menu** (board W15, `arrangement::clip_menu`): its title on top, «Clip · name
  (N bars)» (`arrange_look.clip_title`, the track's name when the clip has none); the ARA
  section's status rows are information that cannot be clicked
  (`// r51 integration: Item::Info` in `ara_menu.rs`); «Delete the clip» last, after a line,
  its key shown (`// r51 integration: Check::Danger` for its red). Held by
  `arrange_look_e2e::a_clip_s_menu_says_whose_it_is_and_ends_with_its_delete`.
- **The playhead's tab keeps its laid-out words** (`arrangement_slate::galley`) and lays them out
  again only when its place changes.
- **ADRs:** 0197 (the ruler: sections on top, the loop in the bars' row) and 0198 (a docked desk
  folds its empty strips until the user chooses — with the note that a deliberate *Show* of
  rounds 48–50 cannot be told from the default).

## Pass 3: the last allocations

- **The tab's 2 are gone.** Its figures, «0»–«9» and «.», are laid out once per size, scale
  and ink (`arrangement_ruler::Figures`) and set as glyphs in tabular widths (each digit in the
  widest digit's cell), so a place that changes every frame lays nothing out. Whole window,
  playing: 345 → **343**, the same as with the tab switched off.
- **The hollow «play from» cap stays** and never touches the tab: the tab's point is 4 pt (the
  tab and its point end 20 pt into the 28-pt bars' row, the cap's top is 20.5), and within a
  point of the tab's line the cap is not drawn (play has just begun there).
  `arrangement_ruler::tab_tests::the_play_from_cap_never_touches_the_tab` sweeps every place
  at 100, 125 and 200 %.
- **The other 2, bisected.** By commit: the base 341; `277254935` (the first, the whole of the
  three screens at once) 353; every later commit lowers it to 343 now. Within the code, by
  file group, reverted to the base in place:

  | At HEAD, with … at the base | Whole window |
  |---|---|
  | nothing | 343 |
  | the mixer's files (`mixer*`, `owner_look_desk`, `desk_tokens`, `knob_calm`) | **341** |
  | the arrangement's files (`arrangement*`, `ara_menu`) | 343 |

  Inside the mixer's group, each switched off alone (one build, read once): the plate in its
  own colour, the meter's well and lamp, the slot and ticks, the whole level row (its well, its
  words, its sensed area), the route row, the master's loudness, the Compact master's width,
  round 50's row heights (no level row in Compact, no headphones' line), the docked desk's
  fold, key and ghosts, the jacks, and the default palette's sunk colours made without the
  desk's cache. **None of them moves it: 343 in each.** What is left in the group and was not
  switched: the `Face`/`Pal` structs carrying the sunk colours, and the Settings row's docked
  flag. Not found; 2 of 341 (0.6 %), within `WINDOW_ALLOCS`.
- **Runs:** `arrange_look_e2e` 18 (the ruler's test reads the tab from `ruler::State::tab`, its
  figures being glyphs), `frame_budget` 20 (8 timing ignored), `views_budget` 1, the ruler's
  unit test, `slate_window_golden` 6 after a re-bless on purpose (the tab in tabular figures
  and its shorter point: 157 / 158 pixels, 0.017 %, arrangement and the piano roll's window,
  Night / Paper), clippy `-D warnings` and `rustfmt --check` clean.

## Pass 4: the last 2 allocations, found

- The `Face` and `Pal` structs carry colours only (`Copy`, no heap), and the Settings row's
  docked flag is a thread-local `Cell`: neither allocates.
- **A backtrace probe named the line.** A test binary of its own (temporary, removed) with a
  counting allocator that captured the backtrace of every allocation in one playing frame of the
  whole window, built with line tables for `cantus-ui`, run at HEAD and at the base, diffed by
  our first two frames: 678 at the base, 680 at HEAD, and the one site that differs is
  `Workspace::find` ← `DockState::find_tab_from`, **+2** — `egui_dock`'s `find_tab` walks every
  surface through a list it makes (`valid_surface_indices`). It was called every frame by
  `mixer_desk::docked` through `Workspace::is_floating(Pane::Mixer)`. (The pass-2 probe that
  forced «docked» off still called it, so it could not see it.)
- **Fixed at the cause:** `docked` asks the main surface alone
  (`dock.find_main_surface_tab(&Pane::Mixer)`), which makes no list. **Whole window, playing:
  343 → 341, the base's**; the mixer of 16 with a track, 323 → 321, the base's.
  `desk_mixer_e2e` (docked folding) 4 green, `frame_budget` 20, `views_budget` 1, clippy clean.

## Pass 4: the meters left and right

- **The editors builder's engine commit cherry-picked** (`532b1692f` → `1e79a7402` here,
  `Meters::strip_lr`): each strip after its fader, left and right apart; `Meters::strips` stays
  the louder of the two, to the bit (its `strip_lr` tests 2, `rt_memory` 77 green here).
- **The desk's meters read it:** `mixer_meters::Meters::strip` takes the two sides and keeps a
  level and a held peak for each, as the master's always did (the wave and the held peak's
  readout are the louder side). Wide, Compact and the instruments' family bands
  (`mixer_group_paint`) all read `strip_lr`; the master reads `Meters::master`, already two.
  Before, the pair showed one mono peak twice.
- **Held by** `desk_mixer_e2e::a_hard_left_signal_lights_only_the_left_bar` (the song's first
  track panned hard left, through `CantusApp::assemble` and the real engine: in Wide and in
  Compact its strip's left bar lights and the right bar's every point is the well's colour) and
  `mixer_meters`'s unit test of the two sides apart.
- **Runs:** `desk_mixer_e2e` 5, `mixer_desk` 38, `frame_budget` 20 (whole window **341**, the
  base's), `views_budget` 1, `slate_window_golden` 6 (no golden moved: the goldens' songs are
  still), the engine's `rt_memory` 77 and `strip_lr` 2, clippy `-D warnings` and fmt clean.
  The mixer's shots and sheets are re-shot: the pairs now differ where a sound is not centred.

## Score and what is still open

| Screen | Score | What is still known to differ |
|---|---|---|
| 1 · Mixer, Wide and Master | **9.5** | The minor ticks read at 2:1 where the board's are fainter (held there for the marks rule); the board's EQ curve is an illustration, the app draws the real one (flat in the shot). |
| 1b · Mixer, Compact, docked | **9.5** | Where the desk is tall the head keeps round 48's icon and name up the strip (declared), so the insert dots sit above the plate rather than under the number. |
| 2 · Arrangement | **10** | Nothing known: the tab costs no allocation, the cap never touches it, the ruler as the board. |
| 3 · Channel rack | **10** | Nothing known: the steps, the foot row and its words at the board's places, never cut. |

## Commits

`277254935`, `69ea89e03`, `c86ee5c5f` (goldens), `49d049824`, `4775b3fbb`, `ce02ae369`, and
pass 2's (goldens re-blessed on purpose, looked at beside the old: the docked «+» key and the
jacks' discs — arrangement 4 353 / 4 355 pixels (0.47 %), mixer 420 / 420 (0.05 %), Night / Paper).

### Pass 2's runs

24 test binaries, `--no-fail-fast`: `strip_monitor_e2e` 5, `desk_mixer_e2e` 4, `desk_tokens` 4,
`rack_foot_e2e` 1, `rack_look` 24 (1 ignored), `mixer_desk` 38, `mixer39_e2e` 4,
`arrange_look_e2e` 18, `mixer_cables_view` 3, `cables39_e2e` 1, `arrange_e2e` 7, `arrange_frame`
2, `desk_calm_e2e` 3, `desk_knobs_e2e` 1, `mixer_targets` 6, `owner_look_e2e` 10, `rack_tokens`
3, `lo_arrange_e2e` 6, `mixer_bands_e2e` 4, `mixer_icon_e2e` 1, `mixer_vca` 4, `pad_track_e2e` 1,
`arrangement_header_width` 1, `ara_ui` 2 — 148 passed, 0 failed. `--lib` filtered (mixer,
channel rack, owner look, arrangement, desk tokens, i18n): 54 passed. `slate_window_golden` 6
after the re-bless. `frame_budget` 20 (8 timing ignored), `views_budget` 1. Clippy `-D warnings`
on the library, both shooters and the eight test files changed: clean. `rustfmt --check`:
clean.

## At integration (r51/window, 2026-12-22)

- **The short desk's height.** `views::mixer::layout`'s
  `a_short_desk_drops_rows_in_des_mixers_order_then_scrolls` held «Wide at 445: nothing leaves»
  (round 48's rows). This round's board 1 (`mixer51.py`, `strip_wide51`) writes the level in a
  20-pt well (16 before), the sends as two rows of 16 (28) and the route at 11 pt in 16 (14):
  ten points more. Measured, Wide keeps every row from **449** (24 + 72 + 12 + 18 + 47 + 18 + the
  least fader 132 + 20 + 32 + 16 + the cable band 18, 4 apart) and at 448.5 the EQ leaves first.
  The board draws no short desk to hold to, and its rows are the approved ones, so the test now
  holds 449 and the half point under it, with this reason in its comment.
- **The right dock stays.** Docked, a new song's right dock (its last three places, kept for
  returns) stands at the desk's right edge as three empty columns, past the fold «7–13 · +7» and
  the add key (`shoot_rec`). Folding them with the rest was tried at integration and undone:
  they are FL's right-docked inserts, where a send goes, and `click_paths` p07 routes a send to
  strip 14 in two clicks, which the fold broke (the strip was inside «+12»). The gap between is
  the desk's own width, empty because the middle's unused strips are folded. ADR 0198 says so.

### The board's last two «Select» rows, and the matrix's frozen heads (2026-12-23)

- **«Same colour» and «Invert selection»** (board W15) are actions now: `select-same-color`
  and `invert-selection` (`Action::SelectSameColor`, `Action::InvertSelection`, Edit
  category, both named in the palette in English and Spanish; `src/select_more.rs`). They act
  where Select all acts. In the arrangement that means every clip; in the piano roll, the
  edited clip's notes; in the pitch editor (an audio clip), its notes. «Same colour» matches
  what is painted:
  - a clip's colour is its own or, unset, its track's;
  - a note has a colour only in the drum grid, where its row wears its family's
    (ADR 0185);
  - the melodic roll paints every note in the clip's one hue, so the row is off there and
    the action says why on the status line.

  Selection stays the view's, as Select all's is: no command and no undo step. The rows
  appear in four menus:
  - the Edit menu's «Select» section, as the board orders it (All · Same colour · Invert);
  - the clip's right-click menu (*Select the same colour*);
  - the empty timeline's right-click menu (*Invert the selection*);
  - the roll's and the drum grid's «⋯» menus.

  Neither action has a key; both are reached through the menus and the palette. The keymap
  has one binding per chord across all views, and the conventional chords are taken:
  - Ctrl+I stays the session view's *Insert scene*, which is Ableton's own chord for it.
  - Ctrl+Shift+I (Photoshop's «invert selection») is *Pick an element to recolour*.

  Board W15 (`tools/design/r51window/menu51.py`, `menus-A-*.png`) now shows the chords the
  app uses: Duplicar Ctrl+B (the default keymap's, FL's), and no chord on «Invertir
  selección» or «Seguir el cursor».

  Tests:
  - `select_more_e2e`: a clip is right-clicked, then the timeline, then the Edit menu is
    opened, all through the assembled window;
  - `drum_look::the_drum_grids_menu_selects_a_family_and_inverts_it`;
  - `drum_look::the_melodic_roll_has_no_colours_to_match`.
- **The matrix in a short pane.** The column heads and the row heads were already frozen: the
  body scrolls under both. The corner, though, always read «Mixer strips», so a short pane
  scrolled down to the tracks named a block no longer seen. The corner's title now names the
  block at the body's top (`Geometry::tracks_on_top`: «Tracks» once the band between the
  blocks has scrolled under the column heads).
  `panels51_e2e::the_matrix_heads_stay_put_in_a_short_pane` checks this with a
  1 600 × 560 window, 80 buses and 12 tracks:
  - scrolled down, the column names and their rect stay where they were and the corner reads
    «Tracks»;
  - scrolled sideways (Shift and the wheel), the row names stay where they were;
  - back at the top, the corner reads «Mixer strips» again.
- **«Imán ›» as board W15 draws it.** It is a submenu now, FL's Snap menu. The page turns
  in place, as View's *Panels ▸* does, and opens fresh on the first page each time. On it:
  - ‹ Back;
  - the magnet's switch, with its lit icon and the same action as before;
  - the toolbar's grid list itself (`arrangement::tools::grid_rows`, one source for the
    toolbar's menu and this page): the six values, Triplets with its key, Follow the zoom;
  - «Sin ajuste», the toolbar field's word for the magnet off.

  A grid picked here does what the toolbar's does (`tools::pick_grid`: the value set, the
  magnet on). Tests:
  - `select_more_e2e::the_edit_menus_snap_page_picks_the_toolbars_grid`: Edit → Snap → 1/8,
    the toolbar reads 1/8 and the switch is unchanged; then No snap and the switch, as
    clicks through the window;
  - `keyboard_reach::the_edit_menus_snap_page_is_walked_and_chosen_from_the_keyboard`: the
    row lit with the arrows, Enter turns the page, its 11 rows walked, Enter on 1/8.
