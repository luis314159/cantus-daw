"""binds.py <Family> <first group> <count>: out.js binding a slice of the family's (token, prop) groups.
binds.py <Family> count: prints how many groups the family has."""
import sys, os, json
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import comps
fam = sys.argv[1]
G = {}
for i, (p, _, _) in enumerate(comps.FAMILIES[fam]()):
    for name, tok, prop in p.binds:
        G.setdefault((tok, prop), []).append([i, name])
    for t in p.texts:
        if t["token"]:
            G.setdefault((t["token"], "fill"), []).append([i, t["name"]])
groups = [[k[0], k[1], v] for k, v in sorted(G.items())]
if sys.argv[2] == "count":
    print(len(groups), sum(len(g[2]) for g in groups)); sys.exit()
a, n = int(sys.argv[2]), int(sys.argv[3])
js = f"const FAMILY = {json.dumps(fam)};\nconst GROUPS = {json.dumps(groups[a:a+n], ensure_ascii=False)};\n" + open(os.path.join(HERE, "bind_tpl.js"), encoding="utf-8").read()
open(os.path.join(HERE, "out.js"), "w", encoding="utf-8").write(js)
print(fam, a, "..", a + len(groups[a:a+n]) - 1, "of", len(groups))
