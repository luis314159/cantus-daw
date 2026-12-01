# The first plate render, against the recording

round 43/44, 2026-12-01. The ride's generated mode set played by the exact resonator
(`pulsus_struck_plate.rs`, `pulsus_struck_plate_bank.rs`), struck by a stand-in excitation,
measured against DRSKit's `Ride/Ride_tip/08.wav` with `pair.py --plate --match` and
`cymbal_look.py --file`.

**The owner heard the first version and said it plainly: "esos ride no suenan a rides."** He was
right, and the look that followed found that the biggest error was not a missing piece but a
mistake of mine, which is the reason this report exists before the next piece is written.

**This is a first look, not a verdict.** Everything about *where* the plate is hit and *where*
it is heard is a stand-in until the zone shapes and the microphone land, and the nonlinear chain,
the arrest ceiling and the glide are not in it at all. What the render does carry for real: the
generated set (1 747 modes to 20 kHz), its split pairs, the measured per-mode decay scatter, the
measured loss law, and the resonator.

## The mistake: a microphone hears acceleration, not displacement

`Re z` is the modal **displacement**. The first render read it straight into both lanes, and a
microphone does not respond to displacement — it responds to acceleration, which is `omega^2`
times it. The size of the error is what the look showed:

| spectral centroid | recording | displacement (as it was) | acceleration (as it is) |
|---|---|---|---|
| 0–5 ms | 4 606 Hz | **121 Hz** | 3 081 Hz |
| 5–20 ms | 4 929 | **289** | 5 351 |
| 20–60 ms | 3 257 | **336** | 4 904 |
| 60–200 ms | 2 170 | **326** | 4 592 |
| 200–600 ms | 1 880 | **339** | 4 179 |
| 600–2 000 ms | 1 473 | **323** | 3 663 |

A factor of **14 to 40**, and flat in time where a ride's falls by a factor 3.3. That is not "a
cymbal with the wrong balance", it is a low hum with a plate behind it, and it is exactly what he
heard. With the reading corrected the judge goes from **15.8 to 12.2 dB** a cell and the single
gain it needs falls from 22.3 dB to **2.8**.

The two renders are both kept, because together they **bracket** what the microphone model has
to supply (`CANTUS_PLATE_DISPLACEMENT=1` writes the dark one):

- displacement is about **−12 dB an octave** too dark;
- point acceleration is about **+6.6 dB an octave** too bright between 250 Hz and 4 kHz (the
  recording is flat from 250 Hz to 16 kHz within 9 dB with a dip at 1 kHz; the render rises
  19.7 dB from 250 Hz to 4 kHz).

So the real weights sit near the middle and are **not a power law** — the recording's own shape
has structure a tilt cannot make. The physics that must supply it is the part a plate shares with
the drums: a mode's net volume displacement falls as its nodal lines multiply, and the near field
dies as `exp(-k d)` with the **bending** wavenumber `k = (rho h omega^2/D)^(1/4)`, which at 1 kHz
on this ride is 70 /m — so at 5 cm the evanescent part is already 30 dB down and at 4 kHz it is
gone. **No tilt was fitted to close this gap**, on purpose: a fudge here would be invisible later
and would teach the microphone model nothing.

## The stand-in, stated

- the force is a **half-sine of 160 µs**, which is the stick tip's own measured median contact
  width (159 µs, gap-speed), at 40 N;
- the drive into mode `i` is `φ_i/m_i`, with the modal mass from the geometry (`ρhS/2`, 1.1 kg)
  and `φ_i` drawn log-normally about 1; the two lanes are two more draws, read as accelerations.
  The measured **8.4 dB** of per-mode excitation scatter (gap-density) is the *net* figure a
  recording shows, so each of the two draws carries `8.4/√2` — the first render put the whole
  figure on both, which is 11.9 dB of net scatter;
- the tip's aperture is a 2 mm Gaussian against the plate's own wavenumber. It takes almost
  nothing off: `kσ_t` is **0.56 at 16 kHz**, 0.86 of the drive. The plate's wavelength at 16 kHz
  is 2.2 cm and a stick tip is millimetres — which is one reason a cymbal is bright.

## What the corrected render still gets wrong, and what each thing belongs to

`mean |d| 12.21 dB over 184 cells`, the model down 2.8 dB. Trusted stretches are 0–2 000 ms; a
5.64 s DRSKit take fades from 4.37 s, so the last two rows say what the editor did.

| band | 0–20 ms | 100–400 | 1 000–2 000 | belongs to |
|---|---|---|---|---|
| 39–157 Hz | −19 … −40 | −45 … +7 | −42 … +2 | the strike's shape, and the lows' weight |
| 250–630 Hz | −12 … −34 | −6 … −32 | −9 … −21 | **the microphone**: the deepest notch left |
| 794 Hz–1.6 kHz | −5 … +14 | +1 … +10 | +3 … +11 | — |
| 2–6.3 kHz | −3 … +7 | +6 … +14 | +6 … +19 | the microphone's roll-off |
| 8–16 kHz | −9 … −2 | −3 … +18 | +2 … +13 | — |

The top end, which the first version was 19–48 dB short of, is now within 9 dB at the attack and
slightly **over** later: so the earlier conclusion that "a linear plate struck through a 160 µs
contact cannot make a cymbal's top end" was **wrong, and it was wrong because of the same
mistake** — the `omega^2` the reading was missing is 84 dB across seven octaves. The contact's
own spectrum does fall (−9.7 dB at 6.3 kHz, −29.5 at 10.1, −42.6 at 16, relative to its DC) and
`omega^2` more than pays for it. What the cascade has to supply is therefore **not** settled by
this render, and the claim is withdrawn rather than restated.

The decay is a second thing to re-read once the weights are real: the recording's top octaves die
in 3.24 s (8 kHz) and 1.63 s (16 kHz) against the render's 6.14 and 3.68, and its centroid falls
3.3× over two seconds against the render's 1.5×. That is the direction the `top` octaves of the
loss law would move, but take 08 is **soft** (peak −26.7 dBFS, 5.6 s long) and the design warns
in §1.5 that a soft ride take reads its own file length rather than the cymbal (125 Hz T30 5.98 s
soft against 15.2 s hard). So it is a question, not a finding, until a hard take is read too.

## What was NOT measured

The side lane against the overheads or the mono room (the design's L1 bar wants the two lanes
audible as what they are); any velocity law, because a linear plate's strokes differ only in
level and offering a "pp against ff" page would be a fiction; and the cost, which is still the
design's flop count (0.21 of a core for 5 930 modes) — a render of 1 747 modes over 8 s takes
about a second of wall clock in the test profile, which is the right order and is not a
measurement.

Files for the ear: `F:\projects\cantus-work\listen\plato-ride\` — `ride-cerca.wav` (the close
lane), `ride-sala.wav` (the side lane), `ride-mezcla.wav` (both), `ride-un-golpe.wav` (one
stroke, what the judge was given); and `...\plato-ride-desp\` for the dark end of the bracket.
Written by `pulsus_struck_plate_bank_tests.rs::the_rides_first_sound`,
`CANTUS_PLATE_DUMP=<folder>`.
