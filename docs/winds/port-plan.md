# The saxophone in the engine: the port plan

The modal saxophone (`tools/soundlab/subjects/winds-sax/modal_sax.py`, `LATEST` = v15 when this
plan was written, v20 since round 4: section 8) is a Python reference. The owner rated its v12
5/5 on every note he rated, and could not tell it from the real take in four folders of six
(analysis section 8). He asked for it to be moved into the engine.
This plan says what moves, what is computed before the note and what runs per sample,
what it costs, which controls it has and how each is tested, which gates it passes, and which
data needs a licence before it ships. No Rust has been written. This is the brief for the builder
who writes it.

## 1. What the reference is

One note is three stages.

1. **The bore**, per fingering. It is a conical horn of transfer matrices with Keefe's tone holes
   and a register hole (`Horn`). Its input impedance, taken from 10 Hz to 12 kHz, is fitted as
   modes under 5 kHz plus a resistive term (`modes`): w, Q, C per mode, and d. Alto has 12-26
   modes, tenor 22-35. The modes are then voiced toward the note's harmonic series under
   `voice_top` (`Voice.voiced`).
2. **The reed loop** at 96 kHz (`loop`). Kergomard's dimensionless beating reed: a second-order
   reed driven by the past pressure, the flow from the Bernoulli quadratic (solved in closed
   form), the pressure from the modes as bilinear biquads in parallel. It is decimated by 2
   (`resample_poly`).
3. **The radiation** at 48 kHz. An 8192-tap FIR from the mouthpiece pressure to the bell and the
   open holes (`Voice.ir`). Into it are folded the static tilt per dynamic and the calibration
   curve per dynamic class (`modal_sax_eq-<version>.json`). Above the note's fundamental, a tilt
   that moves with the breath (`tilt_law`, `vib_tilt`) is applied as 7 octave bands at most, each
   band's gain varying in time (`tilt_bands`).

The player (`controls`) supplies the arrays the loop reads:

- the mouth pressure gamma: the tongued attack with its overshoot, the release `taper_tail`, the
  pink wander;
- the embouchure zeta;
- the flow noise (turbulence; «Aire» scales it);
- the tongue's opening;
- the modes' detune: fluctuation, flutter, jitter, vibrato, glide;
- the breath that the level and the colour follow.

## 2. Precomputed, and what runs per sample

