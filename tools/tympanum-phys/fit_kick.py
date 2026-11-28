"""Identify the kick's physical parameters against a recorded kick's takes (DRSKit's back and
front microphones at three levels): Nelder-Mead over the heads' tensions and masses, the
film's stiffness, the beater's mass and felt, the port, the mic's distance and the strokes'
speeds. Writes the best set as JSON whenever it improves.

    python -I fit_kick.py <mics dir> <out.json> [evaluations] [start.json]

The cost, in dB: the third-octave difference on each mic (bands that stand 10 dB over the
take's own noise), the level steps between the takes, the fundamental's track (1 dB a
per cent) and the low bands' T30 (10 dB a decade).
"""
import sys, json, os
import numpy as np, soundfile as sf
from scipy import signal, optimize
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))  # (-I leaves the script's folder out)
import head

SR = 48000
SECS = 1.0
TAKES = [('pp', '03'), ('mf', '16'), ('ff', '29')]
ART = 'Kdrum_without_contact'
T30_BANDS = [(40, 120), (120, 400), (400, 1500)]
CS = 1000 * 2.0 ** (np.arange(-14, 10) / 3)  # 40 Hz ... 8 kHz


def trim(x, sr):
    e = np.abs(x)
    o = int(np.argmax(e > 0.03 * e.max()))
    return x[max(0, o - int(0.001 * sr)):]


def thirds(x, sr, secs=SECS):
    x = x[:int(secs * sr)]
    S = np.abs(np.fft.rfft(x, 1 << 17)) ** 2
    f = np.fft.rfftfreq(1 << 17, 1 / sr)
    return np.array([10 * np.log10(S[(f >= c / 2 ** (1 / 6)) & (f < c * 2 ** (1 / 6))].sum() + 1e-30) for c in CS])


def t30(x, sr, lo, hi):
    y = signal.sosfilt(signal.butter(4, [lo, hi], 'bandpass', fs=sr, output='sos'), x)
    e = np.cumsum((y ** 2)[::-1])[::-1]
    d = 10 * np.log10(e / e[0] + 1e-30)
    a, b = np.argmax(d < -5), np.argmax(d < -35)
    return 2 * (b - a) / sr if b > a else 0.05


def f0s(x, sr):
    out = []
    n = int(0.08 * sr)
    for t0 in (0.0, 0.02, 0.05, 0.1, 0.2):
        s = x[int(t0 * sr):int(t0 * sr) + n]
        S = np.abs(np.fft.rfft(s * np.hanning(len(s)), 1 << 17))
        f = np.fft.rfftfreq(1 << 17, 1 / sr)
        m = (f > 30) & (f < 75)
        out.append(f[np.argmax(S * m)])
    return np.array(out)


def measure(x, sr):
    x = trim(x, sr)
    return dict(th=thirds(x, sr), f0=f0s(x, sr), t30=[t30(x, sr, lo, hi) for lo, hi in T30_BANDS],
                lvl=10 * np.log10(np.mean(x[:int(0.5 * sr)] ** 2) + 1e-30))


def reference(root):
    ref = {}
    for name, take in TAKES:
        for mic in ('batter', 'resonant'):
            x, sr = sf.read(os.path.join(root, head.REC[mic], ART, take + '.wav'), always_2d=True)
            x = x.mean(axis=1)
            m = measure(x, sr)
            # the take's own noise: its last 150 ms, as third octaves of a second
            tail = thirds(np.tile(x[-int(0.15 * sr):], 8), sr)
            m['ok'] = m['th'] > tail + 10
            ref[name, mic] = m
    return ref


# name, start, low, high (log-scaled but alpha and mic_near)
PARAMS = [
    ('T_b', 900.0, 300, 3000), ('T_r', 700.0, 300, 3000), ('sigma_b', 0.5, 0.25, 1.0),
    ('sigma_r', 0.26, 0.15, 0.6), ('eh', 1.0, 0.1, 3.0), ('K', 4.0e8, 1e6, 1e11),
    ('alpha', 2.5, 1.3, 3.5), ('m_beater', 0.11, 0.04, 0.4), ('r_s', 0.03, 0.005, 0.12),
    ('d_mic', 0.08, 0.02, 0.3), ('port_r', 0.06, 0.02, 0.12), ('loss_lo', 1.0, 0.3, 3.0),
    ('loss_hi', 1.0, 0.3, 3.0), ('mic_near', 0.5, 0.05, 0.95), ('axial_loss', 0.05, 0.005, 0.5),
    ('depth', 0.40, 0.3, 0.5), ('v_pp', 0.6, 0.1, 2.0), ('v_mf', 2.5, 0.8, 5.0), ('v_ff', 6.0, 2.5, 12.0),
]
LIN = {'alpha', 'mic_near'}


