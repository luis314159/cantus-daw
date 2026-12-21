"""Offline preview of the drum-grid directions: dg_preview.py <A|B> <look> -> dg_<dir>_<look>.html
(the parts' SVG and texts, plus the instances drawn from comps.py's variants)."""
import sys, os, json
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import svgkit
LOOKS = {"calm": "Slate Lapis Calm", "night": "Slate Lapis Intense", "paper": "Slate Lapis Paper"}
direction, look = sys.argv[1], sys.argv[2]
OPT = int(sys.argv[3]) if len(sys.argv) > 3 else None
_orig = svgkit.tok
svgkit.tok = lambda name, l=None: _orig(name, LOOKS[look])
import comps, dg
dg.NOTE_OPT, dg.NOTE_LOOK = OPT, look
if len(sys.argv) > 4 and sys.argv[4] == 'final':
    dg.FINAL = True; dg.NS.USE_TOKENS = True
comps.tok = svgkit.tok if hasattr(comps, "tok") else None

FONTS = "file:///F:/projects/daw-r47/integration/crates/cantus-ui/assets/fonts/"
WEIGHT = {"label": 400, "body": 400, "control": 500, "value": 400, "placeholder": 400, "section": 600, "title": 500, "micro": 600, "hero": 300}
SIZE = {"label": 11, "body": 12, "control": 12, "value": 12, "placeholder": 12, "section": 11, "title": 13, "micro": 9, "hero": 18}
h = ["<html><head><style>",
     "".join(f"@font-face{{font-family:B;src:url('{FONTS}BarlowSemiCondensed-{n}.ttf');font-weight:{w}}}"
             for n, w in [("Light", 300), ("Regular", 400), ("Medium", 500), ("SemiBold", 600)]),
     "body{margin:0;background:#000}.b{position:relative;width:1280px;height:820px;overflow:hidden}"
     ".p{position:absolute}.p svg{position:absolute}.t{position:absolute;display:flex;align-items:center;font-family:B;white-space:nowrap;overflow:visible}"
     "</style></head><body><div class='b'>"]


def place(pic, x, y):
    m = pic.M
    h.append(f"<div class='p' style='left:{x}px;top:{y}px;width:{pic.w}px;height:{pic.h}px'>")
    h.append(pic.svg().replace("<svg ", f"<svg style='left:-{m}px;top:-{m}px' ", 1))
    for t in pic.texts:
        j = {"left": "flex-start", "center": "center", "right": "flex-end"}[t["align"]]
        caps = "text-transform:uppercase;letter-spacing:0.3px;" if t["role"] == "micro" else ""
        h.append(f"<div class='t' style='left:{t['x']}px;top:{t['y']}px;width:{t['w']}px;height:{t['h']}px;justify-content:{j};"
                 f"color:{t['color']};opacity:{t['opacity']};font-size:{SIZE.get(t['role'], 12)}px;font-weight:{WEIGHT.get(t['role'], 400)};{caps}'>{t['chars']}</div>")
    h.append("</div>")


for name, fn, x, y in dg.DIRECTIONS[direction]["parts"]:
    place(fn(), x, y)
for fam, props, x, y, texts, width in dg.INSTANCES[direction]:
    for p, pr, dis in comps.FAMILIES[fam]():
        if all(str(pr.get(k)) == v for k, v in props.items()):
            for t in p.texts:
                if t["name"] in texts:
                    t["chars"] = texts[t["name"]]
            if width:  # what a stretched instance would show: the art scaled on x, the words kept
                p.w = width
            place(p, x, y)
            break
h.append("</div></body></html>")
out = os.path.join(HERE, f"dg_{direction}_{look}" + (f"_n{OPT}" if OPT else "") + ("_final" if dg.FINAL else "") + ".html")
open(out, "w", encoding="utf-8").write("".join(h))
print(out)
