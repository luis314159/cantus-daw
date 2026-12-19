# Modelling an instrument, and proving it — the lessons every model paid for

Read this before modelling an instrument or writing a measurement that will judge one, and again
before calling a voice done. It is the companion to `docs/RELEASING.md`: the same kind of
document, for the same reason. Every rule below cost something — a wrong law shipped, a day spent
on a measurement that was its own artefact, or an owner listening to four renders and hearing in
seconds what no test had caught. The receipts are named so nobody has to take any of it on faith.

Rules are `M1`, `M2`… so a commit, a test or a review can cite one.

---

## A. The instrument that judges

**M1. Pin every estimator on a signal whose answer you already know, before you believe anything
it says — and pin it on the cases it will actually be asked about.** A block-RMS decay fit is
accurate to 0.003 % on the frequency/T60 pairs a plate really has and cannot read a 100 Hz mode
that died in 0.3 s; pinning it there would have failed a good estimator for a case no instrument
presents. *(Round 43: the crossing estimator pinned to 0.00001 cents over 36 generated sinusoids;
the decay estimator to 0.003 % over 8.)*

**M2. A measurement believed too early is worse than no measurement.** Exemplar's plucked strings
were 31 cents apart; replacing the modelled tuning with a *measured* one left them 13 cents apart,
because the phase-drift estimator reads a real pluck — whose partials each decay at their own rate
— **8 cents** from where it actually sounds. The model was right and the measurement was wrong. It
took a third instrument that owed nothing to either (the spectral peak of the written file, read
from outside the crate) to settle it.

**M3. The window is part of the measurement, and it is where the mistakes live.** Named failures,
all from one round:

- a **3 ms** window is 144 samples, about 330 Hz of resolution: a regression over it fits the
  smearing, and it reported the attack's tilt with the wrong sign;
- a **Hann-windowed 0–20 ms** row attenuates the first millisecond almost to nothing, so it cannot
  see a click *in either file*; calibrating a 1 ms event against it asked for twenty times the
  energy;
- the **maximum over a window** is the level at that window's *start*; a geometric follower
  measured from ten time constants reads 7e−3 of the peak and says nothing about where it is going;
- a **single Goertzel bin** of noise is chi-squared with two degrees of freedom and swings ±5 dB
  on its own — it read 35 dB of "ripple" that was the measurement;
- **density at a band's centre** reads the filter's spreading, not its level: a third-octave
  band-pass at 12.8 kHz on a 48 kHz rate is 5.8 kHz wide;
- a **±12 Hz baseband** cannot see a split of 26 Hz, and a **0.35 % clustering tolerance** merges
  every pair tighter than itself — so neither can be used as evidence against tight pairs.

Before quoting a number, write down what its window can and cannot resolve.

**M4. A judge that reads magnitudes cannot see time.** A beat, a bloom, a click, a coherent attack
and a stroke-dependent colour are all invisible to a third-octave judge. In round 43 the spectral
judge said 4.8 dB a cell — a good figure — while the plate had a 1.4 Hz wobble on its loudest line,
no broadband field at all and an attack 7 dB short. **Three times** it called the render fine and
the owner said no. A model needs time-domain gates (`M20`).

**M5. Judge against a reference take that can carry the question.** Three conclusions in one round
came from a take too short for the decay being measured — DRSKit's files fade over their last
22.5 %, and a soft ride take reads its own file length rather than the cymbal. The decay claim
"40 % long above 3.4 kHz" was withdrawn for exactly this.

**And against the right instrument, established by measurement and not by a path.** The reference
library sits beside two others on this machine, and a whole afternoon's measurements of the ride
were taken against a different kit's ride that happens to live under the same `Mics/Ride/` shape.
It produced a confident, wrong headline - the model's attack "four times too dark and 11 dB soft" -
and the numbers were self-consistent, because a different 20-inch cymbal is still a cymbal. What
caught it was that they disagreed with the file the owner was actually listening to. So before a
reference take is used: identify it. `pair.py --match` between the reference and the file the
listening kit ships reads **0.01 dB over 140 cells** when they are the same recording, and nothing
else does. One command, and it ends the question.

**M6. Separate what the recording is from what the instrument is.** Under 160 Hz the ride
recordings are the **stand and the floor**: two lines at 47.5 and 53.5 Hz that do not move with the
stroke, appear on every articulation and every microphone, and survive the hi-hat being clamped
shut. A plate model is **right** to be 25–37 dB short there, and counting those cells measures the
studio's hardware. A quarter of the round's apparent error was never the model's. `pair.py --above`
exists for this.

