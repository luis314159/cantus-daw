# The hi-hat of DRSKit 2.1, measured — what a model of two plates, a pedal and a stick must reproduce

Paiste Formula 602 Medium hi-hat, DRSKit 2.1 (CC BY 4.0), 44.1 kHz / 24 bit, 88 strokes over
six articulations, every stroke on 13 microphones at once. Everything below is measured from
`F:/projects/cantus-refs/tympanum/content/drskit-tympanum/Mics`; the scripts are in this
folder and each table names the script that made it. Inferences are marked **[inference]**;
everything else is measurement. Where two methods disagree both are given.

## What to read first

1. **The files lie about their tails.** Every DRSKit file ends in an exactly linear amplitude
   fade over its last 22.5 %, which for a closed-hat take begins **175-438 ms after the
   contact**. Divide it out (`hh.defade`) or stop at 0.775 T. Nothing here uses a raw tail.
2. **The ladder is a straight line in dB**: +1.05 to +1.73 dB per take over 20-25 dB, and the
   take number is monotone in *energy* (1-2 reversals of <= 1.3 dB per ladder) but not in
   *peak* (up to 8 reversals, worst 6.0 dB). Map velocity to energy, linearly in dB.
3. **Three damping regimes.** D30 at 4 kHz: open **7.8 s**, semi-open **1.78 s**, closed
   **0.33 s**, chick **0.15 s** -- steps of about 4.4x and 5.4x.
4. **The open hat damps harder when struck harder; every state with contact damps less.** Open:
   D30 at 4 kHz 7.80 -> 4.74 s from the softest to the hardest third (the first 300 ms decays at
   -8 dB/s soft, **-35 dB/s hard**, while the tail past 1.5 s is -6 to -8 dB/s either way).
   Closed and closed-shank: **1.7x longer** when struck harder. That sign reversal is the single
   most informative measurement in the report.
5. **Level laws are linear except on the closed hat.** Open and semi-open: 0.84-1.33 dB per dB
   in every band. Closed tip: 1.02-1.21 over 0-200 ms and **1.48-2.12 over 100-200 ms** above
   1.5 kHz. Closed shank: linear early, 1.10-1.39 late.
6. **The closed hat is noise, not clatter.** Crest factor 8.9-10.8 dB in 20 ms pieces (Gaussian
   noise gives 11.3), kurtosis below a decaying-noise reference, event rate 0.4-2.7x it. No
   collisions need resolving in time; added damping suffices.
7. **The closed hat does not keep the open hat's partials.** At equal (150 ms) resolution the
   semi-open hat matches the open hat's fine structure as well as another open stroke does
   (0.28-0.46 against a 0.35-0.52 control) at a shift under 4.5 Hz -- so semi-open = open plus
   x4.4 damping. The closed hat matches 0.09-0.20 with no consistent shift: two plates pressed
   together are a different structure, and below 1 kHz no measurement can resolve its modes
   anyway (its 8.8 Hz modal bandwidth exceeds the 4-6 Hz spacing).
8. **The open hat's modes: dense, fixed, long and paired.** **158-300 partials per kHz**
   below 1.5 kHz on the close microphone (median spacing 2.7-3.3 Hz; 123-220 per kHz on
   OH_L, which loses the quiet ones), T60 flat at **8.4-9.6 s** to 1.5 kHz and **9-10.5 s**
   to 3.3 kHz, modal bandwidth 0.21-0.26 Hz, frequencies repeatable to **+-1.5 cents**
   stroke to stroke, and essentially every partial beating at **0.2-0.9 Hz with 21 dB
   depth** -- split degenerate pairs, 0.02-0.09 %. One partial's excitation, though, moves
   by **6-8 dB** from stroke to stroke.
9. **No pitch glide**: 10 cents at 1.85 kHz over 0.02-4.5 s on the hardest stroke, and the same
   scatter on the softest. The hat's nonlinearity is damping and contact, not stiffness.
10. **Tip against shank is a real, separate contact.** The tip tilts the first 3 ms up
    1.5-2.2 dB/octave more, rises in 136 us against 227-249 us, and peaks within 2-8 ms; the
    shank's 2-16 kHz bands keep rising for **15-49 ms**. Contact time about **60-125 us**,
    shortening with velocity.
11. **The chick has a pre-knock.** 300-1000 Hz, beginning about 2 ms before the plates meet,
    20-35 dB over the floor on the far microphones and **absent from the close microphone's
    file**; its first 3 ms tilts *down* 3.2-3.9 dB/octave; a harder pedal makes it darker
    (+18 dB at 39 Hz, +3.8 dB at 4 kHz over a 10.4 dB span).
12. **What must vary per stroke:** the third-octave spectrum of the first 200 ms by
    **1.3-2.4 dB rms** (never over 4.4 dB), one partial's excitation by 6-8 dB, and the closed
    hat's decay by a factor of **1.8 between neighbouring takes of the same loudness** (0.19 to
    0.53 s at 4 kHz over the whole ladder, a factor 2.8).
    Frequencies must not vary.
13. **The hat's own low end starts near 95 Hz.** Below that these recordings carry the stand
    (52-54 Hz, present under every articulation including the crashes), the mains (50 Hz,
    -88 dB on Amb_R) and the drums' sympathy, not the hi-hat.
14. **Microphones:** OH_L +1.45 ms / 0.50 m, OH_R +2.54 ms / 0.87 m, Amb_L +9.25 ms / 3.17 m,
    Amb_R +10.34 ms / 3.55 m behind the close microphone; channel gains (E0-200, hardest take)
    OH_L -9.3 to -9.8 dB, OH_R -10.1 to -12.2, Amb_L -19.8 to -22.7, Amb_R -22.4 to -24.6. The
    room adds **30-40 %** to the closed hat's 1.5-6.5 kHz decay and nothing to the open hat's.
15. **The deliverables** are `targets-<articulation>.json` (all 88 takes, 5 channels, 27 third
    octaves, 12 stretches), `envelopes-<articulation>.npz` (third-octave envelopes, 5 ms hop to
    1 s then 50 ms), `partials-<articulation>.json`, `out/decay2-*.json`, `out/floor.json` and
    the scripts that made them.

---

## 0. What the files are, before any number is believed

`s00_survey.py`, `s01*_fade*.py`, `s02_head_floor.py` → `out/s00_survey.txt`,
`out/s01c_fade_shape.txt`, `out/s02_head_floor.txt`, `out/floor.json`.

**Every channel of one stroke shares a clock.** All 13 files of a stroke have the same length
to the sample, and the onsets order themselves as the distances (close 0, OH 1.45–2.54 ms, Amb
9.25–10.34 ms; section 9). The same `NN` under two microphones is the same stroke and the delays in the
files are real flight times.

**The file begins at the contact, with no lead-in.** On every hi-hat articulation the close
microphone's first sample is exactly 0.0; the running peak passes −40 dB of the take's peak at
sample 1–6 and −20 dB at sample 2–14. Nothing of the attack is missing and there is no
fade-in — but there is also no pre-onset noise to measure and no window on anything that
precedes the stroke on the close microphone. OH_L gives 1.5 ms of lead and Amb_L 8.8 ms;
that is the only window the kit offers on the instant before the plates met.

**The fade-out is exactly linear and can be divided out.** Every DRSKit file ends in an
amplitude fade

    g(t) = min(1, (T - t) / (0.225 T)),    T = the file's length,

reaching zero exactly at the file's end. Measured on channels that are pure noise by then
(the kick's and snare-bottom's microphones above 8 kHz) over more than a hundred files of six
hat articulations plus ride and crash: the measured ratio follows `u / 0.225` (u = (T−t)/T) to
within 0.01 over its whole run; a per-file line fit puts the fade's length at 0.209–0.303 T,
median 0.234 T. Everything below divides that fade out (`hh.defade`) and stops where its gain
falls below 0.30, i.e. at 0.9325 T — the **honest end**.

> **Warning for every fit that follows.** The fade begins at 0.775 T. For the closed hat that
> is **175–438 ms after the contact**, so the 100–400 ms cell of a *raw* DRSKit closed-hat
> file is already partly fade and the 400–1000 ms cell is almost all fade. Comparing a model
> with the raw files past 0.775 T measures the editor, not the cymbal.

