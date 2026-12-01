"""A quick look at what a parameter does to a stroke's low end: the fundamental on the
resonant-side microphone and the second partial on the batter-side one (track.py's ESPRIT
windows), Hz and dB over time, beside the recording's.

    python -I explore.py <params.json> <mics dir> <pp|mf|ff> name=v1,v2,... [name=v1,...]   (a grid)
"""
import sys, os, json, itertools
import numpy as np, soundfile as sf
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import head, render_kick, track

TS = (0, 30, 60, 100, 200, 300)
TAKE = dict(pp='03', mf='16', ff='29')


def line(x, sr, lo, hi):
    """The strongest partial between lo and hi Hz at each time: Hz, then dB re the first."""
    hz, db = [], []
    for _, ps in track.track(x, sr, TS):
        c = [(d, f) for f, d in ps if lo <= f <= hi]
        d, f = max(c) if c else (float('nan'), float('nan'))
        hz.append(f); db.append(d)
    return ' '.join(f'{f:5.1f}' for f in hz) + ' | ' + ' '.join(f'{d - db[0]:5.1f}' for d in db)


def both(xb, xr, sr):
    return f'{line(xr, sr, 38, 64)} || {line(xb, sr, 62, 98)}'


if __name__ == '__main__':
    p, sp = render_kick.params([sys.argv[1]])
    name = sys.argv[3]
    xs = {}
    for side, mic in head.REC.items():
        x, sr = sf.read(os.path.join(sys.argv[2], mic, 'Kdrum_without_contact', TAKE[name] + '.wav'), always_2d=True)
        xs[side] = x.mean(axis=1)
    o = min(track.onset(x) for x in xs.values())
    print(f'{name}: the fundamental (resonant mic) Hz at {TS} ms | dB re the first || the second partial (batter mic) the same')
    print(f'{"recording":>36}: {both(xs["batter"][o:], xs["resonant"][o:], sr)}')
    grid = [(a.split('=')[0], [float(v) for v in a.split('=')[1].split(',')]) for a in sys.argv[4:]]
    for combo in itertools.product(*[v for _, v in grid]):
        q = dict(p); v0 = sp[name]
        for (k, _), val in zip(grid, combo):
            if k == 'eh':
                q['eh_b'] = head.KICK['eh_b'] * val; q['eh_r'] = head.KICK['eh_r'] * val
            elif k == 'v':
                v0 = val
            else:
                q[k] = val
        o_ = head.Drum(q).render(v0, 0.42)
        f = o_['force']; on = np.nonzero(f > 0)[0]
        k0 = track.onset(o_['batter'])
        tag = ' '.join(f'{k}={val:g}' for (k, _), val in zip(grid, combo))
        print(f'{tag:>28} c{(on[-1] - on[0]) / 48:5.1f}ms: {both(o_["batter"][k0:], o_["resonant"][k0:], 48000)}', flush=True)
