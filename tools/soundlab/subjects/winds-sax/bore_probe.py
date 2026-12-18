"""The computed bore against a measured one (`docs/winds/analysis.md` 7.6): the UNSW compendium's
input impedance of a Yamaha Custom EX tenor (Chen, Smith & Wolfe 2009, measured at the
mouthpiece tip, reed removed; `$SOUNDLAB_REFS/winds-unsw-impedance/tenor.npz`, SOURCE.md there)
for the written fingering of each of the deep analysis's tenor notes, beside `modal_sax.Voice`'s
resonances (raw, and with the maker's "voicing" stand-in).

    python -I bore_probe.py [<out>]      # prints, and writes <out>/bore-probe.txt

Read with its limit: without the reed's compliance (not in the files) every measured peak
sits 1.5-5 % sharp of the note it plays, the higher ones more; the ratios above the tone-hole
cutoff and the peaks' heights are what the comparison is for.
"""
import sys
from pathlib import Path

import numpy as np
from scipy.signal import find_peaks

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[1]))
import deep  # noqa: E402
import modal_sax as M  # noqa: E402

NOTE = "C Cx D Dx E F Fx G Gx A Ax B".split()


def written(midi_sounding):
    w = midi_sounding + 14                      # the tenor sounds a major ninth under its part
    return NOTE[w % 12] + str(w // 12 - 1)


def main(argv):
    out = Path(argv[0]) if argv else deep.OUT
    d = np.load(deep.ref_root() / "winds-unsw-impedance" / "tenor.npz")
    names = list(d["names"])
    f = d["f"]
    Z = np.abs(d["re"] + 1j * d["im"])
    lines = ["measured (UNSW tenor, reed removed) against modal_sax's computed tenor: resonances re the note's f0,",
             "and each one's peaks' heights re its first (dB, under 4 kHz)", ""]
    for snd in deep.TARGETS["tenor"]:
        nm = written(snd)
        nm = nm if nm in names else next((n for n in names if n.startswith(nm) and "norm" in n), None)
        if nm is None:
            continue
        z = Z[:, names.index(nm)]
        pk, _ = find_peaks(20 * np.log10(z), prominence=3)
        f0 = deep.midi_hz(snd)
        v = M.Voice(snd, "tenor")
        fw = v.w_raw / (2 * np.pi)
        fv = v.voiced(M.BASE["voicing"]) / (2 * np.pi)
        r = fw[v.i_note]
        fg = np.arange(10.0, 4000.0, 1.0)
        zc = np.abs(v.horn.walk(fg, v.horn.note_holes(v.f, v.register), v.register)[0])
        kc, _ = find_peaks(20 * np.log10(zc), prominence=3)
        lines += [f"sounding {snd} (written {nm}), f0 {f0:.0f} Hz, register {v.register}",
                  "  measured  " + " ".join(f"{x:6.3f}" for x in f[pk][:7] / f0),
                  "  heights   " + " ".join(f"{x:6.1f}" for x in 20 * np.log10(z[pk][:7] / z[pk][0])),
                  "  computed  " + " ".join(f"{x:6.3f}" for x in fw[:7] / r),
                  "  heights   " + " ".join(f"{x:6.1f}" for x in 20 * np.log10(zc[kc][:7] / zc[kc][0])),
                  "  voiced    " + " ".join(f"{x:6.3f}" for x in fv[:7] / fv[v.i_note]), ""]
    txt = "\n".join(lines)
    (out / "bore-probe.txt").write_text(txt + "\n", encoding="utf-8")
    print(txt)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
