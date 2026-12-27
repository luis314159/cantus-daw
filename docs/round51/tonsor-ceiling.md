# Tonsor over its ceiling — a study (round 51)

With True peak off and oversampling on, Tonsor's output passes its own ceiling. Found by the face's
end-to-end test: a hard ceiling 18 dB into a song at 2× let peaks through 2.4 dB over it. This is a
study only: nothing in the DSP was changed.

## The bar, written before measuring

Known when this was written, and nothing else: the 2.4 dB above, and a rough copy of the 2× filters
giving +0.0 dB on a 60 Hz sine, +6.0 dB on bass with noise, +9.8 dB on white noise. The size on real
drums and mixes, at the other factors and rates, and what each remedy does were not known.

**The levels.** Every piece is brought to a sample peak of 0 dBFS and the ceiling is 0 dB, so the
drive is how far its loudest peak goes over the ceiling. (The overshoot does not change when input
and ceiling move together.)

A remedy is **better** only if it passes all of these, with True peak off, at 2×, 4×, 8× and 16×:

1. **It holds.** On real drums and mixes, at +4, +8 and +18 dB, every curve: no sample more than
   0.1 dB over the ceiling (what the crate's own test allows a sine). On white noise: 0.5 dB.
2. **The true peak does not get worse** than today's in any case of 1.
3. **It does not alias.** Sines of 5, 7, 11 and 15 kHz at 48 kHz, +8 and +18 dB, hard: everything
   that is not a harmonic, summed to 20 kHz, against the fundamental. Pass: within 3 dB of today's,
   or under −90 dB.
4. **The nulls stay, to the bit**: at the defaults, and with no overs at every factor (the input
   delayed).
5. **The latency** is still the configuration's alone, and no more than 1 ms longer at 48 kHz.
6. **The cost** in multiplications a sample is at most 1.5 times today's at the same factor.

Among those that pass: least aliasing, then least latency, then least cost; a tie goes to the simplest.
Reported with no bar: how far each is, under 20 kHz, from an ideal clip (clipped at 64×, band-limited
by a very long filter), because taking the overshoot off changes the sound that is heard.

If none passes all six, that is the result, and the recommendation says what would be given up.

---

# The results

Everything above was committed before measuring (`0c62c3989`) and has not been touched. Decided after
seeing results, so weigh them knowing it: every dip was added once the clips had failed point 3; the
last one's reader, short at 2× and long from 4×, was chosen from the aliasing it left on the bar's
own sines; and five more sines were then added to check it on.

## In short

- **By default nothing passes the ceiling**: Tonsor goes in with a drive of 0 dB, a ceiling of 0 dB, a
  knee of 0, the soft curve, **1×** and **True peak off**. At 1× no sample ever passes. The matter
  starts when oversampling is turned on and True peak is left off, as **seven of the twelve presets**
  do: Drum bus, Snare crack, Analog warmth, Hard 808, Vocal edge, Latin perc and Bus glue. (The four
  for masters turn True peak on; Lo-fi crunch is at 1×.)
- **How much**, on real music at 48 kHz: at +4 dB of drive a median of 0.3 dB and at worst 2.3; at
  +8 dB, 1.1 and 3.3; at +18 dB, 2.8 and 8.4. The factor hardly changes it, and neither does the curve.
- **One remedy passes the whole bar**: a short dip of the gain round each peak that would pass, which
  is what True peak already does, with a shorter hold and aimed at the ceiling itself. A last clip,
  the obvious one, does not: it brings back the aliasing that the oversampling was bought to remove.
- **Its price is not in the bar's six points**: it moves the sound much further from an ideal clip than
  today's does (at 8×, −46 dB against −83 at +4; −29 against −64 at +18).
- **Recommendation**: leave the sound as it is for now and say in words what True peak off means; take
  the dip only if the owner's ear passes it. See the end.

## Why it passes

Two causes, both of the design and neither a bug:

1. **A band-limited clip rings.** The corners of a clipped wave are made of harmonics above the band.
   Take those off, as the downsampler must, and what is left goes over the corner (Gibbs).
2. **The top of the band is never clipped.** Above 1× the output is the input, delayed, plus the
   *difference* the curve made, low-passed. That is what makes "no overs" the input to the bit. But the
   low-pass starts at 0.447 of the rate (21.5 kHz at 48 kHz), so whatever the input has above it goes
   out as it came, drive included. It is why white noise is the worst, and why mastered mixes with
   real content up there do worse than drums.

## How far it passes, today

Six seconds round each piece's loudest peak, hard curve, knee 0 (where the three curves are the same
clip), 48 kHz, 4×. **Sample peak / true peak over the ceiling in dB · share of samples over by more
than 0.1 dB.**

