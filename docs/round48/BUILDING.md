# Round 48 — the approved desk and the drum grid, in code

**The owner's goal:** *"the best DAW in the world, made with excellence"* (Colossians 3:23). On
2026-12-10 the owner approved the designs and told the integrator to start (*"Procede como
recomiendas"*). This round builds what is drawn in `docs/round48/design/`. It does not redesign.

Four fronts in two waves, because the machine has room for one cargo build at a time:

| Wave | Builder | Builds |
|---|---|---|
| 1 | `desk` | the desk's tokens for every theme, the calm knob, the rack's plain knob, the mixer |
| 1 | `drum` | the drum grid A, the four note colours, the narrow-page rule for rows of tiles |
| 2 | `arrange` | the arrangement's headers and clips (board 5 v2) |
| 2 | `rack` | the channel rack's rows (board 6 v2) |

Wave 2 starts once `desk`'s tokens and knobs are merged. Everything tagged **MOTOR** on a board
(chord names on clips; per-step probability, repeat, pan and fine pitch) is a last phase of its own:
wave 1 and 2 do not draw it as if it worked.

**Not this round:** Tympanum's cymbals; the blind rematch against FL; the transport's and the
toolbar's redesign (BACKLOG §6o 60 and 61); the plug-ins' faces (63).

## The design is the specification

- Boards: `docs/round48/design/desk/*-{calm,night,paper}.png` and
  `docs/round48/design/drum-grid/A-final-*.png`, at 1 px = 1 pt at 100 %. The text on a board is
  Spanish and belongs to the board; the app's words go through the locale areas.
- Values: `docs/round48/design/desk-tokens.md` (215 tokens, three looks) and the note tokens in
  `docs/round48/design/drum-grid/note.md`. The formulas are in `design/scripts/desk_tokens.py`
  and `amber_rule.py`.
- **The three looks are Slate Lapis Calm, Slate Lapis Intense (Night) and Slate Lapis Paper.**
  Cantus ships 29 presets and users' own themes: every token is **derived from the theme by the
  formula**, never written as a literal per theme, and must land on the approved value in the three
  looks (±2 per channel; say where it cannot). Texts ≥ 4.5:1 and marks ≥ 3:1 **in every theme**,
  by a test over `PRESETS`. The high-contrast themes keep their classic drawing where a rule of
  theirs needs it.
- **The gate is a diff:** the same view shot at 100 % beside its board, same theme, side by side in
  `docs/round48/<name>/`. List every difference and say which are on purpose.

## The owner's decisions (do not reopen)

- The mixer knob is **Ø28** on wide strips and **Ø20** on compact ones; «Calma» is the new default
  finish on dark and light themes. Sphere's Glow and Crisp stay as choices.
- **«Color de pista»** 0 / **10 %** (default) / 18 % tints the mixer's bodies and the arrangement's
  headers, and the rack's *keys* (the rows stay plain: the integrator's choice, the owner may change
  it, so keep the rack's use of it in one place).
- The kit's amber is **fixed** by the rule in `desk-tokens.md`, not the 10 % mix.
- A selected strip or header lifts its own colour and takes a 1-pt outline in the highlight; no
  blue tint.
- Arrangement rows: a setting, **44 pt** by default.
- The notes' four colourings are a setting, **Jewel** by default.
- **Every row of tiles in Settings:** on a narrow page the label goes above and the tiles one to a
  line.
- **Every theme and every old look stays**, as a setting beside the new one (memory
  `feedback-configurable-looks`), shown with a live preview in Settings ▸ Appearance.
- Nothing is ever cut: it wraps, then it scrolls.
- The calm is measured: the *marks at rest* table in `design/desk-audit.md` §5 is a target, and the
  report gives the counts reached.

## Numbers (reserved)

| What | desk | drum | arrange | rack |
|---|---|---|---|---|
| ADR | 0184 | 0185 | 0186 | 0187 |
| Locale area | `desk` | `drum_look` | `arrange_look` | `rack_look` |
| Schema | — | — | — | 104 only for the MOTOR phase |

A look is a preference of the app (Appearance's file), never the project's: no schema bump. An old
Appearance file must load with the new defaults, and that has a test.

## Who owns what

Base: `r48/contract`. One worktree and branch per builder, `r48/<name>`. A line in a file you do
not own carries `// r48:<name>`.

| Builder | Worktree | Target | Owns |
|---|---|---|---|
| `desk` | `C:\projects\daw-r48\desk` | `C:\projects\daw-r48\targets\desk` | `kit/knob*.rs`, `kit/fader*.rs`, a new `kit/desk_tokens.rs`, `kit/appearance.rs`'s desk lines, `views/mixer*.rs`, `views/owner_look*.rs`, `views/appearance_shows*.rs`'s desk lines, `areas/desk.*`, ADR 0184, `docs/round48/desk*` |
| `drum` | `C:\projects\daw-r48\drum` | `C:\projects\daw-r48\targets\drum` | `views/drum_grid*.rs`, `views/appearance_preview.rs` (but for `desk`'s marked knob lines), a new `kit/note_colours.rs`, `areas/drum_look.*`, ADR 0185, `docs/round48/drum*` |
| `arrange` (wave 2) | `C:\projects\daw-r48\arrange` | `drum`'s, renamed | `views/arrangement*.rs`, `views/clips_chrome.rs`, `areas/arrange_look.*`, ADR 0186 |
| `rack` (wave 2, after `desk` ends) | `C:\projects\daw-r48\rack` | `desk`'s, renamed | `views/channel_rack*.rs`, `areas/rack_look.*`, ADR 0187 |

Shared, additive, each line marked: `views/workspace_settings.rs` (the Appearance page's rows),
`kit/mod.rs`, `views/mod.rs`, `theme.rs`, `docs/BACKLOG-excellence.md`, `docs/beta-checklist.md` (a
*Ronda 48* item in Spanish, never ticked by you), `docs/DEVELOPING.md` §4.

## Rules

`docs/round47/BUILDING.md` § *Rules* applies word for word, with these changes:

- **One build on the machine at a time.** `export CANTUS_SLOTS=1` and run every cargo command
  through `bash tools/build/slot.sh cargo …` from your worktree; `jobs = 2` in your untracked
  `.cargo/config.toml`. Before each build check free virtual memory
  (`(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory`, in KB): **under 4 GB, wait**. Other
  projects compile here too. Batch your edits: a build of cantus-ui is expensive.
- **Disk:** stop and report under 10 GB free on C: or 8 GB on F:. Write nothing to F:. Never run
  `cargo test -p cantus-ui` whole: name the tests (`--test <name>`), or it builds 168 examples
  (49 GB). `tools/test/ui-batches.sh` is the way to run them all.
- **Pictures of the app before the change** are your first commit (`docs/round48/<name>/before-*`):
  none newer than round 40 exists for the rack, nor for the mixer in Night and Paper.
- Commit on `r48/<name>` only. Never push, merge, tag, or touch master or the public repository.
- Do not message the owner; report to the integrator. When you need a decision that this file does
  not settle, pick the one closest to the board, go on, and list it.
- Finish with `docs/round48/<name>.md`: what was built, the board beside the app, the contrast test,
  the frame budget before and after, what is left.
