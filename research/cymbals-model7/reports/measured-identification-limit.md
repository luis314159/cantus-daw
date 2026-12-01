# The ride's bow: what identification can and cannot give, measured

2026-11-30, before L1 is written. One run of `tools/tympanum-phys/decompose.py` — the
decomposer the drums were built with, reviewed and used all round — on DRSKit's ride bow:

```
decompose.py <Mics> Ride_tip 02 09 15 --mics Ride,OH,Amb --fmax 3000 --order 160
```

It exists to settle one thing before anybody spends a week on it: **should the plate's mode set
be identified from the recordings, as the drums' low modes were, or generated from the
eigenvalue ladder and the density, as DESIGN.md §1.4 decided?**

## The answer: generated. Identification is capacity-limited here, and the numbers say so.

The share of each microphone's energy the identified modes carry, per third octave (soft take,
25–725 ms):

| Hz | Ride | OH | Amb |
|---|---|---|---|
| 157 | 53 % | 33 % | 31 % |
| 198 | 58 % | 60 % | 3 % |
| 250 | 25 % | 0 % | 23 % |
| **315** | **98 %** | **97 %** | **98 %** |
| 397 | 57 % | 64 % | 56 % |
| **500** | **6 %** | **5 %** | **4 %** |
| 630 | 74 % | 51 % | 61 % |
| 794 | 14 % | 26 % | 8 % |
| **1000** | **0 %** | **0 %** | **0 %** |
| 1260 | 58 % | 62 % | 69 % |
| 1587 | 40 % | 56 % | 32 % |
| 2000 | 80 % | 69 % | 85 % |

**A mode set cannot vanish at 1 kHz and come back at 1.26 kHz.** The shares swing from 98 % to
0 % and back between neighbouring third octaves, and they do it **in all three microphones at
once** — which is the signature of the *analysis* running out of room, not of the cymbal.

The arithmetic agrees. DESIGN.md §1.3 gives this ride `dN/df = 87.5` modes a kilohertz, so the
band under 3 kHz holds of the order of **260 modes**. An ESPRIT of order 160 can describe at
most **80** damped sinusoids. So the decomposition was asked for a third of what is there, and
the bands it spent its order on came out at 98 % while its neighbours came out at nothing. The
identified lines are real where they are (the printed list is in groups — 1238, 1261, 1270,
1293; 1674, 1700, 1711, 1717, 1763 — exactly how a dense ladder looks when it is sampled), but
**the set is not the plate's mode set and no raising of the order makes it one**: at order 520
the window would have to hold 520 complex poles of a signal that glides and beats.

That is the strongest argument yet for §1.4's decision, and it was not available when the
decision was made: the ladder plus the density is not a convenience, it is **the only way to get
a complete mode set for a plate**. What the recordings are for is the *scale* (one `E` per
plate, from the lines below 1.5 kHz, where the density is low enough to identify) and the
*damping* per band — never the list of modes.

## Two more numbers worth keeping

**The bow is nearly linear, measured against its own low band.** Growth from the soft take to
the hard one, each band less the 30–120 Hz band's growth (0 = linear):

| | low band | others, relative |
|---|---|---|
| Ride mic, 02→09 | +14.9 dB | +0.8 +1.5 +0.5 −0.6 |
| Ride mic, 02→15 | +22.4 dB | +1.4 +3.7 +3.0 −0.8 |
| OH, 02→15 | +19.9 dB | +4.4 +6.0 +2.8 −1.0 |
| Amb, 02→15 | +9.6 dB | +13.5 +15.7 +16.9 +11.8 |

Over a **22 dB** range of stroke the close microphone's bands hold within **1.4–3.7 dB** of
proportional: the bow is linear to within a few dB, as DESIGN.md §3.3 says, and the
non-linearity it does have is a few dB of brightening, not a change of kind. Which is why L1
proves the plate voice *linear* and leaves the cascade to the crash.

**The room is not.** The Amb pair's low band grows only +9.6 dB where its other bands grow
+11.8 to +16.9 dB more. Nothing nonlinear needs to be in the plate for that: it is the room
answering a brighter source, and a reminder that the Amb microphones are the last place to fit
a plate's own parameters.

**Where the energy sits in time**, per band, as dB under the band's whole (0–20 ms, 20–200 ms,
200 ms on): at the Ride microphone the lowest band is **−1 dB in its first 20 ms** — it is the
strike — while every band above it sits at **−2 to −3 dB in the 200 ms-on part**. The wash is
not an afterglow of the strike; it is where most of a ride's sound is, and a voice that gets
the first 200 ms right and the tail wrong gets the ride wrong.

## The damping ladder L1 needs, measured the honest way

`tail.py` is the tool round 43 built for the kick's tail — the envelope in dB, when it last
crosses each level, T20/T30 and the T60 they extrapolate to, **with DRSKit's editorial fade
named rather than fitted**. Its octave set stopped at 1.4 kHz, which is a drum's top and a
plate's bottom; it now runs to 20 kHz, and that was the one change this measurement needed.

The ride, close microphone, its honest window (the file is 7.22 s and the last 22.5 % is the
editorial fade, so 5.59 s of it is the cymbal):

| octave | bow, take 09 | bell, take 05 |
|---|---|---|
| 180 Hz | 6.32 s | 3.32 s |
| 355 Hz | 10.79 s | 10.92 s |
| 710 Hz | **13.93 s** | 5.71 s |
| 1.4 kHz | 10.56 s | 10.38 s |
| 2.8 kHz | 7.32 s | **2.25 s** |
| 5.6 kHz | 2.82 s | 1.00 s |
| 11.2 kHz | 0.98 s | 0.70 s |

