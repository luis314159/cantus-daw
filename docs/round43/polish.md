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
- Slate Lapis **Paper** keeps the old rule; see *The light theme, measured* below (what
  this line first said of it — that its bars and wells already stepped enough — was an
  impression from one picture, and the measurements say otherwise).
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

Still not run: the Linux check in WSL (`tools/wsl/check.sh r43/polish clippy|test`) and
`cargo fmt --all -- --check` on Linux; the rest of the workspace (nothing outside cantus-ui
was touched). They come before this branch is offered for merging.
