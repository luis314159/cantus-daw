"""Offline preview of the Appearance row board: appear_preview.py <look> -> ap_<look>.html"""
import sys, os
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import svgkit
LOOKS = {"calm": "Slate Lapis Calm", "night": "Slate Lapis Intense", "paper": "Slate Lapis Paper"}
look = sys.argv[1]
_orig = svgkit.tok
svgkit.tok = lambda name, l=None: _orig(name, LOOKS[look])
import dg_preview_place as P
import appear
parts, caps, (W, H) = appear.board(look)
h = P.head(W, H, svgkit.tok("surface.ink")[0])
for name, fn, x, y in parts:
    P.place(h, fn(), x, y)
h.append("</div></body></html>")
out = os.path.join(HERE, f"ap_{look}.html")
open(out, "w", encoding="utf-8").write("".join(h))
print(out, W, H)
