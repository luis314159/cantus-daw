"""Stage B of the kick's identification: with the low structure fixed (ident_low.py), the
beater — its mass, its felt (K, alpha), where it lands —, the films' stiffness (the glide),
the losses' growth with the stretch and the three takes' stroke speeds, against what belongs
to them in the recording:

- on the batter-side microphone: when each band peaks, the bands' balance, the level steps;
- on the resonant-side microphone: the fundamental's frequency and level over time (the
  glide and the decay, soft, mid and hard), and the bands' balance;
- the second partial's glide on the batter side.

Rendered by the Rust voice (rust.py).

    python -I fit_beater.py <mics dir> <low.json:key> <out.json> [evaluations] [start.json]
"""
import sys, os, json
import numpy as np, soundfile as sf
from scipy import signal, optimize
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import head, render_kick, rust, track

SR = 48000
TAKES = [('pp', '03'), ('mf', '16'), ('ff', '29')]
BANDS = [(30, 120), (120, 400), (400, 1500), (1500, 4000)]
LOSS_HZ = [30.0, 45.0, 70.0, 100.0, 130.0, 250.0, 800.0, 2500.0, 8000.0]
LOSS_SIGMA = [2.8, 2.8, 4.0, 7.0, 10.0, 13.0, 17.0, 28.0, 45.0]
TS = (0, 30, 60, 100, 200, 300)


def bp(x, sr, lo, hi):
    return signal.sosfilt(signal.butter(4, [lo, hi], 'bandpass', fs=sr, output='sos'), x)


def partial(x, sr, lo, hi):
    """The strongest partial between lo and hi Hz at each of TS: Hz, dB re the first."""
    hz, db = [], []
    band = (30, 160) if hi <= 100 else (0.6 * lo, 1.8 * hi)
    for _, ps in track.track(x, sr, TS, band):
        c = [(d, f) for f, d in ps if lo <= f <= hi]
        d, f = max(c) if c else (np.nan, np.nan)
        hz.append(f); db.append(d)
    return np.array(hz), np.array(db) - db[0]


def measure(xb, xr, sr):
    """`xb`, `xr`: the batter- and resonant-side signals from the stroke on."""
    m = {}
    for side, x in (('b', xb), ('r', xr)):
        y = x[:int(0.3 * sr)]
        m['lvl_' + side] = np.array([10 * np.log10(np.sum(bp(y, sr, lo, hi) ** 2) + 1e-30) for lo, hi in BANDS])
    pk = []
    for lo, hi in BANDS[1:]:
        env = np.abs(signal.hilbert(bp(xb[:int(0.1 * sr)], sr, lo, hi)))
        k = max(1, int(0.0005 * sr))
        pk.append(np.argmax(np.convolve(env, np.ones(k) / k, 'same')) / sr * 1000)
    m['peak'] = np.array(pk)
    m['f1'], m['d1'] = partial(xr, sr, 38, 64)
    m['f2'], _ = partial(xb, sr, 62, 98)
    # each microphone's two low partials against each other (the ring: 30-400 ms)
    for side, x in (('b', xb), ('r', xr)):
        y = x[int(0.03 * sr):int(0.4 * sr)]
        S = np.abs(np.fft.rfft(y * np.hanning(len(y)), 1 << 17)); f = np.fft.rfftfreq(1 << 17, 1 / sr)
        m['bal_' + side] = 20 * np.log10(S[(f > 40) & (f < 50)].max() / S[(f > 61) & (f < 72)].max())
    m['e_b'], m['e_r'] = np.sum(xb[:int(0.3 * sr)] ** 2), np.sum(xr[:int(0.3 * sr)] ** 2)
    m['xb'], m['xr'] = xb[:int(0.4 * sr)], xr[:int(0.4 * sr)]
    return m


MIXW = [(0, 10), (10, 50), (50, 200), (200, 400)]


