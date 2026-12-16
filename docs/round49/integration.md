# Round 49: the integration (2026-12-13 to 2026-12-15)

One session drew the boards, put the choices to the owner, wrote the contract, launched the three
builders, merged each delivery, ran the integrated review and the suites.

- **Where:** branch `r49/integration`, worktree `C:\projects\daw-r49\integration`. The builders'
  worktrees are `C:\projects\daw-r49\{concentus,fragor,tympanum}`, all merged.
- **Base:** master `cd75e3df3` (beta.23), plus the contract `84a629678`.
- **On master from 2026-12-16**, on the owner's word, to be rehearsed on GitHub and published as
  beta.24 (`docs/releases/v0.1.0-beta.24.preflight.md`).

## What the round brings

| Part | What it is |
|---|---|
| **Concentus, *La rueda*** (`concentus.md`) | the voices' delays round one dial, Mix its hub, the eight models down its flank, correlation as an arc |
| **Fragor, *Cabezal*** (`fragor.md`) | an oxblood amp head: twelve harmonics as valves in a glass window, the global controls on a brass panel (nickel a choice), the pedals on a rug; In and Out ends a choice, off |
| **Tympanum, *Proscenio*** (`tympanum.md`) | the kit on a stage, its pieces as discs at their true sizes, no cards, the kit's name painted on the kick's head; the mixer built to its board |
| **The face before, kept** (ADR 0190) | each unit's ⋯ ▸ *Face* ▸ *Classic*; no new setting and no schema change |
| **The arrangement's icons** (ADR 0186 §2) | an instrument's icon stays on its header at rest; *Instrument icons* ▸ *On hover* brings round 48's back |
| **Compact's names** | a short Compact desk says a strip's name where it fits: whole, a step smaller or in the icon's place, or not at all |
| **macOS on GitHub** | its suite (`macos-test`) and its packaging (`macos`) are two jobs at once; an xtask test holds it. Not run on GitHub yet |
| **The community** | `COMMUNITY.md`, a *Thanks / Gracias* section in every release's notes (`tools/release/thanks.py`) |
| **A black box for an interface that stops** | `tools/audio/device_watch.ps1` (BACKLOG §6p.3) |

Two mechanisms came out of the three builders' work as one each: `controls::Face` (a cell a unit
paints itself) and `Brush::record` / `replay` with `Baked` (geometry drawn once, refused when the
atlas was packed afresh).

## Numbers

- **Schema** 104, unchanged. **ADRs:** 0190; 0186 §2 amended.
- **Tests, Windows, cantus-ui** (2026-12-15, `40bde6d29`, batches of 20): 3 557 pass, 8 fail,
  62 ignored. The eight, of four causes (below), are fixed in `fbe36e04a`, their binaries and the
  ones the fixes touch green. The whole of cantus-ui was not run again after the fixes on Windows.
- **Tests, Windows, every other package** (`fbe36e04a`): 6 094 pass, 0 fail, 176 ignored (470 test programs, xtask among them).
- **Tests, Linux** (`96efe4ba2`, package by package, four processors): 9 615 pass, 2 fail,
  240 ignored; the two below.
- **Clippy** `-p cantus-ui --all-targets -D warnings` clean on Windows; Linux: clean, with the format check
  and the plug-ins without their editor.

## The review

Three readers of the integrated tree. All they found was fixed by the builders; each report has
its list. What mattered most: kept geometry went stale when the font atlas was packed again; the
painted kit name cost 4 838 quads (now at most 500); Tympanum's first mixer still had the classic
strips and did not say so; Spanish words were cut on Fragor's pedals.

## The suite's eight failures

| Test | Cause | Fix |
|---|---|---|
| `themes_whole_words`, `menus_in_window` | the short Compact strip showed a name cut to "Per…" | the name whole or not at all |
| `fader_cap_e2e` | the Proscenium's mixer always drew its brass cap: *Faders* no longer reached it | brass stands in for the default design only; any other reaches it |
| `slate_window_golden` (4) | the icons at rest | blessed: 176 pixels, all on the four headers |
| `theme_turns_everywhere` | two new test files applied a theme without taking turns | they take turns |

## Linux's two failures

| Test | Cause | What was done |
|---|---|---|
| `machine::the_topology_is_whole` | the run was held to four processors with `taskset`: the system's files list 16, the process may use 4 | passes without the limit; nothing to fix |
| `crash_recovery::killed_mid_edit_…` | it allowed 300 ms beyond the interval for the write; the disk's `fsync` took 2 019 ms (probed, every write with its thread and time; the crash journal's own `fsync` stalled with it) | the test now compares each autosave with the one before it and with when that one landed, not with a fixed time |

Reading that code showed a real gap: the autosave removed the old file and then renamed the new
one into place, so a crash between the two left no autosave. The rename alone replaces it now
(`cantus-project/src/store.rs`, with a test that looks for the file all the while).
Run 26 of the first loop failed before its timing check: this gap or the next one. On WSL, the corrected crash
test four at a time: the old store failed 1 of 240, the autosave's file not found; the new one
never did. The unit test on the old store found no file at 8 867 of 8 192 934 looks, on the
new one at none.

The new store's one failure of 240 was another gap: the autosave was on disk, but the crash
journal's own write was still held by the disk at the kill, so the journal named no autosave and
the next start offered nothing and forgot the session. Recovery now looks where the autosave goes
when the journal names none, and takes it only if it was written since that session began
(`recovery_restore::autosave_of`, with a test for a project with a file and one without). The
final code: 600 runs of 600, with the disk holding autosaves up to 3.2 s.

## Published

Beta.24 went out on 2026-12-16: rehearsal 49754490084 and the tagged run 49812690936, both green on
the three systems (the second on its second attempt: GitHub had no Mac free for the first). The
installers of the three systems were downloaded and match `SHA256SUMS.txt`; the sums of all 142
files match what GitHub holds. The public master is `e30c1b61c`.

The same day, for the site: one address per manual page (`web/src/static_pages.rs`), because Google
reported duplicates without a canonical address, and new pictures of the whole program on the site,
in the README and in the manual, which still showed the program of round 40.

## Left

- **The owner's:** the *Ronda 49* section of `docs/beta-checklist.md`; Penpot's
  access token, which he may renew.
- **Not measured:** the frame time of a release build with the three editors open together, on a
  real screen (the tests count repaints and allocations, not milliseconds); the faces inside an
  exported CLAP/VST3 window in another host.
- **Known differences from the boards:** each report's list. The largest is Tympanum's mixer: its
  strips are 72 points wide, not 80, and the Ambience strip keeps the classic knobs.
- **Small:** three Tympanum files are over a thousand lines; a glyph was missing from the font in
  the owner's log of 2026-12-14 04:04Z and is not yet traced.
- **The Behringer** (BACKLOG §6p.3): the cause is on the USB side and still open.
