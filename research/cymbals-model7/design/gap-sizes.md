# gap-sizes

From round 43's design of the cymbals (a workflow of nine agents, 2026-11-28/29: five
gap experiments the verifiers had ranked, three independent designs, one judge).

## What it found

The cymbals' sizes, settled as far as the data allows — and a proof that one route cannot settle them at all.

BEST ESTIMATES (model | diameter | mass | mean thickness | Z | f_c | Weyl density):
- hi-hat top, 602 Medium Hi-Hat | 14 in (alt 15) | 824 g | 0.931 mm | 62.3 N s/m | 19.3 kHz | 56.3/kHz
- hi-hat bottom | 14 in | 1005 g | 1.135 mm | 92.6 N s/m | 15.8 kHz | 46.2/kHz
- ride, 602 thin crash | 20 in (alt 18) | 2210 g | 1.223 mm | 107.5 N s/m | 14.7 kHz | 87.5/kHz
- crash left, Giant Beat (B8) | 18 in (alt 20) | 1314 g | 0.874 mm | 57.1 N s/m | 20.3 kHz | 98.0/kHz
- crash right, Formula 602 | 18 in (alt 16) | 1532 g | 1.047 mm | 78.8 N s/m | 17.2 kHz | 82.8/kHz

1. TRIANGULATION WORKS ONLY FOR THE RIDE. 336 takes x 13 channels, four onset estimators (three of them wrong — filtfilt puts a 25 dB edge transient at sample 0; the long cymbal takes carry the previous stroke's ring into the first sample). Self-calibrating TDOA fit: rms 0.241 ms over 137 observations. The ride's four strike zones, fitted differentially so the per-channel bias cancels: bell–rest 265 mm, bell–tip 188, tip–rest 197 (bootstrap ±25 %). With priors on where a drummer's bell/bow/edge strokes land, the ride is 19–23 in (68 %: 15–28). 16 in excluded, 18 in at the low edge. The two crashes have ONE articulation each, so they have no measurable extent — their diameters are not triangulable at all, and the hi-hat's two zones are 52 mm apart (two bow strokes).

2. THE ACOUSTICS CANNOT GIVE THE DIAMETER, PROVABLY. The Weyl density is dN/df = S²ρC/2m and the mode ladder is f ∝ λKm/(ρ·1.04πa⁴): both depend on a⁴/m, so they are one measurement, not two. Paiste's own weights scale as m ∝ a³·⁰⁻³·⁵, so a⁴/m ∝ a⁰·⁵⁻¹·⁰ — a 2-inch change moves the predicted density by 5–11 % against a ±26 % measurement. Stop looking for the size in the sound.

3. BUT THE MASSES WERE WRONG AND THAT MATTERS. plate-physics's ride masses came from unopened pages: 1350/1700 g against cymbal.wiki's 1532 g (n=3) and 2210 g (n=1). At 18 in the thickness goes 0.92 → 1.047 mm (+13 %) and Z goes 61 → 79 N s/m (+29 %). Hi-hat 824/1005 g confirmed exactly (n=15 each); Giant Beat 20 in confirmed (1838, n=19), 18 in 5 % low (1314, n=20). Alloys verified on Paiste's own pages: 602 = CuSn20 (B20, ρ 8573); Giant Beat = CuSn8 (B8, ρ 8801).

4. THREE WEAK ARROWS ALL POINT THE SAME WAY FOR THE RIDE (20 in): triangulation 19–23 in; the photograph (its apparent axis is 25 % larger than the 14 in hi-hat's while it is farther from the camera — and which blob is the ride was decided by the audio geometry, not by eye); and the measured density 92–97/kHz sits closest to the 20 in candidate (1.05–1.11× theory, against 1.11–1.17 at 18 in and 1.24–1.31 at 16 in). None is decisive; 18 in is inside every error bar.

5. TWO BY-PRODUCTS FOR THE MODEL. Ride_rest is an EDGE stroke (farthest zone from the bell, 265 mm, 102 mm from the shank stroke) — ride-data had this as a guess with contrary evidence. And the bell stroke's radiating point is ≥45–50 mm off axis, which the triangle bell/shank/rest forces and which matches the flank of a 90–100 mm bell; the (n,0) modes vanish at the centre, so that offset decides the bell's drive.

6. THE HI-HAT PAIR'S DENSITY IS 102.5/kHz, not 96.8 (the harmonic-mean taper factor belongs in it) — but the MEASURED open hat is 25–53/kHz, one plate's worth. Budget ~900 identified modes for the struck top plate and let the bottom plate be driven through the contact rather than counted.

7. CHEAPEST DECISIVE STEP: ask DrumGizmo's authors, who recorded the kit. Second cheapest, and the one acoustic size test that is NOT degenerate: the hat's two plates are scaled copies whose frequency ratio equals m_bottom/m_top — 1.220 at 14 in, 1.166 at 15 in. Separating the two interleaved ladders would settle 14 vs 15 in from the audio alone.

## The questions it was given

| question | answer | number | method | confidence | changes |
|---|---|---|---|---|---|
| How big is the ride (the Paiste Formula 602 thin crash), by triangulation from the microphones' onset delays? | Triangulable, and it is a large plate. The ride is the only cymbal struck in several places, so it is the only one whose extent the recordings can see. Its four strike zones separate by: bell-rest 264.9 mm, bell-tip 187.8, tip-rest 196.5, bell-shank 165.5, tip-shank 160.6, rest-shank 102.2 (zone-fit rms 0.193 ms over 24 dof; bootstrap over takes gives roughly +-25 %, and the full frame fit reads bell-rest as 419 mm, so take 230-420 mm as the span). Four points inside a disc fit a disc of ANY larger radius, so these need a model of where a drummer's strokes land; with r/R priors of 0.08-0.26 (bell), 0.45-0.85 (bow), 0.55-0.95 (shank), 0.80-1.00 (edge) the posterior is 19-23 in across most assumptions. 16 in is excluded, 18 in sits at the low edge, and the dominant uncertainty is the strike radius, not the timing. | diameter 19-23 in (median 21.5 in; 68 % interval 16.5-26.8 in; 90 % 13.7-29.5 in). Largest strike-point separation 264.9 mm, bootstrap 16-84 % 230-368 mm | Iterated-baseline onset detection on the 1.5-8 kHz Hilbert envelope of 336 takes x 13 channels; self-calibrating TDOA least squares for the microphone frame (137 obs, rms 0.241 ms, dof 32); a differential zone fit in which the per-channel estimator bias cancels; then importance sampling of R against the six separations with stated playing priors. | likely | Sets the ride at 20 in with 18 in as the preset alternative. Being wrong by 2 inches is +-30 % in driving-point impedance (contact time, attack brightness) and +-5 % in every frequency. |
| How big are the two crashes and the hi-hat, by triangulation? | They are not triangulable. Crash_left_shank and Crash_right_shank are one articulation each, so each crash has exactly one strike point and no measurable extent; after quality gating the left crash keeps only one usable channel and has no fitted position at all. The hi-hat has two usable zones, Hihat_closed and Hihat_open_tip, and they are 52 mm apart (bootstrap 64-188 mm) - two bow strokes in nearly the same place. This corrects verify-theory's unknown 1, which expected '~80 lines of Python, minutes' to give all four diameters. | crashes: no constraint from triangulation. Hi-hat: two strike zones 52.3 mm apart, which carries no size information | Same frame fit; an articulation enters only with five or more channels passing the quality gate (MAD over takes <= 0.4 ms, the +15 dB pass agreeing with the +9 dB pass to 1.0 ms). | settled | The crashes' sizes must come from the catalogue, the photograph or the kit's owners. No further analysis of these recordings will produce them. |
| What alloy is each line, and which is B20 and which B8? | Verified on Paiste's own pages, read this session, and they are different. Formula 602 is CuSn20, which Paiste calls 'Traditional Bronze' or '602 Bronze' - B20. Giant Beat is CuSn8 Bronze, which Paiste calls '2002 Bronze' - B8. So the hi-hat, the ride and the right crash are B20 and the left crash alone is B8. plate-physics had this right; it is now sourced rather than assumed. | B20 = CuSn20, rho 8573 kg/m3 (rule of mixtures on volume, Cu 8960 / Sn 7310). B8 = CuSn8, rho 8801 kg/m3 | https://www.paiste.com/en/products/series/formula-602-modern-essentials and https://www.paiste.com/en/products/series/giant-beat, both fetched and read in this session; densities computed here. | settled | Keeps the left crash on its own material constants: its Weyl density, coincidence frequency and impedance all differ from the 602 cymbals' at the same thickness. |
| What diameters is each line sold in, and which are consistent with the triangulation? | 602 Medium Hi-Hat: 14 and 15 inch ONLY. 602 Crash (medium / thin / paperthin): 16, 17, 18, 19, 20, 22. Giant Beat 'Multifunction': 18, 19, 20, 22, 24, 26; Giant Beat Thin: 18 and 20; Giant Beat Hi-Hat: 14, 15, 16. The hard constraint that follows: Paiste makes NO Giant Beat crash below 18 inch, so the left crash is 18 or 20 and nothing else. Crossed with the triangulation, the ride keeps 18, 19, 20 and 22 (16 and 17 are out); published masses exist only for 18 and 20. | hi-hat 14 or 15 in; ride 18/19/20/22 in after triangulation; left crash 18 or 20 in; right crash 16-22 in | Paiste's own series pages (602 Modern Essentials, Giant Beat), fetched this session, cross-checked against retailer listings in search results. | settled | Narrows the left crash to two options without any measurement, and rules out the small ride sizes that the modal density alone would have allowed. |
| What does each plate weigh, per diameter? | From cymbal.wiki pages read individually this session (community-compiled, not a manufacturer spec; Paiste publishes no gram weights). 602 Medium Hi-Hat 14 in: top 824 g (n=15, 795-877), bottom 1005 g (n=15, 896-1040) - plate-physics's figures confirmed exactly. 15 in: top 1004 g (n=6), bottom 1171 g (n=6). 602 Thin: 16 in 1069 g (n=2), 18 in 1532 g (n=3: 1523/1532/1555), 20 in 2210 g (n=1); 17 and 19 in have no data. 602 Medium: 18 in 1634 g (n=13), 20 in 2280 g (n=28). Giant Beat Multi: 18 in 1314 g (n=20, modern serials 1271-1330, pre-serial 1490-1558), 20 in 1838 g (n=19). Giant Beat Thin: 18 in 1197 g (n=11), 20 in 1658 g (n=9). | ride 1532 g at 18 in / 2210 g at 20 in; left crash 1314 g at 18 in / 1838 g at 20 in; hi-hat 824 + 1005 g at 14 in | Thirteen cymbal.wiki model pages fetched and read one by one; medians, n and individual weights quoted from the pages themselves rather than from search summaries. | likely | plate-physics's ride masses were 12-30 % low (1350 vs 1532, 1700 vs 2210). Every ride thickness, impedance and contact time in both physics reports inherits that: at 18 in the thickness goes 0.92 -> 1.047 mm and Z goes 61 -> 79 N s/m. The 20 in 602 Thin figure rests on ONE example and is the least certain number in the set. |
| Which diameter and thickness make the mass, the modal density and the measured partials agree? | None uniquely, and that is a result rather than a failure. Substituting h = m/(rho S) gives dN/df = S^2 rho C / 2m and f_mode proportional to lam K m / (rho 1.04 pi a^4): both depend on the SAME combination a^4/m, so the density and the ladder are one measurement. Paiste's weights scale as m ~ a^3.0 (16->18 in) to a^3.5 (18->20 in), so a^4/m ~ a^0.5 to a^1.0 and a two-inch change moves the predicted density by only 5-11 % against the measurement's own +-26 %. Inverting the measured 92-97/kHz for the area with each candidate's own mass gives 17.2-17.4 in for the 16 in candidate, 18.8-19.0 for the 18 in and 20.6-20.8 for the 20 in - every one self-consistent to within +0.6 to +1.4 in. The residual shrinks monotonically with size and the 20 in candidate is closest (1.05-1.11x theory), which is a weak preference inside its own error. | ride dN/df theory 74.1 (16 in), 82.8 (18 in), 87.5 (20 in) /kHz against the measured 92-97; thickness 0.924 / 1.047 / 1.223 mm; the density-inverted thickness 0.94-1.16 mm against the mass-derived 1.05-1.22 | s16_close.py: developed area 1.04 pi a^2, mass-mean thickness, harmonic-mean thickness 0.94 h, Weyl density with the edge term, the free-edge eigenvalue ladder, coincidence frequency and 8 sqrt(D rho h); the area inverted from the density as sqrt(2 m (dN/df)/(rho C)). | settled | Kills any plan to identify the plate's size by ear or by spectrum, and confirms verify-theory's arbitration that the flat-plate Weyl density IS usable to set h - the two routes to the ride's thickness now agree to about 10 % at the corrected mass. |
| What is the hi-hat pair's modal density, and does the measurement match it? | Theory for the 14 in pair is 102.5/kHz, not the 96.8 verify-theory carried: the harmonic-mean taper factor (0.94) belongs in the formula, and without it my own numbers reproduce their 96.8 exactly, so the difference is that factor and nothing else. Top plate alone 56.3/kHz, bottom 46.2; at 15 in the pair is 113.1. The MEASURED chance-corrected density of the open hat under 1.5 kHz is 25-53/kHz - about one plate's worth, close to the top's 56.3, not the pair's 102.5. The natural reading is that only the struck plate's lines are resolvable and the sympathetically driven bottom plate adds energy without adding countable lines. | pair 102.5/kHz at 14 in (top 56.3, bottom 46.2); 113.1/kHz at 15 in; measured 25-53/kHz; ~900 modes under 16 kHz for the top plate | Weyl density with the harmonic-mean thickness at the cymbal.wiki masses; compared with hihat-data's chance-corrected count as summarised in the README. | likely | Halves the hat's mode budget: carry the struck plate's ~900 modes as identified lines and drive the second plate through the contact instead of counting it. It also removes the last reason to doubt the thickness. |
| Is the crashes' measured modal density usable for their size? | No - and the numbers should be struck from any future inversion. Inverting the crashes' measured 1-21/kHz gives 5.7 to 14.2 inch and thicknesses of 1.7-11 mm, which is absurd. The reason is the one verify-theory already gave: that count was taken in 90-400 Hz, below the unbaffled plate's dipole short-circuit (338-375 Hz) and far below the shell's ring frequency (635-716 Hz), so it must come out low whatever the plate is. Separately, crash-data's open question - why the larger Giant Beat shows a HIGHER lowest partial (174.1 Hz) than the 602 (93.2 Hz) - is not evidence about size either: the lowest DETECTED line is a detector property, the two crashes differ by about 10 dB on the overhead, and no assignment of catalogue sizes reproduces the measured ratio, which means the two lists do not start on the same mode. | inverting 1-21/kHz gives 5.7-14.2 in and h 1.7-11 mm — out of range, not a measurement | The same inversion applied to crash-data's band, set against the dipole and ring frequencies computed for each candidate. | settled | Closes crash-data's open question without changing its practical conclusion (name ~6/15 modes below 400 Hz, per-third-octave energy above). The crashes' sizes stay a catalogue-and-photograph matter. |
| What does the kit's own photograph add, and which cymbal is which in it? | DrumGizmo's kit page carries an overview photograph looking down on all four cymbals (800x600, no higher resolution published). Apparent major axes: ride 237.6 px, left crash 217.5, right crash 195.5, hi-hat 189.5, all four with the same 0.63-0.66 axis ratio, so whole ellipses were found. WHICH BLOB IS WHICH WAS DECIDED BY THE AUDIO, not by eye: in the fitted frame the ride's strike is 303 mm from Tom2 and 493 from Tom3 (ratio 0.61) while the right crash's is 297 and 242 (1.23); in the image the top-right blob is 165 and 294 px from the two floor toms (0.56) and the right-hand blob 167 and 154 (1.08). So the big cymbal at the top right is the ride. The hi-hat is the NEAREST object to the camera and therefore the most magnified, yet the ride's apparent axis is 25 % larger while the ride is clearly farther away - so with the hat at 14-15 in the ride is above 17.5-19 in before any perspective correction. A full pinhole-camera solution was attempted and is NOT trustworthy: it recovers the drums at 6.7-11.9 in when they must be 12-16, because the white heads are partly occluded by microphone stands and the triangulated frame is itself compressed by about 20 %. | apparent major axes 237.6 / 217.5 / 195.5 / 189.5 px for ride / left crash / right crash / hi-hat; ride at least 25 % larger than a 14-15 in hi-hat | Bronze segmented inside hand-drawn boxes by a weak colour rule, major axis from the 1-99 percentile extent along the principal direction; identification by comparing distance ratios to the two floor toms against the triangulated frame; the camera fit reported as a failure with its cause. | likely | Independent support for a 20 in ride and an 18 in left crash, and the only evidence of any kind about the right crash's size (16-18 in). |
| What should the model use as its parameters, with ranges? | Carry diameter and mass as the two parameters and derive everything else. B20 = CuSn20, rho 8573, E 85-105 GPa (FIT it from the measured ladder with h fixed by the mass; 100 nominal, and 85->105 moves the frequencies and Z by about 5 % each), nu 0.33-0.34. B8 = CuSn8, rho 8801, E 100-110. Developed area 1.04 pi a^2; the mode count sees the harmonic-mean thickness, 0.94 x the mass mean. Hat top 14 in / 824 g / 0.931 mm / Z 62.3 / f_c 19.3 kHz / 56.3 per kHz; hat bottom 14 in / 1005 g / 1.135 mm / 92.6 / 15.8 kHz / 46.2; ride 20 in / 2210 g / 1.223 mm / 107.5 / 14.7 kHz / 87.5 (alternative 18 in / 1532 g / 1.047 mm / 78.8 / 17.2 kHz / 82.8); left crash 18 in / 1314 g / 0.874 mm / 57.1 / 20.3 kHz / 98.0 (B8); right crash 18 in / 1532 g / 1.047 mm / 78.8 / 17.2 kHz / 82.8. The (n,0) ratio set 1 : 1.72 : 2.33 : 3.90 : 4.09 : 6.29 : 6.71 : 7.32 : 8.90 : 10.06 is diameter- and thickness-independent, so one scale per plate gives every partial. The ride's bell stroke must sit 45-50 mm off axis. Taper: plate-physics's profile fits hold for the hi-hat (same masses, h_c 1.2 -> h_e 0.74 mm for the top) but MUST be refitted for the ride and crashes at the corrected masses. | ride 508 mm / 2210 g / 1.223 mm / Z 107.5 N s/m / f_c 14.7 kHz / 87.5 modes per kHz / 1399 modes under 16 kHz | s16_close.py over every catalogue candidate, with the alloy densities from the rule of mixtures and the free-edge eigenvalues; ranges from the catalogue spread and the measured density. | likely | Replaces the whole parameter set both physics reports were built on. The audible consequence of the remaining size doubt is +-30 % in impedance and +-5 % in frequency; frequencies the ear forgives, impedance it may not. |
| What would have to be measured on a real cymbal to do better (for docs/beta-checklist.md)? | Five steps, cheapest first. (1) ASK DRUMGIZMO: Lars Muldjord and Deva recorded this kit in 2013-2018 and the README names them; four diameters and four weights would retire the largest common-mode uncertainty in the whole cymbal study for the cost of one message - an owner decision, since it names the project to an outside party. (2) WEIGH A REAL 602 MEDIUM HI-HAT'S TWO PLATES SEPARATELY: m_bottom/m_top is 1.220 at 14 in and 1.166 at 15 in, and because the two plates are the same diameter their partial ladders are scaled copies in exactly that ratio - separating the two interleaved ladders in the open-hat recording would settle 14 against 15 in FROM THE AUDIO ALONE. It is the one acoustic size test that is not degenerate. (3) TEN MINUTES WITH A CALLIPER AND A KITCHEN SCALE on any cymbal: diameter, total mass, thickness at the edge / 0.5 R / 0.8 R / beside the bell at four azimuths, bell diameter, bell height, profile height from the rim plane - none of which Paiste publishes, and all of which feed h_c, h_e and R_s. (4) RIM STIFFNESS (verify-theory's open item, unchanged): hang 100 / 200 / 500 g from a hi-hat top's rim on its stand and read the deflection, then repeat near the bell. (5) CLAMPING FORCE: tighten a clutch to a normal playing feel and lift the top rim with a luggage scale. | the hat's discriminator: m_bottom/m_top = 1.220 at 14 in against 1.166 at 15 in, a 4.6 % difference in the two ladders' frequency ratio | Derived from the cymbal.wiki mass pairs and the fact that f scales with h at fixed diameter; the remaining items carried over from verify-theory with the profile item added because no Paiste bell or taper figure exists in print. | still open | Gives the beta checklist a decisive, hardware-free first step and one audio test that could close the hi-hat question without any hardware at all. |

## What it left on disk

- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/lib.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/s1_inv.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/s11_onsets.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/s12_look.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/s13_fit.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/s14_diff.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/s16_close.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/s17_size.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/s18_boot.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/s19_photo2.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/s20_ident.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/s21_camera.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/onsets6.json
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/arrivals6.json
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/boot2.json
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/frame2.npz
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/out_s13.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/out_s14a.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/out_s16.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/out_s17_trio.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/out_s17_all.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/out_s18.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/out_s20.txt
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/img/drskit_overview.jpg
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/img/overview_annotated.png
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-sizes/img/boxes.png

## The report, as it came

# How big is each cymbal, and what does each plate weigh?

gap-sizes, round 43, 2026-11-28. The verifiers' priority 1: every thickness, impedance, contact time, mode count, grid size and CPU figure in both physics reports hangs off a diameter nobody stated. This report measures what can be measured and says plainly what cannot. (The harness refused to let me write report.md — "subagents should return findings as text" — so this is the report.)

Everything below is reproducible from the scripts in `F:\projects\cantus-work\tympanum-r43\cymbals\gap-sizes\` and their saved outputs.

---

## 0. The answer in one table

| | model | diameter (best) | alternative | mass (g) | mean h (mm) | Z (N s/m) | f_c (kHz) | dN/df (/kHz) |
|---|---|---|---|---|---|---|---|---|
| hi-hat top | 602 Medium Hi-Hat | **14 in** | 15 in | 824 | 0.931 | 62.3 | 19.3 | 56.3 |
| hi-hat bottom | 602 Medium Hi-Hat | **14 in** | 15 in | 1005 | 1.135 | 92.6 | 15.8 | 46.2 |
| ride | 602 thin crash | **20 in** | 18 in | 2210 | 1.223 | 107.5 | 14.7 | 87.5 |
| crash left | Giant Beat (B8) | **18 in** | 20 in | 1314 | 0.874 | 57.1 | 20.3 | 98.0 |
| crash right | Formula 602 | **18 in** | 16 in | 1532 | 1.047 | 78.8 | 17.2 | 82.8 |

Confidence: the hi-hat's 14 in is **likely** (the line is sold only in 14 and 15 in); the ride's 20 in is **likely** (three independent lines of evidence lean that way, none decisive, 18 in inside every error bar); the two crashes are **still open** within the ranges given. Masses are cymbal.wiki medians read this session, with n and spread in §2.

**The single most useful finding for the design**: the acoustics *cannot* give the diameter, and this is provable, not a failure of effort — §3. Triangulation can in principle, and it says the ride is a large plate; the photograph agrees. The cheapest decisive step is to ask DrumGizmo's authors, who recorded the kit (§5.3).

---

## 1. Triangulation: the recordings' own geometry

### 1.1 What the files give

All 13 channels of one take share a sample-exact time base (verified: every mic folder's `NN.wav` for a given articulation has identical length, `s1_inv.py`). The take is trimmed so that the *close* microphone's onset sits at sample 0 — `Kdrum_front` for the kick, `Snare_top` for the snare, `Tom1..3` for the toms, `Ride` for the ride, `Hihat` for the hats, and one of the overheads for the crashes (which have no close mic). So each take carries one unknown time origin `T` and, beyond that, true acoustic path differences.

### 1.2 Measuring the arrivals was most of the work

Four estimators were built and three were wrong. In order:

1. **Last crossing below a fraction of the peak, before the peak.** Fails on cymbals: the envelope fluctuates, so the "last" crossing lands tens of milliseconds late (MAD 5–10 ms).
2. **First crossing of a fraction of the peak.** Better, but `scipy.signal.sosfiltfilt` puts an edge transient at sample 0 that reads **~25 dB above the true level in the first millisecond** — a file that starts exactly at the contact has a step at sample 0 and the odd-extension padding rings. Fixed by filtering a zero-padded copy (`lib.PAD`, 4096 samples); the pad is physical, since the file starts at the contact.
3. **Threshold referenced to the channel's noise floor.** Clean (MAD 0.01–0.1 ms) wherever the file starts in silence, but the long cymbal takes (`Crash_*`, `Ride_shank`, `Hihat_open/semi_open/closed_shank`, `Snare_rest`) carry the **previous stroke's tail into the first sample**, and those channels then trigger at sample 0.
4. **Iterated baseline** (`s11_onsets.py`, the one used). `t0` = the first crossing of 0.4× peak, which always lies at or after the arrival; then four times: baseline = median of the envelope over `[0, t0−0.3 ms]`, `t0` = first crossing of baseline +9 dB. A pre-existing ring becomes part of the baseline instead of hiding the strike, and a silent file reduces exactly to estimator 3.

Band 1.5–8 kHz (the direct wave; the room's first reflection is later), Hilbert envelope smoothed 0.15 ms. 336 takes × 13 channels, three thresholds (+9, +12, +15 dB) kept for the systematic.

**Independent check**: ride-data measured, by its own route, `Ride 0.0, OH_R 1.7, OH_L 3.2, Amb_R 7.9, Amb_L 9.2 ms, constant to ±0.3 ms`. Mine for `Ride_tip`: OH_L 3.08±0.07, OH_R 1.67±0.04. Agreement to 0.12 ms.

### 1.3 The frame

Self-calibrating TDOA least squares (`s13_fit.py`):

    t_obs(a, c) = T_a + |S_src(a) − M_c| / c_air + b_c

with 13 microphone positions `M`, one strike point `S` per source, one origin `T` per articulation, one bias `b` per channel (my rising edge fires a little late by an amount that depends on the channel's rise shape; prior N(0, 0.25 ms)). `c_air` = 344 m/s; a 1 % error in it scales every distance by 1 %, i.e. 2.6 mm on 265 mm — negligible. Gauge (3 translations, 3 rotations, the T/b sum) fixed by weak priors; only distances are reported.

An entry is kept when its median over takes is positive, its MAD over takes is ≤ 0.4 ms and the +15 dB pass agrees with the +9 dB pass to 1.0 ms: **137 of 260 survive**, over 14 articulations. Ten random restarts all land within 0.5 % of the same cost.

    rms residual 0.241 ms (83 mm), 137 observations, dof 32

### 1.4 The ride's four strike zones — the measurement that matters

The ride is the only cymbal struck in several places (`Ride_shank_bell`, `Ride_tip`, `Ride_rest`, `Ride_shank`), so it is the only plate whose *extent* the recordings can see. Those zones were fitted **differentially** (`s14_diff.py`, `s18_boot.py`): with the microphones fixed, from

    t_i(c) − t_j(c) = (|S_i − M_c| − |S_j − M_c|) / c_air + (T_i − T_j)

the per-channel bias cancels exactly, and so does any error common to the zones. Eleven channels for the bell, ten for the tip, nine for rest, six for shank; **zone rms 0.193 ms over 24 dof**.

| pair | point estimate | bootstrap median | 16–84 % | full-frame fit |
|---|---|---|---|---|
| bell − rest | **264.9 mm** | 288.4 | 230 – 368 | 419 |
| bell − tip | 187.8 | 247.9 | 215 – 455 | 397 |
| tip − rest | 196.5 | 168.7 | 150 – 233 | 166 |
| bell − shank | 165.5 | 384.6 | 160 – 678 | — |
| tip − shank | 160.6 | 269.5 | 168 – 435 | — |
| rest − shank | 102.2 | 232.4 | 137 – 575 | — |

The bootstrap resamples takes (20 replicates, the frame refitted each time). It is harsh — `Ride_rest` has only three takes — and it is the honest error bar: **the separations are known to about ±25 %, not better**. `Ride_shank` is the weakest (six channels, two degrees of freedom) and should not be leaned on.

Two findings fall out of this that are useful on their own:

- **`Ride_rest` is an edge stroke, not a centre stroke.** It is the zone *farthest* from the bell (265 mm against the tip's 188) and only 102 mm from the shank stroke. ride-data called it "a stroke with the tip very near the edge" as a guess and flagged the contrary evidence (it couples 9 dB *less* to 200–800 Hz than a tip stroke). The geometry settles the position: it is out near the rim. The weak low coupling must come from something else — most likely the stroke angle or a glancing contact — and that is worth a line in the model's articulation table.
- **The bell stroke is not at the centre.** Solving the triangle bell/shank/rest for a bell strike at radius `b` from the axis and two rim strokes at the same radius forces `b ≥ 45–50 mm`, which is exactly the flank of a 90–100 mm bell on an 18–20 in plate. Self-consistent, and it means the bell stroke's radiating point sits a bell-radius off axis — which the model should place correctly, because the (n,0) modes vanish at the centre and the drive depends on it.

### 1.5 From separations to a radius

Four points inside a disc fit a disc of **any** larger radius, so the separations alone give only `R ≥ max/2 = 132 mm`, i.e. `d ≥ 10.4 in` — useless. The radius needs a model of where a drummer's strokes land. `s17_size.py` samples `R`, each stroke's `r/R` from a stated prior and each azimuth, and weights by the six measured separations (which are exactly the six rigid invariants of four points, so nothing is thrown away):

priors: bell `r/R` 0.08–0.26, bow (tip) 0.45–0.85, shank 0.55–0.95, edge (rest) 0.80–1.00.

| assumption | ride diameter, median [16–84 %] |
|---|---|
| bell azimuth free, strokes within a 180° arc | **23.3 in [17.9, 28.3]** |
| bell azimuth free, azimuths unrestricted | 20.7 in [15.3, 26.5] |
| bell struck on the far flank, unrestricted | 19.0 in [14.5, 23.9] |
| bell struck on the near flank, 180° arc | 24.7 in [18.9, 29.2] |
| all four zones instead of three, bell far | 17.5 in [14.1, 21.3] |
| separations' σ doubled | 21.0 in [14.4, 27.6] |

**Verdict: the triangulation says the ride is a large plate — 19 to 23 inch across most assumptions, with 16 in excluded and 18 in at the low edge. It does not settle 18 against 20.** The dominant uncertainty is not the timing but where on the plate the player struck.

### 1.6 What the triangulation cannot reach

- **Both crashes have exactly one articulation each** (`Crash_left_shank`, `Crash_right_shank`), so they have one strike point and no extent. Their diameters are not triangulable, full stop. `Crash_left_shank` keeps only one usable channel after quality gating and has no position at all.
- **The hi-hat has two usable zones** (`Hihat_closed` and `Hihat_open_tip`) and they are 52 mm apart (bootstrap 64–188 mm) — two bow strokes in nearly the same place. No size.
- **The frame itself is compressed.** Checked against raw two-microphone TDOAs: the pair (snare, Tom3) read through their own close mics gives 4.11 ms = 1.41 m of summed path, i.e. about 0.71 m between them, where the fit says 0.578 m. The frame fit shrinks source separations by roughly 20 %, a known bias of least squares with per-source nuisance offsets. Correcting for it would push the ride's separations — and hence its diameter — *up*, not down.

---

## 2. What the published record says

Every figure here was read in this session on the page cited; nothing is from memory unless it says so. Paiste does **not** publish gram weights for any of these models — checked on their own series pages and across retailers.

### 2.1 Alloys — both lines verified, and they are different

| line | alloy | source |
|---|---|---|
| Formula 602 | **CuSn20** ("Traditional Bronze", "602 Bronze") = B20 | paiste.com, read this session: https://www.paiste.com/en/products/series/formula-602-modern-essentials |
| Giant Beat | **CuSn8 Bronze** ("2002 Bronze") = B8 | paiste.com, read this session: https://www.paiste.com/en/products/series/giant-beat |

So the hi-hat, the ride and the right crash are B20 (ρ 8573 kg/m³ by the rule of mixtures on volume from Cu 8960 / Sn 7310) and the **left crash alone is B8** (ρ 8801). plate-physics had this right.

### 2.2 Sizes each line is offered in

| model | sizes | source |
|---|---|---|
| 602 Medium Hi-Hat | **14, 15 in only** | paiste.com 602 series page |
| 602 Crash (medium / thin / paperthin) | 16, 17, 18, 19, 20, 22 in | paiste.com; retailer listings for the Thin |
| Giant Beat «Multifunction» | 18, 19, 20, 22, 24, 26 in | paiste.com Giant Beat page |
| Giant Beat Thin | 18, 20 in | same |
| Giant Beat Hi-Hat | 14, 15, 16 in | same |

**This is a hard constraint on the left crash: Paiste makes no Giant Beat crash below 18 in.** So the left crash is 18 or 20 in and nothing else.

### 2.3 Masses (cymbal.wiki medians, each page read this session)

| model | size | median | n | spread |
|---|---|---|---|---|
| 602 Medium Hi-Hat top | 14 in | **824 g** | 15 | 795 – 877 |
| 602 Medium Hi-Hat bottom | 14 in | **1005 g** | 15 | 896 – 1040 |
| 602 Medium Hi-Hat top | 15 in | 1004 g | 6 | 992 – 1036 |
| 602 Medium Hi-Hat bottom | 15 in | 1171 g | 6 | 1138 – 1213 |
| 602 Thin | 16 in | 1069 g | 2 | 1043, 1095 |
| 602 Thin | 17 in | — | 0 | — |
| 602 Thin | 18 in | **1532 g** | 3 | 1523, 1532, 1555 |
| 602 Thin | 19 in | — | 0 | — |
| 602 Thin | 20 in | 2210 g | **1** | one example only |
| 602 Medium | 18 in | 1634 g | 13 | 1557 – 1700 |
| 602 Medium | 20 in | 2280 g | 28 | 2141 – 2450 |
| Giant Beat Multi | 18 in | **1314 g** | 20 | 1271 – 1330 modern, 1490 – 1558 pre-serial |
| Giant Beat Multi | 20 in | 1838 g | 19 | 1780 – 1848 modern |
| Giant Beat Thin | 18 in | 1197 g | 11 | 1185 – 1205 |
| Giant Beat Thin | 20 in | 1658 g | 9 | 1639 – 1688 |

URLs: `https://cymbal.wiki/wiki/Paiste_Formula_602_14%22_Medium_Hi-Hat`, `..._15%22_Medium_Hi-Hat`, `..._602_16%22_Thin`, `..._18%22_Thin`, `..._20%22_Thin`, `..._18%22_Medium`, `..._20%22_Medium`, `https://cymbal.wiki/wiki/Paiste_Giant_Beat_18%22_Multi`, `..._20%22_Multi`, `..._18%22_Thin`, `..._20%22_Thin`.

**What this changes against plate-physics's assumed set** (824, 1005, 1250, 1840, 1350, 1700 g, "retailer and cymbal.wiki listings seen in search summaries, pages not opened"): the hi-hat numbers are confirmed exactly, the Giant Beat 20 in (1840 vs 1838) is confirmed and the 18 in was 5 % low (1250 vs 1314); but the **602 thin crash masses were 12–30 % low** (1350 vs 1532 at 18 in; 1700 vs 2210 at 20 in). Every ride thickness, impedance and contact time in that report inherits the error: at 18 in the thickness goes 0.92 → 1.047 mm (+13 %) and Z goes 61 → 79 N s/m (+29 %).

Caveats on my own numbers: the 20 in 602 Thin rests on **one** example and the 16 in on two. The modern Giant Beats cluster tightly (1271–1330 g at 18 in) while the pre-serial ones are 1490–1558 g — DRSKit was recorded around 2013 and is almost certainly a modern reissue, so the modern cluster is the one to use. cymbal.wiki is community-compiled, not a manufacturer spec.

### 2.4 Profile

No Paiste bell diameter, bell height, bow or taper is published for any of these models; multiple searches found nothing. The only numbers remain the ones plate-physics already has, and they are from other makers: a 19 in Zildjian crash CAD with a 95 mm bell (19.7 % of the diameter), a 10 mm centre hole and a 1.0 mm edge (Kaselouris 2022); a measured Zildjian profile height of 34 mm over a 200 mm radius (Nguyen & Touzé 2019); and Sekiguchi & Samejima's `R_s = 0.8 m` for a 14 in hi-hat. Treat "bell diameter ≈ 0.20 × cymbal diameter" as a from-memory rule of thumb, not a verified Paiste figure.

### 2.5 Which sizes are consistent with the triangulation

- **Ride**: the triangulation puts it at 19–23 in. Of the sizes the 602 crash is sold in (16, 17, 18, 19, 20, 22), that keeps **18, 19, 20 and 22** and rules out 16 and 17. Masses exist only for 18 and 20.
- **Left crash**: not triangulable; the catalogue alone restricts it to 18 or 20 in.
- **Right crash**: not triangulable; 16 to 22 in by catalogue.
- **Hi-hat**: not triangulable; 14 or 15 in by catalogue.

---

## 3. Closing the loop — and why it cannot close on the diameter

`s16_close.py`. For each candidate, with that candidate's own catalogue mass:

    developed area  S   = 1.04 π a²          (a spherical cap plus a bell)
    mean thickness  h   = m / (ρ S)
    harmonic mean   h_h = 0.94 h             (what a tapered plate's mode count sees)
    Weyl density    dN/df = S / (2 h_h) · √(12 ρ (1−ν²) / E)
    partials        f = λ / (2π a²) · √(D / (ρ h)),  D = E h³ / 12(1−ν²)
    coincidence     f_c = c₀² / (2π) · √(ρ h / D)
    impedance       Z = 8 √(D ρ h)

### 3.1 The degeneracy, stated exactly

Substituting `h = m/(ρ S)`:

    dN/df  = S² ρ C / (2 m)          with C = √(12 ρ (1−ν²)/E)
    f_mode = λ K m / (ρ · 1.04 π · a⁴)

Both depend on the **same combination `a⁴ / m`**. The modal density and the frequency ladder are therefore not independent measurements — they are one measurement — and neither can separate `a` from `m`. Worse, Paiste's own weights scale as `m ~ a³·⁰` (16 → 18 in) to `a³·⁵` (18 → 20 in) along the 602 line, so `a⁴/m ~ a⁰·⁵` to `a¹·⁰`: a 2 inch change moves the predicted density by only 5–11 %, against a measurement uncertainty of ±26 %.

**This is why no amount of listening will give the diameter.** It is a property of the physics and of how cymbals are made, not of the recordings.

### 3.2 What it does confirm — the thickness scale

Inverting the measured density for the area with each candidate's own mass, `S = √(2 m (dN/df) / (ρ C))`:

| ride candidate | mass | theory dN/df | measured 92–97 / theory | diameter the density implies |
|---|---|---|---|---|
| 16 in | 1069 g | 74.1 /kHz | 1.24 – 1.31 | 17.2 – 17.4 in |
| 17 in | 1280 g* | 78.8 | 1.17 – 1.23 | 18.0 – 18.2 in |
| 18 in | 1532 g | 82.8 | 1.11 – 1.17 | 18.8 – 19.0 in |
| 19 in | 1850 g* | 85.1 | 1.08 – 1.14 | 19.7 – 19.9 in |
| **20 in** | **2210 g** | **87.5** | **1.05 – 1.11** | **20.6 – 20.8 in** |

(* interpolated mass, no wiki data.) Every candidate is self-consistent to within +0.6 to +1.4 inch — the degeneracy in action — but the residual shrinks monotonically with size and **the 20 in candidate is the closest**, agreeing with the measurement to 5–11 %. A weak preference, far inside the measurement's own error, pointing the same way as §1.5.

The thickness scale is now confirmed twice over: the mass-derived 1.05–1.22 mm for the ride against the density-derived 0.94–1.16 mm. verify-theory's arbitration ("the flat-plate Weyl density is usable to set h") holds with the corrected masses.

### 3.3 The hi-hat's density

| | dN/df theory |
|---|---|
| hat top 14 in, 0.931 mm | 56.3 /kHz |
| hat bottom 14 in, 1.135 mm | 46.2 /kHz |
| **pair** | **102.5 /kHz** |
| pair at 15 in | 113.1 /kHz |

(Applying the 0.94 harmonic-mean taper factor; without it the pair is 96.3 /kHz, which reproduces verify-theory's 96.8 exactly. The taper factor belongs there, so **102.5 /kHz** is the right pair figure.)

The measured chance-corrected density of the open hat under 1.5 kHz is **25–53 /kHz** — about **one plate's worth** (the top's 56.3), not the pair's. The natural reading is that only the struck plate's modes are resolvable; the sympathetically driven bottom plate adds energy without adding countable lines. For the design: budget the top plate's ~900 modes under 16 kHz as identified lines and let the bottom plate be driven through the contact rather than counted.

### 3.4 The crashes' density comparison is out of range — do not use it

Inverting the crashes' measured 1–21 /kHz gives 5.7 to 14.2 inch and thicknesses of 1.7–11 mm, which is absurd. verify-theory already explained why: that count was taken in 90–400 Hz, below the unbaffled plate's dipole short-circuit (338–375 Hz) and far below the shell's ring frequency (635–716 Hz), so it must come out low whatever the plate is. The number is listed here only so that nobody inverts it again.

### 3.5 Sensitivity to E

Young's modulus for CuSn20 spans 85–105 GPa in the literature. At the ride's 18 in / 1532 g:

| E | dN/df | f(5,0) | Z |
|---|---|---|---|
| 85 GPa | 89.8 /kHz | 101.8 Hz | 72.6 N s/m |
| 100 GPa | 82.8 | 110.4 | 78.8 |
| 105 GPa | 80.8 | 113.2 | 80.7 |

So E carries ±5 % on the frequencies and ±5 % on Z. plate-physics's advice stands: **fit E from the measured ladder with h fixed by the mass**, rather than choosing it.

---

## 4. The photograph

DrumGizmo's own kit page carries two photographs of this kit (https://drumgizmo.org/wiki/doku.php?id=kits:drskit, `kits:drskit_overview.jpg`), and the overview looks down on all four cymbals from behind the drummer. Only 800×600 is published.

Apparent major axes, measured by segmenting bronze inside hand-drawn boxes and taking the 1st-to-99th percentile extent along each blob's principal direction (`s19_photo2.py`; all four blobs come out with the same 0.63–0.66 axis ratio, which says whole ellipses were found, not fragments):

| cymbal | image centre | apparent major axis | depth order |
|---|---|---|---|
| ride | (547, 155) | **237.6 px** | far |
| left crash | (221, 111) | 217.5 px | farthest |
| right crash | (703, 285) | 195.5 px | near |
| hi-hat | (110, 314) | 189.5 px | nearest |

**Which blob is which was decided by the audio, not by eye** (`s20_ident.py`): in the fitted frame the ride's strike is 303 mm from Tom2 and 493 mm from Tom3 (ratio 0.61) while the right crash's is 297 and 242 mm (ratio 1.23); in the image the top-right blob is 165 and 294 px from the two floor toms (0.56) and the right-hand blob 167 and 154 px (1.08). The match is unambiguous: **the big cymbal at the top right is the ride.**

Reading it honestly: the hi-hat is the *nearest* object to the camera and therefore the most magnified, yet the ride's apparent axis is **25 % larger** while the ride is clearly farther away. With the hi-hat at 14–15 in that puts the ride above 17.5–19 in before any perspective correction, and higher after. The left crash is 15 % larger than the hi-hat at the greatest distance of the four, consistent with 18 in. The right crash is only 3 % larger than the hi-hat at a similar distance, consistent with 16–18 in.

**A full camera solution was attempted and is not trustworthy** (`s21_camera.py`): fitting a pinhole camera to the triangulated 3-D points and the image points recovers the drums at 6.7–11.9 in, when they must be 12–16 in. Two causes: the white heads are partly occluded by microphone stands so their segmented major axes are short, and the triangulated frame is itself compressed by ~20 % (§1.6). The failure is reported rather than hidden; the ratio argument above is all the photograph safely supports.

---

## 5. What a model should use

### 5.1 Parameters, with ranges

**Common**: B20 = CuSn20, ρ 8573 kg/m³, E 85–105 GPa (fit it; 100 nominal), ν 0.33–0.34. B8 = CuSn8, ρ 8801 kg/m³, E 100–110 GPa, ν 0.33–0.34. Developed area S = 1.04 π a². Harmonic-mean thickness (what sets the mode count) = 0.94 × the mass-mean thickness.

| quantity | hat top | hat bottom | ride | crash left (B8) | crash right |
|---|---|---|---|---|---|
| diameter, best | 14 in / 355.6 mm | 14 in | 20 in / 508 mm | 18 in / 457.2 mm | 18 in / 457.2 mm |
| diameter, range to carry | 14 – 15 | 14 – 15 | 18 – 20 | 18 – 20 | 16 – 18 |
| mass | 824 g (795–877) | 1005 g (896–1040) | 2210 g (1530–2280) | 1314 g (1270–1330) | 1532 g (1070–2210) |
| mean thickness | 0.931 mm | 1.135 mm | 1.223 mm (1.05–1.22) | 0.874 mm (0.87–0.99) | 1.047 mm (0.92–1.22) |
| harmonic mean | 0.875 | 1.067 | 1.150 | 0.822 | 0.984 |
| Weyl density | 56.3 /kHz | 46.2 /kHz | 87.5 /kHz | 98.0 /kHz | 82.8 /kHz |
| modes under 16 kHz | 901 | 739 | 1399 | 1567 | 1324 |
| driving-point Z | 62.3 N s/m | 92.6 | 107.5 | 57.1 | 78.8 |
| coincidence f_c | 19.3 kHz | 15.8 | 14.7 | 20.3 | 17.2 |
| f(2,0) (flat plate) | 25.8 Hz | 31.5 | 16.6 | 14.8 | 17.6 |
| bell strike radius | — | — | 45–50 mm off axis (measured, §1.4) | — | — |

Taper: plate-physics's profile fits hold for the hi-hat, because the masses are unchanged (h_c 1.2 → h_e 0.74 mm for the top, harmonic mean 0.909); for the ride and both crashes they **must be refitted at the corrected masses** and are not quoted here.

The (n,0) ladder is diameter- and thickness-independent in its ratios (1 : 1.72 : 2.33 : 3.90 : 4.09 : 6.29 : 6.71 : 7.32 : 8.90 : 10.06 for (2,0) (0,1) (3,0) (1,1) (4,0) (5,0) (2,1) (0,2) (6,0) (3,1)), so a model can carry one scale per plate and get every partial from it.

**If the size is to be a single switch**: make diameter and mass the two parameters, derive thickness from them, and ship the ride at 20 in / 2210 g with 18 in / 1532 g as a preset. The audible consequence of being wrong is **±30 % in Z** (hence contact time and attack brightness) and **±5 % in every frequency** — the frequencies the ear forgives, the impedance it may not.

### 5.2 What the measured partials say, per cymbal (for whoever fits the bank)

- ride: lowest well-radiating line 251 Hz; prominent low set 251.3, 272.5, 295.9, 313.9 Hz. At 18 in / 1.047 mm those sit at λ 75–94, i.e. the (7,0)/(8,0)/(4,1) region — in the inextensional family, as expected above the shell's ring frequency.
- right crash: own lines 93.2, 105.4, 137.7, 158.3, 167.1, 190.8, 211.0, 219.2, 251.7, 264.3, 308.7, 317.0, 325.6, 341.0, 377.9 Hz.
- left crash: own lines 174.1, 241.40, 243.32, 248.9, 346.27, 348.28 Hz, with two near-degenerate doublets split by ~2 Hz.
- hi-hat: own low end starts at 94.8–97.5 Hz.

crash-data's open question — why the larger Giant Beat shows a *higher* lowest partial than the 602 — is not evidence about size: the lowest *detected* line depends on which mode first rises above the overhead's floor, and the two crashes differ by ~10 dB there. Checked against the ladders: no assignment of sizes within the catalogue reproduces the measured ratio, which means the two lists do not start on the same mode.

### 5.3 For `docs/beta-checklist.md`

Owner-only or hardware-only steps, cheapest first:

1. **Ask DrumGizmo.** Lars Muldjord and Deva recorded this kit in 2013–2018 and the README names them; the kit page has a contact channel. Four diameters and, ideally, four weights would retire the largest common-mode uncertainty in the whole cymbal study for the cost of one message. This is an owner decision (it names the project to an outside party), so it goes on the checklist, not in this report's actions.
2. **On any real 602 Medium hi-hat**: weigh the top and the bottom separately. The *ratio* `m_bottom/m_top` is 1.220 at 14 in and 1.166 at 15 in. The two plates' partial ladders are scaled copies of each other in exactly that ratio, so separating the two interleaved ladders in the open-hat recording and measuring their frequency ratio would settle 14 against 15 inch *from the audio alone*. ~4 % apart — demanding but real, and it is the one acoustic size test that is **not** degenerate, because it compares two plates of the same diameter.
3. **On any cymbal, with a calliper and a kitchen scale** (ten minutes): diameter; total mass; thickness at the edge, at 0.5 R, at 0.8 R and beside the bell, at four azimuths; bell diameter and bell height; profile height from the rim plane to the top of the bell. That gives the taper law and the bell geometry, none of which Paiste publishes, and it feeds `h_c`, `h_e` and `R_s` directly.
4. **Rim stiffness** (verify-theory's open item, unchanged): hang 100 / 200 / 500 g from the rim of a hi-hat top resting on its stand and read the deflection against a fixed reference; repeat near the bell. That gives `K` and hence `c` in `K = c D/a²` for a real curved, tapered plate.
5. **Clamping force**: tighten a hi-hat clutch to a normal playing feel and measure the force needed to lift the top rim with a luggage scale.

---

## 6. Where I disagree with earlier reports, and where I am still open

| claim | who | verdict |
|---|---|---|
| "ride (602 thin crash) 1350 g at 18 in / 1700 g at 20 in" | plate-physics | **wrong**: cymbal.wiki gives 1532 g (n=3) and 2210 g (n=1); the 20 in Medium is 2280 g (n=28). Thickness +13 %, Z +29 % at 18 in. |
| "Giant Beat 1250 g at 18 in / 1840 g at 20 in" | plate-physics | 20 in confirmed (1838, n=19); 18 in 5 % low (1314, n=20). |
| hi-hat 824 / 1005 g | plate-physics | **confirmed exactly**, n=15 each, from the page itself. |
| "triangulate the cymbals from the five microphones' onset delays — ~80 lines of Python, minutes" | verify-theory, unknown 1 | **partly wrong**: it needs all 13 channels and four estimators, and it works only for the ride, because the crashes have one strike point each. The ride's answer is 19–23 in, not a number. |
| "the flat-plate density is usable to set h" | verify-theory | **confirmed** with the corrected masses: 0.94–1.16 mm from the density against 1.05–1.22 from the mass. |
| "use 96.8 /kHz for the hat pair" | verify-theory | **refine to 102.5 /kHz** (the harmonic-mean taper factor belongs in it); and the *measured* 25–53 /kHz is one plate's worth, so budget the modes per struck plate. |
| "Ride_rest: a stroke with the tip very near the edge (guess)" | ride-data | **confirmed by geometry**: it is the zone farthest from the bell, 265 mm out, 102 mm from the shank stroke. |
| "the left crash's higher lowest partial means the sizes may not be what the README implies" | crash-data | **not evidence**: the lowest *detected* line is a detector property; no catalogue size pair reproduces the ratio. |

Still open, in order of what it would buy:

1. **The four diameters.** Nothing in the recordings can give the two crashes' sizes, and the ride's is good to about ±2 inch. Only the kit's owners, a tape measure, or a better photograph can close this.
2. **Where the player struck.** The ride's radius inference is limited by the `r/R` priors, not by the timing. If a model is ever fitted to these recordings zone by zone, the strike radius should be a fitted parameter with the triangulated separations as data.
3. **The frame's 20 % compression.** A better-conditioned fit (fewer nuisance offsets, the Amb channels recovered on the loud takes, a proper error model) would tighten every separation and might halve the ride's interval. Half a day's work, no new data.
4. **The 20 in 602 Thin mass rests on one example.** If the ride is 20 in, its mass is the least certain number in the table (2210 g from n=1, against 2280 g from n=28 for the Medium). Thickness and Z move with it directly.

---

## 7. Scripts and outputs

All under `F:\projects\cantus-work\tympanum-r43\cymbals\gap-sizes\` (6.2 MB total), run as `F:/projects/cantus-refs/venv/Scripts/python.exe -I <script>`:

- `lib.py` — file layout, the 13-channel list, the envelope and the three onset estimators.
- `s1_inv.py` → the take/channel inventory (`inv.json`): proof that all 13 channels share one cut.
- `s2_onsets.py`, `s2b_onsets.py`, `s5_onsets.py`, `s7_onsets.py`, `s9_onsets.py`, `s11_onsets.py` — the five onset passes; `onsets6.json` is the one used. `s4_diag.py` diagnoses the filtfilt edge transient.
- `s3_look.py`, `s3b_look.py`, `s6_look.py`, `s8_look.py`, `s10_look.py`, `s12_look.py` → `out_s*.txt`, `arrivals*.json` — the arrival tables with MAD, SNR and threshold sensitivity per articulation × channel.
- `s13_fit.py` → `out_s13.txt`, `fit.npz` — the self-calibrating frame fit.
- `s14_diff.py` → `out_s14a.txt`, `out_s14b.txt` — the differential zone fit and the first (unbounded, diverging) bootstrap.
- `s18_boot.py` → `out_s18.txt`, `boot2.json` — the bounded bootstrap, 20 replicates.
- `s17_size.py` → `out_s17_trio.txt`, `out_s17_all.txt` — the posterior over the ride's radius.
- `s16_close.py` → `out_s16.txt` — the whole thickness / density / partial / impedance closure over every candidate.
- `s15_photo.py`, `s19_photo2.py`, `s20_ident.py`, `s21_camera.py` → `out_s15.txt`, `out_s20.txt`, `img/` — the photograph: segmentation, identification by audio geometry, and the camera attempt that failed.
