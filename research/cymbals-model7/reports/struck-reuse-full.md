# struck-reuse — what model 7's drum voice gives a plate, and what must be new

Round 43, cymbals. Read-only study of `F:/projects/daw-r43/tympanum` at `r43/tympanum`
(`b8d6a6d8c`, with `0970a3e6a` "the judge can judge a plate" already in). Nothing was built;
no Rust ran. My own measurements are on DRSKit's recordings only, with the scripts named at
the end.

**Concurrent work seen in the tree, not mine:** `0970a3e6a` has already given `pair.py` a
`--plate` mode (stretches 1-2, 2-4, 4-8 s; third octaves out to 16 kHz). Section 5 builds on
it instead of proposing it.

---

## 0. The three findings a designer should carry out of this

1. **The modal machinery carries over almost whole; the integrator does not.** Velocity
   Verlet at 2-4x on `(q, v, acc)` in `f64` (`pulsus_struck.rs:885-1086`) suits a drum whose
   top mode is 2 kHz and whose tension changes every step. A cymbal's *loudest* octave is
   4-8 kHz (measured on all five pieces) and its modes are linear between strokes. Verlet
   puts a mode sharp by `(w dt)^2/24`: **+77 cents at 16 kHz at OS 2, +20 cents at OS 4,
   +5 cents at OS 8**, where a 2 kHz drum mode at OS 2 is +1.2 cents. An exact modal
   resonator (`z <- p z + g F`, `p = r e^{i th}`) has no frequency error at any rate, is
   stable for any `f < f_s/2`, and costs about a quarter of Verlet-at-OS-2 per mode-sample.
   For a plate it is not an optimisation, it is a correctness requirement.
2. **Culling is nearly worthless on a cymbal; the high internal rate is nearly free.**
   `LET_GO` (`pulsus_struck.rs:50-53`, `1195-1207`) retires a mode 110 dB under the stroke; a
   drum's upper modes reach that in 0.3-0.5 s, a cymbal's in about 6 s of an 8 s ring
   (measured T60 3.3-5.6 s at 4-8 kHz). Conversely a wooden tip on bronze contacts for about
   0.08-0.2 ms against a kick's 9-22 ms, so running the contact at OS 16-32 costs about 1 %
   of a core at eight strokes a second. Spend the rate where the drum could not: in the
   contact.
3. **The field module needs no change at all.** `pulsus_struck_field.rs` takes a force and a
   scalar "power" and gives two microphones per third octave (click / glow / tail,
   `field.rs:177-203`). A plate that computes its own `power` (bending-energy excess instead
   of tension excess) gets the wash, the swell and the click for free, with the measured
   growth laws of section 4 as the fit's targets. The crash's cascade enters as a fourth feed
   in the same `Band` struct.

---

## 1. The voice's numerical core, as it is

### 1.1 State per mode

`Head` (`pulsus_struck.rs:165-200`): parallel `Vec<f64>` of length `n_all`, all `f64`.

| field | unit | what | built at |
|---|---|---|---|
| `j`, `m` | - | the Bessel zero and the nodal diameters (labels only after the build) | `222-244` |
| `mass` | kg | `sigma_eff * A * int phi^2`, `sigma_eff = sigma + 2 rho0 a / j` (the air moving with the mode, both faces) | `279-280` |
| `inv` | 1/kg | `1/mass`, so the hot loop never divides | `325` |
| `k0` | - | stiffness **per unit tension**: `A * int phi^2 * (j/a)^2` | `281` |
| `s` | m^2 | volume displacement per unit modal displacement: `2 J1(j)/j * A` for `m=0`, **0** otherwise | `277`, `294` |
| `w` | - | the mode's weight at this head's microphone: `(1-near)*vol + near*J_m(j r_mic/a)*exp(-j d_mic/a)*cos(m th_mic)` | `283-295` |
| `sig` | 1/s | `loss * interp_loss(f0)`, the loss curve interpolated on log frequency | `202-217`, `296` |
| `f0` | Hz | `sqrt(T k0/mass)/2pi`, uncoupled, at rest | `282` |
| `q`, `v`, `acc` | m, m/s, m/s^2 | the state | `256-258` |
| `ext` | N | what the shell's cross modes and the wires push it with, this step | `265`, `965-992` |
| `n`, `keep` | - | the live modes (a prefix); the modes never culled while it only answers | `266-267`, `781` |
| `lam` | - | `max(k0/mass)`: the stiffest mode's `w^2` per unit tension, for the stretch clamp | `326-331` |
| `t0`, `eh`, `area` | N/m, N/m, m^2 | the tension at rest (after `voice()`), the film's `Eh/(1-nu^2)`, the area | `259-261` |
| `pure`, `mix_sel`, `mix_u` | - | the pure modes built from, and the uneven head's mixing matrix | `262-264` |

Besides the two heads (`Drum`, `565-636`): the port's `(xp, vp, accp)`; the air column's
`wn[q], sgn[q], (xi, xiv, xia)[q]`; the cross modes (`Cross{b, r, along}`, each
`Along{w2, kappa, sgn, lossw, xi, xiv, xia}`); the beater's `(on, x, vy, felt_work,
felt_last)`; the blended shapes `ph[n]`; `land`, `step`, `samples`; `force`, `power`,
`radiated`, `press`; `peak` (the hardest stroke's energy), `force_peak`, `strokes`, `active`.

### 1.2 The integrator, as implemented

One `advance(dt)` (`878-1093`), `h = dt/2`: velocity Verlet with the dissipative and coupling
forces read at the mid-step velocity. For each live mode `i < n`:

```
(1)  v_i <- v_i + h a_i                                  # first half kick         :891-897
(2)  q_i <- q_i + dt v_i                                 # drift
     and in the same pass:  e = sum k0_i q_i^2,  V = sum s_i q_i,
                            Vdot = sum s_i v_i,  yhead = sum phi_i v_i
(3)  x <- x + dt (v_y - yhead)                           # the felt's compression  :926-929
(4)  T = min( T0 + Eh*(e/2A) , 1/(dt^2 lam) )            # Berger, clamped         :932-935
(5)  p_c = K_air (V_b - V_r),  K_air = rho0 c0^2/(A depth)                         :679, 936-938
     p_b = p_c + rad0 Vdot_b + rad_net(Vdot_b - Vdot_r) - press_b                  :940-951
     p_r = p_c - rad1 Vdot_r + rad_net(Vdot_b - Vdot_r) - press_r
(6)  per axial mode q:
     P_q = 2 K_air[(V_b - sgn V_r - xi_q) + (axial_loss/w_q)(Vdot_b - sgn Vdot_r - xidot_q)]
     m_q = 2 K_air/w_q^2,  xiddot_q = P_q/m_q,  p_b += P_q,  p_r += sgn P_q        :952-964
(7)  per cross shape: U = u_b - sgn u_r - xi,  P = kappa(U + axial_loss Udot/w)
     xiddot = P w^2/kappa,  ext_b[i] -= c_i sum P,  ext_r[i] += c_i sum sgn P      :973-994
(8)  F = the contact (below)                                                       :995-1048
(9)  a_i = ( -T k0_i q_i - s_i p_b + phi_i F + ext_i ) inv_i
           - 2 loss_scale (1 + loss_nl (T/T0 - 1)) sig_i v_i                       :1053-1061
(10) v_i <- v_i + h a_i                                  # second half kick
(11) mic_b = -sum w_i a_i;  mic_r = +sum w_i a_i + port_mix A_p accp / A   :1060,1068,1092
     radiated = sum s_i^r a_i - sum s_i^b a_i + A_p accp            :1062,1069,1091
