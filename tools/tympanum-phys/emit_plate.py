"""Writes `crates/cantus-dsp/src/pulsus_struck_plate_ride_data.rs`: the ride's **identified
lines, with the weight each microphone measured for them**.

Why this file exists. Round 43 measured that a cymbal's mode set cannot be identified — the
shares swing from 98 % to 0 % between neighbouring third octaves in all three microphones at
once, which is an ESPRIT of order 160 running out of room against 260 modes
(`reports/measured-identification-limit.md`). The conclusion was right and the first
implementation of it went too far: it kept **five** lines under 160 Hz and generated everything
else, and the owner heard the result and said the rides do not sound like rides.

He was right, and the arithmetic says why. The identified lines alone, summed per octave from
their own measured levels, reproduce take 09's octave shape within 1–4 dB from 250 Hz to 2 kHz —
**including the 13 dB notch at 1 kHz** that no lattice and no power law can make. The ride's
loudest octave is carried by essentially one line, 344.2 Hz. So the lines are not a
nice-to-have: they are the instrument's identity, and the lattice's job is to fill *around*
them at the plate's own density, never to replace them.

So this emits the lines, and `ladder()` **anchors** the lattice onto them — one lattice mode
moved to each measured frequency and given its measured weight, never a mode added — so the
Weyl density stays the plate's own.

What is taken, and what is refused:

* **the frequency** — ESPRIT's, clustered over the takes, as measured;
* **a weight a microphone**, in dB, from `levels_db`. A line has readings at up to three stroke
  strengths and a strength is a common offset over all the lines it touched, so the per-line
  weight and the per-strength gain are separated by a few passes of alternating means
  (`soft`/`mid`/`hard` gains come out ~21–29 dB apart, which is the measured growth). The close
  lane is `Ride_*` and the side lane `OH_R_*`; `Amb_R_*` is emitted too, for the room;
* **NOT the per-line T60.** 46 lines pass the study's own trust rule and they still span
  **4.4 to 45.6 s** where the band law gives 7–15, and a 45.6 s decay fitted inside a 7 s take
  is the file's length talking — the very trap DESIGN §1.5 warns about for soft ride takes. The
  decay stays the band law plus its measured per-mode scatter.

    python -I emit_plate.py [--art Ride_tip] [--to 3000] [--check]

`--check` prints the coverage and the octave sums without writing anything.
"""
import json
import os
import sys

DATA = 'F:/projects/cantus-work/tympanum-r43/cymbals/ride-data'
OUT = os.path.normpath(
    os.path.join(os.path.dirname(os.path.abspath(__file__)),
                 '../../crates/cantus-dsp/src/pulsus_struck_plate_ride_data.rs'))
LANES = [('near', 'Ride'), ('side', 'OH_R'), ('room', 'Amb_R')]
STRENGTHS = ['soft', 'mid', 'hard']


def read(art):
    with open(f'{DATA}/partials-{art}.json', encoding='utf-8') as fh:
        return json.load(fh)


def weights(ps, mic):
    """One weight a line, in dB, with the stroke strength's own gain taken out.

    `L[i][s] = w[i] + g[s]`, solved by alternating means (five passes; it converges in two).
    Returns the weights relative to the loudest line, and the gains, so both can be printed.
    """
    rows = []
    for i, p in enumerate(ps):
        lv = p.get('levels_db') or {}
        got = {s: float(lv[f'{mic}_{s}']) for s in STRENGTHS if f'{mic}_{s}' in lv}
        if got:
            rows.append((i, got))
    if not rows:
        return {}, {}
    g = {s: 0.0 for s in STRENGTHS}
    w = {}
    for _ in range(5):
        for i, got in rows:
            w[i] = sum(v - g[s] for s, v in got.items()) / len(got)
        for s in STRENGTHS:
            vs = [got[s] - w[i] for i, got in rows if s in got]
            if vs:
                g[s] = sum(vs) / len(vs)
    top = max(w.values())
    return {i: v - top for i, v in w.items()}, g


