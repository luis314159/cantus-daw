# Tympanum's Spread and Wires — the study and the plan (before any DSP)

Branch `r51/tympanum-knobs` from `r51/f8-tympanum` `ebe8b4281`. Nothing built yet; no DSP
written. The measurements below are `tools/tympanum-fit/wires/study.py` over the installed
packs (Python, `F:/projects/cantus-refs/venv`), raw numbers in `wires-study.json`.

## Spread

**What there is.** `p{n}.spread` is stored on every song (`core/inst/tympanum.rs:299-305`,
default `SPREAD` 0.06) and copied into the pad's `scatter` (`engine/inst/tympanum_unit.rs:63`).
Only model 4 reads it (`dsp/pulsus_acoustic.rs:381,403`). Models 1–2 strike a measured table
with `tilt: s.position` (`dsp/pulsus.rs:898`), and the tilt shapes the bands and partials
(`pulsus_measured_tick.rs:443-448`, `:573-574`; model 6's onset `pulsus_measured_onset.rs:224-225`).

**The change.** For a measured *drum* (kick, snare, toms; never a cymbal or the hat), each hit
lands at `tilt = clamp(position + spread · u, −1, 1)`, with `u` in [−1, 1] drawn from the
hit's own seed (`HitCtx::seed`, `shape::hit_seed(seed, pad, tick, note)`: the same song, the
same scatter; a function of the note, not of the block or the thread). The chick (the foot)
is not a stick: unchanged.

**The default is not today's sound.** Today no hit scatters, but every song stores (or
defaults to) 0.06. With the change, every existing song's drums would vary hit to hit by up
to `3 · 0.06 · log2(f / 250 Hz)` dB: ±0.36 dB at 1 kHz, ±0.9 dB at 8 kHz (uniform, RMS about
0.5 dB at 8 kHz). That is small — the measured model already varies each band ±0.7 dB a hit
(`pulsus_measured_tick.rs:445`) — but it is not "not one sample": golden hashes move.
Options:

- **A (recommended).** Schema bump; the migration writes `p{n}.spread = 0` for every piece of
  every Tympanum in an older song (stored or not), so an old song plays bit-identically; a new
  instance keeps 0.06, a drummer's small scatter. Old songs reach it by raising the slider.
- **B.** `SPREAD` becomes 0 (no migration): every song unchanged, a new kit too; Spread is
  opt-in. Simpler, but the default kit then strikes one spot forever.
- **C.** Leave the default and accept the ±0.5 dB RMS change with a `DSP_VERSION` bump and
  the golden dump — not what the ruling allows without your word.

