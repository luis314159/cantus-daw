# Round 47 — `drummer`: rudiments, each row's feel, note repeat, the hi-hat's openness

Builder: `drummer` (branch `r47/drummer`, worktree `C:\projects\daw-r47\drummer`). ADR 0183,
schema 103. BACKLOG §6n item 52. What the others offer, with sources:
`docs/round47/drummer/references.md`. The mock-ups (two looks for each tool, Lapis Night and
Paper, English and Spanish): `docs/round47/drummer/*.png`, by `examples/shoot_drummer.rs`.

## What was built

- **Rudiments as techniques** — flam, drag, ruff and roll in the drum profile
  (`play_profile::tech`), with a grace's spacing (8–80 ms) and a roll's rate (2–16 a beat) as
  the note's value. Played at compile time (`rudiment::play`): Tympanum's own figures (flam 91,
  drag 92, roll 94 on the studio snare, started by their lead so the stroke lands on the note),
  a hosted kit's technique map when it names one, else Cantus's grace notes and roll strokes.
  The technique field and the brush offer them on every kit, and on a hosted or plain track
  whose keys are named in the drum grid (`track_profile`). MusicXML writes and reads them
  (grace notes, tremolo strokes); the W3C suite's 24a grace notes stay graces.
- **Each row's feel** — `Project::drum_feel`, one `DrumFeel` per track (swing 50–75 % on
  eighths or sixteenths, humanise ± 40 ms and ± 50 % with a seed, the hi-hat map);
  `Command::SetDrumFeel` with an exact inverse and an undo-fuzz arm. Why per track and not per
  clip: ADR 0183 §2.
- **Note repeat** — `drumfeel::repeat` (nine rates, flat, ramp or accent velocity); writes real
  notes through `place_notes`.
- **The hi-hat's openness** — the lane `Cc(4)` as openness, heard through Tympanum's own
  controller or a hosted kit's map, resting closed on the kit's scale; a pedal recorded or
  played live is converted the same way (live = recorded).
- **MCP** — `set_drum_feel`, `repeat_notes`; `get_play_profile` returns the feel.
- **The listening page** — `F:\projects\cantus-work\listen\r47-drummer\index.html`, 29 WAVs
  by `tools/drummer/listen.sh` (each rudiment at 84 and 132 BPM through Tympanum and a GM kit,
  swing and humanise on both kits, note repeat, the hi-hat lane).

### The integrated review's fixes (this pass)

1. **Strokes moved early before a start never sounded.** A Tympanum flam on a loop's first
   beat was silent on every pass after the wrap and from play started on it; a humanised kick
   on tick 0 pulled early vanished from playback and export for about half the seeds. The
   compile now keeps each early note-on's written tick (`TrackSnapshot::pulled`); a start, a
   seek, a wrap and a sync start or jump take them up at once (`first_event_due_from`); an
   edit under a playing transport does not. `felt` never goes before tick 0; a grace that
   would is not played. ADR 0183 §5.
2. **The freeze key** holds the drum feel (`SetDrumFeel` touches the track's source: refused
   while frozen; a re-freeze after a change is a new key); a recorder's takes are out of a
   strip's and the master's key; a frozen root's `delay_ms` and `device_out` are live.
3. **The side fuzzes** (device output, recorder, drum feel, round 46's delay) meet frozen
   sounds (`side_freeze_step`, a frozen sound in more than 200 steps of each) and check
   `freeze::consistent` after every command (`side_execute`). The drum-feel fuzz found one
   more at once (seed 23): a removed frozen track with a feel could not be undone — it came
   back frozen before its feel did, and its key did not match. `RemoveTrack`'s inverse now
   brings it back unfrozen, puts the feel back, then freezes it under the same key, in one
   step (`command.rs`, marked; `freeze_r47.rs` holds it).
4. **Duplicate track** copies the drum feel, in the same undo step.
5. **v103** read back (feel and rudiments; saved and opened the same); every older fixture
   has neither.
6. **The mock-up's captions** left the product's locale files for the example's own text.

### Step 3: the grid's controls (the owner's picks, 2026-12-08)

- **B3, each row's feel — numbers** (`views/drum_grid_feel.rs`): a column of 176 points
  between a kit's keys and the grid, each row's swing and humanise («58 %», «6 ms · 10 %»,
  «—»), headed in the corner; a click opens the row's card (swing grid, swing 50–75 %,
  timing 0–30 ms, level 0–50 %, Variation with steppers, *Reset the row*), each change one
  `SetDrumFeel`. A folded piece's row sets every stroke it holds.
- **B2, note repeat — real notes** (`views/drum_grid_repeat.rs`): the toolbar's *Repeat*
  field opens its card (rate off/1/4/1/8/1/16/1/32 and *Triplet*, gate 25–100 %, velocities
  as played/rising/falling with the range said); on a kit the Paint tool's stroke writes a
  note at each step of the rate, the ramp laid across the run when the stroke ends, one undo
  step. The strings no longer claim a live repeat while recording (not built). The triplet
  rates' words were wrong («1/4T» for eighth triplets) and are mended.
