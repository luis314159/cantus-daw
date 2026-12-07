# Round 46 — `drum-song`: the drum grid by piece, and song blocks

ADR 0179 · schema 99 · branch `r46/drum-song`. Built on `grooves`' types (merged commit
`ba007d0f1`).

## What was built

### Part A — the strokes grouped under their piece (BACKLOG §6n item 55)

- **The mock-ups:**
  - `docs/round46/drum-song/grouped-rows-{night,paper}-es-125.png`: today's grid; folded
    with option A; every piece unfolded; the everyday mix; options B and C.
  - `docs/round46/drum-song/song-blocks-{night,paper}-es-125.png`: the blocks in a lane
    (A) or in the inspector (B); the menus; a clip «a mano».
  - Drawn natively at 125 % by `tools/drums/mock_*.py`.
- **Built as a setting** with the mock-up's recommendations as provisional defaults, each
  one constant away (`drum_grid_groups.rs`):
  - `BY_PIECE_DEFAULT` («Por pieza»; round 45's grid kept as the other choice);
  - `STROKE_LOOK` (A the mark; B a shade and C the score's sign also drawn);
  - `START_FOLDED`;
  - `DRUMMER_ORDER` (kick, snare, hi-hat, toms, ride, crashes … bottom up).
- **Where the pieces come from:**
  - Tympanum's `KitDef`;
  - a track's own «Pieza · Golpe» names (in the order written);
  - General MIDI's keys grouped as a drummer groups them (the hi-hat's three, the ride's
    bow and bell, the snare's three, the kick's two, the conga/cuíca/triangle/whistle/güiro
    pairs).
  - Pulsus's single pads look the same either way.
- **Folding:**
  - A piece's key has a fold mark. Clicking it (or anywhere on an unfolded piece's head)
    folds or unfolds the piece in one undo step, kept with the song
    (`ScoreSettings::drum_folds`).
  - A folded row holds every stroke's notes. The marks of what it holds are listed on its
    key.
  - The children of an unfolded piece read as their stroke alone.
- **Drawing on a folded row** writes the main stroke. The toolbar's **Golpe** (the stroke
  brush, kept across sessions) writes another wherever the piece has it. Moving a note
  along its row keeps its stroke.

### Part B — song blocks (BACKLOG §6n item 51)

- **The model:** `cantus_core::drumsong`, kept in `Project::drum_parts`:
  - a block per section name, so same-named sections share one;
  - a copy of its groove, *Vary* −3 … +3 with a seed;
  - *Fill every* 0/4/8 with its length and a crash after;
  - the fills it plays in turn;
  - the clips it laid, with the hash, start and length they were laid with.
- **Laying** (`lay_command`) is one `Command::Batch` (one undo step):
  - grooves go in as linked clips (ADR 0037) cut at fills and section ends;
  - a fill replaces the end of each phrase and ends on its bar;
  - a crash clip goes on the bar after a fill;
  - roles the kit lacks are reported;
  - laying one block touches only its clips.
- **Edited by hand:**
  - A clip edited by hand is kept as it is when its block is laid again.
  - It shows «a mano», with an amber dot on its block.
  - Its menu offers *Volver al groove del bloque* / *Sacar del bloque*.
- **Vary** (`drumsong_vary`):
  - Simpler drops in three tiers: ghosts and sixteenths, then off-beat eighths, then
    everything but the strong pulses and the backbeat.
  - Busier adds seeded shares: ghost notes, hat sixteenths, kick pickups, and from 2 an
    open-hat accent.
  - The downbeat and the backbeat always stay.
  - Density is monotonic in the amount; the same seed gives the same notes.
- **The view:**
  - *Parte de batería desde las secciones…* / *Quitar la parte de batería* on a drum
    track's menu.
  - The blocks lane is **under** the drum track (`views/drum_blocks*.rs`;
    `TrackRow::blocks`). The mock-up drew it over the track; under keeps the track's own
    row untouched and matches the take, automation and pitch lanes.
  - A block shows its groove and its words («Variar +2 · Relleno cada 4 · Crash»).
  - A click opens its settings: the groove (‹ › and a list), Vary as −3 … +3, Fill every
    No/4/8, the length, the crash. Every change lays the block again in one undo step.

## Tests and results (Windows; the machine shared with three builders)

