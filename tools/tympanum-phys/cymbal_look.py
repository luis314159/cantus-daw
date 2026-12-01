"""A first look at a recorded cymbal (round 43/44: the plates): what a plate model must make.

For an articulation on one microphone, at its softest, middle and hardest takes:

- the level, and how each octave grows from the soft take to the hard one against the
  whole (a linear plate grows alike in every band; a plate driven hard hands energy up);
- per octave, when the band peaks and how long it lasts (T30): the swell and the wash;
- the spectral centroid over time;
- the partials under 3 kHz that stand out of the late spectrum (how dense the plate's modes
  are: about `S / (2h) * sqrt(12 rho (1 - nu^2) / E)` a hertz for a flat plate).

    python -I cymbal_look.py <mics dir> <articulation> <microphone>
    python -I cymbal_look.py --file <any.wav> [...]   # a render, looked at the same way
"""
import sys, os, glob
import numpy as np, soundfile as sf
from scipy import signal

OCT = [125, 250, 500, 1000, 2000, 4000, 8000, 16000]


def onset(x):
    e = np.abs(x)
    return int(np.argmax(e > 0.03 * e.max()))


def band(x, sr, c):
    hi = min(c * 2 ** 0.5, 0.45 * sr)
    return signal.sosfilt(signal.butter(4, [c / 2 ** 0.5, hi], 'bandpass', fs=sr, output='sos'), x)


def t30(y, sr):
    e = np.cumsum((y ** 2)[::-1])[::-1]
    d = 10 * np.log10(e / e[0] + 1e-30)
    a, b = np.argmax(d < -5), np.argmax(d < -35)
    return 2 * (b - a) / sr if b > a else float('nan')


def peak_ms(y, sr):
    env = np.abs(signal.hilbert(y[:int(0.6 * sr)]))
    k = max(1, int(0.002 * sr))
    env = np.convolve(env, np.ones(k) / k, 'same')
    return np.argmax(env) / sr * 1000


def centroid(x, sr, a, b):
    s = x[int(a * sr / 1000):int(b * sr / 1000)]
    if len(s) < 64:
        return float('nan')
    S = np.abs(np.fft.rfft(s * np.hanning(len(s)))) ** 2
    f = np.fft.rfftfreq(len(s), 1 / sr)
    return float(np.sum(f * S) / (np.sum(S) + 1e-30))


def look(p, label=None):
    """One file, looked at the way a recorded cymbal is. Returns its octave levels."""
    x, sr = sf.read(p, always_2d=True)
    x = x[:, 0]
    x = x[max(onset(x) - 48, 0):]
    name = label or os.path.basename(p)[:-4]
    bands = [band(x, sr, c) for c in OCT]
    e = np.array([10 * np.log10(np.sum(b[:int(1.0 * sr)] ** 2) + 1e-30) for b in bands])
    pk = 20 * np.log10(np.abs(x).max() + 1e-12)
    rms = 10 * np.log10(np.mean(x[:sr] ** 2) + 1e-30)
    # The crest over the first second, and over the sustain alone (50-1000 ms). A struck plate
    # whose modes all start on the same side of zero adds coherently at the attack (N) and
    # incoherently afterwards (sqrt N), so its crest reads log of sqrt N too high - 32 dB for
    # 1 750 modes. A real mode shape takes both signs, so a recording does not do that.
    sus = x[int(0.05 * sr):sr]
    crest_sus = 20 * np.log10(np.abs(sus).max() + 1e-12) - 10 * np.log10(np.mean(sus ** 2) + 1e-30)
    print(f' take {name}: {len(x) / sr:.1f} s, peak {pk:.1f} dB FS, the first second {rms:.1f} dB, crest {pk - rms:.1f} dB (50-1000 ms alone {crest_sus:.1f})')
    print('   octave      ' + ' '.join(f'{c:6d}' for c in OCT))
    print('   level dB    ' + ' '.join(f'{v - e.max():6.1f}' for v in e))
    print('   peaks at ms ' + ' '.join(f'{peak_ms(b, sr):6.1f}' for b in bands))
    print('   T30 s       ' + ' '.join(f'{t30(b, sr):6.2f}' for b in bands))
    print('   centroid Hz ' + ' '.join(f'{a}-{b}ms:{centroid(x, sr, a, b):.0f}' for a, b in ((0, 5), (5, 20), (20, 60), (60, 200), (200, 600), (600, 2000))))
    s = x[int(0.15 * sr):int(1.2 * sr)]
    if len(s) > sr // 2:
        S = 20 * np.log10(np.abs(np.fft.rfft(s * np.hanning(len(s)), 1 << 19)) + 1e-12)
        f = np.fft.rfftfreq(1 << 19, 1 / sr)
        k = (f > 80) & (f < 3000)
        pk, _ = signal.find_peaks(S[k], prominence=10, distance=int(2 / (f[1] - f[0])))
        pk = [i for i in pk if S[k][i] > S[k].max() - 45]
        fs = f[k][pk]
        per = [int(np.sum((fs >= a) & (fs < b))) for a, b in ((80, 500), (500, 1000), (1000, 2000), (2000, 3000))]
        print(f'   partials standing out of 0.15-1.2 s: {len(pk)} under 3 kHz ({per[0]} to 500 Hz, {per[1]} to 1 kHz, {per[2]} to 2 kHz, {per[3]} to 3 kHz); the lowest: ' + ' '.join(f'{v:.0f}' for v in fs[:14]))
    return e


if __name__ == '__main__':
    args = sys.argv[1:]
    if args and args[0] == '--file':
        # Any file, looked at the same way: what a render has to answer for beside a take.
        for p in args[1:]:
            look(p)
        sys.exit(0)
    root, art, mic = args[:3]
    files = sorted(glob.glob(os.path.join(root, mic, art, '*.wav')))
    takes = [files[0], files[len(files) // 2], files[-1]]
    lv = {}
    print(f'== {art} on {mic}: {len(files)} takes')
    for p in takes:
        lv[os.path.basename(p)[:-4]] = look(p)
    names = [os.path.basename(p)[:-4] for p in takes]
    g = lv[names[2]] - lv[names[0]]
    print(f' growth from take {names[0]} to {names[2]} per octave, dB: ' + ' '.join(f'{v:6.1f}' for v in g) + f'   (the mid take to the hard: ' + ' '.join(f'{v:5.1f}' for v in lv[names[2]] - lv[names[1]]) + ')')