```

The resonant head is the same with `+s_i p_r` (its displacement is out of the shell). The
port's plug is solved semi-implicitly for its own resistance (`1071-1078`): an explicit
resistance on a microgram plug ran away.

Per output sample (`render_with:1146-1192`): `os = OS (4) if on else OS_FREE (2)`, decided at
the sample's start (`1154`, so the beater leaving inside the sample changes nothing);
`dt = 1/(sr*os)`; `os` calls to `advance`; `force_sum/os` is the sample's mean force;
`power = nl_power()` (`861-874`: `sum_heads (Eh*stretch/T0)^2`, then `^glow_pow`);
`field.tick(f, power)` and the wire field are added to the two microphone samples
(`1162-1173`). Every 64 samples, counted on the drum's own clock, `let_go()` and the rest
test (`1176-1189`).

### 1.3 The contact, solved inside the step (`995-1048`)

- Disc: `r_c = min(sqrt(R x) + r_c0, r_cmax)`; its place in the 24-row table is
  `pos = (r_c-r_c0)/(r_cmax-r_c0)*23`, `d = floor(pos)`, `t = pos-d`; the shapes under the
  face are `phi_i = lo_i + t (hi_i - lo_i)` (`1004-1016`). **Blended, never stepped** - a
  stepped disc put 40 dB of false highs through the whole contact (ADR 0168:42-44).
- Skin: with `skin = s > 0` the law sees `x_e = sqrt(x^2+s^2) - s`,
  `slope = x/sqrt(x^2+s^2)` (`1028-1033`).
- Law: `kap = k x_e^alpha + k_lin x_e`,
  `dkap = (alpha k x_e^(alpha-1) + k_lin) * slope` (`1034-1035`).
- **Half a step ahead of itself** (`1038-1042`):
  `F = max(0, kap (1 + mu xdot) / (1 + (0.5 dkap dt^2 + kap mu dt) G))`, with
  `G = 1/m_beater + gdisc[row] + t (gdisc[row+1] - gdisc[row])` - what a unit force over this
  disc does to the gap's acceleration. One division, no iteration; a part in a thousand for a
  felt, the difference between a sound and a chatter for a stick.
- `gdisc[d] = sum_i phi_(d,i)^2 / mass_i`, one number per tabulated disc (`657-663`).
- Leaving: `x <= 0 and v_y < 0 -> on = false` (`1043-1046`); then `v_y -= dt F/m` (`1047`).
- `felt_work` integrates `0.5 (kap_last+kap)(x-x_last)` so the energy law holds under a skin,
  where the felt's store has no closed form (`1036-1037`, `840-851`).

### 1.4 Rate, culling, waking

| | value | where |
|---|---|---|
| steps a sample, in contact | `OS = 4` | `46-48` |
| steps a sample, free | `OS_FREE = 2` | `49` |
| a mode is let go under | `LET_GO = 1e-11` times the hardest stroke's energy (110 dB) | `50-53`, `1195-1207` |
| culling and the rest test | every 64 output samples, on the drum's own counter | `1176-1189` |
| at rest when | `energy < 1e-14*peak` **and** both fields quiet | `1179-1189` |
| a re-strike | `strike_at` restores `n` to all modes and re-seats the face | `741-764` |
| answering another piece | `wake()` keeps the modes under `j < 20` from culling | `773-783` |
| the stretch clamp | `T <= 1/(dt^2 lam)`, so `w_max dt <= 1` always | `932-935` |

Culling only ever retires a **suffix** of the list (`while h.n > keep`, `1198-1205`): the
modes are sorted by `j`, so the highest go first and the test is one compare a call.

### 1.5 f64 / f32, and what is built once

**`f64` everywhere inside the voice**: `Drum`, `Head`, `Cross`, `Along`, `field::Field`,
`wires::Wires`, every spec. `f32` only at the edges: the sample-rate argument, the render
output (`render_mix`, `render_among`), `kit::Strike`'s `vel/ratio/decay/gain`, and the kit's
inter-piece buffers (`lane`, `was`, `now`, `press`, `pushed`, `APART`, `HEARS`, `GAIN`).

Built in `Drum::new`/`Head::new`, never on the audio thread:

- Bessel zeros by bisection and `J_m` by Miller's backward recurrence
  (`pulsus_struck_bessel.rs:8-111`) - arithmetic only, the same bits everywhere;
- each mode's `mass/inv/k0/s/w/sig/f0`, and `lam` (`279-331`);
- the disc table, `lands * 24 * n` doubles (`299-321`), and `gdisc`, `lands * 24`
  (`657-663`);
- the uneven head's own modes: `E/T0` in the pure basis by a 256x64 quadrature, then cyclic
  Jacobi, 60 sweeps (`pulsus_struck_uneven.rs:40-230`); the disc rows are carried through the
  same mixing (`374-382`);
- the cross modes: `J_m'` zeros, a 256-point radial quadrature per `(m, twin)`, the
  `int psi phi dS` lists pruned at `1e-4` of the largest (`454-528`);
- the field's band coefficients and each band's noise normalisation, from an 8192-sample
  impulse response (`field.rs:130-169`);
- the wires' `phi`, `g`, `f_eq`, `gap_eq` and their per-point spread from a hash
  (`wires.rs:84-137`).

### 1.6 Membrane's own vs. general modal machinery

| part | membrane's own | a plate can use it unchanged |
|---|---|---|
| `Head`'s state layout, the drift/kick loops, `dot` (`545-562`) | - | **yes** (`j`, `m` become labels) |
| `interp_loss` (sigma against log f) | - | **yes**: a plate's loss curve has the same shape |
| `let_go`, the 64-sample rest test, `reset` | - | **yes** |
| the contact: disc table, `gdisc`, blended shapes, semi-implicit Hunt-Crossley, `skin`, `k_lin` | only that the shapes come from `J_m` | **yes**, with the plate's own shape table |
| `LANDS`, `wander`, `strike_at` | - | **yes** |
| `field.rs` whole | - | **yes**, unchanged |
| `wires.rs`'s collision scheme | the point's `(m, k, c)` to ground; the line of points; the `theta in {0, pi}` shapes | **partly**: see 3.3 |
| `uneven::eigen` (Jacobi), the `mix`/`through_mix` pattern | - | **yes**, generic |
| `bessel::bessel_j_all` | - | **yes** (a free circular plate also needs `I_m`) |
| `bessel::zeros`, `dzero` | **membrane** | no: a free plate's frequency equation is another one |
| Bessel shapes; `mass=(sigma+2 rho0 a/j) A int phi^2`; `k0 = A int phi^2 (j/a)^2`; `s = 2J1(j)/j A` | **membrane** | no |
| Berger's one tension a head, `loss_nl`, `nl_power` | **membrane** | no - but the *shape* `nl_power -> field` is reusable (3.5) |
| the air spring, the axial column, `Cross`, the port, two heads coupled by volume | **the shell** | no (a cymbal has no cavity) |
| `rad`, `rad_net` on volume velocity | the volume terms are the membrane's | the *form* yes, the numbers must come from the plate's shapes |
| `kit::Bank`: the law of speeds, the 64-sample air exchange, `voice(ratio, ring)`, the variation draws | - | **yes** |

---

## 2. The faults the log already paid for — one line each, as a rule for a plate

Log = `docs/round43/tympanum.md`. Every rule below is a fault that was found and fixed; a
cymbal must not find it again.

