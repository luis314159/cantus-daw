# ADR 0157 — Arcus, the bowed string

**Status:** Accepted (round 42; the integrator, with the owner's mandate of 2026-11-22; the
name is the integrator's, the owner may rename it before beta.18) · **Date:** 2026-11-22 ·
**Builds on:** ADR 0023 (the instrument family), ADR 0038 (voices across the pool), ADR 0059
(a model version per instance), ADR 0150 (Fides: its bow, its waveguide, its cello body), ADR
0155 (the project's tuning) · **Schema:** 81

## Context

The owner, 2026-11-20 (BACKLOG §3e, *Strings and winds, modelled and recorded*): an
orchestral family as professional as Chorda and Tympanum, a modelled voice and a recorded
one, the bar SWAM (modelled), BBC SO / Spitfire (recorded) and Logic's Studio Strings (ease).
The research of 2026-11-22 (`research/instruments-next/strings-verified.md`) found: no SWAM
or Audio Modeling patent in the US, EP or WO; every patent the design touches expired; four
that might be in force (Fable Sounds' stepped CC1 layers and virtual key-switches, Yamaha's
legato joint built after the next note-on, Yamaha's recording fed into the loop, a winds-only
reed patent) — each avoided by the design below and listed for a lawyer before release
(`docs/beta-checklist.md`). Measured targets exist for the cello (Schelleng and Guettler
diagrams of its open D, Galluzzo & Woodhouse 2014; Guettler & Askenfelt 1997's attack limits;
vibrato 5.5–6 Hz at ±15–25 cents with the partials' amplitude movement from the body).
Fides's bow measured +3.1 to −1.2 cents of pitch offset from C2 to C6 and its tracker failed.

## Decision

- **Arcus** (`InstrumentKind::BowedString`, Latin for the bow) is its own instrument, on
  Fides's DSP (its bow, waveguide string and body code, reused by public functions; Fides
  stays the general resonator and its golden hashes do not move).
- **Round 42 ships the cello and the double bass**, solo, to the gate below; **the violin and
  the viola** are built in the same engine (string tables, bodies scaled from the cello and fit
  to the CNSM violin admittance, CC BY 4.0) and **offered only if they pass the same gate** —
  otherwise they stay out of the picker with the reason written in `docs/round42/arcus.md`.
- **Techniques:** arco sustain with legato (0 ms: the string keeps ringing, the finger moves)
  and portamento on request; détaché with re-bow and bow direction (alternating by itself, or
  the note's own, ADR 0158); pizzicato (Fides's pluck on the same string and body); tremolo;
  a delayed vibrato of its own whose partials' amplitude movement comes from the body.
  Harmonics, sordino, sul ponticello/tasto and col legno are the next pass.
- **Playing with a keyboard alone never falls silent:** velocity sets bow force and
  acceleration inside the Guettler region; CC1, CC11, aftertouch, breath or MPE pressure move
  the dynamic continuously (bow force and speed along Askenfelt's measured relation); CC2 or
  CC21 the vibrato; MPE slide the contact point.
- **Pitch:** a correction table measured offline per pitch × force × bow position, applied to
  the loop's length, deterministic; the bowed pitch ≤ 1 cent from its target over the grid,
  plucked 0.1 cent.

## The builder's design (round 42, the `arcus` builder)

Files: `cantus-core/src/inst/arcus.rs` (the table), `cantus-dsp/src/arcus*.rs` (the DSP),
`cantus-engine/src/inst/arcus.rs` (the unit), `cantus-ui/src/views/inst/arcus*.rs` and
`kit/skin/arcus.rs` (the editor and its face); the measurements in `docs/round42/arcus.md`.

- **A string in physical units** (`arcus_string.rs`): Fides's topology — two loops meeting at
  the bow, the loss lumped at the bridge, the neck loop solved for the exact period on
  `gravis::string`'s public tuning maths — in velocity waves (m/s), each string with its
  length, tension and so its impedance `Z₀ = T/(2Lf₀)` (`arcus_tables.rs`, the sources cited
  there and their status). No stiffness allpass: orchestral strings sit far under
  Schelleng's 0.1 cent per n².
- **The bow** is McIntyre–Schumacher–Woodhouse's junction solved exactly: with `R = F/(2Z)`
  and `u = v_b − v_h`, stick while `|u| ≤ R·μs`, else the hyperbolic curve's slip is a
  quadratic's larger root (closed form, no iteration; the Friedlander rule for its
  hysteresis). The **thermal option** (one contact temperature heated by the slip's power,
  `μ(θ) = μd + (μs − μd)/(1 + θ)`) is behind the same switch; measured, it keeps Helmholtz
  motion in a narrower band and settles fewer attacks, so the hyperbolic curve is the default.
- **The string's torsion at the contact** (added after measuring): the bow moves the string's
  surface, translation and twist in series, so a sticking bow is not a rigid end; the twist's
  short, heavily damped loops (speed ×5, impedance ×3, Q 5) carry away the ripple between bow
  and bridge. Without it the Helmholtz region spanned 0.3–0.85 of Schelleng's upper force and
  8 of 48 test attacks settled within 50 ms; with it 0.15–1.0 (Schelleng's "1 to 10") and a
  Guettler wedge of good attacks. Its Q is below the literature's tens: said so.
- **The gesture** (`arcus_voice*.rs`): the dynamic `d` sets speed (geometric pp → ff), β
  (closer to the bridge as it grows) and force (0.42 of Schelleng's upper limit, the middle of
  the measured region) together (Askenfelt 1989's direction); the velocity sets the attack in
  the model's own measured terms — the speed gained a period `α = a·P/v` from 0.18 to 1.45,
  the force at 0.65 of Schelleng's limit while it accelerates; a re-bow slows the bow through
  zero on the ringing string and starts the other way; a slur moves the loop's length over the
  finger's 3 ms with the bow going on; staccato stops the bow on the string, spiccato bounces
  it, tremolo reverses it at its rate; the direction alternates or is the note's (`note_art`).
- **Pizzicato** is Fides's pluck exciter on the same string (DC blocker in, as Fides's).
- **The pitch**: the bowed offset measured offline per key × dynamic × contact point
  (`arcus_pitch_data.rs`, `tools/arcus/pitch-table.sh`, two passes) corrects the loop while the
  bow is on, and a closed loop trims what is left: its **ear** (`arcus::ear`) is a heterodyne
  of the voice's own output at the target (a phasor that follows the vibrato and the glides),
  summed over triangle-weighted windows of whole periods (at least four and 20 ms), the phase
  of one window against the last the fundamental's offset — the quantity the gate measures.
  The trim moves by 0.6 of each window's offset, at most 2 cents a move, within ±15. (The first
  loop timed the main slips; on the lowest strings at pp far over the fingerboard the motion
  settles for a second with the slips' period steady and the fundamental's phase drifting, and
  four held-out points stayed 1.0–1.4 cents off.) The free and plucked string is exact (the
  loop's own design).
- **The body** is Fides's (`fides::body::Body`): the cello's, and for the double bass the
  cello's scaled by 1.72 with a radiation corner (two first-order high-passes at 120 Hz) that
  matches the Smolken bass's harmonic balance; vibrato is the loop's length moving, so the AM
  comes from the body.
- **Determinism, rest, the pool** as Fides's; voices on lanes summed in order (ADR 0038).

## Consequences

- One more instrument in the null corpus and the bench; its model version stored (ADR 0059).
- The recorded strings (ADR 0158) are its listening reference: the Karoryfer Bigcat cello and
  the Smolken double bass (both CC0) for the ABX.
- Sections, the stage and its microphones, the hybrid voice and the remaining techniques are
  round 43's (BACKLOG §3e).

## What the tests hold — the gate, before anyone listens

1. Schelleng: over β × force at 10 and 20 cm/s, Helmholtz motion holds between the bounds,
   the shape of Galluzzo 2014's cello D. 2. Attack: the pre-Helmholtz transient ≤ 50 ms (or
   90 ms for multiple flyback) at every default velocity. 3. Pitch as above. 4. Vibrato: the
   rate and depth by default; each harmonic's amplitude movement differs and vanishes with the
   body off. 5. The body passive and within Fritz 2007's thresholds at its signature modes.
6. CPU: one voice ≤ 0.5 % of a core at 48 kHz on a quiet bench; sixteen across the pool.
7. The house invariants: null at defaults, any block size the same bits, offline = real time,
   pool = serial, exact rest, an end-to-end test through `CantusApp::assemble`. 8. Then the
   owner's blind ABX against the recorded cello and bass, a solo note and a four-bar phrase
   with legato and a CC1 swell.

## Amendment (round 42, the owner's ask): model 2, matched to recordings

**Context.** The owner: "do what we did with Chorda — download high-quality recordings and do
a spectral analysis so our base sound gets better." **Decision.** `MODEL` 2.0 (stored with every
new Arcus; model 1 kept for anything made with it): `arcus_tables::Match` per instrument — a
correction of twelve peaking sections after the body (`arcus::eq`, 63 Hz – 10 kHz), the
hair's noise, the vibrato's depth and rate and the pluck's ring — fitted by
`tools/arcus/match.sh fit` into the spread of about 1 060 recorded notes (the Iowa MIS's
anechoic cello and bass, TinySOL, VSCO 2 CE, Karoryfer, Smolken; licences and sources in
`docs/round42/arcus-match.md`) on two thirds of the notes, judged on the third held out.
Also, for both models: the registers balanced (`balance_db_st`, measured: the cello fell 0.47
dB a semitone, the bass 0.16) and the output trims at 16 dB. **Consequences.** The cello's
held-out distances halve (harmonics 8.7 → 4.1 dB, spectrum 8.2 → 3.8, centroid 7.1 → 1.3
semitones); the vibrato's depth falls inside the recordings' (±19 → ±15.5 cents the cello,
±21 → ±10 the bass); the bass's correction is left flat (fitted, it moved the held-out notes
away). The pizzicato's brightness, the attack and the bass's own body are left open, said in
`arcus-match.md`. **What the tests hold.** Every earlier test at model 2's defaults (the
pitch gate, the attacks, the vibrato's rate and depth within their bounds, rest, block sizes,
the pool); `match.sh` prints the distances.