**Decided: A** (coordinator, 2026-12-26). A new kit keeps 0.06 only if it does not make
repeated hits sound uneven, measured (`tools/tympanum-fit/wires/spread_study.py`,
`spread-study.json`): the hit-to-hit spread of the Virtuosity kit's repeated layers, octave
band by octave band over the first 200 ms, at one strength (each band regressed on the hit's
level with a quadratic; the residual's standard deviation, in dB — an upper bound).

| piece (mic)            | layers | 89  | 177 | 354 | 707 | 1.4k | 2.8k | 5.7k | 11.3k |
|------------------------|-------:|----:|----:|----:|----:|-----:|-----:|-----:|------:|
| snare (snare mic)      | 33 | 1.52 | 1.08 | 2.48 | 0.68 | 0.81 | 0.86 | 1.01 | 1.04 |
| snare (overheads)      | 34 | 1.15 | 0.25 | 0.68 | 1.83 | 0.93 | 0.51 | 0.38 | 0.36 |
| kick (kick mic)        | 16 | 0.03 | 0.95 | 2.76 | 0.61 | 1.13 | 0.52 | 0.86 | 1.25 |
| kick (overheads)       | 12 | 0.29 | 0.04 | 0.64 | 0.50 | 0.27 | 0.50 | 0.35 | 1.68 |
| high tom (overheads)   | 16 | 0.21 | 0.02 | 1.29 | 1.35 | 1.75 | 1.22 | 1.48 | 1.93 |
| low tom (overheads)    | 16 | 0.08 | 1.10 | 1.53 | 1.39 | 1.59 | 0.96 | 0.74 | 0.74 |
| **model, Spread 0**    |    | 0.70 | 0.70 | 0.70 | 0.70 | 0.70 | 0.70 | 0.70 | 0.70 |
| **model, Spread 0.06** |    | 0.79 | 0.75 | 0.72 | 0.70 | 0.70 | 0.72 | 0.75 | 0.79 |
| model, Spread 0.10     |    | 0.93 | 0.82 | 0.75 | 0.71 | 0.71 | 0.75 | 0.82 | 0.93 |
| model, Spread 0.20     |    | 1.40 | 1.11 | 0.87 | 0.72 | 0.72 | 0.87 | 1.11 | 1.40 |

(The model's row: the measured voice's own ±0.7 dB per band, std 0.70, plus Spread's tilt,
uniform in ±spread at 3 dB an octave from 1 kHz: std `sqrt(3)·spread·|log2(f/1 kHz)|`.)

The real kit's hits differ by 0.36–1.93 dB in the highest band (median about 1.1) and by
0.68–1.83 dB around 1 kHz. Spread 0.06 adds at most 0.09 dB to what the model already
varies, at the band edges: every one of its values falls inside the real kit's range, below
the median of the real hit-to-hit spread. So 0.06 stays the new kit's value — it cannot make
repeated hits sound uneven. Spread 0.20, the slider's upper part, reaches 1.4 dB at the edges:
still inside the real range, a looser player. Caveat: only the jazz kit's recordings carry
enough repeated layers here (the studio kit's source, DRSKit, is not installed on this
machine); the number is a drum's, not a kit's.

### Spread's top: a sloppy drummer (measured; the reach fitted)

The coordinator asked that the slider's top be clearly audible and inside what a sloppy real
drummer does. `tools/tympanum-fit/wires/spread_top.py` (`spread-top.json`): the reference
recordings hold each drum struck at its centre and off it (Virtuosity's `center` and
`offcenter`, every layer). Taken as the two ends of a hand that lands anywhere between them
(a uniform wander), each band's hit-to-hit spread at one strength is
`sqrt(careful² + (centre-to-off-centre)² / 12)`:

| piece (mic)          | 89  | 177 | 354 | 707 | 1.4k | 2.8k | 5.7k | 11.3k |
|----------------------|----:|----:|----:|----:|-----:|-----:|-----:|------:|
| snare (snare mic)    | 1.74 | 1.48 | 2.81 | 0.68 | 0.87 | 1.09 | 1.27 | 1.34 |
| snare (overheads)    | 1.40 | 0.37 | 1.15 | 1.85 | 0.96 | 0.54 | 0.44 | 0.38 |
| high tom (overheads) | 0.57 | 0.15 | 3.22 | 1.62 | 2.41 | 1.77 | 1.69 | 2.06 |
| low tom (overheads)  | 0.19 | 2.50 | 1.60 | 1.48 | 2.22 | 1.59 | 0.78 | 0.88 |
| **model, top (±0.25 tilt)** | 1.67 | 1.29 | 0.95 | 0.73 | 0.73 | 0.95 | 1.29 | 1.67 |

What a real off-centre stroke changes is not a tilt: fitted on the model's line (3 dB an
octave from 1 kHz) the centre-to-off-centre difference leaves residuals of 1.5–3.4 dB — the
real change is in the head's modes (the snare's 354 Hz band +3…+5 dB, the high tom's +10 dB).
So the tilt is a stand-in, and the reach is **fitted** on the bands where the tilt acts most:
±0.25 of tilt puts the model at 1.67 dB at 89 Hz and 11 kHz, under the real sloppy maxima
there (1.74 and 2.06 dB), and at 0.73–1.29 dB inside. Wider (±0.3) passes 1.74 at 89 Hz;
narrower is less than a sloppy hand. **The numbers:** the top's band spread 0.73–1.67 dB
(real sloppy 0.15–3.22, at the edges ≤ 1.74 and ≤ 2.06); the default's 0.70–0.79 dB (real
careful 0.02–2.48, median ≈ 1.0). Audibility of the top is judged by ear on the renders
(`examples/tympanum_knobs.rs`): two hits of one strength differing by up to 1.7 dB per band
— twice and more the model's own variation — is past the 1 dB a listener tells two timbres
apart by.