| # | rule | where it was paid for |
|---|---|---|
| 1 | A contact disc that changes in steps is a click at every step: blend the shapes between tabulated discs. | ADR 0168:42-44; code `1000-1016` |
| 2 | An explicit stiff contact chatters (12-24 contacts a stroke, 40 dB of highs no stroke has) and an explicit contact damper runs away: take the law half a step ahead of itself. | log `404-408`; code `1018-1042`; test `a_stiff_stick_strikes_once` `944-1006` |
| 3 | A lossless stiff tip bounces anyway, because the modes that would carry its push away end at `jmax`: the mode limit is part of the contact, not only of the ear. | log `408`; test `938-942` |
| 4 | A force of exactly nothing drops the band filters into the subnormals (a hundred times slower): add `1e-30`. | `field.rs:187-189` |
| 5 | One band-pass section's skirts (6 dB an octave) turn fifteen noise bands into a hiss over the whole spectrum (a 1 kHz band only 33 dB down at 10 kHz): three sections in a row. | log `287-289`; `field.rs:47-52` |
| 6 | Loss taken on a coupled body's own speed kills the mode that moves with it (6 dB a 100 ms off the 44 Hz partial): put the damper beside the spring, on the pressure's rate. | log `184-187`; code `952-964`, `982` |
| 7 | One loss curve over frequency cannot make a mode that moves no air ring long: radiation needs its own resistance on the volume velocity (and on the net volume for the whole body). | log `332-335`, `397-400`; `DrumSpec::rad`, `rad_net` `145-154` |
| 8 | A head let to stretch past the step's stability is a number, not a sound: clamp the tension at `1/(dt^2 lam)`. | code `932-935`; test `an_absurd_stroke_stays_finite` `880-894` |
| 9 | Who answers whom must be settled per fixed stretch (64 samples) from the whole of the previous one, with the clock counting every sample - else one-sample blocks render other bits than 480-sample ones. | log `528-531`; `kit.rs:312-334`, `295-303` |
| 10 | A model linear in the stroke's speed is brighter than a recorded soft stroke: the contact needs a soft skin, `sqrt(x^2+s^2)-s`. | log `461-469`; `BeaterSpec::skin` `99-104` |
| 11 | The force's own spectrum must be held to the recording's click growth from stroke to stroke, or no linear field can serve three strokes. | log `290-295`; `fit_all.py:143-154` |
| 12 | A feed that fits a hundred times above the click is a band with nothing to hold on to: refuse it; and bound every correction pass (x0.5-2 a pass, x8 in all). | `fit_field2.py:110-111`, `141`, `160-161` |
| 13 | A recording's last 150 ms are the editor's fade, 15-20 dB under the real floor: read the floor at 300-500 ms after the soft stroke, never at the file's end. | log `376-378`; `fit_field2.py:50-54`; `fit_all.py:93-95`. **Measured again for the cymbals: section 5.2** |
| 14 | Judge per stretch of time, per microphone and on their sum, with **one gain a microphone for all strokes**: a per-take level match hid a soft stroke 26 dB too bright, and third octaves over 600 ms hid both the ring and the hiss. | log `275-283`; `cells.py:1-8`, `55-57` |
| 15 | A named partial is the **nearest** peak, never the strongest near it: the strongest changes hands as anything moves and the fit sits in that pit. | log `450-452`; `fit_all.py:130-134` |
| 16 | A piece's cells begin at its own lowest partial: under it a close microphone holds the other pieces and the room. | `fit_all.py:31-33` |
| 17 | Do not give the piece another object's partials: the toms in sympathy and a room mode (70.3 Hz = c/2H) were fitted as the kick's. | log `41-46`, `306-312`; `who.py` |
| 18 | A short ESPRIT twin beside a partial is the glide, not a second mode (it made a 1.4 kg/m^2 head). | log `309-312` |
| 19 | Check which microphone is which before fitting anything (arrival order, polarity, high-frequency share): a whole session's conclusions were mirrored. | log `128-148` |
| 20 | A blind global fit matches the spectrum with the wrong structure (its strongest partial 116 Hz, the fundamental 20 dB under, a port mode the drum has not): identify in stages. | log `56-59` |
| 21 | Glow (fed by a physical quantity of the stroke) beat a tail fed by the force's band by 7-11 dB and left no hiss: prefer a feed that is a measured physical quantity. | log `370-377`; `field.rs:9-14` |
| 22 | A mechanism that is right needs no fit to stand in the right place (the wires' buzz came out of the collisions before any fit): check the mechanism bare first. | log `443-448` |
| 23 | Never `cargo test --workspace` on this disk (73 GB, F: fell to 5.9 GB): `tools/test/suite-windows.sh`, and build the voice alone into `target-dsp`. | log `538-548` |

---

## 3. A plate voice from these parts

### 3.1 Shape of the thing

A cymbal cannot be built from a closed-form eigenproblem the way a membrane can: its shape is
a tapered, hammered, belled shell of bronze. So the **modes arrive as a table**, generated at
build from (a) the lows identified one by one off the recording and (b) a statistical law
above, drawn with a fixed seed. Everything after that table is the existing machinery.

```rust
/// One mode of a plate as identified: nothing of its shape but the numbers the voice needs.
#[derive(Clone, Debug)]
pub(crate) struct ModeSpec {
    /// Hz at rest, and its amplitude's loss, 1/s (`sig` in `Head`).
    pub hz: f64,
    pub sigma: f64,
    /// Modal mass, kg (1.0 when the shapes are mass-normalised).
    pub mass: f64,
    /// Its shape at each strike zone's centre (dimensionless), and at each pickup.
    pub at: Vec<f64>,
    pub heard: Vec<f64>,
    /// The air it moves, m^2 (radiation, and what another piece hears of it).
    pub vol: f64,
    /// Its shape at each plate-to-plate contact point (a hat; empty otherwise).
    pub rim: Vec<f64>,
}

/// A plate: a cymbal, one of a hat's two, a gong.
#[derive(Clone, Debug)]
pub(crate) struct PlateSpec {
    /// The bronze and the blank, kept because the user plays with them and the mode law is
    /// derived from them: radius, thickness, bell radius and rise (m); density (kg/m^3),
    /// Young's modulus (Pa), Poisson's ratio.
    pub a: f64,
    pub h: f64,
    pub bell_r: f64,
    pub bell_rise: f64,
    pub rho: f64,
    pub e_mod: f64,
    pub nu: f64,
    /// The modes, ascending in frequency (the identified lows first, then the law's).
    pub modes: Vec<ModeSpec>,
    /// Where it is struck: zone centre (r, theta) and how far a stroke may wander, m.
    pub zones: Vec<(f64, f64, f64)>,
    /// Where it is heard: (r, theta, distance, the near field's share).
    pub mics: Vec<(f64, f64, f64, f64)>,
    /// The loss a hand on the edge adds: a resistance, N s/m, at (r, theta).
    pub choke: (f64, f64, f64),
    /// What a plate loses to the air it pushes, Pa s/m^3 (`rad` in `DrumSpec`).
    pub rad: f64,
    /// How much the losses grow with the plate's own bending energy: the price of the swell
    /// (`loss_nl`'s twin; 0: a linear plate, and then the null test below holds).
    pub loss_nl: f64,
    /// The stick (reused unchanged: `BeaterSpec`).
    pub stick: BeaterSpec,
    /// What the strokes put in the air beyond the modes (reused unchanged).
    pub field: field::FieldSpec,
    /// The energy cascade between bands (0 gains: a linear plate, to the bit).
    pub cascade: CascadeSpec,
}

/// The modes and their state: what a membrane and a plate both are. Lifted out of `Head`.
pub(crate) struct Modal {
    /// `w^2` at rest, 1/s^2 (a membrane keeps `k0` and a tension instead and makes this each
    /// step: `T k0 * inv`).
    pub w2: Vec<f64>,
    pub mass: Vec<f64>,
    inv: Vec<f64>,
    pub sig: Vec<f64>,
    pub q: Vec<f64>,
    pub v: Vec<f64>,
    pub acc: Vec<f64>,
    pub ext: Vec<f64>,
    pub n: usize,
    keep: usize,
}
```

`Modal` is `Head` minus `j/m/k0/s/w/t0/eh/area/pure/mix_*`, with the four methods the drum
already has inline: the first half kick and the drift (`pulsus_struck.rs:886-899`), the second
half kick (`1055-1062`), `energy` (`412-420`) and `let_go` (`1195-1207`). Lifting it is the
one refactor of `pulsus_struck.rs` a plate needs; it is bit-neutral if the loops stay as they
are (the accumulations `e/V/Vdot/yhead` must stay fused in the drift pass, which is where 80 %
of the kick's cost was found, log `381-385`).

### 3.2 Reused as it stands

| reuse | from | note |
|---|---|---|
| the whole contact: `BeaterSpec`, the disc table, `gdisc`, the blended shapes, the semi-implicit law, `skin`, `k_lin`, `felt_work` | `pulsus_struck.rs:88-114`, `299-321`, `657-663`, `995-1048` | only the shape table changes: `discs[(zone*LANDS + land)*DISCS + d][i]` = the mode `i`'s mean over a disc of radius `r_c` at the zone's point. For a membrane that mean is `J_m(k r_s) 2J1(k r_c)/(k r_c)`; for a plate it is the identified/drawn shape times the same disc low-pass evaluated with the plate's local wavenumber. |
| `LANDS` and `wander` | `56-59`, `741-764`, `kit.rs:225-240` | a stick wanders 12 mm on a head (`emit_kick.py:155`); on a bow it should be larger along the radius and smaller around it: `zones` carries its own wander. |
| `field.rs` **unchanged** | whole file | the plate hands it `force` (the stick's, or the clutch's) and `power`. |
| `interp_loss` | `202-217` | the plate's `sigma(f)` curve, measured per octave (section 4.2). |
| `let_go`, the 64-sample rest test, `reset`, `active`, `voice(ratio, ring)` | `1176-1240`, `795-809` | `voice`'s `ratio` must scale the modes' `w2` by `ratio^2` and nothing else (a cymbal has no air to stay behind). |
| `uneven::eigen` + `mix`/`through_mix` | `pulsus_struck_uneven.rs:136-230` | for the hammering: a perturbation in the drawn modal basis that splits each twin and gives it a net volume. Cheaper for a plate: draw the split directly (section 3.6). |
| `kit::Bank` | `pulsus_struck_kit.rs` | a plate is a `Piece` with its own `SPEED[17]` table and `GAIN[2]`; the 64-sample air exchange and `wake()` give the hat-under-the-kick rattle for nothing. |
| `bessel::bessel_j_all` | `bessel.rs:8-48` | still wanted for the disc low-pass and for a flat-plate check. |

### 3.3 The hat's two plates: exactly what `wires.rs` gives and what it does not

**Generalises unchanged** (`pulsus_struck_wires.rs`):

- the shape of a contact point: `phi` (the modes' values at the point), `g` (what a unit
  force does to the gap's acceleration), the semi-implicit stiffening
  `1 + (0.5 k_c dt^2 + k_c gap mu_c dt) g` (`168-169`) - the same trick as the stick's;
- **everything written about the pressed rest**: `f_eq` (the force at rest), `gap_eq` (the
  compression at rest), and `df = F - f_eq` as the only thing that moves the plates
  (`165-176`). This is what makes "a hat left alone is silent" true by construction, and it is
  exactly what a closed hat needs: closed, the plates are *preloaded*, and they must hold no
  energy and make no sound until struck;
- the one-sided test `gap > 0` and the `-f_eq` branch when the point flies (`166-173`);
- the energy written about that rest, `+touch - f_eq(u-y) - rest` (`186-205`): the passivity
  test needs its twin;
- the per-point spread from a hash (`73-81`, `112-113`), so no two points meet at once - a
  hat's rattle is this, and it must be the same bits on every machine;
- `drift`/`collide` split around the drum's half kicks (`144-182`), and the null "lifted off,
  they are not there, to the sample" (test `1111-1130`).

**Does not generalise:**

- the point's own dynamics `(m, k, c, y)` - a mass on a spring to **ground** (`177-179`):
  that is the wire strand. Plate on plate has no ground; the gap is
  `u_top(point) - u_bot(point) + gap_eq` and the force must enter **both** modal sets with
  opposite signs, so `g = sum phi_top^2/mass_top + sum phi_bot^2/mass_bot` and there is no
  `1/m` term (`wires.rs:111`, `123`);
- `collide(&r.q, &r.v, &mut r.ext, ...)` takes **one** head's rows; a clutch needs two `ext`
  slices and two `q/v` slices in one call (a borrow split, not a difficulty);
- `nw` as a prefix of the head's modes sorted by `j` (`90`): for a plate the modes a contact
  feels are not a prefix of anything natural - keep an explicit index list per contact point
  (and the `fmax` the points feel);
- the points' places: a line across a diameter with the sine twins zeroed at `theta in {0,pi}`
  (`96-109`). A hat's contacts are around the rim (and under the bell's seat), so every twin
  matters and `theta` differs per point;
- `k` and `loss` (the strand's spring and damping) have no meaning; `press` becomes `gap`,
  which is **signed and live** (the pedal), where `press` is fixed at build. That is the one
  real new requirement: `gap` must be settable per block without rebuilding
  (`gap_eq`/`f_eq` recomputed from one multiply - allocation-free, as `voice()` is).

```rust
/// Where a hat's two plates meet: the pedal is this gap.
#[derive(Clone, Debug, Default)]
pub(crate) struct ClutchSpec {
    /// Contact points around the rim (0: none - two free plates), and the radius they sit at
    /// as a share of the plate's.
    pub count: usize,
    pub at_r: f64,
    /// The gap the pedal leaves, m. Negative: the plates are pressed into each other (closed).
    pub gap: f64,
    /// The contact: stiffness (N/m), exponent, loss (s/m) - Hunt-Crossley, as the stick's.
    pub k_c: f64,
    pub alpha_c: f64,
    pub mu_c: f64,
    /// How unlike the points are (0-1: their gaps spread by this share; two plates never meet
    /// at once, and this is the rattle).
    pub spread: f64,
    /// The modes that feel them (under this frequency, Hz).
    pub fmax: f64,
}
```

### 3.4 Zones, choke, openness

- **Zones** (bell, bow, edge, and the hat's tip/shank) are one plate, not three tables: the
  disc table grows one index, `discs[(zone*LANDS + land)*DISCS + d]`, and `strike_at(v0, zone,
  land)` picks the row. This is the mechanism that makes `Ride_tip`, `Ride_shank` and
  `Ride_shank_bell` the same cymbal.
- **Choke**: a hand on the edge is a resistance `R` at a point, so each mode gains
  `d sigma_i = R phi_i(x_hand)^2 / (2 mass_i)` - the same table, one multiply-add a mode when
  the choke changes, and nothing at all when it is zero (the null test). Never a global
  envelope.
- **Openness** is the clutch's `gap`, a continuous control: negative (preloaded) to positive
  (free). Measured anchors for the law, DRSKit, T30 per octave at 1-8 kHz:
  closed **0.27-0.44 s**, semi-open **1.0-3.5 s**, open **6.2-9.2 s** (my `cymbal_look.py`
  runs). The chick is the clutch's own impact force through `field.rs`; the foot (no stick at
  all) is the clutch closing - that is why `Hihat_foot` must come out of the same mechanism
  and not from a sample.

### 3.5 What is genuinely new (and should be nobody's reuse)

1. **The mode table's generator** (off line, Python; then a generated `*_data.rs`): identified
   lows + a statistical law. Nothing like it exists in the tree.
2. **The nonlinear wash.** The membrane's `nl_power` is a scalar read off one tension a head
   (`861-874`); a plate has no tension. Its twin is a bending-energy excess, e.g.
   `power = (sum_i w2_i mass_i q_i^2 / E_ref)^gamma`, computed once a sample over the live
   modes (the drift pass already sums `k0 q^2`, so it is free). Hand it to `field.tick` and the
   glow is the wash. **This is the cheap 80 % of the crash.**
3. **The cascade** for the remaining 20 % (the swell: energy that climbs, band by band, over
   hundreds of milliseconds):
   `dE_b/dt = -E_b/tau_b + Phi_(b-1) - Phi_b`, `Phi_b = c_b E_b^p`, the flux arriving in a band
   pumping that band's noise. It fits inside `field::Band` as a fourth feed beside
   `direct/tail/glow` (`field.rs:104-118`, `177-203`): 13-27 bands x 2 microphones of scalar
   state, a few multiplies a sample. Null: `c_b = 0` is the linear plate to the bit.
4. **The plate's own radiation**: `rad` on each mode's `vol` is the drum's form, but a cymbal's
   `vol` must be drawn/identified, and a free plate's low modes radiate as a dipole (the two
   faces cancel). The honest first form: `vol` per mode from the law, `rad` fitted.
5. **A clutch** (3.3) and **live `gap`**.
6. **The pedal/stand thump.** Measured: DRSKit's soft closed hat has its 125 Hz octave within
   **4.1 dB** of its loudest band, where the hard one has it 13.5 dB down; growth soft to hard
   is 16.4 dB at 125 Hz against 25.8 dB at 8 kHz. A fixed-level mechanical thump (the stand,
   the pedal, the clutch rod), not the plate scaled by the stroke. The plan called the model's
   100 Hz bump "most likely other pieces' bleed" (`tympanum-plan.md:208-209`) - on these
   isolated takes it is in the recording, and it is a separate, weakly growing source.

### 3.6 Two things to decide early

- **Verlet or the resonator** (section 0.1, section 4). If the resonator, `Modal` carries
  `(zr, zi, pr, pi, g)` instead of `(q, v, acc, w2, inv)`; the contact still needs a
  high-rate, force-driven form, so the modes the contact feels (a few hundred, under `fmax`)
  keep a Verlet (or a one-step exact update with the force held constant over the sub-step,
  which is both exact and cheap) while the dense top is driven once a sample by the same
  force. The passivity proof then rests on `|p| < 1` per mode and on the contact's own
  passivity - simpler than the drum's.
- **Hammering**: `uneven::mix` (a Jacobi on the whole basis) is O(n^3) at build - at 2000 modes
  that is 8e9 operations, minutes. Draw the twin split from a law instead (every twin pair
  split by `split * f * (a hash)`) and keep Jacobi for the identified lows only (where the
  recording shows the doublets, e.g. the kick's 131.9/134.1 Hz, log `328-330`).

---

## 4. Cost

### 4.1 The anchor, and what it gives per mode-step

The log's only cost measurement (`tympanum.md:380-385`): a hard stroke's first second went
from 2.6 to **0.3 of real time on one core**, after (i) four steps a sample only during
contact, two after, (ii) culling at 110 dB, (iii) fusing the kick, the drift and the force
sums into one pass, and (iv) making the cross modes' sums over the heads once a shape instead
of once a mode - "those alone were 80 % of the cost". Per piece, 16-55 % of a core in the
first second (`550-561`), **measured lightly; `full_kit_cost` has not run**.

What the kick integrates (counted from `pulsus_struck_kick_data.rs`: `jmax 70`, `mmax 10`,
`jmix 16`, `axial 16`, `cross 3 x cross_axial 6`, field 13 bands 794 Hz-12.7 kHz):

| | count |
|---|---|
| modes a head (`j < 70`, `m <= 10`), plus sine twins under `j < 16` | 217 + 24 = **241** |
| both heads | **482** |
| the air column's states | 16 |
| cross-shape states along the shell | up to 36 |
| field biquads a sample (13 bands x 3 sections x {force, noise}) | **78** |

0.3 of real time at 48 kHz is **6.25 us of CPU per output sample**. Over the first second the
kick's losses (`sigma` 10-21 1/s over its band, whose top mode is near 1.3 kHz) retire a mode
at `t = 12.65/sigma` = 0.6-1.3 s, so roughly 85 % of the 482 are live on average; at
`OS_FREE = 2` that is about 820 mode-steps a sample.

> **7.5 ns per mode-step** (f64, scalar, velocity Verlet, with the drum's air/cross/field
> machinery inside the figure). Derived, not measured directly; +-40 %.

A flop count of the two loops (step 1-2 and step 9-10 of section 1.2: about 18-20 flops a
mode-step) says 1.5-3 ns is reachable on a 3.5-4.5 GHz core, so the kernel is running at
roughly a quarter of its arithmetic ceiling - consistent with no SIMD (the loops carry
reductions and indexed writes; `dot` is hand-unrolled by 4, `545-562`, which suggests
auto-vectorisation was found wanting). A lean plate kernel with no air and no cross modes
should land nearer **4 ns**; both figures are carried below.

### 4.2 What a plate's mode count is

- Flat-plate theory (modal density is constant in frequency):
  `n = S/(2h) sqrt(12 rho (1-nu^2)/E)`. For B20 bronze (`rho` 8700 kg/m^3, `E` 96 GPa,
  `nu` 0.33): a 14-inch hat at 1.2 mm **0.041 modes/Hz**, a 20-inch ride at 2.2 mm
  **0.045**, a 16-inch crash at 1.6 mm **0.040** - one mode each 22-25 Hz, **640-730 modes
  under 16 kHz**.
- Measured (my `modes_count.py`, two disjoint 1.5 s windows, peaks matched within 1.5 Hz):
  the peak density is **flat at 0.09-0.18 modes/Hz from 60 Hz to 8 kHz** on the open hat, the
  ride (tip and bell) and the crash - the flatness is the plate's signature and it is clean.
  But the chance control (the second window's axis slid 40-120 Hz) matches **986 of 1699**
  peaks on the open hat, so at a 2.7 Hz resolution the spectrum is a **continuum**: half
  those matches are accidental. Chance-corrected the density is **0.06-0.10 modes/Hz**.
- Taking the two together: **0.04-0.10 modes/Hz, 650-1600 modes under 16 kHz a plate.** Budget
  **1000-2000 a plate**, and treat everything above where peaks stop being resolvable
  (1-2 kHz) statistically, never mode by mode. A hi-hat is two plates.

Measured T60 per band, from the same runs (median over the persistent modes; see 5.2 for the
truncation caveat):

| band | open hat | ride (tip) | ride (bell) | crash |
|---|---|---|---|---|
| 60-250 Hz | 8.3 s | 19.9 s | 23.8 s | 12.2 s |
| 250-500 | 8.4 | 9.7 | 13.2 | 5.5 |
| 500-1000 | 7.7 | 10.1 | 12.2 | 5.3 |
| 1-2 kHz | 6.4 | 9.3 | 9.7 | 4.4 |
| 2-4 kHz | 6.5 | 7.4 | 7.7 | 4.4 |
| 4-8 kHz | 5.6 | 5.0 | 4.8 | 3.3 |

That curve is a plate's `loss_sigma` against `loss_hz` directly: `sigma = 6.91/T60`, i.e.
0.83 1/s at 60-250 Hz up to 1.23 1/s at 4-8 kHz for an open hat - **20 to 50 times less loss
than a kick's** (2.8-45 1/s, `pulsus_struck_tests.rs:47-48`).

### 4.3 The tables

Cost as a fraction of one core = `N x SR x OS x t_mode`.

**Velocity Verlet, f64, scalar** (`t_mode` 7.5 ns in situ / 4 ns lean):

| modes | 48 kHz OS 1 | OS 2 | OS 4 | 96 kHz OS 2 | 192 kHz OS 2 |
|---|---|---|---|---|---|
| 1 000 | 0.36 / 0.19 | 0.72 / 0.38 | 1.44 / 0.77 | 1.44 / 0.77 | 2.88 / 1.54 |
| 2 000 | 0.72 / 0.38 | 1.44 / 0.77 | 2.88 / 1.54 | 2.88 / 1.54 | 5.76 / 3.07 |
| 4 000 | 1.44 / 0.77 | 2.88 / 1.54 | 5.76 / 3.07 | 5.76 / 3.07 | 11.5 / 6.1 |

OS 2 is the **minimum** Verlet can run a 16 kHz mode at 48 kHz (`w dt = 2.09 > 2` at OS 1 is
unstable), and at OS 2 that mode sounds 77 cents sharp. So the honest Verlet row for a cymbal
is OS 4: **a 2 000-mode plate costs 1.5-2.9 cores**, and a hi-hat is two of them.

**The exact modal resonator, one step a sample** (`z <- p z + g F`, 10 flops a mode-sample;
1.5 ns f64 scalar / 0.4 ns f32 with 8-lane SIMD at a realistic 4x):

| modes | 48 kHz | 96 kHz | 192 kHz |
|---|---|---|---|
| 1 000 | 0.072 / 0.019 | 0.14 / 0.038 | 0.29 / 0.077 |
| 2 000 | 0.14 / 0.038 | 0.29 / 0.077 | 0.58 / 0.15 |
| 4 000 | 0.29 / 0.077 | 0.58 / 0.15 | 1.15 / 0.31 |

A whole cymbal set - hat (2 x 2 000), ride (2 000), two crashes (2 x 2 000) = 10 000 modes -
is **0.72 of a core f64 scalar, 0.19 with f32 SIMD**, against 7-14 cores on the drum's
integrator at OS 4. That is the decision of the round.

**The contact.** Hertz on a rigid target with a 17 g stick (the snare's,
`pulsus_struck_tests.rs:1020-1032`) and a bronze-stiff tip (`k` 3e9, `alpha` 1.5):
`x_max` 35-180 um and `t_c = 2.943 x_max/v` = **67-102 us**, three to five samples at 48 kHz
(a lower bound: a flexible plate gives way and lengthens it). So OS 32 during contact, over
600 contact modes, is 96 000 mode-steps a stroke = **0.7 ms of CPU a stroke**, about **0.6 %
of a core at eight strokes a second**. The adaptive rate is worth far more on a plate than on
a drum, and in the other direction: raise it, do not lower it.

**Where f32 enters.** Only the dense top of the bank, and only with the resonator (an exact
`p` has no accumulating frequency error; Verlet in f32 over a 10 s ring, 10^6 steps, would
drift audibly). Keep the identified lows in f64: they are few, they ring 10-25 s, and they are
the pitch a listener names. The split is natural - the lows are a different table anyway.

**What culling saves on a cymbal.** A mode reaches `LET_GO` (110 dB of energy under the
stroke) at `t = 1.83 x T60`. With the measured T60s: the crash's 4-8 kHz band (about half its
modes) retires at **6.0 s** of a 9 s life, the open hat's at **10.3 s** - after the file ends.
So culling saves **0-25 %** on a cymbal against the drum's 50-70 % inside 0.3 s. If a cymbal
needs cheaper, the threshold itself is the lever (60 dB instead of 110 retires the same band
at 3.3 s) - and that is an ABX question, not a budget one.

**Memory.** The disc table is `zones x LANDS x DISCS x modes` f64: 3 x 5 x 24 x 2 000 x 8 B =
**5.8 MB a plate**, 29 MB for five plates. Cut `DISCS` to 8 (a bronze contact's disc barely
grows: `sqrt(R x)` = 0.8-1.1 mm against an `r_c0` of 3 mm) and store it `f32`: about 1 MB a plate.

---

## 5. The identification pipeline

### 5.1 As it is, step by step

| step | tool | consumes | produces |
|---|---|---|---|
| 0 | `piece.py` | `CANTUS_PIECE` | the piece's registry: articulation folder, which recorded microphone is which side, the three takes (pp/mf/ff), the radius `a`, the **named partials with the side each stands on**, the fundamental's glide window, the fit's start and bounds (`piece.py:11-67`) |
| 1 | `cymbal_look.py`, `look.py`, `decompose.py`, `who.py`, `late.py`, `spec.py` | the recordings | reconnaissance: level and growth per octave, band peak times, T30, centroid over time, the partials of the late part, **which microphone owns a partial** (`who.py`), model-against-recording spectrograms |
| 2 | `ident_low2.py` | the radiating / non-radiating partial lists (room microphone as the judge of what moves air; the held-beater takes as the judge of whose head a partial is) | the low structure: tensions, surface densities, depth, vent - two families fitted, and what was **not** fitted decides (`ident_low2.py:110-124`) |
| 3 | `rust.py` | a parameter file of `name=value` | the voice itself as the renderer, through the ignored test `render_from_a_parameter_file` (`pulsus_struck_tests.rs:307-434`): interleaved `f32` of `[batter, resonant, force, power, wire]`, **0.15 s a stroke** against minutes for the Python prototype |
| 4 | `cells.py` | the recordings + a parameter set | **the judge**: third octaves x 4 stretches (0-20, 20-100, 100-400, 400-1000 ms) x 3 strokes x {each microphone, their sum}, model less recording, with **one gain a microphone for all three strokes** set on the hard stroke's first 100 ms under 200 Hz (`cells.py:35-37`, `55-57`); cells more than 60 dB under the recording's top are blanked (`78-81`) |
| 5 | `fit_all.py` | the judge + the named partials + the glide + the felt's growth (+ the buzz for a snare) | the identified drum, group by group (structure, stroke, felt, ring, wires, losses, microphones, uneven), Nelder-Mead on one group at a time, the best written out at every improvement (`fit_all.py:55-67`, `194-231`) |
| 6 | `fit_field2.py` | the bare model + the recordings | the field: per third octave and microphone a click gain, then **glow or tail chosen by which fits better** over 5 stretches x 3 strokes, then 14 bounded correction passes (`fit_field2.py:57-168`) |
| 7 | `emit_kick.py` | the parameter set + the measured level law | the generated `pulsus_struck_<piece>_data.rs`: the whole `DrumSpec`, the two microphone gains, and the **17 stroke speeds** solved so the piece's first 80 ms follow the measured table's law (`emit_kick.py:54-64`) |
| 8 | `listen_piece.py`, `listen_page.py` | the parameter set | the owner's `.wav` pairs at one loudness, the judge's table printed before anyone listens, the Spanish page and the blind ABX (4 trials a pair) |
| 9 | `sympathy.py`, `groove.py`, `variation.py` | the kit, through Pulsus | the pieces' answers to each other against the recorded kit's; a groove's long-term thirds and crest; the stroke-to-stroke spread |

### 5.2 What a cymbal changes - **my proposal**

**(a) The judge.** `pair.py --plate` already gives the stretches to 8 s and the bands to
16 kHz (`0970a3e6a`). `cells.py` must take the same `wins`/`cs` through to `pair.thirds`, and
two more things must change, both measured:

- **The gain anchor moves.** `cells.low()` anchors on 35-200 Hz over the first 100 ms
  (`cells.py:35-37`), where a cymbal has nearly nothing: the crash's 125 Hz octave stands
  24-30 dB under its loudest. Anchor a plate on **2-8 kHz over 20-200 ms**.
- **Every take is faded, and cut where the editor chose.** Measured (`ends.py`): the last
  150 ms of every long cymbal take is **8.6-14.4 dB below the 150 ms before it** (ride
  median -9.4, crash -8.6, open hat -9.7, semi-open -11.8, foot -14.4), and the take ends
  when the ring is 21 dB (soft) to 48 dB (hard) under its own start. Lengths: closed hat
  0.23-0.57 s, foot 0.38-0.53 s, semi-open 1.70-3.17 s, open hat 4.80-8.21 s, ride
  3.30-9.14 s, crash 6.24-9.61 s. **Rules:** judge only to `length - 0.3 s`; never compare a
  stretch the recording does not have; and **the T30/T60 that grows with the stroke is mostly
  the file's length, not the cymbal** (the ride's 125 Hz T30 reads 5.98 s on the soft take and
  15.2 s on the hard one, and the soft take is 3.3 s long - a backward integration on a signal
  truncated 21 dB down is strongly biased). Take decay from the **long takes only**, or from
  two windows inside one take as `modes_count.py` does.

**(b) Thousands of modes.** Fit the lows one by one up to where peaks are resolvable and
persistent (measured: 20-40 persistent peaks under 250 Hz, the lowest at **52-96 Hz** on every
cymbal; the ride's bell gives a clean tonal set at 202, 251, 275, 290-296, 302-312 Hz), and a
**law** above: `n(f)` (flat, 0.04-0.10/Hz), `sigma(f)` (the table of 4.2), a shape law at each
zone (amplitudes drawn Rayleigh for a chaotic plate, phases from a fixed seed), a twin split.
The fit's parameters are then the law's handful, not thousands - and the judge's cells above
1 kHz judge the law, not individual modes. `fit_all.py`'s group structure takes this without
change: a `law` group beside `structure`.

**(c) The cascade.** New tool `fit_cascade.py`: targets are the **band peak times at three
strokes** and the **growth per octave**, both of which I measured and both of which show the
mechanism plainly:

| | 125 Hz | 250 | 500 | 1 k | 2 k | 4 k | 8 k | 16 k |
|---|---|---|---|---|---|---|---|---|
| crash, growth soft to hard, dB | 14.7 | 4.6 | 10.8 | 16.5 | 20.8 | **29.1** | **34.3** | **33.7** |
| ride (tip) | 22.3 | 23.5 | 25.2 | 24.2 | 28.5 | 26.6 | 20.9 | 28.9 |
| closed hat | 16.4 | 19.1 | 21.5 | 21.3 | 24.8 | 24.2 | 25.8 | 27.9 |
| open hat | 18.5 | 16.2 | 20.8 | 19.5 | 18.4 | 22.3 | 22.8 | 24.7 |

The crash's top octaves grow **19 dB more** than its bottom one; the ride's grow 6.6 dB more;
the hat's 9-11. And the crash's swell moves with the stroke: its 2 kHz and 4 kHz bands peak at
**529 and 481 ms at pp** and at **186 and 181 ms at ff**, with the centroid over 5-20 ms going
628 Hz (pp) -> 1 631 Hz (ff) and over 200-600 ms 754 -> 4 525 Hz. A linear plate grows alike in
every band and its centroid does not move: these two tables are the cascade's whole case, and
its gate.

**(d) Several articulations of one object, fitted together.** `piece.py` must carry a **list**
of articulations, each with its own zone, gap and takes, over **one** plate parameter set; the
cost sums over them. DRSKit gives: the hat as `Hihat_closed`, `Hihat_closed_shank`,
`Hihat_open`, `Hihat_open_tip`, `Hihat_semi_open`, `Hihat_foot` (two zones x three gaps, plus
the foot, which has no stick at all - the clutch closing is the whole sound); the ride as
`Ride_tip`, `Ride_shank`, `Ride_shank_bell`, `Ride_rest`; two crashes as `Crash_left_shank`
and `Crash_right_shank`. This is the test of the model, not a convenience: one plate that
answers six articulations is physics; six tables are model 5.

**(e) Two microphones that are not two sides.** The drum's two microphones are the two heads;
a cymbal's are the close one (`Hihat`, `Ride`) and the overheads (`OH`) - the same side at two
distances. `HeadSpec`'s `(r_mic, d_mic, mic_near, th_mic)` and the near-field law
`exp(-j d/a)` (`pulsus_struck.rs:283-289`) are a membrane's, whose waves are far slower than
sound; on bronze at 8 kHz the bending wavelength is comparable to sound's, so that law is
wrong for a plate. Propose per microphone: a **far term** (the plate's net volume
acceleration, delayed by `d/c`) plus a **near term** with per-mode weights from the shape law;
the `OH` pair is far term plus the room, and is where the room path (not yet built) will be
judged. The bleed on `OH` is another piece's, so `OH` cells must start above the kick and
toms' partials - the same rule as `fit_all.LOW` (`fit_all.py:31-33`).

**(f) The level law and the listening pages** need nothing new: `emit_kick.py` already solves
17 speeds against a measured table (the hat's, ride's and crash's tables exist in Pulsus's
`level_law_dump`), and `listen_piece.py` only needs the plate's longer renders and the
`--plate` judge.

---

## 6. The test laws a plate carries from its first day

Written as they would read, each with the drum test it descends from
(`pulsus_struck_tests.rs`) or the plan's section 4 row (`tympanum-plan.md`).

**Nulls (all to the bit)**

1. `a_hat_fully_open_is_two_free_plates_summed` - with the clutch's `count` 0, or its `gap`
   beyond any mode's reach, the hat's output equals the two plates rendered alone and added,
   sample for sample. (From `the_wires_damp_the_head_and_lifted_they_are_not_there`
   `1111-1130`; plan `230`.)
2. `a_clutch_lifted_off_is_not_there` - a positive gap larger than the plates ever move
   renders the open hat's own bits. (Same test's second half.)
3. `a_cascade_at_zero_is_the_linear_plate` - every `c_b` 0 and the render is the modal plate's
   bits. (Plan `286`; mirrors `a_field_at_zero_adds_nothing_to_the_bit` `437-446`.)
4. `a_field_at_zero_adds_nothing_to_the_bit` - unchanged from the drum (`437-446`).
5. `no_choke_is_the_plate_untouched` - `choke` 0 touches no sample, and a choke that arrives
   mid-block only ever shortens the ring.
6. `a_split_of_zero_is_the_perfect_plate_to_the_bit` - the hammering's null (mirrors
   `an_unevenness_of_zero_is_the_perfect_head_to_the_bit` `658-672`).
7. `a_loss_nl_of_zero_is_a_linear_plate` - the wash's feed off, the plate is linear in the
   stroke to within the integrator's error (mirrors `the_glow_is_the_hard_strokes_own`
   `834-877`).

