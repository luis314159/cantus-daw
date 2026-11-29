# Round 43 — Tympanum: the generated kit made real by physics (the plan)

*2026-11-27. Phase 1 of the Tympanum session: analysis and plan only. Nothing was built or
run with cargo for this document; every number below is one the round-42 tools already
measured, and every cost marked "estimate" is one.*

The owner (2026-11-26): Tympanum is a **generated** drummer, modelled by physics. The recorded
kits (DRSKit, Virtuosity, Gogodze Phu II, Big Rusty, Unruly) stay supported and are the
**references and the ABX targets**, not the flagship. Of models 5 and 6 he said *"suena
horroroso, no se parece nada a algo real"*.

Read for this plan (on `r42/integration` 887228f96; `master` does not hold round 42 yet):

- the code: `crates/cantus-dsp/src/pulsus_measured*.rs` (models 5 and 6), `pulsus_acoustic*.rs`
  (model 4), `crates/cantus-core/src/inst/tympanum*.rs`;
- `docs/round42/tympanum-real.md` (§4 the findings, §8 the pivot plan, §10 the integration);
- `research/instruments-next/drums-physics-survey.md` (its "sample-first" column is discarded;
  its physics and its steps for the modelled family stand);
- the element analysis `F:\projects\cantus-work\listen\tympanum-real\analisis-elementos`
  (`numbers.json`, twelve pieces against four recorded kits at pp, mf and ff);
- ADR 0124 (the cost: a busy model 5 kit is 7.7–7.9 % of a core; a drum 0.5–0.7 %, a hat, ride
  or crash 1.8–2 %).

## 1. The diagnosis: why models 5 and 6 cannot get there

Models 5 and 6 are **analysis–resynthesis**: up to 512 measured partials as free-running
phasors plus 38 quarter-octave noise bands whose envelopes are 22 fitted breakpoints per
velocity layer. Three properties of that design are what the owner hears, and no refit
removes them:

1. **Nothing is caused by the strike.** The modes start at fitted amplitudes and phases; the
   bands are free noise under a fitted envelope; the stick is a separate noise burst and a
   separate knock. In a real drum the first 10–30 ms are *one coherent event*: the contact
   force through the head. Model 6 added a contact, but a half-sine of 0.8–1.8 ms where the
   measured contact is 3–8 ms (Wagner 2006; Dahl 2011), and only as a gain on the same
   fitted amplitudes.
2. **Velocity is a table of layers, not a law.** Every level-law fault of round 42 (the kick
   at 56 louder than at 80, the jazz ride at 127 under its 112, the rack tom −2.8 dB from 80
   to 96) came from blending or drawing between layers. A physical stroke has no layers:
   harder means more energy, a shorter contact, a deeper glide, wires past their threshold.
3. **Variation is drawn on the outputs** (random phases, ±1.5 dB a mode, ±0.7 dB a band), not
   on the causes. The jazz closed hat's 7–8 dB stroke-to-stroke change against the recordings'
   1.1–1.6 dB is that design, not a bad table.

On top of that the tables carry plain faults (§3: a kick with no highs, bleed fitted as part
of a cymbal). Those can be refitted, and are the cheapest audible gain, but they are not why
it "does not sound like anything real".

**So the plan is a new voice, not a seventh amendment of the same one.**

## 2. The design: model 7, a struck instrument

