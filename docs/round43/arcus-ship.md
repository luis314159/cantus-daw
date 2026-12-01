# Round 43 — `arcus-ship`: Arcus ships, with two demo songs

*Branch `r43/arcus-ship` (worktree `C:\projects\daw-r43\arcus-ship`, from master `777647152`).
The owner, 2026-11-30: "la próxima sesión sale con Arcus" — Arcus enters the picker for the
next release, with a fiddle song and a classical piece; his blind ABX (running apart, not
touched here) tunes the sound afterwards.*

## What changed

**Arcus in `InstrumentKind::ALL` and the picker** (ADR 0157, last amendment):

- `cantus-core`: `inst::arcus::READY` true; `InstrumentKind::ALL` twelve (Arcus after Fides,
  before the dancer). No schema change, no DSP change: `DSP_VERSION` stays 20, Arcus's sound
  is master's.
- `cantus-ui`: the picker's row (`picker_catalog`, slug `arcus`, *Other instruments*); its
  tile's subtitle *Violin, viola, cello, bass* / *Violín, viola, chelo, contrabajo* and its
  about without "Being built" (both locales). Its 39 factory presets (the four instruments'
  characters, the pizzicati and tremolos, the Fiddle) were already reachable through the
  preset browser and are now in the picker's search haystack with the rest.
- Kind-wide tests: `inst_contract`'s `per_kind!` gains `arcus` (twelve);
  `instrument_reference`'s `PENDING` names Arcus's default instance (below); `demos`'
  `NOT_YET` loses Fides (a new demo plays it, no earlier demo's sound moved);
  `arcus_pick_e2e`'s picker test runs (no longer ignored). The agents' `INSTRUMENTS` row, the
  bench's `kernels::instruments` and `listen.rs` already named Arcus (round 42's contract);
  the null corpus and the bench read `ALL`.

**Two demo songs** (`crates/cantus-ui/src/demos/`), in *File ▸ Demo songs* after the seven:

- **Cedar Creek** (`fiddle.rs`, id `fiddle`) — an original bluegrass breakdown in A major,
  120 BPM, 61 bars (kick-off 2 · A A B B · a banjo break · A B · tag 3). Arcus's violin on the
  *Fiddle* preset leads: the Nashville shuffle on the A part and the Georgia shuffle on the B
  part, slides, a hammered grace and blue notes as per-note bends, saw strokes, the chop on
  the kick-off and behind the banjo, the open string beside the tune (one bow on two strings,
  chosen from the bar's chord) from the second A on. Fides plays the banjo (quiet eighth-note
  rolls behind the fiddle, sixteenth-note rolls carrying the tune in its break) and the guitar's
  boom-chuck; Arcus's double bass the two-beat pizzicato; Pulsus II's jazz kit the brushes'
  train beat. Inserts: Aequalis and Comprimo on the fiddle and the bass, low cuts on the
  plucked strings, Comprimo on the kit, a room (Spatium) on a return; the master chain of the
  other demos (Aequalis, Multiplex glue, Latitudo, Culmen).
