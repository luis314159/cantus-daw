# Five themes: what the coder builds

The owner approved all five (Vitral in version B), the quiet light and the track palettes.
Sheet to match: `hoja-cinco.png`; per theme `pictures/<id>-*.png`; numbers: `contrasts.txt`.
Reference of the light, runnable: `tools/themes/five/quiet.py` (`place(id, w, h, e, scale, ground)`);
where words and script disagree, the script wins.

## 1. The theme files

All five are final: `files/{vitral,obsidiana,talavera,aurora,neon}.json`.

| Order | id | JSON `name` | `theme.<id>` en | `theme.<id>` es | Family | Why the name |
|---|---|---|---|---|---|---|
| 1 | `vitral` | Stained Glass | Stained Glass (dark) | Vitral (oscuro) | dark | what it is, in each language |
| 2 | `obsidiana` | Obsidian & Marigold | Obsidian & Marigold (dark) | Obsidiana y cempasúchil (oscuro) | dark | its two materials: black glass, orange petal |
| 3 | `talavera` | Talavera | Talavera (light) | Talavera (claro) | light | a proper name, not translated |
| 4 | `aurora` | Aurora | Aurora (dark) | Aurora (oscuro) | dark | one word for both languages |
| 5 | `neon` | Neon Rain | Neon Rain (dark) | Neón bajo la lluvia (oscuro) | dark | the rain is what sets it apart from any neon theme |

`look.family.<id>` is the same name without the bracket. Place: group "New", after Violet Paper,
before the high-contrast pair, in this order. None becomes a default.

Changed in this delivery:

- `surface.top_bar` is only in `vitral.json` (`#430f18`). Absent = follows the toolbar.
- `"light": "<id>"`: the shipped picture. Absent (the 29 others, any user file) = no light. An
  unknown name = no light, no error.
- `"tracks"`: eight colours, in the order of `Color::PALETTE` (section 4). Absent = `PALETTE`.

## 2. The quiet light

Every picture is our own drawing, made by formula in `tools/themes/five/` (`bake.py`, `svgs.py`).
No photograph, no traced source, nothing downloaded.

| id | Asset in `light/` | Size | Bytes | Design size | Kind | Strength K |
|---|---|---|---|---|---|---|
| vitral | `vitral.png` | 1144 × 598, RGB8 | 247 028 | 2.60 u × 1.36 u | light to add | 0.434 |
| obsidiana | `obsidiana.svg` + a glow by formula | vector, 678 × 170 | 9 433 | 678 × 170 pt | light to add | 0.456 |
| talavera | `talavera.svg` | vector, 96 × 96 | 24 148 | 96 × 96 pt | paint, alpha inside | 1 |
| aurora | `aurora.png` | 1448 × 480, RGB8 | 252 672 | 3.017 h × h | light to add | 0.612 |
| neon | `neon.png` | 1755 × 1120, RGB8 | 343 805 | 702 × 448 pt | light to add | 0.627 |

Together 877 086 bytes. Neon is over the 250 kB you asked for: its tubes are the one sharp thing
in the three PNGs, and it holds 2.5 px per point so they stay clean at 200 %.

**Why two are SVG.** Flat shapes with hard edges: resvg, already in the program, draws them at the
exact pixel size, so they are sharp at any scale. They use only `path`, `use`, `circle`, `rect`,
`linearGradient`, `opacity` and `evenodd`. I checked them in a browser, not in resvg: compare your
first raster with `pictures/obsidiana-main-light.png` and `pictures/talavera-main-light.png`.
Rasterise on the helper thread at `round(size × scale × pixels per point)`; again only when that
size changes.

**Why three are PNG.** They take up to 83 s to compute. The PNG holds the picture divided by its
peak; K already contains the peak. Linear filter, no mipmaps. Vitral and Aurora are soft, so
enlarging them on a 4K arrangement shows no pixels.

**Blend.** Dark themes: add, `ground + K × picture × fade`, in the same gamma-encoded space egui
blends in (premultiplied vertex colour, alpha 0). For the garland use resvg's premultiplied RGB and
drop its alpha. Talavera: ordinary alpha blending.

**Placement.** V is the visible lanes' rectangle (w × h points, right of the headers, under the
ruler). E is the empty ground: V from `e` (section 3) to V's right edge. **The picture is placed
against V, never against E**; E only clips and fades it. So it stands still while the song grows
over it, and moves only when the window or a dock changes size. It does not scroll with the lanes
nor zoom with the timeline. Nothing is ever stretched. `x` = points right of `e`; `R` = V's right
edge; `clamp(v, lo, hi)`.

