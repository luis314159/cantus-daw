# The five themes in code

What was built on `r51/theme` from `theme-build.md`; the decision is ADR 0201. **Nothing here has
been compiled or run yet**: it was written without a build slot, checked by reading and by
`rustfmt`.

## Where it is (`crates/cantus-ui/`)

| What | Where |
|---|---|
| The five files, read into themes | `assets/themes/*.json`, `src/theme_five.rs` |
| The pictures, their places and fades | `assets/themes/light/`, `src/theme_light.rs` |
| The light in the lanes: edge, worker, mesh | `src/views/arrangement_light.rs` |
| Its switch and the recolour button | `src/views/appearance_light.rs` |
| New tracks' colours, the recolour command | `src/track_colours.rs`, `cantus-core/src/bus.rs` |
| The top bar's token | `src/kit/tokens.rs` (`top_bar_face`) |
| The two contrast repairs | `src/views/piano_roll_keys.rs`, `mixer_look.rs`, `inspector_channel.rs`, `inspector_mini.rs` |

## Readings of the specification

- **The light goes over the grounds of open lanes too** (takes, automation, pitch, drum parts), as
  over the grid, so no dark stripe cuts the picture.
- **"The light comes back over 300 ms"** is the edge gliding back to the song's end, not the whole
  picture going dark and returning: a clip carried back and forth past the end would have made it
  blink at every bar.
- **Talavera's tiles** are cut at each tile's edge instead of using a wrapping texture: the same
  pixels, and nothing depends on the graphics driver's support for wrapping.
- **A song with tracks and no clips** has its end at the start: the light fills the lanes.
- **There is no high-contrast or reduced-effects setting** in Cantus; the two high-contrast themes
  have no light.
- The switch's two words, *On / Off* and *Encendida / Apagada*, are the coder's.

## Beyond the brief

- A new song from *New* or a template of the program's takes the theme's colours, as its tracks are
  new tracks; a template of the user's keeps its own.
- *Recolour* is also a button under the theme, with the help text, in the themes that have colours.
- `inspector_mini.rs` had the same faint gain-reduction figure and got the same repair.

## The first build should look at

1. `cargo test -p cantus-ui --lib theme`, `track_colours`, `arrangement`, `top_bar`, `lip`; then
   `--test themes51_e2e --test arrange_frame --test menus_opaque_themes --test themes_e2e
   --test theme_gradients --test appearance_settings_e2e`; `-p cantus-core` for the bus and the fuzz.
2. Goldens that show a held piano key or a live gain reduction: they move on purpose.
3. `CANTUS_PATHS_SHOTS=<dir>` with `themes51_e2e` writes `themes51-<id>.png`: the first real
   pictures, for the designer. The CPU renderer samples textures without smoothing, so Stained
   Glass and Aurora look coarser there than on a screen.
4. The two SVGs as `resvg` draws them, against `pictures/obsidiana-main-light.png` and
   `pictures/talavera-main-light.png`.