def to_x(v):
    return np.array([v[n] if n in LIN else np.log(v[n]) for n, *_ in PARAMS])


def from_x(x):
    v = {}
    for (n, _, lo, hi), xi in zip(PARAMS, x):
        val = xi if n in LIN else np.exp(xi)
        v[n] = float(np.clip(val, lo, hi))
    return v


def kick_params(v):
    p = dict(head.KICK)
    for k in ('T_b', 'T_r', 'sigma_b', 'sigma_r', 'K', 'alpha', 'm_beater', 'r_s', 'd_mic', 'port_r',
              'mic_near', 'axial_loss', 'depth'):
        p[k] = v[k]
    p['eh_b'] = head.KICK['eh_b'] * v['eh']
    p['eh_r'] = head.KICK['eh_r'] * v['eh']
    ls = np.array(head.KICK['loss_sigma'])
    w = np.linspace(0, 1, len(ls))
    p['loss_sigma'] = list(ls * (v['loss_lo'] * (1 - w) + v['loss_hi'] * w))
    return p


def cost(v, ref, verbose=False):
    p = kick_params(v)
    tot, parts = 0.0, {}
    lv = {}
    for name, _ in TAKES:
        try:
            o = head.Drum(dict(p)).render(v['v_' + name], SECS + 0.05, SR)
        except FloatingPointError:
            return 1e3, {}
        for mic, w in (('batter', 1.0), ('resonant', 0.5)):
            if not np.all(np.isfinite(o[mic])) or np.abs(o[mic]).max() == 0:
                return 1e3, {}
            m, r = measure(o[mic], SR), ref[name, mic]
            ok = r['ok'] & (CS <= (8000 if mic == 'batter' else 1000))
            d = (m['th'] - r['th'])[ok]
            d = d - d.mean()
            c = np.sqrt(np.mean(d ** 2))
            parts[f'{name}.{mic}.thirds'] = c
            tot += w * c
            lv[name, mic] = m['lvl'] - r['lvl']
            if mic == 'batter':
                c = 100 * np.mean(np.abs(m['f0'] / r['f0'] - 1))
                parts[f'{name}.f0%'] = c
                tot += c
                c = 10 * np.mean(np.abs(np.log10(np.array(m['t30']) / np.array(r['t30']))))
                parts[f'{name}.t30'] = c
                tot += c
    for mic in ('batter', 'resonant'):
        g = np.array([lv[n, mic] for n, _ in TAKES])
        c = np.sqrt(np.mean((g - g.mean()) ** 2))
        parts[f'law.{mic}'] = c
        tot += c
    return tot, parts


if __name__ == '__main__':
    np.seterr(over='raise', invalid='raise')
    root, out = sys.argv[1], sys.argv[2]
    evals = int(sys.argv[3]) if len(sys.argv) > 3 else 200
    v0 = {n: s for n, s, *_ in PARAMS}
    if len(sys.argv) > 4:
        v0.update(json.load(open(sys.argv[4]))['params'])
    ref = reference(root)
    best = [1e9]
    count = [0]

    def f(x):
        v = from_x(x)
        c, parts = cost(v, ref)
        count[0] += 1
        if c < best[0]:
            best[0] = c
            json.dump(dict(cost=c, parts=parts, params=v, evals=count[0]), open(out, 'w'), indent=1)
            print(f'{count[0]:4d} {c:7.2f}  ' + ' '.join(f'{k}={x:.1f}' for k, x in parts.items()), flush=True)
        return c

    x0 = to_x(v0)
    step = np.array([0.1 if n in LIN else 0.15 for n, *_ in PARAMS])
    sim = np.vstack([x0] + [x0 + step * np.eye(len(x0))[i] for i in range(len(x0))])
    optimize.minimize(f, x0, method='Nelder-Mead',
                      options=dict(maxfev=evals, initial_simplex=sim, xatol=1e-3, fatol=1e-2))
    print('done', best[0])