**File lengths** (the editor's judgement of when the stroke was over, not a physical limit):
closed 0.225–0.565 s; closed shank 0.447–0.602 s; open 4.80–8.21 s; open tip 1.91–7.44 s;
semi-open 1.71–3.17 s; foot 0.378–0.528 s.

**The noise floor.** There is no silence in these files, so the floor is read as the lowest of
86 independent 200 ms windows taken at the honest end of long files (hat open / open-tip /
semi-open, ride, both crashes), the fade divided out. The lowest and the third-lowest readings
agree within 1–3 dB above 500 Hz, which is what makes this a floor and not merely a bound.
Per third octave, dB FS (full table in `out/floor.json`):

| channel | 100 Hz | 400 Hz | 1 kHz | 2 kHz | 4 kHz | 8 kHz | 16 kHz |
|---|---|---|---|---|---|---|---|
| Hihat | −117.9 | −117.6 | −121.4 | −119.7 | −118.1 | −115.4 | −112.5 |
| OH_L | −120.3 | −118.9 | −119.5 | −119.5 | −118.3 | −115.7 | −112.7 |
| OH_R | −126.7 | −121.9 | −120.2 | −119.8 | −118.4 | −115.8 | −112.8 |
| Amb_L | −117.6 | −119.0 | −116.4 | −113.8 | −111.4 | −108.4 | −105.5 |
| Amb_R | −118.7 | −114.7 | −115.5 | −113.9 | −111.9 | −108.9 | −106.0 |

Mains hum is real and must not be taken for a room mode: the 50 Hz third octave reads
**−88.4 dB on Amb_R**, −98.0 on Kdrum_front, −104 on Tom1, −106 on Snare_top, against −127 on
the Hihat channel.

**Conventions.** A cell is a third octave's Hann-weighted mean square in dB re full scale
(0 dB = a full-scale sine). `pair.thirds` of `tools/tympanum-phys` returns this **+ 43.905 dB**
for its 2^17-point FFT; *differences* between two signals in the same stretch are identical in
both conventions. Centres are `pair.CS` (39.4 Hz … 12.7 kHz) with 16 kHz added (27 bands);
the stretches are `pair.WINS` (0–20, 20–100, 100–400, 400–1000 ms) plus 1000–2000, 2000–4000,
4000–8000 ms, plus 0–5, 0–50, 100–200, 200–300, 300–400, 400–600, 600–1000 ms, which the short
articulations need. Cells are computed at 48 kHz, as `cells.py` does; partials, contact timing
and microphone delays at the native 44.1 kHz. `t = 0` is the file's first sample — the contact
on the close microphone — on every channel, so the overheads' 1.5 ms and the room microphones'
9 ms of flight sit inside the 0–20 ms cell exactly as they do in the recording. A stretch that
runs past the honest end is cut short and the realised end is recorded in the JSON
(`ladder[take][channel].stretch_end_ms`); a fit must use the same realised window.

---

## 1. The ladder: what the take number means

`s03_targets.py`, `s14_summary.py` → `out/s03_targets_*.txt`, `out/s14_summary.txt`,
`targets-<articulation>.json` (`ladder[take][channel]`).

| articulation | takes | peak softest → hardest, dB FS | peak span | E0–50 span | E0–200 span | dB per take (E0–200, r) | steps that go **down** (peak / E0–50 / E0–200) |
|---|---|---|---|---|---|---|---|
| Hihat_closed | 03–24 (22) | −37.5 → −12.8 | 24.7 | 24.1 | 24.9 | +1.05 (0.937) | 5 / 2 / 5 |
| Hihat_closed_shank | 02–16 (15) | −28.7 → −7.6 | 21.1 | 22.9 | 24.0 | +1.48 (0.947) | 2 / 1 / 1 |
| Hihat_open | 04–18 (15) | −32.1 → −7.7 | 24.5 | 23.1 | 23.6 | +1.73 (0.984) | 1 / 1 / 0 |
| Hihat_open_tip | 02–16 (15) | −30.7 → −11.8 | 19.0 | 20.2 | 19.9 | +1.38 (0.954) | 3 / 1 / 2 |
| Hihat_semi_open | 04–18 (15) | −25.5 → −3.4 | 22.1 | 20.1 | 20.2 | +1.44 (0.964) | 2 / 1 / 1 |
| Hihat_foot | 01–06 (6) | −34.1 → −22.2 | 11.9 | 11.7 | 10.4 | +1.93 (0.874) | 1 / 1 / 1 |

**The level law a model's velocity must map to.** Within one articulation the take number is a
*straight line in dB*: E0–200 rises +1.05 to +1.93 dB per take with r = 0.87–0.98, over a span
of 20–25 dB (the foot only 10.4 dB over six takes). Every articulation covers nearly the same
24 dB whatever the number of takes, so a velocity axis that is **linear in dB over ≈24 dB**
reproduces the kit, with the step per velocity unit set by the number of takes.

**NN is monotone in energy, not in peak.** The 0–50 ms energy goes down only 1–2 times in a
whole ladder (worst reversal −1.3 dB); the peak goes down up to 8 times (worst −6.0 dB on
OH_L). A model that maps velocity to *energy* matches the kit; one that maps velocity to the
*peak* has to allow reversals of a decibel or two. Use E0–50 or E0–200, not the peak.

**Channel gains** (E0–200 of each channel less the close microphone, hardest take, dB): see
`out/tables.md` T2. For the open hat: OH_L −9.3, OH_R −12.1, Amb_L −22.6, Amb_R −24.6. For the
closed hat: OH_L −9.5, OH_R −10.1, Amb_L −19.8, Amb_R −22.4. These are the one gain per
microphone that the judging method asks for; they hold to ±1.5 dB across the whole ladder of
an articulation (the ladder's spans per channel agree within 1.5 dB of each other).

## 2. The targets

`targets-<articulation>.json` holds, for **all 88 takes**, five channels, 27 third octaves and
twelve stretches, the level in dB FS, plus the realised end of each stretch. `out/tables.md`
(T3) prints the softest / middle / hardest take of every articulation on four channels at
eleven of the 27 bands; `out/s03_targets_a.txt` and `out/s03_targets_b.txt` print every band.

Two readings worth having in the head, close microphone, hardest take:

| stretch | 198 Hz | 397 Hz | 794 Hz | 1.59 k | 2.52 k | 4 k | 6.35 k | 10.1 k | 16 k |
|---|---|---|---|---|---|---|---|---|---|
| closed 24, 0–20 ms | −47.3 | −42.0 | −41.8 | −46.7 | −41.4 | −37.7 | −34.7 | −30.1 | −33.7 |
| closed 24, 20–100 ms | −50.9 | −57.0 | −55.5 | −56.1 | −51.2 | −44.2 | −39.0 | −37.7 | −40.5 |
| closed 24, 100–400 ms (ends 383) | −77.4 | −76.2 | −81.9 | −84.6 | −80.7 | −72.7 | −67.9 | −65.8 | −71.0 |
| open 18, 0–20 ms | −49.6 | −32.3 | −39.0 | −38.6 | −33.2 | −32.4 | −29.7 | −28.8 | −31.9 |
| open 18, 20–100 ms | −57.1 | −31.1 | −42.1 | −45.5 | −36.3 | −28.8 | −30.6 | −31.1 | −36.8 |

The closed hat's loudest third octave is **10.1 kHz** (−30.1 dB FS in 0–20 ms, −37.7 in
20–100 ms); the open hat's are **397 Hz and 5–10 kHz**, and its 397 Hz band *grows* from the
0–20 ms stretch to the 20–100 ms one (−32.3 → −31.1 dB), which no closed-hat band does.

## 3. Decay

`s04_env_decay.py` (envelopes), `s05_decay.py` (the fits) → `envelopes-<art>.npz`,
`out/decay2-<art>.json`, `out/s05_decay.txt`, `out/tables.md` T5–T6.

**Method, and why Schroeder is the wrong tool here.** A hi-hat file ends long before the hat
reaches the noise floor (the open hat's honest part is 4.5–7.1 s and its decay time is of that
order), so the backward-integrated energy — which is forced to −∞ at the end of the
integration — reads far too short: on the closed hat the two methods agree within 15 %, but on
the open hat Schroeder gave 0.2–0.6 s where the envelope's slope gives 4–9 s. **The figure to
trust is the slope of the dB envelope** with the band's noise power subtracted first;
`D20 = 60/|slope|` fitted over −5…−25 dB of the envelope, `D30` over −5…−35, `D60` over
−5…−65, each reported only while the envelope stands 7 dB over the band's floor and inside the
honest part. The Schroeder figures are printed in `out/s04_closed.txt` and `out/s04_b.txt` as the
comparison and are **superseded**; their JSON was deleted so that nobody reads it by
mistake.

**The trustworthy range of every decay figure.** `decay2-*.json` carries, per take, channel
and band, `range_db` (the band's peak less its floor) and `usable_db` (the drop actually
reached while still 7 dB over the floor). On the close microphone the closed hat has
`usable_db` = 51–67 dB in every band and the open hat 34–79 dB, so D20 and D30 are inside the
measurement everywhere; **D60 is reachable only in the closed hat's and the foot's bands** and
nowhere in the open hat (the file ends first) — for the open hat D60 in the JSON is the
extrapolation of the late slope and must be read as such.

### 3.1 The numbers (close microphone, D30 in s, median over takes, then softest and hardest third of the ladder)

| articulation | 198 Hz | 397 Hz | 794 Hz | 1.59 k | 2.52 k | 4 k | 6.35 k | 10.1 k | 16 k |
|---|---|---|---|---|---|---|---|---|---|
| closed, median | 0.44 | 0.49 | 0.35 | 0.29 | 0.32 | 0.33 | 0.28 | 0.29 | 0.26 |
| closed, softest ⅓ | 0.53 | 0.39 | 0.27 | 0.22 | 0.23 | 0.22 | 0.20 | 0.26 | 0.16 |
| closed, hardest ⅓ | 0.34 | 0.56 | 0.45 | 0.36 | 0.38 | 0.38 | 0.34 | 0.33 | 0.31 |
| closed shank, softest ⅓ | 0.79 | 0.43 | 0.39 | 0.39 | 0.35 | 0.32 | 0.34 | 0.30 | 0.25 |
| closed shank, hardest ⅓ | 1.05 | 0.82 | 0.60 | 0.56 | 0.55 | 0.53 | 0.55 | 0.46 | 0.47 |
| semi-open, softest ⅓ | 2.10 | 1.50 | 1.55 | 1.53 | 2.08 | 1.78 | 1.38 | 1.22 | 0.96 |
| semi-open, hardest ⅓ | 2.22 | 1.44 | 2.17 | 1.79 | 1.96 | 1.68 | 1.98 | 2.06 | 1.82 |
| open, softest ⅓ | 7.41 | 7.20 | 9.63 | 8.05 | 7.96 | 7.80 | 7.73 | 7.41 | 6.54 |
| open, hardest ⅓ | 8.82 | 2.92 | 9.68 | 8.58 | 8.33 | 4.74 | 6.70 | 5.16 | 4.16 |
| open tip, softest ⅓ | 0.53 | 3.07 | 4.64 | 3.48 | 3.20 | 3.23 | 3.15 | 3.62 | 3.70 |
| open tip, hardest ⅓ | 0.28 | 9.93 | 6.69 | 6.24 | 6.93 | 6.81 | 5.47 | 4.58 | 4.28 |
| foot, all six | 0.30 | 0.15 | 0.20 | 0.16 | 0.15 | 0.18 | 0.14 | 0.15 | 0.11 |

(The open hat's and open tip's bands under ~350 Hz are erratic: see §12 — those bands carry
other pieces of the kit and the room, not only the hat.)

### 3.2 One slope or two

Two, clearly, in every articulation that lasts: `out/s05_decay.txt` prints the piecewise fit
(early slope, late slope, break) per take and band. For the **open hat** on the close
microphone, 2–16 kHz: early slope −8 to −30 dB/s, late slope −6 to −11 dB/s, break at
0.4–3.2 s; the early slope steepens with the stroke while the late one hardly moves. Read over
**fixed** windows (so takes with files of very different length are comparable), the open hat
at 4 kHz goes from −9.7 dB/s (softest third, 300–1500 ms) to −15.3 dB/s (hardest third), while
over 1.5–4 s both read −7 to −8 dB/s. The **closed hat** is one slope within its 0.2–0.5 s of
life: the two-line fit reduces the rms error by only 0.2–1.3 dB over the whole ladder, which
is the scatter of the envelope itself.

### 3.3 How the decay moves with the stroke — and the two signs are opposite

| articulation | D30 at 4 kHz, softest ⅓ → hardest ⅓ | ratio |
|---|---|---|
| Hihat_open | 7.80 → 4.74 s | **0.61** |
| Hihat_semi_open | 1.78 → 1.68 s (at 6.35 k: 1.38 → 1.98) | ≈1.0 … 1.4 |
| Hihat_closed | 0.22 → 0.38 s | **1.7** |
| Hihat_closed_shank | 0.32 → 0.53 s | **1.7** |
| Hihat_foot | 0.18 (no trend; r of D30 against level < 0.5) | 1.0 |

The open hat — the one case with no contact between the plates — **damps harder when struck
harder** (D30 at 10–16 kHz falls from 7.4/6.5 s to 5.2/4.2 s, a factor 0.6–0.7, monotone over
the ladder). Every articulation where the plates touch does the opposite: the closed hat and
the closed shank ring **1.7× longer** when struck harder, the semi-open hat up to 1.4× longer
in the top bands. The slope of D30 against the stroke's energy on the close microphone is
+0.003 to +0.008 s/dB for the closed hat (`out/s14_summary.txt` §3).

---

## 4. Linearity over all takes

`s07_linearity.py` → `out/s07_linearity.txt`, `out/tables.md` T4. Each band's mean square over
a stretch is regressed on the stroke's broadband energy E0–200 on the close microphone, over
**all** takes; a linear instrument gives 1.00 dB/dB in every band and every stretch.

### 4.1 The slopes (close microphone, dB of band per dB of stroke)

| band | closed 0–200 ms | closed 0–5 ms | closed 20–100 | closed 100–200 | open 0–200 | open 0–5 ms | semi-open 0–200 |
|---|---|---|---|---|---|---|---|
| 50 Hz | 1.40 | 0.75 | 1.32 | 1.66 | 0.99 | 1.32 | 0.84 |
| 99 Hz | 0.99 | 0.76 | 1.59 | 1.45 | 0.76 | 1.25 | 0.87 |
| 198 Hz | 0.36 | 0.83 | 0.53 | 0.06 | 0.72 | 1.16 | 1.11 |
| 397 Hz | 1.00 | 0.84 | 1.03 | 1.21 | 0.88 | 0.84 | 0.84 |
| 794 Hz | 1.03 | 0.79 | 0.87 | 1.37 | 0.59 | 0.73 | 0.82 |
| 1.59 k | 1.03 | 1.09 | 1.17 | 1.51 | 0.97 | 0.85 | 0.92 |
| 2.52 k | 1.20 | 0.88 | 1.21 | 1.48 | 0.92 | 0.68 | 1.01 |
| 4 k | 1.02 | 0.56 | 1.16 | 1.57 | 1.15 | 0.67 | 1.33 |
| 6.35 k | 1.05 | 0.85 | 1.30 | 1.66 | 0.99 | 0.79 | 0.96 |
| 10.1 k | 1.14 | 1.12 | 1.32 | 1.68 | 1.01 | 0.89 | 0.96 |
| 16 k | 1.21 | 1.09 | 1.41 | 2.12 | 1.06 | 0.86 | 0.98 |

Correlations are 0.96–1.00 above 1 kHz on every articulation, so these slopes are real and not
scatter. The whole table, four stretches, three channels, six articulations, is in
`out/s07_linearity.txt`.

### 4.2 What it says, stretch by stretch

- **The open hat's level law is linear.** 0.92–1.15 dB/dB from 1.6 to 16 kHz over 0–200 ms,
  and the growth from the softest take to the hardest is 17–27 dB per band against a stroke
  span of 23.6 dB — the same in every band within the scatter. **The open hat's nonlinearity is
  not in its level law; it is in its damping** (§3.3) and nowhere else we can measure.
- **The semi-open hat is linear too**: 0.84–1.33 dB/dB, growth 15–27 dB against a 20.2 dB span.
- **The closed hat struck with the tip is super-linear, and increasingly so the later the
  stretch**: 0.75–1.12 dB/dB over the first 5 ms, 1.16–1.41 over 20–100 ms, **1.48–2.12 over
  100–200 ms** above 1.5 kHz. Its soft-to-hard growth rises with frequency: 21.5 dB at 125 Hz,
  24.4 at 4 kHz, 29.9 at 16 kHz, against a stroke span of 24.9 dB — which is the first look's
  16→28 dB, confirmed and extended to all 22 takes.
- **The closed hat struck with the shank is linear over 0–200 ms** (0.85–1.13 dB/dB above
  1 kHz, growth 24–29 dB against a 24.0 dB span) and only moderately super-linear late
  (1.10–1.39 over 100–200 ms). The two closed articulations share the same decay-versus-level
  behaviour (§3.3, ×1.7 both), so the tip's extra super-linearity is in its *attack*, not its
  decay: at low velocity a tip barely unseats two clamped plates, at high velocity it does.

### 4.3 Telling the shortening contact from energy that moves after the stroke

Both are present and they can be separated, because they live in different stretches:

1. **The contact shortens.** In the first 3 ms of a closed stroke the spectrum's tilt between
   2 and 16 kHz goes from **−0.7 dB/octave on the softest take to +2.3…+6.3 dB/octave on the
   hard ones** (`s08`, median +3.0 over the top half of the ladder), and the highest third
   octave still within 6 dB of that window's loudest band (`f_edge`) moves from 8 kHz on take
   03 to 16 kHz on takes 10–24. A plate whose contact is shorter is driven flat to a higher
   frequency: this is a nonlinear *contact* over a linear plate, and it is already complete
   inside the first 3 ms.
2. **Energy also arrives later.** The slope over 100–200 ms (1.48–2.12 dB/dB) is far above the
   slope over 0–5 ms (0.75–1.12) in the same bands. (Band *peak times* do **not** support this:
   see §5a — every closed-hat band peaks inside the first millisecond or two and the time does
   not move with level, so whatever arrives late arrives as a slower decay, not as a later
   peak.) Part
   of this is simply the longer decay of a harder closed stroke (D30 ×1.7, §3.3), which alone
   accounts for about +2.3 dB of extra 100–200 ms energy over a 25 dB span, i.e. dB/dB ≈ 1.09;
   the measured 1.5–2.1 is well beyond that. **[inference]** The remainder is energy handed
   upward and onward after the contact ended — plate–plate interaction while the two cymbals
   are pressed together, not the stick.
3. **The open hat shows the opposite sign in its attack**: its 0–5 ms slope is **above** 1 in
   the low bands (1.16–1.34 dB/dB at 39–198 Hz) and **below** 1 above 2 kHz (0.67–0.89). A
   harder open stroke puts proportionally more of its first 5 ms into the low plate modes.

---

## 5. The contact: the first milliseconds

`s08_contact.py` → `out/s08_contact.txt`, `out/contact.json`. Native 44.1 kHz, close
microphone, fade divided out. `click` is the first lobe of the >2 kHz envelope (the contact);
`lobe` is that lobe's width at −6 dB; `f_edge` and `tilt` come from the 0–3 ms spectrum.

| articulation | stick | lobe -6 dB, us (soft -> hard, median) | rise 10-90 %, median us | f_edge, kHz (soft 1/3 -> hard 1/3) | tilt 2-16 kHz, dB/oct (softest -> hardest; soft 1/3 -> hard 1/3) |
|---|---|---|---|---|---|
| Hihat_closed | tip | 317 -> 113 (159) | 136 | 10.1 -> 12.7 | -0.73 -> +3.00 (+2.29 -> +3.00) |
| Hihat_open_tip | tip | 181 -> 113 (113) | 136 | 12.7 -> 16.0 | -0.91 -> +3.29 (+1.64 -> +3.29) |
| Hihat_closed_shank | shank | 91 -> 317 (181) | 227 | 16.0 -> 12.7 | +0.23 -> +2.04 (+0.81 -> +1.53) |
| Hihat_open | shank | 249 -> 91 (159) | 249 | 10.1 -> 10.1 | -0.54 -> +0.96 (+0.04 -> +1.13) |
| Hihat_semi_open | shank | 295 -> 295 (204) | 215 | 10.1 -> 8.0 | +1.03 -> +2.19 (+2.58 -> +1.90) |
| Hihat_foot | no stick | 227 -> 91 (159) | 431 | 8.3 -> 0.7 | +2.10 -> -8.53 (-3.90 -> -3.18) |

**Tip against shank.** At the same place on the ladder the **tip tilts the first 3 ms up by
1.5-2.2 dB/octave more than the shank** (hard third: tip +3.00 / +3.29, shank +1.53 / +1.13),
and the tip's envelope lobe is the narrower (median 113-159 us against 159-204 us). The
shank's rise is the slower (median 227-249 us against 136 us). A model therefore needs **two
contacts, not one gain**: the shank a larger, softer contact (lower stiffness, longer tau), the
tip a small stiff one, and the difference is worth 1.5-2 dB/octave of attack brightness.

**The pedal's chick has no stick at all**, and it shows: the foot's first 3 ms tilt is
**-3.2 to -3.9 dB/octave** (falling, where every stick stroke rises) and its f_edge is
0.7-8.3 kHz. Plate against plate over a broad area is a long, soft contact.

**What the contact time is.** Two independent readings:

- the **−6 dB width of the first envelope lobe**: 90–340 µs, median 159 µs on the closed hat.
  This is an *upper* bound: it is the plate's response to the force pulse, read through a
  microphone 5–20 cm away, so it carries the plate's own ringing and the microphone's
  proximity, not the force pulse alone.
- the **corner of the first 3 ms spectrum** (`f_edge`), which for a force pulse of duration τ
  falls near 1/τ: 8 kHz on the softest take → 16 kHz on the hardest, i.e.
  **τ ≈ 125 µs soft → ≤ 62 µs hard**.

The two disagree by about a factor two and they should: the lobe includes the plate's answer.
**I trust the spectral corner for the contact time** (it is the quantity a contact model's
stiffness sets) and the lobe width as the shape the close microphone must end up with.

---

## 5a. When each band peaks

`s19_peaktime.py` → `out/s19_peaktime.txt`, `out/peaktime.json`. A 1 ms rms envelope at a
0.25 ms hop over the first 60 ms, per octave, close microphone — fine enough to tell a band
driven by the contact from one still being filled after it. (The 5 ms grid of
`envelopes-*.npz` is not: on it every closed-hat band peaks in the first frame,
`out/s07_linearity.txt`.)

| articulation (stick) | 125 Hz | 250 | 500 | 1 k | 2 k | 4 k | 8 k | 16 k |
|---|---|---|---|---|---|---|---|---|
| Hihat_closed (tip) | 9.4 | 4.5 | 2.9 | 2.3 | 7.5 | 7.3 | 4.6 | 7.0 |
| Hihat_open_tip (tip) | 0.3 | 3.8 | 3.5 | 1.8 | 4.8 | 27.8 | 4.0 | 2.0 |
| Hihat_closed_shank (shank) | 4.5 | 9.5 | 4.3 | 7.8 | **14.5** | **32.8** | **28.0** | **20.5** |
| Hihat_open (shank) | 9.8 | 5.8 | 20.0 | **29.3** | **15.5** | **48.8** | **31.8** | **25.0** |
| Hihat_semi_open (shank) | 5.3 | 8.8 | **44.0** | **15.0** | **37.3** | **45.3** | **27.3** | 9.5 |
| Hihat_foot (no stick) | **23.4** | **20.3** | **20.3** | **22.4** | **29.6** | **36.8** | **39.1** | **31.5** |

Median over the takes of each articulation, in ms after the contact.

**The shank swells, the tip does not.** Every **tip** articulation peaks in its 2-16 kHz bands
within **2-8 ms** of the contact (the 27.8 ms at 4 kHz for open-tip is one band of one median
and not repeated in its neighbours). Every **shank** articulation peaks there at **15-49 ms**,
and the chick at **30-39 ms**. The level at 20 ms is still only 3.5-7 dB below the peak for the
shank and the foot, against 5-8 dB for the tip. The per-take scatter is large (the 1 ms
envelope of a noise-like band fluctuates by several dB, so a single take's "peak time" is not a
stable number) but the tip-against-shank difference is systematic over 15-22 takes each and
across every band above 1 kHz.

**[inference]** A shank stroke keeps handing energy to the high bands for tens of milliseconds
after the force pulse has ended -- a contact that keeps acting (the shank rolls along the edge
and the two plates are knocked apart and come back), not a plate that is struck once and let
go. A tip stroke is struck once. A model with one impulse per stroke will reproduce the tip
articulations and will miss the shank ones, which need a contact that lasts tens of
milliseconds or a second, delayed excitation.

The peak time does **not** move systematically with the stroke's strength in any articulation
(soft and hard thirds in `out/s19_peaktime.txt` differ in both directions band by band), so the
super-linear late growth of section 4.2 is a longer *decay*, not a later *peak*.

---

## 6. The closed hat's fine structure: noise, not clatter

`s09_fine.py` → `out/s09_fine.txt`, `out/fine.json`. The body of each take (from 5 ms after
the contact to where the 2 ms-smoothed envelope falls 25 dB) is measured in the 2, 4 and 8 kHz
octaves, and **beside every take the same statistics are measured on synthetic band-passed
Gaussian noise with a matching decay**, so the figures read as "how far from noise".

| articulation | octave | body, ms | excess kurtosis, measured − noise | crest in 20 ms pieces, measured − noise, dB | events/s, measured ÷ noise |
|---|---|---|---|---|---|
| Hihat_closed | 2 k | 77–473 | −4.9 | −0.21 | 0.80 |
| Hihat_closed | 4 k | 86–200 | −5.5 | +0.02 | 1.50 |
| Hihat_closed | 8 k | 87–201 | −10.8 | −0.51 | 0.00 |
| Hihat_closed_shank | 2 k | 146–254 | −5.3 | +0.13 | 0.72 |
| Hihat_semi_open | 2 k | 643–930 | −8.4 | −0.52 | 0.85 |
| Hihat_semi_open | 4 k | 648–956 | −10.8 | −0.07 | 0.67 |
| Hihat_open | 4 k | 1465–3320 | −8.0 | −0.18 | 0.65 |
| Hihat_foot | 4 k | 78–145 | −4.1 | −0.17 | 1.50 |

**There are no events.** In every articulation and every octave above 2 kHz the measured
excess kurtosis is *below* the decaying-noise reference (by 4–12), the crest factor matches it
within ±0.6 dB, and the detected event rate is 0.4–2.7× the rate the same detector finds in
synthetic noise. Taken on its own, the measured crest factor in 20 ms pieces is 8.9–10.8 dB,
at or below the 11.3 dB that stationary Gaussian noise gives for a window of 882 samples
(√(2 ln N)). **The closed hat's body is band-limited noise with a decaying envelope — it is
not a train of plate-on-plate collisions.** The only statistic that departs from noise is the
*slow* part of the envelope's modulation spectrum: the share of modulation power above 50 Hz is
0.62–0.96 measured against 0.92–0.99 for noise, i.e. the real envelope wanders more slowly than
noise does, which is what beating between closely spaced modes produces.

**The semi-open sizzle** is the same statistics over a four to five times longer body
(643–956 ms against 77–473 ms in the 2 kHz octave) — not a different texture. Its *rate* of
"events" per second does not grow with level (0.85× the noise reference at the median), and its
length does: see §3.3.

**[inference]** A model does not need plate–plate collisions resolved in time. Added damping,
with the right amount and the right frequency slope, reproduces everything these statistics
can see. What it *does* need is slow envelope wander (beats), which comes free from a dense
set of close mode pairs (§8).

---

## 7. The foot: the pedal's chick

`s12_foot.py`, `s16_prefoot.py` → `out/s12_foot.txt`, `out/s16_prefoot.txt`,
`targets-Hihat_foot.json`, `out/decay2-Hihat_foot.json`.

**Level.** peak −34.1 … −22.2 dB FS, E0–200 −11.0 … −0.6 dB, i.e. **the chick sits between the
7th and the 13th of the 22 closed strokes** (closed 09 has E0–200 = −0.7 dB, foot 06 −0.6 dB).
The six takes are not a graded ladder: 10.4 dB of span with r = 0.63 against the take index,
and take 01 is 8–10 dB below the other five, which cluster inside 5 dB.

**Decay.** The briefest sound of the whole set: D30 on the close microphone is 0.10–0.28 s
above 1 kHz (median 0.15 s at 4 kHz), against 0.33 s for a closed stroke of the same loudness —
**the chick decays about twice as fast as a closed stick stroke**, and it gets shorter the
harder the pedal (take 06: 0.09–0.19 s).

**Spectrum.** The chick's first 3 ms tilts **down** 3.2–3.9 dB/octave where every stick stroke
tilts up (§5); over 20–100 ms its loudest third octaves are 4–10 kHz (−55 to −60 dB FS on take
01, the softest). Its 150–400 Hz band carries **+6.3 dB more** than a closed stroke of equal
broadband energy, while its 40–150 Hz band carries the same (foot 06 vs closed 09: −47.2 vs
−47.9 dB over 0–50 ms). **There is nothing special under 150 Hz**: the pedal and the stand add
no low thump that a closed stroke does not already have.

**Something does precede the click.** The close microphone's file starts at the plates'
contact, but OH_L is 1.5 ms of flight away and Amb_L 8.8 ms, so their first samples look at the
room before the hat's sound gets there. In that window:

| | OH_L, first 1.5 ms (wide band) | Amb_L arrival (1 ms steps) |
|---|---|---|
| closed 09 / 14 / 24 | −95.9 / −90.9 / −98.7 dB (floor −103.7) | jumps at **ms 9** |
| foot 01 … 06 | **−68.9 … −73.6 dB** (30–35 dB over the floor) | jumps at **ms 7** on takes 02, 03, 06 |

So on a foot stroke there is sound at OH_L 20–25 dB above what a closed stroke shows at the
same instant, and on three of the six takes the room microphone's arrival is **2 ms earlier**
than the hat's own flight time allows. Its spectrum (1.5 ms window, so 660 Hz resolution —
the low bands are the window's own leakage) peaks at **400–1000 Hz**, −78 to −82 dB FS.
**[inference]** The pedal's mechanism — footboard, pull-rod, spring — radiates a 300–1000 Hz
knock beginning about 2 ms before the plates meet, from a point nearer the floor (hence nearer
Amb_L by ~0.7 m) than the cymbals. A model of the foot articulation needs that pre-knock, and
it is *not* in the close microphone's file at all.

**A harder chick is darker, not brighter.** Over the six takes the growth per third octave on
the close microphone is **+18.1 dB at 39 Hz, +12.6 at 315 Hz, +11.3 at 397 Hz, +3.8 at 4 kHz,
+6.8 at 16 kHz**, against an E0–200 span of 10.4 dB (`out/s14_summary.txt` §2). The pedal
pressed harder adds mechanism and low-frequency thump (dB/dB ≈ 1.7 under 100 Hz) and almost no
sizzle (dB/dB ≈ 0.4 at 4 kHz). Every stick articulation does the opposite (§4).

---

## 8. One stroke against the next: the variation a model must show

`s10_mics_var.py` part (d) → `out/s10_mics_var.txt`, `out/mics_var.json`. For every pair of
neighbouring takes, the third-octave spectra over the first 200 ms are compared after the
broadband level difference has been taken out, and the rms of the difference is taken over the
bands within 40 dB of that take's top.

| articulation | pairs within 1.5 dB of each other | median rms, close mic | max | median rms, OH_L | max |
|---|---|---|---|---|---|
| Hihat_closed | 13 | **2.39 dB** | 3.48 | 2.18 | 4.41 |
| Hihat_closed_shank | 8 | **1.34 dB** | 2.01 | 1.61 | 2.26 |
| Hihat_open | 8 | **1.59 dB** | 2.21 | 1.73 | 2.31 |
| Hihat_open_tip | 8 | **2.34 dB** | 3.86 | 2.13 | 2.42 |
| Hihat_semi_open | 7 | **1.71 dB** | 2.75 | 1.79 | 2.15 |
| Hihat_foot | 2 | **1.64 dB** | 1.91 | 2.11 | 2.83 |

**Two strokes of the same loudness differ by 1.3–2.4 dB rms across the third octaves of their
first 200 ms, never by more than 4.4 dB.** That is the whole budget for per-stroke variation:
a model that always renders the same spectrum will be caught, and one that varies by more than
about 2.5 dB rms will sound unsteady. The tip strokes vary most (closed 2.39, open-tip 2.34)
and the shank strokes least (closed-shank 1.34) — **[inference]** a small tip lands on a
different spot and a different mode pattern each time, a shank contact averages over a line.

On top of that spectral variation the ladder itself has level reversals of up to 1.3 dB in
E0–50 (§1) — the drummer's own aim — and the closed hat's decay varies by a factor of
**1.8 between neighbouring takes of the same loudness** (D30 at 4 kHz: take 17 0.28 s,
take 18 0.48 s, 0.9 dB apart in E0–200; takes 15 and 16, 1.6 dB apart, give 0.25 and
0.45 s), and from 0.19 to 0.53 s over the whole ladder — a factor 2.8 with no monotone
trend in level. **That decay scatter is the largest per-stroke
variation in the whole kit** and it is not noise in the measurement: both decay methods agree
on it and the files are long enough in both cases.

---

## 9. The microphones

`s10_mics_var.py` → `out/s10_mics_var.txt`.

**Delays and distances.** The hat is noise-like, so two microphones do not see the same
waveform: the first version of this measurement used the cross-correlation between channels
and gave lags scattered over ±500 samples with correlation coefficients under 0.2. The arrival
has to be taken as the leading edge of each channel's own envelope (first crossing of 20 % of
its peak in a 2–8 kHz band). On that measure, over all 88 strokes:

