# Round 43, polish — the builder's report

Branch `r43/polish` (worktree `F:\projects\daw-r43\polish`), beside Tympanum's session. The
owner's bar (2026-11-28): beat FL Studio, Bitwig, Studio One and Logic Pro beyond dispute in
looks and finish, with parts made by hand. Phase 1 is the audit
(`docs/round43/polish-audit.md`, 20 findings); he approved it whole (*"Apruebo todo"*) and,
shown the first trial of delivery A, its direction (*"sigue así, me gusta la dirección"*).

Every picture is the CPU renderer's (`examples/shoot_polish`); nothing here has been seen on
a real screen yet. Tympanum's files were not touched.

## Delivery A.1 — the night room in planes (findings 1 and 4)

**What changed** (ADR 0111 §14): Slate Lapis Night's surfaces, wells and lines, written in
`theme_slate_lapis.rs`. The room was Slate's ladder at Slate's luminance, nine surfaces of
the window inside 1.13:1. It is now four planes of the lapis's hue —

| Plane | Before | After | To the next |
|---|---|---|---|
| lanes and wells (sunken) | `#0c204c` (the panel's) | `#071331`, wells `#061332` | 1.22:1 |
| the panel | `#0c204c` | `#112452` | 1.27:1 |
| bars, headers, strips, cards | `#13295d` | `#1e356a` | 1.33:1 |
| raised (menus, a selected strip) | `#1a336d` | `#2d4786` | — |

— with the grid's three weights on the darker lanes, and the inks and the metal a step
lighter so they read on the risen planes as before: the labels' ink 4.2 → 6.1:1 on the
panel and 3.4–3.7 → 4.7:1 on a strip (measured on the pictures: the inspector's labels
5.85:1, a strip's scale 4.67:1, "4 routes" 4.73:1); the secondary ink `#b6c0cf`; the fader
cap and the knob's rim 3.1–3.2:1 on a strip. One view rule with it: a dark theme's track
stripe is held at 1.9:1 on its header (no other shipped theme moves; Slate Lapis Night's
violet stripe would have fallen to 1.7:1).

**What the 24-theme tests said on the way**, each answered in the tokens rather than
waived: record's red at 4.46:1 on the first panel tried (the panel came down a hair),
automation's violet at 4.47:1 on a strip (the bar too), Tympanum's accent at 4.33:1 on a
card's title, the secondary ink at 4.05:1 on a hovered chip of Tympanum's stage, the fader
cap at 2.31:1 and the knob's rim at 2.94:1 on the lighter strip, the violet stripe at
1.69:1.

**Pictures**: `docs/round43/polish/a1-window.png`, `a1-mixer.png`, `a1-detail.png` (before
above, after below).

**Tests run** (Windows, through `tools/build/slot.sh`): the library's theme, token,
legibility and skin tests (87, among them `theme_slate_lapis::tests`,
`views::arrangement::legibility` over every theme, every unit skin's contrast in every
theme, Tympanum's stage overlays); the integration tests `themes39`, `slate_lapis_e2e`,
`slate_e2e`, `themes_e2e`, `theme_roundtrip`, `theme_follows_os_e2e`, `appearance_look`,
`final_look`, `kit_tokens`, `kit_gallery`, `slate_window_golden`, `theme_gradients`,
`menus_opaque_themes`, `themes_whole_words`, `owner_look_e2e`, `mixer_desk`, `arrange_e2e`,
`el_views_e2e`, `mixer39_e2e`, `topbar` — all green; Slate's golden windows did not move.
**Not run yet**: the whole cantus-ui suite and the Linux check (Tympanum's suite held the
machine; they come before this branch is offered for merging).

**Left open by A.1, on purpose**
- Slate Lapis **Paper** kept the old rule; see *The light theme, measured* and A.1b below
  (what this line first said of it — that its bars and wells already stepped enough — was an
  impression from one picture, and the measurements said otherwise).
- The quiet ink (the views' ink 4: a strip's default route, an empty slot's "+") still
  measures 2.0:1. It is spent on text and on marks alike in 88 places and feeds the meters'
  grooves; it goes with the mixer's desk (delivery D), text to ink 3 and marks to 3:1.
- The fader's drawing, the track keys, the empty strips: deliveries C and D.

## Delivery B.1 — the lane veil lifted (finding 2, first step)

`editor.track_veil` in Slate Lapis Night 150 → 64 (`NIGHT_VEIL`; ADR 0111 §14). A clip's
body now carries its track's hue — the kick's brown, the hats' olive, the percussion's
burgundy, the pluck's green, the lead's plum — where every clip was one grey-navy. At 32
the legibility test put a selected clip's outline at 2.92:1 on the lightest body; 64 holds
3:1. Picture: `docs/round43/polish/b1-clips.png` (the audit, A.1, B.1).

**Honestly small.** The token was the cheap half. The rest of the greyness is the painter's
(`views/arrangement_paint.rs`): a dark body is 55 % lane whatever the theme, and the notes
are a near-white with a third of the text's colour. What B.2 needs, found while reading it:

- the body's share of lane as the theme's choice (a dark theme that lifts its veil keeps
  more of its colour; every other shipped theme — veil 130–160, or none in the classic and
  high-contrast families — must not move by a pixel);
- the notes in a light tone *of the track's hue*, drum hits sized by velocity;
- a selected clip that keeps its colour: today its body goes through the lapis tint × 1.5
  and its outline is the lapis itself, which is what limits how light a body may be (the
  3:1 above). A brighter outline (`brand_bright`, 3.8:1 on the lightest body tried) frees
  the body;
- the name: a clip whose name repeats the clip above it draws no title bar **by design**
  (round 37, "a song's sections read once across the tracks") — not the defect the audit
  took it for. A 3-px band of the track's colour on those clips would carry the colour
  without repeating the word.

Tests: the library's 87 theme, token, legibility and skin tests, and `slate_lapis_e2e`,
`arrange_e2e`, `lo_arrange_e2e`, `el_views_e2e`, `final_look`, `kit_tokens`,
`appearance_look`, `themes39`, `slate_window_golden` — green with the veil at 64; clippy
`-D warnings` on the library and the example.

## Delivery B.2 — clips in colour (finding 2)

The owner was shown four strengths (`b1` and three of this) and chose the third: *"me gusta
la tercera"* — 17.5 % lane in a body.

- **A theme says how its clips are drawn**: `kit::system::System::clips`, `Veiled` (every
  theme until now; a theme file from before; a user's theme) or `Coloured`. Slate Lapis
  Night is `System::SLATE_COLOURED`. The field is new in the theme file; absent, it reads
  as `Veiled`.
- **Where clips are in colour** (`views::clips_chrome`): the painter mixes less lane into a
  body as the theme's veil lifts (`lane_share`: 17.5 % at Night's veil of 32; a veiled dark
  theme's body stays 55 % lane); a selected clip keeps its hue under a lighter tint
  (`selected_tint` 0.6 for 1.5) and is outlined in the accent's bright tone
  (`selected_edge`), 3:1 and more on the lightest body.
- **Measured** (`views::arrangement::legibility`): two tracks' bodies at rest 1.9 → 7.8
  apart (CIELAB ΔE); the notes 4.3:1 on their body; the selected clip's outline over 3:1.

**A wrong turn, caught by its own test.** The first cut read "in colour" off the veil's
strength (under 128 of 255). `colour_tests` failed on the classic Cantus Night, whose veil
is 50 — and a user may set any. Hence the explicit flag.

**Pictures**: `docs/round43/polish/b2-clips.png`, `b2-window.png`. Controls shot beside
them (Slate Night, the classic Cantus Night) are unchanged; what holds that is
`slate_window_golden` (Slate, to the pixel) and `colour_tests` (every other preset's and
every classic theme's lane share, tint and outline), not the pictures.

**Tests**: the library's 132 around themes, tokens, legibility, skins, clips, system,
settings and appearance; `slate_lapis_e2e`, `slate_e2e`, `themes_e2e`, `theme_roundtrip`,
`theme_follows_os_e2e`, `arrange_e2e`, `lo_arrange_e2e`, `el_views_e2e`, `final_look`,
`kit_tokens`, `kit_gallery`, `appearance_look`, `appearance_settings_e2e`, `themes39`,
`slate_window_golden`, `owner_look_e2e`, `themes_whole_words` — green on Windows.

**Next in B** (the owner, the same day: *"sigue con las notas en color, puedes hacerlo
configurable para el user? así él puede escoger pero la tercera por default"*): the notes
in a light tone of their track's hue, and the strength as the user's choice in Settings ▸
Appearance, the third by default.

## Delivery B.3 — the notes in their track's hue, and the strength as the user's choice

- **Notes** (`views/arrangement_paint.rs::note_ink_full`): where clips are in colour, a
  pastel of the track's hue (HSL lightness 0.80, half as much colour again as the body's),
  held at 3.2:1 on the body under them. The first cut lightened the body's colour by a
  step, as the veiled notes are made, and the picture showed them as white as before: the
  hue had washed out.
- **Settings ▸ Appearance ▸ Layout and controls, *Clip colour (dark themes)***
  (`views/owner_look.rs`, `look.clips` in `settings.json`): *The theme's own* (default),
  *Soft*, *Medium*, *Vivid*. A chosen strength puts every dark theme's clips in colour;
  light themes do not change. Strings in both locales (`owner_look.clips*`).
- **A selected clip's outline** where clips are in colour is the text's colour. The
  accent's bright tone held 3:1 at Medium; the new test over every dark theme × every
  strength put it at 2.58–2.82:1 on four themes' bodies at Vivid.
- `shoot_polish --clips=soft|medium|vivid` shoots a strength.

**Tests added**: in `views::arrangement::legibility`,
`every_dark_theme_stays_legible_at_every_clip_colour_the_user_may_choose`; in
`views::clips_chrome::colour_tests`,
`the_user_s_clip_colour_reaches_every_dark_theme_and_no_light_one`; `owner_look`'s defaults
and round trip; in `tests/owner_look_e2e.rs`,
`clips_wear_their_tracks_colour_as_strongly_as_the_setting_says`
(through `assemble`: the word clicked on Settings ▸ Appearance, the body painted at the
theme's own, Vivid and Soft, kept across a restart).

## The light theme, measured (no build: F: was at 9–10 GB free)

Slate Lapis Paper is what a fresh install on a light system opens in (ADR 0111 §12), and
the audit looked only at Night. Shot with the example already built (`--paper`), measured
with `tools/polish/contrast.py`:

- **The same flat room.** Status bar, lanes, inspector and desk `#f3f6ff`, empty strip
  `#ebf0ff`, track header `#e7edff`, top bar and strips `#e1e8ff`, insert wells `#dae2ff`:
  **1.19:1** from the lightest to the darkest, no neighbours past 1.05:1.
- **The small text is worse than Night's was.** The labels' ink (`#506fd3`): the
  inspector's labels 3.29:1, its kind 2.80:1, a strip's scale 3.12:1 and routes 3.24:1, a
  compact strip's number 3.13:1; a track's instrument 3.99:1, an insert's name 3.97:1; an
  empty slot's "+" 1.60:1. Text needs 4.5:1.
- **What it already has**: the clips wear their track's colours (a light theme's body is a
  quarter lane), and the notes are dark tones of them.

**Trial 1** (tokens only, through `shoot_polish --paper --tok=`; the tokens are in
`docs/round43/polish/paper-trial1.tok`, the picture `paper-trial1.png`): lanes near white
(`#f8faff`), the panel `#e8edfb`, bars and strips `#d3daf2`, wells `#bfc9ea`, the labels'
ink `#3554b8`. It gives the planes (bars 1.19:1 from the panel, wells 1.18:1 under their
bar) and lifts the labels to 3.9–4.3:1 — **not yet 4.5:1**, and the darker bars put the
secondary ink at 4.35:1 on a strip and an insert's name at 3.5:1. So Paper's inks must go
darker with its bars, as Night's went lighter with its own; and the room turned greyer
than "paper" should be. It is a trial to be judged and redone, not a delivery: nothing of
it is in the theme file, and it has not been through a test.


## The whole cantus-ui suite on r43/polish (2026-11-28)

Run alone on the machine (the Tympanum session had stopped its own and freed the disk; the
integrator had nothing running), through `tools/build/slot.sh` with
`tools/test/ui-batches.sh 20` — the library, then the integration tests in batches of 20,
each batch deleted after it — on `d51f7dfa5` (A.1, B.1, B.2, B.3 and the documents after
them): **418 test binaries, 3 157 passed, 0 failed, 60 ignored**. Every binary that started
reported a result; none was refused by Windows for its name. F: stayed at 74-76 GB free.

**The Linux check in WSL** (`tools/wsl/guarded.sh r43/polish clippy`, then `test`, on
`9702b9bc2`, alone in the WSL slot): clippy `-D warnings` clean, and clean again without the
plug-ins' editor; the workspace test **8 659 passed, 1 failed, 225 ignored**. The failure:
`owner_look_e2e::the_mixers_right_dock_sits_at_the_edge_or_after_the_last_strip`, line 470
— after a restart the mixer's dock setting read back as the default (`Edge`) though it had
been chosen and asserted a frame before. Run again in the same WSL clone, its binary three
times whole (`--test-threads=1`) and the test once alone: **4 of 4 green**. Not explained:
the settings are written synchronously (`Settings::save`, a plain `fs::write`), and this
round did not touch the dock or the settings' writing (it added `look.clips` beside it, and
its own restart test of that field passed in the same run). A non-atomic write read back
while another writer of `settings.json` is still running would give exactly this; no such
writer was found in the time spent. Recorded for the next full Linux run; if it fails
again, the first step is to make `Settings::save` write a temporary file and rename it.
`cargo fmt --all -- --check` on Linux was not part of this run.

## Delivery A.1b — Paper's planes (findings 1 and 4 in the light theme)

Trial 1 read as grey and left the labels under 4.5:1; trial 2 kept the paper white but the
labels at 3.9-4.1:1; **trial 3** (`paper-trial3.tok`) is written into
`theme_slate_lapis.rs`: lanes `#f8faff`, panel `#edf1fc`, bars and strips `#dbe2f7`, wells
`#c8d1ef` (1.08, 1.15, 1.17:1 apart), the labels' ink `#2a48a9`, the secondary ink
`#36424f`, the second readout gold `#725304`. Measured on trial 3's pictures: a strip's
routes 5.0:1, its scale 4.8:1, the inspector's labels 5.0:1, a track's instrument 5.7:1, a
compact strip's number 4.8:1, an insert's name 4.9:1 (they were 2.8-4.0:1). Still under:
the inspector's kind ("Clip", 4.15:1, a mixed ink of the view's) and an empty slot's "+"
(1.9:1, ink 4, delivery D).

The 24-theme gates found three more inks the darker bars and cards left short:
automation's violet (4.28:1 on a strip), modulation's rose (4.27:1) and the source hue on a
card's title (4.35:1); each is now a step deeper (`#6c3dce`, `#9f3277`, `#275bac`, 4.8-5.1:1).

Tests: `the_paper_room_is_planes_a_glance_apart_in_the_lapis_s_hue` replaces the two tests
that held Paper to Slate Paper's luminance (the rule of round 40, which no written room
follows now); the library's 134 around themes, tokens, legibility, skins, clips, system,
settings and appearance are green, and 22 integration binaries (131 tests: the 24-theme
gates, `slate_lapis_e2e`, `slate_window_golden`, `theme_follows_os_e2e`, `owner_look_e2e`,
the views' e2e tests); clippy `-D warnings`. Measured on the pictures after
(`polish-shots/a1b`): routes 5.0:1, scale 4.8:1, inspector labels 5.0:1, a track's
instrument 5.7:1, a compact strip's number 4.8:1. Pictures: `docs/round43/polish/a1b-*.png`.

## Delivery F.1 — an effect's editor fits the screen (the sweep's first finding)

`docs/round43/polish-sweep.md`, impact 5: at the interface's 200 % on a 1080p screen
(960 × 540 points) an editor at its chosen scale ran off the screen and its controls could
not be reached (Comprimo 1260 × 780, Tabula 1360 × 860 at 100 %). Now
`kit::shell::Shell::fit_within` shows a window at the largest scale that fits the workspace
(under the top bar, over the status line), never under 60 % of its size on the screen's
pixels (`MIN_FIT`), and `views::fx::open_window_sized` keeps a window shrunk to fit wholly
inside the workspace. The scale chosen on the ⤢ menu is kept (`Shell::chosen_scale`, the
menu's tick) and comes back when the room does. Instruments' windows are not changed here
(their 200 % problem is the bands squeezing the body, another finding).

Picture: `docs/round43/polish/fit-200.png` (Comprimo and the Delay in Spanish at 200 %,
before and after). Tests: `tests/editors_fit_screen.rs` through `assemble` — seven editors
(the largest, the two with windows of their own, a plain one) on a 1080p screen at the
system's 200 %, at 100 % with the user's zoom to 200 %, and on a 1366 × 768 laptop at
125 %: inside the workspace, as large as it allows, the choice untouched; and an editor
that fits shows at its chosen scale, 200 % chosen shrinks to fit and is kept. 26 editor and
window test binaries (134 tests: every `fx_*` with a window, `fxa/b/c/d_whole`, `tabula_e2e`,
`arca_e2e`, `delay_window_e2e`, `editor_windows_e2e`, `menus_at_scale`, `picker_warm`…) and
the library's shell and effect tests green; clippy `-D warnings`.

## Delivery F.2 — a unit's skin wears the whole room (the sweep, impact 4)

`docs/round43/polish-sweep.md`: the theme's lapis blue showed through every unit's own face
— a chosen segment, a meter's well, a display's grid, the unit suffixes (`dB`, `ms`, `Hz`)
— blue on Terminus's maroon, Nitor's plum, Culmen's olive. `kit::skin::Skin::tokens` tinted
only the panels, the cards, the wells and the knobs; it now tints the rest of the room an
editor paints with: the bars and strips, a menu's sheet and a chosen segment (`menu`,
`menu_band`), the displays' grids, the wells' edges and lips, the lanes, the steps, the
outlines and the unit suffixes' ink (`placeholder`). As before, the hue moves and the
luminance stays, so every contrast the theme holds still holds; a skin without a surface
tint (Libra) is unchanged.

Picture: `docs/round43/polish/skin-tint.png` (Terminus, Nitor, Libra before and after).
Tests: the whole library (648) and 28 binaries of skins, faces and editors (`skins*`,
`inst_faces`, `kit_gallery` — its golden images did not move —, `final_look`,
`fxa/b/c/d_whole`, `r41_whole`, `tabula_e2e`, `arca_e2e`, `caelum_e2e`, the `fx_*` with
windows, `editors_fit_screen`): 112 tests green; clippy `-D warnings`.

Left from the same finding: the A|B key and the history display's ground keep theme
colours that are not in the tinted list (the accent's own tones, and a display ground of
its own); they want the accent's tones derived from the skin, which moves the floor's
promises and is a change of its own.

## Delivery F.3 — menus: shortcuts that read, disabled rows that stay legible

The second sweep (a skeptic's addition) found a regression of A.1: on the raised sheet, now a
plane lighter, Edit ▸ *Redo* (disabled) read at **1.32:1** (1.50:1 before), and every
shortcut at 3.3-3.6:1 — under the text floor. `kit::menu_slate` (the recessed families'
menus, every round-39 theme): a disabled row is held at **2.6:1** on its sheet
(`DISABLED_ROW`, `ensure_contrast` from the theme's `disabled`: off, still legible, so its
key is still learnt, as the module promises); shortcuts are in ink 2 (`text_dim`), and on a
hovered row in the row's own hovered ink. Measured on the pictures: *Redo* 2.65:1, *Ctrl+C*
4.85:1, the hovered row's *Ctrl+X* 5.92:1.

Picture: `docs/round43/polish/menu-rows.png`. Tests: `kit::menu_slate::row_ink_tests` over
every preset (a shortcut at 4.5:1 on the sheet, a disabled row at 2.6:1 and weaker than an
enabled one); the menu binaries (`menus_at_scale`, `menus_audit`, `menus_in_window`,
`menus_opaque_themes`, `mixer_menu_sheet`, `start_menu_whole`, `topbar_menus_sizes`), the
kit gallery (its menu images within tolerance), `final_look`, `topbar`: green; clippy.

## Delivery F.4 — the picker's header folds instead of overlapping

The second sweep: under about 1 000 points (a 1080p screen at 200 %, a laptop, a picker
docked narrow) the search field was floored at 160 points and laid over the sort's first
segment — *Curated* / *Selección* disappeared, in English and in Spanish. The header now
folds in order (`views::picker_layout::HeadFit`): the title column 300 → 200 points, the
tile-size switch away (the size stays as set), the sort 320 → 240, the title 140; the
search takes only what is left (`MIN_SEARCH` 200 points where the header allows).

Picture: `docs/round43/polish/picker-header.png`. Tests: `tests/picker_header_fits.rs`
through `assemble`, in English and Spanish on five screens (1080p at 100 % and 200 %, the
user's zoom to 200 %, 1366 × 768 at 125 %, 1280 × 720): no part over another, everything
inside the panel, the search at least 120 points, the size switch kept on a wide screen.
`picker`, `picker_warm`, `picker_context_e2e`, `links_picker`, `links_picker_big` and the
library's picker tests green; clippy.

## Delivery F.5 — the session view draws a clip as the arrangement does

A skeptic of the second sweep: after B.2 the session view still painted its clips with
round 39's rule (55 % lane at night), while the arrangement had them in colour — the same
clip changed colour on Tab. `views::session_paint::slot_clip` now takes the arrangement's
body (`clips_chrome::body`) and the notes' pastel (`clips_chrome::note_tone`, shared with
`arrangement_paint`) wherever the clips are in colour (Slate Lapis Night, or the user's
*Clip colour*); a veiled theme keeps the session's own rule. Test:
`views::session::tests::a_slots_clip_is_painted_as_the_arrangements_where_clips_are_in_colour`;
the session binaries (`session_play*`, `session_rec_audio`, `session_view`), the
arrangement's e2e tests and `slate_window_golden` green.

## Delivery U.1 — an exact value typed into any knob (the sweep's first usability finding)

Only Cantus's own effects took a typed value; an instrument's knob, a macro or any other
kit knob did not, and the hint bar's "can be typed" mark said they did. Now every kit knob
(`kit::widgets::Param`) offers *Type a value…* in its menu (where it has one), and a
**Ctrl+click** (⌘ on a Mac) opens a field over its readout on every knob and every effect
cell. The number is read back through the knob's own readout (`kit::typed_value`): the
value whose readout reads as the number typed, by bisection over the travel, in the
middle of what rounds to it — so `35`, `35 %`, `1.2k`, `−6` or `0.25 s` into a millisecond
knob all land where they read; past an end, the end; a readout that is no number (a pan's
`C`) takes none. Steps snap; Enter sets, Esc leaves, and the change is one undo step. The
field opens on the pass after the click (in the click's own pass that click took the
keyboard straight back — what the first try of the e2e test showed).

Not yet: the mixer's own controls (the fader, the pan and width knobs of a strip, the
send knobs) and the inspector's value bars are not kit knobs and still take no typing;
they are the next step of the same finding (the desk's: U.2).

Tests: `kit::typed_value::tests` (percent, a logarithmic frequency in Hz and kHz,
decibels with the typographer's minus, seconds into milliseconds, a word readout);
`tests/typed_values_e2e.rs` through `assemble` (Ctrl+click on Calor's first macro, "35",
Enter → 35 %, its readout says so; Esc changes nothing; Ctrl+Z gives the old value back);
the whole library (657) and 71 binaries of instruments, effects, gestures and text fields
(497 tests) green; clippy `-D warnings` over the library and its tests.

## Delivery U.2 — typed values on the mixer's own controls

The desk's controls are its own, not kit knobs, so U.1 did not reach them. Now a
**Ctrl+click** (⌘ on a Mac) types a value into each of them, the field opening on the pass
after the click as U.1's does (`mixer_strip::desk_typed`, over
`fx::controls::typed_words`, which hands back the words for a control that reads its own):

- **The fader** of a strip and of the master: a field over the cap, prefilled with its
  level (`−6.0 dB`); `-6`, `−12.5 dB` or `0` set it, clamped to the gain range. A
  Ctrl+click on the groove types; it no longer jumps the cap to the click.
- **Pan and balance:** read as the knob's readout writes them — `L30`, `30 L`, `R15`, `C`;
  a bare number is to the right, a minus to the left (`parse_pan`).
- **Width:** per cent, `150` is 150 %.
- **Send levels:** in dB, `-inf`, `−∞` or `off` silences, and a send stops at 0 dB
  (`parse_send`). In Wide and Large a Ctrl+click on a send's *name* still selects the strip
  it feeds (round 39); on its *knob* it types. Compact's open knob types too.

Enter sets, Esc leaves, each typed value is one undo step (the merge is closed at once).

Looked at (`CANTUS_PATHS_SHOTS`, Paper): the pan's field sits under its knob over the M/S
pill, the fader's on the cap, prefilled and selected; both wider than a Compact strip, as
a field must be to hold `−12.5 dB`, and drawn above the desk.

Not yet: the inspector's value bars (U.3), and *Type a value…* in the desk controls' menus
(their right-click is the route's or the strip's menu; the Ctrl+click is the way in).

Tests: `mixer_strip::typed_tests` (every way a pan and a send level may be written);
`tests/typed_values_e2e.rs` through `assemble` — a strip's pan (`L30`, `15`, Esc), its fader
(`-6`, `−12.5 dB`, a Ctrl+click on the groove moves nothing), its width where the desk shows
it, four undo steps back to the start; a send in Wide (`-6`, `-inf`, `+3` → unity; the name
still goes to the return; three undo steps). The library (655) and 20 binaries of the
mixer, its controllers and learn (341 tests) green; clippy `-D warnings` clean.

## Delivery U.3 — typed values in the inspector

The inspector's value rows (a track's level and pan, an instrument's parameters, a note
effect's, a modulator's, warp's, a pad's…) all pass through `Sheet::value`, and now each
takes a typed value: a **Ctrl+click** (⌘ on a Mac), or **Type a value…** in the row's
right-click menu (beside *Create automation clip* and *Modulate…*), opens a field exactly
over the row's bar, prefilled with its readout and selected. The words are read back
through the row's own readout (`kit::typed_value::read_typed`): a pan's `L25`/`C`/`R10`
where it reads as a pan, `-inf` or `−∞` as the bottom, else the number in the readout's
unit, found by `value_for` as U.1's knobs are (`2k` into a cutoff, `−9.5` into a level).
Stepped rows round. The two rows that draw their own way take it too: a send's level
(`send_level`, in dB, at most unity) and the cells of an effect's mini editor.

Shared with U.2 now: `fx::controls::typed_after_ask` (the field opened on the pass after
a Ctrl+click or a menu's `ask_typing`) writes the current readout only when the field
opens, so a still frame still allocates nothing (`tests/inspector.rs` holds it); the pan
and send readers moved to `kit::typed_value` (`pan`, `send_level`), the desk calls them.

Looked at (`CANTUS_PATHS_SHOTS`, Paper): the field sits exactly on *Track level*'s bar,
the label beside it untouched.

Tests: `kit::typed_value::tests::a_rows_reading_takes_pans_silence_and_numbers`;
`tests/typed_values_e2e.rs` — the inspector's *Track level* by Ctrl+click (`-9.5`), *Track
pan* by its menu's *Type a value…* (`L25`), Esc changes nothing, two undo steps back. The library and 41 binaries of the inspector, modulators, automation, learn,
controllers, note effects, warp, recording, freeze and the mixer (1 264 tests) green,
`tests/inspector.rs`'s still-frame allocation count included; clippy `-D warnings` clean.

## Delivery F.6 — one rule for an audio track (the sweep: stem tracks showed a synth)

A loop dropped on the arrangement, a bounce and every stem make a track with no input,
audio clips and the default synth. Its header said *Audio · Perc loop* (the header's
rule: every clip audio), while the inspector — whose rule wanted an input — showed
Firmus's oscillators and filter, and a double-click on its header opened a synth nobody
plays. Now one rule, `record_session::is_audio_track`, and the header reads it too: no note
clips, and an input, or clips all audio with the untouched default instrument. A track
whose instrument the user chose, or that holds notes, stays an instrument track. ADR 0025
§3 says so.

Tests: `tests/audio_track_rule_e2e.rs` through `assemble` — a WAV dropped from the system
on the arrangement's empty lanes (the rig now drops files as egui-winit hands them over,
`Rig::drop_files`) makes a track the rule calls audio; its header says *Audio*; its
inspector shows *Audio clip* and no *Oscillators*; opening its instrument opens no window.

## Delivery F.7 — a field's placeholder in the field's own size

An empty field's placeholder (*Artist*, *Album*, *Year* in the export dialog's tags; every
search box) was drawn in egui's default size, about 14 px against a 12-px value: an empty
form looked louder than a filled one. `kit::field` now gives the placeholder the field's own
font. The oversized line had also been what stretched the text edit to the whole well: in
the field's own font the edit (and its focus ring) fell 0.6 pt short of it
(`links_picker`'s filter test caught it), so its bottom margin now fills the well — the
text where it was. Tests: `kit::field::tests::a_placeholder_stands_as_tall_as_the_value_it_stands_for`,
`links_picker::the_filter_field_is_one_frame_with_its_text_inset`.

*Also fixed:* F.4's `tests/picker_header_fits.rs` set the language for the whole process
(`i18n::set_locale`), which `locale_isolation` forbids (it once made another test's English
come out Spanish); it now sets its own thread's. The suite that ran before F.4 could not
see it.

## Delivery W.1 — one Spanish word per concept

The Spanish interface called a mixer strip *canal*, *franja* and *tira*, and a preset
*preset* and *preajuste*. Now a strip is a *canal* and a preset a *preset* everywhere (36 and
17 strings; the articles and adjectives follow the gender: *el canal*, *los canales
seleccionados*), Calor's *Init (calibrated)* is *Init* as every other instrument's first
preset, and the picker's tile sizes read *P · M · G* in Spanish. `locales/GLOSSARY.md`
holds the words, and `i18n::tests::spanish_says_one_word_per_concept` refuses the words it
sets aside (with the four keys where *franja* is not a strip named).

## Delivery D.1 — a device lands where it is let go (the sweep, impact 4)

The Devices panel says its rows can be dragged onto a track or a mixer slot, but only a
track's header read the drop. Now a device dragged out of the panel lands:

- on a **mixer strip's chain** — on an insert's row (Wide, Large) in that insert's place,
  anywhere else in the chain at its end; the master's too;
- on an **insert's tile in the inspector**, in its place, and on its **Add an effect** row;
- an **effect on a track's header**, on that track's strip (FL drops an effect on a mixer
  track the same way); an instrument there still swaps the track's;
- an **instrument (or a track template) on the empty lanes** below the last track: a new
  track at the end.

Each target is outlined in the selection colour while a device that fits hovers it (only
the row it would replace, on a chain), through one helper, `device_chrome::dropped`.

Two bugs the test found on the way, in the header's old drop: its name's letters are a
widget of their own over the header, and egui hands a drop only to the widget under the
pointer — an instrument let go on the name was lost; and the check of what was carried
called `dnd_release_payload`, which *takes* the payload. The header now listens on its name
too, and reads what is carried without taking it (`DragAndDrop::payload`).

Tests: `tests/device_drops_e2e.rs` through `assemble`, dragged with the pointer from the
Devices panel (its *Effects* and *Instruments* keys clicked as a user does): Tremor onto a
strip's chain (one more insert), Vibrans onto the first insert's row (in its place); Tremor
onto a header's name (on its strip), Vibrans onto the inspector's *Add an effect*, Anulus
onto the Tremor tile (in its place), Unda onto a header's name (the track's instrument);
Organum below the last track (a new track).

## Delivery C.1 — inserts copied between strips (the sweep, impact 4)

There was no way to copy an insert, a chain or a strip's effects to another strip; FL's
mixer saves a track's state, Bitwig and Ableton copy devices between tracks. Now:

- a strip's menu (and the master's) has **Copy chain** and **Paste inserts**;
- an insert's menu, in the mixer and in the inspector, has **Duplicate** (a copy right
  after it), **Copy insert**, **Copy chain** and **Paste inserts**.

A paste puts a copy of each copied insert at the end of the chain — of *every selected
strip* when the strip is one of them, as one undo step — with its settings, bypass, dry/wet
and key, each under an id of its own. A chain that would pass ten inserts takes what fits
and says so; a VCA takes none. Built on `InsertEffect` inside a `Batch` (`inserts_clip`):
no new command, so the undo fuzz already holds it. The copied inserts live in the app's
clipboard state, beside the notes', clips' and time's.

Tests: `tests/inserts_copy_e2e.rs` through `assemble` — strip 1's chain (Tremor; Vibrans
bypassed at 40 % dry/wet) copied by its menu; strips 2 and 3 selected by a click and a
Ctrl+click, *Paste inserts* in strip 2's menu: both get the chain at their end, settings,
bypass and dry/wet included, new ids; one Ctrl+Z takes both back; *Duplicate* on the first
insert's row puts a copy after it.

