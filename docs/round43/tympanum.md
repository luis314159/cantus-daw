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

### The low structure, identified again (2026-11-28)

`ident_low.py`, rewritten: the m = 0 system (ten Bessel modes a head, the air spring, four
axial modes of the column; no port) on the soft take's five partials — 44.1, 65.6, 100.3,
118.2, 145.0 Hz — and, with each head's tension raised by a free factor, on the hard take's
first two (60.9 and 85.5 Hz). Five numbers fit five frequencies in two ways, so both families
are fitted and what was not used decides:

| | tight batter, loose resonant | the mirror |
|---|---|---|
| batter / resonant tension, N/m | 3 039 / 345 | 674 / 3 665 |
| batter / resonant surface density, kg/m² | 1.38 / 0.59 | 1.40 / 1.28 |
| the shell's depth | 0.463 m (18.2 in: a real size) | 0.300 m (its bound) |
| tension factors at the hard stroke | 2.86 / 1.49 | 1.35 / 5.92 (its bound) |
| one-side partials 45.9 (res.), 89.9 (res.), 96.7 (bat.), 104.7 Hz (bat.): nearest own mode | 1.1 %, 0.1 %, 0.2 %, 8.1 % off | 87 %, 20 %, 4.9 %, 2.2 % off |

The tight batter wins on everything it was not fitted to: the resonant head's (1,1) at
46.4 Hz (recorded 45.9, on the resonant-side mic only) and its (1,2) at 89.8 Hz (recorded
89.9), the batter's (1,1) at 96.5 Hz (recorded 96.7), an 18-inch shell. 44 Hz is the two
heads moving together (kinetic energy 37 % batter, 51 % resonant, 12 % air); 65.6 Hz is
mostly the loose resonant head (81 %). Both rise in a hard stroke because both heads
stretch. Open: the batter's 1.38 kg/m² is heavy for a head alone (a patch, a damper, or the
model's air load being short).

### What the first model had wrong, besides the microphones

- **The air column's loss was on the column's own speed**, so the column moving with the
  heads at 44 Hz (a seventh of the mode's energy) lost 6 dB per 100 ms. Now a damper beside
  the column's spring (the loss on the pressure's rate): the soft stroke's fundamental keeps
  its 2.5 s.
- **A hard stroke falls faster than a soft one** in the recording (above): `loss_nl`, the
  heads' losses growing with their stretch (fitted: 3.0). Berger's averaged tension has no
  path from the fundamental to the upper modes, which a stretched head has; this stands for
  it.
- **Each head its own microphone** (distance and near-field share): the batter-side SM57
  sits about 2 cm from the head, 16 cm off centre; the resonant-side D112 some 11–13 cm out.
- **The batter-side mic's polarity**: a head pushed in moves away from it.

### Stage B again, on the Rust voice (`fit_beater.py`, `kick-beater-4.json`)

