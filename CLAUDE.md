# Working on Cantus — conventions for Claude (and anyone else)

Cantus is a free, open-source (application GPL-3.0-or-later, engine crates MPL-2.0 — ADR
0047) DAW in Rust, FL Studio-shaped, made by
Luis Ángel Almazán with Christian values (motto: Colossians 3:23 — "whatever you do, work at
it with all your heart"). The owner writes in Spanish; the repository is written in English.
The final goal is to be, undeniably and measurably, the best DAW in the world — free or
commercial — in features, performance, quality and stability (`docs/BACKLOG-excellence.md`
§0, its scorecard); excellence over speed.

## Read first

1. `docs/STATUS.md` — the handoff: the header, **"The next session"** at the top, then the
   newest round's section. It is the single source of truth for what exists and what is next.
2. `docs/BETA.md` — the road to the first public beta.
3. `docs/DEVELOPING.md` — setting up a machine, building, testing, packaging.
4. `docs/adr/` — every structural decision (Context / Decision / Consequences / what the
   tests hold). `docs/BACKLOG-excellence.md` — what stands between Cantus and excellent.
5. The newest `docs/roundNN/` — the briefs and every builder's report.
6. `docs/claude-memory/` — Claude Code's memory from the first machine; its README says how
   to restore it on a new one. Copy the memory back there at the end of each round.
7. **Before any release: `docs/RELEASING.md`** — the lessons every earlier release paid
   for. A tag builds nothing until `docs/releases/v<version>.preflight.md` ticks each one
   and names a green rehearsal (a hand-run of `release.yml`) of the same code.
8. **Before modelling an instrument or judging one: `docs/MODELLING.md`** — the lessons
   every model paid for, and the gates a voice passes before it is called done. Four of
   this round's cymbal deliveries sounded wrong with every spectral test green; each rule
   there is a measurement that caught one.

## How work is done here

- **Every mutation is a `Command`** with an exact inverse (ADR 0004); new commands get arms
  in the undo fuzz (`crates/cantus-core/tests/undo_invariants.rs`) and `cmd.*` strings.
- **Tests first.** Null tests before DSP or engine wiring: a control at its default touches no
  sample, to the bit; block-size independence at tolerance 0; offline render equals real
  time; parallel equals serial. Golden hashes change only on purpose, in one commit with a
  `DSP_VERSION` bump and the measured size of the change (`CANTUS_GOLDEN_DUMP`).
- **Real-time rules (ADR 0005):** the audio thread never allocates, locks, blocks or does
  I/O (`rt_memory.rs` counts it). `cantus-engine` is `forbid(unsafe_code)`; OS/unsafe code
  lives only in `crates/cantus-rt`. Never let a spinning thread run inside MMCSS.
- **Tests that pass on a runner too** (`docs/RELEASING.md` L3–L5; beta.15 failed on each):
  a timing test compares with a reference timed beside it, never a fixed ms or share of a
  core, and one binary's timing tests take turns; nothing depends on `read_dir`'s order
  (ext4 hashes it); a start-up clean-up leaves another live process's work alone (a lock) —
  one binary's tests share a data folder, as two Cantus windows do.
- **No quarantine without the cause hunted the same day** (`docs/RELEASING.md` L12). Loop the
  failing test alone, in its whole binary and with `--test-threads=1`, 30 runs or more, on
  Windows and in WSL. Then probe every write with its caller, its thread and a backtrace.
  Beta.18's macOS quarantine hid a real user bug for two releases.
- **Deterministic maths:** DSP calls `cantus_dsp::math::*`, never std's transcendentals
  (clippy `disallowed-methods` enforces it).
- **A model change is a schema bump** in `cantus-project` (`SCHEMA_VERSION`, a migration even
  if it writes nothing, `cargo run -p cantus-project --example write_fixture` for
  `fixtures/vN.cantus`); every old fixture must keep loading.
- **Every structural decision gets an ADR**; **STATUS.md is updated** at the end of a round
  (header with the test count, "The next session", a round section).
- **Strings** go in both locales (`crates/cantus-ui/locales/**/*.{en,es}.txt`, one area file
  per feature); the i18n test requires every English key in Spanish.
- **UI is the hand-drawn kit** (ADR 0024, `crates/cantus-ui/src/kit/`): no stock egui
  widgets in views, no literal colours, no `FontId::new` — lints enforce it. FL Studio is the
  visual reference; labels in clear label/value units, nothing that collides. **Look at what
  you build**: `cargo run -p cantus-ui --example shoot -- <dir> …` renders PNGs on the CPU.
- **One distributed build works with every audio driver** (WASAPI and ASIO); never ship
  feature-gated editions. Test real drivers in duplex before calling device work done, and
  never load an ASIO driver whose interface is unplugged.
- `THIRD-PARTY-NOTICES.md` is generated (`cargo run -p xtask -- notices`); a test fails when a
  new crate has no notice or an unapproved licence.
- **Licences (ADR 0047):** `cantus-core/dsp/engine/project/rt` are MPL-2.0 (never copy GPL
  code into them), the rest GPL-3.0-or-later; an outside contribution is merged only with
  the CLA agreed (`CLA.md`); the name and logos are the owner's marks (`TRADEMARKS.md`).
- **CI is Windows and Linux with `RUSTFLAGS=-D warnings`** and `cargo fmt --all -- --check`:
  code behind `#[cfg(windows)]` leaves Linux-only dead-code warnings a Windows build never
  shows. Before pushing, run `cargo fmt --all` and the Linux check in WSL
  (`tools/wsl/check.sh <branch> clippy|test`, `docs/DEVELOPING.md` §4).
- Commit only when the owner asks; never stage or discard the owner's own uncommitted work.
  Stage by explicit path (`git add <files>`, `git commit -a` for tracked files) — never
  `git add -A`/`git add .` or a whole folder that may hold the owner's untracked files.
- **A feature is done only with an end-to-end test** that reaches it the way a user does —
  through `CantusApp::assemble`/the boot path and the real engine wiring — not only unit
  tests of its parts (round 36: an external instrument had dozens of green tests and never
  sounded in the app).
- **Protocols and file formats are tested with bytes from outside sources** (the published
  spec, a capture, a reference file), never only against our own emulation or writer — an
  emulation that shares our mistake proves nothing (round 36: HUI's tables).
- **Real hardware and real users outrank more process**: what only a device, a driver or a
  user can confirm goes in `docs/beta-checklist.md` with the exact steps, and the round's
  report says plainly what was verified only in emulation.

## The owner's standing direction

- **FL Studio is the reference** — for the mixer (feature by feature), the workflow and the
  look — with the best ideas of Ableton, Bitwig, Logic, Studio One and FabFilter-class
  plug-ins on top. Ours should end up *better*, not a clone. Research notes live in
  `research/`, with the reference screenshots of other products (the repository is
  private; take them out of the history before it is ever made public — `docs/BETA.md`).
- **The UI must look first-rank** (the owner found an earlier one "ugly, plain"): clear
  label/value units, no loose words, nothing that overlaps, panels resizable and movable,
  every overflowing area scrollable, navigation fast. Hand-drawn vector components, with a
  measured frame budget.
- **Performance better than anything on the market** is the current priority after the
  beta blockers (`docs/BACKLOG-excellence.md` §4b, ADR 0031): take the best ideas of current
  engines and of the papers.
- **Christian values, respected choices:** a Reina-Valera verse (RVR1960 within its
  quotation allowance) greets the user at start in the interface's language — on by
  default, with an off switch for those who do not share the belief.
- **Professional recording, mastering on the master channel, free instruments and sounds**
  (sample packs download on demand, never in the repository — ADR 0030).

## Parallel builders (how the big rounds are run)

1. A **contract commit** declares the shared types, signatures, schema/ADR numbers and empty
   locale areas, plus `docs/roundNN/BUILDING.md` (rules + who owns which files) and briefs.
2. One **git worktree per builder** (`git worktree add -b rNN/<name> ../daw-rNN/<name> <base>`)
   with an untracked `.cargo/config.toml` (`[build] jobs = 4`, `debug = 0` for dev/test) so
   several builds fit on one machine. One owner per hot file (e.g. `processor*.rs`).
3. Builders commit WIP often (sessions can be cut by API errors — resume them, context intact),
   write files in pieces under ~300 lines per tool call, and finish with
   `docs/roundNN/<name>.md` and a report.
4. The integrator merges every branch into `rNN/integration`, resolves the (usually additive)
   conflicts, renumbers schema/ADR collisions, runs the whole suite and clippy, writes
   STATUS, builds the release, and only then — when the owner asks — merges to `master` and
   pushes. Delete builders' `target/` folders once merged; disk fills fast (~9 GB each).
5. **Rounds stay small**: two or three features, not five. The cross-feature bugs are the
   worst ones and no per-branch review sees them, so **merge first deliveries early and run
   the integrated-tree review mid-round**, not only at the end. Reviews per branch stay
   (one agent each, ≤ ~6 per round's review step).
6. **Disk before every suite**: the main tree builds with `CARGO_PROFILE_DEV_DEBUG=0
   CARGO_PROFILE_TEST_DEBUG=0` (a full-debug `target/` reached 100 GB in round 36 and broke
   the build with nonsense errors); check `df -h /f /c` before a workspace build.

## Machine quirks seen on the owner's PC

- The Bash tool is Git Bash: a heredoc delimited by `EOF` fails to parse — use another
  delimiter (`XEOF`) or write scripts with the Write tool.
- A corporate proxy (Zscaler) may quarantine a download for ~10 minutes and answer with an
  HTML page meanwhile: verify what arrives (a zip starts with `PK`, an exe with `MZ`), wait,
  retry. **Never bypass the proxy or TLS checks.**
- `core.autocrlf=true`: compare files ignoring CR when merging by hand.
