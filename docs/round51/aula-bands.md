# Aula's built-in responses, measured band by band (round 51)

First a measurement, then a change (**built: proposals 1 and 2, `DSP_VERSION` 30** (26 on its branch) — see
*Built* at the end). The Aula face drew the shaped response's lows and highs, and that
showed the concert hall's highs lasting about as long as its lows. Real halls lose
their highs sooner, through air and the audience. This note measures every built-in
response the way ISO 3382 measures a room and sets the figures beside published
references. It ends with a proposal. **Nothing in the DSP has changed:** each fix below
changes the sound, so it needs a `DSP_VERSION` bump, new goldens and before/after clips for
the owner's ear.

## How it was measured

`cargo run -p cantus-dsp --example aula_bands` (in `crates/cantus-dsp/examples/aula_bands.rs`).

- **What is measured:** each of the 15 built-in responses, shaped exactly as it plays
  (`aula_shape::shape`, the unit's defaults, at 48 kHz). The insert's starting preset only
  sets `ir`, pre-delay, mix and level, so the shape is the default one.
- **Damping:** measured at 0 % (the default), 45 % (the face's demo value) and 100 %.
- **Bands:** octave bands from 125 Hz to 8 kHz. Each is a Butterworth band-pass: fourth
  order on each side at fc/√2 and fc·√2.
- **Decay curve:** Schroeder's backward integral of the band's energy, with every path of a
  true-stereo response summed.
- **RT60 (T30):** a least-squares line from −5 to −35 dB, extrapolated to −60 dB
  (ISO 3382-1:2009 §5.3 and Annex A).
- **The three ratios:**
  - **mid** = mean of the 500 Hz and 1 kHz bands;
  - **BR** (bass ratio) = (RT125 + RT250) / (RT500 + RT1k) (Beranek);
  - **2k/mid** and **4k/mid** as the brief asked.

## The figures (RT60 in seconds)

| response | damp | 125 | 250 | 500 | 1k | 2k | 4k | 8k | BR | 2k/mid | 4k/mid |
|---|---|---|---|---|---|---|---|---|---|---|---|
| studio | 0 % | 0.43 | 0.42 | 0.42 | 0.41 | 0.39 | 0.38 | 0.35 | 1.01 | 0.94 | 0.92 |
| studio | 45 % | 0.43 | 0.42 | 0.42 | 0.40 | 0.37 | 0.35 | 0.30 | 1.03 | 0.91 | 0.86 |
| studio | 100 % | 0.42 | 0.41 | 0.41 | 0.39 | 0.36 | 0.32 | 0.26 | 1.04 | 0.89 | 0.80 |
| small | 0 % | 0.29 | 0.28 | 0.28 | 0.26 | 0.25 | 0.24 | 0.22 | 1.05 | 0.95 | 0.90 |
| small | 45 % | 0.28 | 0.27 | 0.28 | 0.25 | 0.24 | 0.22 | 0.19 | 1.06 | 0.92 | 0.85 |
| small | 100 % | 0.28 | 0.27 | 0.27 | 0.25 | 0.23 | 0.21 | 0.17 | 1.07 | 0.89 | 0.80 |
| wood | 0 % | 0.66 | 0.66 | 0.63 | 0.59 | 0.57 | 0.54 | 0.50 | 1.09 | 0.94 | 0.89 |
| wood | 45 % | 0.66 | 0.66 | 0.62 | 0.58 | 0.55 | 0.50 | 0.43 | 1.10 | 0.91 | 0.84 |
| wood | 100 % | 0.66 | 0.65 | 0.61 | 0.56 | 0.52 | 0.46 | 0.37 | 1.12 | 0.89 | 0.79 |
| live | 0 % | 0.98 | 0.94 | 0.96 | 0.92 | 0.90 | 0.86 | 0.79 | 1.02 | 0.96 | 0.91 |
| live | 45 % | 0.98 | 0.93 | 0.95 | 0.89 | 0.85 | 0.78 | 0.67 | 1.04 | 0.93 | 0.85 |
| live | 100 % | 0.97 | 0.92 | 0.93 | 0.87 | 0.81 | 0.71 | 0.58 | 1.05 | 0.90 | 0.79 |
| ambience | 0 % | 0.25 | 0.23 | 0.23 | 0.23 | 0.22 | 0.21 | 0.19 | 1.03 | 0.97 | 0.91 |
| ambience | 45 % | 0.24 | 0.22 | 0.22 | 0.23 | 0.21 | 0.19 | 0.17 | 1.04 | 0.95 | 0.86 |
| ambience | 100 % | 0.24 | 0.22 | 0.22 | 0.22 | 0.20 | 0.18 | 0.14 | 1.06 | 0.92 | 0.82 |
| chamber | 0 % | 1.41 | 1.37 | 1.35 | 1.33 | 1.29 | 1.23 | 1.13 | 1.04 | 0.96 | 0.92 |
| chamber | 45 % | 1.40 | 1.36 | 1.33 | 1.29 | 1.22 | 1.12 | 0.96 | 1.05 | 0.93 | 0.85 |
| chamber | 100 % | 1.40 | 1.35 | 1.30 | 1.25 | 1.16 | 1.01 | 0.82 | 1.07 | 0.90 | 0.79 |
| stone | 0 % | 1.93 | 1.90 | 1.84 | 1.79 | 1.77 | 1.70 | 1.59 | 1.05 | 0.97 | 0.93 |
| stone | 45 % | 1.93 | 1.88 | 1.82 | 1.74 | 1.68 | 1.54 | 1.35 | 1.07 | 0.94 | 0.86 |
| stone | 100 % | 1.92 | 1.87 | 1.78 | 1.69 | 1.58 | 1.40 | 1.16 | 1.09 | 0.91 | 0.80 |
| concert | 0 % | 2.58 | 2.48 | 2.39 | 2.31 | 2.24 | 2.13 | 1.94 | 1.08 | 0.95 | 0.91 |
| concert | 45 % | 2.57 | 2.47 | 2.36 | 2.25 | 2.13 | 1.95 | 1.66 | 1.09 | 0.92 | 0.85 |
| concert | 100 % | 2.56 | 2.45 | 2.32 | 2.19 | 2.02 | 1.78 | 1.42 | 1.11 | 0.90 | 0.79 |
| large | 0 % | 3.43 | 3.33 | 3.18 | 3.10 | 3.01 | 2.87 | 2.62 | 1.08 | 0.96 | 0.91 |
| large | 45 % | 3.42 | 3.30 | 3.14 | 3.02 | 2.86 | 2.62 | 2.23 | 1.09 | 0.93 | 0.85 |
| large | 100 % | 3.41 | 3.27 | 3.09 | 2.93 | 2.71 | 2.38 | 1.91 | 1.11 | 0.90 | 0.79 |
| cathedral | 0 % | 7.09 | 6.77 | 6.44 | 6.26 | 6.12 | 5.85 | 5.32 | 1.09 | 0.96 | 0.92 |
| cathedral | 45 % | 7.06 | 6.72 | 6.36 | 6.11 | 5.84 | 5.34 | 4.50 | 1.11 | 0.94 | 0.86 |
| cathedral | 100 % | 7.03 | 6.67 | 6.26 | 5.93 | 5.53 | 4.86 | 3.85 | 1.12 | 0.91 | 0.80 |
| plate | 0 % | 1.63 | 1.72 | 1.79 | 1.78 | 1.76 | 1.70 | 1.66 | 0.94 | 0.98 | 0.95 |
| plate | 45 % | 1.63 | 1.71 | 1.77 | 1.73 | 1.67 | 1.54 | 1.39 | 0.95 | 0.95 | 0.88 |
| plate | 100 % | 1.62 | 1.69 | 1.74 | 1.68 | 1.57 | 1.39 | 1.17 | 0.97 | 0.92 | 0.81 |
| vocal | 0 % | 1.08 | 1.12 | 1.17 | 1.18 | 1.15 | 1.12 | 1.08 | 0.94 | 0.98 | 0.96 |
| vocal | 45 % | 1.07 | 1.12 | 1.15 | 1.15 | 1.09 | 1.02 | 0.91 | 0.95 | 0.95 | 0.89 |
| vocal | 100 % | 1.07 | 1.11 | 1.13 | 1.11 | 1.03 | 0.92 | 0.77 | 0.97 | 0.92 | 0.82 |
| dark | 0 % | 2.51 | 2.49 | 2.51 | 2.50 | 2.48 | 2.40 | 2.21 | 1.00 | 0.99 | 0.96 |
| dark | 45 % | 2.50 | 2.47 | 2.48 | 2.43 | 2.35 | 2.17 | 1.82 | 1.01 | 0.96 | 0.88 |
| dark | 100 % | 2.49 | 2.45 | 2.43 | 2.35 | 2.21 | 1.96 | 1.52 | 1.03 | 0.93 | 0.82 |
| spring | 0 % | 1.81 | 1.79 | 1.73 | 1.55 | 1.22 | 0.79 | 0.41 | 1.10 | 0.75 | 0.48 |
| spring | 45 % | 1.81 | 1.78 | 1.70 | 1.52 | 1.19 | 0.77 | 0.40 | 1.11 | 0.74 | 0.48 |
| spring | 100 % | 1.80 | 1.76 | 1.68 | 1.48 | 1.15 | 0.73 | 0.38 | 1.13 | 0.73 | 0.46 |
| long_spring | 0 % | 3.21 | 3.16 | 3.02 | 2.67 | 2.05 | 1.27 | 0.62 | 1.12 | 0.72 | 0.45 |
| long_spring | 45 % | 3.20 | 3.14 | 2.98 | 2.62 | 2.00 | 1.23 | 0.60 | 1.13 | 0.72 | 0.44 |
| long_spring | 100 % | 3.18 | 3.11 | 2.94 | 2.56 | 1.94 | 1.18 | 0.58 | 1.14 | 0.70 | 0.43 |

## What the generator meant, and why it does not show

`aula_gen` splits each room's late field into three parts at **300 Hz** and **3 kHz** and
decays each at its own RT60, `rt = [low, mid, high]`. The concert hall asks for
`[2.6, 2.2, 1.4]`, so its highs are meant to last 0.64 of its mids. The measurement shows
4 kHz at 2.13 s and 8 kHz at 1.94 s instead.

The split uses one-pole filters, which fall at only 6 dB per octave. The slow-decaying mid
part therefore still carries a lot of energy at 4–8 kHz. Once the fast "high" part has
died away, that mid energy is what remains, and T30 follows whatever decays slowest. The
intended high-band RT never reaches the measured decay.

The same leak flattens the lows. The concert hall's bass ratio comes out at 1.08, although
its `rt` asks for 2.6/2.2.

## Beside the references

**Air absorption alone.** ISO 9613-1:1993 gives the air's attenuation (equations of §6, at
20 °C, 50 % RH, 101.325 kPa). At the speed of sound, c = 343.2 m/s, that becomes an extra
fall in dB per second. It applies to *every* room and does not depend on the room's
volume:

| octave | 125 | 250 | 500 | 1k | 2k | 4k | 8k |
|---|---|---|---|---|---|---|---|
| dB/km | 0.44 | 1.31 | 2.73 | 4.66 | 9.89 | 29.7 | 105 |
| dB/s | 0.15 | 0.45 | 0.94 | 1.60 | 3.39 | 10.2 | 36.1 |

Take a response whose surfaces decay at the same rate at every frequency, and add only the
air. The ratios follow from its mid RT alone:

| response (mid RT) | 2k/mid | 4k/mid | 8k/mid |
|---|---|---|---|
| studio (0.42 s) | 0.99 | 0.94 | 0.81 |
| live (0.94 s) | 0.97 | 0.88 | 0.65 |
| chamber (1.34 s) | 0.95 | 0.83 | 0.56 |
| stone (1.82 s) | 0.94 | 0.79 | 0.49 |
| concert (2.35 s) | 0.92 | 0.74 | 0.42 |
| large (3.14 s) | 0.90 | 0.68 | 0.35 |
| cathedral (6.35 s) | 0.82 | 0.51 | 0.21 |

**Halls (Beranek, *Concert Halls and Opera Houses: Music, Acoustics, and Architecture*, 2nd
ed., Springer 2004).**
- **Bass ratio:** 1.1–1.25 for halls whose mid RT is above about 1.8 s.
- **Treble:** RT(2k) about 0.85–0.95 of mid, and RT(4k) about 0.70–0.85. These are the
  ranges the brief quoted from Beranek; the page reference is still to be added before this
  is cited outside the team.
- These ranges agree with the air-only column above, plus a little absorption from the seats
  and audience.

**Rooms and chambers.**
- **Small studio rooms:** EBU Tech 3276 (listening conditions for the assessment of sound
  programme material) asks for an RT close to flat from 200 Hz to 4 kHz, within a narrow
  tolerance.
- **Chambers:** an echo chamber is a hard, bare room, so its highs fall by air, as in the
  table above.
- **Method:** ISO 3382-2:2008 is the measurement method for ordinary rooms.

**Plates.**
- The EMT 140's documentation states the decay time the damper sets. I have no published
  octave-band RT data for the EMT 140 at hand, so I cannot set a numeric target here.
- What the plate literature describes is losses that rise with frequency: thermoelastic and
  radiation damping. See Bilbao, "A digital plate reverberation algorithm", *J. Audio Eng.
  Soc.* 55(3), 2007; and Arcas & Chaigne, "On the quality of plate reverberation", *Applied
  Acoustics* 71(2), 2010.
- Plate decay should therefore fall somewhat at the top. The figures for that are to be
  verified against those papers before any change.

**Springs.** Spring tanks are dispersive and band-limited to a few kHz (Parker & Bilbao,
"Spring reverberation: a physical perspective", DAFx-09, 2009). Strongly falling highs are
expected.

## What is off

| response | finding |
|---|---|
| concert, large | BR 1.08 is just under 1.1–1.25. 2k/mid 0.95–0.96 sits at the top of the range. 4k/mid 0.91 is over 0.70–0.85, and 8k (0.83 of mid) is about double the air's 0.42/0.35. **Off at the top.** |
| cathedral | 4k/mid 0.92 and 8k/mid 0.85, where the air alone gives 0.51 and 0.21. **The furthest off**: a 6-second stone space keeps its highs as long as its mids. |
| chamber, stone | 4k/mid 0.92–0.93 against the air's 0.79–0.83; 8k/mid 0.85–0.87 against 0.49–0.56. **Off at the top.** |
| live, wood | 4k/mid 0.89–0.91 against the air's 0.88–0.92, which is right. 8k/mid 0.84–0.86 against 0.65–0.74, a little long. Mild. |
| studio, small, ambience | 0.9 and over at 4k: right for small rooms (EBU 3276, and the air barely acts in 0.25–0.4 s). **Fine.** |
| plate, vocal, dark | Flat to 8 kHz; BR 0.94–1.00. Plausible for a plate, but a slight fall at the top is likely real. **Check against the sources before changing.** |
| spring, long spring | Steep fall, band-limited. **Fine.** |

**Damping today** moves the figures toward the references: at 100 %, concert reaches
4k/mid 0.79 and 2k/mid 0.90. It does not model air, though:

- **It scales with the response's length, not with time.** The 48 dB at 12 kHz is reached
  by *the response's end*. In dB per second it is about fifteen times stronger in a 0.4 s studio
  than in a 6.4 s cathedral, the reverse of what air does.
- **It cannot reach a hall's 8 kHz.** At 100 % the concert hall's 8k/mid is 0.61; the air
  gives 0.42.

## Proposal (for the coordinator's decision)

1. **Put the air into the generator** for the rooms, chambers and halls; not the plates or
   springs, which have no air path.
   - Apply ISO 9613-1's α(f)·c (20 °C, 50 % RH) to the late field by absolute time, in
     dB/s per frequency.
   - The simplest way is the short-frame filter `aula_shape::damp` already runs, but with
     gain 10^(−α(f)·c·t/20) and t in seconds, applied at generation.
   - Expected with today's `rt` values:
     - concert 2k/mid ≈ 0.90 and 4k/mid ≈ 0.75;
     - chambers 4k ≈ 0.80;
     - cathedral 4k ≈ 0.55 and 8k ≈ 0.25;
     - small rooms barely change.
2. **Make the generator's split steeper**: Linkwitz–Riley, fourth order, at 300 Hz and
   3 kHz. Each part's `rt` then is what its octaves measure.
   - Then retune `rt` toward Beranek's bass ratio: concert `[2.8, 2.2, 2.1]`, large
     `[3.7, 3.0, 2.8]`, so BR ≈ 1.15.
   - Let the third value mean surface and seat absorption only, since the air now comes
     from item 1.
3. **Keep Damping's default at 0 %.** Once the air is built in, the rooms are right at
   rest, and Damping stays a creative darkening on top.
   - Optionally, make its law absolute in time ("more air"), so one setting darkens a room
     and a hall alike per second.
   - That changes how existing projects that use Damping sound, so it belongs in the same
     `DSP_VERSION` bump with clips, or it is left as it is.
4. **Plates:** no change until the EMT 140 or plate-literature figures are checked. If they
   confirm a fall, give the plates a gentle frequency-dependent loss, about 0.8 at 4k and
   0.6 at 8k (targets to confirm).
5. **Springs and small rooms:** no change.

**Each change** comes with:
- a `DSP_VERSION` bump;
- Aula's goldens regenerated, with the measured size of the change (`CANTUS_GOLDEN_DUMP`);
- this table re-run beside the targets;
- before/after clips of the same dry phrase through concert, stone, cathedral and plate for
  the owner's ear.

## Built (`DSP_VERSION` 30, 26 on its branch)

The coordinator approved proposals 1 and 2; Damping keeps its law and its 0 % default, and
the plates, springs and small rooms are left alone.

**What changed in `aula_gen`:**
- **Which responses:** wood, live, chamber, stone, concert, large and cathedral are now
  `aired`. Studio, small, ambience, the plates and the springs still run the first generator
  to the bit; `aula_bands --compare` asserts it.
- **The split:** the late field of an aired room is one noise draw split by fourth-order
  Linkwitz–Riley filters at 300 Hz and 3 kHz (`late_steep`), each band with its own decay.
- **The air:** ISO 9613-1 (§6 equations, 20 °C, 50 % RH, `air_db_per_s`) is applied to the
  whole response by absolute time, in short frames: every frequency falls by α(f)·c dB per
  second. A test holds the coefficients to the standard's Table 1 within 2 %.
- **New `rt` values** (they now mean the surfaces' and seats' share):

  | response | `rt` before | `rt` after |
  |---|---|---|
  | wood | [0.7, 0.55, 0.35] | [0.7, 0.62, 0.6] |
  | live | [1.0, 0.9, 0.6] | [1.0, 0.94, 0.92] |
  | chamber | [1.4, 1.3, 0.9] | [1.55, 1.36, 1.3] |
  | stone | [1.9, 1.8, 1.4] | [2.15, 1.89, 1.82] |
  | concert | [2.6, 2.2, 1.4] | [2.95, 2.47, 2.35] |
  | large | [3.4, 3.0, 2.0] | [3.95, 3.37, 3.2] |
  | cathedral | [7.0, 6.0, 3.5] | [7.9, 7.33, 7.0] |

- **The middle stays where it was:** each hall's mid RT as heard is unchanged — concert
  2.35 → 2.38 s, large 3.14 → 3.18, cathedral 6.35 → 6.35, stone 1.82 → 1.83. The editor
  now prints that heard value (`Factory::heard_rt`) beside each name.
- **Level:** loudness normalisation is by white noise. The air takes the top octaves, where
  white noise has most of its energy, so the aired rooms came out of that normalisation
  louder on music (pink noise, K-weighted): wood +1.35, live +2.02, chamber +2.42,
  stone +2.97, concert +3.28, large +3.76, cathedral +4.20 dB.
  - Each gets that much back as `trim_db`, applied after the normalisation:
    `aula::prepare_at`, the engine's store and its preview, and Tympanum's Hall room.
  - Their loudness on pink noise is now the same as before, to ±0.01 dB.
  - On the drum phrase at mix 40 %, the whole clip came out about 1 dB louder (more low
    end).

**Measured after** (T30, Damping 0 %):

| response | 125 | 250 | 500 | 1k | 2k | 4k | 8k | BR | 2k/mid | 4k/mid | 8k/mid |
|---|---|---|---|---|---|---|---|---|---|---|---|
| wood | 0.67 | 0.66 | 0.62 | 0.60 | 0.59 | 0.55 | 0.46 | 1.08 | 0.96 | 0.90 | 0.76 |
| live | 0.99 | 0.94 | 0.95 | 0.91 | 0.87 | 0.79 | 0.64 | 1.04 | 0.94 | 0.85 | 0.69 |
| chamber | 1.55 | 1.46 | 1.36 | 1.32 | 1.24 | 1.08 | 0.83 | 1.13 | 0.92 | 0.81 | 0.62 |
| stone | 2.15 | 2.07 | 1.88 | 1.77 | 1.67 | 1.43 | 1.06 | 1.16 | 0.92 | 0.79 | 0.58 |
| concert | 2.95 | 2.72 | 2.45 | 2.31 | 2.12 | 1.78 | 1.28 | 1.19 | 0.89 | 0.75 | 0.54 |
| large | 3.93 | 3.70 | 3.29 | 3.07 | 2.78 | 2.27 | 1.57 | 1.20 | 0.87 | 0.71 | 0.49 |
| cathedral | 7.82 | 7.29 | 6.60 | 6.09 | 5.28 | 3.96 | 2.46 | 1.19 | 0.83 | 0.62 | 0.39 |

**Against the references:**
- **Concert and large hall:** bass ratio 1.19–1.20, 2k/mid 0.87–0.89 and 4k/mid 0.71–0.75,
  all inside Beranek's ranges (1.1–1.25, 0.85–0.95, 0.70–0.85).
- **What the air alone predicts.** The earlier air-only table evaluated the air at each
  band's centre. A T30 of the whole octave band (the same Butterworth weighting, a flat
  surface decay at the room's mid RT) comes out higher at 8 kHz. That is because the band's
  lower edge, where the air is gentler, rings longest. Measured that way, the air alone
  gives:

  | response | 2k/mid | 4k/mid | 8k/mid |
  |---|---|---|---|
  | wood | 0.97 | 0.91 | 0.77 |
  | live | 0.96 | 0.87 | 0.70 |
  | chamber | 0.94 | 0.83 | 0.64 |
  | stone | 0.93 | 0.80 | 0.59 |
  | concert | 0.91 | 0.77 | 0.55 |
  | large | 0.89 | 0.73 | 0.50 |
  | cathedral | 0.84 | 0.64 | 0.39 |

  Every aired response measures within 0.02 of this at 2, 4 and 8 kHz.
- **Small rooms, plates and springs:** unchanged to the bit.

**The generator's time** (one response, four paths, 48 kHz, median of five; off the audio
thread):