**The slider rescaled.** With the top at ±0.25 of tilt, the measured default (±0.06 of tilt)
is 0.24 on the slider (24 %), so `SPREAD` became 0.24: the same sound the measurement above
passed, on a scale whose ends are a machine and a sloppy drummer.

**A real off-centre stroke's modes** are what would make Spread more than a tilt: per-hit
mode gains interpolated between a centre and an off-centre table (the recordings have both
for the snare and the toms). That is a table-building job (the measured tables hold one
strike position), not a knob — noted for after Wires.

## Wires (the snare)

### Can the measured snare's wires be separated?

**From the studio kit's table alone: no.** DRSKit recorded its snare with the snares on only;
model 5's snare table (modes + quarter-octave band envelopes + the stick,
`pulsus_measured.rs:1-24`, `:70-97`) holds head and wires together, with no reference for
either part.

**From the jazz kit's source: yes.** Virtuosity Drums — what the jazz kit's tables were
measured from (tables 17–24) — recorded the same snare with the snares **off**:
`snaremic_snareoff_*` and every other mic's (`oh/snareoff/…`), centre, off-centre,
cross-stick and more, 12 velocity layers (the snares-on centre has 36). Paired by the stick's
first 1.5 ms (before any wire answers), stick levels within 0.9 dB of each other:

| measured (20–200 ms after the strike) | snare mic | overheads |
|---|---|---|
| 2–4 kHz, on over off | +4.3 … +7.6 dB | +6.7 … +8.8 dB |
| 4–8 kHz | +20.9 … +24.6 dB | +16.4 … +20.7 dB |
| 8–16 kHz | +26.4 … +34.4 dB | +26.0 … +29.4 dB |
| 250–500 Hz (the head's low modes) | −6.3 … −14.0 dB | −4.1 … −7.8 dB |
| whole hit, 0–500 ms | −0.1 … −2.8 dB | −0.7 … −3.4 dB |
| the buzz's start (highs 3 dB over the bare head) | 6–14 ms | 0–14 ms |
| the buzz's T60 | 0.24–0.39 s (shorter on the hardest hits) | 0.44–0.48 s |
| the bare head's highs, T60 | 0.38–0.42 s | 0.43–0.47 s |

A second drum agrees: VSCO 2's orchestral snare (`Snare2-HitSN` vs `HitNS`, 3 velocities ×
2 round robins): +20 … +35 dB over 2–16 kHz, −10 … −19 dB at 250–1000 Hz, start 0–8 ms,
buzz T60 0.42–0.67 s. So the wires' part is separable in the table's own terms: almost all
of it is band noise above 2 kHz starting a few ms after the stick, plus a damping of the
head's 250–1000 Hz modes; the stick and the low fundamental are the head's.

At this recording's tension every layer buzzes, the softest included (+14 dB at 4–16 kHz at
vl1): the recordings show no threshold, so the threshold's law comes from the literature.

### What a wire's tension changes (published)

- Fletcher & Rossing, *The Physics of Musical Instruments*, Springer 1991, §18.13 "Snare
  Action" (pp. 518–520), after I. Bork (PTB report 5267, 1983), with measurements at two
  snare tensions (0.03 N and 0.06 N) and three blow strengths (their Fig. 18.10):
  - the snares sound only above a **critical amplitude** of the snare head, and "this
    critical amplitude increases with the snare tension": at the low tension a medium blow
    exceeds it, at the high tension only the strongest does (**the soft-hit threshold**);
  - the snares' **damping** of the head's fundamental (a broader resonance peak) "is greater
    at low snare tension";
  - the optimum tension is where head and snares meet at their greatest opposite speeds
    (the hardest impact: the brightest buzz); the snares leave the head when it reverses
    first, so their first strike comes a few ms after the stroke (their Fig. 18.9, the
    **onset delay**).
