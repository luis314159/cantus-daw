# A real piano's dynamic law, measured (round 44)

*The owner asked for the measurement named at the end of `chorda-dynamic-law-2.md`: a real piano
across its true dynamic range, at a single point, against what the engine makes of a layered
library over the same range. This is it. It corrects that document's control table, which was
wrong, and it changes what the finding is about.*

Everything here is one measurement, used on every side so the sides are comparable: a window of a
note, its energy under 2 kHz and its energy between 2 and 12 kHz, in dB. The **law** is the slope
of the second against the first across a dynamic ladder — 1.0 an instrument that only gets louder,
above 1 one that opens up as well. It is round 43's drum measure (`tools/tympanum-phys/nonlinear.py`,
`docs/MODELLING.md` M37) asked of a piano, and it runs from
[`tools/chorda-voicing/piano_law.py`](../../tools/chorda-voicing/piano_law.py).

## What a real piano does

Three readings of two real grands, each at a fixed pair of microphones, unnormalised, sixteen
velocity layers a note, every rung at the level it was recorded at. The first 400 ms:

| 0–400 ms | | C2 | C3 | C4 | C5 |
|---|---|---|---|---|---|
| **bitKlavier, piano bar** | loudness span | +20.6 | +25.0 | +25.2 | +27.2 |
| | the 2–12 kHz band's span | +56.6 | +57.1 | +61.0 | +50.6 |
| | **the law** | **3.01** | **2.68** | **2.63** | **1.90** |
| **bitKlavier, stage ORTF** | loudness span | +21.3 | +26.6 | +25.1 | +23.5 |
| | the 2–12 kHz band's span | +53.9 | +54.9 | +60.1 | +54.3 |
| | **the law** | **2.78** | **2.44** | **2.62** | **2.34** |
| **Salamander, own files** | loudness span | +22.1 | +17.1 | +17.8 | +21.6 |
| | the 2–12 kHz band's span | +62.9 | +53.8 | +52.5 | +47.9 |
| | **the law** | **3.25** | **3.39** | **3.08** | **2.12** |

Two different instruments, two different rooms, two different engineers, and one law: **2.4 to 3.4
from C2 to C4, flattening to 1.9–2.3 by C5**, with `r` between 0.98 and 1.00 and the regression
agreeing with its own endpoints to within 0.3. A real piano does not get louder; it gets louder
**and** opens up, by about two decibels of top for every decibel of body.

