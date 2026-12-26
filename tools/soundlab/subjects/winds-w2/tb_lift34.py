"""Round 34 (`docs/winds/w2-brass.md` 34.8): v95's lip lift on the far second-partial notes, read
against v93 cell by cell, with no new render here.

    python -I tb_lift34.py report v93,v95 1,2,3,4,13,14,15,16     # F2 from the ladder's renders,
                                                                   # F-sharp 2 from the 2.5 s survey
    python -I tb_lift34.py takes                                   # partials 1-8 of the real F2 / F-sharp 2

Per render: the lip's pitch before the slide (re the note), the slide's and the varispeed's cents,
the bend (1200 log2 scale + varispeed, bar 50), the sounding partial re the written position, the
held note by reader 2 (every 1 s window), the lock offset (`tb_lock34`, bar from the takes), and the
partials 1-8 (dB re the strongest) on the held note, 0.5-2.0 s after the tongue.
"""
from __future__ import annotations

import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "winds-sax"))
sys.path.insert(0, str(HERE.parent.parent))
import lip_trombone as LT  # noqa: E402
import w2common as C  # noqa: E402

ATTACK = Path(os.environ.get("TB_ATTACK_OUT", "C:/projects/daw-winds/scratch-r30/attack"))
W0, W1 = 0.5, 2.0


def held2(y, f):
    import tb_reader34
    held = len(y) / C.SR - 0.3
    wins = list(np.arange(0.3, max(held - 1.0, 0.3) + 1e-9, 1.0)) + [max(held - 1.0, 0.3)]
    return all(tb_reader34.fixed(y, C.SR, f, t, t + 1.0)[0] for t in wins)


def own_cents(midi):
    """The note's own resonance re the note at its position (v74's bore), cents."""
    v = LT.voice(midi, "88h", None, "position")
    return 1200 * np.log2(float(v.w[v.i_note] / (2 * np.pi)) / C.midi_hz(midi))


def line(tag, midi, info, y):
    import tb_lock34
    import tb_reader34
    import tb_scale34
    f = C.midi_hz(midi)
    sc, vari = info.get("scale"), info.get("vari_cents") or 0.0
    bend = 1200 * np.log2(sc) + vari if sc else float("nan")
    pos, mode, nr, dev = tb_scale34.reading(midi, sc, info.get("slide_cents"), vari)
    lk = tb_lock34.lock_of(y, C.SR, midi)
    pk = tb_reader34.partials(y, C.SR, f, LT.S.PRE + W0, LT.S.PRE + W1)
    lc = info.get("lip_cents")
    above = None if lc is None else lc - own_cents(midi)
    print(f"  {tag:22s} lip {lc if lc is None else round(lc, 1):>7} c"
          f" ({'-' if above is None else f'{above:+.0f}'} c above its resonance; typical +20, measured max +181), slide {info.get('slide_cents', 0):+6.1f}, vari {vari:+5.1f},"
          f" bend {bend:+6.1f}{' <== over 50' if abs(bend) > tb_scale34.BEND_BAR_C else ''}; partial {nr}"
          f"{'' if nr == mode else ' WRONG (chart ' + str(mode) + ')'}; held {held2(y, f)}; lock {lk['off']};"
          f" partials " + " ".join(f"{v:+.0f}" for v in pk), flush=True)
    return pk


