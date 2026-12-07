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

## Tests and results

(Filled at the end; see the final report.)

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
