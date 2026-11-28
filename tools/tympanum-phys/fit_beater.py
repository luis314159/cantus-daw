"""Stage B of the kick's identification: with the low structure fixed (ident_low.py), the
beater — its mass, its felt (K, alpha), where it lands — and the three takes' stroke speeds,
against what belongs to the contact in the recording (decompose.py): when each band peaks,
how much faster the mids grow than the lows, the level steps, the fundamental's glide.

    python -I fit_beater.py <mics dir> <low.json:key> <out.json> [evaluations]
"""
import sys, os, json
import numpy as np, soundfile as sf
from scipy import signal, optimize
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import head, render_kick

SR = 48000
TAKES = [('pp', '03'), ('mf', '16'), ('ff', '29')]
BANDS = [(30, 120), (120, 400), (400, 1500), (1500, 4000)]
LOSS_HZ = [30.0, 45.0, 70.0, 100.0, 130.0, 250.0, 800.0, 2500.0, 8000.0]
LOSS_SIGMA = [2.8, 2.8, 4.0, 7.0, 10.0, 13.0, 17.0, 28.0, 45.0]


def bp(x, sr, lo, hi):
    return signal.sosfilt(signal.butter(4, [lo, hi], 'bandpass', fs=sr, output='sos'), x)


def measure(x, sr):
    e = np.abs(x)
    o = int(np.argmax(e > 0.03 * e.max()))
    x = x[max(0, o - int(0.001 * sr)):][:int(0.3 * sr)]
    m = {}
    m['lvl'] = np.array([10 * np.log10(np.sum(bp(x, sr, lo, hi) ** 2) + 1e-30) for lo, hi in BANDS])
    pk = []
    for lo, hi in BANDS[1:]:
        env = np.abs(signal.hilbert(bp(x, sr, lo, hi)[:int(0.1 * sr)]))
        k = max(1, int(0.0005 * sr))
        pk.append(np.argmax(np.convolve(env, np.ones(k) / k, 'same')) / sr * 1000)
    m['peak'] = np.array(pk)
    f0 = []
    n = int(0.08 * sr)
    for t0 in (0.0, 0.02, 0.05, 0.1, 0.2):
        s = x[int(t0 * sr):int(t0 * sr) + n]
        S = np.abs(np.fft.rfft(s * np.hanning(len(s)), 1 << 17))
        f = np.fft.rfftfreq(1 << 17, 1 / sr)
        f0.append(f[np.argmax(S * ((f > 30) & (f < 75)))])
    m['f0'] = np.array(f0)
    return m


PARAMS = [('m_beater', 0.08, 0.03, 0.3), ('K', 6.0e6, 1e4, 1e10), ('alpha', 1.8, 1.2, 3.2),
          ('r_s', 0.03, 0.004, 0.10), ('eh', 1.0, 0.2, 3.0), ('beater_R', 0.03, 0.005, 0.08),
          ('d_mic', 0.08, 0.02, 0.4), ('mic_near', 0.5, 0.02, 0.98), ('r_cmax', 0.03, 0.01, 0.09),
          ('loss_mid', 1.0, 0.3, 3.0),
          ('v_pp', 0.7, 0.1, 2.5), ('v_mf', 2.6, 0.6, 6.0), ('v_ff', 6.0, 2.0, 14.0)]
LIN = {'alpha', 'mic_near'}
PHYS = ('m_beater', 'K', 'alpha', 'r_s', 'beater_R', 'd_mic', 'mic_near', 'r_cmax')


def mid_loss(base, k):
    """The loss curve with its 100 Hz - 1 kHz part times `k`."""
    hz = np.array(base['loss_hz']); sg = np.array(LOSS_SIGMA, dtype=float)
    sg[(hz >= 100) & (hz <= 1000)] *= k
    return list(sg)


def from_x(x):
    return {n: float(np.clip(xi if n in LIN else np.exp(xi), lo, hi)) for (n, _, lo, hi), xi in zip(PARAMS, x)}


