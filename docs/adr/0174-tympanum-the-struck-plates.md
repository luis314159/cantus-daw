# ADR 0174 — Tympanum's struck plates: the ride in the kit

**Status:** Accepted (round 45, the `tympanum` builder; amended 2026-12-06: the cymbals play their recordings again under model 7) · **Date:** 2026-12-05 · **Builds on:**
ADR 0168 (model 7, the struck drum), ADR 0173 (model 7's golden), the design
`research/cymbals-model7/design/DESIGN.md` · **`DSP_VERSION`:** 25 (ADR 0173's; model 7 only) ·
**Schema:** unchanged (the edge's zone is a value the kit already carries)

## Context

Round 43 built the plate — a generated mode set anchored on the ride's 94 identified lines, the
exact impulse-invariant resonator, the band field with the stick's click, the slow wander of every
mode's amplitude — and the owner approved its movement on 2026-12-01 (*"va bien el ride ya suena
mas real"*). It was assembled by hand inside an ignored test (`the_rides_first_sound`) and reached
nothing: no kit referenced it, `model` 3 played the recorded ride, and the design's blocking
finding (§0.4: a struck plate would be **silent in its own close microphone**, because the paths
give a mono microphone a recorded plate's side alone) had been answered in round 43 only for
drums, whose two lanes are one signal.

## Decision

1. **One voice, `struck::plate::voice::Plate`**, the set, the bank and the field put together the
   way `the_rides_first_sound` put them — the same draws, the same weights (a measured line keeps
   its measured level in each lane, a mode no line reached takes the local median plus the
   measured scatter, capped by the weakest line of its half octave, `M17`), the same click — so
   what the owner approved is what the kit plays at the bow. Allocated with the kit; a strike, a
   choke and a render allocate nothing.
2. **Two lanes**: the close microphone's weights are the main and the overhead's the side,
   brought to the main's energy (each mode rings `(w g)² / 2σ`). The kit hands them on as the
   measured bank does — `left = main + side`, `right = main − side` — and the ride's table joins
   `stands_in`, so `one_source` gives every mono microphone the **main** (the close microphone and
   the mono room hear the plate: T‑51) while a pair hears it broad.
3. **A stroke is a force, a contact and a place:**
   - the **force** at each velocity is read from the plate's own level law, calibrated so the
     struck ride's first 80 ms follow the recorded ride's (model 6's, the same measure) — the
     drums' rule (ADR 0168), held by a test at all seventeen law velocities;
   - the **contact** is a Hertz contact: its length goes as the stick's speed to the −1/5 over
     a ride tip's ×19.7 speed ladder (DESIGN §1.6–1.7, gap-speed), and since the measured weights
     already carry the contact of a middle stroke (`M19`), a stroke is given only the **ratio** of
     its own contact's spectrum to that one — exactly 1 at velocity 80. A harder stroke is
     therefore brighter as well as louder, as the study measured (+4 to +6 dB at 16 kHz across
     the ladder), where round 43's linear plate was one colour at every velocity;
   - **where it lands** is a zone of one plate (DESIGN §3.1): the bow (where the lines were
     measured), the bell, the edge. A zone is another **drive** of the same modes: the bow's
     times the recordings' own third-octave difference between that zone and the bow over
     20–100 ms (after the click, before the decays rule; `tools/tympanum-phys/plate_zones.py`,
     takes matched by drive, the level matched over 1–12.7 kHz because the drive match is a
     200–800 Hz level and that is the very band the edge couples ~9 dB less to), times a fresh
     draw per mode of the strike point's own 8.4 dB scatter, power kept. The draw is a stand-in
     for the zone shapes (`M22`) and named as one.
4. **The edge has a zone of its own**: `Measured::zone` is −1 for the ride's edge (key 59), which
   until now was the bow. The recorded ride has no edge state and picks its states by openness
   from below, so −1 is the bow there exactly as 0 was — the unit's golden plays key 59 at models
   1 and 2 and holds them to the bit.
5. **A hand on the rim** (a note-off that grabs, a stop): every mode's decay is scaled so the
   longest dies in Pulsus's own `CHOKE_T60` (50 ms; DESIGN §3.2's hand resistance at the rim),
   until the next stroke lifts the hand. **A plate comes to rest** once nothing it holds is within
   100 dB of the loudest it has been, decided every 256 samples of its own count, so any chunking
   renders the same bits; a kit's reset (a seek, a render's start) gives a plate **as new** — its
   wander and its field's noise back at their first draws — so a song renders the same bits from
   wherever it starts.
6. **A plate neither hears the drums nor is heard by them** yet: the exchange is a pressure on a
   head, and what a ride's air does to a snare's wires is unmeasured. Left out rather than
   guessed, and held: the kick's bus is the same bits with the ride struck beside it.
7. **Not yet built, and said so:** the hi-hat (closed, open, foot; the pedal's position as a
   continuous control — the design's clutch ring), the crashes (their running transfer and arrest
   ceiling, §4) and the china; the ride's own low-knee transfer at 500 Hz (§3.3); a click of its
   own per zone (the bell's 0–20 ms lift); the bake of a plate (its takes must hold two lanes).
   Until then those pieces play model 6 under `model` 3, and a plate is not offered for baking.

## Consequences

- `model` 3's ride is the struck plate; its sound moved on purpose, and the unit's golden says by
  how much (`docs/round45/tympanum.md`). Models 1 and 2 did not move by a bit, nor did any drum.
- A kit at model 7 carries one more voice (about 1 400 modes and their field) whether or not its
  ride is struck; its cost while ringing is measured side by side in `docs/round45/tympanum.md`.
- The zone drives and the level law are **inputs** taken from the recordings (`M14`): what the
  render can still be judged on is the decay, the splits, the attack, the lumpiness, the
  modulation — the gates G1–G6 — and the owner's ear (G7).

## What the tests hold

- `pulsus::struck::plate::voice::tests` — silence until struck; the same bits however the block
  is cut; the side as loud as the main and not the same signal; harder is louder and brighter;
  the contact is the reference one at the reference velocity and spans Hertz's ×19.7^(1/5); a
  hand stops it and the next stroke lifts the hand; a zone's measured drive arrives in the
  render; a plate comes to rest and a reset makes it new.
- `pulsus::struck::kit::tests` — only model 7 plays the struck ride and models 5 and 6 are what
  they were; broad in a pair and whole in a mono microphone; the same bits however cut; the
  recorded ride's level law within 1.5 dB at all seventeen velocities; the bell and the edge are
  the ride struck elsewhere; a plate beside the drums leaves their bits alone; a grabbed ride
  falls silent.
- `inst::tympanum::tests` (cantus-engine) — `the_struck_pieces_reach_a_unit_through_the_model_key_and_only_the_drums`
  extended to the ride's three keys; `the_struck_ride_is_heard_in_its_mono_microphones_and_broad_in_the_pair`
  (T‑51); `each_model_s_groove_through_a_unit_is_pinned` (ADR 0173) re-blessed for model 3 only.
- `tympanum_e2e::model_3_plays_the_struck_ride_on_its_bow_bell_and_edge` (cantus-ui, through
  `CantusApp::assemble` and the real engine).

## Amendment, round 45 (the second session): the bell's own family

**Context.** The first pass's bell — the bow's modes driven by the bell zone's 20–100 ms table — was
the one ride zone the judge put behind the tables (9.94/9.06/8.03 dB a cell against 5.41/7.47/6.87),
and its cells said why: its first 100 ms 5–22 dB short and its top ringing too long. Read per line,
40 of the bell's 67 lines with a believed decay are the bow's lines to within 1.3 Hz and ring
1.6–4.9× the bow's reading under 410 Hz and 0.46–0.8× over 850 Hz: one frequency, two decays,
which no drive of one set of modes can give.

**Decision.**

1. **A family of modes of its own in the same bank** (`voice::Family`, `plate::RIDE_BELL`): the same
   plate (geometry, families, splits, wander and salt), the bell's own 82 lines anchored on it with
   their own decays and lane weights (`emit_plate.py --name BELL`), and over the lines the bow's law
   times the bell's measured band-decay ratio (0.844). A stand-in for whatever makes one line decay
   two ways (a merged split pair excited in another proportion, or the nonlinearity), named as one.
2. **Appended after the bow's modes, driven by nothing but a bell stroke**, so every bow and edge
   stroke — and, with the family off, the first pass's bell — renders the bits it rendered before
   (held by a test against a plate built without it).
3. **The bell's attack is a glow a band** in the plate's field: a burst of band noise whose energy
   at the strike is a measured share of the band's modal energy and which dies on its own time
   constant (`bell_glow.py`: fitted over the recording's Hann 0–20, 20–100 and 100–400 ms, τ capped
   at 150 ms), on its own noise stream. Only a bell-family stroke sets it off.
4. **Its level is the drums' rule**: the first 80 ms on the recorded ride's bell (model 6) at the
   seventeen law velocities (`bell_force_dump`), glow included.
5. **Off by default** (`Pulsus::set_bell_family`): the owner hears both before the bell's default
   changes; until then nothing that renders by default moves.

**Consequences.** A bell-family stroke steps the bow's modes too while the family rings (they are
zero, and the cull takes only from the end), so a ringing bell costs up to twice a bow stroke's
modes until the family's longest line dies. The glow's level is an input (`M14`); what is judged is
the rest of the attack, the later cells and the gates, in `docs/round45/tympanum.md`.

**What the tests hold.** `voice::tests::the_bell_family_leaves_the_bow_the_edge_and_the_first_pass_bell_their_bits`,
`with_the_family_on_a_bell_stroke_plays_it_the_same_however_cut`,
`the_bell_family_stands_over_its_own_sustain_as_the_bell_does` (the bell's rise through the
recording's own window, against its six takes).

## Amendment, round 45 (2026-12-06): under model 7 the cymbals play their recordings again

**Context.** The owner took the ride's blind test (`F:\projects\cantus-work\listen\r45-tympanum\ride\index.html`:
the bow, the bell and the edge at three strengths, the recording against the struck plate) and
**told the recording from the plate every time** — also where our judges (`pair.py --plate`,
`gates.py`) put the struck bow and edge 2–3 dB a cell closer to the recording than the tables. It
is round 43's lesson again (MODELLING.md): spectral judges in green, an ear that hears a model. The
method of rounds 43–45 (modes identified from recordings, decays and weights fitted per band, the
nonlinearity stood in by a slow drift) cannot be tuned into a cymbal that passes his ear.

**Decision.**

1. **Under model 7 (`model` 3) no cymbal is stood in by a plate.** The ride's bow, bell and edge
   (keys 51, 53, 59) play the recorded tables, as under model 6 — **model 2's ride to the bit**, in
   every microphone; the struck drums (kick, snare, toms) stay struck. In the code:
   `struck::kit::PLATES_STAND_IN = false`; a `Bank` built with the kit has its plates off, does not
   take a plate table's hit (the measured bank does), and `Bank::stands_in` — which
   `tympanum_model::one_source` now asks through `Pulsus::struck_stands_in` — names only the drums,
   so a mono microphone hears the recorded ride's side as it always did.
2. **The plate and the bell's family stay in the code, unused by default.** Research reaches them
   through `Pulsus::set_struck_plates` (`Bank::set_plates`), compiled only under `cfg(test)` and
   `cantus-dsp`'s `tune` feature — **never a user setting**, never stored in a song. The plate's own
   tests (`plate::voice::tests`, the bank's) and the kit's ride tests turn it on to keep testing it.
3. **The new plan** is `research/cymbals-model7/next-plan.md`: a perceptual judge calibrated on his
   blind answers first; analysis by synthesis (a differentiable plate fitted to the recordings);
   the von Kármán plate simulated offline and baked; better references; and the gate — a plate
   ships only when he, blind, cannot tell it from the recording above chance.

**Consequences.** Model 3's unit golden moves back: against the struck-ride pin, max |Δ| 0.63,
RMS of Δ −23.8 dBFS, the groove's RMS 0.1274 → 0.1195 (−0.55 dB) — the exact reverse of this ADR's
first move — and its hash is again the one pinned before the ride was struck
(`0x9974_d521_dad3_1d6f`). Models 1 and 2 and the five drums' own goldens did not move by a bit.
`DSP_VERSION` stays 25 (it covers round 45). **A bank no longer builds a plate it does not play**:
with the plates off, `Bank::new` leaves them unbuilt, and only the research switch builds them
(in its setter, off the audio thread) and lets them go again. Counted by the allocator
(`tests/pulsus_struck_memory.rs`), model 7's struck bank at 48 kHz held 3 120 KB with the ride's
plate built and holds 2 814 KB as shipped: the plate was 306 KB (9.8 %) of every model-7 Tympanum.

**What the tests hold.** `pulsus::struck::kit::tests::as_shipped_model_7_plays_the_recorded_ride_to_the_bit`
(bow, bell and edge at four velocities, model 7 against model 6, to the bit);
`a_shipped_model_7_bank_holds_no_plate` (none after playing the ride's three zones, a reset and a
copy; the switch builds it and lets it go); `cantus-dsp/tests/pulsus_struck_memory.rs` (the bytes,
and with `tune` the plate's own 306 KB);
`stands_in_names_exactly_the_tables_the_bank_has_a_piece_for` (plates off: only the drums;
plates on: the ride too). `inst::tympanum::tests::the_struck_pieces_reach_a_unit_through_the_model_key_and_only_the_drums`
(the kick and the snare differ between models 2 and 3; the crash and the ride's three keys are
the same bits); `the_ride_under_model_3_is_the_recorded_ride_in_every_microphone` (T‑51 turned
round: the ride's microphone, the mono room and the overheads, each zone, model 3 = model 2 to the
bit); `each_model_s_groove_through_a_unit_is_pinned` (model 3 re-blessed back, models 1 and 2
unmoved). `tympanum_e2e::model_3_plays_the_recorded_ride_on_its_bow_bell_and_edge_and_the_struck_drums`
(cantus-ui, through `CantusApp::assemble`: keys 51, 53, 59 at model 3 are model 2's render to the
bit, the kick and the snare are not).