Working name **model 7** (Tympanum's `model` 3). Models 5 and 6 (`model` 1 and 2) stay
loadable and bit-identical for old songs (ADR 0059). A new Tympanum keeps `model` 1 until
model 7 passes its blind tests piece by piece; then the default moves.

What model 7 keeps from the round-40/42 work: the **measurements** (each reference drum's
partial frequencies and decays, the per-band T60s, the level laws, the take-to-take
statistics), the virtual microphones, the room, the object-per-piece engine, the SIMD modal
kernel. What it replaces: where the sound comes from.

| Part | Model 5/6 | Model 7 | Source |
|---|---|---|---|
| Head | free phasors at fitted amplitude and phase | each mode a **driven** resonator `z[n+1] = r·e^{jθ}·z[n] + g_k·F[n]`, `g_k ∝ φ_k(x_s)/M_k` | Adrien 1991; Avanzini & Marogna 2010 |
| Mode shapes | none (a 3-dB-an-octave tilt for `pos`) | the Bessel shape at the strike point `J_m(j_mn r_s/a)·cos(mθ_s)`, low-passed by the tip's (beater's) size `2J₁(k r_c)/(k r_c)` | Fletcher & Rossing ch. 18; Wagner 2006 |
| Strike | half-sine 0.8–1.8 ms scaling the fit | a **mass on a Hunt–Crossley contact** `F = k x^α + λ x^α ẋ`, the compression `x` read from the head's own modal displacement at the point, so the force has its sharp onset and its secondary bumps when the wave returns | Hunt & Crossley 1975; Avanzini & Rocchesso 2001; Ducceschi et al. 2021 (non-iterative, energy-stable); Bhanuprakash et al. 2024 |
| Glide | fitted per layer, one time constant | **energy-driven**: `ω_k(t) = ω_k·√(1 + β·E(t)/T₀)`, `E` summed from the modal states once per control step | Avanzini, Marogna & Bank, JASA 2012 |
| Air | one compression exponent (model 4), none (5/6) | **per mode**: an air mass lowering the `m ≥ 1` modes, an air spring `K = ρ₀c₀²S_eff²/V` raising the `m = 0` ones and coupling the two heads into doublets | Christian et al. 1984; Avanzini & Marogna 2010; Rossing et al. 1992 |
| Highs above the modal bank | free noise bands, 22 breakpoints | the **contact force itself through the band bank** (the coherent attack), feeding a per-band energy reservoir that decays at the band's measured T60 (the diffuse tail) | statistical energy analysis (Lyon & DeJong 1995); *the mapping onto our bank is this plan's inference* |
| Wires | bands lagged 1.5 ms | **one-sided stochastic collisions** driven by the snare-side head's displacement over a threshold, through the cavity | Avanzini & Marogna 2010 (lumped wires); Bilbao 2012 and Torin et al. 2014 for the physics |
| Velocity | 4–7 layers blended | the stick's impact speed; the level law is *checked*, not tabulated | — |
| Variation | drawn phases and levels | drawn **causes**: strike point, speed, tip stiffness (angle), and the head's state at the next hit | Wagner 2006; Danielsen et al. 2015 |

**Why a modal head needs the band bank.** A membrane's mode count below `f` is about
`(2.405·f/f₀₁)²/4`: a snare (f₀₁ ≈ 190 Hz) has ≈ 300 modes under 3 kHz, a kick (f₀₁ ≈ 60–75 Hz)
passes 256 modes near 1 kHz. Above the bank's reach the head is a dense field no listener
resolves mode by mode; there the physics that matters is *how much energy the contact put in
each band and how fast that band loses it*. Driving the bands with the real force keeps the
attack coherent with the head's low push, which is exactly what models 5 and 6 lack.

**Parameters come from the references, the behaviour from the equations.** Each kit's
`studio` and `jazz` drum is identified off its recorded counterpart (DRSKit, Virtuosity):
mode frequencies and T60s from the close mic's isolated partials (never from a band where
another piece bleeds), assigned to `(m,n)` by the air-loaded Bessel series; `k`, `α`, `λ` and
the stick's mass from the recordings' band-peak timing and the literature's contact times.
A new tool family `tools/tympanum-phys/` does this off line (the `cantus-refs` venv has numpy;
the system Python does not).

## 3. Piece by piece

Recorded range = DRSKit, Big Rusty, Virtuosity, Gogodze Phu II (`numbers.json`; hats also
Unruly). "Outside" means beyond the recorded kits' spread, in dB. Costs: today's are ADR
0124's measured ones; model 7's were estimates until `full_kit_cost` measured them (§5).
**It has now measured them, every generation in one run (2026-11-29): a busy kit takes 106.8 %
of a core under model 7 against 7.0 % under model 5 — the kick 27.6 %, the snare 42.2 %, a tom
15.0 %, the plates still generation 6's.** Every per-piece estimate below that was written
before that run is generation 5's, and the physics costs some fifteen times the tables: read
the sections' cost lines as what they are, estimates overtaken by a measurement.

### 3.1 Kick (bombo)

**What is missing, and the measure.**
- No highs after the attack: the Studio kick sits **12–39 dB under the darkest recording
  from 1 to 16 kHz** (model 6; model 5 4–8 dB under, a 10-ms click then nothing: T30 at
  2–8 kHz 70 ms and 14 ms against 158–3 217 ms recorded). It is a low sine.
- No body: **−9 to −18 dB at 160–630 Hz** (the shell, the resonant head, the batter's
  higher modes).
- The onset is not a beater: recorded bands peak at 7.2 / 9.3 / 8.7 / 7.1 ms (lows / mids /
  1.5–4 k / 4–12 k); model 6 Studio 21 / 2.2 / 1.9 / 3.9 ms.
- Level from stroke to stroke: model 5 1.41 dB, recordings 0.21–0.34 dB.
- The law was not monotone before round 42's patch (56 louder than 80).

