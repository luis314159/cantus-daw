# gap-speed

From round 43's design of the cymbals (a workflow of nine agents, 2026-11-28/29: five
gap experiments the verifiers had ranked, three independent designs, one judge).

## What it found

The Write tool refused report.md ("subagents should return findings as text"), so the whole report is in the `report` field below. Nothing is lost; every script and its output log is on disk under F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/.

Four results, three of them settled.

1. THE WIDTH INVERSION CANNOT WORK, and I can say by how much. The forward map is nearly flat: over 0.15-16 m/s (x107) the Hertz-on-a-resistance pulse's -6 dB width moves only 293.7 -> 188.2 us (shank, radial k) and 191.8 -> 160.7 us (tip, along-grain k), so d ln v / d ln w = -10.5 and -26.7. One 44.1 kHz sample (22.7 us) is 9.9 % of a 230 us lobe, i.e. ONE SAMPLE OF ERROR IS x2.8 TO x13.9 IN VELOCITY - and every measured width in the study is quantised to exactly one sample. Worse: the measured widths are not monotone and where they trend the sign is WRONG. Spearman of lobe width against take: +0.10 closed tip, +0.28 closed shank, +0.31 semi-open, -0.60 open, -0.23 open tip, -0.37 foot, +0.07/+0.08 crashes, +0.68 ride tip, +0.43 ride bell, +0.13 ride shank (mean +0.12, model demands -1). Reason: the "width" is the -6 dB width of the Hilbert envelope of a 4th-order zero-phase 2 kHz high pass, whose own ring is 110-300 us; fed the simulated pulse through hihat-data's s08 chain verbatim, the apparent lobe SATURATES at 113.4 us for every speed 0.15-5.6 m/s on the tip stiffness, and is non-monotone on acceleration.

2. THE LADDER COMES FROM THE IMPULSE AND IT IS CLEAN. J = m v exactly for a resistance, so band energy below the contact corner goes as v^2. Measured on 250 Hz-1 kHz over 0-20 ms: monotone, r 0.91-0.99, five microphones agreeing per take to +-5-20 %. Spans: closed tip x10.5, closed shank x10.7, semi-open x10.1, open x16.6, open tip x9.4, foot x5-16, crash left x7.9, crash right x7.9, ride tip x19.7, ride shank x18.9, ride bell x12.8, ride rest x1.2; +0.89 to +2.78 dB per take. The ABSOLUTE scale is not in this data (no calibration; the widths are too ill-conditioned to anchor it). Anchored at 6 m/s for the hardest stroke the closed hat reads 0.57 -> 6.00 m/s.

3. THE CLOSED HAT'S LATE SUPER-LINEARITY IS CONTACT DAMPING, NOT A TRANSFER - settled by energy conservation, no model needed. At 100-200 ms EVERY band is super-linear at once (1.31 at 250 Hz-1 kHz, 1.76 at 1.5-6.5 kHz, 1.96 at 8-16 kHz) and so is the BROADBAND SUM: 1.58 dB/dB close, 1.51 OH_L, 1.51 OH_R, against 1.00-1.18 over 0-20 ms. A cascade conserves the total; nothing was moved, less was lost. Four confirmations: dL/dx = 1.00 at the 5 ms frame (no excess as t -> 0); measured d(dL/dx)/dt = +2.24/+2.12/+2.91/+2.18 per second against an independently measured -dR/dx of +1.97 to +3.55; dividing each take by its own exponential removes the whole effect on the closed shank (1.41 -> 0.95) and the injected level comes out exactly linear there (dA/dx = 0.965); and the effect exists ONLY where the plates touch - open, semi-open and open tip are 0.91-1.17 dB/dB broadband at 100-200 ms and flat in time. A plate nonlinearity would be strongest on the open hat. It is absent there.

4. THE CONTACT EXPLAINS ALL THE BRIGHTENING, and verify-theory's +8.4 dB is ~4.8 dB too big because its 125 Hz base is bleed and the stand (that band grows at only 0.92 dB/dB). Over the attack (0-10 ms), floor-gated, base 630 Hz-1.26 kHz: 8-16 kHz excess +1.6 (close), +7.1 (OH_L), +1.6 (OH_R) dB on the closed tip. The Hertz contact over the measured x10-12 ladder gives +1.5 dB (tip along-grain k) to +9.3 dB (shank radial k) - it BRACKETS the measurement. Of the ~28-30 dB growth at 16 kHz, 21.5 dB is the impulse, +4 to +6 dB is the contact shortening, 0 +- 3 dB is left for anything else.

DESIGN CONSEQUENCE: the hi-hat is a LINEAR plate. With README findings 2 and 6, every level-dependent thing measured on it lives at the two contacts - the stick's Hertz contact (brightening) and the plate-on-plate contact (damping). No cascade, no SAV, no coupling tensor on the hat. Give the closed state a loss that falls with amplitude: dR/dx = -2.4 to -2.7 dB/s per dB at 250 Hz-1 kHz, -2.0 to -3.1 at 1.5-6.5 kHz, -3.6 to -4.3 at 8-16 kHz (T60 x1.25-2.06 longer over 21 dB), saturating by ~150 ms, with the sign reversing (+0.4 to +1.0) for semi-open and open.

## The questions it was given