| response | before ms (`DSP_VERSION` 25) | first build of 26 | 26 as shipped |
|---|---|---|---|
| wood | 0.8 | 11.5 | 6.8 |
| live | 1.1 | 16.3 | 9.3 |
| chamber | 2.1 | 26.0 | 17.6 |
| stone | 3.9 | 36.6 | 24.5 |
| concert | 2.7 | 46.0 | 29.4 |
| large | 3.8 | 63.0 | 40.0 |
| cathedral | 8.4 | 131.6 | 81.8 |

Two changes cut the air's cost by about 40 % without moving any figure in the tables:
- the air's filter now carries two paths in one transform;
- each frequency's gain now steps from one frame to the next by one multiplication, where it
  used to cost a power per frame.

The engine makes a response once per rate and keeps it (the store's `MADE`).

**Never on the interface's thread** (the coordinator's follow-up):
- **Outlines:** the editor's pictures (`aula_store::outline_now`) are drawn on the store's
  worker thread. Until a picture arrives, the glass, the Classic face and the inspector keep
  the last picture they drew (or none) and ask for another frame. The cathedral took about
  33 ms at the outlines' rate.
- **Live units' responses:** these are made on the same worker. `EngineHandle::poll` hands
  the need to it (`build_later`) and sends what it made on a later poll, through an inbox per
  handle. ADR 0022 had them made on the interface's thread, up to a tenth of a second for a
  hall with the air.
