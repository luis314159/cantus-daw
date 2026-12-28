# ADR 0201 — A theme may bring a still light past the song's end, and its tracks' colours

**Status:** accepted (round 51) · **Date:** 2026-12-26 · **Schema:** none (`appearance.json`
and the theme files gain optional fields) · **Extends:** ADR 0024 (the kit's tokens), ADR 0111
(the themes), ADR 0106 (at rest)

*Numbered on the `r51/theme` branch, 0200 being taken on another; the integrator renumbers it if
needed.*

## Context

The owner asked for new themes that strike at first sight and approved five on 2026-12-26, with
their pictures: Stained Glass, Obsidian & Marigold, Talavera, Aurora and Neon Rain. Two things in
those pictures no theme could say: a picture on the empty ground after the song, and tracks in
colours that belong to the theme. A third is smaller: Stained Glass's ruby bar over the window,
where every theme's top bar had the toolbar's face.

A theme here must stay legible while one works for hours, a window at rest must ask for no frame
(ADR 0106), and a song belongs to its author: a theme may not rewrite it.

## Decision

1. **Token `surface.top_bar`.** Clear means "the toolbar's", which it is in every theme but Stained
   Glass; a theme file without it is read as before and painted to the same pixel.
2. **The five are JSON files in the program** (`assets/themes/`, `theme_five.rs`), read by the code
   that reads a user's own. One source, so a theme shared as a file and the built-in cannot drift.
3. **`Theme::light`, a name.** It picks one of the pictures the program ships (`theme_light.rs`);
   a theme file cannot carry a picture, so a shared theme stays a page of text, and no file makes
   the program decode a stranger's image. An unknown name, and none, paint nothing.
4. **The light lives where nothing else does.** Arrangement only, right of the **song's edge**: the
   rightmost of every clip's and section's end, a take being recorded, the chosen range, a clip
   being carried or drawn, and the playhead once it is past the end. Painted over the lanes' grounds
   and grid and under everything else. None in an empty song, whose card stands on plain ground;
   it fades out in a small room and is nothing under 160 × 120 pt.
5. **Placed against the visible lanes, never against the song.** It neither scrolls nor zooms, so
   it is still while the song grows over it. The edge moves right at once and comes back in 0.3 s.
6. **It costs a frame a kept mesh.** The picture is decoded or rasterised on a worker the first
   time there is room for it, uploaded once and drawn as one mesh (two for Obsidian & Marigold,
   whose candle is a formula), laid again only when the lanes or the edge move. It asks for frames
   only while it appears and while its edge comes back. Worn off — another theme, or the switch —
   the texture, the mesh and any work under way are dropped at once.
7. **A switch, on by default** (`Appearance::quiet_light`), on Settings ▸ Appearance, shown only
   while the theme in use has a light.
8. **`Theme::tracks`, eight colours in the order of `Color::PALETTE`.** The command bus knows the
   eight of the theme shown, and new tracks take them in turn. **Changing the theme, or opening a
   song, recolours nothing.**
9. ***Recolour the tracks with the theme*** is the user's to ask for (View menu, command palette,
   Settings ▸ Appearance). It maps by colour, never by a track's place: a colour keeps its slot
   among the eight, any other goes to its hue's slot, a grey stays. People colour in groups, and by
   place eight drum tracks would become eight colours. It is one `Batch` of the commands there
   were, so one undo step with an exact inverse and no new command or schema.
10. **Two repairs for every theme**, found while measuring: the lit front of a held piano key stands
    at 3:1 on its key, and the live gain reduction's figure reads at 4.5:1 on its row.
11. **Token `editor.note_selected`**, a selected note's fill whatever its track's colour; the five
    have it. Clear means the mix there was (the selection's tint into the note's own colour),
    which in these palettes gave olive, or fell under 3:1 against an unselected note. Where the
    fill is as pale as the rows (Talavera's yellow on white), the ring takes the selection's colour
    and carries the note: a point wide at least, on the smallest notes too. Its stem in the
    velocity lane is the yellow edged in that colour, or the edge alone under three pixels.
12. **Token `mixer.strip_chosen`**, the chosen strip's body under every *Track colour*; only Talavera
    has it. Clear means the desk's rule (ADR 0184). The strips at rest, and the arrangement's
    headers, keep the user's setting: a theme does not touch it.
13. **The default fader cap is held by its line.** *Studio, line* is a cap often close to its
    strip; its coloured line shows the fader's place, so the line is kept at 3:1 from the cap
    above and below it and from the strip beside it. Where no lightness stands off both (a
    middling cap on a middling strip, in the light high-contrast theme), the cap goes darker or
    lighter by the least that leaves the line room. The cap's own colour
    (`mixer.fader_cap_middle`) stays held apart, as the value a theme gives.
14. **A lane's name beside the piano roll's keys is whole or a whole short word**: *Vel* where a
    narrow keyboard has no room for *Velocity*, the full word in the tip. A theme with larger text
    widens the narrowest keyboard to match.

## Consequences

- The program grows by about 0.9 MB of our own pictures; at most 7.9 MB of texture while one shows.
- Two brush flushes a frame instead of one in the lanes while a light shows; none otherwise.
- Today's themes are unchanged except by point 10: goldens showing a held key or a live reduction
  move on purpose.
- An older Cantus ignores the new fields of `appearance.json` and of a theme file, and shows its
  default where the setting names one of the five.
- The colour menus of a track, a clip and a mixer strip offer the theme's eight first, then the
  program's palette without what is there already. The inspector's row, one line high, is the
  theme's eight alone. The sections' and markers' menus keep the program's palette.
- A picture in flat shapes is an SVG drawn by `resvg`, already in the program for the
  logos; a picture that takes minutes to compute is a PNG. No crate was added.

## What the tests hold

- `theme_five_tests.rs`: each file imported is the built-in; no token is a guess; eight track
  colours at least 0.09 apart in OKLab. The tests over every preset hold the legibility floors.
- `tokens_top_bar_tests.rs`: clear means the toolbar's face, in every theme.
- `piano_roll_selected_tests.rs`: a selected note of the five stands 3:1 from every unselected one,
  in the theme's eight colours and the program's, at every velocity; its name is dark at 4.5:1; it
  or its ring is 3:1 on both rows; a stem keeps the fill and the ring where it has room.
- `tests/window_readings_e2e.rs`: the inspector offers a track the eight its menu offers first.
- `mixer_cap_tests.rs`: the line's 3:1 on both sides, read from the drawn pixels, in every theme,
  every track colour and every *Track colour*, at rest, chosen and under the pointer.
- `piano_roll_lanes_tests.rs` and `tests/roll_lane_names_e2e.rs`: every lane's name at the narrowest
  keyboard, in both languages, every face and every text size.
- `theme_light_tests.rs`: the pictures decode and stay under 1.5 MB together; each stands where the
  designer's table has it; every fade begins at nothing.
- `arrangement_light_tests.rs`: no vertex left of the edge; tiles cover the ground once; a still
  frame keeps its meshes; one texture, freed with the theme.
- `track_colours_tests.rs`, the bus's test and the undo fuzz: slots, identity there and back, one
  step, exact inverse.
- `tests/themes51_e2e.rs`, through `CantusApp::assemble`: each tile, the switch across a restart,
  Talavera's yellow strip under each *Track colour*, no pixel changed left of the edge, none at all with it off, nothing asked for at rest, the edge
  under a carried clip and the playhead, the recolour from the menu and its undo.
- `tests/arrange_frame.rs`: a frame with each light against one without, timed in turns.