**Continuity and the pedal**

8. `openness_moves_the_ring_without_a_step` - the gap swept 0 to 127, T30 at 8 kHz moves
   monotonically from the closed value to the open one and no neighbouring pair of gaps
   differs by more than a stated dB in any cell. Measured anchors: closed **0.27-0.44 s**,
   semi-open **1.0-3.5 s**, open **6.2-9.2 s**. (Plan `231`.)
9. `a_closed_hat_damps_itself` - closed, the two plates' energy after 0.2 s is under a tenth
   of the open hat's (mirrors `the_wires_damp_the_head` `1111-1122`).
10. `a_hat_left_alone_is_silent` - built closed (the plates preloaded), it holds no energy and
    renders nothing above 1e-12, and a stroke of zero speed moves nothing (from
    `a_snare_left_alone_is_silent` `1053-1061`). This is the law the pressed-rest formulation
    of `wires.rs:165-176` exists for.
11. `the_foot_is_the_clutch_closing` - a pedal stroke with no stick still sounds, and its force
    comes from the clutch, not from a table.

**Energy and stability**

12. `once_the_stick_has_left_the_energy_only_falls` - for every articulation, zone, velocity,
    gap, tuning and sample rate (44.1, 48, 96 kHz), the plates' + clutch's total never rises
    (from `206-224` and `the_wires_buzz_and_keep_the_laws` `1067-1106`; plan `301`).
