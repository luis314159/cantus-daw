"""**A real piano's dynamic law, and what the engine makes of a layered library** (round 44).

One measurement, used on every side so the sides are comparable: a window of a note, its energy
under 2 kHz and its energy between 2 and 12 kHz, in dB. The **law** is how the second grows with
the first across a dynamic ladder - 1.0 an instrument that only gets louder, above 1 one that
opens up as well. It is the measure round 43 used on the drums (`tools/tympanum-phys/nonlinear.py`,
`docs/MODELLING.md` M37), asked here of a piano.

    python -I piano_law.py real      the libraries' own files: a real piano, one mic, 16 layers
    python -I piano_law.py engine    the renders: the same library and Chorda through the engine
    python -I piano_law.py tails     whether the sweep's rungs are clean (they are not, one is)
    python -I piano_law.py floor     whether a soft rung's high band is the piano or the file

`engine` takes `--lab <dir>` (the renders' folder) and `--src a,b,...` (which renders to read,
by their tag: `probes/c16/law.sh` uses it to read a candidate's own sweep). Both `real` and
`engine` take `--notes C1,C2,...` (the default is the bass and the middle, C2 to C5, where the
law lives; the libraries hold C1 to C8 and the sweep every minor third).

Why every column is printed and not a slope alone (M28, M30): a regression disagreeing with its
own endpoints is a finding, and a span is what makes two laws comparable or not. The columns are
the ladder's own loudness span, the high band's span, the balance (high less low) at the softest
and the hardest rung, the slope between those two rungs, and the slope regressed over every rung
with its correlation.

**The sources.** Two grands, each a real piano at a fixed pair of microphones, unnormalised, with
sixteen velocity layers a note: the bitKlavier Grand (Princeton, CC BY 4.0) at two microphone
images of one session, and the Salamander Grand (Yamaha C5, CC BY 3.0). They are each other's
control: a law that is the piano's must agree between two instruments recorded by different
people, and one that disagrees belongs to a recording chain. What the libraries say about
themselves and this measurement must carry: bitKlavier's layers were each gain-adjusted by under
2 dB to divide the range evenly and were denoised; Salamander's sfz asks for `amp_veltrack=73`,
which is a flat gain the engine applies on top of the layer it chooses.

**The engine's side** reads the velocity sweep of `cargo run -p cantus-ui --example chorda_kit`
(`CHORDA_LAB/eng44/wav/<src>/vsweep.wav`, or `--lab <dir>`): 25 keys every minor third at 14
velocities, one strike every two seconds. `engine` prints the Salamander twice - as rendered, and
with `amp_veltrack`'s own gain taken back out of both bands - because that gain is flat in
frequency, so if it is what flattens the law the law must come back when it goes.
"""
import glob
import os
import re
import sys

import numpy as np

# `python -I` does not put a script's own folder on the path (the lab's convention, as in
# `preview.py`).
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__))]
import labpaths                                                             # noqa: E402

sys.path.insert(0, os.path.join(labpaths.REPO, 'tools', 'tympanum-phys'))
import nonlinear                                                            # noqa: E402

sys.path.insert(0, os.path.join(labpaths.REPO, 'tools', 'sound-refs'))
import cantus_paths                                                         # noqa: E402

PIANOS = 'piano/content'
LIBS = [
    ('bitKlavier, piano bar', 'bitklavier-grand-piano-bar'),
    ('bitKlavier, stage ORTF', 'bitklavier-grand-stage-lid-ortf'),
    ('Salamander, own files', 'salamander-grand-piano/samples'),
]
NOTES = ['C2', 'C3', 'C4', 'C5']
KEY_OF = {'C1': 24, 'C2': 36, 'C3': 48, 'C4': 60, 'C5': 72, 'C6': 84, 'C7': 96,
          'C8': 108}
WINS = [(0, 20), (20, 60), (60, 150), (150, 400), (0, 400)]
SPLIT, TOP = 2000.0, 12000.0

# `crates/cantus-ui/examples/chorda_kit/phrases.rs`: SWEEP_KEYS, SWEEP_VELS and one strike
# every two seconds held 1.5 s.
SWEEP_KEYS = [36, 39, 42, 45, 48, 51, 54, 57, 60, 63, 66, 69, 72, 75, 78, 81, 84, 87, 90, 93, 96,
              99, 102, 105, 108]