- **Canon in D (Pachelbel)** (`canon.rs`, id `canon`) — Pachelbel's canon over a ground
  (public domain), Cantus's own arrangement at 64 BPM: sixteen statements of the ground on the
  cello (walking in eighths at the climax), the double bass doubling it (plucked for the light
  middle variations), the first violin playing a variation a statement, the second violin each
  one a statement later and the viola two later (an octave down where it stays on the viola),
  Chorda's *Baroque* piano as the continuo from the fourth statement, a ritardando over the last
  two into a held D-major chord. Variations 1–4 are Pachelbel's; 5–12 are written for this
  arrangement over his ground (every beat opens on a note of its chord). The strings on one
  bus (Comprimo's glue) into a concert hall (Spatium); the same master chain.
- `bowed.rs` (new): the bowed parts written as a player reads them (the melody text with
  marks) and played the way a user enters them in Cantus — each note's articulation and bow
  (`note_art`), per-note bends, CC1/CC11/CC21 lanes. `fiddle()` is round 42's fiddler
  (`examples/arcus_demo/fiddle.rs`, which the owner heard) brought into the library;
  `classical()` writes slurs as overlapping legato notes with alternating bows and leaves the
  stroke's shape, vibrato and intonation to Arcus's own player (ADR 0166). `Song::bowed_clip`
  puts them in a clip (no feel added; a note never rounds past its clip's end).
- `render_demos -- <out> --whole [id…]` writes the songs whole as 24-bit WAVs with every track
  soloed beside them, and measures them (below).

## What each test holds

- `arcus_pick_e2e` — the picker lists Arcus in both languages on *Other instruments*;
  choosing it through `CantusApp::assemble` adds a legato cello whose slurred pair plays in
  tune through the processor; the pizzicato preset applied as the browser applies it plays.
- `arcus_ship_e2e` (new) — a person finds Arcus on the shelf and by the words *violin, viola,
  cello, fiddle, pizzicato*, adds it from the picker, and a note is heard through the real
  engine; each new demo opens through *File ▸ Demo songs* (the action, the picker's request,
  the unsaved-work question answered) and every Arcus track, soloed from its first note, is
  heard through the processor.
- `demos` — every song (nine) renders clean, mastered within −16…−12 LUFS under −0.9 dBTP,
  55–150 s long, every track heard in its window (*Cedar Creek* bars 42–50, the canon bars
  16–24), nothing outside the song, no note written twice, every ready kind in some demo
  (Tympanum the one exception, still waiting for the owner's blind listening), saved and
  opened unchanged.
- `bowed`'s unit tests — the line's marks read; a slur is one bow (the first note bowed, the
  rest legato and overlapping, the next bow the other way); a drone is an open string in the
  chord beside the note's.
- `instrument_reference` — Arcus's new instance (a legato cello at `gain` 0, the staging triad
  sounding as one bowed note) sits 8.6 LU under the reference, listed in `PENDING` for the
  owner's ABX (its presets carry their level by `gain`, `arcus_level_e2e`).

## What was measured

The songs whole, through `render_demos -- C:/projects/daw-r43/listen/arcus-demos --whole fiddle
canon` (the engine's offline render, written by the export's own WAV writer, 24-bit, 48 kHz,
as mixed — no normalisation; each track soloed beside it). Loudness by BS.1770-4 (the demos
tests' `measure`), true peak by the meters' 4× detector:

| | length | integrated | true peak | sample peak | longest stretch under −50 dBFS |
|---|---|---|---|---|---|
| *Cedar Creek* (`fiddle.wav`) | 2:02 | −14.2 LUFS | −1.18 dBTP | −1.18 dBFS | 0.9 s (the kick-off's first beat and the chops' rests) |
| *Canon in D* (`canon.wav`) | 2:07 | −14.1 LUFS | −1.25 dBTP | −1.27 dBFS | none |

Each track alone (its strip, its sends, the master chain), and how many of its notes are
heard (over −45 dBFS in their first 100 ms):

| *Cedar Creek* | LUFS | notes heard | | *Canon in D* | LUFS | notes heard |
|---|---|---|---|---|---|---|
| Fiddle (Arcus) | −15.0 | 614 / 616 | | Violin I (Arcus) | −18.0 | 275 / 275 |
| Banjo (Fides) | −23.0 | 403 / 403 | | Violin II (Arcus) | −18.1 | 267 / 267 |
| Guitar (Fides) | −23.7 | 551 / 551 | | Viola (Arcus) | −20.1 | 259 / 259 |
| Double bass (Arcus) | −19.7 | 124 / 124 | | Cello (Arcus) | −20.1 | 153 / 153 |
| Drums (Pulsus II) | −27.4 | 715 / 715 | | Double bass (Arcus) | −20.7 | 121 / 121 |
| | | | | Continuo (Chorda) | −27.2 | 316 / 316 |

The two fiddle notes not heard in their first 100 ms are chops' crunches under the threshold,
not silences. The first mix had the fiddle song at −11.8 LUFS (Culmen's drive 7 dB, now 4.5)
and the banjo and guitar 2–3 dB further under the fiddle (raised). The tests' render of the
whole demos (`every_demo_renders_clean_and_at_a_sane_loudness`) measured the canon at −14.7
LUFS before its drive went 6 → 6.6 dB.

`arcus_ship_e2e`'s Arcus tracks through the processor, two seconds from each one's first note:
the fiddle −34.5 dBFS RMS (the kick-off's sparse chops), the fiddle song's bass −18.8, the
canon's violins −28.2 and −27.8, viola −26.9, cello −25.4, bass −21.8 (their entries, piano).

## What remains

- **The owner's ears**: the two songs and their stems are in
  `C:\projects\daw-r43\listen\arcus-demos\` (the beta-checklist's *Ronda 43 — Arcus en el
  selector*). His blind ABX goes on tuning Arcus's sound; a change there moves both songs (and
  their hashes in the corpus, compared build against build).
- **Arcus's default level** (`instrument_reference`'s `PENDING`): a new Arcus at `gain` 0 is
  8.6 LU under the reference; its presets are level. A default `gain` (a tested 0 today) is
  part of the sound the ABX decides.
- **The site**: Arcus's card is in `web/src/units_data.rs` with its pictures (EN and ES); its
  preset excerpts (`render_unit_sounds -- web arcus`), a `/learn` manual page and the two
  songs' excerpts in the home page's player (`web/src/listen.rs` lists six of the nine) are
  not made; the web crate's tests and the WebAssembly budget were not run here.
- **Sections** (one Arcus with a *Section* choice) are round 43's next work, not this
  branch's; the release notes' *Known limits* say every Arcus is one player.
- `docs/STATUS.md` is the integrator's (its header still says Arcus waits for the ABX).
- **Arcus's rest** (found by the kind-wide contract, its first run over Arcus):
  `inst_contract`'s `at_rest::arcus` — some histories never reach exact rest within 30 s of
  silence (a cello at its defaults once in three trials, random patches more often), and after
  a rest the next notes differ from a reset unit's by parts in a million. Arcus is listed in
  `REST_PENDING` with the reason (every trial still runs and prints; the test fails once
  fixed). The fix is in `cantus_dsp::arcus::play` (what `reset` clears and `at_rest` does not
  check: the bow's next direction, the note memories, a voice's state; or a filter that never
  reaches zero) — a DSP change this branch was told not to make. Effect today: an idle Arcus may
  never be skipped by the engine, and a note after a long silence is not a fresh instance's to
  the bit.
- `cantus-core`'s `set_clamps_rounds_and_clear_restores_the_default` now clears the four macro
  depths a new Arcus maps (`arcus::DEFAULT_DEPTHS`, shared modulation keys) before asking for a
  bare spec.

## What the kind-wide tests asked of Arcus

Run over Arcus for the first time once it was in `ALL` (Windows, the whole `cantus-ui` suite
and the core, engine, project, AI and DSP suites), they asked for, and got:

- `learn_everywhere` — Arcus's stepped choices in the controllers' table
  (`inst_choices`: instrument, technique, play mode, dynamic and vibrato sources, friction,
  bow direction, the cross-tunings by their full names, the card's chips as their short forms).
- `ux_help_line` — the picture's drag (contact across, force up and down) says so on the help
  line (`arcus.picture.hint`, both languages).
- `kit::skin::side`'s uniqueness rule — Arcus's accent was 3° from Comparatio's walnut
  colourway, both of wood: garnet 335° → a plum garnet 312° (26° from Comparatio, 56° from
  Fides's copper). The site's and README's pictures were shot again with it.
- `preset_render` — 19 of Arcus's 39 presets sit outside their role's ±2 LU window on the
  browser's audition phrases (the violins and violas +2.3…+3.8 LU, the bowed basses −4.5…−6.0,
  the viola's tremolo −2.4): its presets were levelled in music by `arcus_level_e2e` instead.
  Listed in `tests/data/preset_render_known.txt` with the measures (the mechanism's own list;
  it was empty), for the owner's ABX to settle with the sound.
- `project_ids_e2e` — its 72 pairs of nine demos (42 of seven before) filled the engine's
  event queue (4 096): the test never drained it, as every UI frame does (`engine.poll()`), and
  after some fifty switches the engine had nowhere to hand back the old project's units and
  counted them dropped. Measured with the old demos alone in nine places: the same drops at
  the same point, so it was the harness, not the songs. The test now polls as a frame does.
- `instrument_reference`, `inst_contract` (rest) and `cantus-core`'s clear test — above.

## Suites run (Windows, this branch)

- `cantus-core`, `cantus-engine`, `cantus-project`, `cantus-ai`, `cantus-dsp` (`--no-fail-fast`):
  4 271 passed, 2 failed, 147 ignored — the two (`set_clamps_rounds_and_clear_restores_the_default`,
  `at_rest::arcus`) answered above and run again green (50 and 55 passed).
- `cantus-ui` whole (`--no-fail-fast`): 3 153 passed, 5 failed, 61 ignored — the five answered
  above and run again green (`kit::skin` 37, `learn_everywhere` 12, `preset_render` 2,
  `ux_help_line` 1, `project_ids_e2e` 3), with `demos` 13, `arcus_pick_e2e` 2 and
  `arcus_ship_e2e` 2.
- `cargo clippy --all-targets -p cantus-core -p cantus-engine -p cantus-ui -- -D warnings`:
  green. `rustfmt` file by file on every changed file (`cargo fmt --all` fails on Windows with
  os error 206).
- **Not run**: the Linux check in WSL (F: had 15 GB free; the WSL disk lives on F: and grows
  30–40 GB in a build — `tools/wsl/guarded.sh` would stop it under its floor) and so
  `cargo fmt --all -- --check` on Linux; the web crate's tests and the WebAssembly budget.