## Amendment (round 42, pass 2): the reference study's recommendations

**Context.** The study (`F:\projects\daw-r42\study\bowed-realism.md`, its database of 7 cellos
and 5 basses). **Decision.** The defaults change in place (Arcus never shipped; `model` 2):
measured bodies (`BodyKind::MeasuredCello` and the bass's own `MeasuredBass`, A0 70 Hz; Fides's
list unchanged) with the match's correction fitted again over them; the players' dynamic (pp →
ff force ×4.5, β ×0.5, speed ×1.8) with the pitch table measured again; a sustain's level swell
(20 → 10 dB under over 0.25 → 0.05 s) over the clean start, détaché, staccato and spiccato
keeping their speech; the bow noise raised to the bands; a 30 ms finger change with a 3 dB
dip; a pluck's snap; the vibrato by dynamic and the study's rates and depths; the bass's trim
6 dB. Not done: per-partial pizzicato decays and stiffness, the 2025 thermal friction, bow
motion tied to the vibrato. **The measure.** `tools/arcus/study_compare.py` judges the held-out
notes by the study's own estimator against the band of real instruments
(`docs/round42/arcus-match.md`, pass 2). The gates hold: the pitch 168 of 168 within a cent,
the attacks 0 of 80 over Guettler's limits.
## Amendment (round 42, the `arcus-upper` builder): the violin and the viola

