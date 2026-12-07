# Round 46 — the mixer's input, drum programming to beat Superior Drummer, a clip from a selection

**The owner's goal:** *"the best DAW in the world, made with excellence"* (Colossians 3:23).
Round 46 is `docs/next-session.md`, in the owner's order:

1. **The mixer's input well** (BACKLOG §6l.F item 43; the owner's answers in
   `docs/round45/fl-answers.md` items 1 and 10).
2. **Drum programming to beat Superior Drummer, part one** (BACKLOG §6n items 49–51 and 55): our
   own CC0 groove library, saved grooves, song blocks with *Vary* and *Fill every 4/8 bars*, the
   articulations grouped under their piece (a mock-up first, the owner's word before it is built).
   Items 52–54 (drummer tools, Tap2Find, a following drummer) wait for a later round.
3. **A clip from a selection** (BACKLOG §6m item 47) with *Make… riser*. The recorder on the strip
   (item 48) only if a front ends early — the integrator decides.

**Not this round:** Tympanum's cymbals (they follow `research/cymbals-model7/next-plan.md`; do
not tune them, do not ask the owner to record anything) and the blind rematch against FL (it
waits for the owner's captures).

**The owner's rules:** every gap a feature leaves is closed in the same round; list as open only
what needs the owner (ears, eyes, hardware, his accounts). **The owner accepts**; agents find
defects but do not decide. **A new look is a setting** with his pick as the default and the
original kept (memory `feedback-configurable-looks`), shown in Settings ▸ Appearance with what it
changes and a live preview. **A mock-up before any new look**, rendered large and sharp (never a
magnified small shot), handed to the integrator, who puts it on the owner's questions page; build
on while he looks, and change course on his word. **Show progress often**: pictures and sound
files the integrator can hand him, saying what to look at or listen to. Never ask the owner about
Tympanum.

## The contract

Base: `r46/contract` = master `85868117d` (beta.21's code) + this commit. Every contract line in a
shared file carries **`// r46:contract`**; a line one builder owns in a file it does not own
carries **`// r46:<name>`**. Find anchors by the marker; line numbers drift.

- Locale areas, empty and registered in `cantus-ui/src/i18n.rs`: `areas/input_well.*`
  (input-well; registered in round 45), `areas/grooves.*` (grooves), `areas/drum_song.*`
  (drum-song), `areas/clip_make.*` (clip-make).
- No Rust types are declared here. `grooves` commits its ADR and types first and tells the
  integrator; `drum-song`'s song blocks build on that commit (its first part, the grouped rows,
  does not need it).

## Numbers (reserved — never take the next free one; ask)

| What | input-well | grooves | drum-song | clip-make |
|---|---|---|---|---|
| Schema | 97 (only if a stored key needs it) | 98 | 99 | 100 |
| ADR | 0176 | 0178 | 0179 | 0180 |
| `DSP_VERSION` | — | — | — | — (a new generator changes no shipped sound; if one must, ask) |
| Keymap `FILE_VERSION` | — | — | — | 21 (`NEW_IN_V21`); another builder needing a key asks |

The integrator renumbers at merge if two land out of order.

## Who owns what

One worktree per builder, branch `r46/<name>` from `r46/contract`. **Touch only what you own**;
anything else, say so in your report and ask the integrator first.

| Builder | Worktree | Target (`target-dir`) | Owns |
|---|---|---|---|
| `input-well` | `C:\projects\daw-r46\input-well` | `C:\projects\daw-r46\targets\input-well` | `views/mixer_inserts.rs`, the input lines of `views/mixer_strip.rs`, `mixer_rows.rs`, `mixer_layout.rs`, `mixer_menu.rs` (marked `r46:input-well`), `views/inspector_record.rs`, `views/inspector_sends.rs`'s routing rows, `record_session.rs`, `audio_setup/names.rs`, the strip-well look's lines in `owner_look_more.rs`, `appearance_shows.rs`, `appearance_preview.rs` (marked), the add-track and mixer **+** menus' *Add inputs…* lines (marked), `areas/input_well.*`, ADR 0176, schema 97, `docs/round46/input-well.md` and `docs/round46/input-well/` |
| `grooves` | `C:\projects\daw-r46\grooves` | `C:\projects\daw-r46\targets\grooves` | the groove pattern model and library in `cantus-core` (new modules; the name ADR 0178 gives — **not** `groove.rs`, which is ADR 0069's timing feel), the library's content files and the tool that checks them (`tools/grooves/`), the user library on disk (`data_dir()/grooves`), the browser panel for grooves (a new `views/grooves*.rs`; a marked line in the browser's tabs), *Save as groove*, the preview, drag and drop to the arrangement and the piano roll (new drop target lines in `samples_drop.rs` marked), MIDI import/export of a groove (`cantus-project/src/midi/` lines marked), the MCP tools for grooves (`cantus-ai/src/tools_grooves.rs` or `cantus-ui/src/ai_tools_grooves.rs`), `areas/grooves.*`, ADR 0178, schema 98, `docs/round46/grooves.md` and `docs/round46/grooves/` |
| `drum-song` | `C:\projects\daw-r46\drum-song` | `F:\projects\daw-r46\targets\drum-song` | **all of `views/drum_grid*.rs`** (the grouped rows), the song blocks' model and *Vary* / *Fill every N bars* in `cantus-core` (new modules), their commands, the song blocks' view (new `views/drum_blocks*.rs`; marked lines in the arrangement's clip menu and sections), `areas/drum_song.*`, ADR 0179, schema 99, `docs/round46/drum-song.md` and `docs/round46/drum-song/` |
| `clip-make` | `C:\projects\daw-r46\clip-make` | `C:\projects\daw-r46\targets\clip-make` | *Clip from selection* (new `cantus-ui/src/clip_make*.rs`, reusing `bounce.rs` through marked lines), the *Make…* generators' DSP (new `cantus-dsp/src/riser*.rs` and siblings), the derived clip's model and its re-render service (new modules in `cantus-core` / `cantus-engine`, ADR 0180), the menus' lines (arrangement clip menu, time-selection menu, the piano roll's selection menu, the audio editor — marked), `keymap.rs` (V21), `areas/clip_make.*`, schema 100, `docs/round46/clip-make.md` and `docs/round46/clip-make/` |

**Shared files** (additive, each line marked): `cantus-core/tests/undo_invariants.rs`,
`cantus-core/src/command.rs` (new variants and their arms), `cantus-ui/src/i18n.rs`,
`cantus-engine/tests/{inst_contract,rt_memory}.rs`, `cantus-ai/src/tools_args.rs`,
`cantus-ui/tests/golden/mcp-tools-list.json`, `cantus-project/src/format.rs` (one migration each,
in your number), `cantus-project/fixtures/v<yours>.cantus`, `docs/BACKLOG-excellence.md` (append),
`docs/beta-checklist.md` (a *Ronda 46* item under your name, in Spanish, with the exact steps),
`docs/DEVELOPING.md` §4 (one line per tool), the manual's pages for your feature.

## Rules

- Work only in your worktree. Commit WIP often on `r46/<name>`; a cut session resumes. Files in
  pieces under ~300 lines per tool call. Stage by explicit path, never `git add -A`, `.` or a
  folder; never your `.cargo/`.
- **Machine:** `export PATH="$HOME/.cargo/bin:$PATH"`. Your untracked `.cargo/config.toml`:

  ```toml
  [build]
  jobs = 3
  target-dir = "<your target from the table>"
  [profile.dev]
  debug = 0
  incremental = false
  [profile.test]
  debug = 0
  incremental = false
  ```

  Also `export CARGO_TARGET_DIR=<the same path>` in your shell (`tools/test/ui-batches.sh`
  measures the disk and deletes executables by that variable).
  **Every cargo command through `bash /f/projects/cantus/tools/build/slot.sh cargo …`** (three
  slots machine-wide; four builders share them). `df -h /c /f` before a build; **stop under
  10 GB free and tell the integrator**. Delete your target's `debug/deps/*.exe` once a test run
  is read if the drive is under 25 GB. Long commands in the background. Test executables named
  `*setup*`/`*update*` need elevation: run them copied to a neutral name. Git Bash: a heredoc
  delimited by `EOF` fails — use `XEOF` or the Write tool; a backtick inside a double-quoted
  string runs as a command. `cargo fmt --all` fails on Windows (os error 206): run
  `rustfmt --edition 2021 --check` on each file you changed, and fix what it shows.
- **Scripts carry guards.** Round 45 lost a machine for an afternoon to a `python -` rewrite whose
  `find` returned −1 and never advanced (25 GB of memory). Prefer the Edit tool for code. A script
  that edits: every `find`/`index` result checked, every loop bounded, output capped, written to
  a file with the Write tool and run with `python -I <file>`; never `python -` without a bound.
- **Other projects share this machine** (fabrum, ventia). Kill processes only by their command
  line, never by name. Never touch `F:\projects\video-work`, `F:\projects\daw-r42\integration`,
  any `listen` or `downloads` folder.
- Downloads go to `C:\projects\daw-r46\downloads\<name>\`, never into a worktree. The proxy
  (Zscaler) may hold a download ~10 minutes and answer with an HTML page: check what arrives,
  wait, retry — **never bypass the proxy or TLS checks**. Licences: `cantus-dsp`, `-core`,
  `-engine`, `-project`, `-rt` are MPL-2.0 — read GPL code, never copy it. **Grooves are written by
  us**: never transcribe or copy a commercial library's MIDI (Superior Drummer, EZdrummer,
  Groove Monkee, Toontrack, BFD…), not even to "start from".
- **No CPU claim measured while others build**: give costs side by side
  (`tools/test/ab-compare.sh`) and say the load; the integrator measures quiet.
- Windows: clippy `--all-targets` with `RUSTFLAGS=-D warnings` on each crate you touch, and the
  tests of every crate you touch (cantus-ui by its binaries you touch plus `--lib`; the whole
  cantus-ui in batches with `tools/test/ui-batches.sh` once before you hand back). **No
  whole-workspace suite and no WSL check by builders** — the integrator runs them (RELEASING
  L11). Mind Linux yourself (`#[cfg(windows)]` code leaves Linux-only dead code).
- **An intermittent failure is hunted the same day** (RELEASING L12): loop it 30+ times alone, in
  its binary and with `--test-threads=1`; probe the writes. Never quarantine.
- **CLAUDE.md applies word for word**: every mutation a `Command` with an exact inverse and an
  undo-fuzz arm; tests first; real time (`rt_memory.rs`); null tests (a default touches no
  sample, to the bit; block sizes at tolerance 0; offline = real time; parallel = serial);
  deterministic maths (`cantus_dsp::math`); no golden hash moves except on purpose; strings in
  both locales; the hand-drawn kit; **an end-to-end test per feature** through
  `CantusApp::assemble` and the real engine; formats tested with bytes from outside sources
  (a `.mid` written by another program); timing tests compare and take turns (RELEASING L3–L5);
  no test depends on a folder listing's order (L4); tests sharing the data folder leave each
  other's files alone (L5).
- **Tools stay in the repository**: every script you use to test, listen, render or measure goes
  under `tools/` with a usage header and a line in `docs/DEVELOPING.md` §4.
- **Look at what you build** (`cargo run -p cantus-ui --example shoot -- <dir> …`) in Night and
  Paper, English and Spanish, 100 % and 125 %, and **listen** (render to WAV). Pictures for the
  owner go to `docs/round46/<name>/`; listening pages to `F:\projects\cantus-work\listen\r46-<name>\`
  (out of git).
- Finish with `docs/round46/<name>.md`: what was built, measured, verified only in emulation, and
  **Left** (owner items only).
