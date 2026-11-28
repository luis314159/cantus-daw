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
- **The contact field** (`struck::field`): what the force puts in the air beyond the modes
  the drum integrates — the click and the dense field it feeds — as a linear path from the
  force, per third octave and microphone (a direct part and a noise tail with its own time
  constant). It is *measured* against the recording, not derived; it follows the physical
  force, so a faster stroke or a harder felt changes it by itself. At zero gains it adds
  nothing, to the bit.
- **Identified by taking the recording apart** (the owner's method): the low structure from
  the soft take's partials per microphone (`tools/tympanum-phys/ident_low.py`: two families
  fit five frequencies; the partials not used and the microphones' sides decide), then the
  beater, the films and the losses (`fit_beater.py`), then the field (`fit_field.py`). The
  kit's data file is generated (`emit_kick.py` → `pulsus_struck_kick_data.rs`).
- **In the kit** (`struck::kit`): under Pulsus's `measured_gen` 7 a hit on a measured pad
  whose table has a struck piece goes to that piece (one drum a piece: a second stroke meets
  the heads as they are); every other piece plays model 6. Delivery E1: the kick (table 4's
  place). The velocity is the beater's speed, set at the level law's velocities so that the
  struck kick's level follows the measured kick's within 1.5 dB; the piece's tuning scales
  the heads' tensions (the air stays the shell's), its ring the losses.
- **A choice, experimental**: Tympanum's `model` reaches 3 (schema 90, no file changed by the
  migration; an older build refuses a v90 file). A new Tympanum still stores 1. The kits
  list shows *Model 7 (experimental)* over *Model 6 (experimental)*; each is on only at its
  own value, so choosing one lets go the other.

## Consequences

- A second way of making a piece lives beside the tables until every piece has a struck
  drum (E2–E5 the toms and the snare, E6–E8 the cymbals); `model` 3 is a mixed kit meanwhile.
- The cost is measured, not a gate (the owner's order): the kick integrates some two
  hundred batter modes at four times the rate. Economy tiers come after the sound, each
  judged blind against this one.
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
- `pulsus::struck::kit::tests`: only model 7 and only the kick play the struck drum (the
  snare's bits are model 6's; a kit that holds the struck pieces plays models 5 and 6 as
  before); the level law within 1.5 dB at all seventeen velocities and growing at each; a
  harder stroke is brighter; tuning moves the fundamental (by less than the heads' ratio:
  the air does not follow the key) and ring its length; it comes to rest; a reset silences it.
- `tympanum_e2e::model_3_plays_the_struck_kick_and_only_the_kick` (through
  `CantusApp::assemble` and the real engine): `model` 3's kick is neither model 5's nor 6's,
  the snare is model 6's bits and the crash model 5's; a hard kick starts more than 12 %
  above the pitch it rings at, a soft one does not.
- `tympanum_views_e2e::model_7_is_a_switch_of_its_own_beside_model_6`: the switch sets
  `model` 3 in one undo step, model 6's switch lets it go, nothing overlaps.
- `cantus-project`: `schema_90_keeps_tympanum_s_model_3` (`fixtures/v90.cantus`; every older
  fixture still loads).
- Verified only against one recorded kit's kick; the owner's blind ABX
  (`F:\projects\cantus-work\listen\tympanum-r43\e1`) is the gate that closes E1.
