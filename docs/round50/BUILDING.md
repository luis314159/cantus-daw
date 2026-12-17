# Round 50 — notes between tracks, an interface that stops, Monitor on the strip, the community

Base: `r50/integration`. The owner approved the boards in `docs/round50/design/` on 2026-12-16,
every question answered with the recommendation:

1. *Notes from* lives in the inspector, with a blue mark in the track's header (board `notes-A`).
2. *Add a layer…* is in the track's menu (board `layer`).
3. A muted source still feeds the tracks that take its notes.
4. An armed track records the notes it receives; *Write the notes it receives* does it at once.
5. Three taps: before the source's note effects, after them, what its plug-in generates.
6. Monitor on the strip, beside M and S, only on strips with an audio input (board `monitor-A`).
7. An interface that stops: Cantus tries by itself, saving the take first (board `audio-stops`).
8. The community band in *About*, hidden while nobody is on it (board `about`).

## Who owns what
| Builder | Branch | Files |
|---|---|---|
| notes (the integrator) | r50/integration | `cantus-core`, `cantus-engine/src/{graph,processor*,notefx}`, `cantus-host` (note output), `cantus-project`, the inspector's and the track header's *Notes from*, `locales/areas/notes_from.*` |
| desk | r50/desk | `cantus-ui/src/audio_setup/`, the audio banner and popover, `cantus-engine/src/devices*` where a recovery needs it, `views/mixer*` (the Monitor button), `views/about*`, `locales/areas/{audio_recover,strip_monitor,community}.*` |

Anything else: keep the change small and additive, and say so in the report.

## Rules
- `CLAUDE.md` holds. Tests first; one end-to-end test a feature, through `CantusApp::assemble`
  and the real wiring. The board is the spec; where the kit or a real state differs, decide and
  write it in the report.
- No GPL code into the MPL crates. Nothing on the audio thread allocates, locks or does I/O.
- Both locales; colours are tokens; no stock widgets; nothing cut or overlapping at 75–200 %.
- New code in new files rather than growing one past ~900 lines.

## Building
One cargo at a time on this machine:
`export CANTUS_SLOTS=1; nice -n 15 bash tools/build/slot.sh cargo …`, from your worktree, with the
untracked `.cargo/config.toml` already there (never commit it). Stop and report under 10 GB free
on C: or 8 GB on F:. Never `cargo test -p cantus-ui` whole: run the test binaries you need
(`tools/test/ui-batches.sh`). `rustfmt --edition 2021` file by file. Clippy with `-D warnings`.

## Git
Commit often on your branch, by explicit path. Never push; never touch `master` or another branch.

## Finish
`docs/round50/<name>.md`: what was built, pictures, what differs from the board, the tests and
their results, what was not verified. Then report.
