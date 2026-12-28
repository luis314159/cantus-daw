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

---

# Results

Everything below was written after measuring; the bar above is as it was committed. Figures are dB over the ceiling on
the bar's judge unless they say otherwise. The tools are `tools/dynfx/terminus_*.py`.

**In short.** What leaks is, again, the reader: both of Terminus's detectors read a true peak up to 0.2 dB low on music, and
far more on what the clipper leaves. Tonsor's way holds it, set *beside* today's safety stage and not in its place, so
that a sound never near the ceiling is not touched. It holds everywhere, and **misses the bar in two places**: its
multiplications are 1.34 times today's where 1.25 was allowed, and in 1 case of 80 it touches a sound that
stands exactly at the ceiling and never passes it. The export can be put right by itself, without touching the unit.

## The model

It has the released plug-in's delay in 28 of 28 cases. It agrees to 1e-5 in most, and **misses the 1e-5 the bar asked for,
by the letter, in at most 1.4 % of the samples of a case**: up to 1.4e-4, and in one place 3.5e-4 (0.003 dB), in the
styles whose release follows the programme. That is under anything read below, so it was used; but it was the bar's
condition and it was not met to the letter.

## Which part leaks

One part at a time made perfect:

| piece, case | before the safety stage | today | first reader perfect | last reader perfect | twice the margin |
|---|---|---|---|---|---|
| With All Your Heart, Clean +4 | +0.25 | +0.19 | 0.00 | −0.09 | +0.12 |
| With All Your Heart, Loud +4 | +0.48 | +0.30 | −0.03 | −0.12 | +0.15 |
| With All Your Heart, Loud and clipper +18 | +1.82 | +1.61 | +0.33 | −0.09 | +1.46 |
| rock, Loud +18 | +0.57 | +0.42 | −0.01 | −0.12 | +0.27 |
| Neon Tide, Loud and clipper +18 | +0.60 | +0.45 | 0.00 | −0.09 | +0.30 |
| white noise, Loud and clipper +18 | +3.48 | +3.33 | +0.89 | +0.04 | +3.18 |

- **A perfect reader in the safety stage alone holds every case**: real pieces at −0.09 or under. In the first detector alone
  it does not.
- **The gain's shape is not at fault, nor is the margin**: 0.15 dB more of it lowers everything by 0.15 dB and cures nothing.
- The reader has 16 samples a side and hears little above 0.46 of the rate. *With All Your Heart* has −37 dB of its energy
  over 22.3 kHz, and is the worst of the masters.

## How Clean, Loud and Loud with its clipper differ

- **Clean** moves its gain over the whole 2 ms of look-ahead and lets go in 40 ms. So slow a gain adds next to nothing at the edge
  of the band: what leaks is what the reader misses in the sound that came in. +0.19 at most.
- **Loud** comes down in 0.3 ms and lets go in 2.5. A gain that quick spreads the sound up to the edge, where the reader
  does not hear it: +0.31 at +8, +0.42 at +18.
- **With its clipper** the tall peaks are cut before the gain. What the clipper changes is filtered at 0.40 of the rate, so
  it leaves the sound's own edge whole while the rest comes down: the edge weighs more, and that is what the reader
  does not hear. +0.40, +0.84 and +1.61 at +4, +8 and +18, all three on *With All Your Heart*.
- Punch and Bus lie between Clean and Loud. Safe is slow, and leaks as Clean does.

## The bar

True peak on, ceiling −1, 48 kHz; the worst of each group at +4 / +8 / +18.