**New tests:**
- `cantus-ui` lib `drum_grid_groups`: 8 tests.
- `cantus-ui` e2e `drum_grouped`: 6 tests — folded rows and the legend; the main stroke or
  the brush's; moving keeps the stroke; the fold mark in one undo step, a head takes no
  note, undone to the bit; one row per stroke is round 45's grid; the setting and the
  brush survive a restart; a hosted GM kit groups its hats.
- `cantus-ui` e2e `drum_song_e2e`: 2 tests.
  - The main one goes through `CantusApp::assemble` and the engine's offline render:
    1. A part is made from intro, verse and chorus sections.
    2. The kick and snare onsets are heard where the grooves put them.
    3. *Vary* +2 and *Fill every 4* on the verse change only the verse: the intro's and
       the chorus's notes are equal, and the intro's sound is equal to the bit. The
       fills end on bars 8 and 12.
    4. A chorus clip made unique and edited survives its block being laid again, and
       *Back to the block's groove* undoes cleanly.
    5. Everything undone back to the bit.
  - The second: the part round-trips through the file format.
- `cantus-core` `drumsong`: 8 tests — Vary on every built-in groove at every amount
  (backbeat, downbeat, monotonic density, the seed); fills every four bars of a bar and of
  a beat, with the crash after; same-named sections in one link group; a hand edit kept
  and laid again by force; one undo step; invalid parts refused.
- `cantus-core` undo fuzz: `drum_parts_laid_from_sections_undo_and_redo_among_the_others`
  (40 seeds × 80 steps, linked clips checked after every step). The score-settings arm
  draws `drum_folds`.
- `cantus-project` `format`: `schema_99_keeps_the_drum_grids_folds`; the newest-fixture
  tests now read `v99.cantus`.

**Suites:**
- The whole `cantus-ui` through `tools/test/ui-batches.sh`: 441 binaries, 3 345 passed,
  0 failed, 60 ignored.
- `cantus-core` and `cantus-project` whole (`--no-fail-fast`): 1 302 passed, 0 failed,
  3 ignored.
- `clippy --all-targets` with `RUSTFLAGS=-D warnings` on `cantus-core`, `cantus-project`
  and `cantus-ui`: clean.
- `rustfmt --check` on every file changed: clean.

**Shots** (`docs/round46/drum-song/shots/`, 40 of them, via `cargo run -p cantus-ui
--example shoot_drum_song`): `grid-folded`, `grid-unfolded`, `grid-strokes`, `blocks`,
`blocks-open`, each in Night and Paper, English and Spanish, 100 and 125 %.

**Listening:** `F:\projects\cantus-work\listen\r46-drum-song\index.html` and
`drum-song-vary-fills.wav` (40 s; `tools/drums/listen.sh`).

## Notes for the integrator

- **Schema 99** is written with placeholder migrations for 97 (input-well) and 98
  (grooves); renumber them at merge. Grooves' commit `ba007d0f1` (merged here) carries no
  schema.
- **The user's saved grooves.** `drum_blocks::library()` is `GrooveLib::builtin()` today.
  Once grooves' later commits are merged, it should become
  `GrooveLib::builtin().with(crate::grooves::load_user_from(&crate::grooves::user_dir()))`:
  one function, so a block can take a saved groove. It is not done here because those
  commits are not on this branch.
- **Lines in files I don't own** (all marked `// r46:drum-song`):
  - `piano_roll.rs`, `piano_roll_paint.rs`, `piano_roll_tech.rs`, `piano_roll_scale.rs`;
  - `arrangement.rs`, `arrangement_folders.rs`, `arrangement_auto.rs`,
    `arrangement_takes.rs`, `arrangement_headers.rs`, `arrangement_menus.rs`;
  - `views/mod.rs`;
  - `cantus-core` `command.rs`, `model.rs`, `lib.rs`, `notation.rs`, `freeze_guard.rs`;
  - `tests/undo_invariants.rs`, `cantus-project` `format.rs` and `write_fixture.rs`;
  - `tests/roll_fix_ui.rs`: its harness holds round 45's one-row-per-stroke setting.
- **«a mano»** is drawn in the theme's `highlight` token. The kit has no amber token;
  `highlight` is blue in Slate Lapis.

## The integrated review's fixes (`r46/drum-song-2`, from `r46/integration`)

Each finding now has a test that reproduces it the way a user meets it, and the rules are
written in ADR 0179's amendment. The root cause of 1–5: `plan` saw only its own records.

