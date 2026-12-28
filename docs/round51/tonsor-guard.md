# Tonsor's True peak lets true peaks through — a study (round 51)

With True peak on, Tonsor's output still passes its ceiling between the samples: up to 0.4 dB at +4 dB
of drive and 0.8 dB at +18 on real pieces, 1.7 dB on white noise (`tonsor-ceiling.md`, "Seen on the
way"). Someone who sets it to −1 dBTP trusts that figure. Which part leaks, and what stops it.

## The bar, written before measuring

Known when this was written: the figures above; the guard's parts and numbers, read in the Rust (a 4×
reader with 16 taps a side, a hold of ±20 samples, a mean of ±16, an aim 0.1 dB under the ceiling, 53
samples of latency); and a suspicion that the reader is what leaks, since a longer one did better in
the last study. No part had been measured apart, and no remedy tried.

**The judge.** A better reader than the unit's own and than the crate's reference (129 samples long,
which goes blind above about 0.47 of the sample rate): the whole piece rebuilt at 8 points a sample by
its own Fourier transform, exact up to half the sample rate, and refined by parabolas. The crate's
reference is reported beside it.

**The cases.** The eight real pieces, bass with noise, and white noise of `tonsor-ceiling.md`, with 10 ms
fades at their cut ends (a cut is a click that no music has); drive +4, +8 and +18 dB over a ceiling
of 0; the four curve settings; 1× to 16×; 48 kHz. The remedy chosen, at 44.1 and 96 kHz too.

A remedy **passes** only with all of these, True peak on:

1. **It holds**: no true peak more than 0.1 dB over the ceiling, on any piece, white noise included.
2. **It does not pay with level**: on each real piece, against today's guard, at most 0.1 dB of mean
   square less at +4 and +8, and 0.3 dB at +18.
3. **It does not alias**: the nine sines of the last study (3, 5, 6, 7, 9, 11, 13, 15 and 17 kHz at +8 and
   +18, hard, 48 kHz): what is on no harmonic is within 3 dB of today's guard, or under −90 dB.
4. **The nulls stay, to the bit**: with nothing over, the input delayed; with True peak off, nothing in
   the unit changes at all.
5. **The latency** is the configuration's alone and at most 48 samples more than today's 53.
6. **The cost**: the unit's multiplications a sample with True peak on, its two meters included, at most
   1.25 times today's at the same factor.

Among those that pass: least latency, then least cost, then least aliasing; a tie goes to the simplest.
If none passes, that is the result, and the closest is named with what it misses.

**Which part leaks** is asked by replacing one part at a time with a perfect one: the reader by the
judge's own; the gain's shape by one wide enough to be flat round every peak.

**Terminus and the others.** Every unit that reads with the same code is listed. Those that hold a
ceiling with it are measured by the same judge on the same pieces, as they are; no bar is set for them
and nothing in them is changed here.


---

# Results

