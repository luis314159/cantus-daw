# ADR 0169 — Tympanum bakes its own pieces

Round 43. Accepted. Supersedes nothing; stands beside ADR 0064 (the arrangement's freeze) and
ADR 0168 (model 7, the struck drum), and is BACKLOG §4c.3.

## Context

Model 7's struck pieces cost what physics costs. Round 43 measured a busy studio kit at
**106.8 % of one core** where the measured tables cost 7.0 %, and the kick alone at **35.6 %**.
That is the price of a drum made real: two heads as modal fields, a contact solved
semi-implicitly, snare wires as one-sided collisions, the pieces hearing each other through
the air. The owner asked for the price to be payable **per drum**:

> Hay que pensar en un modo que adentro del arrangement pueda exportar las pistas en wav por si
> el user quiere ahorrar CPU y con un cambio que él decida si volver a generar.
>
> Pero esto de freeze debe ser un feature de Tympanum también … me gustaría que Tympanum por sí
> solo pudiera hacer esto.

Cantus already freezes a *track* (ADR 0064). That is the wrong grain here and in two ways.
A track freeze takes the whole instrument with it — every piece at once, the kit no longer
playable — when what a drummer does is finish the kick and go on sculpting the snare. And it
is Cantus's, so it is not there at all when Tympanum plays inside another host, which is
exactly where a 107 % kit hurts most.

The obvious shortcut — fit the drum's sound with parameters and play the fit — was measured and
thrown out earlier in this same round: a free parametric fit of a recorded hit lands **4.37 dB
per cell** from it, *further than a different stroke of the same drum* (0.99 dB). The owner had
already rejected that rung by ear. Whatever a bake is, it must not be a model of the model.

## Decision

**A piece records itself, by driving the real kit.**

1. `cantus_dsp::pulsus::bake` renders a take through `struck::kit::Bank` exactly as the kit
   plays it — the same strike, the same lane, the same chunking — so a baked take **is** the
   physics, bit for bit, and never a fit of it. A take is a **stroke in order**: the voice's
   strokes already differ because they wander by their causes, so take *k* of a layer is the
   piece's *k*-th stroke and nothing is drawn on the sound. Eight layers of the level law's own
   velocities and three takes each, by default.

2. **The stop rule cannot depend on the level.** The snare's wires proved it: with the render
   stopping at a noise floor, a take advanced the piece by a different number of samples than
   the live voice did, so the second stroke met the wires in another state. The floor trims
   what is *stored* and never stops the render.

3. **A take keeps the air the piece pushed out**, beside its sound — the model's own `Q̈`, what
   the other pieces hear through the bank's exchange. So a baked kick leaves a live snare's
   buzz under it unchanged, to the bit. No sampled kit can do this, and without it a baked
   piece would go quiet to the rest of the kit.

4. **A bake belongs to a kit piece, not to a table.** A kit picks a tom's struck drum by
   diameter, and the studio kit's four toms over three drums put two pieces in one place. Each
   tom table now has places of its own (`TOM_PLACES`), taken by the piece that first strikes
   it; the exchange is indexed by kind, and an untaken place is skipped, so a five-piece kit
   costs exactly what it cost before.

5. **The project holds which pieces are baked, never the audio.** One text key (`bake`), the
   pieces' indices; no schema bump, an older song opens with nothing baked, and setting a
   piece is one `SetInstrumentText` — its own exact inverse, one undo step. A bake is
   deterministic, so the engine makes it again when a song that asks for it opens and the same
   bits come back. A cache beside the freezes (ADR 0050) would only make that instant.

6. **`configure` is the audio thread**, so what it does there is lock-free and frees nothing:
   it looks a bake up in an append-only registry of slots and clones its `Arc`. The registry
   holds a clone for the session, so the clone a piece drops going live again is never the
   last. Everything that locks, allocates or thinks is in `prepare`, off the thread, from
   `inst::units_for` beside the hybrid's packs. While a worker runs, the piece plays live — as
   a hybrid kit plays generated while its pack downloads. The offline paths (`render`, the two
   freezes, the listening check) wait for it, because a render must be the take that was heard.

7. **Who decides on an edit** is the owner's switch, and only three answers are honest:
   *Live* (the default — computed at once and baked again in the background), *Ask* (computed,
   and it waits), *Keep* (it goes on playing the older sound, marked as old).

## Consequences

**What it is worth**: the kick, 35.6 % of a core computed → **0.17 % baked, 209×**, measured
best-of-three in one run (`baked_cost`).

**What a baked piece is**: a *sampled kit of itself* — the best one that could be made, since
every take is a real stroke of this drum's physics. A stroke on a drum at rest **is** the live
voice's own stroke, sample for sample, through the whole engine. What it cannot carry is the
drum's **memory**, and three things follow, each measured rather than described:

| | |
|---|---|
| velocity is quantised to the layers | a stroke between them plays the one under it, **brought to the level its own velocity asks for** — read between the two layers' measured levels, the bake's own law and no table beside it; exactly 1 at a layer, so a stroke there is still the live voice to the bit |
| the takes come round again | the returning stroke is 36.3 dB under its first; the live voice's own new stroke only 20.6 dB — it is still wandering |
| a stroke inside the last one's ring differs | peaks hold within 2.5 dB in a 120 bpm groove, 0.54 dB struck apart; the contact is not linear and a file cannot know the head is moving |

Every one of those is a sampled kit's limit with no way out of it. Here the live voice is one
click away, which is the whole design: pay for the piece you are still sculpting.

**What it costs in memory**, measured (`bake_weight`): at the default's floor (−72 dB, five
seconds) a kick is about 25 MB, a snare 5, a rack tom 15 and a floor tom 39 — a six-piece kit
a little under 100 MB (measured again after the kick's low losses were taken from the recording
rather than left free: its bake fell from 39 MB and from a tail that ran the whole eight seconds
allowed to one that comes to rest in 3.6). The registry holds 24 bakes and 512 MB at most; past that the pieces
play live and the face says so.