| id | Scale | Anchor | Repeats | Left fade |
|---|---|---|---|---|
| vitral | u = min(h, 0.75 w) | picture centre at R − 0.805 u, 0.5 h | no | (x / 70)^1.4 |
| obsidiana | k = clamp(h / 349, 0.8, 1.6) | top right: right end at R, top at V's top | leftwards, every 678 k | x / 60 |
| talavera | k = clamp(h / 349, 1, 1.5) | top right | both ways, every 96 k | see below |
| aurora | height = h | top right, cropped at the left | no | (x / 120)^1.3 |
| neon | k = clamp(min(h / 349, w / 560), 0.7, 2) | right at R; the kerb, 217.3 k down the picture, at 0.485 h | no | (x / 90)² |

Fades are clamped to 0..1. Straight vertex steps are enough: eight columns across the fade.

- Obsidiana's candle glow, a second additive mesh (24 × 12 cells): with
  g = clamp(w, 400, 2 h), colour `#ff8a14` × 0.30 ×
  exp(−1.3 × (((X − (w − 0.45 g)) / (0.62 g))² + ((Y − 1.12 h) / (0.62 h))²)), times
  smoothstep(0, 160, x). X and Y from V's top left. K does not apply to it.
- Talavera's alpha: L = min(E's width, 936); clamp((x / L − 0.10) / 0.75)^1.2 × (0.55 + 0.45 Y / h).
  Mesh with 16 columns up to L and two rows; the tile's texture wraps.
- Where a picture is shorter than V (Neon in a tall window), the ground simply goes on: the picture
  is black at its own edges.

Checked with `quiet.py` at 702 × 349 (against the approved picture), 1445 × 349 empty and with a
song, 1900 × 900, 3000 × 560, 1400 × 220 and 600 × 900 points, and at 200 %.
Two small differences from the approved sheet, on purpose: the garland hangs in a softer wave (its
flags no longer touch where the pattern repeats), and Neon's ripples break in slightly other places
(it was drawn again with room for the glow above the signs).

Cost: one texture, of the theme in use only; at most 7.9 MB (Neon). Free it when the theme changes
or the switch goes off. Decode off the UI thread; fade in over 300 ms when ready.

## 3. When it shows

Paint order: lanes' ground, row shades, the veil past the song's end, grid, **light**, clips,
automation, selection, drop hint, playhead. The light goes over the grid, as in the approved
pictures: each line stays, a little brighter than the light around it, never a dark bar across it.
The veil does not dull the light: K applies in full on the veiled ground. The light also runs over
the empty rows below the last track. Arrangement only: never the piano roll, the mixer or a dock.

`e` = the rightmost of: the song's end (the "End" mark); any clip's, automation point's or
section's end; the recording head; the right end of the time selection or of a clip being dragged;
and **the playhead when it is past the song's end**. That last one matters: over the brightest part
of the light the playhead would fall to 1.39:1 (Obsidiana), 1.66 (Neon), 2.29 (Aurora), 2.47
(Talavera). With this rule it always runs on clean ground, and wipes the light as it goes.

- **The song grows into it:** `e` moves right; the clip covers the picture, which does not move or
  rescale.
- **`e` jumps back** (stop, undo, delete): the light comes back over 300 ms. Going right is
  immediate.
