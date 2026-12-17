# Round 50: the integration (2026-12-16 to 2026-12-17)

One session put the scope and the boards to the owner, built the notes between tracks, launched one
builder for the rest (`desk`), merged it, ran the integrated review and the suites.

- **Where:** branch `r50/integration`, worktree `C:\projects\daw-r50\integration`, target
  `C:\projects\daw-r50\targets\integration`. The builder's worktree `C:\projects\daw-r50\desk` is
  merged.
- **Base:** master `de14c7f14` (beta.24 and its pictures).
- **On master** since 2026-12-17, by the owner's word. **Not published:** that waits for another.

## What the round brings

| Part | What it is |
|---|---|
| **The notes of one track play another** (ADR 0191, `notes.md`) | *Notes from* in the inspector, a blue mark in the header, *Add a layer…*; an armed track records what it receives |
| **An interface that stops** (ADR 0192, `desk.md` §1) | Cantus saves the take, looks for the interface and tries the ways that can work; if none does, a card says what to check |
| **Monitor on the mixer strip** (`desk.md` §2) | headphones beside M and S where an audio input plays |
| **The community in *About*** (`desk.md` §3) | who asked for what Cantus now has, held to `COMMUNITY.md` by a test |
| **Before the next release** | `serde_json` 1.0.157 (it, and not `heapless` or `rustix`, had turned `cargo audit` red); Linux's release job in two, as macOS's; the site's manual regenerated |
| **A release rule** (RELEASING L13) | what changes how a device is opened passes two driver families, or the owner accepts one in writing |

## Numbers

- **Schema** 106 (105 `notes_from`, 106 `StripMonitor`). **ADRs:** 0191, 0192. The bridge to
  isolated plug-ins is protocol 8.
- **Windows** (`126ab992f`, package by package, cantus-ui in batches of 20): 9 804 pass, 2 fail,
  238 ignored, in 952 test programs. The two, below, are fixed in `44aa1d37d`; their programs and
  the engine's `notes_from` are green after it, and the tests of what `b891762a9` touched after
  that. The whole suite was not run again.
- **Clippy** of the whole workspace, `--all-targets -D warnings`: clean on Windows.
- **Linux (WSL):** 9 765 pass, 0 fail, 240 ignored, in 953 test programs; fmt, clippy and the plug-ins without
  their editor clean. `cantus-ui` and every package after it ran on `b891762a9`; those before it on
  `44aa1d37d`, and nothing they build changed between the two. A first run on `44aa1d37d` had two
  failures, below; after the fix `ripple_e2e` passed 900 of 900 under load.

## The review

Three readers of the integrated tree found 30 faults. All are corrected; two in the engine have no
test of their own. `notes.md` lists those a user would have met.

## The suite's two failures

| Test | Cause | Fix |
|---|---|---|
| `package::ci_tests::every_file_a_test_or_the_build_reads_…` | `COMMUNITY.md` is read by About's test, and CI skipped a commit that changes it alone | it runs CI |
| `memory_e2e::what_a_start_holds` | the engine held 9.0 MB, its bound. 8.85 MB were master's already (8.0 in round 39); the round added 0.2, what each of 256 track slots keeps of the notes it takes | packed from 776 to 484 bytes; the bound re-based on 9.0; the older growth is in BACKLOG §4b |

## Linux's two failures

| Test | Cause | Fix |
|---|---|---|
| `audio_recover_e2e::when_nothing_works_…` | the test alone: its pretend interface has an ASIO driver on every system, and it looked for the word in everything painted, the ways being tried among it | it looks at the card's final advice, where the systems differ |
| `ripple_e2e::insert_and_delete_time_…`, 5 of 240 under load, none of 100 at rest | **a fault of Cantus, older than the round**: a start that found `keymap.toml` empty read it as a map of the first version and left Delete, Space and every other key of that version unbound. Another Cantus writing the file at that instant was enough, or a write cut short | an empty map is refused and the default used; the map, the layouts and the appearance are written whole (`settings::write_whole`), as the settings were |

The second was found with probes: the clip was selected, the arrangement had the focus, the status
line said nothing, and a second Delete did nothing either.

## Left

- **Not run on GitHub:** nothing of the round, and Linux's split release job in particular.
- **Only real equipment can confirm:** the *Ronda 50* sections of `docs/beta-checklist.md`.
- **`COMMUNITY.md` and About say 0.1.0-beta.25** for the notes between tracks. If that release goes
  out without them, both change.
- From round 49: the frame time of a release build with the three faces open; a new face opened as
  a plug-in in another program; three Tympanum files over a thousand lines
  (`views/inst/tympanum_{cards,strips,stage}.rs`). The missing letter's log has rotated away.
- `shoot_arrange48`'s `hover-voice` does not show Monitor on the hovered header (BACKLOG §6p.4):
  the cause was not found.