- S. Bilbao, "Time domain simulation of the snare drum", *J. Acoust. Soc. Am.* 131 (2012)
  914–925, and Bilbao, Torin & Chatziioannou, "Numerical modeling of collisions in musical
  instruments", *Acta Acustica united with Acustica* 98 (2012) (arXiv 1405.2589, §8.4): the
  snares are launched by the lower head after the cavity's delay, "at first coherent, …
  rapidly randomized through multiple collisions" — the buzz's noise-like part.
- Manufacturers' practice agrees in direction, not in numbers (less tension: darker, more
  buzz; too tight: dry, "choked"). No source I found gives tension → decay or brightness as
  numbers; those I would fit against the two paired recordings, not invent.

### The plan for Wires (not started; your word first)

1. **The control's meaning.** `p{n}.wires` (0–2, shown `1.00 ×`): 1 = as recorded (today, to
   the bit); 0 = snares off (the strainer released); above 1, looser wires; between 0 and 1,
   tighter. Tighter raises the critical amplitude (soft hits lose the buzz first), shortens
   and dries the buzz and damps the head less; looser does the opposite. The name and range
   stay; the tip says it.
2. **Data (jazz kit).** Fit a snares-off state for the jazz snare from Virtuosity's
   `snareoff` recordings with the existing pipeline (`tools/tympanum-fit/fit.py`, `early.py`,
   the calibrations), through the engine's virtual mics as the on-table was. The Cantus
   Virtuosity kit does not map the snare-off articulations (`cantus-pack.json`), so the
   render step needs them added (a content-tools change) or an engine-level render of the
   pack's snare-off files; and step 1 of the README renders through a `cantus-ui` example —
   I would add an engine example instead, to keep to dsp/engine builds. The blob gains an
   optional "snares off" section (format version 3); every existing table decodes to the
   same numbers.
3. **Data (studio kit).** No snares-off recording of DRSKit's drum. Derive its off-state by
   taking out the wires' part measured on the jazz snare, band by band and breakpoint by
   breakpoint, relative to the on-table (the two drums above agree on the shape within a
   few dB). This is a transfer, and I would label it so in the tip until a snares-off
   reference of a studio snare exists; if it does not pass the ear, the honest alternative
   is Wires live on the jazz kit only, idle (and saying so) on the studio kit.
4. **DSP (model 5/6, drums only).** `measured::Strike` gains `wires` (1 = today). At 1 the
   existing path runs untouched (a null test to the bit before anything else, on both
   kits, every velocity, every model). Otherwise, per hit: bands = off-state + the wires'
   part × a gain that rises through the critical amplitude (a smooth step in the hit's
   level, its knee moving up with tension), its start a few ms later as tension rises, its
   decay scaled (looser longer), its colour tilted (looser darker); the head's 250–1000 Hz
   modes damped between their off and on values by the same law. Allocation-free, the same
   per-sample control steps (block-size independent by construction).
5. **Defaults.** `p{n}.wires` defaults to 1 = today: no migration for the default. A song
   that stored another value (the knob moved while it did nothing) would start to sound
   different; I propose the same schema bump as Spread's option A resets a stored
   `p{n}.wires` to 1 in older songs.
6. **Struck drums (model 3), not done.** The struck snare has physical wires
   (`pulsus_struck.rs:705`, built from `snare_data::spec().wires`, whose `press` and `k`
   — the wires' pressure and stiffness, their tension — the test helper `rewire` sets,
   `pulsus_struck_kit.rs:648-657`); Wires would set them per song, which rebuilds the snare's `Drum`
   off the audio thread at configure, adds them to the bake's key
   (`engine/inst/tympanum_bake.rs:54-75`), and needs the owner's ear on the struck snare. From
   centre and Spread on a struck drum would need its strike to carry a position: today it
   picks one of five measured landing places from its own stroke count
   (`pulsus_struck_kit.rs:630-645`); a position would weight those places by radius.
7. **For the ear.** Six renders per control (Wires 0 / 1 / 2 × soft / hard; Spread 0 / 0.06 /
   1 × soft / hard), level-matched, with my own realism score first, sent to you.

### The studio kit's Wires: the transfer's pass bar (written before any fit)

