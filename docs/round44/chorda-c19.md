# Chorda's candidate 19: a pp that darkens the way a piano's does (round 44)

*Asked by the owner on 2026-12-03 — "aplica el candidato y hazme un ABX" — after
[`piano-dynamic-law.md`](piano-dynamic-law.md) measured a real piano's dynamic law against
Chorda's. Candidate 19 ships over candidate 18 on `r44/chorda-law`, as candidate 18 shipped over 17
on its branch in round 42: applied, pinned, and held for the owner's blind test before `master`.*

## What it is

Three knobs of the voicing lab, all of which already existed, over candidate 18
(`crates/cantus-dsp/src/chorda_voicing_c19.rs`, `tools/chorda-voicing/candidates/c19/spec.txt`):

| knob | candidate 18 | candidate 19 | what it does |
|---|---|---|---|
| `felt_soft` | 1.0 (off) | **0.5 from A0 to E4**, faded to none by E5 | the felt softer for soft and mezzo strokes alone (fading to none by velocity 115): a longer contact, a darker pp |
| `vmin` | 0.95 | **1.4** | the slowest hammer faster: a softer felt makes the pp quieter as well as darker, and this keeps every note's dynamic range a piano's |
| `vmin_treble` | 0.712 | **0.712 × 0.95 / 1.4** | the treble ramp (C4 → C7) takes back what `vmin` added, so from C7 up the slowest hammer is candidate 18's |

## How it was chosen — wrong three times on the way, each caught by a measure

Everything here is on `base=shipped`, with its control: the lab's render of candidate 18 reads the
engine's own render of it within 0.06 at every note. (The sweep in `piano-dynamic-law.md` ran on
candidate 16, the voicing lab's default base; a candidate is built on the last one.)

1. **The felt's region.** Carried to C6, it made C5 — inside the grands' span under candidate 18 —
   4 to 6 dB darker than the darkest grand at −10 and −15 dB, though the slope said C5 was fine
   (2.30). The slope divides by a span the change itself moves; the balance at a matched loudness
   (every source aligned at its own hardest stroke, read going down from there) does not, and
   where they disagreed the one a listener hears decided (`docs/MODELLING.md` M34). It got a score
   — round 42's convention: the RMS of how far each step lies outside the grands' span, 0 inside
   it — and the region stops at E4, which leaves C5 and C6 exactly where candidate 18 had them.
2. **The felt's strength.** At 0.2 the law reached the grands (score 1.82), but round 42's gates
   (`probes/c18/table18.py`, run by `probes/c19/run19.sh`) found the bass at mf **too clean**: the
   noise between its partials 9–16 dB under both grands at 1–4 kHz (knockfit's between-partials
   score 1.22 → 4.02). A softer felt makes less of the hammer's own broadband noise, and that floor
   is the ground round 42 found the constant cue standing on. Every strength under 1 cleans the
   bass a little — a frontier, not a mistake.
3. **The slowest hammer.** At felt 0.5 with `vmin` 1.9 the floor held (1.35) — it was the faster
   hammer holding it, not the weaker felt — but a pp at C4 came out **4.5 dB louder and 1.9 dB
   brighter** than candidate 18's at the same velocity: a harder pp, the opposite of the point.
   This test's own assertion caught it (`tests_law`, which the first version had asserted the
   other way). So the trade was measured on all three of its sides at once (`probes/c19/trade.sh`):

