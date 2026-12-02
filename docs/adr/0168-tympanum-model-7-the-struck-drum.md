# ADR 0168 — Tympanum's model 7: the struck drum

**Status:** Proposed (round 43, the `tympanum` builder; the number to be confirmed at the
integration) · **Date:** 2026-11-28 · **Builds on:** ADR 0124 (Tympanum) and its seventh
amendment (model 6), ADR 0059 (the model stored with every instance), ADR 0005 (the audio
thread) · **`DSP_VERSION`:** unchanged (models 5 and 6 render the same bits; the new model is
a choice no song holds yet) · **Schema:** 90

## Context

Models 5 and 6 play a drum as what a recording of it measured: up to 512 free partials and 38
noise bands a velocity layer. The owner heard them (*"suena horroroso, no se parece nada a
algo real"*) and set the direction: Tympanum stays a **generated** kit, made real by physics,
quality before any CPU budget, the first generated kit to pass for a recording
(`docs/round43/tympanum-plan.md`). What a table cannot hold is what makes a drum a drum: a
kick's pitch falls after a hard stroke because the head stretched; a harder stroke is brighter
because the contact was shorter; a drum struck while it rings is the same heads, still moving.

## Decision

- **A drum is the thing that is hit** (`cantus_dsp::pulsus::struck`): two heads as the
  circular membrane's Bessel modes with the air's mass on each, one tension a head that rises
  with its stretch (Berger's form; the glide follows the head's energy — Avanzini, Marogna &
  Bank 2012), the shell's air as a spring on the heads' volume and its column's axial modes
  as masses on springs (lossy on the pressure's own rate), and a beater as a mass on a
  Hunt–Crossley contact over a disc that grows with the compression. The force is the
  collision's: its length, its onset and how both change with the stroke are not parameters.
  Losses grow with the stretch (`loss_nl`): a hard stroke falls about 2.5 times as fast as a
  soft one at first, in the recording and here. Velocity Verlet at 4× the rate, `f64`,
  `cantus_dsp::math` only; nothing allocated after `Drum::new`.
- **What a perfect, closed, centred drum does not have** (added after the owner heard the
  first kick as *"más tarola que bombo"*: a hiss and no body):
  - *uneven heads* (`struck::uneven`): tension `T₀ (1 + Σ ε_p (r/a)^p cos(pθ − φ_p))`; the
    head's own modes are found when the drum is built (cyclic Jacobi, arithmetic and square
    roots only) and integrated as a perfect head's — twins part, modes with nodal diameters
    gain a volume. Nothing more a sample;
  - *the shell's air modes with nodal diameters* (`J_m′` zeros): the path from one head's
    (1,1) to the other's, and the air's mass on both;
  - *radiation*: each head loses to the air it pushes (a resistance on its volume
    velocity), so the modes that move no air ring long — the batter's (1,1) 6 s where the
    fundamental rings 2.5 —, which one loss curve over frequency cannot give;
  - *a contact disc that grows without steps*: the felt's compression is the state; the
    modes' shapes over the disc are blended between tabulated discs. (Steps were clicks:
    40 dB of false highs through the contact.)
  - *the drum as one source* (`rad_net`): beside each head's own radiation, the air the whole
    drum displaces — the two heads' volume velocities summed — is one resistance more. A
    closed drum breathing in and out of itself radiates little; the kick's resonant head
    pushing while the batter pulls does radiate. One of the two cannot stand for the other;
  - *the contact's own softness*: the felt is not a point — a skin `√(x² + s²) − s` rounds the
    first touch so that the force rises as a felt's does, not as a knife-edge Hertz law; and a
    term linear in the compression (`k_lin`) beside the power law, which is what the measured
    contact times asked for over the whole range of strokes;
  - *a contact solved half implicitly*: the force is taken as
    `F = κ(1 + μẋ) / (1 + (½κ′dt² + κμdt)·G)` with `G` the drum's and the beater's compliance
    at the disc as it stands. (An explicit damper blew up for a stick on a tight head, and a
    stick chattered twelve to twenty-four times against it; `μ ≥ 0.5` for a stick.)