def mix_env(m, r, sr):
    """The two microphones summed (each at the recording's level): dB per stretch re the first."""
    gb, gr = np.sqrt(r['e_b'] / m['e_b']), np.sqrt(r['e_r'] / m['e_r'])
    n = min(len(m['xb']), len(m['xr']))
    x = gb * m['xb'][:n] + gr * m['xr'][:n]
    e = np.array([10 * np.log10(np.mean(x[int(a * sr / 1000):int(b * sr / 1000)] ** 2) + 1e-30) for a, b in MIXW])
    return e - e[0]


PARAMS = [('m_beater', 0.08, 0.03, 0.4), ('K', 3.0e6, 1e4, 1e10), ('alpha', 1.8, 1.2, 3.2),
          ('r_s', 0.03, 0.004, 0.10), ('eh_b', 6.9e6, 3e5, 4e7), ('eh_r', 1.2e6, 1e5, 2e7),
          ('beater_R', 0.03, 0.005, 0.08), ('r_cmax', 0.03, 0.01, 0.09),
          ('d_mic_b', 0.02, 0.005, 0.3), ('mic_near_b', 0.8, 0.02, 1.0), ('r_mic_b', 0.10, 0.0, 0.26),
          ('d_mic_r', 0.08, 0.005, 0.4), ('mic_near_r', 0.5, 0.02, 0.98), ('axial_loss', 0.05, 0.005, 0.5),
          ('loss_nl', 3.0, 0.05, 30.0), ('loss_low', 1.0, 0.3, 4.0), ('loss_mid', 1.0, 0.3, 4.0),
          ('loss_r', 2.0, 0.3, 6.0),
          ('v_pp', 1.0, 0.1, 2.5), ('v_mf', 3.0, 0.6, 7.0), ('v_ff', 6.0, 2.0, 16.0)]
LIN = {'alpha', 'mic_near_b', 'mic_near_r', 'r_mic_b'}
PHYS = ('m_beater', 'K', 'alpha', 'r_s', 'eh_b', 'eh_r', 'beater_R', 'r_cmax', 'd_mic_b', 'mic_near_b', 'r_mic_b',
        'd_mic_r', 'mic_near_r', 'axial_loss', 'loss_nl', 'loss_r')


def losses(v):
    hz = np.array(LOSS_HZ); sg = np.array(LOSS_SIGMA, dtype=float)
    sg[hz < 100] *= v['loss_low']
    sg[(hz >= 100) & (hz <= 1000)] *= v['loss_mid']
    return list(sg)


def from_x(x):
    return {n: float(np.clip(xi if n in LIN else np.exp(xi), lo, hi)) for (n, _, lo, hi), xi in zip(PARAMS, x)}


def full(v, base):
    p = dict(base)
    for k in PHYS:
        p[k] = v[k]
    p['loss_hz'], p['loss_sigma'] = LOSS_HZ, losses(v)
    p['axial'] = 16
    return p