| channel | delay after the close microphone (median of 88 strokes, 10th–90th) | extra distance at 343 m/s | best cross-correlation r |
|---|---|---|---|
| OH_L | **64** samples = 1.45 ms (48–72) | **0.50 m** (0.37–0.56) | 0.22 |
| OH_R | **112** samples = 2.54 ms (94–136) | **0.87 m** (0.73–1.06) | 0.22 |
| Amb_L | **408** samples = 9.25 ms (376–458) | **3.17 m** (2.92–3.56) | 0.21 |
| Amb_R | **456** samples = 10.34 ms (424–533) | **3.55 m** (3.30–4.15) | 0.22 |

Per-octave arrival (median, samples at 44.1 kHz) — the low bands are useless because a narrow
low band's leading edge is smeared by its own filter, the 2–8 kHz bands agree to a few samples:

| channel | 125 Hz | 250 | 500 | 1 k | 2 k | 4 k | 8 k |
|---|---|---|---|---|---|---|---|
| OH_L | 0 | 0 | 32 | 40 | 64 | 64 | 68 |
| OH_R | 0 | 52 | 68 | 104 | 104 | 104 | 112 |
| Amb_L | 184 | 368 | 368 | 392 | 424 | 424 | 400 |
| Amb_R | 176 | 424 | 416 | 480 | 456 | 464 | 456 |

