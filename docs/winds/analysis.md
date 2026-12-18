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