13. `a_lossless_plate_keeps_the_strokes_energy` - within 1 % through the contact and after it,
    with the disc held at one size and with a disc that grows (from `161-203`).
14. `the_cascade_moves_energy_and_never_makes_it` - the bands' sum only falls after the stroke
    (plan `286`).
15. `an_absurd_stroke_stays_finite` - 60 m/s with a 1e10 N/m tip on a 0.1 mm plate: every
    sample finite, the plate comes to rest (from `880-894`). The drum's guard is the tension
    clamp (`932-935`); a plate needs its twin on whatever stiffening it has.
16. `a_stiff_tip_strikes_once` - with a real tip's contact loss, one contact a stroke at every
    speed, and the microphone never reads an absurd number (from `944-1006`). **Mandatory on
    bronze**: this is the fault the semi-implicit law was written for.

**Determinism**

17. `any_chunking_renders_the_same_bits` - chunks of 1, 7, 64, 480, tolerance 0 (from
    `147-158`), **including** a gap that moves and a choke that arrives inside a block, and
    with the kit's exchange on (the fault of `tympanum.md:528-531`).
18. `the_plate_allocates_nothing_after_new` - a strike, a gap change, a choke and a render
    allocate nothing; `rt_memory` counts it (ADR 0005; plan `300`).