| Piece | +4 dB | +8 dB | +18 dB |
|---|---|---|---|
| funk · Gogodze Phu II | 0.08 / 0.08 · 0 % | 0.23 / 0.26 · under 0.01 % | 0.39 / 0.52 · 0.18 % |
| rock · Big Rusty | 0.11 / 0.18 · under 0.01 % | 0.29 / 0.36 · under 0.01 % | 2.60 / 2.83 · 0.53 % |
| hip hop · Unruly | 0.88 / 0.99 · under 0.01 % | 1.06 / 1.06 · 0.05 % | 2.98 / 3.59 · 1.7 % |
| jazz · Virtuosity | 0.07 / 0.08 · 0 % | 0.71 / 0.85 · 0.013 % | 2.20 / 2.66 · 1.7 % |
| pop · DRSKit | 0.07 / 0.09 · 0 % | 1.05 / 1.05 · 0.013 % | 2.64 / 3.09 · 0.63 % |
| Morning Blue | 0.52 / 0.59 · 0.024 % | 1.33 / 1.36 · 0.22 % | 2.86 / 3.03 · 3.6 % |
| Neon Tide | 0.82 / 1.08 · 0.019 % | 2.00 / 2.14 · 0.24 % | 4.44 / 4.49 · 5.8 % |
| With All Your Heart | 2.03 / 2.40 · 0.27 % | 3.27 / 3.80 · 1.9 % | 8.34 / 8.76 · 17 % |
| bass with noise | 1.25 / 1.52 · 9.3 % | 2.41 / 2.43 · 39 % | 6.85 / 6.85 · 66 % |
| white noise | 1.98 / 2.10 · 0.24 % | 3.61 / 3.77 · 6.7 % | 9.07 / 9.13 · 55 % |

By factor and rate: the worst real piece (sample / true peak), and the median of the eight.

| Rate | Factor | +4 dB | +8 dB | +18 dB | White noise, +18 |
|---|---|---|---|---|---|
| 44.1 | 1× | 0.00 / 2.71 (0.00) | 0.00 / 4.05 (0.00) | 0.00 / 6.39 (0.00) | 0.00 / 7.97 |
| 44.1 | 2× | 1.69 / 1.75 (0.36) | 2.41 / 2.77 (1.12) | 5.87 / 6.43 (2.93) | 9.74 / 9.83 |
| 44.1 | 4× | 1.59 / 1.84 (0.35) | 2.40 / 2.72 (1.08) | 5.52 / 6.37 (3.05) | 9.07 / 9.13 |
| 44.1 | 8× | 1.61 / 1.82 (0.35) | 2.43 / 2.71 (1.08) | 5.54 / 6.36 (3.03) | 8.94 / 9.01 |
| 44.1 | 16× | 1.61 / 1.82 (0.35) | 2.42 / 2.71 (1.09) | 5.53 / 6.36 (3.03) | 8.93 / 9.00 |
| 48 | 1× | 0.00 / 3.60 (0.00) | 0.00 / 4.81 (0.00) | 0.00 / 6.87 (0.00) | 0.00 / 7.97 |
| 48 | 2× | 2.28 / 2.59 (0.33) | 3.26 / 3.81 (1.06) | 8.21 / 8.60 (2.74) | 9.74 / 9.83 |
| 48 | 4× | 2.03 / 2.40 (0.31) | 3.27 / 3.80 (1.06) | 8.34 / 8.76 (2.75) | 9.07 / 9.13 |
| 48 | 8× | 1.98 / 2.38 (0.31) | 3.32 / 3.84 (1.05) | 8.37 / 8.79 (2.76) | 8.94 / 9.01 |
| 48 | 16× | 1.96 / 2.37 (0.31) | 3.32 / 3.84 (1.05) | 8.36 / 8.78 (2.76) | 8.93 / 9.00 |
| 96 | 1× | 0.00 / 0.80 (0.00) | 0.00 / 1.83 (0.00) | 0.00 / 4.04 (0.00) | 0.00 / 8.04 |
| 96 | 2× | 0.54 / 0.56 (0.13) | 1.32 / 1.40 (0.29) | 2.84 / 2.97 (1.30) | 9.74 / 9.83 |
| 96 | 4× | 0.60 / 0.60 (0.12) | 1.30 / 1.38 (0.27) | 4.06 / 4.16 (1.30) | 9.07 / 9.23 |
| 96 | 8× | 0.59 / 0.61 (0.13) | 1.30 / 1.38 (0.27) | 4.66 / 4.75 (1.45) | 8.94 / 9.23 |
| 96 | 16× | 0.59 / 0.60 (0.13) | 1.30 / 1.38 (0.27) | 4.96 / 5.05 (1.51) | 8.93 / 9.23 |