| | when | what |
|---|---|---|
| bore modes w, Q, C, d per fingering and instrument | **build time**, a generated data file (MODELLING M31) | `Horn.walk` + `modes`, then `voiced` and v15's `first_db` applied. About 60 notes × 35 modes × 3 numbers |
| radiation FIR per note | **build time**, or at load from the stored H | 8192 taps at 48 kHz, 32 KB per note in f32. The truncation must be measured: the shortest length that keeps every band within 0.5 JND of the full one on the matched tables |
| calibration EQ per dynamic class | **build time**, folded into the FIR per (note, class): loud, mid, soft, pp | four FIRs per note, about 8 MB for both instruments. The alternative is one FIR per note plus a short minimum-phase EQ per class; the curves are third-octave smooth, so 128-256 taps or 4-6 biquads should do, measured against the folded FIR |
| tuning per (instrument, note, dynamic) | **build time**, an offline search | the mode scale, the gamma scale from `GAMMA_TRIES`, and the residual cents. The Python does this per render, with up to ten trial renders and a varispeed afterwards. The engine has no varispeed: the residual is folded into the mode scale and the search repeated on the full-length render until within 0.5 cent |
| gamma's safe window per note | **build time** | the lowest and highest gamma at which the note sounds in its octave for a whole 3 s note (G8). Breath and velocity map into this window and are clamped there, because a reed pushed past it jumps an octave (M38) |
| noise and fluctuation generators | **per sample**, streaming | pink noise by a Voss-McCartney or Kellet filter, band noise by Butterworth band-passes. The Python draws them by FFT, so the engine cannot match it bit for bit. Gate them statistically: spectrum and level within 0.5 dB a band |
| reed loop, modes | **per sample at 96 kHz** | the core, below |
| detune | **every 32 samples** | the biquads recomputed from w × detune: one `cantus_dsp::math::tan` per mode. Or linearised: the coefficients' derivative in w, exact to 1e-6 at ±30 cents |
| decimation 96 to 48 kHz | **per sample** | a half-band FIR (the Python uses `resample_poly`'s Kaiser design). Fix its length by the alias floor, below -100 dB under 20 kHz |
| radiation + EQ convolution | **per block** | non-uniform partitioned convolution (a short head for zero latency, longer partitions behind). The moving tilt is a few gains on top of it, below |
| moving tilt | **per block, slow** | the 7 octave bands' gains (`ds × L` dB) change at 8 Hz and slower (`law_hi`), and the vibrato's at 4.85 Hz. Option A is 7 band convolutions, 7× the cost, the Python's way. Option B is one convolution followed by a complementary 7-band filter bank with smoothed gains. B is the plan, measured against A within 0.3 dB a band; at ds = 0 the bank must sum to a pure delay |

### The loop, per sample

For each mode: `pn = b0·u + b2·u2 − a1·p1 − a2·p2`, and W shares the `a1·p1 + a2·p2` term. Then one
square root, and the reed's three-term update with its stop at the lay. The modes are
independent within a sample, so they vectorise (f64 ×4 on AVX2). The samples are serially
dependent. Run in **f64**: the poles of a Q-30 mode at 100 Hz sit 3e-3 from the unit circle at
96 kHz, and f32 coefficients move them by a large share of that distance. Check it with a null
test against the Python at f64. Like the Python, the flow's closed form takes the root of the
quadratic that avoids cancellation, on both signs of `g − W`.

## 3. The CPU budget per voice

Operation counts (35 modes, the tenor's worst):

- **loop**: about 8 flops per mode + 30 → about 310 flops a sample × 96 000 ≈ 30 Mflop/s. With 4-wide
  f64 and the serial chain (sqrt about 20 cycles), about 100 cycles a sample ≈ 10 Mcycles/s,
  **about 0.3 % of one 3 GHz core**.
- **radiation**: 8192 taps partitioned at 128 ≈ 0.5-1 kflop per output sample at 48 kHz ≈ 25-50
  Mflop/s, **about 0.5-1 %**. Measured truncation (section 2) may halve it.
- **the rest** (noises, decimation, the band bank, the detune every 32): **about 0.2 %**.

**Budget: 1.5 % of one core per sounding voice at 48 kHz**, measured in `cantus-engine`'s CPU
tests as a ratio to a reference timed beside it, never as a fixed share (RELEASING L3). A
saxophone is monophonic. A section of four plus release tails is 8 voices, 12 %, spread over the
pool. The Python reference loops per sample in the interpreter and is far slower than real time, so
it says nothing about the engine's cost. The budget can only be confirmed in Rust.

## 4. Controls, defaults and their null tests

Every control at its default touches no sample, to the bit (CLAUDE.md). For each, the test
renders the note with the control absent and with the control at its default and compares the
bits.

| control | default | range | what it moves | null test |
|---|---|---|---|---|
| **Aire** (breath noise) | 0 dB | 0 to +12 dB | the flow noise in the reed channel | at 0 the multiply is skipped. The Python holds it (`test_winds_modal.Aire`: equal arrays; at +12 dB the noise between partials rises by more than 6 dB, measured +10.6) |
| **Vibrato** depth, rate | 0 cents, 4.85 Hz | 0-40 cents, 3-7 Hz | the modes' detune and the moving tilt (`vib_tilt` −1.6) | depth 0 gives `detune` None and no tilt term (the Python's own branch) |
| **Breath** (CC2 / CC11, else velocity) | the dynamic's gamma | the note's safe window | gamma, the breath that the level and the colour follow, the EQ class | no null: it is the performance. It must never leave the window (G8 on a sweep) |
| **Release** shape | `taper_tail` 0.35 s | fixed | — | (none: not a user control) |
| **Tuning** | A440, the song's tuning (ADR on micro-tuning) | ±100 cents | the modes' scale | 0 cents gives the stored scale, to the bit |

Not user controls but voice constants, each in the generated data with its provenance: `voicing`
0.7 with `voice_top` (v11), `first_db` 1.3 dB (v15), the tilts and the EQ curves.

Things the reference does not have yet, which the port should name rather than invent:

- **legato**: a fingering change while the reed sounds. The modes would be cross-faded or
  switched, and whether the reed keeps its octave through the change must be measured (G8 on a
  legato phrase);
- **growl**;
- **subtone**;
- **the altissimo**.

## 5. Gates before it is called done

- **The Python is the reference.** A Rust render with the same noise seeds replaced by the
  streaming generators must read within the spread between two real takes on every matched
  table (`deep.py index` + `tables.sh` on the Rust renders, imported as a model). Its ratio must
  not move by more than 0.05 from the Python's. Its battery (`lab.py listen`) must flag nothing
  the Python's does not.
- **G8**: every note at every dynamic, and a breath sweep across each note's window, sounds its
  note in its octave for its whole length (`octave.sounds_throughout`). The lost alto E5 pp
  (`CANNOT`) stays named, not hidden.
- **G9**: the attack rise per register and dynamic, against the matched takes (`lab.py listen`).
  The low ff notes are the known weak point (analysis section 8).
- **M1**: every estimator the gates use is pinned on synthetic signals (`test_battery.py`,
  `test_winds_modal.py`).
- **M27**: the owner's page is verified in headless Chrome.
- **M33**: a change to the bore or the reed invalidates the calibration EQ. The EQ is
  regenerated by `calibrate-ex` from the new renders, never carried over.
- **CLAUDE.md's engine tests**:
  - block-size independence at tolerance 0 (the loop is per sample and the convolution must not
    depend on the host's block);
  - offline equals real time;
  - parallel equals serial;
  - no allocation on the audio thread (`rt_memory.rs`): the FIRs and the mode tables are loaded
    before the note;
  - every transcendental through `cantus_dsp::math`;
  - a golden render per instrument with a `DSP_VERSION` bump.
- **The owner's ear**, on `tools/listen/`'s page, with the Rust renders beside the Python's and
  the real takes (M47). Until he has listened, nothing is called done by ear.

## 6. Data and its licences

| data | used for | licence | what shipping needs |
|---|---|---|---|
| UNSW tenor impedance (Chen, Smith & Wolfe 2009, the Music Acoustics site) | v11's `voice_top` (where the measured resonances stop being harmonic: 1 014 / 760 Hz) and v15's `first_db` (the measured second peak against the first) | **no licence stated** | **ask the authors' terms before any number derived from it ships.** Until they answer, the engine ships with `voice_top` and `first_db` as named stand-ins, or without them. The fallback is v10's colour with v12's calibration, and the difference on the matched tables must be measured before the choice |
| TinySOL (Cella et al., IRCAM) | the calibration EQ, the attack and pp readings | CC BY 4.0 | the credit in the instrument's About and in THIRD-PARTY-NOTICES (ADR 0042) |
| Good-sounds (MTG-UPF) | held-out judge only (gs-alto-raul, gs-tenor-raul) and calibration for the other players | CC BY 4.0 | the credit, as above |
| Iowa MIS 1997 (University of Iowa EMS) | held-out judge (iowa-alto-1997) | free use, no restriction | the credit, by courtesy |
| Karoryfer Weresax, VCSL (Versilian), SaxTimbre (INESC TEC) | the calibration EQ | CC0 | none (credit by courtesy) |
| STK Saxofony | the old baseline only, not shipped | STK's MIT-style licence | nothing: it is not in the engine |

No recording ships. What ships are numbers derived from them: the EQ curves, the tilts and the
tuning tables. A derived number counts as an adaptation, which is why the CC BY sets need
credit. The geometry of the horn is the model's own.

## 7. The order of the work

1. The generated data file: modes, FIRs and EQ per class, tuning and gamma windows. Python
   writes it; `rustfmt` follows.
2. The loop and the decimation in `cantus-dsp`, against the Python on `radiate=False` renders:
   the same gamma and zeta arrays fed in, the output within 1e-9 at f64.
3. The convolution and the band bank, against the Python's FIR on the same input.
4. The player's controls as streaming generators, gated statistically.
5. The instrument in the engine, the null and block tests, the golden.
6. The gates of section 5 and the owner's page.

## 8. Round 4: what changes for Halitus (v15 to v20)

The engine's Halitus is v15 with a register guard and its own breath table
(`docs/round51/sax.md`). The owner judged it on 19 December and asked for another round of sound
first; the reference is now v20 (analysis section 9). Each step, what moves in Rust, and its
test:

| step | what moves | where in the Python | the engine's test |
|---|---|---|---|
| v16 | the shimmer stage is removed (`shimmer_db` 0); jitter 0.4 → 0.2 cents; a turbulence trim per (instrument, dynamic, note): alto f and ff −6 dB from MIDI 66 up, fading linearly to 0 at 61, interpolated over the continuous dynamic as the other per-dynamic tables are | `synth`: `noise_trim_db`, after `first_db` | the noise between the partials per band (`lab.py listen`'s AIR readings) within the Python's |
| v17 | the breath's wander: 0.5 % deep (was 2 %) and low-passed at 3 Hz; the pitch's wander low-passed at 3 Hz; the embouchure's (zeta) wander 6 % (was 2 %), **not** low-passed. The Python filters forwards and backwards (2nd-order Butterworth, `sosfiltfilt`); a streaming generator uses a causal 4th-order Butterworth at 3 Hz on the same pink and is gated statistically | `controls`: `slow()`, `fluct_lp`, `fluct_lp_on` | level and colour motion by rate (`m:grain`, `m:colour`) within 0.5 JND of the Python's, and the level spectrum within 0.5 dB a band (section 2's rule) |
| v18 | **the reed loop's signature changes**: a `push` per sample added to the reed's forcing only (`g + push` in the reed update, not in the flow), `push = 2.0 · (1 − opening)` from the tongue's opening ramp (`tongue_open_ms` 4), so it is also re-applied at each re-tonguing; 0 at mf and below, 2.0 at f and ff (interpolate on the dynamic). And the low alto's accent: the breath that the level follows is multiplied by `1 + (10^(3/20) − 1) · e^(−t/50 ms)` from the tongue's release, for alto f/ff, full at MIDI ≤ 58, fading linearly to 0 at 61 | `loop(..., push)`, `synth`: `tongue_push`, `accent_low` | the loop against the Python at f64 within 1e-9 (section 7 step 2) with the push array fed in; G9 with the peak (`atk peak re steady`, BLUNT) on the low alto f/ff |
| v19 | the alto's loud-class EQ curve: regenerate the FIRs from `modal_sax_eq-v19.json` with `emit_halitus.py` (only `alto.by_class.loud` changed) | `eq="v19"` | the golden moves; the matched tables within 0.05 of the Python's |
| v20 | a slow drift on the breath the level and the colour follow: unit-rms noise low-passed at 0.15 Hz, 0.25 dB rms, **not** on gamma. The Python draws it at 100 Hz and interpolates; the engine runs a one-pole pair at the control rate | `controls`: `drift_db`, `drift_hz` | level |slope| over the steady part and the 0.5-2 Hz level power within the Python's spread over seeds |

**The breath table and the guard must be tuned again.** v18's push changes where each note's
breath window lies: without the guard, tenor B-flat 2 ff now loses its ×0.94 row (G8 window test,
analysis 9.4) and tenor D3 f gains two cells. Re-run the 16-seed breath search with the guard on
after v18 is in, and keep the guard's acts per note at two or fewer.

**What does not move:** the bore and its modes (`first_db`, `voice_top`), the radiation FIRs
except the alto's loud class, the release, the vibrato and «Aire» (its null test holds on v20).

**Licences:** the UNSW-derived constants stay where they were (v11's `voice_top`, v15's
`first_db`, section 6). v19's curve is derived from Iowa MIS 1997 (free use; credit by
courtesy), which also makes Iowa no longer a held-out judge for the alto's loud colour.
