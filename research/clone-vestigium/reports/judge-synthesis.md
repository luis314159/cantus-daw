# judge+synthesis

One agent's report from the round-43 study of a drum-cloning unit
(a workflow of nine agents, 2026-11-28). Written by the agent, kept as it came.

## What it found

I read all three designs in full and the eight measurement outputs they stand on, verified the
load-bearing numbers in the .out files, checked the code claims in the worktree with file:line,
and ran one Python check of my own on the material. The judging turned on four things.

1. THE YARDSTICK. measured-lessons is unambiguous: round 40 resynthesised recorded hits with
ZERO fitting error under an oracle and the owner still told a magnitude-only version apart
16/16. So any gate in the 3-4.5 dB range is indefensible, and two of the three designs set
theirs there (kit <= 3.0/4.5, physical <= 4.0). design-exact's measured rung — the first 40 ms
and the low band kept verbatim — is the only one that scores 0.99 dB, BELOW the judge's own
2.02 dB noise floor and 2.2-2.8x tighter than the drum's own next stroke (2.19-2.78 dB). It is
the spine for that reason alone.

2. THE CORRECTION I MAKE TO THE SPINE. design-exact fixes its low-band exactness window at 1 s
and reports Fit 1.67 dB on hits cut from the recorded groove as proof the design holds there.
That number is circular: Fit compares the clone against the same window it was cut from. I
measured what that window actually contains (check_elow.py, 23 onset pairs of
ritmo-figura-grabado.wav): gaps are 154/312/625 ms, so a 1 s window spans a MEDIAN of 3 later
onsets and up to 5, and 71.7 % of its sub-200 Hz energy arrives after the next onset — worst
98.5 %. Stored and replayed, that pad plays the next three hits of the groove inside every note.
The 40 ms full-band window has this problem on NO pair at all (0.0 %, every one). So THE design
makes the exactness layer's extent a measurement rather than a constant: R = min(40 ms, 0.75 x
gap), extent = min(1000 ms, gap - 10 ms, tail floor), and below the crossover the partials and
bands take over — which is design-kit's rule arrived at from the other end, and its own
cleanliness census says the same thing about the 40 ms before an onset.

3. THE FIGHT THAT WASN'T ONE. design-exact measured a velocity law worth +0.02 dB and concluded
dynamics are hits to find, not a law to invent; design-kit measured a shrunk law worth
0.1-0.5 dB and made it the headline. Both are right: one anchor (error 8.87 dB) versus four
anchors (2.6-4.6 dB). So the ladder of found strokes is the architecture and the shrunk law is
the interpolator between and just beyond its rungs, with the honest range printed where there
is nothing to interpolate. Plates get a global slope, because a hat defeats the shrunk law by
measurement.

4. WHAT I TOOK FROM THE LOSERS. From design-kit: the cleanliness census (now load-bearing), the
shrunk law, law B for plates, the amber/cyan paint convention, per-pad named outputs, and the
discipline of testing our Rust judge equal to pair.py within 0.05 dB. From design-physical: the
family-labelling stage, kept as a filter on the fit and an editing surface rather than as the
fidelity story — it is the only mechanism that stops model 5's own disease of fitting the room
and the neighbouring toms as the kick, and the only one that can move a tom's (1,1)/(0,1) ratio
by the measured 9-13 dB; plus noise driven by the live modal energy E(t), so damping the drum
damps its hiss and a re-strike on a ringing drum scatters more; plus its runaway census.

CORRECTIONS the builder must not inherit: the spine's flat SNR50 >= 20 dB gate fails on its own
named closed hat (14.9 dB; 3.6 dB whole-hit), so plates are gated separately; its wideband pole
extraction via Durand-Kerner on a degree-24 characteristic polynomial is the route
analysis-assets called unusable, so the wideband path moves to delivery 4 behind an experiment
and D1 uses the narrowband route; and its T[e] tilt operator cites sibilus_split while
specifying IIR band-passes, where that file's own documentation says an IIR crossover cannot be
both a true wire and a clean tilt — so the operator is linear-phase with its latency declared,
or the smear is measured and the choice stated in the ADR.

32 builder-days over D0-D6. That is a round of its own, so I say so: D0-D2 is one feature,
D3 the second, D4-D6 a follow-on round, with D1+D2 merged early so the integrated review runs
after D2. And the honest bottom line: nobody has listened to anything. Every number here is a
measurement, E1 costs under a day, needs no Rust, and decides the round.
