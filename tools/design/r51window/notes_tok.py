"""notes_tok.py json | js <first> <count> [set-key]: the note-colour tokens.
json: writes them into tokens.json (each look's 'derived'), so svgkit can draw and bind them.
js: writes out.js, which adds or updates a slice of them in the Penpot Look sets."""
import sys, os, json
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import notes as N
SETS = {"calm": ("Slate Lapis Calm", "Look/Slate Lapis Calm"), "night": ("Slate Lapis Intense", "Look/Slate Lapis Intense"),
        "paper": ("Slate Lapis Paper", "Look/Slate Lapis Paper")}
V = {k: N.token_values(k) for k in SETS}
names = list(V["calm"])
if sys.argv[1] == "json":
    p = os.path.join(HERE, "tokens.json")
    D = json.load(open(p))
    for k, (look, _) in SETS.items():
        D[look]["derived"].update(V[k])
    json.dump(D, open(p, "w"), indent=1)
    print(len(names), "tokens x", len(SETS), "looks written")
else:
    a, n = int(sys.argv[2]), int(sys.argv[3])
    keys = [sys.argv[4]] if len(sys.argv) > 4 else list(SETS)
    E = {SETS[k][1]: {nm: V[k][nm] for nm in names[a:a + n]} for k in keys}
    js = ("const t0 = Date.now();\nconst E = " + json.dumps(E) + ";\n"
          "const cat = penpot.library.local.tokens; const out = [];\n"
          "for (const s of cat.sets) { const e = E[s.name]; if (!e) continue;\n"
          "  for (const k in e) { const n = 'color.' + k; const t = s.tokens.find(x => x.name === n);\n"
          "    if (!t) { s.addToken({ type: 'color', name: n, value: e[k] }); out.push('+'); }\n"
          "    else if (t.value !== e[k]) { t.value = e[k]; out.push('~'); } else out.push('='); } }\n"
          "return { done: out.join(''), ms: Date.now() - t0 };\n")
    open(os.path.join(HERE, "out_tok.js"), "w").write(js)
    print(len(names), "names; slice", a, a + n - 1, keys)
