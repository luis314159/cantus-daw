# The final pictures of a release (0.1.0-beta.26)

Every picture on the site and in the README is the program's own window, drawn headless on the
CPU. The ones on this branch are older or provisional; these commands make the final ones from
the **merged build**: `r51/showcase` merged into `r51/integration`, the tree that will be tagged.
Run them from the repository's root, in Git Bash. They need Python with Pillow; `oxipng` is used
if it is installed. Nothing here publishes.

`cantus-ui` is heavy to link: one build at a time, at `-j 1`, with 6 GB of memory free.

```bash
export CANTUS_SHOTS=$PWD/target/shots/beta26
export CARGO_BUILD_JOBS=1
mkdir -p "$CANTUS_SHOTS"
```

## 1. Every unit's window, Halitus's among them, and the program's (Spanish and English)

```bash
bash tools/shots/reshoot.sh all
```

It builds the examples and makes, in place:

- `web/assets/units/<unit>-{dark,light,thumb}[-es].webp` and `docs/images/units/` (the README's
  and the tour's), then writes each window's size into `web/src/units_data.rs`
  (`tools/shots/check_units.py --fix`). A new face often has a new size.
- `web/assets/program/cantus[-es].webp` with its 960 and 1280 px copies: the hero's window.
- `docs/images/window-night.png`: the README's window (English only), and the README's others,
  `themes.png` (every shipped theme) included.
- the tour's, the studio's, the session's, the score's, the AI's and the manual's pictures.

With the builds already made, `--no-build` repeats the shots alone; `units` or `rest` in place of
`all` makes one half.

By hand, one at a time, the same windows are:

```bash
# Halitus's face: dark and light, 100 % and 200 %, then the Spanish ones
cargo run --release -p cantus-ui --example shoot_skins -- "$CANTUS_SHOTS/skins" halitus
cargo run --release -p cantus-ui --example shoot_skins -- "$CANTUS_SHOTS/skins-es" halitus --es
python web/tools/units_pictures.py "$CANTUS_SHOTS/skins" halitus
python web/tools/units_pictures.py "$CANTUS_SHOTS/skins-es" halitus --es
python tools/shots/check_units.py --fix

# The hero's window, English and Spanish
cargo run --release -p cantus-ui --example shoot_site -- "$CANTUS_SHOTS/site" night en
cargo run --release -p cantus-ui --example shoot_site -- "$CANTUS_SHOTS/site" night es
python tools/shots/place.py "$CANTUS_SHOTS" program

# The README's window and its themes
cargo run --release -p cantus-ui --example shoot_readme -- "$CANTUS_SHOTS/readme" window-night themes
cp "$CANTUS_SHOTS/readme/window-night.png" "$CANTUS_SHOTS/readme/themes.png" docs/images/
```

`shoot_readme` takes a name as a prefix: `window-night` also makes `window-night-720`.

**Then take `"halitus"` out of `TO_SHOOT`** in `web/src/units_data.rs`. Its test fails while the
name stays there with the pictures in, and fails for any card that has none.

## 2. Tabula, Tactus and Calculus

`shoot_skins` does not draw these three, and `reshoot.sh` leaves them as they are. Their examples
draw in `theme::slate()`, not in the default theme the others wear: compare them with their
neighbours before keeping them.

```bash
TABULA_WEB=1 cargo run --release -p cantus-ui --example shoot_tabula -- "$CANTUS_SHOTS/tabula"
FXD_ONLY=xy-start,formula-start cargo run --release -p cantus-ui --example shoot_fxd -- "$CANTUS_SHOTS/fxd"
for l in en es; do
  d="$CANTUS_SHOTS/more-$l"; mkdir -p "$d"
  for t in slate paper; do
    for k in 100 200; do
      cp "$CANTUS_SHOTS"/tabula/tabula-rig-playing-$t-$l-k*.png "$d/tabula-$t-$k.png"
      cp "$CANTUS_SHOTS/fxd/xy-start-$t-$l-k$k.png" "$d/tactus-$t-$k.png"
      cp "$CANTUS_SHOTS/fxd/formula-start-$t-$l-k$k.png" "$d/calculus-$t-$k.png"
    done
  done
done
# Tabula's shot keeps the canvas round its window (8 px, and what the window leaves): cut it.
python - "$CANTUS_SHOTS" <<'XEOF'
import glob, sys
from PIL import Image
for f in glob.glob(sys.argv[1] + "/more-*/tabula-*.png"):
    i = Image.open(f)
    if i.size == (1800, 1138):
        i.crop((8, 8, 1708, 1083)).save(f)
XEOF
python web/tools/units_pictures.py "$CANTUS_SHOTS/more-en" tabula tactus calculus
python web/tools/units_pictures.py "$CANTUS_SHOTS/more-es" tabula tactus calculus --es
python tools/shots/check_units.py --fix
```

## 3. The cover: eight faces and the five themes, English and Spanish

The faces come from step 1's shots at 200 %. `shoot_polish`'s `window` case is the whole program
at 1920 × 1080 and 125 %. Talavera is a light theme, so it is shot with `--paper` and its file's
name says so.

```bash
for l in en es; do
  s=""; [ $l = es ] && s=-es
  for t in aurora vitral obsidiana neon; do
    cargo run --release -p cantus-ui --example shoot_polish -- "$CANTUS_SHOTS/themes-raw" --lang=$l --zoom=1.25 --theme=$t --recolour --bars=26 window
  done
  cargo run --release -p cantus-ui --example shoot_polish -- "$CANTUS_SHOTS/themes-raw" --lang=$l --zoom=1.25 --theme=talavera --paper --recolour --bars=26 window
  f="$CANTUS_SHOTS/cover-faces-$l"; t5="$CANTUS_SHOTS/cover-themes-$l"; mkdir -p "$f" "$t5"
  for u in arca chorda cedo caelum tympanum vetus vinculum arcus; do
    cp "$CANTUS_SHOTS/skins$s/$u-slate-200.png" "$f/$u.png"
  done
  for t in aurora vitral obsidiana neon; do
    cp "$CANTUS_SHOTS/themes-raw/window-$t-$l-125.png" "$t5/$t.png"
  done
  cp "$CANTUS_SHOTS/themes-raw/window-paper-talavera-$l-125.png" "$t5/talavera.png"
done
python web/tools/cover_pictures.py "$CANTUS_SHOTS/cover-faces-en" "$CANTUS_SHOTS/cover-themes-en"
python web/tools/cover_pictures.py "$CANTUS_SHOTS/cover-faces-es" "$CANTUS_SHOTS/cover-themes-es" --es
```

Look at each theme's picture before keeping it:

- The song it opens on ends at bar 16, so the theme's still light should show past its end (`--bars=26`).
- `--recolour` runs *Recolour the tracks with the theme* before the shot: without it the tracks
  keep the song's own colours, as they do in the program.
- The CPU renderer samples textures without smoothing, so Stained Glass's and Aurora's lights look
  coarser than on a screen (`docs/round51/theme/theme-built.md`).

## 4. Try it, and Halitus's sounds

`web/assets/tryit/` shows the editors of the sixteen effects that can be tried in the browser, one
picture per preset, so the new faces change those too. `<SampleData>` is Carbonthief's DI guitar
(`docs/round-fx/site.md`). It renders the takes again as well: listen before keeping them.

```bash
cargo run --release -p cantus-ui --example render_tryit -- <SampleData> web "$CANTUS_SHOTS/tryit"
python web/tools/tryit_pictures.py "$CANTUS_SHOTS/tryit"
```

Halitus has no excerpts yet, so its page has no player. This renders one per preset and adds its
block to `web/src/units_sounds.rs`, leaving every other card as it is. Whether they go on the site
is the owner's to say, after listening:

```bash
cargo run --release -p cantus-ui --example render_unit_sounds -- web halitus
```

## 5. Check

```bash
python tools/shots/check_units.py             # 0 differences (Loquax's Spanish window is taller by design)
git status --short web/assets docs/images     # what changed; look at every picture
cd web && cargo test --features ssr           # the cover's and the cards' pictures are all there
trunk build --release && cargo run --features ssr -- prerender dist
python tools/wasm_budget.py dist              # 250 000 B for the WebAssembly, 42 000 B for the home
MSYS_NO_PATHCONV=1 node tools/shoot.mjs ../target/shots/site-pages dist --only /,/es/,/instruments/halitus/,/es/instruments/halitus/ --full
```

Trunk is 0.21.14, the version the workflow uses; a newer one breaks the pre-render.
