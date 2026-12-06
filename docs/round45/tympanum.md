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

### The bell's own family (the second session)

**A correction first (`M26`), with the number that made it.** The first pass above read the bell's
decays per half octave and concluded "the bell is **other modes**: a dome with its own lines".
Read per line (`M13`), that is not what the data say. Of the bell's 67 lines with a believed T60,
**40 are the bow's lines to within 1.3 Hz**, most to 0.3 (763.26 against 763.26, 2 306.29 against
2 306.29) — the same frequencies, so the same plate's modes, not a dome's. What differs is the
decay the same line shows after each stroke: 1.6–4.9× the bow's under 410 Hz (251.26 Hz: 22.6 s
against 5.0), 0.46–0.8× over 850 Hz. One frequency with two decays is still something no
re-weighting of one set of modes can do, so the design stands; its reading changes. What it
physically is — the other member of a split pair the identification merged (the ride's pairs split
0.86 Hz, under its 0.35 % clustering at every frequency here), excited in another proportion from
another place, or the plate's nonlinearity — these data do not settle. The family is a stand-in for
it (`M22`) and its doc says so.

**What was built** (`struck::plate::RIDE_BELL`, `voice::Family`):

- **the family**: the same plate (geometry, families, splits, wander, salt — every mode no line
  reached sits where the bow's does) with the **bell's** 82 identified lines anchored on it, their
  own T60s (67 believed, the bow's rules) and their own lane weights (`plate_levels.py` on the bell's
  takes 04 and 09, `emit_plate.py --name BELL`, `pulsus_struck_plate_bell_data.rs`), and over the
  lines the bow's law shortened by what the bell's bands measure against the bow's on every take
  (`bell_shape.py --decay`: 0.82, 0.76, 0.80, 0.92, 0.85, 0.85, 0.91 at 3.2–12.7 kHz, 0.844 taken);
- **appended after the bow's modes in the same bank**, with zero drive from a bow or an edge stroke:
  a mode at rest adds `w·0`, and the bank's cull lets the trailing silent modes go at its first look,
  so `the_bell_family_leaves_the_bow_the_edge_and_the_first_pass_bell_their_bits` holds a plate with
  the family against one built without it **to the bit** — bow, edge and the first-pass bell, the
  family off; bow and edge, the family on;
- **the bell's attack, a glow a band** (`bell_glow.py`, `pulsus_struck_plate_bell_glow_data.rs`):
  the family alone left the judge's first 100 ms 10–25 dB short in almost every band, and the
  bell's takes say why — its Hann 0–20 ms stands over its own 20–100 ms by +10.6 dB at 250 Hz,
  +8.4 at 1.26 kHz, +13.2 at 5 kHz (six takes, sd 0.3–1.5 dB; 3.3 at 5 kHz), and by 100–400 ms its
  250 Hz band has fallen 29 dB. Content lasting milliseconds to tens of them, gone before the lines
  rule — not a click, which that window cannot see (the withdrawn attempt above). Fitted per third
  octave as a burst of band noise, `A² e^(−2t/τ)` through the same three windows, `τ` capped at
  150 ms (past it an excess is sustain, which a burst must not stand in for, `M35`), its level a
  **share of the band's modal energy at the strike** so it holds at every velocity, as the stick's
  click does. On its own noise, so a plate that never glows draws exactly what it drew;
- **its level**: the drums' rule — the bell family's first 80 ms on the recorded ride's bell
  (model 6) at all seventeen law velocities (`bell_force_dump`). The 20–100 ms zone table cannot
  set it: it was level-matched over 1–12.7 kHz, which takes the very offset out;
- **off by default** (`Pulsus::set_bell_family`, `Plate::set_bell_family`): until the owner has
  heard both, a bell stroke plays the first pass's bell, and nothing the kit or the unit's golden
  renders moves by a bit.

**Its first test reads the attack through the recording's own window**
(`the_bell_family_stands_over_its_own_sustain_as_the_bell_does`): the bell's rise, Hann 0–20 against
20–100 ms, per third octave against the six takes' mean. The bell's own rise and not the bell less
the bow: the bow's rise scatters up to 4.4 dB a band take to take, the bell's 0.3–1.5.

| median distance from the bell's own rise | vel 40 | 80 | 120 |
|---|---|---|---|
| first pass (the bow's modes driven as the bell) | 7.0 | 7.0 | 7.0 dB a band |
| **the family and its glow** | **3.5** | **3.5** | **3.5** |

The glow is fitted on these stretches, so this holds the arithmetic and the window and not a
prediction; what it did not see is the judge's later cells and the gates.

**The judge** (`pair.py --plate --match --above 160`, the same takes and page as the bow's and the
edge's; renders in `F:\projects\cantus-work\tympanum-r45\bell\r2`):

| bell | soft (take 03) | mid (take 08) | hard (take 10) |
|---|---|---|---|
| tables (model 1) | 5.41 | 7.47 | 6.87 dB a cell |
| struck, first pass | 9.94 | 9.06 | 8.03 |
| the family alone (no glow) | 7.10 | 6.50 | 6.51 |
| **the family and its glow** | **4.44** | **3.69** | **4.03** |

**The bell now beats the tables at every stroke, and is the nearest of the ride's three zones to
its recording.** The selection behind it (`M7`): the glow was fitted on takes 05–08, so the mid row
(take 08) is in-sample; the soft and hard rows (03, 10) are not, and read 4.44 and 4.03. The first
pass reproduces its own numbers to the hundredth with the family appended and off, which is the
bit-identity seen from the judge's side.

What is left in its cells: 250 Hz rings +16 dB long at 100–400 ms (the glow's fit there pegged
nothing, the lines' 22.6 s decay carries it) and the 2.5 kHz band sits 7–15 dB short after 400 ms;
3.2 kHz runs +5 to +13 dB long after a second — **as the bow's does** (+7 to +16 at 3.2–6.3 kHz after
a second, the bow's own render): a top that rings too long on the plate's own law, shared by every
zone and therefore the plate's to fix, not the bell's.

**The gates** (`gates.py`, `F:\projects\cantus-work\tympanum-r45\gates-ride-2.txt`), first pass →
family, soft/mid/hard:

| | G2 lumpiness | G3 / G3c | G4 centroid | G4 crest | G5 | G6 | G8 strong partials found |
|---|---|---|---|---|---|---|---|
| first pass | −3.0/−2.0/−0.9 ! | pass | +12/+38/+55 % ! | −6.2/−5.1/−3.6 ! | pass | one out | 2, 0, 1 of 6 ! |
| **family** | −3.7/−2.5/−1.5 ! | pass | +18/+38/+46 % ! | −3.2/−2.5/−1.8 (! twice) | pass | **pass** | **5, 5, 5 of 6** |

G6 and G8 come in, the crest halves its gap, the centroid's barely moves (the render's first 5 ms is
still bright: the stick's click, the bow's, is the bell's too), and **G2 is a little worse**: the
render's late spectrum is 1.5–3.7 dB smoother than the recording's, as the bow's and the edge's are
by 1–2 — the plate's field, a named residual, not the bell's.

**Listening.** `F:\projects\cantus-work\listen\r45-tympanum\ride\index.html` is rebuilt with the new
bell (`listen_ride.py --bell-family`, seed 45, so the bow's and the edge's blind answers are as they
were), and `F:\projects\cantus-work\listen\r45-tympanum\campana\escuchar.html` puts the old bell and
the new one beside the recording with a blind test **between the two versions** (`listen_abtest.py`,
eight trials a stroke, the key in `abx/clave`). Both rendered in headless Chrome with an error trap
before they were sent (`M27`).

**Tests, the second session**: cantus-dsp `pulsus` **188 green** (the three new bell tests and
every golden — the struck pieces alone, baked and together — to the bit), cantus-engine
`inst::tympanum` **23 green** (the unit's golden at models 1, 2 and 3 unmoved: the family is off by
default), clippy `-D warnings --all-targets` clean on cantus-dsp. The family is not reachable from
the app yet (no stored switch, by design until the owner answers), so there is no new
`CantusApp::assemble` test; the one that exists plays the default bell, which did not move.

## 3. What was not reached, and why

The brief's order was the ride's bow first, then the bell and the edge, the hi-hat, the crashes.
The ride is in with its three zones; **the hi-hat and the crashes are not**, nor the plates' bake.
The round lost most of a day to the machine — commit memory exhausted by another builder's
runaway process, rustc dying of it three times mid-build (0xC0000409), two session cuts — and the
ride's bell was not yet better than the tables it replaces, which came before adding pieces. The
second session made the bell better than the tables (its own family and glow, above, off by default
until the owner answers) and spent the rest of its context on it; the hat, the crashes, the china,
the plates' bake and the air exchange are still not reached.
What each needs is in `docs/BACKLOG-excellence.md` (round 45's entry under §4c.3's neighbourhood):
the bell's own attack and decays; the hat's clutch ring with the pedal continuous; the crashes'
transfer and ceiling, whose data has another shape; a plate's bake with two lanes and its zones;
the plates in the air exchange.

## 4. What is verified only in emulation

Everything here is measured against DRSKit's recordings through our own judges; nothing was heard
by anyone. The microphone paths are the model's own (`tympanum_model_paths`), not a room's. The
cost below was measured on a machine with other builders running.

## Left (the owner's)

- His ear on `F:\projects\cantus-work\listen\r45-tympanum\campana\escuchar.html`: the old bell
  against the new one, blind — **should the bell's own family become the default under model 7?**
  (`Pulsus::set_bell_family`; until he says so it is off, and nothing that renders by default moved.)
- His ear on `F:\projects\cantus-work\listen\r45-tympanum\ride\index.html`: which rows he can tell
  from the recording (the ABX), and whether the struck bow and edge are better than the tables to
  him as they are to the judge — and whether the bell, which the judge says is worse, should play
  struck or recorded under model 7 until it is fixed.
- `docs/beta-checklist.md`, *Ronda 45 — el ride golpeado*: the page, a groove with the ride under
  model 7, the ride in its own microphone soloed.

## 5. Closing: the owner's blind test, and the cymbals back to their recordings (2026-12-06)

On 2026-12-06 the owner took the ride's blind test and **told the recording from the struck plate
on every page** — the bow, the bell and the edge, soft, mid and hard — also where the judges put the
struck bow and edge closer to the recording than the tables. The integrator's decision
(`research/cymbals-model7/next-plan.md`): cymbal tuning stops, and **under model 7 the cymbals play
their recorded tables again while the drums stay struck**, until a plate passes his blind test.

What changed (ADR 0174, third amendment):
- `struck::kit::PLATES_STAND_IN = false`: a kit's bank has its plates off, does not take the ride's
  hits, and `Bank::stands_in` (asked by `one_source` through `Pulsus::struck_stands_in`) names only
  the drums. Model 3's ride — keys 51, 53 and 59 — is model 2's to the bit, in every microphone.
- The plate and the bell's family stay in the code, unused by default; research reaches them
  through `Pulsus::set_struck_plates`, compiled only under `cfg(test)` and the `tune` feature (not a
  user setting). The plate's own tests and the kit's ride tests switch it on.
- **No plate is built unless switched on**: model 7's struck bank at 48 kHz went from 3 120 KB to
  2 814 KB (−306 KB, the ride's plate; counted by `tests/pulsus_struck_memory.rs`). The switch's
  setter builds it off the audio thread and lets it go when turned off.
- Model 3's unit golden moved back to `0x9974_d521_dad3_1d6f` (the pin from before the ride was
  struck): max |Δ| 0.63, RMS of Δ −23.8 dBFS, the groove's RMS 0.1274 → 0.1195 (−0.55 dB). Models 1
  and 2 and the five drums' goldens: the same bits.
- Tests: `as_shipped_model_7_plays_the_recorded_ride_to_the_bit` (new); the stands-in test with the
  plates off and on; the engine's model-key test and T‑51 turned round
  (`the_ride_under_model_3_is_the_recorded_ride_in_every_microphone`); the e2e renamed
  `model_3_plays_the_recorded_ride_on_its_bow_bell_and_edge_and_the_struck_drums`.

The "Left (the owner's)" items above about the ride and the bell are answered; the checklist's
*Ronda 45* entry says so. What comes next for the cymbals is the new plan, not more tuning.
