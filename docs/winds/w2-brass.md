# Winds W2, round 5 (2026-12-20): what the trombone lacked, and what changed

**Rounds 6-25 (sections 6-25) supersede the summary below: the trombone is now v74** (the owner's
ear, 2026-12-22, section 25.0: he picked v73 / v74 over v70 on all six notes; before that v70, round 18;
TinySOL 0.87 (3 features over 1.5), Iowa held out 1.06 (7), 0 listener failures at either gate,
against v27's 0.88 (6), 1.09 (9), 0; clips 70-73 for the owner's ear; round 6 fixed the sharp start and the
coherence, round 7 made the bell radiate as an open end, round 8 measured the mouthpiece pressure
against Boutin et al. 2015 and found that the lips shut half of each cycle where real lips shut a
tenth; round 9 rebuilt the lip on those measurements (v32-v36, rejected: right at the mouthpiece,
not yet in the sound); round 10 took the new lip from TinySOL 1.25 and 36 listener failures to
1.09 and 4 (v37-v45, rejected: v44 the best, still behind v27); round 11 fixed the new lip's start,
coherence and click and brought its listener failures to 1 (v46-v51, rejected: v49 TinySOL 1.16,
Iowa 1.33; the ff colour note by note and the mf colour at C4-B-flat 4 are what is left); round
12 read the literature and measured the model's transfer function as Beauchamp measured a played
trombone: the bore's brassiness and the ff pressure are right, the bell above cutoff is too
generous if anything, and the missing colour is the lip's mouthpiece spectrum (v52, rejected); the
odd/even, the low fundamentals and C4's start are still open on v27; round 13 inferred the takes'
mouthpiece spectra through Beauchamp's T and found v27's h2 there up to 22 dB too weak, the cause at
B-flat 2 and F2 the bore's second resonance 60-150 cents out of line with the higher ones (v53,
v54, rejected: the listener; v54 TinySOL 0.84); round 14 found that flatness measured on the
real 88H (Braden 2006) and the fault in the slide, set per note instead of per position: on
the positions every note's cooperative regime is the note, B-flat 2's mouthpiece spectrum
comes right with v27's lip (v55-v58, rejected: F2's and B-flat 2's starts and grain); round
15 traced B-flat 2's grain to round 14's aim cap and slide rebuild, found the ff steepening
needs no law per note on the positions, and made F2 ff pass every gate (v59, rejected: TinySOL
0.99, 5 / 6 listener failures; F2 pp-mf dark, B-flat 2 ff bright and blunt); round 16 fitted
the player note by note on TinySOL (`note_table`): v62 has no listener failure and fewer features
far off on TinySOL and Iowa, but a worse median on both, so it goes to the owner's ear (clips
80-82); round 17 refitted it on the TinySOL neighbours and opened the lips at C4-B-flat 4
(odd/even 6.76 -> 2.37, on Iowa too), at a cost in steadiness (v63-v65, none beats v62 or v27);
round 18 made the open lips steady (the breath's wander had been low-passed at 3 Hz since v7)
and took half the Iowa/TinySOL difference out of the ff colour targets: v70 beats v27 and v62
on both sets and both summaries; round 19 let the colour follow the breath and opened the lips at
D3-G3 (v73: TinySOL 0.83 (1), odd/even 2.41 -> 1.29, but Iowa 1.23 (6) against v70's 1.06 (7), so
it goes to the owner's ear, clips 60-63, and v70 stays); round 20 slowed the following (v74:
TinySOL 0.80 (1), Iowa 1.21 (6), clips 64-65) and found F2's sharp start in the lips' own ringing
(`start_damp` gets +7 cents at 20 ms, but not yet the attack's peak); round 21 found the order
for F2's start (held lip, push 40 ms later: pitch and peak the take's, in another regime) and the
press that gives it odd partials, and measured the sets' own crest and churn difference; no new
candidate; round 22 searched F2's start with the regime tracked (no point passes), put the room
on the crest and churn targets (the opening does not move the crest) and found B-flat 4 pp's
bright top in the steepened part (v76, sized on Beauchamp, not a candidate); round 23's search found
F2 mf a start that passes (v77: brighter, but its coherence falls), and the shock cannot meet the
crest factor with the centroid; round 24 read Copley & Strong's measured lip openings
(B-flat 4 pp's lip too pure and shut too long) and traced F2 mf's lost coherence to the press
course, with no F2 point passing once the coherence is held, 8 / 10).

The owner read the round-4 mark (trombone v7, 7 out of 10) and asked what it lacks and to improve
it. This round takes v7's open items one by one, finds each cause with a probe that switches one
thing, changes one thing a version, and fixes the held-out discipline. Python only, in the sound
lab (`tools/soundlab/subjects/winds-w2/`, branch `winds/w2-brass`); no product code, no audio in
git. The oboe and bassoon (`modal_reeds.py`) and the listening page (`escucha-w2`) belong to
another builder this round and are not touched. **The owner has not heard any of it yet.**

**In one paragraph.** v15 is the new trombone. The listener's failures go from 9 (v7, all AIR at
F2 and C4) to **0** at W2's calibrated gates (2 at the saxophone's stricter ones, BLUNT at F2 pp
and C4 ff by 1-3 dB). Against TinySOL, the set it was sized on, the median ratio goes 1.13 ->
**1.03** and the features over 1.5 from 12 to 6. Against Iowa, held out and read once at the
end, it goes **0.97 -> 1.25**: the target (1.0 held out with no failure) is **not reached**, and
v7's 0.97 was itself not held out (round 4 sized v4 on both sets). What was found: the AIR came
from the flutter's band and a bore that made a shock (section 2.1); the late partials from a lip
opening around a wide static gap (2.4); the odd/even excess from a lip closed half of every
cycle, a near-square flow (2.5, found, not fixed). Not found: why the partials' frequencies move
less together than the takes' (frequency coherence, 3.6 held out). The bore is now a measured
trombone (Braden's Conn 88H) and the steepening runs along it with its losses: physics for two
of round 4's five stand-ins.

## 1. The discipline: sized on TinySOL, judged on Iowa

Round 4 sized v4's player on the medians of Iowa and TinySOL together and compared v6's and
v7's probes with Iowa's takes, so its "against Iowa" column (0.97) was weak evidence. From v8 on:

- every probe (`tb_probe.py`) prints the TinySOL take only (`TB_SHOW_HELD=1` shows Iowa; it was
  not used);
- each version is chosen on the ratio table **judged against TinySOL**
  (`deep_w2.py steps ... --held tinysol-trombone`, `r5-sizing-tinysol-*.txt`);
- Iowa is read once, at the end, for every version at the same time (`r5-steps-trombone.txt`).

What leaked before the rule: the first diagnosis (section 2) printed both sets for v7's cells
(the state round 4 left), and the bore's first probe printed Iowa for F2 mf. No parameter was
read off those rows. The trombone has two sets only (no Good-sounds), so "held out" means Iowa
against a model sized on one set, and the null of the ratio (real against real) is still
TinySOL against Iowa.

## 2. What v7 lacked: each cause, found by switching one thing

### 2.1 The air at F2 and C4: the flutter's band and a bore that made a shock (not the slow wander)

All nine listener failures of v7 were AIR (the floor between the partials, 1-8 kHz, re all the
partials) at F2 and C4, plus one BLUNT at F2. F2 mf, one switch a render (`tb_probe.py cell 41
mf v7 ...`; TinySOL's take: -44.1 / -52.0 dB at 2-4 / 4-8 kHz):

| v7 with | air 2-4 kHz | air 4-8 kHz | slope dB/oct | centroid Hz |
|---|---|---|---|---|
| nothing changed | -23.5 | -28.6 | -1.9 | 1128 |
| the turbulence off | -23.9 | -29.0 | -1.9 | 1128 |
| the slow wander (breath and lip, under 3 Hz) off | -24.5 | -31.0 | -2.0 | 1113 |
| the jitter (40-1500 Hz) off | -23.4 | -28.5 | -1.9 | 1129 |
| **the flutter (8-25 Hz) off** | **-36.0** | **-41.2** | -1.9 | 1134 |
| the flutter's band steeper (order 4 for 2) | -30.2 | -34.0 | -1.9 | 1133 |
| the flutter halved (0.7 cent) | -29.0 | -34.0 | -1.9 | 1132 |
| **the steepening off** | **-47.5** | **-52.2** | -10.7 | 279 |
| every player's motion off | -67.3 | -62.3 | -1.9 | 1122 |

So the answer to round 4's question (the slow wander or the steepening) is: **not the slow
wander** (1-2 dB). Two causes add:

1. **The flutter's band.** The 8-25 Hz pitch flutter is a second-order band-pass whose skirts
   reach 30-80 Hz, moved through the lip's tension three times over (v5's path). Its sidebands
   around the brassy upper partials land more than 0.3 f0 from them, where the listener reads
   the floor; at F2 that is only 26 Hz (at G3, 59 Hz), which is why F2 alone failed. Worth 12
   dB.
2. **F2 was far too bright**: slope -1.9 dB an octave against TinySOL's -8.2, centroid 1128 Hz
   against 609. The steepened part of the radiated sound was 6 dB over the linear part (at B-flat
   2, -12 dB). With the steepening off the floor falls to the takes'. The probe `wave` shows why:
   F2's cup pressure carries its partials 9-16 at -29 to -47 dB (B-flat 2's at -47 to -65), a
   spiky wave whose steepest slope reaches a shock within the long slide of position 6. Why the
   cup pressure is spiky: at position 6 the v1 bore's resonances 3-12 sit 72-137 cents sharp of
   the harmonic series of resonance 2, so F2's partials fall between peaks and the lip runs on
   its own; v1's position 1 is near harmonic. That bore was "published orders of magnitude".

Both causes pointed at the stand-ins round 4 listed: the bore's geometry and a lossless,
one-step steepening. Sections 2.2-2.3 replace them; the flutter's band is left as it was (the
measured flutter power is right, ratio 0.6-1.1, and with the new bore F2 no longer fails).

### 2.2 The bore: a measured trombone (Braden's Conn 88H), and a fitting bug it exposed

`SEGS_88H` is Alistair Braden's template of a real Conn 88H large-bore tenor (PhD thesis,
Edinburgh 2006, table 5.1, "detailed measurements were taken of the geometry of a real
trombone"): leadpipe to 6.64 mm, main slide 139.4 cm at 6.95 mm, neck 26.9 cm at 7.25 mm, the
tuning slide's cone 7.55-9.90 mm over 22.0 cm, a sleeve, and the bell as a short cone and four
Bessel sections out to 108.6 mm, 2.72 m in all. Braden's first element (mouthpiece and leadpipe,
26.1 cm, 12.86 -> 6.64 mm) is a measured list he does not print; it is split here as a Bach
6 1/2 AL-class mouthpiece (25.4 mm cup, 7.0 mm throat, a 6.8 cm backbore to 5.0 mm) and the
leadpipe's venturi: that split is an estimate. The cup is kept lumped at **4.3 cm3** (a
hemisphere of 25.4 mm).

**Checked against an outside source.** Braden's computed 88H has peak 2 at 112.0 Hz and peak 5 at
292.5 Hz (his experiment VII), a ratio of 2.612: resonance 2 sits 76 cents flat of the upper
series, as trombones' does. The model's 88H in first position: 114.5 / 299.5 Hz, **2.616**
(both 38-41 cents over Braden's absolute values, a common offset: temperature or the radiation
model). With the cup at 6 cm3 the ratio reads 2.596, at 9 cm3 (v1-v7's) 2.562: the 4.3 cm3 cup
is the one that matches. The slide's first position comes out at 1.35 m by bisection (Braden's
1.394). Position 6 is as inharmonic as v1's (resonances 3-12 130-160 cents sharp of
resonance 2's series): that is the real bore, so F2's partials do fall between peaks.

**A fitting bug.** The first 88H renders did not play their notes. Cause: the modal fit.
`modal_sax.modes` + `modal_clarinet.broad_line` solve the residues unconstrained and clip the
negative ones at 0; on v1's 15 modes that is within 1 dB of the bore, on the 88H's 26-31 modes
the clipped residues no longer balance and the fitted impedance sat **10-35 dB over the bore
from 300 Hz up** (at B-flat 2's harmonics 3-12: +11 to +30 dB). `fit_nnls` solves the same
problem by non-negative least squares on the relative error: within 2 dB at every harmonic
under 3.5 kHz at all seven notes. v1-v7 are unaffected (their fit was fine).

### 2.3 The steepening along the real bore (physics, replacing a one-step stand-in)

v3-v7 steepened the forward wave in one lossless step of the leadpipe + slide + tuning slide's
length, at the leadpipe's amplitude, and radiated the difference at that amplitude. On the 88H
that made G3 ff and B-flat 4 ff read 3.4-3.9 kHz centroids (TinySOL 1.0). `steepen_split` carries
the wave from the leadpipe's start to the bell's throat in 12 steps: the simple-wave shift at the
local amplitude, then the wall's loss over the step (exp(-alpha dx), alpha = 3e-5 sqrt(f) / r, the
same loss the linear bore has), the amplitude following the radius (p r constant through the
88H's widening leadpipe and tuning slide), and the added wave radiated at the bell throat's
amplitude. The linear wave takes the same steps without the shift; their difference is what the
steepening added. Probed: B-flat 4 ff 3877 -> 1157 Hz (TinySOL 1036; the taper alone, lossless,
1759), G3 mf 1124 -> 530 (492). Fletcher & Tarnopolsky (1999) describe the same balance: the
spectrum's extension comes from the steepening in the cylindrical part and grows about linearly
with the blowing pressure.

### 2.4 Partials 2-5 late: a lip that swings open before it closes

v7's partials 2-5 reached -20 dB 12-58 ms after the fundamental at mf (Iowa -8 to 16; the ratio
3.23); on the 88H (v9) 32-87 ms (6.23). Probes on v9 at D3 mf and G3 pp (TinySOL's build 4 and 0
ms):

| v9 with | D3 mf build | G3 pp build | G3 pp odd/even |
|---|---|---|---|
| nothing | 67.5 | 68.5 | 7.7 |
| the tongue's release 3 ms (not 15) | 72.5 | 99.0 | 7.8 |
| + a pressure overshoot 0.6 | 49.0 | 68.0 | 7.8 |
| the lips sealed by the tongue for 20 ms | 63.5 | 69.5 | 7.7 |
| the lips pressed shut at rest (x0_rel 0.6) | 44.0 | 48.5 | 5.4 |
| pressed 0.6 + the 3 ms release | 23.0 | 26.5 | 5.4 |
| **pressed 0.9 + the 3 ms release** | **0.5** | **25.0** | **-0.9** |

**Cause**: the lip opened around a wide static gap (x0 0.02 against a static opening k_net gamma
of 4.5 at mf), swung sinusoidally while the oscillation grew, and made its partials only when it
grew big enough to close, 50-90 ms on; real lips close completely every cycle (Copley & Strong
1996; Boutin, Fletcher, Smith & Wolfe 2013) and are shut at rest. Pressed shut (the press a share
of the static opening, so harder when louder: players' mouthpiece force rises with intensity)
and let go by the tongue, the lip closes from its first cycle.

Rejected on the way, numbers kept:

- **The lip's swept flow** (`sweep`): Boutin et al. saw the lips move into the mouthpiece before
  they part at B-flat 2, a flow of the order of the acoustic flow. Added as sweep dx/d(wt) of
  the outward mode: at 0.5 it stops the oscillation (G3 mf: the opening's spread 11.9 -> 0.06); at
  0.02-0.05 (a share of 0.2-0.4 of the flow) the lip plays 26-38 cents sharp instead of 10 and
  the odd partials grow (B-flat 2 mf odd/even proxy -> +3 to +4 dB). With the opposite sign it
  helped (h2 -3 dB, -4 cents) but that sign draws air out of the cup as the lips move in:
  unphysical, not adopted.
- **A pressure overshoot, the tongue's seal**: as in round 4, not consistent.

### 2.5 The odd/even balance: a near-square flow (partly found, partly not fixed)

The reading is the odd partials 3-11 over the even 2-10. The takes' are 0 to -4 dB at the low
and middle notes and down to -18.5 at F4 pp (the second partial dominant); every version from v7
on reads positive (v7 3.08 held out). **Cause, measured** (`hwave` at F4 pp on v11): the lips
close 46-49 % of every cycle, a near-square flow whose second harmonic falls in its notch: the
flow's h2 -21 dB re h1, h3 -6, h4 -10. The opening itself is a clean sinusoid (its h2 -50 dB); the
pulse's width does it. A wider open share (about two thirds) would put the notch on h3 instead,
which is what the takes look like. What moves the open share:

| at F4 pp / D3 mf / B-flat 2 mf | closed share | odd/even dB | centroid Hz |
|---|---|---|---|
| TinySOL | - | -18.5 / 0.4 / -1.5 | 557 / 620 / 628 |
| v11 (lip Q 3, pressed 0.9) | 0.49 / 0.49 / 0.49 | 4.3 / 4.5 / 0.3 | 554 / 439 / 376 |
| pressed 0.5 instead | 0.46 / 0.45 / 0.46 | 3.7 / 9.3 / 7.4 | 581 / 461 / 358 |
| lip Q 2 | 0.48 / 0.47 / 0.49 | -1.6 / 2.0 / -2.7 | 463 / 349 / 274 |
| lip Q 1.5 | 0.46 / 0.39 / 0.47 | -8.0 / 3.5 / -4.2 | 426 / 278 / 204 |
| the inward mode weaker (k 4 -> 2) | 0.34 (G3) / 0.38 | 0.8 (G3) / -2.1 | |

The press does not move it (the oscillation grows to close whatever the gap). A lower lip Q
(Newton, Campbell & Gilbert 2008: human lips' Q is well under replica lips') and a weaker inward
mode do, but both darken the middle notes (the fundamental takes over) and slow the rise, and
the weaker inward mode puts the pitch back 23-33 cents sharp of the bore. v12 took Q 2 and was
rejected (section 3: TinySOL 1.14 against v11's 1.12, the listener 31 failures against 13).

## 3. The ladder, one change a version

The ratio test's median ratio and its features over 1.5 (28 features, 21 cells, every render
sounds its note); the listener's failures at W2's calibrated gates / the saxophone's. Chosen on
the TinySOL column; the Iowa column was read once, after v15 was chosen (v14's table had been
printed with Iowa beside it before v15 was made; v15 corrects a bug in v14, found reading the
code, not sized on Iowa).

| version | the one change | TinySOL median (> 1.5) | Iowa median (> 1.5) held out | listener W2 / sax |
|---|---|---|---|---|
| v7 | round 4's last | 1.13 (12) | 0.97 (9) | 9 / 9 |
| v8 | Braden's 88H bore, NNLS fit | 1.62 (15) | 1.27 (12) | 34 / 31 |
| v9 | the steepening split along the bore, with losses | 1.23 (9) | 1.26 (9) | 7 / 6 |
| v10 | lips pressed shut at rest (0.9), tongue 3 ms | **1.05** (7) | 1.16 (11) | 19 / 15 |
| v11 | ff gamma 1.6 times (f / 196)^-0.39 | 1.12 (8) | 1.06 (9) | 13 / 13 |
| v12 | lip Q 3 -> 2 (rejected) | 1.14 (8) | 1.23 (10) | 31 / 19 |
| v13 | Q 3 back; the tongue's pressure overshoot | 1.08 (7) | 1.11 (9) | 3 / 5 |
| v14 | the flutter's band order 4 | 1.06 (6) | 1.18 (13) | 0 / 2 |
| **v15** | v14 with the order-2 band's 8-20 Hz power | **1.03** (6) | 1.25 (13) | **0 / 2** |

v10 against v11: v10 had the lower TinySOL median but its ff was dark at every note (slope change
4.80, brightening 2.29); v11's ff gamma took those to 1.82 and 1.17 and was kept for the listener
(19 -> 13). v12 is the one version rejected outright.

Feature by feature, v7 -> v15 (TinySOL / Iowa):

| feature | v7 | v15 | what moved it |
|---|---|---|---|
| partials 2-5 after the fundamental | 4.77 / 3.23 | **1.08 / 1.85** | the pressed lips (v10) |
| brightening soft to loud | 1.99 / 1.96 | **1.21 / 1.26** | the ff gamma (v11) |
| harmonic centroid | 1.18 / 1.82 | 0.83 / 1.93 | |
| period crest factor | 1.53 / 1.56 | 1.16 / 1.77 | |
| breath before the tone | 2.02 / 0.59 | 0.86 / 0.33 | |
| noise 2-8 kHz re harmonics | 0.82 / 0.48 | 0.26 / 0.75 | the flutter's band (v14) |
| odd/even partials | 3.18 / 3.08 | **5.16 / 3.77** | worse: section 2.5 |
| frequency coherence across partials | 1.67 / 1.02 | **3.09 / 3.60** | worse from v8: not found |
| pitch 20 ms into the note | 0.96 / 1.63 | **2.31 / 2.39** | worse: the overshoot (section 5) |
| colour law within the note | 2.41 / 1.56 | 3.02 / 2.04 | |
| pitch flutter 8-20 Hz | 1.08 / 0.43 | 0.49 / 1.81 | the sets disagree (section 5) |

Files: `F:/projects/winds-analysis/w2/r5-sizing-tinysol-v7-v15.txt` (the sizing table, both
views), `r5-steps-trombone.txt` (the judgement, both views); the earlier sizing tables
`r5-sizing-tinysol-v7-v10.txt`, `-v7-v12.txt`, `-v7-v14.txt`, `r5-steps-trombone-v7-v9.txt`.

## 4. The listener

`listener_w2.py judge trombone-vNN --only trombone` (the takes of both sets: the listener is
calibrated on real against real and is not a held-out reading):

- **v7**: 9 at W2's gates, all AIR: F2 at every dynamic (2-4 kHz up to 18.9 dB over the takes,
  4-8 kHz up to 21.5) and C4 mf / pp.
- **v8** (the 88H with the one-step steepening): 34, AIR at every note: the lossless steepening
  over a longer, widening bore.
- **v9**: 7. The AIR gone except F2 pp and B-flat 2 mf; BLUNT at F2 (the attack's peak 4-12 dB
  under the takes').
- **v10-v12**: 19 / 13 / 31, mostly BLUNT: the pressed lips, let go by a 3 ms tongue, rise
  smoothly to the steady level with no peak (F2 mf 0.2 dB over the steady, TinySOL 7.6).
- **v13**: 3: the overshoot gives the attack its peak; AIR at F2 mf / pp and B-flat 2 mf left.
- **v14, v15**: **0** at W2's gates. At the saxophone's stricter ones 2: BLUNT at F2 pp (peak
  4.3 dB, the takes' 6.9-7.4) and C4 ff (-1.0, the takes' 1.1-2.2). The readings furthest over
  the takes' 90th percentile: energy 5-12 kHz +3.9 JND, h2 re total +2.8, h1 +2.3.

## 5. What is still weak, and why the target was not reached

**Physics now** (with an outside source): the bore (Braden's measured Conn 88H, checked against
his computed peaks, 2.616 against 2.612); the steepening along it with the wall's losses and the
taper (Fletcher & Tarnopolsky's mechanism); the lips closing every cycle and shut at rest
(Copley & Strong; Boutin et al.). **Still stand-ins**: the mouthpiece/leadpipe split of Braden's
first element; the player's blowing pressures (the ff tilt is sized on TinySOL, not measured);
the press's size (0.9); the tongue's pressure overshoot (1.2 / 0.5, 30 ms: no published trace of
a tongued trombone attack's mouth pressure was found); the lip modes' values (0.82 / 1.2 x f, Q 3;
Newton, Campbell & Gilbert give the direction, not these numbers); the monopole bell; the player's
randomness.

Why held out is 1.25 and not 1.0:

1. **Frequency coherence across partials** (3.60): the partials' frequencies move together less
   than the takes'. It is not the player's motion (at B-flat 2 mf, 0.8 with the flutter, jitter,
   slow wander or turbulence switched off one by one; TinySOL 1.0). It appears with the 88H bore
   (v7 1.02, v8 2.85). Cause not found.
2. **Odd/even** (3.77): the near-square flow (section 2.5). The levers found (a lower lip Q, a
   weaker inward mode) fix it and darken the middle notes and slow the attack; v12 shows the
   cost. A lip whose open share is about two thirds, as the takes' spectra imply, needs a lip
   model the two-mode lip may not hold (a lip that sweeps and slides, Boutin et al.; the sweep
   tried here stopped the oscillation or made it worse).
3. **Pitch 20 ms into the note** (2.39): the tongue's overshoot drives the lip sharp at the
   start: G3 mf +182 cents at 20 ms (TinySOL +45; without the overshoot -79), B-flat 2 mf +73
   (-13). Shorter (15 / 8 ms) or smaller (0.6) overshoots trade it for the attack's peak (G3 mf
   glide 146 / 98 / 72 cents with peaks 2.8 / 2.1 / 2.4 dB; the BLUNT gate fires under about 4).
   `overshoot_s` is in the model for the next try; the attack's peak may come from elsewhere
   (the lips' stored opening, not the mouth's pressure).
4. **The two sets disagree on the player**: the pitch flutter 8-20 Hz reads 0.49 against TinySOL
   and 1.81 against Iowa in v15; jitter and the noise readings move the same way. Most of the 28
   features sit near 1, so these move the median by 0.1-0.2 (v13 1.11, v14 1.18, v15 1.25 on
   Iowa, with 1.08 / 1.06 / 1.03 on TinySOL). A third trombone set (none in Good-sounds) would
   say which set's player is the common one.

v7's 0.97 against Iowa was sized with Iowa in the loop; judged against TinySOL it reads 1.13.

## 5b. The clips

`tb_clips.py F:/projects/winds-analysis/w2-brass-clips trombone:v15 trombone:v7`: five folders,
each with `real.wav` (the Iowa take, cut to its tone), `modelo.wav` (v15) and
`modelo-anterior.wav` (v7), all at -23 LUFS like the listening page, a `NOTA.md` in Spanish (what
to listen for) and `clips.json`. Numbered 30-34 for the page: 30 B-flat 2 mf, 31 G3 ff, 32 F4 pp,
33 F2 mf and 34 C4 mf (the two AIR notes). Every render sounds its note. **Nobody has listened to
them yet.**

## 6. Round 6 (2026-12-20): the attack, the coherence, the odd/even

The owner asked to keep improving it (mark 7.5). Same discipline as round 5: each cause found with
a probe that switches one thing (`tb_probe6.py`: `attack` the pitch at 5-80 ms and a 10 ms level
course, `flow` the lip's open share and the flow's harmonics, `coh` the frequency coherence and
each partial's own motion), one change a version, sized on TinySOL only (`r6-sizing-tinysol-v15-v23.txt`),
Iowa read once for all of v15-v23 after v22 was chosen (`r6-steps-trombone.txt`).

**In one paragraph.** **v22** is the new trombone: TinySOL **1.03 -> 0.94** (features over 1.5:
6), Iowa held out **1.25 -> 1.16** (13 -> 11), the listener **0 failures at W2's gates** (1 at the
sax's: F2 ff BLUNT, 6.3 dB against 8.4 / 8.6). Found and fixed: the sharp start (the press did not
follow the tongue's overshoot, 6.1), the attack's peak lost with it (the lips held apart by the
tongue, 6.2). Found, partly fixed: the frequency coherence (3.60 -> 1.98 held out; 6.3). Found, not
fixed: the C4 start (6.4) and the odd/even (6.5). The target (1.0 held out, nothing audible left)
is **not reached**; section 6.7 is the list of what is still to change.

### 6.1 The sharp start: the press did not follow the pressure (fixed, v16)

v15's G3 mf was +182 cents at 20 ms (TinySOL +45). Probes at G3 mf, C4 ff, F2 pp, B-flat 2 mf
(`tb_probe6.py attack`):

- The steady pitch does not depend on the mouth pressure: with the press a share of the static
  opening, the loop is nearly scale-free (G3 mf +10.9 / +11.3 / +11.4 / +11.5 cents at gamma
  0.5 / 0.75 / 1.0 / 1.65). So the overshoot does not make the note sharp by pressure.
- **Cause**: v15 set the press once from the steady gamma, and the tongue's overshoot (2.2 x the
  steady at mf) blew the pressed lips open for 30-80 ms into another regime; without the overshoot
  the start is flat (-79) and the level slow (-17 to -3 dB over 150 ms; TinySOL -16 to -1 in 50 ms).
- **The fix**: the press follows the mouth pressure's course (`press_follow`): the overshoot then
  scales the lip's motion and leaves its pitch. Physics: players' mouthpiece force rises and falls
  with the blowing pressure (Bianco et al. 2012, trumpet); the overshoot itself is supported by
  Hruska, Svejda & Gustar (Vienna Talk 2015: the mouth pressure of a tongued trumpet F4 mf leaps
  at the release, then eases); its size (1.2 / 0.5, 30 ms) stays a stand-in.
- G3 mf +182 -> -33 cents at 20 ms, B-flat 2 mf +73 -> +11, F2 pp +2 -> +4 (TinySOL +45 / -13 / +79).
- Rejected on the way: a smaller overshoot (0.2-0.6, the level's rise back to 150 ms), a tongue
  seal (G3 good, C4 ff +413), a 0.5 ms tongue (-223 / +462), a press that lags the overshoot by
  5-40 ms (the press preset before the release, `press_lag`: G3 mf back to +149 to +162 at 15-40 ms).

v16: TinySOL 1.03 -> **0.95**; pitch at 20 ms 2.31 -> 1.92. Its cost: the lips no longer blown
open, the attack's 2 ms peak fell (F2 pp 4.3 -> 2.8 dB, the takes 6.9-7.4): BLUNT at F2 pp, 2
failures at W2's gates.

### 6.2 The attack's peak: the lips held apart by the tongue (v18, v22)

The takes' "peak" (battery's 2 ms envelope within 150 ms) is mostly the early waveform's crest,
not a level overshoot: their 10 ms course never goes more than 1-3 dB over the steady. Hruska et
al. filmed an "explosive opening" at the tongue's release, the lips closing fully from the first
cycle. The model's tongue now lets the lips go from an opening it held them at (`tongue_gap`,
a share of the free lips' static opening k_net gamma; the modes start at rest there):

| on v16 | F2 pp peak | F2 mf peak | C4 ff | G3 mf |
|---|---|---|---|---|
| TinySOL | 6.5 | 7.6 | 3.6 | 3.1 |
| v16 | 2.8 | 3.3 | 3.5 | 2.3 |
| gap 0.5 / 1.0 | 2.5 / 2.3 | | 4.3 / 4.3 | 2.3 / 2.5 |
| gap 2.0 (v18) | 4.2 | 3.3 | 4.8 | 2.7 |
| gap 3.0 (v22) | 6.6 | 5.9 | | |
| a 50 ms overshoot instead | 4.2 | 4.6 | | |

v18: TinySOL 0.92, 1 W2 failure (F2 mf BLUNT_med 3.27, the gate 2.97). v22: 0.94 and **0** W2
failures. The gap's size is a stand-in (the tongue's tip between the lips: its thickness is not
measured here); the build of partials 2-5 got slower with it (1.08 -> 1.69 TinySOL).

### 6.3 The frequency coherence: partials that sit in the flow's notches (partly fixed)

Probed at B-flat 2 mf (`tb_probe6.py coh`; TinySOL r 0.97, each partial's motion 1.7-2.0 cents):

- **Not the player's randomness, and not the radiation.** With every player's motion off the
  render is exactly periodic (the cycle-to-cycle difference 0.003 of the rms), yet the reading gave
  r 0.48: the sustain window reached 0.3 s into the 0.45 s breath release, where the falling
  pressure (the press fixed) let each partial slide toward its own bore resonance (h5 +4.5, h8
  -14.5 cents: the 88H's resonances sit 16-80 cents off the harmonics, v1's near none: why it
  appeared with the 88H). The takes hold their level to 0.1 s before the end. With v16's press
  following the pressure this fade keeps its shape; a shorter release did not help after that
  (0.81 -> 0.70).
- The lip flow itself, before the bell, is as incoherent as the sound (r 0.79 / 0.77 / 0.76 for the
  flow / cup / radiated): partials in the flow's spectral notches (B-flat 2 h7 at -32 dB re h1,
  F2 h2) take 3-35 cents of motion each while the others take 1.5-2; the notch moves with the
  flutter. Putting the flutter on the whole oscillator (lip and bore together, `flutter_on=both`)
  did not help (0.79).
- The inward lip mode at 1.1 x (v17) made it 3.09 -> 2.17 TinySOL; v20's smooth opening (q 1.5)
  2.39; v22 2.52. **Held out 3.60 -> 1.98** (v22). Left: the notched partials.

### 6.4 C4: the inward lip mode on the next resonance (found, not fixed)

C4 plays resonance 5; the lip's inward mode at 1.2 x the note sits on resonance 6 (6 / 5 = 1.2).
Cycle by cycle (v16, C4 ff): for 110 ms the start rings on both, beating at 43 Hz, +190 to +490
cents. An inward mode at 1.1 (v17) or midway between the note's resonance and the next
(1 + 1/2n, `inward_mid`) cleans it (C4 pp / mf / ff at 20 ms -81 / -46 / -29, TinySOL +64 / +51 / -9)
but darkens every ff (G3 ff centroid 953 -> 649-717 Hz, TinySOL 1001) and raises odd/even (G3 ff
+4.3 -> +7.9-9.0): v17 TinySOL 1.10, 3 listener failures, rejected. v22's C4 still starts badly
(pp / mf -301 / -95 at 20 ms). Next: the inward mode midway **with** ff's pressure re-sized for it
(one change sized on TinySOL), or the lip's modes measured per register. Tried as v24 (ff's
gamma 1.9, the median of four ff centroids' crossing: probed 1.6 / 2.1 / 2.6 gave G3 ff 717 / 1372
/ 2209 Hz, C4 736 / 1143 / 1873, B-flat 2 559 / 821 / 1163, F4 752 / 1015 / 1444; TinySOL 1001 /
902 / 899 / 946): TinySOL 0.94 -> 1.05 (8 over 1.5), odd/even 5.19 -> 6.41, coherence 2.52 ->
4.29, pitch at 20 ms 1.06 -> 1.27, brightening soft to loud 1.16 -> 1.95; the listener AIR at F2 ff
and GRAIN at B-flat 2 ff. Rejected; Iowa not read. The higher ff pressure that restores the
centroid also over-drives the lowest ff notes, so one pressure per dynamic cannot carry it: the
inward mode's place is the fault, and its value per register is what the literature measured
(Newton, Campbell & Gilbert 2008) but not in numbers reachable here.

### 6.5 The odd/even: the lips stay shut half of every cycle (found, not fixed)

Every cell's lip is shut 0.51 of the cycle (the near-square flow, its notch on h2; round 5,
2.5). Three physical levers tried, each moving it and paying elsewhere:

| lever (on v15-v18) | open share | F4 pp / D3 mf / B-flat 2 mf odd/even | centroids | verdict |
|---|---|---|---|---|
| TinySOL | | -18.5 / +0.4 / -1.5 | 557 / 620 / 628 | |
| v18 | 0.51 | +4.3 / +4.5 / +0.3 | 554 / 439 / 376 | |
| the lips' contact 0.05 (v19) | 0.57 | -0.4 / +9.9 / +3.0 | 524 / 394 / 349 | 1.29, 11 failures |
| the lips' contact 0.2 | 0.68 | -3.4 / -1.7 / +0.2 | 496 / 571 / 247 | odd regimes, dark |
| area as h^1.5 (v20) | 0.51 | +3.4 / +3.0 / -1.4 | 673 / 472 / 434 | 1.18, 7 failures (AIR) |
| area as h^2 (v21) | 0.51 | +2.7 / +2.7 / -1.4 | 812 / 528 / 525 | 1.18, 6 failures |
| pp gamma 0.45 -> 0.2 (v23) | 0.51 | +0.2 (F4 pp), -1.4 (B-flat 4 pp) | 451 / 508 (pp) | 0.93, AIR at F2 pp |
| mf gamma 0.75 -> 0.35 | 0.51-0.52 | D3 +1.1, C4 +1.8 | 344 / 466 | darker still |

The contact (lips that push back while they touch, physics every lip model with collisions
has) moves the open share as the takes' spectra want but also smooths the flow (darker) and finds
other regimes; the area law (Bromage, Campbell & Gilbert 2010 measured that the open area grows
faster than the height; their values were not reachable here) brightens and lets the turbulence
into 2-8 kHz. v22's odd/even: 5.19 TinySOL, 3.78 held out. A fourth lever, after the ladder: the inward mode weaker (k 4 -> 3,
v25; probed k 4 / 3 / 2 at F4 pp / D3 mf / B-flat 2 mf / G3 ff: odd/even +4.3 / +1.8 / -1.4, +4.5
/ +3.4 / +2.3, +0.2 / -0.2 / -1.1, +4.3 / +1.5 / -0.9 dB; the open share stays 0.51, the flow's h2
rises out of its notch, -21 -> -16 -> -12 dB at F4 pp; k 2 broke the start, F4 pp -244 cents at
20 ms). v25 took odd/even 5.19 -> **3.62** TinySOL, the largest move any lever made, but the
coherence 2.52 -> 4.66, the pitch at 20 ms 1.06 -> 1.58 and the brightening 1.16 -> 1.73, with
GRAIN at B-flat 2 ff and a 240 ms swell at D3 ff: rejected, Iowa not read. The two lip modes'
balance is where the odd/even lives; it moves the attack and the coherence with it, so it wants
the modes' measured values (Newton, Campbell & Gilbert 2008, per register) rather than a size.

### 6.6 The ladder

| version | the one change | TinySOL median (> 1.5) | Iowa held out (> 1.5) | listener W2 / sax |
|---|---|---|---|---|
| v15 | round 5's last | 1.03 (6) | 1.25 (13) | 0 / 2 |
| v16 | the press follows the pressure | 0.95 (5) | 1.14 (12) | 2 / 2 |
| v17 | inward mode 1.1 (rejected) | 1.10 (5) | 1.31 (13) | 3 / 5 |
| v18 | v16 + the tongue's gap 2.0 | **0.92** (5) | 1.15 (12) | 1 / 2 |
| v19 | the lips' contact 0.05 (rejected) | 1.29 (9) | 1.11 (11) | 11 / 7 |
| v20 | area h^1.5 (rejected) | 1.18 (10) | 1.09 (10) | 7 / 6 |
| v21 | area h^2 (rejected) | 1.18 (11) | 1.24 (12) | 6 / 5 |
| **v22** | v18 with the gap 3.0 | 0.94 (6) | **1.16** (11) | **0 / 1** |
| v23 | pp gamma 0.2 (rejected) | 0.93 (9) | 1.29 (10) | 1 / 2 |
| v24 | inward mode midway + ff gamma 1.9 (rejected) | 1.05 (8) | not read | 2 / 2 |
| v25 | inward mode weaker, k 4 -> 3 (rejected) | 0.94 (8) | not read | 2 / 3 |

Chosen on TinySOL and the listener before Iowa was read: v22 (the lowest TinySOL with no W2
failure). Read afterwards, Iowa would have preferred v20 (1.09) and v19 (1.11), both rejected for
their listener failures. Feature by feature, v15 -> v22 (TinySOL / Iowa): pitch at 20 ms 2.31 /
2.39 -> **1.06 / 2.22**; frequency coherence 3.09 / 3.60 -> **2.52 / 1.98**; level flutter 8-20
Hz 1.30 / 1.67 -> 1.01 / 1.26; partials 2-5 after the fundamental 1.08 / 1.85 -> 1.69 / 2.62
(worse: the gap); odd/even 5.16 / 3.77 -> 5.19 / 3.78 (unchanged).

### 6.7 What is still to change (the list is not empty)

1. **The odd/even** (5.19 / 3.78): the lips shut 0.51 of every cycle at every note and dynamic.
   The takes imply about two thirds open at mf and a near-sinusoidal flow at soft high notes.
   The inward mode weaker (v25) moves it most (5.19 -> 3.62) and costs the coherence (4.66) and
   two ff cells. Next: the two modes' measured balance and frequencies per register (Cullen's /
   Newton's responses, not reachable here); the contact with a soft (Hertz-like) law.
2. **C4's start** (6.4): the inward mode midway plus ff re-sized was tried (v24, rejected); left:
   the inward mode's frequency per register, from measurement.
3. **The low notes' colour at mf** (F2 / B-flat 2 / D3 mf centroids 365 / 376 / 438 Hz against
   609 / 628 / 620; h1 -3 dB re the total against -13 to -19): the colour law 3.03 / 2.13. The
   monopole bell (no directivity) is the stand-in nearest this.
4. **The coherence's notched partials** (2.52 / 1.98).
5. **The build of partials 2-5** (1.69 / 2.62), slower since the tongue's gap.
6. **F2 ff's peak** at the sax's gate (6.3 dB against 8.4 / 8.6).
7. **The player's flutter**: TinySOL and Iowa still disagree (8-20 Hz pitch flutter 0.54 / 1.76 on
   v22); not fitted to either.

Still stand-ins: the overshoot's size, the tongue's gap (3 x), the press's share (0.9), the lip
modes' values, the mouthpiece/leadpipe split, the monopole bell, the player's randomness.

### 6.8 The clips

`tb_clips.py F:/projects/winds-analysis/w2-brass-clips-r6 trombone:v22 trombone:v15 --r6`: six
folders 45-50 (45 B-flat 2 mf, 46 G3 ff, 47 F4 pp, 48 F2 mf, 49 C4 mf, 50 G3 mf: the sharp start),
each `real.wav` (Iowa), `modelo.wav` (v22), `modelo-anterior.wav` (v15) at -23 LUFS, a Spanish
`NOTA.md`, `clips.json` at the top. Nobody has listened to them yet.

## 7. Round 7 (2026-12-20): the bell, the tongue's release, the loud low attack, the lips' contact

**The trombone is now v27**: the bell radiates as an open end (Levine & Schwinger), heard 30 degrees
off its axis. TinySOL 0.94 -> **0.88** (6 features over 1.5), Iowa held out 1.16 -> **1.09** (9),
listener 0 / 1 -> **0 / 0** (the first version with no failure at either gate). Iowa was read once,
after v27 was chosen on TinySOL and the listener (`r7-steps-trombone.txt`).

### 7.1 What the colour lacks, by frequency (`tb_probe7.py colour`)

Each cell's harmonics re the total, the model's minus TinySOL's median, its mean over h1-8 taken
out (the shape), binned by frequency and averaged per dynamic. A linear stage (radiation,
directivity) leaves the same difference at the same frequency at every dynamic; the source leaves
it by dynamic.

| band (Hz) | 88 | 125 | 177 | 250 | 354 | 500 | 707 | 1000 | 1414 | 2000 | 2828 | 4000 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| v22 pp | +15.0 | +3.9 | -9.1 | -4.9 | -5.1 | -8.1 | -6.9 | +4.1 | +9.5 | +14.3 | +13.1 | +12.5 |
| v22 mf | +17.2 | +12.7 | -2.3 | +2.6 | +0.4 | -3.8 | -5.7 | -3.1 | +0.7 | +5.8 | +10.8 | +13.7 |
| v22 ff | +16.8 | +12.2 | +2.9 | +1.9 | +1.9 | -1.8 | -4.5 | -2.6 | -1.8 | +0.6 | +2.9 | +7.1 |
| v27 mf | +15.9 | +10.6 | -4.1 | +1.1 | -0.7 | -4.1 | -4.6 | -1.3 | +2.3 | +5.9 | +10.3 | +13.0 |

Three different faults: (a) 500-1000 Hz 2-8 dB short at every dynamic (a linear stage: the bell,
7.2); (b) 2-4 kHz too strong at pp and mf, not at ff (the source: the lips' flow, 7.6); (c) the
fundamentals under 125 Hz (F2, B-flat 2) 15-17 dB too strong at every dynamic (7.3).

### 7.2 The bell: an open end, not a monopole (v26 rejected, v27 chosen)

The monopole (j w U) radiates equally in all directions. An unflanged open end's on-axis power
gain over a monopole of equal power is G(0) = (ka)^2 / (1 - |R|^2) (Levine & Schwinger 1948, as
Aarts, arXiv 2612.01816, 2026, Eq. 6, writes it; checked against his benchmark: ka 1, |R| 0.6951,
G(0) 1.935). With the radiated power |U|^2 Re Z_rad and Re z = (1 - |R|^2) / |1 - R|^2, the far field
over the monopole's for the same flow at the mouth is **2 / |1 - R|**: 0 dB at low ka, +6 dB as R
-> 0 (`bell_gain`, the bore's own R, so the termination and the radiation agree). Off the axis,
times sqrt(G(theta) / G(0)) from LS Eq. VI.9 (Aarts Eqs. 4-5, implemented and checked). The 88H's
mouth (r 0.101 m): on axis +2.6 / +5.6 / +6.2 dB at 0.5 / 1 / 2 kHz; at 30 degrees +2.0 / +4.0 /
+2.0. ka is held at 3.8 above the first non-planar mode (1.9 kHz): a stand-in.

| on v22's renders (offline, `axis`) | F2 / B-flat 2 / D3 mf centroid | G3 ff | F4 pp | median abs log2 error, 21 cells |
|---|---|---|---|---|
| TinySOL | 609 / 628 / 620 | 1001 | 557 | |
| v22 (monopole) | 365 / 376 / 438 | 953 | 553 | 0.12 |
| on axis (v26) | 506 / 548 / 543 | 1310 | 745 | 0.23 |
| 30 degrees (v27) | 458 / 484 / 504 | 1014 | 658 | 0.16 |
| 45 degrees | 414 / 428 / 469 | 785 | 582 | |

Rendered: v26 (on axis) TinySOL 0.93 with 9 features over 1.5 (centroid 0.83 -> 1.53), listener
2 / 2: rejected. **v27 (30 degrees)** TinySOL 0.88, listener 0 / 0. Iowa (read once): v26 1.06,
v27 1.09; Iowa's centroid 1.93 -> 1.03 (v26) / 1.20 (v27), colour law 2.13 -> 1.95 / 1.81, coherence
1.98 -> 2.10 / 1.84, but odd/even 3.78 -> 4.26 and brightening soft to loud 1.25 -> 1.51 (v27).
The two sets want different angles (TinySOL 30, Iowa nearer the axis): their microphones' angles
are not published, so the angle stays a stand-in. The bell's physics is no longer one.

### 7.3 The low fundamentals: not the radiation (found where it is not)

At F2 / B-flat 2 the fundamental is 15-17 dB too strong at every dynamic (ka 0.17-0.23: the bell's
gain there is 0.1 dB, so no directivity can take it away). The model's linear transfer at F2 (6th
position): radiated per lip flow h2 -4 dB re h1 (h2 sits between the 88H's resonances at 6th
position: |Z_in| -14 dB), h4 +9.8; radiated per cup pressure +10 / +19 / +23 dB for h2-h4. The
takes put h2 7 dB **over** h1 (F2 mf -14 vs -21 re the total); the model 15 dB under it. Not
resolved; candidates, none tested here: the takes played with the F attachment (a different bore
at F2 / B-flat 2), the near-square flow (7.6), and the anechoic rooms' low-frequency limit.

### 7.4 The build of partials 2-5: the tongue's withdrawal (found, not adopted)

v22's partials 2-5 reach -20 dB 10-26 ms **before** the fundamental at the low notes (TinySOL 0-22
after; per cell, `cells`): the lips let go from the tongue's gap in one sample and snap shut, a
broadband click before the bore has built the note. The tongue's tip withdrawing over a time (a
raised cosine; the lips ride on it while they would close past it, `gap_release`):

| release (ms) | F2 mf build / peak | B-flat 2 mf | F2 ff | G3 mf glide 5 / 10 / 20 ms |
|---|---|---|---|---|
| TinySOL | 0 / 7.6 | 22 / 5.8 | 0 / 11.6 | -67 / -59 / +45 |
| 0 (v22) | -23 / 5.9 | -17 / 4.8 | -10 / 6.3 | +92 / +92 / +15 |
| 5 | -12 / 3.1 | -3 / 2.2 | -4 / 5.9 | +322 / +286 / +281 |
| 10 | -13 / 3.1 | -2 / 2.6 | -1 / 5.9 | +207 / +275 / +454 |
| 20 | -12 / 3.1 | -4 / 3.6 | -2 / 6.1 | -67 / -57 / (lost) |

The slower release brings the partials to the fundamental, as the takes have them, and takes the
attack's peak with it (round 6's BLUNT back) and breaks G3 mf's start. No ultrasound or video
measurement of a brass tongue's release time was found (searched; Stevenson 2009 asked his players
not to tongue). Not adopted; the tongue's time course is the open question for this item.

### 7.5 F2 ff's attack peak: a player's accent, longer than the tongue's overshoot (found)

The F2 ff take's 10 ms course: -22 -20 -9 -4 -1 +1 +1 -2 +3 +3 +4 +4 +5 +5 dB re the steady: it
rises **over** the steady from 80 to 140 ms. The model's ff overshoot (1.5 x, 30 ms) is over before
F2's oscillation has built (two round trips and more). A longer ff overshoot (`overshoot_s` per
dynamic):

| ff overshoot time | F2 ff peak | B-flat 2 ff | G3 ff | C4 ff |
|---|---|---|---|---|
| TinySOL | 11.6 | 7.6 | 3.2 | 3.6 |
| 30 ms (v22) | 6.3 | 7.4 | 3.1 | 5.0 |
| 80 ms | 8.1 | 10.3 | 5.6 | 7.4 |
| 150 ms | 10.6 | 11.9 | 7.4 | 8.8 |

F2 wants 150 ms, every other ff wants none: the accent is the player's, per register. Not adopted
(a per-note accent would be a fit, not physics).

### 7.6 The odd/even and the flow's shape: the lips' contact (found, not adopted)

Every lever of round 6 moved the open share up or left it at 0.51. This round, the other way:

| on v22 / v27, at F2 mf / B-flat 2 mf / F4 pp / G3 ff | open share | odd/even dB | centroid Hz |
|---|---|---|---|
| TinySOL | | +0.8 / -1.5 / -18.5 / -2.7 | 609 / 628 / 557 / 1001 |
| v22 | 0.51 | -3.3 / +0.2 / +4.3 / +4.3 | 365 / 376 / 553 / 953 |
| pressed 1.1 x the static opening | 0.49 | -8.2 / -3.4 / +2.5 / +1.9 | 358 / 379 / 534 / 825 |
| pressed 1.3 x | 0 (no note) | | |
| the inward mode stronger, k 4 -> 8 (Neal 2002: real players' lips buzz above the note they play) | 0.50 | -2.7 / +0.3 / +0.9 / +10.2 | 456 / 486 / 619 / 650 |
| the lips stick when they meet (no rebound) | 0.24-0.37 | | no note (ok False) |
| the tissue's loss in contact, c 2 (damping x 3 while shut) | 0.51-0.53 | -5.4 / -9.0 / -9.9 / -4.4 | 211 / 223 / 427 / 429 |
| c 2 with the steepening's scale 6 -> 13 kPa (on v27) | | -5.1 / . / -7.9 / -2.4 | 272 / . / 475 / 689 |

The contact's loss is the first lever that moves the odd/even the takes' way at every note: at F4
pp with c 2 the harmonics are -1 -8 -18 -22 -40 -30 -47 -37 dB against TinySOL's -4 -2 -21 -27 -44
-43 -48 -56 (v22: -1 -17 -8 -14 -21 -20 -31 -29). It also darkens every mf and ff, and the
steepening (Stevenson 2009: the loud sound's brassiness is the nonlinear propagation, the lips are
not constrained) wins back ff only. Rendered: v28 (c 1) TinySOL 0.99, odd/even 5.37 -> 3.31,
slope change soft to loud 1.82 -> 5.03, listener 6 / 8 (W2 / sax); v29 (c 0.5) 1.00, odd/even 4.11,
listener 2 / 3. Rejected; Iowa (read with the ladder) put v29's odd/even at 2.82 (v27 4.26). The lips' contact
is where the odd/even lives; it needs the mf / ff brightness from somewhere the lips do not give it.

### 7.7 What was read this round

- **Aarts, "Sound radiation from an unflanged circular pipe" (arXiv 2612.01816, 2026)** and its
  ancillary code (read, re-implemented, benchmarks reproduced): the on-axis gain, the LS Eq. VI.9
  pattern. Used in `bell_gain`.
- **Stevenson, "Experimental investigations of lip motion in brass instrument playing" (PhD,
  Edinburgh, 2009; ERA)**: lips open "in an approximately sinusoidal manner" and "remain closed for
  a significant proportion of the cycle" (horn F3 mf); the area-height exponent measured 1.24-1.68
  (LN), 1.25-2.4 (JC), 0.93-1.28 (HP) (horn: the stand-in `area_q` of v20 / v21, 1.5 / 2.0, sits in
  that range); loud brassiness from nonlinear propagation, the lips not constrained; untongued
  starts: the mouth pressure rising to about 2.5 kPa before the oscillation (trombone B-flat 2, F3);
  the first cycles at the lip's own frequency (horn +100 to +240 cents, trombone TJ mostly below).
- **Neal, "A study of the brass instrument lip reed mechanism using artificial lips and Lattice
  Boltzmann flow simulations" (PhD, Edinburgh, 2002; ERA)**: with Ayers' holed mouthpiece, two
  trombone players' lips buzz **above** the note they then play (acting mostly as an inward
  striker), outward only just before the jump to the next mode; artificial lips at 120 / 153 Hz,
  outward / inward. No per-register values usable as numbers.
- **Not reachable**: Newton's PhD (CORE serves a browser check), Bromage's thesis, Cullen 2000,
  Yoshikawa 1995, Richards 2003, Newton et al. 2008's text, Bianco et al. 2012's text (its abstract,
  via a library record, says it measured mouthpiece force with intra-oral pressure at three
  dynamics; the claim "force follows pressure" in 6.1 is still from memory). The proxy was not
  bypassed.

### 7.8 The ladder

| version | the one change | TinySOL median (> 1.5) | Iowa held out (> 1.5) | listener W2 / sax |
|---|---|---|---|---|
| v22 | round 6's | 0.94 (6) | 1.16 (11) | 0 / 1 |
| v26 | the bell an open end, on axis (rejected) | 0.93 (9) | 1.06 (8) | 2 / 2 |
| **v27** | v26 heard 30 degrees off axis | **0.88** (6) | 1.09 (9) | **0 / 0** |
| v28 | the lips' loss in contact, c 1 (rejected) | 0.99 (7) | 1.20 (10) | 6 / 8 |
| v29 | c 0.5 (rejected) | 1.00 (6) | 1.17 (9) | 2 / 3 |

### 7.9 What is still to change (the list is not empty)

1. **Odd/even** 5.37 TinySOL / 4.26 Iowa (v27): the contact's loss fixes its sign at every note
   (v28 3.31, v29 2.82 Iowa) and costs the mf / ff brightness; next: the contact's loss with the mf
   / ff brightness from the nonlinear propagation at measured mouth pressures (Stevenson's 2.5 kPa
   at the start of an mf note against our 4.5 kPa mf).
2. **The low fundamentals** 15-17 dB too strong at F2 / B-flat 2 (7.3): not the radiation; the F
   attachment, the flow's shape or the rooms.
3. **pp too bright at 1-4 kHz** (+12 dB): the lips close every cycle at pp (7.6's contact fixes the
   shape, not the level).
4. **The build of partials 2-5** 1.77 / 2.62: the tongue's release in one sample; a timed release
   costs the peak (7.4).
5. **F2 ff's peak** (v22 6.3 dB against the takes' 8.4 / 8.6; v27's listener no longer fails it,
   but the take's rise over the steady at 80-140 ms is still missing): a player's accent.
6. **Coherence** 2.64 / 1.84 (v27): the notched partials, tied to the flow's shape.
7. **C4's start** (round 6, 6.4) and **the flutter** (pitch 8-20 Hz 0.54 / 1.77) unchanged.

Still stand-ins: the microphone's angle (30 degrees), ka held above 3.8, the overshoot's size and
time, the tongue's gap (3 x) and its instant release, the press (0.9), the lip modes' values, the
mouthpiece / leadpipe split, the player's randomness.

### 7.10 The clips

`tb_clips.py F:/projects/winds-analysis/w2-brass-clips-r7 trombone:v27 trombone:v22 --r7`: six
folders 60-65 (60 F2 mf, 61 B-flat 2 mf, 62 D3 mf: the colour; 63 G3 ff; 64 F4 pp: brighter than
it should be; 65 F2 ff: the accent still short), each `real.wav` (Iowa), `modelo.wav` (v27),
`modelo-anterior.wav` (v22) at -23 LUFS, a Spanish `NOTA.md`, `clips.json` at the top.

## 8. Round 8 (2026-12-20): the mouthpiece pressure measured, the low fundamentals, the contact

**v27 stays.** Two candidates, v30 and v31, were rejected on TinySOL and the listener. Iowa, read
once afterwards, would have preferred v31 (1.04 against 1.09).

### 8.1 What was read this round

- **Boutin, Fletcher, Smith & Wolfe, "Relationships between pressure, flow, lip motion, and upstream
  and downstream impedances for the trombone" (JASA 137, 2015; ANU open repository).** Ten players;
  B-flat 2 and F4 in detail for one advanced player playing **mp**:
  - mouth pressure (dc) **1.4 kPa** at B-flat 2;
  - the lips **shut 10 % of the cycle at B-flat 2, 6 % at F4**;
  - the mouthpiece pressure's h2 **5.0 dB under h1 at B-flat 2, 14.0 dB under at F4**;
  - flow 400 cm^3/s peak to peak at B-flat 2, 180 of it swept by the lips' motion;
  - the air's inertance in the lip channel usually negligible;
  - played about 1.1 % above the bore's impedance peak.
- **Fletcher & Tarnopolsky, "Blowing pressure, power, and spectrum in trumpet playing" (JASA 105,
  1999; UNSW reprint)**, trumpet: the threshold pressure is nearly proportional to the note's
  frequency; above it the sound rises about 15 dB a pressure doubling, then saturates at 3 dB;
  players blow up to 7, 15 and 25 kPa; the mouthpiece pressure rises each cycle to nearly the
  blowing pressure; loud brightness comes from nonlinear propagation along the cylindrical bore.
- Not reached: no trombone measurement of mouth pressure across pp-ff was found. Fréour's McGill
  thesis is served as a script page; an Acta Acustica 2026 trombone lip-force paper answers 403.

### 8.2 The low fundamentals (cause located, two thirds of it)

| B-flat 2, h1-6 re the total (dB) | h1 | h2 | h3 | h4 |
|---|---|---|---|---|
| TinySOL mf | -19.0 | -10.7 | -12.2 | -6.8 |
| Iowa mf | -18.2 | -12.3 | -9.6 | -8.2 |
| v27 mf | -4 | -14 | -10 | -14 |

- **Not one set's room or microphone.** Iowa (anechoic, a tenor without the F attachment: it starts
  at E2) and TinySOL (which has B1-E-flat 2, so an F attachment) agree within 2-3 dB on the weak
  fundamentals (F2 mf h1 -23.0 / -21.2).
- **Mostly the flow's shape.** The cup pressure's h2 re h1 at B-flat 2: v27 -17 dB, Boutin et al.
  -5.0 (mp); at F4 v27 -30 (pp), Boutin -14.0. So the model's mouthpiece pressure is about 12 dB
  too sinusoidal at the low notes.
- **The rest is the linear transfer.** Real radiated h2 - h1 at B-flat 2: +8.3 (TinySOL) / +5.9
  (Iowa); with Boutin's cup, the real transfer rises 11-13 dB from h1 to h2. The model's rises 7 dB.
  Not resolved.

### 8.3 The lips shut half the cycle; measured, a tenth

Our lip is shut 0.49-0.51 of every cycle; Boutin et al. measured 0.10 / 0.06. Probed at B-flat 2 mf
/ F4 pp / G3 ff / F2 mf:

| on v27 | open share | cup h2 re h1, B-flat 2 / F4 | centroids (TinySOL 628 / 557 / 1001 / 609) |
|---|---|---|---|
| v27 (zeta 0.25, press 0.9) | 0.51 | -17 / -30 | 484 / 658 / 1014 / 458 |
| zeta 0.5 | 0.51 | -13 / -19 | 644 / 851 / 1983 / 638 |
| zeta 1.0 | 0.50 | -11 / -15 | 863 / 1035 / 2224 / 848 |
| unpressed (x0_rel 0) | 0.58 | -13 / -17 | 461 / 695 / 1531 / 447 |
| unpressed, zeta 1.0 | 0.56-0.57 | -9 / -11 | 995 / 1044 / 2307 / 796 |
| zeta 0.5 + contact loss c 2 | 0.5 | -14 / -24 | 444 / 601 / 862 / 408 |

A wider channel (zeta, the lip's flow conductance) brings the mouthpiece pressure toward Boutin's.
With the model's transfer, though, the radiated sound then grows far too bright. No setting opens
this lip more than 0.58 of the cycle. **The measured 0.9 open share is out of this lip model's
reach**: the lip, its contact and the transfer need rebuilding together, not sizing.

### 8.4 The ladder

| version | the change | TinySOL median (> 1.5) | Iowa held out (> 1.5) | listener W2 / sax |
|---|---|---|---|---|
| **v27** | round 7's | **0.88** (6) | 1.09 (9) | **0 / 0** |
| v30 | zeta 0.5 + contact loss 2 (rejected) | 1.02 (6) | 1.10 (11) | 2 / 3 |
| v31 | zeta 0.5 + contact loss 1.5 (rejected) | 1.01 (5) | **1.04** (7) | 2 / 3 |

- **v30**: odd/even 5.37 -> 3.48 (Iowa 4.26 -> 3.69), but coherence 2.64 -> 3.71 and the pitch at
  20 ms 1.05 -> 1.96. The listener failed GRAIN at B-flat 2 ff and a slow swell at D3 ff (both
  gates), plus BLUNT at C4 ff (sax gate).
- **v31**: Iowa's best of all versions so far (centroid 1.20 -> 1.00, odd/even 4.26 -> 3.49). But
  TinySOL 1.01, coherence 4.34, pitch at 20 ms 2.01, and the same listener failures.

The B-flat 2 ff GRAIN and D3 ff swell failures recur in nearly every rejected candidate since v24.

### 8.5 What is still to change

1. **Odd/even** 5.37 / 4.26 (v27). The contact loss turns it the takes' way everywhere (v30 3.48,
   Iowa v31 3.49), but costs the coherence and the start.
2. **The lip's open share**: 0.5 against the measured 0.9; the lip itself needs rebuilding.
3. **The low fundamentals**: two thirds is the flow's shape, which waits on item 2. The rest is the
   linear transfer (4-6 dB from h1 to h2), not explained.
4. **pp too bright** at 1-4 kHz: the contact loss fixes it (F4 pp 658 -> 601 Hz, v30), the
   same trade as item 1.
5. **Build of partials 2-5** 1.77 / 2.62.
6. **Coherence** 2.64 / 1.84.
7. **F2 ff's accent**, **C4's start** and **the flutter**: unchanged.

Next: rebuild the lip around Boutin et al.'s measured lip
(two motions, a 0.9 open share, the swept flow), judged first against their mouthpiece pressure
and only then against the sound.

### 8.6 The clips

`tb_clips.py F:/projects/winds-analysis/w2-brass-clips-r8 trombone:v31 trombone:v27 --r8` makes four
folders, 66-69:

- 66 F4 pp
- 67 B-flat 2 mf
- 68 G3 ff
- 69 C4 mf

Here `modelo.wav` is the **rejected candidate v31** and `modelo-anterior.wav` the current v27. Iowa
and the two other judges disagree on v31, so the owner's ear can decide.

## 9. Round 9 (2026-12-21): the lip rebuilt on Boutin et al.'s measurements

**v27 stays.** The new lip (v32-v36) reproduces Boutin et al.'s mouthpiece pressure at the
note they measured and turns odd/even the takes' way everywhere. It also fixes the build of the
partials and F4 pp's colour. But it loses the brightening from soft to loud, the start's pitch,
and both listener gates. At ff it does not vibrate regularly, and its elastic contact beats
against the bore.

### 9.1 What was read

- **Boutin, Fletcher, Smith & Wolfe 2015 (JASA 137), Figs. 6 and 8**, read off the plots
  (rendered from the ANU repository's PDF):
  - **B-flat 2** (mouth 1.4 kPa):
    - the cup pressure sits near the mouth pressure while the lips are open (+1.1-1.4 kPa) and
      dips to about -3.3 kPa while they are shut: about +1.0 / -2.4 of the mouth pressure;
    - the Bernoulli term is near zero through the open phase (the channel is wide; the bore
      limits the flow);
    - the aperture reaches about 35 mm^2 and closes about a tenth of the cycle;
    - the total flow spikes to 0.35 L/s as the lips part.
  - **F4** (mouth about 2.9 kPa):
    - the cup pressure is nearly sinusoidal, +2.5 / -2.8 kPa (+0.86 / -0.97);
    - the aperture is flat-topped at about 12 mm^2 (it saturates);
    - the Bernoulli term is 0.3-0.5 kPa while open.
  - The text adds:
    - mean flow 140-250 mL/s;
    - swept-tissue volume 210 mm^3 at B-flat 2, 40 at F4;
    - the longitudinal share of the motion 56 % / 43 % (upper / lower lip) at B-flat 2,
      35 % / 26 % at F4.
- **Fletcher & Tarnopolsky 1999 (JASA 105)**, trumpet:
  - the threshold pressure is p0 = K f, with K = 4-8 Pa/Hz across three players;
  - the opening x = A (p - p0)(1 - cos 2 pi f t), with A ∝ 1 / f, saturating at "not much more
    than 1 mm" (tissue, the mouthpiece);
  - the mouthpiece pressure has a plateau at large opening and a sharp fall as the lips close;
  - +15 dB per doubling of pressure, then +3 dB.

**The dynamics.** There is no measured trombone pressure ladder, so we used F&T's law in its
place (`ft_ref`, v33): the pressure scale is proportional to the note, 2414 Pa per gamma unit
at B-flat 2, set from Boutin's 1.4 kPa at mp. Boutin's own two notes rise 2.1x for 3x in
frequency (exponent 0.66); F&T's law would give 3x.

### 9.2 The probe and the targets

`tb_probe9.py lip` renders a cell on the bore with no player and reads:

- the open share;
- the cup's and the flow's h2-h3;
- the cup's extremes over the mouth pressure;
- the cents above the resonance;
- the swept flow's share;
- the phases.

The flow targets come from Boutin's cup h2 less our bore's |Z(2f)| / |Z(f)| at 19 cents above
the peak (-4.0 dB at B-flat 2, -8.0 at F4): about -1 dB at B-flat 2 and -6 at F4. The model's
flow (v27) has -13 / -22.

| B-flat 2, mp (gamma 0.58) | open | cup h2 | flow h2 | cup+ / cup- | cents |
|---|---|---|---|---|---|
| measured | 0.90 | -5.0 | about -1 | +1.0 / -2.4 | +19 |
| v27 | 0.51 | -17.8 | -13.2 | +0.93 / -1.13 | +11 |
| v32's lip (zeta 1.0 here) | 0.90 | -5.0 | -2.6 | +0.88 / -2.48 | +20 |

| F4, mp | open | cup h2 | flow h2 | cup+ / cup- | cents |
|---|---|---|---|---|---|
| measured | 0.94 | -14.0 | about -6 | +0.86 / -0.97 | (above the peak) |
| v27 | 0.51 | -30.5 | -22.2 | +0.98 / -1.07 | +7 |
| zeta falling as f^-1.5 | 0.92 | -15.0 | -7.7 | +0.23 / -0.26 | +17 |
| v32's lip (zeta as f^-1) | 0.92 | -13.0 | -6.0 | +0.46 / -0.69 | +18 |

**What did not work:**
- **The sweep.** v27's two-mode lip with the swept flow (round 5's `sweep`) stops oscillating
  or plays 100 cents sharp at any share; the swept flow is left out (`sw/tot` 0, against the
  measured 0.45).
- **A stiff elastic contact (50).** It matches B-flat 2 and F4 but speaks at 1-2 of 8 notes
  through the player's search.
- **A relative ceiling on the opening.** It matches the cup h2 only by moving the pitch
  relative to the resonance, which changes where h2 lands on the bore's peaks. At the measured
  +19 cents it gives cup h2 -14.5.

**What worked (v32):**
- **The lips' contact elastic, at 5.** They part again at once: open 0.90-0.93 at every note.
- **The channel's conductance falling with the note.** In the loop's units
  zeta = w h_M Z_c sqrt(2 / (rho p_M)); with p_M ∝ f (F&T) and h_M ∝ 1 / f (F&T's A, Boutin's
  aperture), zeta ∝ f^-1.5. Through the player's search, f^-1 speaks at 8 of 8 notes.
- **The player aims the lip 19 cents above the resonance** (`lip_aim`, a secant on the lip's
  tension). With the wide search (`LIP_TRIES_WIDE`), the slide then moves 13-33 cents.

### 9.3 The sound: the ladder

| version | the change | TinySOL median (> 1.5) | sounds | Iowa, once (> 1.5) | listener sax / W2 |
|---|---|---|---|---|---|
| **v27** | | **0.88** (6) | 21 | **1.09** (9) | **0 / 0** |
| v32 | the lip (contact 5, zeta 1.0 / f, aim +19) | 1.36 (13) | 19 | 1.47 (14) | 39 / 40 |
| v33 | + pressure scale ∝ f (F&T) | 1.25 (10) | 19 | | |
| v34 | + ff gamma 2.4, the opening's ceiling, a gentler attack | 1.27 (10) | 18 | | 44 / 47 |
| v35 | + no overshoot, no tongue's gap | 1.25 (10) | 20 | 1.39 (13) | 45 / 46 |
| v36 | + turbulence and jitter halved | 1.12 (8) | 20 | 1.42 (13) | 36 / 36 |

**Won** (v27 -> v32-v36, TinySOL / Iowa):
- odd/even 5.37 -> 2.5-3.0 / 4.26 -> 1.7-2.4;
- the build of partials 2-5 1.77 -> 1.1-1.5 / 2.62 -> 0.9-2.5;
- slope change soft to loud 1.82 -> 1.20 (v36);
- per cell, the high notes' odd/even turn negative as the takes' do (F4 pp -10.8, take -18.5,
  v27 +5.0), and F4 pp's centroid 518 Hz (take 557, v27 658).
- At B-flat 2 mf, before the player's changes (v32's lip in `tb_probe6.py flow`), the
  radiated h1 re total fell from -4 to -7 dB: a start on round 8's 15-dB excess (TinySOL -19).

**Lost:**
- brightening soft to loud 1.20 -> 4.2-4.6;
- the colour law 2.97 -> 4.8-5.2;
- the pitch at 20 ms 1.05 -> 2.6-3.1;
- the mf and ff centroids, darker at most notes (C4 mf 497 Hz, take 707). The smoother source
  leaves the brightness to the steepening, which at these pressures is not enough.
- The listener fails two ways:
  - **AIR at ff**: the lip at gamma 2.4 does not vibrate regularly; the ceiling makes F2-C4
    ff speak but not cleanly;
  - **GRAIN**: the level moves 0.5-1 dB at 2-20 Hz where the takes move at most 0.2. At
    B-flat 4 mf it is 1.05 dB with the contact and 0.31 without; damping the contact
    (`contact_damp` 1-3) leaves 0.7-0.9. The elastic contact makes the lip an impact
    oscillator that beats against the bore.

**F&T's level law** (`tb_probe9.py law`, no player):

| | rise per doubling of pressure |
|---|---|
| F&T, measured (trumpet) | about 15 dB, then about 3 dB |
| v27 | 8-10 dB, no saturation |
| v34, F4 | 8-11 dB, falling to 5.6 at the top (the ceiling) |
| v34, B-flat 2 | 10 dB; no tone at gamma 1.2-1.7 |

### 9.4 What is still to change

1. **The contact.** A lip that just touches and parts without beating: a tissue law (stiffening
   with compression, with loss) in place of the linear spring, judged by the grain first.
2. **The loud regime.** A regular lip at ff with the opening saturating (F&T). Then the
   brightening from soft to loud and the colour law, with the steepening's share re-sized for
   the smoother source.
3. **The swept flow** (Boutin's 180 of 400 cm^3/s at B-flat 2): a separate swinging coordinate
   ahead of the opening, not the opening mode's own motion.
4. **The player re-sized for the new lip**: the start (pitch at 20 ms), the overshoot, the
   tongue's gap and the noise.
5. **Still open from round 8**, on v27:
   - odd/even 5.37 / 4.26;
   - the low fundamentals (the new lip moves them 3 dB at B-flat 2);
   - the build 1.77 / 2.62;
   - the coherence 2.64 / 1.84;
   - F2 ff's accent, C4's start and the flutter.

### 9.5 The clips

`tb_clips.py F:/projects/winds-analysis/w2-brass-clips-r9 trombone:v36 trombone:v27 --r9` makes
four folders. `modelo.wav` is the **rejected candidate v36** and `modelo-anterior.wav` the
current v27:

- 70 F4 pp (odd/even and colour won);
- 71 B-flat 2 mf (Boutin's note);
- 72 C4 mf (darker);
- 73 G3 ff (the irregular loud lip, the reason it is not adopted).

## 10. Round 10 (2026-12-21): the new lip made to play

Round 9's lip (Boutin et al. 2015) was right at the mouthpiece and wrong in the sound. This round
took the four items of 9.4 one at a time, each with a probe that switches one thing. Nothing new
was read; the numbers below are this repository's measurements. Everything ran on C:
(`W2_OUT=C:/projects/daw-winds/scratch-r10/w2`), F: being at its floor.

### 10.1 The grain: the press, not the contact law (item 1)

`tb_probe9.py gate` renders each cell afresh and runs the listener's gates on it (GRAIN fires
over 2 x the takes' largest, AIR over 3 dB above every take). On v36, six cells:

| change | GRAIN ratio | gate failures |
|---|---|---|
| v36 as it was | 2.2-3.6 | 13 |
| the contact a tissue law (force as the overlap squared or cubed, 50-500, with loss) | 2.0-2.8 | 7-13 |
| the aim at +5 or +35 cents | 2.2-3.4 | 6-7 |
| **the press halved (`x0_rel` 0.9 -> 0.5)** | **0.7-1.4** | **1** |

The cause was the lips pressed shut at rest (round 5's `x0_rel` 0.9, sized for the old lip). On
eight cells the press gave 31 / 11 / 11 / 22 failures at 0 / 0.3 / 0.5 / 0.7; at 0.5 with the
tissue law (`contact_exp` 2, `contact` 50, `contact_damp` 2) and the conductance 0.75, 4. That
is **v37**. The contact law helps a little and stays (it is the right shape for tissue), but it
was not the grain.

### 10.2 The loud regime (item 2)

- **AIR at ff is the lip past its pressure.** B-flat 2 / B-flat 4 ff, dB over every take: +17.6
  / +21.5 at gamma 3.0, +1.4 / +8.3 at 2.5, +1.1 / -4.0 at 2.0. Turbulence, jitter, the player's
  wander and the overshoot each move it less than 6 dB. More loss in the saturating opening
  helps the low notes only (`ceil_damp` 6 at gamma 3.0: B-flat 2 ff +3.6, B-flat 4 ff +22.1).
- **F2 ff needs more than B-flat 4 ff.** F2 ff's GRAIN 6.0 / 3.1 / 0.3 at gamma 2.0 / 2.25 /
  2.5; B-flat 4 ff's AIR +2.6 / +9.3 / +17.3. v44 blows ff at 2.3 x (f / 196)^-0.13.
- **At a regular gamma the brightness has to come from the steepening.** ff at gamma 2.0 had
  an mf's colour (385-565 Hz; TinySOL 850-1040). The steepening's pressure scale was round 9's
  `ft_ref` x f (F&T's threshold law); at that law the top ff notes turned harsh, because the
  shock distance shortens as amplitude x f. Scale 7000 Pa x f^e:

  | e | G3 ff | F4 ff | B-flat 4 ff |
  |---|---|---|---|
  | 0.3 | 866 | 600 | 542 |
  | 0.45 | 1132 | 840 | 625 |
  | 0.6 | 1527 | 1437 | 914 |
  | TinySOL | 1001 | 946 | 1036 |

  The onset of the shock is steep in amplitude (twice the scale: G3 ff 414 -> 1870 Hz, F4 ff
  565 -> 2903), so no single law fits every note. Setting the steepening by its shock-distance ratio sigma per
  dynamic (`steep_sigma`) was worse: F4 ff 533 Hz at sigma 1 and 2568 at 2. v43-v44 keep
  6500 x f^0.6.
- **The wander on the bore churns.** Round 4's lesson again: v40 put the slow pitch wander back
  on the bore and the waveform-shape churn read 8.99 (B-flat 2 / G3 / F4 mf 0.23 / 0.24 / 0.46
  rad; takes 0.02-0.14). On the lip at gain 1 / 2: 0.06 / 0.03 / 0.07 and 0.09 / 0.05 / 0.10. On
  the lip and the bore together (`both`), as on the bore. v42 on: the lip at 1.5.
- **The ff turbulence, steepened, is air.** v43's AIR at D3 / F4 / B-flat 4 ff went at
  noise 0 (turbulence per dynamic, `noise` as a dict). Taking it away entirely (v45) did not
  clear F4 / B-flat 4 ff in the full render; v44's 0.002 stays.

### 10.3 The swept flow and the player (items 3-4)

- **The swing** (`swing`: a separate oscillator for the flow the lips sweep, driven by the
  pressure difference, not opening them): at gain 0.05 it changed little; at 0.2 it broke every
  cell it touched (20 gate failures, PITCH in each). It is not sized against Boutin's 180 of 400
  cm^3/s yet.
- **The tongue's overshoot back** (0.3 / 0.3 / 0.2, ff 0.5 from v42): the build of partials
  2-5 3.69 -> 1.31-1.69. But the start's pitch is wrong: at 20 ms v44's pp and mf are flat (-6
  to -360 cents, most -50 to -175) and its ff sharp (+16 to +370); TinySOL reads -64 to +79. That
  is the worst item left (2.76 TinySOL, 4.64 Iowa).

### 10.4 The ladder

| version | the change | TinySOL median (> 1.5) | sounds | listener sax / W2 |
|---|---|---|---|---|
| **v27** | | **0.88** (6) | 21 | **0 / 0** |
| v36 | round 9's last | 1.12 (8) | 20 | 36 / 36 |
| v37 | the press halved, tissue contact, conductance 0.75 | 1.24 (10) | 21 | 5 / 5 |
| v38 | wander on the lip at 1, ff gamma 3.5 with a lossy ceiling, 3000 Pa | 1.26 (10) | 19 | 17 / 16 |
| v39 | 4000 Pa | 1.29 (11) | 19 | 17 / 18 |
| v40 | ff gamma 2.0, wander on the bore, overshoot back | 1.07 (9) | 20 | 1 / 0 |
| v41 | ff gamma 2.5 | 1.14 (9) | 21 | 2 / 1 |
| v42 | wander on the lip at 1.5, steepening 7000 x f^0.5, ff overshoot 0.5 | 1.13 (7) | 20 | 4 / 6 |
| v43 | 6500 x f^0.6 | 1.09 (6) | 20 | 6 / 7 |
| **v44** | ff turbulence 0.002, ff gamma 2.3 tilted 0.13 | **1.09** (8) | **21** | **4 / 2** |
| v45 | no ff turbulence | 1.17 (8) | 21 | 4 / 2 |

Iowa, judged once: v27 **1.09** (9), v36 1.42 (13), v44 1.41 (12).

**Won** (v27 -> v44, TinySOL / Iowa):
- odd/even 5.37 -> 2.79 / 4.26 -> 1.79;
- the build of partials 2-5 1.77 -> 1.31 / unchanged at 2.62;
- noise locked to the period 1.94 -> 1.42 / 1.77 -> 1.59;
- the churn and the centroid hold (0.96, 0.88); F4 pp's odd/even -12.5 dB (TinySOL -18.5, v27
  +5.0); G3 ff 1047 Hz with odd/even -3.5 (TinySOL 1001 and -2.7; v27 1014 and +4.2).

**Lost:**
- the pitch at 20 ms 1.05 -> 2.76 / 2.15 -> 4.64 (pp and mf start flat, ff sharp);
- the colour law 2.97 -> 5.05 / 1.81 -> 3.41 (pp and mf keep their colour as the level moves:
  0.6-1.3 where the takes read 1.5-4);
- the frequency coherence 2.64 -> 3.61 / 1.84 -> 2.53;
- level flutter 10-30 Hz 1.23 -> 2.19, pitch wander 0.5-2 Hz 0.69 -> 1.80;
- the brightening soft to loud 1.20 -> 2.39;
- the mf colour at C4-B-flat 4 (C4 mf 458 Hz, TinySOL 707, v27 690);
- a click at G3 ff's start, 12 dB over the steady peak (the attack's wave steepened at once).

### 10.5 What is still to change

1. **The start's pitch.** The new lip begins flat at pp and mf (most -50 to -175 cents at 20 ms)
   and sharp at ff (+16 to +370). Probe the lip's
   own frequency in the first 30 ms (the outward mode at 0.82 f speaks before the bore's echo
   returns), the overshoot's share of it, and the aim.
2. **The mf colour and the colour law.** pp and mf are too round and too steady in colour. The
   source needs some nonlinearity at mf (the opening's shape, the contact's share), not more
   steepening, which jumps.
3. **The attack's click.** Steepen the attack with the steady scale's ceiling, or give the
   steepening the wave's slow envelope rather than its instant amplitude.
4. **F4 / B-flat 4 ff AIR** (+4.3 to +5.9 dB) and **F2 / B-flat 2 ff BLUNT** (attack peaks
   +4 to +6.4 dB, takes +7 to +8.6).
5. **The swing**, sized against Boutin's swept flow.
6. **The player's motions re-sized** for the lip at 1.5: the coherence, the 10-30 Hz level
   flutter, the slow pitch wander.

### 10.6 The clips

`tb_clips.py C:/projects/daw-winds/w2-brass-clips-r10 trombone:v44 trombone:v27 --r10` makes
four folders. They are on C: until F: has room. `modelo.wav` is the **rejected candidate v44**
and `modelo-anterior.wav` the current v27:

- 74 G3 ff: the regular loud lip, with its click (the candidate is 6.5 dB quieter so that it
  stays under -1 dBFS);
- 75 F4 pp: odd/even and colour won;
- 76 C4 mf: too dark;
- 77 B-flat 2 mf: the flat start.

## 11. Round 11 (2026-12-21): the new lip's start, colour, click and player

Round 10's list, worked in its order on the new lip. Nothing new was read. Everything ran on C:
(`W2_OUT`), F: being at its floor. **v27 is bit-identical**: its 21 renders written again byte for
byte equal to the stored ones (`tb_bitid.py`: render, write as `deep_w2` does, compare the bytes).

### 11.1 The start's pitch (item 1)

`tb_probe6.py attack`: the pitch at 5 / 10 / 20 / 40 / 80 ms. The takes' 5-10 ms readings are wild
(-860 to +880 cents, the pitch tracker on a few periods); from 20 ms they read -64 to +79 cents.

- **Not the lip's own mode before the echo.** v44 at B-flat 2 mf read -6 / -44 cents at 5 / 10 ms,
  near the note, and -115 at 20 ms, after the bore's first echo is back (about 16 ms, 2 x 2.7 m
  / 343 m/s). The dip is the echo pulling the lip down, and the aim sets how far.
- **The aim is the lever.** 20 ms pitch at aim 0 / 19 / 30 / 40 cents:

  | cell | 0 | 19 (v44) | 30 | 40 | TinySOL |
  |---|---|---|---|---|---|
  | B-flat 2 mf | -214 | -115 | -80 | +13 | -13 |
  | F2 mf | -189 | -175 | -57 | -12 | +8 |
  | F4 pp | -403 | -151 | -13 | -23 | -43 |
  | D3 ff | -152 | +370 | +12 | +46 | +56 |
  | G3 ff | +141 | +152 | +127 | +354 | +43 |

- **The overshoot moves ff.** D3 ff +370 at 0.5, -220 with none, +20 at 0.2 (aim 30).
- v46 (aim 30, ff overshoot 0.2): the pitch at 20 ms 2.76 -> 1.54 (TinySOL), 4.64 -> 2.64 (Iowa,
  v49). F2 ff still starts wrong (-861 cents at 20 ms in v47-v49).

### 11.2 The mf colour and the colour law (item 2)

- **Boutin et al.'s cup pressure wants more conductance.** `tb_probe9.py lip`, mouth gamma 0.58:

  | | cup h2 | cup max / min (x mouth) |
  |---|---|---|
  | Boutin B-flat 2 | -5.0 | +1.0 / -2.4 |
  | zeta 0.75 (v37-v46) | -8.6 | +0.42 / -0.40 |
  | **zeta 1.0 (v47)** | -6.5 | +0.61 / -0.84 |
  | zeta 1.6 | -2.7 | +0.96 / -4.27 |
  | Boutin F4 | -14.0 | +0.86 / -0.97 |
  | zeta 1.0, F4 | -10.5 | +0.68 / -1.23 |

  Halving the press for the grain (round 10) had taken the cup's swing to under half of Boutin's.
  At zeta 1.0 B-flat 2 mf's centroid went 452 -> 565 Hz (TinySOL 628) and its law 1.0 -> 2.0.
- **C4-B-flat 4 mf stay dark under every source knob.** At C4 / F4 / B-flat 4 mf, centroid 418 /
  486 / 491 Hz (TinySOL 707 / 686 / 665). No knob tried moved them more than 60 Hz while the note
  held: the lip's Q 3 -> 6, the press 0.65, mf gamma 1.0, zeta 1.0, the open area as h^1.5 or h^2.
  The inward mode's stiffness 4 -> 8 gave F4 mf 593 Hz, but with AIR at every cell and B-flat 2 /
  C4 mf off their note. Steepening at mf (8-12 kPa steady) brightens B-flat 2
  mf to 741 Hz but brings AIR (+11 dB) and leaves C4 at 405.
- **The open area as h^1.5 raises the law** (B-flat 2 / C4 / F4 / B-flat 4 mf 1.0 / 2.3 / 1.5 /
  1.2 -> 3.2 / 4.3 / 3.6 / 2.4; TinySOL 4.8 / 2.2 / 2.8 / 3.8). But as a version (v48) it fails
  14 listener cells and C4 ff does not sound.

### 11.3 G3 ff's click (item 3)

It is the steepening alone. At G3 ff (v49), in 100 ms frames, the mouthpiece pressure moves 1.0-1.2
x its steady peak at the attack and at the release. The steepened part moves 2.7-3.0 x, and the
sound 2.8 x at the attack and 2.3 x at the release. Lowering the ff overshoot (0.5 -> 0.2) took the
battery's attack peak from +11.8 to +4.8 dB but left the spikes. **`steep_cap`** holds the steepened
part's 20 ms peak under 1.3 x its steady median: the sound 1.4 / 1.2 x (v51; clip 79 plays at
-23 LUFS with no limiting). The cost: it also clips the steady shock's own peaks at ff (coherence
1.71 -> 2.93, level flutter 3-8 Hz 1.15 -> 1.67).

### 11.4 ff: AIR and BLUNT (item 4)

ff's AIR follows its brightness, and ff's brightness per note is a shock's onset: steep in the
wave's amplitude and different at each note. One setting gives centroids from 491 to 2414 Hz across
the seven ff cells (TinySOL 852-1036), whatever sets the steepening:

| control | F2 | B-flat 2 | D3 | G3 | C4 | F4 | B-flat 4 ff |
|---|---|---|---|---|---|---|---|
| scale 6500 x f^0.6 (v47) | 544 | 1553 | 1977 | 1071 | 491 | 934 | 972 |
| steady amplitude 20 kPa x (f/196)^-1 (`steep_pa`) | 1614 | 1794 | 2412 | 810 | 542 | 766 | 817 |
| steepest slope, path 2 x the shock distance (`steep_shock`) | 910 | 1377 | 2414 | 1626 | 579 | 1459 | 996 |
| TinySOL | 852 | 899 | 858 | 1001 | 902 | 946 | 1036 |

Three times the wall's loss or twice the steps change single cells by 2-3 x but not the spread
(loss x 3: 346-888 Hz; 24 steps: 495-1866). The cells over about 1300
Hz fail AIR. F2 / B-flat 2 ff BLUNT stays (attack peak +5.9 to +6.3 dB, takes +7.1 to +8.6).

### 11.5 The swing and the player (items 5-6)

- **The swing against Boutin's swept flow** (180 of 400 cm^3/s at B-flat 2, 0.45): the share at
  B-flat 2 is 0.12-0.13 at gain 0.1 and 0.25 at 0.2. At 0.35 it is 0.79, on another regime (cup h3
  +18 dB). At F4 it is 0.66 already at gain 0.05. 0.45 sits on the jump; not adopted.
- **The coherence was the lip's flutter** (`tb_probe6.py coh`, F2 mf / B-flat 2 pp / D3 pp):

  | | F2 mf | B-flat 2 pp | D3 pp |
  |---|---|---|---|
  | v47 | 0.89 | 0.78 | 0.78 |
  | no flutter | 0.94 | 0.89 | 0.83 |
  | no turbulence | 0.88 | 0.79 | 0.93 |
  | TinySOL | 0.98 | 0.97 | 0.95 |

  Jitter and the pressure's wander were no cause. v49 (flutter 1.4 -> 0.5, pp turbulence halved):
  coherence 3.59 -> 1.71 (Iowa 2.53 -> 1.35). But the 10-30 Hz pitch and level flutter went 1.27 /
  1.99 -> 1.98 / 2.79. v50's 0.9 on lip and bore together sat between (2.06; 1.20 / 1.70), with
  ff AIR back.
- The slow pitch wander at lip gain 1.5: 1.80 (v44) -> 1.15-1.17 (v47 on).

### 11.6 The ladder

| version | the change | TinySOL median (> 1.5) | sounds | listener sax / W2 |
|---|---|---|---|---|
| **v27** | (bit-identical) | **0.88** (6) | 21 | **0 / 0** |
| v44 | round 10's best | 1.09 (8) | 21 | 4 / 2 |
| v46 | aim 30, ff overshoot 0.2 | 1.40 (12) | 21 | 2 / 0 |
| v47 | conductance 1.0 | 1.17 (8) | 21 | 4 / 3 |
| v48 | open area as h^1.5 | 1.36 (11) | 20 | 14 / 14 |
| **v49** | (on v47) flutter 0.5, pp turbulence 0.003, steepening 5800 | **1.16** (8) | **21** | **1 / 0** |
| v50 | flutter 0.9 on lip and bore, 6200 | 1.21 (6) | 21 | 3 / 2 |
| v51 | v49 + the steepened peak held (`steep_cap` 1.3) | 1.21 (8) | 21 | 2 / 1 |

Iowa, judged once: v27 **1.09** (9), v44 1.41 (12), v49 1.33 (12).

**v49 against v44:**
- won:
  - pitch at 20 ms 2.76 -> 1.74 / 4.64 -> 2.64;
  - coherence 3.61 -> 1.71 / 2.53 -> 1.35;
  - build 1.31 -> 0.85 / 2.62 -> 2.23;
  - noise locked 1.42 -> 0.93;
  - pitch wander 1.80 -> 1.16.
- lost: odd/even 2.79 -> 3.68, brightening 2.39 -> 3.08, centroid 0.88 -> 1.33, the 10-30 Hz
  flutters.

**Against v27** it is still behind everywhere that adds up: the colour law 5.27 (2.97), the
brightening 3.08 (1.20), the 10-30 Hz flutters; only odd/even is better (3.68 against 5.37).

### 11.7 What is still to change

1. **ff's colour note by note.** It needs a source that brightens at ff by itself, so that the
   steepening works in its gentle range: the lips' closing at ff, measured (Boutin's F4 aperture
   flat-topped), or the shock's onset made gentle (the wall's loss per step, the taper's
   amplitude change, checked against a published ff mouthpiece/bell pair).
2. **C4-B-flat 4 mf too round** under every source knob: check the radiation chain from mouthpiece
   to bell at those notes against a measured transfer, since the cup pressure is near Boutin's.
3. **The colour law** (most pp and mf cells 0.2-1.7, takes 1.5-6): the area law gives it, but not
   stably.
4. **F2 ff's start** (-861 cents at 20 ms) and **BLUNT** at F2 / B-flat 2 ff.
5. **The 10-30 Hz flutters against the coherence**: a flutter that keeps the partials together
   (a common time base, not the lip's tension).
6. **The swing**: a regime that holds at Boutin's share.

### 11.8 The clips

On C: until F: has room (`C:\projects\daw-winds\w2-brass-clips-r11\`). `modelo-anterior.wav` is
the current v27 in both:

- 78 B-flat 2 mf, `modelo` = v49 (`--r11`): the start near its pitch and the brighter mf (the
  same note as 77);
- 79 G3 ff, `modelo` = v51 (`--r11b`): the click gone (the same note as 74), the ff still dark.

## 12. Round 12 (2026-12-21): the literature first, then the bell measured as a player's

The brief: read before adding knobs, size items 1-3 from published numbers. Clips 78-79 went on
the listening page first (`C:\projects\winds-archive\escucha-w2-r12\`, columns «v49 / v51 (labio
nuevo)» and «v27 (oficial)», a LEEME line, the zip rebuilt, `node --check` clean). v27 is
bit-identical (21 / 21, before and after this round's code).

### 12.1 What was read

Read in full (PDFs kept in `C:\projects\daw-winds\lit-r12\pdf\`):

- **Myers, Pyle, Gilbert & Campbell, "The influence of bore size on brassiness potential"**
  (Second Vienna Talk 2010, pp. 102-105). B = (1 / L_ec) ∫ D0 / D dx. Tenor trombone 0.70, bass
  trombone 0.70, sackbut 0.76, euphonium-class 0.37-0.48. Trombone bell cutoff about 1100 Hz;
  25 % narrower bore, about +10 % B.
- **Campbell & Myers, "The contributions of Joël Gilbert to the understanding of 'brassiness'"**
  (Forum Acusticum 2023, pp. 353-357). Gilbert & Petiot's ff trombone mouthpiece pressure is about
  +15 / -20 kPa, with a shock of about ±10 kPa at the slide's end. Enrichment E = C z(L') / (L' D_in):
  tenor trombones 5-7.
- **Beauchamp, "In search of a source/filter model for brass instruments"** (Second Vienna Talk
  2010, pp. 13-16). He measured T = P_out / P_mouthpiece per harmonic on a played trombone
  (B-flat 1 to F4, pp / mf / ff, 1.9 m on axis, anechoic), plus a swept sine.
  - Below about 1 kHz the curves are the same at every dynamic, rising about 11-15 dB per octave.
    His Table 1, B-flat 1 mf: -30 dB at 116 Hz to +6 at 812.
  - Above cutoff they part. pp falls 13-27 dB to 5 kHz; ff stays flat; at 5 kHz pp and ff are
    about 30 dB apart.
- **Kausel, Mayer & Beauchamp, JASA 149 (2021) 2698-2710.**
  - The pressure transfer as a two-port.
  - The cutoff f > 1.84 c / (2 pi b): 930 Hz for our 10.9 cm bell radius.
  - A tenor trombone's power efficiency rises from about 0.1 % at 100 Hz to about 50 % near
    cutoff.
  - Wall vibration is cited but not measured there: nothing in it explains a 100 Hz difference,
    so Kausel / Chatziioannou were not pursued.
- Also read, with nothing to size from: Soares et al., FA 2025 (a modal Blackstock model of a
  simplified trumpet); Jensen & Brambley, Inter-Noise 2025 (curved-duct nonlinear acoustics).

Not reachable:

- Hirschberg et al. 1996 (HAL behind a bot wall).
- Myers et al. JASA 2012 (core.ac.uk 403).
- The IOA proceedings: Campbell's "Why do brass instruments sound brassy", and Stevenson &
  Campbell (both 404).
- Campbell et al. ISMA 2014 (St Andrews portal 403).
- Norman, Chick, Campbell & Myers (only the catalogue record).
- Elliott & Bowsher 1982 and Braden's thesis' transfer chapter (not found open).

The summaries agree with each other; nothing here needed the owner's ear.

### 12.2 The bore and the ff pressure: right

- **Our Conn 88H's B is 0.71** from the slide's start (D0 13.9 mm, L_ec 2.94 m), against Myers
  et al.'s tenor trombone 0.70. From the leadpipe it is 0.56, from the mouthpiece throat 0.41.
- **E is 5.7** (C = 88 mm), inside Campbell & Myers' tenors' 5-7.
- **v27's B-flat 2 ff mouthpiece wave peaks at +12 / -19 kPa**, against Gilbert & Petiot's
  +15 / -20.
- v49 (the new lip) reaches +13 / -43 kPa, and -9 kPa already at pp: its loud lip blows twice
  the published pressure.

### 12.3 The bell as a player's: the transfer measured (items 1-3)

`tb_probe12.py` measures our T exactly as Beauchamp did: harmonic by harmonic, the radiated
sound over the mouthpiece pressure. Per band, relative to 0.7-1.3 kHz (his figures read by eye,
±3 dB):

| | 2-3 kHz pp / mf / ff | 4-5 kHz pp / mf / ff |
|---|---|---|
| Beauchamp (B-flat 2-F4) | -10 / +6 / +14 | -15 / -7 / +15 |
| v27, B-flat 2 | +4 / +3 / +15 | +8 / +7 / +15 |
| v27, B-flat 3 | +3 / +6 / +13 | +7 / +3 / +19 |
| v27, F4 | +8 / +9 / +9 | +7 / +11 / +22 |
| v27, B-flat 4 | +4 / +2 / +4 | +4 / +6 / +15 |
| v27's linear part alone | +6 to +8 at every note | |

- **Below cutoff v27 is right**: 10.7-12.6 dB per octave against his 11-15.
- **Above cutoff v27's bell is too generous, not too stingy.** Its linear part keeps rising to
  5 kHz where the real pp falls 15 dB.
- Its mf barely parts from pp (0-3.5 dB at 2.5 kHz against 9-17).
- At F4 and B-flat 4 the ff only parts above 3.5 kHz.

So item 2's round mf at C4-B-flat 4 is not the bell, and neither is item 1's ff colour. Under
the measured transfer the sound would get darker still.

**v52 tests that.** It uses v27's parameters (`_base`), with the linear part low-passed at
1.1 kHz (order 2) and the steepening at 0.1 / 0.5 / 0.7 per dynamic. That is `tb_probe12.py fit`'s
best: it brings the summed squared distance to his bands from 3683 to 724 over B-flat 2, F3,
B-flat 3 and F4.

- TinySOL: 1.00 (9 over 1.5) against v27's 0.88 (6).
- Listener: 1 / 1 (F2 ff BLUNT).
- Brightening soft to loud: 2.52 (v27 1.20).
- Centroids: B-flat 2 mf 410 Hz (take 628, v27 484), F4 ff 666 (take 946).
- **Rejected**, as the measurement predicted.

Two things no knob of the bell or the steepening reached:

- **mf's band shape** (his +6 at 2-3 kHz and -7 at 4-5). The steepened part comes out flat to
  5 kHz at every gain, and with the low-pass on the whole sound the ff needs 4x the steepening
  (an effective 100 kPa at B-flat 2) and still misses 2-3 kHz at B-flat 3 and F4.
- **The colour the takes have and v27 lacks.** With the bell measured right, the brightness can
  only come from **the mouthpiece pressure's own spectrum**, the lip's flow. v27's B-flat 2 mf
  mouthpiece h2 is -16 dB below h1 and h5 is -34. Beauchamp's only printed mouthpiece spectrum is
  B-flat 1 mf (the pedal, not comparable note for note); it falls 1.5 dB per harmonic.

### 12.4 Items 4-5

Not reached this round. F2 ff's start and BLUNT (v52's one failure is that BLUNT) and the
flutter depend on the lip, which 12.3 now names as where the colour is missing. They go with it.

### 12.5 The ladder

| version | the change | TinySOL median (> 1.5) | sounds | listener sax / W2 |
|---|---|---|---|---|
| **v27** | (bit-identical) | **0.88** (6) | 21 | **0 / 0** |
| v52 | v27 + the linear part's fall above cutoff, steepening 0.1 / 0.5 / 0.7 (Beauchamp's T) | 1.00 (9) | 21 | 1 / 1 |

Iowa was not judged: no version was chosen. v27 stays.

### 12.6 What is still to change

1. **The lip's mouthpiece spectrum** (the colour at every dynamic, items 1-3).
   - The measured transfer leaves no room for the bell to supply brightness above cutoff, so the
     lip's flow must make the harmonics.
   - Next: a published mouthpiece spectrum on a played tenor trombone at B-flat 2-F4, to size
     the lip's h2-h8. Candidates: Elliott, Bowsher & Watkinson 1982 (input and transfer);
     Fletcher & Tarnopolsky 1999 (the trumpet's). Neither was reachable this round.
   - Then the lip changed until v27's T measured by `tb_probe12` matches Beauchamp's and the
     output still matches TinySOL.
2. **The steepened part's spectrum**: it should rise into 2-3 kHz at mf before it reaches 4-5 kHz.
3. **F2 ff's start and BLUNT; the flutter and the swing** (round 11's items 4-6), after 1.

### 12.7 The clips

None this round. v52 is darker than v27 and further from the takes, the summaries agree, and no
candidate is worth the owner's time. The numbers from 80 stay free.

## 13. Round 13 (2026-12-21): the lip's mouthpiece spectrum

**The score.** v27 stays at **8 / 10**, the figure round 11 gave it. v27 is bit-identical (21 / 21
after this round's code), so its score cannot have moved. Round 12's "about 7.5" was a slip in the
report, not a rescore.

The brief: size the lip so that its mouthpiece harmonics 2-8 match a played trombone's at mf and
ff, on v27's bore and bell. Check the result against TinySOL with the ladder. Only then work on F2
ff's start and BLUNT, the flutter and the swing.

### 13.1 What was read

Read in full:

- **Beauchamp, "Trombone transfer functions: comparison between frequency-swept sine wave and
  human performer input"** (Archives of Acoustics 37 (4), 447-454, 2012, DOI
  10.2478/v10168-012-0056-x). PDF in `C:\projects\daw-winds\lit-r13\pdf\`.
  - T = P_out / P_mouthpiece. Below 1 kHz it is the same at every dynamic and every
    closed-position note from B-flat 1 to B-flat 4 (σ 0.6 dB). Above 1 kHz it depends on the
    level: "at 2500 Hz the mf transfer functions are more than 15 dB greater than the pp
    versions"; at 5 kHz, mf and ff are more than 20 dB apart.
  - The swept-sine T has a series of resonances "whose minima correspond to the harmonic
    frequencies which occur under performance conditions". On a played trombone, every harmonic
    of a closed-position note sits on an input-impedance peak.
  - The only mouthpiece spectra printed are **B-flat 1's** (the pedal) at pp, mf and ff (Figs.
    5-7), plus Table 1: T and the mouthpiece level at 58 k Hz, k = 1..16, for B-flat 1 mf. The
    mouthpiece spectra for B-flat 2-F4 that the brief hoped for are not in the paper.
  - Instruments: a Bach 36 with a 6½AL mouthpiece (1968); a Bach 42B0 with a Stork 5S (2000).
    Mouthpiece microphone in the cup; KM83 at 1.9 m, anechoic.
- **Fletcher & Tarnopolsky, "Blowing pressure, power, and spectrum in trumpet playing"** (JASA
  105 (2), 874-881, 1999). PDF in `C:\projects\daw-winds\lit-r13\dl-ft\`. A trumpet, read for
  shape only:
  - The mouthpiece cup's Helmholtz resonance gives the input impedance's peaks an envelope
    "that rises to a broad peak with a Q value around 5, typically at 500-1000 Hz".
  - At high levels the lip's flow has "a plateau for large lip opening … and a rather sharp
    decrease to zero as the lips close". Its spectrum is "nearly constant up to a frequency about
    n times that of the fundamental", where n is the waveform's mark/space ratio.
  - Above the bell's cutoff the extension of the spectrum comes from steepening in the bore.

Not reachable or not found:

- Beauchamp 1988, "Wind instrument transfer responses": cmp.music.illinois.edu and
  ems.music.uiuc.edu did not answer.
- acoustics-old.ippt.pan.pl: the DNS lookup failed.
- Elliott & Bowsher 1982 and Beauchamp's ICMC "brass tone synthesis by spectrum evolution
  matching": not found.
- Smyth & Scott 2011 (EURASIP): found, not read.

### 13.2 The method: the takes' mouthpiece spectrum through Beauchamp's T

His T below 1 kHz is one curve for every note and dynamic. So a take's mouthpiece harmonics are
its radiated harmonics less that curve, each relative to the fundamental:

    P_mouthpiece,real(k) = P_out,take(k) - T_Table1(k f1)

`tb_probe13.py` compares the model's mouthpiece harmonics h2..h8 below 930 Hz with that
inference, using the TinySOL take, and prints the rms difference.

- **Shape check.** The inferred B-flat 2 mf (-2 dB at 234 Hz, -14 at 468, -28 at 819) has the
  shape of Beauchamp's measured B-flat 1 mf mouthpiece (Table 1: -4 at 232, -10 at 464, -22 at
  812).
- **Using the model's own T instead is ill-conditioned.** A harmonic's T moves 10 dB as the
  harmonic slides along a bore peak. The fixed, sourced curve is used.

### 13.3 What the measurement found

**v27's mouthpiece spectrum is far too poor in harmonics** (model / inferred real, rms over h2..):

| cell | v27 h2... | real h2... | rms dB |
|---|---|---|---|
| B-flat 2 mf | -16 -17 -25 -34 -35 -47 | -2 -6 -14 -18 -22 -28 | 14.2 |
| B-flat 2 ff | | | 16.1 |
| F2 mf / ff | -24 ... | -1 ... | 22.1 / 20.9 |
| F3 mf / ff | | | 5.3 / 8.5 |
| B-flat 3 mf | -17 -15 | -10 -18 | 5.6 |
| C4 mf | | | 6.6 |
| F4 mf / ff | -27 | -15 | 11.4 / 9.2 |

At B-flat 2 the played T itself is close to Beauchamp's: model 0 +7 +12 +17 +30 +31 +34 dB
against his 0 +10 +11 +24 +26 +31 +35 (`tb_probe13.py --t`). So round 12's conclusion holds: the
missing colour is the mouthpiece spectrum, not the bell.

- **The lip's knobs do not reach it.** zeta 0.5 / 1.0, x0_rel 0.5 and area_q 1.5-3 move h2 by
  1-5 dB.
- **The flow does not account for it either.** v27's flow h2 is -12 to -14 dB, the impedance
  ratio h2/h1 -3 to -4 dB, and the lip opening is near-sinusoidal (h2 -53). On the inferred
  numbers, a real B-flat 2 mf needs a flow with h2 near -3 dB and h3 near -9: a short or skewed
  pulse. That fits Fletcher & Tarnopolsky's plateau and sharp closure.

**The cause found: the bore's low resonances are out of line with the rest.** The modal 88H's
resonances above the played one are sharp of the played note's harmonics:

- **First position:** B-flat 2's own peak (117 Hz) is 62-80 cents flat of the series that
  182, 242.5, 304.5, 365.5 and 479.5 Hz make.
- **Sixth position:** F2's peak (87 Hz) is about 150 cents flat. C3, F3, A3 and C4 sit 130-160
  cents sharp of F2's harmonics.
- **Other notes:** within -8 to +10 cents.

Beauchamp's swept-sine measurement says a real trombone has its harmonics on the peaks. So
either the 88H as built here has a fault at the low end (the estimated mouthpiece and leadpipe
split, or the bell's low-frequency reflection), or Braden's bore differs from the Bach
instruments Beauchamp measured. Not settled this round.

The played T also sits 5-7 dB above Beauchamp's at 116-350 Hz, relative to 464-928 Hz. That
counts for at most 2-3 dB of B-flat 2's h2/h1 once the bell's directivity is included.

### 13.4 Two candidates, both rejected

- **v53: the lip aimed at the series** (`lip_aim="coop"`, `coop_cents`). The lip plays where the
  sum of |Z| over the note's harmonics is largest: B-flat 2 +62 cents, other notes -8 to +10.
  - Mouthpiece rms at B-flat 2: 14.2 -> 4.3 (mf), 16.1 -> 5.6 (ff), 9.1 -> 2.4 (pp).
  - It gets there by **lowering h1** (off its own peak), not by raising the harmonics. The played
    T at h2 falls from +7 to -5 against Beauchamp's +10, and the sound goes darker: B-flat 2 pp
    and mf centroids 297 and 340 Hz, against the take's 425 and 628.
  - B-flat 2 ff loses its attack peak (BLUNT) and gains AIR.
  - F2 is unchanged: a 154-cent move lies outside the search range.
- **v54: the bore's resonances moved to the note's series** (`mode_align`, `aligned_voice`). The
  lip stays on its own peak as in v27. This is a stand-in for the bore fault in 13.3, not a
  measurement.
  - Mouthpiece rms: F2 mf 22.1 -> 11.8; B-flat 2 mf 14.2 -> 7.1.
  - B-flat 2 mf centroid 624 Hz (take 628, v27 484).
  - TinySOL median 0.84, the best so far: odd/even 5.37 -> 4.48, slope change 1.82 -> 1.10.
    Frequency coherence gets worse, 2.64 -> 3.81.
  - It fails the listener:
    - F2 ff jumps to its octave (its h2 is now on a peak).
    - B-flat 2 mf and ff show GRAIN. The steepened part's level moves 0.42 dB at 2-20 Hz
      (v27 0.32), and its share of the sound grows. With the steepening off, the cell passes.
  - Half the move (`mode_align=0.5`) keeps F2 ff on its note, but B-flat 2 ff's GRAIN stays. It
    stays at 0.3 too, and with the steepening reduced to p_ref 3500-4500.

Under rule I neither version can be made official: both add listener failures. **v27 stays
official.** Iowa was not judged, because no version was chosen.

### 13.5 The ladder

| version | the change | TinySOL median (> 1.5) | sounds | listener sax / W2 |
|---|---|---|---|---|
| **v27** | (bit-identical) | **0.88** (6) | 21 | **0 / 0** |
| v53 | v27 + the lip aimed where the harmonics sit on the bore's peaks | 0.87 (6) | 21 | 4 / 5 (B-flat 2: AIR, BLUNT; F2 ff BLUNT at the sax's gate) |
| v54 | v27 + the resonances above the note moved onto its series | 0.84 (6) | 20 | 4 / 4 (F2 ff octave; B-flat 2 GRAIN) |

### 13.6 What is still to change

1. **The low resonances' alignment, found at its source.**
   - Find why the 88H's second resonance is 60-150 cents out of line. Candidates: the
     mouthpiece and leadpipe split that round 5 estimated, the bell's low end, the slide's
     U-bend.
   - Check it against a measured trombone input impedance, if one can be found. Braden's thesis
     may hold the 88H's; this round did not check.
   - With the bore right, v54's gains should come without a stand-in. F2 ff's octave jump and
     B-flat 2's GRAIN then need the lip and the steepening re-sized on that bore.
2. **The lip's flow shape.** Even aligned, B-flat 2's mouthpiece h2 is -12 dB against -2. The
   flow needs Fletcher & Tarnopolsky's plateau and sharp closure: h2 near -3 dB, h3 near -9. No
   knob of the present lip makes it.
3. **The steepened part's band shape at mf** (2-3 kHz before 4-5 kHz). Not reached; it follows 1-2.
4. **F2 ff's start and BLUNT; the flutter and the swing.** F2 is the note the alignment moves
   most (154 cents), so it waits for 1.

### 13.7 The clips

None this round. Both candidates fail the listener on plain faults: an octave jump, a darker
B-flat 2, grain. Neither is worth the owner's time until 13.6 item 1 is done. The numbers from 80
stay free.

## 14. Round 14 (2026-12-21): the flat second resonance is the 88H's own; the slide was the fault

**The score: v27 stays at 8 / 10** (bit-identical, 21 / 21 after this round's code). No rescore: v27 is unchanged, and no new version was made official.

The brief: find why the bore's second resonance sits 60-150 cents out of line with the higher
ones, looking first for a measured input impedance; test the three suspects (the mouthpiece and
leadpipe split, the bell's low end, the slide's position lengths) one at a time; fix it at the
source, without round 13's `mode_align`; then re-size the lip and the steepening on the corrected
bore, with v54's gains as the target and F2 ff on its note; then the flow's plateau and closure.

### 14.1 What was read

Read (PDFs kept in `C:\projects\daw-winds\lit-r14\`):

- **Braden, "Bore optimisation and impedance modelling of brass musical instruments"** (PhD
  thesis, University of Edinburgh, 2006; the Edinburgh acoustics group's copy). The bore this
  model has followed since round 5 is his table 5.1, and his Conn 88H is the instrument he
  measured. Read: chapter 5's template (table 5.1), chapter 7 (BIAS measurements, EFP), chapter 8
  (theory against experiment), chapter 9.3 (experiment VII, "tuning peak 2"), appendix E.
  - Fig. 8.4, the 88H's equivalent fundamental pitch, slide in, F = 58.3 Hz, measured with BIAS
    (±5 cents) and calculated from the bore (read by eye, ±3 cents): peaks 2-8 measured **-53,
    +6, +10, +44, +28, +25, +34**; calculated (11 modes) -68, +5, +1, +9, +21, +8, 0.
  - Section 7.2.1 (Rath R10, R4, R9): "For each trombone the second peak is rather flat; markedly
    less so for the bass trombone." Higher peaks are "tuned to a progressively sharper equivalent
    fundamental"; "inharmonicity of this kind is a desirable feature contributing to the
    characteristic sound of the trombone, and particularly the large-bore trombone."
  - Section 9.3.1: the 88H's calculated peak 2 at **112.0 Hz**; moving it to 115.0 Hz (+45 cents)
    is a design change (a modified bore), "expected … [to] significantly improve [the] lower
    range". "It is this fourth resonance which is generally used by musicians to tune" (7.1).
- **Myers, "Characterization and taxonomy of historic brass musical instruments from an
  acoustical standpoint"** (PhD thesis, Edinburgh 1998), section 4.2 and Fig. 4.4: a 1794
  Huschauer tenor's effective cone lengths per peak, slide in and slide out 500 mm. Its peak 2 is
  about 184 cents flat of peak 4 slide in, 166 slide out. "The effect of extending the slide on
  the trombone is pronounced."
- **Meek, "Computational impedance generation and bore optimisation for Matlab"** (MSc,
  Edinburgh 2012): BIAS against computed peaks (a cylinder within 20 cents; a natural trumpet
  13-71 cents, its peak 2 flat). No trombone data.
- **Harrison et al., "An articulated brass instrument synthesis"** (CMJ 2015): skimmed; no
  measured trombone impedance.

Not searched once Braden's measured 88H answered the question: Pyle on the slide, Chick et al.,
the Kausel / Bertsch BIAS papers. core.ac.uk's copy of Braden refused (403); the Edinburgh
acoustics group's own copy downloaded.

### 14.2 The three suspects, and what the fault was

`tb_probe14.py efp`: the model's peaks against Braden's, relative to peak 4 (cents), first
position at his slide length:

| peaks 2..8 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|
| Braden measured (BIAS) | -63 | -4 | 0 | +34 | +18 | +15 | +24 |
| Braden calculated | -69 | +4 | 0 | +8 | +20 | +7 | -1 |
| this model | **-70** | +1 | 0 | +8 | +11 | -8 | -18 |

The model's second peak is within 1 cent of Braden's calculation from the same bore and 7 cents
of his measurement. **The flat second resonance is the Conn 88H's own, measured.** The model's
absolute pitch is 38 cents above his calculation (peak 2 114.5 Hz against 112.0); the slide
absorbs that.

The suspects, one at a time (`tb_probe14.py suspects`, peak 2 / 3 / 5 re peak 4):

- **Mouthpiece and leadpipe split** (Braden's element 1 is a measured list not printed; round 5's
  split is an estimate): backbore 5.0-8.5 cm, its end 4.5-6.0 mm: peak 2 -66 to -75. Cup 2-9 cm3:
  -73 to -49 (9 cm3 is no tenor cup). Not the fault.
- **The bell's low end**: the first two Bessel sections' flare 0.7-1.6, the last two 0.35-1.4:
  peak 2 -67 to -70. The bell's throat radius 10.0-11.5 mm: -74 to -56. Not the fault.
- **The slide.** The fault. Since round 3 `slide_for` gave every note its own slide length, the
  one that puts the note's own resonance on the note. A trombonist does not: B-flat 2, F3,
  B-flat 3, D4, F4 and B-flat 4 are all first position, one slide length, tuned by the fourth
  resonance (Braden). In the model B-flat 2's slide was 1.350 m and B-flat 3's 1.457: 11 cm, about
  70 cents. So B-flat 2 played on its own peak with every harmonic off its peak. On a real 88H in
  first position B-flat 2 sounds about 60 cents above its own resonance. The harmonics on peaks
  4, 6 and 8 hold it there (Beauchamp 2012: the played harmonics sit on the peaks).

**The positions** (`position_len`, `tb_probe14.py positions`): the slide length that tunes peak 4
to B-flat 3 a semitone lower per position. They come out 8.8, 17.7, 27.7, 37.9, 48.2 and 59.7 cm
out per side, near a tenor's slide marks. Peak 2 re peak 4 by position: -76, -97, -121, -138,
-157, **-177** (sixth: F2), -188. Myers' Huschauer shows the same order slide out (-166).

**Where the notes then sound** (`coop_cents` on each position's bore, the regime where the
note's harmonics sit on the peaks): within **-15 to +16 cents** of every note, with no slide moved.
That includes F2, whose own resonance is 173 cents under it, and B-flat 2, 77 under. No note
needs a slide of its own. The cooperative regime on the trombone's real positions is the note.

### 14.3 The model on the trombone's positions

- **`voice(..., slide="position")`**: every note's bore is its position's.
- **`lip_aim="coop"`**: the lip is set at the regime where the note's harmonics sit on the peaks,
  in cents above its own resonance.
- **`slide_rebuild`**: the slide's last small move rebuilds the bore (modes, radiation, forward
  wave) at the moved length. It no longer scales the modes under a fixed radiation filter.
- **`lip_aim_cap`**: the lip goes no further above its own resonance than this; the slide does
  the rest.
- At a position the first sound is accepted at its own pitch. F2 starts on its own resonance, 120
  cents flat, and the lip walks it up.

**Round 13's v53, explained.** v53 aimed the lip at the same regime on per-note slides and went
darker. The slide's scale moved the modes 62 cents down at B-flat 2 under an unmoved radiation
filter: h1 sat on the radiation's peak, the harmonics off theirs. Its played T at h2 was -5
against Beauchamp's +10. On the position bore, with the lip at the regime and the slide hardly
moving, the played T is Beauchamp's: 0 +8 +14 +17 +27 +30 +35 against his 0 +10 +11 +24 +26 +31
+35. This is an inference from the two results. The two filters were not compared directly.

**B-flat 2 on its real position** (`tb_probe13.py`, v27's lip, nothing else changed):

| B-flat 2 mf | mouthpiece h2..h7 | output h2..h7 re h1 | mouthpiece rms |
|---|---|---|---|
| TinySOL (inferred / measured) | -2 -6 -14 -18 -22 -28 | +7 +5 +10 +8 +8 +6 | |
| v27 (its own slide) | -16 -17 -25 -34 -35 -47 | -9 -5 -9 -4 -4 -13 | 14.2 |
| position, lip at the note | -2 -9 -16 -23 -29 -39 | +6 +5 +1 +3 +1 -4 | 5.5 |
| position, lip at the regime (v55) | -1 -8 -16 -22 -29 -36 | | 4.3 |

B-flat 2 ff: 16.1 -> 6.8. **Item 3's target** (B-flat 2 mf mouthpiece h2 near -3 dB, h3 near -9)
is met with v27's lip: -1 and -8. No new contact or closure law was needed, so none was added.

### 14.4 Re-sizing on the corrected bore, and the ladder

| version | the change | TinySOL median (> 1.5) | listener sax / W2 |
|---|---|---|---|
| **v27** | (bit-identical) | **0.88** (6) | **0 / 0** |
| v55 | positions + the lip at the regime | 0.92 (7) | 9 / 11 (F2 every dynamic; B-flat 2 ff) |
| v56 | v55 + slide rebuild, aim cap 60, steepening 0.7 at ff, wander 2.5 c | 0.95 (6) | 4 / 3 |
| v57 | v56 with the wander back at 4.5 c on lip and bore, steepening per note | 1.11 (6) | 4 / 4 |
| v58 | v56 with v27's wander, steepening per note | 1.14 (5) | 4 / 5 |

- **v55 has the best colour and coherence so far, and fails the listener.**
  - Frequency coherence 2.64 -> **0.98**; partials 2-5 after the fundamental 1.77 -> **0.85**.
  - Brightening soft to loud 1.20 -> 2.20; odd/even 5.37 -> 6.76.
  - F2 fails at every dynamic. Its lip sat on the edge of its C3 regime: lip scale 1.16 sounds
    -18 cents, 1.18 jumps +409. It started there (pitch at 20 ms +278 cents at mf), AIR and
    BLUNT at ff.
  - B-flat 2 ff is too bright (1346 Hz, take 899) and fails AIR.
- **Probes on v55** (`tb_probe9.py look`):
  - The aim capped at 80 cents puts F2 mf right (528 Hz, take 609) and F2 ff (1052) with AIR
    only.
  - The steepening at ff 0.5 / 0.7 takes B-flat 2 ff to 687 / 841 Hz and removes the AIR.
  - The cap at 60 gives B-flat 2 ff back its attack peak (+6.6 dB).
  - B-flat 2 ff's **GRAIN** stays. It is a deterministic 2.5 Hz level motion, 0.27 dB at 2-20 Hz
    (takes at most 0.15): 0.25 with the noise and flutter off, 0.15 with the slow pitch wander
    off. Off its own peak, the lip's wander moves the level as well as the pitch.
- **v56** brings the failures from 9 / 11 to 4 / 3, but:
  - the wander at 2.5 cents takes frequency coherence 0.98 -> 3.43;
  - 0.7 at every ff takes the soft-to-loud slope change to 4.61 (B-flat 4 ff dark).
- **v57**'s wander on lip and bore churns, 0.86 -> 6.47, as round 10 found.
- **v58** keeps v27's wander. Its level flutter rises (3-8 Hz 1.42, 8-20 Hz 1.39), and B-flat 2
  ff's GRAIN is 0.42 dB.

No version beats v27 on TinySOL with no more listener failures, so under rule I **v27 stays**.
Iowa was not judged. **No clips**: the summaries agree, and every candidate fails on F2's and
B-flat 2's starts and grain.

### 14.5 What is still to change

1. **F2 and B-flat 2 at their regime, steady.**
   - Off their own peaks, the lip's slow wander moves the level. On the real instrument the takes'
     level stays within 0.15 dB.
   - Next: the lip's own response there, where the regime is held by harmonics 2-4 (its damping,
     its second mode's place), not the wander's size. The wander's size is what the coherence
     needs.
2. **The starts on the new regime.**
   - B-flat 2 pp-mf have no attack peak (-0.4 dB; takes +2.7 to +4.3).
   - F2 ff peaks +5.5 (takes +8.4).
   - The overshoot at ff 1.2 gives F2 ff +7.2, but starts B-flat 2 ff in another regime (+290
     cents at 20 ms).
3. **The steepening per note** on the new bore. The exponent 0.68 on the note's frequency was
   one guess. Size it on TinySOL's ff centroids: B-flat 2 899, F2 852, B-flat 4 1036 Hz.
4. **The steepened part's shape at mf** (2-3 kHz before 4-5 kHz): not reached.
5. **The slide's absolute pitch.** The model is 38 cents above Braden's calculated 88H. The
   positions absorb it, but the speed of sound or the mouthpiece's length is worth checking.

## 15. Round 15 (2026-12-21): the position bore made steady, its steepening sized, its starts

Built on round 14's position bore throughout; no per-note slide. Probes: `tb_probe15.py grain`
(the listener's grain, slow pitch wander, attack peak, pitch at 20 ms, centroid and gates on
fresh 2.5 s renders) and `tb_probe15.py steep` (the steepening gain per note that meets the
TinySOL take's centroid, and the power law through those gains).

### 15.1 What was read

- **Boutin, Fletcher, Smith & Wolfe, "Lip motion, the playing frequency of the trombone and the
  upstream and downstream impedances" (SMAC 2013, UNSW reprint `SMACtrombone.pdf`).** A Yamaha
  YBL-321 in first position (valve off, 11.6 cm3 cup): peaks 2 / 3 / 4 at 113.0-113.9,
  170.9-172.1 and 227.7-229.4 Hz, so peak 2 sits about 13 cents under half of peak 4 (the 88H
  measured -63, Braden). B-flat 2 was played at 115.7 Hz, about 33 cents above its peak;
  B-flat 3 at 227.4, at its peak. Every measurement was in first position.
- **Braden 2006**, again: the mouthpiece changes the peaks' heights but leaves peak 2's
  alignment "largely unaffected" (section 7.2.2); impedances were measured "only with the slide
  closed in first position" (section 6). Appendix D gives Keefe's speed of sound.
- **Not reachable:** the numbers in Campbell et al. 2021's first- and seventh-position input
  impedance of a tenor trombone (Acoustics Today, Summer 2021, Fig. 10, shows the figure only).
  No measured peak 2 for a long position was found, so the model's -177 cents at sixth
  position (section 14.3) is still unverified.

### 15.2 Item 1: F2 and B-flat 2 steady at their regime

**B-flat 2 ff's GRAIN came from round 14's aim cap and slide rebuild, not the lip.**

| B-flat 2 ff (takes: grain at most 0.15 dB) | grain dB |
|---|---|
| v27 | 0.26 (passes) |
| v58 (rebuild, cap 60) | 0.42 GRAIN |
| v58 with no rebuild, cap 60 | 0.41 GRAIN |
| v58 with no rebuild, cap 500 | 0.30 |
| v55 (neither) | 0.27 (passes) |
| v55, pressure wander off | 0.08 |
| v55, lip wander off | 0.26 |

What is left on v55 is the breath's pressure wander, as on v27. The lip's response (Q of
mode 1 at 2 / 4 / 5, mode 2 at 1.3 / 1.4 / 1.6, its Q at 1.5 / 5, mode 1 at 0.75 / 0.9) moved B-flat
2 ff's grain between 0.26 and 0.52 and never under v55's.

**F2 is held by its upper peaks and moves with the lip's wander.** At sixth position its second
peak is 177 cents under the note; harmonics 2-4 sit on peaks 4, 6 and 8.

- At ff the lip's wander makes the grain: 0.45 dB, 0.25 with the lip's wander off, unchanged
  with the pressure's off.
- The lip's wander through `lip_gain` 3 gives F2 a slow pitch wander (0.3-2 Hz) of 2.3 cents at
  ff and 3.1 at mf. The takes: 0.3-3.3 at ff, 0.0-2.4 at mf.
- `lip_gain` 1.5 at ff: wander 1.2 c, grain 0.26 dB, AIR gone. At mf the same gain made the
  tuning read the note at C3 and move the slide 7 semitones (a new `slide_guard` stops the slide
  following a reading more than 150 cents off at a position).
- The lip's response did not help F2. Every mode-2 place or Q that lowered its grain left the
  lip short of the regime (-58 to -90 cents) and the slide 80-120 cents up, which is round 14's
  per-note slide again.

### 15.3 Item 2: the ff steepening per note

`tb_probe15.py steep v55`, gains 0.4 / 0.7 / 1.0 / 1.5 / 2.5 at ff, and the gain that meets
each TinySOL take:

| note | F2 | B-flat 2 | D3 | G3 | C4 | F4 | B-flat 4 |
|---|---|---|---|---|---|---|---|
| take's centroid (Hz) | 852 | 899 | 858 | 1001 | 902 | 946 | 1036 |
| v55 at 1.0 | 663 | 1360 | 1074 | 749 | 731 | 1029 | 958 |
| gain that meets it | 1.26 | 0.73 | 0.81 | 1.16 | 1.50 | 0.79 | 1.10 |

**The fit: gain = 1.02 x (f / 196)^0.04**, residuals +2.2 -2.7 -1.9 +1.2 +3.3 -2.4 +0.3 dB.

- On the positions the steepening needs **no law per note**: v55's own scale is the fit.
- Round 12's exponent 0.68 was the per-note slide's.
- The scatter (plus or minus 3 dB of gain, alternating note to note) has no smooth shape. The
  centroid climbs steeply in the gain where the wave starts to shock (B-flat 2: 831 Hz at 0.7,
  1360 at 1.0), so a small change in a note's forward wave moves its brightness a lot.
- `steep_gain_exp` now takes a dict per dynamic as well.

### 15.4 Item 3: the starts

- `aim_course` (the lip set c0 cents off its aim at the release, gliding in over `ms`):
  - -150 / -80 cents over 30 ms, -150 over 60: F2 mf still starts +277 to +360 cents at 20 ms;
    F2 ff's peak -3.0 to -1.2 dB; B-flat 2 ff unchanged.
  - Not adopted.
- The overshoot on F2 ff (v55's 0.5):

  | overshoot | attack peak | result |
  |---|---|---|
  | 0 | -5.8 | |
  | 1.5 | 0.0 | |
  | 2.0 | +1.6 | |
  | **2.5** | **+8.7** (takes +8.4) | ATTACK and BLUNT gone |
  | 3.5 | +19.0 | |

  It is given as `low_notes` (below 100 Hz, the long positions' partial-2 notes), so B-flat 2 ff
  keeps 0.5 and its regime.
- B-flat 2 ff's own start (+0.7 dB; takes +7.1) is not fixed:
  - overshoot 0.8 gives +1.9;
  - 1.0 with the aim 60 cents low over 30 ms gives +5.3, with GRAIN 0.35.

### 15.5 Item 4: the absolute pitch

The model is 38 cents above Braden's calculated 88H (112.0 Hz) and 21 above his measured peak 2
(113.1 Hz).

- **The speed of sound is not the cause.** Keefe's formula (Braden appendix D) gives
  c = 347.23 (1 + 0.001166 (T - 26.85)) m/s = 344.5 m/s at 20 C; the model's 343.0 is 7.5
  cents low, the wrong way.
- **The length:** Braden's template totals 271.9 cm, the model's tube 271.0 cm plus a lumped
  4.3 cm3 cup (his element 1, mouthpiece and lead-pipe, is 26.145 cm; the model's tube there
  25.25 cm). That 0.9 cm is about +6 cents.
- **The rest (about 15-30 cents)** is most likely the plane-wave modal bore against his
  multimodal calculation (his Figs. 8.1-8.2: the higher modes lower the peaks). That is an
  inference, not measured here.
- The mouthpiece does not move peak 2's alignment (Braden 7.2.2), and the positions are tuned
  on peak 4, which absorbs the offset. **No change.**

### 15.6 Item 5: the steepened part at mf

`tb_probe15.py steep v55 ... mf`: at mf the steepening at gain 1.0 or under barely acts.

| note | gain 0.7 | gain 1.0 | gain 4.0 | take |
|---|---|---|---|---|
| G3 | 549 | 552 | 1032 | 492 |
| F4 | 766 | 784 | 2303 | 686 |
| F2 | 289 | 290 | 273 | 609 |
| B-flat 2 | 427 | 432 | 625 | 628 |

- The mf colour on the positions is the lip's, with a register tilt: F2 and B-flat 2 dark, G3 to
  B-flat 4 slightly bright.
- The steepened part's own shape is not what is left at mf.

### 15.7 The ladder

| version | the change | TinySOL median (> 1.5) | listener sax / W2 |
|---|---|---|---|
| **v27** | (bit-identical) | **0.88** (6) | **0 / 0** |
| v55 | round 14 | 0.92 (7) | 9 / 11 |
| v59 | v55 + F2's lip wander at half at ff, its ff overshoot 2.5, the slide guard | 0.99 (6) | 5 / 6 |

- **v59 keeps v55's gains:** frequency coherence 0.98, partials 2-5 1.00.
- **v59 trades:**
  - pitch at 20 ms 1.05 -> 1.50;
  - churn 0.86 -> 1.46;
  - pitch wander power 0.69 -> 1.29;
  - odd/even 6.76;
  - brightening soft to loud 2.20.
- **Its failures:**
  - F2 mf and pp: AIR 0.2-1 kHz, i.e. dark, the noise showing between weak harmonics (centroid 246-329 Hz; takes 462-609);
  - B-flat 2 ff: AIR 4-8 kHz, bright (1346 Hz; take 899) and BLUNT (+0.7 dB).
- **F2 ff passes every gate.**

No version beats v27 on TinySOL with no more listener failures, so under rule I **v27 stays**.
Iowa was not judged. **No clips**: the summaries agree.

### 15.8 What is still to change

1. **B-flat 2 ff.**
   - Steepening 0.73 at that note alone clears its AIR (866 Hz).
   - No smooth law gives it, and a table per note would be sized on the same seven takes it is
     judged on.
   - Its attack peak needs a start that does not lift it into the next regime.
2. **F2 pp-mf dark.** The steepening cannot reach it at mf, so the lip's spectrum at a regime
   held by peaks 4-8 is what to look at.
3. **The sixth position's peak 2.** The model's -177 cents is not verified; a measured long
   position would settle whether F2's weak regime is the instrument's or the model's.
4. **The slow pitch wander** on B-flat 2 ff is 5.6 c (takes 0.9-1.5), on v55 as on v59 (cause not
   probed).
   Sizing the lip's wander per note on the takes' slow wander is the next measure for item 1.

## 16. Round 16 (2026-12-21): the player fitted note by note

The coordinator changed the method: no more global laws. The new lip on the position bore
(v55) takes a table of player parameters per note (`note_table`), fitted cell by cell on the
TinySOL take's own features and interpolated between the seven notes by a monotone cubic
(PCHIP), as Halitus's breath table is. `tb_fit16.py fit` sweeps one knot and interpolates the
value that meets the take; `look` reads a cell's take and the model's centroid, grain, slow
pitch wander (0.3-2 Hz), attack peak, pitch at 20 ms, odd/even and the listener's gates.

### 16.1 B-flat 2 ff (the first cell, as asked)

| knot | swept | the take (TinySOL) | fitted | result |
|---|---|---|---|---|
| steepening | 0.60 / 0.73 / 0.85 | centroid 899 Hz | 0.75, then 0.72 after the others | 896 Hz |
| lip wander (`lip_gain`) | 0 / 0.25 / 0.5 / 1 / 2 / 3 | slow wander 0.9 c (takes 0.9-1.5) | 0.5 | 1.5-2.3 c; under 1.3 c is out of reach: the rest of the wander is not the lip's |
| pressure wander (`fluct_gamma`) | 0.005 / 0.012 / 0.025 | grain 0.07 dB | 0.006 | 0.08-0.09 dB |
| overshoot | 0.5 / 0.8 / 1.2 / 1.6 / 2.0 / 2.5 | attack peak +7.6 dB | 2.2 | +7.6 dB, pitch at 20 ms +86 to +110 cents (stays in its regime) |

With its pressure wander fitted, B-flat 2 ff takes an overshoot of 2.2 and stays in its regime;
round 14's jump at 1.2 was on v55 with the full pressure wander. Every gate passes.

### 16.2 F2

- **mf.** The colour does not follow the steepening at mf (round 15). The press (`x0_rel` 0.6 /
  1.1) and the opening's scale (`area_h`, no effect) do not help. The blowing pressure does:

  | `gamma` mf | centroid (take 609) | attack peak (take +7.6) | gates |
  |---|---|---|---|
  | 0.75 | 306 | +24.5 | AIR |
  | 1.3 | 348 | +8.2 | ok |
  | 1.6 | 400 | +3.0 | BLUNT |
  | 2.0 | 571 | -1.6 | AIR / BLUNT |

  F2 mf was played just over its threshold (an attack peak 24 dB over a weak steady tone).
  Fitted on the attack peak: 1.3. It is still dark (349 Hz).
- **pp.** The AIR was the turbulence (`noise` 0.006 clears it). The lip wander was fitted at
  0.5 on the take's 0.4 c. The lip stays 70 cents short of its aim there and the slide moves
  +106 cents (open).
- **ff.** Steepening 1.0. From 1.1 to 1.6 brightens it towards the take (741-1057 Hz, take 852),
  but fires AIR and PITCH. Round 15's lip wander (1.5) and overshoot (2.5) stay.

### 16.3 The other notes

- **mf steepening:**
  - B-flat 2 mf: 4.0 meets 628 Hz but fires AIR, so 3.0 (508 Hz).
  - D3 mf: 2.3 (614 Hz, take 620).
- **pp pressure:**
  - The high notes are too bright at pp, and the steepening cannot darken them.
  - `gamma` pp 0.25 at G3-B-flat 4: F4 pp meets its take (555 Hz, take 557); G3 / C4 / B-flat 4 come
    closer (422 / 531 / 570; takes 341 / 486 / 538).
- **High notes' overshoot:**
  - C4-B-flat 4 struck harder than their takes, at mf and ff: +3 to +7 dB, against takes of -2.5
    to +3.6.
  - Overshoot 0 brings them to +1 to +4 dB and no lower.
  - At B-flat 4 mf it moves the pitch at 20 ms from +18 to +153 cents (take -53), so that cell
    keeps 0.6.
- **Odd/even** (the worst feature) is beyond the table's reach.
  - The model has +3 to +11 dB at C4-B-flat 4 against takes of -1 to -18.
  - C4 mf's press (`x0_rel` 0.95-1.1) moves it only 9 -> 6 dB; 1.2 breaks the note.
  - The pressure at pp moves it a few dB.

The table (v62):

| knot | dynamic | F2 | B-flat 2 | D3 | G3 | C4 | F4 | B-flat 4 |
|---|---|---|---|---|---|---|---|---|
| `lip_gain` | pp / mf / ff | 0.5 / 2.5 / 1.5 | 3 / 3 / 0.5 | 3 | 3 | 3 | 3 | 3 |
| `noise` | pp | 0.006 | 0.012 | 0.012 | 0.012 | 0.012 | 0.012 | 0.012 |
| `fluct_gamma` | ff | 0.025 | 0.006 | 0.025 | 0.025 | 0.025 | 0.025 | 0.025 |
| `overshoot` | mf | 1.2 | 1.2 | 1.2 | 1.2 | 0 | 0 | 0.6 |
| `overshoot` | ff | 2.5 | 2.2 | 0.5 | 0.5 | 0.1 | 0 | 0.25 |
| `gamma` | pp | 0.45 | 0.45 | 0.45 | 0.25 | 0.25 | 0.25 | 0.25 |
| `gamma` | mf | 1.3 | 0.75 | 0.75 | 0.75 | 0.75 | 0.75 | 0.75 |
| `steep_gain` | mf | 1.0 | 3.0 | 2.3 | 1.0 | 1.0 | 1.0 | 1.0 |
| `steep_gain` | ff | 1.0 | 0.72 | 0.81 | 1.16 | 1.50 | 0.79 | 1.10 |

(D3-B-flat 4's ff steepening is round 15's fit on v55, not refitted on the table.)

### 16.4 The ladder

| version | the change | TinySOL median (> 1.5) | Iowa median (> 1.5) | listener sax / W2 |
|---|---|---|---|---|
| **v27** | (bit-identical) | **0.88** (6) | **1.09** (9) | **0 / 0** |
| v60 | v55 + B-flat 2 ff and F2 fitted, the ff steepening per note | 0.88 (6) | - | 0 / 0 |
| v62 | v60 + the mf steepening, the pp pressure, the high notes' overshoot | 0.89 (**5**) | 1.29 (**7**) | 0 / 0 |

- **The first new-lip versions with no listener failure.**
- **v62 against v27 on TinySOL:**
  - better: frequency coherence 0.98 (2.64), harmonic centroid 0.49 (0.87), partials 2-5
    0.85 (1.77), brightening 1.11 (1.20), slope change 1.67 (1.82);
  - worse: odd/even 6.76 (5.37), pitch at 20 ms 1.58 (1.05), churn 1.03 (0.86), pitch wander
    1.04 (0.69).
- **On Iowa (judged once):**
  - better: coherence 1.04 (1.84), partials 2-5 1.92 (2.62);
  - worse: colour law 2.64 (1.81), crest factor 2.06 (1.46), harmonic centroid 1.42 (1.20).
  - The centroid's gain on TinySOL that turns into a loss on Iowa is the table fitting one
    set's takes.

**Rule I:** v62 has no more listener failures. Its features far off are fewer on both sets
(5 / 6, 7 / 9), but its median is worse on both (0.89 / 0.88, 1.29 / 1.09). The summaries
disagree, so **it goes to the owner's ear**: clips 80-82 on the C: page (v62 against v27, the
Iowa take as the real one). **v27 stays official until he has listened.**

### 16.5 What is still to change

1. **Odd/even** at C4-B-flat 4 (model +3 to +11 dB, takes -1 to -18). No table knot reaches it.
   It is the lip's waveform (how far it shuts each cycle), the next thing to measure.
2. **Iowa's colour law and centroid.** A table fitted on one set's seven takes moves the other
   set the wrong way. Fitting on both sets' mean, or on the TinySOL take's neighbours too, would
   be less tied to one player.
3. **F2 mf dark** (349 Hz, take 609). The pressure that brightens it kills its attack.
4. **The pitch 20 ms into the note** (1.58): F2 still starts +220 to +250 cents high at mf and ff.
5. **The ff steepening at D3-B-flat 4**, refitted on the table rather than on v55.

## 17. Round 17 (2026-12-21): the table refitted on neighbours, the lips opened

The order was the coordinator's: (1) the table's overfit; (2) odd/even at C4-B-flat 4 from the
lip's closure; (3) F2's sharp start; (4) the ff steepening at D3-B-flat 4 refitted on the table;
(5) F2 mf's colour.

`tb_fit16.py` gained two things:

- **`--nb`:** the target becomes the median of the TinySOL take and its TinySOL neighbours a
  semitone either side, at the same dynamic.
  - The "pair" take the listener uses is Iowa's, and Iowa is the held-out set, so it stays out
    of the fit.
  - Neighbour targets differ from one take's: for example B-flat 2 ff 848 Hz (one take 899), C4 mf
    671 (707), F2 mf 581 (609).
- **`shut`:** the lip's closed share of each cycle.

### 17.1 Odd/even: the lips shut half the cycle (item 2)

The lip on v62 is shut **0.48-0.50** of every cycle at every cell, as v27's was (section 8.3).
Boutin et al. 2015 measured **0.10 at B-flat 2 and 0.06 at F4** (mp; section 8.1).

The rest opening (`x0`, the press off: `x0_rel` 0) opens it, at C4 mf:

| rest opening | shut | odd/even (neighbours -1.1 dB) | centroid (671) | attack peak (+2.0) |
|---|---|---|---|---|
| v62 (pressed) | 0.49 | +10.0 | 671 | +1.1 |
| 2 | 0.37 | +0.6 | 619 | +1.8 |
| 5 | 0.32 | -6.9 | 618 | +2.3 |
| **10** | **0.23** | **-0.3** | **684** | **+2.0** |
| 20 / 30 | 0 | - | - | the lip stops |

- **Boutin's 6-10 % is out of this lip's reach.** Past a rest opening of about 15 at C4 mf the
  lips stop. The smallest closed share that still plays is about 0.2, so the closure was sized
  to the takes' odd/even within that range.

Fitted per cell (`x0` knots, press off at C4-B-flat 4):

| cell | knot (x0) | closed share | odd/even model / take |
|---|---|---|---|
| C4 mf | 10 | 0.23 | -0.3 / -1.1 |
| C4 ff | 2 | 0.40 | -0.6 / -0.3 |
| F4 pp | 2 | 0.30 | -8.7 / -15.8 |
| F4 mf | 5 | 0.30-0.34 | -4.4 / -8.2 |
| F4 ff | 10 | 0.33 | -6.3 / -3.9 |
| B-flat 4 pp | 2.9 | 0.17 | -12.5 / -12.7 |
| B-flat 4 mf | 5 | 0.27-0.32 | -7.3 / -7.7 |
| B-flat 4 ff | 10 | 0.30 | -8.4 / -4.2 |

C4 pp keeps the press: open, it either stops or overshoots the odd/even.

- **Opening the lips brightens them:** F4 mf 790 -> 904 Hz, B-flat 4 ff to 1887. The colour was
  refitted afterwards:
  - **ff:** with the steepening (C4 1.1, F4 0.5, B-flat 4 0.3).
  - **mf and pp:** with the lip channel's conductance `zeta`, which darkens where the
    steepening cannot. F4 mf 0.13 (668 Hz, take 677; pitch at 20 ms -32 cents, take -30),
    B-flat 4 mf 0.12, F4 pp 0.18.
- **Odd/even falls from 6.76 to 2.37 on TinySOL, and on Iowa (held out) from 6.14 to 2.31.**
  v27 has 5.37 / 4.26. It is the first time this feature has moved, and it moves on both sets.
- **The open lip costs steadiness:**
  - level flutter 3-8 Hz 0.89 -> 1.44;
  - churn 1.03 -> 1.36;
  - frequency coherence 0.98 -> 1.27 (1.72 with the conductance knots).
  - The open lip sits nearer its own threshold, and the breath's wander moves it more. The
    wander knots were not refitted on the opened cells.

### 17.2 The overfit and the ff steepening (items 1 and 4)

Refitted on the neighbours' medians on the table:

| knot | F2 | B-flat 2 | D3 | G3 | C4 | F4 | B-flat 4 |
|---|---|---|---|---|---|---|---|
| ff steepening (v62) | 1.0 | 0.72 | 0.81 | 1.16 | 1.50 | 0.79 | 1.10 |
| ff steepening (v64) | 1.0 | 0.68 | 0.86 | 1.2 | 1.1 | 0.5 | 0.3 |
| mf steepening (v64) | 1.0 | 3.0 | 2.33 | 1.0 | 1.0 | 1.0 | 1.0 |
| pp pressure (v64) | 0.45 | 0.45 | 0.45 | 0.2 | 0.25 | 0.25 | 0.25 |

- At C4-B-flat 4 the ff values moved most, but because the lips are now open, not because of
  the neighbours.
- B-flat 2 mf stays at 3.0, because 3.5 fires AIR. G3 pp at 0.2 gives 397 Hz (neighbours 353)
  and an attack peak of +3.9 (+3.7).
- **Iowa, once at the end:**

  | feature | v27 | v62 | v64 |
  |---|---|---|---|
  | median | **1.09** (9) | 1.29 (7) | 1.20 (8) |
  | colour law | 1.81 | 2.64 | 2.24 |
  | harmonic centroid | 1.20 | 1.42 | 1.70 |

- The colour law partly recovers. The centroid does not: the brightness the open lips need at
  C4-B-flat 4 is fitted on TinySOL's room, and Iowa's anechoic takes are darker at the top. (Wrong:
  round 18 measured Iowa brighter than TinySOL at every dynamic, 18.3.)

### 17.3 F2's start (item 3) and colour (item 5)

- **The start:** F2 mf starts +220-250 cents sharp at 20 ms (neighbours +8).
  - A slower tongue (`t_tongue` 30 ms) brings it to +104 but blunts the attack (+1.6 dB).
  - With the overshoot refitted to 2.7: +7 dB and +160-180 cents, which v64 carries.
  - At ff a slower tongue makes it worse (+317 to +340); `tongue_gap` 1.5 gives +212 with the
    attack kept. v62's F2 ff stays.
- **The colour** (349 Hz, neighbours 581) did not move this round. The pressure that brightens
  it kills its attack (round 16), and the open-lip knot was not tried below C4.

### 17.4 The ladder

| version | the change | TinySOL median (> 1.5) | listener sax / W2 |
|---|---|---|---|
| **v27** | (bit-identical) | **0.88** (6) | 0 / 0 |
| v62 | round 16 | 0.89 (5) | 0 / 0 |
| v63 | v62 + the rest opening at C4-B-flat 4 | 1.06 (**4**) | 1 / 1 (B-flat 4 ff AIR) |
| v64 | v63 + the neighbours' refits, conductance, F2 mf's tongue | 0.94 (7) | 0 / 0 |
| v65 | v64 without the conductance and the tongue | 1.04 (6) | 0 / 0 |

- **None beats v62 or v27:**
  - v63 has fewer features far off but a listener failure;
  - v64 and v65 are worse on both summaries.
- **No clips**, by the rule. **v27 stays**; v62 is still with the owner's ear.

### 17.5 What is still to change

1. **Steadiness on the open lips.** Refit the lip and pressure wander at C4-B-flat 4 on the
   takes' grain and slow wander now that the lips open. That is where level flutter, churn and
   coherence went.
2. **The conductance knots cost coherence** (1.27 -> 1.72). Find out which cell does it before
   using `zeta` for colour.
3. **Iowa's centroid at the top.** One set's room is in the colour targets; fitting on the
   anechoic Iowa would break the held-out rule, so a room correction on TinySOL's targets is the
   honest route.
4. **F2:** the start (+160-250 cents) and the colour (349 Hz), unchanged.

## 18. Round 18 (2026-12-21): the open lips made steady, the room taken out of the colour targets

The order was the coordinator's: (1) steadiness at C4-B-flat 4 on the open lips (lip wander,
breath wander: grain, level flutter 3-8 Hz, churn, coherence); (2) which conductance knot costs
coherence; (3) Iowa's centroid at the top through a room correction on TinySOL's targets, Iowa
kept out of the fit; (4) F2's start and colour.

**Result: v70 beats v27 and v62 on TinySOL and on Iowa (held out), on both summaries, with no
listener failure. By rule I it is the new official trombone; clips 70-73 put it before the
owner's ear.**

`tb_fit16.py` gained:

- `amid`, `churn`, `coh` and `fast` in every reading: deep_figs' level flutter 3-8 Hz, churn,
  frequency coherence and level flutter power 10-30 Hz;
- `knot.<param>=v` after `--`: another knot of the same cell held while one is swept;
- `room` and `--room[=share]` (item 3, below).

### 18.1 Which conductance knot costs coherence (item 2)

v64 against v65 (the same table without `zeta` and `t_tongue`), cell by cell:

| cell | knot | coherence v64 | v65 | take |
|---|---|---|---|---|
| F4 pp | `zeta` 0.18 | 0.44 | 0.79 | 0.92 |
| F4 mf | `zeta` 0.13 | 0.79 | 0.95 | 0.98 |
| B-flat 4 mf | `zeta` 0.12 | 0.99 | 0.99 | 0.98 |
| F2 mf | `t_tongue` 30 ms | 0.93 | 0.94 | - |

- **F4's two conductance knots** are the cost. They are dropped.
- **B-flat 4 mf's knot** costs nothing and lowers churn from 0.16 to 0.09, so it stays.
- **F2 mf's slow tongue** costs no coherence. It is dropped for its attack (17.3).

### 18.2 Steadiness on the open lips (item 1)

Each change was measured per cell against the TinySOL neighbours (`--nb`):

- **C4 mf:** the turbulence, not the wander, made the incoherence.
  - `noise` 0.012 -> 0.003 takes coherence from 0.73 to 0.96 (takes 0.97) and churn to 0.05.
  - The lip wander (`lip_gain` 5-8) only adds noise to it.
- **F4-B-flat 4:** the open lip's pitch follows its tension more, so the same lip wander churns it
  more.
  - F4 ff churn 0.12 (takes 0.04); `lip_gain` 1.03 meets the takes.
  - B-flat 4 mf: 0.5-1.5 spans churn 0.03-0.08 (takes 0.03), slow wander 0.1-0.2 cents (takes 0.0).
  - Turbulence and the pitch jitter do not change churn.
- **The 3 Hz low-pass was the real fault.** The breath's wander (`fluct_gamma`) has been
  low-passed at 3 Hz since v7 (`fluct_lp`, two passes), so nothing moved the level above 3 Hz.
  - The pp takes move 6-10 dB more at 10-30 Hz than v67 and up to 3x more at 3-8 Hz.
  - Raising the wander under the 3 Hz filter only adds 2-3 Hz motion. The listener's grain
    (level 2-20 Hz) then fails before the 3-8 Hz flutter is met: F2 pp 0.39 dB at 0.045, takes
    0.27.
  - Opened to 30 Hz and sized down, F4 pp gives grain 0.13 / 0.13 and 10-30 Hz -44 / -45 dB
    (0.015), and F2 pp 0.28 / 0.27 (0.025).
- **The open wander does not suit every cell.** v68 opened it at mf and ff too, and five cells
  failed the listener:
  - GRAIN at F2 mf, F2 ff and B-flat 2 mf (0.41-0.46 dB; takes at most 0.21);
  - AIR at B-flat 2 mf and F4 mf.
- **v70 keeps it only where no gate fired:**
  - every pp cell;
  - C4 mf (8 Hz) and B-flat 4 mf (30 Hz, 0.015);
  - B-flat 2-B-flat 4 ff (ff gamma 0.01-0.012 at B-flat 2-C4, 8-30 Hz at F4-B-flat 4).

| table (v70) | F2 | B-flat 2 | D3 | G3 | C4 | F4 | B-flat 4 |
|---|---|---|---|---|---|---|---|
| `fluct_lp` pp (Hz) | 30 | 30 | 30 | 30 | 30 | 30 | 30 |
| `fluct_gamma` pp | 0.025 | 0.015 | 0.02 | 0.015 | 0.02 | 0.015 | 0.015 |
| `fluct_lp` mf | 3 | 3 | 3 | 3 | 8 | 3 | 30 |
| `fluct_gamma` mf | 0.025 | 0.025 | 0.025 | 0.025 | 0.02 | 0.025 | 0.015 |
| `fluct_lp` ff | 3 | 30 | 3 | 3 | 3 | 8 | 30 |
| `fluct_gamma` ff | 0.025 | 0.01 | 0.012 | 0.012 | 0.012 | 0.025 | 0.025 |
| `lip_gain` pp / mf / ff at F4, B-flat 4 | | | | | | 1.0 | 1.0 / 0.8 / 1.0 |
| `noise` mf | | | | | 0.003 | | |

On TinySOL, against v67:

- level flutter 3-8 Hz 1.44 -> 0.72;
- level flutter power 10-30 Hz 1.58 -> 0.86;
- churn 0.97 -> 0.72;
- noise locked to the period 1.58 -> 1.34;
- pitch at 20 ms 1.36 -> 1.20;
- the colour law moves the other way, 2.23 -> 3.09.

### 18.3 The room in the colour targets (item 3)

**The correction comes from the two sets' own difference, at notes outside the fit.**

- `tb_fit16.py room` measures the harmonic centroid of every Iowa and TinySOL take at catalogue
  notes more than a semitone from the fitted ones.
- It fits log(Iowa / TinySOL) = a + b (midi - 60) per dynamic, on 10-12 notes each, and writes
  `room18.json`.
- No take at a fitted note enters, so Iowa stays out of the fit.

| dynamic | F2 | C4 | B-flat 4 |
|---|---|---|---|
| pp | x1.20 | x1.10 | x1.06 |
| mf | x1.27 | x1.32 | x1.34 |
| ff | x1.38 | x1.33 | x1.31 |

**Iowa is brighter than TinySOL, not darker.** Round 17's reading (17.2, "Iowa's anechoic takes
are darker at the top") was wrong.

- The likelier reason: TinySOL's room and microphone take the top off the radiated sound, while
  Iowa's anechoic close microphone keeps it.
- The ratio also holds two players and two instruments. That is why only half of it is used
  (`--room=0.5`): half is an honest bound, not a measured room response.
- No measured room response for TinySOL was found to correct by, so the set difference is used.

The ff steepening refitted on the half-corrected targets:

| ff steepening | F2 | B-flat 2 | D3 | G3 | C4 | F4 | B-flat 4 |
|---|---|---|---|---|---|---|---|
| v66 | 1.0 | 0.68 | 0.86 | 1.2 | 1.1 | 0.5 | 0.3 |
| v67 = v70 | 1.0 | 0.77 | 0.955 | 1.3 | 1.22 | 0.62 | 0.46 |

- F2 ff stays at 1.0. Its target (1000 Hz) would need about 1.5, and 1.2 already fails AIR and
  PITCH.
- On TinySOL, slope change soft to loud goes 1.55 -> 1.01 and the centroid 0.49 -> 0.73.
- On Iowa, the centroid stays 1.46 against v27's 1.20, so the top is still darker than Iowa's.

### 18.4 F2 (item 4)

- **Colour.** F2 mf's rest opening (`x0` 2 with `x0_rel` 0) brightens it to 486 Hz (neighbours
  581) but blunts the attack (pk -3.9, takes +7.1) and starts it +237 cents sharp. `x0` 5-10 stops
  the note. F2 mf stays at 349 Hz.
- **Start.** F2 mf is +220-250 cents sharp at 20 ms, unchanged. The cures tried in round 17 (a
  slower tongue, a larger overshoot) trade it for the attack.
- What is left is the lip's own regime at F2: its aim sits far from the bore's first resonance in
  sixth position. That needs a change in the lip's start, not a knot.

### 18.5 The ladder

TinySOL (the sizing set) and Iowa (held out, judged once at the end, v70 chosen before):

| version | the change | TinySOL median (> 1.5) | Iowa median (> 1.5) | listener sax / W2 |
|---|---|---|---|---|
| v27 | (bit-identical) | 0.88 (6) | 1.09 (9) | 0 / 0 |
| v62 | round 16 | 0.89 (5) | 1.29 (7) | 0 / 0 |
| v66 | v64 minus F4's conductance, the steady lip at F4-B-flat 4, C4 mf's turbulence | 0.98 (6) | - | 0 / 0 |
| v67 | v66 + the ff steepening on half the room | 0.99 (5) | - | 0 / 0 |
| v68 | v67 + the breath's wander past 3 Hz everywhere | 0.88 (3) | - | 5 / 5 (GRAIN, AIR) |
| v69 | v67 + the open wander at pp | 0.90 (3) | 1.20 (9) | 0 / 0 |
| **v70** | v69 + the open wander at the mf/ff cells that fire no gate | **0.87 (3)** | **1.06 (7)** | **0 / 0** |

- **v70 against v27:**
  - TinySOL 0.87 (3) against 0.88 (6);
  - Iowa 1.06 (7) against 1.09 (9);
  - odd/even: TinySOL 2.41 against 5.37, Iowa 2.29 against 4.26;
  - frequency coherence: Iowa 0.98 against 1.84;
  - noise locked to the period: Iowa 0.74 against 1.77.
- **Where v70 is worse on Iowa:**
  - the colour law, 2.45 against 1.81;
  - pitch wander 0.5-2 Hz, 1.71 against 1.06;
  - the centroid, 1.46 against 1.20.
- Rule I makes it official, and the clips go to the owner's ear:
  - 70: F4 mf, odd/even;
  - 71: C4 ff, the corrected brightness;
  - 72: D3 pp, the open wander;
  - 73: B-flat 4 pp, the weakest cell, too bright with coherence 0.48.

### 18.6 What is still to change

1. **The colour law within the note** (TinySOL 3.09, Iowa 2.45). It worsened with the ff open
   wander, because the level moves faster than the brightness follows it. It needs the
   steepening to follow the breath's wander, or a slower wander at ff.
2. **Odd/even, still 2.3-2.4 on both sets.** The open lips cover C4-B-flat 4. F2-G3 still shut
   half the cycle.
3. **B-flat 4 pp:** too bright (814 Hz, takes 524-538) and frequency coherence 0.48.
4. **F2:** the start (+220-250 cents) and colour (349 Hz) need a change in the lip's start at
   sixth position.
5. **Iowa's centroid at the top** (1.46). Half the set difference was used. A measured room
   response for TinySOL would settle the other half.
6. **Pitch wander 0.5-2 Hz on Iowa** (1.71): the slow pitch moves more than Iowa's players'.

## 19. Round 19 (2026-12-21): the colour follows the breath, the lips open at D3-G3

The coordinator set the order: (1) the colour law within the note, with the steepening following
the breath's wander; (2) B-flat 4 pp too bright, coherence 0.48; (3) odd/even at F2-G3, from the
half-cycle closure; (4) how F2's start begins in sixth position; (5) the slow pitch wander on Iowa,
if time allowed.

**Result:** v73 beats v70 and v27 on TinySOL on both summaries: 0.83 with one feature over 1.5.
On Iowa (held out) the summaries disagree:

- fewer features far off: 6 against v70's 7;
- a worse median: 1.23 against 1.06.

So v70 stays official and v73 goes to the owner's ear (clips 60-63).

`tb_fit16.py` gained:

- `law` / `lawr` in every reading: the colour law and its correlation;
- `cells <ver> <features>`: every rendered cell against the TinySOL neighbours' median, from
  deep_w2's cache.

### 19.1 The colour law (item 1)

The law is the slope of the level above 1.5 kHz against the level under it, frame by frame, over
0.5-15 Hz motion (`partials.brightness`).

- **The takes brighten 2-5 dB per dB.** At mf the TinySOL neighbours sit at 2.2-4.8.
- **v70 held its colour.** C4 mf read -0.16 (r -0.19), C4 ff -0.05, G3 mf 1.28. The breath's
  wander moved the level through the lip without moving the steepening's strength.

**`steep_follow` k** scales the wave that steepens by (1 + breath wander)^k. The added part is
read back at the wave's own scale, so only the shock's strength follows, not the level.

- At k 7 on every cell the law rises where the steepening matters: C4 mf -0.16 -> 2.3,
  F4 ff 1.86 -> 5.84.
- It does not move at pp, or at F2 mf, where the steepened part is too small: F2 mf 1.15 -> 1.20.
- k per cell was interpolated to the neighbours' law. The breath's wander was then scaled so the
  3-8 Hz level flutter stays where it was.

| ladder (TinySOL) | colour law | median (> 1.5) | listener sax / W2 |
|---|---|---|---|
| v70 | 3.09 | 0.87 (3) | 0 / 0 |
| v71: k per cell | 1.96 | 0.90 (3) | 3 / 2 |
| v72: v71 without the cells that fired | 1.96 | 0.90 (3) | 0 / 0 |

- **v71's failures:**
  - AIR at B-flat 2 mf and F4 mf (4-8 kHz 3.6 / 3.1 dB over the takes): the following steepened
    part's motion reads as breath;
  - BLUNT at F2 ff.

  v72 keeps those three cells as v70.
- **The cost:** churn rises 0.72 -> 1.04 and level flutter 3-8 Hz 0.72 -> 0.99. A shape that
  follows the level changes from cycle to cycle.

### 19.2 B-flat 4 pp (item 2)

Neither the lip nor the steepening is what makes it bright:

- the rest opening: x0 1-2.9 gives 743-814 Hz (takes 526);
- the pressure: gamma 0.2 gives 807; 0.15 stops the note;
- the conductance: zeta 0.15 gives 642, but with ATTACK and BLUNT;
- the steepening (0.3-0.6) does nothing at pp.

The linear part's fall above the bell's cutoff (Beauchamp's pp T, round 12) was added as a knot,
`lin_lp_hz`:

- **B-flat 4 pp:** at 700-1200 Hz it gives 654-755 Hz, but odd/even goes from -12.7 to -21/-24.
  Not taken.
- **F4 pp:** at 1500 Hz it gives 643 -> 593 Hz and odd/even -8.8 -> -13.5 (takes 557 / -15.8).
  Taken in v73.

Coherence at B-flat 4 pp reads 0.74-0.81 on 2.5 s renders and 0.48 on the 3 s ladder render.
Less turbulence (`noise` 0.003-0.006) does not lift it: 0.74-0.81. B-flat 4 pp stays the
weakest cell.

### 19.3 Odd/even at D3-G3 (item 3)

At D3-G3 the press (`x0_rel` 0.9) kept the lips shut half the cycle. Lifting it and sizing the
rest opening `x0` on the neighbours' odd/even:

| cell | v70 odd/even | v73 | takes | v73 centroid | takes |
|---|---|---|---|---|---|
| G3 mf | +3.3 | -2.8 (x0 2) | -2.4 | 563 | 539 |
| G3 ff | +7.1 | -1.6 (x0 2, steepening 1.3 -> 0.97) | -1.5 | 1101 at 1.0 | 1001 |
| D3 ff | +2.9 | -1.3 (x0 0.7, steepening 0.955 -> 0.8) | +0.1 | 852 | 858 |

- **D3 mf:** lifting the press fires AIR, and a partial press (0.3-0.6) moves odd/even the
  wrong way (+4.3 / +6.1). It stays as it was.
- **F2 / B-flat 2:** the model's odd partials are too weak there (F2 -5.8 to -8.8 dB, takes
  near 0). That is the opposite of a closure, so opening the lips cannot help. More press at
  F2 mf (1.2-1.5) stops the note.
- **TinySOL:** odd/even goes 2.41 -> 1.29, brightening soft to loud 1.78 -> 1.09, and the centroid
  0.86 -> 0.61. **Iowa:** odd/even 2.29 -> 1.64, partials 2-5 1.92 -> 1.38.

### 19.4 F2's start (item 4)

Over the first 80 ms, F2 mf against the TinySOL take (`tb_probe6.py attack`):

- **The take builds over about 40 ms.** It is 15 and 24 dB under its steady level in the first
  two 10 ms frames and on pitch by 20 ms (+8 cents).
- **The model is at full level within 10 ms,** at +390 cents. It reaches the note only by 40 ms.

The lip's aim over the start does not cure it, in either direction:

- -150 to -80 cents (round 15) gives +277 to +360;
- +100 / +250 cents (this round) gives +272 / +497.

What moves it is how fast the breath is let go:

- the tongue over 30 ms with the overshoot 2.5 gives +163 cents and an attack peak +6.4 dB
  (takes +8 / +7.1);
- 60 ms gives +62 cents, but BLUNT (+2.5 dB).

v73 takes 30 ms. Building the tone through the bore, as the take does, is still to be done.
It needs the lip to start at a small amplitude and grow by the bore's feedback, not a sharper
or slower kick.

### 19.5 The ladder

| version | the change | TinySOL median (> 1.5) | Iowa median (> 1.5) | listener sax / W2 |
|---|---|---|---|---|
| v27 | (bit-identical) | 0.88 (6) | 1.09 (9) | 0 / 0 |
| **v70** | round 18, official (bit-identical) | 0.87 (3) | **1.06** (7) | 0 / 0 |
| v72 | v70 + the colour following the breath | 0.90 (3) | - | 0 / 0 |
| **v73** | v72 + D3/G3 opened, F4 pp's linear fall, F2 mf's tongue | **0.83 (1)** | 1.23 (**6**) | 0 / 0 |

**On Iowa, v73 against v70:**

- better:
  - odd/even: 2.29 -> 1.64;
  - partials 2-5: 1.92 -> 1.38;
  - colour law: 2.45 -> 1.56;
  - brightening: 1.56 -> 1.39;
  - pitch at 20 ms: 2.03 -> 1.94;
- worse:
  - period crest factor: 1.05 -> 1.50;
  - churn: 0.99 -> 1.22;
  - level flutter 3-8 Hz: 1.07 -> 1.24;
  - noise to harmonics: 1.16 -> 1.33.

The worse features are the price of the following colour and the open lips. They are many small
rises, so the median goes up while the count of features far off goes down.

By rule I it goes to the owner's ear (clips 60-63; 74-79 hold older trombone clips).

### 19.6 What is still to change

1. **F2's start:** grow the tone through the bore (the lip starting small) instead of kicking it.
2. **Steadiness of the following colour:** churn and level flutter, then the crest factor on
   Iowa. A slower following (the follow low-passed) may keep the law without the cycle-to-cycle
   shape change.
3. **B-flat 4 pp:** brightness and coherence, which none of the lip's knots reach.
4. **F2-B-flat 2 odd/even:** odd partials too weak, the opposite of the closure.
5. **Pitch wander 0.5-2 Hz on Iowa** (1.71): item 5, not reached this round.

## 20. Round 20 (2026-12-21): the following slowed, F2's start held, the rest probed

The order was the coordinator's: (1) steady the following brightness: churn, level flutter 3-8 Hz
and Iowa's crest factor back to v70's, keeping the colour law's gain; (2) F2's start, a lip that
starts small and grows through the bore, sized against the take's 40 ms build and its pitch at
20 ms; (3) the odd partials at F2-B-flat 2; (4) B-flat 4 pp.

**Result:** v74 (v73 with a slower following) beats v73, v70 and v27 on TinySOL on both
summaries: 0.80 with one feature over 1.5, and 0 listener failures. On Iowa (held out) the
summaries still disagree with v70: 1.21 (6) against 1.06 (7). v70 stays official. v74 joins v73
before the owner's ear (clips 64-65).

### 20.1 The following slowed (item 1)

`steep_follow_lp` (Hz) low-passes the breath's wander before the steepening follows it, so the
brightness follows the breath's slower motion only. At 3 Hz:

| cell | level flutter 3-8 Hz v73 -> v74 | takes | colour law v73 -> v74 | takes |
|---|---|---|---|---|
| C4 mf | 0.27 -> 0.18 | 0.17 | 1.02 -> 0.85 | 2.78 |
| B-flat 4 ff | 0.22 -> 0.16 | 0.15 | 2.53 -> 2.39 | 2.47 |
| F4 ff | 0.19 -> 0.17 | 0.10 | 2.46 -> 2.30 | 2.41 |
| G3 mf | 0.16 -> 0.14 | 0.15 | 3.14 -> 3.06 | 4.14 |

**On TinySOL:**

- level flutter 3-8 Hz returns to v70's (0.95 -> 0.72);
- the colour law gives back part of its gain (1.96 -> 2.30; v70 3.09);
- the median falls from 0.83 to 0.80.

**On Iowa:**

- level flutter 3-8 Hz goes 1.24 -> 0.84, under v70's 1.07.
- Churn (1.20) and the crest factor (1.51) do not move: neither comes from the following.
  - The probes put churn at B-flat 4 ff (0.12; takes 0.02) at any following speed.
  - Iowa's crest factor rose in v73 with the D3-G3 lips opened, while TinySOL's fell (1.15 ->
    0.65). The two sets ask for different period shapes there, and the held-out rule keeps
    Iowa's out of the fit.

### 20.2 F2's start (item 2)

**New switch `start_damp` (factor, ms).** The lip modes' damping is raised by `factor` at the
tongue's release and let go over `ms` (a raised cosine).

- The lips are held as the player holds them: they cannot ring at their own frequency, so the
  bore has to grow the tone.
- It is off unless set (`_start_damp` returns None), so v27 and v70 are untouched.

F2 mf, on v73 / v74 (takes: pitch +8 cents at 20 ms, attack peak +7.1 dB):

| start_damp | overshoot | pitch at 20 ms | attack peak | gates |
|---|---|---|---|---|
| - | 2.5 | +163 | +6.4 | ok |
| 4, 40 ms | 2.5 | +159 | -1.1 | BLUNT |
| 6, 50 ms | 2.5 | -92 | -9.1 | BLUNT |
| 10, 70 ms | 2.5 | -180 | -15.4 | BLUNT |
| 10, 40 ms | 2.5 | -412 (another regime) | +5.9 | AIR, GRAIN, PITCH |
| **6, 50 ms** | **4.0** | **+7** | -4.0 | BLUNT |
| 6, 50 ms | 4.3 | -12 | -2.8 | BLUNT |
| 6, 50 ms | 5.0 | +111 | +13.2 | AIR, GRAIN, PITCH |

- **The held lip gets the pitch.** With the overshoot raised to 4.0, F2 mf is +7 cents at 20 ms,
  where the take is +8. The sharp start was the lips ringing at their own frequency.
- **It loses the attack's peak.** The take's +7 dB peak comes after its build. The held lips damp
  the overshoot's push with their own ringing, and BLUNT fires at every setting that keeps the
  regime. Not adopted.
- **What is left:** a breath pulse that arrives as the lips are let go (the overshoot delayed to
  the end of `start_damp`), not at the release.

### 20.3 F2-B-flat 2's odd partials (item 3)

- **F2 ff:** a lighter press gives the takes' odd/even (`x0_rel` 0.56 meets -0.1 dB; 0.5 gives
  +0.8, 0.7 gives -2.2). But the start goes +291-312 cents sharp and fires AIR and BLUNT.
- At F2 the press that keeps the start right is the one that weakens the odd partials. The two
  have to be separated (a press that follows the start, then lightens) before odd/even moves
  there.
- **B-flat 2** is near the takes already: -3.9 / -3.0 / -1.3 dB against -3.3 / -1.5 / -1.7.

### 20.4 B-flat 4 pp (item 4)

- The darker lip (conductance 0.15: 642 Hz, takes 526) loses its attack.
- An overshoot does not bring the attack back:
  - 0.5: peak -14.1 dB;
  - 1.5: -5.2, takes +1.3, odd/even -30 against -12.7.
- Not adopted. Rounds 19-20 have now tried every lip, breath and steepening knot at this cell:
  - lip opening, pressure, conductance;
  - overshoot, steepening, turbulence;
  - the linear fall above the cutoff.

  The brightness there is the bore's and the bell's.

### 20.5 The ladder

| version | the change | TinySOL median (> 1.5) | Iowa median (> 1.5) | listener sax / W2 |
|---|---|---|---|---|
| v27 | (bit-identical) | 0.88 (6) | 1.09 (9) | 0 / 0 |
| **v70** | official (bit-identical) | 0.87 (3) | **1.06** (7) | 0 / 0 |
| v73 | round 19, with the owner's ear | 0.83 (1) | 1.23 (6) | 0 / 0 |
| **v74** | v73 + the following at 3 Hz | **0.80 (1)** | 1.21 (**6**) | 0 / 0 |

Rule I sends v74 to the owner's ear: clips 64 (D3 ff, the lips opened) and 65 (F4 ff, the
brightness following the breath), against v70.

### 20.6 What is still to change

1. **Iowa's crest factor and churn** (1.51, 1.20), from the D3-G3 opening. The period shape
   differs between the two sets here.
2. **F2's start:** the held lip with the overshoot after it, so the peak comes after the build.
3. **F2's odd partials:** a press that holds for the start and lightens for the steady note.
4. **B-flat 4 pp:** the bore's and the bell's brightness at pp.
5. **Pitch wander 0.5-2 Hz on Iowa** (1.71).

## 21. Round 21 (2026-12-21): the start, the press and the crest probed; no new candidate

The order was the coordinator's: (1) F2's start, the lip held and the pressure overshoot arriving
after it is let go; (2) F2's odd partials, a press that holds for the start and lightens for the
steady note; (3) Iowa's crest factor and churn from the D3-G3 opening: a period shape both sets
accept, or the opening at half; (4) B-flat 4 pp from the bore and bell, sized only from a
published measurement.

**Result: no version beats v74.**

- v75 (item 4) ties v74's TinySOL median, 0.80 with one feature over 1.5, but loses on odd/even
  and the colour law.
- The other items found their mechanisms, but each fires the listener.
- v70 stays official. v73 and v74 are still with the owner's ear. No clips.

Two new switches, both off unless set; v27 and v70 stay bit-identical:

- `overshoot_delay` (ms): the overshoot's pulse rises to the tongue's release plus the delay,
  then decays as before.
- `press_course` (x0_rel at the end, ms): the press moves from the table's `x0_rel` to the end
  value over that many ms after the release.

`tb_fit16.py room` now also prints both sets' crest factor and churn outside the fit, and the
readings gained `crest`.

### 21.1 F2's start (item 1)

F2 mf on v74 (takes: pitch +8 cents at 20 ms, attack peak +7.1 dB):

| setting | pitch at 20 ms | attack peak | gates |
|---|---|---|---|
| held 6, 50 ms; overshoot at once (round 20) | -92 | -9.1 | BLUNT |
| held 6, 50 ms; overshoot 40 ms later | **+16** | **+8.1** | AIR, GRAIN, PITCH |
| held 6, 50 ms; overshoot 50 ms later | +109 | -7.6 | BLUNT |
| held 6, 50 ms; overshoot 60 ms later | +92 | -7.3 | BLUNT |

- **The order the brief asked for works.** At 40 ms the start's pitch and peak are the take's.
- **The push lands the note in another regime.** The listener's PITCH gate fires, and the steady
  note reads 319 Hz with odd/even +2.7. At 50-60 ms the push comes too late to make a peak.
- What is left is the size of the push at 40 ms, so that it lands in the note's own regime.
  This round did not find it.

### 21.2 F2's odd partials (item 2)

The press lightened after the start (`press_course`), F2 mf (takes: odd/even +0.2):

| setting | odd/even | pitch at 20 ms | attack peak | gates |
|---|---|---|---|---|
| v74 | -7.2 | +163 | +6.4 | ok |
| press 0.9 -> 0.56 over 80 ms | **+2.0** | +158 | +2.6 | BLUNT |
| the same with the held start, overshoot 50 ms later | -1.3 | +100 | -8.6 | BLUNT |
| press 0.9 -> 0.5 over 150 ms | -31.2 (lost regime) | -44 | +2.8 | AIR, BLUNT, GRAIN, PITCH |

- **The press course gives F2 its odd partials without moving the start.** That shows the press,
  not the start, is what thinned them.
- **The lighter press makes the steady note louder,** so the attack's relative peak falls (+2.6
  against +7.1) and BLUNT fires.
- At F2 ff it does not move the start either (+220 cents) and fires AIR and BLUNT.
- So F2 needs the three together: the held lip, the delayed push and the press course, sized at
  once. That is a three-way fit for round 22.

### 21.3 The crest factor and churn (item 3)

**The sets' own difference.** Outside the fit (`room`: notes more than a semitone from the fitted
ones, the takes only):

| dynamic | crest TinySOL / Iowa | churn TinySOL / Iowa |
|---|---|---|
| pp | 3.03 / 2.62 | 0.043 / 0.070 |
| mf | 3.13 / 3.53 | 0.040 / 0.065 |
| ff | 4.64 / 5.41 | 0.031 / 0.077 |

- Iowa's takes churn about twice TinySOL's at every dynamic.
- At mf and ff their period is peakier (x1.13 / x1.17).
- deep_figs already marks both features room-sensitive. A period shape cannot meet both sets
  where the sets themselves differ this much.
- v74 is sized on TinySOL, so it reads low against Iowa on both.

**The opening at half.** Half the rest opening with half the press (`x0` 1 / 0.35, `x0_rel`
0.45) gives back the closure's odd harmonics:

- G3 ff odd/even +5.0 (open -1.6, takes -1.5);
- G3 mf +9.0 (-2.8, takes -2.4);
- D3 ff +4.4 (-1.3, takes +0.1).

The odd/even gain is the larger and the surer one, so the opening stays whole.

### 21.4 B-flat 4 pp from Beauchamp (item 4)

- Beauchamp's played T at pp (Second Vienna Talk 2010, Figs. 8-12) falls -10 / -15 dB at
  2-3 / 4-5 kHz relative to 0.7-1.3 kHz.
- v74's B-flat 4 pp reads +5.1 / +6.7 there (`tb_probe12.py v74 70`); its linear part alone
  reads +6.3.
- Round 12's fit of the knee to his bands (1.1 kHz, order 2) takes the linear part to -16.5.
  The whole sound still reads +4.7 / -1.5, so something besides the linear part holds the top
  up. Round 19 found that the steepening's gain does not move the centroid at this cell, so that
  something is not yet identified.
- v75 puts that knee on B-flat 4 pp. TinySOL odd/even goes 1.29 -> 1.49 and the colour law
  2.30 -> 2.54, with the median unchanged (0.80, 1). Not a candidate.
- Which part of B-flat 4 pp's sound stays above Beauchamp's curve, once the linear part follows
  it, has to be found first: `tb_probe12`'s whole-sound and linear bands, part by part.

### 21.5 The ladder

| version | TinySOL median (> 1.5) | Iowa median (> 1.5) | listener sax / W2 |
|---|---|---|---|
| v27 (bit-identical) | 0.88 (6) | 1.09 (9) | 0 / 0 |
| **v70** (official, bit-identical) | 0.87 (3) | 1.06 (7) | 0 / 0 |
| v74 (with the owner's ear) | 0.80 (1) | 1.21 (6) | 0 / 0 |
| v75: v74 + Beauchamp's knee at B-flat 4 pp | 0.80 (1) | - | 0 / 0 |

- v75 is not better than v74, so Iowa was not read again and no clips were made.

### 21.6 What is still to change

1. **F2:** held lip, push at about 40 ms and press course, sized together. The push must keep the
   note's regime.
2. **B-flat 4 pp:** find the part that keeps the top above Beauchamp's curve once the linear
   part follows it.
3. **The crest factor and churn:** room-sensitive and set-dependent. A room term on TinySOL's
   targets, like round 18's centroid, is the honest route if they are to be fitted.
4. **Pitch wander 0.5-2 Hz on Iowa** (1.71).

## 22. Round 22 (2026-12-22): one search for F2, the room on the period, B-flat 4 pp by stage

The order was the coordinator's: (1) F2's held lip, push and press course as one search, with the
note's regime tracked directly and used as a constraint; (2) the room correction on TinySOL's
crest factor and churn targets, then a refit, with Iowa read only as held out; (3) B-flat 4 pp,
each stage switched off in turn, and fixed only where a published measurement sizes the fix;
(4) clips 66-69 only for a candidate that passes rule I.

**Result: no candidate.**

- v76 (item 3, sized on Beauchamp) ties v74's TinySOL median, 0.80 with one feature over 1.5.
  It loses on odd/even (1.29 -> 1.49) and the colour law (2.30 -> 2.49).
- F2's search finds no point that passes every gate and the regime.
- The crest factor does not answer to the D3-G3 opening.
- v70 stays official. v73 and v74 are still with the owner's ear. No clips.

### 22.1 F2's start as one search (item 1)

**`tb_search22.py`** renders each point once and reads it three ways:

- tb_fit16's readings against the TinySOL neighbours;
- the listener's gates;
- a regime check.

**The regime check** tracks the fundamental at 5 ms hops:

- the estimate is the best of a harmonic sum (weights 0.85^k, k = 1..8) on a grid of +-600 cents
  round the note;
- a frame whose odd partials sit 20 dB under the even is read as the octave above;
- it runs from 30 ms after the onset to 100 ms before the end;
- the regime holds when 95 % of those hops, and their median, sit within +-50 cents of the note.

On synthetic tones it passes the note at 0 and +30 cents and an odd-weak note (-9 dB). It fails
a fifth (+600, the grid's edge) and the octave (+1202).

**The grid:** the lip held 6 / 50 ms, the push 40 ms after the release at 2.5 / 3.5 / 4.5, the
press course to 0.56 / 0.75 over 80 / 160 ms. That is 12 points and v74 as is, at each dynamic.

| F2 | v74 as is | points passing gates + regime | what fails |
|---|---|---|---|
| pp | +70 c, +6.0 dB, odd/even -8.8 (regime 0.98): passes | 0 of 12 | BLUNT at 11 (peak -4.4 to +0.5 dB, takes +8.5); the 12th leaves the regime (0.27) |
| mf | +163 c, +6.4 dB, -7.2 (0.99): passes | 0 of 12 | BLUNT at all 12: peak -9.0 to -0.7, takes +7.1. Regime 0.92-0.95 |
| ff | +255 c, +7.1 dB, -5.8 (0.97): passes | 0 of 12 | AIR at all 12, with BLUNT or PITCH. Three points leave the note (median +816 to +852 c: the next resonance up) |

- **The held lip costs the attack's peak at every point.** The push 40 ms later does not restore it
  at any push size or press setting.
- The press course does what round 21 found: F2 mf's odd/even goes -7.2 -> -0.6 to -1.4 at a
  press end of 0.56. The best near-pass there is push 3.5, end 0.56, 160 ms: +40 c, odd/even -1.1,
  but BLUNT and 0.93 in the regime.
- At ff, three points (push 2.5-3.5, press end 0.56-0.75) throw the note onto the next
  resonance up. The regime check catches it where the listener reads PITCH.
- What the takes do, a 40 ms build that still peaks 7-8 dB over the steady note, is not in this
  lip's reach by the start's controls. The next step is the lip's own growth rate (its
  mechanical damping during the build), not the breath.

### 22.2 The room on the crest factor and churn (item 2)

**Where the correction comes from.** No published room response for TinySOL was found, and none
was measured. So the correction is the two sets' own difference at catalogue notes more than a
semitone from the fitted ones (`tb_fit16.py room`, round 21; no Iowa take at a fitted note is
read):

| dynamic | crest Iowa / TinySOL | churn Iowa / TinySOL |
|---|---|---|
| pp | x0.86 | x1.63 |
| mf | x1.13 | x1.63 |
| ff | x1.17 | x2.48 |

`--roomshape[=share]` multiplies TinySOL's crest and churn targets by these, written to
`room18.json` with the centroid's.

**The refit.** The knob that moved the crest factor in v73 is the D3-G3 rest opening. On the
corrected targets it barely moves, while odd/even swings:

| cell | x0 0.5 / 1 / 2 (v74) crest | corrected target | odd/even at 0.5 / 1 / 2 | takes |
|---|---|---|---|---|
| G3 mf | 2.34 / 2.36 / 2.40 | 2.97 | +2.1 / +0.4 / -2.8 | -2.4 |
| G3 ff | 4.81 / 4.86 / 4.92 | 5.74 | -0.1 / -0.7 / -1.6 | -1.5 |
| D3 ff | 4.93 / 4.90 / 4.92 (0.7) | 5.46 | -1.1 / -1.6 / -1.3 | +0.1 |

- Once the press is lifted, the crest factor is not the opening's to set, and nothing was
  adopted.
- The crest factor rose in v73 because the lifted press changed the period's shape. Raising it
  back toward Iowa's needs a knob that sharpens the period without closing the lips, most likely
  the steepening's shock. That trades with the centroid, which is fitted on its own.
- Iowa was not read this round. No candidate changed what it would judge.

### 22.3 B-flat 4 pp by stage (item 3)

**Each stage switched off** (`tb_probe12.py v74 70` with the linear part at Beauchamp's knee; bands
at 2-3 / 4-5 kHz relative to 0.7-1.3 kHz; Beauchamp's pp -10 / -15):

| stage off | pp bands |
|---|---|
| none (the knee only, v75) | +4.7 / -1.5 |
| turbulence and breath wander | +4.7 / -1.7 |
| the bell's directivity | +6.8 / +0.4 |
| the steepening | the linear part alone: -16.5 |

- The lip's own spectrum cancels out of T, which is the radiated sound over the mouthpiece
  pressure. The mouthpiece is where it shows, in odd/even below.
- **The steepened part holds B-flat 4 pp's top about 20 dB above Beauchamp's measured fall.**
  Scaling it to x0.3 gives -3.7 / -10.7; x0.1 gives -7.8 / -15.6, inside his +-3 dB.
- **v76** = v75 with the steepening at B-flat 4 pp x0.1:
  - the centroid goes 814 -> 739 Hz (takes 526);
  - odd/even goes -12.2 -> -19.1 dB (takes -12.7).
- With the radiation right by the published measurement, the rest of the gap is in the mouthpiece
  spectrum. B-flat 4 pp's lip makes its odd partials too weak and its top too strong. That is
  the source, not the bell.

### 22.4 The ladder

| version | TinySOL median (> 1.5) | odd/even | colour law | Iowa median (> 1.5) | listener |
|---|---|---|---|---|---|
| v27 (bit-identical) | 0.88 (6) | 5.37 | 2.97 | 1.09 (9) | 0 / 0 |
| **v70** (official, bit-identical) | 0.87 (3) | 2.41 | 3.09 | 1.06 (7) | 0 / 0 |
| v74 (with the owner's ear) | 0.80 (1) | 1.29 | 2.30 | 1.21 (6) | 0 / 0 |
| v76: v74 + Beauchamp's knee and pp steepening at B-flat 4 | 0.80 (1) | 1.49 | 2.49 | - | 0 / 0 |

### 22.5 What is still to change

1. **F2:** the lip's growth during the build, its damping, so that it grows small and still
   peaks.
2. **The crest factor:** a knob that sharpens the period without closing the lips (the shock),
   refitted on `--roomshape` together with the centroid.
3. **B-flat 4 pp:** the lip's mouthpiece spectrum. Its odd partials are too weak once the bell
   is right.
4. **Pitch wander 0.5-2 Hz on Iowa** (1.71).

## 23. Round 23 (2026-12-22): the lip's damping in F2's search, the shock on the crest, the lip read

The order was the coordinator's: (1) F2, the lip's own damping during the build, searched with the
push and the press; (2) the crest factor, a shock-sharpening knob fitted with `--roomshape` together
with the centroid; (3) B-flat 4 pp's lip spectrum, sized from a published lip-motion or mouthpiece
measurement if one can be found; (4) Iowa's slow pitch wander.

**Result: no candidate.**

- v77 (F2 mf's searched start) ties v74's TinySOL median, 0.80, but has 2 features over 1.5
  against 1.
- v70 stays official. v73 and v74 are still with the owner's ear. No clips.

New in `lip_trombone.py`:

- `cell_params` sets switches for one cell only (F2 mf). It is off unless set, so v27 and v70 stay
  bit-identical.

New in `tb_search22.py`:

- `damp_f` / `damp_ms` search `start_damp` (the lip's damping factor and its release time) with
  the push and the press.

### 23.1 F2's start with the lip's damping (item 1)

The grid: damping x(1 + 2 / 4) let go over 20 / 35 ms; push 2.5 / 4.0, 40 ms after the tongue;
press 0.9 (none) or 0.9 -> 0.56 over 80 ms. That is 16 points per dynamic, with the regime check
as a hard constraint.

| F2 | points passing gates + regime | the best |
|---|---|---|
| pp | 0 of 16 | - |
| mf | **3 of 16** | damping x3 over 35 ms, push 4.0, press -> 0.56 over 80 ms |
| ff | 0 of 16 | - |

F2 mf at the best point (as v74 -> searched; the TinySOL neighbours in brackets):

- odd/even: -7.2 -> -3.0 dB (+0.2);
- centroid: 349 -> 499 Hz (581), the brightest F2 mf yet that passes every gate;
- grain: 0.34 -> 0.19 (0.15);
- pitch at 20 ms: +163 -> +180 cents (+8);
- attack peak: +6.4 -> +5.0 dB (+7.1).

The lighter damping (x3, not round 20's x7) lets the attack keep a peak. The pitch at 20 ms does
not move.

**v77** carries this point at F2 mf. On TinySOL:

- the colour law goes 2.30 -> 1.96;
- noise locked to the period goes 1.39 -> 1.12;
- frequency coherence goes 1.31 -> 2.02, and partials 2-5 after the fundamental 0.92 -> 1.23;
- the median is 0.80 for both; features over 1.5 go 1 -> 2.

The start's three switches move F2 mf's colour toward the takes but its partials' frequencies
apart (the coherence). Which switch does that has not been measured; the press course, which
moves during the note's first 80 ms, is the first to try.

### 23.2 The shock on the crest factor (item 2)

`steepen_split` runs without wall loss in v74 (`steep_loss` unset), so the shock is already as
sharp as the wave's amplitude makes it. The one knob that sharpens it is that amplitude: the
steepening's gain.

The attempt raised it and pulled the linear part's top down (`lin_lp_hz` 1300) to hold the
centroid, fitted on the room-corrected crest (`--roomshape`):

| cell | gain | crest | corrected target | centroid | takes | gates |
|---|---|---|---|---|---|---|
| F2 ff | 1.3 / 1.6 | 6.06 / 6.46 | 6.74 | 846 / 1053 | 852 | AIR, PITCH |
| G3 ff | 1.3 / 1.6 | 5.85 / 6.41 | 5.74 | 1927 / 2556 | 1001 | ok / AIR |
| D3 ff | 1.0 / 1.3 | 5.45 / 6.34 | 5.46 | 1145 / 1830 | 858 | ok / AIR |
| B-flat 4 ff | 0.6 / 0.8 | 2.44 / 3.38 | 3.50 | 992 / 1265 | 915 | ok |

- The corrected crest is reached at G3 and D3 ff only with the centroid 1.3-1.9x the takes'.
- The linear part's knee does not hold the centroid against the shock.
- So the crest factor and the centroid cannot both be met with the steepening, and nothing was
  adopted. The crest factor stays a room-sensitive feature that TinySOL's targets fit.

### 23.3 B-flat 4 pp's lip, from the literature (item 3)

**Read** (`C:\projects\daw-winds\lit-r23`, never committed):

- **Copley & Strong, JASA 99 (1996) 1219-1226.** Stroboscopy of one player's lips at six notes
  from B-flat 2 to A(-flat) 4, mezzo piano and forte. The accidentals are lost in the PDF's text.
  - The soft tones' open-area functions are "nearly symmetric" about the maximum opening.
  - The loud tones open rapidly and close gradually.
  - The amplitude falls as the note rises, and area is nearly linear in the opening's height.
  - Their per-frame values are in the appendix's tables AI-AII. These are images in the PDF, and
    no tool here reads them (no OCR, no page renderer).
- **Boutin, Fletcher, Smith & Wolfe, SMAC 2013.**
  - The lips close completely in every cycle, as Copley & Strong's video showed.
  - In the high range (B-flat 3) the motion is almost entirely transverse: a (-1, +1) valve.
  - No soft or B-flat 4 numbers.
- **Not reached:** Bromage's thesis and Bromage, Campbell & Gilbert (Acta Acustica 2010) are
  behind a 403 and a bot wall.

**No published number sizes B-flat 4 pp's lip spectrum.** Copley & Strong's soft area functions
are what would, once their tables are read by eye from the figures or a scan. So nothing was
changed, as the rule asks.

v74's B-flat 4 pp lips shut for 19 % of the cycle (`shut`). The papers say the real lips close
completely every cycle, which fits.

### 23.4 Iowa's slow pitch wander (item 4)

Pitch wander 0.5-2 Hz at the catalogue notes outside the fit (`tb_fit16.py room`, which now prints
it):

| dynamic | TinySOL | Iowa | Iowa - TinySOL |
|---|---|---|---|
| pp | +2.4 dB | +0.1 | -2.3 |
| mf | +1.5 | -1.8 | -3.3 |
| ff | -0.1 | +4.7 | +4.8 |

- The two sets' players differ, and not in one direction: Iowa's are steadier at pp and mf and
  wander 5 dB more at ff.
- v74 is sized on TinySOL (0.81 there), so Iowa's 1.71 is the sets' own difference.
- Fitting it would mean fitting Iowa. It is not a room effect to correct, so the model stays.

### 23.5 The ladder

| version | TinySOL median (> 1.5) | odd/even | colour law | coherence | Iowa median (> 1.5) | listener |
|---|---|---|---|---|---|---|
| v27 (bit-identical) | 0.88 (6) | 5.37 | 2.97 | 2.64 | 1.09 (9) | 0 / 0 |
| **v70** (official, bit-identical) | 0.87 (3) | 2.41 | 3.09 | 1.24 | 1.06 (7) | 0 / 0 |
| v74 (with the owner's ear) | 0.80 (1) | 1.29 | 2.30 | 1.31 | 1.21 (6) | 0 / 0 |
| v77: v74 + F2 mf's searched start | 0.80 (2) | 1.29 | 1.96 | 2.02 | - | 0 / 0 |

### 23.6 What is still to change

1. **F2 mf's coherence under the searched start:** find which of the three switches moves it.
   F2 pp and ff still need a point that passes.
2. **Copley & Strong's soft area functions,** read by eye from their figures. They would size
   B-flat 4 pp's lip.
3. **The crest factor:** it cannot be met with the centroid by the steepening. It is left
   room-sensitive.

## 24. Round 24 (2026-12-22): Copley & Strong read, F2 mf's coherence traced, F2 searched again

The order was the coordinator's: (1) read Copley & Strong's appendix tables, transcribe the soft
open areas, and size B-flat 4 pp's lip from them; (2) find which of F2 mf's three start switches
costs the frequency coherence, then search again with the coherence as a constraint; (3) F2 pp
and ff with a wider damping range; (4) leave the crest factor as a room-sensitive feature.

### 24.1 Copley & Strong's open areas (item 1)

- **The tables** are CCITT G4 images inside the PDF.
  - This machine has no `pdftoppm`, so a short script did the extraction: the image streams
    were wrapped as TIFF and decoded with the lab's Pillow.
  - The tables were then read from the PNGs (`C:\projects\daw-winds\lit-r23\img`, not
    committed).
- **`copley_strong_1996_area.csv`** holds the open area (cm^2) at 20 phases (phase 0 = the
  closing frame), forte and mezzo piano, for B-flat 2, F3, B-flat 3, D4, F4 and A-flat 4.
  - JASA 99 (1996), Appendix: Table AI p. 1224, Table AII p. 1225.
  - The F4 and A-flat 4 columns were read twice, at two zooms, and agree.
- **`tb_lip24.py`** reads one period of open area the same way from a column and from a model
  cell: the closed share, the phase of the peak, the harmonics h2-h5 re h1, and odd (3, 5) over
  even (2, 4).

| | closed | peak | h2 | h3 | odd/even |
|---|---|---|---|---|---|
| A-flat 4 mp (measured) | 0.10 | 180 deg | -15.3 dB | -16.5 | -1.3 |
| F4 mp (measured) | 0.10 | 144 | -23.0 | -22.5 | -2.7 |
| B-flat 4 pp, v74 (x0 2.9) | 0.19 | 147 | -28.2 | -30.4 | -2.6 |
| the same, x0 1.5 | 0.29 | 129 | -17.7 | -22.8 | -5.2 |
| the same, x0 4 | 0.00 | 180 | -49.0 | -70.6 | -18.6 |
| the same, x0 6 | 0.00 | 180 | -50.0 | -55.3 | -4.7 |

What the measurement says about B-flat 4 pp's lip:

- **Its odd/even is the player's.** -2.6 dB against -1.3 at A-flat 4 mp and -2.7 at F4 mp. So the
  sound's too-weak odd partials (round 22) are not the lip's.
- **It is too pure.** h2 and h3 sit 13-14 dB under the measured soft opening's.
- **It closes too long.** It is shut for 19 % of the period against 10 %.
- **The rest opening cannot fix both.** Opening it (x0 4-6) ends the closure and makes the motion
  a near-sinusoid. Closing it (x0 1.5) adds harmonics but lengthens the closure (29 %).
- The measured soft opening, rich in harmonics but shut for only a tenth of the cycle, needs a
  larger lip excursion round a near-touching rest position. That is the lip's amplitude (its
  pressure gain), a second knob the table does not set. So it is a two-knob fit, left for the
  next round. Nothing was changed this round.

> **Corrected in round 27 (27.1).** The model rows above were read with a whole-sample fold, which
> smears a high note's cycles (B-flat 4: 189.3 samples) over the 0.8 s read. The closed share
> agrees with the direct reading (`shut` 0.19), but the harmonics and the "too pure" verdict are
> not to be trusted, and neither is the conclusion drawn from them (the two-knob fit, 24.5 item 1).

### 24.2 Which switch costs F2 mf's coherence (item 2)

Round 23's best point (damping x3 over 35 ms, push 4.0 at 40 ms, press 0.9 -> 0.56 over 80 ms),
each switch taken off in turn (2.5 s renders):

| F2 mf | pitch at 20 ms | attack | odd/even | coherence | regime | gates |
|---|---|---|---|---|---|---|
| v74 as is | +163 | +6.4 | -7.2 | 0.94 | ok | ok |
| all three | +180 | +5.0 | -3.0 | **0.89** | ok | ok |
| without the damping | +113 | +13.5 | -23.0 | - | another (+860 c) | AIR, GRAIN, PITCH |
| without the push (2.5, at once) | -214 | +5.9 | -29.9 | 0.66 | another (+844 c) | AIR, GRAIN, PITCH |
| without the press course | +110 | -0.3 | -8.3 | **0.96** | 0.92 | BLUNT |

- **The press course costs the coherence** (0.96 without it, 0.89 with it). It also gives the odd
  partials (-8.3 -> -3.0) and the attack (-0.3 -> +5.0).
- The damping and the push hold the regime: without either the note jumps to the next resonance
  up.

### 24.3 F2 searched again, the coherence a constraint (items 2 and 3)

`tb_search22.py` takes `coh_min`: a point passes only with the gates, the regime check and the
frequency coherence at or above v74's own (0.94).

**F2 mf.** Gentler press courses (to 0.7 / 0.8 over 160 / 300 ms), damping x3 / x4 over 35 ms,
push 3.5 / 4.0 / 4.5: 24 points.

- None passes.
- 20 fire BLUNT and fall just short of the regime (0.92-0.95 of the hops in band); 3 leave it
  with AIR and GRAIN.
- The one that passes the gates and the regime (damping x3, push 3.5, press to 0.70 over 160 ms:
  odd/even -3.5, centroid 490 Hz, pitch at 20 ms +165 c) reads coherence 0.85.
- Where the press course lightens the steady note enough to give the odd partials, the partials'
  frequencies part. Where it does not, the attack has no peak.

**F2 pp and ff.** Damping x2 / x3 / x9 over 35 / 60 ms, push 2.5 / 4.0, press none or to 0.56:
24 points each.

| F2 | passing | how the points fail |
|---|---|---|
| pp | 0 of 24 | 21 hold the regime but fire BLUNT (5 also ATTACK); 3 leave it (AIR, GRAIN) |
| ff | 0 of 24 | 23 leave the regime, with AIR / ATTACK / BLUNT / PITCH; the one that keeps it fires AIR and BLUNT |

At pp the held lip always costs the attack's peak. At ff the wider damping range throws the note
off its resonance as often as the narrow one did.

### 24.4 The ladder

No version was made this round. Nothing passed the search, and the lip's two-knob fit is not
done. `lip_trombone.py` is unchanged since round 23, so v27 and v70 stay as round 23 checked them
(42 of 42 renders byte-identical).

| version | TinySOL median (> 1.5) | Iowa median (> 1.5) | listener |
|---|---|---|---|
| v27 | 0.88 (6) | 1.09 (9) | 0 / 0 |
| **v70** (official) | 0.87 (3) | 1.06 (7) | 0 / 0 |
| v74 (with the owner's ear; laddered again this round, same numbers) | 0.80 (1) | 1.21 (6) | 0 / 0 |

### 24.5 What is still to change

1. **B-flat 4 pp's lip:** a two-knob fit (the rest opening and the lip's pressure gain) against
   Copley & Strong's A-flat 4 mp: closed 0.10, h2 -15, h3 -16.5, odd/even -1.3. The same table
   sizes F4 mp and the soft lower notes.
   *(Withdrawn in round 27: it rested on the smeared fold; see 27.1.)*
2. **F2's start:** with the coherence held, the press course has no setting that gives both the
   odd partials and the attack. The next lever is the lip itself at F2, sized on Copley &
   Strong's B-flat 2 mp column: closed 0.10, peak 144 deg, h2 -15.7.
3. **The crest factor:** a room-sensitive feature, left as it is.

## 25. Round 25 (2026-12-22): v74 official by the owner's ear; the lip across the register

### 25.0 The owner's verdict, and v74 official

The owner listened blind to clips 60-65, the real take first, and picked the candidate over v70
on all six notes:

- v73 on 60 (G3 ff), 61 (G3 mf), 62 (B-flat 4 ff) and 63 (F2 mf);
- v74 on 64 (D3 ff) and 65 (F4 ff).

On 61 he wrote: «Suena real, diferente al real pero real».

The measures disagreed on Iowa: TinySOL better on both summaries, Iowa fewer features far off
but a worse median. Under rule I the ear decides. So the line of rounds 19-20 replaces v70:

- the lips opened at D3-G3;
- the brightness following the breath.

**v74 is official.** It is v73 with the brightness following only the breath's slower motion,
and it measures better than v73 on TinySOL: 0.80 (1) against 0.83 (1).

### 25.1 The lip fitted across Copley & Strong's columns (item 1)

`tb_lipfit25.py grid v74 x0=... k=... hold=D4`: per column (mp read at mf, f at ff), the lip's
rest opening `x0` (with `x0_rel` 0) and its pressure gain `lip_kscale` on a grid, each point a
2 s render folded over its period; the cost weighs the closed share (0.05) and h2/h3 of the
opening (3 dB). Two grids were run: x0 -2..+4 with k 0.6-1.6, then x0 +4..+10 with k 0.3-0.6.

| column | measured closed | v74 closed | v74 cost | best x0 / k | best cost |
|---|---|---|---|---|---|
| B-flat 2 f | 0.05 | 0.48 | 115.5 | +7 / 0.60 | 36.1 |
| B-flat 2 mp | 0.10 | 0.38 | 68.6 | +4 / 0.60 | 12.8 |
| F3 f | 0.15 | 0.29 | 21.6 | +4 / 0.45 | 14.9 |
| F3 mp | 0.05 | 0.41 | 55.8 | +4 / 0.30 | 1.0 |
| B-flat 3 f | 0.10 | 0.38 | 32.6 | +4 / 0.45 | 19.5 |
| B-flat 3 mp | 0.10 | 0.27 | 12.3 | +4 / 0.60 | 9.0 |
| F4 f | 0.15 | 0.00 | 14.3 | +4 / 0.60 | 13.3 |
| F4 mp | 0.10 | 0.00 | 41.7 | +4 / 0.45 | 20.6 |
| A-flat 4 f | 0.10 | 0.00 | 9.2 | +4 / 0.60 | 5.7 |
| A-flat 4 mp | 0.10 | 0.00 | 99.3 | +4 / 0.60 | 36.6 |

The smooth lines: mp x0 = +4.00, k = exp(-0.698 + 0.0046 (midi - 60)); f x0 = +4.37 - 0.113
(midi - 60), k = exp(-0.617 + 0.0045 (midi - 60)). **The held-out column fails**: D4 mp costs
45.1 on the line against 27.4 as v74 is; D4 f 24.3 against 21.1.

What it says. The two parameters move the opening's shape, not its closure: every best point
closes 0.00 above B-flat 3, where the player's lips close 10-20 % of the cycle, and the low
columns' best points close less than v74 only by opening the lips wide. The optimum is pinned
to the grid's edge both times. A third parameter is needed, and it is the closure itself (the
lips' contact: how they meet and stay shut), a change to the lip's law, not a knot. Not a
candidate; v74 stays.

> **Corrected in round 27 (27.1).** This grid was read with the whole-sample fold. Above B-flat 3
> it smeared the closure to 0.00. v74's lips are in fact shut 0.29-0.49 of the cycle at every
> column, too long rather than never, so "every best point closes 0.00 above B-flat 3" and the
> fitted lines are withdrawn. What survives is the low columns' reading (B-flat 2: the two folds
> agree within 0.01 at f) and the need for a closure law, which round 27 found to be the tissue's
> loss in contact.

## 26. Round 26 (2026-12-23): what separates v74 from the real trombone, swapped part by part

### 26.1 The ranking (`tb_swap26.py rank v74`)

The winds' analysis by synthesis (the saxophone's `swap25`, ported as `tb_swap26.py`): each of the
21 cells (7 notes x pp/mf/ff), the TinySOL take against v74's render, both split into partials
(level, amplitude motion, phase motion, relative phase), noise and attack; hybrids "the take with
v74's X" and "v74 with the take's X"; each read by the perceptual distance in JNDs (held
excitation, the first 150 ms, 1-16 Hz fluctuation, modulation at f0, modulation filterbank). Iowa
is read only as the yardstick (TinySOL against Iowa: two real trombones), never swapped or tuned
on. Results: `docs/winds/w2-brass-swap26/` (a json per cell, the table).

**v74 against the real instrument.** Median 12.9 JND from the take where another real trombone
is 8.0: 1.61 times the gap between two real trombones, farther in 21 of 21 cells. Part by part
(model / other trombone, median, cells where v74 is farther):

| part | v74 | other trombone | ratio | cells farther |
|---|---|---|---|---|
| attack, first 150 ms | 10.4 | 3.9 | 2.13 | 21/21 |
| held excitation (colour) | 5.2 | 3.4 | 1.57 | 16/21 |
| modulation at f0 (buzz) | 2.6 | 1.5 | 1.50 | 18/21 |
| fluctuation 1-16 Hz | 3.6 | 2.9 | 1.18 | 15/21 |
| modulation filterbank | 3.0 | 3.6 | 0.82 | 8/21 |
| total | 12.9 | 8.0 | 1.61 | 21/21 |

The swaps (mean share of the gap each closes; fwd the take with v74's part, rev v74 with the
take's):

| swap | fwd | rev | low (41-50) | high (55-70) | pp | mf | ff |
|---|---|---|---|---|---|---|---|
| harm (every harmonic part at once) | +44 % | +55 % | +31 % | +54 % | +41 % | +55 % | +36 % |
| rise (first 200 ms) | +37 % | +37 % | +37 % | +37 % | +38 % | +31 % | +41 % |
| attack (first 80 ms) | +25 % | +24 % | +29 % | +22 % | +31 % | +19 % | +25 % |
| noise | +14 % | +18 % | +11 % | +17 % | +14 % | +16 % | +13 % |
| env (the partials' held levels) | +9 % | +26 % | +7 % | +11 % | +1 % | +17 % | +10 % |
| amp (amplitude motion) | +9 % | +8 % | | | | | |
| motion (amplitude and phase motion) | +7 % | +7 % | | | | | |
| phase (relative phases) | +2 % | +12 % | | | | | |
| freq (phase motion alone) | +0 % | -0 % | | | | | |

Read: the first 200 ms carry over a third of the gap by themselves, at every register and
dynamic; the harmonic part as a whole carries the rest of what is not noise, its held levels
(colour) about a tenth; the micro-motion and the relative phases almost nothing. The attack is
first.

### 26.2 The attack's course (`tb_swap26.py attack`)

Loudness re the held note and the loudness centroid re the held note's, from 20 ms before the
onset (46 pp, 55 mf, 60 ff, 65 ff; take / other trombone / v74):

- **Loudness.** Both real trombones reach the held level slowly: the take -2 to -5 dB at 60 ms and
  -1 to -3 dB at 100 ms, Iowa slower still (-3 to -5 dB at 100 ms). v74 is within 1 dB by
  60-70 ms and overshoots the held level by 0.2-0.4 dB at ff.
- **Brightness.** At ff the real trombones stay darker through the attack (centroid -2 to -6 ERB at
  40-60 ms, still -0.5 to -2.5 at 100 ms); v74 is at the held brightness by 60 ms and brighter
  than it at 60-100 ms (+0.4 to +1.1). At 46 pp v74 starts bright (+3.8 ERB at 20 ms) where the
  take is at its held colour: pp's tongue overshoot (1.2) blows a bright start.
- The TinySOL takes also start 20-30 ms before the detected onset at -15 to -27 dB (a soft
  start); v74 and Iowa start from silence.

### 26.3 The attack's slow arrival tried (`settle`), v78 judged; v74 stays

The first-ranked part made into one switch: `settle = (share, ms)` takes `share` of the breath
away at the tongue's end and gives it back with time constant `ms`
(`on *= 1 - share * exp(-(t - t_tongue) / ms)`); off unless set, so v74, v70 and v27 render as
before (checked byte for byte against the round's starting code, 9d7b4cd32, three notes each).
`tb_swap26.py var` measured each variant's total distance to the take (JND, the 2.5 s window):

| cell | v74 | settle 0.3, 60 ms | 0.5, 80 ms | 0.5, 40 ms | 0.6, 120 ms |
|---|---|---|---|---|---|
| 46 pp | 17.9 | 17.9 | 18.9 | 18.1 | |
| 50 pp | 19.6 | 19.4 | 21.0 | 20.2 | |
| 70 pp | 11.3 | 13.8 | 14.0 | 12.4 | |
| 46 mf | 10.3 | 10.8 | 11.3 | | |
| 55 mf | 16.2 | 15.6 | 15.4 | 15.9 | |
| 60 mf | 13.8 | 13.8 | 14.0 | | |
| 65 mf | 16.4 | 15.7 | 15.4 | | |
| 70 mf | 8.0 | 9.6 | 12.4 | | |
| 41 ff | 12.5 | | 20.1 | | 21.7 |
| 46 ff | 9.3 | | 13.6 | | 15.2 |
| 50 ff | 9.8 | | 13.3 | | 15.6 |
| 55 ff | 11.3 | | 11.5 | | 12.9 |
| 60 ff | 14.7 | 13.1 | 12.8 | 13.5 | |
| 65 ff | 14.2 | 12.6 | 10.8 | 12.8 | |
| 70 ff | 11.3 | | 7.4 | | 6.3 |

The slow arrival helps where the real attack is slow and bright notes are blown hard (D4-B-flat 4
ff, G3-F4 mf) and hurts below D3 at ff and at pp, where the low notes' fast start is right. pp's
bright start is not the overshoot: pp overshoot 0.0 / 0.4 made every pp cell worse (41 pp 14.3 ->
16.0 / 15.4, 55 pp 19.9 -> 22.0 / 20.8). **v78** = v74 with `settle` as two note-table knots
(`settle_share` 0.5-0.6 at ff 60-70, 0.3-0.5 at mf 55-65, 0 elsewhere; `settle_ms` 80, 120 at
ff B-flat 4). Every render sounds its note.

| table | v27 | v74 | v78 |
|---|---|---|---|
| TinySOL: median ratio (features over 1.5) | 0.88 (6) | 0.80 (1) | 0.77 (1) |
| Iowa, held out: median ratio (features over 1.5) | 1.09 (9) | 1.21 (6) | 1.22 (7) |
| listener failures (sax / W2 thresholds) | | 0 / 0 | 0 / 0 |

v78 is better on TinySOL and worse on Iowa in both median and count: partials 2-5 after the
fundamental 1.31 -> 2.08 (Iowa), 0.92 -> 1.31 (TinySOL) - the slower breath delays the upper
partials' rise, which the real ones do not. Rule I: not a candidate, no clips, v74 stays official.
What the attack needs is not a slower breath but a start that is darker at ff while the partials
2-5 still rise with the fundamental (the lip's closure through the start, 25.1's missing
third parameter), and a soft precursor 20-30 ms before the onset. *(Round 27: 25.1's premise,
"the lips never close above B-flat 3", was a misreading; they close too long. The closure law
is still the lever, now in the other direction: 27.1-27.3.)*

## 27. Round 27 (2026-12-23): the lips' closure, read again and sized on Copley & Strong

The order was the coordinator's: (1) the lips' closure as the missing third lip parameter, sized
on Copley & Strong's measurements (not the takes), aiming at a darker ff start with partials 2-5
still rising with the fundamental; judged alone before (2) the soft precursor and (3) pp's bright
start.

### 27.1 The closure was misread: v74's lips close too long, not never

Before sizing anything the lip's opening was looked at directly (`h` over the steady note): at
A-flat 4 mf v74's lips are shut 31 % of the time, yet rounds 24-25 read "closed 0.00" there.
`tb_lip24.py` folded the opening on a whole-sample period; at A-flat 4 (106.3 samples) the fold
slides through every phase in the 0.8 s read and smears the closure (and the harmonics) away.
At B-flat 2 (380 samples) the error is small, which is why the low columns looked plausible.
The reading now cuts each cycle at the band-passed opening's crossings and resamples it
(`fold_cycles`); `tb_lip24.py columns v74` reads every column both ways
(`docs/winds/w2-brass-swap26/lip-columns-v74.txt`):

| column | measured closed / h2 / h3 | v74, cycle fold | v74, rounds 24-25's fold |
|---|---|---|---|
| B-flat 2 f | 0.05 / -9.2 / -15.6 | 0.49 / -7.8 / -34.7 | 0.48 / -7.9 / -34.8 |
| B-flat 2 mp | 0.10 / -15.7 / -19.2 | 0.49 / -8.0 / -32.5 | 0.38 / -9.4 / -36.2 |
| F3 f | 0.15 / -9.6 / -19.2 | 0.41 / -11.1 / -22.3 | 0.29 / -13.4 / -29.8 |
| F3 mp | 0.05 / -15.5 / -19.4 | 0.43 / -10.4 / -23.2 | 0.41 / -10.6 / -23.7 |
| B-flat 3 f | 0.10 / -11.9 / -20.2 | 0.41 / -11.5 / -21.9 | 0.38 / -11.7 / -22.3 |
| B-flat 3 mp | 0.10 / -18.1 / -26.8 | 0.30 / -18.7 / -22.9 | 0.27 / -19.0 / -23.7 |
| D4 f | 0.20 / -14.5 / -22.5 | 0.39 / -12.7 / -21.4 | **0.00** / -19.0 / -27.5 |
| D4 mp | 0.15 / -22.8 / -24.9 | 0.29 / -19.1 / -23.2 | **0.00** / -30.7 / -35.1 |
| F4 f | 0.15 / -16.6 / -15.2 | 0.34 / -15.4 / -21.5 | **0.00** / -16.2 / -22.1 |
| F4 mp | 0.10 / -23.0 / -22.5 | 0.35 / -14.9 / -21.3 | **0.00** / -6.3 / -14.8 |
| A-flat 4 f | 0.10 / -16.8 / -27.6 | 0.32 / -17.2 / -22.1 | **0.00** / -22.9 / -30.7 |
| A-flat 4 mp | 0.10 / -15.3 / -16.5 | 0.32 / -17.0 / -22.0 | **0.00** / -34.9 / -38.3 |

So rounds 24-25's conclusions above B-flat 3 are withdrawn: B-flat 4 pp is not "too pure" nor
"shut too long" by that reading, and 25.1's grid was fitted on smeared folds. What the measurement
says instead: **the model's lips are shut 2-5 times too long at every column** (0.29-0.49 against
0.05-0.20), the harmonics of the opening are near the measured ones above B-flat 3 (within 1-5 dB),
and B-flat 2's opening lacks its third harmonic (odd/even -24 to -26 dB against -2.5 / -6.4).
v74's lips pass through each other when they close (no contact): the overlap is the closure.

### 27.2 The closure law sized on the columns

The third parameter is how the lips meet: a light elastic contact (`contact`, Hertz-like
`contact_exp` 1.5) with the tissue's loss while they touch (`contact_damp` 2, round 7's law).
Swept at two columns, then read at all twelve (cost as 25.1: closed share in 0.05, h2 / h3 in
3 dB; `docs/winds/w2-brass-swap26/lip-contact-sweeps.txt`, `lip-columns-contact0.1.txt`):

| column | v74 | contact 0.03 | 0.1 | 0.3 | 1.0 |
|---|---|---|---|---|---|
| B-flat 2 f | 118.2 | | 49.9 | **32.9** | |
| B-flat 2 mp | 87.1 | | 35.1 | **21.2** | |
| F3 f | 28.4 | | **20.7** | | |
| F3 mp | 62.3 | | **29.3** | | |
| B-flat 3 f | 38.8 | | **22.7** | 35.2 | 43.8 |
| B-flat 3 mp | **17.7** | 49.7 | 58.6 | | |
| D4 f (held out) | 14.9 | | **8.8** | | |
| D4 mp (held out) | **9.7** | | 24.2 | | |
| F4 f | **19.0** | 23.4 | 28.0 | | |
| F4 mp | 32.4 | | **9.9** | 16.5 | 35.1 |
| A-flat 4 f | 22.7 | **18.6** | 23.8 | | |
| A-flat 4 mp | **23.0** | 39.7 | 52.8 | | |

- **The closure shortens** with the contact at every column (0.41 -> 0.29 / 0.24 / 0.18 at
  B-flat 3 f for 0.1 / 0.3 / 1.0), but not to the measured 0.10: a contact stiff enough to
  reach it (1.0) leaves an opening as pure as a sine (h2 -24, h3 -35 against -12 / -20).
- **The loss does the work, not the stiffness**: 0.03 and 0.1 read alike. The loss while touching
  is what gives B-flat 2 its third harmonic (odd/even -26 -> -7.0, measured -6.4; h3 -35 -> -19.8
  at 0.3, measured -15.6).
- **Above B-flat 3 at mp the contact makes the opening too pure** (B-flat 3 / A-flat 4 mp h2 -39 /
  -31 against -18 / -15), while F4 mp gains. At f it helps up to D4 (the held-out D4 f 14.9 ->
  8.8) and loses at F4.

v79 is that law as knots: 0.3 at F2-B-flat 2, 0.2 at D3, 0.1 at G3-C4 ff (0.05 at G3 mf), off
above C4 ff and from C4 at mf and pp (pp takes mf's; there is no pp column).

### 27.3 The closure on the takes, v79 and v80: it darkens the start, and the held note with it

`tb_swap26.py var v79` (total JND to the TinySOL take, as is -> v79; the attack's loudness and
centroid re held at 30 / 60 / 100 ms; `docs/winds/w2-brass-swap26/var-v79.txt`):

| cell | v74 | v79 | v79's start |
|---|---|---|---|
| B-flat 2 ff | 9.3 | 13.7 | -0.6 / -0.2 / +0.2 dB, +2.7 / +1.2 / +0.5 ERB |
| B-flat 2 mf | 10.3 | 14.0 | +1.8 / +1.8 / +1.5 dB, +3.7 / +1.9 / +0.9 ERB |
| G3 ff | 11.3 | **9.5** | -10.1 / -5.5 / -1.2 dB, -4.4 / -4.4 / -1.0 ERB |
| C4 ff | 14.7 | **14.1** | -12.9 / -4.3 / -0.3 dB, -8.2 / -3.5 / +0.0 ERB |

Where the contact is mild (0.1, G3-C4 ff) the start does what 26.2 asked: darker and slower, as
the real ones (-2 to -6 ERB, -2 to -5 dB at 60 ms). At B-flat 2 (0.3) the start overshoots and
is bright: B-flat 2's start (overshoot 2.2-2.5, the press 0.9) was fitted on the old lip. **v80**
keeps the law only at ff D3-C4 (`contact` 0.1, `contact_damp` 2; every other cell renders as
v74). The ladder (`ladder-v80-tinysol.txt`, `listener-v80.txt`):

| | v27 | v74 | v80 |
|---|---|---|---|
| TinySOL median ratio (features over 1.5) | 0.88 (6) | 0.80 (1) | 0.86 (6) |
| listener failures (sax / W2) | 0 / 0 | 0 / 0 | 0 / 1 (D3 ff BLUNT 3.15, takes' 95th pct 2.97) |

The features v80 loses are the colour's course over the dynamics, from three ff cells: brightening
soft to loud 1.09 -> 2.00, slope change soft to loud 1.06 -> 1.89, odd/even 1.29 -> 2.41,
frequency coherence 1.31 -> 2.02, pitch at 20 ms 1.17 -> 1.52, the centroid 0.61 -> 0.89.
Partials 2-5 after the fundamental hold (0.92, where v78 had 2.08). Rule I fails on TinySOL;
Iowa was not run (held out for a real candidate). **v74 stays.**

What was learned:

1. **The lip reading was wrong above B-flat 3 in rounds 24-25**; read cycle by cycle, v74's lips
   are shut 2-5 times too long at every measured column, and the harmonics of its opening are
   close to the measured ones above B-flat 3.
2. **The tissue's loss in contact is the closure's law** that moves the opening the measured way
   (shorter closure; B-flat 2's odd harmonics back), and it does darken and slow the ff start
   where it is mild.
3. **It cannot be added alone.** The held loud colour darkens with the start, so the ff
   steepening and colour knots (fitted on the old lip's flow) no longer give the takes'
   brightening soft to loud; B-flat 2's start (overshoot, press) needs refitting on the new lip.
   The closure is a lip rebuild (the contact law, then the steepening, the press and the start
   refitted on it, the colour targets on TinySOL), not one knob.

The soft precursor (item 2) and pp's bright start (item 3) were not modelled: item 1 is judged on
its own first, and it did not deliver. Item 2's source check was run once, read only
(`tb_precursor27.py`; `docs/winds/w2-brass-swap26/precursor-sources.txt`), and is inconclusive:

- The TinySOL brass files keep only ~40-55 ms before the onset, so most takes have no room
  to read a precursor (3 of the trombone's could be read).
- Iowa's notes, read with the segmentation's cut moved 150 ms back, also sit at -25 dB re the
  held note 30-5 ms before the onset (trombone, 98 takes). So the soft start is not TinySOL's
  alone: 26.2's "Iowa starts from silence" was the segmentation's cut.
- Iowa's runs are gated to digital silence between notes (floor -139 dB), so "rise over the
  floor" counts nearly every take.
- The lead window does not separate a plateau (a precursor) from the attack's own toe (an onset
  at 10 % of the peak puts the toe there). Its pitchedness is weak (0.30).

The next reading is the shape: a plateau before the main rise or not, per take.

## 28. Round 28 (2026-12-23): the lip rebuilt on the closure law

A branch of versions from v74 (left untouched). The order was the coordinator's: (1) freeze the
contact law on Copley & Strong's columns alone, D4 held out, the mp law above B-flat 3 a continuous
function of the dynamic, not a register switch; (2) refit on it, in order, the steepening and
colour knots, the press, B-flat 2's start, on TinySOL only (Iowa unread until a candidate is
frozen, read once); (3) a stopping rule fixed before the first fit; (4) the precursor and pp's
start after the lip is settled. Rounds 24-26's statements that rested on the old fold are marked
where they stand (24.1, 24.5, 25.1, 26.3).

### 28.0 The stopping rule (written before the first fit)

- **The law.** One scale `s` for both parts of the contact (`contact` 0.1 s, `contact_damp` 2 s,
  `contact_exp` 1.5), as one smooth function of the note and the blowing pressure:
  s = D (gamma / 1.6)^a exp(b (midi - 60)). Read at s = 0, 0.3, 1 and 3 on the ten columns other
  than D4 (s = 0 is v74, s = 1 round 27's reading); per column the cost interpolated in log s;
  D, a, b fitted once on the summed cost. D4 f and mp read once with the frozen law. No refit after
  D4.
- **The steepening and colour knots.** One sweep of three values of `steep_gain` per ff and mf
  cell whose lip the law changes, on the TinySOL neighbours' centroid (`tb_fit16.py fit --nb`);
  the best of the three is kept, no second pass.
- **The press.** One sweep of three values of `x0_rel` per cell where the press is on (0.9), on the
  neighbours' odd/even; one pass.
- **B-flat 2's start.** One sweep of three values of `overshoot` at B-flat 2 ff and mf, on the
  neighbours' attack peak; one pass.
- **The judgement.** The TinySOL ladder once. Only if it at least equals v74 (median 0.80, one
  feature over 1.5, no listener failure), Iowa once. If the rebuilt lip does not at least equal
  v74 on both within these fits, the round stops and reports which measured quantity is still in
  conflict.

### 28.1 The closure law, frozen (step 1)

Every column but D4 read at s = 0.3 and 3 (`lip-columns-s03.txt`, `lip-columns-s3.txt`), with
round 27's s = 0 (v74) and s = 1; cost per column (`tb_closure28.py fit`,
`closure-law-fit.txt`):

| column | gamma | s 0 (v74) | 0.3 | 1 | 3 | the law's s | the law's cost |
|---|---|---|---|---|---|---|---|
| B-flat 2 f | 1.96 | 118.2 | 65.8 | 51.3 | 68.2 | 0.97 | 51.6 |
| B-flat 2 mp | 0.75 | 87.1 | 53.7 | 35.0 | 22.3 | 3.0 (cap) | 22.3 |
| F3 f | 1.67 | 28.4 | 21.9 | 20.0 | 27.8 | 0.29 | 21.9 |
| F3 mp | 0.75 | 62.3 | 44.2 | 30.4 | 20.6 | 0.80 | 33.1 |
| B-flat 3 f | 1.50 | 38.8 | 28.0 | 22.8 | 31.3 | 0.12 | 31.9 |
| B-flat 3 mp | 0.75 | 17.7 | 12.6 | 58.3 | 71.4 | 0.29 | 12.6 |
| F4 f | 1.28 | 19.0 | 15.5 | 27.8 | 62.9 | 0.04 | 18.0 |
| F4 mp | 0.75 | 32.4 | 17.7 | 9.9 | 21.3 | 0.07 | 25.7 |
| A-flat 4 f | 1.19 | 22.7 | 15.3 | 23.6 | 37.2 | 0.02 | 21.3 |
| A-flat 4 mp | 0.75 | 23.0 | 22.1 | 53.1 | 86.5 | 0.04 | 22.8 |

**The law** (a grid over D, a, b on the summed cost of the ten columns): s = 0.076 (gamma /
1.6)^-1.25 exp(-0.20 (midi - 60)), capped at 3 (the largest s read); `contact` 0.1 s,
`contact_damp` 2 s, `contact_exp` 1.5. The summed cost goes from 450 to 261. The closure is
strongest low and soft and fades towards the top. The register switch is gone: at mp above
B-flat 3 the law gives s 0.04-0.3, which is where the small s helps. Frozen as **v81** (v74's
player, `closure_law`). By dynamic and note:

| s | F2 | B-flat 2 | D3 | G3 | C4 | F4 | B-flat 4 |
|---|---|---|---|---|---|---|---|
| pp | 3 (cap) | 3 (cap) | 2.75 | 2.78 | 0.77 | 0.28 | 0.10 |
| mf | 3 (cap) | 3 (cap) | 1.45 | 0.53 | 0.20 | 0.07 | 0.03 |
| ff | 2.29 | 0.97 | 0.49 | 0.21 | 0.09 | 0.04 | 0.02 |

**D4, held out, read once with v81:** f cost 14.9 (v74) -> **12.5** (closed 0.38, h2 -13.6, h3
-21.1 against 0.20 / -14.5 / -22.5); mp 9.7 -> **5.3** (0.27 / -22.2 / -24.8 against 0.15 /
-22.8 / -24.9). Both better, so the law holds out of sample. (Round 27 had read D4 at s = 1; the
law's s, 0.06 / 0.13, had not been read.) The closure is still longer than measured at every
column: 0.27-0.38 at D4.

### 28.2 The steepening refitted on the law (step 2a)

`tb_fit16.py fit v81 <cell> steep_gain cen <three values> --nb --to=v74`: the target is v74's own
centroid at the cell. That is the colour v74 fitted on the TinySOL neighbours (with half the
room), so no Iowa reading is needed. One sweep per ff and mf cell where the law's s is 0.1 or more
(`refit-steepening-v81.txt`):

| cell | s | v74 centroid | v81 centroid at the three values | kept |
|---|---|---|---|---|
| F2 ff | 2.29 | 643 | 333 / 328 / 321 (1.0 / 1.5 / 2.2) | 1.0 |
| B-flat 2 ff | 0.97 | 980 | 444 / 467 / 572 (0.77 / 1.15 / 1.7) | 1.7 |
| D3 ff | 0.49 | 852 | 646 / 1023 / 1946 (0.8 / 1.2 / 1.8) | 1.019 (met) |
| G3 ff | 0.21 | 1047 | 1109 / 2397 / 2940 (0.97 / 1.45 / 2.1) | 0.97 |
| F2 mf | 3 | 349 | 317 / 314 / 317 (1.0 / 1.6 / 2.5) | 1.0 |
| B-flat 2 mf | 3 | 508 | 279 / 279 / 267 (3.0 / 4.5 / 6.5) | 3.0 |
| D3 mf | 1.45 | 618 | 311 / 311 / 313 (2.33 / 3.5 / 5.0) | 2.33 |
| G3 mf | 0.53 | 563 | 514 / 565 / 796 (1.0 / 1.6 / 2.5) | 1.578 (met) |
| C4 mf | 0.20 | 684 | 696 / 924 / 2165 (1.0 / 1.6 / 2.5) | 1.0 |

**Where s is near 1 or more, the steepening no longer reaches the colour.** The closure's loss
takes the flow's harmonics, and the wave is too weak to steepen. At mf it does not steepen at
all: F2, B-flat 2 and D3 mf stay at 280-320 Hz whatever the gain, against v74's 350-620 and the
takes' 570-620. The same cells also leave their regime's start: B-flat 2 mf's grain 4.2 (take
0.15), slow wander 9.4, attack peak +17 dB; D3 mf's pitch at 20 ms -264 cents; F2 ff AIR and
GRAIN. **v82** = v81 with the three knots that moved (B-flat 2 ff 1.7, D3 ff 1.019, G3 mf 1.578).

### 28.3 The press refitted (step 2b)

`tb_fit16.py fit v82 <cell> x0_rel oe 0.9,0.6,0.3 --nb`: one sweep per cell where the press is on,
on the TinySOL neighbours' odd/even (`refit-press-v82.txt`):

| cell | take: centroid / odd/even | v82 at 0.9 / 0.6 / 0.3: centroid, gates | kept |
|---|---|---|---|
| F2 ff | 852 / -0.1 | 333 AIR GRAIN / 404 AIR / 415 AIR | 0.695 (met) |
| B-flat 2 ff | 848 / -1.7 | 572 AIR / 1501 ok / 1998 ok | 0.40 (met) |
| F2 mf | 581 / +0.2 | 317 / 365 / 387 (no AIR; grain 0.6 / 0.4 / 0.4) | 0.6 |
| B-flat 2 mf | 568 / -1.5 | 279 (grain 4.2) / 357 / 352 | 0.628 (met) |
| D3 mf | 620 / +1.2 | 311 / 324 / 326 | 0.539 (met) |
| F2 pp | 404 / -0.2 | 330 AIR GRAIN / 358 AIR / 385 AIR | 0.671 (met) |
| B-flat 2 pp | 414 / -3.3 | 350 AIR GRAIN / 346 AIR / 346 AIR | 0.9 |
| D3 pp | 408 / +1.1 | 263 AIR GRAIN / 254 AIR / 256 AIR | 0.9 |
| G3 pp | 353 / -4.4 | 237 / 238 / 247 | 0.776 (met) |
| C4 pp | 487 / -2.8 | 388 / 421 / 420 | 0.9 |

Lightening the press gives the low notes back their regime (B-flat 2 mf's grain 4.2 -> 0.14,
F2 mf's pitch at 20 ms -449 -> +1 cents), and at B-flat 2 ff the colour too. At mf and pp the
colour stays an octave low (D3 mf 324 against 620, D3 pp 256 against 408), and every pp cell from
F2 to D3 fires AIR at every press. **v83** = v82 with the press knots kept.

### 28.4 B-flat 2's start refitted (step 2c)

`tb_fit16.py fit v83 46ff overshoot pk 0.8,1.5,2.2 --nb` and `46mf ... 0.4,0.8,1.2`
(`refit-start-v83.txt`):

| cell | take: centroid / attack peak | v83 at the three values: attack peak, centroid, gates | kept |
|---|---|---|---|
| B-flat 2 ff | 848 / +7.6 | +5.0 / +7.3 / +9.6; 1920 Hz; AIR BLUNT / AIR / AIR | 1.607 (met) |
| B-flat 2 mf | 568 / +7.6 | +7.5 / +8.7 / +9.8; 339 Hz; AIR at all three | 0.457 (met) |

The start's peak is met at both, but it moves nothing else: B-flat 2 ff's colour stays at 1920 Hz
(the press refit's light 0.40 left it more than twice as bright as the take), B-flat 2 mf's at
339 Hz (an octave below), and both fire AIR whatever the overshoot (the lips shut 0.28-0.34 of
the cycle). **v84** = v83 with these two knots: the frozen candidate.

### 28.5 The judgement: v84 rejected on TinySOL, v74 stays

The TinySOL ladder, once (`deep_w2.py steps trombone --models trombone:v27,trombone:v74,trombone:v84
--held tinysol-trombone`; `ladder-v84-tinysol.txt`):

| | v27 | v74 | v84 |
|---|---|---|---|
| TinySOL median ratio (features over 1.5) | 0.88 (6) | 0.80 (1) | **1.01 (8)** |

The features over 1.5 (v74 -> v84): frequency coherence across partials 1.31 -> **4.52**,
brightening soft to loud 1.09 -> **4.13**, colour law within the note 2.30 -> **3.59**, pitch 20 ms
into the note 1.17 -> **2.44**, noise locked to the period 1.39 -> 1.75, partials 2-5 after the
fundamental 0.92 -> 1.69, period crest factor 0.65 -> 1.51, slope change soft to loud 1.06 -> 1.50.
Odd/even is the one colour feature that improves (1.29 -> 1.16). By 28.0's rule the rebuilt lip
does not equal v74 within its fits: **v84 is rejected, Iowa stays unread, v74 stays official.**
The listener's reading of v84 ran after the verdict and confirms it (`listener-v84.txt`):
16 failures at the saxophone's thresholds and 18 at W2's (v74: 0 / 0), nearly all AIR (F2-B-flat 2
at every dynamic, every pp cell to C4), with GRAIN at B-flat 2-C4 pp and a swell at D3 ff (ATTACK
244 ms against the slowest take's 152).

**The measured quantity still in conflict.** Copley & Strong's columns ask for a lip that is
shut only 5-20 % of the cycle, and at the low and soft notes the only term the model has that
shortens the closure that far is the tissue's loss in contact (s up to 3 at F2-D3 mf/pp). That
loss takes the upper harmonics out of the flow; the low notes then do not steepen, so:

- the colour's course over the dynamics breaks (the soft cells an octave dark: D3 mf 324 Hz
  against the takes' 620, D3 pp 256 against 408; ff, with s 0.02-0.5, keeps its brightness), hence
  the brightening soft to loud 4.13 and the slope change 1.50;
- the weak flow lets the bore's noise and the slow wander through, unlocked from the partials
  (frequency coherence 4.52, AIR at every pp cell F2-D3 and at B-flat 2 ff/mf);
- the start, fitted to the peak, lands off pitch (pitch at 20 ms 2.44).

The area's motion improved (the summed column cost 450 -> 261, D4 held out better at f and mp);
the radiated sound did not. **The columns and the takes pull the one loss term in opposite
directions at the low, soft notes.**

### 28.6 Parked: the lip's physics (rounds 26-28), and the stiffer lip as future work

Three rounds moved the lip's measured motion towards Copley & Strong and each cost the sound
(v78 26.3, v80 27.3, v84 28.5; v74 stayed through all three). The lip is parked; nothing below
is started.

**Future work: a closure from a stiffer lip, not from tissue loss.** The evidence:

- The loss does the closing (27.2: `contact` 0.03 and 0.1 read alike; the loss gives B-flat 2 its
  third harmonic) and the loss darkens the flow (28.2: F2-D3 mf 280-320 Hz whatever the
  steepening, where s is 1 or more).
- A stiff contact alone (1.0) shortens the closure towards the measured share but leaves the
  opening as pure as a sine (27.2: h2 -24, h3 -35 against -12 / -20), so contact stiffness as
  written is not it either.
- What would satisfy both: a lip whose closing phase is shortened by its own restoring force
  (a stiffer outward mode or a nonlinear stiffness on the opening, so the lips spend less time
  pressed together without losing energy there), leaving the flow's harmonics to the opening's
  shape. Its test: closed share 0.05-0.20 at the columns with h2/h3 within 3 dB, and the soft
  low notes' centroid within the TinySOL neighbours' spread before any refit of the steepening.

## 29. Round 29 (2026-12-24): the attack, on v74

The attack is still the largest gap (26.1: 2.13 times two real trombones' distance, farther in
21 of 21 cells). The coordinator's order: (1) the soft precursor, its shape per take in both
sources with the segmentation's cut moved back, to decide whether it is the player's; if it is,
sized on TinySOL and judged alone; (2) pp's bright start (+3.8 ERB at B-flat 2 pp, 26.2), its
causes ranked by swaps before anything changes. Every change is confined to the first ~150 ms, so
v74's held note stays bit-identical after it.

### 29.0 The stopping rule (written before the first reading)

- **Confined by construction.** A candidate is v74's own render with only its start replaced
  (`start_splice` in `lip_trombone.py`): the variant (v74 with start-only overrides) is rendered,
  aligned to v74 within half a period at the splice, and crossfaded into v74's render by a raised
  cosine over 120-150 ms after the tongue; from 150 ms on the samples are v74's, bit for bit (checked
  on every candidate cell). The precursor is added only in the render's pre-roll, before the
  tongue (v74 is silent there), so it touches no sample of v74's note.
- **Step A, the precursor's shape (read once, no fit).** `tb_attack29.py shape`: every trombone take
  in TinySOL and Iowa (Iowa's cut moved 150 ms back), the 2 ms RMS level each ms from the earliest
  readable time to 40 ms after the onset. Per take: the lead's level (30-5 ms before the onset) re
  the held note; the lead's slope against the main rise's (dB/ms; the main rise from the onset to
  -6 dB re held); the plateau's length (how long before the main rise the level stays within 6 dB of
  the lead's); the lead's pitchedness at the note (autocorrelation at the period) and its centroid.
  **It is the player's only if, in both sources:** (1) at least half the readable takes show a
  plateau (the lead's slope at most 0.3 of the main rise's, and where the floor is readable, the lead
  10 dB or more above it); (2) the plateaus' median level agrees within 6 dB between the sources;
  (3) the lead is pitched at the note (median 0.5 or more) in both. Otherwise it is not modelled.
- **Step A2, only if the player's.** One switch, the precursor sized from step A's TinySOL medians
  (level per dynamic, the plateau's length): no sweep. Judged alone: the TinySOL ladder once; Iowa
  once only if it at least equals v74 (median 0.80, one feature over 1.5, no listener failure).
- **Step B, pp's bright start: the ranking first (read only, one pass).** `tb_attack29.py rank` at
  the seven pp cells: each suspect switched off (to its held value) in the start only, spliced into
  v74; read the centroid re held at 20 / 40 / 60 ms and the attack distance (`att`, JND) to the
  TinySOL take. Suspects, fixed now: the tongue's overshoot, the tongue's ramp (`t_tongue`), the press
  set before the tongue, the steepening's following of the start's pressure, the lip's start
  damping, the breath's noise at the start. One pass, no second list.
  *(Amended before the ranking was read: `start_damp` is off at every pp cell in v74, so there is
  nothing to switch off; the tongue's gap, the lips held apart at the release (`tongue_gap` 3, on at
  every cell), takes its place. The swaps: `overshoot` pp 1.2 -> 0; `t_tongue` 3 -> 30 ms;
  `press_follow` 1 -> 0, the press at the held pressure from the start (no press at F4-B-flat 4 pp,
  where `x0_rel` is 0); `steep_off`, the steepened part dropped; `tongue_gap` 3 -> 0; `noise` -> 0.)*
- **Step B2.** The top-ranked suspect only (if it closes at least a third of B-flat 2 pp's start
  excess): one sweep of three values per pp cell on the take's centroid re held at 20-40 ms, the best
  of three kept, frozen; the TinySOL ladder once; Iowa once only if it at least equals v74.
- **Then stop.** The two candidates are judged apart; together only if each passes alone. If
  neither passes, the round stops and reports which measured quantity is still in conflict.

### 29.1 The precursor's shape: the recording's floor, not the player (step A)

`tb_attack29.py shape` (`docs/winds/w2-brass-swap26/precursor-shape.txt`):

| source | takes read | plateau | lead re held | lead, dBFS | held, dBFS | pitched | centroid re held |
|---|---|---|---|---|---|---|---|
| TinySOL | 3 of 116 | 3 | -26.1 dB | -65.6 | -33.5 | (too short) | -5.0 ERB |
| Iowa, all | 98 | 43 (44 %) | -29.2 dB | -65.3 | -34.3 | 0.22 | +12.5 ERB |
| Iowa pp | 32 | 23 | -20.4 dB | -68.0 | -47.6 | 0.05 | +16.2 ERB |
| Iowa mf | 33 | 14 | -31.1 dB | -65.3 | -34.0 | 0.41 | +7.1 ERB |
| Iowa ff | 33 | 6 | -34.6 dB | -64.5 | -25.9 | 0.39 | -7.9 ERB |

- **TinySOL cannot be read**: 113 of its 116 trombone takes keep less than 35 ms before the onset,
  so the 30-5 ms lead is not there to read. The three that can be read sit at -55 to -67 dBFS.
- **Iowa's lead is a fixed level**: -64 to -68 dBFS at every dynamic, while the held note moves
  22 dB (-48 to -26 dBFS). That is why it reads -20 dB re held at pp and -35 at ff. It is not
  pitched (0.05 at pp, where it is a plateau most often) and is bright (+16 ERB above the held
  note's centroid at pp): hiss. A player's precursor would scale with the breath and sound at the
  note. This one is the recording's noise floor, let in when the gate opens before the note
  (between notes the runs are gated to digital silence, -139 dB).
- Against 29.0: criterion 1 fails (Iowa 44 %, TinySOL unreadable) and criterion 3 fails (pitched
  0.22). **Not the player's: the precursor is not modelled.** 26.2's "soft start 20-30 ms before the
  onset at -15 to -27 dB" was read through the loudness model's time course on four cells. Its
  integration window reaches back from the attack, and the floor is under it. Nothing in either
  source shows a pitched buzz before the tongue.

### 29.2 pp's start: the suspects ranked (step B)

`tb_attack29.py rank v74` (`docs/winds/w2-brass-swap26/rank-pp-start.txt`). Each suspect is
spliced into v74's own render. v74 was checked IDENTICAL (`tb_bitid`, B-flat 2 and F4, all three
dynamics) after the code change, and every spliced render keeps v74's samples bit for bit after
150 ms. Excess = the model's centroid re held minus the take's, mean over 20-40 ms of the course
(t 0 = 20 ms before the onset):

| pp cell | v74 excess | overshoot 0 | t_tongue 30 ms | press_follow 0 | steep_off | tongue_gap 0 | noise 0 |
|---|---|---|---|---|---|---|---|
| F2 | +2.59 | +2.25 | +0.85 | +2.61 | +2.56 | **+0.82** | +2.60 |
| B-flat 2 | +3.08 | +2.67 | +1.35 | +2.89 | +3.06 | **+1.32** | +3.10 |
| D3 | +0.71 | +0.23 | -1.21 | +0.49 | +0.68 | -0.97 | +0.70 |
| G3 | +1.92 | +1.64 | +0.45 | +1.75 | +1.90 | **+0.10** | +1.94 |
| C4 | +0.31 | -0.12 | -1.51 | -0.01 | +0.30 | -1.91 | +0.32 |
| F4 | -3.45 | -4.33 | -4.66 | -3.45 | -3.45 | -2.88 | -3.49 |
| B-flat 4 | -2.48 | -3.96 | -3.81 | -2.48 | -2.51 | -3.77 | -2.44 |

The attack distance (`att`, JND, v74 -> gap): F2 11.83 -> 11.30, B-flat 2 14.89 -> 14.75, D3 15.76
-> 15.46, G3 15.18 -> 15.05, C4 13.92 -> 14.68, F4 8.87 -> 10.11, B-flat 4 8.31 -> 7.58.
`t_tongue` lowers F4 / B-flat 4's (8.87 -> 6.29, 8.31 -> 6.75) and raises every lower cell's.

- **The tongue's gap is the bright start.** Lips held apart at the release (`tongue_gap` 3) start
  the low pp notes on an open, bright flow. Off, B-flat 2's excess falls 3.08 -> 1.32 (more than
  the third 29.0 asks), F2's 2.59 -> 0.82 and G3's 1.92 -> 0.10. It overshoots where the excess
  was small (D3 -0.97, C4 -1.91). The overshoot, the press, the steepening and the noise each move
  it by 0.5 ERB or less. `t_tongue` darkens as much, but it also takes the start 4-7 dB down.
- **"pp starts bright" holds only up to G3.** F4 and B-flat 4 pp start too dull (-3.45 / -2.48)
  and too slow (-14 / -16 dB at 20 ms against the takes' -10 / -7). The gap does not cure that.
- **The attack distance barely moves while the brightness error halves.** At 10 ms of the course
  v74 reads -12.4 ERB where the take reads +1.0. That is the span before the onset, where the take
  holds its recording floor (29.1) and v74 is silent. That floor may dominate the attack distance,
  which leads to the amendment below.

### 29.0 amended (2026-12-24, before any candidate was read with it)

- **The attack distance with the floor equalised.** Before any fit, the attack distance and round
  26's yardstick are read three ways on the same short window (`tb_attack29.py floor v74`):
  - `raw`: round 26's reading;
  - `floor`: each side given the other's own measured floor. The floor is the clip from its start
    to 10 ms before its onset, as a noise of that spectrum and level re held, over the whole clip.
    The model gets the take's floor; the take gets nothing, since v74 has none; the two real
    trombones get each other's.
  - `gated`: the span before 5 ms ahead of the onset silenced in all three.

  **`floor` is this round's reading** (it equalises the recording and removes no sample of a take);
  `gated` is its check. Round 26's 2.13x (attack) and 1.61x (total) are restated with it in 29.3.
  Every candidate's attack distance from here on is the `floor` reading.
- **Step B2's scope.** The tongue's gap only, three values per pp cell, F2 to C4. F4 and B-flat 4 pp
  stay as v74 in this candidate. A `t_tongue` change at F4-B-flat 4 pp would be a separate candidate
  with its own rule, written before it is fitted, and judged alone.
- **Second amendment (after v85's ladder, before v86 was rendered).** v85 equals v74 on TinySOL
  but fails the listener once (29.5), so it fails the rule, and the rule is not relaxed. One repair
  is allowed: **v86 = v85 with F2 pp's gap put back to v74's 3**, nothing refitted (it removes a
  change rather than adding one). Then `same` against v74, the TinySOL ladder once, the listener;
  Iowa once only if it at least equals v74 with 0 / 0 failures. If v86 fails anything, v74 stays
  and round 29 closes: no third version.

### 29.3 Round 26's yardstick read again: the floor equalised, the span before the onset gated

`tb_attack29.py floor v74` (`floor-reading.txt`; median of the per-cell ratios model / other
trombone, cells where the model is farther):

| reading | attack (JND, model / other) | ratio | total | ratio |
|---|---|---|---|---|
| raw (round 26) | 10.4 / 3.9 | 2.13 (21/21) | 12.9 / 8.0 | 1.61 (21/21) |
| floor | 10.4 / 4.0 | 2.13 (21/21) | 12.9 / 8.2 | 1.60 (21/21) |
| gated, 5 ms before the onset | 10.4 / 6.0 | 1.36 (18/21) | 13.3 / 8.9 | 1.23 (20/21) |

- `raw` reproduces round 26's 2.13 / 1.61 exactly, which checks the reading.
- **`floor` is not a valid equalisation and is not the corrected number.** In 17 of the 21 cells
  the TinySOL take keeps less than 15 ms before its onset, so it has no readable floor (from its
  start to 10 ms before the onset), and the model received nothing. Its 2.13 is `raw` again. The
  amendment's choice of `floor` as the reading is withdrawn for that reason.
- **`gated` gives 1.36 (attack) and 1.23 (total), but not by bringing the model closer.** The
  model's median attack distance stays at 10.4. What grows is the two real trombones' distance
  (3.9 -> 6.0), because gating cuts each one's start differently. The idea that the recording's
  floor inflated the model's distance is not supported. Gating may also cut part of a real
  attack's toe, or add a hard edge where the two onset estimates differ, so its sensitivity to the
  gate's position is read at 5, 15 and 25 ms before the onset (29.5).
- **What gating does show, cell by cell (attack, model / other):** pp from B-flat 2 to C4 is
  already about as far as another real trombone (15.5 / 15.2, 17.5 / 17.3, 16.9 / 19.8,
  15.1 / 16.7). The loud attacks are not: F2 ff 10.4 / 2.6, G3 ff 6.8 / 2.3, C4 ff 10.4 / 3.8,
  F4 ff 13.1 / 3.7, F4 mf 12.8 / 5.1. The attack's gap is the loud attack. A caution on the pp
  cells: their agreement under gating comes from the other trombone's distance doubling (B-flat 2
  pp 7.4 -> 15.2, D3 7.0 -> 17.3, G3 10.1 -> 19.8, C4 9.5 -> 16.7), while the model's rose a
  little (14.9 -> 15.5). The real pp attacks rise slowly, so a gate placed from the 10 % onset
  likely cuts a long toe differently in each. The ff cells barely move under gating, which is why
  their gap is the one to trust.
- **The corrected statement, until 29.5:** the attack gap lies between 1.4x (gated) and 2.1x
  (raw) the gap between two real trombones, and the total between 1.2x and 1.6x.

### 29.4 Step B2: the tongue's gap fitted, v85 frozen

`tb_attack29.py fit v74 <note> tongue_gap <three values>` (`fit-gap-pp.txt`; the excess is the
start's centroid re held minus the take's, mean over 20-40 ms of the course; `att` read with the
take's floor, which, as 29.3 found, is mostly absent, so it is the raw reading):

| pp cell | v74 (gap 3) | the three values: excess | kept | excess | att v74 -> kept |
|---|---|---|---|---|---|
| F2 | +2.59 | 0: +0.82, 0.5: +2.03, 1.0: +2.19 | 0 | +0.82 | 11.83 -> 11.30 |
| B-flat 2 | +3.08 | 0: +1.32, 0.5: +2.30, 1.0: +2.57 | 0 | +1.32 | 14.89 -> 14.75 |
| D3 | +0.71 | 1.0: +0.14, 1.75: +0.46, 2.5: +0.63 | 1.0 | +0.14 | 15.76 -> 15.77 |
| G3 | +1.92 | 0: +0.10, 0.5: +0.82, 1.0: +1.23 | 0 | +0.10 | 15.18 -> 15.05 |
| C4 | +0.31 | 2.0: +0.05, 2.5: +0.20, 2.8: +0.27 | 2.0 | +0.05 | 13.92 -> 14.11 |

Every variant sounds its note. The gap's effect is not linear: half the gap (0.5) keeps most of
the brightness, and only removing it darkens the start. The start is also 1.5-3 dB softer at
20-40 ms without the gap (B-flat 2 -7.4 / -2.7 dB against v74's -5.4 / -1.1; the take -7.6 /
-4.4), so it moves the level the takes' way too. **v85** = v74 with these knots through
`start_splice` (F4 and B-flat 4 pp keep 3 and render as v74, as do mf and ff).

### 29.5 v85 judged: TinySOL equal, one listener failure; v86

The TinySOL ladder, once (`ladder-v85-tinysol.txt`): v85 0.80 with 1 feature over 1.5, the same as
v74. Only the start's features move: fundamental rise 10-90 % 0.79 -> 0.69, pitch wander and flutter
within 0.02. The median over every set goes 0.95 -> 0.93. **The listener** (`listener-v85.txt`):
one cell fails, F2 pp BLUNT. Its attack peaks +1.7 dB over the steady level, against the paired
take's +7.4 and the takes' median +6.9 (W2 5.66 against the takes' 95th percentile 3.72, and
5.21 against 2.97). v74 had 0 / 0. **v85 fails the rule as written; Iowa stays unread.**

At F2 pp the take's attack peaks well over its steady level and v85's no longer does. **The gap was
also giving F2's attack its peak**: the lips held apart let a burst through before the regime
settles. That matters for round 30 (the loud attack): the gap is one lever on both the start's
brightness and its peak, and the two cannot be set apart with it.

v86, the one repair the second amendment allows (F2 pp back to v74's gap 3, nothing refitted), is
judged in 29.6.

### 29.6 v86 judged: 0.01 over the rule; v74 stays, round 29 closed

`tb_attack29.py same v86 v74` (`same-v86.txt`):
- Every mf and ff cell, and F2, F4 and B-flat 4 pp, is IDENTICAL to v74 byte for byte.
- The four changed pp cells differ only before 150 ms: after it, the largest difference is
  3.6e-07 of the peak once the files' peak scaling is undone.
- G3 pp's scaling constant is 1.5034, because the new start no longer holds the file's peak. Any
  listening page must therefore be loudness-matched, not peak-matched.
- `same v85 v74` reads the same after the import fix.

The TinySOL ladder, once (`ladder-v86-tinysol.txt`): **v86 0.81 with 1 feature over 1.5, against
v74's 0.80 with 1.** The listener: 0 / 0. Over every set: 0.92 against v74's 0.95. Partials 2-5
after the fundamental: 1.08 -> 0.85.

**Verdict.** 29.0's rule (as 28.0's) says the median must be at most 0.80. v86 fails it by 0.01,
and the rule is not relaxed after seeing the number. **v74 stays official, Iowa stays unread, and
round 29 closes with no third version.** v86 is recorded as the best pp start so far: B-flat 2,
D3, G3 and C4 pp with the tongue's gap fitted, the held note v74's. Its four notes can go before
the owner's ear, which outranks the rule, as a section of the next trombone page, loudness-matched
(G3 pp especially).

The 0.01 has no defined meaning yet, because the ladder has no stated tolerance. From round 30 on,
the rule fixes beforehand how a difference on the median is treated (30.0).

### 29.7 The gate's position: round 26's 2.13 / 1.61 stand

`tb_attack29.py gatesens v74` (`gatesens.txt`; median of the per-cell ratios, model / other
trombone, the span before the gate silenced in all three clips):

| gate before the onset | attack (model / other) | ratio | total | ratio |
|---|---|---|---|---|
| 5 ms | 10.4 / 6.0 | 1.36 | 13.3 / 8.9 | 1.23 |
| 15 ms | 10.4 / 4.0 | 1.99 | 12.9 / 8.0 | 1.56 |
| 25 ms | 10.4 / 3.9 | 2.13 | 12.9 / 8.0 | 1.61 |
| none (raw, round 26) | 10.4 / 3.9 | 2.13 | 12.9 / 8.0 | 1.61 |

The model's distance hardly moves with the gate. The two real trombones' distance does: a gate
5 ms before the 10 % onset cuts the real pp attacks' slow toes, each differently. By 25 ms the
gate changes nothing. **Round 26's 2.13x (attack) and 1.61x (total) stand**, and 29.3's interim
"1.4-2.1x" is withdrawn. The attack's gap is real and lies in the loud attacks (29.3: F2 ff 10.4 /
2.6, F4 mf 12.6 / 3.2, F4 ff 13.2 / 3.7, C4 ff 10.4 / 3.7, G3 ff 6.8 / 2.3).

What round 29 learned:
1. The soft precursor in the takes is the recording's floor, not the player.
2. pp's bright start up to G3 is the tongue's gap. Fitted, it halves the start's brightness error,
   holds the TinySOL median to within 0.01 and passes the listener once F2 keeps its gap.
3. At F2 the same gap gives the attack its peak: one lever sets both the start's brightness and
   its peak.
4. The `start_splice` construction holds: four notes' starts changed with every other sample
   identical.

**Iowa as held out.** Iowa was read as a whole for v74 (round 20), for v78 (26.3) and for round
26's yardstick and this round's floor reading, which use its takes cell by cell as "the other
trombone". No knot was fitted on it, and it was never used to choose between values inside a
step. But it has steered decisions: v78 was rejected on it, and the attack's ranking is stated
against it. So it is held out for fitting, not for design: a candidate's Iowa reading is still a
check no fit has seen, but it is no longer a blind test of the method's choices, and its weight
in rule I should be read as a strong check rather than an untouched judge.

## 30. Round 30 (2026-12-24): the loud attack, on v74

The attack's gap stands at 2.13 times two real trombones' distance (29.7), and it lies in the
loud attacks. The worst cells (attack JND, v74 / the other trombone): F2 ff 10.4 / 2.6, F4 mf
12.6 / 3.2, F4 ff 13.2 / 3.7, C4 ff 10.4 / 3.7, G3 ff 6.8 / 2.3. The real ones reach the held
level more slowly and stay darker through the first 100 ms (26.2). v74 is at the held level and
brightness by 60 ms and overshoots both. v78's slower breath (26.3) helped F4 and B-flat 4 ff
but made partials 2-5 lag the fundamental on Iowa (1.31 -> 2.08). The lip's closure stays parked
(28.6).

### 30.0 The stopping rule (written before the first reading)

- **Confined by construction.** Every change goes through `start_splice` on v74. From 150 ms
  after the tongue the samples are v74's, checked with `tb_attack29.py same` on every candidate.
- **Step 1, the ranking (read only, one pass).** `tb_attack30.py rank` on the eight loud cells:
  F2, B-flat 2, D3, G3, C4, F4 and B-flat 4 ff, and F4 mf. Each suspect is switched in the start
  only and spliced into v74. The suspects, fixed now:
  - the tongue's overshoot -> 0;
  - the tongue's ramp `t_tongue` -> 30 ms;
  - the tongue's gap -> 0 (29.5: at F2 pp it set both the start's brightness and its peak, so its
    effect on the peak is read alongside);
  - the press following the pressure (`press_follow`) -> 0;
  - the steepened part dropped (`steep_off`);
  - the breath's noise -> 0;
  - the breath's slow arrival `settle` (0.5, 80 ms), start-only this time.

  Per variant, against the TinySOL take, the readings are:
  - the loudness and the centroid re held at 30, 60 and 100 ms of the course, and their excess
    over the take (mean over 30-100 ms);
  - the attack's peak over the steady level;
  - the attack distance (`att`, round 26's raw reading, which stands);
  - **partials 2-5 after the fundamental** (ms, the median of `t20` over partials 2-5, as the
    ladder reads it).
- **Partials 2-5 gate, from the first reading.** A suspect is eligible only if, at no ranked cell,
  it puts partials 2-5 more than 5 ms later than both v74's reading and the take's.
- **Step 2, the fit.** The eligible suspect that lowers the attack distance most, summed over the
  eight cells, and only if it lowers it at five of them or more. Its one knot, three values per
  loud cell, on the attack distance to the TinySOL take; the best of three is kept, provided it
  passes the partials 2-5 gate. One pass. The other mf cells and every pp cell stay v74.
- **The ladder's tolerance, measured before any candidate is read.** v74 rendered again with
  another seed (`seed_offset`, every other parameter the same) and put through the same TinySOL
  ladder. Its distance from v74's median, `d`, and its count of features over 1.5 are the ladder's
  own noise. From round 30 on, "at least equals v74" means:
  - the median at most 0.80 + d;
  - at most one feature over 1.5;
  - 0 / 0 listener failures;
  - partials 2-5 after the fundamental at most v74's (0.92) + d.

  A median difference within d is a tie. A tie passes only if the count and the listener pass.
- **The judgement.** Freeze; `same`; the TinySOL ladder once; the listener; Iowa once only if it
  at least equals v74 as defined above. If it does not, v74 stays and the round reports the
  measured quantity still in conflict; no second candidate.

### 30.1 The loud attack's suspects ranked (step 1)

`tb_attack30.py rank v74` (`rank30-loud.txt`). Every spliced render keeps v74's samples after
150 ms. The attack distance (`att`, JND) per cell:

| cell | v74 | overshoot 0 | t_tongue 30 ms | gap 0 | press_follow 0 | steep_off | noise 0 | settle |
|---|---|---|---|---|---|---|---|---|
| F2 ff | 10.42 | 18.65 | 12.81 | 9.54 | 10.67 | 12.73 | 10.60 | 17.14 |
| B-flat 2 ff | 6.15 | 12.67 | 7.66 | 7.42 | 6.99 | 7.19 | 6.14 | 10.97 |
| D3 ff | 8.70 | 9.63 | 3.67 | 3.70 | 8.70 | 11.11 | 8.80 | 12.30 |
| G3 ff | 6.81 | 5.88 | 7.04 | 6.36 | 6.81 | **4.43** | 6.83 | 6.56 |
| C4 ff | 10.33 | 9.82 | 9.64 | 9.64 | 10.33 | **5.42** | 10.29 | 7.48 |
| F4 ff | 13.17 | 13.17 | 13.30 | 13.26 | 13.17 | **7.44** | 13.22 | 10.27 |
| B-flat 4 ff | 9.95 | 7.33 | 7.90 | 7.65 | 9.95 | 8.14 | 9.95 | 5.37 |
| F4 mf | 12.76 | 12.76 | 11.82 | 11.92 | 12.76 | **9.88** | 12.78 | 11.31 |
| sum | 78.3 | 89.9 | 73.7 | 69.5 | 79.0 | **66.3** | 78.6 | 81.4 |

Partials 2-5 after the fundamental (ms; v74 / the take / the suspect where the gate fails):
- `t_tongue`: D3 ff 0.5 / 2.0 / 47.5, G3 ff 40.5, C4 ff 32.0.
- `gap`: D3 ff 35.5, G3 ff 29.5, C4 ff 27.0.
- `settle`: F4 ff 21.5 / 14.0 / 43.5, B-flat 4 ff 43.5, F4 mf 48.5.

All three fail the partials 2-5 gate: each delays the upper partials. `steep_off` stays within
0.5-2 ms of v74 everywhere. The overshoot lowers the distance at three cells only. **`steep_off` is
the suspect:**
- It lowers the attack distance at five cells: G3, C4, F4 and B-flat 4 ff, and F4 mf.
- It worsens the three low ones: F2, B-flat 2 and D3 ff.
- It keeps partials 2-5 in the gate.

At those five cells it takes the start's loudness and centroid down through the first 100 ms
(C4 ff 30-100 ms: centroid excess +0.95 -> -3.86 ERB, loudness +0.22 -> -2.50 dB). But removing the
steepened part entirely overshoots: C4 ff ends the first 100 ms at -4.92 ERB against the take's
-0.44. So the fit needs a start-only steepening amount, not off. v74's high ff attacks also peak
over the steady level (F4 / B-flat 4 ff +3.7 / +3.2 dB) where the takes do not (-2.5 / -1.6).

### 30.2 The ladder's tolerance: one seed cannot separate the recent candidates

v74 rendered on another seed (`v74s`, `seed_offset` 7919, every parameter v74's) through the same
TinySOL ladder (`tol-ladder.txt`):

| | v74 | v74s |
|---|---|---|
| median ratio, TinySOL (features over 1.5) | 0.80 (1) | 0.93 (2) |
| median ratio, every set (over 1.5) | 0.95 (2) | 1.03 (5) |
| partials 2-5 after the fundamental | 0.92 | 1.31 |

So `d` = 0.13. **30.0's tie rule is not applied with it**: a tolerance of 0.13 would let almost
anything pass. What it does say:
- A one-seed ladder cannot separate the recent candidates.
- v74's 0.80 is partly a lucky draw, since v74 was picked as the best of many on that seed.
- Rulings decided by a few hundredths are in doubt: v86 (0.81 against 0.80) and v78 (Iowa 1.22
  against 1.21) above all.

**What the seed moves** (`tb_seed30.py compare v74 v74s`, `seed-compare.txt`):
- **No cell changes regime.** The lip scale, the slide, the closed share, the fundamental and the
  odd/even are the same in every cell to within the noise (closed share within 0.01, lip scale
  within 0.02).
- **The features that move are those set by the noise draw.** Frequency coherence across
  partials 1.31 -> 2.57 (F4 pp 0.47 -> 0.66, F4 mf 0.92 -> 0.73, B-flat 4 mf 0.60 -> 0.74, F2 pp
  0.81 -> 0.68). Colour law within the note 2.30 -> 2.97 (C4 ff 1.79 -> 3.91). Level and pitch
  flutter 10-30 Hz 0.53 -> 1.15 and 0.34 -> 0.79. The start's draws: pitch 20 ms into the note at
  B-flat 2 pp +414 -> +80 cents (take +55); the fundamental's rise at F2 pp 381 -> 31 ms (take 38)
  and F2 ff 29 -> 260 ms (take 0).
- These are features a single render reads once. The breath's wander, the flutter and the
  turbulence enter them through one random path, and on the start the lip can catch or miss its
  regime by a few ms.

**F2 ff's "sounds False"** in 30.1 (`tb_seed30.py why 41 ff v74 3.4`): at 3.4 s the render's
pitch stays within 3 cents of F2 throughout, but the window-by-window subharmonic f0 reads
174 Hz (the octave) in most 0.4 s windows after 0.5 s. F2 ff's fundamental is weak against its
second partial (odd/even -5.6 dB), so the octave detector flips. On the ladder's 2.5 s render the
whole-clip reading is 87 Hz, which is why the ladder counts 21 of 21. It is the detector at its
border, not a regime change.

### 30.0 amended: the judgement on several seeds (before any new candidate)

- **Paired seeds.** Every version is judged on the same four seeds, fixed now before any of them
  is read: `seed_offset` 7919, 15401, 23003, 30011 (`<version>r1`-`r4`). The original seed (the
  one v74 was selected on) is reported apart, not judged.
- **Per seed:** the TinySOL ladder (median ratio, count over 1.5, partials 2-5) and the Iowa
  ladder, read under the same scheme. Iowa has now been read more often than TinySOL's design
  allows; it is a check, not a blind judge (29.4).
- **The comparison is paired by seed.** For each seed, the version's value minus v74's. Report the
  mean of the four differences, their standard deviation, and the 95 % interval (t with 3 degrees
  of freedom, mean +- 3.18 sd / 2).
- **The number of seeds is set from the spread.** After the four, the smallest difference the
  scheme can detect is 3.18 sd / 2. If that is over 0.05 on the median, four more seeds are added,
  fixed now: 38069, 45007, 52021, 60013.
- **The rule.** A version at least equals v74 when its paired mean difference on the median is at
  most 0, its mean count is not higher, and its listener failures summed over the seeds are not
  more than v74's. It beats v74 (rule I) when both TinySOL and Iowa paired means are below 0. The
  difference is established when the interval excludes 0; otherwise it is not separable, and the
  owner's ear decides.
- **Re-judged first, under this scheme:** v74, v78 and v86. v70 is left out: it needs 84 new
  renders, against 6 for v78 and 4 for v86, which differ from v74 only at those cells. v80 and v84
  failed by 0.06 and 0.21 and need no re-run unless the spread is that large.
- **Then the fit (step 2).** A start-only steepening amount, G3 and up, three values per cell. The
  attack must not end too dark: the centroid re held at 100 ms is reported against the take's
  beside the attack distance. The candidate is judged on the four seeds as above.

### 30.3 v74, v78 and v86 on four paired seeds

`tb_seed30.py table v78,v86 0,1,2,3,4` (`seeds-table.txt`, `seeds-listener.txt`). The
construction was checked first: v78r1 at D3 ff and v86r1 at F2 pp render IDENTICAL to v74r1, so
their cells shared with v74 are v74's own renders.

| TinySOL: median (over 1.5), partials 2-5 | seed 0 | 1 | 2 | 3 | 4 |
|---|---|---|---|---|---|
| v74 | 0.80 (1) 0.92 | 0.93 (2) 1.31 | 0.91 (4) 1.08 | 0.91 (4) 0.92 | 0.93 (4) 1.04 |
| v78 | 0.77 (1) 1.31 | 0.93 (4) 1.62 | 0.83 (5) 1.27 | 0.93 (5) 1.62 | 0.92 (5) 1.65 |
| v86 | 0.81 (1) 0.85 | 0.93 (3) 0.85 | 0.85 (3) 0.77 | 0.85 (4) 0.62 | 0.91 (4) 0.62 |

| Iowa: median (over 1.5), partials 2-5 | seed 0 | 1 | 2 | 3 | 4 |
|---|---|---|---|---|---|
| v74 | 1.21 (6) 1.31 | 1.18 (7) 1.46 | 1.22 (5) 1.42 | 1.15 (7) 1.54 | 1.12 (8) 1.54 |
| v78 | 1.22 (7) 2.08 | 1.19 (8) 2.00 | 1.22 (6) 2.19 | 1.15 (7) 2.15 | 1.12 (8) 2.12 |
| v86 | 1.10 (6) 0.85 | 1.18 (7) 1.46 | 1.17 (5) 1.12 | 1.13 (6) 1.12 | 1.10 (6) 1.04 |

Paired over seeds 1-4, the version minus v74 (mean, 95 % interval):

| | TinySOL median | count over 1.5 | partials 2-5 | Iowa median | Iowa count | Iowa partials 2-5 |
|---|---|---|---|---|---|---|
| v78 | -0.020 [-0.084, +0.045] | **+1.25 [+0.45, +2.05]** | **+0.45 [+0.07, +0.83]** | +0.003 | +0.50 | **+0.63 [+0.46, +0.79]** |
| v86 | -0.038 [-0.083, +0.007] | 0.00 [-1.30, +1.30] | **-0.375 [-0.50, -0.25]** | -0.025 [-0.063, +0.014] | -0.75 | -0.31 [-0.66, +0.04] |

The listener's failures summed over seeds 1-4 (the saxophone's thresholds / W2's): v74 20 / 20,
v78 22 / 20, v86 20 / 20 (per seed 7 / 8, 5 / 5, 4 / 4, 4 / 3 for v74; 7 / 8, 5 / 5, 4 / 4,
4 / 3 for v86; 8 / 8, 5 / 5, 5 / 4, 4 / 3 for v78).

- **v74's true level is TinySOL 0.92** (sd 0.012 over the four seeds), not 0.80, and Iowa 1.17
  (sd 0.043). Its 0 / 0 listener on the original seed was also a good draw: 3 to 8 failures on
  the four judging seeds. The smallest difference the four seeds detect on the median is about 0.045
  (3.18 x 0.028 / 2), under 30.0's 0.05, so no more seeds are added.
- **v78 is out for good.** Its median is not separable from v74's, but it is worse on two
  established counts: more features over 1.5 (+1.25) and partials 2-5 later on both sets (+0.45,
  +0.63). That is the lag round 26 saw, now measured beyond the seed's noise.
- **v86 at least equals v74** by the amended rule:
  - median -0.038 on TinySOL and -0.025 on Iowa, both below 0 but neither interval excludes 0;
  - the same count;
  - the same listener failures;
  - partials 2-5 established earlier on TinySOL (-0.375), which is closer to the takes.

  Both means are below 0 but the difference is not established, so by the rule **it goes to the
  owner's ear**. v74 stays official until they answer. The page is
  `C:\projects\winds-archive\escucha-trombon-r30.html`. It is built on judging seed r1 (the first
  of the four, by the order fixed in the amendment), the held notes loudness-matched. The key is
  beside it, not in it.

**What v74's 20 listener failures are** (the saxophone's thresholds, seeds 1-4):
- **F2 ff fails on every seed**: a swell, the attack rising over 404-904 ms where the slowest take
  takes 264 (4 of 4); air at 4-8 kHz (3 of 4); BLUNT, its peak +4.0 / +5.9 dB against the takes'
  +8.6 (2 of 4); and once the octave read for the note (the weak fundamental, 30.2).
- **F2 pp**: the same swell, 458-550 ms against the slowest take's 284 (3 of 4).
- B-flat 2 mf: air at 4-8 kHz (3 of 4), plus GRAIN and BLUNT once. G3 pp: air at 0.2-1 kHz
  (2 of 4).

**F2 is the dominating cause**: 13 of the 20 failures (10 at ff, 3 at pp), and F2 ff fails on
every seed. Its attack swells instead of speaking. A player would hear it on the lowest notes, at
ff and at pp alike. The loud-attack fit (30.4) works from G3 up and leaves F2 as v74, so F2's slow
start stays on the list for the next round.

### 30.4 The steepening's amount in the start, from G3 up (step 2)

30.1 ranked `steep_off` as the eligible suspect. It helped G3, C4, F4 and B-flat 4 ff and F4 mf,
and it worsened F2, B-flat 2 and D3 ff, so the fit is on those five cells only. The knot is
`steep_amount`, the steepened part scaled (1 is v74, 0 is `steep_off`), set in the start only
through `start_splice`. Below G3, at pp and at the other mf notes, v87 is v74, because the knots
are no longer extrapolated outside their range.

`tb_attack30.py fit v74 <cell> steep_amount 0.0,0.25,0.5,0.75` (`fit30-steep.txt`, seed 0). Per
30.0 the choice is among the three planned values, 0.25 / 0.5 / 0.75. The fourth, 0.0, is
`steep_off` itself, read again only for reference.

| cell | att: v74 | 0.25 | 0.5 | 0.75 | (0.0) | centroid at 100 ms re held: take | v74 | 0.25 | (0.0) |
|---|---|---|---|---|---|---|---|---|---|
| G3 ff | 6.81 | **4.05** | 4.97 | 5.97 | 4.43 | -1.84 | +0.05 | -2.84 | -4.62 |
| C4 ff | 10.33 | **6.35** | 8.14 | 9.36 | 5.42 | -0.44 | +0.44 | -2.52 | -4.92 |
| F4 ff | 13.17 | **8.41** | 10.73 | 12.10 | 7.44 | -2.51 | -0.07 | -2.39 | -3.23 |
| B-flat 4 ff | 9.95 | **8.15** | 8.65 | 9.32 | 8.14 | -2.88 | -0.12 | -1.53 | -1.65 |
| F4 mf | 12.76 | **10.14** | 11.06 | 11.97 | 9.88 | -1.25 | -0.53 | -2.17 | -2.40 |

- **0.25 at all five cells.** The attack distance summed over them goes from 53.0 to 37.1. Partials
  2-5 stay within the gate everywhere (at most +1.5 ms over v74). The attack's peak over the steady
  falls from +5.7 / +6.8 / +3.7 / +3.2 / +2.8 dB to +2.2 / +2.9 / +2.9 / +3.0 / +2.3. The takes'
  peaks are +3.2 / +3.6 / -2.5 / -1.6 / -0.1.
- **The end of the attack, checked as 30.0 asks.** At 0.25 the centroid at 100 ms matches F4 ff
  (-2.39 against -2.51). It stays brighter than B-flat 4 ff's take. It ends darker than the take at
  G3 ff (1.0 ERB), at F4 mf (0.9 ERB) and most at **C4 ff (2.1 ERB)**. That is half of
  `steep_off`'s 4.5, but C4 ff's start now runs from too bright (v74, +0.9) to too dark. The rest
  of the start is too quiet as well (loudness excess -1.57 dB over 30-100 ms). A single amount per
  note cannot fix both the bright peak and the colour at 100 ms. The steepening would need to come
  in later, not merely smaller. That is a shape, not an amount, and is left for after this
  judgement.
- Frozen as **v87**, with r1-r4 on the four judging seeds. Its cells shared with v74 are copied
  (`tb_seed30.py prep k v87`), checked identical once (`check 1 v87:50-ff,v87:70-mf,v87:55-pp`).

### 30.5 v87 judged on the four seeds

- **Construction.** `check` is IDENTICAL at the three shared cells. `same v87 v74`
  (`same-v87.txt`): 16 cells are identical. At the five changed cells the first difference over
  1e-3 comes 8-10 ms after the tongue. After 150 ms the difference is at most 4.9e-07 of the peak
  once the peak scaling is undone (k 1.09-2.05; C4 ff's stored render is scaled 2.05x because its
  start's peak fell by that much).
- **The ladders** (`seeds-v87-table.txt`), paired over seeds 1-4:

  | v87 - v74 | median | count over 1.5 | partials 2-5 |
  |---|---|---|---|
  | TinySOL | +0.004 [-0.008, +0.015] | 0 | +0.058 [-0.004, +0.119] |
  | Iowa | 0.000 | 0 | 0.000 |

  Iowa's readings are v74's to two decimals on every seed, even though the Iowa set has takes at
  all seven notes of each dynamic. Its medians over 21 cells do not move when five starts change.
- **The listener** (`seeds-v87-listener.txt`): 7 / 8, 5 / 5, 4 / 4, 4 / 3, the same failures as
  v74 on every seed (20 / 20). No BLUNT appears at the softened high ff cells.
- **The attack distance, read on every seed from the stored renders** (`seeds-v87-att.txt`):

  | | summed over the five cells, v87 - v74 |
  |---|---|
  | seeds 1-4 | -15.93, -17.11, -16.80, -15.84 |
  | mean | **-16.42, 95 % [-17.43, -15.41]**, established |
  | v74's sums on those seeds | 53.1-54.7 (about -30 %) |

  Every cell improves on every seed. The stored 2.5 s renders read the distance a little higher
  than the fit's direct renders (G3 ff seed 0: 7.48 against 6.81), but the differences agree.
  The darker end is just as stable. At 100 ms v87 is -1.6 to -2.4 ERB at G3 ff (take -1.84) and
  -2.1 to -3.1 at C4 ff (take -0.44). It is -2.4 to -2.9 at F4 ff (take -2.51), -1.4 to -1.8 at
  B-flat 4 ff (take -2.88) and -2.0 to -2.1 at F4 mf (take -1.25).
- **Verdict by 30.0 as amended: v87 does not at least equal v74.** Its paired mean on the median is
  +0.004, where the rule asks for at most 0. The difference is not separable, a tenth of what four
  seeds can detect (0.045), and the count, the listener and Iowa are identical. **v74 stays
  official.** What this round measured:
  - the ladder and the listener are blind to a change confined to five starts;
  - the measure the fit aimed at, the attack distance, improves by 30 % on every seed;
  - that improvement costs C4 ff's colour at 100 ms, which moves from 0.9 ERB too bright to 2.1
    too dark.

  The rule has no step for a candidate that only the attack distance separates. Whether the
  owner's ear should hear it is left to the coordinator. If it goes, the page needs C4 ff and
  G3 ff, because that is where the dark end is largest.

**The coordinator's ruling (round 31):**
- The r30 page goes to the owner as it is: v74 against v86.
- v87 is not promoted and not added to the page. It trades a bright peak for a dark end, a half
  fix, and stays as the base for round 31's step 2.

## Round 31: F2's swell, the loud start's timing, and the rule for a change confined to starts

### 31.0 The rule for a change confined to starts (written before any round 31 candidate is read)

**Which candidates it covers.** A candidate whose samples are the official version's from its
splice's end on. The end is at most 0.6 s after the tongue, and `tb_attack29.py same` checks it.
A candidate that changes the held note beyond that is judged by 30.0 as amended, and the report
names what the held note pays. The rule is not applied backwards to v87.

**Tuning and judging.**
- Tuning is on the original seed (seed 0) only.
- Judging is on the four fixed seeds (`seed_offset` 7919, 15401, 23003, 30011).
- The four extra seeds (38069, 45007, 52021, 60013) are added where 30.0 calls for them: when the
  smallest difference the four seeds detect on the TinySOL median is over 0.05.
- Every comparison is paired by seed against the official version (v74): the mean of the
  differences and the 95 % t interval. "Separably" means the interval excludes 0.

**The candidate passes only if all five hold:**
- **(a) The ladder is not separably worse.** On the TinySOL median and the count over 1.5, the
  interval does not lie wholly above 0. The same holds on Iowa, read as a check.
- **(b) The listener's failures, summed over the seeds, are not higher.** This holds at the
  saxophone's thresholds and at W2's.
- **(c) Partials 2-5 after the fundamental are not separably later**, on TinySOL or on Iowa.
- **(d) The attack distance is separably better.** `att` is summed over the cells the candidate
  changes, paired by seed, read from the stored renders; the interval lies wholly below 0.
- **(e) The colour at 100 ms is no further from the take than the official's.** Per changed cell,
  the centroid re held at 100 ms (mean over the four seeds) must not move further from the TinySOL
  take's than v74's is. Otherwise the report names it as a cost, cell by cell, with the ERB.

**What follows a pass.**
- The candidate goes to the owner's ear on a second blind page in the r30 page's format: held-note
  loudness matching, a judging seed fixed before it is built, the key outside the page.
- If step 1 (F2) and step 2 (the loud start's timing) both pass, they are frozen together as one
  candidate and also judged apart, so that each one's share is known.
- A candidate that fails is reported with the part that failed. No second candidate per step is
  fitted after a reading on the judging seeds.

### 31.1 F2's swell: the cause (step 1, diagnosis, nothing fitted)

**How the listener reads the rise.** `battery.readings`' `rise_ms` is the time from 10 % to 90 %
of the total short-term loudness's mean over the steady window. That window runs from 0.25 s or
20 % of the note after the onset to 15 % before its end, at most 1.6 s. `tb_f2_31.py curve` reads
the same quantities on the real takes and on the renders (`f2-curve.txt`).

**The measurement is sound at F2.** On the real F2 takes and their semitone neighbours (TinySOL
and Iowa, ff and pp), it gives 54-284 ms at ff and 76-284 ms at pp. All of them reach their steady
loudness by about 100 ms (ff 85-162 %, pp 50-109 % at 100 ms). The slowest is TinySOL's F#2 ff,
which climbs from 74 % to 101 % at 300 ms.

**What v74 does instead, at both dynamics:**
- an early burst from the tongue's push, 55-84 % of steady at 25-50 ms (at pp already 73-76 % at
  25 ms, against the takes' 14-31 %);
- a dip to 50-70 % at 100-150 ms;
- a slow climb that reaches steady at 400-1000 ms.

This is the shape the coordinator asked about for the oboe. F2 is not a slow build from nothing.
It is an early arrival followed by a sag, with the onset peak missing: the TinySOL take peaks at
139-162 % at 100-150 ms. The sag is deeper and longer than the oboe's 1-2 dB for 200-600 ms. The
levels of the fundamental and of partials 2-5 (40 ms frames, `f2-curve.txt`) show the same course.

Partials 2-5 are 6-9 dB under steady at 25-100 ms (the takes' are within 2 dB by 100 ms). The
held loudness also wanders by 8-12 % at ff, against the takes' 4-10 %, so the 90 % crossing
falls anywhere from 302 to 904 ms with the seed.

**Inside the model** (`tb_f2_31b.py inside`, `f2-inside.txt`, seeds 0 and 1). At ff the mouth
pressure is 101-111 % of held by 100 ms, so the breath arrives in time. The bore's pressure does
not: its fundamental is -2.8 to -3.9 dB at 100 ms and -1.4 to -2.0 at 200 ms, and on seed 1 it
stays about 1 dB low until 800 ms. The flow is nearer its steady level early.

**Whole-note switches per seed** (`tb_f2_31b.py switch`, seeds 0-2; `f2-switch.txt`,
`f2-sg.txt`, `f2-pp.txt`, `f2-oboe.txt`, `f2-ffpress.txt`). Each entry is the rise in ms on
seeds 0 / 1 / 2.

F2 ff, v74 302 / 904 / 496:

| switch | rise (ms) | what else changes |
|---|---|---|
| the steepening off | 242 / 278 / 362 | wander 2.3-3.9 %, air 4-8 kHz -55 to -58 dB (v74 -24 to -32), the octave misreading on seed 2 gone; held sharpness 0.74 against the takes' 1.10-1.34 |
| the breath's wander off | 360 / 358 / 506 | wander 5.8-7.4 % |
| the noise off | 302 / 906 / 482 | air -31 to -42 dB |
| `steep_gain` 0.75 | 300 / 358 / 494 | held sharpness 1.07 / 1.21 / 1.25 (takes 1.10 / 1.34; v74 1.47 / 1.86 / 1.81); air -44 / -38 / -35 (takes up to -31.3); no octave misreading; peak +3 to +4 dB (takes +9.1 / +11.6) |
| `steep_gain` 2.5 | 50 / 60 / 48 | wander 1.5-1.9 %, peak +10 to +12; held sharpness 2.4-2.5, air -14 to -17, the octave misread on all three |
| the press freed (`press_follow` 0) | 72 / 904 / 16 | inconsistent: seed 2 bursts to 187 % then dips |
| mouth pressure +10 % in the take-off (`settle` (-0.1, 100 ms)) | 38 / 266 / 414 | peak +11.4 / +8.7 / +10.3 dB |
| mouth pressure +20 % in the take-off | 12 / 38 / 16 | peak +13 to +16, loudness 127-175 % early (too much) |

F2 pp, v74 400 / 318 / 468:

| switch | rise (ms) | what else changes |
|---|---|---|
| the steepening off | 390 / 310 / 468 | none to speak of |
| the noise off | 400 / 318 / 468 | none to speak of |
| the press freed | 162 / 146 / runaway | seed 2 runs away: loudness 7x steady, peak +31 dB |
| the tongue gap 0 | 262 / 228 / runaway | seed 2 runs away |
| the tongue's ramp 30 ms | runaway on all three | |
| mouth pressure +10 % in the take-off | 274 / 240 / 354 | peak +6.6 / +7.0 / +6.9 (takes +4.1 / +6.5) |
| mouth pressure +20 % in the take-off | 204 / 158 / 228 | peak +7.1 / +7.5 / +7.4 |

**The causes:**
1. **F2 takes off barely above its threshold.** After the push the note converges slowly from a
   weak start, as a limit cycle near its threshold does, over 400-1000 ms. The noise draw does not
   set the length: with the noise off the rises and their spread are unchanged. A slightly higher
   mouth pressure in the take-off only shortens the rise at both dynamics, and narrows its spread
   at ff from 302-904 to 38-414 ms.
   - This is the oboe's suspect in part: a take-off barely above threshold, but at F2 it does not
     grow out of the noise.
   - At pp the margin is thin both ways. Removing the press or the tongue's gap shortens the rise
     on two seeds and runs away on the third, so the start has to be pushed gently.
2. **At ff the steepening sits near its shock onset, where the added part is most sensitive to
   amplitude. This part lives in the held note.**
   - It turns the bore's slow build into a slower loudness build.
   - It turns the breath's 2.5 % wander into a 8-12 % loudness wander.
   - It makes the held note too bright and seed-dependent (sharpness 1.47-1.86 against the takes'
     1.10-1.34).
   - It makes the air at 4-8 kHz: the floor between the partials is the steepening's.
   - It makes the octave misreading (seed 2).

   F2 ff's AIR and PITCH failures therefore share this cause. Its BLUNT does not, in the same way:
   the listener's peak is a 2 ms envelope against the steady RMS, so the takes' +9 to +12 dB is a
   shocked, peaky waveform in the first periods. Less steepening in the held note lowers it (+3 to
   +4 dB at 0.75), and a firmer take-off restores it (+9 to +11 at +10 %).

**What the held note pays.** At ff, cause 2 can only be removed in the held note. Its
`steep_gain` knot at F2 ff from 1.0 to about 0.75 moves the held sharpness into the takes' range,
air under theirs and the wander down. The ladder's reading of that is part of the judgement
(30.0 as amended, since the held note changes).

### 31.2 F2's fix: the plan (written before the fit)

**F2 ff, a held-note change** (`cell_params` at (41, ff), the whole note):
- `steep_gain` from {0.65, 0.75, 0.85}. The value whose held sharpness on seed 0 is nearest the
  takes' mean (1.22) is kept.
- With it, a take-off pressure share `s` from {0.05, 0.10, 0.15} (`settle` (-s, 100 ms)). The
  smallest `s` is kept for which, on seed 0, the rise is at most the cell's slowest take (264 ms)
  and the attack's peak is at least the takes' median less 1 dB (+7.6) and at most their highest
  plus 2 dB (+13.6).

**F2 pp, a start-only change**, spliced through `start_splice` from 0.5 s, crossfaded to 0.6 s:
- `s` from {0.10, 0.15, 0.20}. The smallest is kept for which the rise on seed 0 is at most the
  cell's slowest take (284 ms) and the peak at most the takes' highest plus 2 dB.
- Seed 0 already read +10 % at 274 ms with the whole note (31.1), so the spliced render is read
  to confirm it.

**Frozen as one candidate (v88).** It is judged by 30.0 as amended, because F2 ff's held note
changes, with 31.0's (d) and (e) reported for the starts. Seeds 1 and 2 were seen in the
diagnosis above, though no value was chosen on them. The four extra seeds (38069, 45007, 52021,
60013), never rendered, are therefore read too, as an untouched check.

### 31.3 F2's fit on seed 0, frozen as v88

F2 ff (`f2-fit.txt`; takes: sharpness 1.10 / 1.34, peak +11.6 / +9.1 dB, air -40.1 / -31.3):

| steep_gain | held sharpness | s 0.05: rise, peak | s 0.10: rise, peak | s 0.15: rise, peak | air 4-8 kHz |
|---|---|---|---|---|---|
| 0.65 | 0.92 | 244, +5.0 | 70, +6.2 | 40, +7.4 | -52 |
| 0.75 | 1.06 | 256, +5.7 | 44, +7.1 | 38, +8.6 | -45 |
| **0.85** | **1.25** | 268, +6.6 | **42, +8.3** | 38, +10.1 | -38 |

- **steep_gain 0.85** is nearest the takes' mean sharpness. With it, **s 0.10** is the smallest
  take-off share that meets the rise (at most 264 ms) and the peak (+7.6 to +13.6 dB).
- At s 0.10 the loudness is 92 % at 100 ms and 89 % at 200 ms, against v74's 74 % and 73 %. The
  pitch is right, and the wander is 9.4 % against v74's 10.7 %.

F2 pp, spliced from 0.5 s (`f2-fit-pp.txt`; takes: rise 204 / 284 ms, peak +6.5 / +4.1):

| s | 0.10 | 0.15 | 0.20 |
|---|---|---|---|
| rise, peak | **274, +6.7** | 238, +6.9 | 202, +7.1 |

- **s 0.10** is the smallest within the slowest take's 284 ms.

Frozen as **v88h** (F2 ff alone, `cell_params`) and **v88** (v88h plus F2 pp's spliced start), with
r1-r8 on the four judging seeds and the four extra ones.

### 31.4 Step 2's plan: the loud start's steepening let in later (written before the fit)

v87 scaled the steepened part by 0.25 through the whole start. That lowered the attack's peak, but
it left the colour at 100 ms too dark (C4 ff by 2.1 ERB). Step 2 lets the steepening in over time
instead.

- **The ramp.** `steep_ramp` (a0, T): the steepened part times a raised cosine, from a0 at the
  tongue to 1 at T ms. It is spliced into v74 at the same five cells (G3, C4, F4, B-flat 4 ff and
  F4 mf), and the splice's crossfade starts at max(120 ms, T), lasting 30 ms.
- **Few parameters.** a0 is held at v87's 0.25, which set the peak. One T is shared by all five
  cells, from {60, 100, 140} ms.
- **The target, the real takes' own spread.** `tb_attack31.py spread` reads every real take of
  each cell: TinySOL, Iowa, and the semitone either side, as the listener's cell holds them. The
  target is the range of their centroid re held at 100 ms.
- **The choice, on seed 0.**
  - Eligible are the T whose attack's peak is at most v87's + 1 dB at every cell, and that keep
    partials 2-5 within 30.0's gate.
  - Among those, the T that puts the most cells' centroid at 100 ms inside the takes' range is
    kept. Ties go to the smaller summed attack distance.
- **The candidate.** It is frozen as v89 and judged by 31.0 on seeds 1-4. If v88 and v89 both
  pass, v90 = both together is judged as well.

### 31.5 v88 judged: F2 fixed by the listener, the ladder tied, to the owner's ear

**Construction.**
- `check` is IDENTICAL at three shared cells.
- `same v88 v74` (`same-v88.txt`):
  - 19 cells are identical;
  - F2 pp differs from 9 ms after the tongue and is identical from 0.6 s on (max difference 0);
  - F2 ff's held note changes by design, so its length differs once the slide is retuned.

**The ladders** (`seeds-v88-table.txt`), v88 - v74 paired:

| | TinySOL median | TinySOL count | partials 2-5 | Iowa median | Iowa count |
|---|---|---|---|---|---|
| seeds 1-4 | -0.009 [-0.052, +0.033] | -0.75 | +0.038 n.s. | -0.024 [-0.112, +0.063] | +0.50 n.s. |
| seeds 5-8 (untouched) | -0.008 [-0.046, +0.030] | -0.25 | +0.010 n.s. | +0.006 | 0 |

On seeds 1-4 the smallest median difference the scheme detects is 0.043, under 0.05, so no extra
seeds were called for. Seeds 5-8 were read as the untouched check of 31.2.

**The listener's failures** (`seeds-v88-listener.txt`), at the saxophone's thresholds / W2's:

| | v74 | v88 |
|---|---|---|
| seeds 1-4 | 20 / 20 | **7 / 7** |
| seeds 5-8 | 16 / 17 | **10 / 11** |

- **F2 ff fails on none of the eight seeds.** v74 failed it on six (seeds 1-5 and 8).
- **F2 pp** fails once, on seed 7 (664 ms, the same as v74 there), against v74's six.
- What remains is v74's own and unchanged: B-flat 2 mf's air 4-8 kHz, grain and BLUNT; G3 pp's
  and B-flat 2 pp's air 0.2-1 kHz; F2 mf's grain.
- On seed 4 the ladder's own check reads F2 ff as not sounding its note, but the listener's pitch
  gate passes it. v74 fails the ladder's check the same way on seed 5, so this is the cell's
  existing fragility.

**31.0's (d) and (e) for the starts** (`seeds-v88-att.txt`):
- (d) The attack distance summed over F2 ff and pp is separably better: -0.65 [-1.02, -0.28] on
  seeds 1-4, and -0.95 [-1.42, -0.49] on seeds 5-8.
- (e) F2 ff's centroid at 100 ms comes nearer the take: 0.56 ERB off against v74's 2.08 (0.52
  against 1.18 on seeds 5-8).
- **A cost:** F2 pp's comes 0.10 ERB further from the take (0.48 against 0.38; 0.43 against 0.34).

**What the held note pays (F2 ff).**
- Its sharpness moves from 1.47-1.86 into the takes' 1.10-1.34.
- Air at 4-8 kHz falls under the takes' highest, and the octave misreading is gone.
- The ladder sees no separable change: TinySOL's count falls by 0.75 and Iowa's rises by 0.5,
  neither separable.

**Verdict by 30.0 as amended.**
- **v88 at least equals v74:** median mean -0.009 on TinySOL, count not higher, listener failures
  20 down to 7.
- **It does not separably beat it:** both median means are below 0 on seeds 1-4 (TinySOL -0.009,
  Iowa -0.024) but not established.
- **So it goes to the owner's ear.** v74 stays official until he answers.
- The page is `C:\projects\winds-archive\escucha-trombon-r31.html`, in the r30 page's format: the
  real take, then v74 and v88 as A / B at F2 ff and F2 pp, on judging seed r1 (fixed before
  building, as for r30's), held-note loudness matched at -26 LUFS for headroom. Its key is beside
  it (`escucha-trombon-r31-clave.json`).

### 31.6 Step 2: no ramp time is eligible; what the takes' spread says about v87

**The takes' spread** (`spread31.txt`, the six takes of each listener cell):

| cell | centroid at 100 ms re held, the takes' range (ERB) | v87 | peak, the takes' range (dB) |
|---|---|---|---|
| G3 ff | -3.14 to -1.70 | -2.84 inside | +2.0 to +5.2 |
| C4 ff | -3.31 to -0.44 | -2.52 inside | -0.6 to +3.6 |
| F4 ff | -4.26 to -2.26 | -2.39 inside | -3.1 to -1.3 |
| B-flat 4 ff | -2.88 to -1.62 | -1.53, 0.09 too bright | -2.8 to -1.6 |
| F4 mf | -3.97 to -0.69 | -2.17 inside | -5.5 to +2.0 |

**v87's "dark end" was a comparison with one take.** At C4 ff the TinySOL take (-0.44) is the
brightest of six. v87's colour at 100 ms is inside the takes' own spread at four of the five
cells.

**The ramp** (`ramp31.txt`, a0 0.25, T 60 / 100 / 140 ms, seed 0):
- The attack's peaks at G3 ff are +5.7 / +4.7 / +3.6 dB. v87's is +2.2, so the eligibility bound
  is +3.2, and **no T is eligible**.
- At T 140 the colour at 100 ms is brighter than every take at G3 ff (-0.84), F4 ff (-0.82) and
  B-flat 4 ff (-0.80).
- Letting the steepening in by 100-140 ms brings back v74's bright early start along with its
  peak.

Step 2 therefore has no candidate under 31.4, and none is fitted after this reading. Measured
against the takes' spread rather than TinySOL alone, v87 is not the half fix 30.5 called it. The
spread is a check the coordinator may want to put in 31.0's (e) for later candidates. Per the
ruling, it is not applied backwards to v87 here.

## Round 32: one page for the owner, v74 + v88's remaining failures, the low notes' onset peak

### 32.0 Rulings and an amendment (2026-12-24, before any new candidate)

**31.0 (e) amended, from 2026-12-24 on.** The colour at 100 ms is judged against the spread of all
the takes in the listener's cell: TinySOL, Iowa and the semitone either side (`tb_attack31.py
spread`). It is no longer judged against TinySOL's one take. A candidate passes (e) at a cell when
its centroid re held at 100 ms (mean over the judging seeds):
- lies inside that range; or
- lies no further outside it than the official version's.

Otherwise the report names it as a cost, cell by cell, with the ERB.

**v87 is undecided, and undecided goes to the owner's ear.** It was held back in 30.5 because it
looked too dark at C4 ff, and that rested on the brightest of six takes (31.6). The premise was
wrong, so the hold is lifted. This is not 31.0 applied backwards and not a promotion. On v87's own
record:
- the attack distance is -30 %, established;
- the ladder and the listener are tied with v74;
- the colour at 100 ms is inside the takes at four of five cells.

**Step 2's ramp is closed.**

v86, v87 and v88 are not combined until the owner has answered.

### 32.1 One page for the owner

`C:\projects\winds-archive\escucha-trombon-r32.html` replaces round 31's page, which was never
sent and has been deleted with its key. It is built by `tb_page32.py`, in the same format:
- the real take, then A / B per note;
- v74 against v88 at F2 ff and F2 pp, and v74 against v87 at G3, C4 and B-flat 4 ff;
- judging seed r1;
- the held note loudness-matched at -26 LUFS.

Two refinements over round 31's page:
- **The A / B order is drawn to be balanced.** The official version is A on two or three of the
  five notes; the draw gave two, F2 ff and B-flat 4 ff.
- **The questions.** Each note asks how the start sounds. F2 ff also asks about the held sound
  (too bright / too dull / like the real one).

The key is beside the page (`escucha-trombon-r32-clave.json`), and none of the version names, the
seed or the key appear in the page's text. v87r1's renders were made again for it; C4 ff seed 1
reproduces 30.5's attack distance exactly (5.73).

### 32.2 Step 2: v74 + v88's remaining failures, by note and cause

v88 has 17 listener failures on seeds 1-8: 7 on seeds 1-4 and 10 on seeds 5-8 (31.5). v88 equals
v74 everywhere but F2 ff and F2 pp, so all of them except F2 pp's are v74's too. Each cause below
was read by switching one thing off, or down, on the failing seeds. `tb_f2_31b.py switch` makes
those switches and now also reads the air at 0.2-1 kHz (`TB_AIR02=1`).

| note | gate | seeds | cause |
|---|---|---|---|
| B-flat 2 mf | AIR 4-8 kHz | 1, 3, 4, 5, 7, 8 | the lip's slow pitch wander, about 4x the takes', made into air by the steepening (knot 3.0) |
| B-flat 2 mf | BLUNT | 1, 5, 7 | the steepening at 3.0: it slows the start (rise 320 ms on seed 1, 254 with it off; takes 104-168) |
| B-flat 2 mf | GRAIN | 1, 5 | the lip's wander |
| F2 mf | GRAIN | 5, 6 | the lip's wander (pitch 2.3x the takes' median, level wander 2.6x their largest; not switched) |
| B-flat 2 pp | AIR 0.2-1 kHz | 6 | the lip's wander (fails by 0.3 dB) |
| G3 pp | AIR 0.2-1 kHz | 1, 2 | the breath noise, on the lowest blowing pressure of any pp cell (gamma 0.2) |
| F2 pp | ATTACK | 7 | v88's own take-off at pp (rise 664 ms, 31.5) |

So 14 of the 17 share one cause: the lip's wander is too large at B-flat 2 and F2 mf. **It is not
F2 ff's cause.**

**B-flat 2 mf, the switches** (`bb2mf32.txt`, `bb2mf32b.txt`). The takes read air -56.5 / -56.1
dB, so the gate is -53.1. Their grain is 0.13 / 0.15, their rise 104 / 168 ms, and their level
wander 3-5 %.

| seed 1 (seed 3) | air 4-8 kHz | grain | rise ms | level wander % |
|---|---|---|---|---|
| v74 | **-40.9** (-52.3) | 0.46 (0.34) | 320 (218) | 21 (17) |
| steepening off | -44.3 (-56.9) | 0.36 (0.25) | 254 (166) | 9 (7) |
| `steep_gain` 1.5 | -47.0 (-59.0) | 0.39 (0.29) | 270 (178) | 10 (8) |
| breath noise off | -39.2 (-61.7) | 0.43 (0.33) | 338 (216) | 20 (17) |
| jitter off / flutter off | -40.8 / -39.2 (-52.1 / -52.7) | 0.46 / 0.43 | 322 / 344 | 21 / 19 |
| the lip's slow wander off (`fluct_cents` 0) | -56.1 (-55.8) | 0.20 (0.21) | 414 (234) | 6 (7) |
| `lip_gain` 3.0 -> 1.0 | -55.0 (-54.7) | 0.22 (0.24) | 372 (228) | 9 (10) |
| `lip_gain` 1.0 and `steep_gain` 1.5 | **-62.0** (-62.3) | 0.20 (0.21) | **280** (188) | **4** (5) |

What the switches show:
- On seed 1 neither the steepening nor the noise clears the air; only the lip's wander does.
- The steepening's knot (3.0, the largest of any cell) is what slows the start. With the lip
  calmed, it multiplies the remaining wander into air.
- Both together clear every reading but the rise. The rise comes down from 320 to 280 ms on
  seed 1, against takes at 104-168.

**B-flat 2 pp, seed 6** (`pp-air32.txt`). The takes read -31.8 / -29.3, so the gate is -26.3.

| | air 0.2-1 kHz | rise ms |
|---|---|---|
| v74 | -26.0 | 12, starting 19-30 % over its held level |
| the lip's wander off | -27.3 | 128 |
| `lip_gain` 1.0 | -27.4 | 110 |

The takes' rise is 106-126 ms. Turning the breath noise off clears it as well (-57.4). Halving the
noise threw the note off its pitch (`sounds` False): near threshold, the noise changes the regime,
not only the floor.

**G3 pp** (`pp-air32.txt`). The takes read -38.1 / -45.9, so the gate is -35.1. v74 reads
-34.0 / -33.9 on seeds 1 / 2.

| | air 0.2-1 kHz, seeds 1 / 2 |
|---|---|
| breath noise 0.012 -> 0.003 | -46.0 / -46.0 |
| breath noise off | -62.0 / -61.9 |
| the lip's wander off | -34.4 / -34.7 |
| `lip_gain` 1.0 | -34.3 / -34.5 |
| the steepening off (`g3pp.txt`, air 4-8 kHz only) | no change |

The floor follows the noise dB for dB. The noise multiplies the flow (`u = zeta h (1 + noise)
sqrt(...)`), and G3 pp blows at gamma 0.2, the lowest of any pp cell. So the same 0.012 sits
highest against the tone there.

**The survey across the cells** (`tb_law32.py wander` and `ratios` from the stored seed renders 1-8,
`wander32.txt`, `ratios32.txt`). The slow pitch wander (0.3-2 Hz) against the takes' median:

| cell | the lip's knots | pitch wander / the takes' median | level wander / the takes' largest | grain / the takes' largest |
|---|---|---|---|---|
| B-flat 2 mf | 3.0 x 4.5 c | **3.9** | 1.9 | 1.8 |
| F2 mf | 2.5 x 4.5 c | **2.3** | 2.6 | 1.8 |
| B-flat 2 pp | 3.0 x 4.5 c | **2.2** | 1.7 | 1.3 |
| C4 ff / mf | 3.0 x 4.5 c | 2.5 / 2.3 | 1.7 / 0.7 | 0.5 / 0.7 |
| F2 ff | 1.5 x 4.5 c | 1.2 | 0.7 | 1.2 |
| D3, G3 (mf, ff) | 3.0 x 4.5 c | 0.9-1.4 | 0.4-2.1 | 0.6-1.0 |
| F4 and B-flat 4 (all but B-flat 4 ff), G3 pp, C4 pp | 0.8-3.0 | 0.2-0.6 (steadier than the takes) | 0.1-0.4 | 0.4-1.2 |

Two things follow:
- **The same `lip_gain` gives different wander at different notes.** At 3.0 it gives 3.9x the
  takes' wander at B-flat 2 mf but about 1x at D3 and G3. The `lip_gain` knots are per cell. The
  output wander they give is not a law over pitch, and where it overshoots the takes the listener
  fails.
- **The air at 4-8 kHz is the partials smeared into the floor.** A slow wander of c cents widens
  harmonic k by k c cents, so the smear at 6 kHz is (6000 / f0) x c:

  | cell | smear | the takes' |
  |---|---|---|
  | B-flat 2 mf | 151 | 38 |
  | F2 ff | 76 | 66 |
  | F2 mf | 159 | 69 |
  | D3 ff | 46 | 48 |
  | C4 ff | 16 | 7 |

  The floor fails where a large smear meets the steepening's energy at 4-8 kHz:
  - B-flat 2 mf: a large smear and the largest steepening knot;
  - F2 ff: the largest shock share (0.085) with a smear near the takes';
  - F2 mf: a large smear and little steepened energy (shock share 0.021); its air passes and its
    grain fails.

**Shock onset is not the shared cause** (`tb_law32.py sigma`, `law32.txt`). The ratio is sigma_s = beta
L S99 / (rho c^3) on the forward wave the steepening is given, over the steady window, at seed 0:

| dynamic | sigma_s by cell |
|---|---|
| pp | 0.03-0.22 |
| mf | 0.30-0.84 (B-flat 2 mf 0.77) |
| ff | 0.79-1.63: F2 1.32, B-flat 2 1.22, D3 1.16, G3 1.36, C4 1.63, F4 1.05, B-flat 4 0.79 |

- v88's 0.85 brings F2 ff to 1.19. v74's seed 1, which fails there, reads 1.51.
- G3 ff and C4 ff sit as close to shock onset as F2 ff, or closer, and pass.
- B-flat 2 mf, the cell with the most failures, is below onset.

A law on sigma would therefore not separate the failing cells from the passing ones, and 0.85 at
F2 ff cannot come out of it. F2 ff's cause is the steepened part's own level: its air at 4-8 kHz is
2.9 dB over the takes' highest, while its pitch wander is at the takes' level (1.2x). A wander law
would barely touch it (smear 76 against the takes' 66).

**The law I propose, for after the owner's answer.** Replace the per-cell `lip_gain` with one
target: the lip's wander set so that the note's slow pitch wander (0.3-2 Hz) equals the cell's
takes' median. That is one measured quantity over pitch and dynamic, read by the listener's own
reading.
- It would lower the lip at B-flat 2 (about 4x at mf, 2x at pp) and at F2 mf (about 2x).
- It would raise it at F4, B-flat 4, G3 pp and C4 pp, which are steadier than the takes.
- It leaves F2 ff where it is, so v88's 0.85 stays a per-cell value beside it. I could not find a
  law that yields it.

B-flat 2 mf's start also needs its steepening knot lowered (3.0 -> about 1.5), as the switch table
shows. G3 pp's noise is a separate cause: either its own value (about 0.006-0.008 puts it at
-40 to -37.5, inside the takes) or a noise law. Over pitch, the model's floor at 0.2-1 kHz falls about
15 dB from B-flat 2 pp to B-flat 4 pp, while the takes' highest stays within -29 to -37.

No candidate was made: v86, v87 and v88 wait for the owner, and the law above touches cells that v87
and v88 also touch.

### 32.3 Step 3: the low notes' onset peak, measured against all the takes

`tb_f2_31.py curve` gives the loudness at 25 ms to 1 s after the tongue, as a share of the steady
loudness. It was run for v74 on seeds 0-4 at F2, B-flat 2 and D3, mf and ff, and for v88 at F2 ff.
`tb_law32.py onset` then reads each course. It does not take the 100-150 ms value alone, because
the Iowa takes fade by 18-27 %/s over the note and that alone makes an early value read high. It
gives:
- the peak over 100-300 ms;
- the overshoot: that peak over the same note's level at 600-1000 ms.

The takes are the listener's cell's six (TinySOL and Iowa, the note and a semitone either side).
Outputs: `w2-brass-swap26/peak32.txt` and `peak32-sum.txt`.

| cell | the takes' overshoot | v74's overshoot, seeds 0-4 | the takes' peak 100-300 ms | v74's peak | reading |
|---|---|---|---|---|---|
| F2 ff | 87-157 (median 106) | 68-91 (median 75) | 101-162 | 62-89 | **missing**: under all six takes' peak on every seed |
| F2 mf | 75-114 | 99-123 | 78-115 | 103-140 | no deficit; at or above the top |
| B-flat 2 ff | 92-108 | 114-122 | 97-123 | 114-123 | the opposite: a bump at 150 ms, about 10 points above every take's overshoot |
| B-flat 2 mf | 92-136 | 72-113 | 87-155 | 76-113 | the low part of the range; seed 4 under it (72 %, rise 544 ms): B-flat 2 mf's slow build (32.2) |
| D3 ff | 102-117 | 96-117 | 109-142 | 96-110 | **short by about 10 points**: four seeds of five under the lowest take's peak |
| D3 mf | 92-127 | 95-105 | 91-130 | 93-103 | inside |

What this corrects in round 31's picture:
- **The 139-162 % at F2 ff is one take.** It is TinySOL's F2 ff. The other five takes in the cell
  peak at 101-120 % of the steady and overshoot by 87-118 %.
- **The missing peak is F2 ff's, with a smaller one at D3 ff.** It is not a law of the low, loud
  notes:
  - F2 mf and D3 mf have none;
  - B-flat 2 ff has the opposite error.
- **D3 ff's gap has a different shape from F2 ff's.** There the takes climb 9-42 % above the steady
  level at 200-300 ms and then fade. v74 arrives on time and stays flat (slope -5 to +5 %/s), with no
  late sag to make up.

**How much the 10 % take-off already recovers at F2 ff (v88 against v74, seeds 0-4):**

| | the takes (median) | v74 (median) | v88 (median) | the gap recovered |
|---|---|---|---|---|
| loudness at 100 ms | 74-139 % (88) | 54-79 (61) | 77-106 (84) | about 85 % |
| overshoot | 87-157 % (106) | 68-91 (75) | 84-105 (93) | about 60 % |
| inside the takes' overshoot range | | 1 seed of 5 | 3 of 5; the other two at 84 and 86 against a floor of 87 | |

So v88 puts F2 ff's start on time and at the takes' level, but most seeds still rise and then sit
flat. Only seed 1 overshoots (105 %), and seed 3 reaches 100 %. None comes near TinySOL's 157 %, and five of six takes do
not either.

No candidate was made in this step: the brief asks for the measurement, and v88 is with the owner.
A peak for D3 ff and F2 ff together would have to:
- leave F2 mf and D3 mf alone;
- take about 10 points off B-flat 2 ff's bump.

That pattern follows the dynamic and the note separately, so it is not obviously one law over pitch.
It is noted here for after the owner's answer.

## Round 33: the slow pitch wander as one law, on v74

### 33.0 The plan (written 2026-12-24, before any target is read or anything fitted)

**What stays untouched.** These are what the owner's pages ask about:
- F2 ff and F2 pp are left as v74 has them (v88's cells);
- the starts of the pp cells where v86 changes the tongue's gap (B-flat 2, D3, G3 and C4 pp) keep
  v74's start. Any change there is spliced in after it (`start_splice`, start from v74's values,
  crossfade 0.12-0.15 s, as v86);
- v86, v87 and v88 stay apart.

**The four new untouched seeds.** Seeds 5-8 were read for the failures' causes in 32.2, so the
untouched check moves to four new offsets, fixed here: 67003, 74017, 81019, 88037 (r9-r12). The
roles are:
- seed 0 tunes;
- seeds 1-4 judge, paired with v74 under 30.0 as amended;
- seeds 9-12 are the untouched check, with v74 rendered on them too.

**1. The target.** The slow pitch wander, measured one way for takes and model alike
(`tb_wander33.py`):
- the window is fixed at 1.2 s, from 0.35 s after the onset (battery's `onset_end`);
- the pitch comes from the harmonic tracks of `battery.motion`, every 10 ms;
- its 0.5 s moving mean, less that mean's straight line, gives one std in cents.

Every plain take at the seven notes and a semitone either side counts, from three players:
- TinySOL;
- Iowa;
- VSCO-2 Community Edition's tenor trombone sustains (CC0; fetched to C: scratch only, never
  committed). It covers F2, B-flat 2, D3, F3, C4 and F4 at three layers, read as pp / mf / ff.

**Judging the players apart.** Per player and cell, I take the median of the log wander. Then:
- the players' spread is the std across players of a cell, averaged over the cells;
- the notes' spread is the std across the cells of one player's values within a dynamic, averaged
  over the players.

If the players' spread is the larger, the difference is a habit, and the target is one player's:
the median player of the three, if it covers all 21 cells, or else the covering player nearer the
median. Otherwise the target is the median over all takes. Either way, the target per cell is a
smooth curve over the note within each dynamic: a straight line of log wander in the note number,
fitted to that player's or the pooled medians. The 10-90 % band of the takes is kept beside it.

**2. The law.** The lip's slow wander reaches the note scaled by a transfer T, the output's slow
cents per input cent:
- T is measured per cell on seed 0, as the regression of the note's slow pitch on the lip's slow
  drive (`LAST["cents_slow"]` x `lip_gain`), both through the same 0.5 s mean and line;
- it is then explained, if one quantity does, by the bore's played mode (its Q and its place
  against the lip's resonance) or by the blowing pressure over threshold;
- the law is `lip_gain = target / (fluct_cents x T)`, with T from that quantity, smooth over the
  note, and one correction factor per dynamic if seed 0 shows the response is not linear. No
  per-cell factor.

**3. Two candidates on v74, judged separately.** B-flat 2 mf's `steep_gain` 1.5 goes in both:
- **v89 (a):** the law's value only where it lowers the lip: B-flat 2 mf and pp, F2 mf, and any
  other cell where v74's wander is over the takes' band;
- **v90 (b):** the whole law at every cell but F2 ff and F2 pp. It also raises F4, B-flat 4, G3 pp
  and C4 pp. That is the risky half: more life, but also more smear in the air.

**4. G3 pp's noise, its own candidate, v91.** The noise's level is set so that each pp cell's air at
0.2-1 kHz sits at its takes' median. If what that needs follows the blowing pressure, gamma, across
the pp cells (a power law fits with a residual under 2 dB), the law sets the noise at every pp cell
but F2. If it does not, G3 pp gets its own value, and this says so. Either way, held note only at
the tongue-gap cells.

**Judging** follows 30.0 as amended and 31.0 for anything that reaches the start:
- the ladder's paired medians, the count and the listener on seeds 1-4, then the same on seeds 9-12;
- the wander itself reported against the target on every judging seed;
- a candidate that passes waits for the next page (five are waiting), and the result is reported.

### 33.1 The target: three players, one level (`tb_wander33.py target`, `target33.txt`)

Every take was read as 33.0 fixes: 1.2 s from 0.35 s after the onset, the 0.5 s mean less its line.
There are 116 TinySOL takes (nonvib, as the listener uses them), 98 Iowa takes and 18 VSCO-2 CE
sustains. VSCO covers six notes at three layers.

**The players against the notes.**
- The players' spread is 0.51 in log wander, averaged over 21 cells.
- The notes' spread is 0.54, averaged over nine player-and-dynamic pairs. So by 33.0's rule the
  target is pooled over every take, not one player's.
- Paired cell by cell, TinySOL and Iowa agree on average: x0.98, with a sd of 0.62 in the log
  ratio, over 21 cells.
- VSCO is steadier than both by about 3x: x3.05 and x2.94, over 15 cells. It is a habit (or its
  recording) that is consistent across notes. It is one take of about seven in a cell, so the
  pooled median sits at the TinySOL / Iowa level. That is the one consistent player 33.0 asks
  for, without averaging VSCO in.

**The target** is a line of log wander in the note, per dynamic, through the pooled cell medians:

| dynamic | wander, cents (F2 → B-flat 4) |
|---|---|
| pp | 0.88 → 0.74 (almost flat) |
| mf | 0.82 → 0.31 |
| ff | 0.92 → 0.48 |

**v74 against it** (median over seeds 0-8):

| v74 against the takes' 10-90 % band | cells |
|---|---|
| over the band | F2 mf 1.38 (band 0.35-1.12), B-flat 2 mf 2.02 (0.55-1.22), F2 ff 1.14 (0.43-1.09) |
| under the band | F2 pp, G3 pp, C4 pp, B-flat 4 pp, B-flat 4 mf (0.02-0.41) |

By this reading, B-flat 2 pp is 1.42: inside its band (0.35-2.09) and 1.6x the line. The battery's
longer window had read 2.2x in 32.2.

### 33.2 The mechanism: the bore's hold on the fundamental explains B-flat 2, not the rest

**The transfer T.** This is the note's slow cents per cent of the lip's slow drive. The drive is
made again without the lip loop (`tb_wander33.py transfer2`: `tb_controls` with the parameters
`tb_synth` gives it). It is regressed on the stored renders of seeds 0-8 over 0.35-2.2 s, and
seed 0 matches the render-captured value within 0.01.

| cell | T over the dynamics |
|---|---|
| B-flat 2 | 0.39 / 0.41 / 1.25 |
| D3 | 0.11-0.18 |
| G3 | 0.04-0.10 |
| C4 | 0.06-0.18 |
| F4 | 0.16-0.21 |
| B-flat 4 | 0.03-0.20 |
| F2 mf, ff | 0.29 / 0.39 |
| F2 pp | no relation (r 0.06): its wander is not the lip's |

`transfer33b.txt` has the full table.
- The response is linear in the drive. Adding log lip_gain to the fit gives it a slope of +0.08.
- **So B-flat 2 mf's excess is the transfer, not the knot.** At the same lip_gain 3.0, T is 0.41
  at B-flat 2 against 0.17 at D3 and 0.09 at G3.

**Which quantity** (`tb_wander33.py mechanism`, `mechanism33.txt`). On 20 cells, one slope for
every dynamic and one intercept each:

| quantity | R2 | leave-one-out error |
|---|---|---|
| the bore's hold on h1: the phase slope of the mode it sits on, Q (r + 1/r) / (1 + Q^2 (r - 1/r)^2) | 0.55 | x2.15 |
| the same over h1-h4 | 0.28 | x2.57 |
| the blowing pressure | 0.35 | x2.40 |

- **The hold on h1 is the best of the three.** T ~ K1^-0.53, and it predicts B-flat 2 mf / D3 mf
  at x2.3 against x2.4 measured.
- B-flat 2's fundamental sits 77 cents above its own resonance (Q 22), from the first position's
  flat second peak (Braden; `position_len`'s doc). D3 sits 10 cents off (Q 24) and G3 0 cents
  (Q 33).
- But it leaves x2 between cells, which no quantity tried here removes:
  - B-flat 4 has T 0.03 at mf and 0.20 at ff, on the same bore;
  - F2, whose fundamental sits 173 cents off, holds more firmly than K1 says (0.29 against 0.52):
    its harmonics sit on modes within 14 cents.

**What the law therefore uses.** Set from K1, the lip would put B-flat 2 ff at 3x the takes and
F4 pp at 2x (`law33.txt`, "wander foreseen"). So 33.0's "one quantity" is kept as the explanation,
and the values come from the measured transfer instead:

  lip_gain = v74's lip_gain x target / v74's wander (seeds 0-8)

This holds because the response is linear. Between the seven notes, lip_gain follows the note
table's PCHIP, as every knot already does. The knots are a measurement against one target, not a
fit by ear. It is still a table, and this says so.

### 33.3 The candidates (frozen before any seed is read)

| cell | v74 | v89 (a) | v90 (b) |
|---|---|---|---|
| F2 mf | 2.5 | 1.48 | 1.48 |
| B-flat 2 mf | 3.0 (`steep_gain` 3.0) | 1.03 (`steep_gain` 1.5) | 1.03 (`steep_gain` 1.5) |
| B-flat 2 pp | 3.0 | 1.82, held only | 1.82, held only |
| D3 pp / mf / ff | 3.0 / 3.0 / 3.0 | v74 | 4.71 (held only) / 2.61 / 2.48 |
| G3 pp / mf / ff | 3.0 / 3.0 / 3.0 | v74 | 11.11 (held only) / 3.21 / 4.18 |
| C4 pp / mf / ff | 3.0 / 3.0 / 3.0 | v74 | 18.72 (held only) / 1.88 / 4.01 |
| F4 pp / mf / ff | 1.0 / 1.0 / 1.0 | v74 | 3.24 / 1.08 / 1.39 |
| B-flat 4 pp / mf / ff | 1.0 / 0.8 / 1.0 | v74 | 11.36 / 12.39 / 2.78 |
| B-flat 2 ff | 0.5 | v74 | 0.38 |
| F2 ff, F2 pp | 1.5, 0.5 | v74 | v74 |

"Held only" means the start keeps v74's lip, spliced 0.12-0.15 s as in v86.

v90's raises reach x6-15 at C4 pp and B-flat 4, where v74's wander is near nothing (0.02-0.13
cents). That is the risky half, as briefed. It is kept as computed, not capped: a cap would be a
second rule.

### 33.4 G3 pp's noise: the cell alone

Each pp cell's noise was set where its air at 0.2-1 kHz would meet its takes' median. The floor
follows the noise dB for dB (32.2). What that needs:

| cell | F2 | B-flat 2 | D3 | G3 | C4 | F4 | B-flat 4 |
|---|---|---|---|---|---|---|---|
| noise | 0.0055 | 0.0074 | 0.0079 | 0.0052 | 0.0082 | 0.0094 | 0.0176 |
| gamma | 0.45 | 0.45 | 0.45 | 0.2 | 0.25 | 0.25 | 0.25 |

A power law in gamma leaves 3.2 dB rms (6.3 dB at most), against 3.3 for one value. So the pp cells
do not support a law over the blowing pressure. **v91** sets G3 pp alone: 0.012 to 0.005, held note
only, start spliced from v74's noise.

### 33.5 The judgement

**Seed 0 (tuning).** No correction factor was applied. Per dynamic, v90 / v74's wander on the same
seed against the knots' ratio has a median of 1.04 at pp, 0.98 at mf and 0.95 at ff. The exceptions
are single cells:
- B-flat 4 mf rose x110 for x15.5 in lip_gain, and failed GRAIN;
- C4 pp and B-flat 4 pp rose about 2x more than linear.

33.0 allows no per-cell factor, so v90 went on as frozen. Listener failures on seed 0: v74 0,
v89 0, v91 0, v90 1.

**Seeds 1-4 (judging) and 9-12 (untouched)** (`seeds33-table-*.txt`, `fails33.txt`,
`wander33-seeds.txt`). Rows are paired differences from v74, with 95 % intervals:

| | TinySOL median | count | Iowa median | count | listener failures (v74's) |
|---|---|---|---|---|---|
| v89, seeds 1-4 | -0.006 [-0.050, +0.039] | -1.0 | +0.041 [-0.155, +0.237] | 0.0 | 17 (20) |
| v89, seeds 9-12 | +0.020 [-0.048, +0.088] | -0.25 | +0.029 [-0.005, +0.063] | +0.25 | 10 (16) |
| v90, seeds 1-4 | **+0.135 [+0.056, +0.214]** | +1.0 | +0.139 [-0.015, +0.293] | **+2.0 [+0.16, +3.84]** | **28** (20) |
| v91, seeds 1-4 | -0.000 [-0.011, +0.011] | 0 | 0.000 | 0 | 18 (20) |
| v91, seeds 9-12 | +0.008 [-0.018, +0.035] | 0 | -0.002 [-0.070, +0.066] | 0 | 15 (16) |

**v90 (the whole law) fails.** It is established worse on TinySOL's median and Iowa's count, and the
listener has 8 more failures: GRAIN and AIR at G3 pp, C4 pp, B-flat 4 pp and B-flat 4 mf. Raising the
lip does not stay linear. On seeds 1-4:
- C4 pp wanders 3.65 cents against a target of 0.79;
- B-flat 4 mf wanders 3.19 against 0.31.

Its untouched seeds were not rendered. **The raising half is rejected.** The steadiness of the high
pp and mf notes is not reached through the lip's wander.

**v89 (lowering only): the listener is better, the ladder cannot tell.**
- **Listener failures it removes:**
  - B-flat 2 mf's AIR: 3 of 3 on seeds 1-4, 2 of 2 on 9-12;
  - B-flat 2 mf's GRAIN (1);
  - F2 mf's GRAIN (3 of 3 on 9-11);
  - F2 mf's BLUNT (1);
  - B-flat 2 pp's GRAIN (1);
  - B-flat 2 mf's BLUNT on seed 11.
- **Listener failures it adds:**
  - B-flat 2 mf's BLUNT on seed 9;
  - B-flat 2 pp's AIR at 0.2-1 kHz on seed 1. That is -26.0 against a gate of -26.3, which v74
    passes on that seed; the breath noise is the same against a slightly weaker tone.
- **The wander** (median over seeds 1-4 and 9-12) drops into the takes' bands:

  | cell | v74 | v89 | the takes' band |
  |---|---|---|---|
  | B-flat 2 mf | 1.55 | 1.05 | 0.55-1.22 |
  | F2 mf | 1.13 | 0.68 | 0.35-1.12 |
  | B-flat 2 pp | 1.28 | 1.24 | 0.35-2.09 |

  The drop is less than linear, because each cell's own wander remains.
- **The ladder** is not separable on either seed set. Its Iowa means are positive on both, and
  TinySOL's on 9-12. So by the letter, v89 does not "at least equal" v74 on the ladder.
- **Verdict:** undecided, so it goes to the owner's ear. It is held for the next page.

**v91 (G3 pp's noise): it removes exactly its own failures.**
- G3 pp's AIR at 0.2-1 kHz is gone on 3 of 3 seeds (1, 2, 10), and it adds nothing.
- The ladder ties: 0.000 / 0.000 on seeds 1-4, and +0.008 / -0.002 on 9-12, against v74's own
  sd of 0.043 over the seeds.
- On seeds 1-4 it at least equals v74 by every part of the rule. On 9-12, TinySOL's mean is +0.008,
  not separable.
- **Verdict:** it goes to the owner's ear, held for the next page. Its one audible change is less
  breath on G3 pp's held note.

v89 and v91 touch different cells (F2 mf, B-flat 2 mf and pp; G3 pp). They are not combined here,
as with v86-v88, until the owner has heard them.

**What is left.**
- B-flat 2 mf's slow start (BLUNT on 1 seed in 4 either way) is the steepening's, not the lip's.
- B-flat 2 pp's air sits on the gate: its breath noise against the tone.
- The pp tongue-gap starts and F2 ff / F2 pp are untouched, for the owner's pages.
- v74 itself does not sound F2 mf or F2 ff on seed 12 (`DOES NOT SOUND ITS NOTE` in the ladder's
  log). Neither do v89 and v91 there, so it is v74's own.

## Round 34: notes that do not sound; the five undecided parts summed

### 34.0 What comes first

v74 does not sound F2 mf or F2 ff on seed r12. A silent or wrong note is worse than anything on
the ladder, so step 1 is to find out why and how often. Step 2 is the sum. B-flat 2 mf's slow start
stays open unless step 1 shows it is the same weakness.

### 34.1 Notes that do not sound: the reader, the slide, the semitones

**v74r12's F2 mf** (`tb_sound34.py diag 41 mf v74r12`): the lip finds the note (+17 c). The slide's
first move, to 0.990 of the bore, throws it into the next regime (-371 c by the tracker). The guard
stops the slide but keeps that bore, so the whole note sounds 103.6 Hz, and the varispeed moves it by
313 c. Nothing in the lip or the start is at fault.

**The survey** (`tb_sound34.py survey`): short renders (0.6 s) of the whole player, the test being
"sounds the asked note by 400 ms" (`octave.sounds_at` on 0.30-0.45 s). v74 on 40 seeds: F2 mf, F2
pp and B-flat 2 ff 40/40, but F2 ff 16/40, the other 24 reading 174-175 Hz.

**The reader was at fault, not the trombone** (`tb_reader34.py`). On 4 failing and 4 passing seeds
of F2 ff the partials (k f, k = 1..8, dB re the strongest) are the same:

| | k1 | k2 | k3 | k4 | k5 | k6 | k7 | k8 | odd/even |
|---|---|---|---|---|---|---|---|---|---|
| v74, failing seeds 1, 2, 4, 5 | -14.4 to -14.7 | -0.9 to -1.2 | -5.2 to -5.9 | 0 | -3.1 to -3.9 | -1.1 to -1.4 | -8.4 to -10.6 | -1.6 to -2.4 | -5.2 to -5.9 dB |
| v74, passing seeds 3, 10, 11, 13 | -13.6 to -14.3 | -0.6 to -1.2 | -5.2 to -6.4 | 0 | -2.6 to -4.2 | -1.2 to -1.9 | -7.4 to -10.9 | -2.2 to -3.1 | -4.9 to -6.3 dB |

The passing seeds read 174 Hz too on 3 of 4 in the next window (0.45-0.60 s). The lip sits at 83.8-84.5
Hz and 122.6-123.7 Hz (0.82 and 1.2 of the note times the scale 1.17-1.18 the tuning chose), the
same on every seed. The same reader over the real takes at their own onsets:

| take | reader 1 | odd/even | k1 |
|---|---|---|---|
| Iowa F2 ff | **174.9 Hz** | -1.2 dB | -12.5 dB |
| TinySOL F2 ff | 87.6 Hz | -0.1 dB | -15.5 dB |
| Iowa E2 ff | **168.3 Hz** | -0.1 dB | -14.2 dB |
| TinySOL E2 ff | **164.4 Hz** | -0.4 dB | -16.4 dB |
| Iowa F-sharp 2 ff | **185.8 Hz** | -2.6 dB | -14.0 dB |
| TinySOL F-sharp 2 ff | 92.8 Hz | -0.8 dB | -17.2 dB |

Four of the six real takes "do not sound their note" by it. At the bottom of the loud range the
fundamental is 12-17 dB under the strongest partial, and the subharmonic sum prefers the octave above.

**Reader 2:** the same SHS pitch, but a reading of the octave above counts as the note when the
note's odd partials are there (odd/even > -15 dB, the test reader 1 already made). A tone on F3 has
none of F2's odd partials. It reads all six real takes as their note. It keeps every reader-1 pass
and changes nothing else. On it, v74's F2 ff is **39/40**. The one left, seed 29, is the slide again
(-205 c at 0.990 of the bore, the whole note at 138-141 Hz).

The ladder used reader 1 too (`deep_w2.py`: the render's own `sounds_throughout` and
`octave.sounds_at`). Of the renders it left out as `DOES NOT SOUND ITS NOTE` that are still on disk,
17 of 20 sound their note by reader 2 (`tb_reader34.py ladder`). All 17 are F2 ff: v74 r2-r5 and
r12, v86 r2-r4, v88 r4, v89 r2-r4 and r12, v91 r2-r4 and r12. The three real ones are F2 mf on r12
(v74 and v91 at 103.6 Hz, v89 at 124 Hz). **So F2 ff has been in the ladder's comparisons with v74
on seed 1 of the four judging seeds only.**

**The semitones between the cells** (2 seeds each, 23 notes x 3 dynamics, v74, reader 2). The model
knew only its cells' slide positions, so the standard tenor chart was added for the notes in between
(`CHART_SEMI`, used only where `CHART` has none: every cell keeps its bore to the bit). 137 of 138
sound. The one failure, **A-flat 2 pp, seed 1**: the lip finds the note (+6.7 c). The tracker reads
the slide's first move (0.996) as +146 c, under the 150 c guard, although the reader hears +8 c
there. The slide follows that reading 150 c out into C-sharp 3's regime, and the whole note sounds
138-139 Hz (+496 c). F-sharp 2 pp met the regime guard on one seed and still sounds.

(`CHART`'s own A-flat 4 entry, (2, 6), names partial 6 at third position, which is E-flat 4's; the
chart has A-flat 4 on partial 8. It is kept as it was, and A-flat 4 sounds on both seeds anyway.)

**The cure, `v93` = v74 + `slide_revert` + `slide_check`.** The slide goes back to its last good
bore when a move meets another regime (`slide_revert`). It also goes back when the tracker's reading
is not the pitch reader 2 hears, within 50 c (`slide_check`). On the three wrong notes found (renders
of 1.2 s, reader 2 at 0.30, 0.60 and 1.00 s):

| note, seed | v74 | v93 |
|---|---|---|
| A-flat 2 pp, survey 1 | 139.3 Hz throughout | 103.6, 103.6, 101.4 Hz |
| F2 ff, survey 29 | 138.3 Hz throughout | 86.5, 87.7, 87.7 Hz |
| F2 mf, r12 | 154-155 Hz throughout | 85.8, 87.1, 87.1 Hz |
| F2 ff, r12 (no event) | 87.7, 87.1, 87.1 Hz | the same render |

v92's "step 1's cure" (34.2) is this pair: `v92h` carries both.

### 34.2 The sum's rule (written 2026-12-24, before v92 is rendered or any of its numbers read)

**v92 = v86 + v87 + v88 + v89 + v91 + step 1's cure**, built part by part so that each part can be
taken out (`lip_trombone.py`: `v92h` holds the held note, `v92`'s `start_splice` the starts).

| cell | part acting there | where in the note |
|---|---|---|
| F2 ff | v88: `steep_gain` 0.85, take-off +10 % over 100 ms | whole note |
| F2 pp | v88: take-off +10 % over 100 ms | start, spliced 0.5-0.6 s (its own span, `windows`) |
| F2 mf | v89: lip_gain 1.48 | whole note |
| B-flat 2 mf | v89: lip_gain 1.03, `steep_gain` 1.5 | whole note |
| B-flat 2 pp | **v86 (tongue gap 0) + v89 (lip 1.82)** | v86 in the start; v89 in the held note. One start variant carries v86's gap with v74's lip 3.0, spliced 0.12-0.15 s into the held note at 1.82 |
| D3 pp | v86: tongue gap 1 | start, 0.12-0.15 s |
| G3 pp | **v86 (tongue gap 0) + v91 (noise 0.005)** | as B-flat 2 pp: the start variant has v86's gap and v74's noise 0.012 |
| C4 pp | v86: tongue gap 2 | start |
| G3, C4, F4, B-flat 4 ff; F4 mf | v87: the steepening at 0.25 in the start | start, 0.12-0.15 s |
| every cell | step 1's cure (`slide_revert`, and `slide_check` added once 34.1 found it) | the tuning, where the slide meets another regime or follows a misreading |
| B-flat 2 ff; D3 mf, ff; G3 mf; C4 mf; F4 pp; B-flat 4 pp, mf | none | v74 |

**The splice where two parts meet (B-flat 2 pp, G3 pp).** I report, per judging seed:
- the alignment's correlation in the crossfade span (`splice_corr`);
- the largest step of a 5 ms RMS envelope (dB per 5 ms) over 0.10-0.20 s after the tongue, against
  the same span in v86's own render (one part, the same start) and in v74's (no splice).

"Joins cleanly" means the correlation is at least v86's own at that cell and seed less 0.05, and the
step is no larger than the larger of v86's and v74's plus 1 dB.

**The judgement, 30.0 as amended:**
- **Seeds 1-4:** the TinySOL and Iowa ladders' paired medians and counts, and the listener's
  failures summed over the four seeds, against v74's on the same seeds.
- **The untouched check** uses four new offsets, fixed here: 95003, 102001, 109013, 116009
  (r13-r16). v74 is rendered on them too.
- **Round 26's yardstick, read again on the judging seeds:** per cell, the total distance from the
  TinySOL take to the model, over the distance from the take to Iowa's (raw reading). The median
  over the 21 cells is given per seed for v92 and v74 beside it (round 26: 1.61 for v74's original
  seed), paired by seed with the 95 % interval. It is read on the stored 2.5 s renders, the same for
  both.

**The outcomes:**
- **v92 passes** if it at least equals v74 on seeds 1-4 and on r13-r16: both paired means ≤ 0, no
  higher count, no more listener failures.
- **It fails** if any of these is established worse.
- **Otherwise it is undecided.**

None of this decides the parts. If the owner prefers v74 in one of the notes on his pages, that part
comes out and v92 is read again.

**Amended by the coordinator's rulings after 34.1:** v92 is judged against **v93**, not v74 (if v93
becomes official, 34.4), with reader 2, on the same seeds and the same rule.

### 34.3 Rounds 30-33 read again with reader 2

The ruling: the ladder and the listener read the trombone with reader 2 from now on (`deep_w2.sounds`,
`listener_w2.fold_octave`). The judgements of rounds 30-33 were read again on the same renders
(`tb_reread34.py`). v87r2-r4 and v90r1-r4, whose files had been cleaned, were rendered again: the
renders are deterministic.

| comparison | old verdict | reader 2 | changes |
|---|---|---|---|
| v86 - v74, seeds 1-4 (30.3) | medians -0.038 / -0.025 n.s., partials 2-5 better on TinySOL; listener 20 / 20 | -0.018 / -0.002 n.s., partials 2-5 better on TinySOL; listener 19 / 19 | none: still the owner's ear |
| v87 - v74, seeds 1-4 (30.5) | +0.004 / 0.000, ties; listener 20 / 20 | +0.000 / 0.000; 19 / 19 | none |
| v88 - v74, seeds 1-4 (31.5) | -0.009 / -0.024 n.s.; listener **20 → 7** | -0.003 / -0.008 n.s.; listener **19 → 7** | the count: v74 had 20 only by the misread F2 ff on seed 2 |
| v88 - v74, seeds 5-8 | -0.008 / +0.006 n.s.; listener 16 → 10 | -0.007 / -0.002 n.s.; 16 → 10 | none |
| v89 - v74, seeds 1-4 (33.5) | -0.006 / +0.041 n.s.; listener 17 (20) | -0.005 / +0.045 n.s.; 16 (19) | none: undecided |
| v89 - v74, seeds 9-12 | +0.020 / +0.029 n.s.; 10 (16) | +0.017 / +0.047 n.s.; 10 (16) | none |
| v90 - v74, seeds 1-4 | TinySOL median **worse**, Iowa count **worse**; 28 (20) | TinySOL median **worse**, Iowa median **worse** (+0.161 [+0.075, +0.247]), Iowa count n.s.; 27 (19) | which Iowa reading is established; v90 fails either way |
| v91 - v74, seeds 1-4 | 0.000 / 0.000; 18 (20) | -0.004 / 0.000; 17 (19) | none |
| v91 - v74, seeds 9-12 | +0.008 / -0.002; 15 (16) | +0.012 / -0.002; 15 (16) | none |

(medians TinySOL / Iowa, paired means; listener failures at the saxophone's thresholds.)
- **The renders that sound:** on seeds 1-4, v74 and every candidate now have 21 of 21 on both sets
  (20 of 21 on seeds 2-4 before). On seed 12 they have 20: the real F2 mf wrong note stays out.
- **The listener's F2 failures:** the only failure reader 2 removes, for every version, is F2 ff's
  PITCH on seed 2 (174.2 Hz read for 87.3). F2 ff's swell, air and BLUNT failures stay as counted.
- **The owner's r32 page** plays v74r1 and v88r1 at F2 ff. Both are the note: reader 2 hears it in
  every window from 0.30 to 2.15 s, and the partials put them at -0.9 and -1.1 c.

### 34.4 v93: the slide's cures, and the base from now on

**v93 = v74 + `slide_revert` + `slide_check` + `held_check`** (34.1).

- **The +29.7 c varispeed on A-flat 2 pp, survey seed 1, explained.** Under v93's first form the lip
  kept the secant's 0.986 of the note. There the pp note fades (-24 to -41 dB), drifts to +33 c and
  flips to the next regime (+646 c) about 1.7 s in, at every slide position tried (1.0 to 0.985).
  The tracker then holds its last reading, so the varispeed took out a constant. On the lip 0.952 (an
  earlier try that sounded) the note holds at every position, 6-11 dB louder.
- **`held_check`:** if the chosen note does not hold by reader 2 in every 1 s window, the player plays
  it again on the other lip settings that sounded, nearest the aim first.
- **Bit-identity:** on the judging seeds 1-4, 84 of 84 cells without a slide event are identical to
  v74's, and 0 differ.
- **Sound at 2.5 s** (held by reader 2):
  - A-flat 2 pp 40 / 40 (the slide met another regime on 4 and was put back);
  - F2 ff 40 / 40 (one regime);
  - F2 mf 40 / 40;
  - all 69 semitone cells and the 19 other cells on 2 seeds (the 19 at 2 seeds, not 40: approved).
- **Coverage:** 0 of the 90 semitone / dynamic cells 41-70 unrendered.

**Ruling (the coordinator, 2026-12-25): v93 is the official base, replacing v74.** This changes
rulings B and C. Why:
- Every failure left (three loose locks, F2 pp's and F-sharp 2's bends) is v74's own sound, to the
  bit.
- v93 cures every wrong note v74 has (A-flat 2 pp, F2 ff, F2 mf, 40 / 40 each) without touching another
  cell.
- A strict improvement does not wait for defects it did not make.

The gates still stop the word "done". **v93's open defects:**
- F2 pp's bend (+104 to +107 c, every seed);
- F-sharp 2's bends (mf k2 +93 c, pp k2 +55 c);
- the loose locks of G2 pp k2, A-flat 2 mf k1 and G2 mf k2 (34.5).
- G2 pp's flicker between regimes (78 c swing, correlation 0.05 s, 71 % of its variance above 2 Hz;
  34.9): not wander, kept out of the wander rule, re-read after v95.
- F-sharp 2 pp's loose locks on survey seeds 1 and 7 (seeding 2, 2.41 and 4.70 c) and F-sharp 2 ff k1's
  bend (+141.5 c, seeding 2), found in v95's check (34.11).
- F2 pp's bend is unsolved, not waiting: the lip lift (v95) fails its bars (34.11).

Later versions are compared with v93.

### 34.5 The lock gate

`tb_lock34.py` loads W2's `lock_r34.py` by path.
- **The bar, from the takes before any render was read.** The first reading gave 253 c: one "take"
  is a catalogue segment holding a silence (Iowa's pp C4B4 run at 28.1-34.7 s, labelled C5: 169 c,
  R 0.07).
  - The rule added (approved): a take with a run of 0.25 s more than 20 dB under its median is not a
    steady note. It removes only that segment.
  - From the 213 steady takes: 1.5 x 0.83 c (TinySOL B-flat 1 ff) = **1.25 c**.
  - The low notes E2-B-flat 2: every take 0.47 c or less, so a weak fundamental does not read as
    unlocked.
- **The renders:** 358 of v74 and v93 (the ladder's and the survey's kept renders).
  - v74r12 F2 mf reads 54.6 c (the wrong note v93 cures).
  - v93 has three over the bar: G2 pp survey k2 3.30 c, A-flat 2 mf k1 2.49 c, G2 mf k2 1.96 c
    (R 0.94-0.97).
  - None of the three has a slide event, so all three are v74's own.
- **Why (`tb_lockdiag34.py`, against a locked seed of each note).**
  - The guess was that the lip settles off the regime after the tuning and that this comes before the
    beating. It is refuted:
    - at mf the unlocked renders' lip sits 1-4 c from the pitch in the first second, closer than the
      locked control's 4-18 c;
    - the turning starts with a large late swing of the lip's wander (A-flat 2 mf k1: +22 to -20 c
      over 1.5-2.3 s).
  - What fits is the swing's size. The largest pitch swing within 0.6 s: G2 mf unlocked 33 c / locked
    20 / takes 6.6-9.8; A-flat 2 mf 25 / 16 / 9.2-9.3. At pp it does not hold: the locked G2 pp k1
    swings 39 c, at a weak second partial.
  - G2 mf k2 and A-flat 2 mf k1 have the same wander course (the survey's seeds collide across
    neighbouring notes). The same wander unlocks both notes, so there are two independent cases.
  - So a replay on another lip would not cure it (ruling: no held-note lock check). The cause is the
    swing's size, which an ear hears as an unsteady player, lock or no lock. It is taken up in 34.9.

### 34.6 The tune bend: where the tuning leaves each note

The ruling: print the scale the tuning ends on for every cached cell, count on the trombone only what
is left after the written slide position, and flag any cell more than 50 c away (`w2common.tune_bend`:
1200 log2(scale) + the varispeed) or sounding another partial than its position and chart call for.
`tb_scale34.py` reads every v74 / v86-v88 ladder cache and every survey record. The survey now keeps
the scale, the slide's and the lip's numbers (from 34.4 on).

- **F2 pp is over the bar on every seed and every version: slide +103 to +109 c** (scale about
  1.064). Its partial is right (2), and the varispeed is 2 c or less. It is v74's own: v93 inherits
  it. It is listed as a known defect, and sections 34.7-34.8 look for its cause.
- v74r10 F2 mf: +59 c. v74r12 F2 mf: +296 c (the known wrong note, cured in v93 by `slide_revert`).
- Everything else is within the bar: F2 ff +31 / +32 c; the r30 page's notes (seed r1) +8 c or less;
  the r32 page's G3, C4 and B-flat 4 ff +17 c or less.
- **The owner's pages:** the r32 page's F2 files (v74r1, v88r1 ff) are the note (34.3). F2 pp
  sounds its own partial at the written pitch, and both of the page's files share the bend. The
  coordinator ruled the page stays with the owner.

### 34.7 The second resonance out on the slide, on paper (`tb_bore34.py`)

The ruling: before any lip tuning that would hide F2 pp's 107 c, look at the bore. A second
resonance 177 c under the fourth at sixth position looked like a bore fault. Print the resonances
beside published measurements; if ours is flatter beyond their error, find the dimension.

**The published peaks** (each read from the source's text):

| source | instrument, slide | peak 2 re peak 4 | error |
|---|---|---|---|
| Braden 2006, Fig. 8.4 (BIAS) | Conn 88H, in | -63 c | +-5 c (his bars), read +-3 |
| Boutin, Fletcher, Smith & Wolfe 2013 (SMAC), section 3 | Yamaha YBL 321 bass (valve off), in | -13 c (range -26 to +1 over playing) | +-0.26 % (+-4.5 c) |
| Myers 1998, Fig. 4.4 (effective cone lengths) | Huschauer tenor, Vienna 1794, 10.8 mm bore, in / out 500 mm | -184 / -166 c | not stated |

Braden measured the slide in only ("Impedance measurements are here taken only with the slide closed
in first position", 7.1). No published slide-out measurement of a modern tenor was found. An
Acoustics Today figure (Campbell et al. 2021) shows first and seventh position curves without
numbers. Myers' Huschauer is the only slide-out instrument.

**Ours, re peak 4, peaks 2..8:** 1st -76 +2 0 +10 +15 -1 -17; 3rd -121 -6 0 0 +8 +9 -6; 6th -177 -30
0 -2 0 +7 +10. From 1st to 6th our peak 2 moves -101 c re peak 4 (-103 re peaks 5-8). The Huschauer
from in to out moves +18 re peak 4 (-29 re peaks 5-8).

**The checks:**

- **Is it the 88H's dimensions?** One part at a time (`parts`; cup 2-7 cm3, backbore, slide and neck
  radius, bell flares, bell throat): the trend runs from -27 to -143 c. Only two settings soften it:
  a 6.2 mm slide radius (not an 88H) and an 8.0 mm neck (first position then -123, far from
  Braden's -63). No plausible 88H dimension cures it.
- **Does our code give the Huschauer's trend on a Huschauer-like bore?** (`check`) The bore from
  Heyde's proportions in Myers: 10.8 mm, seven-ninths cylindrical, the bore one bell diameter deep
  3.5 x the cylinder's; the mouth guessed at r 45-60 mm.
  - The code gives Myers' peak 3 (-82 against -85 slide out) and peak 4's shift (-557 against -562 c).
  - It gives the upper peaks' stretch (+36..+46 against +41..+54).
  - It does not give peak 2: it is 45 c too flat slide in and 100 c slide out, a trend of -37 to -46
    against +18.
  - The 88H with every radius x 0.777 gives -112.
- **How the code extends the slide.** It lengthens one cylinder at the inner tubes' radius. A player's
  slide bares two outer legs, wider, with a step at each end.
  - Built that way at r 7.35 / 7.60 mm, the 1st -> 6th trend is -81 / -59. So the build accounts for
    22-44 c, depending on the radius.
  - No maker publishes the outer tube's bore for a .547 slide. Votaw's handslide repair guide sells a
    0.585" mandrel "matching" popular models, and a mandrel runs about 0.005" under its pipe. That
    gives a pipe of about 0.590" (r 7.49 mm), an inference; the range is 0.580-0.600".
- **A second method** (`methods`): a distributed hemispherical cup, and spherical-cap wavefronts in
  the bell (Benade; Caussé, Kergomard & Lurton 1984).
  - The 88H's peak 2 re 4 at Braden's slide: -70 / -70 / -65 / -65 (plane, distributed cup, caps,
    both), against Braden's calculated -69 and measured -63.
  - The slide trend: -100 or -101 by every method. The Huschauer-like trend: -44 to -46 by every
    method.
  - The walk is not the cause. The Huschauer's gap goes to its unpublished mouthpiece, leadpipe and
    bell, and a 1794 instrument is not chased further (the coordinator's ruling).

**The outer legs as a candidate (v94, not rendered).** `geometry("88h_legs")` (off unless set;
first position stays the 88H's own, 1.457 m, to the bit; without it the profile, the walk and the
positions are bit-identical to before).
- At r 7.49 F2's own resonance rises 33 c, and its cooperative regime 21 c. F2 pp's bend would be
  about 74-86 c: still over the bar.
- The step also pulls peak 3 down 15-50 c at positions 2-5 (D3: -48 c on its own peak), and the values
  swing with the inferred radius.
- **Ruling: no v94.** A fix that rests on an inferred radius, moves D3 by 48 c and still fails its own
  bar is not rendered. The switch stays, and the legs come back only with a published outer bore.

One more measured fact: the Huschauer at 500 mm out has its peak 2 at -166 re 4, flatter than our
legs' -144. A far-out second resonance well under the series is real, at least on the one instrument
measured. By the ruling's third case, the player's lip does the remaining work in life.

### 34.8 The lip lift on the far second-partial notes (rule written before any render)

**What players are measured to do.** Boutin, Smith & Wolfe (JASA 147, 2020, "Trombone lip mechanics
with inertive and compliant loads") measured seven players on a Yamaha YBL 321 in first position.
- B-flat 2 was "lipped" over 100-125 Hz, and the lipping-up group was 116-126 Hz. Normal playing was
  112-118 Hz, the expert's 114.8 Hz, on a bore peak at 113.0-113.9 Hz (Boutin et al. 2013, the same
  instrument).
- Their conclusion: players "are capable of 'lipping up' roughly half a semitone and 'lipping down'
  roughly a tone". The range is roughly symmetric about the impedance peak, and the limits are stable
  notes.
- So the highest measured stable lip-up is 126 / 113.45 Hz = **+181 c above the resonance**. A
  typical lip-up is about half a semitone above normal, which itself is about +20 c.

**Where v74 / v93 stand.** Before the slide moves, F2 sounds -30 c (mf, ff) and -106 c (pp) under the
note, on its own resonance at -173 c. The lip and the cooperative regime already hold F2 pp 67 c above
its resonance: about what the typical player reaches.

**The rule (`lip_lift`, v95 = v93 + the lift):**
- It applies to every second-partial note at positions 5-7 (in the model's range: F2 and F-sharp 2),
  never one note's value.
- After v93's tuning of the lip, the lip aims at the note, but no further above the bore's own
  resonance than the measured +181 c, and never past the note. What is left, the slide takes. Players
  do correct with the slide.
- Every other note, and every note of the rule already within 3 c, keeps v93's tuning (the code path
  is untouched for them).
- With the typical lip-up as the cap instead, the rule would move nothing (F2 pp already at +67).

**The bars, before v95's numbers are read:**
1. F2 pp / mf / ff (the ladder's seeds 1-4 and 13-16) and F-sharp 2 (survey seeds 1-8, 2.5 s): the lip
   within the cap; the slide 50 c or less (any beyond reported); the right partial; the note held by
   reader 2; the lock gate.
2. Every cell outside the rule bit-identical to v93 (`tb_reread34.py same v95 ... v93`).
3. The ladder against v93, seeds 1-4 and 13-16, under rule 30.0: no median, count or listener failure
   of F2 established worse.
4. F2 pp's colour: partials 1-8 beside the takes (`tb_lift34.py takes`). Iowa F2 pp -12 -2 -7 -2 0
   -5 -11 -17; TinySOL -10 -3 -5 -4 0 -3 -4 -8 (dB re the strongest, 0.5-2.0 s).

### 34.9 The pitch wander's swing, note by note (`tb_swing34.py`, existing renders and takes only)

Read from what was already rendered (the ladder's v93 seeds and the 2-seed survey) and the steady takes
(34.5's run rule). Course of the held part: 0.15 s windows, 0.05 s hop, detrended; per cell the median
largest swing within 0.6 s, the range, the correlation time (autocorrelation to 1/e) and the share of
the variance above 2 Hz. Every cell rests on two takes or fewer (E3 pp, F-sharp 4 pp, G4 pp on one), so
every line is marked as resting on fewer than three: a ratio is a pointer, not a verdict.

- **The knots** (41, 46, 50, 55, 60, 65, 70): render / take swing median 0.80, range 0.33-1.45. Low knots
  near or above the takes (B-flat 2 pp and mf 1.41, F2 mf 1.28); F4 and B-flat 4 too steady (0.33-0.59).
- **The semitones between:** median 0.87, range 0.21-5.97. The excess is all between knots 41 and 46:
  G2 pp 5.97 (78 c, correlation 0.05 s, 71 % above 2 Hz: a flicker between regimes, not a wander), G2 mf
  3.23, A-flat 2 mf 2.40, F-sharp 2 pp / ff about 1.6, A2 1.25-1.51. From B2 up to E-flat 4 the semitones
  sit with the knots (0.5-1.5). E4-A4 too steady (0.21-0.55 at pp and mf).
- **Speed:** the renders' correlation time 0.10-0.20 s against the takes' 0.10-0.35 s; the renders mostly
  wander faster. The fast share is mixed, with no rule in it.
- **Reading:** the knots' lip_gain is near right low and too small high; the fault concentrated in G2 /
  A-flat 2 sits where the PCHIP interpolation between 41 and 46 meets notes far out on the slide, where
  the lip turns the same wander into more pitch (34.8's notes outside their resonance). The change waits
  for the v95 ladder and will be its own version, with one rule from this table that states whether it
  sets the pitch swing or the lip's.

**The survey's seeding.** The survey's cell seed plus 1000k + 17 gave neighbouring notes the same wander
(G2 mf k2 = A-flat 2 mf k1, 34.5). From now on the survey adds 1000003k + 17 (`TB_SURVEY_SEEDING`,
default 2; files and keys carry `-s2`); no collision across MIDI 30-79, three dynamics, 40 seeds. The
old surveys are not re-run; G2 and A-flat 2 count as two independent cases. The engine's Halitus voice
hashes seed, key and note id (`note_seed` in `halitus_unit.rs`), so two keys or two repeats never share
a noise; the trombone's port must seed the same way and never from a MIDI-linear seed (port list).

**The wander's version after v95 (the coordinator, 2026-12-25), written before it is built:**
1. **The target is one smooth law over pitch and dynamic**, fitted to all the steady takes pooled
   (every note, both sources), with its spread printed. No cell is fitted to its own two takes. Each
   render is judged against the law's band.
2. **Leave-one-source-out:** Iowa's law against TinySOL's takes, and back. If the two disagree by more
   than the band, say so and aim at the band's edge, not its centre.
3. **Re-measure after v95 first.** v95 moves the lip outside its resonance far out on the slide, which
   is where G2's and A-flat 2's excess sits; the rule only does what is left.
4. **G2 pp stays out of the rule** (a flicker between regimes, its own open defect in 34.4); its line
   is read again on v95.
5. **Both ends in one version:** the restless low semitones and the too-still high notes (F4 and B-flat 4
   0.33-0.59; E4-A4 pp / mf 0.21-0.55) under the same law.

**The law, from the takes (`tb_swing34.py law v93`, before v95):** 213 steady takes pooled (Iowa 97,
TinySOL 116); log(measure) = a degree-2 polynomial in pitch (degree fixed before the fit) + pp and ff
offsets; the band is the takes' 10-90 % around the law.
- **Swing:** residual sd 0.35 (log); band x0.64 to x1.51. Centre F2 pp 13.2 c, mf 9.3, ff 10.0, falling
  smoothly to A-flat 4 pp 5.9, mf 4.1, ff 4.4.
- **Correlation time:** residual sd 0.53; band x0.58 to x2.13; about 0.15-0.19 s at every note.
- **Leave one source out:** the swing laws differ by up to x1.67 against a half-band of x1.54 (Iowa
  steadier at pp and mf, x0.71-0.79 below E4; wilder at ff high, up to x1.63). The correlation-time laws
  differ by up to x2.93 against x1.92: Iowa's courses are 1.7-3 times faster than TinySOL's at every
  note. **Both disagree by more than the band, so the rule aims at the band's edge, not its centre:** a
  cell inside the band is left alone, and a cell outside is brought to the nearer edge.
- **v93 against the band:** swing 25 cells under, 59 inside, 6 over. Over: G2 pp 6.5 (the flicker),
  G2 mf 3.5, A-flat 2 mf 2.8, A2 mf 1.7, B-flat 2 mf 1.6, B-flat 3 mf 1.6. Under: every pp and mf from E4
  up, F4 ff and E4 ff, F2 pp 0.55, and a few mid pp. Correlation time 16 under, 74 inside, 0 over: the
  short ones are the pp cells (0.10 s against 0.19), at the band's floor.

### 34.10 The trombone's port list (what the engine port must carry)

- **Seeds.** Every noise of a trombone voice (wander slow and fast, breath, lip tries) is seeded the
  way Halitus seeds: `note_seed(seed, key, id)` in `crates/cantus-dsp/src/halitus_unit.rs` mixes the
  unit's seed, the key and the note id, then a splitmix finaliser, and each stream takes its own offset
  from it. Never a seed linear in MIDI (the Python's `1000·midi + dyn`): two keys of a chord, or a note
  played twice, would then share a wander and drift together (34.9: G2 mf k2 = A-flat 2 mf k1). A test
  holds it: two keys and two repeats of one key give uncorrelated pitch courses (correlation of the
  detrended courses within the spread of independent seeds).

### 34.11 v95 judged on 34.8's bars: not adopted; F2 stays unsolved

The rule (positions 5-7 counted from 1: E2, F2, F-sharp 2; G2 and A-flat 2 are outside it) touched only
F2 in the ladder: 21 of 168 cells differ from v93, all F2; 147 without a slide event identical; 0 with
an event. F-sharp 2 on survey seeds 1-8 (2.5 s, seeding 2).

| bar | v93 | v95 | verdict |
|---|---|---|---|
| F2 pp bend (8 seeds) | +106 to +107 on all 8 | +27 to +47 on 7; r3 +53.6 | improved, one over |
| F2 mf / ff bend | +30 to +39 / +28 to +35 | -3 to +44 / ff r1 +51.8 | one new over |
| F-sharp 2 bend (seeding 2) | ff k1 +141.5, pp k4 +65.4 over | mf k1 +89.7 over (v93 +36.5 there) | moved, not cured |
| lip above our resonance, F2 pp | +101 to +105 | +146 to +172 (cap 181; typical +20) | over 100: by the coordinator's rule F2 is unsolved |
| partial, held | 2, held on all | 2, held on all | pass |
| lock gate (1.25 c) | F2 all <= 0.49 | F2 pp r15 3.45, ff r3 1.72; F-sharp 2 pp k4 3.84 | three new loose locks |
| cells outside the rule | - | identical to v93 | pass |
| ladder, TinySOL (rule 30.0) | - | median +0.040 [-0.017, +0.097], count +0.25, build +0.106 [+0.015, +0.196] **established worse** | fail |
| ladder, Iowa | - | median +0.035 [-0.007, +0.076], count +0.25, build n.s. | not "at least equal" |
| listener failures, 8 seeds (W2's gates) | 37 (F2 lines 24) | 75 (F2 lines 62): F2 air 0.2-8 kHz, grain | fail |
| F2 pp partials 1-8 (dB re strongest) | -14 0 -10 -3 -12 -7 -17 -11 | -5 0 0 -8 -12 -11 -15 -19 | further from both takes (mean abs 4.3 -> 5.8 dB Iowa, 5.6 -> 7.4 TinySOL) |

**v95 is not adopted.** The lifted lip blows breathier (the listener's F2 air lines double), the lock
loosens, and the bend only moves to other seeds. F2 pp's bend stays one of v93's open defects; v92 is
built on v93, not v95. v95 and its seeds stay registered for reference.

**The swing re-measured (34.9, item 2):** v95 makes the wander worse where it acts. Against the law: F2 pp 7.3 -> 19.3 c (x0.55 -> x1.46), F2 mf 10.5 -> 15.4 (over the band), F-sharp 2 pp 16.4 -> 28.8 and mf 8.9 -> 18.6 (both over). A lip lifted further above its resonance turns the same wander into more pitch: direct evidence for 34.9's reading, and the reason the wander rule must set the **pitch** swing per note, not the lip's. G2 and A-flat 2 are outside v95's positions, so their excess (and G2 pp's flicker) stands as v93 has it, bit for bit.

**Found on the way (v93's own, so open defects beside the version):** F-sharp 2 pp loose locks on
survey seeds 1 and 7 (seeding 2: 2.41 and 4.70 c, both identical in v95), and F-sharp 2 ff k1's bend
+141.5 c (seeding 2) with partial 3 strongest.

### 34.12 v89's survey (40 seeds, 0.6 s, seeding 1)

F2 mf 40 / 40; B-flat 2 mf 40 / 40; B-flat 2 pp 39 / 40 (seed 23 wrong: 213 Hz heard; the slide met
another regime on seed 1). v89 sits on v74, without v93's slide cures, so v89s (v89's note table and
start splice on v93) is registered, and `r34k.sh` played B-flat 2 pp seed 23 on each: **v74 wrong (49 Hz),
v93 sounds, v89s sounds.** The silent seed is v74's missing slide cure, not v89's lip; on v93 v89's cells
sound on every seed read.

### 34.13 v92 on v93: the parts and each part's bars (written 2026-12-26, before any v92 render)

v92 as registered in 34.2 already sits on v93: `v92h` = v74 + `slide_revert` + `slide_check` +
`held_check` (v93's three) + the held-note parts; `v92`'s `start_splice` the starts. Nothing is changed
in it for this; v95 is not in it.

| part | cells | in v92 |
|---|---|---|
| v86: pp tongue gap (B-flat 2 0, D3 1, G3 0, C4 2) | B-flat 2, D3, G3, C4 pp | start, 0.12-0.15 s |
| v87: steepening 0.25 in the start | G3, C4, F4, B-flat 4 ff; F4 mf | start, 0.12-0.15 s |
| v88: F2 ff steep_gain 0.85 + take-off +10 % / 100 ms; F2 pp take-off | F2 ff whole; F2 pp start 0.5-0.6 s | as said |
| v89: lips F2 mf 1.48, B-flat 2 mf 1.03 (+ steepening 1.5), B-flat 2 pp 1.82 | F2 mf, B-flat 2 mf, B-flat 2 pp | held note (B-flat 2 pp's start keeps 3.0) |
| v91: G3 pp noise 0.005 | G3 pp | held note (start keeps 0.012) |
| v93's cures | every cell | the tuning |

**Each part's own bars** (a part that breaks one stops the judgement and is reported before going on):
1. **Identity.** On seeds 1-4, every cell where one part acts alone is bit-identical to that part's own
   render (v86r, v87r, v88r, v89r), unless v92's cache shows a slide event there (then reported, not
   failed). Every cell where no part acts is bit-identical to v93 on seeds 1-4 and 13-16, unless a
   slide event. (v91's G3 pp and v89's B-flat 2 pp meet v86 in the start, so they are read by bar 2.)
2. **The joins (B-flat 2 pp, G3 pp)**, as 34.2: `splice_corr` at least v86's at that cell and seed
   less 0.05; the largest 5 ms envelope step over 0.10-0.20 s no larger than the larger of v86's and
   v74's plus 1 dB.
3. **The gates** on every cell, seeds 1-4 and 13-16 (`tb_lift34.py gates`): no failure (bend over 50 c,
   wrong partial, not held by reader 2, lock over 1.25 c) that v93 does not have in the same cell and
   seed.

**The judgement** (34.2, against v93): the TinySOL and Iowa ladders' paired medians and counts, and
the listener's failures summed, on seeds 1-4 and on 13-16. Passes if it at least equals v93 on both
seed sets (both paired means <= 0, no higher count, no more listener failures); fails if any is
established worse; otherwise undecided. Round 26's yardstick (`tb_sum34.py yard v93,v92`) is printed
beside it. A page for the owner only if v92 beats v93 on these bars.

### 34.14 v96: the wander brought to the takes' law (rule and bars written before any render)

**The rule (one for every note):** the note's **pitch** swing is set, not the lip's. Per note and
dynamic, the median swing of v93's renders (`tb_swing34.py rule v93`: 8-10 renders at the knots and
F-sharp 2, 2 elsewhere) is compared with the pooled law's band (34.9); outside it, the lip's wander gain
at that note is multiplied by m = (the band's nearer edge) / (the median swing): the note's wander is
linear in the lip's drive (33.1), so this moves the pitch swing to the edge whatever the lip's
conversion at that note. The edge, not the centre, because the two sources disagree by more than the
band (34.9). Factors within 10 % of 1 are left at 1 (below the median's own uncertainty). G2 pp is left
out (a flicker between regimes). `wander_scale` in `lip_trombone.py`, off unless set.

The 23 factors: pp F2 1.35, F-sharp 3 1.12, E-flat 4 1.22, E4 1.56, F4 1.99, F-sharp 4 1.83, G4 2.02,
A-flat 4 1.72, A4 1.85, B-flat 4 1.39; mf G2 0.43, A-flat 2 0.54, A2 0.88, B-flat 2 0.81, E4 1.27, F4 1.60,
F-sharp 4 1.31, A4 1.19, B-flat 4 1.57; ff B2 1.12, E4 1.29, F4 1.19, F-sharp 4 1.12. Both ends in one
version: the restless low mf semitones down, the still high pp and mf notes up.

**Its bars:**
1. **The swing**, re-measured on v96's renders (ladder seeds 1-4 and 13-16; the semitones in the rule
   on v93's own survey seeds 1-2, seeding 1, so the pair is the same wander): every cell in the rule
   inside the band, or at least half its gap closed; the counts under / inside / over against v93's
   25 / 59 / 6. The correlation time printed beside it, not a bar.
2. **Identity:** every ladder cell outside the rule bit-identical to v93 (seeds 1-4, 13-16), unless a
   slide event.
3. **The gates** (`tb_lift34.py gates v93,v96`, and `tb_lock34.py renders v96` for the survey): no
   bend over 50 c, wrong partial, note not held or loose lock that v93 does not have there.
4. **The judgement**, 30.0 against v93 on seeds 1-4 and on 13-16: both paired means <= 0, no higher
   count, no more listener failures; fails if any is established worse.

### 34.15 The air column at positions 5-7, on paper (`tb_bore34.py heights`, `suspects`)

The coordinator's question: v95 shows the lip cannot buy F2, so are peaks 2 and 3 at positions 5-7 low,
weak or out of line against published slide-out impedance of a tenor trombone?

**What is published with the slide out, and read:**
- Myers 1998 (thesis), Fig. 4.4: the Huschauer tenor (1794), effective cone lengths slide in and out
  500 mm (about 6th position), so peak frequencies only. Peak 2 re 4: -184 -> -166 (+18); peak 3 -85 ->
  -85 (0).
- Myers 1998, Fig. 4.3 and its text: a modern King 3B, slide extended 500 mm, peak envelope as a
  figure only. The text says the extension lowers "the peaks of the first six to eight modes" and
  raises the higher ones relatively.
- Campbell et al. 2021, via Acoustics Today (Summer 2021) Fig. 10B: a tenor trombone in 7th position,
  a figure only; the text gives the second natural note as E2, 82.4 Hz.
- Boutin et al. 2015 (JASA 137): YBL 321 bass trombone, 1st and 4th position, peaks in figures only.
- Not read: the Acta Acustica 2025 table (Courtois T149; the server answered 403) and two HAL papers
  (bot protection, not bypassed).

No numbers for the heights or Q of a modern tenor's peaks at positions 5-7 were found.

**Ours** (88H, positions 5 / 6 / 7):

| | 1st | 5th | 6th | 7th |
|---|---|---|---|---|
| peak 2, cents re 2F | -74 | -157 | -172 | -191 |
| peak 3, cents re 3F | +1 | -22 | -27 | -37 |
| peak 2 height, dB re Zc (re peak 4) | 9.2 (-0.6) | 7.6 | 7.3 (+1.4) | 6.9 (+1.6) |
| peak 2 / 3 Q | 24 / 32 | 21 / 27 | 20 / 26 | 19 / 25 |

- **Not low in Q and not weak.** The heights fall smoothly (peak 2 -2.0 dB and Q x0.82 at 6th),
  less than peaks 4-6 do. So peak 2 gains on peak 4 as the slide goes out.
- That height tilt is the opposite of Myers's King 3B direction (low modes down, high modes up). It
  is a qualitative disagreement of about 2 dB, read from a text, not a figure.
- **Out of line in frequency.** Peak 2 falls 101 c re peak 4 from 1st to 6th, and peak 3 falls 32 c.
  On Huschauer peak 2 rises 18 c and peak 3 holds.

**The two suspects, each pushed far** (`suspects`, peak 2 trend 1st -> 6th re peak 4):
- **The long slide's losses:**
  - every wall lossless: -89;
  - the slide lossless: -89;
  - the slide's losses x2: -99;
  - x2 everywhere: -99.

  At most 12 c either way, so the losses are not the cause.
- **The join with the bell section:**
  - no step at the neck: -135;
  - neck and tuning cone from the slide's radius: -138;
  - the tuning cone twice as long: **-18** (peak 3 +20).

  The join is the lever: it alone moves the trend by more than 100 c. But the variant that flattens
  the trend breaks 1st position against Braden's measured 88H: peak 2 -111 against -63 ±5, and
  peak 3 -51 against -4.

**Reading:** one cause for F2, F-sharp 2 and their bends is possible, and it is the join between the
slide and the bell section, not the slide's losses. If the real 88H's trend were Huschauer's, F2's
peak 2 would sit about 120 c higher at 6th position, and F2 pp's +107 c bend would go.

It is not established. The only slide-out numbers are for a 1794 instrument. Next on paper: a join
geometry fitted to Braden's 1st-position peaks 2-8 (±5 c), with the range of slide-out trends the
fits allow.
- If every fit keeps the trend at -80 c or worse, the bore is cleared.
- If the fits reach near Huschauer's, the bore stays the open suspect. Only a slide-out measurement
  of a modern tenor (beta checklist) can settle it.

### 34.16 The join fitted within the published 88H: the bore is cleared (`tb_bore34.py joinfit`)

**Allowed dimensions.** No neckpipe, tuning-slide or bell-bow bores for a modern tenor are published
beyond the makers' .547" slide bore (and .562" for the F section, not used here). The published
88H geometry is Braden's measured template (thesis, Table 5.1), which our "88h" is. His
reconstruction of the 88H from its measured impedance (experiment VI, section 9.2) came within
0.5 mm of that geometry along the instrument, with discontinuities placed to about 3 mm.

So 300 draws (seed 34) kept:
- every radius of the neck, the tuning cone, the sleeve and the bell's first cone within ±0.5 mm;
- their lengths within ±3 mm.

The mouthpiece and leadpipe were a preset in his template, so their weight on peak 2 is shown by
ranges around it:
- the cup's volume within ±25 %;
- the leadpipe's two radii within ±0.3 mm.

Braden measured three mouthpieces on one trombone: "the alignment of peak 2 is largely unaffected"
(7.2.2).

**Result:**
- **No draw meets Braden's measured 1st position at peaks 2-8 within 5 c.** Peaks 5-8 stay 10-48 c
  off in every draw, as in Braden's own theory against his measurement (up to 40 c, 8.3).
- **Six draws meet peaks 2 and 3 within 5 c.** Their slide-out trend (peak 2 re 4, 1st to 6th) is
  -86 to -102 c, median -95; as built it is -101.
- Over all 300 draws the trend spans -161 to -39 c. It correlates -0.89 with the 1st-position
  peak 2 error, so the measured 1st position pins the trend.
- From 34.15, the slide's losses at x0 and x2 move the trend by at most 12 c.

**The bore is cleared.** No geometry the published 88H allows lifts F2's peak 2 at 6th position by
the ~100 c that would remove F2 pp's +107 c bend. F2 pp's bend, F-sharp 2's bends and F-sharp 2 pp's
loose locks stay open defects of v93. They wait for a measured slide-out impedance of a modern
tenor (proposed for `docs/beta-checklist.md`, for the coordinator to place). No candidate bore, no render.

**A published measurement that bears on it** (found for 34.17): Braden (7.2.3, 9.3.3) measured
trombones with the F valve engaged, about 1 m of added cylinder. "A feature of these F-attachments
found on all instruments measured was a very flat (150c) second peak", normalised to the 4th. So 1 m
of added cylindrical tube on real modern tenors leaves peak 2 about 150 c flat of peak 4: a fall of
about 87 c from the 88H's -63 in 1st position. That is the same direction and size as our slide-out
trend (-101; -177 at 6th), and the opposite of Huschauer's +18. It is not the slide, but it is the
nearest published long configuration of a modern tenor.

### 34.17 Two paper questions: the bend bar for low brass, and F2 on the F attachment

**1. Is ±50 c the right bend bar for F2 / F-sharp 2?** The bar counts the slide's move from the
written position, plus the varispeed: how far the instrument at the chart position missed the pitch.
The sources read:
- Boutin, Smith & Wolfe 2020 (JASA 147, YBL 321, B-flat 2, 7 players; peak 2 at 113.0-113.9 Hz):
  - the stable lipped range was 100-126 Hz, -219 to +181 c about the peak;
  - "roughly symmetrical about the peak";
  - normal playing is "slightly above" the peak (114.8 Hz, about +20 c);
  - players can lip up "roughly half a semitone" and down "roughly a tone".
- Braden 2006: the 88H's peak 2 is 63 c flat of peak 4 in 1st position and players tune by peak 4.
  So B-flat 2 sounds well above its own peak 2, held by the harmonics on peaks 4, 6, 8. With the
  F valve (above), peak 2 is about 150 c flat, and those low notes are played ("stuffy").

So the sources give a wide reach for the **lip** about peak 2. Low notes on a flat peak 2 are
normally sounded 60-150 c above it, and the extreme is +181 c. They give **no number for a slide
correction** away from the chart position, which is what the bend bar measures. The bar is
therefore kept at 50 c, and the defects stay.

For the record, under a bar on the lip instead ("the note within the published reach of its own
peak at the chart position"), F2 sits +173 c and F-sharp 2 +157 c above our peak 2:
- inside the extreme +181 c, so all four v93 bend failures would pass (F2 pp on 8 seeds; F-sharp 2
  ff k1, pp k4, mf k2);
- outside the typical reach (normal +20 plus "half a semitone", about +70 c), so all four would
  still fail.

The model's own lip already sits +101-105 c above the peak at F2 pp, and v95 showed that pushing it
further spoils the sound (34.11). So the open fault is the regime's cooperation with peaks 4, 6
and 8, which on a real trombone carries the low notes above a flat peak 2. It is not the bar.

**2. F2 on the 88H: 6th position or the trigger?** With the F valve, 1st position plays the F series,
so F2 is its 2nd partial (T1). The sources say:
- the attachment "eliminates the need for large slide movements as alternate slide positions can be
  used for outer positions" (Brass Techniques and Pedagogy, ch. 13);
- Braden: "the F-attachment is most frequently used to access the low notes available on this
  resonance" (peak 2).

T1 is common for F2 on an attachment trombone, but no source read says it is the norm over 6th
position, and the Iowa and TinySOL takes do not say which was used.

**Cost of modelling it:**
- the geometry: a 0.965 m loop at .562" (r 7.14 mm) after the neck, its length set so that T1's
  peak 4 is 4 x 43.65 Hz;
- a trigger column in the chart (T1 F2, T2 E2, and so on);
- `position_len` for the trigger;
- off-by-default bit-identity tests;
- about a day of Python, then the ladder (about 10 h of renders);
- in the engine, one more bore table per position class, with no CPU change per voice.

On paper, T1's peak 2 comes out at **-199 c** re peak 4 (6th position -177; Braden measured about
-150 on real attachments). So playing F2 at T1 would not ease our F2, and it is not proposed.

### 34.18 v92 judged on 34.13's bars: undecided by the letter, better where it is established

Renders: v92r1-4 and r13-16, the whole ladder (scratch `v92_bars.txt`, `v92_table.txt`,
`listener-r2/listener-trombone-v92r*.txt`).

**The part bars (all pass).**
1. Identity: the 64 cells where no part acts are bit-identical to v93 on all 8 seeds. The 104 cells
   that differ are exactly the 13 part cells x 8 seeds. Each part's solo cells on seeds 1-4 are
   bit-identical to the part's own render: v86 D3 and C4 pp; v87 G3, C4, F4 and B-flat 4 ff, and F4
   mf; v88 F2 ff and pp; v89 F2 mf and B-flat 2 mf. No slide event was needed to explain a
   difference.
2. Joins: B-flat 2 pp and G3 pp are clean on seeds 1-4.
3. Gates: v92 has the same 8 failures as v93 (F2 pp bend, the open defect), in the same cells and
   seeds; none new.
4. The reed agent's G2 guard over the 168 saved v92 renders: 0 flagged.

**The judgement against v93.**

| | seeds 1-4 | seeds 13-16 |
|---|---|---|
| TinySOL median, paired | -0.024 [-0.108, +0.059] | -0.002 [-0.077, +0.073] |
| TinySOL count | -0.75 | -0.50 |
| TinySOL build | **-0.481 [-0.690, -0.272], established better** | **-0.327 [-0.559, -0.095], established better** |
| Iowa median, paired | **+0.033** [-0.181, +0.247] | -0.031 [-0.192, +0.130] |
| Iowa count | 0.00 | **+1.00** [-1.25, +3.25] |
| Iowa build | -0.327, not separable | -0.442, not separable |
| listener W2 failures (v93 -> v92) | 19 -> 3 | 18 -> 7 |

Round 26's yardstick, seeds 1-4 and 13-16: v92 - v93 = **-0.072 [-0.108, -0.036], established better**.
Per seed, the listener goes 8/4/4/3 -> 2/0/0/1 and 4/6/2/6 -> 2/2/1/2. Most of v93's failures were
F2 ff's attack, air and bluntness and F2 mf's air and grain: these are the cells v88 and v89 fix.

**Verdict (34.2 / 34.13, as written).** Nothing is established worse. But v92 does not "at least
equal" v93 by the letter: Iowa's paired median on seeds 1-4 is +0.033, and Iowa's count on seeds
13-16 is +1. Both are inside their intervals, and each is offset on the other seed set (Iowa median
-0.031; count 0). So the verdict is **undecided**. It does not beat v93 either, because Iowa's mean on
1-4 is above 0. What is established is better: the TinySOL build on both seed sets, the yardstick,
and a listener count about four times lower (37 -> 10). The base stays v93 until the coordinator
rules. No page for the owner.

### 34.19 The v92 / v93 tie-break: its bar, written before any render (coordinator, 2026-12-26)

The ruling: 34.13's bar stands, so v92 does not replace v93 on seeds 1-16. A tie-break with its own
bar follows.
- **Seeds:** fresh only, 17 onwards. Seeds 1-16 are not pooled in, because they suggested the hypothesis.
- **What is rendered:** only v92's 13 part cells; the other 8 ladder cells are v93's, identical by
  34.18's bar 1.
- **Pairing:** v93 is rendered whole on the same seeds.
- **Non-inferiority:** the upper end of the 95 % interval of (v92 - v93) must be under a margin. Each
  margin is half of v93's own seed-to-seed sd over seeds 1-4 and 13-16 (8 seeds).

| measure | v93 sd (8 seeds) | margin | paired sd of v92 - v93 (seeds 1-16) | 95 % half-width at 8 seeds | seeds needed if the true difference is 0 |
|---|---|---|---|---|---|
| TinySOL median | 0.0316 | **0.0158** | 0.050 | 0.041 | 41 |
| Iowa median | 0.0507 | **0.0254** | 0.119 | 0.099 | 87 |
| Iowa count | 0.756 | **0.378** | 1.53 | 1.28 | 66 |

The seeds needed are the smallest n with t(0.975, n-1) x sd / sqrt(n) below the margin.

**Eight seeds cannot resolve any of the three margins.** Two caveats:
- The counts above hold only if the true difference is exactly 0.
- On seeds 1-16, the observed Iowa count difference averages +0.5, above its margin. If that is the
  true value, no number of seeds passes that measure.

Cost:
- About 45 min of render per seed for v93 whole, and about 30 min for v92's 13 cells.
- So 41 seeds take about 50 h, and 87 seeds about 110 h.

- **Superiority:** listener W2 failures must be fewer, with the paired interval clear of 0. On seeds
  1-16 the paired differences were -6 -4 -4 -2 / -2 -4 -1 -4: mean -3.4, sd 1.6, 8-seed half-width
  1.34. So 8 seeds resolve this one if the effect holds.
- **The round 26 yardstick** must not be established worse.
- **Outcome:** passing every measure makes v92 the candidate. Any miss keeps v93 and closes v92.

No render was started for this.

**Withdrawn (coordinator, 2026-12-26).** The margins were set without knowing what the seeds could
resolve, and the table shows the problem: these measures cannot separate two models this close at
any sensible cost.
- 110 h of renders is not worth it.
- 8 seeds would be a test built to fail.
- Restating the margins after the result is not allowed.

So v92 stays undecided by the numbers, and v93 stays official. The question goes to a stronger
instrument, the owner's blind ear (34.20).

**Rule for every later bar in 34.x:** a bar states, before any render, the smallest difference its
seeds can resolve (the 95 % half-width from a paired sd already measured), next to the margin it uses.

### 34.20 v92 against v93 by the owner's blind ear: the bar and the listener's prediction (written before the page exists)

**Trials.** There are 8 trials, part cells only, built from renders that already exist. Each trial
uses one seed, fixed by a rule rather than by listening: the lowest seed of 13-16, so seed 13. The
cells are F2 ff, F2 mf, B-flat 2 mf, D3 pp, G3 ff, C4 pp, F4 ff and B-flat 4 ff.

**Each trial:**
1. The real note: the real take at the same note and dynamic. That is the Iowa anechoic segment where
   one exists, the listener's preferred source, else TinySOL.
   - *Corrected before the page exists:* the first text said "the listener's pair take". A listener
     cell spans plus or minus a semitone, and for C4 pp its pair take is a B3.
2. Then A and B, v92r13 and v93r13 in an order drawn at random.
3. The three are level-matched as on the round 32 page: from 80 ms before the onset, the held note
   0.5-1.5 s after the onset at -26 LUFS.
4. The answers are "A is closer to the real", "B is closer" or "no difference".

The key stays out of the page source and in the scratch notes only. The page is in Spanish, with a
copy-answers button, and it is built only after v96 is judged. If v96 passes 34.14, its own 8 trials
go on the same page, kept separate.

**The bar.**
- v92 is adopted if the owner chooses it as closer to the real in at least 6 of 8 trials, and v93 in
  at most 1.
- Anything else keeps v93 and closes v92.

**The artificial listener's prediction**, committed now so that its agreement with a person can be
measured. It also says how far to trust a count like "37 -> 10" next time. The script is scratch
`predict_tb.py v92 v93 13`, which uses `listener_w2`'s own quantities per cell. Two predictions are
committed:
- **P1, the gates.** These are the quantity behind "37 -> 10". The version with fewer W2 gate failures
  at the cell is predicted closer; if the counts are equal, P1 predicts "no difference".
- **P2, the readings.** For each version, sum how far each reading exceeds the real takes'
  90th-percentile bar, in JND, at the cell. The lower sum is predicted closer. A difference under
  1 JND predicts "no difference".

| trial | W2 gate failures v92 / v93 | P1 | readings over the bar, JND, v92 / v93 | P2 |
|---|---|---|---|---|
| F2 ff | ATTACK / ATTACK + AIR 4-8 | v92 | 30.1 / 39.1 | v92 |
| F2 mf | - / - | no difference | 27.4 / 32.4 | v92 |
| B-flat 2 mf | BLUNT_med / BLUNT_med | no difference | 15.6 / 18.6 | v92 |
| D3 pp | - / - | no difference | 41.9 / 39.7 | v93 |
| G3 ff | - / - | no difference | 15.5 / 18.3 | v92 |
| C4 pp | - / - | no difference | 84.4 / 80.6 | v93 |
| F4 ff | - / - | no difference | 18.7 / 20.9 | v92 |
| B-flat 4 ff | - / - | no difference | 20.9 / 26.9 | v92 |

**What each predicts for the bar.**
- P1 predicts v92 1, v93 0, no difference 7, so v93 stays.
- P2 predicts v92 6, v93 2, so v93 stays: v93 is chosen in more than 1 trial.

Agreement is scored trial by trial (exact matches out of 8, for P1 and for P2), alongside the
verdict.

### 34.21 v96 judged on 34.14's bars: it beats v93 on the ladder, but bar 1 misses on two cells

Renders: v96r1-4 and r13-16, the whole ladder. The survey covers the rule's 16 semitones on v93's own
seeds (seeding 1, k 1-2, 2.5 s). Scratch: `v96_bars.txt`, `v96_table.txt`, `v96_sound.txt`,
`listener-r2/listener-trombone-v96r*.txt`.

**Bar 1, the swing: 21 of 23 rule cells pass, and 2 fail.**
- **Inside the band** (10 cells): E4, F4 and F-sharp 4 ff; F4 and B-flat 4 mf; F-sharp 3, E-flat 4,
  F4, A4 and B-flat 4 pp.
- **Gap at least halved** (11 cells), most of them now within 5 % of the band's edge: B2 ff; G2,
  A-flat 2, A2, E4, F-sharp 4 and A4 mf; E4, F-sharp 4, G4 and A-flat 4 pp.
- What each factor achieves, read on the same 8 ladder seeds, follows the factor closely. Examples:
  F4 pp x2.07 of x1.99; B-flat 4 mf x1.58 of x1.57; A-flat 4 pp x1.72 of x1.72.
- **The two failures:**
  - **F2 pp**, factor 1.35: the swing moves only x1.05, at every seed (x0.96-1.10). The note's wander
    is not linear in the lip's drive there, so 33.1's assumption fails at this cell. That fits F2 pp's
    open defect: its lip sits +107 c above the resonance.
  - **B-flat 2 mf**, factor 0.81: the swing does respond, x0.85 paired. But on the ladder seeds v93's
    median is 16.5, not the rule's 13.7 (n = 10 with the survey). The gap goes from 0.39 to 0.23 in
    log, which is short of half.
  - Read against the rule's own v93 medians instead, the verdict is the same: 21 of 23.
- **Counts under / inside / over** (on the rule's medians; the cells outside the rule are
  bit-identical): v93's 25 / 59 / 6 become 15 / 69 / 6. The 4 cells over are the low mf semitones,
  now 1 %, 7 %, 23 % and 36 % over their band's edge.
- **Correlation time**, printed but not a bar: under the band on 5 cells, against v93's 16.
- **A lesson for the next rule:** aiming exactly at the edge leaves about half the cells just under
  it, by the median's own noise. A later rule aims inside the edge by that noise.

**Bar 2, identity: passes.** The 112 renders outside the rule are bit-identical to v93. The 56 that
differ are exactly the 7 rule cells on the ladder (F2 pp, B-flat 2 mf, F4 pp/mf/ff, B-flat 4 pp/mf) x 8
seeds. No slide event.

**Bar 3, the gates: pass.**
- v96 has the same 8 F2 pp bends as v93 and nothing new.
- The survey sounds 32 of 32.
- One loose lock, G2 mf k2 at 1.58 c, is v93's own (1.96 there). v93's A-flat 2 mf k1 loose lock (2.49)
  goes to 1.10, under the bar.
- The reed agent's G2 guard over the 200 saved v96 renders: 0 flagged.

**Bar 4, the judgement (30.0 against v93): passes, and v96 beats v93 on both seed sets.**

| | seeds 1-4 | seeds 13-16 |
|---|---|---|
| TinySOL median, paired | **-0.023 [-0.043, -0.002], established better** | -0.007 [-0.034, +0.021] |
| TinySOL count | -0.25 | -0.50 |
| Iowa median, paired | -0.040 [-0.105, +0.025] | -0.044 [-0.090, +0.001] |
| Iowa count | -0.75 | -0.75 |
| listener W2 failures (v93 -> v96) | 19 -> 18 | 18 -> 17 |

All four paired means are below 0 and no count is higher. The listener loses two of B-flat 2 mf's
air failures and one grain failure, and gains one bluntness failure at that cell.

**Verdict (34.14, as written):** bar 1 asks for every rule cell, and it fails on 2 of 23 (F2 pp, B-flat
2 mf). Bars 2-4 pass, and bar 4 beats v93. So by the letter v96 does not pass 34.14, and it gets no
trials on the page unless the coordinator rules otherwise.

What could be done, for the coordinator to choose, since choosing it here would be choosing after the
result:
- Ship v96's factors without F2 pp's. That factor does nothing measurable, and the cell's swing is
  its own defect.
- Keep B-flat 2 mf's factor as it is: it moved its cell the expected way.

### 34.22 F2 pp on paper: can the lip law bring it nearer, with no number fitted for that note? No

The question (coordinator, 2026-12-27): F2 pp's lip sits about +100 c above its resonance. Does that
one defect explain both the bend and the dead swing? Can the lip law put it nearer without a fitted
number? Answered by reading and calculation only.

**What the law already asks for.** v93 tunes the lip to `coop_cents`: the cents above the note's own
resonance at which its harmonics sit best on the bore's peaks.
- For F2 (88H, 6th position, own resonance -173 c re the note) it gives **+180 c, i.e. +7 c re the
  note**. The law already aims F2 at its written pitch.
- Every principled weighting of the harmonics gives the same aim, 178-182 c:
  - 1/k, as coded;
  - equal weights;
  - the Iowa and TinySOL F2 pp spectra, radiated or with the radiation's 6 dB / octave removed.
- So no other choice of harmonic weights would move the aim.

**Where it stops.** The cached v93r1 tunings:

| F2 | lip scale | sounds before the slide (re note) | above its resonance | slide after |
|---|---|---|---|---|
| pp | 1.118 | -71 c | +102 c | +107 c |
| mf | 1.178 | -13 c | +160 c | +30 c |
| ff | 1.172 | -18 c | +155 c | +34 c |

At pp the secant does not get the lip as high as at mf and ff. At the blowing pressure of pp, the
model's oscillation does not hold that far above a second peak 173 c flat, and the slide takes what is
left. v95's lift forced it there: the lip went to +146 to +172 c, the bend came down to +27 to +47 c,
and the price was three loose locks, worse partials and twice the listener's failures (34.11).
Nothing in the law can move the pp regime further without a number for that cell.

**What sets the limit, and whether we have it.** Two things set it:
1. Where our peak 2 sits at 6th, and how high it is. The fit within the published 88H could not move
   it (34.16).
2. How far a lip holds above a flat peak at pp, low down, out on the slide. Boutin, Smith & Wolfe
   (2020) measured B-flat 2 in 1st position only. Boutin 2015 and Campbell 2021 show the outer
   positions as figures without numbers.

Both are **measurements we do not have**: a measured modern slide-out input impedance at 5th-7th,
and played frequency against that impedance at pp in the low register. The first is already in the
checklist (34.16).

**On the dead swing, the claim is only half right.** The placement is one cause:
- In v95, lifting the lip raised the same wander's swing x2.6 (7.3 -> 19.3 c).
- Near its peak, the regime carries little of the lip's motion into pitch.

There is also a second cause, independent of the placement: F2 pp's own wander gain is 0.5, against
2.5-3.0 at every other cell (round 16's fit, v60). v96's x1.35 gave x1.05, which puts only about 12 %
of the cell's swing variance on the lip. The rest comes from sources the lip gain does not scale.
33.2 had already found no relation there (r 0.06).

**Recorded, and stopped here:** F2 pp's bend and its swing wait for the two measurements. No version
works on them.

### 34.23 v97: the wander rule redone, on v93 (rule and bars written before any render)

v97 = v93 + `wander_scale`, the same mechanism as v96. Only the rule that sets the factors changes.

**Noise, measured on what we already have** (scratch `v97_base_swings.json`):
- One render's swing scatters by a log sd **sigma = 0.204**, pooled over 21 knot cells with 8-10
  renders each (cell range 0.09-0.31). The per-cell sigma is used where a cell has 8 renders or more,
  and the pooled value elsewhere.
- The median of n renders has log se = 1.2533 sigma / sqrt(n): 0.128 at n = 4, 0.090 at 8, 0.074 at 12.
- Paired with v93 on the same seed, a factor's effect is far tighter: log sd 0.053 per seed (v96 / v93).

**The rule:**
1. **Scope.** Every cell 41-70 except:
   - G2 pp (flicker, 34.9);
   - any cell whose per-render sigma exceeds 0.5. That is F-sharp 2 pp / mf / ff (0.57-1.07): a flicker
     between regimes, not wander.
2. **Base, read on more seeds than the 10 that gave B-flat 2 mf its misleading 13.7:** v93's median on
   n_base >= 12 renders.
   - Knots: the 10 saved renders, plus survey seeds k 3-4 (seeding 1).
   - Semitones (2 saved each), in two stages:
     - stage 1 adds k 3-6 for the 31 semitones that are outside the band, or within se(2) = 0.18 of
       an edge;
     - stage 2 adds k 7-12 for those still outside, or within se(6) of an edge.
   - Only a cell whose base median is outside the band enters the rule. A cell inside it stays at v93.
3. **Response test, fixed now.**
   - Slope b = the mean over calibration seeds of log(trial / v93) / log(m_trial), paired seed by seed.
   - A cell takes a factor only if **b >= 0.5**. Below that it is left at v93.
   - Calibration counts only if se_b = 0.053 / sqrt(n) / |log m| <= 0.15.
   - v96's renders count as calibration (they are not verdict seeds): F2 pp's b = 0.10, so it stays at
     v93.
   - Where they do not qualify, a trial x1.5 (or x1/1.5 for a cell over the band) is rendered on the
     2 saved v93 survey seeds (seeding 1, k 1-2).
4. **Aim inside the band, by the noise.** The target sits delta_c inside the nearer edge (never past
   the band's centre):
   - delta_c = 1.28 sqrt(se(n_base, sigma_c)^2 + se(n_j, sigma_c)^2), which makes a 90 % chance that a
     working factor lands inside on the judging seeds.
   - At sigma 0.204 and n_base 12: delta = 0.19 in log (x1.21 inside) with n_j = 4 judging seeds, and
     0.15 (x1.16) with n_j = 8.
   - Factor m = exp(log(target / base) / b).

**The bars, each with what its seeds can resolve:**
1. **Swing, every rule cell.** On n_j fresh survey seeds, v97's median must not be **established
   outside** the band: beyond the edge by more than 1.64 se(n_j, sigma_c).
   - Smallest gap resolved, at sigma 0.204: 0.21 log (x1.23) at n_j = 4; 0.15 (x1.16) at n_j = 8.
   - Chance that a working rule still fails one of about 25 cells by noise: about 8 % (4 seeds) or
     13 % (8 seeds).
   - The counts under / inside / over are printed beside it, not as a bar.
2. **Identity, as before:** every cell outside the rule bit-identical to v93 on the judging ladder
   seeds.
3. **The gates, as before:** on every v97 judging render, no failure that v93 does not have in the
   same cell and seed. So v93 is rendered on the same seeds; the paired factor is printed from those.
4. **The G2 guard, as before:** 0 flagged.
5. **Ladder (30.0) on fresh ladder seeds r17 onwards (offsets to register):** only "not established
   worse" is kept. Half-widths from v96's paired sds:

   | measure | 4 seeds | 8 seeds |
   |---|---|---|
   | TinySOL median | 0.024 | 0.013 |
   | Iowa median | 0.056 | 0.030 |
   | TinySOL count | 1.6 | 0.8 |
   | Iowa count | 1.5 | 0.8 |
   | listener | 0.7 | 0.4 |

   - At 4 seeds the two counts cannot resolve one failure, so they are left out.
   - The sign bars ("paired means <= 0", "count not higher") are left out at any size, because they
     cannot be decided for differences under these widths (34.18-34.19).

**Seeds.** Verdict seeds touched by neither v96 nor the calibration:
- survey seeding 2, k 21 onwards (seeding 2 had only k 1-8, on F-sharp 2);
- ladder r17 onwards.

The base uses survey seeding 1, k 3-12, and never judges.

**Render cost** (one worker; a survey render about 78 s, a ladder cell about 143 s from v96's logs):

| part | renders | hours |
|---|---|---|
| base, knots (about 12 x 2) | 24 | 0.5 |
| base, semitones, stage 1 (31 x 4) + stage 2 (about 22 x 6) | 256 | 5.6 |
| calibration trials (about 10 x 2) | 20 | 0.4 |
| swing judgement, v93 + v97, about 28 cells, n_j = 4 / 8 | 224 / 448 | 4.9 / 9.7 |
| ladder, v93 + v97 whole, 4 / 8 seeds | 168 / 336 | 6.7 / 13.3 |

- The full design is about 18 h at 4 seeds and 29 h at 8.
- The smallest set that keeps every bar decidable is about **13 h**: base, calibration, swing at
  n_j = 4, and identity on one fresh ladder seed (v93 + v97 whole, 1.7 h), with no ladder judgement.
  What it loses:
  - The 30.0 check that v97 is not worse elsewhere. At 4 seeds that check only resolves 0.024 /
    0.056 on the medians, and v96 moved them by 0.007-0.044.
  - Identity is checked on one seed instead of four.
  - The swing bar resolves x1.23 instead of x1.16.
- Two workers halve the wall-clock, but only while at least 6 GB of RAM stays free. On 2026-12-27 it
  was 3.6 GB, so the run waits for memory.

**If the owner adopts v92.** v92 already sets the held-note wander at B-flat 2 mf (v89's lip 1.03:
its swing 8.99, inside the band), F2 mf and B-flat 2 pp. So in a combined version, v92's own held
note stays at its part cells (F2 ff, F2 mf, B-flat 2 mf, B-flat 2 pp, G3 pp), and v97's factors apply
everywhere else. The combined check then renders only v97's rule cells that carry a v92 start splice
(expected F4 mf and F4 ff, maybe G3 ff, C4 pp, B-flat 4 ff) on the judging seeds. Every other cell is
v92's or v97's render, identical by construction.

### 34.24 v97: approved at 4 judging seeds; what happens if a cell fails; the seeds; F2 pp's gain of 0.5

**Approved (coordinator, 2026-12-27):** the full design at n_j = 4, the ladder judgement kept, in
three stages. Stage 1 is the base and calibration, one worker, resumable cell by cell, started only
with at least 7 GB of RAM free, and paused before a batch whenever less than 6 GB would stay free.
Stage 2 is the response test and the factors, committed and reported before any verdict render.
Stage 3 is the judgement.

**If a rule cell fails bar 1 on the verdict seeds** (settled now; the chance with a working rule is
about 8 %):
1. Every failing cell goes back to v93: factor 1, i.e. out of the rule. This makes v97b.
2. v97b must pass **every** bar of 34.23 again, on seeds not used before: ladder r21-r24 and survey
   seeding 2, k 25-28.
3. If v97b fails any bar there, v93 stays and v97 is closed. There is no third set.

Dropping a cell and judging again on the same seeds that failed it is what was refused for v96; this
rule never does that. The re-judgement costs the judgement's hours again (about 11.6 h), with fewer
cells in the swing part.

**Seeds registered** (`SEED_OFFSETS_R34B`, `lip_trombone.py`):
- **Offsets:** 123503, 130513, 137507, 144511, 151517, 158519, 165523, 172507, for v93 r17-r24, and for
  v92 r17-r24 in case the owner adopts v92.
- **Checked against collisions:** the seeds they make meet none of the earlier ladders' seeds, nor any
  survey seed (seeding 1 or 2, k up to 40), at any cell 41-70.
- **Use:**
  - r17-r20: the verdict ladder.
  - r21-r24: only for a v97b.
  - Survey verdict seeds: seeding 2, k 21-24, then k 25-28 for v97b.
  - Base: seeding 1, k 3-12.
  - Calibration: seeding 1, k 1-2.

**F2 pp's wander gain of 0.5: a fit, not a compensation.** By reading only:
- Round 16 (16.2) fitted it on one take: TinySOL's F2 pp, whose slow wander (0.3-2 Hz) measured
  0.4 c.
- The same section already recorded the misplaced lip separately: "70 cents short of its aim … the
  slide moves +106 cents (open)".
- A compensation for that lip would have gone the other way. A placement that carries less of the
  lip's motion into pitch needs a higher gain to reach a given wander, not a lower one.
- The gain is low because that one take is very still, and the model's wander from other sources
  already filled it. 16.1 shows the same at B-flat 2 ff: "the rest of the wander is not the lip's".
- Against round 34's pooled law (13.2 c swing at F2 pp, from 213 takes), that single-take fit sits far
  under the centre.
- So the 0.5 records round 16's one-take target, which 34.9 has replaced. v97 does not change it,
  because F2 pp fails the response test (b = 0.10).

### 34.25 v97's base, response test and factors (stage 2, committed before any verdict render)

**Base** (`tb_wander97.py base`, scratch `v97_base.txt`): v93 on 12 renders a cell.
- Knots: 10 saved + survey seeding 1 k 3-4.
- Semitones: 2 saved + k 3-6, then k 7-12 for 24 of them.
- One base render did not sound: G2 mf k 8, at 48 Hz. The base drops renders that do not sound, and
  k 13 replaced it. **This is a new v93 failure** to add to its open defects.
- The base also read new v93 loose locks, all low register: G2 mf k 10 / 11 (1.52 / 1.46 c), A-flat 2
  pp k 7 / 10 / 12 (2.10 / 1.37 / 1.31 c) and A-flat 2 mf k 9 / 10 (2.35 / 1.47 c).

**29 cells are outside the band**, in scope, on 12 renders. Many are only just outside (by 0.02-0.06
in log, within one se of a 12-render median); the committed rule takes them as written.
- Low mf, over the band: G2, A-flat 2, A2, B-flat 2.
- Under the band:
  - pp: F2, A-flat 2 (over), G3, D4, E-flat 4, E4 to B-flat 4;
  - mf: B3 and C4 (over), E4 to B-flat 4;
  - ff: B2, E4, F4, F-sharp 4.

**Response test** (b >= 0.5):
- v96's paired renders calibrate 14 cells. v97cal's trials (x1.5 or x1/1.5, survey k 1-2, paired with
  v93) calibrate the other 13; every trial render sounded.
- **Two cells fail and stay at v93:** F2 pp (b 0.10) and A-flat 2 pp (b -0.19).
- The other 27 respond with b 0.52-1.24.
- **G2 mf (b 0.52) is the weakest.** Its sigma is 0.42, near the 0.5 flicker limit, and its two v96
  pairs disagree (x0.86 and x0.49), so its real se is larger than the pooled one the rule uses. The rule
  is kept as written. This cell is the most likely to fail bar 1.

**v97's 27 factors**, aiming inside the band by delta 0.09-0.39 in log:

| dynamic | factors |
|---|---|
| pp | G3 1.198; D4 1.233; E-flat 4 1.384; E4 2.096; F4 2.124; F-sharp 4 2.472; G4 2.181; A-flat 4 1.922; A4 1.725; B-flat 4 1.707 |
| mf | G2 0.236; A-flat 2 0.441; A2 0.690; B-flat 2 0.602; B3 0.787; C4 0.822; E4 1.350; F4 1.853; F-sharp 4 1.523; G4 1.281; A-flat 4 1.220; A4 1.529; B-flat 4 1.944 |
| ff | B2 1.254; E4 1.268; F4 1.429; F-sharp 4 1.275 |

`TB_VERSIONS["v97"]`, with v97r17-r24 on `SEED_OFFSETS_R34B`.

**Verdict renders, next (34.23-34.24):**
- survey seeding 2, k 21-24: v93 and v97 at the 27 cells;
- ladder r17-r20: v93 and v97 whole;
- then identity, gates, locks, bar 1 (`tb_wander97.py judge`), the listener, the ladder at 4 seeds
  ("not established worse" on the two medians and the listener), and the G2 guard.

### 34.26 v97 judged: one rule cell fails, so v97 is not adopted and v93 stays

Judged on the seeds of 34.24 (survey seeding 2 k 21-24, ladder r17-r20); scratch `v97_bars.txt`,
`v97_table.txt`, `v97_verdict.txt`. The bars are those of 34.23, unchanged.

| bar | result |
|---|---|
| 1. swing, 27 rule cells | **fails on 1**: F4 mf, median 2.18 c against 2.74-6.49, outside by 0.23 in log (limit 0.19) |
| 2. identity | passes: 52 ladder cells identical to v93; the 32 that differ are 8 rule cells x 4 seeds |
| 3. gates | passes: 4 failures in each version, the same ones (F2 pp's bend, 105-108 c); none new |
| 4. G2 guard | passes: 192 renders, 0 flagged |
| 5. ladder, 4 seeds | passes ("not established worse"): median v97 - v93 is +0.008 on TinySOL, -0.030 on Iowa, neither separable from 0 |

- Of the 27 cells, 21 have their median inside the band, 3 are under it (F4 mf, A4 mf, F-sharp 4 ff) and 3
  over (G2, A2 and B-flat 2 mf). Bar 1 fails only those established outside.
- A4 mf passes at its limit (0.16 against 0.16).
- F4 mf did respond: x1.82 for a factor of x1.853. Its v93 median on these four seeds was lower than
  the base's. 34.23 gave a working rule about 8 % of failing one cell by noise; that chance was stated
  before, and it does not change the verdict.
- G2 mf, named in 34.25 as the likeliest to fail, passed under a wide limit (0.25 against 0.43): this
  says little about it.
- **What was gained is the swing alone.** The ladder does not tell v97 from v93 on any measure, so v97
  would not have moved the score (8).

**What 34.24 leaves open:** a v97b, with F4 mf back at v93, judged whole on seeds not yet used (ladder
r21-r24, survey seeding 2 k 25-28; about 11.6 h with one worker). It has not been run. Until one
passes every bar, v93 is the official version. If v97b fails any bar, v97 is closed.

## How to run

From `tools/soundlab/subjects/winds-w2/` with the lab's interpreter, one process at a time:

```
python -I tb_probe.py cell 41 mf v7 "x=0 | noise=0 | flutter_cents=0 | p_ref=0"   # one cell, one switch per variant
python -I tb_probe.py wave 46 mf v9 "geo=88h | geo=88h cup_v=9e-6"   # cup pressure, forward wave, linear and steepened parts
python -I tb_probe.py lipscan 46 mf v7 0.8,0.9,1.0,1.1 geo=88h        # where the lip locks
python -I deep_w2.py models trombone --models trombone:v8,trombone:v9,trombone:v10,trombone:v11,trombone:v12,trombone:v13,trombone:v14,trombone:v15
python -I deep_w2.py steps trombone --models trombone:v7,...,trombone:v15 --held tinysol-trombone   # the sizing table
python -I deep_w2.py steps trombone --models trombone:v7,...,trombone:v15 --held iowa-trombone      # the judgement
python -I listener_w2.py judge trombone-v15 --only trombone
python -I tb_clips.py F:/projects/winds-analysis/w2-brass-clips trombone:v15 trombone:v7
python -I tb_probe6.py attack v22 55mf,60ff "" "|" tongue_gap=2      # round 6: pitch at 5-80 ms, 10 ms level course
python -I tb_probe6.py flow v22 65pp,50mf "" "|" contact=0.05        # the lip's open share, the flow's harmonics
python -I tb_probe6.py coh v22 46mf "" "|" flutter_on=both           # coherence, each partial's own motion
python -I tb_clips.py F:/projects/winds-analysis/w2-brass-clips-r6 trombone:v22 trombone:v15 --r6
python -I tb_probe7.py colour trombone-v22 trombone-v27          # round 7: model - take by frequency band
python -I tb_probe7.py axis trombone-v22 0,30,45                  # the bell's gain on a render, offline
python -I tb_probe7.py cells trombone-v22 trombone-v27           # per cell: build, centroid, odd/even
python -I tb_clips.py F:/projects/winds-analysis/w2-brass-clips-r7 trombone:v27 trombone:v22 --r7
python -I tb_clips.py F:/projects/winds-analysis/w2-brass-clips-r8 trombone:v31 trombone:v27 --r8   # round 8: a rejected candidate against v27
python -I tb_probe9.py lip v27 46:0.58,65:0.58 contact=5 zeta=1.0 zeta_exp=1.5 aim=19   # round 9: the lip against Boutin et al.
python -I tb_probe9.py robust v32 41mf,46mf,50pp,55ff,58mf,60mf,65pp,70mf          # does each cell speak through the player
python -I tb_probe9.py law v34 46,65                                                # level against mouth pressure (F&T)
python -I tb_clips.py F:/projects/winds-analysis/w2-brass-clips-r9 trombone:v36 trombone:v27 --r9
python -I tb_probe9.py gate v40 41ff,46ff,70ff "" "|" gamma=0.45,0.75,2.5 "|" noise=0.006,0.006,0.002   # round 10: the listener's gates on fresh renders
W2_OUT=C:/some/scratch python -I deep_w2.py steps trombone ...    # every render, cache and table under W2_OUT (copy cache/, battery/, listener-calibration.json there first)
python -I tb_clips.py C:/projects/daw-winds/w2-brass-clips-r10 trombone:v44 trombone:v27 --r10
python -I tb_probe9.py look v49 46mf,55ff "" "|" steep_cap=1.3          # round 11: gates + centroid, odd/even, law, pitch at 20 ms, attack peak
python -I tb_bitid.py trombone:v27 41                                       # round 11: one note's three renders against the stored ones, byte for byte
python -I tb_clips.py C:/projects/daw-winds/w2-brass-clips-r11 trombone:v49 trombone:v27 --r11
python -I tb_clips.py C:/projects/daw-winds/w2-brass-clips-r11 trombone:v51 trombone:v27 --r11b
python -I tb_probe12.py v27 46 53 58 60 65 70                               # round 12: T = P_out / P_mouthpiece per harmonic, bands against Beauchamp 2010
python -I tb_probe12.py fit v27 46 53 58 65 knee=900,1100,1400 gain=0.1,0.5,1,2 exp=0,0.5   # the offline grid (low-pass knee, steepening per dynamic)
python -I tb_probe13.py v27 46mf 46ff 58mf 65mf                     # round 13: mouthpiece h2..h8 against the take's, inferred through Beauchamp 2012's T
python -I tb_probe13.py v27 41mf 46mf mode_align=0.5 --t             # with overrides; --t adds the model's T, Beauchamp's and both outputs
python -I tb_probe14.py efp                                           # round 14: the 88H's peaks against Braden 2006's BIAS measurement (EFP)
python -I tb_probe14.py suspects                                      # peak 2 re peak 4 as the mouthpiece split, cup and bell move
python -I tb_probe14.py positions                                     # the seven positions' slide lengths and peaks
python -I tb_probe13.py v27 46mf 'slide="position"' 'lip_aim="coop"' --t   # a note on its position, the lip at its regime
python -I tb_probe15.py grain v55 41ff,46ff "" "|" lip_gain=1.5 "|" overshoot=1.2,1.2,2.5   # round 15: grain, slow wander, attack peak, gates
python -I tb_probe15.py steep v55 41,46,50,55,60,65,70 0.4,0.7,1.0,1.5,2.5      # the ff steepening per note and its power law (add mf for mf)
python -I tb_probe15.py grain v55 41mf aim_course=-80,30                      # the lip's aim over the start (c0 cents, ms)
python -I tb_fit16.py look v62 46ff,41mf "" "|" x0_rel=1.0                # round 16: a cell's TinySOL take, then each variant (cen, grain, wander, pk, g20, oe, gates)
python -I tb_fit16.py fit v60 46ff steep_gain cen 0.6,0.73,0.85            # one note_table knot swept against the take's own feature
python -I tb_fit16.py fit v63 60ff steep_gain cen 0.4,0.7,1.0 --nb        # round 17: against the TinySOL neighbours' median (Iowa held out)
python -I tb_fit16.py fit v62 60mf x0 oe 2,5,10 --nb -- x0_rel=0           # the rest opening on odd/even; `shut` is the lip's closed share
python -I tb_clips.py C:/projects/daw-winds/w2-brass-clips-r16 trombone:v62 trombone:v27 --r16
python -I tb_fit16.py room                                                  # round 18: Iowa / TinySOL centroid at notes outside the fit -> W2_OUT/room18.json
python -I tb_fit16.py fit v66 60ff steep_gain cen 1.1,1.4 --nb --room=0.5   # the centroid target corrected by half that difference
python -I tb_fit16.py fit v66 41mf x0 cen 2,5,10 --nb -- knot.x0_rel=0     # another knot of the cell held while one is swept
python -I tb_fit16.py look v67 65pp "" "|" fluct_lp=0 fluct_gamma=0.015 --nb # amid / churn / coh / fast: level flutter 3-8 Hz, churn, coherence, level flutter 10-30 Hz (dB)
python -I tb_clips.py C:/projects/daw-winds/w2-brass-clips-r18 trombone:v70 trombone:v27 --r18
python -I tb_fit16.py cells v73 law,lawr,cen,oe                              # round 19: every rendered cell (deep_w2's cache) against the TinySOL neighbours
python -I tb_fit16.py look v70 60mf "" "|" steep_follow=2 "|" steep_follow=6 --nb   # the steepening following the breath's wander, (1 + w)^k
python -I tb_fit16.py fit v72 65pp lin_lp_hz cen 900,1500 --nb               # the linear part's fall above the cutoff as a knot
python -I tb_clips.py C:/projects/daw-winds/w2-brass-clips-r19 trombone:v73 trombone:v70 --r19
python -I tb_fit16.py look v73 41mf start_damp=6,50 --nb                      # round 20: the lips held at the release (factor, ms)
python -I tb_fit16.py fit v74 41mf overshoot pk 4.0,4.3 --nb -- start_damp=6,50   # with a plain override after "--"
python -I tb_fit16.py look v73 60mf "" "|" steep_follow_lp=3 --nb             # the following low-passed (Hz)
python -I tb_clips.py C:/projects/daw-winds/w2-brass-clips-r20 trombone:v74 trombone:v70 --r20
python -I tb_fit16.py look v74 41mf start_damp=6,50 overshoot_delay=40 --nb   # round 21: the push after the held lip
python -I tb_fit16.py look v74 41mf press_course=0.56,80 --nb                # the press lightened after the start
python -I tb_probe12.py v74 70 'lin_lp=[1100, 2]'                           # B-flat 4's T against Beauchamp's bands
python -I tb_search22.py v74 41mf push=2.5,3.5,4.5 end=0.56,0.75 ms=80,160 damp=6,50 delay=40   # round 22: F2's start as one search, the regime tracked
python -I tb_search22.py regime v74 41mf start_damp=6,50 overshoot_delay=40   # one point's regime
python -I tb_fit16.py fit v74 55mf x0 crest 0.5,1.0 --nb --roomshape          # the crest factor and churn targets x the sets' ratio outside the fit
python -I tb_probe12.py v75 70 "note_table=$(cat nt.json)"                     # a stage's scale through the table (JSON)
python -I tb_search22.py v74 41mf damp_f=2,4 damp_ms=20,35 push=2.5,4 end=0.9,0.56 ms=80 delay=40   # round 23: the lip's damping searched too
python -I tb_fit16.py fit v74 55ff steep_gain crest 1.3,1.6 --nb --roomshape -- lin_lp_hz=1300   # the shock against the corrected crest
python -I tb_lip24.py table                                                   # round 24: Copley & Strong's measured open areas, read
python -I tb_lip24.py model v74 70pp "" "|" x0=1.5                           # the model's opening, read the same way
python -I tb_search22.py v74 41mf damp_f=2 damp_ms=35 push=4 end=0.9 ms=80 delay=40   # one switch off (end 0.9 = no press course)
python -I tb_search22.py v74 41mf damp_f=2,3 damp_ms=35 push=3.5,4 end=0.7,0.8 ms=160,300 coh_min=0.94   # the coherence held
python -I tb_lipfit25.py grid v74 x0=... k=... hold=D4                  # round 25: the lip fitted on Copley & Strong's columns, D4 held out
TB_SWAP_OUT=C:/some/scratch python -I tb_swap26.py rank v74             # round 26: swap one part at a time between take and model (a json per cell, resumable)
python -I tb_swap26.py table                                            # the ranking from the cells' jsons
python -I tb_swap26.py attack v74 46pp,55mf,60ff,65ff                   # loudness and centroid re held, 10 ms steps: take / other trombone / model
python -I tb_swap26.py var v74 60ff,65ff "settle=(0.3,60) | settle=(0.5,80)"   # each variant's distance to the take
python -I tb_lip24.py columns v74 contact=0.1 contact_exp=1.5 contact_damp=2   # round 27: a version (and overrides) at every column, cycle fold and cost
python -I tb_lip24.py model v74 58ff contact=0.1 contact_damp=2 "|" contact=0.3 contact_damp=2   # one column's note, variants
python -I tb_precursor27.py trombone,trumpet,horn,tuba                     # the level before the onset per source (Iowa read 150 ms before its cut)
python -I tb_lip24.py columns v74 contact=0.03 contact_damp=0.6 hold=D4     # round 28: the columns at one s (0.1 s / 2 s), D4 left unread
python -I tb_closure28.py fit 0=cols-v74.txt 0.3=cols-s03.txt 1=cols-s1.txt 3=cols-s3.txt   # the closure law fitted on the columns' cost (D4 held out)
python -I tb_lip24.py columns v81                                          # the frozen law at every column (D4 read once)
python -I tb_fit16.py fit v81 46ff steep_gain cen 0.77,1.15,1.7 --nb --to=v74   # a knot refitted on v74's own reading of the cell
TB_ATTACK_OUT=C:/some/scratch python -I tb_attack29.py shape                 # round 29: the level before the onset per take, both sources (a json per set)
python -I tb_attack29.py rank v74 46                                         # pp's start: each suspect spliced into v74's render (a json per cell)
python -I tb_attack29.py floor v74 41-pp                                     # round 26's yardstick read raw / floor / gated (a json per cell); floortable
python -I tb_attack29.py fit v74 46 tongue_gap 0,0.5,1.0                     # a start-only knot on the take's start centroid (a json per cell)
python -I tb_attack29.py same v85 v74                                        # two versions' stored renders: identical, or where they differ
python -I tb_attack29.py gatesens v74                                        # the gated yardstick at 5 / 15 / 25 ms before the onset
python -I tb_attack30.py rank v74                                            # round 30: the loud start's suspects spliced into v74 (a json per cell)
python -I tb_attack30.py fit v74 60-ff steep_amount 0.0,0.25,0.5,0.75        # a start-only amount; the best on att that keeps partials 2-5's gate
python -I tb_seed30.py compare v74 v74s                                      # two versions per feature and cell against the TinySOL takes
python -I tb_seed30.py why 41 ff v74 3.4                                     # one cell's regime readings
python -I tb_seed30.py prep 1                                                # copy v74r1's cells where v78r1 / v86r1 are the same
python -I deep_w2.py models trombone --models trombone:v74r1,trombone:v86r1  # a version on judging seed 1 (r1-r4: seed_offset 7919 / 15401 / 23003 / 30011)
python -I tb_seed30.py table v78,v86 0,1,2,3,4                               # the paired judgement over seeds (TinySOL and Iowa), attack/seeds30.json
python -I tb_f2_31.py curve 41 loud v74,v74r1                               # round 31: the listener's rise read on the takes and renders, loudness and partials over time
python -I tb_f2_31b.py inside 41 ff v74,v74r1                               # inside the model: mouth pressure, the bore's and the flow's partials over the start
python -I tb_f2_31b.py switch 41 ff v74,v74r1 'base:' 'sg:steep_gain=0.75'  # whole-note switches per seed through the listener's readings
python -I tb_attack31.py spread                                             # the real takes' own spread of the start per loud cell
python -I tb_attack31.py ramp v74 60-ff 0.25 60,100,140                     # the steepening ramped in over the start (a0, T)
python -I tb_attack31.py attseeds v74 v88 41-ff,41-pp 1,2,3,4               # 31.0's (d) and (e) from the stored renders, paired by seed
python -I tb_page32.py                                                      # round 32's page for the owner and its key (C:\projects\winds-archive)
python -I tb_law32.py sigma v74                                             # each cell's steepening against shock onset (sigma_s, sigma_a, shock share)
python -I tb_f2_31.py curve 50 loud v74,v74r1                               # the loudness course over the start, re steady, beside the cell's takes
python -I tb_law32.py onset peak32.txt                                      # that course read as peak 100-300 ms and overshoot over the late level
python -I tb_law32.py wander v74 1,2,3,4,5,6,7,8                            # per cell from the stored seed renders: slow pitch and level wander, grain, air, beside the takes
python -I tb_law32.py ratios v74 1,2,3,4,5,6,7,8                            # the same as ratios to the takes, the partials' smear at 6 kHz, sigma_s
python -I tb_wander33.py target                                             # the takes' slow pitch wander per player and cell (TinySOL, Iowa, VSCO-2 CE in TB_VSCO)
python -I tb_wander33.py model v74 1,2,3,4                                  # the same reading on stored renders
python -I tb_wander33.py transfer2 v74 0,1,2,3,4,5,6,7,8                    # the lip's transfer per cell from stored renders, the drive made again
python -I tb_wander33.py mechanism v74                                      # which one quantity explains the transfer
python -I tb_wander33.py law v74                                            # the target line, the knots for v89 / v90
python -I tb_wander33.py fails v74,v89 1,2,3,4                              # the listener's failures per version and seed
python -I tb_sound34.py survey v74 41-ff,41-mf 1-40                         # round 34: does the note sound by 400 ms (reader 2), 40 seeds
python -I tb_sound34.py diag 44 pp v74 1                                     # one note on survey seed 1: the tuning's tries, the pitch over time
python -I tb_reader34.py model v74 41 ff 1,2,3                               # partials and both readers on short renders
python -I tb_reader34.py real 41 ff 40,42                                    # both readers over the real takes
python -I tb_reader34.py ladder                                              # the ladder's left-out renders read again
python -I tb_sum34.py yard v74,v92 1,2,3,4                                   # round 26's yardstick on stored renders, paired by seed (34.2)
python -I tb_reread34.py same v93 1,2,3,4 [v74]                              # ladder renders bit-compared where no slide event (34.4)
python -I tb_lock34.py takes                                                 # the lock gate's bar from the straight takes (34.5)
python -I tb_lock34.py renders v74,v93                                       # the lock offset of every saved render; `cover` the cells never saved
python -I tb_scale34.py v74,v93 out.txt                                      # the tune bend of every cached cell and survey record (34.6)
python -I tb_bore34.py peaks                                                 # resonances 1-8 by position beside the published (34.7); also parts, check, methods, legs, bends
python -I tb_bore34.py heights                                               # peaks 1-6 by position: frequency, height, Q (34.15); `suspects` the slide's losses and the join; `joinfit` the join within the published 88H (34.16)
python -I tb_lift34.py report v93,v95 1,2,3,4,13,14,15,16                    # the lip lift against v93, F2 and F-sharp 2 (34.8); `takes` the real partials
python -I tb_lockdiag34.py v93 43-pp-2,44-mf-1,43-mf-2                        # a loose lock against a locked seed: pitch, lip wander, turning by window (34.5)
python -I tb_swing34.py v93                                                  # the swing table, knots and semitones, against the steady takes (34.9)
python -I tb_swing34.py law v93                                              # the law from every steady take pooled, its band, each source left out, v93 against it (34.9)
python -I tb_page34.py v92,v93,13,41ff+41mf+46mf+50pp+55ff+60pp+65ff+70ff  # the blind page (34.20) in C:\projects\winds-archive; the key in scratch only
TB_AIR02=1 python -I tb_f2_31b.py switch 55 pp v74r1 'base2:' 'noise_off:noise=0.0'   # switches that also read the air at 0.2-1 kHz
python -I tb_seed30.py prep 5 v88                                           # the extra seeds are r5-r8 (38069 / 45007 / 52021 / 60013)
```

| file | what |
|---|---|
| `lip_trombone.py` | the model: `SEGS_88H` / `GEO_88H` (Braden's bore), `fit_nnls`, `steepen_split`, the lip's `sweep` (rejected) and `x0_rel`, `ff_tilt`, the overshoot per dynamic (`overshoot_s`), `flutter_order` / `_flutter_match`, versions v8-v15 |
| `tb_probe.py` | round 5's probes: `cell`, `wave`, `lipscan`, `grid`, `refs` |
| `tb_clips.py` | the clip folders 30-34 (round 5) and 45-50 (`--r6`) for the page (real, new, previous, -23 LUFS, a Spanish note) |
| `tb_probe6.py` | round 6's probes: `attack`, `flow`, `coh` |
| `lip_trombone.py` (round 6) | `press_follow` / `press_lag`, `tongue_gap`, `contact`, `area_q`, `inward_mid`, `flutter_on`, versions v16-v23 |
| `lip_trombone.py` (round 9) | `contact` with `lip_aim` / `LIP_TRIES_WIDE`, `zeta_exp`, `ft_ref`, `ceil` / `ceil_abs`, the swept flow recorded (`u_sw`), versions v32-v36 |
| `tb_probe9.py` | round 9's probes: `lip` (Boutin et al.'s readings), `robust`, `law` |
| `lip_trombone.py` (round 10) | the tissue contact (`contact_exp`), the swing (`swing`), the wander on lip and bore (`both`), `ft_exp`, `steep_sigma` (not adopted), the turbulence per dynamic, versions v37-v45 |
| `tb_probe9.py` (round 10) | `gate`: the listener's gates, grain ratio and AIR margin on fresh renders |
| `lip_trombone.py` (round 11) | `steep_pa`, `steep_shock` (probed, not adopted), `steep_cap`, versions v46-v51 |
| `tb_bitid.py` | round 11: a version's renders written again and compared byte for byte with the stored ones |
| `lip_trombone.py` (round 12) | `_base` (a version on another's parameters), `steep_gain` per dynamic, `steep_gain_exp`, `lin_lp` (the linear part's fall above cutoff), version v52 |
| `tb_probe12.py` | round 12: the played transfer function against Beauchamp 2010 (bands, linear part alone, mouthpiece kPa) and `fit` |
| `lip_trombone.py` (round 13) | `coop_cents` (the lip's aim where the note's harmonics sit on the bore's peaks, `lip_aim="coop"`), `aligned_voice` / `mode_align` (the resonances above the note moved onto its series), versions v53-v54 |
| `tb_probe13.py` | round 13: the model's mouthpiece harmonics against the TinySOL take's, inferred through Beauchamp 2012's Table 1 T; `--t`, `--model-t` |
| `lip_trombone.py` (round 14) | `position_len` and `voice(..., slide="position")` (the slide at its position), `slide_rebuild` (the slide's move rebuilds the bore), `lip_aim_cap`, the aim re the resonance at a position, versions v55-v58 |
| `tb_probe14.py` | round 14: the model's EFP against Braden's measured 88H, the three suspects, the positions |
| `lip_trombone.py` (round 15) | `aim_course`, `low_notes` (parameters for the notes under a split: F2's lip wander and overshoot), `slide_guard`, `steep_gain_exp` per dynamic, version v59 |
| `tb_probe15.py` | round 15: `grain` (grain, slow pitch wander, attack peak, gates on fresh renders) and `steep` (the steepening gain per note against TinySOL, fitted) |
| `lip_trombone.py` (round 16) | `note_table` with `table_value` / `note_params` (the player per note, PCHIP between the fitted notes), versions v60-v62 |
| `tb_fit16.py` | round 16: `look` and `fit` (a note_table knot fitted on the TinySOL take's centroid, grain, slow wander, attack peak, pitch at 20 ms or odd/even) |
| `tb_clips.py` (round 16) | clips 80-82 (`--r16`) |
| `lip_trombone.py` (round 17) | versions v63-v65 (the rest opening `x0` / `x0_rel`, `zeta` and `t_tongue` as table knots) |
| `tb_fit16.py` (round 17) | `--nb` (the TinySOL neighbours' median as the target), `shut` (the lip's closed share), odd/even |
| `lip_trombone.py` (round 18) | versions v66-v70 (the steady open lips; the ff steepening on half the room; `fluct_lp` / `fluct_gamma` per cell as table knots) |
| `tb_fit16.py` (round 18) | `room` / `--room`, `knot.` holds, the readings `amid`, `churn`, `coh`, `fast` |
| `tb_clips.py` (round 18) | clips 70-73 (`--r18`) |
| `lip_trombone.py` (round 19) | `steep_follow` (the steepening's scale follows the breath's wander), `lin_lp_hz` (the linear fall as a knot), versions v71-v73 |
| `tb_fit16.py` (round 19) | `cells`, the readings `law` / `lawr` |
| `tb_clips.py` (round 19) | clips 60-63 (`--r19`) |
| `lip_trombone.py` (round 20) | `start_damp` (`_start_damp`, `lip2_loop`'s `sdamp`; off unless set), `steep_follow_lp`, version v74 |
| `tb_clips.py` (round 20) | clips 64-65 (`--r20`) |
| `lip_trombone.py` (round 21) | `overshoot_delay`, `press_course` (off unless set), version v75 |
| `tb_fit16.py` (round 21) | `room` prints both sets' crest factor and churn outside the fit; the reading `crest` |
| `tb_search22.py` | round 22: F2's start searched on a grid (held lip, push, press course), the regime tracked at 5 ms hops as a constraint |
| `tb_fit16.py` (round 22) | `measure_y`, `--roomshape`, `room` writes the crest and churn ratios to `room18.json` |
| `lip_trombone.py` (round 22) | version v76 (B-flat 4 pp's steepening sized on Beauchamp's pp bands) |
| `lip_trombone.py` (round 23) | `cell_params` (switches for one cell, off unless set), version v77 |
| `tb_search22.py` (round 23) | `damp_f` / `damp_ms`: the lip's start damping in the grid |
| `tb_fit16.py` (round 23) | `room` prints the sets' slow pitch wander |
| `copley_strong_1996_area.csv` | round 24: Copley & Strong 1996, Tables AI-AII: lip open area at 20 phases, f and mp, six notes (transcribed) |
| `tb_lip24.py` | round 24: closed share, peak phase, harmonics and odd/even of one period of open area, measured and modelled |
| `tb_search22.py` (round 24) | `coh_min`; coherence and churn in each line |
| `tb_probe9.py` (round 11) | `look`: the gates with centroid, odd/even, colour law, pitch at 20 ms and attack peak, the TinySOL take above |
| `lip_trombone.py` (round 8) | versions v30-v31; `tb_probe6.py flow` prints the cup pressure's h2-4 and its amplitude over the mouth pressure |
| `lip_trombone.py` (round 7) | `bell_gain` / `bell_fir` (`bell_dir`, `bell_axis`), `gap_release`, `overshoot_s` per dynamic, `stick`, `contact_damp`, versions v24-v29 |
| `tb_probe7.py` | round 7's probes: `colour`, `axis`, `cells` |
| `tb_lipfit25.py` | round 25: the lip's rest opening and pressure gain fitted on Copley & Strong's closed share and h2/h3, one column held out |
| `tb_swap26.py` | round 26: analysis by synthesis (the saxophone's `swap25`): `rank` (a component swapped each way, share of the distance), `table`, `attack`, `var` |
| `lip_trombone.py` (round 26) | `settle` / `settle_share` / `settle_ms` (the breath's last part arrives slowly; off unless set), version v78 (rejected) |
| `docs/winds/w2-brass-swap26/` | round 26: the ranking's per-cell jsons and tables, the ladder for v78 |
| `tb_lip24.py` (round 27) | `fold_cycles` (the opening folded cycle by cycle; the old fold smeared the high notes), `columns` (a version at every column with the cost) |
| `lip_trombone.py` (round 27) | versions v79 (the closure per register) and v80 (ff D3-C4 only), both rejected |
| `tb_precursor27.py` | round 27: the level 30-5 ms before the onset per source, Iowa's cut moved back (inconclusive: does not yet separate a plateau from the attack's toe) |
| `tb_lip24.py` (round 28) | `columns ... hold=D4` (a column left unread) |
| `tb_closure28.py` | round 28: `fit` (the closure law's D, a, b on the columns' cost read at several s, the cost interpolated in log s, a column held out) |
| `tb_fit16.py` (round 28) | `--to=VER` (the target is that version's own reading of the cell) |
| `lip_trombone.py` (round 28) | `closure_law` (`contact` and `contact_damp` from one scale s of the note and gamma, capped), versions v81-v84 |
| `tb_attack29.py` | round 29: `shape` (the precursor), `rank` (start suspects spliced), `floor` / `floortable` / `gatesens` (the yardstick with the floor equalised or gated), `fit` (a start-only knot), `same` (renders compared) |
| `lip_trombone.py` (round 29) | `start_splice` (a start replaced, the held note bit for bit from 150 ms), `steep_off`, version v85 |
| `tb_attack30.py` | round 30: `rank` (the loud start's suspects spliced, with loudness, centroid, peak and partials 2-5), `fit` (a start-only amount under the partials 2-5 gate) |
| `tb_seed30.py` | round 30: `compare`, `why`, `prep` / `check` (cells shared with v74 copied, checked identical), `table` (the paired judgement over seeds) |
| `lip_trombone.py` (round 30) | `seed_offset`, `steep_amount` (off unless set), start-splice knots kept inside their range, versions v86, v74s and the r1-r4 seed versions |
| `tb_f2_31.py` | round 31: `curve` (the listener's rise, the loudness, h1 and partials 2-5 over the start, the steady window's slope and wander) |
| `tb_f2_31b.py` | round 31: `inside` (the model's mouth pressure, bore pressure and flow over the start), `switch` (whole-note variants per seed through `battery.readings`) |
| `tb_attack31.py` | round 31: `spread` (the takes' start per cell), `ramp` (`steep_ramp` spliced), `attseeds` (31.0's (d) and (e)) |
| `tb_page32.py` | round 32: the owner's page (F2 ff/pp v74 against v88; G3, C4, B-flat 4 ff v74 against v87), balanced A / B, key beside it |
| `tb_law32.py` | round 32: `sigma` (the forward wave against shock onset per cell), `onset` (the start's peak and overshoot from `tb_f2_31.py curve`), `wander` and `ratios` (each cell's slow wander, grain and air against its takes, from the stored seed renders) |
| `tb_wander33.py` | round 33: `target`, `model`, `transfer` / `transfer2`, `mechanism`, `law`, `fails` (the slow pitch wander as one law) |
| `tb_sound34.py` | round 34: `survey` (does the note sound by 400 ms, many seeds; reader 2) and `diag` (one note's tuning and pitch over time) |
| `tb_reader34.py` | round 34: the reader checked: `model`, `real`, `ladder`; reader 2 (`fixed`) |
| `tb_sum34.py` | round 34: v92's yardstick (`yard`) and the splice check (`splice`) |
| `tb_reread34.py` | round 34: rounds 30-33 read again with reader 2 (`tables`, `listener`) and `same` (renders bit-compared) |
| `tb_lock34.py` | round 34: the lock gate (W2's `lock_r34.py` loaded by path): `takes`, `renders`, `cover` |
| `tb_scale34.py` | round 34: the tune bend per cell (bar 50 c) and the sounding partial against the chart |
| `tb_bore34.py` | round 34: the bore on paper: `peaks`, `parts`, `check` (Huschauer), `methods`, `legs`, `bends` |
| `tb_lift34.py` | round 34: v95's lip lift read against v93 (`report`) and the real F2 / F-sharp 2 partials (`takes`) |
| `tb_lockdiag34.py` | round 34: the loose locks read window by window against a locked seed (34.5) |
| `tb_swing34.py` | round 34: the pitch wander's swing, range, correlation time and fast share per cell, renders against takes; `law` the pooled target and its band (34.9) |
| `tb_page34.py` | round 34: the owner's blind page, blocks of candidate against official on one seed, real take at the same pitch, A / B / no difference; never imports `tb_page32` (it builds at import) |
| `lip_trombone.py` (round 31) | `steep_ramp` (off unless set), versions v88h and v88 (F2), r5-r8 on the extra seeds |
| `tb_attack29.py` (round 31) | `same` reads from the splice's end and reports a held-note change by its length |