- **Narrow:** the whole light × smoothstep(160, 360, E's width) × smoothstep(120, 220, h). Under
  160 pt wide or 120 pt high paint nothing; full from 360 × 220 pt.
- **An empty song** shows its card "Start your song" and no light: its words stand on the ground.
- **The drop hint** already has its own plate in the lanes' ground; draw it after the light.
- **High-contrast or reduced-effects settings**, if on: no light.
- Still picture: no movement, no repaint of its own.

The switch, in Appearance, on by default, shown only when the theme in use has a light:

| | en | es |
|---|---|---|
| label | Quiet light | Luz tranquila |
| help | A soft picture past the end of the song. It never sits under clips, notes or text. | Una imagen suave después del final de la canción. Nunca queda debajo de clips, notas ni textos. |

## 4. The track colours

In the order of `Color::PALETTE`, hue by hue, so the n-th new track keeps its kind of colour:

| Slot | 1 amber | 2 teal | 3 violet | 4 green | 5 ruby | 6 topaz | 7 blue | 8 pink |
|---|---|---|---|---|---|---|---|---|
| PALETTE | #e08e3a | #4fa3c7 | #b36bd6 | #5cb86e | #d95d5d | #d8c04a | #4a8fd8 | #c96f9e |
| vitral | #ffa626 | #22c7d6 | #b07bff | #2fcf86 | #ff4d63 | #f8e04a | #5b8cff | #ff7fae |
| obsidiana | #ff9a1f | #1fcdbd | #b573ff | #9ad93f | #ff5a3c | #ffd23f | #5a9bff | #ff4fa3 |
| talavera | #c8500f | #00788a | #6b36b0 | #1f7a3c | #b3271e | #8a6a00 | #1f4cc4 | #b02d6c |
| aurora | #4fe59c | #1fc6dc | #a583ff | #dcf6ff | #ff6f9f | #b6f2b0 | #4f95ff | #e67cf0 |
| neon | #ff3fa0 | #1be4ff | #ae5cff | #2dfb93 | #ff5a3c | #d6fb2e | #3f8cff | #ffa52e |

The slot's name is its place in the program's palette. Aurora and Neon change the hue of some
slots on purpose (Aurora's first is green).

New tracks take `tracks[n % 8]` of the theme in use. Changing the theme recolours nothing.

**"Recolour the tracks with the theme" maps by colour, not by track order.** People colour in
groups (drums together, the choir together); by order, eight drum tracks would become eight
colours. For each colour:

1. Exactly one of `PALETTE`, or of any built-in theme's `tracks`: the same slot of the new theme.
   So going from theme to theme and back gives the first colours again. No colour is in two
   palettes in different slots; hold that with a test, except as in section 5.
2. A grey (OKLCH chroma under 0.04): unchanged.
3. Any other: by its OKLCH hue in degrees. ruby 6–43, amber 43–83, topaz 83–115, green 115–170,
   teal 170–241, blue 241–280, violet 280–332, pink 332–6. Lower bound included.

It covers tracks, their mixer strips and the clips with a colour of their own, as one undo step.
A theme without `tracks` gives back `PALETTE`.

| | en | es |
|---|---|---|
| command | Recolour the tracks with the theme | Colorear las pistas con el tema |
| help | Gives each track the closest colour of this theme. Tracks that share a colour keep sharing it. | Da a cada pista el color más cercano de este tema. Las pistas que comparten color lo siguen compartiendo. |
| undo | track colours from the theme | colores de pista del tema |

## 5. What the tests hold

Worst of the five as measured on pixels (`contrasts.txt`), and the floor to assert.

| Pair | Worst (theme) | Floor |
|---|---|---|
| Any interface text on its ground | 4.64 (Talavera, quiet text) | 4.5 |
| Clip's name on its bar | 4.51 (Neon) | 4.5 |
| Clip's content on the clip | 4.63 (Talavera) | 3 |
| Arrangement playhead on the lanes | 4.41 (Obsidiana) | 3 |
| Selected clip's edge | 5.04 (Obsidiana) | 3 |
| Selected strip's edge | 7.10 (Obsidiana) | 3 |
| Meter fill on its well | 8.33 (Obsidiana) | 3 |
| Meter's loud part on its well | 5.42 (Talavera) | 3 |
| Fader's line on its cap | 4.10 (Talavera) | 3 |
| Fader's cap on the strip | 4.17 (Vitral) | 3 |
| Pan pointer on its knob | 3.42 (Vitral) | 3 |
| Chosen tool | 5.13 (Obsidiana) | 4.5 |
| Note on a dark row | 3.13 (Neon) | 3 |
| Note's name on the note | 4.81 (Obsidiana, Aurora) | 4.5 |
| Roll's playhead | 4.38 (Talavera) | 3 |
| Black key beside white key | 7.85 (Talavera) | 7 |
| Focus colour on its seven grounds | 4.90 (Obsidiana) | 4.5 |
| Bar line on the lane (quiet on purpose) | 1.21 (Obsidiana) | 1.15 |
| Lit piano key; live gain reduction | after section 6 | 3; 4.5 |

Also:

- Each file has every token, eight `tracks`, all different; closest pair in OKLab ≥ 0.09
  (worst: Talavera amber and ruby, 0.091).
- A palette colour found in two themes has the same slot in both. Today only `#ff5a3c`
  repeats (Obsidiana and Neon, slot 5 in both).
- Recolour: `PALETTE` to theme to `PALETTE` is the identity; two equal colours stay equal; a grey
  does not change; one undo restores all.
- The light: with the switch off, and for a theme without `light`, the lanes are identical to the
  bit. With it on, no pixel left of `e` changes. Nothing painted under 160 pt or in an empty song.
  With the playhead past the end, the pixels at the playhead are those of the light off.
- The five assets decode, and together stay under 1.5 MB.

## 6. The three places in Rust

Lines as of 9cdd555c7, `crates/cantus-ui/src/`.

1. **Top bar.** `surface.top_bar`, falling back to the toolbar, at `views/transport.rs:410, 412,
   414`, `views/transport_paint.rs:34, 39`, `views/window_bar.rs:50`. Your 5ad0d2502 has it.
2. **Lit piano key.** `views/piano_roll_keys.rs:88`, `front_lip`: fill with
   `ensure_contrast(light.hue, the key's ivory or ebony, 3.0)`. Now 2.29 / 2.10 / 2.27 / 2.36 in
   Vitral / Obsidiana / Aurora / Neon, and 2.00 in today's default.
3. **Live gain reduction.** `views/inspector_channel.rs:835`: the number's ink becomes
   `ensure_contrast(p.solo, the row's ground, 4.5)`. The bar at 856 stays as it is.

2 and 3 also change today's themes slightly, for the better: the golden pictures that show a lit
key or live reduction move on purpose.

## 7. After the first real pictures (a3e78375e)

Judged on the program's own pictures of the whole song, the mixer, the piano roll and Unda. The
light matches `quiet.py` in all five (brightness correlation 0.94 to 0.99). Four changes:

1. **Selected notes: a token of their own, `editor.note_selected`, optional.** The mix of the tint with
   the note's colour gives olive and sage. Absent (every other theme) = worked out as today,
   to the bit. Present = the fill of a selected note, whatever the track.
   Vitral `#ffd79a`, Obsidiana `#ffcc4d`, Talavera `#ffd333`, Aurora `#7dffc4`,
   Neon `#e4ff5e`. Aurora and Neon needed it too: today's mix gives 2.63 and 2.97. See `selected-notes.png`.
   - Against every unselected note at any velocity, theme colours and `PALETTE`: 3.43 / 3.11 /
     4.18 / 3.74 / 4.15, in the order above (`tools/themes/five/pairs.py`). Floor 3. The fill carries it, not the ring.
   - Its name: dark ink at 4.5:1 or more.
   - Its ring: on dark themes as today. On Talavera `accent.selection` (`#1b3fa8`), as the chosen
     clip and strip have: 8.3:1 on the rows, 6.3:1 on the yellow. Always drawn there, because
     yellow on cream is 1.3:1: at least 1 pt on full notes; on `Lod::Block` the 1-px edge itself is
     cobalt; on `Lod::Speck` two pixels high or more, yellow with a 1-px cobalt line along its
     foot; lower than that, solid cobalt. (Solid cobalt alone would be 1.0:1 against the notes of
     a blue track.)
   - Its velocity stem and head: the token on dark themes. On Talavera the token too, with a 1-px
     `accent.selection` edge on the stem's two sides and top, and the same colour as the head's
     ring; a stem under 3 px wide is solid `accent.selection`. (Solid cobalt stems, my first word,
     looked the same as the unselected ones of a blue track.)
   - `accent.selection_tint` stays as it is everywhere.
2. **Talavera's chosen strip is yellow**, as approved: optional token `mixer.strip_chosen`,
   `#fbe7a6`. Absent = today's rule. Present = the body of the chosen strip, whatever *Track
   colour* says; its inks are worked out on it as on any body. Strips at rest keep the user's
   *Track colour*: the yellow reads well beside the tints, so no theme default is needed. The
   chosen track's header in the arrangement stays pale blue.
3. **Neon's left fade is (x / 90)²**, so a sign cut by the song's end is only a trace.

4. **Fader cap's middle, `mixer.fader_cap_middle`**, lighter in three themes so the token reads
   3:1 on the strip at rest: Vitral `#6b6f7a`, Obsidiana `#70665d`, Neon `#5d676d` (3.05, 3.06, 3.08; they
   were 1.90, 2.24, 2.34). Top and foot stay.
   On screen the default cap (*Studio, line*) is darker than the token: its body is only about
   1.3:1 on a tinted strip. What shows the fader's place is its coloured line, 3.67:1 or more on
   every strip measured in the three themes.

**Talavera's silent meters stay navy** (`meters.well` `#14307f`). The loud part, `#e2601a`, needs a
well this dark: 3.37:1 now, 2.55 on cobalt `#1b3fa8`, 1.49 on `#4a68b8`. A lighter blue loses the
loud part before it stops looking full, and on a pale well the yellow falls to 1.1.

Aurora's fourth colour, `#dcf6ff`, is ice on purpose.

## Not verified by me

The program reading these JSON files; resvg drawing the two SVGs; the 1-pt focus ring in the app;
the light in the real arrangement. Send me the first real pictures and I judge them against the
sheet.
