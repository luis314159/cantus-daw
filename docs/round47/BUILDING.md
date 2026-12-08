# Round 47 — inserts that grow, a recorder on the strip, the drummer's tools

**The owner's goal:** *"the best DAW in the world, made with excellence"* (Colossians 3:23).
Round 47, in the owner's order (his message of 2026-12-08, which replaces the old
`docs/next-session.md`):

1. **As many inserts as a strip needs, and an input row with room** (BACKLOG §6l item 56; his
   question I0 in `docs/round46/owner-answers.md`). Today ten fixed (`MAX_INSERTS`); FL adds a slot
   as the last one fills. Show the used slots plus one empty slot that grows, no fixed limit in the
   model. Spend the room this frees on the input row: the interface's own channel name (not only
   «Ent 1»), a word on the pickup (before or after the effects) and a label on the clock.
   **A mock-up first, and the owner's word before the look is built.**
   With it, the small item: **a strip's input and its offset through MCP** (`set_track` sets
   neither today).
2. **The recorder on the strip** (BACKLOG §6m item 48): an effect that records what reaches its
   slot and passes the sound untouched (a null test to the bit), always listening to the last
   minutes, with its waveform, trim, normalise and a *Crear…* from item 47.
3. **The drummer's tools** (BACKLOG §6n item 52): flam, drag, roll and ruff as techniques of the
   drum profile, note repeat, humanise and swing per row, a hi-hat openness lane. **A mock-up first
   of what shows, and the owner's word before it is built.**

Items 53 and 54 (Tap2Find, a following drummer) wait for a later round.

**Not this round:** Tympanum's cymbals (they follow `research/cymbals-model7/next-plan.md`; do not
tune them with the old method, do not ask the owner to record anything) and the blind rematch
against FL (it waits for the owner's captures). The hi-hat lane drives what exists today (the
recorded tables' openness, a hosted kit's CC 4); it does not touch the cymbal model.

**Beta.22 is being published by session cantus-49 while this round starts.** Until it says beta.22
is out: no commit on master, no `rc/*` branch, no tag, nothing on the public repository, and
`F:\projects\daw-r46` (its integration and targets) is not touched. The round starts from master
`1bdd193c1`; a fix cantus-49 lands on master during its rehearsal is merged in afterwards.

**The owner's rules:** every gap a feature leaves is closed in the same round; list as open only
what needs the owner (ears, eyes, hardware, his accounts). **The owner accepts**; agents find
defects but do not decide. **A new look is a setting** with his pick as the default and the
original kept (memory `feedback-configurable-looks`), shown in Settings ▸ Appearance with what it
changes and a live preview. **A mock-up before any new look**, rendered large and sharp — drawn at
the size it is shown (scale 2 or a large window), never a small shot magnified — handed to the
integrator, who puts it on the owner's questions page; build what does not depend on the look while
he looks, and change course on his word. **Show progress often**: pictures and sound files the
integrator can hand him, saying what to look at or listen to. Never ask the owner about Tympanum.

## The contract