**M7. Every number with its null, and with the selection that produced it.** An ESPRIT finds a
band's *strongest* partials — that is why they are the identified ones — so the median of what it
found over-states a typical mode, and the bias grows with the band's density. The same selection
argument bounds the unmeasured modes from above (`M17`). State the selection or the number is
decoration.

**M8. When two instruments disagree, say so, say which you believed and why.** Prefer the one whose
*other* readings have survived a falsification. Round 43's beat counter preferred a narrow split
law; the envelope-wobble measure and the owner's ear preferred a wide one — and the beat counter's
other population did not move when the modal density was raised 30 %, so it was not measuring what
it was thought to. That falsification decided it, not a preference.

---

## B. Fitting a law to data

**M9. Never fit a law to a population you selected by the very quantity you are fitting.** The
split law was fitted to "the beats under 2.5 Hz", which truncates the distribution by construction;
the fit could only reproduce its lower half, and every pair in the instrument then beat between
0.4 and 2 Hz. The owner heard it as a slow vibration within seconds.

**M10. A test that compares a stored number against arithmetic derived from that number tests
nothing.** Exemplar's tuning test did exactly that and could not catch a 13-cent error.

**M11. If a law needs a ceiling to stay physical, the ceiling is the warning.** The constant-0.81 %
split needed a cap from 1.4 kHz up; needing it was the sign that the shape was wrong. A constant
0.86 Hz never reaches its cap. When a guard starts doing work, re-derive the law.

**M12. A band's behaviour is not a mode's behaviour.** On a real instrument a band is *fed*, so its
envelope outlasts its own modes — the ride's 250 Hz band rings 10–12 s while its modes die in
3.6–5.7. Fit per-mode quantities from per-mode measurements and per-band ones from bands, and say
which you are doing. The design predicted this in writing and a band-fitted decay law shipped
anyway, four times too long where the instrument is loudest.

**M13. Read per line before you judge a population.** Those per-line decays looked like noise in
aggregate — 4.4 to 45.6 s — and were steady per line across fourteen takes and three microphones;
every wild value belonged to **one** near-floor line. Judging the population when the question is
about each line is how that was missed for a whole round.

**M14. Say what became an input rather than a prediction.** Using a measured observation curve makes
the band levels an input, and the judge can no longer test them. Name what remains testable — the
decay, the splits, the attack, the per-mode statistics — and name what the physics will have to
**predict** later.

---

## C. The model itself

**M15. Read the physically right quantity before tuning anything.** A microphone hears
**acceleration**, not displacement: reading `Re z` straight into a lane left out `omega^2`, which is
**84 dB across seven octaves**. The render's spectral centroid came out at 121 Hz where the
recording's is 4 606.

**M16. A mode shape takes both signs.** A log-normal weight is always positive, and with every mode
driven from the same side of zero N modes add **coherently** at the attack and incoherently after —
a 32 dB crest where the recording has 19, which is a click with a thin tail and not an instrument.

**M17. What the analysis did not find must sit under its detection floor.** A mode no line reached
took the local median plus 8.4 dB of scatter, so a two-sigma draw landed 17 dB over the median —
louder than every measured line nearby — and became the loudest partial in its region, wobbling its
band at 1.4 Hz. Cap the unmeasured by the weakest measured.

**M18. Drive a derived component by the energy, not by the observed signal.** A band's observed
signal beats at several hertz against its neighbours, but that is **interference at the microphone**
and not an oscillation of the modes' energy — two modes beating do not trade energy. A noise floor
followed from the observed square doubled the shimmer the modes already had.

**M19. A measured level already contains the excitation that produced it.** Do not put a modelled
excitation in front of it; that counts the contact twice, and it cost 10–20 dB above 500 Hz.
Equally, the modes the measurement did **not** reach must carry the modelled excitation themselves.

**M20. A sum of pure modes is not an instrument.** Without a broadband component between the lines,
a plate reads **23 dB** a cell on the late-spectrum lumpiness statistic where the real one reads 10
and a dense field reads 5.57, and it sounds synthetic however good the mode set is. Nothing in a
modal bank closes that gap: four times the density moves it 4 dB. What closes it is a floor 20–28 dB
under the partials.

**M21. A partition must partition.** Choosing the nearest band centre and then testing its edges
drops a frequency that lands exactly on one — a mode fell through and drove no band at all. One
`floor` of a shifted index partitions by construction.

**M22. Name every stand-in and the obligation it carries.** The plate's band field is a *parallel*
path and not the energy-conserving chain: when the chain lands, the field's ratios must be
**re-measured against it** and may go to zero. The test that keeps that honest measures the render,
not the setting.