- **1× is no free pass**: no sample is over, but between the samples the wave is, by up to 6.9 dB.
- **At 96 kHz** it is about half on real pieces. They are 48 or 44.1 kHz recordings resampled, so they
  have nothing above 24 kHz; a real 96 kHz recording may do worse. White noise shows the limit.
- **Curves**, 4×, worst (median): hard with a knee of 0, 2.0 (0.3), 3.3 (1.1), 8.3 (2.8) at +4, +8, +18;
  with a 6 dB knee, hard 1.8 (0.1), 3.3 (0.8), 8.3 (2.6); soft 1.7 (0.0), 3.3 (0.7), 8.3 (2.6);
  analog 1.5 (−0.3), 3.2 (0.4), 8.3 (2.4).

## The remedies

All of them after today's path, both channels together.

- **Last clip**: a plain clip at the base rate, after the downsampler.
- **Less at the top**: the low-pass of the difference moved up to 0.5 of the rate, so that the last
  of the band is clipped too. Same length, same latency.
- **Clip and filter again**: what still passes, found at 4× (and at 16×), low-passed and taken off,
  twice over. From radio, where a band-limited signal's peaks are the same problem (Armstrong 2002).
- **A dip on the samples**: the gain each sample over needs, held a few samples to each side and
  smoothed by a mean as wide. "Peak windowing" in the same literature (van Nee and de Wild 1998), and
  the shape of Tonsor's own True peak guard. No sample can pass.
- **A dip on the wave**: the same, but it reads the wave between the samples (4×, parabolas, as the
  guard does). Hold ±16 with a reader of 8 taps a side, or ±15 with one of 16. **As one remedy: the
  short reader at 2×, the long one from 4× up**, which is what the cost bar leaves room for.
- **The guard** itself (True peak on), for reference.

Dropped on their aliasing alone, without the full run: the second pass at 16×, with and without a
last clip, and dips on the samples of ±8 and ±24.

### Against the bar

Worst over 2×–16×, the four curve settings and the eight real pieces, 48 kHz; dB over the ceiling,
sample / true peak at +4 · +8 · +18. Aliasing is the largest change against today's on the bar's
sines. Latency is what is added to today's 40 samples; cost is multiplications against today's.

