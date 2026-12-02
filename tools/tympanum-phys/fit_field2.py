"""Stage C again: the contact field's measure (pulsus_struck_field.rs) from all three
strokes, in the units the ear's comparison uses (cells.py: one gain a microphone).

Per third octave from 400 Hz and per microphone: what the recording holds beyond the modal
drum, in five stretches of time (0-6, 6-20, 20-60, 60-200, 200-500 ms), is laid on the
contact force's own band — the direct part (the click) and the tail (its gain and its time
constant) — by non-negative least squares on relative errors, soft, mid and hard strokes
together; stretches where the recording is at its own noise are left out. Then the whole is
rendered and each band's two gains are brought onto the recording (six passes).

    python -I fit_field2.py <mics dir> <params.json[:key]> <out.json>

`CANTUS_FIELD_KIND=glow|tail|wire` asks for a branch by hand. **`CANTUS_FIELD_JOINT=1` fits every
feed at once** by non-negative least squares over all the windows a band can carry, instead of
choosing the single one that explains it best: the argmin writes the others as zero, and on tom 2
that is right about the band energies - the tail fits them within 3.1 dB against the glow's 11.2 -
and wrong about the level law, which needs a feed that climbs after the stick has gone. The joint
fit can answer *both*, and can still answer *one* by putting a zero where it belongs. It is not
the default until it has been judged piece by piece against `cells.py`, the decay row and the law,
because more freedom always fits the bands better and that is not the question (`MODELLING.md`
M34, M35).
"""
import sys, os, json
import numpy as np
from scipy import signal, optimize
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import render_kick, rust, track, cells, piece

SR = 48000
Q = 2.201
# the field begins where the modal drum ends: about 800 Hz on a kick, 2.5 kHz on a tom
CS = [float(c) for c in 1000 * 2.0 ** (np.arange(4 if piece.CUR.name.startswith('tom') else -1, 12) / 3)]
WIRES = piece.CUR.name == 'snare'
JOINT = os.environ.get('CANTUS_FIELD_JOINT') == '1'
TAU_SCALE = float(os.environ.get('CANTUS_FIELD_TAU_SCALE', 1.0))
WINS = [(0, 6), (6, 20), (20, 60), (60, 200), (200, 500)]
NAMES = ('pp', 'mf', 'ff')


def bp(x, hz):
    """The Rust band's twin: three RBJ band-pass sections in a row."""
    w = 2 * np.pi * hz / SR
    al = np.sin(w) / (2 * Q)
    for _ in range(3):
        x = signal.lfilter([al / (1 + al), 0, -al / (1 + al)], [1, -2 * np.cos(w) / (1 + al), (1 - al) / (1 + al)], x)
    return x


def third(x, c):
    sos = signal.butter(3, [c / 2 ** (1 / 6), min(c * 2 ** (1 / 6), 0.45 * SR)], 'bandpass', fs=SR, output='sos')
    return signal.sosfilt(sos, x)


def wins(y):
    return np.array([np.sum(y[int(a * SR / 1000):int(b * SR / 1000)] ** 2) for a, b in WINS])


def energies(x):
    return np.array([wins(third(x, c)) for c in CS])


def noise(x):
    """The recording's own floor per band, as energy per sample: 300-500 ms after a stroke
    (give it the soft take, whose highs are long gone by then; a file's end is faded and
    reads 15-20 dB under the floor)."""
    return np.array([np.mean(third(x, c)[int(0.3 * SR):int(0.5 * SR)] ** 2) for c in CS])