19. `the_drawn_modes_are_the_same_on_every_machine` - the mode law's draws come from a fixed
    seed through `cantus_dsp::math` only; the same table on Windows, Linux and macOS (plan
    `302`).

**Re-strikes and zones**

20. `eight_strokes_never_lose_level` - eight strokes 200 ms apart, three seeds, never quieter
    on average than one stroke; and the second stroke on a ringing plate is **not** the sum of
    two single strokes (the contact met the plate as it was). (Plan `254`.)
21. `a_zone_is_what_each_mode_gets` - bell, bow and edge are three different sounds from one
    plate; the usual place is the stroke that does not wander, to the bit; the laws hold at
    every landing place (from `strokes_that_wander_differ_by_where_they_land` `1177-1217`).

**Outside sources** (never only our own emulation)

22. `the_modal_density_is_the_plates` - the built table's density against
    `S/(2h) sqrt(12 rho (1-nu^2)/E)` (Fletcher & Rossing / any plate text), within the band it
    is derived for: **0.040-0.045 modes/Hz** for these three cymbals.
23. `a_free_circular_plates_modes_are_the_published_ones` - the law's flat-plate limit against
    Leissa's tabulated free-edge frequency factors (the counterpart of
    `the_bessel_zeros_are_the_published_ones` `94-132`).
