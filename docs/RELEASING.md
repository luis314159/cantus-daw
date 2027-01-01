# Releasing Cantus — read this before every release

A release is a tag on `cantus-daw` that `release.yml` builds, tests and publishes for three
systems (`docs/DEVELOPING.md` §5, ADR 0067). This page holds **the lessons every earlier
release paid for**, and the release enforces them: `release.yml`'s first job,
**preflight** (`tools/release/preflight.sh`), refuses a tag unless
`docs/releases/v<version>.preflight.md` ticks every lesson below and names a green
rehearsal of the same code. A lesson added here without a line in the checklist's
template fails the workspace's tests (`xtask`, `package_ci_tests.rs`).

beta.15 (2026-11-19) is why: its run failed six times, one cause at a time, each costing a
new run of two to four hours and a moved tag. Every cause belonged to a kind an earlier
round had already met.

## The procedure

1. **The candidate.** The version (`bash tools/release/bump-version.sh <version>`; the site reads
   `Cargo.toml`), the release notes
   `docs/releases/v<version>.md` (from `TEMPLATE.md`), the round's suite green on Windows
   and in WSL (`tools/wsl/check.sh`). The notes' *Thanks / Gracias* name everyone whose
   issue, idea or question the release answers (`python tools/release/thanks.py --log
   <last tag>..HEAD`; commits name the issue they answer as `#N`), and those entries move
   from `COMMUNITY.md`'s *On the way* to *Shipped*. Publish it to `cantus-daw` (`tools/public/publish.sh`).
   **When the release changes the site** (a unit's card; the version on the download page —
   every release's `Cargo.toml` redeploys it), publish the candidate as a branch instead:
   `PUBLISH_BRANCH=rc/<version> bash tools/public/publish.sh <private-folder> --push`. The
   site deploys on every push to the public master, so a candidate pushed there shows what
   the downloadable release does not have yet (beta.17: Fides and Nitor while beta.16 was
   the download). Rehearse and tag on the branch; publish `master` once the release is out
   (the same commits: a fast-forward).
2. **The rehearsal.** On `cantus-daw`: *Actions → Release → Run workflow* on `master` (or on
   the candidate's `rc/<version>` branch). It
   runs the release's three jobs exactly — clippy, the **whole** suite (`--no-fail-fast`)
   and every package — and publishes nothing. If any job fails, read **every** failure in
   the run, fix them all in one commit, publish, rehearse again (L7).
3. **The checklist.** Copy `docs/releases/PREFLIGHT.md` to
   `docs/releases/v<version>.preflight.md`, write the green rehearsal's run id and commit,
   and tick each lesson only after checking it for this release. Commit and publish: this
   commit changes **only** files under `docs/releases/` — anything else needs a new
   rehearsal, and preflight refuses the tag.
4. **The tag.** `git tag v<version> && git push origin v<version>` on `cantus-daw`, with
   the owner's OK. Preflight checks the checklist and the rehearsal through the GitHub API,
   and only then do the three systems build.

## The lessons

### L1 Rehearse before the tag

Tag only a commit whose code a hand-run *Release* (`workflow_dispatch`) passed on all three
systems; the tag's commit may differ from it only in `docs/releases/`.
*Paid for:* beta.15 was tagged first and tested after; every failure moved the tag again.
*Check:* the run id in the checklist is green, on `release.yml`, run by hand; preflight
verifies both and the diff.

### L2 The whole suite runs, and fits its job's time limit

Every `cargo test --workspace` in `release.yml` runs with `--no-fail-fast`, so one run
shows every failing binary. Each test job's `timeout-minutes` must hold the **whole**
suite with room to spare: read the rehearsal's step times, and raise a limit that is under
1.5× them in the same commit.
*Paid for:* beta.15's first failure hid the binaries after it; once it was fixed, the full
suite ran past Windows's 120 minutes and was cancelled with nothing failed.
*Check:* the rehearsal's test steps against `timeout-minutes` in `release.yml`.

### L3 Timing tests compare, never measure against a fixed number

A test that times something compares it with a reference timed beside it, in the same
test (a ratio: model 2 against model 1), or takes the best of several tries over a bound
far above a quiet machine's; never an absolute share of a core or a fixed millisecond
budget alone. The timing tests of one binary take turns (one mutex), since a binary's
tests run in parallel. A runner is several times slower than the owner's PC, and noisy.
*Paid for:* round 23 (CPU tests best-of-5), beta.15 (Chorda's gate at 60 % on Windows;
`scene_vector`'s lid drag at 2.4 s on macOS).
*Check:* the round's new tests with `Instant` or `elapsed`: each compares, or has the
margin and turns.

### L4 No test depends on the order of a folder's listing

`read_dir` gives NTFS's alphabetical order on Windows and ext4's hash order on Linux (and
another one in WSL than on a runner). Sort what is listed, and create a destination folder
before copying into it.
*Paid for:* beta.15 (DRSKit's copy met the kit's XML before its folder on Ubuntu 22.04).
*Check:* the round's new `read_dir` walks in tests and in the code they reach.

### L5 Tests that share a folder or the process leave each other's work alone

A test binary's tests run in parallel in one process. They share one `CANTUS_DATA_DIR`:
whatever an app sweeps at start-up (caches, staging, orphans) must leave a live process's
work alone — a lock, as `install::clear_all_staging` and `user_pack::clean_orphans` take;
what races between two tests races between two Cantus windows. And they share every
process-wide value: the theme (`theme::apply` installs its palette and the kit's tokens for
every thread), the locale's fallback, global registries. A test that reads what another
may set takes turns (one mutex per binary) until the value is per context.
*Paid for:* beta.15 (`tympanum_e2e`: a test's start-up deleted another's install mid-build;
`instruments_scale_e2e`: a test's app installed Slate Lapis while another measured Chorda's
knobs in Slate, about one run in five on a loaded four-core runner).
*Check:* the round's new start-up clean-ups, the folders their tests share, and the new
tests that read a process-wide value another test of their binary sets.

### L6 Every download in CI retries on every error, and is checked

`curl --retry 5 --retry-all-errors --retry-delay 5` (plain `--retry` takes a reset
connection, curl 56, as final), and a pinned SHA-256 where the file is a tool or a
library. Through the corporate proxy, verify what arrived before trusting it.
*Paid for:* beta.15's AppImage job (archive.ubuntu.com reset the connection).
*Check:* the round's new `curl`/`wget`/`Invoke-WebRequest` in workflows and scripts.

### L7 One failed run, one fix of everything in it

When a run fails, read every job's failures before fixing anything; fix them together, in
one commit, and rehearse once. Move a published tag only with the owner's OK, once per
batch of fixes.
*Paid for:* beta.15 (five fixes, five runs, the tag moved four times).
*Check:* the checklist names the rehearsal that passed; the earlier failed ones need not be
listed.

### L8 Watch runs politely

The GitHub API without a token allows 60 requests an hour per address, shared by every
session on the machine: one session watches a run, at most once every five minutes, and
the others ask it. Job logs need a sign-in; annotations and step lists do not.
*Paid for:* beta.15 (a second watcher used up the hour, and the first one went blind).
*Check:* one watcher is named before the tag.

### L9 The program and its installer agree on the signature, and an in-app update is done

The program checks every update for the publisher it was built with (`CANTUS_PUBLISHER`,
`verify.rs`); the installer must carry that very signature, or no copy of this release
can ever update itself. A workflow `env:` of `${{ vars.X }}` is an **empty string** when the
variable does not exist, and `option_env!` reads an empty variable as `Some("")`. The
package job sets the publisher only from a signing step that set signing up, stops when
the two disagree, and checks the built installer the way the program will. And because
nothing short of a real update proves the path: right after a release is out, an installed
copy of the release before it updates to it in-app on Windows
(`docs/beta-checklist.md`, "In-app update"), before the release is announced.
*Paid for:* 0.1.0-beta.16 and beta.17 (built with `CANTUS_PUBLISHER: ${{
vars.CANTUS_PUBLISHER }}` and no such variable: they refused every unsigned update as "not
signed by Cantus's publisher", so their users must download the next release by hand; the
in-app path had never been run end to end since round 20).
*Check:* the rehearsal's package job ran "The publisher the program checks for is the
signing's" and "The installer passes the program's own update check" green; the previous
release's in-app update was done and recorded.

### L10 Every effect's plug-in zips are in the release, on every system, with their sums

Since round 42 each system's job also zips each effect's CLAP and VST3 on its own,
`Cantus-plugin-<slug>-<platform>.zip`, and all of them, `Cantus-plugins-all-<platform>.zip`
(`xtask plugin-zips`, `platform` being `windows-x64`, `linux-x86_64` or `macos-universal`),
and the website's Plug-ins pages link those names through `releases/latest/download/`. A
button there turns on only when the release the site was built against holds its file
(`web/assets/release.json`), so a missing zip is a dead button, not a 404 — but it is still
a release that broke its promise. The publish job refuses a release without the zip with
all for each system or without one effect's zip on any of them; what it cannot see is a zip
that holds the wrong thing. The Mac's are built twice (Apple silicon and Intel), joined with
`lipo` and signed ad hoc only: Gatekeeper stops them once, as it stops the disk image, until
the Apple secrets sign and notarise (then AU can follow).
*Paid for:* beta.18's fifth rehearsal (2026-11-28) was green and still wrong: the Linux job
zipped with `--no-build`, which laid every effect out again from the one library built last,
so all 43 Linux zips held Nitor under their own names (its CLAP said "Cantus Nitor" in
Aequalis's zip; the VST3's moduleinfo.json still said Aequalis). Found only by loading one.
`plugin-zips` now reads a stage as it is and refuses two effects with the same program
(`distinct_programs`).
*Check:* the rehearsal's artifacts hold, for each system, `Cantus-plugins-all-<platform>.zip`
and one `Cantus-plugin-<slug>-<platform>.zip` per effect (as many as
`cantus_plugins::desc::ALL`), each listed in that artifact's `SHA256SUMS.txt`; one effect's
zip per system, unpacked, holds `CLAP/` and `VST3/` and loads in a host (REAPER is enough;
`docs/beta-checklist.md`, «los plug-ins solos»); the Mac job's plug-in step and the
whole job fit its `timeout-minutes` with room (L2). After the release, the site's rebuild
(`site.yml`, dispatched by publish) shows the buttons on, with each file's SHA-256.

### L11 The disks hold the round's last suite, measured before it starts

Round 43's integration (2026-12-01 … 12-02) ran out of disk four times, and every time it was
build output nobody had cleared:

- **A Windows workspace test target is about 85 GB:** deps 60 GB, incremental 12 GB,
  examples 12 GB. The test executables alone are 47 GB, in 1 148 files. On a target that
  still held a branch's earlier builds, C: reached 0 MB mid-link (os error 112).
- **The WSL image (`F:\wsl\Ubuntu-24.04\ext4.vhdx`) never shrinks.** One `check.sh test`
  on top of a stale `~/cantus-ci/target` (89 GB, mostly old test executables) grew it from
  97 GB to 135 GB and took F: to 4.7 GB.

Before the round's last suite:

1. `df -h /c /f`.
2. A clean target with `CARGO_INCREMENTAL=0`.
3. If the drive cannot hold 85 GB, run the suite package by package, deleting
   `target/debug/deps/*.exe` after each.
4. Inside WSL, delete the old test executables before `check.sh test`:
   `find ~/cantus-ci/target/debug/deps -maxdepth 1 -type f -perm -u+x ! -name '*.so' -delete`.
   Freed blocks are reused, so the image does not grow.
5. A guard that stops the run under ~10 GB free. It kills **only its own process tree**
   (`/proc/<pid>/winpid`, `taskkill /T /PID`), never every `cargo.exe`: the first guard did,
   and cut two other sessions' builds and renders.
6. **Ask every session on the machine to hold its builds, not only Cantus's.** Beta.20's
   suite (2026-12-04) started with 30 GB free on F: and stopped after cantus-engine at 7 GB.
   Another project's session had built 52 GB on the same disk meanwhile; our own target
   held 4.6 GB. `SUITE_FROM=<package>` resumed the run where it stopped.
7. **A hosted runner's disk is smaller than ours.** Round 51's first rehearsal (52668681014)
   lost Linux while it was still building: cantus-ui had 548 test programs of about 100 MB
   (476 when they last fitted), and the runner died without a log. Linux and the Mac now run
   `tools/ci/suite.sh`: the same whole suite, each part's programs deleted before the next. A
   job that ends with no failed step and no log is read in its annotations
   (`check-runs/<job id>/annotations`): "No space left on device", or no machine to run on.

### L12 No test is quarantined without its cause hunted the same day

On 2026-11-29 `owner_look_e2e` was quarantined on macOS: twice in six of beta.18's rehearsals,
a look choice came back at its default after a restart. The cause was not found, and the
quarantine hid a real bug from every user for two releases. The picker's thumbnail warm-up
wrote default settings over the user's file. Beta.20's integration found it in an hour and a
half, once the failure was looped on Windows (8 runs in 30) and probed.

When a test fails without an obvious cause, or only sometimes:

1. **Loop it the same day**, on Windows and in WSL:
   - the test alone, then its whole binary;
   - then with `--test-threads=1`, because order alone can be the cause;
   - 30 runs or more, counting the failures.
2. **Probe where the state changes.** Print the caller (`#[track_caller]` and
   `Location::caller()`), the thread and the value at every write. When the path is still
   unclear, take a backtrace: build the one crate with line tables
   (`--config 'profile.test.package.<crate>.debug="line-tables-only"'`) and call
   `Backtrace::force_capture()` at the write.
3. **A quarantine is the last step, never the first.** It may be used only after steps 1
   and 2 found no cause, and then:
   - dated, naming what was tried;
   - written into the next release's preflight as an open item.

   **The next release does not go out with an unexplained quarantine.** Either its cause is
   found, or the owner accepts it in writing in that release's preflight.

### L13 Audio device code runs on two families of driver before it ships

On 2026-12-14 a real interface stopped in a way no test of ours had. Every device the suite
opens is made up, and drivers differ by their maker's **family**, not by the interface's brand:
what holds for one family says little of the next. When a release changes how devices are opened,
closed, watched or brought back (`cantus-engine/src/{backend,devices,device_check,hotplug}.rs`,
`third_party/`'s cpal, `cantus-ui/src/audio_setup/`):

1. Play, record and stop on **two families at least**, on the rehearsal's build, and one of them
   unplugged and plugged in again while it plays. The table is in `docs/beta-checklist.md`,
   *Familias de controladores*.
2. Name them in the release's preflight. If only one was at hand, the owner accepts it there in
   writing.

## How the suite runs — the practice to keep

Excellence here means two things at once: **nothing reaches users that the whole suite has
not passed on its exact code**, and **nobody waits longer than the work needs**. The rules:

1. **A release runs the whole suite once, on its exact code, and never less.** The
   rehearsal (L1) is that run. The tagged run differs from it only in `docs/releases/`, so
   it may reuse the rehearsal's result instead of running the suite again — same code to
   the byte, same result — and builds and packages only. Nothing else is ever skipped:
   tests chosen by "what changed" miss exactly what beta.15 failed on (tests racing each
   other, a loaded runner, a file system's order, the network — none in the changed code).
2. **Every test in its own process, and the suite split across runners.** With
   `cargo-nextest`, one process per test removes the races of L5 by construction (the
   theme, the data folder, any global), and partitions run in parallel jobs: the Windows
   suite's three hours become about one on three runners. Each partition holds the whole
   suite's rules (`--no-fail-fast`, the time limit with room, L2).
   **The first step, since beta.22:** the release's Windows suite runs in two jobs at once,
   `test` (the workspace without cantus-ui) and `test-ui` (cantus-ui). Its single job took
   255 of the 360 minutes GitHub allows in beta.22's first rehearsal, and 360 cannot be
   raised. A test in xtask holds the two halves to the whole workspace.
   **macOS, since round 49:** its one job took 338 of the 360 minutes in beta.23's tagged
   run, so its suite is `macos-test` and its disk image and plug-ins are `macos`, run at
   once, and `publish` needs both (the same test holds it). In beta.24 they took 235 and 155
   minutes.
   **Linux, since round 50:** its one job took 292 minutes in beta.24's tagged run (the suite
   194, the files about 95), so its suite is `linux-test` and its AppImage and plug-ins are
   `linux`, both on Ubuntu 22.04, run at once; `publish` needs both (the same test).
   **Three parts on every system, since round 52:** beta.26's suites took up to 235
   minutes, and two thirds of the 360 (L2) is 240. Each system now runs three jobs at once, `crates`
   (every crate but cantus-ui), `ui 1/2` and `ui 2/2` (every second test of cantus-ui), all
   through `tools/ci/suite.sh`. The same test reads the parts and refuses a share left out.
   A rehearsal should end in under three hours; write here what the first one measures.
   **No Mac free:** GitHub cancels a job that waits 15 minutes for a machine ("not acquired by
   Runner of type hosted"). It is not Cantus's failure: once the run has ended, or been
   cancelled, *Re-run failed jobs* on the same tag keeps what already passed (beta.24).
3. **A flaky test is a bug.** It is never retried in silence: a retry that passes is
   reported as flaky, the cause is found (as L3–L5's were) and fixed, or the test is
   quarantined with an issue and a date — never left to pass by luck.
4. **On a branch, fast feedback first; before master, everything.** A push may run the
   crates its change touches first (their dependents included, by `cargo metadata`), so
   its author hears in minutes; nothing merges to master without the whole suite green on
   Windows and Linux.
5. **Disk and load before every suite** (`CLAUDE.md`): `df -h` first — beta.15's local
   check failed to link with 73 MB left on F: — and never two suites at once on one
   machine, or timing tests fail for the load, not for the code.

These are the practice; building 1 and 2 (the reuse in `release.yml`, nextest and its
partitions in `ci.yml` and `release.yml`) is in `docs/BACKLOG-excellence.md` §8.
