"""dg_emit.py setup | part <A|B> <part> | texts <A|B> <first> <count> | inst <A|B> | bind <A|B> <first> <count> | count <A|B>
Writes out.js (dg_tpl.js with its inputs)."""
import sys, os, json
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import dg
from svgkit import tok

BOARDS = [("A · Filas serenas", 0), ("B · Pads y pasos", 1400)]
NAME = {"A": BOARDS[0][0], "B": BOARDS[1][0]}
# the note-colour options of direction A (owner 2026-12-09): code -> (board, x, y, option, look)
NOTE_BOARDS = {"A1": ("A notes 1 · One accent", 0, 1000, 1, "calm"),
               "A2": ("A notes 2 · Neutral", 1400, 1000, 2, "calm"),
               "A3": ("A notes 3 · Deep family", 2800, 1000, 3, "calm"),
               "A4": ("A notes 4 · Velocity as intensity", 4200, 1000, 4, "calm"),
               "A2p": ("A notes 2 · Neutral · Paper", 1400, 2000, 2, "paper"),
               "A3p": ("A notes 3 · Deep family · Paper", 2800, 2000, 3, "paper")}
for k, (n, x, y, o, l) in NOTE_BOARDS.items():
    BOARDS.append((n, x, y))
    NAME[k] = n
# A final: option 3 in tokens, the lanes' caps and the header marks refined (one board; the
# theme gives its Calm, Paper and Night looks). The Appearance row: one board per look, since
# options 1 and 4 run their colour with velocity (their tiles are hex).
NOTE_BOARDS["AF"] = ("A final", 0, 3000, 3, "calm")
import appear
AP = {"P": ("Appearance · Note colours · Calm", 1400, 3000, "calm"), "Pp": ("Appearance · Note colours · Paper", 2600, 3000, "paper")}
BOARDS.append(("A final", 0, 3000))
NAME["AF"] = "A final"
for k, (n, x, y, l) in AP.items():
    W_, H_ = appear.board(l)[2]
    BOARDS.append((n, x, y, W_, H_))
    NAME[k] = n
mode = sys.argv[1]


def parts(d):
    out = []
    if d in AP:
        return [(name, fn(), x, y) for name, fn, x, y in appear.board(AP[d][3])[0]]
    if d == "AF":
        dg.FINAL = True
        dg.NS.USE_TOKENS = True
    if d in NOTE_BOARDS:
        dg.NOTE_OPT, dg.NOTE_LOOK = NOTE_BOARDS[d][3], NOTE_BOARDS[d][4]
    for name, fn, x, y in dg.DIRECTIONS[d[0]]["parts"]:
        p = fn()
        out.append((name, p, x, y))
    return out


def texts(d):
    T = []
    for name, p, x, y in parts(d):
        for t in p.texts:
            T.append(dict(t, x=t["x"] + x, y=t["y"] + y))
    return T


def groups(d):
    G = {}
    for name, p, x, y in parts(d):
        for layer, tk, prop in p.binds:
            G.setdefault((tk, prop), set()).add(layer)
        for t in p.texts:
            if t["token"]:
                G.setdefault((t["token"], "fill"), set()).add(t["name"])
    G.setdefault(("color.surface.ink", "fill"), set()).add("__board__")
    return [[k[0], k[1], sorted(v)] for k, v in sorted(G.items())]


head = f"const MODE = {json.dumps(mode)};\nconst BOARDS = {json.dumps(BOARDS, ensure_ascii=False)};\nconst INK = {json.dumps(tok('surface.ink')[0])};\n"
d = sys.argv[2] if len(sys.argv) > 2 else "A"
head += f"const BOARD = {json.dumps(NAME[d], ensure_ascii=False)};\n"
if mode == "bindnotes":
    pass
if mode == "part":
    name, p, x, y = [q for q in parts(d) if q[0] == sys.argv[3]][0]
    spec = {"name": name, "svg": p.svg(), "layers": p.spec({})["layers"], "x": x, "y": y, "m": p.M}
    head += f"const PART = {json.dumps(spec, ensure_ascii=False)};\n"
    print(name, len(spec["layers"]), "layers", len(spec["svg"]), "bytes")
elif mode == "texts":
    a, n = int(sys.argv[3]), int(sys.argv[4])
    T = texts(d)
    head += f"const TEXTS = {json.dumps(T[a:a+n], ensure_ascii=False)};\n"
    print(len(T), "texts; slice", a, a + n - 1)
elif mode == "inst":
    I = [{"name": f"Instance {i+1} / {fam}", "family": fam, "props": props, "x": x, "y": y, "texts": tx, "width": w}
         for i, (fam, props, x, y, tx, w) in enumerate(dg.INSTANCES[d[0]] if d not in AP else [])]
    head += f"const INST = {json.dumps(I, ensure_ascii=False)};\n"
elif mode == "bind":
    a, n = int(sys.argv[3]), int(sys.argv[4])
    G = groups(d)
    head += f"const GROUPS = {json.dumps(G[a:a+n], ensure_ascii=False)};\n"
    print(len(G), "groups; slice", a, a + n - 1)
elif mode == "bindnotes":
    a, n = int(sys.argv[3]), int(sys.argv[4])
    dg.NS.USE_TOKENS = True
    G = [g for g in groups(d) if g[0].startswith("color.notes.")]
    head += f"const GROUPS = {json.dumps(G[a:a+n], ensure_ascii=False)};" + chr(10)
    print(len(G), "note groups; slice", a, a + n - 1)
elif mode == "fixpos":
    import re
    F = []
    for name, p, x, y in parts(d):
        for e in p.els:
            m = re.match(r'<rect id="([^"]*)" x="([-0-9.]+)" y="([-0-9.]+)"', e)
            if m:
                F.append([name, m.group(1).replace("&amp;", "&"), x + float(m.group(2)) - p.M, y + float(m.group(3)) - p.M])
                break
    head += "const FIX = " + json.dumps(F, ensure_ascii=False) + ";" + chr(10)
elif mode == "count":
    print("parts", [q[0] for q in parts(d)], "texts", len(texts(d)), "groups", len(groups(d)))
    sys.exit()
open(os.path.join(HERE, "out.js"), "w", encoding="utf-8").write(head + open(os.path.join(HERE, "dg_tpl.js"), encoding="utf-8").read())