## Delivery C, part 1 — the desk's fader drawn by hand

*(The copy and paste of inserts above was committed as "C.1"; it is a usability delivery.
Delivery C proper — the audit's hand-drawn fader, knobs, keys and track headers — starts
here.)*

The owner's side-by-side with FL found the desk's fader cap a flat lozenge with two lines;
at the first drawing he asked for more detail and polish ("FL luce con más detalles y
pulido"). The cap is now `views::mixer_cap`, a machined block standing on the strip:

- a soft three-step shadow under it, a 1-px rim in the strip's edge;
- an upper face turned to the light (the theme's metal `fcap_*`, a specular line at its
  top edge, a band of gloss across it) and a lower face turned away (darker, the desk's
  light reflected near its foot, a dark lip under it);
- shaded across its width as a rounded body is: both sides fall into shade, a bright column
  stands left of centre;
- a sculpted seam: each face's edge catches the light and a raised rib between them holds
  the index;
- the index runs 3 pt past the cap on both sides (2 on Compact, where the meter is close),
  over the groove, outlined in the edge so it reads on any strip;
- on the chosen strip the index is the strip's colour (held at 3:1 on the metal) and the
  whole cap takes 40 % of it, as FL's cap does.

Its proportions changed too: as tall as wide or taller (Compact 14 × 18, Wide 18 × 24,
Large 22 × 24 inside its rim; were 16 × 10, 22 × 13, 26 × 14). The travel's overhang went
from 10 to 13 pt so the cap never reaches the row beside the fader at either end, and the
fader's shortest travel is 6 pt less (114, 106, 144) so a short desk keeps the rows it
kept. The groove is a slot cut into the strip (its left wall in shade, its right wall and
foot catching the light), no longer a flat bar.

Drawn once per size, colour and state into the layer atlas (ADR 0108 §2), so a desk of 64
faders is still 64 quads; every colour is a theme token or a mix of two. The caps the user
may choose in *Settings ▸ Appearance ▸ Faders* (Ivory, Metal) are unchanged.

Golden pictures re-blessed on purpose in this commit: `tests/golden/window/{arrangement,
mixer}-slate_{night,paper}.png` (the docked desk is in the arrangement's picture).

## Delivery C, part 2 — the kit's knobs machined; the desk's knobs larger

`kit::knob_slate`'s cap (every recessed-family knob that no unit skin draws itself: the
desk's, the inspector's, the plain kit knobs) is now built like a real knob, in the same
cached raster:

- a soft shadow in three steps instead of one disc;
- a skirt round a smaller top face (`TOP_FACE` = 74 % of the cap), lighter than the top so
  the two read as two parts, the top face's edge chamfered (a dark edge, the light caught
  along its upper half) — from a 6.5-px cap up;
