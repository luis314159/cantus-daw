"""The low structure again, with the room microphone as the judge of what radiates.

A partial that stands in the room microphone moves air: an m = 0 mode of the coupled heads.
One that rings long on a close microphone and is missing in the room has nodal diameters: a
head's own (m >= 1) mode, and the close microphone it stands on says whose. DRSKit's kick
(decompose.py, the soft take; `who.py` for the room):

    radiating (Amb within 15 dB of its top): 44.1, 70.3, 100.3, 118.2, 145.0 Hz
    not radiating, long: 64.6 (6.2 s, batter side), 88.0 (4.1 s, resonant side), 86.1,
        96.7 (batter side), 109.4, 115.0, 131.9/134.1 (resonant side), 154.5, 157.5, 160.3

(ident_low.py took 65.6 Hz — the same partial as 64.6, its glide's short twin in ESPRIT —
for an m = 0 mode, and found a batter of 1.4 kg/m^2.)

Fitted: the m = 0 system on the radiating set and each head's (1,1) on its long partial, for
both ways of handing 64.6 and 88.0 to the heads; the rest of the long partials decide.

    python -I ident_low2.py [out.json]
"""
import sys, os, json
import numpy as np
from scipy import optimize
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ident_low
from ident_low import f_mn, A
import head
from scipy import linalg, special


def modes(v, nmodes=10, nax=4):
    """ident_low.modes with a port in the resonant head: a plug of air (area Ap, length
    1.7 r) whose volume adds to that head's."""
    a = A
    jz = special.jn_zeros(0, nmodes)
    area = np.pi * a * a
    norm = special.jv(1, jz) ** 2
    vol = 2 * special.jv(1, jz) / jz
    k0 = area * norm * (jz / a) ** 2
    S = area * vol
    mb = (v['sigma_b'] + 2 * head.RHO0 * a / jz) * area * norm
    mr = (v['sigma_r'] + 2 * head.RHO0 * a / jz) * area * norm
    kair = head.RHO0 * head.C0 ** 2 / (area * v['depth'])
    pr = v.get('port_r', 0.0)
    np_ = 1 if pr > 0 else 0
    n = 2 * nmodes + np_ + nax
    M = np.zeros(n); K = np.zeros((n, n))
    ib, ir = slice(0, nmodes), slice(nmodes, 2 * nmodes)
    M[ib], M[ir] = mb, mr
    K[ib, ib] = np.diag(v['T_b'] * k0); K[ir, ir] = np.diag(v['T_r'] * k0)
    s = np.zeros(n); s[ib] = S; s[ir] = -S
    if np_:
        ap = np.pi * pr * pr
        s[2 * nmodes] = -ap
        M[2 * nmodes] = head.RHO0 * ap * (v.get('port_len', 0.001) + 1.7 * pr)
    K += kair * np.outer(s, s)
    for q in range(1, nax + 1):
        wn = np.pi * head.C0 * q / v['depth']
        sg = (-1.0) ** q
        u = np.zeros(n); u[ib] = S; u[ir] = -sg * S
        if np_:
            u[2 * nmodes] = -sg * ap
        u[2 * nmodes + np_ + q - 1] = -1.0
        K += 2 * kair * np.outer(u, u)
        M[2 * nmodes + np_ + q - 1] = 2 * kair / wn ** 2
    w2, X = linalg.eigh(K, np.diag(M))
    f = np.sqrt(np.maximum(w2, 0)) / (2 * np.pi)
    net = -(X.T @ s)        # the volume pushed out of the drum, per mode
    return f, X, (mb, mr, k0, S, jz, ib, ir), net

# 70.3 Hz is the room's (c / 2H for a 2.44 m ceiling: it does not glide, the held beater does
# not touch it, both kick microphones hear it alike, the low ones most): not a target.
M0 = [(44.1, 100), (118.2, 40), (145.0, 40)]
LONG = [86.1, 96.7, 109.4, 115.0, 131.9, 134.1, 154.5, 157.5, 160.3, 174.5]
ZS = [('(1,1)', 3.8317), ('(2,1)', 5.1356), ('(3,1)', 6.3802), ('(1,2)', 7.0156), ('(4,1)', 7.5883),
      ('(2,2)', 8.4172), ('(5,1)', 8.7715), ('(3,2)', 9.7610), ('(6,1)', 9.9361), ('(1,3)', 10.1735)]