---

## D. The loop

**M23. Render early and listen, even when it is obviously incomplete.** The first plate render was
wrong by 84 dB and the measurement that said so took minutes. Waiting for the model to be "ready"
would have buried that under three more deliveries.

**M24. The owner's ear is an instrument, and it is the one that finds the mechanisms.** In one round
it found: a plate read as a displacement, an all-positive weight set, a split law 27 times too fast,
a decay law four times too long where the instrument is loudest, a missing broadband field, a shimmer
doubled by its own follower, and a single generated mode louder than every measured one. Each time
what he said was specific enough to locate — "muy grave", "muy vibroso", "una vibración lenta", "un
pico alrededor de 1.1k que sube y baja" — and each time a spectral measure had already passed it.
Give him the shortest thing that lets him say it precisely (`M25`).

**M25. Build the listening tools the ear asks for; they cost an hour and they turn "algo raro" into
a frequency and a rate.** Round 43's set: `listen_plate.py` (both files in step, both analysers live,
a four-band EQ with solo for hunting), `plate_mod.py` (the modulation spectrum band by band — what
rate each range goes up and down), `plate_field.py` (how much of the sound is not its modes),
`plate_beats.py`, `plate_levels.py`, `pair.py --match --above`, `cymbal_look.py --file`. They are in
`docs/DEVELOPING.md` §4.

**M26. Withdraw a claim in its own commit, with the number that killed it.** Four claims were
withdrawn in one round — a 6 Hz split that was the analysis window, a cascade budget that was a
missing `omega^2`, a decay said to be 40 % long against a take too short to say, a modal density
said to be 30 % low on an instrument that proved insensitive to it. A model's history is worth as
much as its state, and a withdrawn claim that is only quietly deleted gets re-derived by the next
person.

**M27. A page is verified by rendering it in a browser, not by running its script.** The
modulation page reached the owner blank twice. The data were right, the drawing code was right, and
a node harness drew all 3 552 cells of it without complaint - because node has no `window`, and the
page declared `const top`, which is a redeclaration of `window.top` and therefore a **parse** error
in a browser. A parse error kills the whole script, so nothing ran at all: no axes, no labels, no
cells. My first diagnosis - that the colour scale was too dark - was true and was not the reason.
The check that would have caught it in ten seconds is the one `CLAUDE.md` already demands of the UI
kit, applied to a page: render it and look.

    chrome --headless=new --disable-gpu --window-size=1100,4200 --screenshot=<abs.png> file:///<abs.html>

With a `window.onerror` trap injected into a copy, the same run prints the error into the title. Any
analysis page a tool writes gets this before it is sent, and the names a browser already owns -
`top`, `name`, `status`, `length`, `origin`, `parent`, `self`, `event`, `location`, `history`,
`screen`, `closed`, `frames` - are never declared at a script's top level.

**M28. Measure a law across the whole row, and print the row.** Tom 1's top-end decay was reported
fitted "to within 5 %" on the strength of two renders - the softest and the hardest - of a row of
nine. The row read 85, 118, 326, 422, 422, 423, 423, 424, 424 ms against a drum flat between 80 and
147: every stroke but the first three was four times too long, and the pair that was quoted was the
one pair that happened to straddle it. Two points cannot see a plateau, a knee or a non-monotone
curve, and a model has all three. The cost of printing nine instead of two is nothing.

**M29. A column that does not move is a mechanism, not a tolerance.** The same row read 422, 422,
423, 423, 424, 424 - a quantity independent of the stroke, in a model where everything is supposed
to depend on the stroke. That is a signature and it names its own cause: it was the glow's own time
constant, whose 25 ms of energy is 345 ms of amplitude, and once the glow is the loudest thing in a
band the band decays at *its* rate and nothing else's. Before fitting a number that is flat, find
what is holding it flat.

**M30. A constant that serves two measures is chosen against both, and the loser is named.** The
glow's time constant steepens the level law as it lengthens and ruins the decay as it lengthens, so
the law alone chose 25 ms and the hard stroke then sat 17 dB too loud at 60-150 ms. Read against the
decay's whole shape it has a real minimum - 15.1, 6.7, **1.1**, 2.1, 7.3 dB at 25, 15, 8, 4 and 0 ms
- and the shape wins because 17 dB of sustain is audible and 0.12 of slope is not. Where the two
disagree after the choice, the residual is written down: tom 1 keeps a hard stroke 50 % long.