- **B4, the hi-hat's openness — a lane**: on a kit CC 4's lane is *Hi-hat openness*, first
  in the + menu, *Open* / *Half* / *Closed* on its body.
- **B1, the rudiments' look — A by default, B a setting**: Settings ▸ Appearance ▸
  *Rudiments*, with a flam, a drag, a ruff and a roll drawn live in the look chosen.
- Shots: `docs/round47/drummer/built/` (`examples/shoot_drummer.rs`, its maps and grounds for
  the display checker).

## Tests (Windows)

| Binary | Tests | What |
|---|---|---|
| `cantus-core` lib `drumfeel` | 9 | swing, humanise, repeat, the hat's map both ways, the early strokes at a start and tick 0 (64 seeds) |
| `cantus-core` lib `rudiment`, `rudiment::play` | 2 + 5 | spacings, figures, graces, rolls, a map's own |
| `cantus-core/tests/freeze_r47.rs` | 4 | the feel keyed and locked; takes change no key; delay and device output live; a removed frozen track with a feel undone |
| `cantus-core/tests/undo_invariants.rs` | 29 (4 side fuzzes changed) | each side fuzz with frozen sounds, `consistent` after every step |
| `cantus-engine/tests/drummer.rs` | 13 | Tympanum and hosted kits, real time = offline, block-size independence, the TD-11 capture, live = recorded, starts and loops |
| `cantus-ui/tests/drummer_e2e.rs` | 3 | painted flam and roll measured on the render (GM kit, Tympanum); duplicate track |
| `cantus-ui/tests/drummer_record.rs` | 3 | a pedal into a take, new and overdub |
| `cantus-ui/tests/drummer_grid_ui.rs` | 4 | step 3 through the roll's own `show`: a row's card and its undo steps; the *Repeat* card and a Paint run (sixteenths, 75 %, rising 60 → 112, one undo); the hi-hat openness lane; Settings ▸ Appearance's rudiments row |
| `cantus-ai/tests/tools_drummer.rs` | 5 | the two tools and the profile's feel |
| `cantus-project/tests/drummer_file.rs` | 2 | v103 and every older fixture |
| `cantus-score/tests/musicxml_rudiments.rs` | 3 | rudiments out and back, the W3C 24a graces |

Run in this pass, in the builder's own target (`targets/fixes-drummer`; every earlier result
in the shared `targets/fixes` was run again): `cantus-core` lib 753/0, `freeze` 41/0,
`freeze_r47` 4/0, `undo_invariants` 29/0; `cantus-engine` `drummer` 13/0,
`midi_controllers` 3/0; `cantus-project` `drummer_file` 2/0; `cantus-ui` `drummer_e2e` 3/0,
`drummer_record` 3/0, `agent_tools` 14/0, lib `i18n` 7/0. `cargo clippy --all-targets -p cantus-core -p
cantus-engine -p cantus-project -p cantus-ui -- -D warnings`: clean. `rustfmt --edition 2021
--check` on every changed file. The whole workspace suite and the Linux check are the
integrator's.

## Verified only in emulation

- **Hosted kits** (Superior Drummer 3, Addictive Drums 2, EZdrummer): a stand-in
  `InstrumentUnit` records what it is sent; no real plug-in was loaded. Their technique maps and
  hi-hat scales come from their documentation, not from the products.
- **An e-kit**: a Roland TD-11's captured pedal (Groove MIDI Dataset, CC BY 4.0, byte for
  byte) played through the engine's MIDI input path; no module was connected.
- **How it sounds**: the timings are measured (grace 30 ms ± 2, roll strokes 75 ms ± 2 at
  100 BPM); whether a flam or a roll sounds like a drummer only the owner's ear says (the
  listening page).

## Files outside my list (each line marked `// r47:drummer`)

`cantus-core/src/command.rs` (`RemoveTrack`'s inverse for a frozen track with a feel; the
`SetDrumFeel` arm), `cantus-core/src/snapshot.rs` (the compile's written ticks, `pulled`, `first_event_due_from`,
`control_rest`, `live_hat`), `padout.rs` (three fields), `freeze.rs` and `freeze_guard.rs`
(owned this pass), `cantus-engine/src/processor_snap.rs` (the start lookup, owned this pass),
`processor_msg.rs` (Play, Seek, SeekFrac, the live pedal), `processor_pass.rs` (the wrap),
`processor_sync.rs` (sync start and jump), `graph/track_controls.rs` (rest), `cantus-ui`
`record_pass.rs`, `clipboard.rs`, `live_tech.rs`, `views/arrangement_menus.rs` (duplicate,
owned this pass), `views/piano_roll*.rs` (the glyphs and the fields), `tests/agent_tools.rs`,
`cantus-score/src/musicxml*.rs`, `cantus-project/src/format.rs` and `examples/write_fixture.rs`
(schema 103), `docs/DEVELOPING.md` (the listening tool).

## Left (owner only)

- **The look in use**: the grid's controls as built (the shots, the checklist item).
- **His ear**: the listening page; whether a figure taken up at a loop's start (its stroke its
  lead late, ADR 0183 §5) bothers.
- **His e-kit and his plug-in kits**: `docs/beta-checklist.md`, *Ronda 47 — las herramientas
  del batería*.
