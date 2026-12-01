# gap-density

From round 43's design of the cymbals (a workflow of nine agents, 2026-11-28/29: five
gap experiments the verifiers had ranked, three independent designs, one judge).

## What it found

THE DISAGREEMENT IS SETTLED, AND NEITHER OF THE TWO STANDING NUMBERS IS RIGHT.

1. hihat-data's 158-300 partials/kHz is its own detector's false-positive rate, and I measured it: reimplementing their pipeline from their own mp.py and running it on DECAYING BAND NOISE CONTAINING NO PARTIALS AT ALL, at the open hat's own 75 dB signal-to-floor ratio, it keeps 356 partials/kHz — 427 of 427 spurious. At 49 dB SNR it keeps 2/kHz: the floor gate that saved their 40/kHz self-test rejects 428 of 441 candidates there and 0 of 429 at the real hat's SNR (measured 60-81 dB over the floor in every band). Their pipeline is excellent on isolated exponentials (36/kHz recovered from 40, 98 from 100, 180 from 200, zero spurious, 0.00 cents error). It cannot tell a mode from a continuum, which is the whole question.

2. Raw peak counts are a pure detector artefact: on the open hat they are the SAME number in every band from 80 Hz to 16 kHz (42-76/kHz at T=0.5 s rising to 414-445 at T=3 s), they scale as 1/T with no saturation, and they equal what decaying white noise gives on the same estimator (76 -> 345-356). Any number of that form is meaningless.

3. verify-data's whole-list persistence (25-53/kHz) is not wrong, it is unresolved: at T=1.5 s the chance rate is 0.40 and at T=3 s it is 0.87, so the correction's propagated error is +-20 to +-260/kHz. I report it so nobody repeats it.

4. The sharp estimator is top-K persistence (truncate both peak lists to the K strongest per kHz, then match across two disjoint windows with a sliding chance control). Self-tested, it converges FROM BELOW and never over-reports: 50/kHz bank -> 48-53, 100 -> 97-104, 200 -> 179-195, 300 -> 262-281, decaying noise -> 0 +- 3. Split pairs do not fool it (a 100-MODE/kHz doublet bank at 0.2-0.9 Hz returns 82-95, i.e. one line per mode).

5. Measured, chance-corrected, resolution-aware (close mic, T=2.5 s, K=200/kHz): RIDE 63-129 lines/kHz from 200 Hz to 6 kHz — which independently CONFIRMS the flat-plate Weyl density (89-107/kHz) on the instrument. HI-HAT only 5-44/kHz, the same on five takes and two microphones. CRASHES 0-35/kHz. Above 10 kHz the ride is 0-3/kHz and genuinely unresolvable: its modal bandwidth there (2.198/T60 = 1.08-1.38 Hz) exceeds the best resolution a 10 s file gives.

6. Calibrating masked recovery (modes plus a continuum of equal energy) puts the hat's true density at 50-150/kHz and excludes 250-300. So the hat's measurement BRACKETS verify-theory's 96.8/kHz for the pair.

7. MODE BUDGET: 1500 per plate, not 4500. 96.8/kHz hat pair = 1549 under 16 kHz (851 top + 698 bottom); ride 1419-1717; crashes 1419-1512; ~6000 for the five plates.

8. NAMEABLE lines (persist across two windows AND reappear in >=2 other takes, chance <=0.15): hat ~60, ride ~157 (tip) / ~128 (rest), left crash ~40, right crash ~17 — 4 % to 13 % of the budget. So GENERATE, do not name. The hat has only four lines under 1.5 kHz surviving three takes (94.8, 561.9, 749.9, 1194.9 Hz); the ride has twenty, including 251.3 Hz, which is ride-data's published 251.0 found again by an unrelated method.

9. Frequencies must come from a jittered lattice, not a Poisson draw: sd/mean of the measured gaps is well under 1, and 40 of 40 band cells have ZERO gaps under 0.5 Hz. Every m>=1 mode is a split pair 0.2-0.9 Hz apart (already inside the Weyl count).

10. Two loss laws, not one: hat T60 = 8.6 (f/200)^-0.072 s (1.4:1 over six octaves), ride 21:1, and above 10 kHz the ride's published law over-predicts 2.2x (1.30 s against a measured 0.60 s at 16 kHz).

11. Stopping at 8 kHz is not an option for anything (10-28 % of the attack energy, 8-18 % of the hat's and left crash's tail). 12 kHz costs 4-7 % of the attack. 16 kHz costs 0.4-2.1 % and is the right cut. But the TAILS divide: above 8 kHz the ride keeps 0.3 % of its 0.5-2 s energy while the hat keeps 18 % — so the ride's 10-16 kHz can be a statistical band (and must be), while the hat's 8-16 kHz needs ~470 real long-ringing modes.

12. One methodological lesson for the round: never validate a partial detector below the density you then claim, and never trust a floor gate measured at a lower SNR than the material.

ONE SIDE FINDING WORTH A LINE: the analysis window is worth a factor 5.6. With Hann, my own estimator recovered 278 +- 12 partials/kHz from a 50/kHz bank, because Hann's -31 dB side lobes make prominent peaks that sit at the SAME frequency in both windows. Blackman-Harris (-92 dB) gives 50 +- 3. Anyone re-counting these files needs this.

## The questions it was given