if __name__ == '__main__':
    root, out = sys.argv[1], sys.argv[3]
    p, sp = render_kick.params([sys.argv[2]])
    # The field's own gains go, so that the bare drum can be measured - but not the two that
    # describe the drum's glow rather than the field's level. They share the `field_` prefix and
    # were being deleted with the rest, so every refit fitted the field against a drum whose
    # glow had no time constant and was then shipped with one.
    keep = {k: p[k] for k in ('field_glow_pow', 'field_glow_tau', 'field_direct_pow',
                               'wfield_direct_pow') if k in p}
    for k in list(p):
        if k.startswith('field_') or k.startswith('wfield_'):
            del p[k]
    p.update(keep)
    bare = cells.render(p, sp, 0.7)
    g = cells.gains(root, bare)
    rec = {n: cells.recorded(root, t) for n, t in cells.TAKES}
    wl = np.array([(b - a) * SR / 1000 for a, b in WINS])
    taus = np.geomspace(0.003, 0.06, 20)
    gp = float(p.get('field_glow_pow', 2.0))
    drive = {n: np.maximum(bare[n]['power'], 0.0) ** gp for n in NAMES}
    field = dict(field_hz=CS)
    target = {}
    errs = dict(glow=[], tail=[], wire=[], joint=[])
    after = dict(b=[], r=[])
    SIDES = [(s, s[0]) for s in piece.CUR.sides]
    for side, tag in SIDES:
        direct, tail, tau_ = [], [], []
        Er = {n: energies(rec[n][side]) / g[side] ** 2 for n in NAMES}
        Nz = {n: noise(rec['pp'][side]) / g[side] ** 2 for n in NAMES}
        Em = {n: energies(bare[n][side]) for n in NAMES}
        target[side] = (Er, Nz)
        print(f'== {side}:   Hz   direct     tail   tau ms   rows  (the fit\'s error, dB)')
        for i, c in enumerate(CS):
            bf2 = {n: bp(bare[n]['force'], c) ** 2 for n in NAMES}
            ok = {n: Er[n][i] > 4 * Nz[n][i] * wl for n in NAMES}
            T = {n: np.maximum(Er[n][i] - Em[n][i], 0.0) for n in NAMES}
            good = lambda n, w: ok[n][w] and T[n][w] > 0.25 * Er[n][i][w]
            # the click: the first 6 ms (20 under 2 kHz, where a band cannot tell 6 ms), where
            # the force's own band is all there is
            dw = (0, 1) if c < 2000 else (0,)
            d = [sum(T[n][w] for w in dw) / (sum(wins(np.sqrt(bf2[n]))[w] for w in dw) + 1e-300) for n in NAMES if all(good(n, w) for w in dw)]
            # (the middle one of the strokes: a soft stroke whose force has next to nothing in
            # the band must not set the click's gain for the others)
            d2 = float(np.median(d)) if d else 0.0
            # after 20 ms: the glow (fed by the heads' excess of tension: `power`) or the tail
            # (fed by the force's own band) — both fitted, the piece takes the one that serves
            # its bands best
            rows = [(n, w) for n in NAMES for w in (2, 3, 4) if good(n, w)]
            fits = {}
            bw2 = {n: bp(bare[n]['wire'], c) ** 2 for n in NAMES} if WIRES else None
            for kind, feed in (('glow', drive), ('tail', bf2)) + ((('wire', bw2),) if WIRES else ()):
                best = None
                if len(rows) >= 3:
                    for tau in (taus if kind != 'wire' else [0.02]):
                        # (the wires' impacts are heard as they are: their force through the band)
                        te = {n: wins(np.sqrt(feed[n] if kind == 'wire' else signal.lfilter([1.0], [1.0, -np.exp(-1.0 / (tau * SR))], feed[n]))) for n in NAMES}
                        r = np.log(np.array([T[n][w] / (te[n][w] + 1e-300) for n, w in rows]))
                        err = float(np.sqrt(np.mean((r - r.mean()) ** 2)) * 4.34)
                        if best is None or err < best[0]:
                            best = (err, tau, float(np.exp(r.mean())))
                # **The decay's say over the time constant** (`CANTUS_FIELD_TAU_SCALE`). The
                # scan picks it by the band energies alone, and on the kick it picks about
                # 15 ms where the batter microphone's 2-12 kHz decay asks for a quarter of
                # that: with the glow switched off the heads give 30 ms, with it 280, and
                # the drum gives 90. The per-band structure the bands chose is kept and
                # only its scale moves, with the gain fitted again at the moved constant -
                # scaling it afterwards would break the pair the scan fitted together.
                if best and TAU_SCALE != 1.0 and kind != 'wire':
                    tau = max(best[1] * TAU_SCALE, 1e-4)
                    te = {n: wins(np.sqrt(signal.lfilter([1.0], [1.0, -np.exp(-1.0 / (tau * SR))], feed[n]))) for n in NAMES}
                    rr = np.log(np.array([T[n][w] / (te[n][w] + 1e-300) for n, w in rows]))
                    best = (float(np.sqrt(np.mean((rr - rr.mean()) ** 2)) * 4.34), tau,
                            float(np.exp(rr.mean())))
                if best and kind != 'wire' and best[2] > 25.0:
                    best = None        # a feed a hundred times the click: a band with nothing to hold on to
                fits[kind] = best if best else (0.0, 0.02, 0.0)
                if best:
                    errs[kind].append(best[0])
            # **All the feeds at once, instead of the best one** (`CANTUS_FIELD_JOINT=1`).
            # The argmin above asks which single feed explains a band and writes the others
            # as zero, and on tom 2 that is right about the band energies (the tail within
            # 3.1 dB against the glow's 11.2) and wrong about the level law, which needs a
            # feed that climbs. Non-negative least squares over the lot can answer `both`,
            # and can still answer `one` by putting zeros where they belong.
            if JOINT:
                keys = ['direct', 'tail', 'glow'] + (['wire'] if WIRES else [])
                jrows = [(n, w) for n in NAMES for w in range(len(WINS)) if good(n, w)]
                best = None
                if len(jrows) >= len(keys) + 1:
                    for tau in taus:
                        pole = [1.0, -np.exp(-1.0 / (tau * SR))]
                        col = {
                            'direct': {n: wins(np.sqrt(bf2[n])) for n in NAMES},
                            'tail': {n: wins(np.sqrt(signal.lfilter([1.0], pole, bf2[n]))) for n in NAMES},
                            'glow': {n: wins(np.sqrt(signal.lfilter([1.0], pole, drive[n]))) for n in NAMES},
                        }
                        if WIRES:
                            col['wire'] = {n: wins(np.sqrt(bw2[n])) for n in NAMES}
                        A = np.array([[col[k][n][w] for k in keys] for n, w in jrows])
                        # Each feed only where it belongs. Letting all three compete in
                        # every window is not a joint fit of the physics but a free-for-all:
                        # the tail and the glow eat the strike's energy, which the click
                        # makes, and are then wrong where they do live. The click keeps the
                        # windows the argmin gives it and the rest keep theirs, and what is
                        # actually solved together is the overlap - the tail, the glow and a
                        # snare's wires, which is where choosing one was the mistake.
                        for kk, key in enumerate(keys):
                            wins_of = dw if key == 'direct' else (2, 3, 4)
                            for rr, (_, w) in enumerate(jrows):
                                if w not in wins_of:
                                    A[rr, kk] = 0.0
                        y = np.array([T[n][w] for n, w in jrows])
                        # Relative to **what is being explained**, not to the recording's
                        # whole band. Weighting by `Er` made the late windows - where the
                        # excess is a small share of a still-loud band - count for almost
                        # nothing, which is precisely where the tail and the glow live, and
                        # the argmin it replaces weights every row alike in log. Every row
                        # here has already passed `good`, so `T` is a real share and a
                        # vanishing one cannot take over.
                        wt = 1.0 / np.maximum(y, 1e-300)
                        # (`sol`, not `g`: `g` is the microphones' gains, read once a side,
                        #  and shadowing it crashed the snare on its second microphone)
                        # The argmin's guard, which the joint fit needs just as much: a
                        # column that is next to nothing in every row can be given an
                        # enormous gain for a negligible gain in residual, and the loop
                        # that brings the field onto the recording cannot pull it back.
                        # Without it the snare's glow reached 221 000 in a band where it
                        # ships at zero, and its judge went 5.02 dB to 7.47. Columns with
                        # nothing in them are dropped, and a gain over the same 25 the
                        # argmin refuses is dropped and the rest re-solved.
                        # (no pruning by column scale: the feeds' natural sizes differ by
                        #  orders - the force's band against the heads' tension excess -
                        #  so comparing one column with the biggest deleted the glow
                        #  everywhere and cost tom 1 0.7 dB. The cap below is the guard.)
                        live = list(range(len(keys)))
                        for _ in range(len(keys)):
                            sol = np.zeros(len(keys))
                            if not live:
                                break
                            part, _ = optimize.nnls(A[:, live] * wt[:, None], y * wt)
                            sol[live] = part
                            # only the two feeds the argmin caps: the click's own gains are
                            # in the hundreds by construction, and capping them at 25 took
                            # tom 1 from 4.46 dB to 5.16 by deleting its click outright
                            over = [k for k, v in zip(live, part)
                                    if v > 25.0 and keys[k] in ('tail', 'glow')]
                            if not over:
                                break
                            live = [k for k in live if k not in over]
                        jr = np.log((A @ sol + 1e-300) / (y + 1e-300))
                        jerr = float(np.sqrt(np.mean(jr * jr)) * 4.34)
                        if best is None or jerr < best[0]:
                            best = (jerr, tau, dict(zip(keys, (float(v) for v in sol))))
                fits['joint'] = best if best else (0.0, 0.02, {k: 0.0 for k in keys})
                if best:
                    errs['joint'].append(best[0])
            after[tag].append(fits)
            err, tau, t2 = fits['glow']
            direct.append(float(np.sqrt(d2))); tail.append(float(np.sqrt(t2))); tau_.append(float(tau))
            print(f'  {c:6.0f}  {direct[-1]:8.3g} {tail[-1]:8.3g}  {tau * 1000:6.1f}   {len(d)}+{len(rows)}   ({err:.1f})')
        field[f'field_direct_{tag}'] = direct
    # (the glow unless the tail is clearly the better: a soft stroke has no glow, and none
    # in the recording either; a tail it would have)
    kind = 'glow' if not errs['tail'] or (errs['glow'] and np.mean(errs['glow']) <= np.mean(errs['tail']) + 1.0) else 'tail'
    print(f"after the click: the glow fits within {np.mean(errs['glow'] or [0]):.1f} dB, the tail within {np.mean(errs['tail'] or [0]):.1f} dB -> the {kind}")
    # (a snare's highs after the click are its wires' impacts: their own force is the feed
    # whenever it can be fitted at all)
    if WIRES and errs['wire']:
        print(f"   ... and the wires' own force within {np.mean(errs['wire']):.1f} dB -> the wires")
        kind = 'wire'
    # The branch the level law asks for, over the one the decay's shape picks: on some pieces
    # the two fit the decay within a decibel of each other, and only the high-against-low law
    # (`nonlinear.py`) can tell a feed that climbs by itself from one that follows the stick.
    if JOINT:
        print(f"all the feeds at once: the bands fit within {np.mean(errs['joint'] or [0]):.1f} dB")
    forced = os.environ.get('CANTUS_FIELD_KIND')
    if forced:
        print(f'   ... the branch asked for by hand: the {forced} (the shape chose the {kind})')
        kind = forced

    for side, tag in SIDES:
        if JOINT:
            gets = lambda f, k: float(np.sqrt(f['joint'][2].get(k, 0.0)))
            # the click too: the joint fit solves for it over every window it can read,
            # not only the first one, so its own answer is the one to write
            field[f'field_direct_{tag}'] = [gets(f, 'direct') for f in after[tag]]
            for k in ('glow', 'tail'):
                field[f'field_{k}_{tag}'] = [gets(f, k) for f in after[tag]]
            field[f'field_tau_{tag}'] = [float(f['joint'][1]) for f in after[tag]]
            if WIRES:
                field['wfield_hz'] = CS
                field[f'wfield_direct_{tag}'] = [gets(f, 'wire') for f in after[tag]]
                field[f'wfield_tail_{tag}'] = [0.0] * len(CS)
                field[f'wfield_tau_{tag}'] = [0.02] * len(CS)
            continue
        for k in ('glow', 'tail'):
            field[f'field_{k}_{tag}'] = [float(np.sqrt(f[k][2])) if k == kind else 0.0 for f in after[tag]]
        field[f'field_tau_{tag}'] = [float(f[kind if kind != 'wire' else 'glow'][1]) for f in after[tag]]
        if kind == 'wire':
            field['wfield_hz'] = CS
            field[f'wfield_direct_{tag}'] = [float(np.sqrt(f['wire'][2])) for f in after[tag]]
            field[f'wfield_tail_{tag}'] = [0.0] * len(CS)
            field[f'wfield_tau_{tag}'] = [0.02] * len(CS)
    field['field_glow_pow'] = gp
    field['field_glow_tau'] = float(p.get('field_glow_tau', 0.0))
    field['field_direct_pow'] = float(p.get('field_direct_pow', 1.0))
    if WIRES:
        field['wfield_direct_pow'] = float(p.get('wfield_direct_pow', 1.0))
    p.update(field)
    # (a gain may be brought onto the recording by 18 dB up at most: where the force has
    # nothing in a band, no gain makes the band, and it must not run away trying)
    first = {k: list(v) for k, v in p.items() if isinstance(v, list) and (k.startswith('field_') or k.startswith('wfield_'))}
    for it in range(14):
        worst = 0.0
        pinned = 0
        model = cells.render(p, sp, 0.7)
        for side, tag in SIDES:
            Er, Nz = target[side]
            Em = {n: energies(model[n][side]) for n in NAMES}
            for i in range(len(CS)):
                early = slice(0, 2) if CS[i] < 2000 else slice(0, 1)
                # every gain the fit wrote, not only the one the argmin chose: in the joint
                # fit a band can carry a click and a tail and a glow at once
                pairs = ([(f'field_direct_{tag}', early), (f'field_tail_{tag}', slice(2, 5)),
                          (f'field_glow_{tag}', slice(2, 5))]
                         + ([(f'wfield_direct_{tag}', slice(2, 5))] if WIRES else [])) if JOINT else \
                        [(f'field_direct_{tag}', early),
                         (f'wfield_direct_{tag}' if kind == 'wire' else f'field_{kind}_{tag}', slice(2, 5))]
                for key, sl in pairs:
                    if p[key][i] == 0.0:
                        continue
                    r = []
                    for n in NAMES:
                        ok = Er[n][i][sl] > 4 * Nz[n][i] * wl[sl]
                        if ok.any():
                            r.append(Er[n][i][sl][ok].sum() / Em[n][i][sl][ok].sum())
                    if not r:
                        continue
                    c = float(np.clip(np.sqrt(np.median(r)), 0.5, 2.0))        # the middle stroke's, as above
                    # The correction **applied**, not the one wanted: a band held at its
                    # ceiling wants 2.0 for ever, so reading `c` here left the loop printing
                    # 'the greatest correction 6.0 dB' for all fourteen passes without
                    # converging and without saying that anything was pinned.
                    new = min(p[key][i] * c, 8.0 * first[key][i])
                    if new < p[key][i] * c * (1.0 - 1e-9):
                        pinned += 1
                    if p[key][i] > 0.0:
                        worst = max(worst, abs(20 * np.log10(new / p[key][i])))
                    p[key][i] = new
        print(f'pass {it + 1}: the greatest correction {worst:.1f} dB'
              + (f', {pinned} band-gains held at eight times their first fit' if pinned else ''),
              flush=True)
        if worst < 0.5:
            break
    p.update({'v_' + k: v for k, v in sp.items()})
    json.dump(dict(params=p), open(out, 'w'), indent=1)
    cells.show(cells.tables(root, cells.render(p, sp, 1.1)), tuple(piece.CUR.sides) + (('mix',) if len(piece.CUR.sides) > 1 else ()))
