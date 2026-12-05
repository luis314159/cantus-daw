---
name: round-44-polish
description: "Round 44 visual polish part 2 — F:\\projects\\daw-r44\\polish (r44/polish from 31019b46b); tasks 1-5, FL group A+B, review round 1 fixes committed (07ba58185, 2026-12-03); review round 2, suite, WSL, hand-over left"
metadata:
  node_type: memory
  type: project
  originSessionId: 40a1fb1a-ea1d-4fa9-9c11-ecc1ca5f0a41
  modified: 2026-12-03T17:37:41.609Z
---

Round 44's polish runs in `F:\projects\daw-r44\polish`, branch `r44/polish`, born at `31019b46b`.
- If the release brings fixes to master, **merge master in; never rebase**.
- Builds go through slot.sh at -j 2.
- Before a full suite or a WSL run, tell the other sessions (ListAgents, then SendMessage).
- Timing runs need cantus-1e's OK first.

**Done on the branch (2026-12-03):**
- 782fa8bf1 and 21a03ebd8: tasks 1–5 ([[decision-r44-polish-answers]]).
- ec1428a94: four defects from the FL comparison.
- aa6918867: group A.
  - Display words at 4.5:1.
  - Units dimmed in every face (`text::unit_ink_on`).
  - `segmented::ON_STEP` 2:1, through `controls::key_fills`.
  - `controls::RowOf`.
  - The Audio page's wording.
- b827f9129: group B ([[decision-r44-group-b]]).
  - `knob::under_hand` draws the knob 8 % larger with the pointer in the accent, at 4.5:1 on the body.
  - `knob::drag_to` adds a ±1.5 % magnet at the default; Alt passes through it.
  - Settings labels right-aligned.
  - The Night ladder was not applied.
- a17782861 and f57c781b6: fixes from round 1 of the second review: contrast, cut text, Chorda's pedal bars, value-bar tracks at 3:1, Spanish words.
- 07ba58185: the report's §7, which lists everything still open.

**Second review, round 1:**
- 3 reviewers looked at 288 shots made with the full-coverage shoot script in the session scratchpad (`shoot-all.sh`).
- Reports, outside the repo: `F:\projects\cantus-work\fl-research\review2-{vistas,efectos,instrumentos}.md`.
- 257 findings: 80 fix, 153 polish, 24 idea.
- About 30 fixes are done.
- The rest is listed in polish.md §7 under "Still open". Biggest:
  - small SemiBold text closes the dot of «i» and accents at 125 % (glyph rasterisation);
  - contrast inside unit painters (Tonsor, Cribrum, Saltus, Spatium in Paper, Aequalis tooltip);
  - curves crossing scale labels;
  - Paper's small inks;
  - Spanish: L/R vs I/D, 1K, 1/8D, Exemplar's abbreviations;
  - the position legend's placement.

**Later on 2026-12-03:**
- e78192141: the owner's beta.19 notes, done ([[decision-r44-tools-violets]]).
- b2ae568c7: contrast inside the units' own painters, «1k», «1/8P».
- f7d827880: review round 2. The clock's legend now sits beside the position. The rack's steps get a Paper edge. Three fixes from round 1 had made things worse; they are mended.

Review round 2: reports `review3-*.md` sit beside round 1's.
- About 40 items are still open, listed in polish.md §8. Most are inside units' own display painters: 12 effects and 5 instruments render the same as before.
- Measure contrast on the glyph body, not the peak pixel. A thin glyph's anti-aliasing under-reads by up to 0.6:1.

**Closed 2026-12-03/04:**
- `afe57c51a`: the top bar's numbers after FL's LCD. Position and tempo sit in a sunken glass (`kit/lcd.rs`). The legend is a superscript. There are three faces to choose from (`owner_look::ClockFace`): Gold (default), Fine, Segments.
- `65f079b64` (final): polish.md lists 9 fronts under "Moved to round 45". The owner said: close the round and move what is pending to round 45.
- Windows suite (in batches) green after 8 fixes; clippy is clean.
- WSL: clippy clean. Tests: 8 866 passed, 3 failed.
  - `pack_missing` (8 ms frame) failed only under load.
  - `scene_vector`'s two fixed 2 s gates fail every time in WSL debug (2.30 s). This branch does not change the scene, so they break RELEASING L3 → round 45 should make them ratios.
- Handed over to cantus-1e; cantus-a3 was given WSL back.
- Gotcha: `guarded.sh` writes `/tmp/wsl-<mode>.log` itself, so never redirect the outer command to that same file (the per-test lines are lost; `~/cantus-ci/test-results.txt` in WSL keeps them). To rerun one WSL test binary, run `~/cantus-ci/target/debug/deps/<name>-*` directly with check.sh's `LD_LIBRARY_PATH` (a bare cargo test fails in libdbus-sys).

**Gotcha:** some files under `cantus-ui/tests/` are folders of data, not test targets (`chorda_e2e/`, `inst_look/`). List targets with `ls *.rs`.

Private notes, outside the repo:
- the FL study: `F:\projects\cantus-work\fl-research\README.md`;
- the comparison: `F:\projects\cantus-work\fl-research\comparativa-r44.md`;
- the Night ladders: `F:\projects\cantus-work\fl-research\night-planes-r44.txt`.

See [[round-43-polish]] and [[ui-quality-bar]].
