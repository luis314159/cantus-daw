# Round 43 — `tympanum`: model 7, the work as it goes

Branch `r43/tympanum` (from `master` d3e67ced4). The plan is `tympanum-plan.md`; this file is
the builder's log and report: what was measured, what was decided, where it stopped.

## The owner's direction (2026-11-27)

- **Quality first**: indisputable realism before any CPU budget; economy modes later, each
  judged blind against the reference (plan §5).
- **Cantus should be the first** generated kit to pass for a recording.
- **Reverse-engineer the recordings**: take each hit apart in time and frequency, say what
  each component is and what it contributes, and fit each physical part to its own component.
  Adopted as the identification method (below).

## E1, the kick — the prototype (`tools/tympanum-phys/`, Python, off line)

The Rust voice is written only once the prototype stands beside the recording; no cargo ran
for any of this.

| tool | what |
|---|---|
| `head.py` | the physics: two heads as Bessel modes with the air's mass, Berger's tension (the glide), the shell's air as a spring and a column (axial modes), a port or vent, a beater as a mass on a Hunt–Crossley contact whose disc grows with the compression, microphones (volume acceleration + the near field dying as `exp(−k d)`); velocity Verlet at 4× |
| `look.py`, `compare.py` | a recorded take's level, f0 track, partials, T30 and peak time per band; a model's hit beside a recorded one |
| `decompose.py` | a recorded hit taken apart: its modes per microphone (ESPRIT), what they explain, the residual in time, each band's growth with the stroke |
| `eigen.py`, `ident_low.py` | the linear system's modes without rendering; the low structure identified from the recorded modes |
| `fit_kick.py` | the blind global fit (kept as the record of why it is not the method) |
| `render_kick.py`, `fit_beater.py` | a parameter set rendered at three speeds; stage B, the beater against the contact's own measures |

