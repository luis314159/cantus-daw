"""board_audit.py <look> <code>...: contrast of every text and named mark of a desk board on what lies under it.
Renders the board in headless Edge with the texts hidden, samples under each text (median of its ink box);
marks (by name) are compared with the pixel just outside their left edge. Prints every pair under its floor + 10 %."""
import sys, os, re, subprocess, statistics
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import svgkit
LOOKS = {"calm": "Slate Lapis Calm", "night": "Slate Lapis Intense", "paper": "Slate Lapis Paper"}
look = sys.argv[1]
_o = svgkit.tok
svgkit.tok = lambda n, l=None: _o(n, LOOKS[look])
import dg_preview_place as P, desk, desk_v2, notes as N
from PIL import Image
EDGE = next(e for e in (r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe", r"C:\Program Files\Microsoft\Edge\Application\msedge.exe") if os.path.exists(e))
MARK = re.compile(r"/ (LED( \d+)?|Dot|Armed|EQ|Cap line|Cap insert|Colour|Badge|Peak|Meter|Curve|Routed|Automated|Hit \d+|Note \d+)$")
for code in sys.argv[2:]:
    name, bx, by, W, H, fn = desk.BOARDS[code]
    parts = [(p, f(), x, y) for p, f, x, y in fn()]
    h = P.head(W, H, svgkit.tok("surface.ink")[0])
    for _, p, x, y in parts:
        P.place(h, p, x, y)
    html = "".join(h).replace("</style>", ".t{visibility:hidden}</style>") + "</div></body></html>"
    f = os.path.join(HERE, "aud.html"); out = os.path.join(HERE, "aud.png")
    open(f, "w", encoding="utf-8").write(html)
    if os.path.exists(out): os.remove(out)
    subprocess.run([EDGE, "--headless=new", "--disable-gpu", "--hide-scrollbars", f"--window-size={W},{H}", f"--screenshot={out}", "file:///" + f.replace("\\", "/")], capture_output=True)
    im = Image.open(out).convert("RGB"); hx = lambda q: "#%02X%02X%02X" % q
    R = {}
    for pn, p, x, y in parts:
        for t in p.texts:
            if not t["chars"].strip(): continue
            tw = min(t["w"], desk_v2.tw(t["chars"], t["role"]) if t["role"] in desk_v2.ROLE else t["w"])
            x0 = x + t["x"] + {"left": 0, "center": (t["w"] - tw) / 2, "right": t["w"] - tw}[t["align"]]
            cy = y + t["y"] + t["h"] / 2
            px = [im.getpixel((min(W-1, max(0, int(x0 + tw * k / 8))), min(H-1, max(0, int(cy + d))))) for k in range(1, 8) for d in (-3, 0, 3)]
            bg = hx(max(set(px), key=px.count))
            ink = t["color"] if t["opacity"] >= 1 else N.mix(bg, t["color"], t["opacity"])
            c = N.contrast(ink, bg)
            R.setdefault(("T", t["token"], bg, round(c, 2)), []).append(t["name"])
        for e in p.els:
            m = re.match(r'<(rect|circle|path) id="([^"]*)"', e)
            if not m or not MARK.search(m.group(2)): continue
            q = re.search(r'fill="(#\w+)"', e) or re.search(r'stroke="(#\w+)"', e)
            if not q or "opacity" in e: continue
            if m.group(1) == "rect":
                a = [float(v) for v in re.search(r' x="([-\d.]+)" y="([-\d.]+)" width="([\d.]+)" height="([\d.]+)"', e).groups()]
                ex, ey = a[0] - 2, a[1] + a[3] / 2
                if 'fill="none"' in e: q = re.search(r'stroke="(#\w+)"', e)
            elif m.group(1) == "circle":
                a = [float(v) for v in re.search(r'cx="([-\d.]+)" cy="([-\d.]+)" r="([\d.]+)"', e).groups()]
                ex, ey = a[0] - a[2] - (0.7 if re.search(r"(Armed|Dot)$", m.group(2)) else 2), a[1]
            else:
                a = [float(v) for v in re.search(r'd="M ([-\d.]+) ([-\d.]+)', e).groups()]
                ex, ey = a[0], a[1] - 4
            X, Y = int(x + ex - p.M), int(y + ey - p.M)
            if not (0 <= X < W and 0 <= Y < H): continue
            bg = hx(im.getpixel((X, Y)))
            R.setdefault(("M", q.group(1), bg, round(N.contrast(q.group(1), bg), 2)), []).append(m.group(2))
    print(f"== {code} {look}: {sum(len(v) for k, v in R.items() if k[0]=='T')} texts, {sum(len(v) for k, v in R.items() if k[0]=='M')} marks")
    for k in sorted(R, key=lambda k: (k[0], k[3])):
        lim = 4.5 if k[0] == "T" else 3.0
        if k[3] < lim * (float(os.environ.get("LIM","1.0"))):
            print(f"  {k[0]} {k[3]:.2f} {k[1]} on {k[2]} x{len(R[k])}: {', '.join(R[k][:4])}")
