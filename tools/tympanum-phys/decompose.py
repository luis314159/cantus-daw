"""A recorded drum hit taken apart (the owner's method, round 43: reverse-engineer the
recording — what is what, and what each part gives — before fitting any physics to it).

For one articulation of a multi-mic kit:

1. **the modes** under `--fmax` (ESPRIT on the decimated soft take, where nothing glides):
   each one's frequency, T60 and its amplitude at every microphone — which head, which
   side, how well it radiates;
2. **what the modes explain**: per third octave, the share of each mic's energy that the
   modes carry, and the residual split in time — the first 20 ms (the contact), the rest
   (the dense field, the room), and the take's own noise;
3. **across levels**: each band's growth from the soft take to the hard one against the
   fundamental band's (what grows as the stroke does is linear; what grows faster is the
   contact stiffening; what moves in frequency is the tension).

    python -I decompose.py <mics dir> <articulation> <soft> <mid> <hard> [--mics a,b,c] [--fmax 1200] [--json out]
"""
import sys, os, json, argparse
import numpy as np, soundfile as sf
from scipy import signal


def load(root, mic, art, take):
    x, sr = sf.read(os.path.join(root, mic, art, take + '.wav'), always_2d=True)
    return x.mean(axis=1), sr


def onset(x):
    e = np.abs(x)
    return int(np.argmax(e > 0.03 * e.max()))


def esprit(xs, order):
    """Poles shared by the signals `xs` (rows): complex z, by ESPRIT on their stacked Hankel
    matrices."""
    n = xs.shape[1]
    L = n // 3
    H = np.vstack([np.lib.stride_tricks.sliding_window_view(x, n - L + 1) for x in xs])
    U, s, _ = np.linalg.svd(H.T, full_matrices=False)
    U = U[:, :order]
    Z = np.linalg.lstsq(U[:-1], U[1:], rcond=None)[0]
    return np.linalg.eigvals(Z), s


def thirds_power(x, sr, cs):
    S = np.abs(np.fft.rfft(x, 1 << 17)) ** 2
    f = np.fft.rfftfreq(1 << 17, 1 / sr)
    return np.array([S[(f >= c / 2 ** (1 / 6)) & (f < c * 2 ** (1 / 6))].sum() + 1e-30 for c in cs])


ap = argparse.ArgumentParser()
ap.add_argument('root'); ap.add_argument('art'); ap.add_argument('soft'); ap.add_argument('mid'); ap.add_argument('hard')
ap.add_argument('--mics', default='Kdrum_back,Kdrum_front,OH,Amb')
ap.add_argument('--fmax', type=float, default=1200.0)
ap.add_argument('--order', type=int, default=120)
ap.add_argument('--json')
a = ap.parse_args()
mics = a.mics.split(',')
report = {}

# 1. the modes, on the soft take
raw = {m: load(a.root, m, a.art, a.soft) for m in mics}
sr = raw[mics[0]][1]
o = onset(raw[mics[0]][0])
dec = max(1, int(sr / (2.5 * a.fmax)))
srd = sr / dec
start, span = int(0.025 * sr), int(0.7 * sr)
seg = {m: signal.decimate(raw[m][0][o + start:o + start + span], dec, ftype='fir', zero_phase=True) for m in mics}
n = min(len(s) for s in seg.values())
X = np.array([seg[m][:n] / (np.abs(seg[m][:n]).max() + 1e-12) for m in mics])
z, sv = esprit(X, a.order)
f = np.angle(z) * srd / (2 * np.pi)
d = -np.log(np.abs(z) + 1e-12) * srd  # 1/s
keep = (f > 20) & (f < a.fmax) & (d > 0.3) & (d < 200)
f, d, z = f[keep], d[keep], z[keep]
# amplitudes per mic: least squares on the pair z, conj(z)
t = np.arange(n)
B = np.hstack([z[None, :] ** t[:, None], np.conj(z)[None, :] ** t[:, None]])
amps = {}
model = {}
for m in mics:
    c = np.linalg.lstsq(B, seg[m][:n].astype(complex), rcond=None)[0]
    amps[m] = 2 * np.abs(c[:len(z)])
    model[m] = np.real(B @ c)