- **The contact field** (`struck::field`): what the stroke puts in the air beyond the modes
  the drum integrates, per third octave (three band-pass sections in a row: 18 dB an octave —
  one section's skirts made a hiss over the whole spectrum) and per microphone:
  - the *click*: the contact force through the band (the first milliseconds), **raised to a
    power** on the pieces whose measurement asks for one. Until round 43 the click was exactly
    as steep as the contact force's own, and on a tight head that is not steep at all: over nine
    speeds in the first 20 ms the snare's contact force reads **0.94** where its recording reads
    **1.81**, while the kick's reads 2.60 against 2.50. Raised to `p` the feed's high band grows
    about `p` times as fast with the stroke and nothing after 20 ms moves at all. Fitted piece by
    piece against the judge, the kick **refuses** it (3.39 dB at 1.0, 4.77 at 1.5, 5.72 at 2.0)
    and the four whose contact is flat each take it with a minimum of their own. A snare's wires
    carry their own power, for the same reason and on their own field. It is a stand-in's
    parameter and not a claim about contact mechanics: what it stands in for is the head's near
    field under the tip, which radiates directly and is in no modal set.
  - the *glow*: the band's noise at the level of an energy fed by the heads' excess of
    tension, `(Σ (T/T₀ − 1)²)^γ`, `γ` about 2 — a stretched head scatters its low modes'
    energy upwards. The recording's highs after 20 ms follow it through 350 ms and across
    the strokes within 1.4–3.6 dB; a soft stroke has none, by itself.
  The gains are *measured* against the recording, not derived; both parts follow physical
  quantities of the stroke. At zero gains the field adds nothing, to the bit.
- **The wires are wires** (`struck::wires`): a snare's buzz is not a noise band but a set of
  points with mass, each held by a spring and pressed onto the resonant head, each free to
  leave it — a one-sided contact, the collision machinery of the heads' beater at every point.
  They are written about the pressed rest, so a drum at rest is at rest; they take energy from
  the head and give it back, and they have a contact field of their own (the rattle the
  modes do not carry). What the head's own stroke does and what another piece's does are the
  same mechanism: under a soft kick the model's wires do not leave the head at all, as they
  should not. The wires' weight and press are *measured* against the snare-side microphone's
  buzz over time and strokes (0.6 g a point, pressed 0.1 mm: 2.0 dB mean from the recorded).
- **The cost kept playable**: four steps a sample only while the beater is on the head, two
  after; a mode that holds less than 160 dB under the stroke's energy is let go (the upper
  modes die in a tenth of a second). Decided on the drum's own counters: any chunking, the
  same bits.
- **Identified by taking the recording apart** (the owner's method): the low structure from
  the soft take's partials per microphone (`tools/tympanum-phys/ident_low.py`: two families
  fit five frequencies — and both were wrong: `ident_low2.py`, with the room microphone as the
  judge of what radiates and the takes with the beater held on the head as the judge of
  which head a partial is), then everything against what the ear is given (`fit_all.py` on
  `cells.py`: third octaves per stretch of time, each microphone and their sum, one gain a
  microphone for all strokes), then the field (`fit_field2.py`). **No audio is sent before
  `cells.py`/`pair.py` have judged it.** The
  kit's data file is generated (`emit_kick.py` → `pulsus_struck_kick_data.rs`).
- **In the kit** (`struck::kit`): under Pulsus's `measured_gen` 7 a hit on a measured pad
  whose table has a struck piece goes to that piece (one drum a piece: a second stroke meets
  the heads as they are); every other piece plays model 6. Delivered: the kick (table 4), the
  snare with its wires (5) and the three toms (6, 7, 8). The velocity is the beater's speed,
  set at the level law's velocities so that each struck piece's level follows its measured
  one's within 1.5 dB; the piece's tuning scales the heads' tensions (the air stays the
  shell's), its ring the losses.
- **The pieces hear each other** (`struck::kit`, no reverb and no send): what a drum radiates
  reaches another as a pressure `ρ₀ Q̈ / 4πd` over the distance between them (`APART`), delayed
  by the air (64 samples a stretch) and fed to the other's heads — so the kick makes the snare
  buzz and a tom ring, by the same wires and the same modes, measured against the recorded
  kit's own microphones (the snare's answer −55.6 dB against the recorded −57.5). Which piece
  answers is settled once a stretch from the whole of the last one, and the bank's clock counts
  every sample: **however a block is cut, the same bits** — settling it per call made a block
  cut in single samples render other bits than one cut in 480.
- **No two strokes are the same stroke**, and from their causes only: where a stroke lands
  wanders about its usual place (five tabulated landing places, `LANDS`; 4 mm for the kick's
  beater, 12 mm for a stick — each place is what every mode of the head is given) and its
  speed by 3 %, both drawn from the piece's own count of strokes (the same song, the same
  strokes, on every machine; a piece's first stroke is the piece as it was identified). The
  kick's level moves 0.13–0.30 dB from stroke to stroke against the recorded kits' 0.21–0.34,
  a tom's spectrum 0.87–1.56 dB against 0.85–1.5. Nothing is drawn on the sound itself.
- **A choice, experimental**: Tympanum's `model` reaches 3 (schema 90, no file changed by the
  migration; an older build refuses a v90 file). A new Tympanum still stores 1. The kits
  list shows *Model 7 (experimental)* over *Model 6 (experimental)*; each is on only at its
  own value, so choosing one lets go the other.

## Consequences

- A second way of making a piece lives beside the tables until every piece has a struck
  drum — the kick, the snare and the toms are struck; the plates (hi-hat, ride, crashes) are
  not, and a cymbal is not a drum: a free-edge plate, a stick on bronze, two plates that
  collide for a hat and a crash whose energy climbs to the highs as it is hit harder
  (`docs/round43/tympanum-plan.md` §3.4–3.6). `model` 3 is a mixed kit meanwhile.