The studio kit's snare (DRSKit) has no snares-off recording. The transfer takes the jazz
snare's measured wires' part (`wires_fit.py`: on − off per quarter-octave band and
breakpoint, at the stick's level) out of another snare's snares-on stroke to predict its
snares-off stroke. It is validated where the truth exists: VSCO 2's orchestral snare
(`Snare2-HitSN` on, `Snare2-HitNS` off; 3 dynamics × 2 round robins; CC0), predicted off
from its on strokes with the jazz pair's part, compared with its real off strokes, over
250 Hz–16 kHz and 12–450 ms after the strike (the bands and breakpoints the engine plays),
each stroke's error the RMS of (predicted − real) in dB. **It passes when both hold:**

1. the median error is no larger than the median difference between the real off strokes'
   neighbouring dynamics (v1–v3, v3–v5, same round robin) over the same bands and times —
   the prediction is closer to the truth than the next dynamic is; and
2. the wires' part predicted against the real one (VSCO's own on − off), averaged over each
   octave 2–4, 4–8 and 8–16 kHz and the same times, is within 3 dB in every octave.

If it fails, Wires is live on the jazz kit only and rests on the studio kit, saying so.

**Result (`wires_transfer.py`, `wires-transfer.json`): it fails, so the studio kit's Wires
rests.** VSCO's on and off strokes of one dynamic name are not one strength (its `v3` off
stroke's stick stands 12 dB over its `v3` on stroke's), so each on stroke is compared with
the off strokes interpolated at its stick level, as the jazz pair is measured; its two
softest on strokes fall under the off strokes' range and are left out (eight compared).

1. Median error 7.3 dB against the real off strokes' neighbouring dynamics' 9.1 dB (v1–v3,
   v3–v5; with v5–v6 too, 9.1): **passes** — the prediction is closer than the next dynamic.
2. The wires' part, predicted − real, averaged over the eight strokes: 2–4 kHz **−6.7 dB**,
   4–8 kHz −0.7 dB, 8–16 kHz +3.0 dB (single strokes up to 8.9 dB): **fails** at 2–4 kHz —
   VSCO's wires add 11–15 dB there, the jazz snare's 6–8 dB.

Two snares' wires differ by more than the bar allows in the octave where a snare's crack
lives, so a third snare's (DRSKit's) wires cannot be had from the jazz one honestly. **Wires
is live on the jazz kit only**; on the studio kit the knob rests, drawn out of use, its tip
saying why (*the studio kit's snare was recorded with its wires on only*). What would make it
live there: a snares-off recording of the studio snare (DRSKit has none), or a struck snare
(model 7, whose wires are physical).

### Wires on the jazz kit: what was built

**The measurement** (`tools/tympanum-fit/wires/wires_fit.py`, `wires-fit.json`). Virtuosity
Drums (CC0-1.0 — credit: Versilian Studios and Karoryfer Samples, played by Austin McMahon;
`https://github.com/sfzinstruments/virtuosity_drums`) maps its snares-off strokes behind
controller 21 in its own SFZ. Cantus's copy of the pack does not play them and is not
changed: the script is the local map — it reads each microphone's `snare_center` and
`snareoff_center` maps and sums the microphones the kit's own mix opens at its defaults (kick,
snare, overheads). Each of the twelve snares-off layers is paired with the snares-on
strokes at its stick level; the wires' part is `on − off` per engine band (38 quarter
octaves) and breakpoint (22, 0–3.2 s). The engine needs no render example for it: the
script reads the same files the recorded kit plays, through the same microphones.

The part, averaged by octave (dB, at 12 / 40 / 90 / 200 / 450 ms), softest and hardest layer:

| | 250 Hz–1 kHz | 1–2 kHz | 2–4 kHz | 4–8 kHz | 8–16 kHz |
|---|---|---|---|---|---|
| vel 6 | −1 / 2 / 2 / −1 / 0 | 7 / 6 / 0 / 0 / 1 | 9 / 14 / 8 / 9 / 0 | 12 / 29 / 20 / 11 / 0 | 23 / 31 / 13 / 1 / 0 |
| vel 123 | −3 / 4 / 1 / −1 / 0 | 2 / 6 / 1 / −1 / 1 | −2 / 11 / 8 / 9 / 0 | 1 / 21 / 22 / 7 / 0 | 1 / 24 / 15 / 1 / 0 |