24. `a_hertz_contact_lasts_what_the_law_says` - unchanged from `227-262`, with a bronze
    stiffness: `t_c = 2.943 x_max/v` and `t_c ~ v^(-1/5)`.
25. `the_level_law_follows_the_measured_table` - 17 velocities, monotone, each step within
    1.5 dB (from `pulsus_struck_kit_tests.rs:110-133`).

**The gates that are not unit tests** (the plan's rows): the judge's cells with
`pair.py --plate` before any audio is sent (`tympanum.md:275-283`); the onset table; the
groove crest; `full_kit_cost` reported beside model 5 as a ratio; `tympanum_e2e` through
`CantusApp::assemble` - a cymbal that is green in the voice and silent in the app is round
36's lesson.

---

## 7. What I could not determine

- **The real per-mode-step cost.** `full_kit_cost` has not run and I was not allowed to build;
  7.5 ns is derived from one sentence in the log and my own mode count. Everything in 4.3
  scales linearly with it.
- **The true modal density** above 1-2 kHz: my peak matching is resolution-limited (the chance
  control matches 986 of 1699 peaks). 0.04-0.10/Hz is a band, not a number. A clean answer
  needs a longer-window, higher-resolution method on one take (or a modal estimator like
  ESPRIT in narrow sub-bands, as `decompose.py` does for the drums).
- **Whether the plate's modes may be f32.** Needs a numerical experiment (a 10 s ring in f32
  against f64, both resonator and Verlet) that only a build can give.
