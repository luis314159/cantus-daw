# Winds: what makes a model saxophone unlike a real one — the deep analysis

The owner listened to W0's two baselines (STK's Saxofony and Scavone's cyclone, `docs/winds/w0.md`)
and was not convinced; he asked for deeper analyses — phase, frequency and their change in time,
the level of each frequency over time — to find what makes them different, and for a better model.
This is that work: new estimators pinned on signals of known answer, run on matched real notes from
four alto and three tenor sets against the baselines; a ranked list of the differences against
the spread between real horns; and a new Python model, `modal_sax.py`, improved step by step
against that list. Python only, in the sound lab; no audio in git (it is all under
`F:\projects\winds-analysis\`).

**Results in short.** The baselines differ from real saxophones most in: a release that
stops dead (STK +1041 dB/s, 12.8x the spread between real horns), a 5.7 Hz tremolo (STK, 11.5x),
a frozen pitch whose partials do not move together (2-2.9x), a slow attack built upside down
(3.3-3.7x), a colour too bright at soft dynamics that hardly opens up loud (1.4-1.6x), and
(cyclone) hoarse cycle-to-cycle roughness and hiss (12-49x). Real vibrato is mostly colour, not
pitch. The new model's last step (v7) brings the median ratio from STK's 1.32 to 1.06, the
features over 1.5x from 10 to 3, and on the sets it was not calibrated on, from 11 to 0 (median
0.98). Measured only: the owner's ear decides (section 6).

**Withdrawn in round 2 (section 7.1).** The v7 figures above counted renders that did not sound
their note: v6-v7 played alto A-flat 3 and tenor D3 an octave up (415.5 Hz for 207.6, 293.5 for
146.8), and 4-6 renders per version that the model itself had marked failed (mostly alto 78 and
tenor 70) were measured as the note. With them left out, every table recomputed: v7 1.00 / 3 over
1.5 (held out 0.92 / 0), STK 1.24 / 10 (1.22 / 11). The section 5 table keeps the numbers as
they were first reported; 7.1 has the corrected ones.

**Round 2 (section 7).** What gave v7 away to the owner's ear was the octave on alto A-flat 3 and
tenor D3, a balance short of body (250-700 Hz) and heavy in the low-mid (0.7-1.5 kHz), and the
release. v8-v12 fix the octave, recalibrate the colour in the ear's domain, apply the "voicing"
only under the measured tone-hole cutoff, and recalibrate per dynamic class. The result is a
median ratio of 0.90 with 1 feature over 1.5 (held out 0.83 / 1). The release is still what the
ear's measure finds first: a copy from the calibration sets (v13) carried their rooms and was
not kept. Measured only.


## 1. The estimators, and what each was pinned on (MODELLING M1, M3)

Three new lab modules, `tools/soundlab/soundlab/{partials,cycles,transients}.py`, tested in
`tests/test_winds_deep.py` (10 tests) on `tests/synth_deep.py`'s notes of known answer, at f0
104, 233 and 466 Hz (a tenor's low A-flat to an alto's B-flat 4).

| reading | method | pinned on | what its window cannot see |
|---|---|---|---|
| each partial's level, instantaneous frequency, phase | heterodyne on the split's phase path (`psync.split`, which follows a vibrato cycle by cycle), Butterworth 4 forward-back at bw = min(0.3 f0, 80 Hz), read every 1 ms | levels within 0.05 dB under a 30-cent vibrato; known relative phases within 0.01 rad | a movement faster than bw (31 Hz at 104 Hz); the first and last 1/bw s |
| the floor beside each partial | the same at k + 1/2 through a narrower filter (0.12 f0), scaled to bw | a clean tone's SNR over 60 dB (it read 35 dB before the narrower filter: the half-way point is only f0/2 from a partial) | a floor that is not flat near the partial |
| relative phase psi_k = theta_k - k theta_1 and its spread | circular mean and sqrt(-2 ln R) over the steady window | spread under 0.01 rad on a steady shape | rooms (below) |
| fluctuations per modulation band | each partial's dB and cents band-passed 0.5-3, 3-8, 8-20, 20-40 Hz (Butterworth 4) | a 30-cent 5.5 Hz vibrato reads 21.2 cents rms (30/sqrt 2) within 2 %, and leaks under 0.5 cent into 8-20 Hz | a band whose lower edge is under 2 / window (left out) |
| coherence across partials | the median correlation, and the first principal component's share, of the partials' band-passed level (or frequency) | common modulation r over 0.99; independent ones r within 0.1 of 0 and PC1 under 0.3; a common 0.5 dB movement under -30 dB noise r over 0.95 | partials under 25 dB SNR are left out (their wobble is the noise's) |
| spectral vibrato | each partial's level regressed on the pitch, both band-passed at the vibrato's rate | partials sweeping a fixed resonance: every slope within 3 % of the resonance's own slope / 1200 | a room: **see 2** |
| colour law within a note | the level above 1.5 kHz regressed on the level under it, frame by frame, 0.5-15 Hz | partials over 1.5 kHz moving beta times as much: beta = 1, 2, 3 within 2 % | a note whose level hardly moves (under 0.02 dB sd: left out) |
| jitter and shimmer (Praat's local) | each cycle's **event** (the period's most prominent extremum), its time by a parabola over +-2 % of a period on the note low-passed at min(12 f0, 6 kHz), upsampled 4x | i.i.d. Gaussian period and level errors within 12 % and 6 % of 1.128 sd; a clean tone under 0.01 %; noise at -30 dB adds under 0.1 % | the first version (a whole-period cross-correlation) read **0.45** of the truth: a period-long window averages each cycle with its neighbour. Withdrawn in the same commit (M26) |
| attack | each partial's -20 dB crossing re the fundamental's; the fundamental's 10-90 % rise; its pitch at 5-80 ms; the non-harmonic power before it | delays within 2 ms; the glide within 3 cents from 10 ms (from 40 ms at 104 Hz: its 31 Hz filter smears the first 25 ms); a breath of -30 dB within 1 dB, its 44 ms lead within 5 ms | events shorter than 1/(2 bw), 6-16 ms |
| release and room | each partial's fall over its first 20 dB; the Schroeder integral's -5..-25 dB slope from the release | known decays within 5 %; a 1 s room read 1.1-1.6 s, no room the instrument's own 0.6 s | a room shorter than the instrument's own ring-down |
| noise | W0's pitch-synchronous split (`psync`): the noise per octave re the harmonics, its period-locked share; plus the residual per third octave | (W0's pins) | the split counts *any* change over 7 cycles as noise: a partial's fast wander adds to the low octaves' "noise" |

## 2. The room, and how it was kept out of the comparison

A recording carries its room. Pinned on synthetic notes (`SpectralVibrato.test_a_room_scrambles_it`
and the probe in the commit): a 0.5 s room only **10 dB** under the direct sound multiplies the
spectral-vibrato slopes by up to 10, drops the level coherence across partials from 0.97 to
0.24, raises the 8-20 Hz pitch flutter from 0.08 to 1.5-4.6 cents and the waveform-shape churn
from 0 to 0.3-0.6 rad — while the frequency coherence (0.99), the jitter (0.14 vs 0.14 %) and the
partial levels averaged over a note barely move. So:

- **room-sensitive readings** (spectral vibrato, level coherence, phase churn, crest, release
  decay) are marked `room?` in every table, and the spectral vibrato is read on **Iowa's
  anechoic** vibrato takes only;
- the **release-to-room** reading (T60 from the Schroeder integral) is printed per set:
  Iowa (anechoic) reads 0.46 s — the players' own taper, not a room — the others 0.31-1.40 s;
- every comparison is **per set first** and against the **spread between real horns** at the
  same note and dynamic (section 3), so a reading that only a room produces shows as a wide null,
  not as a model fault.

## 3. The comparison: matched, against the spread between real horns

`deep.py` measures 116 reference takes of twelve notes (alto 56, 61, 66, 68, 73, 78; tenor 46,
50, 55, 60, 65, 70; every dynamic and articulation the catalogue has: Iowa 1997 alto ff vib and
non-vib, anechoic; TinySOL alto pp/mf/ff; Karoryfer Weresax alto p/f; Good-sounds alto and tenor;
VCSL tenor mf/f and vib; SaxTimbre tenor pp-ff) and each model at the same notes at pp, mf and ff,
2.5 s held. Each reading is made on the note's own steady window (at most 1.6 s; the slow
fluctuations on the whole sustain), levels re the note's own total or fundamental — so neither
the take's length nor its loudness enters.

The ranking (`deep_figs.paired`, written to `matched-<model>.txt`): for every feature, the
**null** is the median |difference| between two takes of *different sets* (horn, player, room) at
the same note and dynamic class (soft pp/p, mid mf, loud f/ff); the model's distance is the median
|model - reference| over every reference take at its note and class; **ratio** = model distance
/ null, and **consistency** the share of pairs whose difference has the median's sign. A ratio over
1 with a consistency near 1 is a difference that is larger than the one between two real
saxophones and goes the same way every time. Plus the dynamic law across a ladder (centroid and
slope, soft to loud, per set and note). SaxTimbre's long tones start inside the note (every
partial at once, 1 ms after the first sound): its attacks are left out.

## 4. What makes the baselines unlike a real saxophone, ranked

From `matched-stk.txt` and `matched-cyclone.txt` (`F:\projects\winds-analysis\`), largest
first, kept only where the ratio is over ~1.4 **and** the sign is consistent (over ~0.75): a
difference larger than the one between two real horns, the same way every time. Figures are in
`F:\projects\winds-analysis\figs\`.

| # | the difference | STK: model - real (ratio, consistency) | cyclone | audible? | figure |
|---|---|---|---|---|---|
| 1 | **The release stops dead.** Real notes fall at 34-172 dB/s over the first 20 dB (Iowa, anechoic: the player's own taper, T60 0.46 s), the **upper partials first** (the note darkens as it dies) | +1041 dB/s (12.8, 1.00) | +912 (11.2) | yes: a cut, a click at every note's end | `release-alto.png`, `release-tenor.png` |
| 2 | **A tremolo where the real note has none.** STK's level carries a 5.7 Hz periodic peak 23 dB over its neighbours in the level's spectrum; a real held note's level has no periodic peak (2 dB is the null) | +23.3 dB (11.5, 1.00) | +1.7 (1.0) | yes: a regular wobble | `fluctuation-psd.png` |
| 3 | **A frozen pitch.** The real pitch wanders slowly (0.5-2 Hz power 22 dB more) and every partial moves with it (frequency coherence 0.42-0.96 across partials); STK's pitch hardly moves, so what little its partials do is independent | -21.7 dB (2.07, 0.88); coherence -0.60 (2.87, 0.95) | -15 dB (1.42) | likely: the "electronic" steadiness; to be confirmed by ear | `fluctuation-psd.png`, `features.png` |
| 4 | **The attack: too slow, upside down.** The real fundamental rises 10-90 % in 23-132 ms (median 57); partials 2-5 arrive 3-13 ms **after** it. STK takes 260 ms and its upper partials come **first** (by 18 ms); cyclone takes 470 ms | rise +206 ms (3.3, 0.90); build -18 ms (3.7, 0.62) | +414 ms (6.5); -69 ms (9.4) | yes (the rise); the order: by ear | `attack-alto.png`, `attack-tenor.png` |
| 5 | **Too bright at soft and mid dynamics, and it barely brightens soft to loud.** The real alto's envelope (re the note's total) is flat to ~700 Hz, dips near 900 Hz, holds a plateau at 1-1.5 kHz and is 40 dB down by 4.5 kHz; slope -8.5 to -14 dB/oct at mf, TinySOL pp -21.8 | centroid +188 Hz (1.63, 0.75), slope +2.9 dB/oct (1.62, 0.92), brightening -0.54 oct (1.37, 0.77) | centroid -198 (1.44), odd/even -10.6 dB (2.83: a clarinet-like hollow) | yes | `envelope.png`, `dynamics.png` |
| 6 | **Breath noise that does not ride the reed.** Real noise is partly locked to the period (0.13-0.5 of it: the turbulence is modulated by the reed's flow every cycle); STK's is steady | -0.18 (1.40, 0.78) | NHR **+21.6 dB** (5.3): cyclone hisses | cyclone's: plainly; STK's: subtle | `noise-spectrum.png` |
| 7 | **No slow life in the level.** Real level wanders at 0.5-2 Hz | -14.9 dB (1.41, 0.88) | -9.2 (1.62) | likely, with #3 | `fluctuation-psd.png` |
| 8 | **Cycle-to-cycle roughness** (cyclone only): jitter 3.5 % against the references' 0.06-0.17 %, shimmer +0.53 dB against 0.03-0.18 | STK's jitter: mixed sign (0.58), not consistent | jitter 49x, shimmer 12x | cyclone's: yes (rough, hoarse) | `features.png` |

Read on the references only, and used by the model below:

- **Vibrato is mostly colour.** Iowa's anechoic vibrato takes: 4.7-4.9 Hz, the pitch only
  6-13 cents, the fundamental's level 0.1-0.25 dB, but partials 2-8 move 2-8 dB, nearly all
  *falling* as the pitch rises (r -0.9 to -0.99, -12 to -86 dB per 100 cents): a colour
  vibrato in antiphase with the pitch. A pitch-only vibrato (STK's) misses it. The rooms of the
  other sets scramble this reading (section 2), so it rests on one player and one horn.
  `spectral-vibrato.png`.
- **The attack begins with air**: Iowa shows ~80 ms of breath ~40 dB under the tone before it
  speaks (-40 to -30 dB across the sets). `attack-alto.png`.
- **Inaudible or room-made, not counted:** the waveform-shape churn (STK 3.4x, cyclone 22x) and
  the level coherence across partials are room-sensitive (both flagged `room?`); STK's jitter
  difference (0.02 %) is under any known threshold; the period's crest factor follows the
  phases, which the ear barely hears in a steady note.

## 5. The new model, `modal_sax.py`, step by step

`tools/soundlab/subjects/winds-sax/modal_sax.py`: a conical bore by transfer matrices (4 mm
steps, visco-thermal losses, Keefe tone holes, a register hole, the bell, Norris-Sheng
radiation), fitted as modes (one biquad each plus a resistive line) and played by Kergomard's
dimensionless reed (a one-mass reed with its beating clamp, Guillemain's closed-form flow) at
96 kHz; the sound is the radiated pressure 1 m to the side (open holes and bell as monopoles).
Deterministic (same notes, same bytes; `tests/test_winds_modal.py`), tuned within 3 cents
(the modes are scaled; any residue under 3 cents by a varispeed). `render(midi, dyn, dur,
version, inst="alto"|"tenor", vib=False)`; every version stays renderable.

Each step adds one thing, chosen from the previous step's matched table (`steps.txt`: each
feature's ratio, all steps side by side). Median ratio and the number of features over 1.5:

| version | what it adds, and from which measurement | median ratio | over 1.5 | held-out (Iowa + Good-sounds) |
|---|---|---|---|---|
| STK | (baseline) | 1.32 | 10 | 1.22 / 11 |
| cyclone | (baseline) | 2.08 | 17 | 2.45 / 17 |
| v1 | the physics alone | 1.63 | 15 | - |
| v2 | turbulence in the reed channel, riding the flow (NHR was -16.6 dB under the references) | 1.25 | 11 | 1.09 / 7 |
| v3 | the player's slow wander (1/f breath, lip, jaw: pitch wander was -25 dB, level -30 dB), cycle jitter and shimmer, the level following the breath | 1.09 | 8 | - |
| v4 | a tongued attack (pressure behind the tongue, a little leak) and a breath that tapers at the release (release was +1300 dB/s) | 1.00 | 6 | - |
| v5 | the dynamic's colour (tilt per dynamic from `deep.py tilt`), the colour following the breath, turbulence -3 dB, shimmer 0.03 dB | 0.99 | 4 | 0.87 / 3 |
| v6 | the radiation's level per third octave, calibrated on **TinySOL, Weresax, VCSL, SaxTimbre only** | 1.09 | 3 | 0.98 / 0 |
| v7 | the colour follows only the breath's movement under 8 Hz (v5's 30 Hz added 10-30 Hz level flutter, ratio 1.50) | **1.06** | **3** | **0.98 / 0** |

(Withdrawn, 7.1: these counted the renders that played another note; corrected, v7 reads 1.00 / 3
and 0.92 / 0 held out.)

The held-out column measures the model only against Iowa and Good-sounds, which v6's
calibration never saw (the null is still every set's). v5's tilt per dynamic was taken from all
sets; it is three numbers per dynamic, not a curve. `steps-heldout.txt`.

What each top difference became (ratio; signed model - real):

| difference (section 4) | STK | v1 | v7 |
|---|---|---|---|
| release decay | 12.8 (+1041 dB/s) | 16.0 (+1301) | 1.09 (+61) |
| periodic level wobble | 11.5 (+23 dB) | 1.15 | 1.04 |
| frequency coherence across partials | 2.87 (-0.60) | 2.01 | 1.00 (+0.09) |
| pitch wander 0.5-2 Hz | 2.07 (-21.7 dB) | 2.62 (-25.0) | 0.57 (+2.6) |
| fundamental rise | 3.30 (+206 ms) | 0.61 | 0.43 (-8 ms) |
| partials 2-5 after the fundamental | 3.67 (-18 ms) | 2.67 | 1.58 (+3 ms) |
| centroid | 1.63 (+188 Hz) | 2.15 (+273) | 1.00 (+37) |
| slope | 1.62 (+2.9 dB/oct) | 1.09 | 0.85 |
| brightening soft to loud | 1.37 (-0.54 oct) | 1.63 (-0.66) | 1.01 (+0.04) |
| noise to harmonics | 1.12 | 4.61 (-16.6 dB) | 1.60 (-0.7) |
| level wander 0.5-2 Hz | 1.41 (-14.9 dB) | 2.82 | 0.62 |

**The vibrato** (`render(vib=True)`, `vibrato.txt`, `spectral-vibrato.png`), against Iowa's six
anechoic vibrato takes: rate 4.87 Hz (Iowa 4.87), depth 9.8 cents (10.0), fundamental's level
0.17 dB (0.20), partials 2-8 3.7 dB (3.1), falling with the pitch 100 % of partials (86 %).
The *pattern* across partials does not match (r 0.26 with Iowa's, note by note): a real horn's
partials sweep fixed resonances, ours follow one tilt.

### Bugs found on the way (each fixed in the commit that found it)

- **The radiation blew up above 20 kHz** (|H| 6e30 at 21.4 kHz; the walk down from the
  mouthpiece is ill-conditioned where the losses are large) and the FIR's window leaked it over
  the whole band (-8 to +18 dB at 0.1-8 kHz). Every modal measurement before commit 7b6731d70
  was discarded and re-run; a test now holds the response bounded on ten fingerings.
- **A cross-fade between two tilted filters is not a tilt**: amplitudes average, decibels do
  not (+4 dB at three octaves). Replaced by octave bands that sum to the fixed filter.
- **The calibration held its edge flat beyond the data**: +16 dB under 200 Hz lifted the air
  before the tone by 13.7 dB. It now fades to 0 dB over an octave (the first curve is kept as
  `modal_sax_eq-v6-first.json` in the output folder).

## 6. What the model does not fix, and what only the ear can say

- **The onset is subcritical**: the reed jumps straight to
  beating at threshold (~20 % of each cycle closed) and the octave wins above ~0.6 of the closing
  pressure. Tried and failed to give a soft, non-beating regime: reed Q 1.5, reed frequency
  1200/3500 Hz, no voicing, d x 0.3, Q x 0.6, a curled-reed lay 0.1-0.35, small zeta. So pp is
  the same beating reed made darker and quieter by measured stand-ins (MODELLING M22): the
  breath separate from the mouth pressure, the level following it, the tilt per dynamic, the
  "voicing" (the modes' inharmonicity cut by 70 %, as a maker's neck and holes would) and the
  calibrated radiation. The obligation is a measured bore (impedance of a real alto) and a
  reed whose stiffness changes as it closes.
- **Odd/even balance** stays 1.5x the real spread (v7 -1.3 dB): the plain cone's mode
  frequencies, not a colour filter, set it.
- **Noise to harmonics** 1.6x (the sign is mixed: right on average, wrong note by note).
- **The build order** of the attack (1.58x): the upper partials arrive 3 ms later than the
  references' on median, with a wide spread.
- **The release** ends ~120 ms earlier than Iowa's (the loop stops 20 ms after the breath
  fades: the subcritical extinction again), though its rate and its darkening match
  (`release-alto.png`).
- **The attack's air** is 5 dB louder than the references' after the calibration (1.41x).
- **Measured only**: none of this was judged by ear. Whether v7 sounds like a saxophone,
  whether its tongued attack sounds natural, whether its pp is a real pp, and whether any step
  sounds worse than the one before it, only the owner's listening can say
  (`F:\projects\winds-analysis\escucha\`, `LEEME.md`).
- **Not done**: a perceptual weighting of the ratios (a large ratio on an inaudible feature
  still counts); other notes than the twelve; the soprano and baritone; the owner's own horn.


## 7. Round 2: what told v7 apart, and v8-v12

The owner listened to v7 against the real takes (`escucha\`, 18 December). He picked the real
take in five of six folders (01, 02, 04, 05, 07; not 03). He also said the real one sounds
"sweeter, with more body, and a little lovely low-mid", and that STK sounds horrible. Round 2
looked for what gave v7 away, with a measure built to weigh it the way a listener hears it, and
then fixed it one measured difference at a time.

### 7.1 The octave the tuning could not see, and the audit of every table

`baselines._tuned` and the render's judge read the period, so an octave up passes as the
note. v6-v7 played alto A-flat 3 at 415.5 Hz (the take: 207.5) and tenor D3 at 293.5 Hz (147),
in the second register. Those were folders 04 and 05.

`soundlab/octave.py` hears the octave two ways:

- **Subharmonic summation** (Hermes 1988: 15 harmonics, h = 0.84, log magnitudes).
- **The odd partials against the even ones.** In the second register the odd partials sit
  20 dB or more under the even ones; the threshold is -15 dB.

Its tests (`test_winds_percept.py`) cover full, missing-fundamental, octave-regime and dark
tones at 104-415 Hz. Every one of the 116 matched references sounds its note.

**v8** (`octave_check`) tries the next breath scale until the note sounds right, on the 0.8 s
tuning render and on every second of the full render (`sounds_throughout`). The full-note check
is needed: alto 56 ff and tenor 50 ff pass on 0.8 s and flip after it. `test_winds_modal.Ladder`
renders all 36 notes and fails if any one plays another note. The exception is tenor 70 mf/pp,
which sounds no note at any breath; it is excluded and logged.

**The audit.** A table row's "ok" had meant only "measured". 4-6 renders per version that the
model had itself marked failed (mostly alto 78 and tenor 70) were compared as the note.
`deep.sounds()` now leaves out every render that does not sound its note, and every table was
recomputed:

| | before (all / held out) | corrected (all / held out) |
|---|---|---|
| v7 | 1.06 / 3 over 1.5, 0.98 / 0 | **1.00 / 3, 0.92 / 0** |
| STK | 1.32 / 10, 1.22 / 11 | **1.24 / 10, 1.22 / 11** |

The old v7 figures are marked withdrawn in the summary at the top and in section 5 (MODELLING M26). The old tables are
in `superseded\before-octave-audit\`.

### 7.2 A measure in the ear's terms, tested on synthetic signals first

`soundlab/percept.py` puts each clip through this front end:

- Terhardt's threshold as the ear's transfer, the clip played at 70 dB SPL for -23 LUFS.
- Glasberg and Moore's ERB roex filters every 0.25 ERB, giving an excitation pattern.
- Specific loudness with α 0.27, fitted to ANSI's 1/4/16/32 sone at 40/60/80/90 dB.
- Zwicker sharpness, in acum.
- Short-term loudness (22 ms attack, 50 ms release), for the attack order, the air before the
  tone and the release.
- Gammatone envelopes: fluctuation over 1-16 Hz, and periodicity at f0 (Welch, f0 ± 4 %).

Each estimator was pinned on signals with a known answer before it was used
(`test_winds_percept.py`):

- the ANSI anchors, within 2^0.15;
- masking: a lone partial raised 6 dB reads 6 ± 0.3, and a partial masked 40 dB under its
  neighbour reads under 1 dB;
- critical-band noises at 1/2.2/5/10 kHz read 1.0/1.3-1.8/2.5-4/5-8 acum;
- onset lags of 0/20/40 ms read within 6 ms, and a 60 dB/s release within 15 %;
- 4 Hz AM of depth 0.5 reads -9.03 ± 0.6 dB, and a cosine-phase complex reads periodicity over
  1.3 where the alternating phase reads under 0.1.

Two estimators had to be fixed:

- The fluctuation read 0.87 dB high from filter edges.
- **A claim withdrawn here:** the first periodicity estimator was a DFT at exactly f0. It read
  detuned real notes as about zero, and so reported a 25 dB difference in envelope periodicity
  that did not exist. The Welch band replaced it.

`percept_rank.py` measures each listening pair. Every reading is given in JNDs:

- sharpness 6 %
- excitation 1.5 dB
- times 20 %
- onset order 5 ms
- fluctuation 1.5 dB
- loudness 0.5 dB

Each is set against the **null**: the median distance from the pair's take to the other sets'
takes at the same note and class.

**What told v7 apart** (`percept-v7.txt`), in order:

1. **The octave**, on 04 and 05:
   - 04's fundamental read -37 dB against the take (24.7 JND; null 1.5).
   - The envelope periodicity at f0 read -16 and -21 dB.
2. **The balance at equal loudness.** This is the owner's "sweeter, more body, low-mid".
   - The model is louder at equal LUFS: +1.3-1.5 sone on the Iowa ff notes (9 JND; null 3.9).
     Its energy is spread over more critical bands.
   - Body (250-700 Hz) is short by 4.7 dB (01), 5.1 (07), 2.9 (04) and 2.2 (05).
   - The low-mid (0.7-1.5 kHz) is 4.5-7 dB over.
   - Sharpness is +0.11 to +0.30 acum.
3. **The release.** On Iowa, the takes' loudness takes 460-950 ms to fall to 10 %; the model's
   takes 240-300 ms.

The following did not separate the model from the takes; each stays within the null:

- the attack's build order;
- the air before the tone;
- the fluctuation;
- the envelope's periodicity, which is where the waveform's phases show in what is heard.

The owner asked whether phases are analysed. They are, both here and in section 1's
waveform-shape churn. Neither is what gives the model away.

### 7.3 v9: the colour calibrated in the ear's domain

v6 calibrated each partial's level. In the ear's domain, every set disagreed with that
calibration, the held-out ones included (`exc_sets.py`, the excitation re the total per third
octave):

- the model was 1.5-4 dB short at 315-630 Hz;
- it was 4-7 dB loud at 794 Hz;
- it was loud at 1.26 kHz (up to +13 dB against TinySOL) and by 4-10 dB at 5-6 kHz.

The partial-level recalibration asked for +2 dB above 450 Hz. The ear's domain agreed with the
owner's ear and with the held-out sets (M8). **v9** is therefore the radiation curve
recalibrated by the excitation pattern, from the calibration sets only
(`deep.py calibrate-ex --from modal:v8 --to v9`, `modal_sax_eq-v9.json`):

| | 112-224 Hz | 356-570 Hz | 0.9-1.4 kHz | 3.6-9 kHz |
|---|---|---|---|---|
| alto | -5.9 to -4.2 dB | +1.3 to +1.6 (450-570) | -2.3 to -3.8 | -1.2 to -2.8 (5.7-9 kHz) |
| tenor | -4.4 to -3.9 (112-178) | +0.7 to +0.9 (356-449) | -1.7 to -2.2 (0.9-1.1 kHz) | -1.8 to -5.3 |

### 7.4 v10: a release that does not dive, and v13 (not kept)

In v7-v9 the raised-cosine breath taper went from -35 dB to silence in 20 ms. The level then
fell to -130 dB within 0.1 s, while every real take falls smoothly past -60 dB.

**v10** keeps the cosine to -20 dB, carries on at the slope it has there (234 dB/s), and lets
the reed go at -70 dB. The matched release decay stayed at 1.02, and the dive is gone. On the
listening pairs the ear's readings hardly moved: the take's tail on 01 went from 26.0 to 21.1
JND.

**v13** copied the release's level curve from the calibration sets, per dynamic class
(`rel_stats.py`). Times are from the last 20 ms frame within 1 dB of steady:

| | -3 dB | -10 dB | -20 dB | -40 dB |
|---|---|---|---|---|
| calibration sets | 90 ms | 155 | 240 | 505 |
| held-out sets | 275 | 612 | 750 | 897 |
| v12 | 45 | 140 | 210 | 298 |

The matched release decay improved, from 0.98 to 0.80, and from 1.03 to 0.83 on the held-out
sets. On the listening pairs, the ear's release readings got worse on 4 of 6 notes. The tail on
01 went from 21 to 29 JND; on 05, from 11.5 to 20.3. This held even with the take's own length
copied (`release_s`). It is **not kept**: v12 is the latest. Why:

- The calibration sets are rooms. The slow -30 to -60 dB part of their median is
  reverberation.
- The anechoic Iowa takes have the opposite shape: a gentle -1 to -4 dB over about 0.5 s, which
  the ear counts as the start of the release, then a stop from -20 to -50 dB in about 50 ms.
- The only anechoic set is the held-out one. Fitting the release to Iowa would leave the
  release with no independent check.

So the release stays the largest tell the ear's measure finds (7.9). How long a player takes to
let go, and the diminuendo before it, is the player's choice. In the DAW it belongs to the
note's expression.

### 7.5 What the ranking said not to chase

Some residuals of the brief are not above the ear's null. They were measured and left alone:

- **Build order** (partials 2-5 after the fundamental, 2.06x on the matched table). The signed
  median is +0.5 ms against a 5 ms onset-order JND. The ratio moves between steps with no
  change to the attack: a version that renders a longer tail (v10) draws other noise from the
  same seeds, and the null is about 1 ms on a quantised grid.
- **The air before the tone** (1.08x; held out 1.11x).
- **The note-by-note noise** (noise to harmonics 1.33x, down from 1.60x; held out 0.89x).
- **Phases and fluctuation**, as in 7.2.

### 7.6 v11: the bore against a measured one

`bore_probe.py` compares the computed tenor with the UNSW compendium's measured input
impedance of a Yamaha Custom EX tenor (Chen, Smith & Wolfe 2009, *Acoustics Australia* 37(1)
18-23; reed removed; `$SOUNDLAB_REFS/winds-unsw-impedance/`). The UNSW files state no licence:
they are used for research here only. The authors must be asked before any number derived
from them ships.

The measured resonances follow 1:2:3 only up to about 3-4 f0, near the tone-hole lattice's
cutoff (760 ± 250 Hz for the tenor in the paper). Above it they are irregular. For example,
sounding D3 has its peaks at 3.48, 4.21 and 4.77 f0.

The computed bore's peak heights agree with the measurement to within a few dB. Its "voicing"
stand-in, though, made the modes harmonic up to 2.5 kHz. That is where the excess at 0.8-1.3
kHz came from.

**v11** applies the voicing only under the cutoff:

- 760 Hz for the tenor;
- 1014 Hz for the alto, the tenor's figure scaled by the two bodies' size. The same scaling
  puts the soprano at 1520 Hz; the paper measures 1340.

The results:

- the held-out harmonic centroid moved from 1.21 (+41 Hz) to 1.05 (+8 Hz);
- noise to harmonics went from 1.43 to 1.23;
- the held-out odd/even went from -3.1 to -1.4 dB;
- on the pairs, the low-mid excess fell to +0.0..+0.4 dB on 04/05, and the tenor's sharpness
  to -0.17 acum.

**What v11 cost.** On the 2.5 s renders it gained tenor 70 mf, which plays now, and lost alto
E5 pp (73). Without the voicing above 1014 Hz, the mode at twice that note is no longer pulled
onto it, and at pp the reed period-doubles (278 Hz) at every breath scale. A probe shows the
voicing would have to reach 1300 Hz to keep it: 1014 and 1150 both fail. That is at the edge of
the measurement's uncertainty, so the cutoff was not moved for one note's sake.
`test_winds_modal.Ladder` names the note, with this reason. The playable count is 34 of 36 at
v12 (33 at v10).

By M33, v11 invalidated v9's calibration, which v12 redoes.

### 7.7 v12: recalibrated, per dynamic class

On v8 the alto's soft renders were 6-12 dB brighter at 1-4 kHz than its mid and loud ones,
against the same sets (`exc_sets.py --dyn`). One pooled curve cannot fix that.

**v12** redoes the ear-domain calibration after v11
(`calibrate-ex --from modal:v11 --to v12 --per-class`, `modal_sax_eq-v12.json`). It builds one
curve per dynamic class where the class has 8 pairs or more:

- alto loud: 18 pairs;
- alto mid: 18;
- alto soft: 10. Its change was -7 to -11 dB at 1.8-3.6 kHz.
- tenor loud: 12;
- tenor mid: 19;
- tenor soft: 5 pairs, so it keeps the pooled curve.

The alto soft excess at 2-3.2 kHz fell from +10.4/+10.4/+12.0 dB to +6.2/+6.9/+6.3. One pass
took half of it. On the pp pair (03):

- sharpness went from +0.39 to +0.19 acum (12.7 to 6.2 JND; null 20);
- the upper-mid went from +19 to +12.6 dB.

On the matched table, v12 moves the held-out centroid back to 1.21 (+63 Hz) and the odd/even
to 1.29. Both are within 1.5x of v11.

### 7.8 A gentle pp, and why there is none

The brief asked for a non-beating pp regime if a published reed model supports one. In this
model the reed closes for part of every cycle at every dynamic:

| | pp | mf | ff |
|---|---|---|---|
| share of the cycle closed (`info["closed"]`, v10) | 12-22 % | 8-23 % | 15-25 % |

That is the subcritical onset of section 6. The idealised conical reed models are recalled
here, not re-read this round: Ollivier, Dalmont and Kergomard, "Idealized models of reed
woodwinds", *Acta Acustica united with Acustica* 90-91, 2004-2005. They give a two-step
pressure whose short step is the reed's closed episode, and whose length is set by the missing
cone rather than by the blowing pressure.

The model that could give a soft regime is a reed that stiffens as it closes. Dalmont, Gilbert
and Ollivier (JASA 114, 2003) measured that stiffening. The paper was not accessible.
Without a published model to cite, no pp
regime was invented: pp stays the beating reed, made darker by v12's per-class colour.

### 7.9 The steps, and what stays open

Median ratio and the number of features over 1.5, all sets (held out: Iowa and Good-sounds,
which no calibration saw). `steps.txt` and `steps-heldout.txt` give every feature.

| version | the one difference it answers | all sets | held out |
|---|---|---|---|
| STK | baseline | 1.24 / 10 | 1.22 / 11 |
| v7 | (round 1, corrected) | 1.00 / 3 | 0.92 / 0 |
| v8 | the whole note sounds its note (7.1) | 0.98 / 2 | 0.88 / 1 |
| v9 | the colour in the ear's domain (7.3) | 0.96 / 1 | 0.86 / 0 |
| v10 | a release that does not dive (7.4) | 0.92 / 1 | 0.83 / 1 |
| v11 | the voicing only under the tone-hole cutoff, as measured (7.6) | 0.90 / 1 | 0.84 / 1 |
| **v12** | recalibrated after v11, per dynamic class (7.7) | **0.90 / 1** | **0.83 / 1** |
| v13 | the release copied from the calibration sets: not kept (7.4) | 0.91 / 1 | 0.84 / 0 |

Per feature, v7 to v12, all sets:

- odd/even: 1.47 to 1.19;
- noise to harmonics: 1.60 to 1.33;
- noise 2-8 kHz: 1.57 to 1.35;
- air before the tone: 1.21 to 1.08;
- centroid: 0.94 to 0.84;
- release decay: 1.05 to 0.98.

The one feature over 1.5 is the build order (7.5).

**Regressions over 1.5x between steps, kept with a reason.** All of them stay under 1.0, inside
the spread between two real horns:

- v9 to v10: the held-out build order went from 1.09 to 1.97. Its signed median stays at 0.00
  ms; this is the seed noise of 7.5.
- v10 to v11: the fundamental's rise went from 0.36 to 0.63 (held out 0.30 to 0.48), and the
  3-8 Hz level flutter from 0.21 to 0.35.

**On the listening pairs**, v7 to v12 (`percept-v7.txt` to `percept-v12.txt`):

- The octave is gone. 04's fundamental now reads +1.2 dB from the take (0.8 JND).
- Body is still short by 3.1 and 3.6 dB on Iowa's alto ff (01, 07), close to its null (2.1 and
  2.4 JND against 2.5 and 2.1). It is short by 1.7 dB on 04 and 1.0 dB on 05.
- The low-mid excess went from +7.1/+6.1/+4.7/+4.6 to +5.0/+4.0/+0.9/+1.3 dB (01/07/04/05).
- Sharpness, in acum:

  | | 01 | 04 | 05 | 07 | 03 (pp) |
  |---|---|---|---|---|---|
  | v7 | +0.11 | +0.30 | +0.15 | +0.19 | +0.43 |
  | v12 | +0.07 | +0.10 | -0.15 | +0.15 | +0.19 |

- 1.5-5 kHz, the "sweet or harsh" range, is still 2.6-3.8 dB over on Iowa's alto ff (1.7-2.6
  JND; null 1.2-3.1). It is 1.7 dB over and -0.7 dB under on the tenor.
- The ranking's median excess over the notes is now:

  | reading | median excess |
  |---|---|
  | release, high group | +4.2 JND |
  | release, low group | +1.6 |
  | sharpness | +0.3 |
  | periodicity | +0.1 |
  | every other reading | 0 or less |

**Open:**

- **The release** (7.4): the player's diminuendo against room tails. The only anechoic set is
  the held-out one.
- **The alto pp** is still +6 dB at 2-3 kHz. A second pass of v12's calibration would take
  about half of what is left. It was not run in this round.
- **Iowa's alto ff** reads 1.1 sone louder at equal LUFS (excess 3.8 JND on 01 and 07). The
  calibration sets do not show it, so it is set-specific.
- **Tenor D3** (05): VCSL's take has its fundamental 40 dB under the total. The other sets read
  11.8 JND away from it, and the model, at -14 dB, reads 17.9 JND away.
- **Tenor concert B-flat 4** (70) pp sounds no note. On the 1.5 s ladder neither does its mf,
  nor (from v11) alto E5 pp (7.6).
- **A measured bore** to replace the computed one. The UNSW data needs the reed's compliance,
  and the authors' terms before anything ships.
- **The vibrato's pattern across partials**, as in section 5.

**Measured only.** Nothing in this round was judged by ear. Whether v12 sounds sweeter, has the
body, and ends naturally is for the owner to say. The listening folder (`escucha\`) has the
real take, STK, v7 ("modelo anterior") and v12 ("modelo") at -23 LUFS, with steps v8-v11 beside
them.

## 8. Round 3: the owner's verdict on v12, and v14-v15

On 18 December the owner listened to v12.

- **Ratings.** He gave it 5/5 on every note he rated (v7 got 2-5 and STK 1) and picked it as
  the best version in every folder.
- **Attack and release.** He called both natural everywhere except 04's attack, which he marked
  "almost".
- **pp and vibrato.** He answered yes to "does the pp sound like a real pp" and to "does the
  vibrato sound like the real one".
- **The blind test.** He could not tell the real take from v12 in 01, 02, 05 and 07. He caught
  03 ("the real one seems to play an octave lower, or with its treble cut") and 04 ("only by
  the attack, ours is softer, like a volume swell; the attack needs to be faster").
- **On 02** he said the real take is breathier, and asked for a setting to get more of that
  when one wants it.

His direction was one short pass, then the port to the engine (`port-plan.md`).

This round's lessons are kept for every future instrument as `docs/MODELLING.md` section F
(M38-M47, gates G8 and G9), the artificial listener `lab.py listen` (`soundlab/battery.py`) and
the generic listening page `tools/listen/`.

### 8.1 The attack: a reed near its threshold, and the bore that put it there

The coordinator's single-take reading named 04. The matched sets agree: on alto 56 loud the
takes' h1 rises in 141 ms (median) and v12's in 195. The model's upper partials also start ahead
of its fundamental on the low notes: their t20 is 16-41 ms early, against 5 ms early to 1 ms late
on the takes.

**The attack's own settings did not help.**

| lever | result |
|---|---|
| a shorter tongue | no improvement |
| a shorter ramp | no improvement |
| an overshoot of 0.2 or 0.4 | inconsistent; on alto 56 it made the octave check lower the breath further |

**The cause is upstream.** The octave check (7.1) had lowered the mouth pressure on exactly
these notes: alto 56 ff to gamma 0.519 and tenor 50 ff to 0.502, against the dynamic's 0.57. A
reed near its oscillation threshold builds up slowly. The check had to lower it because the
computed bore favours the octave: UNSW's measured tenor (`bore_probe.py`) has its second
impedance peak 4.9 / 3.2 / 1.3 dB over the first at sounding B-flat 2 / D3 / G3, where the
computed bore has 6.0 / 5.0 / 2.6.

**v15 (`first_db=1.3`)** makes the note's own mode 1.3 dB stronger, in the first register only.
That is the median of the measured differences; the alto takes the tenor's figure, as it has no
measurement of its own.

| reading | before | v15 |
|---|---|---|
| tenor 50 ff, rise | 152 ms | 128 ms |
| tenor 50 ff, low t50 | 86 ms | 46 ms |
| 04, rise (`lab.py listen`) | 156 ms | 74 ms, equal to the slowest take: the ATTACK gate no longer fires |
| 04, low t50 (takes 18 ms) | 32 ms | 28 ms |
| 04, high t50 (takes 20 ms) | 40 ms | 34 ms |
| matched "partials 2-5 after the fundamental", all sets | 2.06 (v12) | 1.52 |
| the same, held out | 1.97 (v12) | 1.24 |

The attack is faster, not yet the takes': 04's t50 is still about 10 ms late. The register-2
notes are untouched.

### 8.2 The pp: its own class, matched against pp takes only

v12's soft class pooled TinySOL's alto pp with Weresax's p, and the two sit on either side of
the model:

- TinySOL's pp is 12-19 dB darker than v12 at 1.26-8 kHz;
- Weresax's p is 6-19 dB brighter.

`calibrate-ex --per-class --pp-own` (v14) gives pp its own curve, matched only against pp takes,
with at least 5 pairs.

- **Alto** has 5 pairs. Its pp curve reaches the ±18 dB clip over 1.1-4.5 kHz. TinySOL's pp
  residual is now 0 to +7.8 dB.
- **Tenor** has 2 pp pairs, so it keeps the pooled curve.

On the listening pair 03, v12 to v14 (v15 the same within 0.3 dB):

| reading | v12 | v14 |
|---|---|---|
| sharpness | +0.19 acum | +0.03 acum |
| loudness | +0.61 sone | +0.01 sone |
| upper-mid, 1.5-3 kHz | +12.6 dB | +3.7 dB |
| presence, 3-5 kHz | +11.1 dB | -1.1 dB |
| top, 5-12 kHz | +8.7 dB | -2.8 dB |

This is the "octave lower" he heard: the real pp is dark (M42), and v12 was not.

**Harmonic by harmonic** (`lab.py listen` against 03's two pp takes), v15 holds h1 to h6 within
their null (3-4 JND against 3-15). From h7 up it is now darker than the takes:

| harmonic | model | takes | excess (null) |
|---|---|---|---|
| h7 | −53 dB | −37 dB | 10.8 JND (13.5) |
| h8 | −81 dB | −37 dB | 29.2 JND (18.2) |
| h12 | −72 dB | −47 dB | 16.6 JND (27.1) |

The alto pp curve sits at its −18 dB clip over 1.1-4.5 kHz, so it may overshoot at the very
top. These harmonics lie 37-47 dB under the total, and the ear's bands read them inside their
null (presence −1.1 dB, top −2.8). The owner's ear decides whether the pp now sounds dull. If it
does, the next step is a softer clip on the pp class.

v14 also carries v10's release with a 0.6 s tail (`tail_s`), so that v13 (not kept, 7.4) no
longer comes before it in the version order.

### 8.3 ff's top and Ab4's h2: not acted on

The single takes read 01's and 07's h2 +12 and +10 dB, and h10-h12 +8 to +21 dB. The matched
sets do not agree with each other. At 794 Hz, for example:

| set | model − take |
|---|---|
| Iowa | +5.7 dB |
| TinySOL | +4.0 dB |
| Weresax | −3.3 dB |

Against all three of 01's takes, `lab.py listen` reads h2's excess at −4.1 JND, inside the
spread between takes. By M45 there is no separate step: v14's per-class recalibration takes what
the sets agree on.

### 8.4 «Aire»

`aire_db` scales the turbulence in the reed channel. Its default is 0, where the line is
skipped.

- **The null test.** `test_winds_modal.Aire` checks that v12 and the latest version render equal
  arrays with the control absent and at 0, on both registers.
- **The effect.** At +12 dB the noise between the partials rises by 10.6 dB.

The listening folder has 02 at +9 dB, the note where he asked for it.

### 8.5 The steps

| version | the one difference it answers | all sets | held out |
|---|---|---|---|
| v12 | (round 2) | 0.90 / 1 | 0.83 / 1 |
| v14 | pp its own class, release tail 0.6 s (8.2) | 0.91 / 1 | 0.79 / 1 |
| **v15** | the bore's first-register balance as measured (8.1) | **0.93 / 1** | **0.81 / 0** |

Two figures moved against the direction of the step. Both are under 1.5× and kept with a
reason:

- **v14 to v15, harmonic centroid (held out): 1.12 to 1.31.** A stronger fundamental mode moves
  the centroid, and the signed median does not change (+93.7 Hz).
- **All sets' median ratio: 0.91 to 0.93.** The attack order it bought is the reading the owner
  named.

The two notes that sound no note are the same in v12, v14 and v15: alto 73 pp and tenor 70 pp,
both second register, which v15 does not touch. `LATEST` is v15. The vibrato (`vibrato.txt`)
is unchanged: rate 4.84, depth 9.9 cents.

**Measured only.** Nothing here is judged by ear until the owner listens to `escucha\`. The
folder has:

- the real take;
- STK;
- v12 as «modelo anterior»;
- v15 as «modelo»;
- v14 as the step between them;
- 02 with Aire at +9 dB.
