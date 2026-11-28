"""The pieces hearing each other (E5), held to the recording: a hard kick's answer on another
piece's own microphones — the snare's wires, a tom's note — as a level against the kick's
(whole, 150 Hz-1 kHz, 3-10 kHz), beside what the recorded kit's microphones of that piece
hold during the recorded kick (which is the kick's bleed too: an upper bound for the lows,
the wires' own for the highs).

    python -I sympathy.py <mics dir> [sympathy]
"""
import sys, os, subprocess, tempfile
import numpy as np, soundfile as sf
from scipy import signal
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rust

SR = 48000
TEST = 'pulsus::struck::kit::tests::sympathy_render'
PIECES = [(5, ('Snare_top', 'Snare_bottom'), 'snare'), (6, ('Tom1',), 'tom 1'), (7, ('Tom2',), 'tom 2'), (8, ('Tom3',), 'tom 3')]


def db(x):
    return 10 * np.log10(np.mean(x ** 2) + 1e-30)


def band(x, sr, lo, hi):
    return signal.sosfilt(signal.butter(4, [lo, hi], 'bandpass', fs=sr, output='sos'), x)


def onset(x):
    e = np.abs(x)
    return int(np.argmax(e > 0.03 * e.max()))


def model(table, sympathy):
    out = os.path.join(tempfile.mkdtemp(prefix='symp-'), 'o.f32')
    env = dict(os.environ, CANTUS_STRUCK_OUT=out, CANTUS_SYMPATHY_TABLE=str(table))
    if sympathy is not None:
        env['CANTUS_SYMPATHY'] = str(sympathy)
    r = subprocess.run([rust.exe(), '--ignored', '--exact', TEST], env=env, capture_output=True, text=True, stdin=subprocess.DEVNULL)
    if r.returncode != 0:
        raise RuntimeError(r.stdout[-1500:] + r.stderr[-1500:])
    x = np.fromfile(out, dtype='<f4').reshape(-1, 2).astype(float)
    return x[:, 0], x[:, 1]


def line(x, sr, hz):
    """The level of the partial nearest `hz` (within 8 %) over 100-700 ms, dB."""
    y = x[int(0.1 * sr):int(0.7 * sr)]
    S = 20 * np.log10(np.abs(np.fft.rfft(y * np.hanning(len(y)), 1 << 18)) / len(y) * 4 + 1e-15)
    f = np.fft.rfftfreq(1 << 18, 1 / sr)
    return S[(f > 0.92 * hz) & (f < 1.08 * hz)].max()


def answer(kick, other, sr, hz):
    """The other piece's answer against the kick's level (its first 200 ms): its note's
    line where it has one, its 3-10 kHz after 20 ms (the wires) where it has none."""
    o = onset(kick); n = int(0.2 * sr)
    k = db(kick[o:o + n])
    if hz:
        return line(other[o:], sr, hz) - k
    return db(band(other[o:o + n], sr, 3000, 10000)[int(0.02 * sr):]) - k


if __name__ == '__main__':
    root = sys.argv[1]
    sympathy = float(sys.argv[2]) if len(sys.argv) > 2 else None
    kick = sum(sf.read(os.path.join(root, m, 'Kdrum_without_contact', '29.wav'), always_2d=True)[0].mean(axis=1) for m in ('Kdrum_front', 'Kdrum_back'))
    print("a hard kick: each piece's answer on its own microphones, dB re the kick's microphones' first 200 ms")
    print("(a tom: the line at its note over 100-700 ms; the snare: its 3-10 kHz from 20 to 200 ms, the wires)")
    for (table, mics, label), hz in zip(PIECES, (None, 121.0, 77.0, 62.0)):
        rec = sum(sf.read(os.path.join(root, m, 'Kdrum_without_contact', '29.wav'), always_2d=True)[0].mean(axis=1) for m in mics)
        a, b = model(table, sympathy)
        print(f"  {label:6s} recorded {answer(kick, rec, 44100, hz):+6.1f}   model {answer(a, b, SR, hz):+6.1f}")
