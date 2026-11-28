"""Identify a two-head drum's low structure from decompose.py's table: the tensions, the
heads' masses, the shell's depth and the port (or none) that put the m = 0 system's modes
where the recording has them, each with the recorded balance between the batter-side and
the resonant-side microphone. The linear system only (no render): heads, the air spring,
the air column's axial modes as masses, the port's plug.

    python -I ident_low.py            (DRSKit's kick: the targets below)
"""
import sys, os, json
import numpy as np
from scipy import linalg, optimize, special
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import head

# DRSKit's kick, soft take (decompose.py): Hz, dB at the back mic, dB at the front mic
# (each re that mic's strongest).
TARGET = [(44.1, 0.0, -10.6), (65.6, -13.4, 0.0), (121.0, -6.3, -3.6)]
A = 0.279
HARD = (60.9, 81.4)


def system(v, nmodes=10, nax=4, gb=1.0, gr=1.0):
    a = A
    port = v['port_r'] > 0.005
    jz = special.jn_zeros(0, nmodes)
    area = np.pi * a * a
    norm = special.jv(1, jz) ** 2
    vol = 2 * special.jv(1, jz) / jz
    k0 = area * norm * (jz / a) ** 2
    S = area * vol
    mb = (v['sigma_b'] + 2 * head.RHO0 * a / jz) * area * norm
    mr = (v['sigma_r'] + 2 * head.RHO0 * a / jz) * area * norm
    V = area * v['depth']
    kair = head.RHO0 * head.C0 ** 2 / V
    n = 2 * nmodes + 1 + nax
    M = np.zeros(n); K = np.zeros((n, n))
    ib, ir, ip = slice(0, nmodes), slice(nmodes, 2 * nmodes), 2 * nmodes
    M[ib], M[ir] = mb, mr
    K[ib, ib] = np.diag(gb * v['T_b'] * k0); K[ir, ir] = np.diag(gr * v['T_r'] * k0)
    Ap = np.pi * v['port_r'] ** 2 if port else 0.0
    M[ip] = head.RHO0 * Ap * (0.001 + 1.7 * v['port_r']) if port else 1.0
    if not port:
        K[ip, ip] = 1.0
    s = np.zeros(n); s[ib] = S; s[ir] = -S; s[ip] = -Ap
    K += kair * np.outer(s, s)
    for q in range(1, nax + 1):
        wn = np.pi * head.C0 * q / v['depth']
        sg = (-1.0) ** q
        u = np.zeros(n); u[ib] = S; u[ir] = -sg * S; u[ip] = -sg * Ap
        u[2 * nmodes + q] = -1.0
        K += 2 * kair * np.outer(u, u)
        M[2 * nmodes + q] = 2 * kair / wn ** 2
    w2, X = linalg.eigh(K, np.diag(M))
    f = np.sqrt(np.maximum(w2, 0)) / (2 * np.pi)
    # a soft stroke at the centre: every m = 0 batter mode's shape there is 1
    # ... through a soft beater's long contact: a half-sine `tau` long low-passes the force
    ft = f * v['tau']
    force = np.abs(np.cos(np.pi * ft)) / np.maximum(np.abs(1 - (2 * ft) ** 2), 1e-3)
    exc = X[ib].sum(axis=0) * force
    # mics: the heads' volume acceleration (plus the port's at the front)
    back = np.abs(f * exc * (S @ X[ib]))
    front = np.abs(f * exc * (S @ X[ir] + v['port_mix'] * Ap * X[ip]))
    return f, back, front


