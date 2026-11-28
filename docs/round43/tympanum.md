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

## Where it stands

See the end of this file's git history; the next steps are the beater stage (`fit_beater.py`),
the front microphone's highs, then the Rust voice with its tests first.
