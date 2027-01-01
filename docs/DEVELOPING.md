# Developing Cantus on a new machine

Everything needed to build, test and package Cantus is either in this repository or
fetched by a command below, so a fresh clone works like the owner's machine. What is
deliberately **not** in the repository — the ASIO SDK, build tools, test plug-ins, sample
packs, builds — is listed in [What lives outside the clone](#what-lives-outside-the-clone),
with where each comes from.

Windows 10/11 x64 is the platform Cantus ships on; Linux and macOS build for development.

## 1. Install the tools (once per machine)

| Tool | Why | How (Windows) |
|---|---|---|
| **Git** | the repository | `winget install Git.Git` |
| **rustup** | Rust | `winget install Rustlang.Rustup` (or https://rustup.rs). The repository's `rust-toolchain.toml` pins the compiler (1.97.1, with clippy and rustfmt); rustup installs it by itself the first time `cargo` runs in the clone. |
| **Visual Studio 2022 Build Tools** | the MSVC linker and C compiler (LAME, Vorbis and the ASIO glue are C/C++) | `winget install Microsoft.VisualStudio.2022.BuildTools`, then in its installer: *Desktop development with C++* (MSVC v143 and a Windows 11 SDK). |
| **LLVM** | `libclang.dll`, which generates the ASIO bindings | `winget install LLVM.LLVM` (into `C:\Program Files\LLVM`; elsewhere, set `LIBCLANG_PATH` to its `bin`). |
| nasm *(releases only)* | rav1e's assembly for WebM video, 2.8× faster with the same bytes (ADR 0088); `xtask package` refuses to build without it — developer builds work without it, slower | `winget install NASM.NASM` (then add `C:\Program Files\NASM` to `PATH`). Linux: `sudo apt install nasm` (`packaging/linux/deps.sh` installs it). macOS: `brew install nasm`. |
| NSIS 3 *(packaging only)* | the installer | `nsis-3.11.zip` from SourceForge, SHA-256 `c7d27f780ddb6cffb4730138cd1591e841f4b7edb155856901cdf5f214394fa1`, unzipped into `%LOCALAPPDATA%\cantus-build-tools\nsis-3.11\` (or set `CANTUS_MAKENSIS`). |
| signtool *(signing only)* | Authenticode | comes with the Windows SDK above. |

**Linux** (Ubuntu 22.04 or 24.04; ADR 0065): `bash packaging/linux/deps.sh` installs what
the build needs with apt — ALSA, PipeWire's headers (`libpipewire-0.3-dev`,
`libspa-0.2-dev`), clang and `libclang-dev` (bindgen makes the
PipeWire bindings), D-Bus, xkbcommon, Wayland, Xvfb (the plug-in window tests need an X
server: `xvfb-run -a cargo test`) and squashfs-tools (the AppImage). On 22.04, whose
PipeWire is 0.3.48, it also unpacks PipeWire 1.0.5's headers into
`target/pipewire-headers` and prints the `PKG_CONFIG_PATH` to export. Other distributions:
the same packages by their names. JACK needs nothing: it is opened at run time
(`third_party/jack-sys` builds without its pkg-config file).

## 2. Clone and fetch the ASIO SDK

```text
git clone https://github.com/luis314159/cantus-daw.git
cd cantus-daw
cargo run -p xtask -- asio-sdk
```

`asio-sdk` downloads Steinberg's ASIO SDK 2.3.4, checks its pinned SHA-256 and unpacks it
into `%LOCALAPPDATA%\cantus-build-tools\asiosdk-2.3.4\` — outside the clone: it is
Steinberg's to publish and is never committed (ADR 0025 §10). It also checks that LLVM is
found. A zip downloaded by hand can be given with `CANTUS_ASIO_SDK_ZIP=<path>`.

Without the SDK, Cantus still builds and runs with WASAPI; ASIO is then missing and the
build says so in a warning. Release builds set `ASIO_SYS_REQUIRE_SDK=1` so that can never
ship by accident. **One build serves every driver** — never make feature-gated editions.

## 3. Build and run

```text
cargo run --release -p cantus                    # build and open Cantus
cargo run --release -p cantus -- --audio-drivers # prints "audio drivers: WASAPI, ASIO"
cargo run --release -p cantus -- --locale es     # in Spanish
```

Hosted plug-ins are scanned by a separate program the app starts from beside itself; build
it once with `cargo build --release -p cantus-host --bin cantus-scan` (the release package
ships it). Third-party plug-ins run in another one, the plug-in sandbox (ADR 0063): build it
beside the app with `cargo build --release -p cantus-sandbox` (a plain `cargo build` at the
root builds both). Without it, isolated plug-ins run inside Cantus and the status line says
so; `CANTUS_SANDBOX_EXE` points Cantus (and the tests) at another build of it. The first release build takes 10–15 minutes. `target\release\cantus.exe` is self-contained
(fonts, themes, icons, demo songs are inside); copy it anywhere.

A low-latency driver for testing: ASIO4ALL or FlexASIO (the app links both from
*Audio setup*), or the interface maker's own. Never let an ASIO driver load while its
interface is unplugged — some crash the process that loads them.

**The README's pictures** come from one command, headless (no screen, no audio device):
`cargo run --release -p cantus-ui --example shoot_readme` writes every one of them to
`docs/images/`. Add names to shoot only some, and a folder first to write them elsewhere:
`… --example shoot_readme -- <dir> fx- inst-`. The example's header lists what each picture
shows. Set `CANTUS_SALAMANDER_ARCHIVE` to the Salamander Grand Piano's `.tar.gz` (the
manifest's download) to show it in Exemplar; without it the picture is Exemplar's demo. With [oxipng](https://crates.io/crates/oxipng) installed (`cargo install oxipng`), it
also optimises them losslessly, about a fifth smaller. Look at every picture before you
commit it.

## 4. Test

```text
cargo test --workspace                       # everything (≈ 1 700 tests, 25–40 min cold)
cargo test -p cantus-engine --features fuzz  # the scheduler's fuzz
cargo clippy --workspace --all-targets       # must be clean
cargo run -p xtask -- notices --check        # third-party notices up to date
```

The whole suite is about 8 100 tests now. Run it with `--no-fail-fast`, so one failing
binary does not hide the rest (`docs/RELEASING.md`). cantus-ui's ~370 test executables
take about 25 GB. Where the disk cannot hold them, `bash tools/test/ui-batches.sh` runs
cantus-ui in batches of 20 and deletes each batch's executables after it runs.
On GitHub every system does the same with `tools/ci/suite.sh`, in three jobs at once
(docs/RELEASING.md L11 and "How the suite runs"); `CANTUS_SUITE_DRY=1` shows what a part runs.

The tools that run and check it (`tools/test/`, `tools/release/`):

- `bash tools/test/suite-windows.sh [out-dir]`: the whole suite on Windows in one go. It
  runs the workspace without cantus-ui, then cantus-ui in batches, with no debug info, and
  prints the disk and the totals. It took 93 minutes on 2026-11-20. In WSL the same is
  `tools/wsl/check.sh <branch> test` (Linux, below); it takes a branch name or a commit.
- `bash tools/test/one-by-one.sh <test-name|lib>...`: chosen cantus-ui binaries one at a
  time, inside a build slot. Each binary's executable is deleted after its run, together
  with its `.pdb`. On Windows every test executable leaves a ~32 MB `.pdb`, and deleting
  only the `.exe` left 12 GB of them in round 51.
- `bash tools/test/disk-watch.sh /c`: beside a WSL suite. WSL's disk image is on C:, and it
  only grows.
- `pwsh -NoProfile -File tools/test/heat-watch.ps1 -Log <f> [-StopAt 98] [-TreeOf <pid>]
  [-Until <file>]`: the processor's temperature and load written every ten seconds beside a
  long run; with `-TreeOf` it ends that run after a minute too hot. The owner's laptop lost
  power twice on 2026-12-15 with the suites running and no crash code.
- `bash tools/test/ab-compare.sh --crate … --test … --files …`: an optimisation's proof. It
  builds the same test binary twice: the named files as they are at a base commit, and as
  they are in the working tree. Then it runs an ignored test on both, alternately, compares
  their dumps byte for byte and shows both costs. Use it for the same bits with less CPU,
  as in beta.16's Fragor solver (`fragor_tests::cpu_synth_fuzz_board`).
- `bash tools/release/bump-version.sh <version> [--dry-run]`: the version in every place a
  release changes it by hand (`Cargo.toml`, the workspace's packages in `Cargo.lock`, the
  CLAP host's comment), then what is left to do and who still says the old one. It builds and
  commits nothing.
- `pwsh tools/release/release-body.ps1 get|set <tag> <file>`: a published release's text on
  cantus-daw. `set` checks that GitHub then holds the file to the byte, and refuses a text
  that quotes the RVR1960 (public text carries the RV1909). Editing a release only with the
  owner's OK.
- `pwsh tools/release/gh-api.ps1 GET|POST|PATCH <path> [body] [-OutFile f]`: GitHub's API
  for cantus-daw with the token from Windows Credential Manager (target `cantus-daw-github`),
  read at the moment of use and never printed: runs, jobs, logs, a rehearsal's dispatch
  (`POST repos/luis314159/cantus-daw/actions/workflows/release.yml/dispatches '{"ref":"master"}'`).
- `pwsh -NoProfile -File tools/audio/device_watch.ps1 [-Match BEHRINGER] [-Every 15]
  [-Hours 3] [-Log f]`: a black box for an interface that stops — every few seconds it opens
  the device through Windows' own API (winmm, nothing shared with Cantus or cpal), records
  and plays a quarter of a second, and writes the UTC time and whether each side moved
  (`ok`, `STUCK`, `ABSENT`). Beside Cantus's log (same clock) it says whether Windows lost
  the device too or only Cantus did (2026-12-15: it
  hung for every program). It opens the device itself, so confirm a hang without it too.
- `python tools/release/thanks.py <issue…> | --log <range>`: the release notes' *Thanks /
  Gracias* lines — each issue's author by their public GitHub handle, with its link, English
  then Spanish; `--log` takes every `#N` the commits in a range name. Handles of those who asked not to
  be named are left out: a private list outside the repository,
  `~/.cantus-tools/unnamed.txt` (`docs/RELEASING.md` step 1).
- `pwsh -NoProfile -File tools/release/watch-run.ps1 -RunId <id>`: a release or rehearsal
  watched as its jobs finish, one poll every five minutes (L8); through a filter, use
  `grep --line-buffered` (a buffered grep hid two finished jobs on 2026-11-21).
- `bash tools/test/scala-archive.sh [dir]`: the Scala scale archive (version 94, 5 401
  files) through Cantus's Scala reader (round 42). It fetches the archive from its fixed
  Wayback Machine copy, checks its SHA-256, unpacks it outside the repository (it has no
  licence: never committed; default `$CANTUS_REFS/tuning`, the `tuning` set) and runs the `#[ignore]` test `tuning_scala_archive`. `SLOT=1`
  wraps the build in `tools/build/slot.sh`.
- `python -I tools/test/timing_tests.py crates/<crate>/src`: the crate's non-ignored tests
  that time something (L3: each must take the binary's turn, `crate::timing_turn` in
  cantus-dsp).
- `bash tools/test/loop-timing.sh [N] [name-part]...`: the timing tests of the core,
  the engine and the model helper N times each (30) alone, in their whole binary and with
  `--test-threads=1`, and the passes and failures of each (L12). It builds nothing: it runs the
  newest executables in the target folder and prints their dates.
- `python -I tools/merge/keep_both.py <files>`: an integrator's additive conflicts resolved
  by keeping both sides (ours, then theirs), CRLF kept; refuses a diff3 base. Check the seam
  after (a blank line between two added sections).
- `bash tools/wsl/guarded.sh <ref> clippy|test [floor-GB]`: `check.sh` in WSL, shut down if
  C: falls under the floor (WSL's memory grows Windows' paging file on C:).
  `bash tools/wsl/list-clones.sh` and `tools/wsl/prune-clones.sh` (run inside WSL): the old
  CI clones' sizes, and their removal (a clone with uncommitted changes is kept).
- `bash tools/wsl/check-window.sh [--before] <cantus or AppImage>` (inside WSL): whether the main
  window can be larger than the splash on a real X11 server (discussion #7), read from
  WM_NORMAL_HINTS and by a resize that keeps to them. Installs nothing. `--before` runs it on a
  version that has the fault and expects it; `--self-test` needs no Cantus.

**Parallel builders: one `target-dir` per worktree, never shared.** Every worktree builds the
same workspace, so its path crates produce artifacts with the same names. In one shared
target, each worktree's build overwrites the others', and a test binary may hold another
branch's code: its result is not about the code under test (round 47's review fixes,
`docs/round47/integration.md`). Give each worktree its own target, in its untracked
`.cargo/config.toml` and in `CARGO_TARGET_DIR` alike, even when disk is short; delete a
merged builder's target instead.

On a Windows set to another language, building the plug-ins' library prints `warning:
linker stdout: Creando biblioteca … .dll.lib` (`linker_messages`): rustc hides MSVC's
"Creating library" line only in English. It is harmless (CI's English runners never show
it) but a local `RUSTFLAGS=-D warnings` build stops on it.

Ignored by default, run when the hardware or files are there:

- `cargo test -p cantus-engine -- --ignored` — a real audio device;
- `cargo test -p cantus-host --test real_instruments -- --ignored --nocapture --test-threads 1`
  with `CANTUS_PLUGINS` set — free instruments, listed with links and hashes in
  [instruments/TEST-PLUGINS.md](instruments/TEST-PLUGINS.md);
- `cargo run -p xtask -- perf` — the performance bench (`docs/perf/`).

Tests and the soak harness can keep their files away from your own settings with
`CANTUS_DATA_DIR=<folder>`.

### Sound references and measurement

The sound tools (`tools/soundlab`, `tools/arcus` and its study, `tools/listening` and the
`*_abx` examples, `tools/chorda-voicing`, `tools/tympanum-fit`, `tools/tympanum-real`, `tools/tympanum-phys`, `tools/test/scala-archive.sh`)
measure against recordings that never enter the repository. They live in one folder outside
every round's folder, so deleting a round deletes no data; the catalogue rebuilds it on any
machine. [`tools/sound-refs/setup.md`](../tools/sound-refs/setup.md) is the walk-through.

- **The catalogue:** `tools/sound-refs/catalog.toml` — every set (36: Arcus's, the
  bowed-strings study's 27, the recorded strings' sources, `strings-hq` (r42 strings-refs: Iowa
  MIS 2012, Musopen's K465 session, the Good-sounds bass), the Scala archive, the lab's
  example, Tympanum's and Chorda's packs, the EBU loudness set and MDB Drums by hand), with
  its URLs, DOI, version, licence and what it allows (ship, ship with credit, measure only),
  the tools that read it and its sub-path. `files/<set>.tsv`: each file's size, SHA-256 and
  origin; `sources/`: the sets' own `SOURCE.md` notes (the licence verbatim).
- **Fetch:** `python -I tools/sound-refs/fetch.py list | fetch [set…] | verify [set…] |
  manual`. Remote zips are read by range requests (only the members a set takes), downloads
  resume, every file's first bytes and SHA-256 are checked, a proxy's HTML page is waited out,
  TLS and the proxy are never bypassed. `--packs [--cargo]` adds Cantus's own packs (copied
  from the app's folder when it holds them, else installed by the pack code).
- **The folders:** `CANTUS_REFS` (default `F:\projects\cantus-refs`; `~/cantus-refs` off
  Windows), `CANTUS_WORK` (scratch, renders, kits; default `cantus-work` beside it),
  `CANTUS_STUDY_REFDB` (the study's measured database, default `$CANTUS_REFS/derived/refdb`),
  `CANTUS_PY` (default the venv `$CANTUS_REFS/venv`). `tools/sound-refs/cantus_paths.py` and
  `cantus_paths.sh` are the one place each language reads them; the older per-tool names
  still override.
- **Python:** one venv from `tools/sound-refs/requirements.txt` (numpy, scipy, soundfile,
  matplotlib, pinned) serves every sound tool.
- **Derived data:** `bash tools/sound-refs/rebuild_refdb.sh [--pass5]` rebuilds the study's
  refdb from the references (validate → catalog → extract → phrases → aggregate → plots →
  cnsm, friction, bowing) and compares it with the distributions committed in
  `research/instruments-next/bowed-refdb/`; `make_abx.py`, `synth_bar.py refs` and
  `tools/content/strings/map.sh` remake the other derived sets.
- **Tympanum against real kits** (round 42, `tools/tympanum-real/`; `docs/round42/tympanum-real.md`): the `drums-*` sets (DrumGizmo's Aasimonster, Cantus's CC0 drum packs joined by `content_root.py`, Freesound's real playing by `freesound.py`, the Groove MIDI Dataset's MIDI), the `tympanum_real` example (any kit's hits, notes, DrumGizmo builds), `pipeline.py` (hits, grooves, compare), `transcribe.py` (real drumming to MIDI), `position.py`, `gmd_levels.py`, `law.py` (model 5's level law), `preview.py` and `report.py` (the owner's named previews and Spanish report). Remote zips whose chain Python's store refuses are read through curl (the system's store), never with `-k`.
- **Aula's rooms band by band** (round 51, `docs/round51/aula-bands.md`): `cargo run -p cantus-dsp --example aula_bands [-- --only concert,stone] [--damp 0] [--rt concert=2.95,2.47,2.35] [--time] [--compare]` — each built-in response's T30 per octave (125 Hz – 8 kHz), bass ratio and 2k/4k/8k against the middle, at Damping 0/45/100 %; `--rt` tries a description before it joins the set, `--time` the generator's time, `--compare` the size of a change against `DSP_VERSION` 25 and its loudness on music. `cargo run -p cantus-ui --example aula_clips -- <dir> <tag>` renders the halls' listening clips (the preset browser's drum phrase, −23 LUFS).
- **By hand only:** the EBU loudness test set (tech.ebu.ch answers scripts with a browser
  challenge), the study's papers, MDB Drums: `fetch.py manual` prints the steps, `fetch.py
  record <set>` then writes their checksums.

### Linux, from Windows (what GitHub Actions' Linux jobs see)

CI builds with `RUSTFLAGS=-D warnings` on Ubuntu too, and code behind `#[cfg(windows)]`
leaves Linux-only warnings (dead code) that a Windows build never shows. Check them before
pushing, in WSL Ubuntu 24.04, without sudo:

```text
wsl -d Ubuntu-24.04 -- bash -lc 'bash /mnt/f/projects/cantus/tools/wsl/fetch-deps.sh'          # once
wsl -d Ubuntu-24.04 -- bash -lc 'bash /mnt/f/projects/cantus/tools/wsl/check.sh <branch> clippy' # or: test
```

`fetch-deps.sh` installs rustup and unpacks the `-dev` packages (ALSA, D-Bus, OpenSSL,
Wayland, xkbcommon, pkg-config, PipeWire, libclang) into `~/linux-deps/root`, and a
PipeWire daemon, WirePlumber and jackd2 into `~/linux-deps/rt`; `check.sh` clones the main
repository into `~/cantus-ci` (`CANTUS_CI_DIR=~/elsewhere` for a clone of one's own, as
parallel builders need), checks out the branch and runs clippy or the tests with CI's
flags. WSLg is an X server (and a Wayland one), so the plug-in window tests run there.
A machine set up before round 30 runs `fetch-deps.sh` once more: the build now needs
PipeWire's headers and libclang, which it adds.

To open Cantus's PipeWire and JACK hosts in WSL (there is no sound card: a null sink and
source, or JACK's dummy driver, run on a timer):

```text
wsl -d Ubuntu-24.04 -- bash -lc 'bash /mnt/f/projects/cantus/tools/wsl/check.sh <branch> test'
wsl -d Ubuntu-24.04 -- bash -lc 'bash ~/cantus-ci/tools/wsl/audio-servers.sh pipewire'   # or: jack
wsl -d Ubuntu-24.04 -- bash -lc 'bash ~/cantus-ci/tools/wsl/audio-servers.sh run env \
  CANTUS_TEST_DRIVER=PipeWire CANTUS_TEST_BUFFER=128 \
  cargo test -p cantus-engine --test devices -- --ignored live_streams --nocapture'
wsl -d Ubuntu-24.04 -- bash -lc 'bash ~/cantus-ci/tools/wsl/audio-servers.sh stop'
```

### macOS, from Windows (what the macOS runner compiles)

There is no Mac to build on, but every line of Rust a Mac compiles can be checked here
(ADR 0066). `rustup target add aarch64-apple-darwin x86_64-apple-darwin` once; then
`cargo clippy --target aarch64-apple-darwin -p <crate>` works for crates whose build
scripts compile no C (`cantus-rt`, `cantus-host`, `cantus-sandbox`…). For the whole
workspace, `tools/macos/xcheck.sh` (Git Bash, LLVM installed) stands in for the C compiler
of ring, ogg and LAME:

```text
tools/macos/xcheck.sh aarch64-apple-darwin --workspace --all-targets
tools/macos/xcheck.sh x86_64-apple-darwin --workspace --all-targets
```

It proves the code compiles, not that it runs: `macos.yml` runs the suite on GitHub's
`macos-latest` (Apple silicon) on every push to master, and builds the `.dmg`.

## 5. Package a release

```text
cargo run -p xtask -- asio-sdk                  # once per machine
cargo run -p xtask -- package                   # build, lay out, installer, zips, sums
cargo run -p xtask -- package --no-installer    # zips only (no NSIS needed)
cargo run -p xtask -- sign-test-cert            # a self-signed certificate for trying --sign-test
cargo run -p xtask -- bundle                    # our effects as .clap/.vst3 for other DAWs
cargo run -p xtask -- plugin-zips <out>         # each effect zipped on its own + all, for this system (the site's Plug-ins pages)
cargo run -p xtask -- manual                    # the manual as HTML into target/manual
```

Output goes to `target/package/dist/`. A release holds a small `cantus.exe` launcher
(`crates/cantus-launch`) that starts `cantus-x86-64-v3.exe` or `cantus-x86-64-v2.exe` by
the processor, plus `cantus-scan.exe` (the plug-in scanner) and `cantus-sandbox.exe` (the
plug-in sandbox, ADR 0063); each level builds in
`target/cpu-<level>`. `cargo run -p xtask -- null-hashes` proves the levels give the same
bits. A development build (`cargo build -p cantus`) is a single plain program. The real signing certificate (SignPath) is not set
up yet (`docs/BETA.md`). `.github/workflows/release.yml` does the same on a pushed
`v*.*.*` tag.

### A release: one tag, three systems (ADR 0067)

**Read `docs/RELEASING.md` first**: its procedure (candidate, rehearsal, checklist, tag) and
its lessons. The tag's first job, *preflight*, refuses it without
`docs/releases/v<version>.preflight.md` ticking every lesson and naming a green rehearsal.

1. Set the version in the workspace's `Cargo.toml` (and `web/src/top.rs`'s `VERSION`),
   write `docs/releases/v<version>.md` from `docs/releases/TEMPLATE.md`, commit, publish
   to `cantus-daw` (`tools/public/publish.sh`).
2. `git tag v<version> && git push origin v<version>` in `cantus-daw`. `release.yml` runs
   three jobs at once — Windows (`windows-latest`: fmt, clippy, the suite, then
   `xtask package`), Linux (`ubuntu-22.04`: clippy, the suite, `cargo build --release`,
   then `packaging/linux/build-appimage.sh <version> dist`) and macOS (`macos-latest`:
   clippy, the suite, then `packaging/macos/build-dmg.sh <version> dist`) — each checking
   that the tag is the workspace's version. A tag publishes only when all three pass; a
   job that failed for the runner's sake is re-run from the run's page.
3. The publish job checks each system's sums, joins every file into one release with one
   `SHA256SUMS.txt`, checks the three versioned files and their stable names
   (`Cantus-windows-x64-setup.exe`, `Cantus-linux-x86_64.AppImage`,
   `Cantus-macos-universal.dmg`) and creates the release. Within an hour the website's
   download card says *Available* for Linux and macOS (it asks GitHub which files the
   latest release holds), and every copy's updater finds its own file.

*Run workflow* on the Actions page builds and tests all three without publishing (the
files are kept as the run's artifacts): the rehearsal every tag needs first. Secrets, all optional: Windows signing as the
workflow's header lists; macOS `APPLE_CERT_P12_BASE64`, `APPLE_CERT_PASSWORD`,
`APPLE_TEAM_ID`, `APPLE_ID`, `APPLE_APP_PASSWORD` (without them the disk image is signed
ad hoc and not notarised: Gatekeeper asks the user to allow it once).

### macOS: `packaging/macos/build-dmg.sh`

On a Mac (Xcode's command-line tools, `rustup target add aarch64-apple-darwin
x86_64-apple-darwin`), from the repository's root:

```text
packaging/macos/build-dmg.sh 0.1.0-beta.12 target/dmg-out
```

It builds `cantus`, `cantus-scan` and `cantus-sandbox` for both architectures, joins them
with `lipo`, lays out `Cantus.app` (`packaging/macos/Info.plist`, the icon its build
script renders, `InfoPlist.strings` in English and Spanish, the manual and the licences in
`Resources`) and writes `Cantus-<version>-macos-universal.dmg`. With the five secrets in
the environment (`APPLE_CERT_P12_BASE64`, `APPLE_CERT_PASSWORD`, `APPLE_TEAM_ID`,
`APPLE_ID`, `APPLE_APP_PASSWORD`) it signs with the Developer ID certificate and the
hardened runtime (`Cantus.entitlements`), notarises the app and the image and staples
both; without them it signs ad hoc. `CANTUS_DMG_NO_BUILD=1` reuses the binaries already
built. `docs/mac-session.md` is the checklist for a session on a real Mac.

### Linux: the AppImage and the Flatpak

```text
bash packaging/linux/deps.sh                       # once (sudo; Ubuntu 22.04 for releases)
cargo build --release
bash packaging/linux/build-appimage.sh 0.2.0 target/dist
bash packaging/linux/test-fallback.sh target/dist/Cantus-0.2.0-x86_64.AppImage
```

`build-appimage.sh` (the interface `release.yml` calls, round 30) builds the two levels
(`target/cpu-x86-64-v{2,3}`) and the plug-in bundles, lays out `target/appimage/Cantus.AppDir`
(the launcher as `cantus`, both programs, `cantus-scan`, `cantus-sandbox`, the plug-ins,
the `.desktop` file, icons, AppStream metadata, the `.cantus` MIME type, the licence and
notices, and the libpipewire stand-in), and joins the pinned AppImage runtime (type 2,
no FUSE 2 needed) to a zstd squashfs of it. `CANTUS_APPIMAGE_QUICK=1` packs the
`target/release` program alone. The AppImage must be built on the oldest system it
supports (Ubuntu 22.04, glibc 2.35). `packaging/linux/README.md` says why each piece is
there; `packaging/linux/flatpak/` holds the Flatpak manifest (its header says how to build
it; Flathub's submission is the owner's).

## What lives outside the clone

| What | Where | Where it comes from |
|---|---|---|
| ASIO SDK | `%LOCALAPPDATA%\cantus-build-tools\asiosdk-2.3.4\` | `cargo run -p xtask -- asio-sdk` |
| NSIS | `%LOCALAPPDATA%\cantus-build-tools\nsis-3.11\` | step 1 |
| Cantus's settings, autosaves, recovery journal, sample packs | `%LOCALAPPDATA%\Cantus\` (a portable copy keeps them beside its exe) | made by the app; packs download on demand from `crates/cantus-content/manifest/content.json` (ADR 0030) |
| Test instruments | any folder named by `CANTUS_PLUGINS` | [instruments/TEST-PLUGINS.md](instruments/TEST-PLUGINS.md) |
| Sound references (recordings, measured data, the sound tools' venv) | `CANTUS_REFS` (`F:\projects\cantus-refs`) | `python -I tools/sound-refs/fetch.py fetch` (§4, *Sound references and measurement*) |
| The sound tools' scratch, renders, listening kits and their keys | `CANTUS_WORK` (`F:\projects\cantus-work`) | the tools themselves |
| Builds | `target/` (git-ignored) | the commands above |

## Environment variables

| Variable | Effect |
|---|---|
| `LIBCLANG_PATH` | the folder with `libclang.dll`, if LLVM is not in `C:\Program Files\LLVM\bin` |
| `CPAL_ASIO_DIR` | use an ASIO SDK folder of your own instead of the cache |
| `CANTUS_ASIO_SDK_ZIP` | the SDK zip, if `asio-sdk` cannot download it |
| `ASIO_SYS_REQUIRE_SDK=1` | fail the build instead of building without ASIO (releases) |
| `CANTUS_MAKENSIS` | the path of `makensis.exe` |
| `CANTUS_DATA_DIR` | where Cantus keeps its settings and autosaves (tests, soak) |
| `CANTUS_PLUGINS` | the test instruments' folder |
| `CANTUS_GOLDEN_DUMP` | print the measured size of a golden-hash change |
| `CANTUS_REFS`, `CANTUS_WORK`, `CANTUS_STUDY_REFDB`, `CANTUS_PY` | the sound tools' references, scratch, the study's refdb and Python (`tools/sound-refs/setup.md`) |

## Off-line tools (round 40): voicing, measuring, listening

Not part of the build; each folder's README has the setup, the exact commands and what the
output means. Python ones take their packages from the folder's `requirements.txt` and run with
`python -I`; none names a machine's folders (environment variables with defaults).

| folder | what |
|---|---|
| [`tools/build/`](../tools/build/README.md) | `slot.sh`: at most three cargo builds (and one WSL check) at once on a machine shared by several builders |
| [`tools/chorda-voicing/`](../tools/chorda-voicing/README.md) | the voicing lab: Chorda against the Salamander — a candidate's spec and tables (`SPEC.md`, `KNOBS.md`), the two analyses and their scores, the tuning gate, the probes, the search, the previews, shipping a candidate as Rust; `piano_law.py` (**a real piano’s dynamic law and what the engine makes of a layered library**, round 44, `docs/round44/piano-dynamic-law.md`: the slope of the energy over 2 kHz against the energy under it across a note’s whole velocity ladder, one definition on every side — `real` the libraries’ own files (two grands at three microphone positions, sixteen layers a note: a real piano reads 2.4 to 3.4 from C2 to C4, Chorda 1.87 to 2.21), `engine` the rendered sweep with the Salamander printed twice, as rendered and with its sfz’s own `amp_veltrack=73` taken back out of both bands — 10.8 dB of gain flat in frequency, which is the whole of the flattening and comes back when it goes, `tails` the check that each rung clears the previous stroke’s tail (it is what found that the sweep’s softest rung is the tail and not the note, 4 to 27 dB under it, which had cost two wrong numbers), and `floor` the check that follows one soft layer’s high band out in time: it stops falling at −59 to −62 dB, so the recording’s floor and not the piano, which makes every slope here a lower bound) |
| [`tools/tympanum-fit/`](../tools/tympanum-fit/README.md) | Tympanum: fitting recorded kits into model 5's tables, the calibration cycles, the hybrid's residual, the drum analyses' cues (`accept_b10.py`), the representation ladder |
| `tools/tympanum-phys/` | <!-- r43:tympanum --> Tympanum's model 7, the struck drum (round 43, ADR 0168, `docs/round43/tympanum.md`; `CANTUS_PY`, `python -I`): the identification of a drum from a recorded one, stage by stage — `decompose.py` (a recorded hit taken apart: its modes per microphone by ESPRIT, what they explain, the residual in time), `track.py` (the low partials over time: the glide and the decay), `ident_low.py` (the heads' tensions and masses and the shell's depth from the partials, two families fitted, what was not used decides), `fit_beater.py` (the beater, the films' stiffness, the losses and the stroke speeds against the contact's and the fundamental's measures), `residual.py` and `fit_field.py` (what the drum leaves of the recording against its own contact force: the contact field's gains), `compare_kick.py` (third octaves on both microphones at three strokes), `cells.py` and `pair.py` (**the judge**: third octaves per stretch of time, each microphone and the two summed, one gain a microphone — what a listener is given; run before any audio is sent; `pair.py --plate` runs the stretches on to 8 s and the bands to 16 kHz for a cymbal, `--above HZ` leaves out the bands under HZ (on a cymbal the recordings' sub-160 Hz is the stand and the floor, which a plate model is right not to have), and `--match` takes the level out of the judgement, scaling the model by the one gain that minimises the mean |d| and printing it — without it a peak-normalised render against a soft take reads 20–30 dB out in every cell and says nothing about shape), `spec.py` (spectrograms side by side), `late.py` (the ring partial by partial), `who.py` (which microphone of the kit hears a partial: whose it is), `ident_low2.py` (the low structure with the room microphone as the judge of what radiates), `fit_all.py` (the whole identification against `cells.py`, group by group), `fit_field2.py` (the field on three strokes), `piece.py` (which piece: `CANTUS_PIECE=kick|snare|tom1|tom2|tom3`, its takes, microphones and named partials), `listen_piece.py` and `listen_page.py` (a piece's listening files, judged as they are written, and the owner's page with its blind test), `sympathy.py` (the pieces' answers to the kick against the recorded kit's own microphones), `groove.py` (a groove or a roll through the kit itself beside the recorded strokes), `variation.py` (how much one stroke differs from the next, through the kit), `cymbal_look.py` (a first look at a recorded cymbal — the octaves' levels, when each peaks and how long it holds, the centroid over time, the partials that stand out of the late spectrum: what a plate model must make; `--file <any.wav>` looks at a render the same way, which is how round 43 caught a plate read as a displacement where a microphone hears an acceleration — its centroid was 121 Hz against the recording's 4 606), `explore.py` (a grid over parameters), `listen_plate.py` (**the owner's page for two sounds, both analysers live**: one self-contained HTML where the two play in step and both spectra move in real time while only the one he picks is audible — each file goes `source → analyser → gain → output` with the unheard one's gain at zero, because a muted element is still mixed and a node that reaches nothing may not be processed at all, so its analyser would read silence. Peak hold, a live difference curve, a smoothing control and a running reading of how far apart they are from 500 Hz up; one gain on the second file's **display**, printed, so the comparison is of shape and not level, with the audio untouched. A live analyser has a window and so cannot show the first milliseconds at all, which is where this round's attack findings live: `--snapshots` puts the Python-computed pair behind the live curves, same window and same bands for both files. And a **four-band EQ the way the plug-ins do it**, applied identically to both files before the analysers so what is heard and what is drawn are one signal: a numbered node a band dragged on the spectrum itself (sideways the frequency, up and down the gain, the wheel the Q, a double click on and off), the chain's **real magnitude response** drawn and filled from its own ±24 dB scale on the right — asked of the biquad nodes with `getFrequencyResponse`, so the curve is what the browser will actually apply and not a drawing of it — seven types a band (bell, low and high shelf, low-pass, high-pass, notch, band-pass), a **solo** that band-passes one band with 24 dB-an-octave skirts for hunting, a bypass, and a flatten; the sliders and the nodes are the same parameters, so either hand works), `plate_field.py` (**how much of a cymbal is not its modes**: the standard deviation of the late spectrum in narrow cells, 5.57 dB for a dense Gaussian field and over 20 for resolvable lines, with the calibration that turns a reading into the broadband floor it implies — it is what found that this ride carries a floor 20–28 dB under its partials and the round's render carried none, which is why a plate of pure tones sounds synthetic however good its mode set is), `plate_levels.py` (**what one mode is worth to a microphone**: each identified line's own level and the level of a typical mode no line reached, in one scale from one spectrum with every hertz spent exactly once — it replaces the study's ±12 Hz envelope levels, which double count a cluster of six lines inside 29 Hz, and supplies the per-mode residual over 2.9 kHz where the lines stop; a measured observation curve the radiation model will have to predict), `gates.py` (**the gates G2-G6 of `docs/MODELLING.md` over every voice at once**: a table a recording/render pair - late-spectrum lumpiness, modulation depth, how concentrated that modulation is in one rate, the attack's centroid and crest, the sustain's kurtosis with its decay divided out, and the share of wobble under 2 Hz - with tolerances **measured** from six pairs of adjacent recorded strokes rather than chosen, a file against itself as the null, and a `*` on any file of several strokes because a rhythm is itself a modulation; `--dir <folder>` pairs every `*-grabado.wav` with its render), `plate_mod.py` (**at what rate each frequency range goes up and down**: the modulation spectrum band by band for two files, with the difference and one band in full, and `--html` draws it as a map — band down, rate across, depth as colour. A spectrum reads magnitudes and a rise-and-fall is a matter of time, so no spectral measure can see one, which is how this round twice shipped an audible wobble that every third-octave judge called fine. It is what found that a generated pair at 1 104.4 Hz had become the loudest line in the 950–1 260 Hz region with its partner 1.37 Hz away, wobbling the band at 1.5 Hz where the recording's moves at 3.75), `plate_beats.py` (**how fast a plate shimmers**: the modulation rate of its partials' envelopes for any file, a render and a recording through one code path — the only measure that sees a split law, since a third-octave judge reads magnitudes and a beat is a matter of phase; it is what verified that round 43's shipped 0.81 % split was 27× too fast at 3 kHz), `emit_plate.py` (writes `crates/cantus-dsp/src/pulsus_struck_plate_ride_data.rs`: the ride's 94 identified lines with the weight each microphone measured for them, the stroke strength's own gain separated out by alternating means, and the per-line T60s **refused** with the reason — run `rustfmt` on the output afterwards), `nonlinear.py` (**how much of a drum's top end is made by its own loudness**: the slope of the energy over 2 kHz against the energy under it, window by window, over every velocity layer the recording has and over the model's own row - 1.0 a linear instrument, 2.0 a quadratic nonlinearity, 3.0 the cubic term a membrane has. The control is the window and it is not optional, because a compressor anywhere in the recording chain is steep in every window alike while a strike nonlinearity collapses once the head stops being deflected; the last two windows are the recording's own noise floor and must not be aimed at), `permic.py` (**like for like**: a piece's model against the recording **microphone by microphone**, at the articulation its own identification used - the kit sums two microphones on the kick and the snare while the library holds one file per microphone, and comparing the sum with one of them is how the kick came to read 1.66 against 2.50 where per microphone the same model reads 2.36 against 2.38), `kit_law.py` (**the shipped kit against the drums it was identified from**, piece by piece: that law and the 2-12 kHz decay across the whole row of velocities, rendered through the voice's own `a_kit_piece_at_a_row_of_velocities` - the shipped data through `Bank`, the way a player reaches it, not a fit's JSON, which is not the voice. `--glow-tau <piece>` chooses the glow's forgetting time by the hardest stroke's decay shape, printed in dB under its own first window, which has a real minimum where the level law alone has only a slope), `emit_kick.py` (writes `crates/cantus-dsp/src/pulsus_struck_kick_data.rs`: the drum, the microphones' gains, the beater's speed at the level law's velocities), `listen_e1.py` (the owner's listening page and blind ABX), `tail.py` (**how long a drum rings, honestly**: the envelope in dB, when it falls under −20/−40/−60 dB, T20/T30 and the T60 they extrapolate to, per octave from 45 Hz to 20 kHz — a plate's sound lives over a drum's top — and a recorded file's editorial fade named rather than fitted, since DRSKit's fade out over their last 22.5 %), `bake_demo.py` (the same groove live and with every piece baked, ADR 0169, with what they measure apart and the owner's page), `listen_abtest.py` (two versions of the voice beside the recording, three columns, and a blind ABX **between the two versions**: it asks whether anything was lost, not whether the model is perfect), `plate_scale.py` (a cymbal's scale **predicted** from its mass and diameter and then checked against the identified lines, with the null that says the fit the design asked for cannot be done — `research/cymbals-model7/reports/measured-identification-limit.md`); `rust.py` renders through the Rust voice (build it first: `bash tools/build/slot.sh cargo test --release -p cantus-dsp --lib pulsus::struck`); `head.py` is the Python prototype the voice was written from, `render_kick.py` its renderer, `eigen.py` and `fit_kick.py` the record of the first attempts |
| `tools/tympanum-phys/` (round 45) | <!-- r45:tympanum --> Model 7's golden and the struck plates in the kit (ADR 0173, ADR 0174, `docs/round45/tympanum.md`): `golden_delta.py <before> <after>` (**how far a golden moved**: two folders of `CANTUS_GOLDEN_DUMP` renders file by file - the max |Δ|, the RMS of Δ in dBFS and each side's RMS with the change in dB, or *same bits*; what a `DSP_VERSION` bump states), `plate_zones.py [--check]` (**where a ride is struck, as a drive**: each zone's third octaves less the bow's over 20-100 ms, takes matched by drive and the level matched over 1-12.7 kHz, written as `crates/cantus-dsp/src/pulsus_struck_plate_zones_data.rs`; needs round 43's `ridelib.py`), `listen_ride.py <renders> <out>` (**the struck ride for the owner's ear**: the recording - both microphones, DRSKit's fade divided out -, the tables and the plate for each zone and stroke at one loudness, `pair.py --plate --match --above 160` on each before the page exists, and a blind ABX with its answers behind a button and in `respuestas.txt`; the renders come from `CANTUS_RIDE_DUMP=<dir> cargo test -p cantus-dsp ride_listen_dump -- --ignored`); `--bell-family` plays the bell rows from the bell's own family, `modelo7f`), `bell_shape.py [--decay]` (**what a bell stroke is against a bow stroke, over time**: third octaves in every stretch from the strike to 4 s, each take referred to its own 20-100 ms, takes matched by drive, the split of the first 20 ms printed only where its window can resolve the band; `--decay` reads both zones' band T60s over 1-12.7 kHz on every take), `bell_glow.py <family render> [--check]` (**the bell's attack**: what its takes hold over its own family's render in the first 400 ms, fitted per third octave as a burst - a share of the band's modal energy and a time constant capped at 150 ms - and written as `crates/cantus-dsp/src/pulsus_struck_plate_bell_glow_data.rs`), `emit_plate.py --name BELL --art Ride_shank_bell` (the bell's own lines, decays and residual, `pulsus_struck_plate_bell_data.rs`; `plate_levels.py --art Ride_shank_bell --takes 04,09 --out <ride-data>/levels-Ride_shank_bell.json` first) |
| [`tools/arcus/study/`](../tools/arcus/study/README.md) | the bowed-strings reference study (round 42): real cellos, basses, violas and violins measured by one estimator into bands (`research/instruments-next/bowed-refdb/`) that Arcus's gates judge it by; recordings under `CANTUS_REFS` (or `CANTUS_STUDY_DOWNLOADS`), never in the repository; `tools/sound-refs/rebuild_refdb.sh` rebuilds the per-note records |
| [`tools/listening/`](../tools/listening/README.md) | the blind tests — one page for every instrument (`crates/cantus-ui/examples/abx_kit/`: `abx.html` with a subject file per instrument, `abx_browser_check.mjs`), Chorda's `chorda_abx`, <!-- r42:tymp-abx --> Tympanum's `tympanum_abx` (modelled and hybrid against DRSKit / Virtuosity, through the engine), the ladder's kit —, publishing a kit as a claude.ai page, reading results (`abx_read.py`, per item), <!-- r42:strings-refs --> `strings_hq_pairs.py` (the owner's named pairs: an Iowa 2012 note and a Musopen phrase beside Arcus's, loudness-matched, 16-bit) |
| [`tools/soundlab/`](../tools/soundlab/README.md) | <!-- r42:soundlab --> the sound lab (round 42, ADR 0160): every instrument measured against recordings and blind-tested from **one subject file** — `lab.py check|refs|render|measure|report|all|kit` (the references' catalogue under `SOUNDLAB_REFS`, default `CANTUS_REFS`, never in the repository; the held-out band report as JSON and HTML in `SOUNDLAB_WORK`, default `$CANTUS_WORK/soundlab`; the blind kit with ABX, preferences and MUSHRA on the shared `abx_kit` page), the documented estimators (`soundlab/features.py`: BS.1770 loudness, YIN pitch, harmonics and inharmonicity, centroid and its trajectory, noise between harmonics, attack, t_steady, decay per partial and per band, vibrato and its jitter, stereo, room), `adapters/study_catalogue.py`, <!-- r42:strings-refs --> `adapters/strings_hq.py` (a family's catalogue plus the `strings-hq` set) and `adapters/strings_hq_phrases.py` (`pick`: the Musopen K465 spot-mic windows where each player dominates, plus HSD's stems, as a subject's `phrases.json`; `measure`: the phrase measures), `subjects/arcus-cello/`, `arcus-violin/`, `arcus-viola/`, `arcus-bass/` (each with a README of how it was built) and the worked example `subjects/example-tibia/`; `tests/run.py [--light]` (EBU Tech 3341/3342, BS.1770-4's coefficients, TinySOL's pitches, the study's records); the protocol a new instrument follows is its README's |
| `tools/soundlab/lab.py listen` | <!-- winds:battery --> **the artificial listener** (`soundlab/battery.py`, `docs/MODELLING.md` section F): `lab.py listen <manifest.json> [--out <file>]` runs the whole battery on any pitched instrument's renders against its real takes. For each note it gives the pitch and the **octave** (subharmonic summation, `soundlab/octave.py`), the attack's loudness rise, the release (anechoic takes only), harmonics 1-12 in the steady part, loudness, sharpness and the noise between partials, each counted against the spread between the takes. It also reads the breath between the partials per band, the motion of the sustain by rate and the attack's peak (round 4). It ends with two tables ranked by how far outside that spread each reading falls, one against the median take and one against the pair's take (the one heard in a blind A/B), with PITCH, ATTACK, AIR, GRAIN and BLUNT gates (G8-G10). The manifest is `{"notes":[{"name","midi" or "f0","model","refs":[...],"anechoic":[...]}]}`, its paths relative to the manifest. `tests/test_battery.py` holds it on synthetic tones: an octave or a fifth off fails, a 300 ms swell is flagged, and a breathier, a grainy and an unaccented tone fail AIR, GRAIN and BLUNT |
| [`tools/listen/`](../tools/listen/README.md) | <!-- winds:listen --> the owner's listening page for any instrument: `escuchar.html`/`escuchar.js`, driven by a folder's `datos.js`, with versions side by side, spectrograms, a blind A/B with «¿qué te delató?», ratings and comments per version, the pass's steps and a copyable summary. `spectrograms.py <folder>` draws the pictures; `chat_zip.py <folder> <zip>` makes the zip for the chat (16-bit TPDF dither, at most 30 MB). The saxophone's `subjects/winds-sax/listen.py` is the worked example. `abx.html`/`abx_blind.py` are the plain blind ABX |
| `cantus-dsp/examples/fides_sounds.rs`, `cantus-ui/examples/fides_listen.rs` | Fides (round 41, ADR 0150): every exciter on every resonator's level and partials straight from the DSP (`-- levels`, `-- describe <exc> <res>`, `-- wav <dir>`); every factory preset rendered through the engine as WAV and its level fitted to its role (`-- <dir> [fit]`) <!-- r41:fides --> |
| `crates/cantus-ui/examples/nitor_listen.rs` | <!-- r41:nitor --> Nitor's presets for the ear: each beside its dry source, both at −18 LUFS, as WAV pairs (`cargo run -p cantus-ui --example nitor_listen -- <dir>`) |
| `crates/cantus-ui/examples/shoot_nitor.rs` | <!-- r41:nitor --> Nitor's design sheet: its states in Slate English and Paper Spanish, 75–200 %, at rest and playing (`cargo run -p cantus-ui --example shoot_nitor -- <dir>`) |
| `crates/cantus-ui/examples/shoot_tuning.rs` | <!-- r42:tuning-face --> Options ▸ Tuning…'s design sheet: its states (equal, a temperament, the same on a narrow screen, following the song's key, a Scala scale, a track's own), the inspector's override row and Chorda's tuning line, in Slate Lapis Night and Paper at 100 and 200 % (`cargo run -p cantus-ui --example shoot_tuning -- <dir> [kind…] [--zoom=1,2] [--theme=night\|paper] [--lang=es]`) |
| `tools/content/strings/` | <!-- r42:strings-rec --> the recorded strings' packs (ADR 0158): `fetch_sources.sh <dir> [pack]` fetches VSCO 2 CE's strings, the Bigcat cello, the Smolken bass, Meatbass and Sneakybass outside the repository (checking each file's first bytes behind the proxy); `map.sh <dir> [pack]` measures every sample (`cantus-content/examples/strings_map`: the octave fix by YIN, each zone's tune from the partials' fit and YIN on what it plays, the loop and its click check through Exemplar) and `merge.py` writes the packs into `content.json` (with `[deltas.json]`, the levels); `render.sh <dir> <out>` renders the owner's listening files and the ABX phrases, and `cargo run --release -p cantus-ui --example strings_listen -- fit <dir> <deltas.json>` levels every preset the house's way; `cantus-content/examples/strings_tune_probe.rs` compares the pitch measures (`CANTUS_PROBE_FILES` for zones one by one) |
| `crates/cantus-ui/examples/shoot_strings_rec.rs` | <!-- r42:strings-rec --> the piano roll's articulation lane and the note's menu, Night and Paper, English and Spanish, 100 and 200 % (`cargo run -p cantus-ui --example shoot_strings_rec -- <dir>`) |
| `crates/cantus-ui/examples/shoot_roll.rs` | <!-- r45:roll --> the adaptive piano roll's design sheet (ADR 0170): a guitar part on Exemplar's nylon guitar and a violin part on Arcus with their techniques' marks, the technique brush and lane, Night and Paper, English and Spanish, 100 and 125 %, near and far (`cargo run -p cantus-ui --example shoot_roll -- <dir> [filter…]`) |
| `tools/roll/listen.sh` | <!-- r45:roll --> the techniques for the owner's ear (ADRs 0170, 0171): `examples/roll_listen.rs` renders the nylon guitar's palm mute, dead note, harmonic, slide, bend, hammer-on, pull-off and strum and Arcus's violin harmonic and col legno, each after the plain note it changes, into `$CANTUS_WORK/listen/r45-roll` |
| `crates/cantus-ui/examples/shoot_roll_views.rs` | <!-- r45:roll-views --> the other views' design sheet (ADR 0172): a guitar part in the roll with the tab lane under it (and the staff under both), a bass line, a drum part on its named rows (used rows, all rows), Night and Paper, English and Spanish, 100 and 125 % (`cargo run -p cantus-ui --example shoot_roll_views -- <dir> [filter…]`) |
| `crates/cantus-ui/examples/shoot_tab_staff.rs` | <!-- r45:tab-staff --> the rhythmic tablature staff's sheet (ADR 0172's amendment): the Score pane with a guitar part «Pentagrama + tablatura» and a bass «Solo tablatura», Night and Paper, 100 and 125 %, Spanish or English, and the guitar's A4 page (the display list the PDF writes, drawn as a PNG, and the PDF itself) (`cargo run -p cantus-ui --example shoot_tab_staff -- <dir> [es\|en]`) |
| `crates/cantus-ui/examples/shoot_polish.rs`, `tools/polish/` | <!-- r43:polish --> the visual audit's pictures (round 43, `docs/round43/polish-audit.md`): the whole window on a 1920 × 1080 screen in the default theme, each main view, Settings, the dialogs, the pickers and any instrument's or effect's editor (`dev-<name>`), English and Spanish, the interface at 100 and 200 % (`cargo run -p cantus-ui --example shoot_polish -- <dir> [--lang=en\|es] [--zoom=1\|2] [--paper] [--theme=<preset id>] [--tok=field=rrggbb,… --tag=<word>] [--clips=soft\|medium\|vivid] [case…]` — `--tok` shoots the default theme with tokens changed, a ladder or an ink tried in pictures before it is written); `ladder.py <hue> name=<luminance>:<saturation>…` prints such a ladder for `--tok` with each step's contrast; `crop.py <src> <out> <x> <y> <w> <h> [scale]` cuts a rectangle and enlarges it pixel for pixel (`--pair` stacks a before and an after), `contrast.py <png> <label>:<x>,<y>,<w>,<h>…` measures the contrast of what is drawn in a rectangle (Pillow) |
| `crates/cantus-ui/examples/shoot_looks.rs`, `tools/looks/` | <!-- r45:looks --> round 45's looks (ADR 0177), each under the choice named: `cargo run -p cantus-ui --example shoot_looks -- <dir> [--lang=en\|es] [--zoom=1\|1.25\|2] [--paper] [--theme=<preset id>] [--head=equal\|band\|classic] [--icons=track\|chosen] [--mix=knob\|hidden] [--title=calm\|full] [--cards=faces\|drawings] [--culmen=sections\|original] [--nitor=hero\|original] [--scroll=<points>] case…` (cases `mixer`, `inspector`, `dev-<name>[-hover]`, `picker-fx`, `settings-appearance`); `shots.sh <out dir>` runs every case under each choice (`LANG_SHOT=es` for Spanish); `mock_units.py <comprimo.png> <multiplex.png> <out dir>` (Pillow, `python -I` in the refs venv) draws Comprimo's and Multiplex's knob rows in Culmen's new look from two renders, for the owner's word before they are built |
| `crates/cantus-ui/examples/shoot_input_well.rs`, `crates/cantus-ui/examples/input_well_check.rs`, `tools/input-well/` | <!-- r46:input-well --> a strip's input (ADR 0176): `cargo run -p cantus-ui --example shoot_input_well -- <dir> [--lang=en\|es] [--zoom=1\|1.25\|2] [--paper] [--well] [--crop] case…` (cases `panel`, `panel-menu`, `inspector`, `inspector-menu`, `panel-delay`, `inspector-delay` (the clock's popover), `instrument`; `tools/input-well/shots.sh <dir>` renders them all; a demo interface of eight inputs; `--crop` also writes the panel's or inspector's region at the picture's own pixels); `tools/input-well/check.sh list` prints the open interface's inputs as the input menu groups them, `check.sh record 1,2,3-4 [--seconds=4] [--out=<dir>] [--driver=…]` records those inputs on strips of their own through the app's record button and prints each take's level — on the real driver the settings name (built with `--features asio` on Windows; a driver asked for and another opened exits 3), never writing the user's files; `python -I tools/input-well/compare_pair.py <dir>` then checks the pair take is In 1 / In 2 to the sample |
| `crates/cantus-ui/examples/shoot_inserts.rs`, `tools/inserts/shots.sh` | <!-- r47:inserts --> the insert panel and the inspector's channel sheet as a chain grows (ADR 0181): `cargo run -p cantus-ui --example shoot_inserts -- <dir> [--lang=en\|es] [--zoom=2] [--paper] [--n=0\|2\|9\|14\|32] [--slots=grow\|ten] [--row=compact\|lines\|labelled] [--offset] [--size=WxH] [--crop] [--map] panel\|inspector\|sheet-panel\|sheet-inspector` (a demo interface of eight inputs named as a driver names them; `sheet-*` puts the crops for 0, 2, 9 and 14 inserts side by side, `--ns=` for others); `tools/inserts/shots.sh <dir>` renders every look in Night and Paper, English and Spanish, at scale 2 |
| `crates/cantus-ui/examples/shoot_strip_rec.rs` | <!-- r47:recorder --> the recorder on the strip's face (ADR 0182, Memoria): the buffer listening with two takes kept, a take being recorded and a take chosen (trimmed, part selected), each in Slate Lapis Night and Paper, English and Spanish, at scale 2, from a real unit fed a sung phrase (no engine): `cargo run -p cantus-ui --example shoot_strip_rec -- [out-dir]` (default `target/shots/strip_rec`; `STRIP_REC_ONLY=<part of a name>` renders only those); a picture whose words are cut prints `CUT` |
| `tools/shots/check_displays.py`, `tools/shots/shoot_units.sh`, `tools/shots/ring_sheet.py`, `crates/cantus-ui/examples/font_hinting.rs` | <!-- r45:polish --> the units' display rules measured on the shots (ADR 0175): `bash tools/shots/shoot_units.sh <dir> [zoom…]` shoots every unit's editor with `shoot_polish --map` (a map of each word's glyphs, ink and clip, and the frame painted without its words) in a theme pair (`THEME=`/`PAPER_THEME=`, `UNITS=`), English and Spanish; `python tools/shots/check_displays.py <dir>… [--json out.json] [--crops <dir>]` reports each word under 4.5:1 on its glyph body, crossed by a line or an edge, cut or covered, or colliding (exemptions in `tools/shots/display_exempt.tsv`); `ring_sheet.py <dir> <out.png> --box=…` lays the light themes' ring of light as it was beside crisp (item 45); `cargo run -p cantus-ui --example font_hinting -- <stem> [zoom]` sets the small words under each hinting the rasteriser offers |
| `tools/grooves/check.sh` | <!-- r46:grooves --> the drum groove library's validator (ADR 0178): every built-in file in `crates/cantus-core/grooves/` parses, carries its CC0 line, has the set a song needs, complete metadata, fills that end on the bar, and four limbs can play each groove at the top of its tempo range — `bash tools/grooves/check.sh` from the root (runs `cargo test -p cantus-core --lib drumgroove` through `slot.sh`); `mock_panel.py <out dir>` (Pillow, `python -I` in the refs venv) draws the Grooves panel's mock-up for the owner — both default themes at 125 % beside a drop on the arrangement, and the dark one at 250 %, thumbnails from the real `rock.groove` |
| `tools/drummer/listen.sh` | <!-- r47:drummer --> the drummer's listening page (ADR 0183): each rudiment (flam, drag, ruff, roll) beside the plain stroke at 84 and 132 BPM through Tympanum's modelled studio kit and a General MIDI kit (Pulsus Studio, Cantus's grace notes — a hosted kit's path), a hi-hat row's swing off/58/66 %, humanise off and at two Variations, note repeat with a ramp into a crash, the hi-hat openness lane opening and closing — 24-bit WAVs rendered offline and a Spanish `index.html` with one line of what to listen for under each player; `bash tools/drummer/listen.sh [<out dir>]` from the root (default `$CANTUS_WORK/listen/r47-drummer`; runs the `drummer_listen` example of `cantus-ui` through `slot.sh`); `cargo run -p cantus-ui --example drummer_listen -- --measure` writes nothing and prints what the page does to the kit (each piece alone at the page's velocities and at 127: raw peak, 50 ms RMS, centroid, share above 8 kHz, −20/−40 dB times; whether a hat's note length chokes it; each take's normalising gain) |
| `crates/cantus-ui/examples/shoot_drummer.rs` | <!-- r47:drummer --> the drummer's grid controls as built (ADR 0183 §7): `cargo run -p cantus-ui --example shoot_drummer -- <dir> [filter…]` — scenes `grid` (the feel column and the hi-hat openness lane), `row-card`, `repeat`, `look-b`, `setting-a`/`setting-b` (Settings ▸ Appearance's row); <!-- r48:drum --> round 48's calm rows (ADR 0185): `board` (the approved board's own groove, the hi-hat chosen), `board-accent`/`-neutral`/`-velocity` (its note colourings), `classic` (round 47's grid), `menu` (the toolbar's "⋯"), `look-wide`/`look-narrow` (Appearance's two rows on a wide and a narrow page); Calm, Night and Paper, English and Spanish, 100 % and 150 %, each with its map and ground for `tools/shots/check_displays.py` |
| `crates/cantus-ui/examples/shoot_arrange48.rs` | <!-- r48:arrange --> the arrangement beside board `5v2-arrangement` (ADR 0186): `cargo run -p cantus-ui --example shoot_arrange48 -- <dir> [--look=calm\|night\|paper\|<preset>] [--lang=en\|es] [--zoom=1] [--classic] [case…]` — the board's own ten rows (`examples/shots_common/board5.rs`): `rest`, `playing`, `drag`, `tall` (rows of 56), `hover`, `hover-copies`, `hover-curve`, `hover-voice`, `states` (the eight headers), `window`, `window-playing`, <!-- r48:kits --> `chords`/`chords-far`/`chords-always` (chord names on clips, ADR 0189); `--classic` draws round 47's dress (`BOARD5_SOFT=1` with the takes the "before" pictures were drawn from) |
| `crates/cantus-ui/examples/shoot_desk.rs` | <!-- r48:desk --> the mixer dressed as the approved board 4, and the rack (ADR 0184): `cargo run -p cantus-ui --example shoot_desk -- <dir> [--look=calm\|night\|paper] [--lang=en\|es] [--size=WxH] [--rest] [--tint=0\|10\|18] [--fold] [--drag] [--tag=word] [case…]` (cases `mixer-wide`, `mixer-compact`, `mixer-large`, `rack`, `knobs`: every state of the calm knob and of the plain mini one); `tools/shots/desk_gate.py <shots dir> <out dir>` lays the app over board 4, wide and compact (Pillow) |
| `tools/shots/beside.py` | <!-- r48:drum --> a design board beside the app's own shot, pixel for pixel, with the share of pixels that differ (round 48's gate): `python tools/shots/beside.py <board.png> <shot.png> <out.png> [--crop=x,y,w,h] [--shot=x,y] [--x=2]` (Pillow; `--shot`: where the crop is in the shot) |
| `tools/design/render.py`, `to_penpot.py`, `penpot.py` | <!-- r49 --> the faces' mock-ups (BACKLOG §6o item 63, design first): `python tools/design/render.py <in.svg> <out.png> [scale]` renders a mock-up SVG through headless Edge with the app's IBM Plex; `python tools/design/to_penpot.py tools/design/penpot.py <in.svg> "<board>" <x> <y> [--export out.png]` puts it on the open Penpot page «04 Faces» as vectors with native texts (the SVG sent in pieces: the MCP server refuses a body over about 100 KB; the Penpot window must be awake); `penpot.py` is a direct MCP client for a session whose Penpot server did not connect (reads the address from `~/.claude.json`, never prints it). `shoot_skins -- <dir> <unit…> --drawn [--night]` takes the «before» photos |
| `crates/cantus-ui/examples/shoot_rack.rs` | <!-- r48:rack --> the channel rack dressed as the approved board 6 (ADR 0187): `cargo run -p cantus-ui --example shoot_rack -- <dir> [--look=calm\|night\|paper] [--lang=en\|es] [--zoom=2] [--size=WxH] [--rest] [--classic] [--tint=0\|10\|18] [--channel] [--lane] [--stepped] [--hover=x,y] [--tag=word] [case…]` (cases `board`: the board's own song playing; `long`: 64 steps; <!-- r48:kits --> `kits`: a Tympanum, a sampled kit and Pulsus over a bass; `window`: the whole window; `settings`: its Appearance rows); `--lane --hover=82,227` is the board's own state; `tools/shots/rack_gate.py <shots dir> <out dir>` lays the app over board 6 in the three looks (Pillow) |
| `tools/drums/mock_grouped_rows.py`, `tools/drums/mock_song_blocks.py` | <!-- r46:drum-song --> the drum grid's grouped-rows mock-up and the song blocks' (ADR 0179), drawn natively at 125 % in Night and Paper, Spanish, from Tympanum's studio kit and the real shots' colours (`mock_common.py`, `mock_grid*.py`, `mock_arrange.py`) — `python tools/drums/mock_grouped_rows.py <dir>` and `python tools/drums/mock_song_blocks.py <dir>` (Pillow) |
| `tools/drums/listen.sh` | <!-- r46:drum-song --> the song blocks' e2e song (intro, verse with Vary +2 and a fill every 4 bars, chorus Vary −1 with a clip edited by hand) rendered to a WAV for listening — `bash tools/drums/listen.sh <out.wav>` (runs `drum_song_e2e` through `slot.sh` with `CANTUS_DRUM_SONG_WAV`) |
| `crates/cantus-ui/examples/accent_gap.rs`, `tools/fonts/accent_gap.py` | <!-- r45:polish --> where a small bold weight closes its accents (ADR 0175 §6): `cargo run -p cantus-ui --example accent_gap -- <out.png>` sets «i», «í», «Í» in every bundled SemiBold, Medium and Regular file at 7–24 px by half pixels, hinted as the app hints and unhinted; `python tools/fonts/accent_gap.py <out.png>` prints per file where they stand clear — the masks `design::role::legible` holds |
| `crates/cantus-ui/examples/shoot_clip_make.rs`, `tools/clip_make/` | <!-- r46:clip-make --> *Clip from selection* and *Make…* (ADR 0180): `cargo run -p cantus-ui --example shoot_clip_make -- <dir> [case…]` (`CANTUS_SHOOT_LANG=es`; cases `window`: the whole window, a song with a verse and a chorus and a sung phrase under a time selection, Night and Paper, 100 % and 125 %; `panel`: *Make… riser* made of it, its panel open; `kinds`: the panel on each other kind; `check`: those shots with their maps and grounds for `tools/shots/check_displays.py`, the window at its least size among them); `python tools/clip_make/compare.py <built.png> <mock.png> <out.png>` lays the built panel above its mock-up at 1:1; `python tools/clip_make/mock_make_panel.py <out dir> [night_bg.png paper_bg.png]` (Pillow) draws the *Make… riser* panel's mock-up natively at 125 % in Spanish, alone and over a window shot, for the owner's word before it is built |
| `crates/cantus-engine/examples/riser_listen.rs` | <!-- r46:clip-make --> the riser's listening page (ADR 0180 §4): `cargo run -p cantus-engine --example riser_listen -- [out_dir]` renders every preset of the six *Make…* kinds on a synthetic pad, sung line and drum loop through `cantus_dsp::riser` at 120 BPM, with an `index.html` (default `F:\projects\cantus-work\listen\r46-clip-make`) |
| [`tools/arcus/`](../tools/arcus/README.md) | <!-- r42:arcus --> Arcus, the bowed string (round 42, ADR 0157): `listen.sh` (the owner's renders: the cello and the double bass, notes at three dynamics, a legato phrase with a CC1 swell, pizzicato, tremolo), `abx.sh` (the blind ABX's phrase `abx_phrase.mid` — written by `abx_phrase.py` — rendered at −1 dBFS and at −23 LUFS), `compare.sh` / `examples/arcus_compare.rs` (a render beside a recording: harmonics, the noise between them, centroid, onset), `presets.sh` (every preset's level on its role's phrase; `fit` sets it), `match.sh` (Arcus measured against recorded cellos and basses; `fit` fits model 2's match), `study_compare.py` (Arcus by the reference study's estimator against the band of real instruments), `pitch-table.sh` (the bowed-pitch table), `gate.sh` (the gate's probes); `pass4/` (round 42 pass 4, `CANTUS_PY`: `measure.sh NAME` renders the held-out notes and runs `study_compare.py`, `table.py A.json B.json` sets two such measures side by side, `bow_kinematics.py` the cellist's bow strokes from Pàmies-Vilà's motion capture, `lampis_attacks.py` a Guettler diagram from Lampis's cello-G attacks, `lampis_harmonics.py` the real string's harmonics against force, β and speed, `harmonics_by_register.py` and `pizz_detail.py` Arcus's harmonics per register and its plucks' T60 and thump against the references) |
| [`tools/arcus/`](../tools/arcus/README.md) (the upper strings) | <!-- r42:arcus-upper --> Arcus's violin and viola (round 42, `docs/round42/arcus-upper.md`): `upper-body.sh` (the violin's body fitted to the CNSM dataset's measured bridge admittance, written into `arcus_upper_body_data.rs`), `upper-pitch.sh` (their bowed-pitch table at their voices' rate), `upper-compare.sh` (Arcus beside the Iowa MIS and VSCO 2 CE recordings, each feature's distance beside the recordings' own), `upper-listen.sh` (the owner's renders and the blind ABX's pairs at −23 LUFS, `abx.html` set up beside them), `upper-measure.sh` + `upper_study.py` (the study's own estimator on Arcus's notes against the real instruments' band) |
| `tools/arcus/abx_kits.sh` | <!-- r43 abx-arcus --> Arcus's blind kits, one per instrument (violin, viola, cello, double bass): `abx_kits.sh <out dir> [<zip>]` renders this build (`arcus_upper_listen` — its `lower` mode the cello's and the bass's pairs, let go where the recording's bow stops — and `strings_listen`: `abx_phrase.mid` by the CC0 sample libraries through the sampler and by Arcus through the engine at its factory preset), makes each kit with `lab.py kit` on the subjects' `listening` sections (`abx_subjects.py` writes them), runs the browser check with `PW_DIR` (playwright-core 1.49 for Firefox 1466) and zips what a listener receives with a Spanish `LEEME.md`; `SKIP_RENDER=1`, `SKIP_KITS=1`; `SOUNDLAB_KIT_DIR=<kit> tools/soundlab/tests/run.py kit` holds a generated kit to the lab's kit guarantees |
| [`tools/arcus/demo.sh`](../tools/arcus/README.md) | <!-- r42:arcus-demo --> Arcus heard as music (round 42): an original *Andante cantabile* in D major for violin, viola, cello and double bass, the instruments entering and leaving (`examples/arcus_demo/`) — built in a running app through the picker, the preset browser and the commands, saved as `.cantus`, exported through the app's export (48 kHz 24-bit, −16 LUFS under −1 dBTP) with stems and a Spanish `index.html`; checks a second export and the saved project's are the same to the byte, and measures levels, each instrument's audibility per section, clicks at note boundaries and the hall's tail |
| `tools/listening/paganini_*.py` | <!-- r42 paganini --> Arcus against a real recording (round 42): Paganini's Caprice 24 (the `paganini` reference set, `tools/sound-refs`: QMUL's 2014 recording, the theme's public-domain MIDI; Variation 2 entered from the public-domain score) — `paganini_notes.py <work> [pair]` (the notes aligned to the recording by DTW, the strings of Variation 2's crossings, the scores), `crates/cantus-dsp/examples/paganini_render.rs` (`cargo run -p cantus-dsp --release --example paganini_render -- <score.txt> <out.wav>`: a text score on Arcus offline, the violin cantabile preset, `set pair 1` for one bow on two strings; `… -- ir <index> <low> <high> <out.wav>` an Aula response), `paganini_mix.py` (hall, −23 LUFS, the A/B), `paganini_compare.py` (spectrum, noise, intonation, envelopes, attacks, bow changes, dynamics, the two strings' ring, balance and interval), `paganini_page.py` (the Spanish page); the commands in `tools/listening/README.md` |
| `tools/arcus/fiddle/` | <!-- r42 fiddle --> the country fiddle (round 42, ADR 0164, `docs/round42/fiddle.md`; `CANTUS_PY`, `python -I`): `fiddle_measure.py run|table` (the fiddle study: real fiddling — the `fiddle` reference set, `tools/sound-refs` — against classical violins and our renders: fast notes' bursts, settling, rings and re-articulation, double stops, rhythm, vibrato, intonation, timbre, room; `fiddle_lib.py`, `fiddle_groups.py`, `fiddle_report.py`, `fiddle_truth.py` its parts), `fiddle_quick.py` (the headline measures for a few files beside the references'), `fiddle_ltas.py` (third-octave spectra beside the references'), `transcribe.py` (a reference phrase as notes for a comparison clip, the owner's ear only), `listen_page.py` (the Spanish listening page and the 16-bit chat copies); with `examples/fiddle_lab.rs` (`cargo run -p cantus-dsp --release --example fiddle_lab -- <dir> [key=value …]`: the lab's phrases before and after, both sides summed) and `arcus_demo -- <dir> fiddle` (the songs; `FIDDLE_TREN_AEAE=1` for *Tren* in AEAE) |
| `tools/design/r51halitus/` | <!-- r51:halitus --> the saxophones of Halitus's window (`docs/round51/halitus-face.md`, «Drawing it again»): the modelled alto and tenor rendered with Mitsuba 3 (`render_sax.py`, `cover.py`, `curtain.py`), put together as the files the program carries (`picture.py ship`) and as the approved boards (`window.py all <folder>`). `python -I tools/design/r51halitus/gen_rust.py [--check]` writes the tables `halitus_places.rs` and `halitus_reed_cycles.rs` and the palette `boards_halitus.rs`; the pictures are copied to `crates/cantus-ui/assets/halitus/` with their `SHA256SUMS`, which a test holds them to. The window as built: `cargo run -p cantus-ui --example shoot_skins -- <dir> halitus --tag tenor-edit-rest` |
| `tools/arcus-figures/` | <!-- r42:arcus-upper --> Arcus's realistic musicians (the woman, the man): `build_figures.py <makehuman/data> <system assets> crates/cantus-ui/assets/figures [--preview DIR]` builds `woman.fig` / `man.fig` from MakeHuman 1.x's CC0 assets (the base mesh, targets, skeleton and weights from github.com/makehumancommunity/makehuman, the suit, the shoes and the skins from `makehuman_system_assets_cc0.zip`; numpy and Pillow), `mh.py` (the assets' formats), `preview.py` (a small rasteriser to look while building), `sheet.py` (a shot or a crop beside a reference photograph for the design sheet), `sheet_v7.py` (sheet v7: every instrument with both figures, the side-by-sides and the hands' crops), `thin.py` (thins the live arms' meshes, called by `build_figures.py`), `hand_rig.py` + `hand_design.py` (a bow hold designed away from the app: `arm_aims` mirrored, rendered from three sides) and `hand_left.py` (a left-hand pose dumped by `CANTUS_DUMP_HAND=1` from `tests/arcus_hold.rs`); `left_hand.py` (the violin's and the viola's left hand authored from data: `solve <dump> --only=<who>-<inst>` per process, `pack <dump>` writes `assets/figures/left_hand.bin`, `look <dump> <dir> who inst string finger at` renders a row from four cameras; the dump from `CANTUS_HAND_DUMP=<file> cargo test -p cantus-ui --test arcus_hand_table -- --ignored dump`), `hand_sheet.py` (the 4-up: photograph 4, the app from its angle through `shoot_arcus --cam=`, the app's own camera at 200 %, photograph 3), `nup.py` (pictures side by side, labelled), `build_figures.py --only=woman|man` (one figure); <!-- r42:arcus-hair --> `hair_maps.py <in.png> <out.png> [--view <png>]` (a hair card's texture as its maps: strand detail without the large-scale light, the strands' way, coverage; called by `build_figures.py`), `hair_sheet.py <shoot_arcus.exe> <dir> [<sheet-v8 dir>]` (the faces and heads at 200 %, Photographic, Night and Paper, and before/after against sheet v8); <!-- r42:arcus-hand --> `hand_study.py <dump.json> <dir> [who inst string finger at]` (a solved left-hand pose from the app's camera, photograph 5's, 2's and 4's, with the photographs' picture measures — `left_hand_refs.md` holds the photographs' numbers; `HAND_AZ`/`HAND_EL` turn the app's camera), `hand_sheet_v10.py <shoot_arcus.exe> <dump.json> <dir> [--old-dump=<dump>] [--refs=<dir>] [--look=] [--theme=] [--only=who-inst]` (the app's own picture round the left hand from the earlier camera, the new one and photograph 5's angle, the hand and sleeve, the whole picture from both cameras; with `--refs` the photographs beside — keep those sheets outside the tree), `lids.py [--dir=<figures>] [--preview <dir>]` (the closed eyelids' morph, `assets/figures/<who>_lids.bin`; run after every build of the figures — it names vertices by index); <!-- r42:arcus-polish --> `measure_arms.py <makehuman/data> <system assets> [--only=woman; <!-- r42:arcus-hands --> <!-- r42:arcus-hands pass 2 --> `hand_solid.py` (the neck, fingerboard, strings and body from the table's dump as a sampled signed distance — `left_hand.py` keeps the skin out of it; `left_hand.py pen <dump> <dir> <who> <inst> <string>,<finger>,<at>` draws what goes in, red; `solve … --strings=0,1 --seed=<dir>` and `fix … --strings= --ats= --worse= --keys=` split and target the work), `hand_check.py <dump> [--pen]` (the solved rows that break the gates' rules, as `--keys=` for `fix`), `hand_cam.py <dump> <who> <inst> <string> <semis> <half>` (`shoot_arcus --cam=` for the app's own camera zoomed on the left hand, ~400 % at half 8 with `--scales=2`), `hand_zoom.py` (crops side by side), `hand_sheet_v14.py` (sheet v14 on the camera of d630eb474, first, third and high position and the bow hand); <!-- r42:arcus-hands pass 3 --> `finger_profile.py <figures> [woman|man]` (each finger's breadth and depth along it, and its nail, as the app loads the figure — the numbers `build_figures.py::finger_form` is set against), `left_hand.py fix … --dense` and `hand_check.py <dump> --pen --dense` (every skin point kept out of and checked against the instrument, as `arcus_hand_table`'s gate measures it), `CANTUS_HAND_TUNE="a,b,_,d…"` (the hands' skin's numbers in `views/inst/arcus_draw_skin.rs` overridden in `shoot_arcus` while designing: 0–2 the gains, 3–5 the sheen, 6–8 the blood tint, 9 the tips, 10 the knuckles, 11 the creases' floor); `hand_sheet_v12.py <before shots> <after shots> <dir> [--refs=<dir>]` (both figures' left hand in first and high position and the bow hand at 100 % — own pixels and 2x nearest — and 200 %, Night and Paper, both looks, before and after; with `--refs` the photographs beside — keep those sheets outside the tree); `left_hand.py` and `hand_design.py` read the figures from `CANTUS_FIGURE_DIR` as the app does, and the app reads `left_hand.bin` from it too (solve, pack and shoot without a compile); `CANTUS_BOW_GRIP="kc=a,b,c;hd=..;lean=..;mid=..;hang=..;slant=.."` overrides the bow hold's numbers (`scene/figure/grip.rs::BOW`) in `shoot_arcus` while designing it |man]` (the figures' arm anthropometry: segment lengths, the skin's and the sleeve's girths at the deltoid, the upper arm, the elbow, the forearm and the wrist), `polish_sheet.py <before shots> <after shots> <out> [--numbers=<file>]` (before/after sheets of the violinists from `shoot_arcus` output: the whole picture at 100 %, crops of the face, ear, neck, hands and arms at 200 %, both looks and themes); `CANTUS_FIGURE_DIR=<folder>` makes the app read `woman.fig`/`man.fig` and their lids from a folder `build_figures.py` wrote instead of the embedded ones — look at a rebuilt figure in `shoot_arcus` without compiling (unset in the app) |
| [`tools/video/`](../tools/video/README.md) | the launch video (round 41), from a clean machine to the cut — `voice/`: the takes (`takes_eleven.py` with its character ledger through `eleven-api.ps1`, whose key stays in Windows Credential Manager; `eleven_voices.ps1`; Chatterbox `takes.py`/`breathe.py`/`ref.py`; Qwen `takes_qwen.py`/`qwen_run.sh`), the gate (`gate.py`: Whisper word for word, levels, pace), the listening pages (`abpage.py`, `compare.py`, `page_shot.sh`), the chosen track (`choose.py`), the pins (`requirements*.txt`, `models.txt`, `fetch_models.sh`); `cards/`: the titles and end card (HTML rendered by headless Chrome, `render.mjs`, `view.py`); `film/`: `draft.sh`, `draft3.sh`, `int_worktree.sh`, `gently.sh`, `watchdog.sh`, `check_audio.sh`, `cut_frames.sh`, `heart_diff.sh`, `sheet.sh`, `review_sheet.sh`, the pinned ffmpeg (`ffmpeg.txt`); with `crates/cantus-ui/examples/film.rs` (the picture) and `soundtrack.rs` (the mix, in Cantus) |
| [`tools/video/shorts/`](../tools/video/shorts/README.md) | the vertical how-to shorts (TikTok, Reels, YouTube Shorts) — `make.sh <short> <lang> [film\|titles\|cut\|all]`: `film.rs`'s `v-<short>` take at 1080 × 1350 (`--frame`, `--lang`), the titles (`short.html`/`.css`/`.js` rendered by `render.mjs` through headless Chrome, timed from the take's JSON), the cut at −14 LUFS; the first is `v-stems` (Separate stems, best quality, the wait sped up) |
| [`tools/social/`](../tools/social/render.mjs) | the social accounts' images (`docs/social/`): avatars, the YouTube banner, watermark and the launch video's thumbnails, the 3:1 headers — `social.html`/`.css`/`.js` drawn in Lapis Night, rendered by headless Chrome at each platform's size (`node tools/social/render.mjs <out-dir>`, through `web/tools/cdp.mjs`), and `sheet.png`, every image with its circle crop, safe area and covered corner marked (`sheet.html`) |

The design for round 41's micro-tuning is [`research/instruments/microtuning.md`](../research/instruments/microtuning.md).

## Where to start reading

[`CLAUDE.md`](../CLAUDE.md) holds the working conventions; [`STATUS.md`](STATUS.md) says what
exists and what is next; [`BETA.md`](BETA.md) the road to the first public beta;
[`adr/`](adr/) every structural decision.

## Notes for machines behind a corporate proxy

A proxy that scans downloads (Zscaler and the like) may answer with an HTML page for a few
minutes instead of the file. `xtask asio-sdk` refuses anything that is not the pinned zip;
wait and run it again. Do not disable TLS checks or go around the proxy.