SWEEP_VELS = [20, 30, 40, 50, 60, 70, 75, 80, 90, 100, 110, 115, 120, 127]
EVERY, HELD = 2.0, 1.5
VELTRACK = 0.73
# A piano rings far longer than the sweep's two seconds, so each key's first rung sits inside the
# previous key's hardest stroke. Measured by `tails`: at velocity 20 the high band is 4 to 27 dB
# **under** the tail that precedes it, while every other rung clears its tail by 26 dB or more.
# That rung is the tail and not the note.
DROP_VELS = [20]
LAB = os.environ.get('CHORDA_LAB') or str(cantus_paths.work('chorda-lab'))
RUN = 'eng44'


def lib_dir(rel):
    return str(cantus_paths.refs(PIANOS, *rel.split('/')))


def vg_db(vel):
    """The gain Exemplar applies for a velocity: SFZ 1's `1 + t*(v^2 - 1)`, in dB."""
    v = vel / 127.0
    return 20.0 * np.log10(max(1e-9, 1.0 + VELTRACK * (v * v - 1.0)))


def layers(folder, note):
    """A note's files in velocity order (v10 sorts before v2 alphabetically)."""
    out = []
    for f in glob.glob(os.path.join(folder, note + 'v*')):
        m = re.search(r'v(\d+)\.', os.path.basename(f))
        if m:
            out.append((int(m.group(1)), f))
    return sorted(out)


def rung(x, sr, win):
    nonlinear.SPLIT, nonlinear.TOP = SPLIT, TOP
    return nonlinear.bands(x, sr, *win)


def power(seg, sr):
    """Mean band power, in dB - comparable between windows of different lengths."""
    if seg.size < int(0.01 * sr):
        return None
    y = np.abs(np.fft.rfft(seg * np.hanning(len(seg)))) ** 2
    g = np.fft.rfftfreq(len(seg), 1 / sr)
    lo = y[g < SPLIT].sum() / len(seg)
    hi = y[(g > SPLIT) & (g < TOP)].sum() / len(seg)
    return None if lo <= 0 or hi <= 0 else (10 * np.log10(lo), 10 * np.log10(hi))


def summarise(pts):
    if len(pts) < 5:
        return None
    lo = np.array([p[0] for p in pts])
    hi = np.array([p[1] for p in pts])
    if lo.max() - lo.min() < 4.0:
        return None
    return (lo[-1] - lo[0], hi[-1] - hi[0], hi[0] - lo[0], hi[-1] - lo[-1],
            (hi[-1] - hi[0]) / max(1e-9, lo[-1] - lo[0]),
            float(np.polyfit(lo, hi, 1)[0]), float(np.corrcoef(lo, hi)[0, 1]))


HEAD = ('%-13s %8s %8s %8s %8s %8s %8s %6s'
        % ('window', 'lo span', 'hi span', 'bal soft', 'bal hard', 'ends', 'fitted', 'r'))


def show(tag, rows):
    print('   %s' % tag)
    print('      ' + HEAD)
    for win, s in rows:
        w = '%d-%d ms' % win
        if s is None:
            print('      %-13s      --' % w)
            continue
        print('      %-13s %+8.1f %+8.1f %+8.1f %+8.1f %8.2f %8.2f %6.2f'
              % (w, s[0], s[1], s[2], s[3], s[4], s[5], s[6]))


def ladder(labels, pts):
    print('      0-400 ms, rung by rung (lo / hi / balance):')
    print('      ' + '  '.join('%s %.0f/%.0f/%+.0f' % (a, p[0], p[1], p[1] - p[0])
                               for a, p in zip(labels, pts) if p))


def real():
    print('THE REAL PIANO, its own files, every rung at the level it was recorded at')
    print()
    for name, rel in LIBS:
        folder = lib_dir(rel)
        for note in NOTES:
            fs = layers(folder, note)
            if len(fs) < 5:
                continue
            sets = [nonlinear.read(f) for _, f in fs]
            rows = [(w, summarise([b for b in (rung(x, sr, w) for x, sr in sets) if b]))
                    for w in WINS]
            show('%s, %s, %d layers' % (name, note, len(fs)), rows)
            ladder(['v%d' % n for n, _ in fs], [rung(x, sr, (0, 400)) for x, sr in sets])
            print()


DOWN = [0, 5, 10, 15, 20, 25]


