"""Generate the specimen JS (colour part) with the three looks' hex values per role."""
import json, sys
d = json.load(open("tokens.json"))
C, I, P = d["Slate Lapis Calm"], d["Slate Lapis Intense"], d["Slate Lapis Paper"]
GROUP_NAMES = {"surface": "Surfaces", "lines": "Lines", "text": "Text", "accent": "Accents", "meters": "Meters",
               "mixer": "Mixer", "knob": "Knobs", "device": "Devices", "steps": "Steps", "keys": "Keys",
               "editor": "Editors", "menu": "Menus", "hue": "Function hues", "depth": "Depth"}
groups = {}
for k in C["base"]:
    g = k.split(".")[0]
    groups.setdefault(g, []).append([k, C["base"][k], I["base"][k], P["base"][k]])
der = {}
for k in C["derived"]:
    g = k.split(".")[0]
    der.setdefault(g, []).append([k, C["derived"][k], I["derived"][k], P["derived"][k]])
out = {"base": [[GROUP_NAMES[g], v] for g, v in groups.items()],
       "derived": [["State · " + g, v] for g, v in der.items()]}
which = sys.argv[1]
items = out[which]
js = "const CHUNK = " + (sys.argv[2] if len(sys.argv) > 2 else "3") + ";\nconst G = " + json.dumps(items) + ";\n" + open("spec_colors_tpl.js").read()
open(f"spec_{which}.js", "w").write(js)
print(len(items), sum(len(v) for _, v in items))