ref = max(amps[mics[0]].max(), 1e-12)
order = np.argsort(f)
strong = [k for k in order if max(amps[m][k] / amps[m].max() for m in mics) > 0.03]
print(f'== modes under {a.fmax:.0f} Hz (soft take {a.soft}; {len(strong)} within 30 dB on some mic)')
print('   Hz     T60 s  ' + '  '.join(f'{m[-8:]:>8}' for m in mics) + '   (dB re each mic\'s strongest)')
rows = []
for k in strong:
    lv = [20 * np.log10(amps[m][k] / amps[m].max() + 1e-12) for m in mics]
    print(f' {f[k]:7.1f}  {6.91 / d[k]:5.2f}  ' + '  '.join(f'{x:8.1f}' for x in lv))
    rows.append(dict(hz=float(f[k]), t60=float(6.91 / d[k]), db={m: float(x) for m, x in zip(mics, lv)}))
report['modes'] = rows

# 2. what the modes explain (soft take, the analysed window), and the residual in time
cs = 1000 * 2.0 ** (np.arange(-14, 12) / 3)
print('\n== share of each mic\'s energy the modes carry, by third octave (soft take, 25-725 ms)')
csd = cs[cs < 0.8 * a.fmax]
print('   Hz    ' + '  '.join(f'{m[-8:]:>8}' for m in mics))
for i, c in enumerate(csd):
    sh = []
    for m in mics:
        pt = thirds_power(seg[m][:n], srd, csd)[i]
        pr = thirds_power(seg[m][:n] - model[m], srd, csd)[i]
        sh.append(100 * max(0.0, 1 - pr / pt))
    print(f' {c:6.0f}  ' + '  '.join(f'{x:7.0f}%' for x in sh))

print('\n== per band and take: the energy in 0-20 ms, 20-200 ms, 200 ms on, and the take\'s noise (dB re the band\'s whole)')
BANDS = [(30, 120), (120, 400), (400, 1500), (1500, 4000), (4000, 12000)]
bandrep = {}
for take in (a.soft, a.mid, a.hard):
    for m in mics[:3]:
        x, sr = load(a.root, m, a.art, take)
        o = onset(load(a.root, mics[0], a.art, take)[0])
        pre = x[max(0, o - int(0.05 * sr)):max(1, o - int(0.003 * sr))]
        x = x[max(0, o - int(0.001 * sr)):]
        line = []
        for lo, hi in BANDS:
            sos = signal.butter(4, [lo, min(hi, 0.45 * sr)], 'bandpass', fs=sr, output='sos')
            y = signal.sosfilt(sos, x) ** 2
            tot = y.sum() + 1e-30
            e = [y[:int(0.02 * sr)].sum(), y[int(0.02 * sr):int(0.2 * sr)].sum(), y[int(0.2 * sr):].sum()]
            tail = signal.sosfilt(sos, x[-int(0.2 * sr):]) ** 2
            noise = tail.mean() * len(x)
            line.append(' '.join(f'{10 * np.log10(v / tot + 1e-12):5.0f}' for v in e + [noise]))
            bandrep[f'{take}.{m}.{lo}-{hi}'] = [float(10 * np.log10(v / tot + 1e-12)) for v in e + [noise]]
        print(f' {take} {m[-8:]:>8} | ' + ' | '.join(line))
report['bands'] = bandrep

# 3. across levels
print('\n== growth from the soft take, per band, less the 30-120 Hz band\'s growth (dB; 0 = linear)')
for m in mics[:3]:
    lv = {}
    for take in (a.soft, a.mid, a.hard):
        x, sr = load(a.root, m, a.art, take)
        o = onset(load(a.root, mics[0], a.art, take)[0])
        x = x[max(0, o - int(0.001 * sr)):o + int(0.3 * sr)]
        lv[take] = [10 * np.log10(np.sum(signal.sosfilt(signal.butter(4, [lo, min(hi, 0.45 * sr)], 'bandpass', fs=sr, output='sos'), x) ** 2) + 1e-30) for lo, hi in BANDS]
    for take in (a.mid, a.hard):
        g = np.array(lv[take]) - np.array(lv[a.soft])
        print(f' {m[-8:]:>8} {a.soft}->{take}: low band {g[0]:+5.1f} dB; others re it: ' + ' '.join(f'{x - g[0]:+5.1f}' for x in g[1:]))
        report[f'growth.{m}.{take}'] = [float(x) for x in g]
if a.json:
    json.dump(report, open(a.json, 'w'), indent=1)