1. **Remove the part, make it again: drums doubled.**
   - *Quitar la parte de batería* now takes the part's unedited clips with it, in one step
     (`remove_command`).
   - Any clip left on the track now holds its slot.
   - Test: `f1_…`.
2. **A section renamed, another block laid over its old clips.**
   - A clip belongs to the block of the section it lies in *now*. Laying that block replaces
     the stale clips; a section with no block keeps its clips.
   - Tests: `f2_…`, `c8_a_section_with_no_block…`.
3. **A split clip put back laid a full slot over the right half.**
   - Windows are trimmed to the free spans, with the content offset kept.
   - Test: `f3_…`.
4. **A deleted laid clip came back.**
   - It is a *hole*: held until *Volver al groove del bloque*, either per clip or for the
     whole block from its settings («Volver al groove del bloque (n editados)»).
   - The block's dot shows it.
   - Test: `f4_…`.
5. **Ripple marked every later clip «a mano».**
   - Records keep their place from their section's start, so a section moved with its clips
     needs no rewrite.
   - Test: `f5_…`.
8. **Two kit maps.**
   - There is one now, `drumgroove_kit::for_track`, used by both the panel
     (`grooves::kit_map`) and the blocks.
   - Tests: `f8_…` (core) and the e2e `the_grooves_panel_and_the_blocks_use_one_kit_map`
     (the same notes from both).
9. **Parts outliving their track.**
   - `RemoveTrack` carries the part away, and its inverse is a batch that brings both back.
   - `SetDrumPart(None)` is accepted for a missing track.
   - The load repair (`drumsong::repair`, called from `format.rs`) drops parts of missing
     tracks, duplicates and invalid blocks, and sorts the parts.
   - A one-tick groove is refused; the bounds are 1/16 … 64 bars, 20 000 records and 20 000
     clips per lay. Nothing is quadratic.
   - The undo fuzz checks that no part outlives its track.
   - Tests: `f9_…`, `a_crafted_one_tick_groove…`, `a_crafted_drum_part_is_repaired_on_load`.
10. **The v99 fixture now carries a drum part.**
    - A General MIDI track with blocks, a fill with a crash, and records.
    - `schema_99_keeps_a_drum_part_that_lays_again_identically`.
    - The schema note and `migrate_98_to_99`'s docs name `drum_parts`.
12. **Long section names.**
    - Matching uses the same key cut to 80 characters.
    - A refusal always puts a status line with its reason (`drum_song.refused.*`), and
      `lay_command` never returns an empty batch.
    - Test: `f12_…`.

**The addendum:**
- **C2**, a clip grown over a fill:
  - The plan lays what does not collide (the fill's free half) and reports what it held.
  - A crash gives way only to user-made or edited clips and holes.
  - Test: `c2_…`.
- **C4**, the settings popup:
  - It is keyed by the app's project epoch and closes when its part or block is gone; it
    never reattaches after File ▸ Open (no `app.rs` change was needed).
  - Changes never run an empty batch.
  - E2e test: `the_block_settings_close_when_their_part_or_project_goes`.
- **C5**, names:
  - Laid clips are named by the caller's `Naming`: `grooves::clip_name` and «Crash».
  - E2e test: `laid_clips_are_named_in_the_interfaces_language` (en, es).
- **C8**, renames:
  - `rename_section` renames the section and carries every part's block in one batch: the
    section joins an existing block of the new name, a shared block is copied, a lone block
    is renamed.
  - The arrangement's rename field uses it.
  - *Volver al groove* lays the clip's section's block only.
  - Test: `c8_a_renamed_section_carries_its_block…`.
- **C9**, the groove list:
  - It scrolls inside 60 % of the window.
  - E2e test: `a_long_groove_list_scrolls_inside_the_window` (60 grooves).
- **Terminology:** «Estrofa» in the Spanish manual and in the checklist.

## Verified only in emulation

- Every test drives the app through `CantusApp::assemble`, the roll's and the
  arrangement's own `show`, and the engine's offline render. No real pointer or display
  was used, and no listening.
- *Vary*'s musical quality ("sounds like a drummer") is held only by its rules and
  invariants. The ear is the owner's (beta checklist, Ronda 46).

## Left (owner only)

- The answers to the mock-up's seven questions (`docs/round46/drum-song/`). Each is one
  constant or one small change away.
- Listening to the laid song (`tools/drums/listen.sh`, and the page in
  `F:\projects\cantus-work\listen\r46-drum-song\`).
- The beta checklist's three Ronda 46 items.