Read with the caveat it deserves: these are T30s extrapolated to T60 inside a 5.6 s window, so
the long ones (710 Hz, 1.4 kHz) are a factor of two beyond what was seen and are the least
certain numbers in the table. The **shape** is what matters and it is not in doubt: a ride's
damping has a **maximum ring around 700 Hz to 1.4 kHz** and falls by more than a decade above
it — 1 s at 11 kHz against 14 s at 700 Hz. A single `sigma(f)` law of the kind the drums use
cannot bend like that, which is DESIGN.md §1.5's "per plate, and not one law" measured rather
than asserted.

And the bell is **not** the bow with other weights, in one respect: at 2.8 kHz it rings 2.25 s
where the bow rings 7.32 s, a factor of 3.3. The design's zones-as-strike-radii (§3.1) explain
a difference in *weights* through one mode set; a difference in *decay* at one frequency means
the strike radius also changes which modes are fed, and the modes that carry the bow's 2.8 kHz
wash are barely fed from the bell. Worth holding L1's successor to: if the bell comes out
ringing like the bow at 2.8 kHz, the zone weighting is wrong even when the spectrum looks
right.

## And the scale cannot be fitted to the lines either (`plate_scale.py`)

DESIGN.md §1.3 makes `E` **the one fitted elastic constant, from the identified lines below
1.5 kHz**. That was written to be done; it cannot be, and the reason is arithmetic rather than
care. `tools/tympanum-phys/plate_scale.py` was written to do the fit and reports its own null
beside every number.

**Where the trusted ladder actually falls.** The `(m,0)` family — the only trusted one, since a
clamped centre lowers `(0,s)` and `(1,s)` by 43–87 % — is `1 : 2.327 : 4.091 : 6.283 : 8.896`.
For this ride (20 in, 2 210 g, `E` 100 GPa, which reproduces the design's own `h` = 1.223 mm and
`D` = 17.1 N·m) those five land at **16.6, 38.5, 67.7, 104.0 and 147.2 Hz**. The design's own
modal density agrees that the first mode is down there: 87.5 modes a kilohertz puts it near
11 Hz.

The recordings' identified lines **start at 79.2 Hz**. So **two of the five** trusted members are
inside the data at all, and a fit to two lines out of ninety-four is not a fit. Measured on this
ride, with the ceiling where the design put it:

| ceiling | members inside | best fit | chance does as well |
|---|---|---|---|
| 1.5 kHz | 3 | 7.3 cents | **48.5 %** |
| 3 kHz | 5 | 3.7 cents | **9.5 %** |

Ninety-four lines over five octaves sit 67 cents apart on average, so the nearest line to *any*
frequency is about 17 cents away for nothing. And the scale the search likes, 294.8 Hz for
`(2,0)`, is **in the wrong place by a factor of eighteen**: the physical `(2,0)` is 16.6 Hz. The
search only found it because its grid assumed the fundamental was near the lowest identified
line — which for a cymbal it is not, and that assumption is the mistake this measurement
removes.

**The two members that are inside disagree in opposite directions**, which is the interesting
part. Taking the prediction's assignment: `(5,0)` at 104.0 Hz against an identified 96.53
(−129 cents), `(6,0)` at 147.2 against 157.17 (**+113 cents**). An error in `E` moves every
frequency the *same* way, so this is not `E`: the measured spacing between those two lines is
**843 cents** where the flat-plate ladder's `(5,0)`–`(6,0)` spacing is **602**. A cymbal is a
shallow shell with a bell and a tapered thickness, not a flat disc, and its low-mode spacing is
wider.

Said with the caveat it needs: with two members inside and five candidate lines below 160 Hz
(79.19, 96.53, 114.94, 116.05, 157.17), **the assignment itself is not established** — these
recordings cannot say which identified line is `(5,0)`. That is the finding, not a number to
carry forward.

**So, for L1:** take the scale from the mass and the diameter with `E` nominal (and carry its
±5 %, which is ±2.5 % in every frequency), use the **identified lines** for everything below
about 160 Hz, where they are sparse and real, and the **density** above — and do not lean on the
`(m,0)` ladder for this plate at all. §1.4 already replaces the `(0,s)` and `(1,s)` families
with the identified lows; this extends that to the whole low end, for a measured reason.

## Two more things L1 can stop guessing about: the glide, and the beating

From the same data, the ride's bow at its close microphone, keeping only line-and-take fits
that earned trust (residual under 3 dB, the line seen in five takes or more — 332 of them):

| band | n | glide, median | \|glide\|, median | p90 | beat, median | depth |
|---|---|---|---|---|---|---|
| 60–160 Hz | 12 | −176 cents | 406 | 725 | 3.9 Hz | 3.2 dB |
| 160–400 Hz | 11 | −27 | 43 | 363 | 0.9 Hz | 4.1 dB |
| 400–1000 Hz | 134 | **−0.7** | **42** | 101 | 6.8 Hz | 2.8 dB |
| 1–3 kHz | 175 | **+2.7** | **11** | 33 | 6.2 Hz | 3.2 dB |

**The glide: zero, where the data can be trusted.** Above 400 Hz — where 309 of the 332 fits
are — the median glide is **under 3 cents** and the typical magnitude is **11–42 cents**, an
eighth of a semitone over a whole stroke. The big numbers are all below 160 Hz, on twelve fits,
in exactly the band the cymbal study already ruled out as bleed and the stand rather than the
plate. So **L1 ships with `glide = 0`**, which DESIGN.md §1.1 already makes a bit-exact null,
and nobody has to tune a number that the recordings say is not there. (The crash is another
instrument and §4.5 keeps its glide; this says nothing about it.)