The tools now render through the Rust voice (`rust.py`: an ignored test reads a parameter
file; 0.15 s a stroke against minutes for the prototype's fits). Fitted against the
batter-side mic's contact measures and the resonant-side mic's fundamental (frequency and
level at 0, 30, 60, 100, 200 and 300 ms, three strokes): a 117 g beater at 1.0, 4.4 and
8.7 m/s, `K` 4.1e6, `α` 1.61, contacts of 14.7, 10.5 and 8.5 ms; the films' `E h` 1.0e7
(batter) and 1.2e6 N/m (resonant). The fundamental's track within 0.5–2.6 % and its level
within about 1 dB at every time and stroke; the second partial's glide within 1.8 %.

### Stage C, the contact field (`residual.py`, `fit_field.py`, `kick-field-1.json`)

The heads' modes reach about 2 kHz (`jmax` 70); above 400 Hz the resonant-side mic, and above
2.5 kHz the batter-side one, hear what the model does not integrate. That residual stands in
a nearly fixed ratio to the contact force's own band energy from the mid stroke to the hard
one (within 0–6 dB in most cells; the soft take's is its noise) — a linear path from the
force. `pulsus_struck_field.rs`: per third octave and microphone a direct part (the click)
and a noise tail with its own time constant (10–25 ms), gains measured, then brought onto
the recording by rendering (ten passes).

Third octaves, model less recording, 40 Hz–10 kHz (`compare_kick.py`):

| | batter-side mic | resonant-side mic |
|---|---|---|
| hard | 3.2 dB rms (worst +8 at 630 Hz) | 4.4 dB rms to 5 kHz; +16…+25 above 6 kHz |
| mid | 4.1 dB rms (worst +11 at 800 Hz) | 3.7 dB rms to 5 kHz; +15…+21 above 6 kHz |
| soft | 7.1 dB rms (−11 at 62–79 Hz, −15 above 5 kHz) | 5.8 dB rms (−12 at 79 Hz) |

Open: the resonant-side mic above 6 kHz (the bands' skirts: a second-order band falls slower
than the recording does there — far under the batter side's level, but wrong); the soft
stroke's partial balance (65.6 Hz too weak on the batter side, 44 Hz too strong); the level
steps from soft to hard 2 dB too wide on the batter side and 3 dB too narrow on the other.
A further fit with the microphones' partial balance and the summed microphones' decay as
targets (`kick-beater-6`) trades these against each other and pushes the hard stroke's speed
to 11 m/s: not adopted as it stands.

### E1 in the kit

- `pulsus_struck_kit.rs`: under Pulsus's `measured_gen` 7 the kick's hits (table 4's place)
  go to the struck drum; every other piece plays model 6. The beater's speed at each of the
  level law's seventeen velocities is set so the struck kick's first 80 ms follow the
  measured kick's law (0.11 m/s at velocity 1, 8.65 m/s at 127); the data file is generated
  (`emit_kick.py`).
- Tympanum's `model` 3 (schema 90, `fixtures/v90.cantus`, ADR 0168), the kits list's
  *Model 7 (experimental)* switch, both locales.
- Tests: cantus-dsp `pulsus::struck` 15 (the physics 9, the kit 6), Pulsus's 85 green;
  cantus-project 86 green; `tympanum_e2e::model_3_plays_the_struck_kick_and_only_the_kick`
  and `tympanum_views_e2e::model_7_is_a_switch_of_its_own_beside_model_6`.
- The owner's kit: `F:\projects\cantus-work\listen\tympanum-r43\e1\escuchar.html` and
  its `abx` folder (16 trials; `listen_e1.py`).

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

Not done: the cost measure (the integrator's word comes first), the whole suite, clippy
and the WSL check.

## The third session (2026-11-28): "it sounds like a snare" — and why

The owner heard E1's kit: *"el modelado suena más como tarola que como bombo"*. Measured on
the very files he was given (`pair.py`: third octaves per stretch of time, the two
microphones summed, the model less the recording):

| | 0–20 ms | 20–100 ms | 100–400 ms | 400–1000 ms |
|---|---|---|---|---|
| soft, 400 Hz–12 kHz | +11 … +26 dB | +13 … +24 dB | +9 … +16 dB (500 Hz–1.3 kHz) | — |
| mid, above 5 kHz | +17 … +31 dB | +15 … +31 dB | — | — |
| every stroke, 125–315 Hz | within ±8 | −10 … +8 | **−20 … −31 dB** | **−40 … −70 dB** |

A burst of noise over the whole spectrum and no body: a snare. The per-microphone third
octaves over 600 ms of the second session (3–4 dB rms) had hidden both — the level-matching
per take hid the soft stroke, the 600 ms hid the ring, "to 5 kHz" hid the hiss.
**From now on a delivery is judged by `cells.py` (per stretch of time, each microphone and
the two summed, one gain a microphone for all strokes) before any audio is sent.**

### The noise

- The field's bands were one second-order section each: 6 dB an octave on each side, so a
  band at 1 kHz stood only 33 dB down at 10 kHz and fifteen bands of noise made a hiss over
  everything. Now three sections in a row (18 dB an octave, the same −3 dB width).
- The felt: the soft stroke's force is too bright against the recording's (its upper bands
  grow 10–15 dB more from soft to hard than the model's force does), so no linear field can
  serve the three strokes. `fit_all.py` holds the force's own spectrum to the recording's
  growth (its `felt` term), and `fit_field2.py` measures the field on the three strokes
  together, leaving out the stretches where the recording is at its own noise.

### The body: the low structure, read a third time

After 150 ms the model rang in one partial (44 Hz) where the recording rings in a dozen
(`late.py`). What the recording's other microphones say (`who.py`):

- **Which partials move air** — the room microphone: 44.1 Hz does (19 dB under the close
  microphones), 64.5 and 87.6 Hz do not (35 dB under).
- **Which belong to the batter** — the takes with the beater held on the head
  (`Kdrum_with_contact`): 44.1 and 64.5 Hz are gone, 86–88 Hz (resonant side) and 90–96 Hz
  (batter side) stay.
- **70.3 Hz is the room**, not the drum: it does not glide, the held beater does not touch
  it, both kick microphones hear it alike, every piece of the kit excites it, and
  `c / 2H` for a 2.44 m ceiling is 70.3 Hz. (It was a target of nothing, but it explains a
  partial no drum would give.)
- ESPRIT's short twins (45.9, 65.6, 71.9, 89.9 Hz) are the glide of 44.1, 64.6, 70.3 and
  88.0 Hz, not partials: `ident_low.py` had taken 65.6 Hz for an m = 0 mode and found a
  batter of 1.4 kg/m².

So: **44.1 Hz the heads together (the air column moving with them), 64.6 Hz the batter's
(1,1) — the longest ring, 6.2 s, as on every drum —, 88.0 Hz the resonant head's (1,1)**;
the m = 0 modes that push air at 118 and 145 Hz, short. Ordinary heads (`ident_low2.py`:
batter about 0.5 kg/m² at 630 N/m, a tighter resonant head, a vent, no port).

### What the voice lacked for it

- **A stroke off the centre and a microphone at an angle** were there; the modes with nodal
  diameters on the resonant head were not (`mmax` 0), nor any path to them.
- **The shell's air modes with nodal diameters** (`Cross`): `J_m(j′ r/a) cos mθ cos(lπz/L)`,
  `j′` the zeros of `J_m′` (1.841, 3.054, 4.201 — Abramowitz & Stegun), each an oscillator
  between the heads' modes of the same `m`: under its frequency (359 Hz for `m = 1` in a
  22-inch shell) it is air shuttling across — a mass on both heads and the path from the
  batter's (1,1) to the resonant head's.
- **Uneven heads** (`pulsus_struck_uneven.rs`): tension `T₀ (1 + Σ ε_p (r/a)^p cos(pθ − φ_p))`,
  the head's own modes found when the drum is built (Jacobi), then integrated as a perfect
  head's: twins part (the recording's 131.9/134.1 Hz), modes with nodal diameters gain a
  volume the air can push. Nothing more a sample.
- **What a head loses to the air it pushes** (`rad`): a resistance on each head's volume
  velocity. A mode that moves no air keeps ringing — the (1,1)'s 6 s against the
  fundamental's 2.5 — which one loss curve over frequency could not give.

With the structure and the radiation alone (no fit yet, no field): the ring after 100 ms
went from 20–60 dB short to within about ±10 dB in every band.

### The fit against what the ear is given (`fit_all.py`)

`cells.py`'s cells under 400 Hz on both microphones and their sum at three strokes, the
three named partials' rest frequencies, the hard stroke's glide, the felt's growth; group by
group (structure, stroke, losses, microphones, unevenness).

**The kick as it stands (`kick-all-3-field.json`, in the kit).** Batter 723 N/m and
0.57 kg/m², resonant head 1 900 N/m (its density and the shell's depth stand at their
bounds, 1.0 kg/m² and 0.50 m: the air's load in the model is still short of the real one's);
a 100 g beater landing 5.8 cm off the centre at 1.1, 3.8 and 9.2 m/s; contacts of 22, 13 and
9 ms (the head sets them: the felt's exponent, scanned from 1.65 to 3.5, changes nothing
under 800 Hz). `cells.py`, the two microphones summed, mean per cell: **soft 4.8 dB, mid
3.5 dB, hard 3.6 dB** (the first delivery had cells of +26 and −70 dB). The three named
partials within 1 % (44, 64.6, 88 Hz), the hard stroke's glide within 1 %, its fall within
0.7 dB.

What is still off, said plainly:

- **the soft stroke's first 20 ms carry 6–12 dB too much from 250 Hz to 5 kHz** (one cell
  at 630 Hz +28 dB). Neither the felt's exponent, nor a flat face, nor a heavier and slower
  beater (the foot behind it) moves it: within the first 20 ms the model is linear in the
  stroke's speed and the recording is not. Not understood yet;
- a few cells of ±10–16 dB in the ring (157 Hz late, 250 Hz late on the soft stroke);
- the room's 70 Hz and the toms' sympathy are not there (E5);
- the resonant head's density at its bound.

### The contact field, measured a second time (`fit_field2.py`)

- The **click** is the force through the band, gain from the first 6 ms (20 ms under
  2 kHz). With the disc growing without steps the force's own band energy at 8 kHz grows
  +12 and +18 dB from soft to mid to hard; the recording's click, +8 and +18.
- The **glow**: what the recording holds after 20 ms above the modal drum grows 12–16 dB
  from the mid stroke to the hard one where the click grows 6, and at the soft stroke it is
  the take's own floor. It follows `(Σ (T/T₀ − 1)²)^γ` with γ = 2 — the heads' excess of
  tension, read by the voice itself — within 1.4–3.6 dB over the stretches and strokes (a
  tail fed by the force's band, the first design, fitted 7–11 dB off and left a hiss; so
  did a feed from the stretch's losses).
- The recording's floor: 300–500 ms after the soft stroke. (A file's last 150 ms are faded:
  15–20 dB under the floor, and the first fit put noise where there is only the take's.)

### The cost

A hard stroke's first second went from 2.6 times real time to 0.3 on one core: four steps a
sample only while the beater is on the head (two after); a mode let go 110 dB under the
stroke's energy; the kick, the drift and the forces' sums in one pass; and the shell's cross
modes' sums over the heads made once a shape instead of once a mode — those alone were 80 %
of the cost. `tympanum_e2e` (through the app) 10 green; Pulsus 98 green; no whole suite, no
`full_kit_cost` yet (the integrator's word first).

### E2, the toms

`piece.py` names a piece (its takes, its microphones, its named partials); the judges and
the fits ask it (`CANTUS_PIECE=tom1`). DRSKit's toms have one microphone each, over the
batter: fundamentals 121, 77 and 62 Hz, glides of ×1.16, ×1.22 and ×1.23 on the hard stroke.

- **The structure**: two readings of which head is which were fitted side by side on tom 1
  (its 179, 211 and 275 Hz named); both ended at a looser batter and a tighter resonant head
  (949 and 2 365 N/m on tom 1) — as a tom is tuned.
- **The drum as one source** (`rad_net`): a resistance on the volume the drum pushes out in
  all. With each head losing on its own volume the fundamental (the heads moving together:
  no air pushed out) died first; in the recordings it is what rings for seconds.
- **The stick** — where the first toms failed the judge (+20 … +67 dB above 2 kHz on the
  soft stroke). The tip chattered: 12–24 contacts a stroke, the force a train of spikes. A
  stiff tip (3·10⁸ N/m^1.7) on a light head stands at the explicit step's edge of stability
  (`ω dt` 1.7), and the contact's damper, explicit, ran away at any useful value (the fit
  had driven it to zero). **The contact's law is now taken half a step ahead of itself**:
  `F = κ (1 + μ ẋ) / (1 + (½ κ′ dt² + κ μ dt) G)`, `G` what a unit force does to the gap's
  acceleration — one division, no iteration, a part in a thousand for a felt on a kick (its
  cells did not move). With a contact loss (`μ` ≥ 0.5) a stroke is one contact. A lossless
  tip still bounces: the head's modes that would carry its push away end at `jmax`.
- **The click's growth** held to the recording's in the fit (`felt`: where a softer
  stroke's recorded click is lost in the take's floor, the force must fall at least as far).
- **Glow or tail** after the click, chosen per piece by which serves its bands (the glow
  unless the tail is clearly better: tom 2 takes the tail, toms 1 and 3 the glow).

Against the recording (`pair.py` on the listening files): mid and hard strokes 4.3–6.7 dB
mean per cell, soft 5.6–7.4; the named partials within 1.5 % (tom 3's 101 Hz is not in the
model); the hard stroke's glide within 1 %. Known: tom 1's soft stroke +14 … +24 dB from 2
to 4 kHz in the first 100 ms (the same soft-stroke brightness as the kick's, not
understood); a ring short by 15–30 dB at 0.3–1.6 kHz after 100 ms, at the take's floor (a
fit of the upper modes' losses alone moved nothing: the judge's floor is where they are).

**In the kit**: tables 6, 7 and 8 (the studio kit's toms) are struck drums under model 7,
their strokes' speeds following the measured laws within 1.5 dB; `tympanum_e2e` — three
General MIDI tom keys at least play a struck tom. The owner's page:
`F:\projects\cantus-work\listen\tympanum-r43\e2\escuchar.html` (three toms, a fill across
them with the kick, 52 blind trials).

### E4 begun: the snare's wires (`pulsus_struck_wires.rs`)

DRSKit's snare (no take with the wires off): 195 Hz, a strong 294 Hz, 357 Hz on the
snare-side microphone, where the 4–10 kHz buzz peaks 12 ms after a hard stroke, 19 ms after
a mid one and 45 ms after a soft one, and lasts half a second. The wires are **collisions**:
contact points along their line on the snare-side head, each a mass on the strand's spring,
pressed against the head, meeting it through a one-sided spring with loss (taken half a step
ahead, as the stick's contact), all of it written about the pressed rest — a snare left
alone holds no energy and makes no sound. Their force feeds a field of its own. The tests:
the wires leave the head and fall back again and again; the energy only falls; they damp the
heads; lifted off they are not there, to the sample. Without wires the first guess of the
heads (5 000 and 2 950 N/m) rings at 198, 299 and 352 Hz. The fit holds the wires' force to
the snare-side microphone's buzz, stretch of time by stretch and stroke by stroke (`buzz`).

### E4: the snare, identified, and in the kit

- **The buzz came out of the collisions by itself.** Before any fit of the wires, their
  force's 4–10 kHz against the snare-side microphone's, per stretch of time (0–6, 6–20,
  20–60, 60–200, 200–500 ms), one gain for the three strokes: hard −45/−7/−4/−6/−25 dB
  against the recorded −15/−4/−3/−8/−23 (the first stretch is the stick's click, not the
  wires); mid −53/−14/−10/−13/−40 against −23/−11/−5/−10/−25; soft −36/−22/−19/−23/−53
  against −36/−31/−18/−20/−39. The buzz arrives later after a soft stroke, as recorded.
- The fit stood still at first: the named partial was taken as the *strongest* peak near
  it, which changes hands as anything moves (a pit the simplex never left). Now the
  *nearest* peak. And a piece's cells begin at its own lowest partial: a snare microphone's
  40–160 Hz are the toms and the kick answering.
- The field after the click is fed by the wires' own force (the wire field).
- Result (`snare-all-3-field.json`, the kit's table 5): 195 and 294 Hz within 0.2 %; mid and
  hard strokes within about ±10 dB from 300 Hz to 12 kHz through 400 ms on the two
  microphones' sum; the soft stroke's click 14–23 dB too strong above 2 kHz and its late
  buzz short above 6 kHz. Kit tests: the measured law within 1.5 dB; the highs outlast the
  stick.

### The contact's skin

Every piece's soft stroke was brighter than the recorded one in its first 20 ms (the kick
+6…+12 dB from 250 Hz to 5 kHz). Neither the felt's exponent, a flat face, nor a heavier
and slower beater moved it: within those 20 ms the model was linear in the stroke's speed.
`BeaterSpec::skin`: under a soft skin `s` the law sees `√(x² + s²) − s` — a slow stroke
settles through it, a fast one is through at once. A felt's 3 mm: the kick's soft stroke
4.8 → 4.0 dB a cell, its hard one 3.6 → 3.1 (`kick-all-5-field.json`, in the kit). A stick's
skin (a head's coating: tenths of a millimetre) does little: the toms' and the snare's soft
clicks stay too strong.

### E5 begun: the pieces hear each other

What a drum pushes out reaches the others' heads as a sound pressure `ρ₀ Q̈ / 4π d`, 64
samples later, on the bank's own clock. Nothing fitted — and held to the recorded kit's own
microphones during its hard kick (`sympathy.py`: each piece's answer against the kick's
level):

| the kick's answer on | recorded | the model, as the air carries it |
|---|---|---|
| tom 2, its note (77 Hz) | −20.3 dB | −23.7 dB |
| tom 3, its note (62 Hz) | −34.5 dB | −31.7 dB |
| tom 1, its note (121 Hz) | −63 dB (it hardly answers) | −15.8 dB |
| tom 2's 124 and 154 Hz | −28.9, −44.9 dB | −49, −6 dB |
| the snare's wires (3–10 kHz, 20–200 ms) | −57.5 dB | −23.6 dB |

Two notes within 3 dB with nothing fitted; the rest wrong. The recorded answers are led by
the modes a wave passing *across* a head drives (tom 2's 124 Hz, tom 1's 179 Hz), which the
same pressure on a whole head does not make; and they are a new measure of each drum's
modes, not yet used (tom 1's silent fundamental says its two heads are more alike than the
fit made them). **So only the snare answers for now**: it hears 0.18 of this bare source's
pressure, at which its wires' buzz under the kick stands 53 dB under the kick (recorded:
57). The wires' press cannot do it instead: pressed hard enough to be quiet under the kick
(2.1 mm), the snare's own soft stroke has no buzz at all.

### A groove through the kit itself (`groove.py`)

Two bars and a fill played through Pulsus with the studio kit's pads — the voice the app
plays, strokes falling on heads that still ring, the snare answering the kick — beside the
same groove put together from DRSKit's recorded strokes: the long-term third octaves within
±6 dB (2.4 dB mean; model 6: 3.7 dB), the crest 21.9 dB against the recorded 21.2 (model 6:
27.5 dB — its spikes), the level between the strokes −27.4 dB against −28.0.

### No two strokes are the same stroke

Variation from its causes (the plan's E5), nothing drawn on the sound: where a stroke lands
wanders about its usual place — five landing places tabulated a piece (`LANDS`), 4 mm for
the kick's beater, 12 mm for a stick — and its speed by 3 %, both drawn from the piece's own
count of strokes (the same song, the same strokes; a piece's first stroke is the piece as
identified). Through the kit, twelve strokes at one velocity (`variation.py`), with the
first values tried:

| | the model | the recorded kits (the plan, §3) |
|---|---|---|
| the kick's level from stroke to stroke | 0.13–0.30 dB | 0.21–0.34 dB |
| a tom's spectrum | 0.87–1.56 dB | 0.85–1.5 dB |
| the snare's spectrum | 1.1–1.4 dB | 1.4–2.0 dB in general |

### The wires, a second time

A scan of the wires' mass and press against the snare-side microphone's buzz (per stretch of
time, three strokes): 0.6 g a point pressed 0.1 mm — 2.0 dB mean from the recorded (3.5
before; the soft and mid strokes' late buzz was 5–11 dB short), the wire field within
2.6 dB (6.2). In the kit as `snare-all-5-field.json`. The buzz under the kick is then held
by what the snare hears (0.04 of the bare source's pressure: −54 dB against the recorded
−57, which may be the kick's own highs in the snare's microphones — an upper bound; under
a softer kick the model's wires do not leave the head at all).

**A fault the cut-in-any-chunks test found**: the exchange between the pieces settled who
answers per segment of a call, and its clock stood still while nothing sounded — a block cut
in single samples rendered other bits than one cut in 480. Now settled per stretch of 64
samples from the whole of the last one, the clock counting every sample.

The groove and the roll through the kit, after all of the above: the long-term third
octaves 2.3 and 2.2 dB mean from the recorded strokes', the crests 21.4 against 21.2 dB and
18.1 against 18.4 dB.

### The suite, and the disk

After master's merge (1f3f19667) the Windows workspace suite ran on the branch through
`cargo test --workspace` — **the wrong way on this disk**: its dev target took 73 GB and F:
fell from 84 to 5.9 GB free. Stopped at test binary 575 of about 870 — **7 221 tests passed,
none failed, 193 ignored** (the whole workspace but cantus-ui's integration tests from
`hosted_view_isolated` on) — and `target\debug` deleted (80 GB free again). The right way
was already in the tree with master's merge: `tools/test/suite-windows.sh` (cantus-ui in
batches whose executables are deleted as they pass). To run: the rest of cantus-ui that way,
the workspace clippy, and the WSL check (`tools/wsl/guarded.sh`), one at a time and never
beside another session's suite. A build of the voice alone goes to `target-dsp`
(`CARGO_TARGET_DIR=target-dsp`, about 2 GB) so that it never waits on a suite's lock.

### The plates begin: a first look at a recorded cymbal

A cymbal is not a drum, and the first measurements say how far from one (`cymbal_look.py`, on
DRSKit's Paiste cymbals — a Formula 602 Medium hi-hat, a Giant Beat and a 602 crash, and a 602
thin crash played as the ride):

| | what the recording says |
|---|---|
| the closed hat | T30 0.30–0.45 s in every octave, loudest at 4–16 kHz |
| the open hat | T30 6–9 s; some 450 partials stand out under 3 kHz (≈ 150 a kHz above 1 kHz) |
| the ride, with the tip | T30 12–15 s in the lows, 7.7 s at 4 kHz; on a hard stroke the 2–4 kHz octaves peak **260–487 ms after it** |
| the ride's bell | every octave peaks within 1–4 ms |
| the crash | from soft to hard the octaves grow 14, 7, 13, 18, 22, 32, 35, 35 dB (125 Hz → 16 kHz); a hard stroke's centroid walks 9 211 → 1 755 → 3 848 → 5 947 → 5 829 → 4 626 Hz over 0–5, 5–20, 20–60, 60–200, 200–600, 600–2 000 ms, while a soft one stays at 600–850 Hz |

Then nine agents measured the four cymbals properly, two of them with no job but to measure and
derive everything again by other routes — and **the verifiers overturned five load-bearing
claims**, the first look's included. It is all in `research/cymbals-model7/` (its README distils
the nine things that decide the design); the short version:

- every DRSKit file is faded out linearly over its last 22.5 %, starting 175–438 ms after a
  closed-hat contact — no cymbal decay is honest without dividing it out (the drums' fits are
  untouched: their files are long enough that the fade falls past the judge's last stretch);
- **the closed hat is noise, not clatter** (crest 8.9–10.8 dB against Gaussian noise's 11.3,
  kurtosis below a matched decaying-noise reference), so nothing has to resolve collisions in
  time there — while **semi-open *is* the open plates with 4.4× the damping**, by three
  independent routes, and closed is neither;
- the partial counts were a window's own peak density (they rise as 1/T with no saturation from
  0.25 to 4 s). Chance-corrected: 25–53 a kHz (open hat under 1.5 kHz), 92–97 (ride), 1–21
  (crashes above 500 Hz) — and the flat plate's density then *confirms* the thickness taken from
  the published mass, so theory sets the mode budget, not the files;
- the open hat struck harder rings **longer**, not shorter: the level-dependent damping lives
  entirely in the first 300 ms, so a bank whose T60 follows the velocity would be wrong;
- the hi-hat's rim is 5–18× softer than the physics report's guess (`K ≈ 3.25 D/a²`, derived in
  exact rational arithmetic, the per-harmonic compliance converging), so the closed plates touch
  nearly the whole circumference and "two or three rim points" cannot stand;
- and the energy-conserving scheme conserves an *identity of its update*, not the physics: with
  its coupling tensor scaled by 1.7, or drawn at random every step, the conserved quantity still
  holds to 3e−12 — a passivity test would pass with the nonlinearity wrong.

The bar is corrected with them: above 630 Hz the recordings' own stroke-to-stroke scatter is
**0.95–1.48 dB** a third octave, so 3–4 dB is twice it where the cymbal lives; below 160 Hz the
movement is bleed and the stand, and those bands come out of the gain fit.

Three things follow from the first look, and the study did not move them. **A plate is a crowd**: 150 partials a kHz is not a bank anyone
identifies one by one — the lows are named, the rest must come from a law. **A plate rings for
seconds**: the judge's four stretches end at a second, so `pair.py --plate` adds 1–2, 2–4 and
4–8 s and the two third octaves a drum never needed (12.7 and 16 kHz), with a warning that a
cell past a recorded take's fade says what the editor did (a drum's judgement is unchanged to
the number). **And a crash is not linear**: the octaves do not grow together, and on the ride
the highs arrive *after* the stick has gone — energy climbing from the struck modes, which no
bank of free modes and no fitted bloom can do. That is the plan's §3.6 risk, and the reason
the work starts with measurement and physics rather than code: what the hi-hat, the ride and
the crash each ask for, and which published method can answer it inside real time.

### The plates designed, and the silence nobody could have heard

Five gap experiments, three independent designs and a judge
(`research/cymbals-model7/design/`: `DESIGN.md`, `BRIEF.md`, every design whole, every gap
report). What it changed:

- **The acoustics cannot give a cymbal's diameter, provably**: the Weyl density and the mode
  ladder both go as `a⁴/m`, so they are one measurement, and Paiste's weights go as `m ∝
  a³·⁰⁻³·⁵` — a two-inch change moves the predicted density by 5–11 % against a ±26 %
  measurement. Triangulating the five microphones' onset delays works **only for the ride**
  (its four strike zones separate by 265 mm → 19–23 in, and `Ride_rest` turns out to be an
  **edge** stroke); each crash has one articulation, hence no measurable extent. The alloys are
  now sourced, not assumed (602 = CuSn20, Giant Beat = CuSn8), and the ride's published mass
  was wrong in the first study: its thickness moves +13 %, its impedance +29 %.
- **The ride is not linear after all**: one band of sixteen leaves the linear envelope by
  +0.37 dB/dB (4.9–9.5 dB over the ladder against a 1.90 dB own-scatter) — but its total energy
  conserves (0.94–1.08, r ≥ 0.99), so it is a *transfer*, not a gain: the crashes' mechanism
  with a knee below the softest stroke, one scalar, bit-exactly null.
- **The hi-hat needs no squeeze film**: over 300–1 000 Hz the squeeze number at the plate's
  radius is 0.005–0.29, so the air vents and no spring exists; where the film would be the
  right order its damping is three to five orders too large. The pre-knock is the stand and the
  pedal.
- The drums' `f64` Verlet would cost **3.56 cores** for a linear plate kit and be +88.5 cents
  wrong at 16 kHz: a plate wants an exact impulse-invariant resonator, one step a sample.
- The order changes with the measurements: **the ride's bow first**, not the hi-hat. The plan
  put the hat first because it is the busiest piece of a groove — an argument written before
  any of this was measured; the ride's bow has the best-measured decay law in the corpus
  (±16 % from 250 Hz to 10 kHz over 113 points) and 157 nameable lines, so if the plate voice
  is wrong it says so in five days with nothing else in the way.

**And a silence no render test could have caught.** A mono microphone of a broad piece is given
the recording's *side* signal alone (drums-gen 2, cue 7: one source in both capsules combed the
hat into fixed lines) — and a struck piece is one object. Asked for its other side it is not
quiet but **exactly nothing**: in its own close microphone, in a mono room microphone, and in
every other piece's bleed. Nothing shows today, because no plate is struck and a struck drum's
`width` is 0; the first day of the plates would have met a cymbal that does not sound and no
reason why. The paths now ask what they mean to ask — *has this piece another side?* — through
`one_source`, set from the bank's own `stands_in`, held by two tests: the predicate interrogated
against the bank table by table, and the mono path under models 5, 6 and 7.

One question for the ear that fell out of it, deliberately left for a measurement: `measured`
means two things at once — *a recording's two sides* and *a recording's room already in the
sound* — and only the first is corrected. So a **struck** drum is still given a recorded table's
room send (0.15 where a modal voice gets 0.6) while having no room in it at all, which is
exactly the missing room the log complains about above. Nothing was changed on a guess.

### The cost, measured at last: the physics costs fifteen times the tables

`full_kit_cost` had **never been run at generation 7** — the cymbals' study found that, and
every per-piece cost figure in the plan and in every report was generation 5's. The test now
measures every generation **in one run** (best of five, one thread, release, a busy kit:
sixteenth hats, kick, snare, toms, crash, ride over 30 s), on a machine held quiet by the other
session:

| | a busy full kit | kick | snare | tom | hat | crash | ride |
|---|---|---|---|---|---|---|---|
| generation 5 (the tables) | **7.0 %** of a core | 1.10 | 1.15 | 1.01 | 1.39 | 1.67 | 1.95 % |
| generation 6 | 7.2 % | 1.11 | 1.10 | 0.99 | 1.50 | 1.70 | 1.84 % |
| **generation 7 (the struck drums)** | **106.8 %** | **27.61** | **42.23** | **14.98** | 1.35 | 1.57 | 1.79 % |

So the five struck pieces cost about **fifteen times** the tables they replaced, and a busy kit
under model 7 **does not fit in one core** (the plates are still generation 6's here, which is
why the hat, the crash and the ride barely move). The snare is the dearest piece of all —
42 % on its own — because its wires are sixteen one-sided collisions beside two heads.

This is what the owner's order said it would be: *quality first, the cost measured and not a
gate* (`tympanum-plan.md` §5), and the first kick was 2.6× real time before the adaptive rate
and the culling brought it to 0.3×. But the number has to be said plainly: **as it stands, model
7 is a rendering voice, not yet a playing one**, and an economy tier is no longer a later
nicety — it is what makes the physics playable. The lever the plates' design found applies to
the drums too: a mode integrated by `f64` velocity Verlet at two to four steps a sample costs
far more than the same mode as an exact impulse-invariant resonator at one step, and the heads
are linear between strokes (the glide is slow). That is the next measurement, not a guess.

## Where it stands (2026-11-28, evening)

- **E1 the kick, E2 the toms, E4 the snare with its wires**: all in the kit under model 7,
  each heard in versions by the owner or sent to him (the first kick: "a snare"; no word yet
  on the rest). Against the recording per cell: the kick 3.1–4.0 dB, the toms 4.3–7.4 dB,
  the snare about ±10 dB above 300 Hz.
- **E5**: the snare answers the kick; the toms' answers are measured and wait.
- Soft strokes under a stick are still too bright; the toms' ring short at 0.3–1.6 kHz near
  the takes' floor; the kick's resonant head stands at its density's bound; the room (its
  70 Hz mode) is not there.
- **The plates have begun**: measured for the first time (above), the judge made ready for
  them, and the understanding under way — the recordings of every hi-hat, ride and crash
  articulation, the physics of a free-edge plate and of the nonlinear ones, and where a plate
  piece fits in the kit's bank. ADR 0168 says plainly that a cymbal is not a drum and that
  `model` 3 is a mixed kit until they are built.
- **Cost, now measured properly** (`full_kit_cost`, every generation in one run, above): a busy
  kit **106.8 % of a core** under model 7 against 7.0 % under model 5 — the snare alone 42 %.
  The physics costs fifteen times the tables, and an economy tier is what will make it playable.
- The Windows workspace suite ran on the branch after master's merge (below). **The workspace
  clippy is clean** with `-D warnings` and `--all-targets` (8 minutes), once three things it
  found in the voice were mended: `Drum::strike` is the tests' own by `#[cfg(test)]` (the kit
  always says where a stroke lands), the exchange's inner loop takes the slice's iterator, and
  `clock % AIR == 0` is `is_multiple_of` — `pulsus` 108 green after them. `rustfmt --check` is
  clean on every `.rs` the branch changed; `cargo fmt --all` cannot run on this machine at all
  (os error 206, the command line too long — as `release.yml` says, the formatting gate is
  Linux's). **Linux's clippy is clean too**, through `tools/wsl/guarded.sh` (exit 0 at
  9a22570b1, with the plug-ins-without-an-editor check beside it) — which is the run that
  catches what a Windows build never shows. Left: the rest of the Windows suite through
  `tools/test/suite-windows.sh`, the Linux workspace test, and `full_kit_cost` — none of them
  beside another session's suite, and none beside a research agent's work, because they are the
  runs that time things.

## The bake: a piece records itself (2026-11-30, ADR 0169, BACKLOG §4c.3)

The owner asked for Tympanum's own freeze, per piece, with a switch for who decides when it is
made again. Four deliveries, and the number that justifies all of it: **the kick costs 35.6 %
of a core computed and 0.17 % baked — 209×** (`baked_cost`, best of three in one run).

**It drives the real bank.** A take is rendered by `struck::kit::Bank` exactly as the kit plays
it, so a baked take *is* the physics and not a fit of it — the distinction this round already
measured, where a free parametric fit lands 4.37 dB per cell from a recorded hit, further than
a *different stroke of the same drum*. A take is a stroke in order: the voice's strokes already
wander by their causes, so take *k* of a layer is the piece's *k*-th stroke.

**Three things it taught while being built**, each of which changed the design:

1. **The stop rule cannot depend on the level.** The snare's wires caught it: with the render
   stopping at a noise floor, a take advanced the piece by a different number of samples than
   the live voice did, so the second stroke met the wires in another state. The floor trims
   what is stored and never stops the render.
2. **A take must keep the air the piece pushed out.** Otherwise a baked kick goes quiet to the
   rest of the kit and the snare's buzz under it disappears. It keeps the model's own `Q̈`
   beside the sound, and the live snare's lane under a baked kick is identical to the bit.
3. **Two toms were one drum.** A kit picks a tom's struck drum by diameter, and the studio
   kit's four toms over three drums put two pieces in one place — the second's stroke re-tuned
   the first *while it still rang*. Each tom table now has places of its own; a five-piece kit
   costs exactly what it did before (an untaken place is skipped), and every kit is held to the
   places a table has by a test.

**What a baked piece is, said exactly**: a *sampled kit of itself*, the best one that could be
made. A stroke on a drum at rest **is** the live voice's own stroke, sample for sample, through
the mics, the bleed, the room and the render's blocks. What it cannot carry is the drum's
memory, and the three consequences are measured rather than described — velocity quantised to
the layers (under 2 dB), the takes coming round again (36.3 dB under the first, against the
live voice's 20.6 dB: it is still wandering), and a stroke inside the last one's ring differing
(peaks within 2.5 dB in a 120 bpm groove, 0.54 dB struck apart, because the contact is not
linear). Every one of those is a sampled kit's limit with no way out; here the live voice is a
click away.

**The face**: a chip a piece under the lit modelled kit, lit when baked, its own bar while it
bakes, a click that stops it; *All*; what the kit holds; and the switch — **Live** (default:
computed at once and baked again in the background), **Ask**, **Keep** (the older sound, marked
as old). Both locales, and three end-to-end tests through `CantusApp::assemble` — the click
reaches the engine's own `prepare`, and the row reads whole at 100, 150 and 200 % in English
and Spanish.

**What it weighs** (`bake_weight`, by hand): at −96 dB a kick was 70 MB and a floor tom 60, both
running the whole eight seconds allowed; the default now stops at −72 dB and five seconds — and
with the kick's low losses measured off the recording (below) it holds **25.3 MB and comes to
rest in 3.55 s**, where before it was 39 MB and never came to rest at all. A snare 4.7 MB, a rack
tom 14.5, a floor tom 38.7 — a six-piece kit a little under 100 MB.

**And a finding for the ear, from that measurement**: the modelled kick is still over −60 dB at
**nearly seven seconds**. A real 22-inch kick with a pillow in it is quiet well under a second.
Its damping is not finished, whatever the tables say — this goes to the owner with E1.

### The kick's tail, measured on two recorded kits — and where it came from

The finding above was a guess about a real kick ("quiet well under a second") against a
measurement of ours. `tools/tympanum-phys/tail.py` now measures both the same way: the RMS
envelope in dB below the peak, when it last falls under −20, −40 and −60 dB, and T20/T30 with
the T60 they extrapolate to, per octave as well as whole — and, for a recorded file, **with the
editorial fade named rather than fitted** (DRSKit's files fade linearly over their last 22.5 %,
so nothing past that point is the drum).

Two kits recorded by different people, measured on their kick microphones:

| | DRSKit (27 takes, front mic) | AaSiMonster (DrumGizmo, 30 takes, no fade) |
|---|---|---|
| the file itself | 0.9 – 2.5 s (median 1.39) | 1.17 s |
| under −20 dB by | 0.28 s | 0.16 s |
| under −60 dB by | 1.34 s (inside its fade) | 0.98 s |
| T60, 90–180 Hz | 0.94 s | 0.63 s |
| T60, 180–355 Hz | 0.56 s | 0.83 s |
| T60, 355–710 Hz | 0.48 s | 0.32 s |

So a modern muffled kick is **gone by about a second**, its fundamental's T60 between 0.6 and
0.95 s. Ours is over −60 dB at nearly seven.

**Where ours comes from is in the data, not in the physics.** The kick's fitted loss curve
(`pulsus_struck_kick_data.rs`) dips to **σ = 0.69 1/s at 70 Hz** between 4.11 at 45 Hz and 5.18
at 100 Hz. σ is an amplitude rate, so 0.69 is a **T60 of ten seconds**. A mode that moves air
never shows it — the radiation resistance (`rad`, 17 Pa·s/m³ on each head's volume velocity)
carries it off in a fraction of a second — but a mode with a **nodal diameter moves no net
air**, so for that one 0.69 is the whole story, and it rings for ten seconds under everything.

The fit could not have known: its judge reads cells over the first 600 ms, where the radiating
modes are all anyone hears, so σ below 130 Hz was free to go anywhere small. **The lesson is the
judge's, not the model's**: a fit that is never shown the tail will put the tail wherever the
first half-second prefers.

**What to do, in order** (the measurements above are the target):

1. **Put the tail in the judge.** `pair.py`'s cells stop at a second; add the band T60s to 1.5 s
   and the −20/−40 dB crossings, measured with `tail.py` on both sides. Nothing else is honest
   until the objective can see what it is getting wrong.
2. **Then the pillow, which is the missing physics.** Every kick in both kits is muffled, and a
   pillow against a head damps *all* its modes — the ones that radiate nothing included —
   because it is friction over a patch of the surface and not a loss of air. As a term it is one
   number and cheap: for each mode, `σ += R ∫_patch φ² dA / ∫_head φ² dA`, computed once in
   `prepare`. Raising the whole loss curve instead would dull the attack and the radiating modes
   that already match within the bar.
3. **Re-fit, and judge the first 600 ms again.** The cells that pass today must still pass.

#### The number the recordings give, and what it costs the judge

Measured, not chosen. Three ways of reading DRSKit's own kick:

| | | |
|---|---|---|
| the 45–90 Hz band, 27 takes, before the fade | T60 **3.07 s** | σ = 6.908 / 3.07 = **2.25 1/s** |
| the 44.1 Hz partial, both mics | T60 1.93 / 1.94 s | σ ≈ 3.6 |
| the 64.6 Hz partial | T60 **5.61 s on the batter mic, 2.10 s on the resonant one** | σ 1.2 / 3.3 |
| the 88.0 Hz partial | T60 1.84 / 1.54 s | σ ≈ 3.8 – 4.5 |

A partial that decays 2.7× slower on one microphone than on the other is not one mode. The
drum's 64.6 Hz dies in about two seconds, as the resonant mic hears it; what hangs on the
batter mic for five and a half is local to that microphone — the stand, the floor, the near
field — which is the lesson the cymbal study already wrote down for below 160 Hz. **The fit was
shown that, and it answered with a mode that rings ten seconds.** It is not a background tone,
before anyone asks: the same band on the kick mic while a snare or a tom is struck sits at −99
to −111 dB, and the files begin at the onset with no hum before it.

So the low end of the curve takes the band's own measured rate, at 30, 45 and 70 Hz alike
(σ = 2.2502, against the fit's 4.11, 4.11 and **0.69**), and every variant was measured both ways
before choosing:

| σ at 30 / 45 / 70 Hz | the judge, mean &#124;d&#124; a cell | the kick's own tail (median of six rows) | T60 45–90 Hz |
|---|---|---|---|
| 4.11 · 4.11 · 0.69 *(shipped)* | 3.41 dB | under −60 dB at 3.79 s (7.04 s struck softly) | 4.52 s |
| **2.25 · 2.25 · 2.25** *(the band's)* | **3.39 dB** | **2.13 s** | **2.62 s** |
| 3.57 · 3.57 · 3.29 *(per partial)* | 3.60 dB | 1.55 s | 1.99 s |
| 4.11 · 4.11 · 2.25 | 3.54 dB | 1.86 s | 2.39 s |
| 4.11 · 4.11 · 4.71 *(no dip at all)* | 4.00 dB | 1.50 s | 2.04 s |

The band's own rate is the only one that makes that judge **better** — 3.41 → 3.39 dB a cell,
over the first second — while the tail goes from seven seconds to under three.

**And then the listening judge disagreed, which is the part worth keeping.** `pair.py` reads the
same four stretches but matches each pair at its own RMS, so it hears shape rather than level,
and on the three single strokes it went **4.3 / 3.7 / 3.1 → 4.6 / 3.7 / 3.6 dB** a cell, its
worst cell from 16 to 27 dB. The late lows did improve — the hard stroke's 400–1000 ms row at
62 / 79 / 99 Hz went from +9 / +1 / +14 dB to +2 / −2 / +9 — but **198 Hz at 400–1000 ms fell
from −8 to −27 dB**: damping the big low modes starves what feeds the shell's air late, and
that band is above everything the edit touched. One number cannot be moved on its own.

That worst cell is worth following, because it says what a single-piece fit can and cannot be
asked for. On the **kick's own microphones** the 177–223 Hz band at 400–1000 ms after a kick
stroke sits at −67 and −71 dB below their peaks — the kick has nearly nothing there late. On
**tom 1's microphone it is at −28 dB**, on tom 2's −37, on the snare's −51: what rings at
178.9 Hz (tom 1's own named partial) half a second after the kick is **tom 1, in sympathy**, not
the kick. So that cell is at the recording's floor and the fit was being asked to make the
kick's own shell answer for another drum. It is also why the cell cannot be rescued by weighting
it: the kit's exchange is in `kit.rs`, where it belongs, and a piece identified alone must not
carry it. Restricting the judge to the cells where the recording stands within 40 dB of its own
top does not change the verdict either (the soft stroke 3.37 → 3.60, the middle one 3.63 → 3.43,
the hard 2.99 → 3.08): on shape the one-number edit is a wash, and on the tail it is 2.5×.

So the honest fix is the one the order above already named: **the tail goes into the fit's
objective** (`fit_all.py`, `CANTUS_TAIL_T60`, the band's measured T60 as |log| of the ratio, a
drum that never comes to rest refused outright) and the `losses` group — the radiation of each
head, the net, the air column, the stretch law and the whole loss curve — is fitted again with
it, so the fit can pay for the tail wherever it is cheapest instead of one point paying for all
of it.

**And the other four pieces were measured the same way before touching anything**, because the
same judge fitted them: tom 1 rings 1.63 s recorded against 1.41 modelled, tom 2 3.89 against
2.95, tom 3 3.14 against 3.24, the snare 0.58 against 0.37 (under −60 dB, median of the takes).
Open toms **do** ring for seconds, and the snare is gone in half of one. The kick was the only
piece whose tail was wrong, and it was wrong by 3–5×.

#### What the first attempt changed, and what it cost

`pulsus_struck_kick_data.rs` regenerated from `kick-all-7.json` (`emit_kick.py`, so the
microphones' gains and the beater's speeds at the level law's velocities are re-derived with
it, not hand-edited beside it): σ 2.2502 at 30, 45 and 70 Hz, GAIN `[1.297e-4, 3.052e-4]`,
the speeds 0.285 … 7.766 m/s.

| | before | after |
|---|---|---|
| the judge, first second, mean &#124;d&#124; a cell | 3.41 dB | **3.39 dB** |
| under −60 dB (median of six rows) | 3.79 s | **2.13 s** |
| under −60 dB, struck softly | 7.04 s | **2.84 s** |
| T60 45–90 Hz | 4.52 s | 2.62 s *(recorded: 3.07 s)* |
| its bake at −96 dB | 70 MB, the whole 8 s allowed | **41.4 MB, at rest in 4.92 s** |
| its bake at the default's floor | 39 MB | **25.3 MB, at rest in 3.55 s** |

#### The re-fit, which is what ships

`CANTUS_TAIL_T60=3.07` and the `losses` group again (three sweeps, 450 evaluations): the fit
chose **σ 2.33 at 70 Hz** — within a tenth of the 2.25 the band measures — and paid for the late
energy it lost by **halving the batter's radiation resistance** (17.14 → 10.81 Pa·s/m³) and
raising the net (0.180 → 0.291), with σ 3.89 / 4.67 / 4.46 at 30–45 / 100 / 130 Hz and the
stretch law 3.30 → 2.99. Its tail term came to **0.0**: the modelled band now decays as the
recording's does. `fit_field2.py` then fitted the contact field again over it, and `emit_kick.py`
re-derived the microphones' gains and the beater's speeds, as it must.

| | shipped | one number moved | **the re-fit** |
|---|---|---|---|
| the fit's judge, mean &#124;d&#124; a cell | 3.41 dB | 3.39 | **3.39** |
| the audible cells (within 40 dB of the recording's top), four pairs | 3.24 dB | 3.27 | **3.28** |
| under −60 dB, median of six rows | 3.79 s | 2.13 | **1.88 s** |
| T60 45–90 Hz *(recorded: 3.07 s)* | 4.52 s | 2.62 | **2.41 s** |
| its bake at the default's floor | 39 MB, never at rest | 25.3 MB | **23.7 MB, at rest in 3.33 s** |

So: **the same match where it can be heard, to four hundredths of a dB, and a tail that is
finally the recording's.** The owner's blind test of the two is in
`cantus-work/listen/tympanum-r43/e1-cola` — eight trials a stroke between the two versions, not
against the recording, because the question is whether anything was lost, not whether the model
is perfect.

#### And what the groove then showed about the bake itself

With the kick fixed, `bake_demo.py` rendered the same rock figure live and with all five pieces
baked. The long-term level landed within 0.14 dB, but **one ghost note stood 7.9 dB under the
live voice's** — a stroke at velocity 36 playing the velocity-24 layer. That is a sampled kit's
oldest audible flaw and it had no business in a bake of the physics, so a baked take is now
**brought to the level its own velocity asks for**, read straight between the two layers'
measured levels (`Baked::levels`, `gain_for`: the bake's own law, measured on its own takes, no
table beside it). At a layer's velocity the gain is exactly 1, so a stroke there is still the
live voice to the bit — held by the test that was already there.

After it: each stroke within **1.08 dB** of the live voice on average and 60 % within 1 dB (the
roll 0.89 dB and 76 %), the worst now **4.2 dB** — and that one is the drum's memory, a ghost
note on a head that was still moving, which no file can hold. The owner's own pair is in
`cantus-work/listen/tympanum-r43/horneado`.

The one-number attempt stands in the history for its numbers; what ships is the re-fit. **`DSP_VERSION` does not move either way**, and that is a decision
rather than an omission: it is model 7's
own sound, which nothing released plays (ADR 0168 left it unchanged for the same reason), and
model 7 has no pinned hash or golden of its own. Models 5 and 6, the sampled kits and every
other unit render the same bits. Pulsus's 128 tests pass, the level law among them.

## And a bake is kept between sessions (2026-11-30, ADR 0169's amendment, §4c.3 item 1)

The first of what the bake left open. A finished bake is written into the instrument's own
folder (`<data>/cache/tympanum/<key>.cbake`) and the worker **reads it instead of rendering it
again**: about thirty milliseconds for a kick against the twelve seconds of baking it. The same
drum is the same file for every song, so re-baking after an undo costs nothing and two songs
share the files; and a song whose pieces are baked plays them from its first bar after a
restart, instead of playing live until the workers catch up.

**Why the name is a hint and not the proof.** §4c.3 proposed SHA-256 over the piece's
parameters. What shipped is cheaper and stronger: the file's name is FNV-1a over what the bake
*is* — the kit, the piece, its table, the tuning, ring and gain by their bits, the grid, the
rate, the trim, `DSP_VERSION` — and the file then repeats that identity inside itself, so a read
refuses a file whose stored identity is not the one asked for. A collision can only miss the
cache and bake again; it can never serve one drum's sound for another's. Nothing has to be
trusted on the strength of a hash. A file cut short anywhere, lengthened, or simply not one is
refused rather than played half: eight cut lengths and three kinds of rubbish are in the test.

**What it does not do, measured rather than waved away.** It does not *stream* a take from disk,
so the 512 MB the registry holds still bounds one session — which is the ceiling §4c.3 named
streaming as the way past. A six-piece kit is a little under 100 MB, so that ceiling is six kits
deep, and streaming a take means a disk read under a real-time deadline (ADR 0005) plus the
prefetching machine a sampled kit needs. So it is in the backlog as §4c.3 item 1b with the
numbers, and the cache buys what it can honestly buy: the seconds, and a *disk* size instead of
a memory one. Settings says what the folder holds, beside the sample cache, with a *Clear*; the
folder keeps to 4 GB by letting the oldest go, and never touches a file written in the last ten
minutes, because the other Cantus window may be writing it.

The proof that it is a speed and not a meaning is one test comparing a cached bake with a fresh
render of the same drum, and one that plants a file **no render could produce** — every sample
inverted — and then finds exactly that in the registry: the one way to say *it was read, not
baked again* without timing anything on a busy runner.

## And the kit hands you the sample library it generated (2026-11-30, §4c.3 item 2)

The second leftover, and the one nobody else offers: ***Export this kit as a sample pack***. A
chip beside *All* writes the whole modelled kit out as a **DrumGizmo folder** — a `<drumkit>`
file, a `Midimap.xml`, one `<instrument>` file a piece and a 24-bit WAV a take — with
`cantus-physics.json` beside it saying exactly which physics made each file.

**Why that format, and not one of ours.** It is open and published; Cantus already *reads* it,
in code written against the real DRSKit; and a folder of plain WAVs with XML beside them is the
one drum-kit shape nothing has to be bought to open. Which also gives the test its spine: the
kit goes **out** through a writer we wrote and comes **back** through a reader written for
somebody else's files — and the writer's shape is checked against the real DRSKit's own XML,
element by element and attribute by attribute, down to `filechannel` counting from one as theirs
does. An emulation that shares our mistake proves nothing (round 36's lesson, HUI's tables).

Every sample is compared with the bake it came from, to the bit 24 bits can hold. Nothing is
normalised: one gain for the whole kit, and only if a stroke stood over full scale, so the
pieces keep their balance exactly and the README says the number. The end-to-end test, through
`CantusApp::assemble`, writes the kick's twenty-four strokes and then **installs the folder back
into Cantus** as anybody else's DrumGizmo kit — the SFZ and the microphones where the installer
puts them.

**What the folder says about itself**, in its README, is the part worth keeping: a sampled kit
of a physical drum has limits the drum does not, and they are written down rather than hidden
— the velocities quantised to the layers, the takes coming round again, no stroke on a head that
is still moving, and the pieces no longer answering each other. `cantus-physics.json` is how you
get all of that back: it names the model, `DSP_VERSION`, the kit, the rate and each piece's
table, tuning, ring, gain and grid. It names the tables rather than copying their constants,
because a table *is* the drum — generated and pinned to `DSP_VERSION`.

The writer lives in `cantus-content` (GPL-3.0-or-later) and the job that joins it to the bakes
in `cantus-ui`; **not** in `cantus-engine`, which is MPL-2.0 and must not depend on a GPL crate
(ADR 0047). The job is one worker with a bar over `2 × takes`: every piece baked — through the
engine's own `make`, so a drum already cached is read instead of rendered again — and then every
take written, with a *Stop* that leaves what it has written where it is and says so.

And the licence, as the owner decided for Cantus's own packs: the sounds your copy generated are
yours, to use, change and sell, with no condition and no credit asked.

## The owner's ear, 2026-11-30: "suenan bien las pruebas"

Both pages, approved by ear: `e1-cola` (the kick before and after its tail was measured and
re-fitted) and `horneado` (the live voice against the baked one). He did not report ABX counts,
so what is recorded here is what he said — **it sounds good** — and not a blind result at
chance. On that word:

- **the kick's re-fitted losses stay** (σ(70) 2.33, the batter's radiation halved): nothing was
  lost where it can be heard, which is what the measurement said too (the audible cells moved
  3.24 → 3.28 dB a cell) and what the question was for;
- **the bake is approved as a voice**: the kit may ship with it, and the in-zone level
  correction stands as the thing that made the ghost notes right.

What his word does *not* settle, and is still open on purpose: the kit as a whole against a
recording. The cymbals are still the interim tables, and that is the next work.

## The plates, in code: the mode set and the resonator

L1's first two pieces are in, as `cantus_dsp::pulsus::struck::plate` — one line added to
`pulsus_struck.rs`, which is what the design promised. Neither is reachable from the app yet;
both are held by their own tests, and the module carries a narrow `allow(dead_code)` that leaves
with the strike.

### The mode set (`pulsus_struck_plate.rs`, nine tests)

A cymbal's modes cannot be listed, and round 43 measured why before any of this was written: at
the ride's own modal density the band under 3 kHz holds about 260 modes while an ESPRIT of order
160 can describe 80, so the share of band energy the identified modes carry falls from 98 % at
315 Hz to 0 % at 1 kHz **in all three microphones at once** — the analysis running out of room,
not the instrument. So the set is generated, from two numbers that were weighed (a diameter and
a mass) and laws with a measurement behind each: the identified lines carry the low end, a
jittered lattice takes over above them, every generated mode is a pair split by a constant
**0.81 %**, and the damping is per plate rather than one law.

Two of my own mistakes were caught by those tests rather than by review, and both are worth
keeping on the record:

- **a split ceiling of 0.2 of the local spacing** bit at 560 Hz and so reproduced the very
  defect the measurement had corrected — a split that shrinks in cents as the frequency rises
  and rings dead. The ceiling is physics, not taste: a pair's members must not reach its
  neighbours, so it is **half** the spacing, and the pairs merge into one even lattice at about
  1.4 kHz, which is what a cymbal's top end is;
- **the generator dropped pairs** the jitter had brought too close, which pulled the density to
  24.6 Hz where the plate's own asks for 22.8 and made two salts build different kits. Modes are
  now **pushed apart** (level repulsion, which is the measurement: zero gaps under 0.5 Hz in 40
  of 40 band cells), never removed.

### The resonator (`pulsus_struck_plate_bank.rs`, twenty-four tests)

`bank::Bank` is the exact, impulse-invariant modal resonator the three designs converged on: one
complex one-pole a mode, `z' = p z + j g F` with `p = e^{(−σ + jω_d)/fs}` rounded once from f64
into f32, read as `Re z`, both observation lanes accumulated in the same pass. 14 flop a ringing
mode. The drums' `f64` Verlet would be +88.5 cents sharp at 16 kHz at OS 2 and cost 3.56 cores
for the kit's five plates.

What the tests measure, each against something the recurrence does not share:

| | measured | the bar |
|---|---|---|
| a struck mode against **its closed form** `g aⁿ sin(nθ)`, evaluated term by term in f64 | **4.3e−6** of peak, worst of 32 modes over four rates | 2e−5 |
| the same mode against the **continuous** `(1/fs) e^{−σt} sin(ω_d t)/ω_d` | **1.0e−5** of peak | 5e−5 |
| the rendered frequency at 44.1 / 48 / 96 / 192 kHz, same set | **0.00012 cents**, worst of 20 | 0.1 cent (T‑17) |
| the rendered T60, a mode a third octave from 100 Hz to 12.5 kHz | **−0.27 %** at 317 Hz | 2 % (T‑18) |
| block 1 / 7 / 64 / 480 / 4 096, cull on | the **same bits** | tolerance 0 (T‑15) |
| `voice(1, 1)` | the stored poles **bit for bit** | tolerance 0 (T‑9) |
| net modal energy, nothing driving it, 60 s | **monotone** throughout | never rises (T‑21) |
| what the cull costs, the same plate rendered with it and without | **5.0e−11** of peak, 206 dB under | its own bound, 9.6e−10 |
| the largest pole radius in the kit, all four rates | 1 − 1.49e−6, a factor **3.1** inside the ceiling | strictly inside |

Both estimators are pinned on signals whose answer is known before anything is measured with
them — the crossing estimator to **0.00001 cents** over 36 generated sinusoids, the decay
estimator to **0.003 %** over 8. That discipline is this round's, and it is there because the
Exemplar bug three days ago was made *worse* by a measurement believed too early.

**One correction to the design, measured.** DESIGN §1.2 writes the force into the real part
(`zr' = pr·zr − pi·zi + g·F`). That lane answers an impulse with a **cosine** where the mode
answers with a sine: the two are in quadrature, so it sits `√2` of the peak away from the
continuous mode at every frequency — measured 1.412–1.420, +3.0 dB, flat from 79 Hz to 11.2 kHz.
The audible part is the attack: under that lane the first sample of force lands on every mode at
full amplitude at once instead of each rising from zero over its own first quarter period, and
on a 167-mode plate that single sample is **+5.5 dB over the whole plate's peak** — a click the
plate does not have. The force goes into the imaginary part, which is also a flop cheaper.

### What is still owed on L1

The strike through the drum's Hunt–Crossley contact; the zone shapes that fill the two
observation weights (the design's `shape`/`gdisc` tables, and `struck::kit::stands_in` extended
to the cymbal tables, which is what gives a plate its side lane); the wiring into the kit's bank
and the end-to-end path through `CantusApp::assemble`. **The cost is still the design's estimate
and not a measurement** — 0.21 of a core for 5 930 modes, from a flop count; the measured figure
needs a quiet machine and is owed before L1 is called done.

### The first plate renders: the owner said no twice, and both times he was right

`the_rides_first_sound` (`CANTUS_PLATE_DUMP=<folder>`) plays the ride's generated set through the
new resonator. It was rendered this early on purpose - to measure the gap before writing the next
piece against a guess - and it earned its keep, because the owner listened twice and said no
twice ("esos ride no suenan a rides", then "esos ultimos suenan igual de mal"), and both causes
were mine rather than a missing feature. Both were also invisible to the third-octave judge.

| | judge, dB a cell | centroid at the attack | loudest octave |
|---|---|---|---|
| the recording (take 09) | - | 4 618 Hz | 250 Hz |
| 1. displacement, drawn weights | 15.8 | **121 Hz** | 250 Hz |
| 2. acceleration, drawn weights | 12.2 | 4 845 | 4 kHz |
| 3. **measured weights, 94 lines anchored** | **9.8** | 8 790 | **250 Hz** |

**A microphone hears acceleration, not displacement.** `Re z` is the modal displacement and
reading it straight into a lane left out `omega^2` - 84 dB across seven octaves. The centroid came
out at 121 Hz where the recording's is 4 606, flat in time where a ride's falls by 3.3 over two
seconds: a low hum with a plate behind it, which is what he heard.

**A mode shape takes both signs.** A log-normal draw is always positive, so every mode was driven
from the same side of zero and the 1 747 of them added coherently at the attack and incoherently
after - a crest of 32.9 dB where the recording has 18.9, a click with a thin tail. With signs
drawn it came to 17.2.

**And the big one: the identified lines are the instrument, not a low-end detail.** The study
identified **94 lines from 79 Hz to 2 992 Hz** with the level each of three microphones gave them
at three stroke strengths, and the first mode set kept **five** - the ones under 160 Hz - and
generated the rest. The reason for generating was right (the identified set carries 0-98 % of a
band and swings between neighbouring third octaves in all three microphones at once: an ESPRIT of
order 160 against 260 modes), but it does not follow that the lines should be thrown away. Summed
per octave from their own levels they give take 09's octave shape within 1-4 dB from 250 Hz to
2 kHz, **the 13 dB notch at 1 kHz included**, and the ride's loudest octave rests on essentially
one line at 344.2 Hz. No lattice and no power law makes that.

So `ladder()` now **anchors**: each line takes the nearest lattice mode, which is then at the
measured frequency with the measured weights, and `tools/tympanum-phys/emit_plate.py` generates
them into `pulsus_struck_plate_ride_data.rs`. Nothing is added or removed, so the Weyl density
stays exactly what the lattice built - which matters, because the lines **cluster past the
average density** (six between 344 and 373 Hz, a span the Weyl count gives 2.5 modes), so a line
reaches up to 48.8 Hz for a mode where the pairs are 22.9 apart. That is allowed and it is
recorded as a question rather than fixed by a rule: merging the lines the data cannot separate
merges only 7 of the 94 by their own spread and leaves the cluster standing.

Where the third render stands: **9.75 dB a cell** against take 09 (10.04 against the hard take),
within 2-6 dB an octave from 500 Hz up with the right loudest octave, 12 dB short at 125 Hz, and
the attack twice too bright. The decay law survives its first real test - against the hard take,
the only one long enough to measure a 12 s ring, the rendered octave T30s read
13.4/13.3/13.1/13.0/12.5/9.1/5.2/2.5 s against 15.2/12.6/12.3/11.9/9.5/7.7/5.1/2.4.

**The one number the render does not have is the per-mode weight above 3 kHz**, where the lines
stop. The data's own top bins suggest +4 to +8 dB an octave, and both are selection rather than
physics - ESPRIT finds the strongest lines of a band and a higher band holds more modes - so
carried to 16 kHz the slope made the top octave the loudest in the render (centroid 15.6 kHz).
The curve is held **flat** above its last bin and claims no trend; that it lands within 5 dB of
the recording up there is luck and is written down as luck. Which also means the earlier claim
about the cascade stays **open**: the 160 us contact's own spectrum is -18.1 dB at 8 kHz and
-42.6 at 16, so either something makes up 15-38 dB there (the cascade) or the real per-mode weight
rises ~20 dB over the flat curve. The radiation model separates them; another render does not
(`research/cymbals-model7/reports/measured-first-plate-render.md`).

And one thing deliberately not offered: a soft stroke against a hard one. A linear plate's strokes
differ only in level, so a "pp against ff" page would be a fiction until the chain, the arrest
ceiling and the hat's contact ring land.

## The method itself, written down (`docs/MODELLING.md`)

Four deliveries of the plate sounded wrong to the owner while every spectral test on them was
green, and each time the cause was a measurement I had not made or had made badly - a
displacement read where a microphone hears an acceleration, a band's decay fitted and
mistaken for a mode's, a noiseless plate, a split law fitted to a truncated half of itself,
and a generated pair left louder than any measured line of its region. None of those is
specific to a cymbal. They are now `docs/MODELLING.md`: twenty-six rules in four sections
(the instrument that judges, fitting a law to data, the model itself, the loop), plus the
gates G1-G7 a voice passes before anyone calls it done. Three of those gates are new and are
what this round's failures cost: the late spectrum's lumpiness (G2), the modulation spectrum
band by band (G3) and the envelope's wobble by rate (G6) - all three in the time domain,
because a spectrum reads magnitudes and the four complaints were all about how the sound
moved. `CLAUDE.md`'s "Read first" now names it beside `docs/RELEASING.md`, which it is modelled
on: a list of things already paid for once.

## The plate's wander, and the two things that were not the cause

The owner heard the ride's movement as wrong four times over, and the modulation map said what:
its wobble sat in one rate where the recording spreads it, and it was half as deep. Two
explanations were tested and measured false before the third was built.

**Not the mode set.** The centres became K interleaved families with Wigner-repelled spacings,
which is right on its own evidence - the identified lines' normalised spacings read P(s<0.3) =
0.129 against 0.259 for a Poisson draw and 0.068 for one repelled family - but fifteen renders
over families 1 to 6 and splits 0.4 to 1.6 Hz moved the wobble's concentration from 0.46 to 0.67,
where **six draws of one setting** moved it from 0.49 to 0.57. The sweep cannot choose between
settings it cannot separate from its own seed, so families stayed at 3 (the spacing statistics)
and the split returned to 0.86 Hz (the envelope data). The attack centroid swings 25 % on the seed
alone, which retires that column from this kind of sweep altogether.

**Not the level spread inside a band.** Partials within 10 dB of their band's loudest: 8 on the
recording, 7 on the render, 8 on its modes alone.

**What it was**, reproduced on a synthetic set before a line of Rust was written: the decay and
level scatter the model already carries. A band whose partials die at different rates is ruled by
its longest-lived one after a moment, and one pair beats at one rate. A synthetic set with only
those two scatters reads 23.5 / 0.11 / 0.48 / 0.04 for lumpiness, depth, concentration and slow
share, against the render's 8.9 / 0.09 / 0.50 / 0.02. The same set with **±4 dB of slow amplitude
wander** reads 11.2 / 0.20 / 0.23 / 0.12 against the recording's 9.9 / 0.19 / 0.24 / 0.08.

So each mode's amplitude now drifts slowly by a few decibels, which is this voice's stand-in for
modes trading energy through the plate's nonlinearity. Delivered: the crest went from 4.2 dB short
to 0.2, the concentration and the slow share came inside tolerance for the first time, the
third-octave judge improved from 5.78 to 5.58 dB without being aimed at, and five gates outside
tolerance became two. The owner's word on it: *"va bien el ride ya suena mas real"*.

The four numbers are `Spec` values with their sweep written beside them (`wander_db`, `wander_hz`,
`click_db`, `floor_db`), and the noise floor is **off** on this plate - not for economy but
because, read band by band against the recording's 9.8/10.1/10.0/10.6/9.6/9.2 dB of lumpiness, it
takes the 6.4-12.8 kHz band to 6.4 where the wander alone leaves it at 8.2. The floor and the
wander were standing in for the same physics and only one of them also answers the modulation.

What stays open on the plate: the late spectrum is a decibel short (8.9 against 9.9, which neither
mechanism reaches alone and both together overshoot), and **a third of the recording's strongest
partials between 160 Hz and 3 kHz have nothing within a semitone in the model** - a gate that did
not exist before this round and that no third-octave judge can see, since a third octave is 26 %
wide.

## The kit's dynamics, and the two numbers that would fix them

The drums were judged against the only thing a sampled library is unambiguously good for: the same
drum struck twenty-six times at twenty-six strengths. A linear instrument answers them all alike -
every band grows by the same decibels, so the high band against the low band is a line of slope 1.
`tools/tympanum-phys/nonlinear.py` reads that slope, with the window control that tells a drum
from a studio compressor (a compressor is steep in every window; a strike nonlinearity collapses
once the head stops being deflected).

| | 0-20 ms | 20-60 | 60-150 | 150-400 | 400-900 |
|---|---|---|---|---|---|
| tom 1, the drum | 2.16 | 2.91 | 2.54 | 0.96 | 0.21 |
| tom 1, the voice through `Bank` | 1.07 | 0.89 | 1.01 | 1.16 | 1.24 |

**Four mechanisms were swept and none gives that shape.** The contact's skin from 0 to 4 mm moves
the brightness law by +0.27 where +1.1 is needed (and the kick, the only piece with any skin, is
the only piece close - the right mechanism, an order too small). The contact's exponent reaches
+0.56 at alpha 2.8 and stops behaving past it. The glow's gain and its new time constant lift the
early windows to 1.89 / 2.24 / 2.53 - the 60-150 ms cell lands on the drum's 2.54 - but they lift
the late ones with them, to 2.79 and 2.84 where the drum is at 0.96 and 0.21. And `loss_nl`, the
loss that grows with the stretch, moves the late slope from 2.14 to 2.38 over a tenfold range:
nothing.

**What it actually is**, measured rather than inferred from slopes:

| | T60 of the 2-12 kHz band |
|---|---|
| tom 1, 26 recorded takes | **80 to 122 ms** |
| the voice | **218 to 311 ms** |
| kick, 26 recorded takes | 62 to 141 ms |

The voice's top end rings two to three times too long, on every stroke. That is the whole late
story: by 400 ms the drum has no high band left and whatever a microphone reads there is floor,
which is why its slope falls to 0.21, while the model still has one and it still follows the
stroke. A hypothesis of mine died here too - the recording's high-band T60 barely moves with level
(+0.014 octaves per dB), so hard strokes do **not** lose their highs faster. It is simpler and
worse: every stroke has 150 ms of top end too much.

So the kit needs two numbers, and they are now targets and not guesses:

1. **The 2-12 kHz band must decay in about 100 ms, not 270.** The field's tails above 2 kHz and
   the high modes' damping are where that lives.
2. **The glow needs to be about sixteen times stronger** to bring the first three windows onto the
   drum's.

Both are measurable with the tool, through the shipped data, in minutes a setting.

### The two numbers: one fixed, one withdrawn, and the row that caught them

**Withdrawn: "tom 1's decay fitted to within 5 %".** That figure - 84 -> 131 ms against the
drum's 80 -> 122 - was the softest render and the hardest, two points of a row of nine. The row
read 85, 118, 326, 422, 422, 423, 423, 424, 424 ms against a drum flat between 80 and 147: every
stroke above the third rang four times too long and read the *same* 422 whatever the velocity, which
is the signature of something that does not depend on the stroke at all. It was the glow's own time
constant - 25 ms of energy is 345 ms of amplitude, and once the glow is the loudest thing over
2 kHz the whole band decays at *its* rate. A single number out of a row is not a measurement and a
flat column is a mechanism: both are now `docs/MODELLING.md` M28 and M29.

**The loss curve stands, and it was three pieces and not two.** It fell between 800 Hz and 2.5 kHz
on tom 1, tom 2 and the snare, which no head does. Lifting it is right, and each piece's lift is
chosen against its own recorded 2-12 kHz decay across every velocity layer.

**The glow's own time constant is real and is worth 8 ms on the toms.** Read against the hardest
stroke's decay shape it has a minimum where the level law alone has only a slope: 15.1, 6.7, **1.1**,
2.1 and 7.3 dB of shape error at 25, 15, 8, 4 and 0 ms. At the 25 ms the level law alone had asked
for, tom 1's hard stroke sat 17 dB too loud 60-150 ms in. The kick's 15 ms did not survive the
judge and the kick ships without it (below).

**The generator reproduces what ships again.** `glow_tau` and two fitted loss curves had been
hand-written into data whose header says *do not edit by hand*, so the next emit would have undone
them. Everything measured is back in the parameter files (`<piece>-shipped.json`), `emit_kick.py`
writes `glow_tau`, and every piece in the kit is now emitted from its own file rather than patched.

### Three traps, and the measurements they had corrupted

**The measurement itself was clipping (M32).** `soundfile.write` makes a 16-bit WAV unless told
otherwise, and a model microphone signal is in physical units - far over full scale. The attack
clipped flat moves the -5 dB point late, so a 72 ms decay read **1 586 ms**. It was caught only
because the voice built from a parameter file and the shipped data through `Bank` turned out to be
identical **to the decibel at every instant** - 0.0, -20.1, -33.1, -44.9, -63.3, -95.0 dB at 5, 25,
50, 100, 200 and 400 ms on both - while their files disagreed by a factor of fifteen. Every decay
number that went through a file this round was void. Two claims went with them:

- *"The snare's wires ring 625 -> 301 against the model's 583 -> 559 and lengthen with the stroke."*
  Measured off the samples the model reads **522 -> 360 ms and falls** with the stroke, as the drum
  does. The wires were never the problem; removing them makes the high band ring *longer* (2 683 ms),
  which is their own test's point.
- *"Tom 1's refit rings 288 -> 1 785 ms."* It reads 115 -> 75.

Nothing in `tools/` had the fault - every tool there normalises or names its subtype - so it was
mine alone, and `kit_law.t60_of` now takes samples so there is no file to get wrong.

**The fitter was deleting the glow's time constant (M33).** `field_glow_tau` describes the drum's
glow, not the field's level, but it shares the `field_` prefix that `fit_field2.py` strips before
measuring the bare drum. So every refit of the night fitted the field against a drum whose glow had
no constant and was then shipped with one. The tell was a refit that emitted a **byte-identical**
data file and still read 0.4-0.7 dB better on the judge: the difference was not the field at all.
Fixed, and the loop that brings the field onto the recording was fixed with it - it read the
correction it *wanted* rather than the one it *applied*, so a gain held at its ceiling left it
printing "the greatest correction 6.0 dB" for all fourteen passes without converging and without
saying that seventeen band-gains were pinned.

**My own tool was comparing a sum with one of its parts (M5 again).** `kit_law.py` named each
piece's recording by hand, and so judged the kick's **two-microphone sum** against the single
`Kdrum_front` file - and against `Kdrum_with_contact`, a different stroke from the
`Kdrum_without_contact` it was identified from. That is where "the kick's first window reads 1.66
against 2.50" came from. Measured microphone by microphone at its own articulation, the same model
reads **2.36 against 2.38** on the batter side and **1.92 against 2.02** on the resonant one: the
kick's first window was never wrong. `piece.py` now supplies both, since the identification's own
answer already lived there, and `permic.py` is the like-for-like comparison.

### The glow x8, withdrawn (M34)

It was chosen as "the most the level law allows". The judge - `cells.py`, third octaves per stretch
of time at three strokes, which is what the model is fitted against - says it is 3.4 dB wrong:

| tom 1, the glow at | x1 (the fit) | x2 | x3 | x5 | x8 |
|---|---|---|---|---|---|
| the judge, mid stroke | **3.9 dB** | 4.7 | 5.4 | 6.3 | 7.3 |
| the judge, hard stroke | **4.3 dB** | 4.8 | 5.4 | 6.2 | 7.1 |
| the level law, 20-60 ms (the drum: 2.74) | 1.57 | 1.76 | 1.87 | 2.00 | **2.11** |
| the decay row's error | 48 % | 43 % | **42 %** | 43 % | 48 % |

One gate is monotone one way, one monotone the other, and the third is flat - so the flat one
chooses nothing, the two monotone ones only trade, and the gate the model is fitted against decides.
The x8 bought its slope by making the mid and hard strokes too bright, which is exactly what a
level-law gate cannot see and a per-band one can.

### What ships, piece by piece, and why

Each piece was measured both ways - the 2-12 kHz decay across nine strokes against its own recorded
layers, and the judge over every cell - as it was before this round and with its loss curve, its
glow constant and its field refitted. The version that ships is named in bold:

| | the decay's error | the judge | | the decay | the judge |
|---|---|---|---|---|---|
| | *before* | *before* | | *refitted* | *refitted* |
| kick | 177 % | **3.39 dB** | | 92 % | 4.87 dB |
| snare | 24 % | 5.55 dB | | **19 %** | **5.20 dB** |
| tom 1 | 66 % | 4.44 dB | | **26 %** | 4.66 dB |
| tom 2 | **33 %** | **4.54 dB** | | 48 % | 4.77 dB |
| tom 3 | 55 % | 4.58 dB | | **22 %** | 5.19 dB |

- **The snare ships refitted**: both gates improve, and its loss curve was the third of the three
  that **fell** between 800 Hz and 2.5 kHz (19.8 to 18.0), which no head does. Lifted twice above
  1 kHz - the value its own softest strokes choose, where the head's losses are the only mechanism
  working - and its field refitted on the new drum.
- **Tom 1 and tom 3 ship refitted**: the decay's error falls by two and a half times for 0.22 and
  0.61 dB of judge. Tom 3's old row rose from 17 ms to 252 against a drum flat at 170, which is not
  a tolerance but a shape; it is now flat at about 200.
- **The kick and tom 2 ship as they were.** The kick's decay would halve, but 1.48 dB of judge is
  too much to pay for a row that stays wrong either way (92 %), and its 3.39 dB is the best of the
  five. Tom 2 is worse on both gates refitted, so nothing is taken from it.

### What is left, and what it is

**The level law is short on four of five pieces, and the mechanism is missing rather than mistuned.**
The heads' only nonlinearities are a loss that grows with the stretch (`loss_nl`) and a pitch that
glides with it; neither feeds the top of the spectrum from the bottom. The one path that does is the
field's **glow**, a stand-in for the coupling (M22), and the `cross` modes are the shell's air and
not head-to-head. On a tight head the stand-in cannot even be fitted: asked for the glow branch by
hand, the snare's fit returns **zero in all thirteen bands**, because the tension excess it is fed
from is small and the gain it would need exceeds the tool's own runaway limit.

**The snare's first window has no nonlinear source at all.** Over nine speeds, in the first 20 ms:
the contact's own force reads **0.96**, the wires' force **0.74**, the heads with the field's direct
path silenced **1.01**. The recording reads **1.81** on the top microphone and 1.94 on the bottom.
Pressing the wires thirty times harder does make them superlinear (2.36) and reaches 1.56 at the
microphone - and ruins the sustain, which goes to 2.93 and 4.67 where the drum reads 1.01 and 0.73.
A mechanism confined to the first window is what is wanted, and that is the coupling again.

**On four of five pieces the contact force does brighten with the stroke**, which was worth checking
before blaming it: 2.60 on the kick against the recording's 2.50, 1.74 on tom 1, 2.11 on tom 2,
3.34 on tom 3 - and 0.94 on the snare, the one piece whose heads are tight. The model's contact is
not the general fault.

**Tom 2 needs a mixture, and the fitter can only choose.** Its branch was not marginal: the tail
fits its bands within **3.1 dB** and the glow within **11.2**, and forced onto the glow the fit
never converges. So the tail is right about tom 2's band energies and the level law is right that
nothing in it climbs (1.43 and 1.59 against 2.08 and 2.69). The way out is both feeds at once -
a non-negative least squares over `direct`, `tail` and `glow` together, per band - which touches
every piece's fit and so needs its own round.

**The kick's 2-12 kHz decay is three times the drum's and nothing found reaches it**: not the head's
damping (301 -> 206 ms at every value from x1 to x12), not the glow's constant, not its field's
refit. What is left is the beater's click through the direct path and the resonant head's own band.

## The coupling that was already there, and the one thing that was missing

The owner asked for mode-to-mode coupling. The first thing to find out was whether the model has
any, and it does: each mode's stiffness is multiplied by the head's **instantaneous** tension, and
that tension is the exact Kirchhoff measure of the stretching, `½∫|∇w|²/A`, summed over the modes
every sample. So the coupling is there, it is physical, and it is not an envelope.

**And it works - on a tom.** Raising tom 1's in-plane stiffness and nothing else, with its field
switched off so the drum answers alone:

| tom 1, the bare drum | eh x1 | x2 | x4 | x16 | x64 |
|---|---|---|---|---|---|
| the law, 0-20 / 20-60 / 60-150 ms | 0.96 0.94 0.98 | 1.07 1.04 1.12 | 1.18 1.21 1.31 | 1.49 1.59 1.87 | 1.79 2.01 2.67 |

The drum reads 2.10 2.74 2.67, so x64 all but lands it. That kills the theory I had written down an
hour earlier - *"a term proportional to `q_i` can sharpen a mode that is already ringing and can
never start one at rest"* - because the strike leaves no mode at rest, and parametric pumping of an
already-excited mode grows faster than the pump. But it is not a fix: tom 1's fitted `eh` is already
**5.5e6 N/m** where a mylar head is about 1e6, and x64 would be 3.5e8. Two further hypotheses died
cheaply: the mode count is **not** under-counting the stretch (the law reads 0.96 at `jmax` 70 and
0.97 at 160, with `mmax` from 10 to 24), and the snare does not respond to the stretching at all -
**0.84 to 0.93 at x64** - because its head is seven times tighter and a tight head barely stretches.

### What was actually missing: the click had no power and the glow always had one

The field's two parts were not symmetrical. The *glow* has been fed by the tension excess **raised
to a power** since it was fitted, `γ` about 2. The *click* was fed by the contact force itself, so
the click's brightness was exactly as steep as the force's own - and that is a measurable quantity:

| over nine speeds, the first 20 ms | kick | tom 1 | tom 2 | tom 3 | snare |
|---|---|---|---|---|---|
| the contact force's own slope | **2.60** | 1.74 | 2.11 | 3.34 | **0.94** |
| what the recording reads | 2.50 | 2.10 | 1.56 | 1.48 | **1.81** |

The one piece whose heads are tight is the one whose click cannot brighten. So the click's feed was
given a power of its own, one line in the field's tick and a null at 1.0 that leaves every sample
where it was (`the_clicks_feed_is_the_force_itself_until_it_is_given_a_power`).

**What refuses it is the evidence** (M35). A parameter added to improve a number improves it; the
question is whether anything can say no. Three things did:

- **the kick**, whose contact force already reads 2.60 against its own 2.50, gets monotonically
  worse at every power the others want - **3.39 dB at 1.0, 4.77 at 1.5, 5.72 at 2.0** - and ships
  without one;
- **the snare's wires**, given a power on their own field: 5.02 dB at 1.0, then **6.13, 6.63,
  7.44**. Only the head's click wanted it;
- **tom 2**, which gains 0.05 dB of judge - noise - and doubles its decay's error, 33 % to 66 %,
  and ships without one.

The four that take it each find a minimum of their own, the field refitted at each power so the
click's level is the recording's and not the power's:

| the judge, over every cell | click^1 | ^1.5 | ^2 | ^3 |
|---|---|---|---|---|
| snare | 5.20 | 5.05 | **5.02** | 5.21 |
| tom 1 | 4.66 | **4.48** | 4.53 | 5.19 |
| tom 3 | 5.19 | **4.81** | 4.81 | - |
| kick | **3.39** | 4.77 | 5.72 | - |

### What ships, and what it bought

| | the drum's law | before | after | the judge |
|---|---|---|---|---|
| snare, click^2 | 1.81 1.01 0.73 | 0.81 0.83 0.65 | **1.00** 0.83 0.65 | 5.20 -> **5.02** |
| tom 1, click^1.5 | 2.10 2.74 2.67 | 1.01 0.94 0.98 | **1.37 1.39 1.50** | 4.66 -> **4.48** |
| tom 3, click^1.5 | 1.48 1.98 3.07 | 0.95 1.01 1.18 | **1.38 1.55 1.80** | 5.19 -> **4.81** |
| kick, click^1 | 2.38 2.34 2.26 | 2.36 2.28 2.58 | unchanged | 3.39 |
| tom 2, click^1 | 1.56 2.08 2.69 | 1.22 1.23 1.29 | unchanged | 4.54 |

**The sustain does not move by a decimal** at any power - 0.83 and 0.65 on the snare at 1, 1.5, 2
and 3 - which is what a mechanism confined to the contact should do and is the strongest sign that
it is the attack it is fixing. The cost is the decay row: 19 % to 23 % on the snare, 26 % to 35 % on
tom 1, 22 % to 35 % on tom 3.

**The snare is still the weakest piece of the five** and the owner is right that it needs more.
Its first window reads 1.00 where the drum reads 1.81, and the click's power is the only one of
four mechanisms that moved it at all without ruining something else: the stretching nonlinearity
does nothing on a tight head (0.84 to 0.93 at sixty-four times the stiffness), the wires reach 1.56
only pressed thirty times harder and then the sustain goes to 2.93 and 4.67 where the drum reads
1.01 and 0.73, and a smaller contact patch buys 0.84 to 1.26 for 2.4 dB of judge, monotonically,
with no minimum anywhere.

## All three feeds at once: it is tom 2's answer and nobody else's

The fitter chooses one feed per band by argmin and writes the others as zero, and tom 2 is the piece
where that is demonstrably the wrong shape of answer: the tail explains its band energies within
**3.1 dB** where the glow needs 11.2, and neither alone makes its level law, because a tail follows
the stick and by 60 ms the stick has gone. So the click, the tail, the glow and a snare's wires are
now solvable **together**, by non-negative least squares over every window a band can carry, each
feed confined to the windows it belongs in and the time constant scanned as before
(`CANTUS_FIELD_JOINT=1`).

**Only tom 2 wants it**, and it wants it on all three gates at once:

| tom 2 | the drum | the argmin | all three at once |
|---|---|---|---|
| the law, 0-20 / 20-60 / 60-150 ms | 1.56 2.08 2.69 | 1.22 1.23 1.29 | **1.28 1.29 1.38** |
| the 2-12 kHz decay, error over nine strokes | | 33 % | **16 %** |
| the judge, over every cell | | 4.54 dB | **4.41 dB** |

Everything else refuses it, and not narrowly: the kick goes **3.39 dB to 5.45**, the snare 5.02 to
6.09, tom 1 and tom 3 move by 0.01 and 0.03 - noise. Four variants were tried before accepting that,
and each was a defect of mine rather than of the method, which is why the numbers are worth keeping:

1. the solution vector was named `g`, which is also the microphones' gains, and it crashed the snare
   on its second microphone - the one piece with two;
2. the runaway guard the argmin has (*a feed a hundred times the click: a band with nothing to hold
   on to*) was missing, and the snare's glow reached **221 000** in a band where it ships at zero,
   judge 5.02 to 7.47;
3. the guard, once added, was applied to the click as well, whose gains are in the hundreds by
   construction - it deleted the click outright and cost tom 1 0.7 dB;
4. columns were pruned by comparing one feed's scale with the largest, and the feeds' natural sizes
   differ by orders (a force's band against the heads' tension excess), so the glow was dropped
   everywhere.

**Why it loses where it loses, measured and not guessed.** The loop that brings the field onto the
recording scales every gain in a window slice **by the same factor**, so it can correct a gain and
can never correct a *split*. With one feed per band it converges; with three it drives them all into
the ceiling. The kick's joint fit ends with **69 band-gains held at eight times their first fit** and
tom 2's with none. That is the thing to fix before this becomes the default - the bring-on stage,
not the fit - and it needs an observable that separates the feeds inside one window, which the
recording does not give.

So it ships as it stands: off by default, on for tom 2, with the reason written down.

### What the click's power costs

One `powf` a sample a field, on the three pieces that have one. Measured on a quiet machine with
the reference timed beside it and not taken from another day: two passes of `full_kit_cost` back
to back on the same binary, the second with `CANTUS_DIRECT_POW=1`, which switches the power off
without rebuilding anything.

| generation 7 | as it ships | the power off |
|---|---|---|
| the full kit | **101.2 %** of a core | **101.2 %** |
| key 36, the kick (power 1.0) | 27.07 % | 27.16 % |
| key 38, the snare (power 2.0) | 39.00 % | 38.58 % |
| key 45, a tom (power 1.5) | 14.69 % | 14.53 % |
| hat, crash, ride | 1.49 1.74 1.97 | 1.47 1.75 1.97 |

(The kit reads 101.2 % here against the **106.8 %** recorded earlier in this round, and generation
5 reads 6.1 % against 7.0 %: a reading taken on another day on another load is not a comparison,
which is why both passes above were run back to back. Neither figure corrects the other; they are
two days.)

So it costs about **1 % of a piece's own cost** - 0.42 points of the snare's 38.6 - and nothing
measurable on the kit, which reads 101.2 % either way. The reading has its own null in the same
run twice over: generations 5 and 6, which the change cannot touch, read 6.1 and 6.2 against 6.1
and 6.1, and the **kick**, whose power is 1.0 and whose samples are therefore identical, drifts
0.09 in the wrong direction. The difference being looked for is smaller than the drift of a piece
that did not change, so the balanced re-run planned against the compile that precedes the first
pass was not run: it would have measured the machine.

### The kick's long top end, localised and left alone

With the estimator reading samples instead of a clipped file (M32), the kick reads cleanly per
microphone, and the earlier claim that its resonant side was *ten times too short* was the clipping
and nothing else:

| the kick, 2-12 kHz decay across the row, ms | the drum | the model |
|---|---|---|
| batter (`Kdrum_front`) | 33 76 86 83 120 82 103 103 143 | 2 241 304 286 266 265 270 206 181 |
| resonant (`Kdrum_back`) | 93 262 238 274 237 251 305 283 246 | 2 211 220 208 183 188 214 252 223 |

**The resonant side is right** - about 210 ms against 250 - and the batter side is **2.8 times too
long**, about 250 against 90. Its law is right on both (2.36 against 2.38, 1.92 against 2.02).

**It is the glow, measured by switching it off**: the batter decay falls from about 280 ms to 30,
so the heads themselves hold 30 ms of top end where the drum holds 90, and the glow carries the
rest to 280. The click carries none of it (switching the click off changes nothing until the last
two strokes). The two lanes are independent, so the batter lane can be shortened alone, and
shortening it works exactly: at a quarter of its constant the batter row reads **91 98 103 97 61**
against the drum's 90, and the resonant row does not move by a millisecond.

**And the judge refuses it.** `CANTUS_FIELD_TAU_SCALE` keeps the per-band structure the band
energies chose and moves only its scale, fitting the gain again at the moved constant: the kick
goes from **3.39 dB to 4.23 at half and 5.57 at a quarter**, monotonically. It is the best-reading
piece of the five and the constant is strongly determined by its bands, so it keeps both - the
fitted constant and a batter-side decay three times the drum's.

What the two readings together say, which neither says alone: the heads are **too short** at the
top (30 ms against 90) and the glow is **too long** (280 against the 60 that would make up the
difference). The fit cannot make that move, because the loss curve is shared between the heads and
the glow's gains are tied to the band energies - so this one needs the heads' top end and the
glow fitted against each other, which is the same joint problem M36 names from the other end.

### What a player actually gets, and the test that proves it

Every test of the struck voice built it inside `cantus-dsp` or called `set_measured_gen` by hand.
None reached it the way a song does, which is the round-36 failure `CLAUDE.md` names - a voice with
dozens of green tests that never sounded in the application. So
`the_struck_pieces_reach_a_unit_through_the_model_key_and_only_the_drums` goes through a `Unit`:

- the `model` key is *set, never automated* - **1** the recorded tables, **2** their onsets through
  the stick's own contact, **3** the struck pieces where one stands and 2's behaviour elsewhere;
- at 1, 2 and 3 the kick, the snare and the crash all sound;
- between 2 and 3 the kick and the snare **change** - a struck piece took their place;
- between 2 and 3 the crash does **not change by a single bit**, which is the control: none stands
  there, so a difference on both would have meant something else moved and proved nothing;
- and the value a new instance is given is still **1.0**, with the assertion naming this file and
  ADR 0168 if it ever changes.

It passes. So **what ships by default in beta.19 is the recorded kit**, the struck drums are the
player's choice behind model 3, and the struck cymbals are selectable nowhere at all - the plate is
round 44 by plan and is referenced by no kit and no unit.

What the test does **not** say is whether any of it sounds good. That is still the snare at 5.02 dB
against its recording where a table reads zero by construction, and the owner, whose last word on
the drums is *"aun le falta mucho al snare"*.

### What model 7 is *not* guarded by: a golden

The measured kit's goldens hold the bits of models 5 and 6. **Model 7 has none.** What it has is
internal consistency - a baked take is the live voice's own stroke to the bit, the same bits however
the block is cut, a control at its default touching no sample - together with the level law against
the measured pieces and the nulls each mechanism ships with. Nothing stores a hash of what a struck
drum sounds like, so a refactor could change it and every test would still pass. The `for gen in
[5, 6, 7]` loop that looks like it covers the struck kit is `full_kit_cost`, a timing test.

That is defensible while model 7 is an experimental opt-in and model 1 is the default, and it is not
defensible the day model 7 becomes anyone's default. Adding one on the eve of a release would be
worse than not having it - it would freeze data that is still moving, and a golden is only meaningful
with the `DSP_VERSION` story that goes with it (`docs/RELEASING.md`). So it is written here as the
first thing round 44 owes the voice, before any more of it is tuned.
