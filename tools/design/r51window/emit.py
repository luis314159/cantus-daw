"""Emit short Penpot JS calls.
  emit.py group <index>                 one colour group of the sheet as one SVG (chips + texts)
  emit.py comp <family> <start> <count> stage variants of a family as boards (SVG art + texts)
Writes ds/out.js."""
import json, sys, os
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from svgkit import D, LOOK, esc

out = os.path.join(HERE, "out.js")
mode = sys.argv[1]

if mode == "group":
    which = sys.argv[3] if len(sys.argv) > 3 else "base"
    names = {"surface": "Surfaces", "lines": "Lines", "text": "Text", "accent": "Accents", "meters": "Meters", "mixer": "Mixer",
             "knob": "Knobs", "device": "Devices", "steps": "Steps", "keys": "Keys", "editor": "Editors", "menu": "Menus",
             "hue": "Function hues", "depth": "Depth"}
    C, I, P = (D[k][which] for k in ("Slate Lapis Calm", "Slate Lapis Intense", "Slate Lapis Paper"))
    groups = {}
    for k in C:
        groups.setdefault(k.split(".")[0], []).append(k)
    g = list(groups)[int(sys.argv[2])]
    keys = groups[g]
    first = int(sys.argv[4]) if len(sys.argv) > 4 else 0
    count = int(sys.argv[5]) if len(sys.argv) > 5 else 99
    title = names.get(g, g) if which == "base" else "State · " + g
    base = D[LOOK]["base"]
    items = [[k, C[k], I[k], P[k], i] for i, k in enumerate(keys)][first:first + count]
    rows = (len(keys) + 9) // 10
    ink = json.dumps([base["text.primary"], base["text.secondary"], base["text.placeholder"], base["lines.control_edge"]])
    js = ("const ITEMS = " + json.dumps(items) + ";\nconst NAME = " + json.dumps("Colours / " + title) + ";\nconst TITLE = " + json.dumps(title)
          + ";\nconst H = " + str(28 + rows * 108 - 16) + ";\nconst INK = " + ink + ";\n"
          + open(os.path.join(HERE, "group_tpl.js"), encoding="utf-8").read())
    open(out, "w", encoding="utf-8").write(js)
    print(title, len(keys), "items", first, "..", first + len(items) - 1)

elif mode == "comp":
    import comps
    fam, start, count = sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
    allv = comps.FAMILIES[fam]()
    chunk = allv[start:start + count]
    specs = []
    for i, (p, props, dis) in enumerate(chunk):
        s = p.spec(props)
        s["disabled"] = dis
        s["index"] = start + i
        specs.append(s)
    js = "const V = " + json.dumps(specs, ensure_ascii=False) + ";\nconst FAMILY = " + json.dumps(fam) + ";\n" + open(os.path.join(HERE, "stage_tpl.js"), encoding="utf-8").read()
    open(out, "w", encoding="utf-8").write(js)
    print(fam, f"{start}..{start + len(chunk) - 1} of {len(allv)}", len(js), "bytes")
