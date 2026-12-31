# cantusdaw.com

The Cantus website: a Yew (Rust → WebAssembly) single-page app. See
[ADR 0034](../docs/adr/0034-website.md).

```text
rustup target add wasm32-unknown-unknown
# Trunk: https://github.com/trunk-rs/trunk/releases (a prebuilt binary is enough)
cd web
trunk serve --release        # http://127.0.0.1:8080
trunk build --release        # static site in web/dist/
```

If Trunk says `invalid value '1' for '--no-color'`, unset the `NO_COLOR` environment variable.
`src/top.rs` holds the version and the download links; `src/lang.rs` the EN/ES switch.
The type is Barlow Semi Condensed (SIL OFL, licence in `assets/fonts/`), the app's own (round 39).
The look follows logo #03 (round 39): Slate surfaces, lapis for what you press, gold only in
fine marks and rules; the tokens are at the top of `style/base.css`, and `style/lapis.css` and
`style/stage.css` dress the sections, the lapis tiles and the footer.

## The demo songs on the page

`assets/demos/*.mp3` are excerpts of the six demo songs, rendered by the program itself
(about 2 MB in all). To re-render them after the songs change:

```text
cargo run --release -p cantus-ui --example render_demos -- web/assets/demos
```

## The manual, the press kit and the rest of the static pages

