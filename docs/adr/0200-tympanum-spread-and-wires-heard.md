# ADR 0200 — Tympanum's Spread and Wires are heard

**Status:** accepted (round 51, `tympanum-knobs`; Spread done; Wires live on the jazz kit,
resting on the studio kit) · **Date:**
2026-12-26 · **Schema:** 109 → 110 (108 → 109 on its branch, renumbered at integration after the
Fluctus trigger's 109) · **DSP_VERSION:** 30 → 31 (26 → 27 on its branch) · **Extends:** ADR 0124 (Tympanum, the acoustic
drummer), ADR 0168 (model 7), ADR 0169 (a piece baked), ADR 0039 (files with no schema of
their own) · **Numbering:** written on `r51/tympanum-knobs` after the window's 0199; the
integrator renumbers on a collision.

## Context

A Tympanum piece has two controls the engine never heard on a modelled kit: **Spread**
(`p{n}.spread`, how far each hit strays from where the stick lands) and **Wires**
(`p{n}.wires`, a snare's wires). Every drum and cymbal of a modelled kit plays the measured
model (Pulsus's model 5 or 6), whose strike carried neither; only model 4 — which no kit
plays any more — read them. Round 51's faces drew both out of use and said why
(`docs/round51/faces8-tympanum-build.md`); the coordinator ruled that they be made real, with
the study first (`docs/round51/tympanum-knobs/study.md`).

Two facts shape the change. Spread's default (0.06 then) was stored by no new kit, so an
older song reads the default — which, once heard, would scatter every old song's drums. And a
song, a user preset and a kit saved as one may hold a Wires value that did nothing.

## Decision

1. **Spread is a measured drum's landing, hit by hit** (`pulsus_measured.rs` `strike`): a hit
   on a table that is a drum (the kick, the snare, the toms of either set) lands at
   `tilt + SPREAD_REACH · spread · u`, `u` uniform in ±1 from the hit's own seed (salted
   apart from its other streams: the same note, the same landing, whatever the block, the
   thread or where the render started). `spread ≤ 0` is the code before to the bit. The
   cymbals, the hats, the foot (its chick), the percussion voices and model 7's struck drums
   never hear it — they have no stick landing that the tilt models, or one of their own.
2. **The slider's scale is a drummer's**, measured (study, «Spread» and «Spread's top»):
   - its top (1) is a sloppy drummer: `SPREAD_REACH` = ±0.25 of tilt, fitted (no published
     number) on the reference recordings' centre and off-centre strokes taken as the two ends
     of a hand that lands anywhere between them — each octave band's hit-to-hit spread then
     0.2–3.2 dB, at most 1.74 dB at 89 Hz and 2.06 dB at 11 kHz, where the tilt acts most;
     the model at the top: 1.67 dB there;
   - a new kit's default is **0.24** (±0.06 of tilt: a steady hand) — the real kit's repeated
     layers vary 0.36–1.93 dB a band at one strength, the model already 0.70 dB, and this adds
     at most 0.09 dB at the band edges, inside a real drum's spread.
3. **Schema 110** (109 on its branch): every Tympanum of an older song gets each piece's spread written as 0 —
   all 32 (`SPREAD_KEYS`), stored or not, whatever it held — and its wires taken out (the
   default, 1). The song plays to the bit as it did. Nothing else moves.
4. **Every other place a Tympanum's state is kept**:
   - **project and track templates** are project files read through `cantus-project`: the
     same migration;
   - **user presets and kits saved as presets, DAWproject device states** (no schema of their
     own): each piece's spread is in `InstrumentKind::unversioned_firsts` with its first
     meaning 0, so a file written now spells all 32 out and one without them is from before;
     such a file also has its wires reset to 1 (`NativeSpec::read_unversioned`,
     `tympanum::before_knobs`);
   - **packs' presets**: none exists — Tympanum has no factory presets
     (`FACTORY_PRESETS` is empty) and a kit pack carries samples and mappings, no state;
   - **freeze keys**: a frozen target's content key is its subject's hash; the migration's
     keys move it, and `freeze::repair` re-keys it on load (the target stays frozen, its
     render is made again — and `DSP_VERSION` 31 is in every render's key anyway);
   - **bake keys**: a bake is a struck piece's (model 7), keyed by its tuning, ring and gain
     and the `DSP_VERSION`; Spread and Wires reach no struck piece, so neither is in its key
     (test: `spread_and_wires_move_no_bake`); version 27 bakes each piece once more.
5. **Laws without a published number are marked fitted** in the code and the notes, never as
   fact. The tip speaks to a musician: *How far each stroke lands from the last. 0: the same
   spot every time, like a machine; the default: a steady hand; all the way up: a loose,
   sloppy drummer.* Where Spread is idle (a cymbal, a struck drum, a recorded kit) the face
   draws it out of use and says why.
6. **Wires is the jazz kit's snare, measured** (`pulsus_measured_wires.rs`): what the wires
   add to each band and breakpoint is measured on the jazz snare's own source (Virtuosity
   Drums, CC0-1.0, its snares-off strokes read through a local map in
   `tools/tympanum-fit/wires/`; the downloadable kit is unchanged), at four velocities. A
   stroke's energy is the bare head's plus the wires' share `G`: 1 is the table untouched
   (the code does not run — to the bit), 0 snares off (measured). Between, and above 1, the
   laws follow the published direction (Bork, via Fletcher & Rossing §18.13: tighter wires
   answer only stronger strokes and die sooner; looser ones buzz more, longer, darker); their
   numbers are **fitted**, said so in the code and the study. The head's modes are the
   table's in every state.
7. **The studio kit's Wires rests.** Its source has no snares-off strokes, so a transfer was
   tried under a bar written before any fit: predict VSCO 2's snare-off from the jazz pair
   and compare with its real recording. The overall error (7.3 dB) beat the spread between
   adjacent dynamics (9.1 dB), but the 2–4 kHz octave missed by −6.7 dB against a 3 dB bar,
   so it fails (`wires-transfer.json`). The face draws Wires out of use on the studio snare
   and says why; every drum but the jazz snare ignores the control.

## Amendment (2026-12-28, `r51/tympanum-ear`, `DSP_VERSION` 56): Spread by the drum's own modes

The owner listened to decision 1 and 2's Spread, a tilt, and heard no change on the studio kit. This
replaces both (`study.md`, «The bar for the new law» on):

1. **A hit lands part of the way to the measured off-centre spot** (`pulsus_measured_landing.rs`):
   `reach(spread) · u`, `u` uniform in 0…1 from the hit's own seed. Each mode, band and early part
   moves by what the reference's off-centre strokes change there, soft and hard apart.
2. **`reach(s) = s + s²`**: the default 0.24 is 0.30 of the measured distance, 0.62 the measured
   sloppy hand, the top twice the distance. Past the measured spot it is **extrapolated**, not
   measured, and the code says so.
3. **Only the jazz kit's snare and toms hear it** (tables 21–24; all three toms were measured off one
   low tom). The studio kit has no off-centre recording and the transfer failed its bar, so its
   drums, both kicks and the rest ignore Spread and the face says why.
4. Spread 0 is the code before, to the bit; no schema change. The studio groove is `GOLDEN_STILL`
   again at every spread. Songs made on this round's unpublished builds alone hear the difference.
5. **What is heard, measured through the unit**: the top's change passes the hits' own deviation on
   the toms struck hard (2.9 against 1.8 dB, 4.9 against 1.1); on the snare (1.0–1.2 against
   1.2–1.4) and on soft toms it does not. The owner's ear on it is pending.
6. **Wires above 1 on a soft stroke** (his ear: barely heard, not natural): under velocity 90, wholly
   from 45 down, the wires' part leans towards a second real snare's (VSCO 2's: +6.7 dB at 2–4 kHz,
   −1 at 4–8, −6 at 8–16 over the jazz snare's) in place of the fitted level and darkening of
   decision 6; the longer buzz stays. Hard strokes, and everything at 1 or less, keep their bits.

## Consequences

- A new kit's drums are no longer struck on one spot forever; an older song is unchanged to
  the bit, and reaches Spread by raising the slider.
- `DSP_VERSION` 31 (27 on its branch): the studio kit's groove through a unit moves at models 1 and 2 by the
  default scatter (the size in `cantus-dsp/src/lib.rs`'s table); at Spread 0 it is
  `GOLDEN_STILL`, the code before, to the bit; model 3's studio groove does not move.
- Automation or a modulator that an older song aimed at a Tympanum's spread or wires did
  nothing before and acts now: the migration does not touch them (none is known to exist —
  the controls looked normal until round 51 — and removing a user's lane is worse than the
  rare change).
- The struck drums (model 7) take neither knob. What it would take is in the study.
- A Wires value stored on any piece but the jazz snare is kept and does nothing; the face
  says so.

## What the tests hold

- `cantus-dsp` `spread_scatters_a_drums_landing_by_its_seed_and_nothing_else`: 0 (and below)
  is the tilt's hit to the bit; one seed, one landing; two seeds, two; a cymbal and a hat
  never; the landing clamped to the head.
- `cantus-dsp` `wires_move_the_jazz_snare_and_nothing_else`: 1 is the table to the bit; 0 is
  the bare head (highs down 10 dB and more, the head's lows within 3 dB); looser, more highs;
  tighter, a soft stroke loses its buzz before a hard one; every other table never moves.
- `cantus-engine` `wires_move_the_jazz_snare_alone`: through the unit, the jazz kit's snare
  moves with Wires and the studio kit's does not.
- `cantus-engine` `each_model_s_groove_through_a_unit_is_pinned` (still = the code before;
  default = the same since the amendment), `spread_scatters_the_jazz_drums_and_nothing_else`,
  `spread_and_wires_move_no_bake`, `every_new_key_at_its_default_touches_no_sample`.
- `cantus-core` `a_tympanum_preset_from_before_spread_plays_as_it_was_saved` and the kinds'
  write-and-read-back round trip.
- `cantus-project` `schema_110_leaves_an_older_tympanum_unscattered_and_its_wires_plain`
  (an older song's kits, the rest of the song, the frozen keys; the v110 fixture keeps what
  it set).
- `cantus-ui` `a_control_the_engine_does_not_hear_says_so_on_the_help_line` (Spread live on the
  jazz snare and toms and idle elsewhere; Wires live on the jazz snare and
  idle elsewhere; both locales).
