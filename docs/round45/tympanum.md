# Round 45 — Tympanum: model 7's golden, and the ride struck in the kit

The `tympanum` builder's log (branch `r45/tympanum`). The brief: model 7's golden with its
`DSP_VERSION` first, before any more tuning; then the struck cymbals in the design's order, the
ride's bow first (`research/cymbals-model7/design/DESIGN.md`, `docs/MODELLING.md`); the judges
before any sound reaches the owner; the model experimental and opt-in, model 1 untouched.

## 1. The golden (ADR 0173, `DSP_VERSION` 25)

Model 7 had no stored answer: everything that held it compared the voice with itself. Now:

- **cantus-dsp, `pulsus_struck_golden_tests.rs`** — each of the five struck pieces alone (three
  strokes, 30, 80 and 127, each into the last one's ring: the contact at three speeds, the wander
  between strokes, the restrike), each **baked** (two layers, two takes: both layers, between
  them — the in-zone level correction — and the takes coming round), and all five **together**
  hearing each other. Every render twice, in blocks of 64 and 480, which must agree to the bit
  before the hash is read: a golden can never pin a chunking artefact.
- **cantus-engine, `each_model_s_groove_through_a_unit_is_pinned`** — the studio kit's groove over
  every drum and every plate articulation (kick, snare, two toms, the hat closed, open, pedalled
  and by the foot, both crashes, the ride's bow, bell and edge) through a `Unit` at `model` 1, 2
  and 3: the microphones, the room and every piece as a player hears them.

**What the audit found on the way**: the recorded tables — models 1 and 2, what every new
Tympanum plays — had **no golden either**. The brief's "models 5 and 6's goldens stay to the bit"
named something that did not exist; Pulsus I's kits have three (`inst_pulsus.rs`), Tympanum's
measured kit none. They have one now, asserted apart from model 3's, and the plates being wired
into model 3 are not allowed to reach it.

**The size of the change at the pinning is zero**: the struck voice is the one beta.19 and
beta.20 shipped (`git diff 4ab2c5dec -- crates/cantus-dsp/src/pulsus*.rs` is empty), commit
`4f6a5700f`. The dumps (`CANTUS_GOLDEN_DUMP`) are kept in
`F:\projects\cantus-work\tympanum-r45\golden-24\`, and `tools/tympanum-phys/golden_delta.py`
states every later move against them.

**`DSP_VERSION` 25 is model 7's version in round 45** (ADR 0173 §4): the plates move model 3 on
purpose later in the same round, each move stated in the golden's own comment with its size; the
version's row in `cantus-dsp/src/lib.rs` describes what the round ships.

## 2. The ride in the kit (ADR 0174)

### What was built

The plate of round 43 — the set anchored on the ride's 94 lines, the exact resonator, the band
field with the stick's click, the wander the owner approved — was assembled by hand inside an
ignored test and reached nothing. It is now a voice, `struck::plate::voice::Plate`, built with the
same draws and weights, and the kit plays it under model 7 in the ride's place:

- **two lanes**: the close microphone's weights are the main, the overhead's the side (brought to
  the main's energy), handed on as `main ± side`. The ride's table joins `stands_in`, so every
  mono microphone takes the main — the design's blocking bug (§0.4: a struck plate silent in its
  own close microphone) is held by T‑51 through a `Unit`, on the Ride microphone and the mono room;
- **a stroke is a force, a contact and a place**: the force at each velocity puts the plate's first
  80 ms on the recorded ride's level law (`ride_force_dump` printed it, one pass being exact for a
  linear plate; the test holds all seventeen velocities within 1.5 dB and rising); the contact is
  Hertz's, its length going as the speed to the −1/5 over the ride tip's ×19.7 ladder, given only
  as the **ratio** to the contact the weights were measured with (exactly 1 at velocity 80, `M19`);
  the place is a zone, another drive of the same modes (below);
- **the zones** (`tools/tympanum-phys/plate_zones.py`): the bell and the edge less the bow over
  20–100 ms on DRSKit's own takes, matched by drive. The drive match failed for the edge at first,
  and why is the edge itself: the match is a 200–800 Hz level and the edge couples ~9 dB less
  there, so its takes came out 18 dB softer than the bow's and the table read −23 dB at 250 Hz.
  Matched over 1–12.7 kHz instead, the edge reads −13/−12/−6/−9 dB at 250/315/400/500 Hz and about
  0 above 1 kHz — **the design's acceptance test for the zones (§3.1, "`Ride_rest` couples 9 dB
  less to 200–800 Hz"), come out of the measurement unasked**;
- **a hand on the rim** (a grab, a stop): the longest mode dies in 50 ms until the next stroke;
  **rest** at −100 dB on the plate's own 256-sample grid; a kit's reset renews the wander and the
  field's noise, so a render from bar N is the render from the top's bars;
- **the edge has a zone of its own** (−1, key 59; it was the bow). The recorded ride picks its
  states by openness from below, so −1 is its bow exactly as 0 was: models 1 and 2 play key 59 to
  the same bits (the unit's golden).
- A plate neither hears the drums nor is heard by them yet (unmeasured, left out rather than
  guessed; the kick's bus is the same bits with the ride beside it).

### The judges, before any sound went out

`pair.py --plate --match --above 160` (third octaves per stretch to 8 s and to 16 kHz, the level
taken out, the stand and the floor under 160 Hz left out), each render against DRSKit's take of the
same articulation and strength, both microphones summed, the fade divided out:

| | soft | mid | hard |
|---|---|---|---|
| bow — tables (model 1) | 9.47 | 8.04 | 8.20 dB a cell |
| bow — **struck (model 7)** | **6.06** | **5.60** | **5.40** |
| bell — tables | 5.41 | 7.47 | 6.87 |
| bell — struck | 9.94 | 9.06 | 8.03 |
| edge — tables | 9.84 | 9.07 | 9.02 |
| edge — **struck** | **7.42** | **7.83** | **8.08** |

The bow and the edge are nearer the recording than the tables at every stroke; **the bell is
not**, and its cells say why, in both halves something a drive cannot do: its first 20 ms are
5–22 dB short (the bell's own attack, which the study measured +13–18 dB over the bow's at
198–300 Hz and 1.6–5 kHz), and above 3 kHz it rings far too long (+9 to +24 dB after 400 ms: the
bell's modes die faster than the bow's, and a zone that only re-weights the same modes cannot
shorten them). That is the next piece of work, and it is named, not tuned around.

The time-domain gates (`gates.py`, G2–G6; tolerances measured from adjacent recorded strokes):
**G3 (modulation depth), G3c (its concentration) and G5 (the sustain's statistics) pass on all
nine pairs**, G6 (the slow wobble) on five of six. Outside: G2, the late spectrum's lumpiness, the
render 1–3 dB smoother than the recording on six of nine (the edge and the bell; the bow's hard
and mid strokes within it); G4, the attack's centroid, the bow's soft and mid strokes 35–43 % dark
(the contact's colour ratio does not reach a soft stroke's own brightness) and the bell's crest
3.6–6.2 dB short (its missing attack again). Full table:
`F:\projects\cantus-work\tympanum-r45\gates-ride-1.txt`.

### The golden, moved on purpose

The unit's groove at model 3 against the pinned one (`golden_delta.py`): **max |Δ| 0.63, RMS of Δ
−23.8 dBFS, the groove's RMS 0.1195 → 0.1274 (+0.55 dB)**. Models 1 and 2: the same bits. The five
drums' own goldens (alone, baked, together): the same bits — a plate built beside them changes
nothing of theirs.

### A measurement that was its own artefact (`M3`)

`a_zone_is_another_drive_of_the_same_plate` first read the edge 4.65 dB from its table where the
strike point's redraw alone reads 2.5 — and the cause was the test's band estimator, a plain DFT
with no window: its −13 dB sidelobes fill a third octave cut 12 dB from its neighbours' leak, and
its pin had used sinusoids on exact bins, which cannot leak. Windowed (Blackman–Harris) and pinned
on an off-bin pair and on a line beside an empty band, the edge reads 3.45 dB against a null of
3.09, the bell 3.63 against 3.09: each zone's table arrives in the render within the scatter the
strike point's own redraw makes.

### Listening (for the owner)

`F:\projects\cantus-work\listen\r45-tympanum\ride\index.html` — nine rows (the bow, the bell and
the edge, soft, mid and hard), each with the recording, the tables and the struck plate at one
loudness and the judge's number under each model, then a blind ABX of the nine (the recording
against the plate; the answers behind a button and in `respuestas.txt`). Rendered in headless
Chrome before it was sent, script run (`M27`).

### Tests

- cantus-dsp `pulsus::struck`: **116 green** — the golden (pieces alone, baked, together), the plate
  voice (nine: silence, the same bits however cut, the side's level and decorrelation, harder is
  louder and brighter, the contact's reference and span, the hand, the zones against their null,
  the rest and the renewal, the band estimator pinned off-bin and beside an empty band), the ride
  in the kit (seven: only model 7 and models 5/6 unchanged, broad in a pair and whole in mono, the
  same bits however cut, the level law at seventeen velocities, the zones, the drums' bits beside
  a plate, the grab), and every earlier struck test unchanged.
- cantus-engine `inst::tympanum`: **23 green** — the unit's golden (models 1 and 2 the same bits,
  model 3 re-blessed with its size), T‑51 (the Ride microphone and the mono room hear the struck
  ride, the overheads hear it broad), `the_struck_pieces_reach_a_unit_through_the_model_key_and_only_the_drums`
  extended to the ride's three keys with the crash still the control.
- cantus-core `tympanum`: **13 green**. cantus-ui `tympanum_e2e`: the new
  `model_3_plays_the_struck_ride_on_its_bow_bell_and_edge` through `CantusApp::assemble` and the
  real engine, beside the two earlier model 3 / model 2 tests — **3 green**.
- Clippy `-D warnings --all-targets` clean on cantus-dsp, cantus-core and cantus-engine. No
  workspace suite and no WSL run (the integrator's, RELEASING L11); no `#[cfg(windows)]` code was
  written.

### The cost, side by side (a loaded machine — the integrator re-measures quiet)

`full_kit_cost` (best of five, one thread, cantus-dsp's optimised test profile; a busy kit over
30 s — sixteenth hats, kick, snare, toms, a crash every two bars, the ride every fourth sixteenth
and its bell), every generation in one run, **with all three build slots busy** (another builder's
workspace check, a UI clippy and its tests, a screenshot run):

| | full kit | kick | snare | tom | hat | crash | ride |
|---|---|---|---|---|---|---|---|
| generation 5 (the tables) | 9.7 % of a core | 1.29 | 1.33 | 1.17 | 2.01 | 2.59 | 3.38 % |
| generation 6 | 14.1 % | 1.43 | 1.43 | 1.15 | 2.10 | 3.04 | 3.26 % |
| **generation 7** | **179.9 %** | 42.07 | 66.34 | 24.36 | 3.10 | 3.99 | **19.25 %** |

Round 43 measured generation 5 at 7.0 % and generation 7 at 106.8 % on a quiet machine; this run
reads generation 5 1.4× that and generation 7 1.7×, so the absolute numbers here are the load's.
**What the run does say, within one run**: the struck ride costs about **5.7×** the recorded ride
(19.25 against 3.38 %), where a struck drum costs 18–50× its table — the exact one-step resonator
doing what the design chose it for. Its ~1 400 modes are culled as they die (the top ones first),
and the plate stops entirely at −100 dB.

### The bell, a second pass: one attempt withdrawn, and what the bell really is

**Withdrawn — a click of its own per zone.** The bell's first 20 ms stand further over its own
20–100 ms than the bow's do, by +8.6/+7.5/+4.4 dB at 250/315/400 Hz, +7.0 at 1.6 kHz, +11.1 at
3.2 kHz, +18.3 at 5 kHz (the zones' takes, drive-matched). Given to the field as extra click
energy, derived from the share's own definition and not fitted, it left the bow's bits alone, as
it had to. It also changed **nothing** of what it was meant to: the bell's attack excess read
7.20 dB from the table with it and 7.20 without. Those numbers were read with a Hann window over
0–20 ms, which attenuates the first millisecond almost to nothing (`M3`), and the field's click
lives in that millisecond. So the excess the recording holds is content that **lasts several
milliseconds**, not a click. Adding a 1 ms impulse would have put energy where nothing was
measured. Reverted the same day; nothing of it shipped.

**What the bell is, measured.** The bell's own identified lines (`partials-Ride_shank_bell.json`,
67 of 82 with a believed T60, the same rules `emit_plate.py` applies to the bow) against the
bow's:

| half octave | 250 | 315 | 410 | 650 | 860 | 1.2k | 1.7k | 2.4k | 2.9k Hz |
|---|---|---|---|---|---|---|---|---|---|
| bow (`Ride_tip`) | 5.0 | 5.6 | 11.2 | 13.2 | 15.6 | 13.0 | 14.2 | 10.5 | 10.2 s |
| **bell** (`Ride_shank_bell`) | 22.6 | 24.0 | 25.6 | 19.2 | 10.8 | 6.8 | 11.3 | 7.7 | 7.2 s |
| edge (`Ride_rest`) | — | 4.0 | 16.0 | 18.4 | 14.2 | 12.7 | 13.7 | 10.7 | 11.1 s |

The edge's lines decay like the bow's, as one plate struck elsewhere should. **The bell's do not.**
Below 650 Hz they ring two to four times longer, and above 850 Hz they die 30–55 % sooner. One
set of modes with other drives cannot do that. The bell is **other modes**: a dome with its own
lines and losses, weakly coupled to the bow. That is the design's own reading ("99 % modal",
lines of its own) and also why its attack excess lasts milliseconds — fast high modes of a stiff
dome — rather than being one impulse.