| | real pieces | bass with noise | white noise | over the limit |
|---|---|---|---|---|
| **today**: Clean | +0.19 / +0.14 / +0.14 | +0.45 / +0.45 / +0.46 | +0.95 / +1.17 / +1.18 | 9 of 30 |
| Punch | +0.27 / +0.27 / +0.27 | +0.63 / +0.64 / +0.65 | +1.05 / +1.21 / +1.69 | 11 of 30 |
| Loud | +0.29 / +0.31 / +0.42 | +0.67 / +0.69 / +0.69 | +1.18 / +2.03 / +2.16 | 13 of 30 |
| Bus | +0.21 / +0.17 / +0.17 | +0.47 / +0.48 / +0.49 | +0.95 / +1.17 / +1.18 | 9 of 30 |
| Safe | +0.19 / +0.19 / +0.19 | +0.21 / +0.21 / +0.21 | +0.60 / +0.60 / +0.60 | 9 of 30 |
| Loud, clipper | +0.40 / +0.84 / +1.61 | +0.83 / +0.86 / +1.87 | +1.24 / +2.37 / +3.33 | 16 of 30 |
| the export's settings | +0.09 / +0.08 / +0.08 | +0.36 / +0.35 / +0.35 | +0.94 / +1.11 / +1.13 | 9 of 30 |
| **banded, beside**: Clean | −0.08 / −0.09 / −0.03 | −0.05 / −0.05 / −0.04 | +0.02 / −0.04 / −0.04 | 0 of 30 |
| Punch | −0.09 / −0.06 / 0.00 | −0.05 / −0.05 / −0.05 | −0.01 / −0.04 / −0.03 | 0 of 30 |
| Loud | −0.09 / −0.09 / −0.06 | −0.09 / −0.07 / −0.09 | −0.07 / −0.06 / −0.06 | 0 of 30 |
| Bus | −0.05 / −0.09 / −0.01 | −0.04 / −0.04 / −0.05 | −0.02 / −0.03 / −0.03 | 0 of 30 |
| Safe | −0.09 / −0.09 / −0.06 | +0.03 / −0.03 / +0.02 | +0.08 / 0.00 / +0.01 | 0 of 30 |
| Loud, clipper | +0.03 / +0.01 / −0.07 | −0.08 / −0.07 / −0.07 | −0.04 / −0.06 / +0.07 | 0 of 30 |
| the export's settings | −0.06 / −0.09 / −0.09 | −0.03 / −0.04 / −0.05 | −0.01 / +0.02 / −0.01 | 0 of 30 |

**The remedies:**

- **A longer reader, beside**: one least-squares filter of 60 samples a side, and no filter in the sound. Over the limit in 6
  of 30 with Clean and 10 with the clipper (+0.33 on a real piece, +1.04 on noise). As in Tonsor, no
  reader of a reasonable length hears the last sliver. Fails clause 1.
- **Banded, beside**: today's stage whole, its reader and its margin. A second reader, Tonsor's, speaks only when a
  true peak passes the ceiling by 0.03 dB; there the last sliver of the band is taken off and what is left is held 0.1 dB
  under.
- **Banded, instead**: the same in the old reader's place, acting as today's does from just under the ceiling. It holds
  better (−0.08 or under on every real piece) and costs next to nothing, but it touches what is never over in 19 cases of
  80, and puts up to 4 dB more off a sine's harmonics, at −76 dB. Fails clauses 2 and 5.

Banded, beside, against each clause:

| | the limit | measured | |
|---|---|---|---|
| 1 holds, real | +0.05 | +0.03 | passes |
| 1 holds, the noises | +0.1 | +0.08 | passes |
| 1 not lower than today's, where today's held | 0.1 dB | 0.088 | passes |
| 2 never over, never touched | 0 samples | 0 in 79 of 80 cases, **1 of 80 changed** | **misses, at the ceiling itself** |
| 3 loudness, +4 and +8 (+18) | 0.1 LU (0.2) | 0.023 (0.077) | passes |
| 3 any third to 16 kHz | 0.1 dB (0.2) | 0.032 (0.087) | passes |
| 3 18 to 20 kHz | 0.5 dB (1.0) | 0.047 (0.087) | passes |
| 3 what differs under 17.8 kHz | −40 dB (−34) | −53 (−42) | passes |
| 4 the click, by masking | −40 dB | −57 | passes |
| 4 no step, movement or trembling | 0.1 and 0.5 dB, +0.02 | 0.011 and 0.29, +0.016 | passes |
| 5 sines: no more off the harmonics | +3 dB | 0.0 | passes |
| 6 latency | +48 samples | +40 | passes |
| 6 multiplications | 1.25 times | **1.34** | **misses** |

- **The one that is touched** is *With All Your Heart* through Clean with its true peak exactly at −1.00. Filtered, that peak
  stands 0.05 dB *higher*, and the sound's own is read 0.04 high; the new reader takes it for an over, and the last of the
  band goes for a quarter of a second. With the peak 0.03 dB lower, nothing in the 80 cases changes. So the honest promise is
  "never within 0.05 dB of the ceiling, never touched", and not the one the bar asked for.
- Of the 168 cases on real pieces, 64 come out as today to the bit: nothing there passed the ceiling.
- **The cost.** 288 multiplications a sample and channel in the filters today, 98 more. With the clipper on, which costs
  the most, it is 1.19 times. No way was found under 1.25 that leaves alone what is never over: *instead* is
  1.01 times because it takes the old reader out, and the old reader is what makes the output today's. These are
  counts, not times: nothing has been timed.
