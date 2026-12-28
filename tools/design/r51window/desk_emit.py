"""desk_emit.py setup | part <code> <part> | texts <code> <first> <count> | bind <code> <first> <count> | fixpos <code> | count <code>
The page «03 Desk» boards (desk.BOARDS), through dg_tpl.js (writes out.js)."""
import sys, os, json, re
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import desk
import desk_v2  # registers the v2 boards
from svgkit import tok

PAGE = "03 Desk"
mode = sys.argv[1]
d = sys.argv[2] if len(sys.argv) > 2 else "D1"
BOARDS = [[n, x, y, w, h] for (n, x, y, w, h, f) in desk.BOARDS.values()]


def parts(d):
    return [(name, f(), x, y) for name, f, x, y in desk.BOARDS[d][5]()]


def texts(d):
    T = []
    for name, p, x, y in parts(d):
        for t in p.texts:
            if not t.get("chars", "").strip():
                continue  # Penpot's createText returns null for an empty string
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


head = (f"const MODE = {json.dumps(mode)};\nconst PAGE = {json.dumps(PAGE)};\nconst BOARDS = {json.dumps(BOARDS, ensure_ascii=False)};\n"
        f"const INK = {json.dumps(tok('surface.ink')[0])};\nconst BOARD = {json.dumps(desk.BOARDS[d][0], ensure_ascii=False)};\n")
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
elif mode == "bind":
    a, n = int(sys.argv[3]), int(sys.argv[4])
    G = groups(d)
    head += f"const GROUPS = {json.dumps(G[a:a+n], ensure_ascii=False)};\n"
    print(len(G), "groups; slice", a, a + n - 1)
elif mode == "fixpos":
    F = []
    for name, p, x, y in parts(d):
        for e in p.els:
            m = re.match(r'<(?:rect|circle) id="([^"]*)" (?:x|cx)="([-0-9.]+)" (?:y|cy)="([-0-9.]+)"(?: width="[^"]*" height="[^"]*"| r="([-0-9.]+)")', e)
            if m:
                ex, ey = float(m.group(2)), float(m.group(3))
                if m.group(4):  # a circle: its box starts a radius up and left
                    ex, ey = ex - float(m.group(4)), ey - float(m.group(4))
                F.append([name, m.group(1).replace("&amp;", "&"), x + ex - p.M, y + ey - p.M])
                break
    head += "const FIX = " + json.dumps(F, ensure_ascii=False) + ";" + chr(10)
elif mode == "count":
    print("parts", "|".join(q[0] for q in parts(d)), "texts", len(texts(d)), "groups", len(groups(d)))
    sys.exit()
elif mode == "inst":
    head += "const INST = [];\n"
open(os.path.join(HERE, "out.js"), "w", encoding="utf-8").write(head + open(os.path.join(HERE, "dg_tpl.js"), encoding="utf-8").read())