| Remedy | Over, real pieces | Aliasing | Latency | Cost, 2× / 4× / 8× / 16× | Null | Fails |
|---|---|---|---|---|---|---|
| Today | 2.28 / 2.59 · 3.34 / 3.84 · 8.37 / 8.79 | — | +0 | 1.00 / 1.00 / 1.00 / 1.00 | yes | 1 |
| Last clip | 0.00 / 2.42 · 0.00 / 3.42 · 0.00 / 6.23 | +47.5 dB | +0 | 1.02 / 1.01 / 1.00 / 1.00 | yes | 2 by 0.12 dB, **3** |
| Less at the top | 2.01 / 2.34 · 2.63 / 3.21 · 5.38 / 5.38 | +0.0 dB | +0 | 1.00 / 1.00 / 1.00 / 1.00 | yes | **1**, 2 by 0.01 dB |
| Clip and filter again, 4× | 0.45 / 1.42 · 0.67 / 1.93 · 0.61 / 2.81 | +37.3 dB | +24 | 2.37 / 1.61 / 1.29 / 1.14 | yes | **1**, 3, 6 at 2× and 4× |
| Dip on the samples, ±16 | 0.00 / 1.44 · 0.00 / 2.11 · 0.00 / 2.78 | +19.0 dB | +32 | 1.02 / 1.01 / 1.00 / 1.00 | yes | 3 at 8× and 16× |
| Less at the top and that dip | 0.00 / 1.32 · 0.00 / 1.94 · 0.00 / 2.35 | +16.3 dB | +32 | 1.02 / 1.01 / 1.00 / 1.00 | yes | 3 at 8× and 16× |
| **Dip on the wave** | 0.00 / 0.96 · 0.00 / 0.89 · 0.00 / 1.07 | +0.4 dB | +47 | 1.39 / 1.34 / 1.16 / 1.08 | yes | **nothing** |
| Its short reader at every factor | 0.00 / 0.96 · 0.00 / 0.89 · 0.00 / 1.10 | +6.7 dB | +41 | 1.39 / 1.17 / 1.08 / 1.04 | yes | 3 at 16× |
| Its long reader at every factor | 0.00 / 0.52 · 0.00 / 0.63 · 0.00 / 0.97 | +0.4 dB | +47 | 1.76 / 1.34 / 1.16 / 1.08 | yes | 6 at 2× |
| True peak on (the guard) | −0.10 / 0.41 · −0.10 / 0.27 · −0.10 / 0.84 | +0.3 dB | +53 | 1.74 / 1.33 / 1.16 / 1.08 | yes | 5 by 5 samples, 6 at 2× |

White noise, sample peak at +18: 9.7 today; 6.4 less at the top; 1.2 again; 0.0 for every dip and the
last clip.

**The dip on the wave is the only one that passes the six.** What the bar does not show:

- **Aliasing on five sines nobody chose it on** (3, 6, 9, 13 and 17 kHz): at 2× and 4×, within 1.8 dB
  of today's. At 8× and 16× it is up to 7 and 18 dB over, always on the 3 kHz one: at 16×, from −84 to
  −67 dB. **There it would fail point 3 if they had been the bar's.** The True peak guard does
  exactly the same today. It is a slow ripple of the gain beside each harmonic, not a fold far from
  it. The dip on the samples is much worse there: −32 dB, against −73, on 6 kHz at 16×.
- **The cost counts multiplications.** The hold (a running minimum) and the mean are comparisons and
  sums besides, and are not in it. No processor time was measured: the study had no cargo.
- **The latency** goes from 40 to 87 samples (41 more at 2×; it would be padded to one figure). With
  True peak on it is 93 already.
- **The true peak is not promised**: up to 1.2 dB over on real music. That is still True peak's work.
- **The null's domain is the wave's, not the sample's**: a wave that passes between the samples is
  touched even if no sample does. Today's oversampled clip already does that.

### What it takes off

It is a gain, so it takes some level from what is beside each peak. At 4×, hard, against today:

| Dip on the wave | +4 dB | +8 dB | +18 dB |
|---|---|---|---|
| Drums: level lost, dB | 0.00 to 0.03 | 0.01 to 0.08 | 0.05 to 0.60 |
| Drums: samples it moves | 0.07 to 0.52 % | 1.4 to 2.2 % | 11 to 25 % |
| Drums: deepest dip, dB | −1.0 | −1.1 | −3.5 |
| Mixes: level lost, dB | 0.01 to 0.06 | 0.05 to 0.14 | 0.20 to 0.49 |
| Mixes: samples it moves | 5.4 to 37 % | 32 to 84 % | 92 to 100 % |
| Mixes: deepest dip, dB | −2.1 | −3.3 | −8.5 |

