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
* **the per-line T60**, from `tracked-<art>.json` — the median over up to 20 rows (fourteen
  takes x three microphones), keeping only the rows whose fit saw at least **10 dB** of fall with
  an rms under 5 dB and landed in 0.3-40 s, and only for lines with **five** such rows.

  This reverses an earlier refusal, and the refusal was made the wrong way: the aggregate spread
  of the trusted T60s is 4.4 to 45.6 s, which looks like noise, but **per line** they are
  consistent across all fourteen takes and all three microphones, and the wild values all belong
  to one line (96.53 Hz, whose rows read 29 to 353 s because a partial that never falls over the
  window has no decay to fit). Judging a population when the question is about each line is how
  that was missed.

  What the per-line data then says is the round's biggest finding so far: **a cymbal's per-mode
  decay is not a smooth function of frequency.** It goes by families that interleave - 251-362 Hz
  dies in 3.6-5.7 s, 404-465 rings 10.8-12.2, 690-792 rings **18.6-22.1**, 1 651-1 708 dies in
  9.6-10.0, 2 390-2 619 rings 11.3-12.9 - and a refit of `1/T60 = a + b f^c` over the 70 measured
  lines **degenerates to a constant** (rms 3.09 dB against the band law's 3.20). There is no
  `sigma(f)`. So the band law stays only for the modes no line reached, and every measured line
  carries its own decay.

  The band law is not thereby wrong: it describes a *band's* envelope, which on a real plate is
  fed by its neighbours, and DESIGN §1.5 says so outright - "on a linear bank band-T30 equals
  per-mode T60; on a real plate it does not". `tail.py` measures 13.93 s for the band at 710 Hz
  where the lines there ring 18.6-22.1 s; both are right about different things.

    python -I emit_plate.py [--art Ride_tip] [--to 3000] [--check]

`--check` prints the coverage and the octave sums without writing anything.
"""
import json
import os
import sys

DATA = 'F:/projects/cantus-work/tympanum-r43/cymbals/ride-data'
# A decay row is believed when its fit saw a real fall, fitted it well, and landed in a range a
# plate can have. A line is believed when five such rows agree.
T60_MIN_FALL_DB = 10.0
T60_MAX_RMS_DB = 5.0
T60_RANGE = (0.3, 40.0)
T60_MIN_ROWS = 5
OUT = os.path.normpath(
    os.path.join(os.path.dirname(os.path.abspath(__file__)),
                 '../../crates/cantus-dsp/src/pulsus_struck_plate_ride_data.rs'))
LANES = [('near', 'Ride'), ('side', 'OH_R'), ('room', 'Amb_R')]
STRENGTHS = ['soft', 'mid', 'hard']


def read(art):
    with open(f'{DATA}/partials-{art}.json', encoding='utf-8') as fh:
        return json.load(fh)


def decays(art, lines):
    """One T60 a line, in seconds, from the tracked envelopes - or None where none is believed.

    The median over every take and microphone that passed, which is what makes it robust: the
    same line reads 1.7 to 10.6 s across fourteen takes and its median is steady.
    """
    try:
        with open(f'{DATA}/tracked-{art}.json', encoding='utf-8') as fh:
            tr = json.load(fh)
    except OSError:
        print(f'  no tracked-{art}.json: every line keeps the band law')
        return {}
    per = {}
    for k, v in tr['rows'].items():
        f = float(k.split('|')[0])
        t60, span, rms = v.get('t60_s'), v.get('fit_span_s'), v.get('fit_rms_db')
        if not t60 or not span or rms is None or t60 <= 0:
            continue
        if 60.0 * span / t60 < T60_MIN_FALL_DB or rms > T60_MAX_RMS_DB:
            continue
        if not (T60_RANGE[0] < t60 < T60_RANGE[1]):
            continue
        per.setdefault(round(f, 2), []).append(t60)
    out = {}
    for i, p in enumerate(lines):
        v = per.get(round(float(p['f']), 2), [])
        if len(v) >= T60_MIN_ROWS:
            out[i] = float(sorted(v)[len(v) // 2])
    print(f'  per-line T60: {len(out)} of {len(lines)} lines, from {sum(len(v) for v in per.values())} '
          f'believed rows of {len(tr["rows"])}')
    return out


def decay_curve(t60, lines):
    """The measured per-mode decay as a curve: half-octave medians of the per-line T60s.

    The lines reach only a fraction of the modes, so the lattice needs a curve, and this is the
    only one measured **per mode**. It is deliberately a median and not a fit: a power law over
    the 70 measured lines degenerates to a constant, because the decay goes by families that
    interleave in frequency.
    """
    import math
    bins = {}
    for i, v in t60.items():
        f = float(lines[i]['f'])
        b = math.floor(math.log2(f / 63.0) * 2)
        bins.setdefault(b, []).append((f, v))
    out = []
    for b in sorted(bins):
        xs = sorted(v for _, v in bins[b])
        # The lines' own geometric mean, never the bin's centre: this ride's lowest measured line
        # sits at 251.14 Hz in a bin centred on 212, and a curve read at 212 Hz claims something
        # about a region the plate has nothing in.
        fbar = math.exp(sum(math.log(f) for f, _ in bins[b]) / len(bins[b]))
        out.append((fbar, xs[len(xs) // 2], len(xs)))
    return out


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
    t60 = decays(art, ps)
    curve = decay_curve(t60, ps)
    print('  decay curve: ' + ', '.join(f'{f:.0f} Hz {v:.1f} s' for f, v, _ in curve))
    keep = list(range(len(ps)))
    with_w = sum(1 for i in keep if any(i in lanes[n] for n, _ in LANES))
    print(f'{art}: {len(ps)} lines under {to:.0f} Hz, {with_w} with a weight in some lane')
    if check:
        return 0

    rows = []
    for i in keep:
        f = float(ps[i]['f'])
        vals = []
        for name, _ in LANES:
            v = lanes[name].get(i)
            vals.append('f32::NAN' if v is None else f'{v:.2f}')
        t = t60.get(i)
        rows.append(f'    Line {{ hz: {f:.2f}, t60: '
                    f'{"f32::NAN" if t is None else f"{t:.3f}"}, near_db: {vals[0]}, '
                    f'side_db: {vals[1]}, room_db: {vals[2]} }},')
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
//! `t60` is the line's **own measured decay**, the median over up to twenty rows (fourteen takes
//! x three microphones) whose fit saw 10 dB of fall at an rms under 5 dB, kept only where five
//! rows agree; `NAN` leaves the band law plus its measured scatter in charge.
//!
//! And what those decays say is that **a cymbal's per-mode decay is not a smooth function of
//! frequency**: it goes by families that interleave - 251-362 Hz dies in 3.6-5.7 s, 404-465 rings
//! 10.8-12.2, 690-792 rings 18.6-22.1, 1 651-1 708 dies in 9.6-10.0 - and a refit of
//! `1/T60 = a + b f^c` over the 70 measured lines degenerates to a constant. There is no
//! `sigma(f)`. The band law is not wrong, it answers a different question: a band's envelope on a
//! real plate is fed by its neighbours (DESIGN section 1.5: "on a linear bank band-T30 equals
//! per-mode T60; on a real plate it does not"), and `tail.py` reads 13.93 s for the band at
//! 710 Hz where the lines there ring 18.6-22.1.

/// One identified line and what each microphone made of it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Line {{
    pub hz: f64,
    /// Its own measured decay, seconds, or `NAN` to leave the band law in charge.
    pub t60: f32,
    pub near_db: f32,
    pub side_db: f32,
    pub room_db: f32,
}}

/// {len(rows)} lines, ascending, under {to:.0f} Hz.
pub(crate) const RIDE_LINES: &[Line] = &[
'''
    tail = ['''

/// The **measured per-mode decay**, as half-octave medians of the lines' own T60s: the only
/// curve in this model measured a mode at a time. `Spec::t60` reads it on log frequency, holds
/// its first value below its start, and hands over to the band law above its end.
///
/// It is a median and not a fit on purpose. A refit of `1/T60 = a + b f^c` over the 70 measured
/// lines **degenerates to a constant** (rms 3.09 dB against the band law's 3.20): the decay goes
/// by families that interleave in frequency, so no `sigma(f)` describes it and the best a curve
/// can say is what a neighbourhood does, with the per-mode scatter around it.
///
/// Against the band law it is the same within 20 % from 424 Hz up and **four times shorter**
/// below 350 Hz, which is where this ride's loudest partial lives. The band law is not wrong
/// about bands - a band's envelope on a real plate is fed by its neighbours - it is wrong about
/// modes, exactly as DESIGN section 1.5 predicted.
pub(crate) const RIDE_DECAY: &[(f64, f32)] = &[''']
    for f, v, n in curve:
        tail.append(f'    ({f:.1f}, {v:.2f}),   // {n} line(s)')
    tail.append('];')
    with open(OUT, 'w', encoding='utf-8', newline='\n') as fh:
        fh.write(head)
        fh.write('\n'.join(rows))
        fh.write('\n];\n')
        fh.write('\n'.join(tail) + '\n')
    print(f'wrote {OUT}: {len(rows)} lines, {len(curve)} decay-curve points')
    print('  now run: rustfmt --edition 2021 ' + os.path.basename(OUT) +
          '   (CI checks the formatting and this writes one line an entry)')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