def cost(v, base, ref):
    p = dict(base)
    for k in PHYS:
        p[k] = v[k]
    p['eh_b'] = head.KICK['eh_b'] * v['eh']; p['eh_r'] = head.KICK['eh_r'] * v['eh']
    p['loss_sigma'] = mid_loss(p, v['loss_mid'])
    ms = {}
    for name, _ in TAKES:
        try:
            o = head.Drum(dict(p)).render(v['v_' + name], 0.36, SR)
        except FloatingPointError:
            return 1e3, {}
        if not np.all(np.isfinite(o['back'])) or np.abs(o['back']).max() == 0:
            return 1e3, {}
        ms[name] = measure(o['back'], SR)
    parts = {}
    for name, _ in TAKES:
        m, r = ms[name], ref[name]
        parts[name + '.peak'] = 4 * np.mean(np.abs(np.log2((m['peak'][:2] + 0.5) / (r['peak'][:2] + 0.5))))
        parts[name + '.f0%'] = 200 * np.mean(np.abs(m['f0'] / r['f0'] - 1))
        # the bands' balance within the take (the mids against the lows)
        parts[name + '.tilt'] = 0.5 * np.mean(np.abs((m['lvl'][1:] - m['lvl'][0]) - (r['lvl'][1:] - r['lvl'][0])))
    for name in ('mf', 'ff'):
        parts[name + '.step'] = abs((ms[name]['lvl'][0] - ms['pp']['lvl'][0]) - (ref[name]['lvl'][0] - ref['pp']['lvl'][0]))
    return float(sum(parts.values())), parts


if __name__ == '__main__':
    np.seterr(over='raise', invalid='raise')
    root, low, out = sys.argv[1], sys.argv[2], sys.argv[3]
    evals = int(sys.argv[4]) if len(sys.argv) > 4 else 150
    base, _ = render_kick.params([low])
    base['loss_hz'], base['loss_sigma'], base['loss_r'] = LOSS_HZ, LOSS_SIGMA, 2.0
    ref = {}
    for name, take in TAKES:
        x, sr = sf.read(os.path.join(root, 'Kdrum_back', 'Kdrum_without_contact', take + '.wav'), always_2d=True)
        ref[name] = measure(x.mean(axis=1), sr)
        print(name, 'rec: peak ms', np.round(ref[name]['peak'], 1), 'f0', np.round(ref[name]['f0'], 1),
              'tilt', np.round(ref[name]['lvl'][1:] - ref[name]['lvl'][0], 1), flush=True)
    best = [1e9]; count = [0]

    def f(x):
        v = from_x(x)
        c, parts = cost(v, base, ref)
        count[0] += 1
        if c < best[0]:
            best[0] = c
            full = dict(base); full.update({k: v[k] for k in PHYS})
            full['eh_b'] = head.KICK['eh_b'] * v['eh']; full['eh_r'] = head.KICK['eh_r'] * v['eh']
            full['loss_sigma'] = mid_loss(base, v['loss_mid'])
            full['fit'] = v
            full.update({k: v[k] for k in ('v_pp', 'v_mf', 'v_ff')})
            json.dump(dict(cost=c, parts=parts, params=full, evals=count[0]), open(out, 'w'), indent=1)
            print(f'{count[0]:4d} {c:7.2f}  ' + ' '.join(f'{k}={x:.1f}' for k, x in parts.items())
                  + ' | ' + ' '.join(f'{k}={x:.3g}' for k, x in v.items()), flush=True)
        return c

    start = {n: s for n, s, *_ in PARAMS}
    if len(sys.argv) > 5:
        start.update(json.load(open(sys.argv[5]))['params'].get('fit', {}))
        prev = json.load(open(sys.argv[5]))['params']
        for k in start:
            if k in prev and k not in ('loss_mid',):
                start[k] = prev[k]
        if 'eh_b' in prev:
            start['eh'] = prev['eh_b'] / head.KICK['eh_b']
    x0 = np.array([start[n] if n in LIN else np.log(start[n]) for n, *_ in PARAMS])
    step = np.array([0.3 if n in LIN else 0.3 for n, *_ in PARAMS])
    step[1] = 1.5  # K spans decades
    sim = np.vstack([x0] + [x0 + step * np.eye(len(x0))[i] for i in range(len(x0))])
    optimize.minimize(f, x0, method='Nelder-Mead', options=dict(maxfev=evals, initial_simplex=sim, xatol=1e-3, fatol=1e-2))
    print('done', best[0])