- The kit is one instrument, not five voices: a piece's answer to another is heard whether
  that piece was played or not, and the groove through the kit is judged as a whole (the
  long-term third octaves 2.3 dB from the recorded strokes', the crest 21.7 against
  21.2 dB; model 6: 3.7 dB and 27.5).
- The cost is measured, not a gate (the owner's order) — and now it **is** measured, every
  generation in one run of `full_kit_cost` on a quiet machine: a busy kit (sixteenth hats,
  kick, snare, toms, crash, ride over 30 s) takes **106.8 % of a core** under model 7 against
  **7.0 %** under model 5, the kick 27.6 %, the snare 42.2 % (its wires are sixteen collisions
  beside two heads) and a tom 15.0 %. The physics costs some fifteen times the tables it
  replaces, so **model 7 is a rendering voice before it is a playing one**, and an economy tier
  is not a later nicety but what makes it playable. Each tier is judged blind against this one.
  The likeliest lever is the integrator itself: a mode carried by `f64` velocity Verlet at two
  to four steps a sample costs far more than the same mode as an exact impulse-invariant
  resonator at one step, and between strokes a head is linear (the glide is slow) — measured
  next, not assumed.
- The field's gains are a measurement of one recorded kick (DRSKit's): another shell or room
  is another measurement, or the parameters' own range once the shell is modelled.
- What is identified is one drum; the user-facing physical parameters (head tension and
  weight, shell depth, beater mass and felt, where it lands) wait for E5's kit view.

## What the tests hold

- `pulsus::struck::tests` (cantus-dsp): the Bessel zeros against Fletcher & Rossing's table
  and McMahon's expansion (outside numbers); Hertz's contact time `2.943 x_max / v` and its
  `v^(−1/5)`; a lossless drum keeps the stroke's energy within 1 % (fixed and growing disc);
  once the beater has left, the energy only falls; any chunking, the same bits; a hard stroke
  starts sharp and a soft one does not move; a drum left alone rests; a field at zero adds
  nothing to the bit, follows the force linearly and dies after it.
- The same file: an even rise of the tension is the same head tighter (`E = ε K₀`: the
  gradients, both quadratures and the modes' orthogonality at once); Jacobi on a matrix
  of known axes; the twins part about their mean; uneven heads, the air's cross modes and
  the radiation keep the energy law and the bits; the cross modes' zeros against
  Abramowitz & Stegun (1.84118, 3.05424, 4.20119, 5.31755); the air takes only from the
  modes that move it; the glow is the hard stroke's own and heads that do not stretch
  have none.
- The same file again: the drum as one source takes nothing from two heads that breathe
  together and does take from heads that push against each other; a contact with a skin and
  with a linear term still keeps the stroke's energy and still shortens as the stroke hardens;
  a stick on a tight head never chatters (one contact, bounded force, finite to the last
  sample at absurd strokes); wires at rest make no sound, a struck head throws them off it and
  takes the energy back (the sum only falls once the beater has left), wires pressed hard
  enough never leave and then add nothing to the bit; strokes at the five landing places
  differ from each other, the usual place is the stroke of a drum whose strokes do not
  wander — to the bit — and the energy law holds at the farthest place.
- `pulsus::struck::kit::tests` again: `the_studio_toms_are_struck_drums_at_their_notes`,
  `the_studio_snare_buzzes_after_the_stick_has_left`, and
  `the_kick_makes_the_snare_buzz_and_a_tom_ring` — the kick alone, on the other pieces' own
  buses, with the answer silent when the kit does not hear itself and the bits the same
  however the block is cut (1, 7, 64 and 480 samples).
- `pulsus::struck::kit::tests`: only model 7 and only the kick play the struck drum (the
  snare's bits are model 6's; a kit that holds the struck pieces plays models 5 and 6 as
  before); the level law within 1.5 dB at all seventeen velocities and growing at each; a
  harder stroke is brighter; tuning moves the fundamental (by less than the heads' ratio:
  the air does not follow the key) and ring its length; it comes to rest; a reset silences it.
- `tympanum_e2e::model_3_plays_the_struck_kick_and_only_the_kick` (through
  `CantusApp::assemble` and the real engine — a feature is done only the way a user reaches
  it): `model` 3's kick and snare are neither model 5's nor 6's and three of the General MIDI
  tom keys at least are their own, while the closed hat plays model 2's bits and the crash
  model 5's; a hard kick starts more than 12 % above the pitch it rings at, a soft one does
  not.
- `tympanum_views_e2e::model_7_is_a_switch_of_its_own_beside_model_6`: the switch sets
  `model` 3 in one undo step, model 6's switch lets it go, nothing overlaps.
- `cantus-project`: `schema_90_keeps_tympanum_s_model_3` (`fixtures/v90.cantus`; every older
  fixture still loads).
- Verified against one recorded kit (DRSKit's kick, snare and toms), piece by piece and as a
  groove and a roll through the whole kit; the owner's blind ABX
  (`F:\projects\cantus-work\listen\tympanum-r43\e1`, `e2`, `e3`, `e5`) is the gate that closes
  each delivery — the measurements open it, the ear closes it.
