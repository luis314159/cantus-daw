"""Spectrogram pictures for a listening folder (README.md): one JPEG per clip,
img/<folder>--<clip>.jpg, the same time scale and dB range within a folder so the pictures line
up and the playhead means the same thing; writes each folder's `dur` back into datos.js.

    python -I tools/listen/spectrograms.py <listening folder> [--fmax 6000]

Needs numpy, matplotlib and Pillow (the sound lab's environment has them)."""
import json, sys, wave
from pathlib import Path
import numpy as np
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

root = Path(sys.argv[1])
out = root / "img"
out.mkdir(exist_ok=True)
PREFIX = "window.ESCUCHA_DATA = "
text = (root / "datos.js").read_text(encoding="utf-8")
head, body = text.split(PREFIX, 1)
data = json.loads(body.rstrip().rstrip(";"))
pairs = data["folders"]


def read(p):
    with wave.open(str(p), "rb") as w:
        n, ch, sw, sr = w.getnframes(), w.getnchannels(), w.getsampwidth(), w.getframerate()
        raw = w.readframes(n)
    if sw == 3:
        b = np.frombuffer(raw, np.uint8).reshape(-1, 3)
        v = (b[:, 0].astype(np.int32) | (b[:, 1].astype(np.int32) << 8) | (b[:, 2].astype(np.int32) << 16))
        v = np.where(v & 0x800000, v - 0x1000000, v) / 8388608.0
    elif sw == 2:
        v = np.frombuffer(raw, np.int16) / 32768.0
    else:
        raise SystemExit(f"{p}: {sw}-byte samples")
    v = v.reshape(-1, ch).mean(axis=1)
    return v, sr


FMAX = float(sys.argv[sys.argv.index("--fmax") + 1]) if "--fmax" in sys.argv else 6000.0
from PIL import Image
meta = {}
for pr in pairs:
    folder = root / pr["id"]
    clips = {k: read(folder / c["file"]) for k, c in pr["clips"].items()}
    dur = max(len(x) / sr for x, sr in clips.values())
    pr["dur"] = round(dur, 3)
    dbs = {}
    for key, (x, sr) in clips.items():
        nfft, hop = 2048, 256
        pad = int(dur * sr) - len(x)
        x = np.concatenate([x, np.zeros(max(pad, 0) + nfft)])
        win = np.hanning(nfft)
        frames = 1 + (len(x) - nfft) // hop
        idx = np.arange(nfft)[None, :] + hop * np.arange(frames)[:, None]
        spec = np.abs(np.fft.rfft(x[idx] * win, axis=1)) ** 2
        f = np.fft.rfftfreq(nfft, 1 / sr)
        spec = spec[:, f <= FMAX]
        db = 10 * np.log10(spec + 1e-14)
        frames_keep = int(dur * sr / hop)
        dbs[key] = db[:frames_keep]
    top = max(np.percentile(d, 99.7) for d in dbs.values())  # one range per folder
    for key, db in dbs.items():
        fig = plt.figure(figsize=(9.6, 1.9), dpi=100)
        ax = fig.add_axes([0, 0, 1, 1])
        ax.imshow(db.T, origin="lower", aspect="auto", cmap="magma", vmin=top - 75, vmax=top,
                  interpolation="bilinear")
        ax.axis("off")
        name = f"{pr['id']}--{key}"
        fig.savefig(out / (name + ".png"), dpi=100)
        plt.close(fig)
        Image.open(out / (name + ".png")).convert("RGB").save(out / (name + ".jpg"), quality=86)
        (out / (name + ".png")).unlink()
        print(name + ".jpg")
(root / "datos.js").write_text(head + PREFIX + json.dumps(data, indent=1, ensure_ascii=False) + ";\n", encoding="utf-8")