### How far from an ideal clip

Under 20 kHz, against the same clip made at 64× and band-limited by long filters; the mean of the
eight real pieces, in dB of the ideal's own level (lower is nearer). Two seconds of each.

| | 2×: +4 · +8 · +18 | 8×: +4 · +8 · +18 |
|---|---|---|
| A plain clip at 1× | −58 · −51 · −39 | −58 · −51 · −39 |
| Today | −72 · −65 · −54 | −83 · −76 · −64 |
| Last clip | −61 · −54 · −42 | −61 · −55 · −42 |
| Less at the top | −72 · −65 · −54 | −85 · −77 · −65 |
| Again | −58 · −52 · −40 | −58 · −52 · −40 |
| Dip on the samples | −48 · −42 · −31 | −48 · −42 · −31 |
| Dip on the wave | −46 · −40 · −28 | −46 · −40 · −29 |
| True peak on | −39 · −34 · −26 | −39 · −34 · −26 |

**This is the dip's price.** Any gain that holds the ceiling is much further from the ideal clip than
today's output, and
further than a plain clip at 1×, folds and all. An ideal clip passes the ceiling too: that is
the first cause above. The dip is by construction a short drop in level round each peak, and on
the sines it added little that was not there.
The number says that it is a different sound, not that it is a worse one; that needs an ear.

### At 44.1 and 96 kHz

| | 44.1 kHz | 96 kHz |
|---|---|---|
| Today | 1.69 / 1.82 · 2.43 / 2.77 · 5.88 / 6.43 | 0.59 / 0.61 · 1.32 / 1.40 · 4.66 / 4.75 |
| Last clip | 0.00 / 1.75 · 0.00 / 2.60 · 0.00 / 4.76 | 0.00 / 0.53 · 0.00 / 1.13 · 0.00 / 2.43 |
| Dip on the samples | 0.00 / 1.75 · 0.00 / 2.53 · 0.00 / 3.02 | 0.00 / 0.31 · 0.00 / 0.73 · 0.00 / 1.14 |
| Dip on the wave | 0.00 / 0.63 · 0.00 / 0.85 · 0.00 / 1.17 | 0.00 / 0.01 · 0.00 / 0.05 · 0.00 / 0.08 |

## Is the copy faithful

`tools/dynfx/tonsor_copy.py` was written from `tonsor.rs`, `dynfx_os.rs` and `terminus_os.rs`.
`tonsor_faithful.py` checks it against what the crate's tests assert and what ADR 0056 records:

| | the copy | the crate |
|---|---|---|
| Interpolator's error, 1 kHz, 2×–16× | 7.2e-5 | under 1.6e-4 |
| Decimator: 5 kHz passes, 30 kHz stops, alignment | pass | the same assertions |
| No overs, 2×–16×, three curves | the input to the bit | the same |
| 1 kHz at +12 dB, over the ceiling | 0.029–0.032 dB | under 0.1; ADR: within 0.034 |
| A plain clip's true peak on the crate's hard case | +1.88 dB | ADR: +1.88 |
| 2× with the misalignment ADR 0056 fixed put back | 2.25 dB over | ADR: 2.26 |
| True peak guard on that case | −0.046 to −0.090 dB | at most 0.05; ADR: −0.045 to −0.072 |
| 7 kHz folds, 1× and 16× | −15.9, −88.3 dB | above −45, and 30 dB lower |

One is not matched to the hundredth: the guard's lower end (−0.090, not −0.072). The copy works in 64
bits with gains already at their targets, and the crate in 32 bits with glides; **the crate itself was
not run**. The 2.4 dB of the face's test was on a song that was not measured here; it is inside the
range found.

## Seen on the way

- **True peak lets true peaks through on hard-driven real material**: up to 0.4 dB over the ceiling at
  +4, 0.3 at +8 and 0.8 at +18 (1.7 on white noise). Its reader falls short at the very top of the
  band, the same reason a longer one does better above. The crate's test holds it to 0.05 dB on one
  case only.
- **The picker describes Tonsor as "under a true-peak ceiling"** (`picker.dev.tonsor.about`,
  `fx.tonsor.about`), with True peak off as it comes in.