**The beating: my number is the window's, not the plate's — corrected.** I first read this
table as "the degenerate pairs are split by 6–7 Hz" and wrote that down. It is wrong, and the
table itself says so: the median is **6.8 Hz over 400–1000 Hz and 6.2 Hz over 1–3 kHz** — flat
across a band ratio of three. A split that is a fixed *fraction* of the frequency would have
tripled; a split that is a fixed number of hertz has no physical reason to be. What does have a
reason is the method: the beat is read from each line's own **±12 Hz** baseband envelope, whose
own ripple scale is about that — so a median of half the band's width, flat, in every band, is
**the window talking**. It is the same shape of mistake the cymbal study caught twice (a peak
count that was the window's own density; an energy rate read off T30 as a T60).

DESIGN.md §1.4's number stands and mine does not: **every m ≥ 1 mode is a split pair 0.2–0.9 Hz
apart**, from ride-data's own hum analysis (the ride's hum wobbles 3.7–8.5 dB at 1–5 cents of
split), measured on lines of a few hundred hertz with envelopes long enough to resolve a beat
that slow. A ±12 Hz envelope over a 2.9 s fit cannot resolve 0.3 Hz — one cycle — which is
exactly why that is not what this table found.

**And then the lines answered it themselves: the split is a constant 14 cents, not a constant
0.2–0.9 Hz.** No new recording was needed. Where the lattice is sparse, a split pair is already
*in* the identified list — two lines whose gap is a small fraction of the local spacing. Taking
every neighbouring pair whose gap is under a fifth of the median spacing of its eight
neighbours (the discriminator: a genuine pair sits at a ratio of 0.05–0.2, two different modes
at 0.8–1.3), across all four ride articulations:

| pair (Hz) | gap | cents |
|---|---|---|
| 114.94 & 116.05 | 1.11 Hz | 16.6 |
| 156.72 & 158.25 | 1.54 | 16.9 |
| 296.11 & 298.45 | 2.35 | 13.7 |
| 298.45 & 300.47 | 2.01 | 11.6 |
| 368.83 & 372.61 | 3.78 | 17.6 |
| 369.68 & 372.58 | 2.90 | 13.5 |
| 376.84 & 379.34 | 2.51 | 11.5 |
| 428.16 & 431.56 | 3.39 | 13.7 |
| 476.55 & 480.24 | 3.69 | 13.4 |

Over a frequency factor of **4.1**, the gap in hertz spans a factor **3.4** (sd/mean **0.34**)
and the gap in cents a factor **1.5** (sd/mean **0.15**). The constant-fraction law is **twice as
tight** as the constant-hertz one, and the fraction is **0.81 %, 14.3 ± 2.1 cents**. The same
pairs show up in more than one articulation (369/372 in the tip and 368/372 at the bell,
296–300 at the bell and at rest), which is what a plate's own asymmetry should do and an
accident should not.

That is **ten to forty times** DESIGN.md §1.4's "0.3–1.5 cents at 1 kHz", and the difference is
audible rather than academic: 14 cents at 1 kHz is an **8 Hz** beat, where 1 cent is 0.6 Hz. The
design's own argument — without the splits "the hum is dead" — is satisfied by 14 cents at every
frequency and is *not* satisfied by 0.2–0.9 Hz carried up the band (0.09 cents at 10 kHz).

**Its limits, stated.** Nine pairs, all between **115 and 480 Hz**. Above about 500 Hz the
lattice spacing (27–57 Hz, which is 20–35 cents) is itself comparable to the split, so no gap
test can tell a pair from a neighbour — of 141 candidates under 40 cents over the whole band,
most above 1 kHz have a gap/spacing ratio near 1, which is what two different modes look like.
So **0.81 % is measured at the hum and assumed above it**, and the experiment that would check
it is not a re-analysis of these lines but a listening test: a ride rendered at 0.08 %, 0.8 %
and 3 % of split, ABX against the recording. That is cheap once L1 exists, and it goes in L1's
own listening folder.

## What this changes in the plan

Nothing in DESIGN.md is contradicted. Two things are now settled rather than argued:

1. **The mode set is generated** (§1.4) above about 160 Hz, and **taken from the identified
   lines below it**. The identification work for the ride is limited to those sparse lows and
   to the damping per band. Do not budget time for identifying the mid band — it cannot be done
   from these recordings — and do not budget time for fitting `E` to the lines either: the
   section below measures that the trusted ladder has only two members inside the data.
2. **L1 may be linear with a clear conscience** (§1.10): the close microphone says the bow is
   within a few dB of proportional over 22 dB of stroke.
3. **L1 ships with no glide** — the recordings put it under 3 cents where they can be trusted.
   The pairs are split by a constant **0.81 % (14.3 ± 2.1 cents)**, measured on nine pairs
   between 115 and 480 Hz where a split can be told from a neighbour — ten to forty times
   §1.4's 0.3–1.5 cents, and the difference between an 8 Hz beat at 1 kHz and a 0.6 Hz one.
   Carried above 500 Hz as an assumption, with a listening test named to check it.
4. **The damping is per band, with the shape measured** (a maximum around 700 Hz–1.4 kHz falling
   more than a decade above it), and the bell's own decay differs from the bow's by a factor of
   3.3 at 2.8 kHz — so a zone changes which modes are fed, not only how loudly.