- from a 15-px cap, the skirt knurled (fine ribs, those turned to the light lit, those
  turned away dark) and the top face turned on a lathe (faint rings);
- a spot of gloss at the top face's upper left;
- the pointer outlined in the rim, so it reads on the lit and the shaded side.

The desk's knobs are as large as their row holds, so their build shows (pan 7 → 9 on
Compact; pan 9 → 12 and width 7 → 9 on Wide; 11 → 14 and 9 → 11 on Large).

Said plainly to the owner with the pictures: the instruments' and effects' own knobs
(Calor, Aequalis…) barely change — their skins have drawn machined knobs since round 39
(`kit::skin::knobs`); this gives the same work to the knobs that had none.

## Delivery C, part 3 — the track headers

The headers were flat rows with M and S loose letters: now each is a panel lit from above
(a lighter top, a highlight along its top edge, its foot in shade); the track's colour
washes in from its tab across the first third (so a header and its clips — in colour now —
read as one track); the tab is 4 pt, lit from above, its inner edge in shade (was a flat
3-pt bar); M, S, record and automation sit in a recessed well always (half sunk at rest,
whole under the pointer, faint dividers between the keys), a key on is lit with its colour
lighter at the top; the meter sits in a recessed slot. Every colour a palette ink, a mix
or the kit's `shade` of the track's colour.

