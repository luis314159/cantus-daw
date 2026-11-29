# Vestigium — the drum clone

**The synthesis design, round 43.** Spine: `design-exact`. Grafted: `design-kit`'s crossover
and strength law, `design-physical`'s families and driven noise. Written for the builder: it
should need nothing else.

Marks: **[E]**, **[K]**, **[P]** = measured by design-exact / -kit / -physical this session
(their scripts and `.out` files are beside their designs). **[J]** = measured by me, the judge,
in `check_elow.py` beside this file. **[S]**, **[A]**, **[L]**, **[Pr]** = the science,
analysis-assets, measured-lessons and products reports. **[C]** = read in the worktree, with
file:line. Everything else is design.

---

## 0. The three numbers that decide the architecture, and the one that decides the round

| | measured | where |
|---|---|---|
| The drum's own next stroke, gain-matched, 0–3 dB apart — **the floor any clone must beat** | kick **2.78**, snare **2.19**, tom1 **2.70**, closed hat **6.15 dB** | [E] `why.out` §3 |
| The clone with the first 40 ms and the low band kept verbatim, against the hit it was made from | **0.99 dB** judge, **28.6 dB** SNR over 50 ms, **18.4 dB** whole-hit, attack **bit-exact**, **6.3 kB** | [E] `exact.out`, 6 strokes |
| The same architecture's parametric rung — *the free three-layer fit* | **4.37 dB** | [E] `exact.out` |
| **A 1-second low-band exactness window on a real groove is, for the median hit, 71.7 % other hits** (worst 98.5 %); a 40 ms full-band window is **0.0 % on every one of 23 pairs** | 71.7 % / 0.0 % | **[J]** `check_elow.py` |

Read together:

1. **Only the kept attack clears the bar.** The free fit scores 4.37 dB — *worse than a
   different stroke of the same drum*. That is the rung the owner rejected twice ("un
   desastre", "suena horroroso" [L]), and round 40 proved the point from the other side: a
   magnitude-only resynthesis of a recorded hit, with **zero fitting error** under an oracle,
   was still told apart **16/16** on a snare [L]. No gate at 3–4 dB is defensible. The clone
   must be **2.2–2.8× tighter to its source than the drum is to itself**, and the only rung
   that reaches it keeps the strike.
2. **Exactness is cheap, and cheap in the right places.** 40 ms of residual at full rate buys
   the whole attack to the bit for 3.8 kB; the residual *below* 200–400 Hz, decimated, takes
   the judge from 2.46 to 0.99 dB for ~2 kB [E].
3. **But the low-band window must stop at the next onset.** This is my own measurement and it
   is the single correction this synthesis makes to its own spine. `design-exact` reports Fit
   1.67 dB on hits cut from the recorded groove and reads it as proof the design holds there
   [E] — but **Fit compares the clone against the same contaminated window it was cut from, so
   on a groove it is circular**. Measured properly: on `ritmo-figura-grabado.wav` the gaps are
   154/312/625 ms (min/median/max), so a 1 s window spans a **median of 3 later onsets, up to
   5**, and 71.7 % of its sub-200 Hz energy arrives after the next onset. Stored and replayed,
   that pad plays the next three hits of the groove inside every note. The 40 ms full-band
   window has this problem **on no hit at all**. [J]
4. **So the exactness layer's extent is a measurement, not a constant** (§4.5). On a clean
   one-shot it reaches 1 s and the clone scores 0.99 dB. On a groove hit it stops at the next
   onset and the modelled layers take over below `f_lo`, which is exactly `design-kit`'s
   crossover rule arrived at from the other end — and its cleanliness census says the same
   thing about the 40 ms *before* an onset: contamination is a low-frequency phenomenon
   (median −5.9 dB at 30–120 Hz, worst **+3.2 dB**, i.e. louder than the new hit; but above
   400 Hz **all 25 hits** are clean to −21 dB or better) [K].

**The number that decides the round, and nobody has it: nobody has listened to anything.**
All three designs made the same first experiment their R1, and they are right. §10 E1.

---

## 1. The user's flow

The unit is one instrument on a track, in the picker under **Drums** and **Samplers**. Three
views on the shared frame: **Pads**, **Pad**, **Matrix**. One job, *Clone*, with named stages,
progress and **Stop**. Every result lands as one `Command::Batch` — one undo step. Nothing
changes until the analysis is done (freeze's rule: **analyse first, change after**, so Stop
leaves the project exactly as it was [A]).

### (a) One recorded hit → a playable drum (delivery 1)

1. Drop a `.wav` on a pad, or on the **Source** strip, or the browser's *Clone this drum*, or
   the agent's `clone_drum`. The card that owns the drop reads `raw.dropped_files` and
   **clears it**, so the arrangement does not import the same file as a clip (the
   Comparatio/Slicer pattern [A]). **0 s**
2. Stages: *reading* → *onset* → *modal fit* → *bands* → *vestigium* → *measuring*. Target
   **under 0.3 s** (Python prototype 0.17–0.66 s a hit [S], and the Rust path has no SVD, §3.5).
3. The pad lights with its class guessed from its spectrum (editable), the key it answers, and
   three chips: **Fit 0.9 dB**, **Kept 40 ms full band + 1.0 s under 200 Hz · 6.3 kB**,
   **Clean −30 dB**.
4. **A/B** in the header swaps the clone for the file, gain-matched, same key, one keystroke.
   This is the gate the owner judges.

With one hit there is no strength ladder: the pad says **Strength: the class law, honest
−6…+3 dB** and means it. Playing outside that range turns the meter amber and the readout
says **extrapolated** — measured, because one real stroke gain-matched to another costs
3.6/2.9/3.8 dB at 3–6 dB away and 8.2/5.9/9.4 dB at 18–21 dB away [E].

### (b) One drum's track → the drum with its dynamics (delivery 2)

Drop a whole snare track or drag a clip onto the unit. *finding hits* → *grouping* → *ladder*.
A 30 s take: **3–8 s**, with progress and Stop. The **ladder** appears: every found stroke by
strength, kept ones filled, refused ones hollow with the reason under each (*too close to its
neighbour*, *below the take's floor*, *a ghost: a strength reading only*). The card reads
**learnt from 7 strokes · honest −19…+3 dB** and the pad answers velocity across exactly that
range.

### (c) A groove, a break, a drum bus → the whole kit and the part (delivery 3)

Drop the two-bar groove. *finding hits* → *grouping into drums* → *separating* → *cloning* →
*the part*. 10 s of audio: **15–40 s**. The owner gets **a kit on the pads**, one clone a drum
from C1 up, each with its own ladder and its own named output (so *Split to strips* puts the
kit in the mixer the way FL's pads are, which the owner asked for in round 39 [L]) — **and the
performance on a lane beside it**, the transcription the detection already computed, so the
recording plays back from the model. Nobody ships both [Pr].

Each pad carries three numbers that are **different** numbers:

- **Fit** — the clone against the window it was cut from. 1.67 dB on this file [E].
- **Alone** — how much of that window is this drum, from the separation's mask energy.
- **Clean** — the energy in the 40 ms *before* the onset against the hit's own first 40 ms,
  broadband and per band [K]. This is the number that sets the exactness extent (§4.5) and the
  number that tells the user what his pad is carrying in.

A pad at Fit 1 dB, Alone 60 %, Clean −6 dB says in words: *this hit arrives with others; the
clone holds them below 400 Hz and models them above.*

### (d) A full mix → a kit (delivery 5)

The drums stem first through the shipped HT-Demucs path (`separate_args` + `MlService::start`,
drums SDR 10.05 dB on MUSDB18-HQ, 65 s for 3 minutes [A]), then (c). Without it NMFD's kick
SDR collapses from 7.2 to **0.87 dB** under a 0 dB bed [S], so a kick asked for straight from a
mix is **refused**, in a sentence, with the button that separates first.

### Every control, with its unit

Per clone (a pad). The source is the departure, so every default is *as recorded*.

| key | label | unit | range | default |
|---|---|---|---|---|
| `p{n}.exact` | Exactness | % | 0…100 | **100** |
| `p{n}.tune` | Tune | st | −24…+24 | 0 |
| `p{n}.fine` | Fine | ct | −100…+100 | 0 |
| `p{n}.decay` | Ring | × | 0.25…4.0 | 1.0 |
| `p{n}.decay.tilt` | Ring tilt | dB/oct | −12…+12 | 0 |
| `p{n}.strike` | Strike | % centre→rim | 0…100 | as measured |
| `p{n}.attack` | Strike level | dB | −24…+12 | 0 |
| `p{n}.body` | Body | dB | −24…+12 | 0 |
| `p{n}.air` | Air | dB | −24…+12 | 0 |
| `p{n}.colour` | Colour | dB/oct | −9…+9 | 0 |
| `p{n}.partials` | Partials | dB | −48…+12 | 0 |
| `p{n}.bands` | Bands | dB | −48…+12 | 0 |
| `p{n}.room` | Room | % | 0…200 | 100 |
| `p{n}.tail` | Room tail | % | 0…100 | 100 |
| `p{n}.vary` | Variation | % | 0…200 | **0** on one stroke, **100** when takes were found |
| `p{n}.vel` | Strength law | % | 0…200 | 100 |
| `p{n}.level` | Level | dB | −48…+12 | 0 |
| `p{n}.pan` | Pan | % L/R | −100…+100 | 0 |
| `p{n}.choke` | Choke | ms | 0…2000 | 0 (plates 120) |
| `p{n}.mute` | Mute | 0/1 | — | 0 |
| `seed` | Seed | — | 0…9999 (stepped) | 0 |
| `voices` | Voices | — | 1…64 (stepped) | 32 |
| `gain` | Output | dB | −48…+12 | 0 | the house rule [A] |
| `o{n}.*` | the pad's output strip | ADR 0123's keys | | |

**`SET_KEYS`** (set, never automated, because they load a file or re-fit off the audio thread
[A]): `clone`, `src.path`, `src.bytes`, `src.sha256`, `p{n}.name`, `p{n}.key`, `p{n}.class`,
`p{n}.flo`, `p{n}.extent`, `p{n}.rung`, `p{n}.family{k}`, `sens`, `groups`, `tail.max`,
`strike.mode`. Everything else is automatable, MIDI-learnable and modulatable with no extra
work [A].

**Read-only, written by the analysis** (shown on the honesty card and in the exported model):
`fit.p{n}`, `alone.p{n}`, `clean.p{n}`, `explained.p{n}`, `strokes.p{n}`, `honest.lo.p{n}`,
`honest.hi.p{n}`, `kept.ms.p{n}`, `kept.hz.p{n}`, `kept.bytes.p{n}`.

---

## 2. Why it is better

The products report's five openings [Pr]. Four taken, one replaced by something provable.

| opening | taken? | how |
|---|---|---|
| **1. A whole kit from one recording, as models** | **taken** (D3) | one pass, one pad a drum, no slice in any pad. Loop2Kit returns slices with the rest of the mix baked in; the separators return stems; Backbone is one sound per instance ("kit building requires multiple instances" — SOS); Kit DNA and XO assemble from a library you already own. |
| **2. Dynamics learnt across the hits of the same drum** | **taken, and the regimes separated** (D2) | nobody does it at all. Two measurements that look contradictory are not: with **one** anchor a fitted law earns **+0.02 dB** over a plain gain change [E], because the dominant error is that you do not have the stroke (mean 8.87 dB [E]); with **four** anchors a law shrunk to a class prior earns **0.1–0.5 dB** over rescaling the nearest hit, on membranes [K]. So: **the ladder of strokes actually found is the architecture, the shrunk law is the interpolator between and just beyond its rungs, and the printed honest range is what replaces a guess.** §4.6. |
| **3. Variation generated, not round-robin** | **taken** (D4) | drawn on causes — which rung, a seeded landing tilt, the vestigium's own ±0.3 ms offset, the choice among stored takes — bounded by the kit's own measured take-to-take spread (1.0–2.9 dB firm, 2.2–7.7 dB softest [K/L]) and seeded from the piece's stroke count. Model 5 drew on the *outputs* and gave a hi-hat 7–8 dB of scatter against 1.1–1.6 recorded [L]. This design never touches a phase. |
| **4. The performance with the kit** | **taken** (D3) | the detection computes it anyway. Replacers emit MIDI but trigger *your* library; slicers keep the groove only as pads. |
| **5. "No sample of your source is in the output"** | **declined, and replaced** | this design makes that claim false *on purpose*: the first 40 ms **are** the source, because that is the only rung the owner's ear can be expected to accept (§0.1). What it claims instead is the thing it can prove, per pad, on the face and inside the exported model: **Fit dB · Alone % · Clean dB · Explained % · kept ms and Hz and bytes · strokes · honest range**. No vendor in this field publishes any quality measurement at all; SOS has to judge nulling by ear ("certainly didn't null with the original") [Pr]. And `Exactness 0 %` gives the sample-free model with its cost printed beside it (4.37 vs 0.99 dB [E]) so the user chooses with numbers. |

Beyond the five, three more the field leaves open:

- **Each partial is named.** `design-physical`'s stage: every mode matched against `j_mn/j₀₁`,
  the split (1,1) twins recorded, and anything whose decay exceeds the damping law by 12 dB of
  τ or that sits below the fundamental marked **foreign** and moved to a **Room** layer with
  its own fader. Measured: the kick's eight strongest modes match a membrane within 0.4–4.1 %
  (one at 11.4 %), tom 1 within 1.5–2.1 %, and tom 1's 130.5/136.0/149.2 Hz are real split
  twins [P]. This is the stage that **structurally prevents model 5's own recorded disease** —
  its kick table held the toms' fundamentals at 61–65, 76, 121.7, 179, 213 Hz and the room's
  70.3 Hz *as the kick* [L]. Nothing in the field names a partial.
- **The honesty is in the paint.** `design-kit`'s convention, adopted whole: **amber = taken
  from your recording, cyan = made by the model**, everywhere in the unit. A pad's strike bar
  is amber as far as the kept span reaches and cyan after it.
- **Portable, diffable models with the measurement inside.** Drumclone has no presets at all,
  ReMuse none, Neural Drumkit's are "Soon" [Pr].

**Not claimed, and must not be.** We are not better at separation than SpectraLayers or
Remix:Drums; separation is a front end and the unit reports its own uncertainty instead of
competing. We do not beat ReMuse:KIT at multi-mic de-bleed — measured why: during a snare
stroke the *hi-hat* mic stands only 2.6 dB below the snare's own top mic and the overheads
3.2 dB [L]. We do not clone a cymbal as a drum (§4.7).

Against Drumclone specifically: a stalled v0.6.2 free VST3 beta, one model tuned for kicks,
"soft spectral masks … then resynthesis with sine and band-passed noise oscillators", one hit
per pass with two markers nudged by hand ("you can't actually select something here by clicking
and dragging"), out comes one sample — no MIDI, no velocity, no pads, no kit, no presets, no
batch, and no licence text at all (`raredsp.com/terms` is 404) [Pr]. Its layer set is a subset
of the three-layer decomposition; its workflow is where we beat it outright; its silence on
quality is where we beat the whole field.

---

## 3. The analysis

Six stages. Each a pure function in `cantus_dsp` (MPL, `cantus_dsp::math` only, deterministic,
no allocation after construction), off the audio thread, cancellable between blocks, with a
named localised progress stage. **No `cantus-ml` job for the core path** — there is no model in
it; only the full-mix front end calls the `separate` job that already exists [A]. That is a real
simplification against analysis-assets' GAP 8.

### 3.1 Find the hit

- **One-shot:** the 3 %-of-peak rule on the broadband envelope, cut 0.5 ms before [S].
- **A loop:** band-wise spectral flux — 6 bands (30–120, 120–400, 400–1200, 1200–4000,
  4000–10000, 10000–23000 Hz), window 1024, hop 120 (2.5 ms), SuperFlux with a 3-bin frequency
  maximum filter, adaptive median threshold over ±50 frames, peaks per band unioned, then a
  **consensus rule: an instant is kept when `need` bands agree within 15 ms.** `need = 2` is the
  default: 100 % recall *including every ghost* at 30.6 % precision, where `need = 1` gives
  11–15 % precision and `need = 3` loses 40 % of the ghosts [S]. Detect generously; 3.3 and 3.4
  reject. Measured on the house file: 28 / **25** / 20 instants at `need` 1 / 2 / 3 [K].
- **Then refine backwards.** The steepest rise of a 0.2 ms envelope in dB, searched *backwards*
  20 ms from the flux peak. The forward refinement latches onto the previous sound's decay and is
  **6.1–7.2 ms** off [S]; the backwards form is the fix and is **unmeasured** (§10 E4b). The gate
  must be the timing, not the judge, because a 2 ms delay costs the judge only 0.3–1.1 dB [S].

**Where it fails and what it says.** On the real groove the detector returns 154–183 instants at
full recall [S]. The face draws every instant as a tick on the waveform and lets the owner add,
move and delete them — the opposite of two hand-nudged markers. A tick is a parameter, so each
edit is one undo step and the clone re-fits.

### 3.2 Separate, only if the hit is not alone

- **Isolated one-shot:** nothing. Every §0 row-2 number was measured without separation.
- **A drum bus or loop:** supervised NMFD. 32-frame templates (window 1024, hop 256) taken from
  the **cleanest** hit of each group, 30 multiplicative KL iterations, per-component Wiener masks
  on a **linear** STFT so the result can be resynthesised — the shipped drum detector's
  8-band/octave sqrt-compressed spectrogram has no phase and no inverse [A]. 6–9 s for 9 s; SDR
  kick 7.19, snare 7.49, closed hat 5.83, toms 3.42/3.42/1.78, crash 7.49, the parts summing back
  at 21.9 dB; quality saturates at 20–30 iterations [S]. Templates **bootstrapped from the
  source's own cleanest hit per group, then re-estimated with the activations held (two
  passes)** — and that bootstrap is the untested step the whole kit path rests on (§10 E5).
- **A full mix:** the drums stem first [A], then the above. **Never** median HPSS's percussive
  class alone: fed drums it returns them at SDR 1.15–5.34 dB because a drum's own modes read as
  horizontal lines; percussive+residual *together* is 6.48 dB and is the only usable form, and
  for a kick it helps not at all (24.85 vs 24.61 dB against the mix) [S].
- **Multitrack with bleed:** the close mic as the template and one non-negative mixing matrix
  across channels; **`Alone %` reported, de-bleed not promised** (§2).

NMFD's activations are also the transcription (hat recall 100 % / precision 92.9 %, kick 100 % /
53.8 %, snare 77.8 % / 43.8 %, 6.3–12.0 ms of timing error [S]) and they are what kills 3.1's
false instants: an instant survives only where some group's activation peaks above a share of
that group's own maximum.

### 3.3 Group the hits into drums

Features on a window from the onset to the next instant, capped at 250 ms, with **the level
divided out** so a soft and a hard stroke of one drum land together [K]:

- two 6-band energy *shapes* in dB normalised to sum 1 — the first 20 ms, and the whole window;
- log attack time; a decay term (the 20–100 ms level less the 0–20 ms level);
- **the lowest surviving modal frequency** — the one feature that is a property of the drum and
  not of the stroke (|exponent| <= 0.05 in peak amplitude [S]).

Standardise, then own k-means (60 iterations, fixed seed) for k = 2…7; pick k at the knee of the
within-cluster distance, clamped to the user's **Groups**. Then merge groups whose lowest modes
agree within 2 %.

**Measured:** on the house file the knee is at **k = 5**, the true number of drums; the five
groups hold 4/9/7/4/1 hits spanning **6.1/13.3/8.7/6.7/0 dB** of peak — so a single loop really
does give several hits of one drum at several strengths, against DRSKit's 26 takes over 18–28 dB
[K]. **Where it fails, measured:** at k = 4 two low-heavy groups appear that are one drum, and a
kick is not reliably split from a low tom [K]. So grouping is a **proposal**: every group is a
pad the user can rename, merge (drag a pad onto a pad) or split by strength, each one command
with an exact inverse; a group of fewer than 3 hits is marked **thin** and falls back to the
class prior; nothing is thrown away silently — unassigned instants land in *Other*. §10 E4 gates
the automatic grouping, and the hand gestures are the fallback that keeps D3 standing either way.

### 3.4 The clean hit, and the cleanliness census

For **every** instant: the energy in the 40 ms *before* the onset against the hit's own first
40 ms, broadband and in the five bands [K]. Three things come out of one measurement:

1. the group's **strike donor** per strength band (the lowest figure);
2. the pad's printed **Clean** number;
3. **the exactness extent** (§4.5) — the one place this synthesis differs from its spine.

Measured on the house groove, 25 instants [K]: broadband median **−17.2 dB**, worst −4.5; per
band median **−5.9** (30–120 Hz), −22.0 (120–400), −30.6 (400–1200), −36.1, −35.8; per band
**worst +3.2 dB** at 30–120 Hz — louder than the new hit. Above 400 Hz every one of the 25 is
clean to −21 dB or better. A hit whose broadband figure is worse than −12 dB is **excluded as a
strike donor** but **kept as a strength observation**; a ghost (9 dB under its sibling: 14.69 dB
from NMFD against a 3.59 dB floor, 1 partial surviving, extraction SDR 0.0 dB on every route
[S]) is **never cloned** and is kept only as a strength reading and as a note in the part.

### 3.5 Decompose the hit

Three layers, fitted in this order. Tonal band per class: 400 Hz kick, 1200 Hz snare and tom,
off for plates (partials are worth 6.91 -> 2.42 dB on a kick and 10.74 -> 2.80 on a tom, but
only 3.52 -> 3.15 on a crash [S]).

**(i) Partials.** `x_T(t) = SUM_k a_k e^(-t/tau_k) cos(2pi(f_k t + 0.5 gamma_k t^2) + phi_k)`,
6–12 a drum after pruning [S].

**And it is done without an SVD, which is this design's biggest schedule saving.**
Analysis-assets is right that there is no SVD and no general non-symmetric eigensolver in the
tree [A], and no crate may be added into an MPL crate whose determinism is enforced by
`disallowed_methods` [C `crates/cantus-dsp/clippy.toml`]. Two existing pieces close the gap:

- `pulsus_struck_uneven::eigen` — a real-symmetric cyclic Jacobi, f64, "arithmetic and square
  roots alone, the same bits on every machine", **verified `pub(crate)` at
  `crates/cantus-dsp/src/pulsus_struck_uneven.rs:136`** [C]. A Hermitian *n*x*n* maps to a real
  symmetric 2*n*x2*n*, so the **covariance form** of ESPRIT needs no SVD at all.
- `chorda_modekit` — complex cyclic Jacobi, complex Gauss solve, Durand-Kerner rooting;
  **verified behind `#[cfg(test)]` at `crates/cantus-dsp/src/chorda.rs:143–145`** [C].

Route, in two steps, so D1 never waits on D4's maths:

- **D1 — narrowband, per peak.** For each spectral peak above a median-filtered floor:
  heterodyne to baseband, low-pass, decimate hard, fit order 2–4 by ESPRIT on a covariance of at
  most 12x12 -> a 24x24 real symmetric Jacobi. A kick's 6–12 modes under 400 Hz are >= 20 Hz
  apart, so the local fits do not collide. No new maths, no crate, no golden hash moved.
- **D4 — wideband.** The same covariance form at order <= 32: `L = 2*order + 8 ~= 72`, so a
  144x144 real symmetric Jacobi (60 sweeps x 144^2 x ~6 ops ~= 7.5 Mops: milliseconds). **The
  one thin part of that claim, and the builder must know it:** the poles then come from the kxk
  shift matrix, and `design-exact` proposes Durand-Kerner on its characteristic polynomial —
  exactly the route analysis-assets called "unusable past a handful of poles" [A], because a
  degree-24 characteristic polynomial is ill-conditioned. **Decided here:** take the poles from
  a second Jacobi (the shift matrix's symmetric and antisymmetric parts, then one Newton
  refinement per pole against the signal), gate it in Python before any Rust (§10 E3), and keep
  D1's narrowband route as the standing fallback. Wideband sits in D4, not D1, for this reason.

Two guards are **mandatory** or the fit runs away: cap tau at twice the analysis window, and
reject any partial whose own energy exceeds four times the window's, then refit. Without them a
hard snare fitted a tonal layer holding **+3.3 dB more energy than the hit** and scored 9.40 dB
instead of 3.44 [S]. Then backward elimination with a refit at each step while the residual
energy grows under 2 % [S]. Order capped at 32: 48 overfits (2.42 -> 3.07 dB [S]). Amplitudes by
least squares with every pole clamped to |z| <= 1 and the Vandermonde built by cumulative
product — the direct power form overflows and `lstsq` then raises [S].

**(ii) The families** (grafted from `design-physical`, kept as a *filter on the fit and an
editing surface*, never as the fidelity story). Each `f_k/f_1` against `j_mn/j_01` (zeros of
`J_m` by Newton on the series). Labels: a head's **(m,n)** within a stated tolerance; **split
twins** within 1 % of each other and of one (m,n), which set `Even`; the **shell's air** near
`c*k/2L`; a **wire** resonance on a snare above the batter's fundamental with a decay far under
the law; **foreign** on any of three tests — tau exceeds the damping law by more than 12 dB, it
sits below the fundamental, or it appears at the same frequency *and phase* in another piece's
fit. The foreign set becomes the **Room** layer with its own fader, on at what was measured so
the clone matches its source, turn-downable so the drum leaves its room. The share labelled is
**Explained %**; gate >= 60 % on a drum, under 30 % allowed on a plate (§10 E6b).

This stage is why the design takes the trouble: model 5's kick table held the toms' fundamentals
at 61–65, 76, 121.7, 179 and 213 Hz and the room's 70.3 Hz **as the kick** [L]. A free fit cannot
name them; this one can, and the measurement says it can — the kick's eight strongest match a
membrane within 0.4–4.1 % (one at 11.4 %), tom 1 within 1.5–2.1 % [P].

**(iii) The band layer.** `x_N(t) = SUM_b c_b g_b(t) (h_b * n)(t)`. Third-octave bands
(3/octave beats 1/octave by ~1 dB, 4 gains nothing, and third octaves beat 28 ERB bands by
0.3–2 dB [S] — a result to distrust a little because the judge is itself third-octave, §10 E9).
Each `h_b` one 4th-order band-pass; `n` a **counter-based PRNG keyed (voice, band, n)**, not a
stream, so any block split gives the same bits. `g_b` stored as **16 points in dB on one shared
logarithmic time grid** (24 for a plate: 8 points costs a crash 7.8 dB, 16 costs 0.7 [S]). Each
band's envelope frame length `L_b = clip(f_s/BW_b, 1 ms, 24 ms)` — the only honest choice, since
a 10 Hz band cannot carry a 1 ms envelope; once that holds the time-resolution cap is free
(under 0.5 dB from 2 to 48 ms [S]).

**The bank's low edge is the drum's own lowest mode, never below it.** The biggest lever in the
analysis and counter-intuitive: tonal residue left inside a wide low band is re-spread *flat* at
synthesis and injects up to **+59 dB** over the recording at 62–99 Hz in the late window;
raising the edge 30 -> 150 Hz took tom1-soft from 6.94 to **3.12 dB** [S]. Plates are the
exception and want 30 Hz (4.28 vs 6.95 dB at 150 [S]). **No gate** — zeroing a band under its own
peak makes things worse (kick-hard 4.05 -> 9.45 dB, hat-soft 2.62 -> 14.85 [S]).

**The tail stops where the recording does.** The fit never reaches past where the source is
within 10 dB of its own noise floor (DRSKit's is 300–500 ms and its file ends are faded [L]), and
the stored envelope is **clamped monotone** from there. Round 40's "iuuu iuuu" was fits reaching
into a note-off event: 40 of 128 layers had a band rising +11 to +22 dB between 2.2 and 3.2 s
[L]. The run-time guard from that study is adopted: **no band of a struck piece, 1 s after the
strike, may climb more than 3 dB over its running minimum** [L].

### 3.6 Measure, and say so

Every pad is judged against the audio it was fitted from with the house judge (third octaves x
0–20 / 20–100 / 100–400 / 400–1000 ms, each from its own onset, one gain a microphone for all
strokes — `tools/tympanum-phys/cells.py`, `pair.py`) **plus three attack measures the judge is
provably blind to**: time-reversing the first 20 ms scores **0.00 dB**, −6 dB on the first 3 ms
scores 0.03–0.10 dB, a 2 ms delay 0.3–1.1 dB [S]. The three:

- the **crest factor** of the first 3 ms and of the first 20 ms, dB;
- the **rise** of a 0.1 ms envelope, −20 dB to peak, ms;
- the **correlation** of the first 5 ms against the reference after level matching.

The judge is re-implemented in Rust so the gate runs in CI, and **a test holds our copy equal to
`pair.py`'s output on the same files within 0.05 dB** [K's discipline, adopted] — the house judge
is the gate, so our copy of it is tested against the original rather than trusted. ADR 0168's
rule is adopted verbatim: **no audio is sent to the owner before the cells have judged it** [L].

### 3.7 Expected error and run time

| stage | error | time |
|---|---|---|
| onset | 100 % recall, 30.6 % precision at `need = 2`; the instant within ~1 ms after the backwards refinement (unmeasured) | 10 ms for 1 s, ~150 ms for 10 s |
| separation, NMFD | SDR 7.2 / 7.5 / 5.8 / 1.8–3.4 dB [S] | 6–9 s for 9 s |
| separation, stems | drums SDR 10.05 dB [A] | 65 s for 3 min |
| grouping | the knee at the true k on the house file; a kick/low-tom split unreliable [K] | milliseconds |
| fit, one clean hit | **0.99 dB judge, 28.6 dB SNR over 50 ms, attack bit-exact** [E] | target < 300 ms (Python 0.17–0.66 s [S]) |
| fit, one hit from a groove | Fit 1.67 dB [E]; the honest figure is **unmeasured** (§10 E2) | as above |
| a kit of 8 drums x 6 rungs | — | 15–40 s for a 10 s groove |
| storage | 6.3–6.6 kB a rung, **16:1** against 99 kB of audio [E] | a kit of 8 x 6 x 2 takes ~= **630 kB** |

---

## 4. The synthesis model

### 4.1 Layers, state, cost

One **voice** = one rung pair being morphed. Its state, all preallocated:

| layer | state | per-sample cost |
|---|---|---|
| partials, P <= 16 | a complex rotator a partial (`re, im, dre, dim`) + an amplitude decay multiplier + a glide increment | ~6 ops a partial -> **<= 96** |
| bands, B = 30 | two biquads a band (8 floats) + the envelope's cursor and slope | 18 ops a band + 1 lerp -> **~570** |
| noise | a counter-based PRNG per band, keyed `(voice, band, n)` | ~3 ops a band |
| the vestigium | two read cursors (wide, low) + the low band's interpolator | **~6** |
| the tilt bank (edits only) | a linear-phase FIR a band, **only for bands whose ratio is not 1** | **0 at defaults** |
| Room | the foreign set as a short modal bank, one fader | ~24 |

**At its defaults the exact clone is the *cheapest* mode**, because the vestigium is a straight
indexed read and the tilt bank is skipped entirely. ~700 ops a sample a voice at defaults, ~1300
fully edited. **That is an operation count, not a measurement**; the bench arm (§7 test 18) is
the test, and the house rule applies — a timing test compares against a reference timed beside
it, never a fixed ms or a share of a core [L]. Target, stated runner-safely: at 8 voices
**<= 1.2x Tympanum's ns a stereo frame measured in the same bench run**, and **<= 0.9x** at 32
voices (there is no 38-band contact field and no virtual microphones here).

Nothing allocates after the voice is built; the model is an `Arc<Clone>` built off the audio
thread and handed in with the snapshot. Control changes land on a **fixed 16-sample grid counted
from the stream's start**, not per `process` call: an exchange settled per call broke block-size
independence in round 43, where a block cut into single samples rendered other bits than one cut
into 480 [L]. Polyphony 32, per-pad **choke** (plates 120 ms), and a re-strike on a ringing pad
**adds into the same banks rather than stealing** — overlap is state, not gain. Model 5 faked it
with "+12 velocity units" [L].

### 4.2 Exactness by construction, not by fitting

```
x_hat(t) = x_T(t)                                   the partials
         + w(t)       * r(t)                        E_wide : the residual, full rate
         + w_lo(t)    * r_lo(t)                     E_low  : the residual below f_lo
         + sqrt(1 - w(t)^2)        * x_N(t)         the band layer, power-complementary
         - w_lo(t)    * (lambda * x_N)(t)           minus what E_low already carries
         + x_R(t)                                   Room

over 0 <= t < R/2 :  w = 1  =>  x_hat = x_T + (x - x_T) = x        to the bit
```

- **`E_wide`**: `r = x − x_T` at full rate for the first **R** (40 ms default), `w` = 1 then a
  cosine to 0 over R/2. 1920 samples at 48 kHz, int16 with one exponent a millisecond: **3.8 kB**.
- **`E_low`**: the residual below `f_lo` (200 Hz kick, 400 Hz snare and tom), **decimated to
  2.6·f_lo**, stored out to the **extent** of §4.5. A 400 Hz band at 1040 Hz for a second is
  1040 numbers = **2.0 kB** (`design-exact` says 1.7 kB; the arithmetic gives 2.0, and the
  measured total of 6.3 kB a rung is unaffected [E]).
- The band layer hands back **power-complementary**, never linearly.

**The one bug this exposed and the rule it gives.** At R = 6 ms, adding `E_low` out to 200 ms
made things **worse** — kick 3.59 -> 5.65 dB, tom1 4.42 -> 6.00 dB, *all of it in the
100–400 ms window* [E]. The cause: `E_low` faded out at 200 ms, inside a judged window, with a
linear hand-back. **Rule: an exactness term's hand-back is power-complementary, and its end is
placed outside the judged windows or past the band's own decay — never in the middle of one.**
Belongs in the ADR. It is round 40's lesson from the other side [L].

The stated errors at defaults, on a clean one-shot, measured [E]:

| span | measure | value |
|---|---|---|
| 0 – R/2 | time domain, bit for bit | **exact** (correlation 1.000, peak +0.0 dB, crest of the first 3 and 20 ms +0.0 dB on all six strokes) |
| 0 – 50 ms | time-domain SNR | **28.6 dB** mean — but **14.9 dB worst, on the closed hat** |
| whole hit | time-domain SNR | **18.4 dB** mean — **3.6 dB worst, on the closed hat** |
| under 200 Hz, 0 – 400 ms | time-domain SNR | **36.5 dB** mean |
| whole hit | house judge | **0.99 dB** mean (0.74–1.56) |

Two readings the spine states less plainly and the gates must respect:

1. The judge reading **below its own 2.02 dB floor on stochastic content** [S] is the proof
   this is not a parametric fit: a reseeded noise layer cannot go under that floor, and this one
   does because most of the energy is not reseeded.
2. **A plate breaks the time-domain rows.** `design-exact`'s own gate, "SNR over 50 ms
   >= 20 dB", **fails on the closed hat at the winning rung (14.9 dB) and on the whole hit
   (3.6 dB)** [E, verified in `exact.out`] — and its delivery-1 gate names a closed hat and a
   crash among its ten strokes. Corrected here: **SNR₅₀ >= 20 dB on membranes, >= 12 dB on
   plates**, with the whole-hit SNR reported and not gated. §7 test 3.

### 4.3 How an edit departs from exactness, smoothly

Every edit reduces to **per-band ratios `r_b(t)` plus a time map**. The partials take their
ratio by frequency; the band layer multiplies its envelopes; and the vestigium — a waveform, not
a parameter — is transformed by

```
T[e] = e_d + SUM_b (r_b - 1) * (h_b * e)
```

which is **identically a wire when every `r_b` is 1**, bit for bit, because every term is
multiplied by zero. This is the house's own idiom: `sibilus_split` is written
`y = x_d + (g−1)·h∗x` for exactly this reason [C
`crates/cantus-dsp/src/sibilus_split.rs:1–22`], and `tympanum_residual`'s power-matching mask is
the same family of thought [L].

**But the idiom's own documentation carries a condition `design-exact` passes over, and it
changes the file plan.** `sibilus_split` says in as many words that the two terms are in phase
at every frequency *because `h` is a **linear-phase** FIR and `x_d` is the input delayed by its
centre*, and that "an IIR crossover cannot give both: it either sums to an all-pass (not a wire)
or, used the same way, limits how deep it can cut near its corner" [C]. With the 4th-order
band-passes of §3.5(iii) the null test still passes (every term × 0) but an *edited* tilt is not
the clean per-band tilt the design claims — it smears. **Decided:** the tilt operator uses
**linear-phase Kaiser-windowed FIRs** (beta 6, ~−60 dB stop band, 255 taps at 44.1/48 kHz, 127
samples = 2.6 ms of latency) **reported and compensated by the host**, as Sibilus does; `e_d` is
`e` delayed by the centre. The latency is **declared in `latency()` and is 0 at defaults**,
because at defaults the operator is not run at all. §10 R8 holds the alternative.

| edit | `r_b(t)` | the vestigium |
|---|---|---|
| Tune / Fine | the partials' `f_k` scaled; the bands **above the lowest mode** shifted — below it the content is residue and room [S] | resampled, its stored **length unchanged**, so the strike is not stretched (the judge cannot see a stretched transient but the ear can [L]). Past ±7 st the pad warns that a drum tuned that far is a different drum |
| Ring, Ring tilt | every `tau_k` and every `g_b`'s time axis scaled (Aramaki's two controls), **keeping each mode's measured offset** — a hard tom's two lowest modes ring *longer* with strength (tau ~ peak^+0.53 and +0.89, against −0.08…−0.59 for most kick and snare modes [S]), and one global damping would erase that | `E_wide` untouched (40 ms is shorter than any decay edit matters over); `E_low`'s envelope through `T` |
| Strike | **each mode's own weight `J_m(j_mn r/a) cos(m theta)` over 24 tabulated radii** — not a 3 dB/octave EQ. A tom's (1,1)/(0,1) ratio moves from −16…−24 dB at the centre to −7…−13 dB off it, which model 5's tilt could not do [L]; the families (§3.5 ii) are what make this reachable | through `T` |
| Strike level | — | the vestigium's own gain over its first 5 ms, and **nothing else in the model** |
| Body, Air, Colour | a band tilt | through `T` |
| Partials / Bands | the layer's gain | untouched / through `T` |
| Room, Room tail | the foreign bank's fader; the band layer's late envelope (100–1000 ms) only | — |
| Exactness | `R` and the extent shortened | the stored data is kept, so shortening is free, reversible and continuous both ways |
| Strength | the ratios between two rungs | the nearer rung's, through `T` |

**This is why the layers stay editable although the clone is exact.** The exactness term is not
a sample slot bolted beside a synthesiser: it is the band bank's *excitation*, decomposed by the
same bank, so every operator that acts on the synthetic layers acts on it too with the identity
as its fixed point. That is the structural difference from Kick 3, whose "click" is a trimmed
lift of the original top end that does not follow the model's edits, and from every slicer [Pr].

### 4.4 The noise is driven by the drum's own energy

Grafted from `design-physical`, because it is the one thing that makes a physical edit *causal*
rather than cosmetic. Each band's envelope is stored as

```
g_b(t) = gain_b * E(t)^(p_b/2) * r_b(t) + c_b * e^(-t/tau_c)
```

where `E(t) = SUM_k 0.5 a_k^2 e^(-2t/tau_k)` is **this voice's live modal energy**, already
computed by the partial layer, and `r_b(t)` is the **measured ratio** — the 16 stored points. So
at defaults `driver × ratio = the measured envelope, exactly`, and the null test is unaffected;
but **damping the drum damps its hiss, tuning it moves its hiss, and a second stroke on a
ringing drum scatters more than the first, because the energy is already there.** Measured: the
driven form beats two *free* exponentials with the same four numbers in **7 of 9** strokes
(3.06 vs 3.36, 3.22 vs 3.85, 4.40 vs 4.76, 3.32 vs 3.50, 3.80 vs 3.94 dB), with `p_b` median
0.8–1.0 kick, 0.4–0.6 snare, 1.0–2.2 tom and click tau 1–4 ms [P]. And the honest half: forcing
the parametric form *without* the stored ratio costs **+0.2…+4.8 dB** [P], which is why the
ratio stays and the driver carries only the meaning. §10 R7 is the experiment that this does
not make an *edit* wrong.

### 4.5 The exactness extent — the measurement that decides it

**The correction this synthesis makes to its spine, and the reason it is a synthesis at all.**

`design-exact` fixes `E_low` at 1 s. `design-kit` keeps nothing below `f_lo` at all. Both are
right in their own case and wrong in the other, and one measurement settles it [J]:

| what | 40 ms, full band | 200 ms, under f_lo | 400 ms | 1000 ms |
|---|---|---|---|---|
| later onsets inside the window, house groove (median / max) | **0 / 0** | 0 / 1 | 1 / 2 | **3 / 5** |
| share of the window's energy arriving after the next onset, median | **0.0 %** | 0.0 % | 39.7 % | **71.7 %** |
| the same, worst of 23 pairs | **0.0 %** | 96.1 % | 97.5 % | **98.5 %** |

So: **`E_wide` at 40 ms is free of a later hit on every pair of a real groove; `E_low` at 1 s is
mostly other hits.** And `Fit` cannot see it, because `Fit` compares the clone against the same
window — which is why `design-exact`'s 1.67 dB on groove hits is not evidence that the design
holds there. The rule:

```
R        = min(40 ms, 0.75 * gap_to_next_onset)                     E_wide's length
extent   = min(1000 ms, gap_to_next_onset - 10 ms, tail_floor)      E_low's length
f_lo_keep = f_lo  if clean_band(30..400 Hz) <= -18 dB
          = the drum's own lowest mode, with E_low OFF, otherwise
```

`tail_floor` is where the source comes within 10 dB of its own noise floor (§3.5). Below the
crossover, wherever `E_low` is off or has ended, the **partials plus the band layer** carry the
drum, which is `design-kit`'s crossover rule exactly. The pad prints what happened:

- a one-shot: **Kept 40 ms full band + 1.0 s under 200 Hz · 6.3 kB · Clean −30 dB** -> 0.99 dB;
- a groove hit at a 312 ms gap: **Kept 40 ms full band + 0.30 s under 200 Hz · 4.0 kB ·
  Clean −17 dB**;
- a ghost 155 ms behind its sibling: **Kept 40 ms full band · modelled below 200 Hz ·
  Clean −5 dB** and the sentence *this hit arrives on another's tail; below 200 Hz it is
  modelled.*

Every one of those is a number the user can read and a number a reviewer can re-derive. **No
product in this field states any of it** [Pr].

### 4.6 Strength: the ladder, then the law

**The ladder is the architecture.** Every kept hit of one drum, sorted by its own peak, is a
**rung**: a whole decomposition of its own. Velocity picks the two nearest rungs and **morphs,
never sums** — two takes summed cancel, measured: the studio kick at velocity 96 came out
**3.3 dB under its own 80** because the blend took one layer's phases with both layers'
amplitudes, and models 5 and 6 then needed a 17-point correction curve reaching −20 dB because
the blend's level followed no recording [L]. Morphing means the partials' `(f, tau, a, phi)`
interpolated per matched mode, the envelopes in dB, and the vestigium taken from the **nearer**
rung and tilted by the band ratios between the rungs through `T`.

**The law is the interpolator, and only there.** The two designs' measurements look
contradictory and are not — they measure different regimes, and both numbers are right:

| regime | what a law earns | what it means |
|---|---|---|
| **one** anchor, predicting 7–18 dB away | **+0.02 dB** over a plain gain change (mean error 8.87 dB) [E] | nothing. The dominant error is that you do not have the stroke. Print the honest range instead |
| **four** anchors, predicting 0–12 dB outside a 10 dB window | **0.1–0.5 dB** over rescaling the nearest hit, on membranes: kick 3.83 -> **3.34**, snare 2.72 -> **2.63**, tom 4.58 -> **4.10** [K] | worth building, as the thing that fills the gaps between rungs |

The law, per judge cell `c` (third octave × window), on the hit's peak `p` in dB:

```
L_c(p) = a_c + s_c * p
s_c    = w * s_c(fitted free)  +  (1 - w) * s_c(class prior),     w = n / (n + 6)
```

with `n` the number of hits of that pad the source gave. Four readings from the measurement,
all of which shape this [K]:

1. **Shrinkage is the only method that wins.** A free slope per cell fitted on 2–6 hits
   *overfits and is worse than a sampler* (kick 4.29, snare 3.06, tom 5.15). Shipping that would
   have made the unit's own headline feature measurably worse than Loop2Kit.
2. **The margin is 0.1–0.5 dB and will not be claimed as more.** What the law buys beyond it is
   not in the judge: a continuous instrument with no step between rungs, and a parameterisation
   that can then be edited.
3. **A plate defeats it** (shrunk 4.93 against the sampler's 4.47); at N = 6 a single global
   slope finally wins for a hat (4.12 vs 4.59). So **membranes get the shrunk law, plates get one
   global slope**, the class decides, and the pad says which law it is using.
4. **It decays with distance** (snare N = 4: 2.25 dB at 0–4 dB outside, 3.18 at 4–8, 3.79 at
   8–12). So **beyond 10 dB past the hits it saw the law holds its last slope and the pad says
   so**. Nobody else in this field even knows where their extrapolation stops.

The class priors are measured whole-range slope ladders [K]: kick median 0.95 dB/dB (10th 0.28,
90th 1.54), snare 0.84 (0.68, 1.62), tom 1.08 (0.39, 1.85), closed hat 1.03 (0.65, 1.35) — i.e.
harder is brighter on a membrane (kick 1.07 dB/dB at 80 Hz against 1.49 at 5–6.5 kHz; snare 1.18
against 1.89 [S]) and a hat *compresses* through its mid-band (0.55 at 480–605 Hz [S]). Per-mode
amplitude exponents 0.42–1.88 differ per mode, so one gain cannot do it [S]; the tau exponents
keep their per-mode offsets (§4.3). With one rung the honest range is **±6 dB**, measured: a real
stroke 3–6 dB away already costs 2.9–3.8 dB [E].

### 4.7 Variation, and plates

**Variation** is drawn on causes, seeded from `seed` and the pad's own stroke count, so a render
is repeatable, a seek cannot change it, and `vary = 0` renders the same bits every stroke — the
null test depends on that:

1. which rung, when two are inside the variation window;
2. a seeded **landing tilt** (±4 mm for a beater, ±12 mm for a stick, model 7's tabulated
   places) through the stored mode-shape weights and the band tilt;
3. the **speed**, ±3 %, which moves level *and* colour together through the law;
4. the vestigium's own start offset within ±0.3 ms and a seeded ±0.5 dB on its first 5 ms;
5. for a plate, the choice among its stored takes.

Bounded by what the kit itself does, measured, not invented: the take-to-take third-octave
spread between neighbouring DRSKit strokes is **1.0–2.9 dB for firm strokes and 2.2–7.7 dB for
the softest** [K/L] (and per-partial 1.7–11.2 dB, per-band 1.6–10.3 dB [S]). Wider than that is
measurably wrong; narrower makes a sampler. **This design never touches a phase** — model 5's
own disease was drawing on the outputs, which gave a jazz hi-hat 7–8 dB of scatter against the
recordings' 1.1–1.6 dB [L].

**A plate is a different animal and the unit says so.** Measured: a closed hat's stroke-to-stroke
scatter is flat at **5.4–6.2 dB at every distance in strength** — it does not grow [E]; its first
5 ms correlate only 0.36–0.80 broadband between neighbouring strokes but **0.92–0.99 below
1.5 kHz** [L]; partials add almost nothing (3.52 -> 3.15 dB on a crash [S]); and the 4-anchor
prediction is 10.43 dB [S]. So a plate clone takes **one strength band, K = 4 kept takes below
1.5 kHz, the whole band envelope, a wide variation and a global slope**, and the pad says *a
cymbal is kept, not modelled.* Its judge budget is 4.5 dB, not 1.1, and its SNR gate is 12 dB,
not 20. §10 E7 decides by measurement whether even that is enough.

---

## 5. The data model

### 5.1 In the project

The project is one JSON document [A] and a kit of clones is ~630 kB, so the audio-shaped data
cannot live in it. **The shape is Tympanum's `KitRef` plus the freeze pattern**, both house
precedents [A]:

| key | form | size |
|---|---|---|
| `clone` | text, an asset: `clone:<sha256-12>` or a relative path | ~80 B |
| `src.path`, `src.bytes`, `src.sha256` | text — the source **named, never copied** (Comparatio's shape, which also works inside an exported plug-in) [A] | ~200 B |
| `p{n}.{name,key,class,flo,extent,rung,family{k}}` | per piece, set keys | ~60 B a piece |
| every control of §1 | sparse numbers — **only what moved from the clone's own value** | 4–40 numbers a piece |
| the ten read-only measured numbers | written by the analysis | 10 a piece |

**Total in the project: 2–4 kB for a 16-piece kit.** A clone's re-study never changes a song's
mix, and a song names nothing it does not use — the reason `KitRef` is shaped this way [A].

### 5.2 The clone file — `VES1`

One content-addressed file per clone set: `Clones/<project stem>/<sha256-12>.ves1` beside the
project, with `<data>/cache/clones` as the fallback, a **4 GiB cap pruned oldest-first**, swept
at start-up **behind a lock so another live window's work is left alone** [A], wired from
`CantusApp::assemble` (the boot path never calls `CantusApp::new` [A]).

Container, modelled on `CRS1` [L]:

```
header      "VES1", version, rate, piece count, flags, SHA-256 of the body
provenance  the source's name, SHA-256, length; the analysis settings; the date;
            the stem model if one ran; the licence line the user was shown
per piece   name, class, key, f_lo, measured strike place, choke, Explained %,
            the judge's cells (4 x 26, centi-dB) and the three attack measures,
            the law (a_c, s_c per cell; which law; the observed peak range),
            the variation budget (per-band and per-mode spread),
            the damping law (sigma0, beta) and each mode's dB residual,
            per rung:
              partials  P x (f, tau, a, phi, gamma, family label)      f32
              bands     B x 16 envelope points                        int16 centi-dB
              E_wide    R ms at full rate                             int16, 1 exponent a ms
              E_low     extent ms at 2.6 f_lo                         int16, rate stated
              the rung's own measured numbers
```

Sizes, measured [E]: **6.3 kB a rung** on a one-shot at the full extent, 4.0 kB at a groove's
300 ms extent, 0.9 kB with `Exactness 0 %`. A kit of 8 pieces x 6 rungs x 2 takes ~ **630 kB**;
`Exactness 0 %` throughout is ~90 kB and holds **nothing of the source**. For scale: the 10.5 s
source file is 1.5 MB, a CRS1 residual pack is 5.7 MB a kit [L], and a sliced loop keeps the
whole loop.

Decoded off the audio thread into an `Arc`. **A missing file is silence with the reason and the
path shown, never an error on the audio thread** [A], with *Find again…*; a file edited behind
our back is refused by its hash with its own message; a truncated or future-version file is
refused with its own reason, each a separate sentence.

**`collect.rs` does not collect instrument asset paths — only the audio pool** [A], so the unit
owns this itself: on *Save as* / *Save to a new folder* it offers **Move the clones with the
project** as one `SetInstrumentText` batch, and **Save as a kit…** writes a user pack
(`user-<name>-<hash>`, `LicenseRef-user`, never redistributed, never credited as a content pack
[A]) so a clone is reusable across songs and portable between machines. **The ADR must state
which side of the line a fitted parameter set is on**, because it sits between ADR 0030
(content) and ADR 0047 (code) and nothing says which [K's finding, adopted].

### 5.3 Commands — none are new

`SetInstrumentValue` / `ClearInstrumentValue` / `SetInstrumentText` / `SetInstrumentOutput` /
`SetInstrument` already have exact inverses, and setting a key never stored has "clear it" as its
inverse [A]. Every gesture is a `Command::Batch` of them built by pure functions in
`cantus_core::vestigium_ops` (the `sectio_ops` and `tympanum_cmd` pattern [A]), so each inverse
is exact by construction and each gesture is one undo step:

| gesture | the batch |
|---|---|
| a clone lands | `SetInstrumentText(clone, src.*)`, per piece name/key/class/flo/extent/rung, `SetInstrumentOutput` per piece when *Split to strips* is on, `Set` of every measured number, `Set(vary)` when more than one take was found |
| a tick added, moved, deleted | the changed ticks plus the re-fit's new numbers |
| a group merged or split | the pieces' keys, names, rungs and values; the source piece's keys cleared |
| a partial moved to Room | that family label |
| *Bring the part* | the existing note commands, **in the same batch** |
| **Stop** | **nothing.** Analyse first, change after: the project is untouched until the result lands [A] |

`cmd.*` strings: the generic ones exist; one more for the clone's text key so the undo list reads
*Clone a drum* rather than *Set an instrument's text*. Undo fuzz: arms 20 and 22 already draw
every kind generically [A], plus **one appended seeded test a gesture** at the end of the file,
as Fides and Tympanum did.

### 5.4 Schema, migration, fixture

- `SCHEMA_VERSION` **90 -> 91** (**verified 90 on this branch**, `crates/cantus-project/src/format.rs:10`,
  r43's first bump being Tympanum's model 3 [C]). The integrator renumbers on collision.
- `migrate_90_to_91` **writes nothing** — nothing older holds the kind. The point of the bump is
  that an older build must **refuse** the file rather than drop the field; the doc comment says
  so. Arcus's and Fides's precedent [A].
- `fixtures/v91.cantus` from `cargo run -p cantus-project --example write_fixture`; every older
  fixture must keep loading; the null corpus gains `fixture.v91` [A].
- **The bump reserves the whole kit model on day one** — the `p{n}.` and `o{n}.` families, the
  per-piece named outputs, the clone reference, the ten measured numbers — even though D1 ships
  one piece. Keys are forever [A], and retro-fitting pads into a shipped one-pad instrument
  would be a second bump with keys that are forever. `design-kit`'s decision 2, adopted.
- The kind stays **out of `InstrumentKind::ALL` with `READY = false`** until the owner's ear
  passes it, then joins in one commit — the "ALL commit" list from Arcus's report, with its
  caveat about the fresh-spec serialisation test [A]. **Verified: `InstrumentKind::ALL.len()` is
  asserted as 11** at `crates/cantus-engine/tests/inst_contract.rs:1080` [C].

---

## 6. The face

The shared instrument frame (ADR 0023): header with track, presets, A/B and the view switch; the
macro bar; the modulation strip; the keyboard; the footer with voices. Views **Pads**, **Pad**,
**Matrix**. 1180 x 640 at 100 %, resizable 75–200 %, every overflowing area scrollable.

**The skin sheet** (ADR 0074, one new file under `kit/skin/`): a **repair bench** — a cool
graphite case (`Material::Metal`), a `Display::Scope` panel for the source, flat knobs, square
switches, an engraved plate, and **two accents carrying one meaning everywhere in the unit:
amber = taken from your recording, cyan = made by the model** [K's convention, adopted whole].
A pad's kept-span bar is amber as far as the exactness extent reaches and cyan after it; a
foreign partial is cyan in the mode table, a head's own mode amber. The honesty is in the paint,
not only in the text. `skin::contrast_failures` green in all twelve presets is a hard gate [A].

```
+- VESTIGIUM ------------- Track 3 -- [Preset v] [A|B] -- Pads |Pad| Matrix -----------------+
| SOURCE   ritmo-figura-grabado.wav   10.50 s  48 kHz        [Open...] [Analyse] [Stop]      |
|  +---------------------------------------------------------------------------------+       |
|  | | || |   |  ||  | |  |   |   |||| |  |  |     <- 25 instants, coloured by group  |       |
|  | ~v~^~~v~~^~~~~v~~^^~~v~~v~~~^~~~~^~~vvvv~^~~~^~~~^~~v~~~~~~~~~~~~~~~~~~~~~~~~~~ |       |
|  +---------------------------------------------------------------------------------+       |
|  [+ tick] [- tick]  Sensitivity 55 %   Groups 5   Longest tail 1000 ms  [x] Stems first    |
|  Found 25 instants, 5 drums - kept 21 - 4 too quiet to learn from       [ Report... ]      |
+--------------------------------------------------------------------------------------------+
| +- KICK          C1 -+ +- SNARE         D1 -+ +- GHOST         D1 -+ +- TOM 1      F1 -+   |
| | 9 strokes - 13.3 dB| | 7 strokes - 8.7 dB | | notes only         | | 4 - 6.1 dB      |   |
| | Fit  [####|...] 0.9| | Fit  [###|....] 1.1| | --                 | | Fit [##|..] 1.4 |   |
| | Alone        88 %  | | Alone        76 %  | | a strength reading | | Alone     71 %  |   |
| | Clean      -30 dB  | | Clean      -29 dB  | | only               | | Clean   -25 dB  |   |
| | Kept 40 ms + 1.0 s | | Kept 40 ms + 0.30 s| |                    | | Kept 40 ms (!)  |   |
| | law D - honest +-11| | law D - honest +-9 | | law: the class     | | thin            |   |
| +--------------------+ +--------------------+ +--------------------+ +-----------------+   |
|  ( 12 more pads, scrolled )                                                                |
+--------------------------------------------------------------------------------------------+
| Exactness 100 %  Variation 100 %  Seed 0   Voices 32   Gain 0.0 dB   Source held 0.42 MB   |
+--------------------------------------------------------------------------------------------+
| (o) cloning snare, rung 4 of 7  [######----] 64 %  [Stop]      voices 3/32    A/B: A       |
+--------------------------------------------------------------------------------------------+
```

The **Pad** view, for the selected drum, carries four cards and the mode table:

```
+- THE HIT ---------------------+ +- STRENGTH ------------------+ +- HONESTY --------------+
| amber |........ cyan ........ | | dB of cell per dB of stroke | | Fit        0.9 dB      |
|   /\  |                       | |  2 -|       ___---''        | | floor      2.0 dB      |
|  /  \_|'--..___               | |  1 -|  __--''               | | 0-20 ms    0.0 dB      |
| 0   40 ms      200 Hz   1.0 s | |  0 -|-'                     | | crest 3/20 +0.0 dB     |
| Exactness 100 %  = 6.3 kB     | |     40    80   110   127    | | rise       within 2 %  |
| Kept 40 ms full band          | | learnt over 9 strokes,      | | first 5 ms corr 1.000  |
|      + 1.0 s under 200 Hz     | | 13.3 dB - law D (kick prior)| | Alone        88 %      |
| Clean -30 dB   Extent: 1.00 s | | Strength law 100 %          | | Clean      -30 dB      |
+-------------------------------+ +-----------------------------+ | Explained     83 %     |
+- LAYERS ----------+ +- THE DRUM -------+ +- VARIATION -------+ | from Kdrum_front, 3/9  |
| Strike level  0.0 | | Tune      0 st   | | Variation  100 %  | | [ A/B ] [ Cells... ]   |
| Body          0.0 | | Fine      0 ct   | | spread    1.8 dB  | +------------------------+
| Air           0.0 | | Ring     1.00 x  | | source 1.0-2.9 dB |
| Colour  0.0 dB/oct| | Ring tilt 0.0/oct| +-------------------+
| Partials      0.0 | | Strike    38 %   |
| Bands         0.0 | | Room      100 %  |
+-------------------+ | Room tail 100 %  |
                      +------------------+
+- THE MODES IT FOUND ----------------------------------------------------------------------+
|  Hz     family   tau s   law    d dB   | kept        |  60.3 (0,1)  .043 .039  +0.8  amber |
|  95.3   (1,1)a   .045   .031   +3.1    | split pair  | 107.1 (1,1)b .062 .031  +6.6  amber |
|  70.3   room     3.10   .038  +38.2    | -> Room     | 137.9 (0,2)  .048 .022  +6.8  amber |
|  ... 6 more                                               [all v]  Explained 83 %         |
+-------------------------------------------------------------------------------------------+
```

**Kit components, all existing — nothing new in the shared kit** [A]: `kit::shell`,
`kit::knob`/`knob_slate`, `kit::fader` (Exactness, the one control that deserves a throw),
`kit::segmented` (the view switch, Strike mode, Tune to), `kit::menu_field`, `kit::cell`
(the mode table's rows), `kit::tile` (the pads), `kit::well` (the cards), `kit::band` (the
source strip's frame), `kit::meter` (the Fit bars, voices, Alone), `kit::led` (a rung kept or
refused), `kit::readout` (every label/value row), `kit::prose` (the failure sentences),
`kit::hint`, `kit::glyph`/`kit::icons` (the +/− and the pencil; the existing drum glyphs, no new
icon set), `kit::splitter`, `kit::scrollbar`, `kit::automate` (the ring on every parameter),
`kit::dialog` (Report…, Save as a kit…). **Two files of our own** draw the waveform strip with
its ticks and the layer pictures, and both go into `fx_lint.rs`'s picture-file list [A].

**Every label is label/value/unit**: `Exactness 100 %`, `Kept 40 ms full band + 1.0 s under
200 Hz`, `Tune +0 st`, `Ring 1.00 x`, `Ring tilt 0.0 dB/oct`, `Fit 0.9 dB`, `Alone 88 %`,
`Clean −30 dB`, `Explained 83 %`, `honest −19…+3 dB`, `Source held 0.42 MB`. No loose words,
nothing overlapping, every card scrollable.

**Locale keys by area**, one area file pair `locales/areas/vestigium.{en,es}.txt` with its two
`include_str!` lines (`i18n.rs` ~:181 and ~:338 [A]); every English key needs its Spanish twin
or the i18n test fails:

| area | keys |
|---|---|
| the unit | `instrument.vestigium`, `picker.dev.vestigium.{name,what,about}` |
| source | `vestigium.src.{open,clear,none,file,len,rate,drop,again,sens,groups,tail,stems,found,kept,report}`, `vestigium.ticks.{add,remove}` |
| pieces | `vestigium.piece.{name,key,class,strokes,range,add,remove,split,merge,empty,drop,thin,ghosts}` |
| the pad's menu | `vestigium.menu.{rename,key,split,merge,ab,strike_kept,strike_modelled,save_kit,clear,find_again,to_room}` |
| ladder | `vestigium.rung.{kept,refused,why.floor,why.close,why.ghost,why.crowded,range,extrapolated}` |
| layers | `vestigium.{exactness,kept_span,kept_low,stored,attack,body,air,colour,partials,bands,tune,fine,ring,ring_tilt,strike,room,tail,vary,vel,level,pan,choke,mute,seed,voices,gain}` |
| the modes | `vestigium.modes.{title,hz,family,tau,law,delta,kept,foreign,split,to_room,all}`, `vestigium.family.{head,axial,cross,wire,room,unknown}` |
| honesty | `vestigium.hon.{title,fit,floor,alone,clean,explained,strokes,range,win,crest,rise,corr,from,held,crossover,law_d,law_b,class,clamped,report}` |
| the job | `vestigium.job.{read,onset,isolate,group,fit,ladder,measure,write,part,done,cancelled}`, `vestigium.job.fail.{unreadable,too_long,no_hits,one_group,no_model,mp3}` |
| the failures | `vestigium.say.{overlap,ghost,wash,room,mix_kick,floor,missing,moved,hash,plate,provisional,below_softest,tuned_far}` |
| presets | `vestigium.preset.*` (24, as Arcus shipped) |
| units | the shared `unit.*` (dB, ms, s, st, ct, %, Hz, kHz, dB/oct, x, kB, MB) |

---

## 7. Tests first

Written before any DSP, in this order. Every threshold stated and re-runnable.

| # | test | threshold |
|---|---|---|
| 1 | **null: a new instance is silent and at rest** | bit silence; `at_rest()` true from the first sample |
| 2 | **null: every control at its default touches no sample** | bit-identical to the clone rendered with no control set, over 10 clones; and a control moved and moved back returns the same bits |
| 3 | **null: the untouched clone against its source** — the angle's own gate | over `0 <= t < R/2` **bit-identical**. Over the hit: judge **<= 0.5x that drum's own 0–3 dB stroke-to-stroke scatter**, i.e. **<= 1.39** kick, **<= 1.10** snare, **<= 1.35** tom1, **<= 3.08** plates [E]; **SNR over 50 ms >= 20 dB on membranes, >= 12 dB on plates** (corrected: the spine's flat 20 dB fails on the measured hat at 14.9 dB [E]); attack peak and the crest of the first 3 and 20 ms **= 0.0 dB**; first-5-ms correlation **>= 0.9999**. Measured today: 0.99 dB / 28.6 dB / exact [E] |
| 4 | **block-size independence, tolerance 0** | blocks of 1, 7, 37, 64, 256, 333, 512, 4096 and ragged splits give the **same bits**, for one hit and for eight overlapping hits on four pads. Needs the counter PRNG and the 16-sample control grid |
| 5 | **offline equals real time** | the same bits, with `set_offline` honoured |
| 6 | **parallel equals serial** | `process_par` equals `process`, and the pool run backwards gives the serial bits |
| 7 | **rest, and as good as new** | `at_rest()`'s three parts: writes nothing; suspension is exact; it renders what a freshly reset unit renders. A ringing band, a glide in flight, a held controller — none at rest [A] |
| 8 | **the edit is a wire at its fixed point** | `T[e]` with every ratio 1 is **bit-identical** to `e_d`; `latency()` is **0** at defaults and 127 samples once the tilt bank runs; a +1 st then −1 st round trip within −60 dB |
| 9 | **`vary = 0` repeats to the bit; `vary > 0` stays inside the source's spread** | two hits at one velocity identical at 0; 64 hits' third-octave spread inside **1.0–2.9 dB** (firm) at 100 %, and never 0 [K/L] |
| 10 | **the ladder morphs, never sums** | the rendered level is **monotone over 17 velocities** through `CantusApp::assemble`; a rung's own velocity renders that rung within **0.1 dB**; a held-out-rung test predicts a stroke the ladder was not given and is held to the measured ceiling (a real stroke 3–6 dB away already costs 2.9–3.8 dB [E]) — **never allowed to claim better** |
| 11 | **the law beats rescaling, and only where it should** | the shrunk law's extrapolation error **<= the nearest-hit-rescaled baseline** on kick, snare and tom over DRSKit's ladder, with [K]'s numbers as the recorded reference (**3.34 / 2.63 / 4.10** against 3.83 / 2.72 / 4.58); and at **one** anchor the law is **not** claimed to beat a gain change (+0.02 dB [E]) |
| 12 | **the exactness extent** | on a built groove with known onset times: `R` and `extent` never reach past the next onset; **no stored `E_low` sample contains energy from a later hit** (my own [J] measure as the assertion: the share after the next onset is **0.0 %**); and the judge of the clone against the **isolated** stroke, not against its window, is reported |
| 13 | **the families** | the kick's eight strongest get a head family within **5 %**, tom 1's strong ones within **3 %**; the room's 70.3 Hz and the toms' 61–65 / 121.7 / 179 Hz labelled **foreign** on a kick — the exact partials model 5 swallowed [L]; `Explained >= 60 %` on a drum, under 30 % allowed on a plate |
| 14 | **an edit is a real change** | moving `Strike` moves a tom's (1,1)/(0,1) ratio by **>= 6 dB** (model 5's 3 dB/oct tilt could not [L]); `Tune +12 st` moves every head mode and leaves the shell's air behind; `Ring −30 %` moves the noise field through `E(t)` |
| 15 | **the "iuuu" guard** | no band of a struck piece climbs more than **3 dB** over its running minimum after 1 s [L]; the tail fit stops at the source's own floor |
| 16 | **outside source: the maths against published numbers** | ESPRIT on synthetic damped sinusoids: f within **0.05 Hz**, tau within **1 %**, a within **1 %**, phi within **0.05 rad** at 20 dB SNR [S]; `J_m` zeros against **Fletcher & Rossing and Abramowitz & Stegun** (1.84118, 3.05424, 4.20119, 5.31755) — the published table, never our own emulation |
| 17 | **outside source: DRSKit 2.1 (CC BY 4.0)** | 10 named strokes (kick/snare/tom/closed hat/crash, soft and hard; `tests/fixtures/vestigium/` holds the **paths into the installed pack plus their SHA-256**, never committed audio — MDB, TRIOS and MUSDB are NC/SA and can never ship [A]): test 3's thresholds on each; and the WAV reader against DRSKit's own **24-bit bytes**, not against our writer |
| 18 | **outside source: the recorded groove** | 14 instants of `ritmo-figura-grabado.wav`: **Fit <= 2.0 dB mean, <= 3.0 dB worst** (measured 1.67 / 2.96 [E]); correlation 1.000 on every one; **and** test 12's extent assertion on the same file |
| 19 | **outside source: the container** | a `VES1` file round-trips **byte for byte**; a file written by the encoder is read by a **separately written reference reader driven from the published field table, never from the encoder** (round 36's HUI tables are the recorded failure [L]); truncated, hash-broken, future-version and wrong-rate files each **refused with their own reason** |
| 20 | **our judge equals the house judge** | the Rust judge within **0.05 dB** of `tools/tympanum-phys/pair.py` on the same files; **and a harness guard that the judge scores a time-reversed attack at 0.00 dB** [S], so the blindness the attack measures exist for is itself asserted |
| 21 | **the attack measures** | the crest of the first 3 and 20 ms, the 0.1 ms envelope's rise and the first-5-ms correlation computed and asserted **for every delivery**, because the judge is exactly blind to a reversed attack [S] |
| 22 | **rates** | the clone of the same hit at 44.1, 48 and 96 kHz agrees within **0.3 dB** in the judge; `E_low`'s decimation in Rust (the engine's Kaiser sinc) agrees with the Python prototype's `resample_poly` before the fixture is blessed |
| 23 | **the checkpoint image** | `fork()`'s real bytes within **10 %** of `approx_bytes` at 44.1/48/96 kHz, **and the number stated from the start** — the contract's 2 KB stub has been a lie twice (Fides 1 347 KB, Tympanum 7 171 KB [A]). The model is a shared `Arc`, so a fork is the voices only; state the figure |
| 24 | **`rt_memory`** | not one allocation on the audio thread across configure-again, play-from-stop, stop and play again, with a 16-piece kit loaded; plus **a clone's model swapped while playing allocates nothing** |
| 25 | **cost** | the bench's `inst.vestigium.v{1,8,32}`; **<= 1.2x / <= 0.9x Tympanum at 8 / 32 voices, timed in the same bench run** against a reference timed beside it [L] |
| 26 | **the Commands** | every gesture is one `Batch` whose inverse restores the project exactly; appended seeded arms in `undo_invariants.rs`; `AutoTarget::command` the exact inverse of `value_of_command` for every new key [A] |
| 27 | **the job** | progress monotone; a cancel stops **between blocks**; a panic becomes a failure, not a hang; **Stop leaves the project exactly as it was**; another project opened mid-job drops it (the epoch, ADR 0149); a missing or moved source is **said**, never skipped; two Cantus processes sharing one data folder leave each other's work alone |
| 28 | **honesty** | a hit the separation says is 50 % alone produces an `Alone` number within **5 points** of the mask energy; `Clean` within **1 dB** of the census; **and `Alone` tracks the true per-hit SDR within 2 dB** on a groove built from DRSKit strokes with known ground truth (§10 E2 — the spine's own attempt at this **failed**, and the number is still unmeasured) |
| 29 | **e2e: the pick** | listed in the picker in **both languages** on the Drums and Samplers shelves; chosen through `CantusApp::assemble` + `apply_pick`; the model stored; a phrase played through the real processor block by block and **heard**; a factory preset applied as the browser applies it; every view opened. The `fides_pick_e2e.rs` template [A] |
| 30 | **e2e: the clone flow** | a real file dropped through the real drop path (and `dropped_files` **cleared**, so the arrangement does not also import it); the job polled as the app polls it; the pads appear; a phrase on them **heard**; the brought-back part played; **one Ctrl+Z restoring the project exactly** (deep equality); Stop mid-job changing nothing; another project mid-job dropping it; a pad merged and undone; the model file moved away giving silence with the reason and the path, and *Find again…* restoring it |
| 31 | **UI lints** | `kit_lint`, `fx_lint` with both picture files listed, `inst_faces`, `button_words`, `learn_everywhere`, `modulate_everywhere`, the scroll and scale sweeps, `shoot_inst_faces` in both themes at 100 % and 200 %; `contrast_failures` green in **all twelve presets** |
| 32 | **i18n, schema, notices** | every English key present in Spanish; `schema_91_keeps_a_clone` and every older fixture loading; `xtask notices --check` green |

A delivery closes only on a **blind ABX** on the owner's own page (`tools/vestigium/listen.py`,
`tools/tympanum-phys/listen_page.py`'s shape): each recorded hit beside its clone at one
loudness plus four trials a pair, and the delivery passes when he gets **fewer than 12 of
16** right — Tympanum's own gate [L].

---

## 8. Files

### New, its own

| file | purpose | ~lines |
|---|---|---|
| `crates/cantus-dsp/src/vestigium.rs` | the public surface: `Clone`, `Piece`, `Rung`, `fit`, `Voice` | 260 |
| `crates/cantus-dsp/src/vestigium_modal.rs` | heterodyne, decimate, covariance ESPRIT (narrowband D1, wideband D4), the two guards, prune, refit, glide | 320 |
| `crates/cantus-dsp/src/vestigium_families.rs` | `J_m` zeros by Newton; family labelling; split twins; the three foreign tests; the damping law and its per-mode residuals | 300 |
| `crates/cantus-dsp/src/vestigium_bands.rs` | the third-octave bank, per-band frame lengths, the `E(t)` driver, envelope pack/unpack in dB on the log grid, the round-trip calibration | 280 |
| `crates/cantus-dsp/src/vestigium_exact.rs` | `E_wide`, `E_low`, **the extent rule** (§4.5), the power-complementary windows, the linear-phase `T[e]` tilt bank | 260 |
| `crates/cantus-dsp/src/vestigium_store.rs` | the `VES1` container: encoder, decoder, model hash, **the published field table the reference reader is written from** | 280 |
| `crates/cantus-dsp/src/vestigium_voice.rs` | the real-time voice: rotators, bank, cursors, Room, the 16-sample grid, the counter PRNG, `at_rest` | 320 |
| `crates/cantus-dsp/src/vestigium_ladder.rs` | rung selection, the morph, the shrunk law, the class priors, the variation draw, the honest range | 260 |
| `crates/cantus-dsp/src/vestigium_priors.rs` | the measured class prior tables (data) | 160 |
| `crates/cantus-dsp/src/vestigium_find.rs` | onsets (`onset::detect` plus band-wise flux and the backwards refinement), the cleanliness census, grouping features, k-means | 300 |
| `crates/cantus-dsp/src/vestigium_isolate.rs` | supervised NMFD, bootstrapped templates, Wiener masks, the `Alone` figure | 290 |
| `crates/cantus-dsp/src/vestigium_judge.rs` | the house judge in Rust + the three attack measures, so the gate runs in CI | 220 |
| `crates/cantus-core/src/inst/vestigium.rs` | the model: `params!`, `ix::`, `NAME_KEY`, `ICON`, `READY`, `SOURCES`, `SET_KEYS`, the stepped-key name arrays, the `p{n}.`/`o{n}.` splitting, `is_text_key`, `is_asset_key` | 320 |
| `crates/cantus-core/src/vestigium_ops.rs` | the pure batch builders (a clone lands, a tick moves, a group splits or merges, a partial to Room, the part), each with its inverse by construction | 260 |
| `crates/cantus-engine/src/inst/vestigium.rs` | the `InstrumentUnit`: `values`/`settings`/`settings_from`, `CTRL`, `fork`, `at_rest`+`skip`, `snap`, `process_par`, `set_tuning`, `latency`, telemetry, the asset path | 340 |
| `crates/cantus-ui/src/views/inst/vestigium.rs` | the editor: Pads, Pad, Matrix; the drop target; progress and Stop | 300 |
| `crates/cantus-ui/src/views/inst/vestigium_pad.rs` | the Pad view's cards, the mode table and the honesty card | 280 |
| `crates/cantus-ui/src/views/inst/vestigium_draw.rs` | the waveform strip with its ticks; the layer and strength pictures | 260 |
| `crates/cantus-ui/src/views/inst/vestigium_presets.rs` | `FACTORY_PRESETS` (24) | 140 |
| `crates/cantus-ui/src/vestigium_run.rs` | the app side: the drop, the job on a worker (stages, `Arc<AtomicBool>` cancel between blocks, `Arc<WorkDir>`, the epoch), the result as one `Batch`, *Find again*, *Move with the project* | 320 |
| `crates/cantus-ui/src/vestigium_store.rs` | `Clones/<project stem>/`, the content key, the 4 GiB prune behind a lock, wired from `assemble` | 220 |
| `crates/cantus-ui/src/kit/skin/vestigium.rs` | the face sheet | 130 |
| `crates/cantus-ui/locales/areas/vestigium.{en,es}.txt` | both locales | 2 x 200 |
| `crates/cantus-dsp/tests/vestigium_*.rs` (5 files) | tests 1–22 | 900 |
| `crates/cantus-engine/tests/inst_vestigium.rs`, `vestigium_image.rs` | the unit contract, the fork's real bytes | 480 |
| `crates/cantus-ui/tests/vestigium_pick_e2e.rs`, `vestigium_clone_e2e.rs` | tests 29, 30 | 560 |
| `tools/vestigium/{judge,listen,abx,report,census}.py` | the gate, the listening page, the blind test, the published report, the census — committed and named in `DEVELOPING` §4 [L: tools go in the repo] | 480 |
| `docs/adr/0169-vestigium-the-drum-clone.md` | the unit, with a *What the tests hold* section | 220 |
| `docs/adr/0170-the-exactness-layer.md` | the vestigium, the `T[e]` fixed point, the power-complementary hand-back rule and **the extent rule** — a decision of its own, because other units will want it | 140 |
| `docs/manual/{en,es}/vestigium.md`, `docs/round4N/vestigium.md`, `research/instruments-next/drum-cloning.md` | the manual, the round's report, the research note (published literature only) | 700 |

**~7 000 lines of code and tests** plus ~1 300 of docs and tools.

### Existing, touched — and only by appending

| file | why | size |
|---|---|---|
| `crates/cantus-dsp/src/lib.rs` | the `pub mod` lines | 2 |
| `crates/cantus-dsp/src/pulsus_struck_uneven.rs` | make `eigen` **`pub`** (verified `pub(crate)` at :136 [C]). **Another builder owns `pulsus*.rs`**, so this one word is **asked for in the contract commit, never taken**; if refused, `vestigium_modal.rs` carries its own copy of the same 60-sweep Jacobi (~60 lines) and nothing is blocked — but a reviewer must be told the duplication was **chosen** | 1 word, or 0 |
| `crates/cantus-dsp/src/chorda.rs` | lift `chorda_modekit` out of `#[cfg(test)]` (verified at :143–145 [C]) so its complex Jacobi, rooting and solve are usable. **No render changes, no golden hash moves** — also the Chorda owner's to grant | 2 lines, or 0 |
| `crates/cantus-core/src/inst/mod.rs` | the variant, the `dispatch!` arm, arms in `stored_versions`, `automatable`, `has_outputs`, `sounds`, `is_text_key`, `is_asset_key` | ~10 |
| `crates/cantus-core/src/lib.rs` | `pub mod vestigium_ops;` | 1 |
| `crates/cantus-engine/src/inst/mod.rs` | the `make()` arm and a sized `UnitKind::Clone { pieces, voices }` built off the audio thread | ~12 |
| `crates/cantus-ui/src/views/inst/{mod,frame}.rs` | the module line, the slug map, per-project cleanup (ADR 0149), the five dispatch arms | ~14 |
| `crates/cantus-ui/src/kit/skin/instruments.rs` | one table arm | 1 |
| `crates/cantus-ui/src/i18n.rs` | the two `include_str!` lines | 2 |
| `crates/cantus-ui/src/picker_catalog.rs` | one row (Drums, Samplers) | ~5 |
| `crates/cantus-ui/src/inst_choices.rs` | the words for the stepped keys | ~14 |
| `crates/cantus-ui/src/samples_drop.rs` | one `Target::Clone { track, pad }` variant (the enum is at :16 [C]) | ~6 |
| `crates/cantus-ui/src/app.rs` | the store's prune and the job service wired from `assemble` | ~4 |
| `crates/cantus-ai/src/tools_args.rs` | the `INSTRUMENTS` row, the `native_id` arm, a `clone_drum` tool; the MCP golden re-dumped | ~8 |
| `crates/cantus-project/src/format.rs` | `SCHEMA_VERSION` 91, `migrate_90_to_91`, its history line, the fixture | ~14 |
| `crates/cantus-core/tests/undo_invariants.rs` | one appended seeded test a gesture, **at the end of the file only** | ~110 |
| `crates/cantus-bench/src/kernels.rs` | the bench name arm | 2 |
| `crates/cantus-ui/examples/shoot_inst_faces.rs` | the slug in `UNITS` | 1 |
| `crates/cantus-ui/tests/fx_lint.rs` | the two picture files in its list | 2 |
| `crates/cantus-engine/tests/inst_contract.rs` | the `per_kind!` arm and the `ALL.len()` count (**11 -> 12**, :1080 [C]) — **the ALL commit only** | 2 |
| `web/src/units_data.rs`, `README.md`, `docs/{BACKLOG-excellence,beta-checklist,DEVELOPING,STATUS}.md` | the showcase, the hand steps, the tools, the handoff | ~170 |

**Not touched, by the brief and by ownership:** `crates/cantus-dsp/src/pulsus*.rs` beyond the
one visibility word asked for, `tools/tympanum-phys/` (read and called, never edited),
`stretch_hpss.rs`, `onset_drums.rs`, every other instrument's files, and the shared UI kit's
widgets. The unit brings its own ESPRIT, bank, judge and detector rather than promoting another
builder's private code mid-round while round 43's golden hashes are in flight; merging the three
ESPRITs into one public `cantus_dsp::modal` is written down as later work. **The mechanical check
at every commit:** `git diff --stat` shows no `pulsus`, `tympanum`, `stretch_hpss` or
`onset_drums` file changed, `DSP_VERSION` unmoved, every existing golden hash green [K's
discipline, adopted].

---

## 9. Deliveries

| # | what the owner hears or sees | its tests | days |
|---|---|---|---|
| **D0. The contract commit** (the orchestrator's) | nothing: the scaffold. The kind exists everywhere and sounds nowhere. | the workspace builds, clippy `-D warnings` clean, every old fixture loads, `v91.cantus` at `SCHEMA_VERSION`, `READY = false`, nothing in `ALL`, empty locale files with their two `include_str!` lines, `BUILDING.md` naming one owner per hot file | **1** |
| **D1. One hit, cloned exactly** | he drops a recorded kick, then a snare, and hears the clone **beside the original** with one keystroke — A/B, gain-matched, same key — and is asked to try to tell them apart. The card reads *Fit 0.9 dB · Kept 40 ms full band + 1.0 s under 200 Hz · 6.3 kB · Clean −30 dB · learnt from 1 stroke · honest −6…+3 dB*. | 1–9, 12, 16–24, 27, and the **gate**: judge **<= 0.5x the drum's own 0–3 dB scatter** (<= 1.39 kick, <= 1.10 snare, <= 1.35 tom1, <= 3.08 plates), **SNR₅₀ >= 20 dB membranes / >= 12 dB plates**, the attack **bit-exact**, on 10 DRSKit strokes and 14 groove hits. Then the **ABX: fewer than 12 of 16** | **6** |
| **D2. The strength ladder** | he drops a whole snare track and the pad answers velocity across exactly the range it heard. The ladder shows every found stroke by strength — kept ones filled, refused ones hollow with the reason under each. Playing outside turns the meter amber and the readout says **extrapolated**. | 10, 11, 9, plus a **held-out-rung** test that predicts a stroke the ladder was not given and is held to the measured ceiling — never allowed to claim better than a real stroke 3–6 dB away (2.9–3.8 dB [E]) | **5** |
| **D3. The whole kit, and the part** | he drops the two-bar groove and gets eight pads with a kit on them **and the groove on a lane beside them**, playing the recording back from the model. Each pad carries **three** numbers: Fit, Alone, Clean — and the extent it kept, which differs per pad because the gaps differ. | 12, 18, 28, 29, 30; the detector's recall and timing on a built groove with known truth; the grouping gated by E4 with split/merge by hand as the standing fallback; the separation held to the measured SDRs [S] | **8** |
| **D4. The drum as a drum** | one pad tuned down 3 semitones and damped — still **that drum**, because Strike moves the mode weights and Ring moves the noise through `E(t)`. The mode table names what was found, the room's partial marked foreign with one click to Room. Repeated notes stop sounding like a sampler. `Report…` prints the per-pad table. | 13, 14, 15; the wideband modal path (E3 first); variation against the kit's own spread; the container's reference reader (19); the report's numbers **re-derived independently** by `tools/vestigium/judge.py` so the published figure cannot drift from the renderer | **6** |
| **D5. A full mix** | he drops a song. The drums come out through the separation Cantus already ships, then the kit. A kick asked for straight from a mix is **refused**, in a sentence, with the button that separates first. | the existing stems e2e plus a refusal test, with the measured collapse asserted as the reason the refusal exists (kick SDR 7.2 -> 0.87 dB under a bed [S]); an `.mp3` dropped gets a clear refusal naming the eight formats that work [A] | **4** |
| **D6. The ALL commit** | the unit appears in the picker for everyone, its face in both themes at 100 % and 200 %, 24 presets, the manual in both languages, a card on the site. | `READY = true` and the kind in `ALL`, which switches on ~20 kind-wide tests at once; the picker row; the agents' row with the MCP golden re-dumped; `inst_contract`'s `per_kind!` arm and its count; the null corpus's `inst.vestigium.*` and the bench measured on a quiet machine; 25, 31, 32; the fresh-spec serialisation caveat from Arcus's report [A] | **2** |

**32 builder-days. That is a round of its own**, and the house rule is that rounds stay small —
two or three features, not five [CLAUDE.md]. So, plainly: **D0–D2 (12 days) is one feature of
this round, D3 (8 days) the second, and D4–D6 a follow-on round.** D1 and D2 merge into
integration early so the integrated-tree review runs after D2 rather than at the end, which is
the house rule the cross-feature bugs paid for [CLAUDE.md §5]. The estimate is deliberately
larger than `design-kit`'s 20 days for a comparable scope and smaller than
`design-physical`'s 48, and it sits inside analysis-assets' own 24–37 day range for "a
defensible one-hit cloner with a number behind it" **while including the kit, the ladder and the
part** — which that estimate did not, because it assumed an SVD had to be written [A]. Avoiding
the SVD (§3.5) is what pays for them.

### What waits, deliberately

1. **Handing a clone's hits to Tympanum's physical identification (model 7).** The right order:
   this unit ships the hits, the groups, the cleanliness figure, the families and the strength
   law in `VES1`; a later round reads that file in `tools/tympanum-phys` and fits model 7's
   parameters to it, so a user's own drum becomes a *struck* drum, tunable past what was ever
   recorded. **It must not be attempted now**: model 7 is mid-flight, its soft strokes are
   6–24 dB too bright in the first 20 ms and the cause is "not understood" [L], and its decisive
   steps were an engineer's judgement on takes a user will not have (which microphone is on
   which head, which partial is the room, which solution family) [L]. `design-physical` budgets
   12 days for this hand-off; chaining to it now would inherit a fault we cannot yet fix.
2. **Merging the three ESPRITs** (ours, `chorda_modekit`'s test-only one, `tympanum-phys`'s
   Python one) into one public `cantus_dsp::modal` — after this round, when no golden hash is in
   flight.
3. **Multi-microphone de-bleed** beyond the honest `Alone` number. The prize is measured (a
   snare stands only 2.6 dB above the hi-hat mic during its stroke [L]) and a mixing-matrix NMF
   over 2–11 channels is a round of its own.
4. **A Cantus-owned per-piece separator** trained on StemGMD (CC BY 4.0, 1 224 h) to replace
   NMFD's 1.8–3.4 dB on toms. LarsNet reaches oSDR 17.91 dB against NMFD's 11.02 but its weights
   are CC BY-NC 4.0 and cannot ship [S]. A research round.
5. **The unit as a CLAP/VST3 instrument.** Four named gaps stand in the way: a `Processor` over
   `InstrumentUnit`, a `NativeSpec` state serialiser, note-expression plumbing, and reaching the
   content folder with no `settings.json` [A]. Already written down in BACKLOG §6a.
6. **MP3 import.** `symphonia` with the `mp3` feature is in the tree but only in
   `cantus-export` [A]. Until it is wired, an `.mp3` gets a clear refusal naming the eight
   formats that work.
7. **Rolls, brushes, rimshots, cross-sticks.** No model exists anywhere [L]; the clone keeps
   them as their own pads learnt from their own hits, which is honest and is all anyone offers.

---

## 10. Risks, and the experiments that retire them

| # | risk | the experiment |
|---|---|---|
| **R1** | **The owner hears the clone as a sampler, not an instrument.** The whole angle bets that keeping the strike verbatim is what his ear wanted when it threw out model 5. If he wanted *synthesis*, this design answers the wrong question. | **E1 below. It decides the round and it needs no Rust.** All three designs made this their R1 independently. |
| **R2** | **The exactness is a lie on a groove.** The clone is faithful to a window holding several drums, and `Fit` cannot see it. | Half-answered here: §4.5's extent rule removes the 1 s `E_low` fault I measured [J]. The other half is `Alone`'s honesty, and it is **still unmeasured** — the spine's own attempt **failed** (its 40 ms classifier labelled all 14 groove instants "tom1", so the TRUE column in `groove.out` compares kicks against a tom and is meaningless [E]). **E2.** |
| **R3** | **The modal fit is not deterministic across machines**, so a clone's file differs by platform and golden hashes move. | Run the covariance-form ESPRIT over 200 DRSKit strokes on Windows and in WSL and require **bit-identical** poles. The ingredients are `+ − * /` and `sqrt` only — which is why the existing Jacobi solvers are written that way [A] — but it must be proved, not assumed. Second arm: against numpy's `eigvals` to 0.1 Hz and 1 % in tau. **E8.** |
| **R4** | **The wideband pole extraction is ill-conditioned.** The spine proposes Durand-Kerner on a degree-24 characteristic polynomial, which is exactly what analysis-assets called unusable past a handful of poles [A]. | **E3.** D1's narrowband route (order 2–4 per peak, 12x12) does not touch this, and wideband is deliberately in D4, so the risk cannot delay the first two deliveries. |
| **R5** | **Unlabelled grouping fails**, so D3's kit comes out with the kick split in two and the ghosts as a ninth drum. Measured to fail at k = 4 on the house file [K]; nobody prototyped it properly [S]. | **E4.** Bounded by design: if it fails, D3 ships with the pads grouped by hand (split/merge on the face, each one command) and automatic grouping becomes a later delivery. The delivery still stands. |
| **R6** | **The bootstrapped NMFD templates are much worse than templates from isolated strokes.** Every SDR science measured used isolated one-shots of the same kit [S]. The whole kit path rests on this one step. | **E5.** 1 day of Python, before D3 starts. |
| **R7** | **The `E(t)` driver makes an edit wrong rather than right.** It fits a band's shape better than two free exponentials in 7 of 9 strokes, but forcing the parametric form cost up to **+4.8 dB** when the stored ratio was removed [P]. | With the ratio stored (so defaults are exact), move `Ring −30 %` and `Tune +5 st` on a studied kick and compare against a **true physical reference** — Tympanum model 7's own kick integrated at two head tensions, since DRSKit offers one tuning. Gate: the edited clone within **4 dB** of the physical drum's spectrum per third octave and window. 2 days, in D4. |
| **R8** | **The tilt operator's phase.** Linear-phase FIRs make `T[e]` a clean per-band tilt and a true wire at defaults, but cost 255 taps a band and 2.6 ms of declared latency; IIR band-passes cost nothing and smear once edited. `sibilus_split`'s own doc says an IIR crossover cannot have both [C]. | Render eight hits with each operator at ±6 dB on three bands; measure the magnitude response against the intended tilt and the group delay ripple; ABX the two. If the smear is inaudible, take the IIR and save the taps and the latency — and **say in the ADR that it was chosen, not overlooked**. Half a day, in D4. |
| **R9** | **The seam is audible** where the kept span hands back to the band layer. My spine found a 2 dB fault of exactly this kind at R = 6 ms [E] and the fix is measured only in the judge, which is blind to the attack [S]. | A seam-specific measure: the derivative of the 0.1 ms envelope in dB across the hand-back, required to stay inside the recording's own; plus eight hits in the ABX page with the hand-back deliberately placed at 20, 40 and 80 ms. If a seam is heard at every R, the answer is a longer `E_wide` and the cost is linear and known: **96 B a millisecond**. Inside D1. |
| **R10** | **A plate cannot be cloned usefully.** Measured from four directions: scatter flat at 5.4–6.2 dB at every strength distance [E]; the first 5 ms correlate 0.36–0.80 broadband [L]; partials add 0.37 dB on a crash [S]; the 4-anchor prediction is 10.43 dB [S]; and the shrunk law makes a hat *worse* than rescaling [K]. | **E7.** If a plate fails at 12/16, ship it as §4.7 says — one strength band, K = 4 kept takes below 1.5 kHz, the whole band envelope — with the pad saying *a cymbal is kept, not modelled*, and keep the modelling claim for membranes. Decided by the measurement, not in advance. |
| **R11** | **A free fit of a user's odd recording runs away** and produces a confident, wrong, loud clone. Science's snare fitted a tonal layer with +3.3 dB *more* energy than the hit before the guards [S]; model 7's parameters repeatedly sat on their bounds [L]. | **E6.** The best-designed experiment in the three designs, taken from `design-physical`: fit all 220 DRSKit hits plus 40 groove hits with the guards on and **count** the hits whose judge exceeds 5 dB, the parameters on a bound, and the hits with `Explained < 50 %`. Every one must produce a **named honest message**, never a bad clone; any that produces a clone instead is a bug to fix before D1 ships. |
| **R12** | **Storage grows past reason** once a real articulated kit is cloned: 6.3 kB a rung is measured, but 16 pieces x 8 rungs x 3 takes x 4 articulations is ~5 MB [E]. | Clone the whole of DRSKit (20 articulations, 11 microphones, ~26 takes each) and measure the file, the decode time and the save/load time against the 4 GiB cap and the prune. The lever is known, continuous and printed: `Exactness` at 50 % roughly halves `E_wide`, and §4.5's extent rule already shortens `E_low` on dense material. |
| **R13** | **Third octaves flatter us.** The house judge *is* a third-octave measure, so a third-octave band layer and a third-octave judge agree partly by construction [S], and 0.99 dB may be optimistic. | **E9.** The time-domain SNR columns are already an independent second measure and they agree (28.6 dB over 50 ms [E]), which is why the result is believable; this makes the belief checkable. |
| **R14** | **One rung's extrapolation gets used for everything**, because most users drop one sample and ±6 dB is narrower than a drummer plays. | Already measured, so this is not technical but a product question: a real stroke 18–21 dB away costs 8.2/5.9/9.4 dB [E]. Put the amber meter and the printed range in front of the owner at D1 and ask whether he would rather have a silent guess. If he would, we are shipping the field's dishonesty and should at least know we chose it. |
| **R15** | **The job breaks a project**: a 10-minute source, a cancel mid-NMFD, another project opened mid-job, two windows sharing the work folder. Freeze and audio-to-MIDI both paid for this [A]. | Tests 27 and 30 drive each case, reusing the recorded patterns (a `held.lock` swept at the next start, folder numbers counted per process, the project's epoch on the dialog, a cancel checked between blocks and per NMFD iteration), plus one hand run of a 10-minute source with its memory watched, on a Linux runner as well as here. Inside D3. |
| **R16** | **The model file is orphaned or stale.** `collect.rs` collects the audio pool only, not instrument asset paths [A], so *Save as* can silently break a kit. | Inside test 30: save to a new folder, confirm *Move the clones with the project* is offered and lands as one undo step, confirm a missing file is silence with the reason **and the path** shown, confirm *Find again…* restores it, confirm a file edited behind our back is refused by its hash with its own message. |
| **R17** | **The licence boundary is breached.** Any algorithm derived from a GPL reference must live in `cantus-ui`, never in MPL `cantus-dsp` — the mastering assistant is the worked precedent [A]. | A read of every source each `vestigium_*.rs` cites, **before the contract commit**, with the citation in the file's header. What is cited here is literature, not code — ESPRIT/ESTER, Serra and Smith's SMS, Verma and Levine's transient layer, Fitzgerald's median HPSS, Smaragdis's NMFD, Aramaki's damping law, Fletcher & Rossing — and nothing is copied from a GPL implementation. `xtask notices --check` green. |
| **R18** | **Another builder's bits move.** `pulsus*.rs` has an owner and round 43's golden hashes are in flight (model 7 landed 2026-11-28). | §8's mechanical check at every commit, and the two visibility words are **asked for, never taken**, with a stated fallback that blocks nothing. |
| **R19** | **Rights.** A user clones a commercial record. The field's practice is silence — Rare DSP has no licence text at all and `raredsp.com/terms` is 404 [Pr]. | Not an experiment: **decision 3**. The design's own part is structural and already decided — the clone **names** its source with its SHA-256 in every project and in every exported model and never copies its audio in, so what a clone came from is always answerable, which is more than any product in this field offers. |

### The experiments, in the order to run them

| # | experiment | cost | why now |
|---|---|---|---|
| **E1** | **The ABX that decides the round.** Build four rungs of the exactness ladder for eight DRSKit hits and six groove hits — (a) the free parametric fit, (b) `E20`, (c) `E40 + E_low` at the §4.5 extent, (d) `E40 + E_low` at a flat 1 s — and ABX each against its recording, 16 trials, on the owner's own page. `design-exact`'s `exact.py` already builds (a)–(d); only the extent rule is new. **Fewer than 12 of 16 on (c) retires R1 before a line of Rust is written**, and (c) against (d) is the audible test of my own measurement. Round 40's ladder never offered this rung — its best attack was minimum-phase, which the measurements say is exactly what misses the arrival time [L] — so this is new information whichever way it falls. | **< 1 day** | **first, before anything** |
| **E2** | **`Alone`'s honesty.** Build a groove from DRSKit strokes with **known ground truth**, clone each hit, and require `Alone` to track the true per-hit SDR within **2 dB**. This is the measurement the spine attempted and failed [E], and it is what makes D3's honesty claim true rather than decorative. | 1 day | before D3 |
| **E3** | **The modal fit without an SVD.** The covariance-form ESPRIT at order <= 32 in Python, against numpy's `eigvals` on 200 DRSKit strokes: poles to 0.1 Hz, tau to 1 %. **And the pole-extraction conditioning at k = 8, 16, 24** (R4) — the one thin part of the feasibility claim. Report the time for a 144x144 Jacobi. | 1 day | before D4; D1 does not need it |
| **E4** | **Grouping purity.** Cluster the 24 groove instants and 100 DRSKit strokes on §3.3's features and score against the known labels: **>= 90 % purity on kick/snare/tom**, plates allowed to merge. Then over 12 grooves built from DRSKit with varying tempo, ghost density and cymbal presence, count the hand gestures needed: **median <= 1, worst <= 3**. (E4b: the backwards onset refinement against known times — **median <= 2 ms, worst <= 6 ms**.) | 1 day | before D3 |
| **E5** | **Bootstrapped vs isolated NMFD templates.** Separate a built groove twice and compare per-drum SDR and the end-to-end judge. Pass if the bootstrapped route is within **1.5 dB of judge** on kick, snare and hat. | 1 day | before D3 |
| **E6** | **The runaway census.** All 220 DRSKit hits (20 articulations x 11 microphones) plus 40 groove hits with the guards on; count the judge > 5 dB, the parameters on a bound, the `Explained < 50 %`. Each must yield a **named message**, not a clone. (E6b: the families' share labelled and mislabelled on groove hits and through NMFD, taking the isolated-stroke labelling as truth — **>= 60 % labelled, <= 10 % mislabelled**.) | 2 days | before D1 ships |
| **E7** | **Can a plate be cloned?** Clone a closed hat, an open hat and a ride and ABX each. The fallback is written (§4.7) and the judge budget differs; this decides whether even that is enough. | half a day | inside D1 |
| **E8** | **Determinism.** The covariance ESPRIT's poles **bit-identical** on Windows and in WSL over 200 strokes. | half a day | before the fixture is blessed |
| **E9** | **Is the judge flattering us?** Re-judge the six strokes with an independent loudness-domain measure (a gammatone bank with an excitation-pattern distance) and require the **ranking** of the ladder's rungs unchanged. | 1 day | before the published report |

---

## 11. What was verified only in Python, and what nobody has heard

Said plainly, as the house requires [CLAUDE.md].

- **Nobody has listened to anything.** Every number in this design is a measurement. The clone
  has never been rendered to a file and played to a human. E1 exists to fix that first, and
  until it has run, this design is a hypothesis with good arithmetic behind it.
- Every result is from **Python prototypes at 48 kHz** (44.1 kHz for `design-kit`'s law
  measurements), reusing the science team's `sig.py`/`model.py`. **No Rust was written, no build
  run, nothing in `F:/projects/daw-r43/tympanum` was changed** — it was read only, and the
  file:line citations marked [C] are a snapshot of 2026-11-28, on a branch another live session
  is committing to.
- The run-time cost per voice (§4.1) is an **operation count, not a measurement**. The analysis
  run times (§3.7) are **projections** from the Python prototype, not measurements.
- **`Alone` is unmeasured** (E2). **Grouping was not prototyped properly** (E4). **The
  bootstrapped NMFD templates were never tested** (E5). **The backwards onset refinement is
  unimplemented and unmeasured** (E4b). **The multitrack bleed route is unmeasured** and is
  deliberately not in any delivery of this design.
- The whole-hit time-domain SNR headline of 18.4 dB **hides a 3.6 dB worst case on a closed
  hat**, and the 28.6 dB over 50 ms hides 14.9 dB on the same stroke [E, verified]. That is why
  §7 test 3 gates plates separately, and why §4.7 says a cymbal is kept rather than modelled.
- `E_low`'s decimation uses `scipy.signal.resample_poly` in the prototype; the Rust version uses
  the engine's own Kaiser sinc, and the two must be shown to agree before the fixture is blessed
  (test 22).
- Nothing was measured on a cymbal's long tail beyond the judge's 1 s window; a crash rings for
  6 s in DRSKit and the plate judging to 8 s was not run.
- The exactness extent rule (§4.5) is measured **only on one groove file**, 23 onset pairs. It
  is the right shape and the direction is unambiguous, but the thresholds (0.75 x the gap, the
  −18 dB cleanliness crossover) are chosen, not fitted. E2 and E4 give them a second file.

---

## 12. The name

**Vestigium** — *the trace a real thing left*. VES-TI-gi-um; Spanish *vestigio*, English
*vestige*, both everyday words, so the meaning lands in both locales with no gloss. **Verified
free in the worktree** (`crates/`, `docs/adr/`, `web/src/`, `tools/`: zero hits) [C].

Why it, out of the eight the three designs proposed:

- It names **what a recording is** — not the drum, the trace the drum left — and therefore names
  what the unit reads. *Calco* ("a tracing") and *Imago* ("a likeness") name the **output**, which
  is the weaker half of the idea; *Geminus* ("the twin") claims a likeness the measurements do not
  yet earn.
- **The unit and its mechanism share one word.** The stored exactness layer *is* the vestigium
  (§4.2), and `design-exact` says so itself: *vestigium* "is the right internal name for the
  exactness layer whichever product name wins". In this synthesis that layer is the whole thesis,
  so the product should carry its name.
- It is honest in a way the others are not. A vestige is partial by definition — which is exactly
  what the unit returns, and exactly what every number on its face admits.
- Four syllables is long, but the house already ships *Comparatio* (five) and *Tympanum* and
  *Exemplar* (three each), so it is in style beside Fides, Arcus, Nitor, Chorda and Aula.

**The fallback, if the owner wants two syllables: `Calco`** (KAL-ko, Latin *calcō* "I trace
over", Spanish *calco* "a tracing") — same in both languages, and the only grep hits are
substrings inside unrelated words in `cantus-ara` [C]. The risk with it is semantic: Spanish
*calco* can read as "a slavish copy", which is the one thing the owner asked this unit not to be.

Names checked and avoided as taken: Speculum, Exemplar, Sectio, Comparatio, Tympanum, Chorda,
Arcus, Fides, Pulsus, Aula, Nitor, Purus, Sibilus, Aequalis, Spatium, Tabula, Fragor, Unda,
Calor, Modulus, Gravis, Lamina, Organum. Nothing of another product's name, look, presets or
code appears anywhere in this design; the only things read from outside were the published
description of the field and the papers.
