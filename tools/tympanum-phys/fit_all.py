"""The kick's identification against what the ear is given (cells.py): third octaves per
stretch of time, each microphone and the two summed, three strokes with one gain a
microphone — the modal drum under 400 Hz — and with it

- the rest frequencies of the three partials that name the structure (the coupled
  fundamental, the batter's (1,1), the resonant head's (1,1));
- the hard stroke's glide (the fundamental's track on the resonant side);
- the felt: the contact force's own spectrum must grow from stroke to stroke as the
  recording's upper bands do, or no linear field can follow it (soft strokes too bright:
  a snare).

Group by group (Nelder-Mead on one group of parameters at a time), rendered by the Rust
voice.

    python -I fit_all.py <mics dir> <start.json[:key]> <out.json> [sweeps] [evaluations a group] [group,group…]
"""
import sys, os, json
import numpy as np
from scipy import signal, optimize
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import head, render_kick, rust, track, pair, cells, fit_beater, late, piece, tail

SR = 48000
LOSS_HZ = [30.0, 45.0, 70.0, 100.0, 130.0, 250.0, 800.0, 2500.0, 8000.0]
NAMED = piece.CUR.named
F1_SIDE = 'resonant' if 'resonant' in piece.CUR.sides else 'batter'
F1 = piece.CUR.f1
# the cells the modal drum answers for: to 800 Hz on the kick, to 2 kHz on a tom
TOP = 14 if piece.CUR.name == 'kick' else 18
WIRES = piece.CUR.name == 'snare'
# ... and from where: under a piece's own lowest partial a close microphone holds the other
# pieces answering and the room (a snare's 40-160 Hz are the toms' and the kick's)
LOW = dict(kick=0, tom1=4, tom2=2, tom3=1, snare=6)[piece.CUR.name]
BUZZ = (4000.0, 10000.0)
BWIN = [(0, 6), (6, 20), (20, 60), (60, 200), (200, 500)]
WHATS = piece.CUR.sides + (['mix'] if len(piece.CUR.sides) > 1 else [])
# the click's bands (the first 6 ms): where the contact's own highs stand
HF = [794, 1000, 1260, 1587, 2000, 2520, 3175, 4000] if piece.CUR.name == 'kick' else [2520, 3175, 4000, 5040, 6350, 8000, 10079]
CLICK = int(0.006 * SR)
# **The tail** (round 43): the judge above reads 1.1 s, so below 130 Hz the losses were free to
# go anywhere small -- the kick's sigma at 70 Hz came out 0.69 1/s, a T60 of ten seconds, which
# only the modes with a nodal diameter ever show (they move no air for the radiation term to
# carry off). `CANTUS_TAIL_T60` is the recording's own band decay, measured by `tail.py` in its
# honest region (before a DRSKit file's fade): the soft stroke's T60 in the same band is then
# part of the cost, as |log| of the ratio, and a drum that never comes to rest is refused.
TAIL_T60 = float(os.environ.get('CANTUS_TAIL_T60', '0') or 0)
TAIL_BAND = tuple(float(x) for x in os.environ.get('CANTUS_TAIL_BAND', '45,90').split(','))
TAIL_W = float(os.environ.get('CANTUS_TAIL_W', '3'))
TAIL_SECONDS = 4.0