- **The contact time on a real cymbal.** My 67-102 us is Hertz on a *rigid* target, a lower
  bound; a thin plate gives way. The recordings' band peak times at 1-3 ms are the onset of
  the plate's own response, not the contact.
- **A free cymbal's mode shapes and volumes.** Nothing in the tree or in my measurements gives
  them; the shape law of 5.2(b) is a proposal whose only proof is the judge.
- **Whether the hat's lows are the stand or the recording.** The soft closed hat's 125 Hz
  octave within 4.1 dB of its loudest band is in DRSKit's isolated take; I could not tell a
  mechanical thump from microphone handling without the other microphones (`who.py` on the hat
  would settle it, and is cheap).
- **The bell's "ping".** The plan says it is missing by 10 dB at 1 kHz
  (`tympanum-plan.md:238`); the bell take's loudest octave in my run is 4 kHz, and its clean
  low partials are 202-360 Hz. Which partial the "ping" is was not established.

## 8. The scripts and files I wrote

All under `F:/projects/cantus-work/tympanum-r43/cymbals/struck-reuse/`.

| file | what |
|---|---|
| `report.md` | this report |
| `modes_count.py` | persistent-mode counting: two disjoint windows of one take, peaks matched within a tolerance, with a slid-axis control for chance matches; density and median T60 per band. `python -I modes_count.py <mics> <articulation> <mic> <take>`, with `T0/T1/FMAX/TOL/PROM` in the environment |
| `ends.py` | per take: length, the last 150 ms against the 150 before it (the editor's fade), and how far down the ring is 1 s before the end. `python -I ends.py <mics> <mic> <articulation> ...` |
| `look-*.txt`, `modes-*.txt`, `ends-*.txt` | the raw output of those runs and of the tree's own `cymbal_look.py` |