**M31. A generated file is generated or it is not.** `pulsus_struck_*_data.rs` says *do not edit by
hand* at the top, and two fitted curves and a new field had been written into it by hand anyway, so
the next run of `emit_kick.py` would have silently undone a day of fitting. Anything measured goes
back into the parameter file the emitter reads, and the test is that re-emitting reproduces what
ships - here to the fifth decimal on three pieces, and on the fourth only because it should have
moved.

**M32. Measure from the samples, never from a file written on the way.** A model microphone
signal is in physical units and can be far over full scale, and `soundfile.write` makes a 16-bit
WAV unless told otherwise. The attack clipped flat moves the -5 dB point late, so a 72 ms decay
read **1 586 ms**. It was caught only because the two render paths - the voice built from a
parameter file and the shipped data through `Bank` - were identical **to the decibel at every
instant** while their files disagreed by a factor of fifteen. Three readings of the night were void
before it was found, among them "the snare's wires ring 1.3 s and lengthen with the stroke", which
measured properly reads 522 -> 360 ms and *falls* with the stroke as the drum does. When a file is
unavoidable, name its subtype and assert the peak.

**M33. A change to the drum invalidates its field, and a new parameter joins whatever its prefix
is stripped with.** The field is fitted as *what the recording holds beyond the modal drum*, so a
loss curve or a time constant that changes the drum changes what is left over: refit it, and check
that the refit's input is the drum being shipped. Both halves bit here. `field_glow_tau` describes
the drum's glow, not the field's level, but it shares the `field_` prefix that `fit_field2` strips
before measuring the bare drum - so every refit of the night fitted the field against a drum whose
glow had no constant and was then shipped with one. The tell was a refit that emitted a
byte-identical data file and still read 0.4-0.7 dB better on the judge.

**M34. Where several gates disagree, the one with a minimum chooses, and the judge outranks a
statistic derived from it.** Tom 1's glow gain at 1, 2, 3, 5 and 8 times the fit: the judge
(`cells.py`, third octaves per stretch at three strokes) reads 3.9, 4.7, 5.4, 6.3, 7.3 dB on the
mid stroke - monotone; the level law reads 1.57, 1.76, 1.87, 2.00, 2.11 against the drum's 2.74 -
monotone the other way; the decay row's error reads 48, 43, 42, 43, 48 % - flat. A flat metric
chooses nothing and two monotone ones only trade, so the gate the model is *fitted* against
decides, and the derived law keeps its gap as a named residual. The glow x8 that the level law
alone had asked for is 3.4 dB wrong to the judge: it bought the slope by making the mid and hard
strokes too bright.

**M35. A new freedom is judged by what refuses it.** A parameter added to make a number better
will make that number better: that is what fitting is. The evidence that it is a mechanism and not
slack is that the piece which should *not* need it refuses it, measurably and in the right
direction. The click's power was added because the snare's contact force reads **0.94** over nine
speeds in the first 20 ms where its recording reads **1.81**; the kick, whose contact force already
reads **2.60** against its own 2.50, gets worse at every power the others want - 3.39 dB at 1.0,
4.77 at 1.5, 5.72 at 2.0 - and ships without it, while the four flat-contact pieces each find a
minimum. Arrange the comparison so that a refusal is possible *before* any fitting begins; a
parameter nothing can refuse has not been tested, only exercised.

**M36. A stage that can only scale cannot fix a split.** The loop that brings a fitted field onto
the recording multiplies every gain in a window by the same correction, which converges when one
feed owns the window and drives all of them into their ceiling when three share it: fitting the
click, the tail and the glow together left the kick with **69 band-gains held at eight times their
first fit** and tom 2 - the one piece the joint fit suits - with none. Before giving a stage more
unknowns, check that every stage downstream of it can still tell them apart; if the correction
cannot separate them, the extra freedom is only reachable where the first guess was already right.

**M37. Every instrument has a dynamic law, it is not the same shape twice, and it must be measured
where it lives.** The law - the slope of the energy over a split frequency against the energy under
it, across a dynamic ladder, window by window - is not a drum measurement. Measured on **two
independent grands** with sixteen velocity layers a note, each the other's control:

| the slope, by window | 0-20 | 20-60 | 60-150 | 150-400 | 400-900 | 900-2000 ms |
|---|---|---|---|---|---|---|
| bitKlavier, C2 | 2.54 | 2.88 | 3.00 | 2.99 | 2.83 | 2.84 |
| bitKlavier, C4 | 2.51 | 2.63 | 2.67 | 2.53 | 2.41 | 1.98 |
| bitKlavier, C7 | 1.51 | 1.47 | 1.19 | 1.10 | 0.97 | 1.19 |
| Salamander, C2 | 3.36 | 3.25 | 3.23 | 3.22 | 3.12 | 3.53 |
| Salamander, C4 | 3.06 | 3.12 | 3.06 | 3.05 | 2.37 | 1.75 |
| Salamander, C7 | 1.54 | 1.65 | 1.94 | 1.26 | 1.72 | 0.87 |

r is 0.96 to 1.00 almost throughout, and the two libraries agree on the shape while Salamander sits
about half a decibel of slope above bitKlavier everywhere - an instrument and a chain, not a
disagreement about the law. Two things follow that a drum would not have taught:

- **It lives in the bass and the middle** (2.5-3.4) and fades to 1.2-1.5 by C7, where there are few
  partials left under 12 kHz to grow into. A velocity sweep that covers only the treble - which is
  what Chorda's `SWEEP_KEYS` does, built in round 40 for the treble's level curve - looks exactly
  where the effect is smallest.
- **It holds past 900 ms.** A struck drum's collapses after 150 (tom 1: 2.10, 2.74, 2.67, then 0.95
  and 0.13) because the nonlinearity lives only while the head is deflected. A piano's does not,
  because the energy a harder strike puts in the high partials stays in strings that go on ringing.
  The late windows are where a crossfade between sampled layers would betray itself.

And the companion finding, which is a *don't*: **the law cannot be measured without the ladder to
measure it on.** Of 657 bowed-string reference files, two notes have a full p/mf/f triple and the
two disagree four to one in the first window (4.32 against 1.01). Three points cannot fit a curve
and two notes cannot be each other's control, so no number was reported for that instrument. When
the reference will not carry the question, say so and buy the reference, rather than publishing the
noise (M5).

---

## E. The gates a voice must pass before it is called done

The spectral judge was never enough. A voice is done when it passes **all** of these, each measured
on a render and not asserted from its settings:

| | gate | tool |
|---|---|---|
| G1 | the third-octave judge per stretch, with the level matched and the bands the recording does not own left out | `pair.py --plate --match --above` |
| G2 | the **late-spectrum lumpiness**, within ~1.5 dB a band of the reference | `plate_field.py` |
| G3 | the **modulation spectrum** band by band, no cell more than ~2 dB deeper than the reference, and no single rate owning a band that the reference spreads | `plate_mod.py` |
| G4 | the **attack**: spectral centroid of the first 5 ms, and the crest, within ~15 % | `cymbal_look.py --file` |
| G5 | the sustain's **statistics**: kurtosis, crest, envelope peak-to-median, KS against a normal | `cymbal_look.py --file` |
| G6 | the **envelope wobble** by rate — the share under 2 Hz especially | `plate_mod.py`, `listen_plate.py` |
| G7 | the owner's ear on a page that lets him filter and solo what he hears | `listen_plate.py` |
| G8 | a pitched voice **sounds its note in its octave** on every render and every second of it (subharmonic summation and the odd/even balance, M38) | `soundlab/octave.py`, `lab.py listen` |
| G9 | the **attack rise** per register and dynamic, no slower than the slowest matched take (M41) | `lab.py listen` |
| G10 | **AIR, GRAIN, BLUNT**: the floor between the partials per band no more than 3 dB over every take; the level's 2-20 Hz motion under twice every take's; the attack's peak over the steady level not 2 dB under the pair's take and 1 dB under the median take (M48-M51) | `lab.py listen` |

G2, G3, G4 and G6 are the ones added by round 43, and each was added because it caught something
G1 called fine. G8 and G9 came from the winds' second round (section F): G8 caught a model that
had played two notes an octave high through every table, and G9 is the owner's "swell". G10
came from the third: each of its three gates is a cue he heard on the engine's renders that every
earlier reading had called fine.

---

## F. Listening like the ear: what the saxophone's second round learned

The modal saxophone (`docs/winds/analysis.md` sections 7-8) had every matched table green when
the owner picked the real take in five folders of six. Each rule below is the measurement that
found why. The tools are `lab.py listen` (the artificial listener: every check below, on any
pitched instrument's renders against real takes) and `tools/listen/` (the listening page and the
chat zip).

**M38. Check the octave on every render, with a method that can hear it.** The tuning loop read
the period. A note in the second register has a period too, so v6-v7 played alto A-flat 3 at
415.5 Hz (the take: 207.5) and tenor D3 at 293.5 (147), and passed. Subharmonic summation (Hermes
1988) together with the odd/even partial balance (a saxophone's second register has its odd
partials 20 dB or more down) catches it. The check must run on the **whole** note, not on the
tuning render: alto A-flat 3 ff passed 0.8 s and flipped after it.