- **The store:** it is now locked only to look and to keep, never while making.
- **The test:** `aula_face_e2e`'s `choosing_a_room_never_makes_the_frame_wait` times a click
  on the cathedral against frames at rest and against making the cathedral, all timed beside
  it.

**Pinned:** `cantus-engine/tests/aula_golden.rs` hashes the engine's Aula, at its starting
preset, on concert, cathedral, plate and spring. The input is a fixed 3.2-second phrase; the
render must agree to the bit at blocks of 512 and 333. Pinned at `DSP_VERSION` 30 (26 on its branch). The dumps
go to `CANTUS_GOLDEN_DUMP` as `aula_<room>.f32`.

**Size of the change** (`aula_bands --compare`; the shaped responses as they play):

| response | max diff | RMS of diff | RMS before → after | length s |
|---|---|---|---|---|
| wood | 0.0863 | −45.3 dBFS | −46.1 → −47.4 dBFS | 0.83 → 0.83 |
| live | 0.0665 | −46.6 dBFS | −47.5 → −49.5 dBFS | 1.17 → 1.17 |
| chamber | 0.0561 | −48.6 dBFS | −49.3 → −51.7 dBFS | 1.61 → 1.77 |
| stone | 0.0433 | −49.8 dBFS | −50.7 → −53.7 dBFS | 2.16 → 2.44 |
| concert | 0.0397 | −50.8 dBFS | −52.0 → −55.2 dBFS | 2.94 → 3.33 |
| large | 0.0364 | −52.1 dBFS | −53.3 → −57.1 dBFS | 3.84 → 4.44 |
| cathedral | 0.0240 | −55.0 dBFS | −56.3 → −60.5 dBFS | 7.82 → 8.81 |

Each response's loudness on music is unchanged (±0.00 dB on pink noise, K-weighted). No
golden hash holds Aula's output: `null_tests`' v5 golden has no Aula, and Tympanum's
pinned groove uses no Aula room.

**The owner's clips:** `C:\projects\winds-archive\aula-salas.zip` (8.1 MB): the preset
browser's drum phrase through concert, large, cathedral and stone, before and after, each at
−23 LUFS, with `NOTAS.txt` in Spanish.