def report(vers, ks):
    from soundlab import audio
    for dyn in ("pp", "mf", "ff"):
        print(f"F2 (41) {dyn}, the ladder's renders")
        for v in vers:
            pks = []
            for k in ks:
                name = f"{v}r{k}"
                w = C.OUT / "renders" / f"trombone-{name}" / f"trombone-41-{dyn}.wav"
                cp = C.OUT / "cache" / f"model-trombone-{name}-trombone-41-{dyn}.json"
                if not (w.exists() and cp.exists()):
                    print(f"  {name}: missing")
                    continue
                info = json.loads(cp.read_text(encoding="utf-8")).get("info") or {}
                y = audio.read(w, C.SR, channels=1)[0][:, 0]
                pks.append(line(name, 41, info, y))
            if pks:
                print(f"  {v} mean partials " + " ".join(f"{v_:+.0f}" for v_ in np.mean(pks, axis=0)))
    for v in vers:
        p_ = ATTACK / f"sound34-{v}.json"
        res = json.loads(p_.read_text()) if p_.exists() else {}
        rows = sorted((k_, r) for k_, r in res.items() if k_.startswith("42-") and k_.split("-")[3] == "2.5")
        print(f"F-sharp 2 (42), {v}'s 2.5 s survey: {len(rows)} renders")
        for k_, r in rows:
            sc, vari = r.get("scale"), r.get("vari") or 0.0
            bend = 1200 * np.log2(sc) + vari if sc else float("nan")
            lc = r.get("lip_cents")
            ab = "-" if lc is None else f"{lc - own_cents(42):+.0f}"
            print(f"  {k_:14s} ok {r['ok']}, held {r.get('held')}, lip {lc} ({ab} c above its resonance), slide {r.get('slide_cents')},"
                  f" bend {bend:+.1f}, lock {(r.get('lock') or {}).get('off')}, partials {r.get('partials_db')}")


def takes():
    import tb_reader34
    for e in C.catalogue("trombone"):
        if e["note"] not in (41, 42) or e["art"] == "vib":
            continue
        y = C.read(e)
        f = C.midi_hz(e["note"])
        pk = tb_reader34.partials(y, C.SR, f, W0, W1) if len(y) > W1 * C.SR else None
        print(f"  {e['inst']:<12} {e['note']} {e['dyn']:3s}: "
              + (" ".join(f"{v:+.0f}" for v in pk) if pk is not None else "too short"))


def gates(vers, ks):
    """Every ladder cell of each version on the seeds: the bend (bar 50 c), the sounding partial
    against the chart, the held note by reader 2 and the lock offset against the takes' bar. Prints
    the failures and a count per version (`docs/winds/w2-brass.md` 34.13)."""
    import tb_lock34
    import tb_scale34
    from soundlab import audio
    bar = tb_lock34.takes(lambda *a: None)[0]
    for v in vers:
        fails, n = [], 0
        for k in ks:
            name = f"{v}r{k}"
            for midi in C.INSTRUMENTS["trombone"]["targets"]:
                for dyn in ("pp", "mf", "ff"):
                    w = C.OUT / "renders" / f"trombone-{name}" / f"trombone-{midi}-{dyn}.wav"
                    cp = C.OUT / "cache" / f"model-trombone-{name}-trombone-{midi}-{dyn}.json"
                    if not (w.exists() and cp.exists()):
                        fails.append(f"{name} {midi}-{dyn}: missing")
                        continue
                    n += 1
                    info = json.loads(cp.read_text(encoding="utf-8")).get("info") or {}
                    y = audio.read(w, C.SR, channels=1)[0][:, 0]
                    sc, vari = info.get("scale"), info.get("vari_cents") or 0.0
                    bend = 1200 * np.log2(sc) + vari if sc else float("nan")
                    _, mode, nr, _ = tb_scale34.reading(midi, sc, info.get("slide_cents"), vari)
                    off = tb_lock34.lock_of(y, C.SR, midi)["off"]
                    held = held2(y, C.midi_hz(midi))
                    bad = [s for s, b in ((f"bend {bend:+.1f}", abs(bend) > tb_scale34.BEND_BAR_C),
                                          (f"partial {nr} (chart {mode})", nr != mode),
                                          ("not held", not held),
                                          (f"lock {off:.2f}", off > bar)) if b]
                    if bad:
                        fails.append(f"{name} {C.note_name(midi)} ({midi}) {dyn}: " + ", ".join(bad))
        print(f"{v} on seeds {ks}: {n} cells, {len(fails)} failing (lock bar {bar:.2f} c, bend bar "
              f"{tb_scale34.BEND_BAR_C:.0f} c)", flush=True)
        for s in fails:
            print("  " + s, flush=True)


def main(argv):
    if argv and argv[0] == "gates":
        gates(argv[1].split(","), [int(k) for k in argv[2].split(",")])
        return 0
    if argv and argv[0] == "report":
        report(argv[1].split(","), [int(k) for k in argv[2].split(",")])
        return 0
    if argv and argv[0] == "takes":
        takes()
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
