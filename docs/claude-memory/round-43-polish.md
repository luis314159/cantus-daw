---
name: round-43-polish
description: "Round 43 visual polish - worktree daw-r43/polish (r43/polish); FINAL for beta.19 b42b8b288 (2026-12-02, whole suite green); blind rematch at 125 % won 5/5 (39.5-28.5, 37-26); review of 112 shots half fixed"
metadata:
  node_type: memory
  type: project
  originSessionId: 9497e129-9698-4cbf-bf99-38702c272213
  modified: 2026-11-29T18:38:20.217Z
---

A polish session runs beside Tympanum's in round 43: worktree `F:\projects\daw-r43\polish`, branch `r43/polish` (never master, never push to cantus-daw). The audit is `docs/round43/polish-audit.md`; the running report `docs/round43/polish.md`; the decisions ADR 0111 §14.

**The owner's bar, 2026-11-28:** beat FL Studio, Bitwig, Studio One and Logic Pro "indiscutiblemente" in visuals and usability, parts made by hand, nothing generic — "que parezca que nuestro producto estuvo en secreto trabajandose 10 anos mas".

**What he said the same day, in order:** "Apruebo todo" (the audit and its deliveries A-F); "sigue asi, me gusta la direccion" (A.1's trial: the night room in planes); "me gusta la tercera" (of four clip-colour strengths: 17.5 % lane = Medium) and "sigue con las notas en color, puedes hacerlo configurable para el user? ... la tercera por default".

**Committed on r43/polish (2026-11-28):** ffb786f46 audit; bd733611f A.1 (Slate Lapis Night's four planes, inks and metal lifted); f5b03dbaa B.1; 48fd90c35 B.2 (`kit::system::Clips::Coloured`, `System::SLATE_COLOURED`, `views::clips_chrome::{in_colour, lane_share, selected_tint, selected_edge}`); e4dd3ce06 B.3 (notes a pastel of the track's hue; Settings > Appearance "Clip colour (dark themes)" = `LookSettings::clips`, Theme/Soft/Medium/Vivid).

**The whole cantus-ui suite is green on r43/polish** (2026-11-28, commit 9702b9bc2: 418 binaries, 3 157 passed, 0 failed, 60 ignored, via `tools/test/ui-batches.sh 20` — batches keep the target small; a workspace dev test build takes ~73 GB on F: and filled the disk for the Tympanum session).

**Later on 2026-11-28/29 (all on r43/polish, nothing pushed):** the WSL check (clippy clean; 8 659 passed, 1 failed — owner_look_e2e restart flake, see below); A.1b Paper's planes (2021e83d3); the second sweep `docs/round43/polish-sweep.md` (52 confirmed findings, c67054c02); F.1 editors fit the screen (693bbc14e), F.2 skins tint the whole room (68e3495f8), F.3 menu disabled rows/shortcuts (b5211421b), F.4 picker header folds (66b63bc5f), F.5 session clips in colour (cb2ea2d2b), U.1 typed values in every kit knob via Ctrl+click (852142432); U.2 the mixer's fader/pan/width/sends via Ctrl+click (d70348632, 2026-11-29; on a send row the knob types, the name still selects the return).

U.3 the inspector's rows, its send level and effect cells (7348678d1; Ctrl+click or the menu's Type a value…; `fx::controls::typed_after_ask` writes the readout only when the field opens — tests/inspector.rs counts a still frame's allocations).

2026-11-29 also: F.6 audio-track rule (b64af2033), F.7 placeholder font + field fills its well (f9c41d136), W.1 Spanish glossary `locales/GLOSSARY.md` + test (fc89351da), D.1 device drops everywhere (6c495595c), C.1 copy/paste inserts and chains (b754f3a88); lib + 97 binaries 1 531 green. Owner asked "¿ya terminaste con lo visual?" — answered no: C and D (hand-drawn fader/knobs/headers, mixer desk) are the big visual part still owed. Before/after page: https://claude.ai/artifact/FfTzm69RxXmn1XCDs6WorS (built by a scratchpad script from polish-shots/audit vs polish-shots/now).

**2026-11-30 (661b9b61c, on r43/polish):** three design agents compared with FL ([[feedback-desk-restraint]], `docs/round43/look-plan.md`); the owner approved from pictures: Slate Lapis **Calm** the dark default (light lapis, Lapis Night's luminance kept on text planes so every contrast holds; ADR 0111 §15, appearance v5), **Grey** and **Intense** (old Lapis Night) options; desk one slab + colour-tile heads, sphere knob (`DeskKnob::Flat`, default) with a ring of light, polished silver cap (`FaderCap::Metal`, default) and **Chrome** (7th cap); raised keys; arrangement header tiles, notes 3-5 pt, six tool icons smooth paths (were pixel-art stairs). Fixed my own earlier regressions: C.1 menu rows pushed Merge back off a 900-high window (moved into Add effect); U.1 typed field allocated per idle knob frame. The bar lines stay lighter than lanes (3:1 rule beats FL's dark 1.5:1 lines). Next: rerun the full suite; then plug-ins as one family (step 4, `--faces=off` shoot ready); Spanish name of the first Appearance tile still elides.

**Not done yet:** Linux `cargo fmt --check`; Exemplar's sample card cut (needs the Edit view to grow, ADR 0024 §8); the quiet ink 4 at 2:1 (delivery D); deliveries C and D; a picture of the Settings clip-colour row.

**Open flake:** owner_look_e2e (a look setting not read back after a restart: right-dock line 470 on Linux, top-bar line 403 on Windows) fails now and then under a full run, never when run alone (18/18). Root cause not found; suspected a stale writer of settings.json. Do not paper over it — find the writer.

**Things I got wrong, so the next session does not:** the audit's "clip name only on the first row" is by design (round 37, `ClipLook::quiet`); the mixer's empty strips 11-47 are the owner's own round-40 answer (dock at the edge, the room filled with the next strips, as FL) — do not remove them without asking, draw them better; reading "in colour" off the veil's alpha broke the classic Cantus Night (veil 50) — its test caught it.

**How to apply:** pictures from `cargo run -p cantus-ui --example shoot_polish` (`--tok=`, `--theme=`, `--clips=`), crops/contrast/ladders from `tools/polish/`. On this machine a Bash heredoc that holds apostrophes can fail to parse: write the script with the Write tool and run it. Never `git stash` in the worktree. Do not touch Tympanum's files. See [[ui-quality-bar]], [[decision-slate-default]], [[feedback-themes-legible]], [[feedback-configurable-looks]], [[round-43-tympanum]].


**2026-12-01/02 (r43/polish, head 9272c7129; all merged or handed to cantus-1e, nothing pushed):**
- The owner chose from mock-ups on real 125 % shots:
  - Paper notes deep, with white names (option C);
  - rack keys raised (option A);
  - the arrangement's form in Sections plus FL-style padded numbered rows;
  - Aequalis in the Pro-Q look;
  - Studio as the default fader cap (each fader in its channel's colour; Metal stays in Settings);
  - mixer cables showing only the selected strip's way out.
- **Fairness rule for comparisons.** Judge at 125 %. A 1920-px screen opens at 125 % (`screen_scale::AT_1920`), and `shoot_polish` now shoots 1.25 by default. The 100 % shots made the text look small; the "small text" finding was that artefact, not a font size.
- **Blind rematch vs FL at 125 %:** Cantus won 5/5 views with both judges (39.5-28.5, 37-26). FL lost much of its score to framing, which only the owner's FL captures can fix.
- **Review of 112 shots** (every view in Night and Paper, en and es, plus 24 units).
  - The first batches are fixed; the open list is in `docs/round43/polish.md`.
  - Still open:
    - unit tags placed on curves (Multiband, De-esser, Anulus, Vetus, Comparatio, Shimmer);
    - empty cards;
    - abbreviations and unitless short pills in Multiband, Latitudo and Culmen (deliberate for room; needs a relayout);
    - Audio page latency labels;
    - English words left in Spanish (Shelf, Presets, Stems, Samplers);
    - topbar Pat/Song on Paper.
- **Waiting on the owner:**
  - Concentus model names Juno/Dimension are Roland marks; rename them as Whammy was?
  - Loquax shrinks to fit at 1920@125 by his v2 verdict; keep that, or shrink its display?
- **Test race fixed** (3217c90f8): lib tests that build a CantusApp install the default theme into the global tokens, so a test that paints after `theme::apply` must re-check.

- **Final r43/polish for beta.19: b42b8b288** (2026-12-02). The whole cantus-ui suite was green in batches (425 + ux_whole_words after the stereo "No" fix) and was handed to cantus-1e. The cut-off was 2026-12-03 18:00, so anything later goes on an **r44 branch**, never on r43/polish.
  - Concentus is renamed to Classic and Spatial (keys unchanged).
  - Loquax and the other tall editors are deferred to r44, where they need a rule and a mock-up for the owner.
  - The rest of the r44 list is in polish.md.
