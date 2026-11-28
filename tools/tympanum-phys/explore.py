"""A quick look at what a parameter does to the hard stroke's low end: the fundamental
band's envelope and instantaneous frequency over time, beside the recording's.

    python -I explore.py <params.json> <mics dir> name=v1,v2,... [name=v1,...]   (a grid)
"""
import sys, os, json, itertools
import numpy as np, soundfile as sf
from scipy import signal
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import head, render_kick

TS = (0.03, 0.1, 0.2, 0.3, 0.42)


def low(x, sr):
    e = np.abs(x); o = int(np.argmax(e > 0.03 * e.max())); x = x[max(0, o - 48):]
    y = signal.sosfiltfilt(signal.butter(4, [30, 85], 'bandpass', fs=sr, output='sos'), x)
    z = signal.hilbert(y)
    f = np.diff(np.unwrap(np.angle(z))) * sr / (2 * np.pi)
    env = 20 * np.log10(np.abs(z) / np.abs(z).max() + 1e-12)
    fr = [np.median(f[int((t - 0.008) * sr):int((t + 0.008) * sr)]) for t in TS]
    return ' '.join(f'{a:5.1f}' for a in fr) + ' | ' + ' '.join(f'{env[int(t * sr)]:6.1f}' for t in TS)


if __name__ == '__main__':
    p, sp = render_kick.params([sys.argv[1]])
    x, sr = sf.read(os.path.join(sys.argv[2], 'Kdrum_back', 'Kdrum_without_contact', '29.wav'), always_2d=True)
    print('Hz at 30 100 200 300 420 ms | envelope dB at the same')
    print(f'{"recording":>44}: {low(x.mean(axis=1), sr)}')
    grid = [(a.split('=')[0], [float(v) for v in a.split('=')[1].split(',')]) for a in sys.argv[3:]]
    for combo in itertools.product(*[v for _, v in grid]):
        q = dict(p); v0 = sp['ff']
        for (k, _), val in zip(grid, combo):
            if k == 'eh':
                q['eh_b'] = head.KICK['eh_b'] * val; q['eh_r'] = head.KICK['eh_r'] * val
            elif k == 'v':
                v0 = val
            else:
                q[k] = val
        o = head.Drum(q).render(v0, 0.47)
        f = o['force']; on = np.nonzero(f > 0)[0]
        tag = ' '.join(f'{k}={val:g}' for (k, _), val in zip(grid, combo))
        print(f'{tag:>32} c{(on[-1] - on[0]) / 48:5.1f}ms: {low(o["back"], 48000)}')
