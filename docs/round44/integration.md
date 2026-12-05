# Round 44 — the integration and 0.1.0-beta.20 (2026-12-04)

The owner chose on 2026-12-04 to cut **0.1.0-beta.20** from round 44 integrated (memory
`decision-beta20-then-r45`). One session (cantus-52) merges, tests and publishes it
(`decision-r44-integrate-publish`). Round 45 follows.

- **Where:** branch `r44/integration`, in the worktree `F:\projects\daw-r44\polish` (its
  target was warm from the polish).
- **Version:** `0.1.0-beta.20`. The notes are in `docs/releases/v0.1.0-beta.20.md`.

## What is in it

Every branch was merged with `--no-edit`, and each merge commit names the SHA it took.

| Branch | SHA taken | What it brings |
|---|---|---|
| `r44/polish` | 65f079b64 (the base) | The top bar's numbers in LCD glasses, in three faces (Gold, Fine, Segments); the arrangement's tools as line icons and a redrawn transport; Violet Night and Ultraviolet Paper, with the themes shown as dark/light pairs; knob hover and the default-value magnet (Alt passes through); the clarity pass (4.5:1 text, no cut figures, Settings labels aligned to their controls, "→ … dB" sends, I/D pan in Spanish) |
| `master` | 4ab2c5dec | beta.19's STATUS and preflight |
| `r44/chorda-law` | 228a07c5b | Chorda's candidate 19: a soft note darkens the way a real piano's does, at candidate 18's level (DSP_VERSION 24), with the owner's ABX verdict (no audible difference overall: it ships, and his notes are kept for later) |
| `r44/catalog` | a96420f9e | Odin 2 (CLAP) reopens (a value back from 32 bits is the same value); *Paper Lanterns*' worn keys in tune with the guitar; the research on free instruments and pack groups |
| `r44/shorts` | b6e77f9cc | the v-score take in `film.rs` (the piano roll maximised, the staff under it) |
| `r44/tympanum` | 1e5f56549 | backlog and listening entries only (the model-7 golden moves to round 45) |

There was **one textual conflict**: `docs/BACKLOG-excellence.md`, where chorda-law and
tympanum both wrote Arcus's and the piano's entries. Both sides were kept. No two branches
collided on schema, DSP_VERSION or ADR numbers.

## What the integration added

- **8f86ebb60, the timing gates (RELEASING L3).** Two cantus-ui gates checked a fixed number
  of milliseconds, and WSL failed them under load in round 44's Linux check. Each now compares
  against a reference timed beside it:
  - `scene_vector`: the lid's worst rebuild against a closed upright's picture (< ×4,
    measured ×1.49–1.80), and the kit's picture against the same reference (< ×5, measured
    ×2.03–2.49);
  - `pack_missing`: the median edit frame against the median plain frame (< ×10, measured
    28.3 µs against 27.7 µs).
- **8b497d9c5, the version.** `0.1.0-beta.20` in `Cargo.toml`, `Cargo.lock` (via `cargo update
  -w --offline`) and the CLAP host's doc comment; the release notes in both languages.
- **319df09a1, `SUITE_PER_PACKAGE=1` in `tools/test/suite-windows.sh`.** The workspace's tests
  run package by package, and each package's test executables are deleted after it. The run
  stops under 10 GB free (RELEASING L11: a whole test target is ~85 GB).

## Results

| Run | Tree | Result |
|---|---|---|
| Windows, cantus-core, -dsp, -rt, -engine | 319df09a1 | 4 207 passed, 0 failed, 156 ignored |
| Windows, the remaining packages (`SUITE_FROM=cantus-project`) | 1823dff7f | 1 491 passed, 0 failed, 16 ignored |
| Windows, cantus-ui in batches of 20 | 1823dff7f | 3 219 passed, **1 failed** (`owner_look_e2e`, below), 60 ignored |
| **Windows, the whole workspace** | 1823dff7f | **8 917 passed, 1 failed**, 232 ignored |
| After the fix: cantus-ui `--lib`, `owner_look_e2e` ×40, the picker's six test files; clippy `-D warnings` (cantus-ui, all targets); rustfmt | a21144581 | 685 + 6 + 41 passed, 0 failed; `owner_look_e2e` 0 fails in 30 parallel and 10 serial runs (8 in 30 before); clean |
| Linux in WSL, the whole workspace | a90685721 (970ef2e0b plus a backlog entry) | **8 877 passed, 0 failed**, 234 ignored (a first run's `frame_budget` miss came from my own publish and gitleaks running beside it: 5/5 alone, 0 in 12 whole-binary runs, and green in this rerun) |
| Rehearsal 1, run 47470681534 | public 381e5ebe | Linux `fmt` failed on `examples/film.rs`; cancelled, fixed in 970ef2e0b, and `tools/wsl/check.sh clippy` now runs fmt first |
| **Rehearsal 2, run 47473957153** (fmt, clippy `-D warnings`, `cargo test --workspace --no-fail-fast`) | public b93e4fbd (private 970ef2e0b) | green on Windows (tests 171 min), Linux (186 min) and macOS (174 min, no quarantine) |
| **Release run 47507939363**, tag `v0.1.0-beta.20` | public 5eb4a8ed (private 440ba5a3c, the preflight) | green on all three systems at the first run; the release has 143 assets; public master fast-forwarded to it |

## The one failure: a user's settings written over by the picker (fixed, a21144581)

`owner_look_e2e`'s `the_inspector_shows_value_bars_unless_the_setting_keeps_the_slim_ones`
failed once in the suite: a look choice was found at its default after a restart. It is the
miss that had been quarantined on macOS since 2026-11-29. On Windows the whole binary
failed 8 runs in 30, and it failed with `--test-threads=1` too.

- **Ruled out:** a failed read or rename (a probe in `Settings::load` and `save` saw none).
- **Found:** a probe on every `store_settings` named the caller and the thread, and a
  backtrace (cantus-ui alone built with line tables) named the path.
  - The picker's thumbnail warm-up (`picker_thumbs::warm_start` → `picker_snap::capture`)
    draws each editor in a scratch `CantusApp`, built by `from_parts`. That app's
    settings are the defaults, and its paths are the user's data folder.
  - Chorda's Play view shows a one-time notice (`chorda_play::moved_once`) that stores the
    settings. So the worker wrote the scratch app's defaults over the user's
    `settings.json`.
- **What a user saw:** since beta.18, on a launch that made the thumbnails (after an update
  or a theme change), a user who changed nothing else before closing came back to every
  setting at its default.
- **The fix:**
  - `CantusApp::scratch` makes `store_settings`, the layouts' writes, `store_keymap` and
    `store_appearance` do nothing, and `picker_snap::stage` sets it.
  - `a_thumbnails_scratch_app_never_writes_the_users_files` holds it.
  - The macOS quarantine is lifted, so the macOS rehearsal is the check there.
  - The release notes say it in both languages.

## The disk

- **The first suite run stopped** at 14:47, after cantus-engine, with only 7 GB free on F:.
  Another project's build (`F:\projects\fabrum`, 52 GB) had grown on the same disk while the
  suite ran. This tree's own target was 4.6 GB.
- **The lesson for RELEASING L11:** a suite's disk floor protects only against itself.
  Before a release suite, ask **every** session on the machine to hold its builds, not only
  Cantus's.