def cost(v, base, ref):
    p = full(v, base)
    ms = {}
    for name, _ in TAKES:
        o = rust.render(p, v['v_' + name], 0.42)
        if not np.all(np.isfinite(o['batter'])) or np.abs(o['batter']).max() == 0:
            return 1e3, {}
        k = track.onset(o['batter'])
        ms[name] = measure(o['batter'][k:], o['resonant'][k:], SR)
    parts = {}
    nan = lambda a, big: np.where(np.isfinite(a), a, big)
    for name, _ in TAKES:
        m, r = ms[name], ref[name]
        parts[name + '.peak'] = 3 * np.mean(np.abs(np.log2((m['peak'][:2] + 0.5) / (r['peak'][:2] + 0.5))))
        for s in 'br':
            parts[f'{name}.tilt{s}'] = 0.3 * np.mean(np.abs((m['lvl_' + s][1:] - m['lvl_' + s][0]) - (r['lvl_' + s][1:] - r['lvl_' + s][0])))
        ok = np.isfinite(r['f1'])
        parts[name + '.f1%'] = 100 * np.mean(nan(np.abs(m['f1'] / r['f1'] - 1), 0.3)[ok])
        parts[name + '.d1'] = 0.5 * np.mean(nan(np.abs(m['d1'] - r['d1']), 20.0)[ok])
        parts[name + '.mix'] = 0.4 * np.mean(np.abs(mix_env(m, r, SR) - r['mix']))
    parts['pp.bal'] = 0.3 * (abs(ms['pp']['bal_b'] - ref['pp']['bal_b']) + abs(ms['pp']['bal_r'] - ref['pp']['bal_r']))
    ok = np.isfinite(ref['ff']['f2'])
    parts['ff.f2%'] = 50 * np.mean(nan(np.abs(ms['ff']['f2'] / ref['ff']['f2'] - 1), 0.3)[ok])
    for name in ('mf', 'ff'):
        for s in 'br':
            parts[f'{name}.step{s}'] = 1.0 * abs((ms[name]['lvl_' + s][0] - ms['pp']['lvl_' + s][0]) - (ref[name]['lvl_' + s][0] - ref['pp']['lvl_' + s][0]))
    return float(sum(parts.values())), parts


def reference(root):
    ref = {}
    for name, take in TAKES:
        xs = {}
        for side, mic in head.REC.items():
            x, sr = sf.read(os.path.join(root, mic, 'Kdrum_without_contact', take + '.wav'), always_2d=True)
            xs[side] = x.mean(axis=1)
        o = min(track.onset(x) for x in xs.values())
        ref[name] = measure(xs['batter'][o:], xs['resonant'][o:], sr)
        ref[name]['mix'] = mix_env(ref[name], ref[name], sr)
    return ref


if __name__ == '__main__':
    root, low, out = sys.argv[1], sys.argv[2], sys.argv[3]
    evals = int(sys.argv[4]) if len(sys.argv) > 4 else 600
    base, _ = render_kick.params([low])
    ref = reference(root)
    for name, _ in TAKES:
        r = ref[name]
        print(name, 'rec: peak ms', np.round(r['peak'], 1), 'f1', np.round(r['f1'], 1), 'd1', np.round(r['d1'], 1),
              'f2', np.round(r['f2'], 1), 'bal', round(r['bal_b'], 1), round(r['bal_r'], 1), 'mix', np.round(r['mix'], 1), flush=True)
    best = [1e9]; count = [0]

    def f(x):
        v = from_x(x)
        c, parts = cost(v, base, ref)
        count[0] += 1
        if c < best[0]:
            best[0] = c
            p = full(v, base)
            p.update({k: v[k] for k in ('v_pp', 'v_mf', 'v_ff')})
            p['fit'] = v
            json.dump(dict(cost=c, parts=parts, params=p, evals=count[0]), open(out, 'w'), indent=1)
            print(f'{count[0]:4d} {c:7.2f}  ' + ' '.join(f'{k}={x:.1f}' for k, x in parts.items())
                  + ' | ' + ' '.join(f'{k}={x:.3g}' for k, x in v.items()), flush=True)
        return c

    start = {n: s for n, s, *_ in PARAMS}
    if len(sys.argv) > 5:
        start.update({k: v for k, v in json.load(open(sys.argv[5]))['params'].get('fit', {}).items() if k in start})
    x0 = np.array([start[n] if n in LIN else np.log(start[n]) for n, *_ in PARAMS])
    step = np.array([0.1 if n in LIN else 0.3 for n, *_ in PARAMS])
    step[1] = 1.5  # K spans decades
    for round_ in range(3):
        sim = np.vstack([x0] + [x0 + step * np.eye(len(x0))[i] for i in range(len(x0))])
        r = optimize.minimize(f, x0, method='Nelder-Mead', options=dict(maxfev=evals // 3, initial_simplex=sim, xatol=1e-3, fatol=1e-2))
        x0 = r.x; step = step * 0.5
    print('done', best[0])