And one method note for whoever runs `decompose.py` on a plate again: **report the order against
the band's own Weyl density**, or the per-band shares read as physics when they are arithmetic.
A share swinging between neighbouring bands in every microphone at once is the analysis, not the
instrument.

---

## Correction, 2026-12-01: the 0.81 % split was wrong, and the beat data says so

This report's split section fitted a **constant fraction**, 0.81 % (14.3 cents), from nine pairs
of identified lines at 115-480 Hz, and it shipped in `pulsus_struck_plate.rs`. It is withdrawn.

The study's own per-partial envelope data (`tracked-Ride_tip.json`, `beat_hz` and
`beat_depth_db`) settles it. Of 943 trusted Ride-microphone rows the beat rates are **bimodal**:
a slow population under 2.5 Hz, which is the pair, and a fast one at 6-9 Hz, which is the beat
against the **neighbouring mode** - the tracker's +-12 Hz baseband reaches it, and 6-9 Hz is where
a jittered lattice of 11.4 Hz mean spacing puts a nearest neighbour. Separated:

| band | slow median | as % of f |
|---|---|---|
| 200-500 Hz | 0.75 Hz | 0.201 % |
| 500-900 | 1.36 | 0.159 % |
| 900-1500 | 1.19 | 0.092 % |
| 1500-2200 | 0.85 | 0.044 % |
| 2200-3200 | 0.87 | 0.035 % |

**Flat in frequency**: a log-log slope of **0.081** against 1.0 for a constant fraction, median
**0.86 Hz**, and constant hertz holds it at sd/mean 0.52 where a constant fraction reads 0.91.
At 3 kHz the shipped fraction gives 24 Hz of beat where the measurement gives 0.9 - **27 times
too fast**, which is roughness and not shimmer, and it is what the owner heard when he said the
rides still sounded very different after two other corrections.

**Why the fit was wrong**: an ESPRIT over 0.15-2.15 s windows, clustered at 0.35 %, cannot
resolve a 0.86 Hz pair at 300 Hz - it merges it into one line. So every "pair" the line list
could offer was necessarily a split of a hertz or more, which is the fast population. The fit
was made on the only thing the analysis could show, and that thing was not the split.