<!-- r42:arcus-upper -->

**Context.** At 48 kHz a violin's upper notes leave the bow–bridge segment (`β·P` samples)
too short for the junction's lines and for the motion between bow and bridge: the voice's
`min_beta` forced β above the player's from E5 up (0.14 at E6, 0.27 at E7, against ~0.06 at
ff), and above E6 the motion broke (−30 to −50 cents, the energy between the harmonics).

**Decision.** The violin's voices run **at 4× the rate**, the viola's at 2× — the string, the
bow, the pluck and the pitch loop, their control steps as often in time as the cello's — and
come back through a linear-phase half-band cascade (23 + 75 taps, flat to 20 kHz, ≥ 90 dB
down from 28 kHz; 21 samples of latency); the body, the match and the output stage stay at
the rate (`arcus::upper`). Chosen by measurement (`upper_tests_rate::probe_rate`) over 1× and
2× and over a locally oversampled bridge segment (whose rate changes inside the loop would put
an interpolator's delay and ripple round the loop every period). The cello and the double bass
run the code they ran, at 1×: their output is the same to the bit (a test holds it). On the
upper strings the bridge's corner rounding is at least 6 × the note's fundamental and the bow
lightens and slows high on a string (half an octave of force and a fifth of speed at two
octaves up), as players bow there. Their strings are Percival's measured lengths and decays
and Rossing's tension ranges; the violin's body is **fitted to the CNSM dataset's measured
bridge admittance** (CC BY 4.0) by positive modes; the viola's is the violin's at 1.12 × its
size (the study's measured A0s, 250 against 281 Hz; no measured viola admittance exists in the
open). Their dynamic is mapped the players' way (the study's database: force ×5, β ×0.4, speed
×3 pp → ff) and their noise, vibrato and pluck matched by the study's own estimator. The body radiates each mode above 700 Hz with its own sign and strength and carries a cloud of 60 modes the fit does not resolve (900 Hz – 9 kHz): the measured admittance alone moves a vibrato's partials ±0.6 dB, the recorded violins ±1.5 – 2.2; with them ±1.4 (violin) / ±1.5 (viola).