## Also fixed: one id for two receives in the inspector

A source keying two inserts of a strip (Kick keying a compressor and an EQ) gave the
inspector's two *Receives* rows one id; egui painted "First use / Second use of widget ID"
over them — in the audit's own Aequalis picture, so it predates this round. The row's id
holds the whole route now (`inspector_receives`). Test: `tests/inspector_ids_e2e.rs`
through `assemble` (both rows shown, no painted word says an id was used twice; it fails
with the old id).

## Delivery C, part 4 — the mixer's faders and knobs as settings (the owner chose)

The owner did not like the first hand-drawn cap ("No me gusta los fader, propón diseños
nuevos"). Four designs were drawn in Python at 8× on Slate Lapis Night's own colours and
shown beside FL (`fader_designs.py` in the session's scratch); he answered "hazlo
configurable y por default pon el de grafito". Then five knob designs the same way, and
"configurable, grafito con luz por default, y las sombras de la perilla como las de FL
Studio".

**Faders** — *Settings ▸ Appearance ▸ Faders* (`kit::fader::FaderCap`) now offers, for the
mixer's faders (the desk, the VCAs, the instruments' mixers), four designs drawn in
`views::mixer_cap` / `mixer_cap_designs`, each rasterised once per size, colour and state
into the atlas:

- **Graphite** (the default): matte graphite, its index a line of light in the accent — the
  strip's colour when chosen — glowing into the graphite round it and over the groove;
- **Console**: the polished chrome cap of the previous delivery (two faces, gloss and
  reflection, a sculpted seam, two fine ridges a side);
- **Studio**: a charcoal console cap with an insert in the track's colour on its top (the
  metal when the strip has none), a white index, ribs under it;