# name: (low, high, linear?)
SPACE = dict(
    T_b=(350, 1100, 0), sigma_b=(0.25, 0.9, 0), T_r=(900, 3000, 0), sigma_r=(0.2, 1.0, 0), depth=(0.33, 0.50, 0),
    eh_b=(1e5, 4e7, 0), eh_r=(1e5, 4e7, 0), v_pp=(0.1, 2.5, 0), v_mf=(0.6, 7.0, 0), v_ff=(2.0, 14.0, 0),
    m_beater=(0.04, 0.3, 0), K=(1e4, 1e11, 0), k_lin=(1.0, 1e8, 0), skin=(1e-6, 3e-3, 0), alpha=(1.2, 4.0, 1), mu=(0.0, 3.0, 1), r_s=(0.0, 0.12, 1),
    beater_R=(0.005, 0.08, 0), r_cmax=(0.01, 0.06, 0),
    d_mic_b=(0.005, 0.3, 0), mic_near_b=(0.02, 1.0, 1), r_mic_b=(0.0, 0.26, 1), th_mic_b=(-3.2, 3.2, 1),
    d_mic_r=(0.005, 0.4, 0), mic_near_r=(0.02, 1.0, 1), r_mic_r=(0.0, 0.26, 1), th_mic_r=(-3.2, 3.2, 1),
    rad_b=(0.5, 400, 0), rad_r=(0.5, 400, 0), rad_net=(0.05, 3000, 0), axial_loss=(0.003, 0.5, 0), loss_nl=(0.0, 30.0, 1), loss_r=(0.3, 4.0, 0),
    s30=(0.2, 6, 0), s70=(0.2, 8, 0), s100=(0.5, 14, 0), s130=(1, 25, 0), s250=(2, 40, 0), s800=(4, 80, 0), s2500=(4, 120, 0),
    ub1=(0.0, 0.4, 1), pb1=(-3.2, 3.2, 1), ub2=(0.0, 0.4, 1), pb2=(-3.2, 3.2, 1),
    w_mass=(2e-5, 0.03, 0), w_k=(2.0, 3000.0, 0), w_loss=(0.002, 1.0, 0), w_press=(1e-5, 5e-3, 0), w_kc=(1e3, 1e6, 0), w_mu=(0.0, 20.0, 1),
    ur1=(0.0, 0.4, 1), pr1=(-3.2, 3.2, 1), ur2=(0.0, 0.4, 1), pr2=(-3.2, 3.2, 1), ur3=(0.0, 0.3, 1), pr3=(-3.2, 3.2, 1),
)
GROUPS = [
    ('structure', ['T_b', 'sigma_b', 'T_r', 'sigma_r', 'depth', 'eh_b', 'eh_r']),
    ('stroke', ['v_pp', 'v_mf', 'v_ff', 'm_beater', 'K', 'alpha', 'mu', 'k_lin', 'r_s', 'beater_R', 'r_cmax']),
    ('felt', ['K', 'alpha', 'mu', 'k_lin', 'skin', 'v_pp']),
    ('ring', ['s130', 's250', 's800', 's2500', 'loss_nl', 'loss_r']),
    ('wires', ['w_mass', 'w_k', 'w_loss', 'w_press', 'w_kc', 'w_mu']),
    ('losses', ['rad_b', 'rad_r', 'rad_net', 'axial_loss', 'loss_nl', 'loss_r', 's30', 's70', 's100', 's130', 's250', 's800', 's2500']),
    ('microphones', ['d_mic_b', 'mic_near_b', 'r_mic_b', 'th_mic_b', 'd_mic_r', 'mic_near_r', 'r_mic_r', 'th_mic_r']),
    ('uneven', ['ub1', 'pb1', 'ub2', 'pb2', 'ur1', 'pr1', 'ur2', 'pr2', 'ur3', 'pr3']),
]
START = dict(skin=1e-6, k_lin=1.0, rad_net=0.1, mu=0.3, th_mic_b=0.3, th_mic_r=0.3, r_mic_r=0.08, rad_b=20.0, rad_r=20.0, loss_r=1.0,
             s30=1.0, s70=1.2, s100=3.0, s130=5.0, s250=9.0, s800=17.0, s2500=28.0,
             ub1=0.05, pb1=0.5, ub2=0.05, pb2=1.0, ur1=0.08, pr1=0.4, ur2=0.06, pr2=1.5, ur3=0.03, pr3=2.5)


def to_params(v, base):
    p = dict(base)
    for k, x in v.items():
        if k[0] in 'sup' and k[1:].isdigit() or k[:2] in ('ub', 'pb', 'ur', 'pr') or k.startswith('v_'):
            continue
        p[k] = x
    p['loss_hz'] = LOSS_HZ
    p['loss_sigma'] = [v['s30'], v['s30'], v['s70'], v['s100'], v['s130'], v['s250'], v['s800'], v['s2500'], max(45.0, v['s2500'])]
    p['uneven_b'] = [v['ub1'], v['pb1'], v['ub2'], v['pb2']]
    p['uneven_r'] = [v['ur1'], v['pr1'], v['ur2'], v['pr2'], v['ur3'], v['pr3']]
    p.update(jmix_b=16.0, jmix_r=16.0, mmax_r=10, cross=3, cross_axial=6, cross_j=20.0, axial=16)
    return p


