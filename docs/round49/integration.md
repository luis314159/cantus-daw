# Round 49: the integration (2026-12-13 to 2026-12-15)

One session drew the boards, put the choices to the owner, wrote the contract, launched the three
builders, merged each delivery, ran the integrated review and the suites.

- **Where:** branch `r49/integration`, worktree `C:\projects\daw-r49\integration`. The builders'
  worktrees are `C:\projects\daw-r49\{concentus,fragor,tympanum}`, all merged.
- **Base:** master `cd75e3df3` (beta.23), plus the contract `84a629678`.
- **Not on master, not published, not rehearsed on GitHub.** The publishing authorisation covered
  beta.23 only.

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
- **Tests, Windows, every other package** (`fbe36e04a`): @@OTHERS@@
- **Tests, Linux** (`fbe36e04a`, package by package): @@LINUX@@
- **Clippy** `-p cantus-ui --all-targets -D warnings` clean on Windows; Linux: @@LCLIPPY@@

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

## Left

- **The owner's:** the *Ronda 49* section of `docs/beta-checklist.md`; his word for master, for a
  rehearsal on GitHub and for beta.24; Penpot's access token, which he may renew.
- **Not measured:** the frame time of a release build with the three editors open together, on a
  real screen (the tests count repaints and allocations, not milliseconds); the faces inside an
  exported CLAP/VST3 window in another host.
- **Known differences from the boards:** each report's list. The largest is Tympanum's mixer: its
  strips are 72 points wide, not 80, and the Ambience strip keeps the classic knobs.
- **Small:** three Tympanum files are over a thousand lines; a glyph was missing from the font in
  the owner's log of 2026-12-14 04:04Z and is not yet traced.
- **The Behringer** (BACKLOG §6p.3): the cause is on the USB side and still open.
