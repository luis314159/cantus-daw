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
