"""The ring after the stroke, partial by partial: the recording's and the model's spectra of
the late part (150-1200 ms by default) on both microphones, the model level-matched to the
recording over the first 80 ms. What a stroke leaves ringing is the drum's body; third
octaves over 600 ms hide it under the stroke itself.

    python -I late.py <mics dir> <params.json[:key]> [--fmax 320] [--from 150] [--to 1200] [name=value ...]
"""
import sys, os
import numpy as np, soundfile as sf
from scipy import signal
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import head, render_kick, rust, track

TAKES = [('pp', '03'), ('mf', '16'), ('ff', '29')]
SR = 48000


def spectrum(x, t0, t1):
    s = x[int(t0 * SR / 1000):int(t1 * SR / 1000)]
    N = 1 << 19
    return np.fft.rfftfreq(N, 1 / SR), 20 * np.log10(np.abs(np.fft.rfft(s * np.hanning(len(s)), N)) / len(s) * 4 + 1e-12)


def peaks(f, S, fmax, floor):
    k = (f > 30) & (f < fmax)
    f, S = f[k], S[k]
    pk, _ = signal.find_peaks(S, prominence=6, distance=int(1.2 / (f[1] - f[0])))
    return [(f[i], S[i]) for i in pk if S[i] > floor]


def recorded(root, take):
    xs = {}
    for side, mic in head.REC.items():
        x, sr = sf.read(os.path.join(root, mic, 'Kdrum_without_contact', take + '.wav'), always_2d=True)
        x = x.mean(axis=1)
        xs[side] = signal.resample_poly(x, SR, sr) if sr != SR else x
    o = min(track.onset(x) for x in xs.values())
    return {s: x[o:] for s, x in xs.items()}


def table(root, p, sp, fmax=320, t0=150, t1=1200, quiet=False):
    """{(take, side): (band energies rec, model)}; prints the partials side by side."""
    out = {}
    for name, take in TAKES:
        o = rust.render(p, sp[name], t1 / 1000 + 0.3)
        k = track.onset(o['batter'])
        rec = recorded(root, take)
        for side in ('batter', 'resonant'):
            m, r = o[side][k:], rec[side]
            n = int(0.08 * SR)
            m = m * np.sqrt(np.sum(r[:n] ** 2) / np.sum(m[:n] ** 2))
            f, R = spectrum(r, t0, t1)
            _, M = spectrum(m, t0, t1)
            top = R[(f > 30) & (f < fmax)].max()
            pr, pm = peaks(f, R, fmax, top - 40), peaks(f, M, fmax, top - 40)
            edges = np.array([30, 55, 80, 110, 150, 210, 320])
            eb = lambda S: np.array([10 * np.log10(np.sum(10 ** (S[(f >= a) & (f < b)] / 10))) for a, b in zip(edges[:-1], edges[1:])])
            out[name, side] = (eb(R), eb(M))
            if not quiet:
                print(f'== {name}, {side} side, {t0}-{t1} ms (dB re the recording\'s strongest late partial)')
                print('   recording: ' + ' '.join(f'{a:.1f}({b - top:.0f})' for a, b in pr))
                print('   model    : ' + ' '.join(f'{a:.1f}({b - top:.0f})' for a, b in pm))
                print('   bands 30-55-80-110-150-210-320 Hz, model less recording: ' + ' '.join(f'{d:+.0f}' for d in out[name, side][1] - out[name, side][0]))
    return out


if __name__ == '__main__':
    args = sys.argv[2:]
    kw = {}
    for flag, key in (('--fmax', 'fmax'), ('--from', 't0'), ('--to', 't1')):
        if flag in args:
            i = args.index(flag); kw[key] = float(args[i + 1]); args = args[:i] + args[i + 2:]
    p, sp = render_kick.params(args)
    table(sys.argv[1], p, sp, **kw)