- **Lapis**: an octagon cut as a stone in the theme's blue, flecked and indexed in gold.

**Ivory** and **Metal** stay, and still dress the units' faders too; with the four new ones
a unit keeps its own look's cap. Files that said `Theme` (the old default) or `Classic`
(before round 37's third choice) read as Graphite. The caps are taller (Wide and Large
32 pt, Compact 22) inside a 17-pt overhang; the fader's shortest travel 14 pt less
(106, 98, 136) so a short desk keeps its rows.

**Knobs** — *Settings ▸ Appearance ▸ Mixer knobs* (`kit::knob_slate::DeskKnob`, stored with
the appearance): **Graphite** (the default: a graphite cap, the value's arc lit and
glowing), **Silver** (machined metal), **Console** (a dark knob with a cap insert in the
track's colour, a white pointer from its edge), **Lapis** (an octagonal stone, a gold pointer
and arc), **Flat** (the arc and a dot). Every design sits in FL's shadow: a soft dark halo
sinks the knob into the strip, its socket's lower lip catching the light. The desk names
its design before each knob (`knob_slate::desk_next`), so the kit's other knobs are
untouched; the knob still goes through the kit's painter, so its automation, modulation
and learn marks are drawn as before.

The rest of the desk in the same delivery: a key on is lit (a soft glow into the well, its
face lighter at the top, a highlight along its top edge); the meter's two bars sit in one
recessed well with their zones shown faintly at rest; each strip's colour washes down from
its head (low, as FL's coloured mixer); an empty strip's groove is only engraved and its
ghost cap an outline, so places for strips stay quieter than the strips in use.

Tests: `tests/fader_cap_e2e.rs` (all six fader choices, clicked in Settings, reach the
desk, the VCAs and an instrument's mixer in three looks and look different; kept after a
restart); `tests/desk_knobs_e2e.rs` (each knob design clicked in Settings draws the pan
knob differently, Graphite by default, kept after a restart);
`kit::appearance` round-trip (old `Theme`/`Classic` read as Graphite). Window goldens
re-blessed on purpose.

### C, part 5 — the calm room and the desk redrawn (2026-11-30)

Three design agents compared Cantus with FL Studio at the same scale (`docs/round43/look-plan.md`):
the gap was composition, not detail. What changed, each step shown to the owner as pictures:

- **The room** (ADR 0111 §15): *Slate Lapis Calm* the dark default (a light lapis, Lapis
  Night's luminance on every text plane, the deep lifted from the black); *Slate Lapis Grey*
  and *Slate Lapis Intense* (Lapis Night, the id kept) options; appearance file version 5.
- **One slab**: the strips butted, a 1-px joint between them, square bodies
  (`look::body`, `look::joint`); the wash and the head stripe retired for a strip with a
  colour.
- **The head a colour tile** (`strip::head_tile`): the user's colour at 55 % over the base
  (78 % chosen, 30 % muted), the number and the name kept at 4.5:1 on it.
- **The sphere knob** (`DeskKnob::Flat`, named *Sphere*, the default): a plain dark sphere
  in a socket's dish with FL's halo, a short light pointer, its value a **ring of light**
  round it (the owner: "una rueda de luz señalando el nivel"); its still parts one cached
  layer (`knob_slate::sphere_layer`). Wide shows the pan alone (r 13, its row 32); the
  width is Large's and the inspector's.
- **The silver cap** (`FaderCap::Metal`, the default on the desk): polished, its upper face
  lit, two engraved grooves, the strip's brightest neutral; **Mirror chrome**
  (`FaderCap::Chrome`) a seventh choice — a concave face, the room's dark across its middle,
  the index a line of the accent.
- **Keys**: polarity and swap, mute and solo are small raised keys of one family
  (`look::raised_key`, cached), M and S lit solid; Wide's mute–solo row 20, the polarity row
  20; the inserts' panel only under the pointer; empty strips show no ghost cap.

Held by: `theme_slate_lapis_calm::tests`; `slate_budget` (Slate Night under beta.13's
triangles, the keys and the sphere cached); `tests/fader_cap_e2e.rs` (seven caps, Chrome
kept after a restart); `tests/desk_knobs_e2e.rs` (the sphere by default); `mixer39_e2e`,
`mixer_desk`, `mixer_vca` (Wide's keys, the width in Large); the layout redline and the
288-pt docked desk keeping its rows.

Also in this delivery:

- **The arrangement** (the look plan, step 3): the track header a colour tile up to its
  meter (46 % of the track's colour over the surface, 62 % chosen, 22–30 % muted or
  silenced; its words held at 4.5:1 on it); a clip's notes larger (a melody fills 84 % of
  its body; bars 3–5 pt at the default and nearer zooms). The grid's lines stay lighter
  than the lanes: FL cuts darker ones at ~1.5:1, under the 3:1 every theme holds for a
  line one works by.
- **The tools' icons** (the owner: "muy finitos, se ven con dientes de sierra"): select,
  draw, slice, erase, mute and zoom redrawn as smooth paths on a 24-unit grid at every
  size, in place of set 2's 1-px stairs (`kit::icons` test: no `crispEdges`, edges
  part-covered, an eighth of the key inked).
- **The meter at rest** is its well alone (no tinted zones, no idle clip cell); a chosen
  strip is tinted lightly with a hairline of the accent round it, not flooded.
- **Fixed on the way**: the strip's menu had grown two rows (C.1's Copy chain and Paste)
  and pushed Merge back under a 900-high window's foot (`pad_user_strip_e2e`): they live
  at the head of *Add effect ▸* now. U.1's typed value built its unit and its field's rect
  on every idle frame of every knob (the Wavetable's editor at 1 634 allocations against
  1 560): built only while the field opens or is open (1 546).