One note at a point spans **+17 to +27 dB** of loudness from its softest layer to its hardest.
This is worth saying because the number quoted for a piano is usually near 40 dB: that figure is
the *instrument's*, the softest note's pp against the loudest note's ff, which is how it is
defined (Meyer's method, and the 2018 JASA study built on his recordings). One note is not the
keyboard. Across C2–C5 these libraries' own rungs run from 30 to 63 dB, which is the 33 dB that
produces a ~40 dB figure over 88 keys, and the per-note span inside it stays about 25 dB. It is
also what the action allows: hammer velocities measured from about 1 m/s at *piano* to about 5 m/s
at *forte* (Askenfelt and Jansson, via Goebl), and string energy going as the square of that, come
to roughly 25 dB over a pp-to-ff reach.

**The window control does not work here, and something else has to.** On a drum the law collapses
once the head stops being deflected, and that collapse is what tells a strike nonlinearity from a
compressor in the recording chain (`nonlinear.py`, M37). A piano's law does not collapse — at C4
bitKlavier reads 2.51, 2.63, 2.67, 2.53 over 0–20, 20–60, 60–150 and 150–400 ms — and it should
not: the hammer sets each partial's amplitude at the strike and the note then decays, so the
later windows inherit the ratio the strike made. A compressor would look exactly the same. What
stands in for the window here is the **second instrument**: two grands, two rooms, two engineers,
two editorial processes, agreeing to within 0.3 of a slope unit. A compression ratio would have to
have been the same in both chains. (bitKlavier states that its layers were each gain-adjusted by
under 2 dB to divide the range evenly, which is itself a mild hand compression of the ladder and
would *raise* a slope; Salamander's readme claims no such step, and the two still agree.)

**The law above is a lower bound, and the check says why.** Follow one soft layer's own high band
out in time and it stops falling: bitKlavier's C4v1 reads −67, −64, −61, −59, −59 dB at 0–20,
60–150, 400–900, 1500–2500 and 3000–4000 ms, while its C4v16 reads −4, −2, −11, −25, −38 and is
still falling at four seconds. The soft rungs' top end is the file's floor at about −59 to −62 dB,
not the piano's. A floor reads *higher* than the signal under it, so it shortens the measured high
span and flattens the measured law. The real piano is at least this steep.

## What the engine makes of the same library

The sweep at `CHORDA_LAB/eng44` (25 keys every minor third, 14 velocities, one strike every two
seconds), the Salamander played through Chorda's engine as a user plays it:

| 0–400 ms | C2 | C3 | C4 | C5 |
|---|---|---|---|---|
| its own files, v1→v16 | 3.25 | 3.39 | 3.08 | 2.12 |
| **through the engine, as rendered** | **2.39** | **2.29** | **2.14** | **1.53** |
| through the engine, `amp_veltrack` taken back out | 3.64 | 3.48 | 3.04 | 1.91 |

**One thing flattens it, and nothing else does.** Salamander's own sfz carries
`<group> amp_veltrack=73`, and Exemplar applies SFZ 1's formula for it —
`vg = 1 + t·(v² − 1)`, `crates/cantus-dsp/src/exemplar_trigger.rs:284` — which is **10.8 dB of
gain, flat in frequency**, laid over the layer the velocity already chose. Measured: over the same
layers the files' loudness ladder spans about 13 dB and the engine's spans about 24 dB, and the
difference is 10.3 to 10.9 dB at all four notes. Take that gain back out of both bands and the law
comes back to the files' own within 0.1–0.4. The layer switching is exact, the recordings are
untouched, the path invents nothing: the engine is doing what the file asks, correctly.

So the earlier document's reading was right that ten decibels of the rendered range carry no
brightness, and wrong about whose they are and how big the range is. They are not Cantus's
velocity curve; they are an opcode in a third-party library, honoured to spec. Our own piano packs
already ask for none of it — `crates/cantus-content/src/pianobuild.rs:253` writes
`amp_veltrack=0`, so a Cantus-built bitKlavier plays its layers at their own levels.

## What this says about Chorda, which is the part that matters

| 0–400 ms | C2 | C3 | C4 | C5 | C6 |
|---|---|---|---|---|---|
| a real piano (the three readings) | 2.78–3.25 | 2.44–3.39 | 2.62–3.08 | 1.90–2.34 | 1.57–2.67 |
| the Salamander through the engine | 2.39 | 2.29 | 2.14 | 1.53 | 1.97 |
| **Chorda model 2** | **2.21** | **2.10** | **1.87** | **1.96** | **1.59** |

Chorda sits within 0.2 of the reference it is judged against at every note, and both sit **0.6 to
1.2 under a real piano from C2 to C4**. At C5 and C6 Chorda is **inside** the range the three
readings give.

**And that is exactly where round 40 was looking.** The velocity sweep this is measured with ran
**C5 to C8** until two days ago — it was built in round 40 for the treble's level curve, and
candidate 16's dynamics were tuned against it. The instrument is right in the register the old
sweep covered and wrong in the two and a half octaves it did not. Nothing was done carelessly;
the measurement simply never reached the bass or the middle. (`felt_soft` is from that round and
its default region is keys 55–79, which is the same story: the middle upward.)

For the record, the whole keyboard as the two grands read it, their own files (the fixed 2 kHz
split stops meaning anything from C7, where the fundamental is already above it — at C7 and C8
these libraries read a *positive* balance, more energy over the split than under, which is the
split's artefact and not a bright piano; above C6 it has to follow the note):

| their own files | C1 | C2 | C3 | C4 | C5 | C6 |
|---|---|---|---|---|---|---|
| bitKlavier, piano bar | 2.89 | 3.01 | 2.68 | 2.63 | 1.90 | 1.70 |
| bitKlavier, stage ORTF | 2.77 | 2.78 | 2.44 | 2.62 | 2.34 | 1.57 |
| Salamander | 4.27 | 3.25 | 3.39 | 3.08 | 2.12 | 2.67 |

A piano's law is **steepest at the bottom and flattens upward** — which is what a hammer striking
a long, heavy, many-partialled string does against a short light one. Salamander reads steeper
throughout: its microphones are an AB pair 12 cm over the strings, bitKlavier's a pair 2 m away
and parallel to the lid, so Salamander hears more of the hammer. That is a difference of 0.4–0.7
between two honest recordings of the same quantity, and it is the width any target drawn from them
has to carry.

In plain terms, at C4: over its velocity range Chorda's balance between top and body opens by
**23.7 dB**, where the same piano's own layers open by **34.8** — and the real figure is larger
still, because of the floor. About **eleven decibels of contrast between a pp and an ff** are
missing. That is not a subtlety; it is the difference between a soft note that is too bright and a
hard note that does not blaze.

**And no listening test we have could have found it.** Chorda and its sampled reference go through
the same path, so the reference carries the same 10.8 dB and is diluted the same way; an ABX
between them is blind to this by construction. Every Chorda judgement since round 37 has compared
a model with a reference. This compares the reference with the world.

## Two traps this measurement walked into, both my own

**The sweep's softest rung is the previous stroke.** The sweep strikes every two seconds and holds
1.5 s, and a piano rings far longer, so each key's first rung sits inside the previous key's
hardest stroke. Measured rung by rung: at velocity 20 the high band is 4 to 27 dB **under** the
tail that precedes it, while every other rung clears its tail by 26 dB or more. Velocity 20 is the
tail and not the note, and leaving it in is what produced the earlier document's 27.8 dB span and
its 1.52–2.00 slopes. The check is `piano_law.py tails`; the rung is excluded by name, with the
reason, rather than quietly.

**The control table in `chorda-dynamic-law-2.md` is withdrawn.** It read the balance as shifting
+2.6 dB through the engine against +2.5 dB in the files, over a 27.8 dB span against 17.2. Those
numbers cannot be the bands this measurement defines: at C4 the engine's softest measurable rung
has its high band **52 dB** below its low band, not 6, and the balance opens by 31 dB, not 2.6. I
cannot reconstruct which quantity was printed — it was computed inline and not kept — and that is
itself the lesson. A table that decides a finding goes in a script that is committed, or it does
not go in a document. (`docs/MODELLING.md` M32's shape, one step further out: measure from the
samples, with the code that did it kept.)

## Can the model get there? The sweep, and what refused

Nine renders through `probes/c16/law.sh`, candidate 16 plus one or two knobs, everything else
untouched. Fitted law at 0–400 ms:

| | C2 | C3 | C4 | C5 | the loudness span at C4 |
|---|---|---|---|---|---|
| a real piano | 2.78–3.25 | 2.44–3.39 | 2.62–3.08 | 1.90–2.34 | +25.1, +25.2 (bitKlavier) |
| **base** (candidate 16) | 2.20 | 2.01 | 1.80 | 1.97 | +27.1 |
| `felt_p=0.3` | 2.01 | 2.38 | 1.89 | 2.14 | +31.8 |
| `felt_p=0.6` | 1.27 | 1.49 | 1.53 | 1.55 | +36.6 |
| `felt_p=0.9` | 0.86 | 1.25 | 1.03 | 0.89 | +41.0 |
| `knock=0,landing=0,blow=0` | 2.20 | 2.01 | 1.79 | 1.96 | +27.1 |
| `felt_soft=0.5` | 2.45 | 2.39 | 2.00 | 2.18 | +28.7 |
| `felt_soft=0.2` | 2.66 | 2.72 | 2.11 | 2.38 | +31.5 |
| `felt_soft=0.1` | 2.73 | 2.90 | 2.12 | 2.28 | +33.9 |
| **`felt_soft=0.2, vmin=1.9`** | **2.87** | **2.83** | **2.21** | **2.48** | **+24.8** |

**The felt's exponent is the wrong knob, and it says so loudly.** `felt_p` is the obvious suspect —
it moves `p` in Stulov's `F = K·u^p`, which is the hammer's whole nonlinearity — and raising it
makes the law *worse at every note*, down to 0.86 at C2 by +0.9, while the loudness span swells
from +27 to +41 dB at C4 and to +55 at C5. A stiffer exponent multiplies the force a hard stroke
makes far more than it changes the colour of a soft one: it is mostly a gain, and a stage that can
only scale cannot fix a split (M36). Refuted, with a number.

**The action's noises contribute nothing.** With the key knock, the damper landing and the blow all
at zero the law is unchanged to 0.01 at every note. The knock's modes sit at 72 and 185 Hz and its
noise is high-passed twice, so it has no business in the 2–12 kHz band and measurably has none. A
suspect removed (M29: a column that does not move).

**`felt_soft` is the right knob, and it ships off.** It softens the felt for soft and mezzo strikes
alone, fading to none by velocity 115, and the measurement shows it doing exactly that: the
balance at the hardest stroke is **unchanged to a tenth of a decibel** at every value, while the
balance at the softest falls 9 to 13 dB. It is a surgical knob for precisely this defect, it has
been in the voicing since round 40, and its default is 1.0. It saturates between 0.2 and 0.1 — C4
stops moving at 2.11 while the loudness span keeps growing — so 0.2 is the practical value.

**And the span it widens is recoverable.** Softening the pp makes the pp quieter, so the ladder
grows to +31.5 dB at C4 where a real piano's is +25.2. `vmin` raises the slowest hammer, which is
loudness without colour — the mirror image of `amp_veltrack`. At 1.9 the span comes back to
**+24.8 dB at C4, within half a decibel of bitKlavier's own**, and the law goes up again rather
than down, because the ladder shortened while the colour stayed.

The two together bring the law **inside the real pianos' range at C2, C3 and C5** (C5 slightly
over) and to within 0.4 at C4. In the view that a musician can check — brightness at a matched
loudness, C4, reading down from each source's own ff:

| C4 | ff | −5 | −10 | −15 | −20 dB |
|---|---|---|---|---|---|
| the three real pianos | −15.9…−20.2 | −22.5…−27.9 | −30.3…−39.3 | −38.1…−52.2 | −49.0…−54.5 |
| base | −18.7 | −23.0 | −27.6 | −30.8 | −34.8 |
| **`felt_soft=0.2, vmin=1.9`** | **−18.7** | **−27.5** | **−38.3** | **−43.4** | **−43.8** |

Base is 13 to 18 dB too bright at −20 dB. The candidate is **inside the three pianos' spread at ff,
−5, −10 and −15**, and 5 to 11 dB short only at the very softest end.

**What this is not.** It is two knobs moved to see whether the model can answer, and it answers.
It is not a voicing: nothing here has been through the lab's tuning gate, its two analyses, its
scores or an ABX, and both knobs touch things beyond this measurement — a quieter pp is a
playability change, and `vmin` moves the softest note a player can get. The listening page
(`CANTUS_WORK/listen/r44-pp/escuchar.html`, written by
[`tools/chorda-voicing/pp_page.py`](../../tools/chorda-voicing/pp_page.py)) puts the same note at
four dynamics, every clip at one loudness, so the colour is all that is left to hear: three real
grands, Chorda as it ships, and the two candidates. The owner's ear decides whether any of it is
worth a round-44 item.

## What is still owed

1. **C4 is 0.4 short and saturated.** Neither knob reaches it. Its high band grows +51.7 dB where
   bitKlavier's grows +61.0, and the register shaping (`felt_bass` 3.63, `felt_treble` 0.83,
   `felt_upper` 0.42) is where that difference would have to come from.
2. **The measuring stick should not carry the opcode.** When Chorda is judged against the
   Salamander, the reference ought to be the piano, not the piano plus 10.8 dB of flat gain —
   render the reference for *judging* with `amp_veltrack=0`, which is what our own packs already
   write, while the pack a user loads keeps honouring its own sfz. That is a change to the lab,
   not to the product.
3. **Above C6 the fixed split has to follow the note**, and the law there has not been measured
   with one that does. Round 40's treble work used a note-following split for its own reasons; the
   two are not comparable and must not be put in one table.
