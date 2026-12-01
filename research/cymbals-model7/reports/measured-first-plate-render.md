# The first plate renders, against the recording — three attempts and what each one taught

round 43/44, 2026-12-01. The ride's generated mode set played by the exact resonator, measured
against DRSKit's `Ride/Ride_tip` takes with `pair.py --plate --match` and `cymbal_look.py --file`.

The owner listened twice and said no twice — "esos ride no suenan a rides", then "esos últimos
suenan igual de mal". Both times he was right and both times the cause was mine, not a missing
feature, and both were things a third-octave judge **cannot** see. This is the record.

| | judge, dB a cell | centroid at the attack | loudest octave |
|---|---|---|---|
| the recording (take 09) | — | 4 618 Hz | 250 Hz |
| 1. displacement, drawn weights | 15.8 | **121 Hz** | 250 Hz |
| 2. acceleration, drawn weights | 12.2 | 4 845 | 4 kHz |
| 3. **measured weights, 94 lines anchored** | **9.8** | 8 790 | **250 Hz** |

## What the three attempts found

**1. A microphone hears acceleration, not displacement.** `Re z` is the modal displacement, and
reading it straight into a lane left out `omega^2` — 84 dB across seven octaves. The centroid
came out at 121 Hz where the recording's is 4 606, and flat in time where a ride's falls by 3.3
over two seconds. Not a cymbal with the wrong balance: a low hum with a plate behind it.

**2. A mode shape takes both signs.** A log-normal draw is always positive, so every mode was
driven from the same side of zero and the 1 747 of them added **coherently** at the attack (N)
and incoherently afterwards (sqrt N) — a crest of 32.9 dB where the recording has 18.9, which is
a click with a thin tail. With signs drawn the crest came to 17.2. The third-octave judge reads a
magnitude spectrum per window; coherence is a matter of phase, and it saw none of this.

**3. The identified lines are the instrument, not a low-end detail.** This is the big one. The
study identified **94 lines from 79 Hz to 2 992 Hz** with the level each of three microphones
measured for them at three stroke strengths, and the first mode set kept **five** of them, the
ones under 160 Hz, and generated the rest. The reason for generating was right — the identified
set carries 0–98 % of a band's energy and swings between neighbouring third octaves in all three
microphones at once, which is an ESPRIT of order 160 against 260 modes — but it does not follow
that the lines should be thrown away. Summed per octave from their own levels they reproduce take
09's octave shape within 1–4 dB from 250 Hz to 2 kHz, **the 13 dB notch at 1 kHz included**, and
the ride's loudest octave rests on essentially one line at 344.2 Hz. No lattice and no power law
makes that.

So `ladder()` now **anchors**: each line takes the nearest lattice mode, which is then at the
measured frequency with the measured weights. Nothing is added and nothing removed, so the Weyl
density is exactly what the lattice built.

### What anchoring measured on the way

- **the lines cluster past the plate's average density**: six of them between 344 and 373 Hz, a
  span the Weyl count gives 2.5 modes, so one line has to reach **48.8 Hz** for a mode where the
  pairs are 22.9 Hz apart. That is allowed — a modal density is an average and level repulsion
  sets a floor on the gaps, not a ceiling — and the alternative, merging lines the data cannot
  separate, only merges **7 of the 94** by their own `f_spread_hz` and leaves the cluster
  standing. Recorded as a question, not fixed by a rule;
- **a risk left open**: the study's levels come from each partial's own ±12 Hz baseband envelope,
  so lines closer than ~24 Hz share most of their analysis band and six in 29 Hz could be the
  same energy counted up to six times. Against that, the raw per-octave sums *match* the
  recording, which they could not if the clusters were 8 dB over. Not corrected, and the test
  that would settle it is the render's own 250–500 Hz level;
- **the per-line T60s are refused**: 46 pass the study's own trust rule and still span 4.4 to
  45.6 s where the band law gives 7–15, and a 45.6 s decay fitted inside a 7 s take is the file's
  length talking. The decay stays the law plus its measured scatter — and against the **hard**
  take, which is the only one long enough to measure a 12 s ring, the rendered octave T30s come
  out 13.4/13.3/13.1/13.0/12.5/9.1/5.2/2.5 s against 15.2/12.6/12.3/11.9/9.5/7.7/5.1/2.4. The
  law stands.

## Where the third render is, and the one number it does not have

Against take 09, level removed: **9.75 dB a cell** over 180 cells (take 15: 10.04). Octaves, each
relative to its own loudest:

| octave | 125 | 250 | 500 | 1 k | 2 k | 4 k | 8 k | 16 k |
|---|---|---|---|---|---|---|---|---|
| recording | −18.4 | **0.0** | −1.6 | −13.3 | −6.6 | −3.3 | −5.3 | −9.8 |
| render | −30.2 | **0.0** | −7.5 | −17.3 | −11.4 | −3.9 | −3.0 | −5.4 |

Within 2–6 dB from 500 Hz up with the right loudest octave, 12 dB short at 125 Hz, and the attack
twice too bright (centroid 8 790 against 4 618).

**The one number this render does not have is the per-mode weight above 3 kHz**, where the lines
stop. A slope was tried, from the data's own top bins: +8.4 dB an octave on the last two, +4.1
over the last two octaves. Both are selection and not physics — ESPRIT finds the strongest lines
of a band and a higher band holds more modes, so the strongest of many stands further over its
median than the strongest of few. Carried to 16 kHz the +8.4 made the top octave the **loudest**
in the render, centroid 15.6 kHz. So the curve is held **flat** above its last bin and claims no
trend, and the top end of the render is therefore **not determined by data**. That it lands within
5 dB of the recording there is luck, and it is said here so nobody reads it as a result.

That also leaves the round's open physics question open, honestly this time. The 160 µs contact's
own spectrum is −3.5 dB at 4 kHz, −18.1 at 8 and −42.6 at 16 relative to its DC, so if the real
per-mode weight above 3 kHz is near the flat curve's, something has to make up 15–38 dB there and
the cascade is the design's candidate. If instead the real weight rises ~20 dB over the flat
curve, the contact covers it. **Both are live**, and the measurement that separates them is the
radiation model, not another render.

## What is still a stand-in

The strike's position (the drive is still `phi_i/m_i` with a draw, so the 125 Hz shortfall is
unexplained rather than explained); the contact, which is why the measured-weight render is
driven by a **single-sample impulse** — a measured level already carries the real stick's own
spectrum, and putting a modelled pulse in front of it counts the contact twice, which cost
10–20 dB above 500 Hz the first time it was done; the side lane against the overheads; and any
velocity law, because a linear plate's strokes differ only in level.

Files: `F:\projects\cantus-work\listen\plato-ride\` — `ride-cerca.wav`, `ride-sala.wav`,
`ride-mezcla.wav`, `ride-un-golpe.wav` (one stroke, what the judge was given).
`CANTUS_PLATE_DRAWN=1` renders attempt 2 instead, and `...\plato-ride-desp\` holds attempt 1.
Written by `pulsus_struck_plate_bank_tests.rs::the_rides_first_sound`.