## The plug-ins, unit by unit (2026-12-01)

The owner saw every unit three ways — its own skin, the house look, the house look with the
desk's sphere knob — and kept the skins: "me gusta que se sienta que cada uno tiene su
propia personalidad". So the skins stay the default and each one's detail is polished; the
house look (faces off) stays the calm option. Three review agents read the 71 skin shots
(Spanish, 100 %); what they found and was real is fixed here:

- **Lacquer** (Chorda, Spatium…): the sheen's edge, a hard line across the knobs' labels,
  fades out below a card's header; a header keeps its cut. The kit gallery's six lacquer
  goldens re-blessed in this commit (7.2 % of pixels at 1×, worst by 24 — only the fade).
- **Words**: `kit::text::upper` capitalises a label but keeps its units (dB, ms, Hz, cm/s…);
  the pedal and face captions use it. Modulation sources and macro names have words in
  Spanish (`mod.chip.*`, `macro.word.*`: Tecla, Azar, Rueda, Saturación, Dureza…), cached
  per frame (thread-local, cleared past 512) so no editor's allocation budget moves.
  "Sidechain" is "Cadena lateral" everywhere in Spanish; Whammy is "Pedal de tono" (a
  trademark kept out); decimal points in Vinculum and Vetus; short forms for Cedo,
  Comparatio, Loquax, Purus and Spatium's early reflections ("Nivel", "Tamaño").