def reference(root):
    ref = dict(f1={}, hf={})
    for name, take in cells.TAKES:
        rec = cells.recorded(root, take)
        ref['f1'][name] = fit_beater.partial(rec[F1_SIDE][24:], SR, *F1)
        ref['hf'][name] = np.array([np.sum(band(rec['batter'], c)[:CLICK] ** 2) for c in HF])
    if WIRES:
        # the buzz: the snare-side microphone's 4-10 kHz per stretch of time
        ref['buzz'] = {name: buzz(cells.recorded(root, take)['resonant']) for name, take in cells.TAKES}
    # the recording's own floor per band (300-500 ms after the soft stroke), over the click's length
    soft = cells.recorded(root, dict(cells.TAKES)['pp'])['batter']
    ref['floor'] = np.array([np.mean(band(soft, c)[int(0.3 * SR):int(0.5 * SR)] ** 2) * CLICK for c in HF])
    return ref


def band(x, c):
    sos = signal.butter(3, [c / 2 ** (1 / 6), c * 2 ** (1 / 6)], 'bandpass', fs=SR, output='sos')
    return signal.sosfilt(sos, x)


def buzz(x):
    """A signal's 4-10 kHz energy per stretch of time (BWIN), dB."""
    sos = signal.butter(4, list(BUZZ), 'bandpass', fs=SR, output='sos')
    y = signal.sosfilt(sos, x) ** 2
    return np.array([10 * np.log10(np.sum(y[int(a * SR / 1000):int(b * SR / 1000)]) + 1e-300) for a, b in BWIN])


def cost(v, base, root, ref):
    p = to_params(v, base)
    sp = dict(pp=v['v_pp'], mf=v['v_mf'], ff=v['v_ff'])
    try:
        model = cells.render(p, sp, 1.1)
    except Exception as e:      # a parameter set the voice cannot build
        return 1e3, {}
    if not all(np.all(np.isfinite(model[n]['batter'])) and np.abs(model[n]['batter']).max() > 0 for n in sp):
        return 1e3, {}
    parts = {}
    t = cells.tables(root, model)
    for what in WHATS:
        for name, _ in cells.TAKES:
            M, R = t[name, what]
            parts[f'{name}.{what[:3]}'] = float(np.nanmean(np.abs(cells.diff(M[:, LOW:TOP], R[:, LOW:TOP])))) / 3
    # the structure's three partials at rest (the soft stroke's ring)
    for hz, side in NAMED:
        x = model['pp'][side]
        f, S = late.spectrum(x, 150, 1000)
        # the peak nearest the named partial (not the strongest near it: that one changes
        # hands as anything moves, and the fit stood still in the pit it left)
        top = S[(f > 30) & (f < 8 * NAMED[0][0])].max()
        pk = [a for a, b in late.peaks(f, S, 1.15 * hz, top - 45) if a > 0.87 * hz]
        parts[f'f{hz:.0f}'] = min(100 * min(abs(np.log(a / hz)) for a in pk), 10.0) if pk else 10.0
    # the hard stroke's glide and the fundamental's fall
    for name in ('mf', 'ff'):
        f1, d1 = fit_beater.partial(model[name][F1_SIDE][24:], SR, *F1)
        rf, rd = ref['f1'][name]
        ok = np.isfinite(rf)
        nan = lambda a, big: np.where(np.isfinite(a), a, big)
        parts[name + '.f1'] = 50 * float(np.mean(nan(np.abs(f1 / rf - 1), 0.3)[ok]))
        parts[name + '.d1'] = 0.25 * float(np.mean(nan(np.abs(d1 - rd), 20.0)[ok]))
    # the felt: the force's bands grow as the recording's do
    # (the click is the force's band times one gain for all strokes: where a softer stroke's
    # recorded click stands above the take's floor the force must grow as it does; where it
    # is lost in the floor, the force must fall at least as far)
    ef = {name: np.array([np.sum(band(model[name]['force'], c)[:CLICK] ** 2) + 1e-300 for c in HF]) for name, _ in cells.TAKES}
    gain = ref['hf']['ff'] / ef['ff']
    felt = 0.0
    for name in ('pp', 'mf'):
        pred = 10 * np.log10(gain * ef[name])
        rec, floor = 10 * np.log10(ref['hf'][name]), 10 * np.log10(4 * ref['floor'])
        felt += float(np.mean(np.where(rec > floor, np.abs(pred - rec), np.maximum(pred - floor, 0.0))))
    parts['felt'] = 0.5 * felt
    if TAIL_T60 > 0:
        # the soft stroke rendered long enough to have a tail at all, on the side the recording
        # was measured on
        side = 'batter' if 'batter' in piece.CUR.sides else piece.CUR.sides[0]
        x = np.asarray(rust.render(p, sp['pp'], TAIL_SECONDS)[side], dtype=float)
        d, ts = tail.env_db(tail.band(x, SR, *TAIL_BAND), SR)
        _, t60 = tail.decay(d, ts, -5.0, -25.0)
        # a drum that does not come to rest inside the render is refused outright
        parts['tail'] = TAIL_W * (3.0 if not np.isfinite(t60)
                                  else min(abs(float(np.log(t60 / TAIL_T60))), 3.0))
    if WIRES:
        # The wires: their force's own 4-10 kHz must rise, fall and grow from stroke to stroke as
        # the snare-side microphone's buzz does (after the stick's click: from 6 ms on), one gain
        # for the three strokes (set on the hard one's 20-200 ms).
        wb = {name: buzz(model[name]['wire']) for name, _ in cells.TAKES}
        g = np.mean(ref['buzz']['ff'][2:4] - wb['ff'][2:4])
        d = [np.clip(wb[name][1:] + g, -200, 200) - ref['buzz'][name][1:] for name, _ in cells.TAKES]
        parts['buzz'] = 0.25 * float(np.mean(np.abs(np.clip(d, -40, 40))))
    return float(sum(parts.values())), parts


