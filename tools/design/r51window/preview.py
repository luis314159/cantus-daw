"""preview.py <module> <code> <look> -> out/<code>_<look>.html (W H printed)"""
import sys, os, importlib
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import svgkit
LOOKS = {"calm": "Slate Lapis Calm", "night": "Slate Lapis Intense", "paper": "Slate Lapis Paper"}
mod, code, look = sys.argv[1], sys.argv[2], sys.argv[3]
_orig = svgkit.tok
svgkit.tok = lambda name, l=None: _orig(name, LOOKS[look])
import dg_preview_place as P
import desk
importlib.import_module(mod)
name, bx, by, W, H, fn = desk.BOARDS[code]
h = P.head(W, H, svgkit.tok("surface.ink")[0])
for pname, f, x, y in fn():
    P.place(h, f(), x, y)
h.append("</div></body></html>")
out = os.path.join(HERE, "out", f"{code}_{look}.html")
open(out, "w", encoding="utf-8").write("".join(h))
print(out, W, H)
