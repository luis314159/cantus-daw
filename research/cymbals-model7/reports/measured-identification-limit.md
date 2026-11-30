# The ride's bow: what identification can and cannot give, measured

2026-11-30, before L1 is written. One run of `tools/tympanum-phys/decompose.py` — the
decomposer the drums were built with, reviewed and used all round — on DRSKit's ride bow:

```
decompose.py <Mics> Ride_tip 02 09 15 --mics Ride,OH,Amb --fmax 3000 --order 160
```

It exists to settle one thing before anybody spends a week on it: **should the plate's mode set
be identified from the recordings, as the drums' low modes were, or generated from the
eigenvalue ladder and the density, as DESIGN.md §1.4 decided?**

## The answer: generated. Identification is capacity-limited here, and the numbers say so.

The share of each microphone's energy the identified modes carry, per third octave (soft take,
25–725 ms):

| Hz | Ride | OH | Amb |
|---|---|---|---|
| 157 | 53 % | 33 % | 31 % |
| 198 | 58 % | 60 % | 3 % |
| 250 | 25 % | 0 % | 23 % |
| **315** | **98 %** | **97 %** | **98 %** |
| 397 | 57 % | 64 % | 56 % |
| **500** | **6 %** | **5 %** | **4 %** |
| 630 | 74 % | 51 % | 61 % |
| 794 | 14 % | 26 % | 8 % |
| **1000** | **0 %** | **0 %** | **0 %** |
| 1260 | 58 % | 62 % | 69 % |
| 1587 | 40 % | 56 % | 32 % |
| 2000 | 80 % | 69 % | 85 % |

**A mode set cannot vanish at 1 kHz and come back at 1.26 kHz.** The shares swing from 98 % to
0 % and back between neighbouring third octaves, and they do it **in all three microphones at
once** — which is the signature of the *analysis* running out of room, not of the cymbal.

The arithmetic agrees. DESIGN.md §1.3 gives this ride `dN/df = 87.5` modes a kilohertz, so the
band under 3 kHz holds of the order of **260 modes**. An ESPRIT of order 160 can describe at
most **80** damped sinusoids. So the decomposition was asked for a third of what is there, and
the bands it spent its order on came out at 98 % while its neighbours came out at nothing. The
identified lines are real where they are (the printed list is in groups — 1238, 1261, 1270,
1293; 1674, 1700, 1711, 1717, 1763 — exactly how a dense ladder looks when it is sampled), but
**the set is not the plate's mode set and no raising of the order makes it one**: at order 520
the window would have to hold 520 complex poles of a signal that glides and beats.

That is the strongest argument yet for §1.4's decision, and it was not available when the
decision was made: the ladder plus the density is not a convenience, it is **the only way to get
a complete mode set for a plate**. What the recordings are for is the *scale* (one `E` per
plate, from the lines below 1.5 kHz, where the density is low enough to identify) and the
*damping* per band — never the list of modes.

## Two more numbers worth keeping

**The bow is nearly linear, measured against its own low band.** Growth from the soft take to
the hard one, each band less the 30–120 Hz band's growth (0 = linear):

| | low band | others, relative |
|---|---|---|
| Ride mic, 02→09 | +14.9 dB | +0.8 +1.5 +0.5 −0.6 |
| Ride mic, 02→15 | +22.4 dB | +1.4 +3.7 +3.0 −0.8 |
| OH, 02→15 | +19.9 dB | +4.4 +6.0 +2.8 −1.0 |
| Amb, 02→15 | +9.6 dB | +13.5 +15.7 +16.9 +11.8 |

Over a **22 dB** range of stroke the close microphone's bands hold within **1.4–3.7 dB** of
proportional: the bow is linear to within a few dB, as DESIGN.md §3.3 says, and the
non-linearity it does have is a few dB of brightening, not a change of kind. Which is why L1
proves the plate voice *linear* and leaves the cascade to the crash.

**The room is not.** The Amb pair's low band grows only +9.6 dB where its other bands grow
+11.8 to +16.9 dB more. Nothing nonlinear needs to be in the plate for that: it is the room
answering a brighter source, and a reminder that the Amb microphones are the last place to fit
a plate's own parameters.

**Where the energy sits in time**, per band, as dB under the band's whole (0–20 ms, 20–200 ms,
200 ms on): at the Ride microphone the lowest band is **−1 dB in its first 20 ms** — it is the
strike — while every band above it sits at **−2 to −3 dB in the 200 ms-on part**. The wash is
not an afterglow of the strike; it is where most of a ride's sound is, and a voice that gets
the first 200 ms right and the tail wrong gets the ride wrong.

## The damping ladder L1 needs, measured the honest way

`tail.py` is the tool round 43 built for the kick's tail — the envelope in dB, when it last
crosses each level, T20/T30 and the T60 they extrapolate to, **with DRSKit's editorial fade
named rather than fitted**. Its octave set stopped at 1.4 kHz, which is a drum's top and a
plate's bottom; it now runs to 20 kHz, and that was the one change this measurement needed.

The ride, close microphone, its honest window (the file is 7.22 s and the last 22.5 % is the
editorial fade, so 5.59 s of it is the cymbal):

| octave | bow, take 09 | bell, take 05 |
|---|---|---|
| 180 Hz | 6.32 s | 3.32 s |
| 355 Hz | 10.79 s | 10.92 s |
| 710 Hz | **13.93 s** | 5.71 s |
| 1.4 kHz | 10.56 s | 10.38 s |
| 2.8 kHz | 7.32 s | **2.25 s** |
| 5.6 kHz | 2.82 s | 1.00 s |
| 11.2 kHz | 0.98 s | 0.70 s |

Read with the caveat it deserves: these are T30s extrapolated to T60 inside a 5.6 s window, so
the long ones (710 Hz, 1.4 kHz) are a factor of two beyond what was seen and are the least
certain numbers in the table. The **shape** is what matters and it is not in doubt: a ride's
damping has a **maximum ring around 700 Hz to 1.4 kHz** and falls by more than a decade above
it — 1 s at 11 kHz against 14 s at 700 Hz. A single `sigma(f)` law of the kind the drums use
cannot bend like that, which is DESIGN.md §1.5's "per plate, and not one law" measured rather
than asserted.

And the bell is **not** the bow with other weights, in one respect: at 2.8 kHz it rings 2.25 s
where the bow rings 7.32 s, a factor of 3.3. The design's zones-as-strike-radii (§3.1) explain
a difference in *weights* through one mode set; a difference in *decay* at one frequency means
the strike radius also changes which modes are fed, and the modes that carry the bow's 2.8 kHz
wash are barely fed from the bell. Worth holding L1's successor to: if the bell comes out
ringing like the bow at 2.8 kHz, the zone weighting is wrong even when the spectrum looks
right.

## What this changes in the plan

Nothing in DESIGN.md is contradicted. Two things are now settled rather than argued:

1. **The mode set is generated** (§1.4), and the identification work for the ride is limited to
   the lines under 1.5 kHz, for `E` and for the damping per band. Do not budget time for
   identifying the mid band; it cannot be done from these recordings.
2. **L1 may be linear with a clear conscience** (§1.10): the close microphone says the bow is
   within a few dB of proportional over 22 dB of stroke.

And one method note for whoever runs `decompose.py` on a plate again: **report the order against
the band's own Weyl density**, or the per-band shares read as physics when they are arithmetic.
A share swinging between neighbouring bands in every microphone at once is the analysis, not the
instrument.