(The close microphone's own distance from the plates is not measurable from the recordings;
5–20 cm is the usual placement, and the proximity effect below is consistent with it —
**[inference]**.)

**What each microphone has that the close one has not.** Levels matched over 0–100 ms, soft
closed stroke (take 03), per third octave (`out/s10_mics_var.txt` part (b)):

| | 39–160 Hz | 250 Hz – 2.5 kHz | 4–16 kHz |
|---|---|---|---|
| OH_L, 0–20 ms | **−6 to −22 dB** | +1 to +5 dB | −4 to +2 dB |
| OH_L, 100–400 ms | +17 to +27 dB | +1 to +5 dB | −2 to +5 dB |
| Amb_L, 20–100 ms | +10 to +23 dB | +2 to +14 dB | −2 to +9 dB |
| Amb_L, 100–400 ms | **+24 to +45 dB** | +3 to +15 dB | +1 to +18 dB |

- The close microphone has **6–22 dB more below 160 Hz in the first 20 ms** than the overheads
  do at the same mid-band level: the proximity effect of a cardioid a few centimetres from the
  edge. **[inference]** that is a near-field low boost, not a different radiation of the hat,
  and a model should produce it as a microphone property (a close-microphone low shelf), not as
  a plate property.
- The overheads and the room microphones have **the room's tail and the rest of the kit**: in
  100–400 ms the low bands are 17–45 dB above where the close microphone's are, because the
  toms and the snare are ringing in sympathy and the room is reverberating. In the hat's own
  4–16 kHz band the far channels carry +1 to +18 dB more late energy — the room, nothing else.

