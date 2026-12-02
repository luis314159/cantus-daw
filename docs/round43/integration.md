# Round 43 — the mid-round integration (2026-12-01 … 12-02)

The owner asked for round 43's branches to be tested together mid-round, as CLAUDE.md's
"merge first deliveries early and run the integrated-tree review mid-round" asks.

- **Where:** branch `r43/integration`, built in the worktree `C:\projects\daw-r43\arcus-ship`
  (its target was warm from Arcus's ship).
- **Not changed:** master and the public repository. The release is not built yet; that
  waits for the owner.

## What is in it

Every branch merged with `--no-edit`. Each merge commit names the SHA it took.

| Branch | SHA taken at the checkpoint | What it brings |
|---|---|---|
| `r43/arcus-ship` | 79de527c6 (the base) | Arcus in the picker and in `InstrumentKind::ALL`, *Cedar Creek* and the *Canon in D* demos, the canon's continuo at A = 440 Hz, every demo at one concert pitch (`every_demo_plays_at_one_concert_pitch`) |
| `r43/abx-arcus` | 8748e31b5 | the owner's blind kits for Arcus's four instruments |
| `r43/shorts` | df7478ebf | `tools/video/shorts/` (README, make.sh, render.mjs, short.*, voice/) and the takes v-stems, v-master, v-shido, v-sidechain in `film.rs`; `PianoRollView::grid_rect` |
| `r43/tympanum` | 08f6e12c3 | Tympanum model 7's struck pieces (the kick's struck model, the plate, the field's click power, tom 2's joint fit), schema 90, DSP_VERSION 21, `docs/MODELLING.md` (with the CLAUDE.md item that points at it) |
| `r43/polish` | 3217c90f8 | the visual polish: Calm and the desk, 3:1 disabled inks in every theme, the cable defaults, the EQ's Pro-Q look, the blind-rematch answers, the Studio fader cap default, the session-test race fix |

There was **one textual conflict**: `docs/beta-checklist.md`, where Arcus's listening
section and Tympanum's cymbal measurements were both added at the same place. Both were
kept. No two branches collided on schema, DSP_VERSION or ADR numbers.

## Results

| Run | Tree | Result |
|---|---|---|
| Workspace suite, Windows (`cargo test --workspace --no-fail-fast`) | ea5ad9dbc | **8 889 passed, 0 failed**, 232 ignored |
| Workspace clippy `-D warnings`, Windows | ea5ad9dbc | clean |
| Linux in WSL (`tools/wsl/check.sh r43/integration clippy` then `test`) | ea5ad9dbc | clippy clean; **8 849 passed, 0 failed**, 232 ignored |
| `cargo fmt --all -- --check`, Linux | ea5ad9dbc | clean |
| cantus-dsp + cantus-ui, Windows, after the newer heads | 5dfc3ab68 | 4 776 passed; one failure (below) |
| cantus-dsp + cantus-ui + workspace clippy, Windows | **2a7f4b4ba** | **4 777 passed, 0 failed**, 187 ignored; clippy clean |

**The one failure.** `views::session::tests::a_slots_clip_is_painted_as_the_arrangements_where_clips_are_in_colour`
failed once on 5dfc3ab68.

- **The cause:** a race on the process-wide theme tokens. Any lib test that builds a
  `CantusApp` installs the default theme while this test paints in Slate Lapis Night.
- **How it showed:** alone it passed; in the whole `--lib`, it failed one run in three.
- **The fix:** polish's 3217c90f8 measures again, up to 20 times, until the installed tokens
  are the ones it painted with. Five whole-lib runs were green after it.
- **Still open:** a sturdier fix is one lock for every test that installs a theme.

**Tympanum's CPU, measured in a quiet window** (cantus-a3, full_kit_cost, generation 7): the
click's power costs about 1 % of a piece's own cost and nothing measurable on the whole kit.
The kit read 101.2 % of a core with the change and without it.

## What it took on this machine

- **A full workspace test target is about 85 GB** (deps 60, incremental 12, examples 12).
  - On a target already holding the Arcus builds, it filled C: to 0 MB and the link failed
    with os error 112.
  - The suite was re-run from a clean target with `CARGO_INCREMENTAL=0` and a df guard that
    stops the run under 10 GB free.
  - The test executables were deleted between passes (47 GB).
- **The guard's first version killed every `cargo.exe` on the machine,** other sessions'
  builds too. It now kills only its own process tree (`/proc/<pid>/winpid`, `taskkill /T`).
- **The WSL image is `F:\wsl\Ubuntu-24.04\ext4.vhdx` (97 GB), not on C:.** Its guard watches F:.

## Still to come in (newer than the checkpoint)

- **`r43/polish` 9272c7129:**
  - the visual review's first batch;
  - Arca's enamel plate;
  - "1/8D" for dotted notes;
  - the segmented kit pill;
  - the start page's On/Off rows.
  - Note for other branches: tests that search "1/8·", or that click *Show at start*'s old
    lamp, need the new forms.
- **`r43/tympanum` 0cc40d2e5:** its newer commits.
- **`r43/shorts`:** the v-midi take, uncommitted while its English version waits for the
  owner's word.
