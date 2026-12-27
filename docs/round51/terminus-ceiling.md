# Terminus, Culmen and the export at their true-peak ceiling — a study (round 51)

A file exported at −1 dBTP must read −1 on an exact meter. Today it can read −0.8 (`tonsor-guard.md`, "Terminus, Culmen
and the others"). Terminus is on masters that exist, so what stops the leak must also leave them as they are wherever it
can, and say what they hear where it cannot. This is a study: no Rust is changed by it.

## The bar, written before measuring

Known when this was written: beta.24's plug-ins at a ceiling of −1, over it on real pieces by up to +0.19 dB (Clean),
+0.42 (Loud), +1.61 (Loud with its clipper), +0.14 (Culmen), and on white noise by +1.12 to +3.33; that all read with
the 16-samples-a-side reader that Tonsor's old guard had; Terminus's parts and numbers, read in the Rust; and what held
Tonsor's ceiling (`tonsor-guard.md`). Not known: which part of Terminus leaks, and no remedy had been tried in it.

**The judge** is the one of `tonsor-guard.md`: the whole piece rebuilt at 8 points a sample, exact to half the rate.

**The units.** A model of Terminus in Python, whole: the clipper, both stages, the safety stage, every style. It counts
only once it agrees with the released plug-in to 1e-5 on real pieces. **Culmen** as it comes is Terminus aimed
0.05 dB lower; its own bands are not modelled. **The export** is Terminus Clean with 5 ms of look-ahead, run over the
finished file, again until the loudness lands.

**The cases.** The eight real pieces, bass with noise and white noise; gain +4, +8 and +18 dB; ceiling −1;
Clean, Punch, Loud, Bus and Safe as they come, Loud with its clipper full, and the export's settings; 48 kHz. The
remedy chosen, at 44.1 and 96 kHz too.

A remedy **passes** only with all of these, True peak on:

1. **It holds**: on every real piece no true peak more than **0.05 dB** over the ceiling, in every setting; on the two
   noises, no more than 0.1. A file that reads *under* the ceiling breaks no promise, so the other side is no
   clause; how far under it lands is reported, and a remedy may not land more than 0.1 dB lower than today's.
2. **Never over, never touched**: on material whose true peak never passes the ceiling, the output is today's to the
   bit, apart from the delay; and with True peak off nothing in the unit changes.
3. **It changes the sound of what it works on little**: on each real piece at +4 and +8, against today's output, lined
   up: loudness within 0.1 LU, every third of an octave to 16 kHz within 0.1 dB, 18 to 20 kHz within 0.5, and the
   difference under 17.8 kHz at least 40 dB under the music. At +18, which nobody masters at, twice that is allowed.
4. **Nothing comes and goes that is heard**: the limits of `tonsor-guard.md`, "The filter's coming and going", on its pad
   and cymbals, its click read with what masks it.
5. **It does not alias or distort more**: nine sines (3 to 17 kHz, +8 and +18): what is on no harmonic within 3 dB of today's,
   or under −90 dB.
6. **The latency** is the configuration's alone and at most 48 samples more than today's; **the cost** at most 1.25 times
   today's multiplications a sample.

Among those that pass: the least change to the sound (clause 3), then latency, then cost.

**The export may have its own remedy**, since it has the whole file and all the time it wants: it is asked for clause 1,
for the loudness landing where it does today (within 0.05 LU of the target), and for how much longer it takes.

**Asked too, with no limit set**: which part leaks (the first detector, the gain's shape, the safety stage's reader, its
0.15 dB of margin, the clipper's residual); how Clean, Loud and Loud with its clipper differ and why; and what an old project
hears after the `DSP_VERSION` bump: which projects change at all, by how much, and what does not.
