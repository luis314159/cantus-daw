# ADR 0173 — Tympanum's model 7 is pinned by a golden

**Status:** Accepted (round 45, the `tympanum` builder) · **Date:** 2026-12-05 · **Builds on:**
ADR 0168 (model 7, the struck drum), ADR 0169 (a piece bakes itself), ADR 0031 (deterministic
maths, `DSP_VERSION`) · **`DSP_VERSION`:** 25 · **Schema:** unchanged

## Context

Round 43 built model 7 — Tympanum's `model` 3, the struck kit, experimental and opt-in — and
shipped it in beta.19 and beta.20 with internal consistency and no stored answer. A baked take is
the live voice's own stroke to the bit, any chunking renders the same bits, a control at its
default touches nothing, the level law holds within 1.5 dB: every one of those compares the
voice with itself. Nothing said what a struck drum *sounds like*, so a refactor of the contact,
the wires or the field could have changed every stroke and the whole suite would have stayed
green. The `for gen in [5, 6, 7]` loop that looks like it covers the struck kit is
`full_kit_cost`, a timing test (`docs/round43/tympanum.md`, "What model 7 is not guarded by").

The round-43 log wrote the golden down as the first thing round 44 owed the voice, *before any
more of it is tuned*, and said why it was not added on the eve of a release: a golden freezes
data, and is only meaningful with the `DSP_VERSION` story that goes with it.

The audit for this ADR found one more thing: the recorded tables (models 1 and 2 of Tympanum,
Pulsus's measured generations 5 and 6) had **no golden either**. Pulsus I's kits have three
(`inst_pulsus.rs`), Tympanum's measured kit none — so the promise "the default kit does not
change by a bit" was held by the struck tests' own comparisons of model 6 against model 7 and
by nothing that stored an answer.

## Decision

1. **Model 7 is pinned in the DSP crate** (`pulsus_struck_golden_tests.rs`), through the kit's
   own path (`Pulsus` at measured generation 7, `process_buses`):
   - each of the five struck pieces **alone and live**: three strokes at velocities 30, 80 and
     127, each struck into the last one's ring — the contact at three speeds, the wander between
     strokes and the restrike are all inside the hash;
   - each piece **baked** on a small bake (two layers, two takes, 0.6 s): struck at both
     layers, between them (the in-zone level correction) and past the takes (their coming
     round);
   - **the whole kit at once**, the pieces hearing each other (the kick's air in the snare's
     wires), a fill over all five.
2. **And through a `Unit`** (`cantus-engine`'s `tympanum_tests.rs`,
   `each_model_s_groove_through_a_unit_is_pinned`): the studio kit's groove — kick, snare, a
   tom, the closed and open hat with the pedal, the crash, the ride — at `model` 1, 2 and 3,
   so the microphones, the room and every piece as a player hears them are pinned. Models 1
   and 2 are asserted separately and **must never move here**: they are what every new
   Tympanum plays, and the plates being wired into model 3 are not allowed to reach them.
3. **Every pinned render is rendered twice, in blocks of 64 and of 480, and must agree to the
   bit before it is hashed**, so a golden can never pin a chunking artefact. The hash is FNV-1a
   over the samples' bits: no dependency, the same on every machine (the maths is
   `cantus_dsp::math` throughout).
4. **`DSP_VERSION` 25 is model 7's version in round 45.** At the commit that pins it no sample
   moved (the struck voice is beta.19's and beta.20's: `git diff 4ab2c5dec --
   crates/cantus-dsp/src/pulsus*.rs` is empty), so the size of that change is zero by
   construction, and `tools/tympanum-phys/golden_delta.py` on the dumps of both sides says
   *same bits*. The struck plates (ADR 0174) move model 3 on purpose later in the same round;
   each re-bless of these hashes is stated in the golden's own doc comment with its size, and
   the version's row in `cantus-dsp/src/lib.rs` describes what round 45 ships. A version is
   what a release ships, not what a branch commit holds: nothing between the pinning and the
   plates leaves the branch.
5. `CANTUS_GOLDEN_DUMP=<folder>` writes every pinned render (`m7_<name>.f32`,
   `unit_model<m>.f32`), and `tools/tympanum-phys/golden_delta.py <before> <after>` reads two such
   folders file by file: max |Δ|, the RMS of Δ in dBFS, each side's RMS and the change in dB.

## What the golden does not cover

- **Other sample rates.** Every render is at 48 kHz. The voice's rate-dependence (its
  adaptive oversampling, the plates' poles) is held by its own tests, not by a hash.
- **The jazz kit** (Virtuosity Drums, tables 17–24): no struck piece stands in its places, so
  under model 3 it plays model 2, which the groove does not exercise.
- **Tuning, ring and gain away from their defaults**, the `bake` registry and the disk cache
  (ADR 0169's own tests hold those), and the other `model` 3 paths a song can reach without the
  studio kit.
- **Whether any of it sounds good.** A golden says the sound did not move; only the owner's ear
  says it is right (`docs/MODELLING.md` G7).

## Consequences

- A change to model 7 now fails two tests until it is re-blessed on purpose with its size
  stated — which is exactly the discipline the Chorda candidates have had since round 37.
- Models 1 and 2 of Tympanum have a golden for the first time, through a `Unit`. Any change to
  the recorded tables, the microphones or the room that reaches the default kit is now caught,
  where before it was caught only when it also made model 6 differ from model 7.
- The struck pieces cost what they cost (ADR 0168: about a core for a busy kit), so the
  golden's renders are short — a second and a half at most a piece — and the bakes small. The
  DSP tests take about half a minute in the optimised test profile.

## What the tests hold

- `pulsus::struck::golden_tests::each_struck_piece_renders_the_bits_it_is_pinned_to_live_and_baked`
- `pulsus::struck::golden_tests::the_struck_kit_together_renders_the_bits_it_is_pinned_to`
- `inst::tympanum::tests::each_model_s_groove_through_a_unit_is_pinned` (cantus-engine)