Base: `r47/contract` = master `1bdd193c1` (beta.22's code) + this commit. Every contract line in a
shared file carries **`// r47:contract`**; a line one builder owns in a file it does not own carries
**`// r47:<name>`**. Find anchors by the marker; line numbers drift.

- Locale areas, empty and registered in `cantus-ui/src/i18n.rs`: `areas/inserts.*` (inserts; the
  input row's words may also go in `areas/input_well.*`, which it owns this round),
  `areas/strip_recorder.*` (recorder), `areas/drummer.*` (drummer).
- No Rust types are declared here. `inserts` changes `MAX_INSERTS` and the engine's chain arrays;
  `recorder` adds an effect kind. Each says when its first model/engine commit lands, so the other
  two can merge it early.

## Numbers (reserved — never take the next free one; ask)

| What | inserts | recorder | drummer |
|---|---|---|---|
| Schema | 101 (only if a stored key needs it; a project with more than ten inserts must not open in an older Cantus silently truncated — decide in the ADR) | 102 (the recorder's takes in the project) | 103 (techniques, per-row humanise/swing, the hi-hat lane) |
| ADR | 0181 | 0182 | 0183 |
| `DSP_VERSION` | — | — (passes sound untouched) | — (if a shipped sound must move, ask) |
| Keymap `FILE_VERSION` | — | 23 (only if it takes a key) | 22 (note repeat or a technique key, only if needed) |

The integrator renumbers at merge if two land out of order.

## Who owns what

One worktree per builder, branch `r47/<name>` from `r47/contract`. **Touch only what you own**;
anything else, say so in your report and ask the integrator first.

| Builder | Worktree | Target (`target-dir`) | Owns |
|---|---|---|---|
| `inserts` | `C:\projects\daw-r47\inserts` | `C:\projects\daw-r47\targets\inserts` | `MAX_INSERTS` and every place that caps a chain (`cantus-core` model, `command.rs`'s arm, `routing.rs`, `routing_plan.rs`), the engine's per-chain arrays (`cantus-engine/src/graph/{strip,master,plan,plan_compile}.rs`, `messages.rs`'s `MAX_EFFECTS_PER_TRACK`, `processor_pool.rs`, `processor_snap.rs`, `profile.rs`, `scene_rt.rs` — the chain lines, marked), DAWproject read/write of inserts, the MCP mixer tools' insert limits (`cantus-ai/src/tools_mixer.rs`, `tools_json.rs`) and **`set_track`'s input and offset** (`cantus-ai/src/tools_tracks.rs`), `views/mixer_inserts.rs`, `views/inspector_channel.rs`, `views/inspector_menus.rs`, `views/inspector_record.rs`, `views/mixer_keys.rs`, `views/mixer_menu.rs` (insert lines), `inserts_clip.rs`, `agent_units.rs` (insert lines), `audio_setup/names.rs`, `areas/inserts.*`, `areas/input_well.*`, ADR 0181, schema 101, `docs/round47/inserts.md` and `docs/round47/inserts/` |
| `recorder` | `C:\projects\daw-r47\recorder` | `C:\projects\daw-r47\targets\recorder` | the recorder effect: its kind (marked lines in `cantus-core/src/effect.rs` and the effect catalogue / Tabula shelves / effect ids, ADR 0149), its engine side (new `cantus-engine/src/strip_rec*.rs` or `fx/strip_rec*.rs`; the hook where an effect is built, marked), its take store in the project (new `cantus-core` module, schema 102), its face (new `cantus-ui/src/views/strip_rec*.rs`; a unit face per ADR 0074, its own skin and colours — memory `feedback-plugin-personality`), *Send to the arrangement* and the drag (marked lines in the arrangement's drop code), the *Crear…* from a take (marked lines in `clip_make*.rs`, through its public API), `areas/strip_recorder.*`, ADR 0182, schema 102, keymap 23 if any, `docs/round47/recorder.md` and `docs/round47/recorder/` |
| `drummer` | `C:\projects\daw-r47\drummer` | `C:\projects\daw-r47\targets\drummer` | the drum profile's techniques (`cantus-core/src/play_profile*.rs` drum lines, marked; Tympanum's existing flam/roll articulations reached through `play_profile_map.rs`), note repeat, per-row humanise and swing, the hi-hat openness lane (model in new `cantus-core` modules, commands, the engine side in new files or marked lines of `processor_livetech.rs`), **all of `views/drum_grid*.rs`**, `views/piano_roll_tech.rs`, `views/piano_roll_lanes*.rs` (the lane's lines, marked), `areas/drummer.*`, ADR 0183, schema 103, keymap 22 if any, `docs/round47/drummer.md` and `docs/round47/drummer/` |

**Shared files** (additive, each line marked): `cantus-core/tests/undo_invariants.rs`,
`cantus-core/src/command.rs` (new variants and their arms), `cantus-ui/src/i18n.rs`,
`cantus-engine/tests/{inst_contract,rt_memory}.rs`, `cantus-ai/src/tools_args.rs`,
`cantus-ui/tests/golden/mcp-tools-list.json`, `cantus-project/src/format.rs` (one migration each,
in your number), `cantus-project/fixtures/v<yours>.cantus`, `docs/BACKLOG-excellence.md` (append
under your item), `docs/beta-checklist.md` (a *Ronda 47* item under your name, **in Spanish, with
the exact steps — never ticked by you: the owner ticks it**), `docs/DEVELOPING.md` §4 (one line per
tool), the manual's pages for your feature.

**Where two builders meet** (say it in your report; the integrator reconciles):
- `inserts` × `recorder`: a recorder is an insert like any other; with no fixed limit, a strip may
  hold several. The recorder's face reads which slot it is in («graba: entrada + 2 efectos»), so it
  uses the chain's index, never `MAX_INSERTS`.
- `recorder` × `drummer`: none expected.
- `inserts` × `drummer`: none expected.

## Rules

- Work only in your worktree. Commit WIP often on `r47/<name>`; a cut session resumes. Files in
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
  slots machine-wide; other projects share them). `df -h /c /f` before a build; **stop under
  10 GB free and tell the integrator**. C: is the tight drive this round (33 GB free at start):
  delete your target's `debug/deps/*.exe` once a test run is read. Long commands in the
  background. Test executables named `*setup*`/`*update*` need elevation: run them copied to a
  neutral name. Git Bash: a heredoc delimited by `EOF` fails — use `XEOF` or the Write tool; a
  backtick inside a double-quoted string runs as a command. `cargo fmt --all` fails on Windows
  (os error 206): run `rustfmt --edition 2021 --check` on each file you changed, `lib.rs` and
  `mod.rs` included, and fix what it shows.
- **Scripts carry guards.** Prefer the Edit tool for code. A script that edits: every
  `find`/`index` result checked, every loop bounded, output capped, written to a file with the
  Write tool and run with `python -I <file>`; never `python -` without a bound.
- **Other sessions share this machine** (cantus-49 publishing beta.22, fabrum, ventia, other Cantus
  sessions). Kill processes only by their command line, never by name. Never touch
  `F:\projects\video-work`, `F:\projects\daw-r42\integration`, `F:\projects\daw-r46`, any `listen`
  or `downloads` folder but your own.
- Downloads go to `C:\projects\daw-r47\downloads\<name>\`, never into a worktree. The proxy
  (Zscaler) may hold a download ~10 minutes and answer with an HTML page: check what arrives, wait,
  retry — **never bypass the proxy or TLS checks**. Licences: `cantus-dsp`, `-core`, `-engine`,
  `-project`, `-rt` are MPL-2.0 — read GPL code, never copy it.
- **No CPU claim measured while others build**: give costs side by side
  (`tools/test/ab-compare.sh`) and say the load; the integrator measures quiet.
- Windows: clippy `--all-targets` with `RUSTFLAGS=-D warnings` on each crate you touch, and the
  tests of every crate you touch (cantus-ui by its binaries you touch plus `--lib`; the whole
  cantus-ui in batches with `tools/test/ui-batches.sh` once before you hand back). **No
  whole-workspace suite and no WSL check by builders** — the integrator runs them (RELEASING L11).
  Mind Linux yourself (`#[cfg(windows)]` code leaves Linux-only dead code).
- **An intermittent failure is hunted the same day** (RELEASING L12): loop it 30+ times alone, in
  its binary and with `--test-threads=1`; probe the writes. Never quarantine.
- **CLAUDE.md applies word for word**: every mutation a `Command` with an exact inverse and an
  undo-fuzz arm; tests first; real time (`rt_memory.rs`: no allocation, lock, block or I/O on the
  audio thread); null tests (a default touches no sample, to the bit; block sizes at tolerance 0;
  offline = real time; parallel = serial); deterministic maths (`cantus_dsp::math`); no golden hash
  moves except on purpose; strings in both locales; the hand-drawn kit (no stock egui widgets, no
  literal colours, no `FontId::new`); **an end-to-end test per feature** through
  `CantusApp::assemble` and the real engine (memory `gotcha-boot-path`: the app never calls
  `CantusApp::new`); formats tested with bytes from outside sources (a DAWproject or `.mid` written
  by another program); timing tests compare with a reference timed beside them and take turns
  (RELEASING L3–L5); no test depends on a folder listing's order (L4); tests sharing the data
  folder leave each other's files alone (L5).
- **Tools stay in the repository**: every script you use to test, listen, render or measure goes
  under `tools/` with a usage header and a line in `docs/DEVELOPING.md` §4.
- **Look at what you build** (`cargo run -p cantus-ui --example shoot -- <dir> …`) in Night and
  Paper, English and Spanish, 100 % and 125 %, and **listen** (render to WAV). Pictures for the
  owner go to `docs/round47/<name>/`; listening pages to `F:\projects\cantus-work\listen\r47-<name>\`
  (out of git).
- Finish with `docs/round47/<name>.md`: what was built, measured, verified only in emulation, and
  **Left** (owner items only).