**Consequences.** A violin voice costs about 1.5 × a cello voice at 1×, a viola voice 1.15 ×
(measured beside each other on a loaded machine; a quiet bench must say how much); its memory is the cello's (the lines already hold its period at 4×). The
instruments stay out of the picker until the owner's listening verdict, as the cello's.

## Amendment (round 42, pass 5): what music found, and a player's vibrato

<!-- r42:arcus-p5 -->

**Context.** A musical demo (`examples/arcus_demo`) measured faults no single-note gate had:
the tremolo 12–80 cents out (the bass's lowest never periodic), bow changes with a 4–6 ms
high-frequency click on the bass, a spiccato that never left the string, the violin and the
viola 6–7 LU under the cello and the bass in music. The owner asked for a vibrato that sounds
natural, studied on real players, and programmable.

**Decision.**

- **The tremolo** is a light stroke: its speed a clipped half-sine, its force 0.3 of the
  Helmholtz region's lower limit riding the speed, its level the instrument's `trem_db` over
  that; the pitch loop's ear is cut at every reversal (a sawtooth turned over is not a pitch)
  and holds its trim through a tremolo, and a tremolo has its own measured pitch table
  (`pitch::TremTable`, `tools/arcus/trem-table.sh`). The bodies radiate through a
  second-order high-pass at 0.55 of each instrument's lowest open string (the bow's push
  reversed at every stroke rang the lowest modes louder than the note).
- **A bow change** eases its force with the speed into the turn (to half the stroke's) and
  re-bows quickly with the force building with the speed — no start's heavy attack on a
  ringing string; a re-bow to a new note moves the finger over 6 ms.
- **A spiccato** bounces: a 40 ms contact, the string ringing free between strokes at
  `spic_ring` × its T60, fitted to the references' strokes.
- **The presets' gains** are fitted on one musical phrase with CC1 dynamics in each
  instrument's register (`cantus_ui::arcus_level`), not on the audition phrases.
- **Model 2's vibrato** is the players' as the study measured it cycle by cycle
  (`research/instruments-next/bowed-realism.md` §2.6b, `tables::VibSpec`): its rate rising
  with the dynamic and the register, its extent widening with both, a per-cycle variation
  glided through each cycle and a per-note one (seeded, deterministic), a delay that is
  longer for a soft note; model 1 keeps its vibrato to the bit. **Programmable:** delay,
  rise, rate, extent, variation (as before) and `vib.dyn` (how much the extent follows the
  dynamic); the depth from CC21, CC2, aftertouch, **CC1 (the mod wheel)** or **each note's
  MPE pressure** (`vib.src`), MPE's per-note pitch passing through as before.
- **The hook for round 43** (BACKLOG, "One piano roll that adapts"): a note-level vibrato
  choice — *senza vibrato*, *molto vibrato*, a note's own delay — belongs with the note's
  techniques in the adaptive piano roll. No schema field is added now. When it comes it is
  a per-note scale on the voice's vibrato (`Voice::vibrato_model2`'s `amount` and the delay
  of `age_ramp`), handed in beside the note's articulation as ADR 0158's `note_art` hands
  in its art, so an older song plays every note at 1 (unchanged).

