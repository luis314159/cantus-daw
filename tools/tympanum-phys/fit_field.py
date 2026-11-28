"""Stage C: the contact field's measure (pulsus_struck_field.rs) — per third octave from
400 Hz and per microphone, the direct gain (the click: the force through the band), the
tail's gain and its time constant — from what the struck drum leaves of the recording
(residual.py), the mid and the hard take together. Closed form, band by band: the tail from
the three stretches after 5 ms, the direct part from what is left of the first 5 ms.

    python -I fit_field.py <mics dir> <params.json[:key]> <out.json>
"""
import sys, os, json
import numpy as np
from scipy import signal
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import render_kick, rust, track, residual

Q = 2.201          # three sections in a row: pulsus_struck_field.rs
SR = 48000
FIT = ('mf', 'ff')


def bp(x, hz):
    """The Rust band's twin (RBJ band-pass, peak gain 1)."""
    w = 2 * np.pi * hz / SR
    al = np.sin(w) / (2 * Q)
    for _ in range(3):
        x = signal.lfilter([al / (1 + al), 0, -al / (1 + al)], [1, -2 * np.cos(w) / (1 + al), (1 - al) / (1 + al)], x)
    return x


def tail_energy(bf2, tau):
    return signal.lfilter([1.0], [1.0, -np.exp(-1.0 / (tau * SR))], bf2)


if __name__ == '__main__':
    root, out = sys.argv[1], sys.argv[3]
    p, sp = render_kick.params([sys.argv[2]])
    for k in list(p):
        if k.startswith('field_'):
            del p[k]
    res = residual.analyse(root, p, sp)
    forces = {}
    for name in FIT:
        o = rust.render(p, sp[name], 0.5)
        k = max(track.onset(o['batter']) - 24, 0)
        forces[name] = o['force'][k:]
    wins = [(int(a * SR / 1000), int(b * SR / 1000)) for a, b in residual.WINS]
    taus = np.geomspace(0.003, 0.4, 40)
    field = dict(field_hz=[float(c) for c in residual.CS])
    for side, tag in (('batter', 'b'), ('resonant', 'r')):
        direct, tail, tau_ = [], [], []
        print(f'== {side}:   Hz   direct   tail    tau ms   (the fit\'s error over the later stretches, dB)')
        for i, c in enumerate(residual.CS):
            bf2 = {n: bp(forces[n], c) ** 2 for n in FIT}
            best = None
            for tau in taus:
                pred = np.array([[tail_energy(bf2[n], tau)[a:b].sum() + 1e-300 for a, b in wins] for n in FIT])
                meas = np.array([res[n, side][0][i] for n in FIT])
                ok = meas[:, 1:] > 1e-20
                if ok.sum() < 4:        # the model already has most of it: nothing to add
                    break
                d = np.log(meas[:, 1:] / pred[:, 1:])[ok]
                g2 = np.exp(d.mean())
                err = np.sqrt(np.mean((d - d.mean()) ** 2))
                if best is None or err < best[0]:
                    best = (err, tau, g2, pred, meas)
            if best is None:
                direct.append(0.0); tail.append(0.0); tau_.append(0.02)
                print(f'  {c:6.0f}   (the model already has it)')
                continue
            err, tau, g2, pred, meas = best
            left = np.array([max(meas[j, 0] - g2 * pred[j, 0], 0.0) / (bf2[n][wins[0][0]:wins[0][1]].sum() + 1e-300) for j, n in enumerate(FIT)])
            d2 = float(np.exp(np.mean(np.log(left + 1e-300)))) if (left > 0).all() else float(left.mean())
            direct.append(float(np.sqrt(d2))); tail.append(float(np.sqrt(g2))); tau_.append(float(tau))
            print(f'  {c:6.0f}  {direct[-1]:8.3g} {tail[-1]:8.3g}  {tau * 1000:6.1f}   ({err * 4.34:.1f})')
        field[f'field_direct_{tag}'], field[f'field_tail_{tag}'], field[f'field_tau_{tag}'] = direct, tail, tau_
    p.update(field)
    # The bands' skirts overlap and the drum's own modes share the upper bands: render with
    # the field and bring each band's two parts onto the recording's (ten passes).
    for it in range(10):
        worst = 0.0
        outs = {}
        for name in FIT:
            o = rust.render(p, sp[name], 0.5)
            k = max(track.onset(o['batter']) - 24, 0)
            outs[name] = {s_: residual.energies(o[s_][k:], SR) for s_ in ('batter', 'resonant')}
        for side, tag in (('batter', 'b'), ('resonant', 'r')):
            for i in range(len(residual.CS)):
                # the recording in the model's units: the residual plus the plain model
                rec = [res[n, side][0][i] / np.maximum(1 - np.minimum(res[n, side][2][i], 0.999999), 1e-6) for n in FIT]
                rec = [np.where(res[n, side][2][i] >= 1, np.nan, r) for n, r in zip(FIT, rec)]
                for key, sl in ((f'field_direct_{tag}', slice(0, 1)), (f'field_tail_{tag}', slice(1, 4))):
                    if p[key][i] == 0.0:
                        continue
                    r = [np.nansum(rr[sl]) / outs[n][side][i][sl].sum() for n, rr in zip(FIT, rec) if np.isfinite(rr[sl]).any()]
                    if not r:
                        continue
                    c = float(np.clip(np.sqrt(np.exp(np.mean(np.log(np.maximum(r, 1e-12))))), 0.4, 2.5))
                    p[key][i] *= c
                    worst = max(worst, abs(20 * np.log10(c)))
        print(f'pass {it + 1}: the greatest correction {worst:.1f} dB')
    p.update({'v_' + k: v for k, v in sp.items()})
    json.dump(dict(params=p), open(out, 'w'), indent=1)