(A late zero is where the snares-on stroke has fallen into the recording's floor.)

**The engine** (`pulsus_measured_wires.rs`, its data generated by `wires_table.py`: four
velocity anchors of three layers each, smoothed over three neighbouring bands). A stroke's
band energy is the bare head's plus the wires' share: relative to the table (the snares-on
stroke), each band and breakpoint moves by `10·log10(ρ + G·(1 − ρ))`, ρ the measured off/on
energy. `G` by the knob: 1 the table, untouched (the code does not run: to the bit); 0 off;
0–1 tighter (a velocity knee and a faster buzz decay); 1–2 looser: the wires' part +0.6·(w−1)
of its energy, 2 dB an octave darker above 4 kHz, and its measured envelope played up to
1.45× slower — so a band at `t` holds the bare head at `t` plus the wires' part as measured
at `t / 1.45`, never more than was measured (a first version scaled the decay per second
without a bound: +192 dB at 3.2 s, and up to −30 dB on the head's 250 Hz–1 kHz at 200 ms; it
was caught before any build and replaced). The laws and which numbers are **fitted** are in
the module's doc and the ADR (Bork's direction, via Fletcher & Rossing §18.13; no source
gives them as numbers). The head's modes are the table's in every state.

### The ear's renders (`cantus-engine/examples/tympanum_knobs.rs`) and their measure

`F:/projects/cantus-work/listen/r51-tympanum-knobs/`: eight hits at velocity 45 (soft) and
115 (hard), each control low / today / high, level-matched to *today*.

**Spread** (the studio kit, model 1; hit-to-hit std per octave over each hit's first 250 ms,
dB, 62 Hz … 8 kHz). At 0 a hit already varies by the model's own ±0.7 dB band jitter and the
stroke's onset; the default adds nothing measurable; the top adds 0.5–1 dB above 2 kHz:

| | 0 | default (0.24) | top (1) |
|---|---|---|---|
| snare soft, 2k / 4k / 8k | 1.13 / 0.80 / 0.62 | 1.24 / 0.83 / 0.76 | 1.69 / 1.45 / 1.61 |
| snare hard, 2k / 4k / 8k | 1.20 / 0.74 / 0.51 | 1.37 / 0.72 / 0.69 | 1.96 / 1.24 / 1.63 |
| tom soft, 1k / 2k / 8k | 0.71 / 0.90 / 1.64 | 0.62 / 0.97 / 1.69 | 0.94 / 1.60 / 1.87 |
| tom hard, 2k / 8k | 0.53 / 0.70 | 0.35 / 0.72 | 0.90 / 0.96 |

The top sits inside a sloppy real drummer (0.2–3.2 dB a band, edges ≤ 2.06 dB); it is
audible as a brighter/duller wander in the highs, not a large one. A real off-centre stroke
also changes the mids' shape (not a tilt: line-fit residual 1.5–3.4 dB), which Spread does
not model; `SPREAD_REACH` 0.30 would put the top's edges at the real maximum (~2.0 dB) if the
ear asks for more.

**Wires** (the jazz snare; dB against *today*, the level matching taken out; octaves 62 Hz …
8 kHz, windows after the stroke):

| | 25–60 ms | 60–130 ms | 130–300 ms |
|---|---|---|---|
| off, soft | 62–125 Hz −0.1/+1.3 · 2k −11.4 · 4k −16.2 · 8k −23.9 | 2k −6.3 · 4k −14.1 · 8k −20.1 | 4k −12.1 · 8k −8.3 |
| off, hard | 250 Hz −5.9 · 2k −6.6 · 4k −16.9 · 8k −23.1 | 4k −16.1 · 8k −20.0 | 4k −8.9 · 8k −7.2 |
| loose, soft | 250 Hz +4.0 · 4k +3.2 · 8k +1.2 | 2k +7.7 · 4k +7.9 · 8k +6.3 | 2k +9.7 · 4k +8.3 · 8k +8.0 |
| loose, hard | 250 Hz +6.5 · 2k +3.7 · 8k +1.3 | 2k +6.5 · 4k +6.2 · 8k +5.7 | 2k +8.9 · 4k +11.8 · 8k +11.6 |