def curve(srcs=None):
    """**The brightness a player hears, at a loudness he can match.**

    A slope is one number for a whole ladder and says nothing about where a gap sits. This aligns
    every source at its own hardest stroke - the loudest note each can play, which is what a
    listener levels by - and reads the balance (the 2-12 kHz band less the band under it) going
    down from there, by interpolation on the loudness. A source whose balance falls faster is one
    that darkens faster as the player eases off.
    """
    print('THE BALANCE (2-12 kHz less under 2 kHz, dB) AT A MATCHED LOUDNESS, each source')
    print('aligned at its own hardest stroke, reading down from it. 0-400 ms.')
    for note in NOTES:
        rows = []
        for name, rel in LIBS:
            fs = layers(lib_dir(rel), note)
            if len(fs) < 5:
                continue
            pts = [rung(*nonlinear.read(f), (0, 400)) for _, f in fs]
            rows.append((name, [p for p in pts if p]))
        for src in srcs or ['salamander', 'chorda2']:
            p = sweep_path(src)
            if not os.path.exists(p) or KEY_OF[note] not in SWEEP_KEYS:
                continue
            x, sr = nonlinear.read(p)
            segs, _ = strokes(x, sr, KEY_OF[note])
            pts = [rung(s, sr, (0, 400)) for s in segs]
            rows.append(('%s, through the engine' % src, [q for q in pts if q]))
        if not rows:
            continue
        print()
        print('   %s%s%10s' % (note, ''.join('%10s' % ('-%d dB' % d) for d in DOWN), 'out'))
        read = {}
        for name, pts in rows:
            lo = np.array([q[0] for q in pts])
            bal = np.array([q[1] - q[0] for q in pts])
            o = np.argsort(lo)
            lo, bal = lo[o], bal[o]
            read[name] = [None if lo[-1] - d < lo[0] else float(np.interp(lo[-1] - d, lo, bal))
                          for d in DOWN]
        grands = [read[n] for n, _ in LIBS if n in read]
        for name, _ in rows:
            cells = ''.join('%10s' % '--' if v is None else '%+10.1f' % v for v in read[name])
            out = ''
            if name not in dict(LIBS):
                # Round 42's convention (`c18-table.txt`, mech2): the RMS of how far each step
                # lies outside the grands' span, 0 inside it - over the steps at least two grands
                # reach (the Salamander's own ladder is the shortest: requiring all three would
                # drop C4's -20 dB, which is where the shipped voicing was furthest out).
                miss = []
                for i, v in enumerate(read[name]):
                    span = [g[i] for g in grands if g[i] is not None]
                    if v is None or len(span) < 2:
                        continue
                    miss.append(max(0.0, min(span) - v, v - max(span)))
                if miss:
                    out = '%10.1f' % float(np.sqrt(np.mean(np.square(miss))))
                    SCORES.setdefault(name, []).append(float(np.sqrt(np.mean(np.square(miss)))))
            print('   %-28s%s%s' % (name, cells, out))
    if SCORES:
        print()
        print('   outside the grands\' span, RMS over the notes (0: inside everywhere):')
        for name, v in SCORES.items():
            print('   %-28s%10.2f   (%s)' % (name, float(np.sqrt(np.mean(np.square(v)))),
                                          ' '.join('%.1f' % x for x in v)))


SCORES = {}


def strokes(x, sr, key, drop=True):
    """One key's rungs out of the sweep, and the velocity of each."""
    i = SWEEP_KEYS.index(key)
    segs, vels = [], []
    for j, v in enumerate(SWEEP_VELS):
        if drop and v in DROP_VELS:
            continue
        at = (i * len(SWEEP_VELS) + j) * EVERY
        segs.append(x[int(at * sr):int((at + HELD) * sr)])
        vels.append(v)
    return segs, vels


def sweep_path(src):
    """The sweep's render: under the run's folder, or straight under `--lab`."""
    for p in (os.path.join(LAB, RUN, 'wav', src, 'vsweep.wav'),
              os.path.join(LAB, 'wav', src, 'vsweep.wav')):
        if os.path.exists(p):
            return p
    return os.path.join(LAB, RUN, 'wav', src, 'vsweep.wav')


