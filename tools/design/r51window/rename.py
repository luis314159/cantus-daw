import sys, os, json
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import comps
fam = sys.argv[1]
L = {str(i): p.spec({})["layers"] for i, (p, _, _) in enumerate(comps.FAMILIES[fam]())}
open(os.path.join(HERE, "out.js"), "w", encoding="utf-8").write(f"const FAMILY = {json.dumps(fam)};\nconst LAYERS = {json.dumps(L, ensure_ascii=False)};\n" + open(os.path.join(HERE, "rename_tpl.js"), encoding="utf-8").read())
