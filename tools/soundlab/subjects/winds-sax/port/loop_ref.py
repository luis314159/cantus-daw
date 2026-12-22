"""The reed loop's reference for the Rust null test (plan §7 step 2): the Python `loop` on
closed-form inputs that the Rust test computes the same way, alto C-sharp 4 (61), v15's modes
(the bore is v20's too), with v18's tongue push on the reed (2.0, let go with the tongue's
opening) and v45's reed at that note, 0.1 s at 96 kHz, and `resample_poly`'s decimation of it. Writes
`crates/cantus-dsp/src/halitus_loop_ref.bin`: u32 n, f64 P[n], f64 pm[n / 2] (little endian).

    python -I tools/soundlab/subjects/winds-sax/port/loop_ref.py
"""
import struct
import sys
from pathlib import Path

import numpy as np
from scipy import signal

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import modal_sax as m  # noqa: E402

OUT = HERE.parents[4] / "crates/cantus-dsp/src/halitus_loop_ref.bin"
N = 9600
SR2 = 96000.0


def inputs(n=N):
    i = np.arange(n, dtype=float)
    t = i / SR2
    gamma = 0.52 * np.minimum(i / 2400.0, 1.0) * (1.0 + 0.01 * np.sin(2 * np.pi * 3.0 * t))
    zeta = 0.4 * (1.0 + 0.01 * np.sin(2 * np.pi * 2.0 * t))
    noise = 0.01 * np.sin(2 * np.pi * 997.0 * t)
    tongue = 0.03 + 0.97 * np.clip((i - 960.0) / 384.0, 0.0, 1.0)
    detune = 2.0 ** (5.0 * np.sin(2 * np.pi * 5.0 * t) / 1200.0)
    push = 2.0 * (1.0 - np.clip((i - 960.0) / 384.0, 0.0, 1.0))
    return gamma, zeta, noise, tongue, detune, push


def main():
    p = m.params(m.LATEST)   # v25 on: the voicing per instrument, from the free takes
    v = m.voice(61, "alto", p)
    C = v.C.copy()
    C[v.i_note] *= 10 ** (p["first_db"]["alto"] / 20)
    w = v.voiced(p["voicing"], p["voice_top"]["alto"]) * (v.f / v.f_mode)
    g, z, nz, tg, dt, pu = inputs()
    wr_hz, qr, tau = m.reed_at(p, "alto", 61, v.horn.x0)      # v45 on: the note's own reed and its flow
    P, U, X = m.loop(N, SR2, w, v.Q, C, v.d, g, z, 2 * np.pi * wr_hz, qr, noise=nz, tongue=tg, detune=dt,
                     push=pu, reed_tau=tau)
    pm = signal.resample_poly(P, 1, 2)
    with open(OUT, "wb") as f:
        f.write(struct.pack("<I", N))
        f.write(np.asarray(P, "<f8").tobytes())
        f.write(np.asarray(pm, "<f8").tobytes())
    print("wrote", OUT, "peak", float(np.max(np.abs(P))))


if __name__ == "__main__":
    main()
