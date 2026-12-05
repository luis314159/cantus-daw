# Round 45 — the adaptive piano roll, Tympanum's golden and cymbals, the units' own displays

**The owner's goal:** *"the best DAW in the world, made with excellence"* (Colossians 3:23).
Round 45 is `docs/next-session.md`, in the owner's order (2026-12-04, memory
`decision-beta20-then-r45`), decided by the integrator under the owner's mandate of
2026-11-22 (*"de todo lo pendiente decide lo que busque la excelencia"*):

1. **The piano roll that adapts to each instrument** (BACKLOG §3e, "One piano roll that adapts
   to each instrument"; waiting since round 43).
2. **Tympanum:** model 7's golden with its `DSP_VERSION`, then the struck cymbals
   (`research/cymbals-model7/design/`, `docs/MODELLING.md`).
3. **The polish round 44 left** (`docs/round44/polish.md`, "Moved to round 45", items 1–8),
   unit by unit, then a review per family; the owner's FL screenshots first (BACKLOG §6l.G
   item 44); the small debts (a lock for the theme tests, the light themes' knob glow — item
   45, Tabula — item 46, the arrangement's icons on the mixer's strips).

If a front ends early: the mixer strip's input well (BACKLOG §6l.F item 43). Otherwise it opens
round 46.

**The owner's rules:** every gap a feature leaves is closed in the same round; list as open only
what needs the owner (ears, eyes, hardware, a lawyer, his accounts). **The owner accepts**;
agents find defects but do not decide. Configurable with a sensible default (memory
`feedback-configurable-looks`). **Show progress often**: pictures and sound files the integrator
can hand him, saying what to look at or listen to. **A design sheet goes to the owner before a
full editor, and a Python mock-up before any change to the look** (memory
`feedback-desk-restraint`); each unit keeps its own skin (`feedback-plugin-personality`).

## The contract

Base: `r45/contract` = master `e0c499e64` + this commit. Every contract line in a shared file
carries **`// r45:contract`**; a line one builder owns in a file it does not own carries
**`// r45:<name>`**. Find anchors by the marker; line numbers drift.

- Locale areas, empty and registered in `cantus-ui/src/i18n.rs`: `areas/roll.*` (roll),
  `areas/roll_views.*` (roll-views), `areas/tympanum_plates.*` (tympanum),
  `areas/input_well.*` (input-well).
- No Rust types are declared here: the playing profile's types are `roll`'s first delivery
  (research, then ADR 0170 and the types). `roll-views` starts from that commit.

## Numbers (reserved — never take the next free one; ask)