| felt 0.5 with | the law at a matched loudness, C2–C6 (dB RMS outside the grands) | the bass's mf floor between partials (dB RMS outside) | a pp at velocity 30 against candidate 18 — loudness / balance, C2 · C3 · C4 (dB) |
|---|---|---|---|
| (candidate 18) | 5.74 | 1.22 | — |
| `vmin` 1.9 | 3.32 | 1.35 | +4.3 / −0.3 · +4.3 / +0.5 · +4.5 / **+1.9** |
| **`vmin` 1.4 (candidate 19)** | **2.87** | **1.84** | +2.2 / **−2.4** · +2.2 / **−3.2** · +1.9 / **−1.4** |
| `vmin` 1.2 | 3.05 | 2.19 | +1.2 / −3.5 · +1.1 / −4.8 · +0.6 / −2.2 |
| `vmin` 0.95 | 2.79 | 2.65 | −0.4 / −5.1 · −0.6 / −5.9 · −1.5 / −2.9 |

No setting of these two knobs holds all three. Candidate 19 is the one that halves the law's
distance from the grands and darkens a player's pp at every note measured, **at the cost of the
bass's mf floor, 1.22 → 1.84 — the one regression, known and named**, and the bass phrase of the
blind kit is where the owner will hear whether it matters. A stronger felt (0.2, score 1.82) is the
next step if his ear asks for more darkening; something that puts the hammer's noise back between
the bass's partials (the blow, the knock's band) would be the step after, and is not in this one.

## What it ships

Through the voicing lab at the sweep's velocities 30 … 127, 0–400 ms (the grands in brackets):

| | C2 | C3 | C4 | C5 | C6 |
|---|---|---|---|---|---|
| the law, candidate 18 | 2.20 | 2.12 | 1.81 | 1.95 | 1.60 |
| **the law, candidate 19** | **2.51** (2.78–3.25) | **2.43** (2.44–3.39) | **2.00** (2.62–3.08) | **2.00** (1.90–2.34) | **1.60** (1.57–2.67) |
| outside the grands at a matched loudness, 18 → 19 (dB RMS) | 8.4 → 4.5 | 6.1 → 2.4 | 7.5 → 3.8 | 0.3 → 0.3 | 1.2 → 1.2 |
| the loudness span, 18 → 19 (dB) | 24.3 → 22.1 | 24.7 → 22.5 | 26.7 → 24.7 | 25.4 → 23.6 | 30.3 → 28.4 |

Every span is inside the two grands' own (C2: 20.6 and 22.1; C4: 17.8 and 25.2). At C4, a matched
loudness reads −19.9 / −26.1 / −32.2 / −36.8 / −40.7 dB of balance at ff, −5, −10, −15 and −20 dB
(candidate 18: −19.9 / −24.3 / −29.2 / −32.4 / −36.2; the grands −15.9…−20.2 / −22.5…−27.9 /
−30.3…−39.3 / −38.1…−52.2 / −49.0…−54.5): inside their spread to −10, 1.3 dB short at −15, 8.3 short
at −20 where candidate 18 was 12.8.

**C4 stays short, on purpose.** Round 42 voiced middle C's partials 3, 5 and 6 down for the
owner's "nasal middle C", and that ceiling is kept: the owner's complaint outranks a slope.

**What was refused, and stays refused.** `felt_p` (the felt's exponent) makes the law worse at
every note; the action's noises change it by 0.01.

## The gates (round 42's; `probes/c19/run19.sh`, the grands rendered fresh)

| gate | candidate 18 | candidate 19 | |
|---|---|---|---|
| the spec file renders what ships (`base=c18` + spec against `base=shipped`, every key at mf) | — | identical, 16 896 000 samples | ✓ |
| the top keys C7–C8: action noise outside the span pp / mf / ff; burst, late, decay, dryness | 7.79 / 4.72 / 5.22; −9.2, −28.8, −109, −1.9 | the same to the hundredth | ✓ |
| the tuning gate: every key's first partial within 10 cents; gate 2, the octaves and fifths on a smooth curve | gate 1 ok; **gate 2 fails**, 91–98 +5.0, 1 interval of 215 | gate 1 ok; **gate 2 ok**, 0 of 215 | ✓ (the shipped voicing's gate-2 flag predates this) |
| knockfit: fit keys / held C6–C7 / between partials middle, top | 5.19 / 6.62 / 4.86, 2.82 | 5.19 / 6.60 / 4.92, 2.81 | ✓ |
| the bass's floor between partials, mf and ff | 1.56 | 1.88 | ✗ the named regression |
| the bass's rise A0, C1, D♯1, F♯1, A1, C2 (ms) | 11.3, 9.3, 5.8, 5.4, 9.2, 10.8 | 10.4, 9.4, 5.8, 5.5, **17.0**, 11.2 | see below |