- **On displays**: Comprimo's "Escala" in the display's dim ink; Exemplar's velocity marks
  and Gravis's frets and string names on a plate; Fervor's harmonic number inside the plot;
  Multiplex's mid/side words placed clear of every band centre; Latitudo's ring labels on
  the baseline; Porta's first time label skipped where it met the axis, its frequencies on a
  plate; Tonus's legend glyphs in the unit's hue and its words in the dim ink.
- **Cards**: Calor's and Organum's own titles carry the rule after them (`band::title_rule`).
- **The desk**: an empty place for the next strip is its quiet groove only (no ghost cap).

Still open from the reviews, in order: tags touching curves (Comparatio, Timeshaper, Vetus,
Shimmer/Caelum, Vibrans, Culmen, Deesser, Anulus, Arca), empty cards (Tremor, Concentus,
Nitor, Discrimen, Aula, Loquax, Enhancer), cryptic abbreviations (Culmen, Exemplar's zone
grid, Latitudo, Multiplex), Tabula/Fragor pedal labels off-centre, Fractus's grain labels,
Lenis's band pill, Translatio's title against Cambiar, Tonus's knob sizes, Rota's "Si",
disabled controls too faint (Tremor, Impetus, Concentus), Delay's dotted-note glyph.

Held by: the whole `cantus-ui` suite (426 targets green after the re-bless), `kit_gallery`,
the i18n test (every key in both locales), clippy `-D warnings`, rustfmt on each file.

## Measured again against FL Studio (2026-12-01)