**M39. Gates before any comparison: the right note, the right octave, equal loudness, the room
named.** A table built on renders that did not sound their note is withdrawn whole. Round 1's
tables counted 4-6 renders per version that the model had itself marked failed. With them left
out, v7's median ratio went from 1.06 to 1.00 and STK's from 1.32 to 1.24. Every clip is matched
to -23 LUFS before a spectral or loudness reading; every take carries its room.

**M40. Read the harmonics against the real ones in the steady part, by register and by dynamic,
and give a dynamic its own class when the takes split.** The saxophone's soft class pooled
TinySOL's pp with Weresax's p. The two sat on either side of the model: TinySOL's pp was 12-19 dB
darker from 1.3 to 8 kHz, Weresax's p 6-19 dB brighter. So the pooled calibration moved the pp
half way and stopped. With pp matched against pp takes alone, the pp listening pair's upper-mid
went from +12.6 to +3.7 dB and its sharpness from +0.19 to +0.03 acum.

**M41. Read the attack's rise per register and dynamic, and look for the cause upstream.** The
low ff notes rose in 150-200 ms, against 74 ms for the slowest matched take. The owner heard it
as a swell. The cause was not the attack's settings: shortening the tongue, the ramp and an
overshoot changed nothing or made it worse. The computed bore favoured the octave by 1.1-1.8 dB
against a measured one, so the octave check had lowered the breath to keep the note, and a reed
near its threshold speaks slowly.

**M42. A pp is dark, and a pp that is too bright makes the real one sound "an octave lower".** A
reed instrument's spectrum enriches as the blowing pressure rises (Benade, *Fundamentals of
Musical Acoustics*, 1976). A real pp has little above its fourth harmonic: the two pp takes of
alto C-sharp 4 hold h5 to h12 at 23 to 47 dB under the total. Beside a model 11-13 dB brighter at
1.5-5 kHz, the owner heard the real take as "playing an octave lower, or with its treble cut".
The fault was the model's brightness, not the take's pitch. Check the fix harmonic by harmonic
as well as by band. The pp's own calibration brought the bands to within 4 dB, but harmonics 7
to 12 then read 10-30 JND darker than the takes. They lie 37-47 dB under the total, so the
loudness bands barely see them. The ear has to settle it.

**M43. Read the release only on anechoic takes.** A room's tail looks like a slow release. Copying
the median release of four studio sets (v13) improved the matched release decay from 0.98 to 0.80
and made the ear's readings worse on four of six anechoic pairs. The anechoic takes have the
opposite shape: a gentle -1 to -4 dB, then a stop.

**M44. Weigh a difference the way the ear does, and let that domain choose the fix.** Specific
loudness (sone) on ERB-spaced roex filters, Zwicker sharpness, and short-term loudness for the
attack and the release, every difference counted in JNDs against the spread between two real
takes. Calibrated partial by partial, the colour asked for +2 dB above 450 Hz. Through the ear's
excitation pattern, every set, held-out ones included, read the model 1.5-4 dB short at 315-630 Hz
and 4-7 dB loud near 800 Hz. That second reading was the owner's "more body". Pin every estimator
on a signal with a known answer first (M1): the first periodicity reading was a DFT at exactly f0
and invented a 25 dB difference on detuned real notes.

**M45. Act on a listening pair only when the matched sets agree, and the other way round.** One
pair is one take. The saxophone's Iowa A-flat 4 read h2 +12 dB against the model, but within the
spread of the other sets' takes of that note (excess -4 JND), so it was left alone. The pp pair's
dark top agreed with the only other pp set, so it was acted on. The release improved on the sets
and got worse on the pairs, so it was not kept (M43).

**M46. Map the owner's words onto measurements, and keep the glossary.** From the winds' rounds:

| he says | it measures as |
|---|---|
| «cuerpo», «medios bajos bonitos» | the excitation at 250-700 Hz (body) and 0.7-1.5 kHz (low-mid), at equal loudness |
| «más dulce» / «áspero» | less energy at 1.5-5 kHz and lower sharpness (acum) |
| «suena una octava abajo», «le cortaron los agudos» (of the real take) | the model's upper harmonics too strong (M42), or the model itself an octave up (M38) |
| «swell», «el nuestro es más suave, el real tiene más ataque» | a slow loudness rise in the attack (M41) |
| «aeroso», «más aire» | the breath noise between the partials, re on them |
| «se corta», «se apaga natural» | the release's level curve on anechoic takes (M43) |