| question | answer | number | method | confidence | changes |
|---|---|---|---|---|---|
| (a) Invert the measured contact widths per take and per articulation: give the implied speed ladder and check it is monotone. | It cannot be done, and the reason is quantified rather than a failure to try. The forward map is almost flat - the Hertz-on-a-resistance pulse's -6 dB width runs 293.7 -> 188.2 us over 0.15-16 m/s for the shank's radial stiffness (d ln w/d ln v = -0.0951) and 191.8 -> 160.7 us for the tip's along-grain stiffness (-0.0374) - so inverting multiplies error by 10.5x and 26.7x. One 44.1 kHz sample is 22.7 us = 9.9 % of a 230 us lobe, hence one sample of width error is a factor 2.8 (shank) to 13.9 (tip) in velocity, and every measured width in the study is quantised to exactly one sample (the closed tip's lobe takes 9 distinct values over 22 takes, the open tip 5 over 15). And the measured widths are not monotone: Spearman against take number is +0.10 (closed tip), +0.28 (closed shank), +0.31 (semi-open), -0.60 (open), -0.23 (open tip), -0.37 (foot), +0.07/+0.08 (crashes), +0.68 (ride tip), +0.43 (ride bell), +0.13 (ride shank) - mean +0.12 where the model demands -1. The cause is the measurement chain: the published 'width' is the -6 dB width of the first lobe of the Hilbert envelope of a 4th-order zero-phase Butterworth high pass (2 kHz for hat and crash, 200 Hz-16 kHz for the ride), whose own ring is 110-300 us. Putting the simulated pulse through hihat-data's s08_contact.py chain verbatim, the apparent lobe saturates at 113.4 us for every speed from 0.15 to 5.6 m/s on the tip stiffness, and on acceleration it is non-monotone (158.7 -> 113.4 -> 136.1 us). The ride's +0.68 is the giveaway: a wider filter band lets the plate's own build-up into the first lobe, so a harder stroke makes the 'contact' look wider. | d ln v / d ln w = -10.5 (shank) and -26.7 (tip); one 44.1 kHz sample (22.7 us) = x2.8 to x13.9 in velocity; mean Spearman of width against take +0.12 over 11 articulations (model: -1.0) | Re-integrated the Hertz spring in series with the plate resistance at dt 2e-8 s for 15 speeds and two stiffnesses, measured the pulse under four conventions, then re-ran hihat-data's s08_contact.py measurement code verbatim on the decimated 44.1 kHz pulse (force and acceleration); Spearman of every published per-take width against take number. | settled | Delete the contact-width route from the plan's evidence base. No velocity law, stiffness choice or grain hypothesis may be fitted to a measured contact width. Where a contact time must be checked against data, check the attack COLOUR instead: the first-3-ms tilt is monotone with take on five of six hi-hat articulations (Spearman +0.11 to +0.66) where the width is not. |
| (a) Report the map (take number to m/s) per articulation with its uncertainty. | The ratio ladder is settled; the absolute scale is not. A pure resistance arrests the mass completely, so the impulse is exactly J = m v; below the contact's corner the force spectrum is flat at J, the drive-point mobility is a frequency-independent 1/Z, and radiation, microphone and band weight are one constant per band - so band energy in a window short enough that nothing has decayed goes as v^2 and v_i/v_j = 10^((L_i-L_j)/20). Measured on the 250 Hz-1 kHz third octaves over 0-20 ms, every articulation gives a monotone ladder (r 0.91-0.99 against take) and the five microphones agree on each take's ratio to +-5-20 % and on the span to +-10-20 %. Spans: closed tip x10.5 (per-mic x8.6-12.2), closed shank x10.7 (x10.0-11.6), semi-open x10.1 (x8.6-12.5), open x16.6 (x12.9-27.0), open tip x9.4 (x8.2-9.9), foot x5.1-16.2, crash left x7.9 (x6.9-8.1), crash right x7.9 (x6.7-10.5), ride tip x19.7 (x18.0-19.7), ride shank x18.9 (x17.2-18.9), ride bell x12.8 (x11.3-12.8), ride rest x1.2. Per-take step +0.89 dB (closed tip) to +2.78 dB (ride shank) = x1.11 to x1.38 in speed. Anchored at 6.0 m/s for the hardest stroke (the chain-width median of 181 us on the radial map independently puts the closed shank's middle at 2.8 m/s, supporting a 0.85-9.2 m/s ladder), the closed tip reads 0.57 0.72 0.85 1.43 1.63 1.46 1.90 2.38 2.71 2.74 2.42 2.95 3.29 3.23 3.92 3.02 2.99 3.85 4.98 5.55 6.00 5.38 m/s for takes 03-24; the closed shank 0.56 0.78 1.26 1.58 1.72 1.74 2.33 2.58 3.26 3.50 4.22 4.86 4.13 4.50 5.97; the semi-open 0.59 0.88 1.05 1.43 1.47 1.94 2.29 3.57 3.55 3.82 3.71 4.87 5.47 4.98 5.95; the open 0.35 0.46 0.60 1.10 1.03 1.50 1.91 2.19 2.62 2.92 3.77 4.03 5.30 5.64 5.79; the open tip 0.64 0.91 0.97 1.44 1.79 2.01 2.72 3.26 3.59 3.67 4.31 4.45 4.93 4.87 6.00. Three caveats: the FOOT is not a stick (a harder chick is darker, +18.1 dB at 39 Hz against +3.8 at 4 kHz, so E ~ v^2 need not hold and 'x5-16' is the honest range); E ~ v^2 assumes a constant effective mass, so if the grip stiffens on hard strokes part of the span is mass and the true speed span is smaller; the open hat's span is the least certain because its softest takes sit nearer the floor. | ratios good to +-5-20 % per take; spans x9.4-19.7 across the stick articulations; absolute scale uncertain by about a factor 2 (anchor assumed, hardest stroke = 6.0 m/s) | Per take and per microphone, 250 Hz-1 kHz band energy over 0-20 ms from each agent's envelopes-*.npz (fade already divided out, close-mic file starts at the contact), then v ratio = 10^(dB/20); the five microphones' independent estimates give the per-take uncertainty. | likely | Pulsus can be given a physical velocity law now: v(vel) = v_min (v_max/v_min)^((vel-1)/126) with a x20-30 span (0.3-8 m/s reproduces every measured span), the bank excited by the integrated Hertz pulse rather than a tabulated attack, and ONE calibration constant left open. Each articulation's recorded reference covers only a sub-range of that law, so the kit's bank must not assume the whole MIDI range is sampled. |
| (a) Check the ladder's span against the prediction tilt = 10.4 log10(span) - 0.5 dB, and cross-check against the impulse implied by the measured 0-20 ms energy. If the two inversions disagree, say by how much and which to trust. | The two usable inversions agree to within a factor 1.2 at best and 2.5 at worst, and the whole disagreement is which microphone measures the 16 kHz growth. Impulse ladder (five mics): closed tip x8.6-12.2, mean x10.5; closed shank x10.0-11.6, mean x10.7. Tilt ladder, S = 10^((excess+0.5)/10.4) using the 16 kHz excess over a 630 Hz-1.26 kHz base: closed tip x4.2 (close mic) / x12.3 (OH_L) / x5.3 (OH_R); closed shank x2.3 / x2.3 / x6.2. The width ladder gives no information at all (see the first answer). Trust the IMPULSE ladder: it is monotone (r 0.91-0.99), agrees across five microphones to +-5-20 %, and rests on the one exactly known property of the contact (J = m v), whereas the tilt inversion rests on the contact's STIFFNESS, which this data does not pin down. A side-finding that matters: the measured absolute widths (tip median 159 us, shank 181 us) sit where the RADIAL model puts them for both, not where the along-grain model puts a tip strike (whose chain lobe saturates at 113 us) - so the 'tip = end grain, shank = radial' split that plate-physics and struck-reuse used is not supported by the widths, and it swings the brightening the contact can supply from +1.5 to +9.3 dB. | impulse x10.5 (closed tip) and x10.7 (closed shank) against tilt x4.2-12.3 and x2.3-6.2; discrepancy a factor 1.2-2.5, entirely between microphones | Impulse ladder as above; tilt ladder from the 0-10 ms per-band dB/dB regressed on the ladder reference, floor-gated, excess taken over a 630 Hz-1.26 kHz base and inverted through verify-theory's fit. | likely | Fit the velocity law to the impulse ladder, then let the Hertz contact's own spectrum supply the brightening - do not fit the contact's stiffness to a measured tilt, and do not take the tip/shank stiffness split as established. |
| (b) Is the closed hat's super-linear late level law (1.48-2.12 dB/dB over 100-200 ms above 1.5 kHz) a nonlinearity or amplitude-dependent contact damping? | Amplitude-dependent contact damping. Settled, by an argument that needs no model: energy cannot be created, and a cascade between bands conserves the total, so it can only make one band super-linear by making another sub-linear. Measured at 100-200 ms on the closed tip, EVERY band is super-linear at once - 1.31 dB/dB (250 Hz-1 kHz), 1.76 (1.5-6.5 kHz), 1.96 (8-16 kHz) - and so is the BROADBAND SUM: 1.58 dB/dB on the close microphone, 1.51 on OH_L, 1.51 on OH_R, against 1.00-1.18 over 0-20 ms on the same takes. There is 1.58 dB more energy in total at 100-200 ms per dB of strike; nothing was moved, less was dissipated. Four further tests agree. (i) At t -> 0 the law is exactly linear: the 5 ms frame gives dL/dx = 1.00 (close) and 1.09 (OH_L) in 1.5-6.5 kHz, so there is no excess at the moment the energy arrives. (ii) The growth of dL/dx with time equals the independently measured level-dependence of the decay rate: measured +2.24 / +2.12 / +2.91 / +2.18 per second (closed tip close/OH_L, closed shank close/OH_L) against -dR/dx of +1.97/+2.03/+3.08/+2.30 from my own 20-200 ms fits and +5.00/+2.32/+3.55/+2.78 from hihat-data's published D30. (iii) Dividing each take by its own exponential removes the whole effect on the closed SHANK (100-200 ms dB/dB 1.41 -> 0.95 close, 1.33 -> 0.99 OH_L; the intercept test gives dA/dx = 0.965 close / 0.997 OH_L, i.e. the injected level is exactly linear) and two thirds of it on the closed TIP (1.71 -> 1.41, 1.61 -> 1.31), the residue being the tip's two-slope decay that one exponential cannot carry. (iv) The effect exists ONLY where the plates touch: semi-open, open and open-tip are 0.91-1.17 dB/dB broadband at 100-200 ms and 0.95-1.24 over 0-20 ms, flat in time (d(dL/dx)/dt = -0.97 to +0.41 per second). A plate nonlinearity would be strongest on the OPEN hat, which swings freest at the same level; it is absent there. The excess also saturates: dL/dx rises from 1.00 at 5 ms to a plateau of 1.84 at 130-140 ms and falls back to 1.51 by 200 ms. | broadband 100-200 ms dB/dB = 1.58 / 1.51 / 1.51 on three microphones (vs 1.00-1.18 at 0-20 ms); dL/dx = 1.00 at the 5 ms frame; d(dL/dx)/dt = +2.1 to +2.9 per second against an independently measured -dR/dx = +2.0 to +3.6 | env5 band envelopes (10 ms rms, 5 ms hop) from envelopes-Hihat_*.npz; dL/dx per 5 ms frame regressed on the 250 Hz-1 kHz 0-20 ms reference; decay rate per take fitted over 20-200 ms and taken from decay2-*.json's D30; normalisation by each take's own exponential; broadband and per-band-group conservation test on three microphones; the same for closed shank, semi-open, open and open tip. | settled | Build a contact loss that falls with the strike's amplitude, NOT a cascade between bands. Target dR/dx = -2.4 to -2.7 dB/s per dB at 250 Hz-1 kHz, -2.0 to -3.1 at 1.5-6.5 kHz and -3.6 to -4.3 at 8-16 kHz (T60 x1.25-1.5 longer low and mid, x1.4-2.06 at 8-16 kHz over a 21 dB ladder), saturating by ~150 ms, applied to EVERY band (the low bands are super-linear too) with the sign reversing (+0.4 to +1.0) for semi-open and open - one signed coefficient driven by the contact area covers all three states. Acceptance test, no listener needed: at 21 dB of ladder the render must give broadband 100-200 ms 1.5-1.6 dB/dB, 0-10 ms 1.0-1.2, every band >= 1.0 at 100-200 ms, and d(dL/dx)/dt = +2.1 to +2.9 per second. |
| (c) Does the Hertz contact ALONE explain the closed hat's velocity brightening? With the ladder from (a), how much of the measured growth is the contact's shortening and how much is left for anything else? | Yes, with room to spare, and verify-theory's +8.4 dB figure is about 4.8 dB too big. Measured over the ATTACK (0-10 ms, so the damping of (b) cannot contaminate it), with the per-band noise floor gated and the base at 630 Hz-1.26 kHz where the hi-hat really radiates, the 8-16 kHz excess over the base across the whole ladder is +1.6 dB (close), +7.1 (OH_L), +1.6 (OH_R) on the closed tip and +1.0 / +2.6 / +3.7 on the closed shank; at 16 kHz alone, +3.7 / +9.1 / +4.2 dB. The same quantity measured from a 125 Hz base is +8.5 dB - but the 125 Hz band grows at only 0.92 dB/dB, because at 125 Hz a close hi-hat microphone hears the stand and the rest of the kit, not the cymbal, and that part does not scale with the stroke; so about 4.8 dB of verify-theory's '+8.4 dB tilt' is the low band under-growing, not the high band over-growing. The Hertz contact over the measured x10-12 ladder gives an 8-16 kHz excess of +1.5 dB with the tip's along-grain stiffness (k 1.78e9) and +8.7 to +9.3 dB with the shank's radial stiffness (k 2.01e8): it BRACKETS the measurement, matching the close microphone to 3 % with the tip stiffness and OH_L to 19 % with the radial. Decomposition of the ~28-30 dB total growth at 16 kHz over the ladder: 21.5 dB is the impulse itself (20 log10 of the speed span), +4 to +6 dB is the contact's shortening, and 0 +- 3 dB is left for anything else - where +-3 dB is the spread between microphones, not a residual. Two separate slips produced verify-theory's paradox: its model prediction (+14.4 dB at x27, tilt = 10.4 log10 S - 0.5) was computed with the RADIAL stiffness and then compared with a TIP-strike measurement, and its x17.6 speed span came from the 0-200 ms energy span, which the level-dependent damping of (b) inflates. Use the 0-10 ms window and the paradox dissolves. | measured 8-16 kHz attack excess +1.0 to +7.1 dB over a x10-12 ladder (16 kHz alone +3.7 to +9.1); model +1.5 dB (tip k) to +9.3 dB (radial k); residual for any other mechanism 0 +- 3 dB | 0-10 ms per-band dB/dB regressed on the impulse ladder, floor-gated with floor.json's p10 + 10 dB, on all five microphones; the model's growth computed band by band from the same Hertz integration at v_lo and v_hi set by the measured span, with the excess taken over the identical 630 Hz-1.26 kHz base; clipping ruled out by reading the wavs (hardest closed takes peak at -8.4 to -14.3 dBFS, no sample within 0.01 dB of full scale). | settled | The hi-hat needs NO nonlinearity. With README findings 2 (closed hat is noise, no collisions to resolve) and 6 (10 cents of drift, no tension nonlinearity), plus answer (b), every level-dependent thing measured on the hi-hat lives at the two contacts - the stick's Hertz contact (brightening) and the plate-on-plate contact (damping). Build no cascade, no SAV scheme and no nonlinear coupling tensor on the hat: that deletes the most expensive and least testable part of its budget and removes finding 9's drift-regulation worry from the hat entirely (it still stands for the Giant Beat crash, whose arrest ceiling is real). |

## What it left on disk

- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/a1_ladder.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/a2_invert.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/a3_energy.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/a4_others.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/b1_discriminate.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/b2_conserve.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/b3_law.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/c1_final.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/out_a1_ladder.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/out_a2_invert.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/out_a3_energy.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/out_a4_others.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/out_b1_discriminate.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/out_b2_conserve.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/out_b3_law.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/out_c1_final.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/forward.json
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/measured.json
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/energy.json
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/ladder.json
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/ladder_others.json
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/discriminate.json
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-speed/contact_share.json

## The report, as it came

# gap-speed: the strike-speed ladder, and whether the hi-hat needs any nonlinearity

Round 43, 2026-11-28. The verifiers' priorities 3 and 6. The Write tool refused `report.md`
("subagents should return findings as text"), so this is the whole report. Everything below is
measured or derived in `F:\projects\cantus-work\tympanum-r43\cymbals\gap-speed\`
(`a1_ladder.py`, `a2_invert.py`, `a3_energy.py`, `a4_others.py`, `b1_discriminate.py`,
`b2_conserve.py`, `b3_law.py`, `c1_final.py`, each with its `out_*.txt` log; data
`forward.json`, `measured.json`, `energy.json`, `ladder.json`, `ladder_others.json`,
`discriminate.json`, `contact_share.json`). No file of either repository was touched; no
cargo, rustc or build was run; 376 KB written.

## The four answers

**1. The contact-width inversion the verifiers proposed does not work, and I can say exactly
why.** The forward map is almost flat: over 0.15-16 m/s (a 107x span) the Hertz-on-a-
resistance pulse's -6 dB width moves only 293.7 -> 188.2 us for the shank's radial stiffness
(`d ln w / d ln v = -0.0951`) and 191.8 -> 160.7 us for the tip's along-grain stiffness
(`-0.0374`). Inverting multiplies error by **10.5x (shank) and 26.7x (tip)**. One 44.1 kHz
sample is 22.7 us = 9.9 % of a 230 us lobe, so **one sample of width error is a factor 2.8
(shank) to 13.9 (tip) in velocity**, and every measured width in the study is quantised to
exactly one sample (the hi-hat's closed-tip lobe takes only 9 distinct values over 22 takes;
the open tip takes 5 over 15). Worse, the measured widths are **not monotone, and where they
trend at all the sign is wrong**: Spearman of lobe width against take number is +0.10
(closed tip), +0.28 (closed shank), +0.31 (semi-open), -0.60 (open), -0.23 (open tip),
-0.37 (foot), +0.07 / +0.08 (the two crashes), +0.68 (ride tip), +0.43 (ride bell), +0.13
(ride shank) - mean **+0.12**, where the model demands -1. The energy ladder on the same
takes is +0.98 to +1.00. The reason is in the measurement, not the physics: the "width" is
the -6 dB width of the first lobe of the *Hilbert envelope of a 4th-order zero-phase
Butterworth high pass* (2 kHz for hi-hat and crash, 200 Hz-16 kHz for the ride), whose own
ring is 110-300 us; I put the simulated pulse through hihat-data's `s08_contact.py` chain
verbatim and the apparent lobe **saturates at 113.4 us for every speed from 0.15 to 5.6 m/s**
on the tip stiffness, and is *non-monotone* (158.7 -> 113.4 -> 136.1 us) when the chain is fed
acceleration rather than force. The ride's +0.68 is the giveaway: a wider filter band lets
the plate's own build-up into the first lobe, and a harder stroke fills more modes, so the
"contact" gets *wider* with force. **Do not build a velocity law on measured contact widths.**

**2. The ladder comes out of the impulse instead, and it is clean.** A pure resistance
arrests the mass completely, so the impulse is exactly `J = m v`; below the contact's corner
the force spectrum is flat at `J`, the drive-point mobility is a frequency-independent `1/Z`,
and radiation, microphone and band weight are one constant per band. So band energy in a
window short enough that nothing has decayed goes as `v^2`, and `v_i/v_j =
10^((L_i-L_j)/20)`. Measured on the 250 Hz-1 kHz third octaves over 0-20 ms, every
articulation gives a monotone ladder with r = 0.91-0.99 against take number, and the five
microphones agree on each take's ratio to **+-5-20 %** and on the span to +-10-20 %. Spans:
**closed tip x10.5, closed shank x10.7, semi-open x10.1, open x16.6, open tip x9.4, foot
x5-16, crash left x7.9, crash right x7.9, ride tip x19.7, ride shank x18.9, ride bell x12.8,
ride rest x1.2.** The per-take step is +0.89 dB (closed tip) to +2.78 dB (ride shank), i.e.
x1.11 to x1.38 in speed per take. The **absolute** scale is the part this data cannot give:
there is no calibration anywhere in the set, and the widths - the only absolute mechanical
observable - are too ill-conditioned to anchor it (see 1). Under the chain convention the
closed shank's median lobe of 181 us lands at 2.8 m/s on the radial map, which with a x10.7
span puts the ladder at 0.85 -> 9.2 m/s; anchoring the hardest stroke at 6 m/s instead gives
the table in A below. **Treat the ratios as settled and the absolute scale as one
calibration constant, good to about a factor 2.**

**3. The closed hat's super-linear late level law is amplitude-dependent CONTACT DAMPING, not
a transfer of energy. This is settled, by an argument that does not depend on any model.**
Energy cannot be created. A cascade between bands conserves the total, so it can only make
one band super-linear by making another sub-linear. Measured at 100-200 ms on the closed tip,
**every band is super-linear at once** - 1.31 (250 Hz-1 kHz), 1.76 (1.5-6.5 kHz), 1.96
(8-16 kHz) dB/dB - and so is the **broadband sum: 1.58 dB/dB** on the close microphone, 1.51
on OH_L, 1.51 on OH_R, against 1.00-1.18 over 0-20 ms on the same takes. There is 1.58 dB
more energy *in total* at 100-200 ms per dB of strike. Nothing was moved; less was lost. Four
further tests all agree: (i) at t -> 0 the law is exactly linear - the 5 ms frame gives
dL/dx = **1.00** (close) and 1.09 (OH_L) in 1.5-6.5 kHz, so there is no excess at the moment
the energy arrives; (ii) the growth of dL/dx with time equals the independently measured
level-dependence of the decay rate - measured **+2.24 / +2.12 / +2.91 / +2.18 per second**
(closed tip close/OH_L, closed shank close/OH_L) against `-dR/dx` = +1.97/+2.03/+3.08/+2.30
from my own 20-200 ms fits and +5.00/+2.32/+3.55/+2.78 from hihat-data's published D30; (iii)
dividing each take by its own exponential removes the whole effect on the closed **shank**
(1.41 -> 0.95 close, 1.33 -> 0.99 OH_L) and two thirds of it on the closed tip (1.71 -> 1.41,
1.61 -> 1.31), the residue being the tip's two-slope decay that one exponential cannot carry -
and the intercept test on the shank gives `dA/dx = 0.965 (close) / 0.997 (OH_L)`, i.e. the
*injected* level is exactly linear; (iv) **the effect exists only where the plates touch.**
Semi-open, open and open-tip are 0.91-1.17 dB/dB broadband at 100-200 ms and 0.95-1.24 over
0-20 ms, flat in time (d(dL/dx)/dt = -0.97 to +0.41 per second). A plate nonlinearity would be
*strongest* on the open hat, which swings freest at the same level. It is absent there.

**4. The Hertz contact explains all of the closed hat's velocity brightening, with room to
spare - and verify-theory's +8.4 dB figure is about 4.8 dB too big because its 125 Hz base is
bleed and the stand.** Measured over the attack (0-10 ms, so the damping of answer 3 cannot
contaminate it), with the per-band noise floor gated and the base taken at 630 Hz-1.26 kHz
where the hi-hat really radiates: the 8-16 kHz excess over the base across the whole ladder is
**+1.6 dB (close), +7.1 (OH_L), +1.6 (OH_R)** on the closed tip and +1.0 / +2.6 / +3.7 on the
closed shank; at 16 kHz alone, +3.7 / +9.1 / +4.2 dB. The same quantity measured from a 125 Hz
base is +8.5 dB - but the 125 Hz band grows at only 0.92 dB/dB, because at 125 Hz a close
hi-hat microphone hears the stand and the rest of the kit, not the cymbal, and that part does
not scale with the stroke. The Hertz contact over the measured x10-12 ladder gives an 8-16 kHz
excess of **+1.5 dB with the tip's along-grain stiffness (k = 1.78e9) and +8.7 to +9.3 dB
with the shank's radial stiffness (k = 2.01e8)** - it **brackets** the measurement, and
hits it within 3 % on the close microphone with the tip stiffness and within 19 % on OH_L with
the radial. So of the ~28-30 dB total growth at 16 kHz over the ladder, **21.5 dB is the
impulse itself, +4 to +6 dB is the contact's shortening, and 0 +- 3 dB is left for anything
else** - and +-3 dB is the spread between microphones, not a residual. The hi-hat needs **no
nonlinearity** for its brightening. (Two separate slips produced verify-theory's paradox: its
model prediction used the RADIAL stiffness against a TIP-strike measurement, and its x17.6
speed span came from the 0-200 ms energy span, which the damping of answer 3 inflates.)

## A. The ladder, take by take

Reference: 250 Hz-1 kHz band energy over 0-20 ms, close microphone (`Hihat` for the hats,
`Ride` for the ride, `OH_L`/`OH_R` for the crashes, which have no close microphone). `v/v_hard`
is the mean of the five microphones' estimates; the last column is the factor covering +-1 sd
across them. The hardest take is marked in bold.

| articulation | takes | span (dB) | v span | dB/take | v/v_hard (softest -> hardest) | +- |
|---|---|---|---|---|---|---|
| Hihat_closed | 03-24 (22) | 21.5 | x10.5 | +0.89 (r 0.95) | 0.096 0.120 0.142 0.239 0.272 0.244 0.316 0.397 0.452 0.457 0.403 0.491 0.549 0.538 0.654 0.503 0.498 0.642 0.830 0.924 **1.000** 0.897 | 1.03-1.19 |
| Hihat_closed_shank | 02-16 (15) | 20.7 | x10.7 | +1.25 (r 0.93) | 0.093 0.129 0.210 0.263 0.286 0.289 0.388 0.430 0.544 0.584 0.703 0.810 0.688 0.751 **0.994** | 1.01-1.20 |
| Hihat_semi_open | 04-18 (15) | 18.9 | x10.1 | +1.34 (r 0.95) | 0.099 0.147 0.175 0.239 0.245 0.323 0.382 0.595 0.592 0.637 0.619 0.812 0.911 0.830 **0.992** | 1.02-1.25 |
| Hihat_open | 04-18 (15) | 22.7 | x16.6 | +1.55 (r 0.97) | 0.058 0.076 0.100 0.183 0.172 0.250 0.318 0.365 0.437 0.487 0.629 0.672 0.884 0.941 **0.965** | 1.04-1.32 |
| Hihat_open_tip | 02-16 (15) | 19.9 | x9.4 | +1.30 (r 0.95) | 0.106 0.152 0.162 0.240 0.298 0.334 0.453 0.544 0.598 0.612 0.718 0.741 0.821 0.812 **1.000** | 1.00-1.14 |
| Hihat_foot | 01-06 (6) | 14.1 | x5.1-16 | +2.35 (r 0.93) | 0.126 0.553 0.585 0.542 0.589 **1.000** | 1.00-1.64 |
| Crash_left_shank | 02-11 (10) | 17.9 | x7.9 | +1.80 (r 0.94) | 0.127 0.220 0.305 0.382 0.523 0.607 0.757 0.875 **1.000** 0.758 | mics x7.9/8.1/6.9 |
| Crash_right_shank | 02-11 (10) | 18.0 | x7.9 | +1.79 (r 0.95) | 0.126 0.275 0.340 0.377 0.501 0.671 0.715 0.954 **1.000** 0.893 | x7.9/6.7/10.5 |
| Ride_tip | 02-15 (14) | 25.9 | x19.7 | +2.07 (r 0.99) | 0.051 0.059 0.089 0.143 0.183 0.183 0.215 0.318 0.414 0.475 0.625 **1.000** 0.958 0.963 | x19.7/18.0/19.3 |
| Ride_shank | 02-10 (9) | 25.5 | x18.9 | +2.78 (r 0.93) | 0.053 0.122 0.309 0.393 0.490 0.424 0.615 0.897 **1.000** | x18.9/17.6/17.2 |
| Ride_shank_bell | 01-10 (10) | 22.2 | x12.8 | +2.32 (r 0.95) | 0.078 0.168 0.144 0.360 0.467 0.571 0.579 0.643 0.934 **1.000** | x12.8/11.4/11.3 |
| Ride_rest | (3) | 1.3 | x1.2 | +0.63 | 0.864 1.000 0.998 | - |

Anchored at 6.0 m/s for the hardest stroke, the hi-hat ladders read:

* closed tip: 0.57 0.72 0.85 1.43 1.63 1.46 1.90 2.38 2.71 2.74 2.42 2.95 3.29 3.23 3.92
  3.02 2.99 3.85 4.98 5.55 **6.00** 5.38 m/s
* closed shank: 0.56 0.78 1.26 1.58 1.72 1.74 2.33 2.58 3.26 3.50 4.22 4.86 4.13 4.50
  **5.97** m/s
* semi-open: 0.59 0.88 1.05 1.43 1.47 1.94 2.29 3.57 3.55 3.82 3.71 4.87 5.47 4.98
  **5.95** m/s
* open: 0.35 0.46 0.60 1.10 1.03 1.50 1.91 2.19 2.62 2.92 3.77 4.03 5.30 5.64 **5.79** m/s
* open tip: 0.64 0.91 0.97 1.44 1.79 2.01 2.72 3.26 3.59 3.67 4.31 4.45 4.93 4.87
  **6.00** m/s

Three caveats on the table. (i) The **foot** is not a stick: its energy law need not be `v^2`
(a harder chick is *darker*, +18.1 dB at 39 Hz against +3.8 at 4 kHz over its 10.4 dB span),
so its "x5-16" is the honest range, not a ladder. (ii) `E ~ v^2` assumes a constant effective
mass; if a player's grip stiffens on hard strokes, part of the energy span is mass and the
true speed span is *smaller* than the table says - which would move the close microphone's
brightening into exact agreement with the radial-stiffness model, and is the single most
likely reason the two microphones differ by 3 dB. (iii) The open hat's span is the least
certain (x12.9 on OH_L to x27.0 on Amb_R) because its softest takes sit nearer the floor.

## B. The two inversions against each other

| quantity | closed tip | closed shank |
|---|---|---|
| ladder from the impulse (0-20 ms, 250 Hz-1 kHz, 5 mics) | **x8.6-12.2, mean x10.5** | **x10.0-11.6, mean x10.7** |
| ladder from the measured tilt, `S = 10^((excess+0.5)/10.4)`, 16 kHz over a 630 Hz-1.26 kHz base | x4.2 (close) / x12.3 (OH_L) / x5.3 (OH_R) | x2.3 / x2.3 / x6.2 |
| ladder from the contact widths | **no information** (Spearman +0.10 / +0.28; +-1 sample = x2.8-13.9) | no information |

The two usable inversions agree to within a factor 2.5 at worst and a factor 1.2 at best, with
the whole of the disagreement living in which microphone measures the 16 kHz growth. **Trust
the impulse ladder**: it is monotone (r 0.91-0.99), it agrees across five microphones to
+-5-20 %, and it rests on the one exactly-known property of the contact (`J = m v`), where the
tilt inversion rests on the contact's *stiffness*, which the data does not pin down. A
side-finding worth recording: the tip's and shank's absolute widths (medians 159 and 181 us)
are consistent with the soft *radial* stiffness for both, which is not what a tip strike
should give - so the "tip = end grain, shank = radial" split that plate-physics and
struck-reuse both used is unsupported, and it swings the brightening the contact can supply
from +1.5 to +9.3 dB.

## C. The law the model must implement, measured

Decay rate `R` (dB/s) of the band envelope over 20-200 ms, fitted per take, regressed on the
strike level; `R(soft)`/`R(hard)` are the fit at the ladder's ends.

| articulation / mic | band | R soft -> hard (dB/s) | T60 soft -> hard | dR/dx (dB/s per dB) | r |
|---|---|---|---|---|---|
| closed tip / Hihat | 250 Hz-1 kHz | 194 -> 136 | 0.31 -> 0.44 s (x1.42) | **-2.67** | -0.45 |
| closed tip / Hihat | 1.5-6.5 kHz | 215 -> 173 | 0.28 -> 0.35 s (x1.25) | -1.97 | -0.27 |
| closed tip / Hihat | 8-16 kHz | 255 -> 178 | 0.23 -> 0.34 s (x1.44) | **-3.61** | -0.42 |
| closed tip / OH_L | 8-16 kHz | 223 -> 166 | 0.27 -> 0.36 s (x1.35) | -2.84 | -0.41 |
| closed shank / Hihat | 250 Hz-1 kHz | 141 -> 92 | 0.43 -> 0.65 s (x1.53) | -2.37 | -0.74 |
| closed shank / Hihat | 1.5-6.5 kHz | 157 -> 93 | 0.38 -> 0.65 s (x1.69) | -3.08 | -0.86 |
| closed shank / Hihat | 8-16 kHz | 173 -> 84 | 0.35 -> 0.71 s (**x2.06**) | **-4.30** | -0.93 |
| closed shank / OH_L | 8-16 kHz | 153 -> 81 | 0.39 -> 0.74 s (x1.88) | -3.46 | -0.88 |
| semi-open / Hihat | 1.5-6.5 kHz | 13 -> 24 | 4.6 -> 2.5 s (x0.55) | **+0.58** | +0.41 |
| semi-open / OH_L | 1.5-6.5 kHz | 6 -> 27 | 10.2 -> 2.2 s (x0.22) | **+1.01** | +0.71 |
| open / Hihat | 1.5-6.5 kHz | 11 -> 12 | 5.6 -> 5.1 s | +0.04 | +0.05 |
| open / Hihat | 8-16 kHz | 26 -> 27 | 2.30 -> 2.26 s | +0.02 | +0.02 |

So: **the sign of `dR/dx` is the state's signature.** Negative wherever the plates touch
(-2.0 to -4.3 dB/s per dB, strongest at 8-16 kHz), positive or zero wherever they do not
(open +0.02 to +0.95; semi-open +0.42 to +1.01 in the 20-200 ms window, which is the
"first 300 ms" where hihat-data located the open hat's level-dependent *extra* damping - the
two measurements are the same thing seen in two windows, not a conflict). The closed hat's
excess also **saturates**: dL/dx rises from 1.00 at 5 ms to a plateau of 1.84 at 130-140 ms
and then falls back to 1.51 by 200 ms, so the term must not keep growing.

## D. What this changes for the design

1. **The hi-hat is a LINEAR plate.** Put together with the README's findings 2 (the closed hat
   is noise, no collisions to resolve in time) and 6 (10 cents of drift, +-1.5 cents stroke to
   stroke, so no tension nonlinearity), answers 3 and 4 close the question the plan's 3.4
   left open: **every level-dependent thing measured on the hi-hat lives at the two contacts**
   - the stick-on-plate Hertz contact (the brightening) and the plate-on-plate contact (the
   damping). Build no cascade, no SAV scheme and no nonlinear coupling tensor on the hi-hat.
   That deletes the most expensive and least testable part of the hi-hat's budget, and removes
   finding 9's drift-regulation worry from the hat entirely (it still stands for the Giant Beat
   crash, whose arrest ceiling is real).
2. **Write the velocity law in m/s and feed it the Hertz contact.** `v(vel) = v_min
   (v_max/v_min)^((vel-1)/126)` with a span of x20-30 (the recorded ladders cover x9.4-19.7, a
   sub-range), and the bank excited by the integrated Hertz pulse rather than a tabulated
   attack. The one calibration constant is the absolute anchor; until it is measured,
   0.3-8 m/s reproduces every measured span and the brightening falls out for free.
3. **Give the closed state a contact loss that falls with the strike's amplitude.** Target
   `dR/dx = -2.4 to -2.7 dB/s per dB at 250 Hz-1 kHz, -2.0 to -3.1 at 1.5-6.5 kHz and -3.6 to
   -4.3 at 8-16 kHz`, i.e. T60 x1.25-1.5 longer at low and mid frequency and x1.4-2.06 at
   8-16 kHz over a 21 dB ladder, saturating by ~150 ms. Apply it to **every** band, not only
   the highs: the low bands are super-linear too (1.31 dB/dB at 250 Hz-1 kHz at 100-200 ms).
   The semi-open and open states take the opposite sign (+0.4 to +1.0), so one signed
   coefficient driven by the contact area covers all three states.
4. **The acceptance test for this is cheap and it is a null test in the Tympanum sense.**
   Render the closed hat over 21 dB of velocity ladder and measure: (i) the broadband
   100-200 ms level law must come out at 1.5-1.6 dB/dB, (ii) the 0-10 ms law at 1.0-1.2 dB/dB,
   (iii) every band's 100-200 ms law >= 1.0 (a cascade would push one below), (iv)
   `d(dL/dx)/dt = +2.1 to +2.9` per second. Those four numbers separate the right mechanism
   from the wrong one without a listener.
5. **Stop using measured contact widths as evidence for anything.** The conditioning number is
   10.5-26.7 and the measurement quantum is one sample; the six width figures quoted across
   the reports (0.79-0.93 ms, 67-102 us, 90-340 us, 181-680 us, 196-268 us, 113.4 us) are
   compatible with almost any speed. If a contact time has to be checked against data, check
   the *attack colour* instead: the first-3-ms tilt is monotone with take on five of six hi-hat
   articulations (Spearman +0.11 to +0.66) where the width is not.
6. **One measurement would close the absolute scale**, and it belongs in
   `docs/beta-checklist.md`: record a stick dropped onto the hi-hat's bow from three known
   heights (`v = sqrt(2gh)`: 50, 200 and 450 mm give 0.99, 1.98 and 2.97 m/s) at a fixed gain,
   then one stroke at each of the player's pp/mf/ff. The 250 Hz-1 kHz 0-20 ms band energy of
   the drops calibrates the ladder in m/s outright and the whole table above becomes absolute.

## E. What I could not settle, and what would settle it

* **The absolute m/s scale** - nothing in DRSKit calibrates it (D6 above).
* **The tip's contact stiffness.** The measured absolute widths (tip median 159 us, shank
  181 us) sit where the *radial* model puts them for both, not where the along-grain model puts
  a tip strike (its chain lobe saturates at 113 us). Either the tip is loaded transversely, or
  the plate is not a pure resistance at the strike point, or the stick's own bending mobility
  dominates (the verifiers' open question 9). It matters because the brightening the contact can
  supply swings from +1.5 dB to +9.3 dB between the two stiffnesses.
* **Which microphone's 16 kHz growth to believe** (close +3.7 dB, OH_L +9.1, OH_R +4.2 at
  16 kHz). I ruled out clipping - the hardest closed-hat takes peak at -8.4 to -14.3 dBFS with
  no sample within 0.01 dB of full scale - and the noise floor is gated. A systematic drift of
  the strike position toward the edge on hard strokes would do it (the rim's softened impedance
  lengthens the contact and darkens the attack, verify-theory's boundary-layer result), and the
  five microphones' onset delays could test it with the same triangulation the verifiers'
  priority 1 already calls for. A grip that stiffens on hard strokes would do it too, by making
  the true speed span smaller than the energy span.
* **Whether the closed tip's residual 1.41 dB/dB after decay normalisation is anything.** It is
  entirely consistent with its two-slope decay (the shank, which is closer to one exponential,
  normalises to 0.95-0.99), but a two-slope normalisation would prove it. ~20 lines on the same
  envelopes.
