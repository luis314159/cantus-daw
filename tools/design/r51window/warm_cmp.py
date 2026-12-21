"""warm_cmp.py [out.png]: the kit at 14 % beside the amber alternative, in the three looks (offline, headless Edge at 2x)."""
import sys, os, subprocess
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import svgkit, warm_alt as W, desk_tokens as T
LOOKS = {"calm": "Slate Lapis Calm", "night": "Slate Lapis Intense", "paper": "Slate Lapis Paper"}
NAMES = {"calm": "Calma", "night": "Noche", "paper": "Papel"}
_o = svgkit.tok
import dg_preview_place as P, desk, desk_v2
from svgkit import Pic
CW, CH, GAP = 640, 404, 16
Wd, Hd = 2 * CW + 3 * GAP, 44 + 3 * (CH + GAP)
h = P.head(Wd, Hd, "#0B0F17")
def use(look, over):
    svgkit.tok = lambda n, l=None: (over[n], 1.0) if n in over else _o(n, LOOKS[look])
use("calm", {})
t = Pic("T", Wd, 40)
t.text("t", "Batería: tinte al 14 % (aprobado, en los tableros) y la alternativa ámbar (sin aprobar)", "title", "#E3E8ED", GAP, 10, 900, 24, "left")
P.place(h, t, 0, 4)
KIT = [("Bombo", "dynamics", "Tympanum · Kit", "rest"), ("Caja", "dynamics", "bajo la mano", "hover"), ("Hi-hat", "dynamics", "silenciada", "muted"),
       ("Toms", "dynamics", "elegida", "selected"), ("Bajo", "source", "Fides · Sub", "rest"), ("Lead", "modulation", "Nitor · Sierra", "rest")]
for r, look in enumerate(LOOKS):
    # Night: the strip's own navy inflates the cool families' chroma, so its alternative takes Calm's (0.035 / 0.041)
    v, alt = T.values(look), W.alt(look, cmax={"t10": 0.035, "t18": 0.041} if look == "night" else None)
    for c, over in enumerate(({}, alt)):
        use(look, over)
        x0, y0 = GAP + c * (CW + GAP), 44 + r * (CH + GAP)
        bg = Pic("bg", CW, CH); bg.rect("g", 0, 0, CW, CH, "surface.ink", 6)
        cols = over or {n: v[n] for n in alt}
        bg.text("cap", NAMES[look] + " · " + ("alternativa (sin aprobar)" if over else "14 %"), "title", "text.primary", 16, 8, 300, 20, "left")
        bg.text("hex", "reposo " + cols["desk.strip.dynamics.t10"] + " · bajo la mano " + cols["desk.strip.dynamics.t18"], "label", "text.secondary", 236, 8, 372, 20, "left")
        bg.rect("panel", 16, 40, 596, 340, "surface.panel", 0)
        P.place(h, bg, x0, y0)
        p = Pic("heads", 200, 264)
        for i, (n, f, s, st) in enumerate(KIT):
            desk_v2.arr_header2(p, f"H{i}", 0, i * 44, 200, 44, i, (n, f, s, st, st, [], None, None, False), st, level=0.6 if st == "rest" else None)
        P.place(h, p, x0 + 16, y0 + 40)
        n = Pic("n", 200, 48)
        n.text("a", "Cabeceras: reposo, bajo la mano,", "label", "text.secondary", 8, 6, 190, 16, "left")
        n.text("b", "silenciada, elegida; Bajo y Lead,", "label", "text.secondary", 8, 22, 190, 16, "left")
        n.text("c", "de tono frío, para comparar.", "label", "text.secondary", 8, 38, 190, 16, "left")
        P.place(h, n, x0 + 16, y0 + 310)
        q = Pic("strips", 6 * 62, 340)
        for k, i in enumerate((0, 1, 4, 5, 8, 10)):
            row = list(desk.TRACKS[i]); row[3] = "selected" if i == 4 else "rest"; row[4] = {}
            desk.strip_wide(q, f"S{k}", k * 62, 0, i, row[:8], H=340, tint="t10", meter=row[8])
        P.place(h, q, x0 + 236, y0 + 40)
h.append("</div></body></html>")
f = os.path.join(HERE, "warm_cmp.html"); open(f, "w", encoding="utf-8").write("".join(h))
out = os.path.abspath(sys.argv[1])
subprocess.run([r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe", "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=2",
                f"--window-size={Wd},{Hd}", f"--screenshot={out}", "file:///" + f.replace("\\", "/")], capture_output=True)
print(out, Wd, Hd)