**The model.** Two heads coupled through the shell's air (Avanzini & Marogna 2010 §III; the
doublets Fletcher & Bassett 1978 measured on a 40 Hz bass drum, within 1–5 % of theory); a
**felt beater**: Hunt–Crossley with a felt's exponent (`α ≈ 2.5–3`, Stulov 1995's felt) so
brightness rises steeply with speed (`t_c ∝ v^((1−α)/(1+α))`), a plastic beater as a stiffer
`k` and `α → 1.5`; the beater's face (≈ 3 cm) as the spatial low-pass; the energy glide
(Fletcher & Bassett's drum was still 5 % sharp 0.4 s after the blow); the port as a
Helmholtz leak on the air spring (shortens the (0,1) tail); two or three shell/hoop modes
driven by the heads' rim force; the force through the band bank for the slap.

**Cost.** Today 0.5–0.7 % of a core. Estimate: ≤ 256 batter modes + ≤ 48 resonant-head modes,
the contact for ≈ 10 ms (one weighted modal sum a sample), an energy sum per 16 samples:
**≤ 1.0 %**.

**Tests.** *Null:* `β = 0` renders the linear head to the bit; `K_air = 0` the single head;
models 1 and 2 untouched (golden hashes unchanged). *Law:* 17 velocities through the engine's
render, monotone on three seeds, each step within ±1.5 dB of DRSKit's (12, 6, 5.5, 3, 3.5,
3 dB). *Outside sources:* the contact time against a Hertz mass on a rigid target
(`t_c ∝ v^(−1/5)` for `α = 3/2`, analytic); the Bessel ratios against Fletcher & Rossing's
table; the doublet spacing against the two-oscillator closed form. *Spectral:* `elements.py`
— no third-octave band more than 3 dB outside at pp, mf, ff; T30 per octave inside the
recorded range; band peaks at 7–10 ms; stroke-to-stroke level 0.2–0.4 dB.

### 3.2 Snare (caja), ghost notes included