**The next model, for the next session:** a bell family in the same bank, its lines from the
bell's identification with the bell's own decays and microphone weights (`emit_plate.py` taught
the bell's file), driven by bell strokes and barely by the bow's. Appended after the bow's
modes with zero drive from a bow stroke, it leaves every bow and edge stroke's bits untouched (a
mode at rest adds `w·0`). Its level against the bow's is calibrated on the 20–100 ms table
already measured. Its first test is the one this pass lacked: its attack excess read through the
**same** Hann 0–20 ms window as the recording.

## 3. What was not reached, and why

The brief's order was the ride's bow first, then the bell and the edge, the hi-hat, the crashes.
The ride is in with its three zones; **the hi-hat and the crashes are not**, nor the plates' bake.
The round lost most of a day to the machine — commit memory exhausted by another builder's
runaway process, rustc dying of it three times mid-build (0xC0000409), two session cuts — and the
ride's bell is not yet better than the tables it replaces, which comes before adding pieces.
What each needs is in `docs/BACKLOG-excellence.md` (round 45's entry under §4c.3's neighbourhood):
the bell's own attack and decays; the hat's clutch ring with the pedal continuous; the crashes'
transfer and ceiling, whose data has another shape; a plate's bake with two lanes and its zones;
the plates in the air exchange.

## 4. What is verified only in emulation

Everything here is measured against DRSKit's recordings through our own judges; nothing was heard
by anyone. The microphone paths are the model's own (`tympanum_model_paths`), not a room's. The
cost below was measured on a machine with other builders running.

## Left (the owner's)

- His ear on `F:\projects\cantus-work\listen\r45-tympanum\ride\index.html`: which rows he can tell
  from the recording (the ABX), and whether the struck bow and edge are better than the tables to
  him as they are to the judge — and whether the bell, which the judge says is worse, should play
  struck or recorded under model 7 until it is fixed.
- `docs/beta-checklist.md`, *Ronda 45 — el ride golpeado*: the page, a groove with the ride under
  model 7, the ride in its own microphone soloed.