**In a groove, measured** (`tools/tympanum-phys/bake_demo.py`, the same rock figure live and
with all five pieces baked): the long-term level within **0.14 dB**, each stroke's peak **1.08 dB
from the live voice's on average** and 60 % of them within 1 dB (a roll: 0.89 dB and 76 %), the
worst stroke **4.2 dB** — a ghost note at velocity 30 landing on a head that was still moving,
which is the one thing a take cannot know. Before the in-zone level correction the worst stroke
was 7.9 dB, and that error was the sampled kit's oldest flaw rather than the drum's memory,
which is why the correction is in.

**A bake does not answer the others.** What the kick's pressure does to a drum depends on where
its heads were, which no file holds. So the snare is the last piece anyone should bake and the
kick the first — and the face's tooltip says exactly that.

## What the tests hold

- `a_baked_take_is_the_live_voices_own_stroke_to_the_bit` — the kick, the snare with its wires
  and a tom, every layer, every take in order.
- `a_baked_kick_leaves_a_live_snares_buzz_to_the_bit` — the air a take keeps.
- `a_baked_piece_does_not_answer_the_others` — what it gives up, held rather than described.
- `two_pieces_asking_for_one_table_are_two_drums` and
  `each_of_two_pieces_on_one_table_is_baked_on_its_own`; `no_kit_asks_a_struck_drum_to_be_two_drums`
  holds every modelled kit to the places a table has.
- `a_velocity_between_layers_is_brought_to_its_own_level` — the level between the layers to a
  hundredth of a dB, exactly 1 at a layer's velocity, nothing extrapolated past the ends.
- `a_baked_piece_allocates_nothing_on_the_audio_path` — through Pulsus's own path, under a
  counting allocator, while a roll wraps the takes and steals the oldest.
- `a_stroke_from_rest_is_the_live_voices_own_stroke_to_the_bit` and its five neighbours — the
  whole engine, through `render`.
