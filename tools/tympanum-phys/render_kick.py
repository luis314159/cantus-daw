"""Render the prototype kick at three stroke speeds with a parameter set (head.KICK, with
the JSON files' `params` laid over it in order) and say what came out: the contact, the
fundamental's track, the low peaks per microphone.

    python -I render_kick.py <out dir> <tag> [params.json[:key] ...] [name=value ...]
"""
import sys, os, json
import numpy as np, soundfile as sf
from scipy import signal
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import head


def params(args):
    p = dict(head.KICK)
    speeds = dict(pp=0.68, mf=2.6, ff=6.0)
    for a in args:
        if '=' in a and not os.path.exists(a.split(':')[0] if a[1:2] != ':' else a):
            k, v = a.split('=')
            (speeds if k in speeds else p)[k] = float(v)
            continue
        path, _, key = a.rpartition(':') if a.count(':') > 1 or (a.count(':') == 1 and a[1] != ':') else (a, '', '')
        d = json.load(open(path))
        d = d[key] if key else d
        for k, v in d['params'].items():
            if k.startswith('v_'):
                speeds[k[2:]] = v
            elif k == 'eh':
                p['eh_b'] = head.KICK['eh_b'] * v; p['eh_r'] = head.KICK['eh_r'] * v
            elif k != 'fit':
                p[k] = v
    return p, speeds


def peaks(x, sr=48000, fmax=300, n=8):
    x = x[int(0.03 * sr):]
    S = 20 * np.log10(np.abs(np.fft.rfft(x * np.hanning(len(x)), 1 << 19)) + 1e-12)
    f = np.fft.rfftfreq(1 << 19, 1 / sr)
    m = f < fmax
    pk, _ = signal.find_peaks(S[m], prominence=6)
    pk = sorted(pk, key=lambda k: -S[k])[:n]
    return ' '.join(f'{f[k]:.1f}({S[k] - S[pk[0]]:.0f})' for k in sorted(pk))


if __name__ == '__main__':
    out, tag = sys.argv[1], sys.argv[2]
    p, speeds = params(sys.argv[3:])
    json.dump(dict(params=p, speeds=speeds), open(f'{out}/kick-{tag}.params.json', 'w'), indent=1)
    for name in ('pp', 'mf', 'ff'):
        o = head.Drum(dict(p)).render(speeds[name], 1.3)
        f = o['force']
        on = np.nonzero(f > 0)[0]
        print(f'{name}: v0 {speeds[name]:.2f} m/s, contact {(on[-1] - on[0]) / 48.0:.1f} ms, peak F {f.max():.0f} N, '
              f'f01 max {o["f01"].max():.1f} Hz')
        for mic in ('batter', 'resonant'):
            x = o[mic]
            np.save(f'{out}/kick-{tag}-{name}-{mic}.npy', x)
            sf.write(f'{out}/kick-{tag}-{name}-{mic}.wav', 0.5 * x / (np.abs(x).max() + 1e-12), 48000, 'PCM_24')
            print(f'   {mic}: {peaks(x)}')
        np.save(f'{out}/kick-{tag}-{name}-force.npy', f)