| What | roll | roll-views | tympanum | polish | input-well |
|---|---|---|---|---|---|
| Schema | 91, 92, 93 | 94 | 95 (only if a stored key needs it) | 96 | 97 (`looks`: 98) |
| `DSP_VERSION` | 26 (only if a sound that ships changes — it must not by default) | — | **25** (the golden) | — | — |
| ADR | 0170 (one adaptive piano roll, the playing profile), 0171 (techniques in the instruments, MIDI 2.0 ids, the hosted map) | 0172 (tablature, the drum grid, the score's techniques) | 0173 (model 7's golden — or an amendment of 0168, say which), 0174 (the struck cymbals) | 0175 (the units' display rules) | 0176 (`looks`: 0177) |

The integrator renumbers at merge if two land out of order.

## Who owns what

One worktree per builder, branch `r45/<name>` from `r45/contract`. **Touch only what you
own**; anything else, say so in your report and ask the integrator first.

| Builder | Worktree | Owns |
|---|---|---|
| `roll` | `F:\projects\daw-r45\roll` | `cantus-core/src/note_art*.rs`, the new profile modules in `cantus-core` (`play_profile*.rs` or the name ADR 0170 gives), the profile's lines in each instrument's `cantus-core/src/inst/*.rs` (marked `r45:roll`), `cantus-project`'s migrations 91–93 and `fixtures/v91–93.cantus`, the engine's delivery of a note's techniques (`processor*.rs` lines marked `r45:roll`, `cantus-engine/src/inst/*` delivery lines), `cantus-dsp/src/exemplar_builtin*.rs` and `exemplar_art*.rs` (the guitar's techniques), the hosted plug-in's technique map (`cantus-host` lines marked), **all of `cantus-ui/src/views/piano_roll*.rs`** and `editor_tools.rs`, `areas/roll.*`, `research/ui/playing-profile-verified.md`, `docs/round45/roll.md` |
| `roll-views` (wave 2) | `F:\projects\daw-r45\roll-views` | new `views/tab*.rs`, `views/drum_grid*.rs`, `views/score_*.rs` (the techniques' marks), MusicXML's techniques (`cantus-interop`'s musicxml lines marked), the MCP tools for techniques (`cantus-ai`), recording a technique live (key-switch zone, a pedal; `views/recording*` lines marked), imports of Cubase's Expression Maps if it fits, `areas/roll_views.*`, `docs/round45/roll-views.md` |
| `tympanum` | `C:\projects\daw-r45\tympanum` | `cantus-dsp/src/pulsus*.rs`, `cantus-core/src/inst/tympanum*.rs`, `cantus-engine/src/inst/tympanum*.rs`, Pulsus's and Tympanum's golden files, the `DSP_VERSION` line, `tools/tympanum-phys/`, `research/cymbals-model7/`, `docs/round43/tympanum.md` (append) and `docs/round45/tympanum.md`, `areas/tympanum_plates.*`, `docs/MODELLING.md` (append) |
| `polish` | `C:\projects\daw-r45\polish` | (since `looks` started: not the strips' icons, Culmen or Nitor) the units' own display painters (`cantus-ui/src/views/fx/**`, `views/inst/**` — Tympanum's views included; tympanum asks for a marked line), `cantus-ui/src/kit/**`, `views/mixer*.rs`, `views/tabula*.rs`, `picker_catalog.rs`, `views/about.rs`, the theme tests' lock (`cantus-ui/tests/support/*` lines marked), the fonts' rasterisation, existing locale areas' wording, `docs/round45/polish.md` |
| `fl-study` (no cargo) | none — writes to `F:\projects\cantus-work\fl-research\r45\` and Python mock-ups there | `docs/round45/fl-study.md` (words only — **never a screenshot in git**), the BACKLOG §6l.G item 44's results (append) |
| `looks` (added 2026-12-05 after the owner's answers, `fl-answers.md`) | `C:\projects\daw-r45\looks` | `views/mixer*.rs` (headers A/B, the insert row's mix knob, the sidechain-from-selection menu, **the strips' icons — moved from `polish`**), `views/device_chrome.rs` (the Calm title bar), the picker's cards (`views/picker_grid.rs`, `picker_cover.rs`, `picker_thumbs.rs`, `picker_snap.rs`, `picker_warm.rs`), `views/appearance*.rs` and `owner_look*` (every look setting with what it changes and a live preview), Culmen's and Nitor's faces (`views/fx/maximizer*.rs`, `views/fx/nitor*.rs` — **moved from `polish`**), Comprimo's and Multiplex's mock-ups, `docs/round45/looks.md`; ADR 0177, schema 98 if a stored setting needs one |
| `input-well` (if a front ends early) | `C:\projects\daw-r45\input-well` | `views/mixer_strip*.rs` input lines marked `r45:input-well` (after `polish`'s mixer work merges), `areas/input_well.*`, the recording pickup's model (schema 97) |

**Shared files** (additive, each line marked): `cantus-core/tests/undo_invariants.rs`,
`cantus-ui/src/i18n.rs`, `cantus-engine/tests/{inst_contract,rt_memory}.rs`,
`cantus-ai/src/tools_args.rs`, `cantus-ui/tests/golden/mcp-tools-list.json`,
`docs/BACKLOG-excellence.md` (append), `docs/beta-checklist.md` (a *Ronda 45* item under your
name), `docs/DEVELOPING.md` §4 (one line per tool).

## Rules

- Work only in your worktree. Commit WIP often on `r45/<name>`; a cut session resumes. Files in
  pieces under ~300 lines per tool call. Stage by explicit path, never `git add -A`, `.` or a
  folder; never your `.cargo/`.
- Machine: `export PATH="$HOME/.cargo/bin:$PATH"`; your untracked `.cargo/config.toml` has
  `[build] jobs = 3`, no debug info, incremental off. **Every cargo command through
  `bash /f/projects/cantus/tools/build/slot.sh cargo …`** (three slots machine-wide). `df -h /c /f`
  before a build; stop under 10 GB free and tell the integrator. Long commands in the
  background. Test executables named `*setup*`/`*update*` need elevation: run them copied to a
  neutral name. Git Bash: a heredoc delimited by `EOF` fails — use `XEOF` or the Write tool; a
  backtick inside a double-quoted string runs as a command. `cargo fmt --all` fails on Windows
  (os error 206): `rustfmt --edition 2021 <files>` on the files you changed.
- Other projects share this machine (fabrum, ventia). Kill processes only by their command
  line, never by name.
- Downloads go to `F:\projects\daw-r45\downloads\<name>\`, never into a worktree. The proxy
  (Zscaler) may hold a download ~10 minutes and answer with an HTML page: check what arrives,
  wait, retry — **never bypass the proxy or TLS checks**. Licences: `cantus-dsp`, `-core`,
  `-engine`, `-project`, `-rt` are MPL-2.0 — read GPL code, never copy it.
- **No CPU claim measured while others build**: give costs side by side
  (`tools/test/ab-compare.sh`) and say the load; the integrator measures quiet.
- Windows: clippy `--all-targets` with `RUSTFLAGS=-D warnings` and the tests of every crate you
  touch. **No whole-workspace suite and no WSL check by builders** — the integrator runs them
  (RELEASING L11). Mind Linux yourself (`#[cfg(windows)]` code leaves Linux-only dead code).
- **An intermittent failure is hunted the same day** (RELEASING L12): loop it 30+ times alone,
  in its binary and with `--test-threads=1`; probe the writes. Never quarantine.
- **CLAUDE.md applies word for word**: every mutation a `Command` with an exact inverse and an
  undo-fuzz arm; tests first; real time (`rt_memory.rs`); null tests (a default touches no
  sample, to the bit; block sizes at tolerance 0; offline = real time; parallel = serial);
  deterministic maths (`cantus_dsp::math`); no golden hash moves except on purpose; strings in
  both locales; the hand-drawn kit; **an end-to-end test per feature** through
  `CantusApp::assemble` and the real engine; formats and protocols tested with bytes from
  outside sources; timing tests compare and take turns (RELEASING L3–L5).
- **Tools stay in the repository**: every script you use to test, listen, render or measure goes
  under `tools/` with a usage header and a line in `docs/DEVELOPING.md` §4.
- **Look at what you build** (`cargo run -p cantus-ui --example shoot -- <dir> …`) and **listen**
  (render to WAV). Pictures for the owner go to `docs/round45/<name>/`; listening pages to
  `F:\projects\cantus-work\listen\r45-<name>\` (out of git).
- Finish with `docs/round45/<name>.md`: what was built, measured, verified only in emulation, and
  **Left** (owner items only).
