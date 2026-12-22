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
| Jacks | 2.2-pt discs | round 48's port dots | the cable band's ports, unchanged |
| Compact docked head | the number band alone | where the desk is tall, the icon and the name up the strip | round 48's declared difference, unchanged |
| Sections | name only | name and length | the length was in round 48's v2; now 11 pt |
| Loop off | not drawn | the quiet 5-pt band | it must be findable to switch on |
| Playhead while playing | the tab | the tab, and round 48's hollow cap where play started | that cap is a function |
| Rack foot | «+» at 72, words at 100 | «+» at the plates' edge − 30, words beside it | the app's columns |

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
count. **The whole window, playing, allocates 8 more a frame**: the playhead's tab writes its
place, and its words change while the song plays (as the clock's do). Bytes a frame: desk 40 →
45 KB, window 234 → 244 KB. Every counted budget holds.

## Score and what is still open

| Screen | Score | Why not 10 |
|---|---|---|
| 1 · Mixer, Wide and Master | **9.5** | The jacks are round 48's small port dots, not the board's 2.2-pt discs (the cable band owns them); the minor ticks read at 2:1 where the board's are fainter. |
| 1b · Mixer, Compact, docked | **9** | Where the desk is tall the head keeps round 48's icon and name up the strip (declared then); the «+» after the strips is round 48's small one, not the board's 28-pt box. |
| 2 · Arrangement | **9.5** | The tab's live words cost 8 allocations a frame while playing; the section chips keep their length. |
| 3 · Channel rack | **9.5** | The foot's «+» sits at the plates' edge less 30 pt, not the board's 72; on a narrow rack the drop words step down to «or drop a sound here». |

**Departures from the boards I would make, not built (for the coordinator):**

1. The docked desk's «+» as the board's 28-pt boxed key (it is round 48's small «+» today).
2. The jacks as the board's 2.2-pt discs in ink 3 at rest (they are the cable band's ports;
   the panels/cables owner should agree).
3. The playhead's tab without allocations: keep its galley while the sixteenth does not
   change.

**Choices made that the owner may want to see:**

- *Empty strips* when docked: never chosen means folded; Settings shows the choice the desk on
  screen follows, and a choice there applies docked and not. A user of rounds 48–50 who had
  picked *Show* on purpose sees the docked desk fold until he picks *Show* again (the old file
  cannot tell a choice from the default).
- The rack's steps: a settings file that held the old default (the accent) takes the
  channel's colour once; the accent picked again after that stays.

## Commits

`277254935`, `69ea89e03`, `c86ee5c5f` (goldens), `49d049824`, `4775b3fbb`, and this report's.
