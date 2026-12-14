"""Put a face mock-up SVG on the Penpot page "04 Faces" as one board: the shapes as editable
vectors, the words as native Penpot texts in IBM Plex.

python tools/design/to_penpot.py tools/design/penpot.py <in.svg> "<board name>" <x> <y> [--export out.png]

The SVG's contract (see BRIEF.md): every <text> carries its own x, y, font-family, font-size,
font-weight, fill (and text-anchor, letter-spacing when used); no transform on a <text> or on
any of its ancestors; no <tspan>.
"""
import json
import pathlib
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET

NS = "http://www.w3.org/2000/svg"
ET.register_namespace("", NS)
ET.register_namespace("xlink", "http://www.w3.org/1999/xlink")


def take_texts(root):
    texts = []
    def walk(el):
        for child in list(el):
            if child.tag == f"{{{NS}}}text":
                a = child.attrib
                size = float(a.get("font-size", "11"))
                texts.append({
                    "s": "".join(child.itertext()).strip(),
                    "x": float(a.get("x", "0")),
                    "y": float(a.get("y", "0")),
                    "size": size,
                    "w": {"normal": "400", "bold": "600"}.get(a.get("font-weight", "400"), a.get("font-weight", "400")),
                    "family": a.get("font-family", "IBM Plex Sans").split(",")[0].strip(" '\""),
                    "fill": a.get("fill", "#000000"),
                    "op": float(a.get("fill-opacity", a.get("opacity", "1"))),
                    "anchor": a.get("text-anchor", "start"),
                    "ls": float(str(a.get("letter-spacing", "0")).replace("px", "")),
                })
                el.remove(child)
            else:
                walk(child)
    walk(root)
    return [t for t in texts if t["s"]]


def call(pp, code):
    with tempfile.NamedTemporaryFile("w", suffix=".js", delete=False, encoding="utf-8") as f:
        f.write(code)
        name = f.name
    r = subprocess.run([sys.executable, pp, "code", name], capture_output=True, text=True, encoding="utf-8")
    pathlib.Path(name).unlink()
    if r.returncode:
        sys.exit(r.stderr)
    print(r.stdout.strip()[:1500])
    return r.stdout


def main():
    pp, src, board, x, y = sys.argv[1:6]
    root = ET.parse(src).getroot()
    w, h = float(root.get("width").rstrip("px")), float(root.get("height").rstrip("px"))
    texts = take_texts(root)
    svg = ET.tostring(root, encoding="unicode")
    data = json.dumps({"svg": svg, "texts": texts, "name": board, "x": float(x), "y": float(y), "w": w, "h": h})
    # The MCP server refuses a body over about 100 KB: the data goes in pieces.
    call(pp, "storage.chunks = []; return 'ok';")
    for i in range(0, len(data), 40000):
        call(pp, f"storage.chunks.push({json.dumps(data[i:i + 40000])}); return storage.chunks.length;")
    out = call(pp, f"""
const D = JSON.parse(storage.chunks.join(""));
if (penpot.currentPage.name !== "04 Faces") return {{error: "open page 04 Faces first"}};
penpot.root.children.filter(s => s.name === D.name).forEach(s => s.remove());
const b = penpot.createBoard(); b.name = D.name; b.x = D.x; b.y = D.y; b.resize(D.w, D.h);
b.fills = [{{fillColor: "#101318"}}]; b.clipContent = true;
const g = penpot.createShapeFromSvg(D.svg);
g.name = "art"; g.x = D.x; g.y = D.y; b.appendChild(g);
const fonts = {{}};
let done = 0;
for (const t of D.texts) {{
  const tx = penpot.createText(t.s); if (!tx) continue;
  const font = fonts[t.family] || (fonts[t.family] = penpot.fonts.findByName(t.family) || penpot.fonts.findByName("IBM Plex Sans"));
  if (font) {{
    const v = font.variants.find(v => v.fontWeight === t.w && v.fontStyle === "normal") || font.variants[0];
    font.applyToText(tx, v);
  }}
  tx.fontSize = String(t.size); tx.lineHeight = "1.2";
  if (t.ls) tx.letterSpacing = String(t.ls);
  tx.fills = [{{fillColor: t.fill.toUpperCase(), fillOpacity: t.op}}];
  tx.growType = "auto-width"; tx.name = t.s.slice(0, 40);
  b.appendChild(tx);
  tx.x = D.x + t.x; tx.y = D.y + t.y - t.size * 1.0;
  tx._t = t;
  (storage.pending || (storage.pending = [])).push([tx.id, t]);
  done++;
}}
storage.board = b.id;
return {{board: b.id, texts: done}};
""".replace("  tx._t = t;\n", ""))
    call(pp, """
for (const [id, t] of (storage.pending || [])) {
  const tx = penpotUtils.findShapeById(id); if (!tx) continue;
  const b = tx.parent;
  if (t.anchor === "middle") tx.x = b.x + t.x - tx.width / 2;
  else if (t.anchor === "end") tx.x = b.x + t.x - tx.width;
}
storage.pending = [];
return "aligned";
""")
    if "--export" in sys.argv:
        png = sys.argv[sys.argv.index("--export") + 1]
        bid = out.split('"board": "')[1].split('"')[0]
        r = subprocess.run([sys.executable, pp, "call", "export_shape", json.dumps({"shapeId": bid}), png],
                           capture_output=True, text=True, encoding="utf-8")
        print(r.stdout.strip() or r.stderr)


main()
