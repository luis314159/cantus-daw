# Winds W2, round 5 (2026-12-20): what the trombone lacked, and what changed

The owner read the round-4 mark (trombone v7, 7 out of 10) and asked what it lacks and to improve
it. This round takes v7's open items one by one, finds each cause with a probe that switches one
thing, changes one thing a version, and fixes the held-out discipline. Python only, in the sound
lab (`tools/soundlab/subjects/winds-w2/`, branch `winds/w2-brass`); no product code, no audio in
git. The oboe and bassoon (`modal_reeds.py`) and the listening page (`escucha-w2`) belong to
another builder this round and are not touched. **The owner has not heard any of it yet.**

SECTION_SUMMARY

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
the weaker inward mode puts the pitch back 23-33 cents sharp of the bore. v12 takes Q 2.

SECTION_LADDER

SECTION_LISTENER

SECTION_CLIPS

SECTION_WEAK

## How to run

From `tools/soundlab/subjects/winds-w2/` with the lab's interpreter, one process at a time:

```
python -I tb_probe.py cell 41 mf v7 "x=0 | noise=0 | flutter_cents=0 | p_ref=0"   # one cell, one switch per variant
python -I tb_probe.py wave 46 mf v9 "geo=88h | geo=88h cup_v=9e-6"   # cup pressure, forward wave, linear and steepened parts
python -I tb_probe.py lipscan 46 mf v7 0.8,0.9,1.0,1.1 geo=88h        # where the lip locks
python -I deep_w2.py models trombone --models trombone:v8,trombone:v9,trombone:v10,trombone:v11,trombone:v12
python -I deep_w2.py steps trombone --models trombone:v7,...,trombone:v12 --held tinysol-trombone   # the sizing table
python -I deep_w2.py steps trombone --models trombone:v7,...,trombone:v12 --held iowa-trombone      # the judgement
python -I listener_w2.py judge trombone-v12 --only trombone
python -I tb_clips.py F:/projects/winds-analysis/w2-brass-clips trombone:v12 trombone:v7
```

| file | what |
|---|---|
| `lip_trombone.py` | the model: `SEGS_88H` / `GEO_88H` (Braden's bore), `fit_nnls`, `steepen_split`, the lip's `sweep` (rejected) and `x0_rel`, `ff_tilt`, versions v8-v12 |
| `tb_probe.py` | round 5's probes: `cell`, `wave`, `lipscan`, `grid`, `refs` |
| `tb_clips.py` | the clip folders 30-34 for the page (real, new, v7, -23 LUFS, a Spanish note) |