- **At 44.1 and 96 kHz** (Clean, Loud with its clipper, the export's settings; the pieces resampled): 0 of 180 over. At 44.1
  the worst real piece reads 0.00 where today's reads +0.54, and white noise +0.02 where it reads +3.41; the change to the
  sound is within clause 3 (0.015 LU, a third by 0.035 dB, 18 to 20 kHz by 0.13, −58 dB). At 96 the real pieces have
  nothing up there and come out as today to the bit; only the two noises leak today (+2.93), and are held.

**What was adjusted after seeing cases**, so that it is known: the second reader first spoke from the ceiling itself, and it
chattered on steady sines (4 dB more off the harmonics), since both gain stages leave everything they hold standing
at the ceiling, where two readers never agree to the hundredth. It was moved to 0.015 dB over, and then to 0.03
after hip hop with Clean, its true peak exactly on the ceiling, still changed. Every figure here is at 0.03, run
again whole. It was not moved again for the one case left: a fourth setting on the same eight pieces would prove nothing.

## The export

The loudness step uses Terminus Clean over the finished file, up to six times, and decides and reports with the short
reader. So its file reads high, and it says it does not.

| to −9 LUFS, ceiling −1 | today: reads | it says | exact: reads | loudness off the target, today | exact |
|---|---|---|---|---|---|
| With All Your Heart | **−0.91** | −1.09 | −1.00 | −0.03 LU | −0.03 |
| Neon Tide | −1.05 | −1.09 | −1.00 | −0.20 | −0.11 |
| Morning Blue | −1.10 | −1.10 | −1.00 | −0.03 | −0.02 |
| rock, drums alone | **−0.91** | −1.10 | −1.00 | −3.12 | −3.21 |
| hip hop, drums alone | **−0.92** | −1.13 | −1.00 | −3.77 | −3.84 |
| jazz, drums alone | −1.09 | −1.09 | −1.00 | −1.18 | −0.88 |

- **"Exact"**: the export reads the whole file with the study's judge, in blocks; if it is over, the limiter's ceiling goes down
  by the excess and the pass runs again; if there is some to spare, up by it; a last trim of the level settles it. Where the limiter
  works, **every real piece reads −1.03 to −1.00**, inside the 0.05 dB asked for.
- **A file that never reaches the ceiling still reads what it reads**: *With All Your Heart* at −14 LUFS is not limited and
  stays under −5.
- **The loudness** of a mix lands as near its target as today, or nearer. Drums alone miss it today by up to 3.8 LU and still
  do: Clean cannot take them there. Two of them land 0.08 LU further off, because today they got there by going over. So
  "within 0.05 LU of the target" is met by the mixes where it is met today, and not by those.
- **The time**: up to 8 passes where today makes 6, and the judge takes 74 to 141 ms for each second of a channel in numpy on
  a loaded machine. In Rust it has not been measured.
- **It says what it did**: the true peak in the export's report must be the exact one, or the report goes on being up to 0.2 dB kind.
- **Nothing else changes**: no `DSP_VERSION`, no master, no plug-in. A 16-bit dither, which comes after, adds about
  0.003 dB. MP3 and Ogg overshoot after that by themselves; this does not cover them, today or then.

## What an old project hears

- **Who changes**: a project with Terminus or Culmen on, True peak on, *and* a true peak that passes the ceiling, or comes within
  0.05 dB of it.
  Neither unit is on by default. The *Mastering* starter puts Culmen on the master, so projects born from it have one.
- **What changes in those**: the peaks that went over come down to the ceiling, by what the first table says. The loudness
  goes down 0.02 LU at most at +8 and 0.08 at +18; no third moves 0.03 dB (0.09); while it acts, and for 250 ms after, what is over
  0.465 of the rate goes (22.3 kHz at 48, 20.5 at 44.1).
- **What does not**: everything else, to the bit. The delay grows by 40 samples (0.8 ms at 48 kHz) in every project that has the
  unit with True peak on; the engine makes up for it in playback, and someone playing live through it feels those
  0.8 ms.
- Saved projects, presets and automation are the same.

## Found on the way

- **Culmen** has the same stage, aimed 0.05 dB lower, so the same remedy is its own. Its bands were not modelled: only as it
  comes.
- **The mastering assistant** (`crates/cantus-ui/src/mastering.rs`) sets and checks its ceiling with the short reader, so what
  it says is up to 0.2 dB kind too. **The meters** as well. Neither is changed by either remedy.

## What is proposed

1. **The export first**, "exact", with its report. It is what the promise is about, it touches nobody's sound, and it
   needs no version bump.
2. **Terminus and Culmen, "banded, beside"**, if its two misses are accepted: 1.34 where the bar says 1.25, and the 0.05 dB under the
   ceiling. Taking it would be a departure from the bar, and is not this study's to decide.
3. The assistant and the output's meter read with the exact reader, or say that they are estimates.

Nobody has listened to any of this, and no Rust has been written for it.

---

# What was decided, and written

1. **The export**: written, first. See below.
2. **Terminus and Culmen**: accepted, if the whole unit takes no more than 1.25 times what it took, measured in release with True peak
   on; and the promise becomes "never within 0.05 dB of the ceiling, never touched".
3. **The mastering assistant** reads whole files off line, so it reads exactly. **The live meters** stay, if they follow the published
   method. They do:

## The live meters against the standard

`tools/dynfx/true_peak_standard.py`: Annex 2 of ITU-R BS.1770 (its own 48 coefficients, copied from the document and not from our crate)
and the cases 15 to 23 of EBU Tech 3341, which ask a meter for +0.2 / −0.4 dB. Exact is this study's judge.

| dB, against exact | the published filter | our live meters |
|---|---|---|
| Tech 3341, cases 15 to 19: sines | −0.30 … +0.05 | −0.003 … 0.00 |
| Tech 3341, cases 20 to 23: one loud period in a sine | −0.13 … −0.01 | −0.013 … −0.007 |
| sines at 0.45 of the rate, the worst phase (the document says up to −0.55) | −0.44 | −0.01 |
| the eight real pieces, as they are | −0.09 … +0.02 | −0.14 … 0.00 |
| the same, clipped 8 dB in | −1.12 … +0.01 | −0.50 … +0.01 |
| bass with noise, white noise (and clipped) | −0.31, −0.35 (−0.83, −0.79) | −0.16, −0.21 (−0.29, −0.09) |

- **All nine cases pass, for both.** Our meters do what the Annex asks (four points a sample, a low-pass, the largest) with a longer filter and a
  parabola between the points, and nowhere here read further from the truth than the published filter, but for one piece as it is
  (*With All Your Heart*: −0.14 against −0.09).
- **They stay as they are.** On released music another meter built from the document reads within 0.1 dB of ours. On hard clipped music
  the published filter itself reads up to 1.1 dB low: that is the standard's own limit, which it states for sines alone.
- The manual says it in both languages: a live reading is an estimate by that standard, and the export's is exact.

## The export, written

`crates/cantus-dsp/src/true_peak_exact.rs` is the reader, `crates/cantus-export/src/process.rs` its use, and
`crates/cantus-export/tests/ceiling.rs` the proof: it writes the WAV, reads the bytes back with `hound` and judges them with a reader that shares
nothing with ours (the whole file in one transform, in f64).

**Red first.** With the export as it was, 24 files of 24 are wrong: a plain song and the same with noise at the edge of the band, at 44.1, 48 and
96 kHz, 16 bits with both dithers, 24 bits with dither and 32 float, to −9 LUFS under −1 dBTP.

| | the file reads | the report said |
|---|---|---|
| song | −1.06 / −0.96 / −1.09 (44.1 / 48 / 96) | −1.11 / −1.10 / −1.11 |
| song with a bright edge | **−0.33 / −0.51 / −0.45** | −1.10 / −1.15 / −1.10 |

**Green.** The same 24 files, judged the same way: the file reads **−1.0046 to −1.0121**, the report said −1.0005 to −1.0063, **never lower than
the file** and at most 0.01 dB above it; the loudness −8.99 to −9.04 LUFS. On the screen the figure has two decimals, rounded up.

Two misses on the way, both ours:

- The first version added 0.001 dB to what the reader said. On four files of the 24, and on the quiet one that needs no limiting, the report was up
  to 0.0004 dB kinder than the file: the reader itself can read 0.002 dB low when there is noise up to half the rate. It adds 0.005 now, and
  the file is held 0.006 under.
- An old test of the export judged "stops at the ceiling" with the short meter, and failed when the file was right. It uses the exact judge now.

**What it costs**, four minutes of stereo at 48 kHz, release, one thread. The machine was full, so the range is of three rounds:

| | seconds |
|---|---|
| one pass as it was: the limiter and the short meter | 20–32 |
| the loudness and the exact peak, alone | 4.4–6.7 |
| a file that needs no limiting, all of it | 9–15 |
| **all eight passes** and the last word on the stored samples | **174–331**, about 21 s a pass in the quiet round |

The export made up to six passes before, so the worst case goes from about 118 s to 174 in the quiet round: 1.5 times. The limiter is nine tenths of a pass, and the
exact reader one tenth. Eight are made only when the target cannot be reached (−2 LUFS here, which stopped at −6.5).

**MP3 and Ogg say "before encoding"**, both. The decoded file goes over what the export promised:

| to −9 LUFS under −1 dBTP | said | decoded | decoding four minutes |
|---|---|---|---|
| MP3 320 | −1.00 | **−0.84** | 1 s |
| MP3 128 | −1.00 | −1.33 | 1 s |
| Ogg 320 | −1.00 | **−0.86** | 2 s |

Reading it back would be cheap, but Cantus carries a decoder for Ogg and not for MP3 (`symphonia` is there for the tests only), and one format with an exact figure and the
other without would be harder to read than one sentence for both. An MP3 decoder in the application would settle it.