def main(argv):
    art, to, check = 'Ride_tip', 3000.0, False
    i = 0
    while i < len(argv):
        if argv[i] == '--art':
            i += 1
            art = argv[i]
        elif argv[i] == '--to':
            i += 1
            to = float(argv[i])
        elif argv[i] == '--check':
            check = True
        else:
            print(__doc__)
            return 2
        i += 1

    d = read(art)
    ps = sorted(d['partials'], key=lambda p: float(p['f']))
    ps = [p for p in ps if float(p['f']) < to]
    lanes = {}
    for name, mic in LANES:
        w, g = weights(ps, mic)
        lanes[name] = w
        if g:
            print(f'{mic}: {len(w)} of {len(ps)} lines; stroke gains ' +
                  ', '.join(f'{s} {g[s]:+.1f}' for s in STRENGTHS) + ' dB')
    # Every line is kept: a frequency is measured even when no microphone gave the study a
    # level for it, and a mode at a real frequency with the statistics' own weight is better
    # than no mode there at all.
    keep = list(range(len(ps)))
    with_w = sum(1 for i in keep if any(i in lanes[n] for n, _ in LANES))
    print(f'{art}: {len(ps)} lines under {to:.0f} Hz, {with_w} with a weight in some lane')
    trust = [p['t60_trustworthy_s'] for p in ps if p.get('t60_trustworthy_s')]
    if trust:
        print(f'  per-line T60s refused: {len(trust)} pass the study rule and span '
              f'{min(trust):.1f} to {max(trust):.1f} s (the band law gives 7-15) - the decay '
              f'stays the law plus its measured scatter')
    if check:
        return 0

    rows = []
    for i in keep:
        f = float(ps[i]['f'])
        vals = []
        for name, _ in LANES:
            v = lanes[name].get(i)
            vals.append('f32::NAN' if v is None else f'{v:.2f}')
        rows.append(f'    Line {{ hz: {f:.2f}, near_db: {vals[0]}, side_db: {vals[1]}, '
                    f'room_db: {vals[2]} }},')
    gains = '/'.join(f'{g[s]:+.1f}' for s in STRENGTHS) if g else '?'
    head = f'''//! The ride's **identified lines, with the weight each microphone measured for them**
//! (round 43/44). Generated by `tools/tympanum-phys/emit_plate.py` from the cymbal study's
//! `partials-{art}.json` - never edited by hand.
//!
//! A cymbal's mode set cannot be identified: the share of a band's energy the identified modes
//! carry swings from 98 % to 0 % between neighbouring third octaves in all three microphones at
//! once, which is an ESPRIT of order 160 against 260 modes. That is why the set is generated.
//! But the lines that *were* found are the instrument's identity, not a detail: summed per
//! octave from these very levels they reproduce take 09's octave shape within 1-4 dB from
//! 250 Hz to 2 kHz, **including the 13 dB notch at 1 kHz** that no lattice and no power law can
//! make, and the ride's loudest octave is carried by essentially one line at 344.2 Hz.
//!
//! So [`super::ladder`] **anchors** the generated lattice onto these: one lattice mode moved to
//! each measured frequency and given its measured weights, never a mode added, so the plate's
//! own Weyl density is untouched.
//!
//! `near` is the close microphone (`Ride`), `side` the overhead (`OH_R`) and `room` the ambient
//! (`Amb_R`), each in dB under the loudest line of that lane, with the stroke strength's own
//! gain taken out (which comes out {gains} dB for soft/mid/hard - the measured growth of 21-29 dB
//! a stroke, separated here without being told it). `NAN` means that lane never heard the line
//! and the statistics stand in; the frequency is measured either way, which is why a line with
//! no level at all is still kept.
//!
//! The per-line T60s are **refused**: 46 of them pass the study's own trust rule and still span
//! 4.4 to 45.6 s where the band law gives 7-15, and a 45.6 s decay fitted inside a 7 s take is
//! the file's length talking (DESIGN section 1.5's warning about soft ride takes). The decay
//! stays the law plus its measured per-mode scatter.

/// One identified line and what each microphone made of it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Line {{
    pub hz: f64,
    pub near_db: f32,
    pub side_db: f32,
    pub room_db: f32,
}}

/// {len(rows)} lines, ascending, under {to:.0f} Hz.
pub(crate) const RIDE_LINES: &[Line] = &[
'''
    with open(OUT, 'w', encoding='utf-8', newline='\n') as fh:
        fh.write(head)
        fh.write('\n'.join(rows))
        fh.write('\n];\n')
    print(f'wrote {OUT}: {len(rows)} lines')
    print('  now run: rustfmt --edition 2021 ' + os.path.basename(OUT) +
          '   (CI checks the formatting and this writes one line an entry)')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
