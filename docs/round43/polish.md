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
- Slate Lapis **Paper** keeps the old rule. Looked at beside Night (the window and the
  mixer in Paper): its bars and wells already step by about as much in lightness as the new
  Night's, and its clips already wear their colours; it needs its own audit pass rather
  than Night's ladder turned over.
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