**M47. The ear's protocol: blind first, several rounds, and ask what gave it away.** Run a blind
A/B with several rounds per note: one round is a coin. After each answer ask «¿qué te delató?»,
then take a 1-5 rating and a comment per version, with the instant marked. The free text after the
blind answer is the most useful datum of a round. It named the attack on alto A-flat 3 and the
"octave" of the pp, and both became measurements (M41, M42).

The saxophone's fourth round (`docs/winds/analysis.md` section 9) began with the engine's renders.
The owner caught the model on four alto folders of six and said the same thing each time: the
real one is «más gravecito y dulce», ours «más aeroso, menos cuerpo, más agudo y plano»; and on
the low A-flat, the real attack is «más de golpe». Every one of those readings had been inside
the spread between real takes. Five rules came out of finding why.

**M48. A pooled reading is ruled by one band; read the breath band by band.** The noise between
the partials was read pooled over 0.2-8 kHz, and the pooled figure is set by 4-8 kHz, where the
partials are weakest and the model matched. Read per band against every matched pair, the model
was airier in **every** alto set: +6.1 / +4.6 / +2.8 / 0.0 dB at 0.2-1 / 1-2 / 2-4 / 4-8 kHz at
f/ff, +7.0 dB at 0.2-1 kHz at mf. Read the floor re **all** the partials, not the band's own. A
darker tone with the same breath is not breathier (the synthetic test that caught the first
version of the gate). And find what makes the floor before cutting the noise: here the low
band was mostly the cycle-to-cycle shimmer's and jitter's sidebands, not the turbulence. Then
read it note by note: pooled over the range it was +6 dB, but A-flat 3 and C-sharp 4 were at
their takes and A-flat 4 9 dB over. A flat cut left 01's note breathy and made 04's 4-8 dB
drier than every take; the cut that matched follows the register.

**M49. Read the motion by rate: a model can be too grainy and too still at once.** The level's
motion at 2-20 Hz was 0.2-0.4 dB in the model against 0.04-0.10 in every set. The pink wander
ran to 20 Hz. Meanwhile the colour's and the pitch's slow wander, at 0.3-2 Hz, was a third of
Iowa's player's. One "fluctuation" reading would have averaged the two faults away. When a noise
generator is unit-rms whatever its band, lowering its top moves all its power into the slow
band: the first try put 1.4 times the old slow wander under 3 Hz and lost two notes to another
register (M38). Filter the part you want gone; do not reshape the whole. Then read the depth
at each rate against the takes: with the grain gone the model's level still moved 0.28 dB at
~1-3 Hz and 0.15-0.26 dB under 1 Hz, against the takes' 0.05-0.09 and 0.04-0.10. The level
follows the breath's wander, so it was the breath's wander that was cut, to a quarter; turning
the level's follow off made it move more, because the oscillation's own answer runs the other
way. **And read what moves, not only how much: the level, or each partial re the level.** A
real saxophone's level hardly moves while its colour (each partial's share) moves 0.26-0.42 dB
above 1 Hz. The model had it the other way round, its partials moving together. Filtering every
wander at once left the level right and the colour still (0.11-0.20 dB); the held-out sets'
per-partial flutter caught it. The colour is the embouchure's wander (zeta), which was left to
run to 20 Hz at three times its depth.

**M50. The ear judges the pair: rank against the take he hears, as well as the median.** In a
blind A/B the listener compares the model with one take. Iowa's anechoic alto ff has 3-5 dB more
body (200-800 Hz over 1-4 kHz) than the model. TinySOL's and Weresax's takes sit on the model's
other side, so against the median the model read fine (body/bright 0.4 JND, null 2.7) while
against the pair it read 3.1 JND. `lab.py listen` now prints a second ranking, against the
pair's take. When the pair and the other sets disagree, say which one the ear chose. Here it
chose the anechoic one, which M6 also prefers: the instrument without a room.