if __name__ == '__main__':
    root, start, out = sys.argv[1], sys.argv[2], sys.argv[3]
    sweeps = int(sys.argv[4]) if len(sys.argv) > 4 else 2
    evals = int(sys.argv[5]) if len(sys.argv) > 5 else 120
    only = sys.argv[6].split(',') if len(sys.argv) > 6 else None
    base, sp = render_kick.params([start])
    for k in list(base):
        if k.startswith('field_'):
            del base[k]
    v = dict(START)
    v.update(piece.CUR.start)
    SPACE.update(piece.CUR.space)
    # other bounds for one run: CANTUS_SPACE='{"sigma_r": [0.2, 0.45, 0]}'
    SPACE.update({k: tuple(x) for k, x in json.loads(os.environ.get('CANTUS_SPACE', '{}')).items()})
    prev = json.load(open(start.split('.json')[0] + '.json')).get('fit', {}) if os.path.exists(start.split('.json')[0] + '.json') else {}
    for k in SPACE:
        if k in prev:
            v[k] = prev[k]
        elif k in base and k not in v:
            v[k] = base[k]
        elif k.startswith('v_'):
            v[k] = sp[k[2:]]
    for k, (lo, hi, _) in SPACE.items():
        if k in v:
            v[k] = min(max(v[k], lo), hi)
    ref = reference(root)
    best = [1e9]; count = [0]

    def run(names):
        def enc(k, x):
            lo, hi, lin = SPACE[k]
            return x if lin else np.log(max(x, lo))

        def dec(k, x):
            lo, hi, lin = SPACE[k]
            return float(np.clip(x if lin else np.exp(x), lo, hi))

        def f(x):
            w = dict(v)
            for k, xi in zip(names, x):
                w[k] = dec(k, xi)
            c, parts = cost(w, base, root, ref)
            count[0] += 1
            if c < best[0]:
                best[0] = c
                p = to_params(w, base)
                p.update({k: w[k] for k in ('v_pp', 'v_mf', 'v_ff')})
                json.dump(dict(cost=c, parts=parts, params=p, fit=w, evals=count[0]), open(out, 'w'), indent=1)
                print(f'{count[0]:5d} {c:7.2f}  ' + ' '.join(f'{k}={x:.1f}' for k, x in parts.items()), flush=True)
                f.best = dict(w)
            return c
        f.best = dict(v)
        x0 = np.array([enc(k, v[k]) for k in names])
        step = np.array([(0.12 * (SPACE[k][1] - SPACE[k][0]) if SPACE[k][2] else 0.25) for k in names])
        sim = np.vstack([x0] + [x0 + step * np.eye(len(x0))[i] for i in range(len(x0))])
        optimize.minimize(f, x0, method='Nelder-Mead', options=dict(maxfev=evals, initial_simplex=sim, xatol=1e-3, fatol=1e-2))
        return f.best

    for s in range(sweeps):
        for label, names in GROUPS:
            if only and label not in only:
                continue
            print(f'-- sweep {s + 1}, {label}', flush=True)
            v = run(names)
            print('   ' + ' '.join(f'{k}={v[k]:.4g}' for k in names), flush=True)
    print('done', best[0])