def cost(x, names, fixed):
    v = dict(fixed); v.update({n: float(np.exp(xi)) for n, xi in zip(names, x)})
    f, back, front = system(v)
    lo = f < 200
    f, back, front = f[lo], back[lo], front[lo]
    if len(f) < 2:
        return 1e3
    c = 0.0
    used = []
    for hz, db_b, db_f in TARGET:
        k = int(np.argmin(np.abs(np.log(f / hz))))
        used.append(k)
        c += 100 * abs(np.log(f[k] / hz))                   # 1 a per cent
    if len(set(used)) < 3:
        return 1e3
    k0, k1, k2 = used
    c += 0.15 * abs(20 * np.log10(back[k2] / back[k0] + 1e-12) - TARGET[2][1])
    c += 0.15 * abs(20 * np.log10(front[k2] / front[k1] + 1e-12) - TARGET[2][2])
    c += 0.3 * abs(20 * np.log10(back[k1] / back[k0] + 1e-12) - (TARGET[1][1] - TARGET[0][1]))
    c += 0.3 * abs(20 * np.log10(front[k0] / front[k1] + 1e-12) - (TARGET[0][2] - TARGET[1][2]))
    # the hard stroke (the recording's first 70 ms, both mics): the two low partials at
    # 60.9 and 81.4 Hz, the heads' tensions raised by the stretch (gb, gr free)
    fh, _, _ = system(v, gb=v['g_b'], gr=v['g_r'])
    fh = fh[fh > 30]
    if len(fh) < 2:
        return 1e3
    c += 100 * abs(np.log(fh[0] / HARD[0])) + 100 * abs(np.log(fh[1] / HARD[1]))
    # the batter is the one struck: it stretches at least as much as the resonant head
    c += 20 * max(0.0, np.log(v['g_r'] / v['g_b']))
    # nothing else as strong under 40 Hz or between (the recording has none within 20 dB)
    for k in range(len(f)):
        if k in used or f[k] > 160:
            continue
        for mic, top in ((back, back[k0]), (front, front[k1])):
            over = 20 * np.log10(mic[k] / top + 1e-12) + 15
            if over > 0:
                c += 0.3 * over
    return c


def show(v):
    f, back, front = system(v)
    lo = f < 200
    print('   Hz    back dB  front dB')
    for fk, b, fr in zip(f[lo], back[lo], front[lo]):
        print(f' {fk:6.1f}  {20 * np.log10(b / back[lo].max() + 1e-12):7.1f}  {20 * np.log10(fr / front[lo].max() + 1e-12):7.1f}')


if __name__ == '__main__':
    out = {}
    for label, names, fixed in (
        ('no port', ['T_b', 'T_r', 'sigma_b', 'sigma_r', 'depth', 'tau', 'g_b', 'g_r'], dict(port_r=0.0, port_mix=1.0)),
        ('a port', ['T_b', 'T_r', 'sigma_b', 'sigma_r', 'depth', 'tau', 'g_b', 'g_r', 'port_r', 'port_mix'], {}),
    ):
        bounds = dict(T_b=(200, 4000), T_r=(200, 4000), sigma_b=(0.2, 1.6), sigma_r=(0.15, 1.6),
                      depth=(0.30, 0.56), tau=(0.004, 0.04), g_b=(1.0, 6.0), g_r=(1.0, 6.0), port_r=(0.01, 0.13), port_mix=(0.05, 20.0))
        b = [(np.log(bounds[n][0]), np.log(bounds[n][1])) for n in names]
        r = optimize.differential_evolution(cost, b, args=(names, fixed), seed=1, maxiter=400, tol=1e-8, popsize=30)
        v = dict(fixed); v.update({n: float(np.exp(x)) for n, x in zip(names, r.x)})
        print(f'== {label}: cost {r.fun:.2f}  ' + ' '.join(f'{k}={x:.3g}' for k, x in v.items()))
        show(v)
        fh, _, _ = system(v, gb=v['g_b'], gr=v['g_r'])
        print('   hard stroke:', np.round(fh[(fh > 30) & (fh < 200)], 1))
        out[label] = dict(cost=float(r.fun), params=v)
    json.dump(out, open('F:/projects/cantus-work/tympanum-r43/kick-low-2.json', 'w'), indent=1)