`powershell -File build-manual.ps1` runs `cargo run -p xtask -- manual`, dresses the two
generated pages (EN/ES) in the site's look and writes them to `assets/manual/`; `trunk build`
copies it into `dist/manual/`. **The generated pages are committed** (the deploy workflow does not
build the manual): run the script and commit `assets/manual/` whenever `docs/manual/` changes.
Run it **before** `trunk build`: the press kit (`assets/press/`) and the 404 page use the `manual/manual.css` it copies.
The pre-renderer then gives each of these pages its title, description, canonical address, `hreflang`
and links without `.html`, and writes `dist/_redirects` (301) for every other spelling
(`src/static_pages.rs`): one address per page, `/manual/en/` and `/manual/en/stems`.
`tools/og.html` and `tools/logo.html` are the sources of `assets/og.png` (the share image)
and `assets/press/cantus-logo-1024.png`; `tools/touch.html` and `tools/fav32.html` of
`assets/apple-touch-icon.png` and `assets/favicon-32.png`. Re-render them with headless Edge or
Chrome (`--window-size=1200,760`, then crop to 1200×630; the icons with
`--default-background-color=00000000`) when the tagline or the logo changes. The logo is #03:
`assets/press/cantus-logo.svg` is `crates/cantus-ui/assets/logos/03.svg`; `assets/logo.svg` (the
bars' mark) and `assets/favicon.svg` are its 48- and 32-px small masters.

## The effects' with/without excerpts

`assets/fx/audio/*-{without,with}.mp3` are the same excerpt of a demo song with every slot of
one effect bypassed and as shipped (about 4 MB in all). For each effect the program picks, among
the demos that use it, the one where it changes the sound the most and that stays aligned in time
(a pair shifted by even a few milliseconds would flam when switched). To re-render:

```text
cargo run --release -p cantus-ui --example render_fx_ab -- web/assets/fx/audio          # all seven
cargo run --release -p cantus-ui --example render_fx_ab -- web/assets/fx/audio eq,gate   # some
```

Then write the chosen song's name into the effect's `ab:` in `src/units_data.rs` (the run
prints it); an effect with an `ab:` gets the player on its page and in *Hear what they do*.

## The instruments' and effects' pages

`src/units_data.rs` holds every native unit's name, one-line pitch, what it does, its standout
features, presets and pictures (written from the design notes in `docs/plugins/` and
`docs/instruments/`: only what is built, numbers only as measured there); `src/units.rs` draws
the cards and the page a click opens. The pictures are the program's own windows:

```text
cargo run --release -p cantus-ui --example shoot_skins -- target/shots/skins
python tools/units_pictures.py ../target/shots/skins      # Pillow; oxipng if installed
cargo run --release -p cantus-ui --example shoot_skins -- target/shots/skins-es --es
python tools/units_pictures.py ../target/shots/skins-es --es   # the Spanish page's
```

Every picture of a release in order, the cover and the themes included: `tools/PICTURES.md`.

It writes `assets/units/` (the cards and the large pictures, dark and light; `-es` for the
Spanish page, whose pictures show the editors in Spanish) and the README's `docs/images/units/`.

## The plug-ins on their own (round 42)

`/plugins/` and `/plugins/<effect>/` (`src/pages/plugins.rs`) offer each effect as a CLAP and
VST3 plug-in for other DAWs: the release's `Cantus-plugin-<slug>-<platform>.zip` and
`Cantus-plugins-all-<platform>.zip` (`xtask plugin-zips`, `docs/RELEASING.md` L10), linked through
`releases/latest/download/`. `src/plugins.rs` holds the names, the folders per system and the
pages' longer text. A button is live only when `assets/release.json` lists its file, else it is
shown disabled with a note: the site needs no change when a release first carries them. The
pages' bodies are not in the WebAssembly (its budget): the pre-renderer writes them, and also
to `/plugin-parts/<lang>/<page>.json`, which each page fetches; only the players are components.

## The recording mode's and the studio's pictures

`assets/studio/record-*` and `mix-snap-*` (each in EN and ES) come from
`cargo run --release -p cantus-ui --example shoot_showcase -- <dir>` (1920 × 1080, Night and
Paper, EN and ES), converted to WebP at quality 82; the editor's, external gear's, the
surfaces' and ARA's (`-es` for Spanish, ARA's has one) are crops of the round-36 shots in `docs/round36/{editor,external,ara}/`.

## Contrast, motion and pictures (checked on the built site)

Three scripts drive headless Chrome or Edge over the DevTools protocol with Node 22's own
WebSocket — no npm package; `CHROME_PATH` chooses the browser. Each serves `dist/` itself.
From Git Bash, prefix them with `MSYS_NO_PATHCONV=1` (or a page such as `/` becomes a Windows path).

```text
node tools/contrast.mjs [dist] [--quick] [--only /download/,/es/] [--json out.json]
node tools/motion.mjs [dist]
node tools/shoot.mjs <out-dir> [dist] [--only /,/download/] [--full] [--el .selector] [--frames /,24,120]
node tools/frames.mjs [dist] [--page /] [--width 1440] [--cpu 4] [--runs 3] [--css "rules"]
node tools/lcp_graph.mjs [dist] [--runs 3] [--slowdown 4] [--page /] [--quiet]
node tools/same_look.mjs <distA> <distB> [--only /,/es/,/download/]
```

- `contrast.mjs` opens every page (or `--quick`: one of each kind, both languages) in the light
  and the dark scheme, 1440 and 390 px wide, and measures every visible text against the pixels
  behind it (WCAG AA: 4.5:1, large text 3:1). About 2 minutes for `--quick`, 20 for all.
- `motion.mjs` holds `style/motion.css` to its rules: keyframes move only transform and
  opacity, and with reduced motion nothing animates and nothing is left hidden.
- `shoot.mjs` writes the first screen (and with `--full` the whole page) of each page.
- `frames.mjs` scrolls a page 12 px a frame with the CPU slowed (`--cpu 4`) and reports frame
  times; `--css` switches an effect off to find what a cost comes from. Compare two builds back
  to back on a quiet machine.
- `lcp_graph.mjs` is the site budget's LCP taken apart (round 41): Lighthouse's mobile preset
  replays the page on a modelled slow 4G, and its LCP is the end of the last request or task
  it counts. It prints both estimates' requests and tasks with their simulated start and end.
  Same Lighthouse, server and calibrated CPU as the budget. Two things it showed: the home's
  page must stay within two round trips (`tools/wasm_budget.py`), and any request that ends
  before the hero's picture has painted shares the line with it.
- `same_look.mjs` proves a change invisible: two builds, page by page. It compares the style
  as the browser parsed it (every rule, in order) and full-page screenshots, with the app and
  without script. A page that draws differently twice is retried; run it with one build on
  both sides to see which pages do (`/instruments/`, `/effects/…`, at times `/es/`).

## Publishing

`.github/workflows/site.yml` builds the site and publishes it, with `wrangler deploy` and
`web/wrangler.jsonc`, to the Cloudflare Worker that serves cantusdaw.com (static files from
`dist/`; the Worker is named `quiet-bread-21e8` in the dashboard) on every push to `master` that
touches `web/`. It needs the repository secrets `CLOUDFLARE_API_TOKEN` (permission *Account >
Workers Scripts > Edit*) and `CLOUDFLARE_ACCOUNT_ID`. By hand, upload `web/dist` from the
dashboard (*Workers & Pages* > the Worker > *Deployments*).
