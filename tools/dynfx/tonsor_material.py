"""What Tonsor's ceiling was measured on: six seconds of each piece round its loudest peak, at a
sample peak of 0 dBFS, both channels. The files are the owner's study folders, not in the
repository; docs/round51/tonsor-ceiling.md names them and their licences."""
import numpy as np
import soundfile as sf
from scipy.signal import firwin, resample_poly

LOOPS = "F:/projects/cantus-work/listen/tympanum-real/"
VIDEO = "F:/projects/video-work/"
DRUMS = {
    "funk · Gogodze Phu II": LOOPS + "funk/01-grabada-gogodze_phu_ii.wav",
    "rock · Big Rusty": LOOPS + "rock/02-grabada-big_rusty.wav",
    "hip hop · Unruly": LOOPS + "hiphop/02-grabada-unruly.wav",
    "jazz · Virtuosity": LOOPS + "jazz/01-grabada-virtuosity.wav",
    "pop · DRSKit": LOOPS + "pop/01-grabada-drskit.wav",
}
MIXES = {
    "Morning Blue": VIDEO + "shorts/src/Morning Blue.wav",
    "Neon Tide": VIDEO + "film/s5-mixer.wav",
    "With All Your Heart": VIDEO + "film/s7-master.wav",
}
MADE = ("bass with noise", "white noise")
REAL = tuple(DRUMS) + tuple(MIXES)
SECONDS = 6


def piece(name, sr):
    if name in MADE:
        rng = np.random.default_rng(51)
        t = np.arange(SECONDS * sr) / sr
        if name == "white noise":
            x = rng.normal(size=(2, len(t)))
        else:  # the first rough look's: an 80 Hz sine and noise 12.6 dB under it
            x = 0.3 * np.sin(2 * np.pi * 80 * t) + rng.normal(0, 0.05, (2, len(t)))
    else:
        path = {**DRUMS, **MIXES}[name]
        x, was = sf.read(path, always_2d=True)
        x = x.T
        at = int(np.abs(x).max(axis=0).argmax())
        n = SECONDS * was
        start = max(0, min(at - n // 2, x.shape[1] - n))
        x = x[:, start:start + n]
        if was != sr:
            g = np.gcd(was, sr)
            up, down = sr // g, was // g
            k = max(up, down)
            taps = firwin(2 * 64 * k + 1, 0.97 / k, window=("kaiser", 10.0))
            x = resample_poly(x, up, down, axis=1, window=taps)
    return x / np.abs(x).max()


def faded(x, sr):
    """10 ms fades at the cut ends: a cut is a click no music has."""
    n, x = sr // 100, x.copy()
    r = 0.5 - 0.5 * np.cos(np.pi * np.arange(n) / n)
    x[:, :n] *= r
    x[:, -n:] *= r[::-1]
    return x
