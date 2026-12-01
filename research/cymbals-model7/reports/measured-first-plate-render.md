# The first plate render, against the recording

round 43/44, 2026-12-01. The ride's generated mode set played by the exact resonator
(`pulsus_struck_plate.rs`, `pulsus_struck_plate_bank.rs`), struck by a stand-in excitation,
measured against DRSKit's `Ride/Ride_tip/08.wav` with `pair.py --plate --match`.

**This is a first look, not a verdict.** Everything about *where* the plate is hit and *where*
it is heard is a stand-in until the zone shapes land, and the nonlinear chain, the arrest
ceiling and the glide are not in it at all. What the render does carry for real: the generated
set (1 747 modes to 20 kHz), its split pairs, the measured per-mode decay scatter and the
measured loss law, and the resonator.

## The stand-in, stated

- the force is a **half-sine of 160 µs**, which is the stick tip's own measured median contact
  width (159 µs, gap-speed), at 40 N;
- the drive into mode `i` is `φ_i/m_i`, with the modal mass from the geometry (`ρhS/2`, 1.1 kg)
  and `φ_i` drawn log-normally about 1; the close and side lanes are two more draws. The
  measured **8.4 dB** of per-mode excitation scatter (gap-density) is the *net* figure a
  recording shows, so each of the two draws carries `8.4/√2`;
- the tip's aperture is a 2 mm Gaussian against the plate's own wavenumber
  `k = (ρhω²/D)^¼`. It takes almost nothing off: `kσ_t` is **0.56 at 16 kHz**, 0.86 of the
  drive. The plate's wavelength at 16 kHz is 2.2 cm and a stick tip is millimetres — which is
  one reason a cymbal is bright;
- the side lane carries **+6 dB an octave** over the close one, the subcritical radiation trend
  of a plate whose coincidence frequency is 14.7 kHz.

## What it measures

`mean |d| 15.8 dB over 186 cells`, with the model taken down 22.3 dB first (the render is
peak-normalised and take 08 is a soft take: without `--match` the table reads 26.7 dB and says
nothing about shape, which is why `--match` was added to the tool). The error is **a shape, not
a level** — a single gain cannot fix it, and these are the trusted stretches only (0–2 000 ms;
a 5.64 s DRSKit take fades from 4.37 s, so the last two rows say what the editor did).

| band | 0–20 ms | 100–400 | 1 000–2 000 |
|---|---|---|---|
| 79 Hz | +8 | **+55** | **+49** |
| 99–198 Hz | +3 … +8 | +27 … +37 | +18 … +39 |
| 315–500 Hz | −15 … −4 | −8 … +10 | −1 … +7 |
| 630 Hz–1.6 kHz | −2 … +10 | +1 … +14 | +3 … +15 |
| 2–4 kHz | −13 … −4 | −8 … −2 | −5 … −2 |
| 5–16 kHz | **−17 … −48** | −15 … −36 | −7 … −21 |

Two findings, and they name the next two deliveries.

### 1. The identified lows are driven far too hard — the strike's position is the missing thing

The ride's five identified lines (79–157 Hz) ring about 15 s and here they get the same drive as
every lattice mode, which puts 79 Hz **40–55 dB over the recording** from 100 ms on. It cannot
be the mode count (a third octave at 79 Hz holds one mode and one at 1 kHz holds twenty, which
is +13 dB the other way) and it is not the draw (the net scatter is 8.4 dB, and halving it
changed the mean by 0.9 dB). It is the shape: ride-data measured the strong lines' weights
differing **up to 18 dB** between tip, shank and bell with the lines themselves coinciding to
±1 Hz, and a tip at the bow couples weakly to a plate's lowest family. **This is what the zone
shape table is for**, and the figure above is the size of the thing it has to supply.

### 2. The top end is not in the contact — and most of it is the contact's own spectrum

At the attack the render is **19–48 dB** under the recording from 6.3 to 16 kHz. A half-sine of
width `T` has spectrum `(2T/π)·cos(πfT)/(1−(2fT)²)`, which at 160 µs is **−9.7 dB at 6.3 kHz,
−29.5 at 10.1 and −42.6 at 16** relative to its own DC — so the contact's own roll-off accounts
for most of the shortfall, and what is left over is **2–10 dB**. That is the right order for the
cascade the design requires (§4.1a: the crashes' 8–16 kHz conservation reaching 1.5–2.3 dB/dB),
but it is an arithmetic estimate on the side of a stand-in, not a measurement of the cascade.

What it does settle is the direction: a linear plate struck through a 160 µs contact **cannot**
make a cymbal's top end, whatever the mode set does. The candidates are the chain, a contact
force sharper than a half-sine (a Hertzian impact rises steeply and the tip's own modes are
above the band), and the stick's micro-chatter. The first is the design's; the second is free,
since the real contact is being written next and is not a half-sine.

The shortfall also **narrows with time** at every top band (16 kHz: −48, −37, −25, −19, −21
across the five trusted stretches). Read carefully: that means the recording's top end falls
faster than the render's. It is consistent with the render missing the attack rather than the
tail, and it is worth re-reading once the contact is real, because if it survives then the
`top` octaves of the loss law ring too long.

## What was NOT measured

The side lane against the overheads or the mono room (the design's L1 bar wants the two lanes
audible as what they are); any velocity law, because a linear plate's strokes differ only in
level and offering a "pp against ff" page would be a fiction; and the cost, which is still the
design's flop count (0.21 of a core for 5 930 modes) — a render of 1 747 modes over 8 s takes
about a second of wall clock in the test profile, which is the right order and is not a
measurement.

Files for the ear: `F:\projects\cantus-work\listen\plato-ride\` — `ride-cerca.wav` (the close
lane), `ride-sala.wav` (the side lane), `ride-mezcla.wav` (both), `ride-un-golpe.wav` (one
stroke, what the judge was given). Written by
`pulsus_struck_plate_bank_tests.rs::the_rides_first_sound`, `CANTUS_PLATE_DUMP=<folder>`.
