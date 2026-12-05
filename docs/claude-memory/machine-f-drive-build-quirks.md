---
name: machine-f-drive-build-quirks
description: "The owner's second machine (repo at F:\\projects\\cantus): cargo not on PATH, incremental builds fail to link, UAC blocks test exes named *setup*/*update*"
metadata:
  node_type: memory
  type: reference
  originSessionId: d516c3e1-edb8-4b30-8d8c-1f743ad3dca2
  modified: 2026-12-03T06:12:08.538Z
---

Seen in round 23 (2026-10-09) on the machine where the repository lives at
`F:\projects\cantus` (worktrees in `F:\projects\daw-r23\`):

- **cargo is not on PATH** in either shell: prefix Git Bash commands with
  `export PATH="$HOME/.cargo/bin:$PATH"`.
- **Incremental builds break the link** (MSVC LNK2019/LNK2001 on `anon.<hash>.N.llvm.<n>`
  symbols in cantus_engine / cantus_ui / cantus_core rlibs) after a few edit-build cycles
  — the dev profile's opt-level 1 (3 for engine/dsp) with incremental on. `cargo clean -p`
  does not help; turn incremental off in the worktree's untracked `.cargo/config.toml`
  (`[profile.dev] incremental = false`, same for `[profile.test]`) or `CARGO_INCREMENTAL=0`.
- **UAC installer detection**: test executables whose names contain "setup" or "update"
  (`audio_setup*`, `cantus_update`) fail with "requires elevation (os error 740)" and
  never run. Copy the exe to a neutral name (`audio_stp-…exe`) and run it from the crate
  folder to check them; they pass.
- **Backticks inside a double-quoted `python -c "…"` (or any "…" string) run as commands in Bash**: a commit message or file text with `code` spans shipped with the spans empty (2026-12-02, r44/tympanum). Write the script to a file with the Write tool, or use a quoted heredoc (`<<'XEOF'`).
- Python reads a Bash heredoc's *source* as UTF-8, but the console prints em dashes as
  `�` — not a file problem.

**How to apply:** set these up before the first build of a round on this machine; count
the four UAC-blocked binaries by running them renamed when reporting the test total.
See [[cantus-workflow-habits]].

- WSL's disk image (Ubuntu 24.04 ext4.vhdx on C:) grows with ~/ci-*/target and never shrinks: delete targets/old ci clones inside WSL, then `wsl --shutdown`, `wsl --manage Ubuntu-24.04 --set-sparse false`, and diskpart (admin, UAC — owner accepts) `select vdisk file=… / attach vdisk readonly / compact vdisk / detach vdisk`. A sparse image + fstrim freed only 1.5 GB; diskpart on the non-sparse one 146 → 19 GB (2026-11-13).
- Never give two worktrees of the same workspace one target-dir: cargo's path-crate metadata hashes are relative to the workspace root, so they overwrite each other's crates and link the other branch's code (round 40: drums-gen/drums-hyb, fix-e/fix-f). One target per worktree.

- **The Ubuntu-24.04 WSL image now lives on F:** (`F:\wsl\Ubuntu-24.04\ext4.vhdx`), not C:. A full `check.sh test` on top of a stale ~/cantus-ci/target (89 GB, mostly old test exes) grew it from 97 to 135 GB and took F: to 4.7 GB (2026-12-02). Before a Linux test, delete the test exes inside the image: `find ~/cantus-ci/target/debug/deps -maxdepth 1 -type f -perm -u+x ! -name '*.so' -delete; rm -rf ~/cantus-ci/target/debug/{examples,incremental}`. Freed blocks are reused, so the file does not grow. Guard on F:.
- **A full `cargo test --workspace` fills ~85 GB of target** (2026-12-01, r43 integration on C:): deps 60 + incremental 12 + examples 12. On a reused target it took C: to 0 MB and the link failed (os error 112). Before a full suite, start from a clean target, set `CARGO_INCREMENTAL=0`, and run a df guard that kills the cargo tree under 10 GB free.
- **Never point CARGO_TARGET_DIR of one worktree at another worktree's target** (2026-11-21): cargo kept a cantus-dsp rlib built from a master-based worktree as fresh for r41/integration, and the next suite failed to compile (`cantus_dsp::fides` not found) though the source was right. Fix: delete that target. Sharing is only safe between trees of the same code.