**What the room adds to the decay.** D30 of Amb_L divided by D30 of the close microphone,
median over takes:

| band | 198 Hz | 397 | 794 | 1.59 k | 2.52 k | 4 k | 6.35 k | 10.1 k | 16 k |
|---|---|---|---|---|---|---|---|---|---|
| closed | 1.52 | 0.89 | 1.20 | 1.61 | 1.31 | 1.31 | 1.37 | 1.12 | 1.03 |
| semi-open | 1.39 | 1.28 | 1.00 | 1.11 | 1.08 | 1.03 | 1.08 | 1.03 | 1.05 |
| open | 0.65 | 1.02 | 0.92 | 1.08 | 0.98 | 0.92 | 0.96 | 0.90 | 0.89 |

The room lengthens only what is shorter than the room. On the closed hat it adds **30–40 % to
the 1.5–6.5 kHz decay** (0.33 → 0.43 s at 4 kHz); on the semi-open hat 0–8 %; on the open hat
nothing (the ratios under 1 at the top are the Amb channel running out of signal-to-noise).
**[inference]** the room's own reverberation time is about **0.43 s** at 1.5–6.5 kHz, and
falling above 10 kHz (ratio 1.03–1.12 there, i.e. air absorption has taken it below the hat's
own 0.26–0.29 s).

---

## 10. Under 300 Hz: the hat, the room, the stand, the rest of the kit

`s11_low.py` → `out/s11_low.txt`, `out/low.json`. The body of a hard take of every hat
articulation and, as controls, of the ride, the bell, both crashes, the snare and the kick, on
the same microphones, at 2^21-point resolution; peaks under 300 Hz picked with 8 dB of
prominence and clustered within 20 cents.

**The open hat genuinely has a dense low mode set.** On the close microphone, Hihat_open 18
shows **106 peaks between 25 and 300 Hz** (mean spacing 2.6 Hz at the peak-picking threshold,
4.3 Hz for the partials that survive the modal fit, §11) and open-tip 16 shows 118. They are
the hat's own: they are not there under the ride's, the crashes', the snare's or the kick's
strokes on the same channel at anything like the same density.

**What is not the hat.** Peaks that stand at the same frequency under *every* articulation,
hat and non-hat alike:

| frequency | where it appears | what it is |
|---|---|---|
| 50.0 Hz | all channels; −88.4 dB FS on Amb_R, −98.0 on Kdrum_front, −106 on Snare_top | **mains hum** (§0), not a mode |
| 52.1–53.8 Hz | closed, closed-shank, open, open-tip, semi-open, ride-shank, crash-left | **[inference]** the stand or the floor: it survives the hat being clamped shut, which no plate mode does |
| 94.8–97.5 Hz | the loudest low peak of open 18 (0 dB), semi-open 18 (0 dB), closed-shank 16 (0 dB) | the hat's own lowest strong mode — it changes level and decay with the articulation |
| 156.0 Hz | the loudest low peak of closed 24 | the closed pair's own lowest strong mode |
| 207–243 Hz | the loudest low peaks of the snare's and the kick's strokes, and of foot 06 | the drums' shells ringing in sympathy / the foot's own band |

**The decay test settles it.** `s11_low.py`'s last table fits each low peak in a 4 Hz band per
articulation. The 95 Hz group decays with T60 = 7.9 s under the open hat and **1.8 s under the
semi-open hat** (factor 4.4 of damping) and is not fittable at all under the closed hat; the
46–55 Hz group gives T60 = 19.3 s under the open-tip stroke and nothing under the closed one.
A peak whose decay changes by a factor of four when the pedal moves is the hat's; one that does
not change is the room's or the stand's.

**[inference]** For the model: nothing under ~90 Hz in these recordings belongs to the hi-hat
except through the stand, and the 70.3 Hz room mode found under the kick is not a hat target
either. The hat's own low structure starts at about **95 Hz** and is dense from there up.

---

## 11. Does the closed hat keep the open hat's partials?

`s13_closed_modes.py` → `out/s13_closed_modes.txt`. This is the question that decides whether
"closed" can be the open plates plus contact, so it is asked at **equal resolution** for every
articulation — a 150 ms Hann window, which is all the closed hat's file allows — early
(20–170 ms) and late (200–350 ms), on the close microphone. The smooth trend (a 120 Hz moving
average in dB) is removed from each spectrum, leaving the fine structure; two things are then
measured: its **contrast** (standard deviation in dB, with white noise of the same window
measured beside it) and its **match** to Hihat_open 18's fine structure (largest normalised
cross-correlation, searched over ±80 Hz of frequency shift).

Late window (200–350 ms), the decisive one:

| case | contrast 1–2 k / 2–4 k / 4–8 k / 8–16 k (dB) | match to open 18, 1–2 k | 2–4 k | 4–8 k | 8–16 k | best shift |
|---|---|---|---|---|---|---|
| white noise reference | 5.69 / 5.50 / 5.49 / 5.04 | — | — | — | — | — |
| **Hihat_open 17** (control) | 6.62 / 6.30 / 7.01 / 6.59 | **0.52** | **0.38** | **0.35** | **0.38** | −1.4 … −1.7 Hz |
| Hihat_open_tip 16 | 7.09 / 7.40 / 6.95 / 7.22 | 0.47 | 0.37 | 0.38 | 0.29 | +1.2 … +6.1 Hz |
| Hihat_semi_open 18 | 6.39 / 5.80 / 6.47 / 6.29 | 0.46 | 0.29 | 0.41 | 0.28 | −2.4 … +4.5 Hz |
| Hihat_closed 24 | 5.13 / 6.67 / 6.07 / 6.61 | 0.15 | 0.14 | 0.20 | 0.09 | +40 / −75 / −11 / −7 Hz |
| Hihat_closed_shank 16 | 4.99 / 5.60 / 5.12 / 5.45 | 0.19 | 0.15 | 0.15 | 0.08 | −66 / +30 / −67 / +12 Hz |
| Hihat_foot 06 | 5.87 / 6.02 / 6.18 / 5.60 | 0.18 | 0.08 | 0.09 | 0.06 | +62 / +50 / −2 / −30 Hz |

**The control is the key number.** Two *different open strokes* match each other only
0.35–0.52: at 150 ms resolution each analysis bin holds two to four partials and the stroke's
own aim changes which are excited, so 0.4–0.5 is the ceiling any pair can reach.

- **The semi-open hat is the open hat's modes plus damping.** It matches the open hat
  0.28–0.46 — as well as another open stroke does — at a frequency shift of **at most 4.5 Hz
  and usually under 2.5 Hz** (under 3 cents at 2 kHz). Its damping is the only difference:
  D30 at 4 kHz 1.78 s against the open hat's 7.80 s, a damping factor of **4.4**; at 95 Hz the
  single-partial fit gives 1.8 s against 7.9 s, the same factor.