**A1's "rise" is a threshold, not a slower attack.** The measure is the time from −20 dB to the
first crossing of −3 dB of the note's peak. A1's envelope has two humps under both candidates — one
near 20 ms, the peak near 40 ms (the grands peak at 10–17 ms, a gap candidate 18 already had).
Under candidate 18 the first hump reached −4.1 dB and crossed −3 just after; under any softer felt it
falls short, so the crossing moves to the second hump and the number doubles. The attack itself is
*faster* in the first milliseconds (at 4 ms, −18.5 dB under the peak against −21.9; the bitKlavier
−9.2); F♯1 and C2 on either side do not move.

## What the tests hold

- `cantus-dsp --lib chorda`: **155 passed** — among them the new pin, candidate 18 named and pinned
  with its old bits, the shipped chain, and `tests_law`: C2's and C3's law through the DSP's own FFT
  (2.21 → 2.51, 2.11 → 2.39, against the lab's 2.20 → 2.51 and 2.12 → 2.43), the hardest stroke
  candidate 18's to the bit, a pp louder and not brighter, the top octave under −100 dB.
- `cantus-ui`: **`chorda_c19_e2e`** — a Chorda added the way the picker adds one, C2 at six velocities through the engine's offline render, each stroke checked clear of the last one's tail: **the law 2.45**, the balance opening +30.5 dB from pp to ff (candidate 18 reads 2.20 in the lab); `chorda_c17_e2e`, `chorda_model2_e2e`, `chorda_presets_e2e` pass; `chorda_abx`'s nine, among them `the_kits_shipped_chorda_is_the_apps` (the kit's Chorda is the picker's, bit for bit). `preset_render`, run alone on a quiet machine: **2 passed** — every factory preset of every unit inside its level window, unclipped and under its CPU budget; Chorda's at +0.7 … +1.5 LU of their target, as under candidate 18.
- The kit's page: `abx_browser_check.mjs` in Edge and online, **190 passed, 0 failed**.
- Linux (`tools/wsl/check.sh`, `-D warnings`): clippy found one index loop in `chorda_c19_e2e` (fixed, 0a42d5e21); the clippy rerun and the Linux test run were stopped by the disk guard (F: under 15 GB, from other work on the drive) and are **still owed**.

## The size of the change (`DSP_VERSION` 22 → 23)

Model 2's pinned 0.5 s phrase against candidate 18: max |Δ| 0.0236, RMS of Δ 0.00579 (−44.7 dBFS),
its RMS 0.2178 → 0.2197 (+0.08 dB); new pin `0x0b65_ad31_7bcb_e422`. Every other unit's goldens,
model 1 and every earlier voicing unchanged; no golden hash moved.

## The blind test

Kit **`abx5-10a2aba846`**, built with `chorda_abx --shipped --previous base=c18 --catch
middle_c,bass`: *Chorda 3* is candidate 19 as the app ships it, *Chorda 2* candidate 18 through the
lab, and the Salamander through the engine; the seven phrases at −20 LUFS. Kit:
`F:\projects\cantus-work\listen\chorda-abx19\`, zip `ABX-Chorda19.zip` (23.2 MB, one folder, no
key); the key beside it in `chorda-abx19-key\`. **The extra part is the one that decides this
time**: candidate 18 against 19, 16 trials. Where to listen: the soft chords, the ballad and middle
C for the darker pp; the bass for the named regression; the top and the ff chord should not move.