Off follows the measurement (the lows within 1 dB; the buzz's highs 12–24 dB down). Loose
rings longer and fuller (fitted); its 250–500 Hz rise of 2–6 dB is the wires' measured
part there scaled up — plausible for slack wires, not measured.

## The owner's ear (2026-12-28), and Spread again

His six answers (`escucha-tympanum-perillas.html`, the studio kit for Spread, the jazz snare for
Wires; low / default / high of each knob, level-matched):

| | the change is heard | natural | the top |
|---|---|---|---|
| Spread, studio snare, soft | no | yes | more |
| Spread, studio snare, hard | barely | yes | more |
| Spread, studio tom, soft | no | yes | more |
| Spread, studio tom, hard | no | **no** | — |
| Wires, jazz snare, soft | barely | **no** | more |
| Wires, jazz snare, hard | clearly | more or less | right |

So Spread as built fails: a wider `SPREAD_REACH` is not the answer, the law is wrong.
`landing_study.py` (`landing-study.json`) measures an off-centre stroke against a centre one at
the same strength in quarter octaves, five microphones. It is not a tilt. Relative to each
drum's own fundamental (snare 228 Hz, high tom 181 Hz, low tom 114 Hz), off the centre:

- the mode about 1.5 f0 (the head's (1,1), which a centre stroke barely drives) **rises**
  +5…+9 dB on the high tom, up to +13 on the low tom, +1…+9 on the snare;
- the next centre-driven mode **falls** (snare 566 Hz −5…−10 dB, high tom 336 Hz −2…−15 dB);
- the mode after it rises again (high tom 476 Hz up to +16 dB, snare 673–800 Hz +4…+8 dB);
- the fundamental moves by a decibel or less in most microphones, and above 1 kHz the snare
  hardly moves while a hard tom gains 2–9 dB.

### The bar for the new law (written before any fit or render)

The law: a hit lands `x` of the way from the centre to the measured off-centre spot, `x`
uniform in 0 … Spread from the hit's own seed; each mode and band moves by `x · Δ(f / f0)` dB,
`Δ` measured on the jazz kit's snare and toms; the studio kit's drums take their class's `Δ`
at their own `f0`. The rest of the hit's draws are untouched. It is adopted only if all hold:

1. **Transfer.** `Δ` predicted for each tom from the other tom (over f/f0, 0.9–8, mean of the
   overhead and mid microphones, soft and hard apart) has a smaller RMS error than no change
   at all **and** than the best tilt fitted to the truth itself. If a tom fails, the studio
   toms' Spread rests and says so. The snare has no second drum: its snares-off strokes stand
   in as the other drum, and the report says that is a weaker test.
2. **Size.** At Spread 1 the engine's hit-to-hit deviation, octave by octave over 200 ms, is
   within ±1 dB of the real sloppy hand's (`sqrt(careful² + Δ²/12)`) in at least 6 of the 8
   octave bands, on the jazz snare and both toms.
3. **Default.** At the default the added deviation is at most 0.5 dB in every octave band.
4. **Null.** Spread 0 is the code before, to the bit; cymbals, hats and struck drums never move.
5. **The owner's ear** decides at the end: heard clearly at the top, and natural.

**Result of condition 1 (`landing_transfer.py`): it fails.** RMS error in dB, law / no change /
best tilt: high tom → low tom 4.71 / 3.34 / 3.18 (soft), 3.32 / 2.84 / 2.84 (hard): fails;
low tom → high tom 5.98 / 6.05 / 6.04, 3.66 / 3.83 / 3.83: passes by a hair, which is no
prediction; snares off → snare 3.03 / 2.62 / 2.61 (soft): fails, 1.97 / 3.25 / 3.24 (hard):
passes. One drum's change cannot be lent to another. The jazz drums have their own
measurement and go on to condition 2; the studio drums do not take the jazz kit's.

### Condition 2, and why it was not enough (2026-12-28)

**The drums' own measurement.** Every jazz tom's table (22-24) was measured off Virtuosity's *low*
tom (113 Hz in all three), so all take the low tom's change; the first build gave table 22 the high
tom's by mistake. Each table's curve is corrected, one number an octave, until its own strokes change
by the recording's amount (`landing_fit.py`).

**Conditions 2 and 3 pass** when the engine is read as the recordings were: 8, 8, 7 and 6 octaves
of 8 within 1 dB at velocity 100 (tables 21-24), 8, 6, 8 and 7 at velocity 40; the default adds at
most 0.25 dB. The first meter (one-octave filters) gave table 24 only 5: the fundamental leaked into
the octaves beside it. The bar did not move; the meter was replaced by the recordings' own.

**But the instrument hides it.** Through a `Unit` with a new kit's model 1, hits at Spread 0 already
differ by 1-3 dB an octave (their phases are drawn, and each lands on the ring of the last), against
0.2-3.1 dB from Spread's top on the same hit. The clips were measured and **not sent**: he would
have heard nothing again.

**Amendment, written before the next build.** The measured off-centre spot is not the edge, and he
asked for more at the top. The slider's reach becomes `s + s^2`: the default 0.30 of the measured
distance, the measured sloppy hand at 0.62, twice the distance at the top (extrapolated, and said so).
- Conditions 2 and 3 are read at 0.618 and at the default; 1, 4 and 5 stand.
- **Before a page is sent:** through the `Unit`, model 1, eight hits as he hears them, the same
  hit's change from Spread 0 to 1 (RMS over the hits, mean of the octaves 250 Hz-8 kHz) must be at
  least the hits' own deviation at 0 (the same mean). A drum and strength that fail it are not on the
  page, and are told to him as what they are: a change too small to hear.

### The amended build, read (2026-12-28)

`cantus-dsp` pulsus 193 tests and `cantus-engine` tympanum 26 pass, conditions 2 and 3 among them.
Through the `Unit`, model 1, eight hits, the same hit's change from Spread 0 to 1 against the hits'
own deviation at 0 (dB, mean of the octaves 250 Hz-8 kHz):

| drum | soft | hard |
|---|---|---|
| snare | 1.03 / 1.15 fail | 1.20 / 1.42 fail |
| high tom | 0.78 / 1.83 fail | 2.86 / 1.79 pass |
| floor tom | 1.52 / 1.86 fail | 4.88 / 1.10 pass |

The page (`escucha-tympanum-spread2.html`) holds the two that pass; the four that fail were told to
him as changes too small to hear.

## Wires on a soft stroke (written 2026-12-28, before any build)

His ear: on a soft stroke Wires is barely heard, not natural, and its top should be stronger; on a
hard one it is clearly heard and its top stays. Today's looser law is one for every strength, +2 dB
of the wires and a slower buzz: on a soft stroke that is mostly a longer hiss.

**The law.** Under velocity 90 (wholly from 45 down) the looser half leans towards the other real
snare we have measured, VSCO 2's, whose wires add 6.7 dB more than the jazz snare's at 2-4 kHz, 1 less at
4-8 and 6 less at 8-16 (`wires-transfer.json`, `v3`), plus 3 dB of all of them (fitted). A real,
wirier snare, instead of more of the same hiss. Hard strokes and everything at 1 and under keep
their bits.

**The bar.**
1. Soft (velocity 45), 25-130 ms, Wires 2 against 1: 2-4 kHz rises >= 5 dB, 4-8 kHz >= 2 dB, no octave
   over 12 dB.
2. At velocity 100 and over, and at every strength with Wires at 1 or less: the same bits as before.
3. His ear, on soft strokes, with 1 and 2 passed.

**First build: fails condition 1's ceiling.** 25-130 ms at velocity 45, octaves from 500 Hz: +5.0, +5.6,
**+14.7**, +9.0, +6.3 dB (the ceiling is 12). The slower buzz already adds about 4 dB there. The
fitted 3 dB are taken out, which leaves only what was measured on the second snare. The bar stays.
