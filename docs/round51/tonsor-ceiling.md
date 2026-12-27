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