**What is missing, and the measure.**
- **Hollow at 500–630 Hz: −5 to −7 dB** (the body and the stick's wood).
- **A "boing"**: the ≈ 200 Hz tone rings 1.2–1.3 s (T30 at 125 Hz) against 0.3–1.0 s; on the
  spectrogram a line that goes on after the wires stopped. Physically the wires *damp* the
  snare-side head; a model whose wires are a parallel noise cannot shorten the tone.
- The onset: model 5's waveform peaks at 0.6–1.2 ms (DRSKit 7.5, Virtuosity 7.1 ms); model 6
  3.5 / 6.0 / 25.5 / 29.4 ms per band against 9.7 / 13.6 / 18 / 26 ms recorded. The grooves'
  crest stands 2–10 dB over the recorded kits' because of it.
- **Ghost notes** (41 % of a real drummer's snare strokes, GMD): Studio −3 to −9 dB at
  50–80 Hz; Jazz +7 dB at 80 Hz and +5 dB at 250 Hz, ringing 3.5 s at 125 Hz. A real ghost
  note is almost only wires and a dry tap; four of seven recorded snares are *brighter*
  soft.
- The Jazz snare's close mic is 7 dB under its overheads (Virtuosity's are level): it sounds
  far.

**The model.** Batter head + snare-side head on the air spring; the stick as §2's contact
(3–6 ms at mf, shorter when harder and towards the rim; the secondary contacts Wagner
measured at ≈ 3.75 and 5.6 ms must *appear*, not be added); the stick's own ring (modes near
0.4, 1.0, 1.7 and 2.7 kHz for ≈ 100 ms, driven by the contact's reaction). **The wires**:
`N` lumped wires (start 8–16), each a mass on a spring pressed against the snare-side head's
displacement at its point with a one-sided contact; while in contact a wire adds damping to
the head (this kills the boing), when the head outruns it the wire flies and slaps back — an
impact whose force goes into the head's high bands. A stochastic spread of the wires'
tensions and rest gaps makes the buzz dense. The threshold makes the wires' share rise as the
stroke softens (the ghost note) and gives sympathetic buzz for nothing: any lane that moves
the snare-side head (the kick, a tom) can pass the threshold. `wires off` is the same drum
with the contacts open. The cavity's lag is the air spring's own dynamics, not a constant.

**Cost.** Today 0.5–0.7 %. Estimate: 256 + 96 modes, 16 wire contacts a sample (each a
compare, a multiply-add and one modal sum shared by all through a precomputed row):
**≤ 1.3 %**.

**Tests.** *Null:* wires off equals the two-head drum to the bit; wire count 0 likewise; the
sympathetic send at 0 touches no sample. *Passivity:* after the stick leaves, the total
energy (heads + wires + air spring) never rises, at every block size. *Law:* DRSKit's
steps, and **the wires' share of the first 200 ms must rise as velocity falls** below 40.
*Spectral:* the element gate at pp, mf, ff and at ghost velocity (16–32); T30 at 125 Hz
0.3–1.0 s; band peaks at 5–11 ms with the lows last; a wires-off stroke against Virtuosity's
and Unruly's wires-off recordings. *Grooves:* the crest inside the recorded range in the nine
GMD grooves (`grooves.py`).

**Stays as it is for now:** rimshot and cross-stick (`caja-aro` already sits inside the
recorded range in thirds; no simulation literature exists) and rolls; brushes are a later
round (`tympanum-real.md` §5).

### 3.3 Toms (rack and floor)

**What is missing, and the measure.**
- Studio rack tom **+12 dB at 100 Hz**, −4 to −16 dB under 50 Hz; Jazz rack **+7–8 dB at
  320 Hz** (a cardboard tone).
- Studio floor tom **−7 to −8 dB at 8–10 kHz** (the stick's attack is dull), +4 dB at 80 Hz;
  Jazz floor −22 dB at 50 Hz, and **3.9 s at 250 Hz against 0.6–1.1 s**.
- Take-to-take spectrum 2.2–2.7 dB against 0.85–1.5 dB (rack).
- **Strike position does nothing physical**: on Virtuosity's rack tom the (1,1) region over
  the fundamental is −16 … −24 dB at the centre and −7 … −13 dB off it; round 42's band tilt
  could not reproduce it (`tympanum-real.md` §4.7).

**The model.** The same two-head engine: it is the piece a membrane models best (few, clear
modes). The resonant head's own tuning becomes a real control (it sets how long the tom
sings); per-mode air loading places the partials (the mass on `m ≥ 1`, the spring on
`m = 0` — one exponent cannot lower the (1,1) while raising the (0,2)); the energy glide
deepens when the drum is tuned down (`Δf/f ≈ ½βE/T₀`), which resampling gets backwards;
position is `J_m(j_mn r_s/a)`. `damp` becomes a loss added per mode `Δσ(ω) = σ₀ + σ₁k²`, not
an envelope.

**Cost.** Today 0.5–0.7 % each. Estimate **≤ 0.8 %** each (192 + 48 modes).

**Tests.** *Null:* `pos` at its default equals the identified drum; `damp` 0 and `tune` 0
to the bit. *Position:* the (1,1)/(0,1) ratio rises monotonically from centre to edge and
lands in Virtuosity's two measured ranges. *Glide:* a tom tuned down 4 semitones glides more
cents than at pitch (the energy law's sign). *Law and spectral:* as the kick; T30 at 250 Hz
0.6–1.1 s for the Jazz floor tom.

### 3.4 Hi-hat (closed, open, pedal)

**What is missing, and the measure.**
- A thud under the "chick": **+6 dB at 100 Hz (Studio), at 125–160 Hz (Jazz)**; open,
  **+9 dB at 100 Hz** — most likely other pieces' bleed fitted as part of the plates.
- The closed chick is sunk: **−4 to −6 dB at 1.3–2.5 kHz**.
- The Jazz closed hat changes **7–8 dB** from one stroke to the next (recorded 1.1–1.6 dB).
- The pedal: +3 to +5 dB above 12 kHz; nothing under 63 Hz (the foot's thump, 21–35 dB
  short on Jazz).
- Half-open is a crossfade of two tables, where a real one is a rattle.

**The model.** **Two plates**, each a modal bank identified from the open recordings (lows
excluded where the close mic shows bleed), joined by a one-sided contact at two or three rim
points with a gap set by the pedal: closed, the preload holds the contacts shut and each
plate damps the other; half open, they collide again and again (the sizzle's rate and level
follow gap and stroke); open, two free plates. The chick is the contact's own impact. The
stick is §2's contact with a wooden tip on bronze (short: stiff target). Sekiguchi & Samejima
2023 is the one physical hi-hat in the literature (two shells, off line); the lumped,
real-time form here is this plan's reduction of it. Above the bank, §3.6's cascade at low
drive.

**Cost.** Today 1.8–2 %. Estimate **≤ 3 %** (two banks of ≤ 256, culled as they fall
silent); the hat is the busiest piece of a groove, so this is the item `full_kit_cost`
watches.

**Tests.** *Null:* gap fully open equals two free plates summed, to the bit. *Continuity:*
CC4 swept 0 → 127 moves T30 at 8 kHz monotonically between the closed (193–224 ms recorded)
and open (1.0–2.6 s) values, no step. *Law; spectral gate* for closed, open and pedal;
stroke-to-stroke spectrum 1.1–2.0 dB (the stick's cause-driven variation only).

### 3.5 Ride (bow and bell)

**What is missing, and the measure.**
- **The bell has no ping: −10 dB at 1 kHz**, +6 dB at 200 Hz (Studio); Jazz −7 dB at 500 Hz.
- The bow is harsh: +4 to +6 dB at 4–6.4 kHz, −5 dB at 2 kHz; Jazz hollow at 300–600 Hz.
- **No sustained body**: the lows (63–250 Hz) die in 0.3–3 s where the recordings hold
  **7–10 s** (T30 281, 1 257, 3 037 ms against 9 461, 9 285, 6 795 ms on DRSKit).

**The model.** A modal plate with the bell's few strong, long modes identified on the bell
zone's recordings (the bell is the tonal piece: exactly what a modal bank does well); zone
= strike radius through the plate's mode shapes (bell, bow, edge are one cymbal, not three
tables); the wooden tip's contact gives the ping's click; a weak cascade (§3.6) for the wash
that builds under repeated strokes — a ride is the cymbal where re-strikes matter most, and
the driven modes add each stroke to what rings by the physics.

**Cost.** Today 1.8–2 %. Estimate **≤ 2.5 %**.

**Tests.** *Null:* cascade coupling 0 equals the linear plate to the bit. *Spectral:* the
gate for bow and bell; T30 at 63–250 Hz ≥ 6 s; the 1 kHz third inside the range on the bell.
*Law.* *Re-strike:* eight strokes at 200 ms never lose level against one stroke (on average,
three seeds).

### 3.6 Crash

**What is missing, and the measure.**
- **A boom no cymbal has: +7 to +11 dB at 125–200 Hz** (bleed in the fit); nothing under
  63 Hz (−14 to −29 dB: the room and air the real mics hear — the room path's job, not the
  plate's).
- Jazz hollow at 400–500 Hz and at 1.3 kHz. The decay is right (4–8 s).
- What thirds do not show: **the wash does not move**. Model 5's bloom is a fitted envelope;
  a soft and a hard crash differ by interpolation. In a real crash energy climbs from the
  struck modes to the highs over the first hundreds of milliseconds (the swell) and leaves a
  noisy continuum (the wash): wave turbulence (Touzé, Bilbao & Cadot 2012; Ducceschi, Cadot,
  Touzé & Bilbao 2014: a front moving to high frequencies with a steady spectrum behind it).

**The model.** Full von Kármán is out of real time for a kit (Bilbao et al. 2023: 0.15–0.99 s
per second for plates of 0.03–0.06 m²; a 16″ crash is ≈ 0.13 m²). The stand-in: the modal
plate driven by the stick, its modes grouped in the band bank, and **an energy cascade
between bands**: `dE_b/dt = −E_b/τ_b + Φ_{b−1} − Φ_b`, the flux `Φ_b = c_b·E_b^p` (cubic
coupling: `p` between 1.5 and 3, fitted to the recordings' centroid-over-time at three
velocities). The flux arriving in a band pumps that band's modes with narrow-band noise (the
turbulent regime *is* stochastic: this is where noise is the physics), so a soft crash stays
tonal and dark, a hard one swells and turns to wash, and a re-strike on a ringing plate
cascades faster — one mechanism instead of the bloom table and the "12 velocity units
harder" rule. **This is the highest-risk item of the plan**: no published real-time cascade
model exists; the form above is this plan's reduction of the wave-turbulence results. Its
proof is the blind test, and its fallback is the linear plate plus measured bloom (model 5's
cymbal, refitted without the boom).

**Cost.** Today 1.8–2 %. Estimate **≤ 2.5 %** (the cascade is 38 states a control step).

**Tests.** *Null:* `c_b = 0` equals the linear plate to the bit. *Energy:* the cascade moves
energy and never makes it (the bands' sum only falls after the strike). *Swell:* the
4–12 kHz band peaks later at ff than at pp, inside the recordings' peak times. *Spectral
gate; law.*

## 4. The tests every delivery carries

Written before the DSP, as the house rules ask.

| Test | What it holds |
|---|---|
| **Old songs** | `model` 1 and 2 render the same bits with model 7 in the build: the golden hashes do not change; `DSP_VERSION` moves only for model 7's own goldens, in one commit with the measured size |
| **Nulls** | every physical part has a neutral value that touches no sample: `β = 0`, `K_air = 0`, wires off, cascade 0, `pos`/`tune`/`damp` at default, sympathetic send 0 (listed per piece in §3) |
| **Block size** | any chunking renders the same bits (tolerance 0); offline equals real time; parallel equals serial |
| **Real time** | `rt_memory` counts no allocation, lock or I/O in a model 7 kit's render; the contact, the wires and the cascade are bounded per sample (no iteration to convergence) |
| **Passivity** | once the stick has left, the model's total energy never rises — for every piece, velocity, tuning and sample rate (44.1, 48, 96 kHz). This is the stability proof of the contact and collision scheme |
| **Determinism** | the same song renders the same bits on Windows, Linux and macOS (`cantus_dsp::math` only; variation seeded from the hit) |
| **Outside sources** | the physics against published numbers, not only against our own fit: Bessel zeros (Fletcher & Rossing), Hertz contact time against speed (analytic), the two-head doublet (closed form), Wagner's contact range 3–6 ms at mf on the snare, Fletcher & Bassett's glide order of magnitude |
| **The level law** | `level_law_dump`'s 17 velocities, monotone on three seeds, each step within ±1.5 dB of the reference kit's law; and through `tympanum_e2e` (`CantusApp::assemble`, the real engine) |
| **The element gate** | `tools/tympanum-real/elements.py` as a pass/fail: no third-octave band more than 3 dB outside the recorded spread at pp, mf, ff; T30 per octave and the first twelve partials inside the recorded range; stroke-to-stroke spectrum inside the recordings' (1.4–2.0 dB; per piece in `numbers.json`) |
| **The onset** | `onset.py`: per-band peak times inside the recorded kits'; the force's own length 3–8 ms at mf, shorter at ff and towards the rim |
| **The grooves** | `grooves.py` on the nine GMD performances: crest, loudness range and octave balance inside the recorded kits' |
| **End to end** | a new Tympanum set to `model` 3 through the boot path plays every piece; an old fixture still loads (schema bump, `fixtures/vN.cantus`, a migration even if it writes nothing); the undo fuzz covers the model switch |
| **The cost** | `full_kit_cost` for model 7 timed **beside** model 5 in the same run (a ratio, never fixed milliseconds — RELEASING L3): reported at every delivery, a gate only for the economy modes (§5) |

## 5. Quality first; the cost is measured, not a gate

**The owner's direction (2026-11-27, on reading this plan):** *"Para mí es prioridad que suene
con mucha, mucha calidad y luego vemos cómo optimizar o tener modos de ahorro de CPU, pero
primero calidad indiscutible"* — a kit that sounds truly real, whose real parameters of every
kind can be played with, is the market advantage.

So the order is reversed from the first draft of this section:

1. **Each piece is first built at reference quality**, with no CPU ceiling. The only hard
   limits are the real-time rules (no allocation, lock or unbounded iteration on the audio
   thread) and that a kit can still be played live on the owner's machine, across cores if
   need be. Offline render may use a still higher setting.
2. **The cost is measured and reported at every delivery** (`full_kit_cost`, timed beside
   model 5), but it fails nothing in rounds 43–44.
3. **Economy modes come afterwards** (E9 and later), each derived from the reference and
   accepted only if a blind ABX against the reference cannot tell them apart. The reference
   stays in the build as the truth they are judged by.

What "reference quality" changes in §3, concretely:

- **Modes as far as the ear resolves them.** A snare's or a tom's modal bank runs to the top
  of the band (a 14″ snare has ≈ 2 000 point-excited modes under 10 kHz; a driven mode costs
  what a free one does, so this is a few percent of a core, not a wall). A kick's density
  (tens of thousands under 10 kHz) keeps the band field, with the crossover as high as the
  ABX asks. The crossover is set by ear, never by budget.
- **The contact at a higher internal rate** (4–8× during the milliseconds it lasts) and the
  tension computed at audio rate where the energy average is audibly different (Marogna,
  Avanzini & Bank 2010's full Berger form).
- **The wires distributed, not lumped**, if the lumped ones do not pass: modal wires with a
  quadratised, non-iterative collision along their length (Ducceschi et al. 2021) — one
  linear solve a sample, bounded.
- **The cymbals may spend cores.** The reduced modal von Kármán plate (Ducceschi & Touzé
  2015) is tried off line first, as the *truth* the cascade of §3.6 is fitted to and judged
  against; if only it passes the blind test, it becomes the reference cymbal (rendered ahead
  or run on its own cores) and the cascade its economy mode.

**The parameters a player gets** (each a real quantity, each with its null at the identified
drum's value): head diameter, each head's tension (batter and resonant apart), head mass and
damping, shell depth and port, the beater's or stick's mass, hardness and tip size, where and
how hard it lands, the wires' count, tension and pressure, a cymbal's diameter, thickness and
bell, the hat's gap. They exist because the model is the physics; no sampled kit can offer
them, and that is the advantage the owner names.

Estimated cost of the first (lumped, energy-glide) form, for orientation only:

| | Model 5 today (measured, ADR 0124) | Model 7, first form (estimate) |
|---|---|---|
| Kick | 0.5–0.7 % | ≈ 1.0 % |
| Snare | 0.5–0.7 % | ≈ 1.3 % |
| A tom | 0.5–0.7 % | ≈ 0.8 % |
| Hi-hat | 1.8–2 % | ≈ 3 % |
| Ride, crash | 1.8–2 % each | ≈ 2.5 % each |
| **A busy full kit** | **7.7–7.9 % of a core** | **≈ 12 %; the reference form several times that** |

Why the first form is cheap: a driven mode costs what a free one does (one complex multiply and one
add); the contact is a weighted sum over the modes for the ≈ 5 ms it lasts; the glide is one
energy sum and one square root per control step (Avanzini, Marogna & Bank call it negligible);
wires and cascade are tens of scalar states. Nothing here is a grid: the methods that sound
best in the literature and cost a core or more per drum (2-D/3-D finite differences, NESS)
are not used on the audio thread — but under this section's rule they are fair as off-line
truths to fit against, and the reference forms above are taken whenever the ear asks.

## 6. The order of work: small deliveries, each audible, each ending in a blind ABX

Every delivery ends with a folder for the owner,
`F:\projects\cantus-work\listen\tympanum-r43\eN\`, holding:

- `escuchar.html` (Spanish, named): the piece before (model 1) and after (model 7) beside the
  four recorded kits at pp, mf and ff, and one groove; one loudness;
- `ABX-Tympanum-eN.zip` (blind, the `abx_kit` page): the modelled piece against the recorded
  ones, 16 trials a part; read with `tools/listening/abx_read.py`;
- the element page rerun for that piece, and the numbers before and after.

**Done for a piece** = the element gate green **and** the owner at chance in its ABX (under
12 right of 16). A delivery that does not get there says so with its score and what the
misses had in common; that is the next delivery's input.

| # | Delivery | What is built | What the owner hears | Blind test |
|---|---|---|---|---|
| **E1** | **The kick** | the contract (`model` 3, schema, ADR, locale keys, goldens for 1 and 2 pinned); the head engine: driven modes, the felt beater's Hunt–Crossley contact, two heads on the air spring, the energy glide, the force through the bands; `tools/tympanum-phys` identification from DRSKit's and Virtuosity's kicks | a kick with a beater's slap, a body at 160–630 Hz and highs that last as long as a real one's, the same from stroke to stroke; the pitch falling a little after a hard stroke | kick alone pp/mf/ff against DRSKit, Big Rusty, Virtuosity, Gogodze |
| **E2** | **The toms** | the same engine with a stick: the stick's ring, secondary contacts, strike position by Bessel shapes, per-mode air loading, `tune` (deeper glide when lower), `damp` as loss per mode, the resonant head's tuning | rack and floor toms without the 100 Hz boom or the cardboard 320 Hz; centre against edge strokes that change as on a real tom; a fill across the toms | each tom against the four kits; a centre/edge pair against Virtuosity's |
| **E3** | **The snare without wires** | the snare's two heads and shell, the stick at 3–6 ms; the onset timing gate | a snare with the wires off: the wooden crack and the body at 500–800 Hz, no boing | against Virtuosity's and Unruly's wires-off snares |
| **E4** | **The snare with wires, and ghost notes** | the wires as stochastic one-sided collisions with their threshold and their damping of the snare-side head; the law's wires share | the whole snare at pp, mf, ff; a funk groove where half the strokes are ghost notes; the kick making the wires answer | snare pp/mf/ff and ghost against the four kits; the funk groove's snare lane alone |
| **E5** | **The drums as a kit** | variation from causes (strike point, speed, tip angle; the head's state at a re-strike), sympathetic buzz and tom ring between lanes, the mics' balance per kit (the Jazz snare's close mic), and the cymbal tables' plain faults refitted for `model` 3 (the 100–200 Hz boom of hats and crash, the hat's chick, the ride's bell) as the interim cymbals | rock, funk and jazz grooves: model 7's drums with the interim cymbals, against the recorded kits; rolls and flams with no machine-gun | the nine GMD grooves, drums-only stems and full kit, against the recorded kits; "recording or synthesis?" on each clip |
| **E6** | **The hi-hat** | two plates and their contact, continuous openness, the pedal's chick and thump | closed, half-open sizzle, open, pedal; a 16th-note hat pattern opening and closing | hat articulations against the four kits and Unruly's six openings |
| **E7** | **The ride** | the bell's modes, zones by strike radius, re-strike build-up | the ping of the bow, the bell's note, a jazz ride pattern whose wash builds | bow, bell and the pattern against DRSKit, Big Rusty, Virtuosity |
| **E8** | **The crash** | the energy cascade (or, if its blind test fails, the refitted linear plate) | soft, medium and hard crashes that differ in kind, not only in level; a crash struck twice | pp/mf/ff and the double stroke against the three kits |
| **E9** | **The whole kit** | the economy modes (each blind against the reference), the physical parameters in the Kit view, the default moved to `model` 3 if E1–E8 passed, the Kit view's model choice, the MUSHRA with the commercial instruments the owner can install (MODO DRUM CS, SSD 5.5 free, BFD Player) | the nine grooves, everything generated | MUSHRA with a recorded kit as the hidden reference; the share of "a recording" answers |

**Why this order.** The kick and the snare are in every bar of every groove and are the two
worst measured pieces, so they come first, as the owner expected. The kick goes before the
snare because it is the head engine with the fewest unknowns (no wires, one articulation):
what E1 proves — the contact, the driven modes, the air spring, the glide — is 80 % of E2–E4.
The toms are then nearly free and make the first fill audible. The snare is split in two so
that the wires (the hardest part of a drum, by the literature and by round 42's own verdict)
are judged on a body already known to be right. The cymbals come after the drums because
their physics is the least settled; until then they get honest table repairs, not more
modelling of the kind the owner rejected.

**Rounds.** E1–E5 are round 43 (the drums); E6–E9 round 44 (the metal and the proof), as
`tympanum-real.md` §8.4 already split it. Each delivery is small enough to merge into the
round's integration branch as soon as its tests are green, so the integrated-tree review can
run mid-round.

## 7. How the work is run (phase 2, after "ya está master subido")

- Worktree `git worktree add -b r43/tympanum ../daw-r43/tympanum master`; never the main tree,
  never `master`; an untracked `.cargo/config.toml` (`[build] jobs = 4`, `debug = 0` for dev and
  test).
- Every build and test through `tools/build/slot.sh`; `df -h /f` before a large build (under
  15 GB free: stop and say so).
- Before a whole suite or any CPU measure: find the integrator's session (`ListAgents`), tell
  it what runs and for how long (`SendMessage`), wait for its answer. Day to day only the
  narrow tests run (`-p cantus-dsp --lib pulsus`, `-p cantus-ui --test tympanum_e2e`).
- Commits on `r43/tympanum` only, by explicit path. No push to `cantus-daw`, no tags, no
  releases.
- New tools go in `tools/tympanum-phys/` and are named in `DEVELOPING.md` §4.
- The contract (E1's first commit) takes the schema number and the ADR number free on
  `master` that day (round 42 ends at schema 89).

## 8. What is uncertain, said plainly

- **No generated kit has passed a "recording or synthesis?" test at 50 %.** The nearest
  results are for single drums resynthesised from their own recordings (Fletcher & Bassett
  1978: a bass drum picked out 51 % of the time; Kirby & Sandler 2020: tom components
  through an ABX). Model 7 aims at that result piece by piece, and reports each score.
- **Contact times** come from one thesis with a contact-sensing stick (Wagner 2006) and
  Dahl's survey; no measured kick-beater contact was found. The constants are fitted to the
  recordings' band timing; the literature only says where to start.
- **The force through the band bank** (§2) and **the cymbal cascade** (§3.6) are this plan's
  reductions, not published real-time models. Each has a fallback and a blind test.
- **The two-plate hat** reduces an off-line model to a few contact points; the half-open
  sizzle is where it may fall short.
- **Rimshot, cross-stick, rolls and brushes** have no simulation literature; they stay on
  the measured tables (rim) or wait for their own round (brushes).
- **The costs in §5** are estimates until E1 measures the first of them.
- The element gate is necessary, not sufficient (the analysis page says so itself): a piece
  can sit inside the recorded spread in thirds and still sound synthetic. The owner's ear
  and the blind tests decide.

## 9. References (all in the survey's §12, verified there)

Adrien 1991 · Avanzini & Rocchesso 2001 (DAFx-01) · Avanzini & Marogna 2010 (IEEE TASLP
18(4)) · Avanzini, Marogna & Bank 2012 (JASA 131(1)) · Berger 1955 · Bhanuprakash, van
Walstijn & Chatziioannou 2024 (DAFx24) · Bilbao 2012 (JASA 131(1)) · Bilbao, Webb, Wang &
Ducceschi 2023 (DAFx23) · Christian et al. 1984 (JASA 76(5)) · Dahl 2011 (Acoust. Sci. &
Tech. 32(5)) · Danielsen et al. 2015 (JASA 138(4)) · Ducceschi, Bilbao, Willemsen & Serafin
2021 (JASA 149(5)) · Ducceschi, Cadot, Touzé & Bilbao 2014 (Physica D 280–281) · Fletcher &
Bassett 1978 (JASA 64(6)) · Fletcher & Rossing 1998, ch. 18 and 20 · Hunt & Crossley 1975 ·
Kirby & Sandler 2020 (DAFx2020) · Rossing et al. 1992 (JASA 92(1)) · Sekiguchi & Samejima
2023 (Acoust. Sci. & Tech. 44(5)) · Stulov 1995 (JASA 97) · Torin, Hamilton & Bilbao 2014
(DAFx-14) · Touzé, Bilbao & Cadot 2012 (J. Sound Vib. 331(2)) · Wagner 2006 (KTH thesis).
Not in the survey, to verify before the ADR cites it: Lyon & DeJong, *Theory and Application
of Statistical Energy Analysis*, 2nd ed., 1995.