**The window is not the ceiling here** (the check this report's own 6 Hz withdrawal earned):
13 % of the measured beats are over 12 Hz, the largest is 25.2 against the 24 Hz two tones in a
+-12 Hz band can make, there is no pile-up under 12, and the **highest** band has the fewest fast
beats, where a rising law would put the most.

**Two earlier measurements agree and were overruled by the bad fit**: DESIGN section 1.4 says "a
split pair **0.2-0.9 Hz** apart", and ride-data measured the ride's hum wobbling 3.7-8.5 dB at
**1-5 cents** of split - and 0.86 Hz is 4.3 cents at 344 Hz and 1.5 at 1 kHz, which is that range.

**Verified on the renders**, by the same measurement through one code path for both
(`tools/tympanum-phys/plate_beats.py`): the recording's slow population sits at 1.00 Hz with a
slope of +0.051 and the corrected render's at 1.00 Hz. The spectral judge moved 0.1 dB over the
whole change, which is the point - a beat is a matter of phase and a third-octave judge reads
magnitudes.

**And one lead it leaves**, not a result: the fast population is 13.0 Hz on the render against
9.96 on the recording, so the render's nearest-neighbour spacing may be ~30 % too wide, i.e. the
modal density too low. The first look measured "150 partials a kHz" where the geometry gives 87.5.
Both point the same way and neither is clean - the fast beat is filtered by the same +-12 Hz
window and a peak count over-counts sidebands - so the density stays as the geometry gives it
until something measures it without a window.

---

## The decay, 2026-12-01: the band law was wrong about modes, by four times at 251 Hz

Round 43 shipped one band-fitted law, `1/T60 = 0.0671 + 2.342e-7 f^1.54`. The owner heard the
render and said "se escucha muy grave", and the law is why: it rings 251 Hz for **14.6 s where
that mode dies in 3.6**, and 251-362 Hz is where this ride's loudest partials are.

**Read per line**, the study's tracked envelopes are steady and they say the decay goes by
families that interleave in frequency:

| lines | measured T60 (median of up to 20 rows) | the band law |
|---|---|---|
| 251-362 Hz | **3.6-5.7 s** | 14.5 |
| 404-465 | 10.8-12.2 | 14.3 |
| 633-656 | 11.1-12.8 | 13.9 |
| 690-792 | **18.6-22.1** | 13.6 |
| 1 238-1 327 | 9.8-11.7 | 12.3 |
| 1 651-1 708 | 9.6-10.0 | 11.2 |
| 2 390-2 619 | 11.3-12.9 | 9.4 |
| 2 779-2 992 | 8.2-10.3 | 8.6 |

A refit of `1/T60 = a + b f^c` over the 70 measured lines **degenerates to a constant** (rms
3.09 dB against the band law's 3.20). There is no `sigma(f)` for a cymbal, so the model now
carries a measured **curve** - half-octave medians of the per-line T60s, 212 Hz to 3.4 kHz - with
the band law only above it, and every measured line carries its own decay.

**Three measurements said this and two were explained away first.** `tail.py` read 6.3 s at
180 Hz against the law's 14.5 and the plate's own test wrote that off as the stand and the bleed.
The per-line T60s were refused on their *aggregate* spread, 4.4 to 45.6 s - which looks like
noise until you read them per line, where 251 Hz gives 3.6 s from 18 rows, 295 gives 3.95 from
19 and 344 gives 5.6 from 20, and every wild value belongs to one near-floor line at 96.53 Hz
whose envelope never falls far enough to fit. Judging a population when the question is about
each line is how that was missed. The third was the owner's ear.

### And what it exposes: the cascade's budget, measured

A linear bank cannot have both. With the per-mode decays in, the render's own band T30s read
5.91 s at 125 Hz and 7.03 at 250 against the recording's **12.43 and 10.43** - because on a
linear bank a band's envelope *is* its modes' decay, while on the real plate the band is **fed**.
That is DESIGN section 1.5's prediction stated as a number for the first time: the ride's 250 Hz
band outlasts its own modes by a factor of **2 to 3**, and whatever does that is the nonlinear
chain. It is the strongest quantitative case for the chain this round has produced, and it also
means the spectral judge gets *worse* when the physics gets better (9.8 to 11.0 dB a cell),
which is worth knowing before anyone tunes to that number.

So the per-mode curve ships, the band law's role shrinks to "what a band does, which is a
different question", and the feeding stays owed.

### What is least pinned now

The region **3.4 to 10 kHz**. The curve ends at 3.4 kHz, `top` pins only 11.2 kHz at 0.98 s from
`tail.py`, and the law between them now reads about 40 % long against the recording's band T30
(the render's 8 kHz octave rings 5.26 s against 3.56). The hand-over itself has a named step: the
curve's 10.18 s at 3.4 kHz against the law's 7.63, +33 %. Nothing was scaled to hide it, because
the curve's top bin rests on four lines.

---

## 2026-12-01, the reverse engineering the owner asked for: what is the plate and what is the room

He asked for it in those words - decompose the recording, find where each part comes from, model
it - and the first thing it found is that **a quarter of the round's measured error was not the
model's.**

### Under 160 Hz the recording is the stand and the floor, and the judge was counting it

The 30-180 Hz band of `Ride_tip/09` is 17 dB under the take and it is **lines, not noise** (the
twelve loudest peaks hold the band's whole energy). Its two strongest are at **48.3 and 52.2 Hz**,
13 dB over the first identified line at 79.2 - and they are not in the identified set at all. The
band **thumps and dies**: its envelope runs -8.5 dB at the strike, -22.1 at 50 ms, -30.7 at
200 ms, then a plateau. A 0.5 s thump, not a 12 s ring.

Three things say it is not the plate:

1. **it does not move with the stroke.** The pair sits at 47.4-48.3 and 53-54 Hz from the softest
   take (-40.8 dBFS) to the hardest (-16.6), so it is a linear structure resonance and not a felt
   washer stiffening under load;
2. **it is on every articulation and every microphone** - tip, shank, shank-bell, OH, Amb - at the
   same frequency;
3. **`hihat-data` had already found it and said so**: "52.1-53.8 Hz, closed, closed-shank, open,
   open-tip, semi-open, ride-shank, crash-left: the stand or the floor - it survives the hat being
   clamped shut, which no plate mode does". That is decisive, and this round spent four renders
   not connecting it.

So a model of the plate alone is **supposed** to be 25-37 dB short under 160 Hz, and counting
those cells measures the studio's hardware. `pair.py` gained `--above HZ` for it. Judged on the
plate - above 160 Hz - the render reads **6.56 dB a cell** against take 09 and **6.12** against the
hard take 15, where counting the stand read 10.98 and 11.26.

**And the stand is now measurable, if anyone wants it**: two modes at ~47.5 and ~53.5 Hz, level
independent, T60 about 0.5 s, 17 dB under the take. The design already reserves a place for it
(T-10, "the assembly/stand source at 0, bit-identical"), and it belongs behind a switch rather
than baked in: a modelled cymbal should not carry one studio's stand.

### Two of my own claims withdrawn by the same pass

**"The attack is twice too bright"** - from a centroid of 8 827 Hz against 4 618. Wrong reading:
in the 0-20 ms window, from 630 Hz to 16 kHz the render sits within **±5 dB** of the recording.
What moved the centroid was the missing 25-37 dB under 160 Hz, which is the stand. A centroid over
a band the model deliberately does not have is not a measure of the model.

**"The decay is 40 % long above 3.4 kHz"** - from the render's 8 kHz octave ringing 5.26 s against
3.56. That 3.56 is take **09**, which is 7.2 s long and fades from 5.6; the hard take 15 is 8.4 s
and reads **5.12 s** there. The render is right and the comparison was short. The round has now
made this same mistake - fitting or judging against a take too short for the decay - three times,
and DESIGN §1.5 warns about it in writing.

### What the decomposition leaves as real, and the cascade's own signature

Above 160 Hz, in the first 100 ms, the render is within about ±8 dB everywhere. What is left:

- **the top octaves are 7-10 dB too loud** against the hard take (8 kHz at 0.0 and 16 kHz at -2.3
  relative to the loudest octave, against -6.7 and -12.2). This is the level curve held flat above
  2.9 kHz where the lines stop. Both candidates for a trend point the **wrong way**: the measured
  bins' own slope is +4 to +8 dB an octave (selection - ESPRIT finds a band's strongest lines and
  a higher band holds more of them), and the simple radiation argument gives +6 dB an octave
  (acceleration `omega^2` times a mode's volume factor `1/omega`). The recording wants about -4.
  So the top end is a genuine open problem for the radiation model, not a knob;
- **the cascade, seen directly.** On the hard take the recording's octaves *peak* at 13.7, 115,
  26, 2.7, **260.7**, **487.2**, 3.1, 2.1 ms. The 2 kHz octave reaches its maximum a quarter of a
  second after the strike and the 4 kHz octave half a second after. **A linear bank peaks at the
  strike in every band**, and this one does (12, 56, 58, 74, 120, 67, 4, 4 ms - what is left there
  is a dense band's beating wandering under a 20 ms smoother, not a build-up). Energy arriving in
  2-4 kHz over hundreds of milliseconds is the chain, and it is now a target with numbers rather
  than a design intention.

Together with the band-outlasts-its-modes factor of 2-3 measured in the decay pass, the chain now
has two independent measured signatures to be judged against before anybody writes it.

---

## 2026-12-01, the levels: what one mode is worth, with the energy conserved

The last big piece of the reverse engineering. Until now the plate's observation weights came from
the study's `levels_db` for the identified lines and a half-octave median of those same lines for
everything else, held flat above 2.9 kHz. Three things were wrong with that, and
`tools/tympanum-phys/plate_levels.py` fixes all three from one spectrum with **every hertz spent
exactly once**:

1. **the study's levels double count a cluster.** They come from each partial's own +-12 Hz
   baseband envelope, so lines closer than ~24 Hz share most of their band - and six of this
   ride's lines sit inside 29 Hz at 344-373 Hz. Now every FFT bin is assigned to the **nearest**
   line within 2 Hz and counted once, so a cluster shares its energy instead of multiplying it;
2. **a curve built from identified lines describes the lines, not the modes.** An ESPRIT finds a
   band's *strongest* partials, and a denser band puts its strongest further over its median, so
   the bias grows with frequency. What a typical mode is worth is the band's **residual** - what
   is left after the lines - divided by the modes the plate's own Weyl density gives that band;
3. **above 2.9 kHz there were no lines at all**, so the curve was held flat and guessed.

### What the residual says, and why it is clean exactly where it was needed

Over 2.9 kHz the identified lines stop, so a third octave **is** its own residual and the
measurement has nothing to subtract. There the per-mode level falls about **12 dB an octave**:
-20.9, -28.0, -30.9, -31.4, -35.9, -38.9 dB at 3.2, 4, 5, 6.3, 8 and 10.1 kHz.

Most of that is **not** the microphone. A 160 us contact - the stick tip's own measured median
width - has a spectrum of -9.7 dB at 6.3 kHz and -29.5 at 10.1 relative to its DC, so the curve
is the **product** of what the contact gives a mode and what the microphone makes of it. That is
exactly what a render driven by a flat impulse needs, and it resolves an inconsistency this round
had parked: the measured levels already carry the real stick, so a modelled pulse must not be put
in front of them, and the modes the levels do not reach must carry the contact's roll-off
themselves. One curve does both.

Below 2.9 kHz the residual is **not** usable: the lines hold 46-97 % of those bands, so the
residual is a small difference of large numbers and swings 15-25 dB between neighbours. Said here
so nobody reads the low half of that table as a result.

### Where the curve stops, and why it is not carried on

At **10.1 kHz**. The 12.7 kHz band drops 9.2 dB in one third octave - steeper than every octave
below it - which is the shape of a 44.1 kHz chain's band edge, not of a plate; and this ride
crosses its coincidence frequency at **14.7 kHz**, where a plate becomes a supersonic radiator and
its efficiency **rises**. Carrying the fall on would be wrong twice, and it shows: with the fall
carried on the render reads 16 kHz **10 dB under** the recording, and holding the last measured
value reads within **3 dB**.

### Each lane its own curve, and the soft take, not the hard one

The Ride, OH and Amb microphones give curves 10-14 dB apart at the top, which is what the design's
two lanes are for - the near lane is the Ride and the side lane the OH. And the curve is taken from
the **softest** take available, because a hard stroke reads 5-10 dB brighter at 3-10 kHz and that
extra is the chain's colour, not a linear plate's: a third measured signature for the
nonlinearity, after the band outlasting its modes by 2-3x and the 2-4 kHz octaves peaking at 261
and 487 ms.

### Where the render is now

| | judge, dB a cell (plate only, over 160 Hz) |
|---|---|
| take 09 (soft-mid) | **6.02** |
| take 11 | **5.33** |
| take 15 (hard) | **4.89** |

Octaves against the hard take, each relative to its own loudest: 250 Hz -1.0 against -3.2, 500
-1.8 / -5.2, 1 k -13.0 / -10.7, 2 k -4.1 / -4.2, 4 k 0.0 / 0.0, 8 k -6.7 / -8.4, 16 k -12.2 /
-15.3 - **within 1.7 to 3.4 dB from 250 Hz to 16 kHz**. Spectral centroid 4 067 -> 2 672 Hz on the
recording against 3 687 -> 2 322 on the render. Crest 16.7 dB against 15.2.

**And what is now an input rather than a prediction**, stated plainly: the band levels. Using a
measured observation curve makes them so, and the judge can no longer test them. What stays
testable is everything not fitted here - the decay, the splits, the attack's shape, the per-mode
statistics, the two lanes - and the check that the curve is the plate's and not one file's is
that it comes out within 2-4 dB on takes and microphones it was not derived from. The radiation
model, when it is written, has to **predict** this curve; that is the test it will face.

---

## 2026-12-01, "aun se siente algo falso": a plate of pure tones has no noise, and that is the lot

The owner, after the levels landed: much better, but it still feels fake. He is right, and this
time the answer is not a parameter - it is a **missing component**, and it is measurable.

### First, two candidates ruled out by measurement

**The pitch glide.** A real metal plate bends as it decays and an additive bank does not, which is
a classic reason something sounds synthetic. The study tracked it: of 1 152 rows where the tracker
clearly stayed on its line, `glide_cents` has a median of **+0.1** and a p10-p90 of -34 to +32 -
symmetric about zero, which is the tracker's scatter and not a bend. And it does **not grow with
the stroke** (take 02 median -0.2 cents, take 15 -4.1), so it is not the von Karman nonlinearity
either. Only 200-500 Hz shows a median of -22.8 cents, and that is the band whose partials die in
3.6-5.7 s where the tracker has least to work with. **There is no glide to add**, and DESIGN's
`beta` for the modes under 400 Hz has no support here.

**The modal density.** Round 43 had a standing lead that the density might be ~30 % low. It is not
what this is: see below.

### The measurement that found it

The crash study's own statistic - the standard deviation of `10 log10 |X|^2` in 50 Hz cells of the
late spectrum (0.8-3.8 s), against **5.57 dB** for a dense complex-Gaussian field:

| | 200-400 | 400-800 | 800-1600 | 1600-3200 | 3200-6400 | 6400-12800 |
|---|---|---|---|---|---|---|
| recording, take 09 | 10.21 | 10.45 | 10.05 | 10.61 | 9.65 | 6.96 |
| recording, take 15 | 10.33 | 9.11 | 9.36 | 10.18 | 8.77 | 7.28 |
| **the render** | **23.41** | **22.51** | **22.34** | **23.30** | **20.36** | **12.18** |

The render's late spectrum is **twice as lumpy in dB** as the recording's: a set of resolvable
tones where the real plate is a nearly-Gaussian field. That is what "falso" is.

### What controls it, tested knob by knob

A synthetic band of 700-1800 Hz, the statistic read in 800-1600 Hz:

| | sd dB |
|---|---|
| the model as it is (pairs every 22.9 Hz) | 27.38 |
| no level scatter | 27.28 |
| no decay scatter | 27.52 |
| no split, one mode a centre | 25.19 |
| modes every 11.4 Hz, no pairs | 24.75 |
| density x2 | 26.46 |
| **density x4** | **23.43** |
| T60 1.3 s instead of 13 | 21.59 |
| density x4 and no scatter | 23.03 |

**Nothing gets near 10 dB.** Not density, not scatter, not the splits, not the decay. A sum of
*pure* decaying sinusoides read through a 3 s window puts its energy in a handful of 0.33 Hz bins
of a 150-bin cell, and that is a 25 dB sd whatever the modes are. The density lead is answered
too: x4 the Weyl count moves it 4 dB.

So the recording must have energy **between** its lines. The same band with a broadband floor
under it, decaying with it:

| noise, dB under the modal sum | -40 | -30 | -24 | -18 | -12 | -6 | 0 |
|---|---|---|---|---|---|---|---|
| sd dB | 13.77 | 11.16 | **9.68** | 8.46 | 7.41 | 6.58 | 5.93 |

A floor **24 to 30 dB under the partials** puts the statistic exactly where the recording is. Read
band by band through that calibration, the implied floor is about **-26 dB at 200-400 Hz rising to
-12 dB at 6.4-12.8 kHz** (the calibration is the 800-1600 Hz one applied across, so the trend is
the solid part and the absolute values are approximate).

### What it means, and what it is

A level of -25 dB is nearly nothing to hear on its own and it is **decisive as a texture**: it is
the difference between a bank of ringing tones and metal. And its share **grows with frequency**,
which is the signature of an energy cascade - energy flows up, so the top bands carry
proportionally more of it.

This is not a new mechanism to invent. It is the design's own `field` - the drums already carry
`struck::field::Field`, "the drum's own band field, two noise draws", and DESIGN §1.1's `Plate`
struct lists `field`, `flux` and `mix` (the band's modal share) beside the modes. Round 43 built
the mode set, the resonator, the measured lines, the measured decays and the measured levels, and
left the field out. **The plate is noiseless, and that is the lot.**

It also joins the three signatures already measured for the chain - the band outlasting its own
modes by 2-3x, the 2-4 kHz octaves peaking at 261 and 487 ms, and a hard stroke reading 5-10 dB
brighter at 3-10 kHz - and it is the one that is **cheap to build and loud in the result**: a
shaped noise floor per band, 25 dB down, decaying with its band.

### Built, and it closes the gap

`cantus_dsp::pulsus::struck::plate::field::Field` (`pulsus_struck_plate_field.rs`, eight tests).
Nineteen third octaves from 200 Hz to 12.7 kHz, each one taking the plate's own lane signal
through a third-octave band-pass, following its mean square with a 20 ms time constant, and
playing its own noise through the same band at the measured floor. **Driven by the modes**, so
every band inherits its decay from the modes that are in it - no second decay law, no bookkeeping,
and a band with nothing left in it falls silent.

It reuses the drums' band-pass (`struck::field::Third`, made `pub(crate)` for it) rather than
growing a second one: three sections at Q 2.201 are a third octave wide at -3 dB and fall 18 dB an
octave, and the reason that matters - one section falls 6, and fifteen bands of noise through such
skirts are a hiss over the whole spectrum - should not have to be rediscovered per instrument.

The statistic, which is the whole point, measured rather than set:

| | 200-400 | 400-800 | 800-1600 | 1600-3200 | 3200-6400 | 6400-12800 |
|---|---|---|---|---|---|---|
| recording, take 15 | 10.33 | 9.11 | 9.36 | 10.18 | 8.77 | 7.28 |
| the render, before | 23.41 | 22.51 | 22.34 | 23.30 | 20.36 | 12.18 |
| **the render, with the field** | **10.78** | **10.74** | **9.66** | **10.31** | **8.75** | **6.06** |

Within 0.1 to 1.6 dB of the recording in every band. The judge moved with it, to **5.87 dB a cell
against take 09 and 4.77 against the hard take**, and the octave balance and the centroid did not
move (the field is 25 dB down: it is a texture, not a level).

Its own tests hold what a measured component should: the floor comes out within **2.5 dB** of the
table at every band centre, measured on a rendered tone rather than read back from the setting;
the statistic is measured on a rendered signal by Goertzel at a 50 Hz cell's own resolution, so
the test owes nothing to a transform library; off adds **exactly** nothing; silence in from rest is
silence out to the bit; a band that has died is 60 dB under within 40 time constants and the test
says why that is the right number to ask for; block 1/7/64/480/4096 render the same bits.

Two of my own slips its tests caught. `(salt as u32) | 1` maps 0x51E6 and 0x51E7 to the same state,
so two plates side by side in a kit would have shared a field - the salt is mixed before it is
forced odd now. And the first "a band that has died" test measured the **maximum over a window
starting at 10 time constants**, which is the level at that window's start (7e-3) and says nothing
about where it is going; a geometric follower needs the window to start where the claim is.

**What it is not, and the obligation that comes with it.** It is a *parallel* path: it does not
take the energy it plays out of the modes, so it is not the energy-conserving chain the design
plans. It is a measured stand-in for the chain's **spectral** effect, built because the level is
measured and the cost is 3 % of the bank. When the chain lands, this field's ratios must be
**re-measured against it** and may well go to zero. What keeps that honest is that the statistic
is a measurement of the render: if the chain fills the spectrum by itself, the test will say so
with the field off.

---

## 2026-12-01, the verification: clean, the sustain right, and one gap left in the attack

The owner, after the field was driven by energy: better, but something still a little strange -
check it. So this is the check, and what it leaves.

### No pathologies

DC 2.5e-6, nothing at full scale, nothing non-finite, peak where it was put. The field's **bands
add up**: nineteen of them driven to the same energy give a total **-0.02 dB** against the sum of
their own floors, so there is no comb and no level error in the summing - the invariant no
per-band test can see, since each of those drives one band alone.

Three wrong metrics were tried before that one landed, and each is a trap this project has fallen
into before, so they are named in the test: a **single Goertzel bin** of noise is chi-squared with
two degrees of freedom and swings +-5 dB by itself, which read 35 dB of "ripple" that was the
measurement; **density at a band's centre** read 18 dB with the top bands 8 dB low, because a
band-pass at 12.8 kHz on a 48 kHz rate is 5.8 kHz wide and the middle of it reads the spreading,
not the level; and a hand-rolled **integral of a Goertzel** mixed units and read +27 dB. The
field's shape is held where it belongs, end to end against the recording's own third octaves.

### The sustain's statistics agree

| | kurtosis | crest | envelope peak/median | KS against a normal |
|---|---|---|---|---|
| recording, take 09 | 2.45 | 17.5 dB | 14.7 dB | 0.0251 |
| recording, take 15 | 2.70 | 16.5 | 13.7 | 0.0128 |
| **the render** | **2.74** | **17.2** | **12.0** | **0.0099** |

So the sustain is the right kind of signal, and if anything **slightly smoother** than the
recording - 2-3 dB less peaky in the envelope and a little more Gaussian.

### The gap: the attack's top end is 7-10 dB short

The one real finding, and three measurements agree once the window is long enough to resolve.
`pair.py --plate --match --above 160`, the **0-20 ms** row against the hard take:

    198  250  315  397  500  630  794 1.0k 1.3k 1.6k 2.0k 2.5k 3.2k 4.0k 5.0k 6.3k 8.0k 10.1k 12.7k 16.0k
     +7   +0   -2   -8  -10   +0   +1   +7   -0   +8   -2   +6   +6   -1   +1   -1   -7    -8    -9   -10

and it **recovers by 100 ms** (-3, -0, -2, +10 at 8-16 kHz over 100-400 ms). Read another way: in
the first 20 ms, each file normalised over its own 500 Hz-16 kHz, the recording's attack **rises**
at +3.4 dB an octave and the render's at +1.0, which is the same 7-10 dB said as a tilt. The three
takes agree within 1-3 dB over 8-16 kHz, so it is the plate and not one file.

A first attempt at this read a **3 ms** window and got the sign of the tilt wrong: 3 ms is 144
samples, about 330 Hz of resolution, so nothing under a kilohertz is resolved and the regression
was fitting the smearing. Named here because the number it produced (-4.2 dB an octave against
-0.7) looked like a finding.

**What is missing is not modal.** A broadband attack above 8 kHz that is gone by 100 ms is the
**stick's own click** - wood on bronze radiating directly while the ~160 us contact lasts - and
not a plate mode at all. It is the drums' `direct` term, which this plate's field does not have:
`struck::field`'s own doc lists "**direct**: the force through the band's filter (the click: as
long as the contact)" beside the tail, and the plate field was built with the tail only.

So the next piece is the direct click, and it should be derived the way the drums' was
(`residual.py`: what the instrument leaves of the recording against its own contact force) rather
than by turning nineteen gains until the 0-20 ms row flattens. The level is already bounded by the
measurement: an independent term 6 dB over the modal energy in a band adds 7 dB to it, which is
what 8-16 kHz needs.
