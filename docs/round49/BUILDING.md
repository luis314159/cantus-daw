# Round 49 — building the three faces (ADR 0190)

Base: `r49/integration`. One worktree a builder: `C:\projects\daw-r49\<name>` on `r49/<name>`,
with the untracked `.cargo/config.toml` (jobs 2, no debug, not incremental) — never commit it.

## Read first
`CLAUDE.md`, `docs/adr/0074-*.md`, `docs/adr/0190-*.md`, your unit's approved boards in
`docs/round49/design/` (the SVG holds the measures; the PNG is what was approved).

## Who owns what
| Builder | Branch | Files |
|---|---|---|
| concentus | r49/concentus | `views/fx/concentus*.rs`, `kit/skin/modulation.rs` (Concentus's sheet only), `locales/areas/face_concentus.*` |
| fragor | r49/fragor | `views/fx/fragor*.rs`, `pedal_draw.rs`, `valve_draw.rs`, new `views/fx/fragor_*.rs`, `kit/skin/side.rs` (Fragor's sheets only), `locales/areas/face_fragor.*` |
| tympanum | r49/tympanum | `views/inst/tympanum*.rs`, `views/inst/frame.rs`, `scene/` (the bass drum head's name), `kit/skin/instruments.rs` (Tympanum's sheet only), `locales/areas/face_tympanum.*` |

Anything else (the kit, shared frames, `unit_view.rs`, `i18n.rs`) — keep the change small and
additive and say so in your report. New files under ~300 lines a write; new code goes in new
files rather than growing a file past ~900 lines.

## Rules
- **The board is the spec.** Match its composition, proportions, colours and type at 1×; where the
  kit cannot or a real state differs (long names, other models, 75–200 %, smaller windows), decide
  and write it in your report.
- **Every control of today's editor keeps working** — same parameter, menu (*Modulate…*, MIDI
  learn, automate), keyboard focus, AccessKit name, hover help, reset on double click.
- **The face before stays** as `views::fx::unit_view::face::classic(unit)`: move today's code, do
  not rewrite it. ⋯ menu: a band `face.band`, two radio rows — your face's name
  (`face.<unit>.new`) and `face.classic` — like Vetus's record/cassette
  (`views/fx/vetus.rs`: `set_view` at once, `app.set_unit_view` to keep it). Choosing *Classic*
  also switches the skin sheet back to today's.
- **Colours are tokens or the skin's sheet**, never literals; no `FontId::new`; no bitmaps; static
  bodies cached once (the kit's cache), only small things animate; nothing allocates per frame
  that did not before.
- Words are label/value with units; nothing overlaps or is cut at 100 and 200 %, in English and
  Spanish; text 4.5:1 and control shapes 3:1 in every theme preset (`skin::contrast_failures`).
- Both locales for every new string.
- **Tests first** where there is logic (the view choice, hit areas, mappings); one **end-to-end**
  test per unit through `CantusApp::assemble` (ADR 0190, *What the tests hold*).

## Building
One cargo at a time on this machine:
`export CANTUS_SLOTS=1; nice -n 15 bash tools/build/slot.sh cargo …` (from your worktree).
Stop and report if `df -h /c` shows under 10 GB free. Build only `cantus-ui` and what you need;
never the whole workspace. Photograph your face (`cargo run -p cantus-ui --example shoot_skins --
<dir> <unit> --drawn`, and `--night`) to `docs/round49/<unit>/`, and compare with the board:
`python tools/shots/beside.py <board.png> <shot.png> <out.png>`. **Look at what you built.**
`cargo fmt` fails on Windows for the whole workspace: run `rustfmt --edition 2021` file by file.
Clippy your crate with `-D warnings` before finishing.

## Git
Commit work in progress often on your branch, staging by explicit path. Never push, never touch
`master` or another branch. End messages with
`Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## Finish
`docs/round49/<unit>.md`: what was built, the pictures, what differs from the board and why, the
tests, what was not verified. Then report.
