"""asm.py <Family> <phase> [N]: writes out.js for one assembly phase (see asm_tpl.js)."""
import sys, os, json
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import comps
from svgkit import tok
fam, phase = sys.argv[1], sys.argv[2]
n = int(sys.argv[3]) if len(sys.argv) > 3 else 99
ORDER = ["Button", "Toggle", "Segmented", "Knob", "Fader", "Insert slot", "Number field", "Dropdown", "Menu row", "Tab", "Card", "Menu"]
WIDTH = {"Button": 1100, "Toggle": 1100, "Segmented": 1100, "Knob": 1100, "Fader": 1100, "Insert slot": 1100,
         "Number field": 1100, "Dropdown": 1100, "Menu row": 1100, "Tab": 1100, "Card": 520, "Menu": 300}[fam]
y = 0
js = (f"const FAMILY = {json.dumps(fam)};\nconst PHASE = {json.dumps(phase)};\nconst N = {n};\nconst WIDTH = {WIDTH};\n"
      f"const FILL = {json.dumps(tok(comps.CONTAINER_FILL[fam])[0])};\n")
open(os.path.join(HERE, "out.js"), "w", encoding="utf-8").write(js + open(os.path.join(HERE, "asm_tpl.js"), encoding="utf-8").read())
print(fam, phase, n)