Two blind judges (agents, one a product designer, one an art director) scored five pairs:
Cantus's CPU shots at 1920 × 1080 (English, Slate Lapis Calm, the house demo; `shoot_polish
mixer arrangement pianoroll rack dev-eq`) against the FL Studio 24 shots of 2026-11-04
(`research/ui/fl-look-2026-11/screenshots`, 1920 × 1020, the browser's licence banner masked
grey). Sides were mixed; the key stayed out of the judges' folder.

| View | Judge 1 (Cantus–FL) | Judge 2 (Cantus–FL) |
|---|---|---|
| Mixer | 7–6 | 7–6 |
| Arrangement | 7–5 | 7–5 |
| Piano roll | 7–4 | 7–4 |
| Channel rack | 7–4 | 7–4 |
| Parametric EQ | 8–5 | 8–6 |
| **Total** | **36–24** | **36–25** |

(4 November, the owner's side-by-side: FL 10, Cantus 2.)

**Not yet a win.** Both judges put the gap in layout, not in drawing: FL's shots float small
windows over a grey desktop beside an open browser, its piano roll shows an empty range and
its rack no steps. Judge 2: FL's single controls (mixer strips, insert rack, piano keys) are
"often finer". A fair rematch needs FL shot maximised, every view docked and full, content
in view — captures only the owner can take (his FL copy).

**What both judges hold against Cantus** (the next work):
- Mixer: empty strips 11–13 and 17–23 waste the desk; the cable tray at the foot is heavy;
  an amber outline on every idle M key.
- Small low-contrast text: the inspector, the ruler, the note names.
- Piano roll: dark note names on blue notes; ghost notes nearly as bright as the real ones.
- Arrangement: clips too saturated; the Sections row empty; half the canvas empty below.
- Rack: idle pads heavy dark blocks, weak beat shading; the last row cut by the scroll bar.
- EQ: two "S" marks on the curves, band 6 hanging below the line, two dB scales competing.

Linux: `tools/wsl/guarded.sh r43/polish clippy 15` clean on 8b50bf07 (the plug-ins without an
editor too).

### The judges' findings, answered (2026-12-01)

- **Piano roll.** Note names now reach at least 4.8:1 on their own fill, and in Night they turn white. Ghost notes went from 1.6:1 to 1.35:1 on the lane, while real notes sit at 3.1:1 (db2858221).
  - **Paper, the owner's pick (option C).** A mid-tone note left any name short of the bar: white read 4.22:1, black 4.98:1. Light themes now deepen the note until its white name reads at 6:1, or 7.5:1 when the note is loud or chosen. Measured on the screenshot: 7.06:1 (d6d8bbe3e). `note_ink_tests` holds this in every light theme and for every hue.
- **Small text: the scale was wrong, not the size.** The judges saw Cantus at 100 %, a 1920 × 1080-point window at scale 1. On a 1920-px screen the program opens at 125 % (`screen_scale::AT_1920`, the owner's choice in round 39).
  - At 125 %, the mixer's names and inserts are set as large as FL's. FL's strip numbers stay a little larger. See `scale-compare.png` in the session's notes.
  - Two blunter fixes were tried and dropped. The first raised every face's Micro role by 1 pt. The second floored the desk's, inspector's and arrangement's sizes at 10 pt. Together they changed 0.02–0.6 % of each view's pixels: their text was already 10–11 pt.
  - `shoot_polish` now shoots 125 % by default alongside 100 % and 200 %. **The rematch against FL compares at 125 %.**

### Blind rematch against FL at 125 % (2026-12-01)

Two new blind judges saw the same five FL shots against Cantus at 125 %, the size a 1920-px screen opens at. The sides were swapped from the first judging. Cantus won all five views with both judges:

| View | Judge 1 (Cantus – FL) | Judge 2 (Cantus – FL) |
|---|---|---|
| Mixer | 8 – 6.5 | 7 – 6 |
| Arrangement | 7.5 – 5.5 | 7 – 5 |
| Piano roll | 7 – 5 | 7 – 5 |
| Channel rack | 8 – 5 | 8 – 5 |
| Parametric EQ | 8.5 – 6.5 | 8 – 5 |
| **Total / 50** | **39.5 – 28.5** | **37 – 26** |

The first judging gave 36–24 and 36–25.

Much of what FL loses is framing, not design:
- small floating windows over empty desktop;
- the browser's licence banner and its FL Cloud panel;
- a piano roll scrolled to an empty octave;
- a rack with no steps.

Judge 1 puts FL's mixer and piano roll at about 7–7.5 on control craft alone. The fair rematch still needs the owner's FL captures.

What both judges hold against Cantus now (the next work):
- The cable band clipped at the mixer's foot.
- The arrangement cut through a track where a view docks under it.
- The inspector showing clip fields while the mixer or the rack is the view in hand.
- The EQ:
  - band fills stacking muddy between 2 and 10 kHz;
  - the two scales not saying what they measure;
  - band 6's "S" on its dot;
  - the KEY trace as bright as the curve.
- The piano roll: ghost blocks still busy, the velocity stems hair-thin.
- Owner's choices the judges named, kept as they are:
  - the empty mixer strips;
  - the Medium clip colour.

### A visual review of every view and 24 units (2026-12-02)

Three independent reviewers (agents) read 112 screenshots at 125 %: every main view in Night and Paper, English and Spanish, plus 24 effect editors. About 110 findings came back. The first batch fixed:

- The inspector's EQ: on its second line, the gain ran into Q ("+0.0Q 0.71"). It now sits to the right and Q to the left.
- A kit's key column: a light slab sat under its pads in Night. It is now the room's ground.
- The value notches of a slider's bar were 3 pt deep and touched "−3.5". They are now 2 pt.
- Menus on Paper:
  - the hovered row's shortcut is held at 4.5:1 on its pill;
  - a disabled row keeps little of its hue, so it reads as off rather than as a link.
- The browser's chosen row is easier to see:
  - a 20 % accent tint in a light theme (was 10 %);
  - a 3-pt bar (was 2).
- The arrangement's drop hint now sits on a plate, over the grid and the playhead, which struck its words through.
- The About dialog now lays the kit's scrim, as every other dialog does.
- Development wording was removed from the theme page: "Main families" and "Classic themes, redrawn". The default theme's Spanish name was shortened to fit its tile.
- A strip's name now sets on its own line at 10 pt before splitting over two lines behind its number. Spanish "Bus de batería" keeps the row's pattern.

Kept as they are, by intent:
- The picker's counts. The sidebar counts a category's devices, while All lists each device once, under its first category.
- The rack's "pads". The word is the instrument's own.

Still open from the review, in order:
- Units:
  - Arca's light-theme control strip is illegible;
  - Loquax is drawn at a smaller scale;
  - values lack units, and labels are cryptic abbreviations, in Latitudo, Multiband and Culmen;
  - a stray dashed strip sits under the title of Tremor, De-esser and Translatio;
  - Delay's dotted note "1/8·";
  - tags meet curves in Comparatio, Vetus, Shimmer, De-esser, Anulus and Multiband;
  - empty cards remain in Tremor, Concentus, Nitor, Discrimen, Aula and Loquax;
  - Lenis's band pill;
  - Tonus's knob sizes.
- The views:
  - on Paper, segmented controls make the chosen segment the quieter one;
  - the Audio page gives four latency figures with no labels;
  - English is left in the Spanish UI (Shelf, Presets, Stems, Samplers);
  - Settings ▸ General is near-empty;
  - half-shown labels sit at the panel edges.

Later batches from the same review (2026-12-02):

- **Arca** (b3bd39527). In a light theme the control plate is a paler panel of the enamel. Its labels measured 2.3:1 as painted on the mid-green; they now measure 5.6:1, and its values 3.7:1 → 12.4:1.
- **A dotted note reads "1/8D"** (4c1b0fb04), the sibling of the triplet's "1/8T". It used to be spelt three ways across Delay, Fractus, Tremor's family, Cribrum, Caelum, Vetus and Comprimo.
- **Segmented controls on a light theme** (70c41dc49). The chosen pill is framed in the accent, and the unchosen words are neutral (they read as the chosen one).
  - Culmen's wall shows no "−0.0".
  - Vetus's "Sync" is now "Sincronía".
  - The stereo unit and the De-esser show "Apagado" when off.
- **Settings ▸ General** (9272c7129) says yes or no one way. Ruler numbers and padded-row numbers are written whole or not at all.
- **Pat / Song on Paper** gets the segmented treatment (604e92752). A short sample rate now carries its unit ("48 kHz").
- **Concentus's models and presets** are named for what they do, not for a maker's marks. Juno and Dimension, both Roland's, became "Classic I / II / I+II" and "Spatial 1–4" ("Clásico", "Espacial"). The same rule as Fragor's Whammy ("Pedal de tono"). Every key and preset id stays, so saved projects load unchanged.

Kept as they are:
- The skins' vent slots under the title (Tremor, De-esser, Translatio). They are ornaments of those units' personality.
- "preset", "stem", "sampler" and "shelf" in Spanish. The glossary keeps "preset"; the other three are everyday loanwords in Spanish-speaking production.

**Moved to round 44**, after the beta.19 cut-off:
- Multiband, Latitudo and Culmen. Their small cells drop units on purpose to fit, and their labels are abbreviated. Fixing them means laying the cells out again.
- Tags placed on curves in Multiband, De-esser, Anulus, Vetus, Comparatio and Shimmer. They already sit on plates; their placement still meets the lines.
- Empty-looking cards in Tremor, Concentus, Nitor, Discrimen, Aula and Loquax.
- Tall editors at 1920 px and 125 %:
  - Loquax (900 pt plus a row in Spanish), Purus (940) and Caelum (900) all shrink to fit.
  - The owner's v2 verdict keeps Loquax's display large, so a rule for every tall editor wants a mock-up and his word, not a quiet cut.
- The Audio page's latency figures, which need labels.
- A second visual review to confirm this one's fixes, and the fair rematch on the owner's FL captures.