def engine(srcs=None):
    print('THE SAME LIBRARY, AND CHORDA, THROUGH THE ENGINE - layer choice plus amp_veltrack')
    print('(velocity %s left out: the tail of the stroke before it, see `tails`)'
          % ', '.join(str(v) for v in DROP_VELS))
    print()
    for src in srcs or ['salamander', 'chorda2']:
        p = sweep_path(src)
        if not os.path.exists(p):
            print('   (%s: not rendered)' % p)
            continue
        x, sr = nonlinear.read(p)
        for note in NOTES:
            if KEY_OF[note] not in SWEEP_KEYS:
                print('   (%s: the sweep does not reach it)' % note)
                continue
            segs, vels = strokes(x, sr, KEY_OF[note])
            rows = [(w, summarise([b for b in (rung(s, sr, w) for s in segs) if b]))
                    for w in WINS]
            show('%s through the engine, %s, %d rungs' % (src, note, len(segs)), rows)
            ladder([str(v) for v in vels], [rung(s, sr, (0, 400)) for s in segs])
            if src == 'salamander':
                back = []
                for w in WINS:
                    pts = []
                    for v, s in zip(vels, segs):
                        b = rung(s, sr, w)
                        if b:
                            pts.append((b[0] - vg_db(v), b[1] - vg_db(v)))
                    back.append((w, summarise(pts)))
                show('   the same, with amp_veltrack=%d taken back out' % (VELTRACK * 100), back)
            print()
    print('   what amp_veltrack=%d asks for across the sweep: %+.1f dB of gain, flat in'
          % (VELTRACK * 100, vg_db(SWEEP_VELS[-1]) - vg_db(SWEEP_VELS[0])))
    print('   frequency - loudness the recorded layers did not ask for:')
    print('      ' + '  '.join('%d %+.1f' % (v, vg_db(v)) for v in SWEEP_VELS))


def tails():
    print('IS THE ENGINE\'S LADDER CLEAN? Each rung\'s band power over the power of the 300 ms')
    print('before it struck, which is the previous stroke and nothing else. A small margin is')
    print('not a measurement of that rung.')
    print()
    for src in ['salamander', 'chorda2']:
        p = sweep_path(src)
        if not os.path.exists(p):
            print('   (%s: not rendered)' % p)
            continue
        x, sr = nonlinear.read(p)
        print('--- %s' % src)
        for note in NOTES:
            if KEY_OF[note] not in SWEEP_KEYS:
                continue
            i = SWEEP_KEYS.index(KEY_OF[note])
            out = []
            for j, v in enumerate(SWEEP_VELS):
                at = (i * len(SWEEP_VELS) + j) * EVERY
                tail = power(x[int((at - 0.35) * sr):int((at - 0.05) * sr)], sr)
                own = power(x[int(at * sr):int((at + 0.4) * sr)], sr)
                out.append('%d  --' % v if not tail or not own
                           else '%d %+.0f/%+.0f' % (v, own[0] - tail[0], own[1] - tail[1]))
            print('   %s, the note over the tail before it (lo/hi, dB):' % note)
            print('      ' + '  '.join(out))


FLOOR_WINS = [(0, 20), (60, 150), (400, 900), (1500, 2500), (3000, 4000)]


def floor():
    print('IS A SOFT RUNG\'S HIGH BAND THE PIANO OR THE FILE? One layer\'s two bands followed')
    print('out in time (mean power, dB). A band that stops falling has reached the recording.')
    print('It decides the direction of the whole finding: a floor makes the real law look')
    print('FLATTER than it is, so every slope here would be a lower bound.')
    print()
    for name, rel in [LIBS[0], LIBS[2]]:
        folder = lib_dir(rel)
        for note in ['C2', 'C4']:
            fs = dict(layers(folder, note))
            for v in [1, 2, 3, 8, 16]:
                if v not in fs:
                    continue
                x, sr = nonlinear.read(fs[v])
                i = int(np.argmax(np.abs(x) > 0.03 * np.abs(x).max()))
                cells = []
                for a, b in FLOOR_WINS:
                    q = power(x[i + int(a * sr / 1000):min(len(x), i + int(b * sr / 1000))], sr)
                    cells.append('   --  ' if not q else '%5.0f/%-5.0f' % q)
                print('   %-24s %sv%-3d %6.1f s  %s'
                      % (name, note, v, len(x) / sr, ' '.join(cells)))
            print()
    print('   %-24s %-11s %s'
          % ('', '', ' '.join('%11s' % ('%d-%d ms' % w) for w in FLOOR_WINS)))


if __name__ == '__main__':
    args = list(sys.argv[1:])
    srcs = None
    for flag in ('--lab', '--src', '--notes'):
        if flag in args:
            i = args.index(flag)
            val = args[i + 1]
            del args[i:i + 2]
            if flag == '--lab':
                LAB = val
            elif flag == '--notes':
                NOTES = [n for n in val.split(',') if n in KEY_OF]
            else:
                srcs = val.split(',')
    what = args[0] if args else 'both'
    if what not in ('real', 'engine', 'tails', 'floor', 'curve', 'both'):
        print(__doc__)
        sys.exit(1)
    if what in ('both', 'real'):
        real()
    if what in ('both', 'engine'):
        engine(srcs)
    if what == 'curve':
        curve(srcs)
    if what == 'tails':
        tails()
    if what == 'floor':
        floor()
