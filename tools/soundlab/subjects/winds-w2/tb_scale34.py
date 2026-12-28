"""Round 34 (w2-brass.md 34.6): where the tuning ends, for every cached v74 and v93 cell.

  python -I tb_scale34.py v74,v93 [out.txt]

The oboe's D5 was the wrong register in disguise: its tune loop had scaled the whole mode set until another
mode landed on the written pitch. The trombone's tuning moves three things: the lip (its scale on the lips'
frequencies), the slide (`scale`, the bore's modes scaled from the chart's position: `slide_cents`), and a
final varispeed (`vari_cents`). Per cell:
- the slide's distance from its physical position (the chart's, `position_len`), cents;
- the varispeed, cents;
- the partial that sounds: the pitch before the varispeed, f 2^(vari/1200), over the position's series
  base F 2^(-pos/12) x scale (F = 58.27 Hz, the B-flat 1 the positions are tuned to); the nearest whole
  number against the chart's partial, and how far from it in cents.
A cell is listed when the slide or the varispeed is more than 50 cents from the physical position, or when
the sounding partial is not the chart's. Read from the ladder's caches (`model-trombone-<ver>[rN]-...`, the
render's own info) and the survey's records (`sound34-<ver>.json`, `scale` kept since 34.6).
"""
from __future__ import annotations

import json
import os
import re
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
sys.path.insert(0, str(HERE.parent.parent))
import w2common as C  # noqa: E402

F = 58.27
BEND_BAR_C = 50.0      # W2's bar (w2common.BEND_BAR_C), the same for every wind
ATTACK = Path(os.environ.get("TB_ATTACK_OUT", "C:/projects/daw-winds/scratch-r30/attack"))


def reading(midi, scale, slide_c, vari):
    import lip_trombone as LT
    pos, mode = LT.chart_of(midi)
    f = C.midi_hz(midi)
    fs = f * 2 ** ((vari or 0.0) / 1200)
    base = F * 2 ** (-pos / 12) * (scale if scale else 1.0)
    n = fs / base
    nr = int(round(n))
    dev = 1200 * np.log2(n / nr) if nr > 0 else float("nan")
    return pos, mode, nr, dev


def rows(vers):
    out = []
    for v in vers:
        for p in sorted((C.OUT / "cache").glob(f"model-trombone-{v}*-trombone-*-*.json")):
            m_ = re.fullmatch(rf"model-trombone-({v}(?:r\d+)?)-trombone-(\d+)-(\w+)", p.stem)
            if not m_:
                continue
            inf = (json.loads(p.read_text(encoding="utf-8")).get("info") or {})
            out.append((m_.group(1), "ladder", int(m_.group(2)), m_.group(3), inf.get("scale"), inf.get("slide_cents"),
                        inf.get("vari_cents"), inf.get("lip_scale")))
        sp = ATTACK / f"sound34-{v}.json"
        if sp.exists():
            for key, r in json.loads(sp.read_text()).items():
                midi, dyn, k, dur = key.split("-")[:4]
                s2 = " s2" if key.endswith("-s2") else ""     # 34.9: the survey's seeding 2
                out.append((v, f"survey k{k}{s2} {dur}s", int(midi), dyn, r.get("scale"), r.get("slide_cents"),
                            r.get("vari"), r.get("lip_scale")))
    return out


def main(vers, out=None):
    lines, flagged, missing = [], [], []
    for tag, src, midi, dyn, scale, slide_c, vari, lips in rows(vers):
        if scale is None or vari is None:
            missing.append((tag, src, midi, dyn))
            continue
        pos, mode, nr, dev = reading(midi, scale, slide_c, vari)
        sl = slide_c if slide_c is not None else 1200 * np.log2(scale)
        why = []
        bend = 1200 * np.log2(scale) + vari     # W2's `tune_bend` (w2common, winds/w2 2afc565fe): the scale
        if abs(bend) > BEND_BAR_C:              # here is the slide's from its written position, so the bend is
            why.append(f"bend {bend:+.0f} c")   # what the tuning adds beyond the position (the lip is physics)
        if abs(sl) > 50:
            why.append(f"slide {sl:+.0f} c")
        if abs(vari) > 50:
            why.append(f"varispeed {vari:+.0f} c")
        if nr != mode:
            why.append(f"partial {nr} sounds, the chart's is {mode}")
        ln = (f"{tag:8s} {src:16s} {C.note_name(midi):4s} ({midi}) {dyn:2s}: position {pos + 1}, partial {mode}; slide scale "
              f"{scale:.4f} ({sl:+7.1f} c), lip scale {lips if lips is None else round(lips, 3)}, varispeed {vari:+7.1f} c; "
              f"bend {1200 * np.log2(scale) + vari:+.1f} c; sounding partial {nr} ({dev:+.0f} c)")
        lines.append(ln + ("   <== " + "; ".join(why) if why else ""))
        if why:
            flagged.append(ln + "   <== " + "; ".join(why))
    txt = "\n".join(lines)
    summ = [f"{len(lines)} cells read ({', '.join(vers)}); {len(flagged)} listed; {len(missing)} without the stored scale"]
    summ += ["listed:"] + [f"  {x}" for x in flagged]
    if missing:
        groups = {}
        for tag, src, midi, dyn in missing:
            groups.setdefault((tag, src.split(" ")[0]), []).append(f"{midi}-{dyn}")
        summ += ["without the stored scale (the survey's records before 34.6):"]
        summ += [f"  {t} {s}: {len(c)} renders, cells {', '.join(sorted(set(c)))}" for (t, s), c in groups.items()]
    if out:
        Path(out).write_text(txt + "\n\n" + "\n".join(summ) + "\n", encoding="utf-8")
    print("\n".join(summ))


if __name__ == "__main__":
    main(sys.argv[1].split(","), sys.argv[2] if len(sys.argv) > 2 else None)
