# Vestigium — cloning a recorded drum into a playable instrument

The owner asked, on 2026-11-28, for "un plugin como el drumkit clone": a unit that takes a drum
out of a recording and gives it back as something you can play and edit. The nearest product is
Rare DSP's **Drumclone** — a free VST3 beta, still v0.6.2 from November 2024, one model (a
kick), soft spectral masks around a hand-placed pair of markers, resynthesis with sine and
band-passed noise oscillators, one sample out, no MIDI, no velocity, no grouping, no kit. The
name "drumkit clone" is a wish it does not attempt.

This folder holds the study and the design that answer the wish, made by a workflow of nine
agents in one evening (five readers, three independent designs from different angles, one judge
who scored them and wrote the synthesis).

| | |
|---|---|
| `DESIGN.md` | **the design** — the user's flow, the analysis, the synthesis model, the data model, the face, the tests first, the files, six deliveries, nineteen risks, nine experiments. Written for the builder: it should need nothing else. |
| `BRIEF.md` | the builder's brief for the contract commit and the first two deliveries (types, signatures, owners, thresholds, the order of work). |
| `reports/` | the nine agents' own reports: the products, the signal processing, how an instrument is added to Cantus, what analysis Cantus already has, **why models 5 and 6 of Tympanum failed at this very thing**, the three designs and the judge. |

## The three numbers the design rests on

| | measured |
|---|---|
| **A drum against its own next stroke**, gain-matched, 0–3 dB apart — the floor any clone must beat | kick **2.78**, snare **2.19**, tom 1 **2.70**, closed hi-hat **6.15 dB** mean per cell |
| **A free parametric fit** of a hit (the rung Tympanum's measured models stood on, and the owner rejected twice) | **4.37 dB** — *worse than a different stroke of the same drum* |
| **The same model with the strike kept verbatim** (40 ms at full rate plus the low band to the next onset, 6.3 kB) | **0.99 dB**, 28.6 dB signal-to-noise over 50 ms, the attack bit-exact |

The second line is why this is not another round of the same mistake: round 40 proved it from
the other side, when a magnitude-only resynthesis with *zero* fitting error under an oracle was
still told apart 16 times out of 16 on a snare. A clone has to be two to three times closer to
its source than the drum is to itself, and the only rung that reaches it keeps the strike.

## What was decided, and by whom

Decided here, by the excellence bar the owner delegated on 2026-11-22:

- **The name is Vestigium** — *the trace a real thing left*: it names what a recording is, the
  stored exactness layer *is* the vestigium, and a vestige is partial by definition, which is
  what the unit returns and what every number on its face admits. `Calco` is the two-syllable
  fallback if the owner prefers it (its risk: Spanish *calco* can read as "a slavish copy").
- **E1 runs before a line of Rust**, and it decides the architecture (below).
- **The scope is split**: D0–D2 (twelve days: the contract, one hit cloned exactly, the strength
  ladder) is one feature of a round, D3 (the whole kit and the performance) the second, D4–D6 a
  follow-on round — because rounds stay small here and the cross-feature bugs are the worst.
- **What the unit says about rights** is the strongest position the measurements earn: the
  source is **named with its SHA-256** in every project and in every exported model, its audio
  is never copied in, and *Exactness 0 %* is offered as the mode that holds no sample of the
  source at all, with its measured cost printed beside it (4.37 against 0.99 dB). Nobody in
  this field occupies that position: Rare DSP, Ableton, Steinberg, Acon and Pitch Innovations
  say nothing, and `raredsp.com/terms` is a 404. Six sentences in both languages; the owner may
  soften or sharpen the wording.
- **A clone's parameter file is content, not code** (the gap between ADR 0030 and ADR 0047 that
  one of the designs found): a user's own pack, `LicenseRef-user`, never redistributed and
  never credited as a content pack. The ADR must say so before the *Save as a kit…* button
  exists.
- **The tilt operator is linear-phase** (255 taps a band, 2.6 ms declared, nothing at defaults),
  with the half-day experiment that may reverse it named in the design; whichever is taken is
  stated in the ADR as chosen, not overlooked.
- **`pulsus_struck_uneven::eigen` may become `pub`** when the clone unit asks for it: it is a
  deterministic symmetric eigensolver of arithmetic and square roots only, it moves no render
  and no golden hash, and it takes the SVD off the critical path. The request belongs in the
  contract commit — asked, not taken — and this line is the Tympanum builder's answer: yes.

Left to the owner: whether he likes the name, and how hard the rights sentences should read.

## E1, the experiment that decides it

All three designs made the same thing their first risk, independently: **nobody has heard any
of this.** So the first step is not code but a blind test — the four rungs of the exactness
ladder (a free fit; the first 20 ms kept; 40 ms plus the low band to the next onset; the same
with a flat one-second window) on eight single strokes and six hits cut out of a groove, judged
first and then put in front of the owner's ear, sixteen trials. It costs under a day and needs
no Rust. If he cannot tell the recommended rung from the recording, the first delivery is a
formality; if he still can, the budget moves to a longer kept span (96 bytes a millisecond,
linear and known) before any face is drawn.

The other eight experiments are in `DESIGN.md` §10, in the order to run them.