def cost(x, names, f11, parts=False):
    v = {n: float(np.exp(xi)) for n, xi in zip(names, x)}
    f, _, _, _ = modes(v)
    f = f[f > 20]
    # each radiating partial on its nearest mode, and no mode under 150 Hz without a partial
    p = {f'm{hz:.0f}': w * float(np.min(np.abs(np.log(f / hz)))) for hz, w in M0}
    tg = np.array([hz for hz, _ in M0])
    p['b11'] = 100 * abs(np.log(f_mn(v['T_b'], v['sigma_b'], 3.8317) / f11[0]))
    p['r11'] = 100 * abs(np.log(f_mn(v['T_r'], v['sigma_r'], 3.8317) / f11[1]))
    return p if parts else sum(p.values())


def show(v):
    f, X, (mb, mr, k0, S, jz, ib, ir), net = modes(v)
    print('   m = 0 modes:', np.round(f[:8], 1), ' against', [hz for hz, _ in M0])
    for i in range(6):
        x = X[:, i]
        kb, kr = np.dot(mb, x[ib] ** 2), np.dot(mr, x[ir] ** 2)
        print(f'   {f[i]:6.1f} Hz: kinetic energy batter {kb:.2f}, resonant {kr:.2f}, air {1 - kb - kr:.2f}; '
              f'volume batter {np.dot(S, x[ib]):+.3f}, resonant {np.dot(S, x[ir]):+.3f}, net out {net[i]:+.3f}')
    own = []
    for nm, T, s in (('batter', v['T_b'], v['sigma_b']), ('resonant', v['T_r'], v['sigma_r'])):
        fs = [f_mn(T, s, j) for _, j in ZS]
        own += fs[1:]
        print(f'   {nm}: uncoupled (0,1) {f_mn(T, s, 2.4048):.1f}  ' + '  '.join(f'{z} {x:.1f}' for (z, _), x in zip(ZS, fs)))
    own = np.array(own)
    miss = [float(np.min(np.abs(np.log(own / hz))) * 100) for hz in LONG]
    print('   the long partials ' + ', '.join(f'{hz}' for hz in LONG) + ': nearest own mode off by '
          + ', '.join(f'{m:.1f}' for m in miss) + f' % (mean {np.mean(miss):.2f})')
    return float(np.mean(miss))


if __name__ == '__main__':
    names = ['T_b', 'T_r', 'sigma_b', 'sigma_r', 'depth', 'port_r']
    out = {}
    for label, f11 in (('batter (1,1) 64.6, resonant (1,1) 88.0', (64.6, 88.0)),
                       ('batter (1,1) 88.0, resonant (1,1) 64.6', (88.0, 64.6))):
        bounds = dict(T_b=(100, 8000), T_r=(100, 8000), sigma_b=(0.2, 1.0), sigma_r=(0.15, 1.0), depth=(0.33, 0.50), port_r=(0.001, 0.14))
        bb = [(np.log(bounds[n][0]), np.log(bounds[n][1])) for n in names]
        r = optimize.differential_evolution(cost, bb, args=(names, f11), seed=1, maxiter=300, tol=1e-8, popsize=20)
        v = {n: float(np.exp(x)) for n, x in zip(names, r.x)}
        print(f'== {label}: cost {r.fun:.2f}  ' + ' '.join(f'{k}={x:.4g}' for k, x in v.items()), flush=True)
        print('   parts:', {k: round(float(x), 2) for k, x in cost(r.x, names, f11, parts=True).items()})
        miss = show(v)
        out[label] = dict(cost=float(r.fun), long_miss=miss, params=v)
    if len(sys.argv) > 1:
        json.dump(out, open(sys.argv[1], 'w'), indent=1)