**Consequences.** Arcus has not shipped: the defaults change in place (as passes 2–4 did;
schema 81's Arcus gains `vib.dyn` and two `vib.src` values, older Arcus specs read `vib.dyn`
at its default). The cello's and the bass's bits move: `upper_tests::LOWER_HASHES` re-made
and `DSP_VERSION` 13 (the measured size of the change in `docs/round42/arcus-match.md`,
*Pass 5*). The timbre flicker the vibrato brings comes from the bodies as the string's
length moves — measured at about half the players' depth (the measured bodies are smoother
than real ones); not added by hand. **What the tests hold:** `tests_p5_gate` (the tremolo
in tune on every string, the violin's top at ff, no click at a bow change against the
references, the spiccato's bounce against the references), `tests_vib` (the vibrato's rate,
extent, onset and jitter inside the study's band per family, wider and not slower loud),
`cantus-ui`'s `arcus_level_e2e` (every bowed preset within 1.5 LU in music).

## Amendment (round 42, pass 6): the cello's body radiates to 10 kHz; a friction with memory, kept for the tools

<!-- r42:arcus-p6 -->

**Context.** The study measured the loud cello darker than real ones and Lampis's robot-bowed
cello brightening +0.10 octave of harmonic centroid a doubling of the bow's force (β and speed
held); Arcus's string brightened only with the force relative to β and speed.

**Decision.**

- **The cello's measured body** (`fides::body::BodyKind::MeasuredCello`) carries its cloud of
  modes from 640 Hz to 10 kHz (55 modes; was 33 to 5.2 kHz, above which it radiated nothing
  and the match's correction stood at its +12 dB cap). `fides::body::BODY_MODES` is 64; every
  other body keeps its modes, bits and cost. The match is fitted again over it, the cello's
  output trim 2.8 dB lower so its level holds. The bass's body is unchanged (its cloud to
  9 kHz measured mixed).
