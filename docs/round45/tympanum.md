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

<!-- filled below with the measurements -->