- **The closed hat does not.** It matches 0.09–0.20, half the control's value, and the shift
  at which it matches best wanders from −75 to +40 Hz with no consistency — i.e. there is no
  alignment to find. Its contrast (4.99–6.67 dB) is at or below the white-noise reference in
  three of four octaves.
- **The closed shank and the foot are the same story**, the foot the most noise-like of all.

**Caveat, stated plainly.** A 150 ms window resolves about 9.6 Hz (Hann half-power). The
closed hat's own modal bandwidth is σ/π = 8.8 Hz at its measured D30 of 0.26 s, and its partial
spacing (if it had the open hat's) would be 4–6 Hz below 500 Hz and 10–30 Hz above 1 kHz. So
below ~1 kHz the closed hat's modes **must** overlap into a continuum whatever they are, and
the measurement cannot say otherwise. Above 2 kHz, where spacing would exceed bandwidth, the
test is valid and the answer is still no.

**[inference]** Closing the hat does not damp the free plates' modes — it replaces them.
Two plates pressed together are one structure with its own modes, and the closed hat's sound is
that structure's, heavily damped, not the open plates' set attenuated. For the model: the
**semi-open** articulation can be the open plates plus a damping term (×4.4 at 4 kHz, ×4.4 at
95 Hz), but the **closed** articulation needs its own mode set — or, more cheaply and equally
defensibly given §6, a shaped noise burst with the right third-octave envelope and decay,
since nothing in the closed hat's statistics is distinguishable from decaying band noise.

---

## 12. The open hat's partials -- the modes of two free plates

`mp.py` + `s06_partials.py` -> `partials-Hihat_open.json`, `partials-Hihat_open_tip.json`,
`partials-Hihat_semi_open.json`, `out/s06_*.txt`, `out/s18_partsum.txt`.

### 12.1 Method, and what it is worth

Two stages, because one tool cannot do both jobs:

1. **ESPRIT proposes frequencies.** The signal is band-passed into 200 Hz sub-bands (step
   150 Hz, 24 Hz guard at each end so the kept interiors are contiguous), heterodyned to
   baseband and decimated to 501 Hz; ESPRIT takes 60 poles from each of three segments of the
   decay (0.30 + 2 s, 1.20 + 2 s, 0.30 + 4 s). This is `ident_low2.py`'s approach moved up in
   frequency and made narrow-band.
2. **Each proposed frequency is then tracked alone.** The signal is heterodyned at exactly that
   frequency and a Hann-windowed DFT is slid over it (1 s window, 50 ms hop); the frequency is
   refined from the phase slope (a 1 Hz error costs 1.5 dB of level and lets a neighbour in),
   and the decay is the slope of 20 log |A|, which for an exponential is exact whatever the
   decay rate (the window's own bias on the *level* is divided out analytically).

**Why not ESPRIT's own damping and amplitude.** The self-test (`out/s06_selftest.txt`: 108
synthetic partials, 40 per kHz, -70 dB noise) settles it. ESPRIT alone: frequencies good to
about 10 cents but T60 wrong by -70 % to +190 % and levels by up to 47 dB, because with a model
order larger than the number of partials present a mode is split between two poles. With the
DFT tracking added, 72 of 108 partials were found and **the ones found are exact**: median
error **0.0 cents, 0.0 % in T60, 0.0 dB in level** (p90 0.0 cents, 0.2 %, 0.0 dB; worst
2.6 cents, 4.7 %, 9.1 dB), with 1-13 spurious. So **recall about two thirds, and what is
reported is right.** On that synthetic material the single-exponential fit's rms error was
**0.01 dB** -- the number to compare the real hat's 4.6 dB against (section 12.4).

What the method cannot see: a partial that does not stay 3 dB over its band's floor for the
whole 0.75-4.95 s fit window is dropped (204-402 of about 900 candidates per take), which
biases the surviving set towards the long and the loud.

### 12.2 How many, and how dense

Open hat, close microphone, partials kept per take to 3.3 kHz: **459 (take 06), 615 (11), 672
(14)** -- about 140-200 per kHz averaged over the range, and 352 to 1500 Hz on take 18, i.e.
158-300 per kHz where the measurement is strongest (section 12.7). On OH_L (noisier, so
fewer clear the floor gate): 158 (take 06), 317 (take 14). Density per band, OH_L, take 14 --
the only run that reaches 3.3 kHz:

| band Hz | 80-200 | 200-300 | 300-400 | 400-500 | 500-700 | 700-1000 | 1000-1300 | 1300-1700 | 1700-2100 | 2100-2500 | 2500-2900 | 2900-3300 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| partials per kHz | 42 | 160 | 220 | 150 | 150 | 180 | 123 | 55 | 95 | 82 | 65 | 42 |
| median spacing, Hz | 3.2 | 2.5 | 2.9 | 3.6 | 4.0 | 3.5 | 4.8 | 9.3 | 4.4 | 4.2 | 8.2 | 14.3 |
| median T60, s | 18.3 | 10.2 | 9.2 | 9.0 | 10.3 | 9.6 | 10.4 | 10.4 | 10.6 | 9.0 | 9.7 | 9.5 |
| modal bandwidth sigma/pi, Hz | 0.12 | 0.22 | 0.24 | 0.25 | 0.21 | 0.23 | 0.21 | 0.21 | 0.21 | 0.25 | 0.23 | 0.23 |
| bandwidth / spacing | 0.04 | 0.09 | 0.08 | 0.07 | 0.05 | 0.07 | 0.04 | 0.02 | 0.05 | 0.06 | 0.03 | 0.02 |

**The partials never stop being resolvable for a physical reason.** The modal half-power
bandwidth sigma/pi = 6.9078/(pi T60) is **0.21-0.25 Hz** from 200 Hz to 3.3 kHz -- flat,
because T60 is flat -- while the spacing is 2.5-14 Hz. Bandwidth over spacing is **0.02-0.09
everywhere**: the modes are 10 to 50 times narrower than their spacing, so a long enough record
resolves them at any frequency in this range. What stops the measurement is the **record
length** (the 4.2 s fit window resolves 0.24 Hz, which is ample) and the **floor** -- above
3.3 kHz each partial's share of the energy falls while the floor rises. The falling count above
1.3 kHz in the table is the method's recall, not the hat's density.

**[inference] and the arithmetic.** A flat plate has a frequency-independent modal density
n = S/(2h) * sqrt(12 rho (1 - nu^2) / E) per Hz. For cymbal bronze (E about 100 GPa, rho about
8800 kg/m3, nu about 0.33) that root is 9.70e-4. Two 14-inch plates (S = 2 pi 0.1778^2 =
0.199 m2 -- **the size is a guess: DRSKit does not state it**) of thickness h give
0.199 * 9.70e-4 / (2h) per Hz, i.e. **64 modes per kHz at h = 1.5 mm, 80 at 1.2 mm, 96 at
1.0 mm**. The measured density -- 123-220 per kHz on OH_L and **158-300 per kHz on the close
microphone** (section 12.7) -- is **2 to 5 times** that. The excess is expected and is not a
measurement error: a cymbal is a shallow spherical shell, and below its ring frequency a
shell carries considerably more modes than the flat plate of the same area, and the taper
makes the edge thinner than any single h. A flat-plate model fitted to this density alone
would come out at h about 0.4-0.8 mm, far thinner than any Formula 602 Medium hi-hat really
is -- so **do not fit the thickness to the mode count on a flat-plate formula.**

### 12.3 Are they the same frequencies every time, and across articulations

Matching the partials of take 06 against those of take 14 on OH_L (90 partials matched within
1 Hz):

- **frequency: median difference 0.04 cents, 10th-90th -1.45 to +1.51 cents, worst 6.2 cents.**
  The open hat's partial frequencies are the *same* from stroke to stroke; a model may treat
  them as fixed numbers.
- **level: scattered by about +-10 dB.** After the overall level difference is removed the
  per-partial level difference has sd 8.4 dB (10th-90th -10.0 to +10.3). The
  single-exponential fit's own rms is 4.6 dB, so the true stroke-to-stroke scatter of one
  partial's excitation is of order **6-8 dB**. The *total* obeys a linear law (section 4) while
  each partial inside it is thrown about by 6-8 dB: that is the stick landing on a different
  spot each time. (Part of the median shift, +6.0 dB against the stroke's +13.4 dB, is a
  selection bias: the partials matched are those loud enough to be found in the *soft* take.)
- **late T60: the same.** Take 14's T60 over take 06's is median 1.11 (10th-90th 0.65-2.34)
  across the 0.75-4.95 s window -- no systematic change with level, which agrees with section
  3.2: the amplitude-dependent damping lives in the first 300 ms and is over by 1.5 s.
- over the takes, the spread of a cluster's frequency is **median 4.8 cents, p90 17 cents**
  (`out/s18_partsum.txt`).

### 12.4 Pairs and beats -- the plainest evidence in the report

Every tracked partial of the open hat **beats**:

| | open hat, OH_L take 14 | synthetic single exponentials (self-test) |
|---|---|---|
| single-exponential fit rms | **4.65 dB** (median of 317 partials) | **0.01 dB** |
| beat depth (max - min of the residual) | **21.2 dB** (median) | -- |
| beat rate | **0.47 Hz** median, 10th-90th 0.23-0.93 Hz | -- |

A 21 dB deep modulation means two components of nearly **equal** amplitude; a 0.2-0.9 Hz rate
means they are **0.2-0.9 Hz apart**. At 1 kHz that is 0.02-0.09 %, i.e. **0.3-1.5 cents**. The
tracking resolves 0.24 Hz at best over its 4.2 s window, so the rates pile up in the lowest
bins; the honest statement is *the splitting is of order 0.2-1 Hz, beat periods of 1-4 s*.
Spacings between *resolved* partials are quite different: only 10 % of partials have a resolved
neighbour within 2 Hz, 32 % within 3 Hz, 53 % within 5 Hz.

**[inference]** Two populations, not one. (a) A splitting of 0.02-0.09 % is far too small for
two different cymbals -- a hi-hat's top plate is thinner than its bottom and their modes differ
by per cent, not hundredths of a per cent. It is the classic lifting of a *degenerate* (m >= 1)
mode pair of **one** plate by a slight asymmetry, and it is on essentially every partial.
(b) The 3-5 Hz resolved spacing is the two plates' dense sets interleaved. A model therefore
wants **every m >= 1 mode as a pair split by 0.02-0.09 %** -- which buys the 1-4 s beats and
the slow envelope wander that section 6 measured as the only non-noise statistic of the closed
hat -- and two plates whose parameters differ by a few per cent.

### 12.5 Do the partials glide inside a hard stroke? No, to within the method's reach

Two independent tests, both negative.

1. **ESPRIT on 0.35 s segments** at 0.02, 0.05, 0.10, 0.20, 0.40, 0.80, 1.60, 3.00, 4.50 s
   (`s06_partials.py glide`, `out/s06_glide_1850.txt`). On the hardest open stroke (take 18) in
   the 1750-1950 Hz band, the three partials found late are at **-4 to +5 cents** of their late
   frequency in every segment from 0.02 s on; the largest excursion of any is 10 cents. In the
   380-580 Hz band the scatter is larger (+-40 cents) but unsystematic, and there the partial
   spacing is 5-7 Hz = 20 cents, so a "shift" of 40 cents is the tracker picking the neighbour.
2. **Instantaneous frequency** from the phase slope of a 40 ms sliding DFT at 2 ms hop
   (`s17_glide2.py`, `out/s17_glide2.txt`). At 1853 Hz on take 18 (the hardest) the frequency
   reads +18, +32, +9, -12, +9, +35, -4, -9, -25, -1, -10, -9 cents at 25, 35, 50, 70, 100,
   150, 200, 300, 500, 1000, 2000, 3000 ms -- scatter with no drift. On take 06 (the softest,
   24 dB down) the same partial reads -5, -10, -23, -5, -5, -16, -15, +31, -4, -17, -9, -5
   cents: **the same scatter at a quarter of the amplitude**, which is what identifies the
   scatter as the measurement (a 40 ms window cannot separate partials 4 Hz apart, so its phase
   slope is the slope of a sum).

**There is no measurable pitch glide.** Upper bounds: **10 cents at 1.85 kHz over 0.02-4.5 s**
(the ESPRIT segments), 30 cents from the instantaneous-frequency test, 20-30 cents at
400-550 Hz where the density limits it. **[inference]** At these amplitudes (peak -8 dB FS at
the close microphone, i.e. a normally hard hi-hat stroke) the hi-hat's plates are not driven
into the geometric-nonlinearity regime that makes a gong or a big crash glide and shimmer. The
nonlinearity the hat *does* show is in its **damping** (section 3.3) and in the **contact**
(sections 4.3, 5), not in its stiffness. A model that adds a tension-modulation term to get a
glide would be adding something that is not in these recordings.

### 12.6 The semi-open hat has the same mode set, with the damping divided by four

Partial identification run on the semi-open hat as well (take 18, close microphone, to
1500 Hz, its own shorter windows because the honest part is only 2.26 s --
`partials-Hihat_semi_open.json`, 386 partials):

| band Hz | 80-200 | 200-300 | 300-500 | 500-700 | 700-1000 | 1000-1500 |
|---|---|---|---|---|---|---|
| partials per kHz | 183 | 200 | 275 | 275 | 267 | 252 |
| median spacing, Hz | 4.57 | 5.07 | 3.36 | 2.94 | 3.63 | 3.40 |
| median T60, s | 2.80 | 3.52 | 2.80 | 2.30 | 2.35 | 2.35 |
| modal bandwidth sigma/pi, Hz | 0.79 | 0.62 | 0.78 | 0.96 | 0.94 | 0.94 |
| bandwidth / spacing | 0.17 | 0.12 | 0.23 | 0.33 | 0.26 | 0.28 |

- **The density and the spacing are the open hat's** (123-220 per kHz, 2.5-4.8 Hz). The
  semi-open hat is the same plates with the same modes.
- **T60 is 2.3-3.5 s against the open hat's 9-10.5 s: a damping factor of 3.5-4.3**, which is
  the same **4.4** the third-octave D30 gives (section 3.1) and the same 4.4 the single 95 Hz
  partial gives (section 10) -- three independent routes to one number.
- **The beating is the same**: rate 1.14 Hz median (against 0.47 Hz on the open hat, as
  expected when the modal bandwidth is four times wider and the window is shorter), depth
  20.3 dB, single-exponential fit rms 4.78 dB.
- Its modes are still resolvable (bandwidth over spacing 0.12-0.33), which is why the match test
  of section 11 could find them and the closed hat's could not.

### 12.7 The close microphone, open against semi-open, like for like

Both on the close microphone, both take 18, both to 1500 Hz (`partials-Hihat_open.json`,
`partials-Hihat_semi_open.json`; the open hat 352 partials, the semi-open 386):

| band Hz | 80-200 | 200-300 | 300-500 | 500-700 | 700-1000 | 1000-1500 |
|---|---|---|---|---|---|---|
| open, partials per kHz | 158 | 300 | 235 | 265 | 270 | 210 |
| semi-open, partials per kHz | 183 | 200 | 275 | 275 | 267 | 252 |
| open, median spacing Hz | 3.25 | 2.66 | 3.05 | 3.29 | 2.99 | 3.29 |
| semi-open, median spacing Hz | 4.57 | 5.07 | 3.36 | 2.94 | 3.63 | 3.40 |
| open, median T60 s | 9.18 | 9.51 | 9.16 | 8.68 | 8.45 | 9.64 |
| semi-open, median T60 s | 2.80 | 3.52 | 2.80 | 2.30 | 2.35 | 2.35 |
| **T60 ratio open / semi-open** | **3.3** | **2.7** | **3.3** | **3.8** | **3.6** | **4.1** |

The densities agree within the measurement's own scatter and the T60 ratio is **2.7-4.1**
(against **4.4** from the third-octave D30 and **4.4** from the single 95 Hz partial; the
remaining difference is the shorter fit window the semi-open hat's 2.26 s forces, which
catches more of its faster early decay). On the close microphone the open hat shows
**158-300 partials per kHz with 2.7-3.3 Hz spacing** -- more than on OH_L, because the close
microphone's better signal-to-noise lets more of them clear the floor gate.

**Named partials** -- the twelve loudest of the open hat, take 18, close microphone, with the
level of the real partial extrapolated to t = 0 in dB re full scale (the whole list, with
every partial's fit quality, is in `partials-Hihat_open.json`):

| f, Hz | T60, s | level at t=0, dB FS | fit rms, dB | beat, Hz |
|---|---|---|---|---|
| 1302.55 | 9.10 | -51.2 | 3.14 | 0.47 |
| 812.14 | 5.48 | -54.0 | 3.69 | 0.70 |
| 374.46 | 6.60 | -54.8 | 4.16 | 0.70 |
| 385.35 | 6.58 | -54.8 | 4.55 | 0.47 |
| 561.82 | 14.46 | -55.9 | 3.37 | 0.47 |
| 733.24 | 6.28 | -56.3 | 4.40 | 0.70 |
| 893.87 | 7.04 | -56.9 | 4.69 | 0.47 |
| 388.57 | 7.91 | -57.2 | 3.15 | 0.70 |
| 897.66 | 6.45 | -57.5 | 5.97 | 0.47 |
| 1160.17 | 7.32 | -57.5 | 1.95 | 0.47 |
| 912.47 | 5.14 | -57.5 | 4.40 | 1.40 |
| 465.77 | 8.17 | -58.1 | 5.06 | 0.93 |

Note 374.46 and 385.35 Hz at the same level, and 893.87 / 897.66 / 912.47 Hz: the resolved
3-19 Hz neighbours of section 12.4, on top of each one's own 0.5-1.4 Hz beat.

### 12.8 What is missing from the partial identification, and how to finish it

Other sessions held this machine's CPU at 100 % for the last part of the work, and the runs
that identify partials take minutes to tens of minutes each. What is in hand: the open hat on
**OH_L** for takes 06 and 14 to 3.3 kHz, the open hat on the **close microphone** for take 18
to 1500 Hz, the semi-open hat on the close microphone for take 18 to 1500 Hz, and per-take
counts to 3.3 kHz on the close microphone for takes 06 (459), 11 (615) and 14 (672) which are
printed in the logs but whose lists were lost when a run was cut. What is missing: the open
hat's close-microphone list above 1500 Hz, a soft take on the close microphone, and the
open-tip articulation. To finish it (each `all` run now saves after every take, so it can be
resumed):

    python -I s06_partials.py all Hihat_open Hihat 06,11,14 3300
    python -I s06_partials.py all Hihat_open Hihat 18 3300
    python -I s06_partials.py all Hihat_open_tip Hihat 16,09 3300 0.75 4.0 1.0
    python -I s06_partials.py all Hihat_semi_open Hihat 11 3300 0.35 2.10 0.4
    python -I s18_partsum.py ; python -I s20_finalize.py

### 12.9 Two more results, one of them a warning about method

**Matching partial *lists* between articulations proves nothing at this density, and must not
be used.** The open hat's 336 listed partials (to 1.55 kHz) against the open-tip stroke's 328:
72 % agree within 5 cents, 86 % within 10, 95 % within 20. The control -- the same test after
shifting the whole open-hat list by 21 cents, which destroys any real correspondence -- gives
**69 %, 82 %, 93 %**. The agreement is **at chance**, because a 3 Hz spacing is 10-30 cents
wide and any frequency finds a neighbour. The same holds against the semi-open hat (77/92/97 %
against a control of 76/90/98 %). Only the spectral-correlation test of section 11, which
compares the *pattern* rather than matching nearest neighbours, can answer whether two
articulations share a mode set -- and it does (semi-open yes, closed no).

**The modes do not radiate alike to the two microphones.** For the 149 partials found on both
the close microphone and OH_L, OH_L is **12.3 dB down at the median, with a 10th-90th spread of
-20.2 to -2.2 dB** -- against a broadband channel difference of only 9.3 dB (section 1). A
single gain per microphone, which the judging method asks for, is therefore right for the
*band* levels and wrong by up to +-9 dB for any *individual* mode: each mode has its own
directivity. **[inference]** A model that renders one plate displacement and then applies a
microphone gain will get the third-octave cells right and the fine structure of the stereo
image wrong; getting that right needs per-mode radiation, which is a long way past what these
targets require.

---

## 13. What the numbers say a model needs

All of this section is **[inference]** from the measurements above; the numbers it leans on are
measured and are named.

### 13.1 Geometry and modes

- **Two plates, each with a dense mode set, and every m >= 1 mode as a split pair.** Measured:
  158-300 partials per kHz below 1.5 kHz on the open hat (close microphone), spacing
  2.7-3.3 Hz, frequencies
  repeatable to +-1.5 cents stroke to stroke, and essentially every partial beating at
  0.2-0.9 Hz with 21 dB depth (sections 12.2-12.4).
- **How many modes to what frequency.** The hat's own low structure starts near **95 Hz**
  (section 10); below that the recordings carry the stand, the room and the mains, not the hat.
  To reach 16 kHz at the measured density a full modal model would need of the order of
  **3 000-5 000 modes** (158-300 per kHz measured to 1.5 kHz on the close microphone, and a
  flat plate's density is constant with frequency, so at least that many per kHz above it).
  That is the cost of the open hat and of nothing else: the
  closed hat is 0.2-0.5 s long and statistically noise (sections 6, 11), the chick 0.1-0.3 s.
  **A practical split: a modal set for the open and semi-open articulations up to about 4-6 kHz
  (roughly 1 000-1 800 modes) with a filtered-noise or waveguide-mesh residual above it, and
  shaped noise for the closed hat and the chick.**
- **Do not fit the plate's thickness to the mode count on a flat-plate formula.** The measured
  density is 1.5-3x the flat-plate prediction for two 14-inch 1.5 mm plates, because a cymbal
  is a shallow tapered shell (section 12.2). Fitting a flat plate to the density gives
  h ~ 0.7-1.0 mm, which is wrong.
- **The decay law.** T60 is **flat with frequency** on the open hat: 9-10.5 s from 200 Hz to
  3.3 kHz, modal bandwidth 0.21-0.25 Hz throughout (section 12.2); in third-octave terms D30
  falls gently from 7-9 s at 0.4-2.5 kHz to 5.6 s at 16 kHz (section 3.1). So the damping is
  **nearly frequency-independent below 3 kHz** and rises slowly above, which is radiation and
  air damping, not internal loss rising as f^2. A model's damping law must be close to
  constant-T60, not constant-Q.

### 13.2 The pedal and contact between the plates

- **Three distinct regimes, not one damping parameter.** Measured D30 at 4 kHz: open 7.8 s,
  semi-open 1.78 s, closed 0.33 s, foot 0.15 s -- factors of about 4.4 and 5.4 between
  neighbouring states (sections 3.1, 11).
- **Semi-open = open plus damping.** Its fine structure matches the open hat's as well as
  another open stroke does, at a shift under 4.5 Hz (section 11). So the semi-open articulation
  can be the same mode set with the damping multiplied by about **4.4** (and by 4.4 at 95 Hz
  too, measured on a single partial).
- **Closed is not open plus damping.** Its fine structure matches the open hat's only half as
  well as the control, with no consistent frequency shift (section 11). Two plates pressed
  together are a different structure. Given section 6 -- the closed hat's body is statistically
  decaying band-limited noise -- the cheap and defensible route is **a shaped noise burst with
  the measured third-octave envelope (section 2 and `targets-Hihat_closed.json`) and the
  measured decay (0.16-0.5 s, section 3.1)**, not a second modal set.
- **No collisions resolved in time are needed.** Crest factor 8.9-10.8 dB in 20 ms pieces (at
  or below Gaussian noise's 11.3 dB), kurtosis below the decaying-noise reference, event rate
  0.4-2.7x the reference's (section 6). Clatter would show and does not.
- **Contact damping falls as the stroke hardens.** The closed hat and the closed shank ring
  **1.7x longer** when struck harder (+0.003 to +0.008 s/dB), the semi-open up to 1.4x in the
  top bands, while the open hat -- the only state with no contact -- goes the other way
  (section 3.3). So the contact damping term must be a **decreasing** function of the stroke's
  amplitude: the impact unseats the plates for longer.

### 13.3 The stick

- **Two contacts, tip and shank.** The tip tilts the first 3 ms up by 1.5-2.2 dB/octave more
  than the shank at the same place on the ladder, has the narrower envelope lobe (113-159 us
  against 159-204 us) and the faster rise (136 us against 227-249 us) -- a small stiff contact
  against a large soft one (section 5).
- **Contact time about 60-125 us**, from the corner of the first 3 ms spectrum, falling as the
  stroke hardens (8 kHz on the softest closed take, 16 kHz on the hardest). The envelope lobe
  (90-340 us) is an upper bound that includes the plate's answer; trust the spectral corner.
- **The shank keeps acting for tens of milliseconds.** Shank articulations peak in their
  2-16 kHz bands 15-49 ms after the contact and the chick at 30-39 ms, while tip articulations
  peak within 2-8 ms (section 5a). One impulse per stroke reproduces the tip and misses the
  shank.
- **The force pulse shortens with velocity but the plate stays linear in level.** The open and
  semi-open hats grow 0.84-1.33 dB per dB in every band over a 20-24 dB span (section 4.1).
  **No pitch glide: 10 cents at 1.85 kHz over 0.02-4.5 s** (section 12.5). A tension-modulation
  or large-deflection term would be adding something not in these recordings.

### 13.4 The chick

A model of the foot articulation needs, beyond closing the plates: the **pre-knock** of the
mechanism (300-1000 Hz, beginning about 2 ms before the plates meet, 20-35 dB over the floor on
the far microphones and absent from the close one, section 7); a **falling** first-3 ms tilt
(-3.2 to -3.9 dB/octave, where every stick stroke rises); the shortest decay of the set
(D30 0.10-0.28 s); and a growth law weighted to the **low** end (+18 dB at 39 Hz, +3.8 dB at
4 kHz over its 10.4 dB span) -- harder pedal, darker chick.

### 13.5 What must vary from stroke to stroke, and by how much

| quantity | measured variation | where |
|---|---|---|
| third-octave spectrum of the first 200 ms, level equalised | **1.3-2.4 dB rms**, never over 4.4 dB | section 8 |
| one partial's excitation | **6-8 dB** (sd 8.4 dB measured, 4.6 dB of it the fit) | section 12.3 |
| partial frequencies | **+-1.5 cents** -- essentially fixed | section 12.3 |
| closed-hat decay | D30 at 4 kHz **1.8x between neighbouring takes of the same loudness**, 0.19-0.53 s over the ladder | sections 3.1, 8 |
| level against the take number | monotone in energy (1-2 reversals of <= 1.3 dB per ladder), **not** in peak (up to 8 reversals, worst 6.0 dB) | section 1 |

So: fixed frequencies, strongly randomised per-mode excitation, a randomised contact damping
(the closed hat's three-fold decay scatter), and a velocity axis linear in dB over 24 dB.

### 13.6 What I could not determine

- **The plates' sizes, thicknesses and the bell's size.** DRSKit does not state them and no
  measurement here separates area from thickness: only the product that sets the modal density,
  and that is confounded by the shell curvature (section 12.2).
- **The close microphone's distance and axis.** Only its proximity effect is visible (6-22 dB
  of low boost in the first 20 ms, section 9).
- **The absolute pedal pressure of each "closed" take.** The three-fold decay scatter says it
  moved; nothing in the recordings says to what.
- **Partials above 3.3 kHz.** The floor and the method's recall stop the identification there;
  the third-octave targets (section 2) carry the levels to 16 kHz but not the modes.
- **Whether the closed hat has a modal structure below 1 kHz.** Its own modal bandwidth
  (8.8 Hz) exceeds the spacing the open hat has there (4-6 Hz), so no measurement at any
  resolution can separate modes from a continuum in that range (section 11).
- **Anything that needs a second hi-hat.** Every number here is one instrument in one room with
  one player; the room's contribution is quantified (section 9) but not removed.

---

## 14. The files

In `F:/projects/cantus-work/tympanum-r43/cymbals/hihat-data/`.

**Targets** -- `targets-<articulation>.json`, six files, one per articulation:
`cells[take][channel][stretch][band]` = the level in dB FS of that third octave in that
stretch, for **all** takes, the five channels Hihat / OH_L / OH_R / Amb_L / Amb_R, the 27
third-octave centres in `third_octave_centres_hz`, the twelve stretches in `stretches_ms`
(the seven judged ones in `judged_stretches_ms`); `null` where the stretch does not exist.
`ladder[take][channel]` carries peak_db, e50_db, e200_db, etot_db, honest_ms, file_ms,
fade_ms and `stretch_end_ms` (the realised end of each stretch -- a fit must use the same
window).

**Envelopes** -- `envelopes-<articulation>.npz`, six files. Keys `<take>/<channel>/env5`
(27 x N, dB FS, a 10 ms rms at a 5 ms hop, frame i covering [5i, 5i+10) ms after the file's
first sample, to 1 s) and `<take>/<channel>/env50` (a 50 ms rms at a 50 ms hop from 1000 ms);
NaN past the honest end. Also `cs`, `takes`, `channels` and the hop/window metadata.

**Partials** -- `partials-<articulation>.json`. For the open, open-tip and semi-open hats:
a top-level `partials` list (frequency, T60, T60 early/late, the level at t = 0 in dB FS per
microphone at the soft/middle/hard take it was seen in, how many takes, the frequency spread
in cents, the beat rate and depth, and the single-exponential fit's rms), plus one block per
channel with `per_take` (every partial of every take) and `clusters`. For the closed, closed-
shank and foot articulations: an empty list and the arithmetic that says no partial is
resolvable.

**Also**: `out/floor.json` (the noise floor per third octave per channel),
`out/decay2-<articulation>.json` (D20/D30/D60, the fixed-window slopes, the two-slope fit,
the peak time, the usable range -- per take, channel and band),
`out/contact.json`, `out/fine.json`, `out/peaktime.json`, `out/low.json`,
`out/mics_var.json`, `out/fades.json`, `out/tables.md` (the generated tables T1-T6) and the
printed output of every script in `out/*.txt`.

**Scripts**, in the order they were written: `hh.py` (conventions, the fade, the cells),
`mp.py` (ESPRIT in decimated sub-bands and the sliding-DFT partial tracker),
`s00_survey.py`, `s01_fade.py`, `s01b_fade_fit.py`, `s01c_fade_shape.py`,
`s02_head_floor.py`, `s03_targets.py`, `s04_env_decay.py`, `s05_decay.py`,
`s06_partials.py` (`selftest` / `one` / `all` / `glide` / `diag`), `s07_linearity.py`,
`s08_contact.py`, `s09_fine.py`, `s10_mics_var.py`, `s11_low.py`, `s12_foot.py`,
`s13_closed_modes.py`, `s14_summary.py`, `s15_tables.py`, `s16_prefoot.py`,
`s17_glide2.py`, `s18_partsum.py`, `s19_peaktime.py`, `s20_finalize.py`, the `run_rest*.sh`
sequences, and the small `append*.py` / `fix*.py` / `reorder.py` that assembled this report.

**Start with** `python -I s06_partials.py selftest` if you intend to trust the partial
numbers: it is the only check that says what the identification is worth.