- `clicking_a_piece_bakes_it_and_the_engine_makes_it` — `CantusApp::assemble`, the click, the
  undo, and the engine's own `prepare`.
- `baked_cost` and `bake_weight` (ignored, by hand) — the two numbers above.
- On disk (the amendment below): `a_bake_read_back_is_the_bake_that_was_written` (bit for bit,
  the air beside the sound), `a_file_is_refused_unless_it_holds_the_drum_that_was_asked_for`
  (eleven ways a bake can be another bake, each refused even when handed this one's file),
  `half_a_file_is_refused_rather_than_played` (cut at eight lengths, lengthened, and rubbish),
  `the_oldest_bakes_are_let_go_and_a_fresh_one_is_left_alone`, and
  `with_no_folder_nothing_is_written_and_nothing_breaks`.
- Through the engine: `a_bake_the_engine_made_is_written_out_and_reads_back_the_same` and
  `a_bake_another_session_left_is_read_instead_of_rendered_again` — which plants a file **no
  render could produce** (every sample inverted) and finds it in the registry, the one way to
  say “it was read, not baked again” without timing anything (RELEASING L3).
- Through the app: `the_boot_path_keeps_the_baked_pieces_in_the_data_folder`,
  `settings_say_what_the_bakes_hold_on_disk_in_both_languages` and
  `clearing_them_in_settings_empties_the_folder` (the click, then the folder).

## Amendment, 2026-11-30 — the bakes are kept between sessions

§4c.3's first leftover, built: `inst::tympanum_bake_disk`, a bake on disk at
`<data>/cache/tympanum/<key>.cbake`, written when a worker finishes one and **read instead of
rendered** when a worker is asked for one it already holds — tens of milliseconds against ten
seconds for a kick. A bake is deterministic, so a cached one and a fresh one are the same bits:
this is a speed and never a meaning, and a test says so by comparing a cached bake with a fresh
render of the same drum.

**The name is a hint; the file proves itself.** The file's name is FNV-1a over what the bake
*is* — the kit, the piece, its table, the tuning, ring and gain by their bits, the grid
(velocities and takes), the rate, the trim and `DSP_VERSION` — and the file then **repeats that
identity inside itself**. A read refuses a file whose stored identity is not the one asked for,
so a hash collision cannot serve one drum's sound for another's: the worst it can do is miss the
cache and bake again. (This is why the name is not the SHA-256 §4c.3 proposed: a cheap, stable
hash plus the file's own word is stronger than a strong hash trusted on its own.) A file that
does not read whole to its last byte is refused rather than played, at any length.

**It is the instrument's folder, not a project's**, as §4c.3 asked: the same drum is the same
file for every song, so re-baking after an undo costs nothing and two songs share the files. It
is set on the boot path (`CantusApp::assemble`, beside the peaks, the pitch and the warp
caches), and a plug-in in another host with nowhere of its own simply bakes in memory, as
before.

**What Settings says.** Beside the sample cache — the same question, what Cantus is keeping on
this disk — the figure and a *Clear*, in both languages. The folder keeps to 4 GB by letting the
oldest bakes go, and a file younger than ten minutes is left alone whatever the budget says,
because another Cantus window may be writing it (RELEASING L5). *Clear* is not the sweep: the
user asked in so many words, so even a bake written a moment ago goes.

**What this does *not* do, said plainly:** it does not **stream** a bake from disk, so the
512 MB the registry holds still bounds what one session can have baked at once — §4c.3 named
the streaming as the way past that ceiling. It was not built, and the reason is the measurement:
a six-piece kit is a little under 100 MB, so the ceiling is six kits deep, while streaming a
take means a disk read under a real-time deadline (ADR 0005) and the prefetching machine a
sampled kit needs. If a kit ever needs more than the budget, that machine is the thing to build;
until one does, it would be a cost with nothing to show. The size the cache buys is a *disk*
size, and that is what it now gives.

## Second amendment, 2026-11-30 — the kit written out as a sample pack

§4c.3's second leftover, built: *Export this kit as a sample pack*. **A modelled instrument
that hands you the sample library it generated, with the drum that made it still on screen.**

**The shape is DrumGizmo's**, written by `cantus_content::tympanum_pack`: a folder with a
`<drumkit>` file, a `Midimap.xml`, one folder and one `<instrument>` file a piece, and a 24-bit
WAV a take. Three reasons, in this order: it is an **open format with a published layout**;
Cantus already *reads* it (`drumgizmo`, `user_pack::dg`, written against the real DRSKit, whose
own files are in `cantus-content/tests/fixtures/drskit_minimal`); and a folder of plain WAVs
with XML beside them is the one drum-kit shape nothing has to be bought to open. An SFZ is not
written here because installing the folder makes one (`user_pack::dg`), from the same files.

**One instrument a piece, its own channel, one WAV a take.** DrumGizmo's `power` is the
velocity the layer was struck at; the takes of one layer share a power, which is exactly what
its round robin is for — they are the drum's own successive strokes. A baked take is the
piece's own lane, so there is nothing of the other pieces in it for a bleed fader to pull down,
and each instrument declares only its own channel. Nothing is normalised: one gain for the whole
kit, and only if a stroke stood over full scale, so the pieces keep their balance to the bit and
the README says the number.

**What made it goes with it**: `cantus-physics.json` names the model, `DSP_VERSION`, the kit,
the rate and, per piece, its table, tuning, ring, gain and grid. It names the tables rather than
copying their constants, because a table *is* the drum — its constants are generated and pinned
to `DSP_VERSION` — so those few numbers say exactly which physics made each file, and a reader
with Cantus can have the sound again *with* everything a pack gives up. The README says plainly
what that is: the velocities quantised to the layers, the takes coming round again, no stroke on
a head that is still moving, and the pieces no longer answering each other.

**Where it runs.** The writer is in `cantus-content` (GPL-3.0-or-later) and the job that joins
it to the bakes is in `cantus-ui` — **not** in `cantus-engine`, which is MPL-2.0 and must not
depend on a GPL crate (ADR 0047). The job is one worker with a bar over `2 × takes`: every piece
baked (through `tympanum_bake::make`, so a drum already in its cache is read rather than
rendered again) and then every take written, with a *Stop*. The face is one more chip beside
*All* — *Pack…* — which becomes its own percentage while it works and says under the hand what
it wrote, or why it did not.

**The licence**, as the owner decided: the sounds a user's own copy generated are theirs, to
use, change and sell, with no condition and no credit asked.

**What the tests hold.** `tympanum_pack`'s own six: a kit written whole with every sample it
names; **its shape against the real DRSKit's files** — the same elements and attributes, and
`filechannel` counting from one as theirs does, because an emulation that shares our mistake
proves nothing; our reader taking it and **every sample compared with the bake it came from**,
to the bit 24 bits can hold; one gain for the kit with the balance held to 0.05 of a factor of
40; nothing to write refused and a *Stop* obeyed; two pieces of one name kept two folders. The
job's four: baked then written with the bar reaching its end and the physics saying what made
it, the `BakeSpec` floor, a *Stop*, and a piece with no struck voice named in the reason rather
than panicking. And end to end through `CantusApp::assemble`:
`exporting_the_kit_writes_a_pack_cantus_can_install_again` paints the row with its chip, writes
the kick's twenty-four strokes, reads the folder back with the DRSKit reader, and **installs it
into Cantus** as anybody else's DrumGizmo kit — the SFZ and the microphones where the installer
puts them. The one step no headless test can press is the native folder dialog, which is why
everything after it lives in `export_to`.

## What is left

A hat's grid (openness × velocity), which waits because no plate is a struck piece yet
(BACKLOG §4c.3 item 3, and the cymbals' own build). Streaming a bake from disk is there too, as
item 1b, with the measurement that says it is not urgent.