Run with `F:\projects\cantus-refs\venv\Scripts\python.exe -I` (the system Python has no
numpy); outputs in `F:\projects\cantus-work\tympanum-r43\`.

### What DRSKit's kick is (measured)

- At rest **44 Hz**; a hard stroke starts near **59 Hz** and falls to 44 Hz in ≈ 400 ms; a
  soft one does not move. Mid stroke 50.6 → 44 Hz.
- **Under 400 Hz it is modes**: ESPRIT's modes carry 87–100 % of every microphone's energy.
- **The two heads, told apart by the microphones**: 44.1 Hz (T60 2.5 s) strongest at the back
  (batter) mic, −10.6 dB at the front; 65.6 Hz (0.86 s) strongest at the front, −13.4 dB at
  the back. The batter's (1,1) at 89.9 Hz (back only), the resonant head's near 104.7 Hz
  (front only).
- **Part of "the kick" is not the kick**: thin partials ringing 3–11 s at 61–65 Hz, 76 Hz,
  121.7 Hz, 179 Hz and 213 Hz are **the toms in sympathy** — they are the toms' own
  fundamentals and second partials (Tom3 62–67 Hz, Tom2 76–82 Hz, Tom1 121–123 Hz, measured on
  the toms' own hits) and stand strongest on the toms' microphones during a kick. 24 and 49 Hz
  on the room mic look like room modes. Model 5's table had all of it as the kick; in model 7
  it belongs to the sympathetic paths (E5) and the room.
- **Above 400 Hz it is the contact**: at pp almost all the energy is in the first 20 ms; at
  ff a good part stays to 200 ms. From pp to ff the 120 Hz–4 kHz bands grow 4–6 dB more than
  the lows (back mic).

### What the prototype does

- **From textbook constants alone** (Mylar, air, a 22″ drum): the back mic within about ±8 dB
  of the recording from 50 Hz to 10 kHz at mf and ff (model 6: 12–39 dB under), the glide
  60 → 48 Hz against 59 → 44 Hz.
- **The blind fit failed** (`fit_kick.py`, 110 evaluations, cost 122 → 58): it matched thirds
  and the glide with the wrong structure — its strongest partial at 116 Hz, the fundamental
  20 dB under, a port mode at 18 Hz the recording does not have. The same spectrum, another
  cause: the reason for the staged method.
- **The low structure identified** (`ident_low.py`: the three m = 0 partials 44.1, 65.6 and
  121 Hz and their balance on the two mics): **no large port** (a vent of ≈ 1 cm radius fits,
  cost 2.7; none, 6.2; a 6 cm port puts a mode at 18 Hz), a loose batter (≈ 340 N/m) and a
  tight resonant head (≈ 2 400 N/m), a shell ≈ 48 cm deep. Not used in the fit and right
  anyway: the batter's (1,1) at 88 Hz (recorded 89.9), the resonant head's at 108 Hz
  (recorded 104.7). Open: 65.6 Hz comes out 8.6 dB too strong at the back mic; the vent's
  radius sits on its lower bound.

### Stage B, the beater (`fit_beater.py`)

With the low structure fixed, the beater's mass and felt, where it lands and the three takes'
speeds against the contact's own measures (band peak times, the mids' growth over the lows,
the level steps, the glide): cost 49 → 22.4 in 156 evaluations. A 54 g beater at 1.1, 3.1 and
5.5 m/s, `K` 2.6e6, `α` 1.76; contact 22.7 ms (pp), 14.2 (mf), 10.9 (ff). Back mic against the
recording, third octaves: pp within ±8 dB from 50 Hz to 3 kHz (above that the soft take is
its own noise), ff within ±6 dB but 400 Hz (+10), 1 kHz (−10) and 10 kHz (+11); the level
steps within 0.3 dB. The front mic still lacks everything above 600 Hz (15–50 dB).

### Open: the hard stroke's fundamental dies too soon

Measured on the 30–85 Hz band (Hilbert envelope and instantaneous frequency, `explore.py`):

| | 30 ms | 100 ms | 200 ms | 300 ms |
|---|---|---|---|---|
| recording, ff: Hz | 61.8 | 49.4 | 48.6 | 48.3 |
| recording, ff: dB re its peak | −0.8 | −9.9 | −14.8 | −19.0 |
| prototype, ff: dB | −2.5 | −12.1 | −27.6 | −29.1 |

The recording is one clean gliding partial that settles into the fundamental's slow decay;
the prototype's low band falls 10 dB further by 200 ms and its frequency wanders (two modes
beating). At pp the prototype is right (45.5 Hz strongest at the back, 65.6 Hz at the front).
A grid over the beater's mass (54–250 g), the film's stiffness (×0.5–1.57) and the resonant
head's loss changes nothing of it; the tension following the stretch's short-time mean
(Avanzini, Marogna & Bank's energy form, `tension_tau` 15 ms) helps a little (−15.7 dB at
200 ms) but not cleanly. Not understood yet. What to try next, in order:

1. whether the resonant-dominant partial (65.6 Hz, front mic) glides in the recording at ff —
   if it does not, only the batter stretches and the model's avoided crossing between the
   rising batter mode and the 65.6 Hz mode is where the fundamental's energy goes;
2. the low structure's other solutions (`ident_low.py` is not unique: a batter seven times
   looser than the resonant head is unusual) with the glide as a further constraint;
3. the resonant head's own m ≥ 1 modes and the column's coupling to them.

### The hard stroke's partials over time (checked, 2026-11-28)

70-ms windows, the strongest peaks between 32 and 135 Hz:

| | 0 ms | 30 ms | 60 ms | 100 ms | 200 ms | 300 ms |
|---|---|---|---|---|---|---|
| recording ff, back | 60.9 | 53.2 (103 at −8) | 49.8 (106 at −6) | 47.8 | 45.8 | 44.4 |
| recording ff, front | 94 / 57 | **81.4** | 75.7 | 74.0 | 44.4 | — |
| prototype ff, back | 52.0 | 120.5 / 47.2 (−2) | 115.7 / 47.2 | 111 / 48.7 | 46.1 | 46.5 |

- In the recording **both low partials glide**: the batter-dominant one 44.1 → 60.9 Hz
  (×1.38), the resonant-dominant one 65.6 → 81.4 Hz (×1.24). So the resonant head stretches
  too: at 44 Hz the shell's air is stiff against the heads, the two move together, and the
  struck head's motion is the other's.
- The prototype's fundamental glides too little (×1.18) and its 121 Hz partial is as loud as
  the fundamental at the back mic at ff (the recording's 103–106 Hz is 6–8 dB under).
- `ident_low.py` with those two raised partials as a further constraint (the heads' tensions
  times free factors) finds no sensible drum: every solution sits on a bound (a batter
  tension ×5.9, a shell at its least or greatest depth) and loses the microphones' balance.
  **The lumped low model is missing something.** The reading to test next: with the air
  locking the heads' volumes, the modes are (i) both heads moving together (44 Hz) and (ii)
  each head's volume-free combination of its (0,1) and (0,2) shapes (65.6 Hz the resonant
  head's, 100–121 Hz the batter's) — the identification should fit those three with the
  microphones' balance taken from the mode shapes, not from one volume term per mic.

### The microphones were the wrong way round (found 2026-11-28)

Everything above read DRSKit's `Kdrum_back` as the batter-side microphone. It is the other
one. On the hard and the mid take (`scratch/onset.py`):

| | `Kdrum_front` (Shure SM57) | `Kdrum_back` (AKG D112) |
|---|---|---|
| the stroke arrives | first | 0.88 ms later |
| first motion | negative (the head moves away) | positive, a slow rise |
| energy above 2 kHz re 30–200 Hz | −26 dB | −39 dB |

So **"front" is the batter side** (the stroke's click, the earliest arrival, a rarefaction)
and **"back" is the resonant side**. What follows from it:

- the 44.1 Hz partial is the *resonant*-side mic's strongest and 65.6 Hz the *batter*-side
  mic's — the mirror of the structure identified above (a loose batter, a tight resonant
  head), which is why no sensible drum fitted the glide;
- "the front mic lacks everything above 600 Hz" was the model's resonant mic held against
  the recording's batter mic;
- stage B's spectra and the fault table compared the model's batter mic with the recorded
  resonant mic: the beater's numbers have to be fitted again.

The hard stroke's partials, tracked with a 50-ms ESPRIT window (`scratch/track.py`): the
fundamental 61.0 → 54.1 (30 ms) → 48.2 (100 ms) → 46.1 (200 ms) → 44.6 Hz (300 ms), the
second partial 85.5 → 81 (60 ms) → 74 (100 ms) → 70 (200 ms) → 66–67 Hz. The fundamental's
level on the resonant-side mic: −10.6 dB at 100 ms, −15.5 at 200 ms, −19.8 at 300 ms (ff);
−5.7, −10.6, −14.1 (mf); −3.5, −6.3, −9.2 (pp) — about 4 dB of the hard stroke's fall is the
glide itself (an acceleration microphone, the action kept), the rest a loss that grows with
the stroke.

## The Rust voice (`crates/cantus-dsp/src/pulsus_struck*.rs`)

The prototype's physics, not wired to the kit yet (`#[allow(dead_code)]` until it is):
`pulsus_struck_bessel.rs` (J_m by Miller's recurrence, zeros by bisection — arithmetic only),
`pulsus_struck.rs` (heads, air spring and column as ξ masses, vent, the Hunt–Crossley beater
on a disc that grows and re-seats without storing energy, Berger's tension; velocity Verlet at
4×, f64, no allocation after `Drum::new`), `pulsus_struck_tests.rs` — 7 tests green
(`bash tools/build/slot.sh cargo test --release -p cantus-dsp --lib pulsus::struck`):

- the Bessel zeros against Fletcher & Rossing's table and McMahon's expansion far out;
- a Hertz contact on a rigid head lasts `2.943 x_max / v` and shortens as `v^(−1/5)`;
- a lossless drum keeps the stroke's energy within 1 % (fixed and growing disc);
- once the beater has left, the energy only falls;
- any chunking renders the same bits;
- a hard stroke starts sharp, a soft one does not move, the glide falls;
- a drum left alone falls silent and rests.

Not done: the kit wiring (`model` 3, schema 90, ADR, locales, e2e), the strike's velocity map,
the level-law and element gates, the cost measure, WSL/clippy/fmt.

## Where it stands (2026-11-28, early)

E1 is not delivered: nothing for the owner to hear yet. The prototype kick is within ±6–8 dB
of DRSKit's back mic at three levels with the right low structure at pp, but its hard stroke
loses the fundamental (above), and the front mic has no highs. Next: the three checks above,
then the front mic, then the wiring and E1's listen page and blind ABX.
