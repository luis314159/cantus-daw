# Round 43, `polish`: why FL looks better, and the plan (2026-11-30)

Three design agents compared Cantus (shots at 1920×1080, Slate Lapis Night) with FL Studio 24
at the same scale: one on the mixer, one on the main window (playlist, piano roll, rack,
browser, top bar), one on the visual system and the plug-in editors. They sampled pixels; the
numbers are estimates. All three found the same first cause, and none of it is a lack of
detail — the owner's rejection of a glossier pass was right (2026-11-30).

## The causes, by weight

1. **The room spends the colour.** 91 % of Cantus's pixels are saturated (HSV > 45 %), 8.5 %
   of FL's. Lapis Night's neutrals sit at C\* 24–35 (`NIGHT_GAIN = 4.2`); FL's at C\* ≤ 6.
   With the room loud, track colours, meters and states have nothing calm to stand on.
2. **The value ladder is crushed into the dark.** Cantus's planes run from L\* ≈ 3 to 39 with
   14 surface tokens, several ≤ 1.1:1 apart; ~8 % of a strip is near-black wells (about 60
   dark boxes across the desk). FL: about 4–5 planes, L\* 17–44, steps of ~5–11, its darkest
   well still a mid grey, its controls on a mid grey Cantus does not have.
3. **The brightest thing is not the important thing.** FL's order: LED > fader cap > name >
   knob > body. Cantus's fader cap is no brighter than the strip.
4. **Too many framed objects and words.** A Wide strip: ~8 framed things, two arced knobs,
   6–8 texts in three inks; FL: name, one big plain knob, fader. Track headers: 7 marks vs 3.
   Plug-in headers: ~16 controls vs 7. ~110 chrome strings in the arrangement vs ~25.
5. **Colour has no home.** FL's headers are the colour tile and its clips are muted; Cantus's
   headers are navy with a stripe and its clips are opaque saturated walls with little content.
6. **Grid lines go the wrong way.** FL cuts its lines darker than the field (calm tiles);
   Cantus draws them lighter (a wireframe).
7. **No family across devices.** 88 skins, ~14 materials, 7 knob shapes, 6–7 type sizes per
   editor in three faces, 13 corner radii. FL's own effects share one slate and change only
   the arc's hue.
8. **Rows do not share a baseline** (the Delay's labels at three heights).

## The plan, in order (each step shown to the owner as a picture before it is coded)

1. **A calm room**, as a setting beside today's Lapis (the owner's pick stays available):
   neutrals at C\* ≤ 8–14, the ladder lifted to L\* ~10–36 in even steps, lapis only on the
   accent and the selection. Trial: `shoot_polish --tok=…` from the scratch script
   `calm_room.py` (no code changed). Done: ≤ 15 % saturated pixels, ≤ 6 neutral tones, every
   theme's legibility test green (text 4.5:1, non-text 3:1).
2. **The desk**: one slab (1-px joints, gaps only between groups), the header as the colour
   tile, wells raised (darkest non-text L\* ≥ 28), the fader cap the brightest neutral, one
   plain knob per strip with its arc only under the hand, empty strips quiet, ≤ 4 texts at rest.
3. **Arrangement**: grid lines darker than the lane, clips calmer with their content larger
   (≥ 15 % of a melodic body) and the grid seen through them, headers as tiles with ≤ 3 marks,
   the top bar's keys raised and its glyphs ≥ 18 px, each panel's title said once.
4. **One house look for devices** (ADR 0074's skins become colourways of one slate), one knob
   family, ≤ 4 type sizes and one face per editor, radius tokens with a lint, displays on a
   ground one plane down with one bright sum curve, headers ≤ 8 controls, one baseline per row.

What not to do: no gloss, ridges, glow, textures or bigger knobs; no washes over a saturated
body; no borders to separate planes (separate by value); never hide the numbers (where Cantus
is ahead); never trace FL's grey-teal, its layout or its icons.