- **The friction's memory** (`string::Friction::Memory`): the hyperbolic curve's coefficient
  reached through a rate-and-state memory (a time τ 250 µs and a slip distance `D_c` 50 µm,
  one implicit step a sample, the junction's closed form kept). It is fitted on Lampis's grid,
  where it gives the real string's sensitivities to force, β and speed. **Not the default and
  not a user's choice:** `from_index` never reaches it and `InstrumentSpec::memory` is off for
  all four. In the instrument it measured worse on the two thirds (the cello's centroid and
  upper registers; the bass mixed, its lowest string off the pitch gate with its own table).
  The instant law's string is already a saturated sawtooth; the loud cello's darkness was not
  in the string.

**Consequences.** `DSP_VERSION` 14; `upper_tests::LOWER_HASHES` re-made (the cello's four
renders moved, the bass's three the same to the bit); no golden hash moved. The measures, what
is open (the attack's pre-Helmholtz start, the pluck's thump, the body curve at 2–4 and 7–10
kHz) and the tools are in `docs/round42/arcus-match.md`, *Pass 6*. **What the tests hold:**
every earlier gate at the new defaults (pitch, attacks, the tremolo, the vibrato, the presets
in music within their spread); `tests_p6`'s probes measure the string on Lampis's grid and
under the players' map.

## Amendment (round 42, the `arcus-upper` builder): who holds it

<!-- r42:arcus-upper -->

**Context.** The owner (2026-11-24) asked for the instrument to be shown held: on a stand, by
a musician, by a wooden mannequin, and by realistic people (a woman in a black velvet concert
dress, a man in a dark suit), with the left hand's fingers on the stopped note and the bow in
the bow hand, as the reference photographs show; the faces never a photographed person's.

**Decision.** What holds the instrument is **a preference of this machine, for the picture
only** (`Settings::arcus_holder`: *Nothing*, *Stand*, *Musician*, *Mannequin*, *Woman
(realistic)*, *Man (realistic)*, with the musician's skin and clothes and the mannequin's
wood), and so is how the stopped note shows (`Settings::arcus_stop`: the figure's own finger,
a marker in the theme's accent, or nothing; the old `arcus_finger` is migrated by
`Settings::migrated`). Both are rows in *Settings ▸ Appearance* under the pictures' look, in
both languages. The sound does not change and the project does not store them (no schema
change). The realistic figures are MakeHuman's CC0 assets built offline
(`tools/arcus-figures/`; credited in *About ▸ Credits* as a courtesy) with original faces;
their arms are live (skinned per frame to the stop and the frog) and they are posed through
the shared figure module (ADR 0159), which the next instruments with a player reuse. The bow
meets the string at β whatever holds it; with a figure the bow starts near its frog in front
of the body and tilts with the string it plays, as a cellist's does.

**Consequences.** The holder's picture is baked once per instrument and holder; at rest
nothing is built (`tests/arcus_scene.rs`). The live arms of the realistic figures cost more
than the stylised ones (ADR 0159 gives the measurement and the next steps).

## Amendment (round 43, the `arcus-ship` builder): Arcus enters `ALL` and the picker, 2026-11-30, the owner's decision

<!-- r43:arcus-ship -->

**Context.** The owner, 2026-11-30: *"la próxima sesión sale con Arcus"* — the next release
ships Arcus, with two demo songs that feature it (a fiddle song and a classical piece). His
blind ABX, running apart, only tunes Arcus's sound afterwards; it no longer gates the picker
(the gate this ADR, *What the tests hold* §8, and `docs/next-session.md` §2 had set).

**Decision.** `arcus::READY` is true and `InstrumentKind::BowedString` joins
`InstrumentKind::ALL` (twelve kinds, after Fides, before the dancer), so the picker offers it
on the *Other instruments* shelf (`picker_catalog`, slug `arcus`; its tile says *Violin,
viola, cello, bass*), and every kind-wide test iterates it: the contract twins
(`inst_contract`'s `per_kind!`), the null corpus's `inst.arcus.v8`, the bench's
`inst.arcus.v1/v8/v32`, the undo fuzz's draws, the agents' instrument list. The sound is
master's, untouched (`DSP_VERSION` 20, no golden hash moved: Arcus's renders were already in
`upper_tests` and the corpus is compared build against build). Its 39 factory presets (the
four instruments' characters and the Fiddle) are reached as every instrument's are, in the
preset browser and the picker's search. There is still **one Arcus, one player**: the
*Section* choice (the owner's decision of 2026-11-25, `strings-sections-design.md`) is round
43's next work and is not part of this change. Two demo songs play it: *Cedar Creek* (a
bluegrass breakdown, the Fiddle character with Fides's banjo and guitar) and *Canon in D*
(Pachelbel's canon, two violins, viola, cello and bass on Arcus's classical player) —
`crates/cantus-ui/src/demos/{fiddle,canon,bowed}.rs`.

**Consequences.** No schema change (the model was in schema 81–89 already). The demos' list
has nine songs. The owner's ABX results move only Arcus's sound, by a model number (ADR 0059's
rule) or in place while no saved song holds the change. **What the tests hold:**
`arcus_pick_e2e` (the picker lists it in both languages; choosing it adds a cello that plays a
legato pair in tune through the real engine; a preset plays through the same path) runs, no
longer ignored; `arcus_ship_e2e` (each new demo opens through *File ▸ Demo songs* and its
Arcus tracks sound through the processor); `demos` (both songs mastered near −14 LUFS under
−1 dBTP, every track heard, saved and opened unchanged); `inst_contract` with Arcus's twins.

**What the contract found on its first run over Arcus** (r43:arcus-ship). `inst_contract`'s
`at_rest::arcus` fails two of its checks, on Arcus's DSP as round 42 left it: after some
histories a new cello at its defaults, and several random patches, do not come to exact rest
within 30 s of silence; and after a rest they do reach, the next notes differ from a reset
unit's by parts in a million (a memory that outlives the silence — `Player::reset` clears more
than `at_rest` asks to be still). The sound was not to be touched on this branch, so the test
names Arcus in `REST_PENDING` (it still runs every trial, prints the failures and fails once
they are gone); the fix is the DSP owner's, beside the ABX's tuning. Until then the engine may
keep processing an idle Arcus (no CPU saved at rest), and a note after a long silence is not
bit-identical to a fresh instance's.

## Amendment (round 43, the `arcus-fix` builder): Arcus rests as good as new

<!-- r43:arcus-fix -->

**Context.** The kind-wide contract's first run over Arcus (`inst_contract`'s `at_rest::arcus`,
the `arcus-ship` amendment above) listed it in `REST_PENDING`: some histories never came to
rest, and after a rest the next notes were not a new unit's to the bit. Measured on this
branch, the two faults were not the decay of the body or the resonators (every stage already
lets go to exact zeros on the control grid):

1. **A stuck note.** In legato (a new Arcus's mode) a note held under a slur's later note is no
   longer the voice's own: the voice moved on, the allocator keeps the older note in its
   stack. `choke` only choked a voice's own note, so a choke of the held-under note never
   reached the allocator; it kept the note for ever, glided back to it at the next release,
   and the voice it handed back was never let go — a cello at its defaults bowing on through
   30 s of silence (the contract's `default #2`).
2. **Memory after silence.** The history leaves the controllers at 0, and Arcus's dynamic
   follows the mod wheel or pressure *once it has moved* (`Controls::dynamic`), so a unit
   with its wheel at the bottom is not a new unit, whose wheel never moved — the player's
   input, not the instrument's memory. And a voice that has played keeps what its notes
   left (the string's delays and loss, the bow's place and way, the stroke's shape, the
   vibrato's walk, the rate it ran at): a pizzicato re-plucked after a rest differed from a
   new instance's by parts in a million.

**Decision.**

- `Arcus::choke` lets a note that is not a voice's own go as its note-off would (the
  allocator forgets it; a double stop's or a drone's second string is released).
- **A rested Arcus is renewed before its next note** (`renew_at_rest`, at `note_on`): the
  voices that played since the last renewal are made as new in place (`Voice::renew`,
  `BowedString::renew`, `pair::Second::renew`, `upper::Rate::renew`,
  `upper::Decimator::renew` — each built by the same constructor a new one is, around the
  heap it keeps; no allocation), the allocator's slots and clock forgotten
  (`voices::Allocator::renew`), the still stages reset, and the player's memories of the
  last notes (the passage's speed, the shuffle, the alternation's next bow, the newest
  voice) cleared — none of which a note after silence reads. What stays is the player's
  input: the settings, the tuning, the controllers, the next note's own articulation.
  `reset` renews every voice the same way (it used to `clear` them, keeping the rest).
- The contract's twins made new or reset are **handed the controllers where the history
  left them** (`last_controls`): a kind for which a controller at 0 is its default is
  untouched by it.

**Consequences.** `REST_PENDING` is empty: an idle Arcus is skipped by the engine once its
last note has rung out (`at_rest`), as every other kind is. A note after a rest is a new
instance's to the bit. Before a rest nothing moved: the renewal runs only when the instance
is at rest, the choke only in the history that hung — no pinned Arcus render moved
(`upper_tests::LOWER_HASHES`, `PASS6_HASHES`), no golden hash, no other kind.

**What the tests hold** (`arcus_tests_rest.rs`): a default Arcus, new or come to rest, writes
exact zeros at every block size; a note choked under a slur (and a double stop's second
string choked) lets the instrument rest; after random histories (notes, chokes, every
articulation, controllers, the pedal, pressure) on every instrument and technique, a fiddler's
pair and the four instruments' defaults, the rested instance's next notes are a new
instance's to the bit; the rest and the wake are the same bits in blocks of 1, 37, 256, 4096
and random ones; and a renewed instance holds every field a new one holds (its state's
`Debug`, telemetry and scratch lanes apart), a reset one too. `inst_contract` (55) with
Arcus's twins and no pending kind.

## Amendment (round 43, the `arcus-fix` builder): Arcus at the library's level

<!-- r43:arcus-fix -->

**Context.** Two kind-wide level checks listed Arcus as pending (r43:arcus-ship): a new Arcus
(a legato cello at `gain` 0) sat **8.6 LU under** the instruments' reference
(`instrument_reference`, −18.7 LUFS ± 4.5), and **19 of its 39 presets** sat outside the
preset browser's ±2 LU windows (`preset_render`; the violins +2.3 … +3.8 LU, the bowed basses
−4.5 … −6.5, the plucks up to +4.0, the viola's tremolo −2.4). Round 42 had levelled the
presets in music instead (`arcus_level`: one cantabile phrase with CC1 in each instrument's
register, every bowed preset within 1.5 LU of −21 LUFS), because the browser's audition
phrases are velocity-only and in no instrument's register: there the violin reads 4 LU over
the cello it equals in music, and the bass phrase's short notes catch a bowed bass before it
speaks (5 LU under its role, which itself sits 2 LU over the lead). The owner is judging
Arcus's timbre in a blind ABX: the fix may not touch tone, bow model or body.

**Decision.** A gain stage only.

- **The output's lift**: each instrument's output trim (`InstrumentSpec::trim_db`, after the
  cuts, nothing after it) is raised by round 42's plain preset `gain` for it
  (`arcus::tables::LIFT_*_DB`: the cello and the bass 8 dB, the violin 5.9, the viola 4.4), and
  every factory preset's `gain` lowered by its instrument's lift. A new Arcus at `gain` 0 then
  plays at one level in music whichever instrument, and the cello at its defaults sits at the
  reference (−19.3 LUFS on the staging triad, −0.6 LU). `gain` keeps its default 0, its range
  and its meaning.
- **The presets fitted into the browser's windows**, each moved as little as puts its role's
  audition phrase within 1.8 LU of the role's target (inside the ±2 by 0.2), on a table of
  both measures (`arcus_level_e2e`'s `both_level_measures_table`): the violin's bowed presets
  −1.1 … −1.4 dB, the bass's bowed +2.9 … +4.8, the plucks −0.1 … −2.3, the viola's tremolo
  +0.6, the cello's double stops and MPE +0.2 / +0.4, the Fiddle −0.2, the violin's
  tremolo −0.1; the other 14 unchanged.
- **In music, each instrument's presets stay together** (`arcus_level::level`, `PARITY_LU`
  1.5 among one instrument's presets): the windows cannot keep the four instruments at one
  level on the phrase, and the nearest they allow is the violin 0.8 LU under the cello's
  family, the viola with it, the bass 3.8 LU over it — the upper strings were 6–7 LU under
  the cello before pass 5, which is what the phrase still guards. `tools/arcus/presets.sh fit`
  fits to these levels and then into the window.
- **The two demos keep their mixes**: each Arcus track's channel trim takes back its preset's
  net move (*Canon in D*: both violins +1.4 dB, the double bass −3.3; *Cedar Creek*: the
  fiddle +0.2, the bass +0.1), so the strings' bus and every insert see what they saw.

**Consequences.** `DSP_VERSION` 22 (with the rest's renewal above). No schema change: Arcus
has not shipped (beta.18's `ALL` did not hold it), so no saved song holds a `gain` fitted to
the old trims. `instrument_reference`'s `PENDING` and `preset_render_known.txt` no longer name
Arcus. A user's bowed bass at equal faders sits about 4 LU over a cello in a legato line —
what the browser's bass window asks of a bow that speaks slowly on its short notes; the
owner's ABX may move the default, which is now one constant per instrument.

**What the tests hold.** `upper_tests::the_lift_is_a_gain_and_nothing_else` — each pinned
render (the cello's and the bass's seven) is exactly the lift over itself at `gain` −lift
(+8.0000 dB), its largest difference from that render × the lift under 1e-7 of its peak;
`LOWER_HASHES` and `PASS6_HASHES` re-made for it. `instrument_reference` (Arcus level),
`preset_render` (every Arcus preset inside its window, nothing listed), `arcus_level_e2e`
(each instrument's presets within 1.5 LU of each other and of their level in music),
`demos` (both songs at their loudness, every track heard, one concert pitch).