Everything below was written after measuring; the bar above is as it was committed. Figures are dB
over the ceiling (true peak, the bar's judge) unless they say otherwise.

**What was measured.** A copy of the guard in Python (`tools/dynfx/tonsor_guards.py`), which now has the
released unit to stand on: beta.24's Tonsor, run as a CLAP (`clap_unit.py`), is the copy to 9e-7 without
the guard, at 1× to 16×, and to 1e-6 with it. That check found the copy's guard holding one sample too
long; it is fixed. The true peaks in `tonsor-ceiling.md` that were checked again with the fix are the same
to three decimals.

**It is worse than the last study said**: up to +1.49 dB on real pieces and +3.15 on white noise. The judge
of that study went blind where the leak is.

## Which part leaks

**The reader.** Hard, no knee; one part at a time made perfect; only cases where today's passes 0.1 dB, and two at
+4:

| piece | drive, factor | today | perfect reader | flat gain | both |
|---|---|---|---|---|---|
| rock | +18, 1× | +0.46 | -0.04 | +0.19 | -0.09 |
| rock | +18, 4× | +0.47 | -0.07 | +0.19 | -0.10 |
| hip hop | +18, 1× | +0.59 | -0.04 | +0.18 | -0.09 |
| hip hop | +18, 4× | +0.68 | -0.05 | +0.26 | -0.10 |
| jazz | +18, 1× | +0.10 | -0.09 | +0.02 | -0.10 |
| jazz | +18, 4× | +0.15 | -0.10 | +0.11 | -0.10 |
| pop | +18, 1× | +0.44 | -0.06 | +0.25 | -0.10 |
| Morning Blue | +18, 1× | +0.53 | -0.05 | +0.50 | -0.10 |
| Neon Tide | +18, 1× | +0.28 | -0.07 | +0.24 | -0.10 |
| Neon Tide | +18, 4× | +0.36 | -0.07 | +0.34 | -0.10 |
| With All Your Heart | +4, 1× | +0.62 | -0.05 | +0.59 | -0.10 |
| With All Your Heart | +18, 1× | +0.90 | -0.04 | +0.82 | -0.09 |
| With All Your Heart | +18, 4× | +1.42 | 0.00 | +0.60 | -0.06 |
| bass with noise | +18, 1× | +1.19 | +0.05 | +1.02 | -0.08 |
| bass with noise | +18, 4× | +1.65 | +0.18 | +1.56 | -0.07 |
| white noise | +4, 1× | +1.21 | +0.06 | +0.87 | -0.08 |
| white noise | +18, 1× | +2.40 | +0.35 | +2.19 | -0.07 |
| white noise | +18, 4× | +3.10 | +0.63 | +2.47 | -0.03 |

- **A perfect reader with today's hold and mean** keeps every real piece at the ceiling or under it. Noise
  driven +18 still passes by up to +0.63: there the wave turns faster than the gain between two samples,
  and that is the smoothing's share.
- **A gain flat round every peak, with today's reader,** still leaks: neither the hold nor the smoothing is what
  lets the pieces through.
- **Why the reader.** It reads 16 samples a side: exact to about 0.44 of the sample rate, blind close to half of
  it. A clip at 1× puts harmonics and folds right up there, and an oversampled one leaves what its decimator's
  slope lets by. The wave between two samples up there is told only by samples far away.

## What does not fix it

**A longer reader alone.** What is missing lies in the last one to three hundredths under the edge, so the
error falls slowly with the length: 60 samples a side (99 of latency, 1.5 times the guard's
multiplications) still leaves +0.69 on real pieces and +1.87 on noise, and fails 243 of the 600 cases.

## What does

**Take off what cannot be read, only where the guard acts.** A low-pass a hair under the edge; the reader reads
that sound, and the gain is made from it. The low-passed sound comes in over the gain's own window and stays
250 ms after the last over, so a passage that keeps touching the ceiling keeps one sound. What is left can be
read cheaply in two steps: the halfway points, then the quarters from those at twice the rate.

**When to act was the hard part, and only the whole bar showed it.** Two forms missed before the one that holds.

- *When a sample or the low-passed sound is over.* Four sizes (A to D, below), 600 cases each: ten pieces, three
  drives, four curves, 1× to 16×, 48 kHz:

  | guard | real pieces, +4 / +8 / +18 | bass with noise | white noise | cases over 0.1 dB | by the crate's reference |
  |---|---|---|---|---|---|
  | today | +0.63 / +0.76 / +1.49 | +0.86 / +0.94 / +1.68 | +1.22 / +2.23 / +3.15 | 276 of 600 | +1.68 |
  | longer reader | +0.14 / +0.18 / +0.69 | +0.32 / +0.49 / +1.16 | +0.55 / +1.07 / +1.87 | 243 of 600 | +0.08 |
  | A | +0.21 / +0.28 / +0.04 | -0.01 / -0.02 / +0.02 | +0.93 / -0.01 / +0.09 | 26 of 600 | +0.76 |
  | B | +0.21 / +0.28 / +0.06 | -0.01 / -0.02 / +0.01 | +0.93 / -0.01 / +0.08 | 26 of 600 | +0.76 |
  | C | +0.21 / +0.28 / +0.05 | -0.02 / -0.03 / -0.01 | +0.86 / -0.02 / +0.06 | 26 of 600 | +0.73 |
  | D | +0.21 / +0.28 / -0.04 | -0.02 / -0.03 / -0.04 | +0.93 / -0.02 / -0.02 | 26 of 600 | +0.76 |

  The same 26 each: overs at the edge that no sample shows and that the low-passed sound has not, where nothing
  had set the guard off for 250 ms (hip hop at +8 with the analog knee, With All Your Heart at +4, noise at +4).
- *Reading the sound as it came by a plain reader too, 16 samples a side.* Held all 600 at 48 kHz and all 240 at 44.1,
  and let 6 of 240 through at 96 kHz, white noise all, by up to +0.40.

What holds reads **what was taken off** by itself: a narrow band just under the edge, so a filter made for it alone
gets much nearer the edge than one that must read everything (its halfway points, 24 samples a side; its quarters
follow from the half turn it makes from a sample to the next). Put back on the low-passed sound's points, it is the
sound as it came. The smallest size and the largest, over the whole bar again:

| guard | real pieces, +4 / +8 / +18 | bass with noise | white noise | cases over 0.1 dB | by the crate's reference |
|---|---|---|---|---|---|
| today | +0.63 / +0.76 / +1.49 | +0.86 / +0.94 / +1.68 | +1.22 / +2.23 / +3.15 | 276 of 600 | +1.68 |
| A | -0.04 / -0.03 / +0.04 | -0.01 / -0.04 / +0.02 | -0.03 / -0.01 / +0.09 | 0 of 600 | +0.07 |
| **D** | -0.06 / -0.06 / -0.04 | -0.02 / -0.06 / -0.04 | -0.04 / -0.02 / -0.02 | 0 of 600 | -0.02 |

D never passes the ceiling at all: the nearest is 0.02 dB under it (white noise, +18).

| | low-pass, a side, at 0.465 of the rate | reader, a side | latency | multiplications |
|---|---|---|---|---|
| today | | 16 | 53 | 96 |
| A | 23 | 20, then 4 | 81 | 130 |
| B | 27 | 20, then 4 | 85 | 138 |
| C | 31 | 20, then 4 | 89 | 146 |
| D | 31 | 24, then 4 | 93 | 154 |

**A departure from the bar.** Its tie rule, least latency among those that pass, picks **A**: 81 samples (it held at
48 kHz; it was not run at the other rates). **D was chosen instead**, 93 samples, on fresh material: the uniform noise and
synthetic drums of the Rust tests, which no size had been chosen on, at 5, 9 and 19 dB over the ceiling and 1× and 4×. There
A passes by up to **+0.26 dB**, B by +0.19, C by +0.16 and D by **+0.02**. Twelve samples more (a quarter of a
millisecond) are worth a promise that holds. The coordinator accepted it as a departure (2026-12-27).

**What is independent evidence, and what is not.** Everything here was found after the bar was written, and the way of
knowing when to act was changed twice after seeing the bar's own cases. So the 600 and the 480 cases say that the guard
holds them; they are no longer evidence for anything else. The only independent evidence is the fresh material: the noise
and drums above, and the gentler drives below. The sizes came from coarse looks at three seconds of the hardest pieces.
A first four were dropped for aliasing: a reader that ripples makes the gain tremble (a 5 kHz sine at 16×, +7 dB over
today's folds at −69 dB).

## What it costs

| | today | D | the bar |
|---|---|---|---|
| latency, samples | 53 (1.1 ms at 48 kHz) | 93 (1.9 ms) | ≤ 101 |
| the unit's multiplications a sample and channel, True peak on, meters in, at 1× | 288 | 346: 1.20 times; less at any other factor | ≤ 1.25 |
| nine sines, what is on no harmonic, against today's | | +1.9 dB at most, there at −74 dB; the worst of each factor equal to 0.1 dB | ≤ +3 |
| level against today's, real pieces, mean square | | −0.02 … +0.06 dB | ≥ −0.1, −0.3 at +18 |
| nulls: ten pieces at a true peak of 0.5, 0.95 and 0.98 | | no sample changed | to the bit |

**And the last of the band, while it acts.** At 48 kHz it is flat within 0.03 dB to 20 kHz and 2.6 dB down at 22;
at 44.1 kHz flat to 19 kHz and 1.2 dB down at 20; at 96 kHz the cut is over 44 kHz. The bar did not ask about
this. Under 22 kHz it changes the clipped sound as much as today's guard does (hip hop at +4: −34 dB against
−35; rock −43 both); over it, it takes more (−30 against −35 in all).

At 44.1 and 96 kHz, 240 cases each (1× and 4×):

At 44.1 kHz:

| guard | real pieces, +4 / +8 / +18 | bass with noise | white noise | cases over 0.1 dB | by the crate's reference |
|---|---|---|---|---|---|
| today | +0.27 / +0.37 / +0.81 | +0.62 / +0.89 / +1.77 | +1.22 / +2.25 / +3.10 | 115 of 240 | +1.66 |
| **D** | -0.08 / -0.07 / -0.06 | -0.05 / -0.06 / -0.04 | -0.04 / 0.00 / -0.02 | 0 of 240 | -0.03 |

At 96 kHz:

| guard | real pieces, +4 / +8 / +18 | bass with noise | white noise | cases over 0.1 dB | by the crate's reference |
|---|---|---|---|---|---|
| today | -0.01 / +0.14 / +0.47 | +0.56 / +0.89 / +1.80 | +1.35 / +2.09 / +3.08 | 61 of 240 | +1.84 |
| **D** | -0.09 / -0.08 / -0.07 | -0.05 / -0.05 / -0.03 | -0.04 / +0.01 / -0.02 | 0 of 240 | -0.03 |

The nearest is +0.01, white noise at 96 kHz; every real piece stays 0.05 or more under.

**What can still pass.** Below the bar's drives, +0.5 to +3 dB, 80 cases: nothing over +0.01. **The start of a noise** can still pass:
in 9 of 120 noises of half a second, driven until they clip from their first hundredth of a second, by up to +0.34
(today's guard lets every one of 40 through, half of them by more than +1.38). A reader that saw everything would still
miss 7: bringing the low-pass in over 33 samples moves the wave at the edge tens of samples away. A crossfade of
121 samples leaves 1 of 120, at 80 samples more of latency than the bar allows. No piece here starts like that.

## Terminus, Culmen and the others

The reader, `terminus::os::TruePeak`, is in:

| where | what it does with it |
|---|---|
| **Tonsor** | the guard, and the input's and output's meters |
| **Terminus** | the limiter's detector, a second true-peak stage after it that aims 0.15 dB lower, the meter |
| **Culmen** | Terminus as its ceiling, aimed 0.05 dB lower still |
| **the export's loudness step** | Terminus (`cantus-export`, `limited`) |
| **the loudness meter, the master's, Speculum, Comparatio** | they only read with it |

None of them shares Tonsor's guard. Measured as released (beta.24, the plug-ins themselves), True peak on,
ceiling −1 dBTP, 48 kHz; Tonsor there is the guard before this one:

| unit | latency | real pieces, +4 / +8 / +18 | bass with noise | white noise |
|---|---|---|---|---|
| Tonsor, 1x | 53 | +0.63 / +0.60 / +0.90 | +0.58 / +0.76 / +1.22 | +1.27 / +2.23 / +2.41 |
| Tonsor, 4x | 93 | +0.48 / +0.61 / +1.45 | +0.84 / +0.78 / +1.78 | +1.30 / +2.15 / +3.18 |
| Terminus, Clean | 186 | +0.19 / +0.14 / +0.14 | +0.45 / +0.45 / +0.46 | +0.95 / +1.17 / +1.18 |
| Terminus, Loud | 186 | +0.29 / +0.31 / +0.42 | +0.67 / +0.69 / +0.69 | +1.18 / +2.03 / +2.16 |
| Terminus, Loud, clipper | 218 | +0.40 / +0.84 / +1.61 | +0.83 / +0.86 / +1.87 | +1.24 / +2.37 / +3.33 |
| Culmen, as it comes | 186 | +0.14 / +0.09 / +0.09 | +0.40 / +0.40 / +0.41 | +0.90 / +1.12 / +1.12 |

So **they leak too**, less as they come: on real pieces Terminus +0.19 and Culmen +0.14, both on With All Your Heart
alone, every other piece within 0.04 of the ceiling or under it; Terminus's Loud style +0.42; with its clipper on, which puts sound at the
edge as Tonsor does, as much as Tonsor's old guard (+1.61). The export's loudness step is Terminus in its default style, so
a file exported at −1 dBTP can read −0.8 on material like that. Which of Terminus's parts leaks was not studied; it reads with
the same reader. The meters and the crate's own reference see most of it only in part, so no test of ours would have shown it.

## What is written, and what is not known

- The guard: `crates/cantus-dsp/src/tonsor_guard.rs`, its tests beside it, `DSP_VERSION` 27 (`r51/integration` is
  already past it: the integrator renumbers), the tip's milliseconds in both languages, the manual, the
  plug-in's page and ADR 0056.
- **It has been compiled and run**, in debug, on Windows, after `tools/dynfx/tonsor_guard_mirror.py` had followed its
  steps one by one in f32 (6e-7 from the study's model).
- **Red first.** The old guard put back behind the new tests fails three of them: every one of the 12 cases of the ceiling test
  is over (+1.34 to +3.63 dB), a burst goes 0.76 dB over, and what follows an over is not as it came once the stay
  ends. With the new guard those cases read −0.07 to +0.02 dB, and Tonsor's 23 tests pass.
- **`cantus-dsp`: 1 691 pass, 0 fail, 130 ignored.** **`cantus-engine`: 1 678 pass, 4 fail, 27 ignored**; `fx_tonsor`, `fx_speculum`,
  `fx_contract` and the null and latency tests are among the green. The four, none in code this branch touches:
  - `fx_snap`: Fluctus and Lapsus, both already found and mended on `r51/integration` (`eecb96eab`), which this branch does not have.
  - `inst_chorda`, a tuning not designed within 60 s: 4 of 4 pass alone.
  - `inst_stream_review` and `inst_stream_review2`, one block of a file read late in real time: the disk's reader against a fixed
    time (200 ms; 10 ms a block) on a machine at full load. With the load at its height they failed 8 of 8 and 9 of 9 alone;
    with it down, the first passed 10 of 11 and the second 2 of 6, then 8 of 10. Their code is the integration's, where they passed. The second
    has not been seen steady here: run it on a quiet machine.
- **`cantus-plugins` without its editors: 104 pass, 2 fail.** Every exported plug-in, hosted by Cantus, sounds as the native insert. The
  two are the missing words for Δ and Fluctus's trigger, already written on `r51/integration` (`5b86df8b2`).
- Clippy with warnings as errors is clean on `cantus-dsp` and `cantus-engine`. It first asked for one spelling of the guard's
  constant check, changed, and Tonsor's 23 tests were run again after it.
- **Not run**: everything that needs `cantus-ui`, which does not compile at this branch's base (Cribrum's and Lapsus's faces, closed
  later on `r51/faces`): the factory presets' loudness (`crates/cantus-ui/tests/preset_render.rs`), the words, and the plug-ins with their
  editors.
- Nobody has listened to it.
- **Just under the ceiling**: the guard acts from its aim, 0.1 dB under, as the old one did; but the last of the band taken off can
  raise a peak a few hundredths (0.05 dB on *With All Your Heart*, found in Terminus's study). So a sound within 0.05 dB
  of the aim may bring the filter in. Lower than that, it comes out as it went in, to the bit.
- The meters still read as before, so the output's meter can show less than a sound at the edge has. Behind the
  guard that sound is gone, and it reads right.

---

# The filter's coming and going

The last of the band goes only while the guard acts, so it comes and goes. That must not be heard.

## Its bar, written before measuring

Known when this was written: the low-pass's response (at 48 kHz flat to 20 kHz, −2.6 dB at 22; at 44.1 flat to 19 and
−1.2 dB at 20), its crossfade (33 samples, a straight line) and its stay (250 ms). Nothing had been measured in time.

**The material**, twelve seconds each, at 44.1 and 48 kHz (at 44.1 the filter reaches lowest):

- **a steady bright pad**: four notes of seven detuned saws each, every harmonic up to 0.499 of the rate and no filter,
  swelling and falling 2 dB every four seconds;
- **cymbals**: Big Rusty's (CC0) sizzle crash and ride from the close microphone, played in eighths with a crash every
  bar, ringing down through the ceiling.

Each into the unit's hard curve at 1× and 4×, its loudest sample 0.3, 1.5 and 4 dB over the ceiling: from an over now
and then, which is when the filter comes and goes most, to one that never leaves.

**Against what**: today's guard, and the new one with its filter left on from the first sample to the last.

**The limits**, in the top octave (thirds of an octave at 10, 12.5 and 16 kHz, and 18 to 20 kHz):

1. **No step.** With the filter and without it, no third's level differs by more than 0.1 dB, nor 18 to 20 kHz's by more
   than 0.5. (Of a wide band, a listener notices from about half a decibel; near 20 kHz, few hear anything.)
2. **No click.** What the guard plays minus what it plays with the filter always on, under 17.8 kHz: in every 10 ms and
   every critical band, at least 40 dB under the sound there, or under the threshold of hearing with full scale
   at 100 dB SPL. (A tone hides what is some 38 dB under it in its own band at the top; noise hides far more.)
3. **No modulation.** In frames of 20 ms, no third's level moves against the always-on guard's by more than those same
   0.1 and 0.5 dB from its lowest to its highest; and the top octave's level against the input's trembles, frame to
   frame, at most 0.02 dB rms more than it does behind today's guard.

If it misses, the remedy is looked for here, before anything is final.

## What was measured

`tools/dynfx/tonsor_guard_edges.py`: 24 cases, the filter coming in 4 to 13 times in the twelve seconds.

| | the limit | pad, 44.1 kHz | cymbals, 44.1 | pad, 48 | cymbals, 48 |
|---|---|---|---|---|---|
| step, thirds at 10, 12.5 and 16 kHz | 0.1 dB | 0.005 | 0.005 | 0.005 | 0.005 |
| step, 18 to 20 kHz | 0.5 dB | 0.09 | 0.08 | 0.00 | 0.00 |
| movement, the thirds | 0.1 dB | 0.013 | 0.010 | 0.008 | 0.008 |
| movement, 18 to 20 kHz | 0.5 dB | 0.27 | 0.28 | 0.02 | 0.02 |
| top octave's trembling over today's | +0.02 dB | +0.001 at most | +0.001 | under it | +0.001 |
| the click, band by band and frame by frame | −40 dB | **−19.9** | −44.7 | −40.4 | **−38.6** |

**No step, no movement, no trembling** near the limits. **The click misses its limit as written in 3 of the 24**: the pad at
44.1 kHz, 1.5 dB over, at 1× and 4×, and the cymbals at 48, 1.5 dB over, at 1×. What those are, looked into after seeing them:

- They are not the crossfade. A crossfade with no corners (3m² − 2m³) was tried and gains nothing. They are the low-pass's
  own ripple, some 49 dB under the sound at any frequency, in a frame where one narrow band falls quiet for 10 ms: two of the
  pad's detuned voices cancel there, and the frame half in and half out of the crossfade does not cancel with them. The worst
  is at −86 dB of full scale.
- The limit forgot what a band has beside it. Counting that, as the limit's own reason did (the loudest of the bands round
  it, 15 dB less a band up and 25 a band down, and of the 10 ms round it), the worst of the 24 is **−55.5 dB**. This
  reading was chosen after the miss, so it explains it; it does not pass the limit as written.
- Beside what the guard does by holding the ceiling at all, read the same way: today's −34 to −4 dB, the new one's
  −31 to −5. In every case the filter's coming and going is 26 to 54 dB under the guard's own work.

So nothing is changed for it: no figure here says it can be heard, and the one missed says the limit was drawn too
simply. Ears have the last word, as for the rest.

---

# For the integrator

**Two tests that break RELEASING L3** (a timing test compares with a reference timed beside it, never with a fixed time). Not
touched here; both are the integration's own, and neither runs any code of this branch:

| test | its fixed time | in the whole suite | alone, the machine at its fullest | alone, later |
|---|---|---|---|---|
| `cantus-engine`, `inst_stream_review`: `a_late_start_two_or_three_octaves_up_is_kept_ready_at_its_level` | 200 ms | failed | 8 of 8 failed | 10 of 11 passed |
| `cantus-engine`, `inst_stream_review2`: `fast_fresh_notes_stream_in_real_time_as_in_memory` | 10 ms a block | failed | 9 of 9 failed | 2 of 6 passed, then 8 of 10 |

The second has never been seen steady here, so its cause is not known to be the load alone (L12).

**Still owed**, because they need `cantus-ui`, which does not compile at this branch's base:

- `crates/cantus-ui/tests/preset_render.rs`: the factory presets' loudness, with Tonsor's new guard, and with Terminus and Culmen
  once their change is in.
- The words tests: every new or changed string of this branch in both languages.
- The plug-ins with their editors (`cantus-plugins` with its default features).

**`DSP_VERSION`**: 28 here (Tonsor's guard 27, Terminus and Culmen 28); the integration is at 29 with three rows of the sax's. Renumber
these two after them, do not merge the rows. `send_tap`'s golden moves with the second (`terminus-ceiling.md`, "What was run").