## Recommendation

By the bar **the dip on the wave is better than today**, the only remedy that is, and it is the one to
build if the ceiling must hold with True peak off. I would **not build it on these numbers alone**:

- What it repairs matters where the ceiling is the last thing before the converter or the file, and
  there True peak already does it, one click away. On a drum channel in a floating-point mixer, a
  sample 0.3 or 1 dB over the ceiling clips nothing.
- What it changes is larger than what it repairs: it turns the unit from a clipper into a clipper and
  a very fast limiter, for every project that oversamples with True peak off. Whether a drum keeps
  its hit is not something this study measured.

So, in order:

1. **Now, in words and with no change of sound**: say beside the ceiling that peaks may pass it above 1×
   while True peak is off, and correct the picker's line. Other makers do the same: Slate Digital
   call it normal in their bus clipper and offer the limiter after it as an option.
2. **Then the owner's ear**: Drum bus and Hard 808 on real loops, today against the dip, at the same
   level, blind. If he cannot tell them apart, or prefers the dip, build it; if he hears the hit
   soften, stay as today.
3. **If it is built**: a change of its own, with a `DSP_VERSION` bump, goldens changed on purpose and
   47 samples more latency; and a test on noise and drum-like material. Every assertion is green
   today because a 1 kHz sine passes the ceiling by 0.03 dB only.

**Not a last clip**, in any form: at 16× it leaves folds at −21 dB where today has −69.

## The material

Outside the repository, in the owner's study folders; nothing was added to it.

- **Drums**: performances of the Groove MIDI Dataset (Google Magenta, CC BY 4.0) played on recorded
  kits, 48 kHz: Gogodze Phu II, Big Rusty, Unruly and Virtuosity (CC0), DRSKit (DrumGizmo, CC BY 4.0).
- **Mixes**: Josh Woodward, "Morning Blue" (CC BY 3.0; from an MP3 at 44.1 kHz, so its top is already
  gone); and two demos of Cantus's own, "Neon Tide" and "With All Your Heart", both already mastered,
  which makes them harder cases than a mix before its limiter.
- **Made**: an 80 Hz sine with noise 12.6 dB under it, and white noise, only as the worst case.

## Sources

Read on the web unless marked.

- R. A. Orban, "Oversampled differential clipper", [US 6,337,999](https://patents.google.com/patent/US6337999B1/en),
  filed 1998, listed as expired: Tonsor's structure, difference low-passed and subtracted. It assumes an input already
  band-limited, and says that it overshoots unless compensated.
- R. A. Orban, [US 4,208,548](https://patents.google.com/patent/US4208548), 1980: the distortion filtered
  and subtracted, in the analogue.
- Slate Digital, [How we designed the bus clipper](https://slatedigital.com/how-we-designed-the-bus-clipper/).
- J. Armstrong, "Peak-to-average power reduction for OFDM by repeated clipping and frequency domain
  filtering", Electronics Letters 38(5), 246–247, 2002. *Record only; the paper was not read.*
- R. van Nee and A. de Wild, "Reducing the peak-to-average power ratio of OFDM", IEEE VTC 1998,
  2072–2076, doi 10.1109/VETEC.1998.686121. *Record and abstract only.*
- P. Hämäläinen, "Smoothing of the control signal without clipped output in digital peak limiters",
  DAFx-02, 195–198: the limiter's version of the same problem. *Record and abstract only.*
- F. Esqueda, S. Bilbao and V. Välimäki, "Aliasing reduction in clipped signals", IEEE Trans. Signal
  Processing 64(20), 5255–5267, 2016. *Record only.* Left out with antiderivative anti-aliasing: they
  lower aliasing, and do not hold a ceiling.

## To run it again

`python -I -X utf8 tools/dynfx/tonsor_faithful.py`, then `tools/dynfx/tonsor_ceiling.py MODE OUT.csv 5`
with `today`, `remedies`, `rates`, `alias`, `ideal`, `level` or `nulls`. `tonsor_remedies.py` has the
remedies and `tonsor_material.py` the files.