**M51. An attack is its peak as well as its rise, and the peak has a register law.** The rise
gate (G9) passed 04. What the owner heard was the peak: every alto set's f/ff takes overshoot
their steady level by 3-5 dB at the bottom of the instrument (MIDI 49-58) and by 1-2 dB above.
The engine's 04 peaked +2.1 dB against the pair's +4.4. Read the peak over the steady level
within 150 ms of reaching -20 dB, and the time from -20 to -1 dB, per note across the range
before deciding the law (`atk_law`'s table in analysis 9).

**M52. Model the gesture before the stand-in: the tongue holds the reed.** A tongued attack is
the tongue pressing the reed shut while the breath builds, then letting go. Its stand-in had
been a ramp and an overshoot in the mouth pressure, and an overshoot pushes the low notes to the
octave (analysis 8.1). A force on the reed itself, released at the tongue's release, took alto
C-sharp 4 ff from 52-75 ms to 29-37 ms to reach -1 dB (3 seeds), tenor B-flat 2 ff from 45-62 to
28. Tenor D3 f went from 48-132 to 34, and its breath search no longer had to lower the breath
to hold the octave (2 seeds of 3 had needed it).
Only then add a stand-in for what the loop cannot make: the low notes' +3 dB accent on the level
(A-flat 3 ff: peak 2.2 to 3.1-3.8 dB over its steady level, the takes 3.2-4.4).

The glossary (M46) grows:

| he says | it measures as |
|---|---|
| «aeroso» | the floor between the partials re all of them, **per band** and **per note**, 0.2-1 kHz first (M48); and the level's grain at 2-20 Hz, heard as breath (on 02 it was the only gate the engine failed) |
| «plano» | the level moving and the colour still, where a real horn is the reverse: the level's grain at 2-20 Hz and its depth at every rate, and each partial's motion re the level, against the takes (M49); and the note's slow shape, 0.2-1.1 dB/s over the held note |
| «más gravecito y dulce» (of the real take beside the model) | body/bright (200-800 Hz over 1-4 kHz) against **the pair's take** (M50), and the hiss of M48, which the ear hears as brightness |
| «más de golpe» | the attack's peak over the steady level and its -20 to -1 dB time (M51) |

---

## What this leaves open for Tympanum's plate, as of 2026-12-01

1. **The mode set's spacing statistics - and a claim withdrawn.** This file said, on the day it
   was written, that the identified lines come in frequency **families** and that the generator should
   cluster them. A negative control (`M7`; 400 draws of 94 points from a Poisson process carrying the
   found lines' own smoothed density) falsifies it. Observed against that null: gaps' sd/mean **0.90**
   where the null gives 0.98-1.08; four groups of four or more where the null gives 2-3 (p = 0.14-0.33);
   64 groups where the null gives 61-64; and **9** gaps under 6 Hz where the null gives 16-20
   (p ~ 1.00). The lines are not clustered. They are mildly **repelled** - there are fewer close pairs
   than chance, not more. Normalised spacings (each gap over its local mean) read P(s < 0.3) = 0.129
   against 0.259 for Poisson and 0.068 for GOE level repulsion, and sd 0.77 against 1.00 and 0.52.
   That is the signature of a **few independent repelled sequences interleaved** - a plate's symmetry
   classes - which is "families" in the only sense the data support: not clusters in frequency, but
   ladders that each repel internally and ignore each other.

   Two confounds are not yet separated, and neither can be waved away (`M7`): the identification
   **merged** poles closer than 0.35 % (1.4 Hz at 400 Hz, 10.5 at 3 kHz), which deletes small gaps and
   so manufactures the very repulsion measured; and it found **94 of the ~255** modes Weyl predicts, a
   37 % thinning which drives any statistic towards Poisson and so can only have hidden repulsion, not
   made it. Simulating K interleaved GOE ladders and putting them through the same merge and the same
   thinning reproduces the measurement at **K = 3-4**; without the merge it takes K = 2. So the answer
   is between 2 and 4, and the merge has to be measured out before the generator is built on it - by
   injecting pairs of known separation (3, 5, 8 Hz) into a render and running the real identification
   over it, which is the detector's own pinning signal (`M1`).

   What is already safe to build on: an even lattice of doublets is wrong, and it is wrong in the
   **opposite** direction from clusters. The generator should draw K interleaved sequences with
   Wigner-repelled spacings whose densities sum to Weyl's.

2. **The nonlinear chain**, with four measured signatures waiting for it: a band outlasting its own
   modes by 2–3×; the 2 kHz and 4 kHz octaves peaking at 261 and 487 ms where a linear bank peaks at
   the strike; a hard stroke reading 5–10 dB brighter at 3–10 kHz than a soft one; and the broadband
   floor the band field currently stands in for (`M22`).
3. The strike through the drum's Hunt–Crossley contact, the zone shapes, the kit wiring, and the
   end-to-end path through `CantusApp::assemble` — none of the plate is reachable from the app yet.
4. Owner-only, and in `docs/beta-checklist.md`: his ear on the finished kit against a recording.
