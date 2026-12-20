#!/usr/bin/env python3
"""The listening folder as a zip small enough for a chat (README.md).

    python -I tools/listen/chat_zip.py <listening folder> <out.zip> [--limit-mb 30]

Copies the folder to <out.zip without .zip>/ beside the zip, turns every 24-bit (or float) WAV
of the copy into 16-bit with TPDF dither (two uniform draws of one LSB each, a fixed seed so
two runs give the same bytes), zips the copy (deflate) and fails if the zip is over the limit.
The originals are not touched. Needs only numpy and the standard library.
"""
import shutil
import sys
import wave
import zipfile
from pathlib import Path

import numpy as np


def to16(p, rng):
    """One WAV file to 16-bit PCM with TPDF dither, in place; False if it was already 16-bit."""
    with wave.open(str(p), "rb") as w:
        ch, sw, sr, n = w.getnchannels(), w.getsampwidth(), w.getframerate(), w.getnframes()
        raw = w.readframes(n)
    if sw == 2:
        return False
    if sw == 3:
        b = np.frombuffer(raw, np.uint8).reshape(-1, 3)
        v = (b[:, 0].astype(np.int32) | (b[:, 1].astype(np.int32) << 8) | (b[:, 2].astype(np.int32) << 16))
        v = np.where(v & 0x800000, v - 0x1000000, v) / 8388608.0
    elif sw == 4:
        v = np.frombuffer(raw, "<i4") / 2147483648.0
    else:
        raise SystemExit(f"{p}: {sw}-byte samples")
    tpdf = rng.random(len(v)) - rng.random(len(v))          # +-1 LSB, triangular
    q = np.clip(np.round(v * 32768.0 + tpdf), -32768, 32767).astype("<i2")
    with wave.open(str(p), "wb") as w:
        w.setnchannels(ch)
        w.setsampwidth(2)
        w.setframerate(sr)
        w.writeframes(q.tobytes())
    return True


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    src, out = Path(argv[0]), Path(argv[1])
    limit = float(argv[argv.index("--limit-mb") + 1]) if "--limit-mb" in argv else 30.0
    copy = out.with_suffix("")
    if copy.exists():
        shutil.rmtree(copy)
    shutil.copytree(src, copy, ignore=shutil.ignore_patterns("_*", "*.bak", "pairs.json"))
    rng = np.random.default_rng(20261218)
    n = sum(to16(p, rng) for p in sorted(copy.rglob("*.wav")))
    if out.exists():
        out.unlink()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for p in sorted(copy.rglob("*")):
            if p.is_file():
                z.write(p, Path(copy.name) / p.relative_to(copy))
    mb = out.stat().st_size / 2 ** 20
    print(f"{n} WAV files to 16 bits; {out} {mb:.1f} MB (limit {limit:.0f})")
    return 0 if mb <= limit else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