| question | answer | number | method | confidence | changes |
|---|---|---|---|---|---|
| Re-count on one long open-hat take (Hihat_open 18, close mic) and on Ride_tip 15, Ride_rest 01 and both crashes' hardest takes, with the estimator the disagreement turns on: peaks present in two disjoint halves of the decay within a tight tolerance, with the chance rate measured by sliding one list by 7-9 Hz and by 40-120 Hz. Several window lengths and tolerances; the answer is where it stops moving, and if it never stops, say so. | Done, with two estimators. The WHOLE-LIST version (the one the disagreement literally names) never stops moving and cannot be read: the raw list is so dense that the chance rate runs 0.05-0.20 at T=0.5 s, 0.26-0.45 at T=1.0, 0.39-0.58 at T=1.5, 0.48-0.51 at T=2.0 and 0.64-0.89 at T=3.0, and since the correction divides by (1-chance) the propagated error on the corrected count is +-1 to +-9/kHz at T=0.5 s, +-5 to +-40 at T=1.5 and +-16 to +-260 at T=3.0. Every band of every cymbal comes out as zero plus a large error. verify-data's 25-53/kHz is this estimator at T=1.5 s, inside its own +-12 to +-40/kHz bar. The raw counts themselves are a detector artefact and that part DOES settle: on the open hat they are the same in every band from 80 Hz to 16 kHz (42/47/76/74/63/72/69/70 per kHz at T=0.5 s; 417/423/426/426/414/442/448/445 at T=3.0), they scale as 1/T with ratio(3.0/0.5 s) = 5.6-10.0 where pure 1/T scaling is 6.0, and decaying white noise on the identical estimator gives 76 -> 345-356. So I built a sharp version: truncate BOTH lists to the K strongest peaks per kHz before matching, which drops the chance rate to 2*tol*K/1000 (0.005 at K=5, 0.20 at K=200). That one DOES stop moving, and it is self-tested at the densities in dispute. | open hi-hat, close mic, T=2.5 s, K=200/kHz, tol 0.5 Hz: 34 / 28 / 20 / 5 / 44 / 28 / 25 / 24 persistent lines per kHz in 80-200 / 200-500 / 500-1000 / 1000-1500 / 1500-3000 / 3000-6000 / 6000-10000 / 10000-16000 Hz. Ride_tip 15: 24 / 75 / 84 / 79 / 83 / 63 / 26 / -1. Ride_rest 01: 64 / 96 / 123 / 129 / 117 / 84 / 10 / 3. Crash_left 11 (OH_L): 29 / 13 / 7 / 6 / 21 / 26 / 22 / 3. Crash_right 12 (OH_R): 73 / 35 / -2 / 10 / 14 / 14 / 8 / -1. Errors are +-1 to +-6/kHz at K<=50 and +-6 to +-43/kHz at K=200. | Blackman-Harris (-92 dB side lobes) windows over two DISJOINT windows of the decay starting 0.20 s after the contact, zero-padded to 2^21 (0.021 Hz bins), peaks at 6 dB prominence with parabolic refinement; window lengths 0.5/1.0/1.5/2.0/2.5/3.0 s, tolerances 0.25/0.5/1/2/4 Hz; chance rate from sliding the second list by +-7/8/9 Hz and by +-40 to +-115 Hz; corrected share (m0-mch)/(1-mch) with its binomial-plus-shift-spread error propagated through the same formula; the sharp variant truncates both lists to the K strongest per kHz for K = 2, 5, 10, 20, 50, 100, 200. | settled | The design must stop treating any published partial density for these files as a measurement until it carries a chance rate and an error bar. The whole-list estimator is retired. The numbers above are the ones to budget from, and they say the ride is a modal object and the hi-hat is half continuum. |
| Report, per band: the count, the gap histogram, the minimum and 5th-percentile gaps, and the modal bandwidth implied by the measured T60 (one over pi times T60). A count is only a mode count where the gaps are larger than that bandwidth AND larger than the window's own resolution; mark every band where that fails. | The bandwidth gate passes everywhere below 10 kHz and FAILS on the ride above 10 kHz. The resolution gate fails at the BOTTOM of every gap distribution, on every piece: the lists are hard-core at the detector's edge, with zero gaps under 0.5 Hz in 40 of 40 band/piece cells (one entry in the 0.5-1 Hz bin on three of them), while the measured degenerate splittings on this kit are 0.2-0.9 Hz. So no count anywhere in this corpus can resolve a split pair into two lines, and every count is a count of MODES-or-clusters, not of lines. Convention note: the modal half-power bandwidth is sigma/pi = 2.198/T60, which is what hihat-data and verify-theory use; the brief's shorthand 1/(pi T60) is the same quantity with tau = T60 instead of tau = T60/6.9078 and is 6.9x smaller (0.037 Hz against 0.258 Hz at the hat's T60 = 8.5 s). I used 2.198/T60 throughout and the gate's verdict does not change either way. | Bandwidth 2.198/T60 at T=2.5 s (resolution 2.72/T = 1.09 Hz): open hat 0.252-0.352 Hz in all eight bands; ride_tip 0.141-0.291 Hz to 6 kHz, 0.477 at 6-10 kHz, 1.075 at 10-16 kHz; ride_rest 0.114-0.348 to 6 kHz, 0.702 at 6-10 kHz, 1.379 at 10-16 kHz; crash_L 0.139-0.622; crash_R 0.169-0.930. FAILING BANDS: ride_tip 10-16 kHz (1.075 >= 1.09 resolution) and ride_rest 10-16 kHz (1.379 > 1.09) — both marked, and both already measure 0-3 lines/kHz. Gaps (min / p05 / median, Hz): open hat 0.90-2.89 / 1.55-2.95 / 4.0-10.1; ride_tip 1.10-4.14 / 1.65-5.07 / 5.0-11.8; ride_rest 0.85-2.94 / 1.75-3.17 / 4.3-17.6; crash_L 0.97-4.47 / 1.36-4.95 / 8.4-11.4; crash_R 1.00-2.48 / 1.61-3.27 / 4.9-15.4. Full histograms over 0-0.5/0.5-1/1-2/2-3/3-5/5-8/8-12/12-20/20-30/30-50/>50 Hz are in topk.json and out_g6.txt; example, open hat 1500-3000 Hz (117 lines): 0/0/8/13/21/21/19/13/8/8/5. sd/mean of the gaps is below 1 in every cell. | Gap statistics of the surviving (persistent) list at T=2.5 s, K=200/kHz, tol 0.5 Hz, binned as above; modal bandwidth from my own floor-subtracted Schroeder T60 per band (band noise power from a kick take on the same microphone, integration truncated 10 dB over it); resolution taken as the Blackman-Harris practical two-tone limit 2.72/T. | settled | Two things. (a) The ride's top two octaves must NOT be built as named or even as individually generated modes — they are unresolvable in principle (bandwidth >= resolution) and they hold 0.3-0.6 % of the ride's 0.5-2 s energy; a statistical band is the correct and the cheap answer. (b) A generated mode set must be drawn from a JITTERED LATTICE, not a Poisson gap law: the measurement says sd/mean < 1 and nothing closer than 0.5 Hz, which is level repulsion in a chaotic plate. A Poisson draw at 97/kHz would put 36-40 % of modes within 1 Hz of a neighbour, which the data excludes. |
| Re-run hihat-data's own self-test (its s06 script was validated at 40 partials/kHz, six times below the density it then claimed) at the density actually claimed: synthesise a bank of known partials at 50, 100, 200 and 300 a kHz with the measured T60s and the measured noise floor, and report what each estimator recovers. This is the decisive experiment: an estimator that reports 250 a kHz from a 100 a kHz bank has been measuring itself. | Their estimator is NOT inflated by density — it is inflated by a CONTINUUM, and only at a real cymbal's signal-to-floor ratio. On clean banks of isolated exponentials it is near-perfect: 40/kHz in -> 36/kHz kept with 0 spurious and recall 0.88 (reproducing their own self-test exactly, median error 0.00 cents); 100 -> 98 with 0 spurious, recall 0.98; 200 -> 180 with 0 spurious, recall 0.95. So the decisive experiment is the one next door, and it is damning: run the same pipeline on DECAYING BAND NOISE with no partials in it at all, at the open hat's own 75 dB signal-to-floor ratio, and it keeps 356 partials per kHz, every one spurious. At 49 dB SNR it keeps 2/kHz — the only thing that protected their self-test was the floor gate, which rejected 428 of 441 candidates at 49 dB and 0 of 429 at 75 dB. On 50 known modes/kHz plus a continuum of equal band energy (the open hat's own mixture) it keeps 347/kHz, 307 of them spurious, while finding 98 % of the real modes. My own top-K estimator on the identical material returns 20-48/kHz against a truth of 50, and 0 +- 4 on the noise-only material. 158-300/kHz sits squarely inside their false-positive rate. | hihat-data's pipeline, 300-1500 Hz: true 40 -> kept 36/kHz (0 spurious); true 100 -> 98 (0); true 200 -> 180 (0); true 0 at 49 dB SNR -> 2 (2 spurious); TRUE 0 AT 75 dB SNR -> 356/kHz (427 of 427 spurious); true 50 + equal continuum at 75 dB SNR -> 347/kHz (307 of 416 spurious, recall 0.98). My top-K estimator, same materials: 50 -> 48-53, 100 -> 97-104, 200 -> 179-195, 300 -> 262-281, decaying noise -> 0 +- 3, 50 + equal continuum -> 20-48, 100 + equal continuum -> 23-53, 200 + equal continuum -> 38-76, 300 + equal continuum -> 52-80. The real hat's measured signal-to-floor is 60-81 dB in every band from 80 Hz to 16 kHz. | Their mp.py copied into my folder (their folder untouched) and their partials() reimplemented with their own constants verbatim — ESPRIT p=60 in 200 Hz sub-bands stepped by 150 Hz and decimated to 501 Hz, proposals from segments (0.30,2.0), (1.20,2.0), (0.30,4.0), clustered at 15 cents / 1.5 Hz, each tracked in a 4 Hz band and fitted, kept at rms <= 7 dB and 3 dB over the floor. Banks: jittered lattice, T60 uniform 8.0-8.7 s (the hat's measured value), per-partial level sd 8.4 dB (the measured excitation spread), additive white noise at their own -70 dBFS, floor computed per third octave from that noise. The continuum is band-limited Gaussian noise decaying with T60 8.4 s, scaled to the band's own energy. | settled | Everything downstream of 158-300/kHz is withdrawn: the 2.7-3.3 Hz spacing, 'bandwidth/spacing 0.02-0.09 so the partials never become unresolvable', the 3000-5000 modes for a hat, the 0.4-0.8 mm inverted thickness, and 'do not fit plate thickness to the mode count'. The flat-plate Weyl density IS usable to set h — confirmed twice over, by verify-theory's mass argument and by the ride's measured 63-129 lines/kHz here. And the round gets one permanent rule: validate a detector at or above the density you will claim, and re-validate its gates at the SNR of the real material. |
| Give the mode budget a design should carry, per cymbal and per band: how many named modes (identified one by one from the recordings, with frequencies and T60s where you can), from what frequency the modes must be generated from a law instead, and what that law is (density against frequency, T60 against frequency with its scatter, the amplitude a strike gives a mode of each kind). | Budget 1500 modes per plate, name 4-13 % of them, generate the rest. Nameable means: persists across two disjoint windows of one decay AND reappears in at least two OTHER takes at the same frequency, with the sliding control under 0.15. By that gate the hat yields ~60 lines, the ride ~157 from the tip takes and ~128 from the rest takes (one cymbal, so the union is the set), the left crash ~40 and the right crash ~17. Crossovers: the HI-HAT must be generated from 80 Hz up — only four lines under 1.5 kHz survive three takes, so a named list cannot carry it; the RIDE can be named from 200 Hz to 6 kHz and generated above, with 10-16 kHz statistical; the CRASHES can be named below 500 Hz and nowhere else (their 200-500 Hz band's 28-34 dB level spread marks a handful of very strong isolated low partials, the only clearly modal thing either crash has), and from 500 Hz up everything is generated. The right crash's 500-1500 Hz yields zero nameable lines and a corrected count of about zero: it is a wash, as crash-data's statistics said. | BUDGET (Weyl, with multiplicity, confirmed by the ride's measurement): hi-hat top 53.2/kHz = 851 modes under 16 kHz, bottom 43.6 = 698, PAIR 96.8/kHz = 1549 (1162 under 12 kHz, 774 under 8 kHz); ride 88.7-107.3/kHz = 1419-1717; left crash 94.5 = 1512; right crash 88.7 = 1419; five plates together ~6000 under 16 kHz, ~4500 under 12, ~3000 under 8. NAMEABLE LINES PER kHz by band (80-200 / 200-500 / 500-1000 / 1000-1500 / 1500-3000 / 3000-6000 / 6000-10000 / 10000-16000): open hat 8/0/4/2/13/6/4/1 (total ~60); ride tip 25/13/6/20/29/18/10/0 (~157); ride rest 17/7/16/16/23/19/4/0 (~128); left crash 17/3/0/0/2/2/4/2 (~40); right crash 33/3/0/0/1/1/2/0 (~17). THE LINES THEMSELVES under 1.5 kHz: open hat 94.8, 561.9, 749.9, 1194.9 Hz (561.9 is hihat-data's 561.82 Hz, their longest-ringing line at T60 14.46 s; 94.8 is their 94.8-97.5 Hz group); ride 96.5, 116.0, 157.0, 251.3, 362.6, 413.1, 453.5, 669.8, 690.2, 842.3, 1027.6, 1070.4, 1192.9, 1204.5, 1238.2, 1242.5, 1291.7, 1303.6, 1399.6, 1454.8 Hz (251.3 is ride-data's published 251.0, recovered by an unrelated method). DENSITY LAW: constant with frequency, the per-plate figures above; frequencies on a jittered lattice with +-40 % of the mean spacing, every m>=1 mode a split pair 0.2-0.9 Hz apart (0.02-0.09 %, 0.3-1.5 cents at 1 kHz) — the splitting is already inside the Weyl count, so it adds no modes. T60 LAW (my Schroeder per third octave, close mic, 198/500/1000/2000/4000/8000/12699/16000 Hz): open hat 8.40/7.68/7.48/8.98/7.59/6.32/6.08/6.12 s, i.e. T60 = 8.6 (f/200 Hz)^-0.072 with +-1.3 s of band scatter; ride tip 12.48/13.29/13.52/9.94/7.45/4.28/1.34/0.60, i.e. ride-data's 1/T60 = 0.0671 + 2.342e-7 f^1.54 up to 10 kHz ONLY (it over-predicts 16 kHz by 2.2x: 1.30 s against 0.60 measured); ride rest 1.3-1.5x the tip under 2 kHz; left crash 7.81/4.71/5.10/5.55/3.93/3.68/5.53/2.22 (~5.2 s flat under 3 kHz, 2.2-3.7 s above 6 kHz); right crash 14.75/9.27/8.89/9.07/4.76/2.79/2.00/1.80. PER-MODE T60 SCATTER: at least +-40 % about the band law (my per-line p10-p90 spans a factor 2.0-2.6 in every band). AMPLITUDE: per-mode excitation sd 8.4 dB about the band's level law (hihat-data's figure; the sd of my top-50/kHz peak levels, 2.1-8.1 dB per band, is the same number truncated by keeping only the strongest), with per-stroke randomisation ~1 dB above 630 Hz and none below 160 Hz. WHAT THE TOP COSTS (share of energy above the cut, early 0-50 ms / late 0.5-2 s): open hat 28 %/18 % above 8 kHz, 11 %/5.1 % above 12 kHz, 1.6 %/0.4 % above 16 kHz; ride tip 12 %/0.3 %, 5.8 %/-, 0.7 %/-; ride rest 21 %/0.6 %, 5.2 %/-, 0.4 %/-; left crash 10 %/15 %, 4.1 %/3.1 %, 1.5 %/0.4 %; right crash 16 %/7.8 %, 6.9 %/0.4 %, 2.1 %/-. | Nameable set: top-K persistence at K=50/kHz, T=2.5 s, tol 0.5 Hz within each take, then a vote across 3-5 takes of the same articulation at 1.0 Hz, with the whole vote repeated against each other list slid by 7-9 and 40-120 Hz as the chance control (measured chance 0.00-0.15). Per-line T60 from the level lost between the two windows of each take. Band T60 by floor-subtracted Schroeder per third octave. Energy shares by Parseval-exact band power of the de-faded signal over the two stretches. Budget from verify-theory's Weyl density at the mass-derived thicknesses, now cross-checked against the ride's measured line density. | likely | The whole shape of the plate voice. (1) 1500 modes per plate is affordable: at struck-reuse's own anchor of 0.06 % of a core per f64 Verlet mode-step the hat pair is 0.93 core and the five plates 3.6 cores, while an exact modal resonator in f32 at the measured phasor voice's 0.0035 %/mode is 0.054 and 0.21 — so the method choice, not the density, is the CPU question, and verify-theory's independent check already says use the exact resonator. (2) Stop trying to name hat modes; build a generator and judge it on per-band energy and decay, never on a partial list. (3) Carry the bank to 16 kHz on every plate — 8 kHz throws away a fifth of the hat's sustained sound and its loudest third octave is 10 kHz — but let the ride's 10-16 kHz be a statistical band. (4) The hi-hat needs a continuum term of energy comparable to its modal part in EVERY band, not only in the closed state: its spectral level spread (15-20 dB, against 11 for a pure continuum and 29-52 for modes alone) sits one step closer to noise than the ride's (18-27 dB) in every band, and that is why its line count is a third of the ride's. |
| Side finding the brief did not ask for but a designer and any re-counter needs: does the analysis window matter? | It is worth a factor 5.6 and it invalidates any re-count that uses Hann. On a sparse bank at 70 dB SNR, Hann's -31 dB side lobes produce a ring of PROMINENT local maxima around every strong partial (the nulls between them are zeros, so the prominence gate cannot reject them) and they sit at the SAME frequency in both analysis windows, so a persistence estimator counts them as modes. Measured on a bank of 50 known modes/kHz: with Hann my own top-level estimator recovered 278 +- 12 per kHz; with a 4-term Blackman-Harris window (-92 dB side lobes, main lobe 1.9x wider, practical two-tone resolution 2.72/T) the same bank returns 50 +- 3 and decaying noise returns 0 +- 1. | Hann: 278 +- 12 per kHz recovered from a 50 per kHz bank (and 265 at tol 1.0 Hz, 241 at tol 2.0 Hz). Blackman-Harris: 50 +- 3 at tol 0.25-2.0 Hz. Factor 5.6. | The same top-list persistence estimator run twice over the identical synthetic bank, changing only the window; verified against the noise control (0 +- 1) in both cases. | settled | Any future re-count of these files, or of a model's output against them, must use a window whose side lobes are below the material's own floor. It also explains part of the spread between the three published counts without anybody having to be wrong about the physics. |

## What it left on disk

- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/glib.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/gsyn.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/g0_probe.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/g1_count.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/g2_selftest.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/g3_topk.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/g4_hdtest.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/g5_mix.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/g6_gaps.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/g7_named.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/hd_mp.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/count.json
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/topk.json
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/selftest_mine.json
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/hdtest.json
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/named.json
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/out_g1.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/out_g1_hat.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/out_g2_lattice.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/out_g2_noise.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/out_g3_syn.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/out_g3_dbl.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/out_g3_real.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/out_g4_44.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/out_g4_100.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/out_g4_200.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/out_g4_noise.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/out_g4_noise75.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/out_g4_mix50.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/out_g5_mix.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/out_g6.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/out_g7.txt

## The report, as it came

# gap-density: the honest, chance-corrected, resolution-aware partial density of each cymbal

Round 43, 2026-11-28. One agent of the cymbal workflow (the verifiers' priority 2). Everything below is measured by scripts in `F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/` (3 MB); no code was read from, and nothing was written to, built in or run in either repository. The harness refused to let me write `report.md` ("subagents should return findings as text"), so this response is the report.

## The answer first

**hihat-data's 158-300 partials/kHz is its detector's false-positive rate on a continuum, and I measured it: at the open hat's own 75 dB signal-to-floor ratio their pipeline reports 356 partials/kHz from material containing NO partials at all.** On the same decaying-noise material my estimator reports 0 +- 4/kHz. On a 50/kHz bank masked by an equal-energy continuum — the open hat's own mixture — theirs reports 347/kHz of which 307 are spurious, while mine reports 20-48/kHz. Their estimator is accurate on isolated exponentials (36/kHz recovered from 40, 98 from 100, 180 from 200, zero spurious in all three, median frequency error 0.00 cents): what it cannot do is tell a mode from a continuum at a real cymbal's SNR, and that is the whole question.

The honest numbers, close microphone, chance-corrected, at T = 2.5 s and K = 200/kHz with the estimator's own error bar and its resolution limit stated:

| piece | 80-200 Hz | 200 Hz - 6 kHz | 6-10 kHz | 10-16 kHz | nameable lines in total |
|---|---|---|---|---|---|
| open hi-hat (602 Medium pair) | 34 | **5-44** (lower bound; masked) | 25 | 24 | ~60 |
| ride (602 thin crash as ride), tip | 24 | **63-84** | 26 | **-1 (zero)** | ~157 |
| ride, undamped (Ride_rest) | 64 | **84-129** | 10 | **3** | ~128 |
| left crash (Giant Beat) | 29 | **6-26** | 22 | 3 | ~40 |
| right crash (602 thin) | 73 | **0-35** (zero at 500-1000 Hz) | 8 | 0 | ~17 |

Reading it: the **ride is a resolvable modal object at 63-129 lines/kHz up to 6 kHz, which independently confirms the flat-plate Weyl density** (89-107/kHz for an 18-20 inch, 0.92-0.94 mm plate) — so verify-theory's conclusion stands and the Weyl density may be used to set `h`. The **hi-hat is not**: on five takes and two microphones it returns only 5-44 lines/kHz, and the calibration of masked recovery (below) puts its true density between ~50 and ~150/kHz. **The crashes are the least modal of all.** Nothing in these recordings supports 160-300/kHz for any piece, and nothing supports 4500 modes per plate.

**Mode budget: 1500 per plate, not 4500.** 96.8/kHz for the hat pair, 89-107 for the ride, 89-95 for the crashes (verify-theory's Weyl numbers, now confirmed on the instrument by the ride) give 1549 / 1419-1717 / 1419-1512 modes under 16 kHz, ~6000 for the whole five-plate set.

## 1. The estimators, and what each is worth

Two estimators, both written from scratch, both self-tested at the density they are used at — the thing hihat-data did not do.

**Window.** A 4-term Blackman-Harris window, not Hann. This is not cosmetic: on a sparse bank at 70 dB SNR, Hann's -31 dB side lobes make a ring of PROMINENT peaks around every strong partial (the nulls between them are zeros, so a prominence gate cannot reject them), and they sit at the SAME frequency in both analysis windows, so a persistence estimator counts them as modes. Measured: with Hann my own estimator recovered **278 +- 12 per kHz from a 50 per kHz bank**. With Blackman-Harris (-92 dB side lobes, main lobe 1.9x wider, practical two-tone resolution 2.72/T) the same bank returns 50 +- 3. Every number in this report uses Blackman-Harris. Anyone re-counting these files should know that this one choice is worth a factor 5.6.

**E1, whole-list persistence (g1).** Peaks (6 dB prominence, parabolic refinement) in two DISJOINT windows of the decay starting 0.20 s after the contact; the share of window A's peaks seen again in B within +-tol; the chance rate from sliding B by 7-9 Hz and by 40-120 Hz; corrected share `(m0 - mch)/(1 - mch)`. **It is unusable on these cymbals and I report it so that nobody repeats it.** The raw list is so dense that the chance rate reaches 0.05-0.20 at T = 0.5 s, 0.26-0.45 at 1.0 s, 0.39-0.58 at 1.5 s, 0.48-0.51 at 2.0 s and 0.64-0.89 at 3.0 s, and the correction divides by `1 - mch`: the propagated error on the corrected count is +-1 to +-9/kHz at T = 0.5 s, +-5 to +-40/kHz at 1.5 s and +-16 to +-260/kHz at 3.0 s. Every band of every cymbal comes out "0 +- a lot". verify-data's 25-53/kHz for the open hat is this estimator at T = 1.5 s, where its own error bar is +-12 to +-40/kHz — the number is not wrong, it is not resolved.

**E2, top-K persistence (g3) — the one to use.** Truncate BOTH peak lists to their K strongest per kHz before matching. The chance rate is then `2 * tol * K / 1000` — 0.005 at K = 5 and 0.20 at K = 200 — and the corrected count is precise. Raising K traces a curve that equals K while real lines are still being admitted and **flattens at the true density**; on a continuum it is zero at every K. Self-test (jittered-lattice banks, measured T60 8.0-8.7 s, measured 8.4 dB excitation spread, 70 dB SNR, 300-3000 Hz):

| true density | T=0.5 s (res 5.4 Hz) | T=1.0 s (2.7 Hz) | T=1.5 s (1.8 Hz) | T=2.5 s (1.1 Hz) |
|---|---|---|---|---|
| 50/kHz | 47-50 | 50 | 50-53 | 48-51 |
| 100/kHz | 70-75 | 97-100 | 100-104 | 100-101 |
| 200/kHz | 38-54 | 145-147 | 179-185 | 194-195 |
| 300/kHz | 24-49 | 118-124 | 184-216 | 262-281 |
| decaying white noise (a continuum) | 0 +- 1 | 0 +- 1 | 0 +- 2 | 0 +- 3 |

It converges **from below** and never over-reports. Where the window cannot resolve the spacing it under-reports, visibly (the 200 and 300/kHz rows at T = 0.5 s). So E2's number is always a lower bound that saturates at the truth, which is exactly the property a mode budget needs.

**Split pairs do not fool it.** Every open-hat partial beats (0.2-0.9 Hz splitting, 21 dB depth — hihat-data, confirmed by verify-data), so one MODE is two LINES, unresolvable in a 7 s file. Synthesised: a doublet bank of 100 MODES/kHz (200 lines/kHz) split 0.2-0.9 Hz returns **82-95/kHz** — one line per mode, as it should, not 20. A 50-mode/kHz doublet bank returns 46-56; a 200-mode/kHz one returns 144-180. With the split widened to 2-5 Hz (resolvable) the same 100-mode bank returns 163-189, i.e. both members. So the hi-hat's low count is **not** explained by its beating.

**What DOES hold it down: masking by a continuum.** Calibrated on purpose, with the continuum at the band's own energy (g5):

| true modes/kHz | continuum 10 dB under | continuum at equal energy |
|---|---|---|
| 50 | 43-57 | 20-48 |
| 100 | - | 23-53 |
| 200 | - | 38-76 |
| 300 | - | 52-80 |
| 0 | - | 0 +- 4 |

So a measured 20-45/kHz under equal-energy masking means a true **50-150/kHz**, and excludes 250-300/kHz (which would read 52-80). The hat's measured 5-44/kHz therefore brackets verify-theory's 96.8/kHz for the pair and refutes 160-300/kHz by a route independent of the mass argument.

The hat really is more continuum than the ride, measured independently: the standard deviation of `10 log10 |X|^2` inside a band (my own references on the same 2^19 zero-padded spectra: 11.0-11.5 dB = pure continuum, 12-14 = equal mixture, 15-18 = modes 10 dB over the continuum, 29-52 = modes alone) is **15-20 dB for the open hat** against **18-27 dB for the ride** and 14-34 dB for the crashes. The hat sits one step closer to the continuum than the ride in every band.

## 2. The re-count, band by band (g1, g3; `count.json`, `topk.json`)

### 2a. The raw count is a pure detector artefact

Open hat, take 18, close microphone, peaks per kHz:

| band | T=0.5 s | 1.0 | 1.5 | 2.0 | 3.0 | ratio 3.0/0.5 (pure 1/T = 6.0) |
|---|---|---|---|---|---|---|
| 80-200 | 42 | 133 | 192 | 283 | 417 | 10.0 |
| 200-500 | 47 | 160 | 250 | 260 | 423 | 9.1 |
| 500-1000 | 76 | 140 | 204 | 330 | 426 | 5.6 |
| 1000-1500 | 74 | 154 | 226 | 296 | 426 | 5.8 |
| 1500-3000 | 63 | 145 | 190 | 284 | 414 | 6.6 |
| 3000-6000 | 72 | 137 | 202 | 284 | 442 | 6.2 |
| 6000-10000 | 69 | 140 | 210 | 278 | 448 | 6.5 |
| 10000-16000 | 70 | 131 | 213 | 288 | 445 | 6.4 |
| **decaying white noise** | **76** | **143** | **211-224** | - | **345-356** | **4.7** |

Two things settle it. The count scales as 1/T with no saturation at any window from 0.5 to 3 s (verify-data's finding, reproduced with a different window), and **it is the same number in every band from 80 Hz to 16 kHz and the same number that decaying white noise gives.** A spectrum whose peak density is band-independent and equal to noise's is not measuring modes. hihat-data's 158-300/kHz is 0.18/T per Hz, which is what a 1-2 s window yields — their windows.

### 2b. The chance-corrected count, with the gates it has to pass

Modal half-power bandwidth is `sigma/pi = 2.198/T60` (the convention hihat-data, verify-theory and this report share; the brief's shorthand "1/(pi T60)" is the same thing with `tau = T60` instead of `tau = T60/6.9078` and is 6.9x smaller — at the hat's T60 = 8.5 s, 0.258 Hz against 0.037 Hz; the gate's verdict is the same either way). Window resolution is 2.72/T = 1.09 Hz at T = 2.5 s.

Open hat, corrected lines per kHz (T = 2.5 s, tol 0.5 Hz):

| band | K=5 | K=10 | K=20 | K=50 | K=100 | K=200 | gap p05 | bandwidth |
|---|---|---|---|---|---|---|---|---|
| 80-200 | - | - | - | 16+-10 | 37+-20 | 34+-43 | 2.95 | 0.258 |
| 200-500 | - | 3+-3 | 6+-5 | 9+-9 | 18+-15 | 28+-29 | 1.94 | 0.269 |
| 500-1000 | - | 2+-2 | 2+-2 | 3+-3 | 10+-8 | 20+-17 | 2.57 | 0.252 |
| 1000-1500 | - | 0+-1 | 0+-1 | 7+-4 | 15+-10 | 5+-20 | 1.55 | 0.274 |
| 1500-3000 | 1+-1 | 3+-1 | 9+-2 | 19+-4 | 30+-6 | 44+-11 | 1.60 | 0.252 |
| 3000-6000 | 1+-1 | 3+-1 | 5+-1 | 10+-2 | 22+-4 | 28+-7 | 2.30 | 0.293 |
| 6000-10000 | 0+-0 | 3+-1 | 4+-1 | 11+-2 | 20+-3 | 25+-6 | 1.80 | 0.329 |
| 10000-16000 | 1+-0 | 2+-1 | 3+-1 | 8+-2 | 18+-3 | 24+-6 | 1.62 | 0.352 |

Ride, tip, take 15 (T = 2.5 s, K = 200): 24 / 75 / 84 / 79 / 83 / 63 / 26 / -1 per kHz; at K = 100: 36 / 62 / 45 / 56 / 66 / 46 / 23 / 0. Ride undamped (Ride_rest 01) at K = 200: 64 / 96 / 123 / 129 / 117 / 84 / 10 / 3. Left crash at K = 200: 29 / 13 / 7 / 6 / 21 / 26 / 22 / 3. Right crash at K = 200: 73 / 35 / -2 / 10 / 14 / 14 / 8 / -1.

Controls on the hi-hat, because its number is the surprising one: take 04 (softest, peak -32 dBFS), take 11 (middle), the open-tip articulation (take 16) and take 18 on OH_L all give the same 10-45 lines/kHz. **It is the cymbal, not the take, the stroke strength or the microphone.**

### 2c. Where a count is NOT a mode count

Two gates, both from measured numbers, at T = 2.5 s (resolution 1.09 Hz):

* **Modal bandwidth.** It beats the gaps everywhere below 10 kHz (bandwidth 0.11-0.53 Hz against p05 gaps 1.3-3.3 Hz). It FAILS on the ride above 10 kHz: `2.198/T60` is 1.08 Hz (Ride_tip, T60 0.60 s at 16 kHz) and 1.38 Hz (Ride_rest, 0.72 s), i.e. at or above the best resolution a 10 s file gives. **The ride's top two octaves are not resolvable in principle, not just in practice** — and that is exactly where the measured count is 0-3/kHz. Marked.
* **Window resolution.** Every list is hard-core at the detector's edge: minimum gaps are 0.85-4.47 Hz against a 1.09 Hz resolution, and the gap histograms have ZERO entries under 0.5 Hz in all 40 band/piece cells (one entry in 0.5-1 Hz on three of them). This is the same signature verify-theory found in hihat-data's list, and it means **the bottom of every measured gap distribution is the instrument, not the cymbal**: a real pair split by 0.2-0.9 Hz cannot appear as two lines in any of these counts. Marked, in every band of every piece.

Gap distributions of the surviving list (T = 2.5 s, K = 200/kHz; min / p05 / median in Hz): open hat 0.90-2.89 / 1.55-2.95 / 4.0-10.1; ride tip 1.10-4.14 / 1.65-5.07 / 5.0-11.8; ride rest 0.85-2.94 / 1.75-3.17 / 4.3-17.6; left crash 0.97-4.47 / 1.36-4.95 / 8.4-11.4; right crash 1.00-2.48 / 1.61-3.27 / 4.9-15.4. Full histograms over 0-0.5/0.5-1/1-2/2-3/3-5/5-8/8-12/12-20/20-30/30-50/>50 Hz are in `topk.json` and `out_g6.txt`; one example, open hat 1500-3000 Hz (117 lines): 0/0/8/13/21/21/19/13/8/8/5. Ratio sd/mean is well under 1 in every cell: these are repelled levels, not Poisson. **A generated mode set must be drawn from a jittered lattice, not from an exponential gap law.**

## 3. The decisive experiment: hihat-data's own estimator at the density it claimed (g4)

Their pipeline reimplemented from their own `mp.py` (copied into my folder; theirs untouched) with their own constants — ESPRIT, p = 60, 200 Hz sub-bands stepped by 150 Hz and decimated to 501 Hz, two of three segments agreeing within 15 cents and 1.5 Hz, a narrow-band decay fit kept at rms <= 7 dB and 3 dB over the floor — over 300-1500 Hz, the band their claim is about.

| material | true | their pipeline keeps | spurious | recall |
|---|---|---|---|---|
| their own self-test material (gaps 5-40 Hz) | 40/kHz | 36/kHz | 0 | 0.88 |
| lattice bank, measured T60 and spread | 100/kHz | 98/kHz | 0 | 0.98 |
| lattice bank | 200/kHz | 180/kHz | 0 | 0.95 |
| decaying band noise at 49 dB over the floor | **0** | 2/kHz | 2 | - |
| **decaying band noise at 75 dB over the floor (the hat's own SNR)** | **0** | **356/kHz** | **427 of 427** | - |
| 50/kHz bank + continuum of equal energy, 75 dB SNR | 50/kHz | **347/kHz** | **307 of 416** | 0.98 |

Their frequency and T60 accuracy is genuinely excellent where partials exist (median error 0.00 cents and 0 % in T60 on the clean banks; 2.3 cents and -1 % in the mixture). The failure is entirely one of **specificity**, and the only thing that protected it in their self-test was the floor gate — 428 of 441 candidates rejected for not clearing the floor at 49 dB SNR, and **0 of 429 at 75 dB SNR, which is the real hat's condition in every band from 80 Hz to 16 kHz (measured 60-81 dB over the floor).** Their 158-300/kHz, their derived 2.7-3.3 Hz spacing, their "bandwidth/spacing 0.02-0.09, so the partials never become unresolvable", their "3000-5000 modes" and their 0.4-0.8 mm inverted thickness all descend from this one number.

For comparison, on the identical 50-modes-plus-continuum material my top-K estimator reports 20-48/kHz against a truth of 50, and on the identical noise-only material 0 +- 4.

## 4. The mode budget a design should carry

### 4a. How many, per piece, per band

Density is constant with frequency (Weyl; verify-theory re-derived it exactly and the ride's measurement now confirms it on the instrument). Per plate, `dN/df = (S/2h) sqrt(12 rho (1-nu^2)/E)`, WITH multiplicity — so both members of each degenerate pair are already counted:

| plate | modes/kHz | under 8 kHz | under 12 kHz | under 16 kHz |
|---|---|---|---|---|
| hi-hat top (14", 0.93 mm) | 53.2 | 426 | 638 | 851 |
| hi-hat bottom (14", 1.13 mm) | 43.6 | 349 | 523 | 698 |
| **hi-hat pair** | **96.8** | **774** | **1162** | **1549** |
| ride (602 thin, 18-20", 0.92-0.94 mm) | 88.7-107.3 | 710-858 | 1064-1288 | 1419-1717 |
| left crash (Giant Beat 18", 0.83 mm) | 94.5 | 756 | 1134 | 1512 |
| right crash (602 thin 18", 0.99 mm) | 88.7 | 710 | 1064 | 1419 |
| **the five plates together** | **~460** | **~3000** | **~4500** | **~6000** |

At struck-reuse's and pulsus-map's own cost anchor (0.06 % of a core per mode-step for f64 Verlet; 0.0035 %/mode for the measured f32 phasor voice) 1549 modes is 0.93 core as a Verlet bank and 0.054 core as an exact modal resonator, and the whole plate set is 3.6 cores against 0.21. **That gap — not the density — is the choice to make**, and verify-theory's independent check says the exact modal resonator is right anyway (Verlet is +88.5 cents at 16 kHz at oversampling 2).

### 4b. Where naming stops and generating starts

A line is nameable only if it persists across two disjoint windows of one decay AND reappears in at least two other takes at the same frequency, with the sliding control under 0.15 (g7). Nameable lines per kHz, and the total:

| band | open hat | ride tip | ride rest | left crash | right crash |
|---|---|---|---|---|---|
| 80-200 | 8 | 25 | 17 | 17 | 33 |
| 200-500 | 0 | 13 | 7 | 3 | 3 |
| 500-1000 | 4 | 6 | 16 | 0 | 0 |
| 1000-1500 | 2 | 20 | 16 | 0 | 0 |
| 1500-3000 | 13 | 29 | 23 | 2 | 1 |
| 3000-6000 | 6 | 18 | 19 | 2 | 1 |
| 6000-10000 | 4 | 10 | 4 | 4 | 2 |
| 10000-16000 | 1 | 0 | 0 | 2 | 0 |
| **total lines** | **~60** | **~157** | **~128** | **~40** | **~17** |

So the crossover, per piece:

* **Hi-hat: name almost nothing; generate everything.** Only four lines under 1.5 kHz survive three takes — **94.8, 561.9, 749.9 and 1194.9 Hz** (and 561.9 is hihat-data's own 561.82 Hz line, the one with their longest T60, 14.46 s; 94.8 is their 94.8-97.5 Hz group). 60 nameable lines against a budget of 1549 is 4 %. A hat built on a named list will be wrong; it must be generated from the density law from 80 Hz up, with those few lines pinned.
* **Ride: name 200 Hz to 6 kHz, generate above, and stop naming modes at 10 kHz.** 157 lines from the tip takes, 128 from the rest takes (one cymbal, so the union is the set). The 20 under 1.5 kHz seen in three or more takes: **96.5, 116.0, 157.0, 251.3, 362.6, 413.1, 453.5, 669.8, 690.2, 842.3, 1027.6, 1070.4, 1192.9, 1204.5, 1238.2, 1242.5, 1291.7, 1303.6, 1399.6, 1454.8 Hz** — and 251.3 is ride-data's published 251.0 Hz, found again by a method with nothing in common with theirs. Above 10 kHz the ride must not have named modes at all: the modal bandwidth (1.08-1.38 Hz) exceeds the resolution, the measured count is 0-3/kHz, and the band is at the noise floor within a second.
* **Crashes: name below 500 Hz and nowhere else.** 17-40 lines each, half of them in 80-200 Hz (where the 200-500 Hz band's level sd of 28-34 dB marks a handful of very strong isolated low partials — the only clearly modal thing either crash has). Everything from 500 Hz up is generated. The right crash's 500-1500 Hz gives 0 nameable lines and a corrected count of about zero: it is a wash, as crash-data's statistics said.

### 4c. The laws a generated set must follow

**Frequencies.** Constant density per the table in 4a. Drawn from a **jittered lattice**, not Poisson: the measured gap distributions have sd/mean well under 1, zero neighbours closer than 0.5 Hz in 40 of 40 cells, and a hard core at the detector's resolution. A jitter of +-40 % of the mean spacing reproduces the measured shape and is what the self-test banks used. On top of that, every m >= 1 mode is a **split pair, 0.2-0.9 Hz apart** (0.02-0.09 %, i.e. 0.3-1.5 cents at 1 kHz) — that is what makes the open hat beat at 0.23-0.93 Hz with 21 dB of depth, and it is already inside the Weyl count, so splitting a pair does not add a mode.

**T60 against frequency** (my own Schroeder per third octave, floor-subtracted, close microphone):

| piece | 198 | 500 | 1000 | 2000 | 4000 | 8000 | 12699 | 16000 | law |
|---|---|---|---|---|---|---|---|---|---|
| open hat | 8.40 | 7.68 | 7.48 | 8.98 | 7.59 | 6.32 | 6.08 | 6.12 | `T60 = 8.6 (f/200)^-0.072`, band scatter +-1.3 s |
| ride tip | 12.48 | 13.29 | 13.52 | 9.94 | 7.45 | 4.28 | 1.34 | 0.60 | ride-data's `1/T60 = 0.0671 + 2.342e-7 f^1.54` to 10 kHz ONLY |
| ride rest | - | 18.14 | 17.73 | 10.06 | 5.69 | 2.94 | 1.28 | 0.72 | the same law x1.3-1.5 under 2 kHz |
| left crash | 7.81 | 4.71 | 5.10 | 5.55 | 3.93 | 3.68 | 5.53 | 2.22 | ~5.2 s flat under 3 kHz, 2.2-3.7 s above 6 kHz |
| right crash | 14.75 | 9.27 | 8.89 | 9.07 | 4.76 | 2.79 | 2.00 | 1.80 | 9-15 s under 2 kHz, ~`f^-0.8` above |

The hat's law is nearly frequency-independent (1.4:1 over six and a half octaves) and the ride's is 21:1 — verify-data's largest single finding, reproduced here with a third estimator and a third set of takes. Above 10 kHz the ride's published law over-predicts by 2.2x (law 1.30 s against a measured 0.60 s at 16 kHz), so cut it at 10 kHz and fit the top two bands to 0.6-1.3 s. **Per-mode scatter:** my two-window per-line T60 estimates spread p10-p90 by a factor 2.0-2.6 about the median in every band, so a generated set needs at least +-40 % of scatter per mode about the band law. (Those per-line values are biased HIGH — 8-13 s on the hat against the band's 6-9 s, 36-45 s on the ride's low band — because selecting lines that persist selects lines that decayed little; use the band's Schroeder value for the law and the SPREAD for the scatter.)

**Amplitude a strike gives a mode.** Use hihat-data's measured per-partial excitation spread, sd **8.4 dB** about the band's level law (nothing here contradicts it, and the sd of the top-50/kHz peak levels I measure, 2.1-8.1 dB per band, is the same number truncated by keeping only the strongest). Per-band level follows verify-data's corrected level law, and per-stroke randomisation must be ~1 dB above 630 Hz and left alone below 160 Hz (that movement is bleed and the stand).

### 4d. What stopping at 8, 12 or 16 kHz costs

Share of each piece's energy above the cut, close microphone (dB under the total, per cent in brackets):

| piece | stretch | >8 kHz | >12 kHz | >16 kHz |
|---|---|---|---|---|
| open hat | 0-50 ms | -5.6 (28 %) | -9.7 (11 %) | -17.9 (1.6 %) |
| open hat | 0.5-2 s | -7.4 (18 %) | -12.9 (5.1 %) | -23.7 (0.4 %) |
| ride tip | 0-50 ms | -9.2 (12 %) | -12.4 (5.8 %) | -21.3 (0.7 %) |
| ride tip | 0.5-2 s | -25.6 (0.3 %) | -45.9 | -66.6 |
| ride rest | 0-50 ms | -6.7 (21 %) | -12.8 (5.2 %) | -23.5 (0.4 %) |
| ride rest | 0.5-2 s | -22.4 (0.6 %) | -41.0 | -54.1 |
| left crash | 0-50 ms | -10.1 (10 %) | -13.9 (4.1 %) | -18.1 (1.5 %) |
| left crash | 0.5-2 s | -8.1 (15 %) | -15.1 (3.1 %) | -24.3 (0.4 %) |
| right crash | 0-50 ms | -8.0 (16 %) | -11.6 (6.9 %) | -16.7 (2.1 %) |
| right crash | 0.5-2 s | -11.1 (7.8 %) | -24.1 (0.4 %) | -36.4 |

Reading it as a budget decision:

* **Stopping at 8 kHz is not an option for anything.** It throws away 10-28 % of the energy of every piece in the attack and 8-18 % of the hat's and left crash's sustained sound. The hi-hat's loudest third octave is 10 kHz.
* **Stopping at 12 kHz** costs 4-7 % of the attack everywhere and 3-5 % of the hat's and left crash's tail — audible on a hat, probably not on a ride. It saves a quarter of the bank (1162 against 1549 for the hat pair).
* **Stopping at 16 kHz costs 0.4-2.1 %** and is the right cut for all five plates.
* **But the TAILS divide sharply.** Above 8 kHz the ride keeps 0.3-0.6 % of its 0.5-2 s energy while the hat keeps 18 % and the left crash 15 %. So the ride's (and only the ride's) top two octaves can be a short statistical band rather than modes — which the resolution gate in 2c says they must be anyway — while the hat's 8-16 kHz has to be a real, long-ringing modal set: ~470 of the hat pair's 1549 modes live above 8 kHz and they carry a fifth of its sustained sound.

## 5. What this changes for a design

1. **Budget 1500 modes per plate (96.8/kHz for the hat pair, 89-107 for the others), not 3000-5000 per piece.** Both independent routes now agree: the mass-derived thickness (verify-theory) and the ride's measured line density (here, 63-129/kHz saturating at the Weyl value). The hat's measurement brackets 50-150/kHz once masking is calibrated, which contains 96.8 and excludes 250-300.
2. **Generate, do not name.** The whole corpus supports ~60 nameable lines on the hat, ~200 on the ride and 17-40 on each crash — 4 % to 13 % of the bank. The design must be a generated set from the density law with the few measured lines pinned, and a judge that compares per-band energy and decay, never a partial list.
3. **Frequencies from a jittered lattice with split pairs, not from a Poisson draw.**
4. **Two loss laws, not one.** The hat's T60 is flat, the ride's falls 21:1, and above 10 kHz the ride's published law must be replaced by the measured 0.6-1.3 s.
5. **The hat needs a continuum term carrying energy comparable to its modal part, in every band**; the ride needs much less of one; the crashes above 500 Hz are nearly all continuum. This is the same conclusion hihat-data reached for the CLOSED hat from its noise statistics, and it now applies to the OPEN hat as well — which their 300/kHz partial list had hidden.
6. **Carry the bank to 16 kHz on every plate, but let the ride's 10-16 kHz be statistical.**
7. **Never validate a partial detector below the density you then claim**, and re-validate its gates at the SNR of the real material: the gate that saved their self-test at 49 dB did nothing at 75 dB.

## 6. What is still open

* **The hat's true density is bracketed, not pinned: 50-150/kHz.** Closing it needs the masking level measured on the real hat rather than calibrated against synthetic mixtures — a decomposition of each band into a modal and a continuum share. The sd of `10 log10 |X|^2` (15-20 dB on the hat against 11 for pure continuum and 29-52 for modes alone) is a start but is density-dependent and I did not invert it.
* **Why the hat is so much less modal than the ride**, same maker, same room, same estimator. Candidates: the second plate (two interleaved sets, 53.2 + 43.6/kHz, already inside the Weyl number), the rod and clutch (verify-theory shows a clamped centre destroys the (0,s) and (1,s) families), and an air or assembly continuum. Nothing here separates them.
* **The attack is not measured.** Every window starts 0.20 s after the contact; the density and structure of the first 200 ms — where the crashes' whole nonlinearity lives — is untouched by this work.
* **The nameable lines' T60s are biased high by the selection.** A proper per-line T60 needs a narrow-band fit per line, which is hihat-data's `fit_partial` applied only to the ~60 and ~200 lines that survive my cross-take gate — cheap, and the one place their machinery should be reused.
* **Whether 1500 modes per plate is enough PERCEPTUALLY.** The budget is now a physical number; the audibility of truncating it is not measured, and verify-data's open item (an ABX against a known per-band error) is the right instrument.

## 7. What it left on disk

All in `F:/projects/cantus-work/tympanum-r43/cymbals/gap-density/` (3 MB). Run as `F:/projects/cantus-refs/venv/Scripts/python.exe -I <script>`.

* `glib.py` — conventions and estimators from scratch: the de-fade and the honest end at 0.9325 T, the Blackman-Harris spectrum with its side-lobe reason written down, peak picking with parabolic refinement, `persistence` with its propagated error, gap statistics, floor-subtracted Schroeder T60, and the band floor taken from a kick take on the same microphone.
* `gsyn.py` — synthetic banks built to the measured numbers (T60, 8.4 dB spread, split pairs, jittered lattice or Poisson, band SNR).
* `g1_count.py` + `out_g1.txt`, `out_g1_hat.txt` + `count.json` — the whole-list persistence re-count: raw peaks per kHz at five window lengths and five tolerances, the near and far chance rates, the corrected count with its error, the band T60, bandwidth, resolution and signal-to-floor, for five cymbals and eight bands.
* `g2_selftest.py` + `out_g2_lattice.txt`, `out_g2_noise.txt` + `selftest_mine.json` — the whole-list estimator against known banks at 50/100/200/300 per kHz and against decaying noise, including the Hann result that forced the window choice (278/kHz recovered from a 50/kHz bank).
* `g3_topk.py` + `out_g3_syn.txt`, `out_g3_dbl.txt`, `out_g3_real.txt` + `topk.json` — the top-K estimator: its self-test on known banks, its doublet control, and the measurement on nine real take/channel cases with gap histograms.
* `g4_hdtest.py`, `hd_mp.py` + `out_g4_44.txt`, `out_g4_100.txt`, `out_g4_200.txt`, `out_g4_noise.txt`, `out_g4_noise75.txt`, `out_g4_mix50.txt` + `hdtest.json` — hihat-data's pipeline reimplemented from their own `mp.py` (copied, not modified) and run at 40, 100 and 200 partials/kHz, on pure decaying noise at two SNRs, and on 50 partials/kHz plus a continuum. The 356/kHz row is the decisive one.
* `g5_mix.py` + `out_g5_mix.txt` — the masked-recovery calibration: both estimators on the same mixtures of known modes and continuum.
* `g6_gaps.py` + `out_g6.txt` — the gap tables against bandwidth and resolution, the continuum-share statistic with its own references, the energy above 8/12/16 kHz early and late, and T60 per third octave for all five pieces.
* `g7_named.py` + `out_g7.txt` + `named.json` — the nameable set: cross-take persistence with a sliding control, per band, with the line lists under 1.5 kHz and the per-line T60 distribution.
* `g0_probe.py` — the file survey (format, length, channels, peak) the rest is built on.
