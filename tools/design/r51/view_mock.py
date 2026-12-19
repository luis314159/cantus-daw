"""Round 51 design: the saxophone's instrument window, mocked up in the kit's look.

python view_mock.py <renders dir> <out dir>

The scene is a render (renders.py); everything around it is drawn by kit.py in the unit's own
skin. Spanish, as the owner sees it. Writes view-<skin>-<theme>.png and prints the contrast of
every text colour on its ground (4.5:1 the floor, ADR 0111).
"""
import os
import sys

from PIL import Image

import kit
from kit import Canvas

# The unit's skins. "club" (petrol blue and brass) is the owner's pick (2026-12-19); "humo"
# and "burdeos" were the question's alternatives. Selection stays the app's lapis, as on every
# unit. The club's own touches: a brass hairline under the title bar and a brass bezel round
# the scene (its personality, as each unit keeps one).
SKINS = {
    ("humo", "noche"): dict(
        bg="#17130f", chrome="#120f0c", panel_top="#272019", panel="#1d1813", panel_edge="#3a3026",
        tick="#d9a441", title="#efe3cf", rule="#4a3d30", text="#e9dfcf", text_dim="#9c8f7e",
        unit="#e2b85a", accent="#d9a441", dim="#6b5a44", track="#7d6a54", cap="#2a2622",
        cap_edge="#0e0c0a", cap_hi="#3a3530", ridge="#55493d", pointer="#f4ecdf", well="#120f0c",
        well_edge="#3a3026", sel="#24407e", sel_top="#2f4f95", sel_text="#ffffff", tab_text="#a9bdf0",
        keys="#d8d2c8", keys_black="#16130f", status="#120f0c"),
    ("humo", "papel"): dict(
        bg="#e9e1d3", chrome="#ddd3c2", panel_top="#f6f0e6", panel="#efe7da", panel_edge="#c9bba5",
        tick="#9a6e1c", title="#2b2218", rule="#cdbfa8", text="#2b2218", text_dim="#5c5143",
        unit="#7a5410", accent="#a8741c", dim="#c4b398", track="#8f7d60", cap="#3a332c",
        cap_edge="#1d1915", cap_hi="#4d453c", ridge="#6c6052", pointer="#fbf6ee", well="#e2d8c6",
        well_edge="#c2b39b", sel="#2443a8", sel_top="#3253b8", sel_text="#ffffff", tab_text="#2443a8",
        keys="#fbfaf7", keys_black="#26211b", status="#ddd3c2"),
    ("club", "noche"): dict(
        bg="#0a171c", chrome="#071216", panel_top="#142a31", panel="#0e2127", panel_edge="#27464e",
        tick="#d4a446", title="#e6efee", rule="#2b4a52", text="#dce9e8", text_dim="#8ba7a7",
        unit="#e0b65a", accent="#d4a446", dim="#55686a", track="#5d8285", cap="#22292b",
        cap_edge="#091012", cap_hi="#333c3e", ridge="#4c5a5c", pointer="#f2f6f5", well="#07161a",
        well_edge="#27464e", sel="#24407e", sel_top="#2f4f95", sel_text="#ffffff", tab_text="#a9bdf0",
        keys="#d6dcdc", keys_black="#0d1416", status="#071216", trim="#b8893a"),
    ("club", "papel"): dict(
        bg="#e2ebe8", chrome="#d4e0dc", panel_top="#f3f7f5", panel="#e9f0ed", panel_edge="#b4c7c2",
        tick="#8a6416", title="#10262b", rule="#c2d2ce", text="#12282d", text_dim="#465d61",
        unit="#7a5410", accent="#9a6e1c", dim="#b7c5c1", track="#6f878a", cap="#2e3537",
        cap_edge="#161b1c", cap_hi="#434b4d", ridge="#5d6a6c", pointer="#f7faf9", well="#d9e4e1",
        well_edge="#b0c2be", sel="#2443a8", sel_top="#3253b8", sel_text="#ffffff", tab_text="#2443a8",
        keys="#fbfcfb", keys_black="#1a2224", status="#d4e0dc", trim="#a37624"),
    ("burdeos", "noche"): dict(
        bg="#1a0d10", chrome="#12090b", panel_top="#2b161b", panel="#221115", panel_edge="#45252b",
        tick="#e0b45c", title="#f2e2e2", rule="#4d2b31", text="#efdfdf", text_dim="#a88d90",
        unit="#e2b85a", accent="#e0b45c", dim="#6e5046", track="#87606a", cap="#2a2325",
        cap_edge="#0f0a0b", cap_hi="#3a3133", ridge="#5a4a4d", pointer="#f8eeee", well="#12090b",
        well_edge="#45252b", sel="#24407e", sel_top="#2f4f95", sel_text="#ffffff", tab_text="#a9bdf0",
        keys="#dad2d2", keys_black="#160e10", status="#12090b"),
}


def lum(h):
    c = kit.hexc(h)[:3]
    v = [x / 255 for x in c]
    v = [x / 12.92 if x <= 0.03928 else ((x + 0.055) / 1.055) ** 2.4 for x in v]
    return 0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2]


def contrast(a, b):
    la, lb = lum(a), lum(b)
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)


def check(skin):
    out = []
    for fg in ("text", "text_dim", "unit", "title", "tab_text"):
        for bg in ("panel", "panel_top", "well"):
            out.append((fg, bg, contrast(skin[fg], skin[bg])))
    out.append(("sel_text", "sel", contrast(skin["sel_text"], skin["sel"])))
    out.append(("accent arc", "panel", contrast(skin["accent"], skin["panel"])))
    out.append(("track", "panel", contrast(skin["track"], skin["panel"])))
    return out


def keyboard(c, x, y, w, h, skin, lo=44, hi=84, rng=(49, 80), play=58, accent=None):
    whites = [n for n in range(36, 97) if n % 12 in (0, 2, 4, 5, 7, 9, 11)]
    kw = w / len(whites)
    pos = {}
    for i, n in enumerate(whites):
        inr = rng[0] <= n <= rng[1]
        col = skin["keys"] if inr else kit.mix(skin["keys"], skin["bg"], 0.45)
        if n == play:
            col = kit.mix(skin["accent"], "#ffffff", 0.35)
        c.rect(x + i * kw, y, kw - 1.2, h, fill=col, r=1.5)
        pos[n] = x + i * kw
    for i, n in enumerate(whites):
        b = n + 1
        if b % 12 in (1, 3, 6, 8, 10) and b <= 96:
            inr = rng[0] <= b <= rng[1]
            col = skin["keys_black"] if inr else kit.mix(skin["keys_black"], skin["bg"], 0.5)
            if b == play:
                col = skin["accent"]
            c.rect(x + i * kw + kw * 0.62, y, kw * 0.72, h * 0.6, fill=col, r=1.2)
    # the instrument's range as a brass rule over the keys
    x0 = pos.get(rng[0], pos.get(rng[0] + 1, x))
    x1 = pos.get(rng[1], pos.get(rng[1] - 1, x + w)) + kw
    c.rect(x0, y - 6, x1 - x0, 3, fill=skin["accent"], r=1.5)
    c.text(x0, y - 9, "Registro del alto (sonido real): Re♭3 – La♭5", size=10.5, fill=skin["text_dim"], face="sans", anchor="ls")


def window(scene_img, skin_key, theme, out, inst="alto", W=1120, H=700, scale=2):
    sk = SKINS[(skin_key, theme)]
    c = Canvas(W, H, scale, sk["bg"])
    # title bar
    c.rect(0, 0, W, 28, fill=sk["chrome"])
    c.text(10, 18.5, "▸", size=11, fill=sk["text_dim"])
    c.circle(31, 14, 8, fill=sk["accent"])
    c.text(31, 18.5, "H", size=11, fill=sk["chrome"], face="sans-b", anchor="ms")
    c.text(45, 19, "Halitus", size=13, fill=sk["title"], face="sans-b")
    c.text(103, 19, "(Vientos)", size=12, fill=sk["text_dim"], face="sans")
    c.text(318, 19, "‹", size=14, fill=sk["text_dim"])
    c.rect(332, 5, 300, 18, fill=sk["well"], outline=sk["well_edge"], r=3, width=0.8)
    c.text(345, 18.5, "☆", size=12, fill=sk["text_dim"], face="sans")
    c.text(482, 18.5, "Alto · Balada a media luz", size=12, fill=sk["text"], face="sans", anchor="ms")
    c.text(620, 18.5, "▾", size=11, fill=sk["text_dim"], anchor="ms")
    c.text(640, 19, "›", size=14, fill=sk["text_dim"])
    kit.tabs(c, 660, 5, 54, 18, ["A", "B"], 0, sk)
    c.text(722, 19, "↶  ↷", size=12, fill=sk["text_dim"])
    kit.tabs(c, 752, 5, 272, 18, ["Tocar", "Mezclador", "Editar", "Matriz"], 0, sk)
    c.text(1032, 19, "•••", size=11, fill=sk["text_dim"])
    c.text(1058, 18.5, "–   ☐   ✕", size=11, fill=sk["text_dim"])

    if "trim" in sk:
        c.rect(0, 28, W, 1.2, fill=sk["trim"])
    # the scene
    sx, sy, sw, sh = 8, 34, 616, 456
    kit.section(c, sx, sy, sw, sh, "El saxofón y su sala", sk)
    if "trim" in sk:
        c.rect(sx + 4.5, sy + 24.5, sw - 9, sh - 29, outline=sk["trim"], r=5, width=1.4)
    c.image(scene_img, sx + 6, sy + 26, sw - 12, sh - 32, r=4)
    # chips over the scene (as Tympanum's)
    kit.chip(c, sx + sw - 262, sy + 34, "Sala  " + ("Escenario" if theme == "noche" else "Estudio") + " ▾", sk, w=128)
    kit.chip(c, sx + sw - 128, sy + 34, "Mostrar micrófonos", sk, w=116)
    # the live readout (as Arcus's)
    rx, ry, rw = sx + 120, sy + sh - 52, sw - 240
    c.rect(rx, ry, rw, 38, fill=(10, 8, 7, 200), r=5)
    c.text(rx + rw / 2, ry + 15, "Nota  Si♭3  ·  escrita Sol4      Digitación  ● ● ●  |  ○ ○ ○", size=11,
           fill="#f2ead9", face="sans", anchor="ms")
    c.text(rx + rw / 2, ry + 31, "Dinámica  mf      Soplo  72 %      Aire  +3,0 dB      Vibrato  10 ¢ · 4,85 Hz",
           size=11, fill="#f2ead9", face="sans", anchor="ms")

    # the right column
    x0, wcol = 632, W - 640
    y = 34
    kit.section(c, x0, y, wcol, 150, "Instrumento", sk)
    kit.tabs(c, x0 + 12, y + 28, wcol - 24, 22, ["Alto", "Tenor", "Soprano", "Barítono"], 0 if inst == "alto" else 1, sk, dim_from=2)
    ky = y + 104
    kit.knob(c, x0 + 62, ky, 17, 0.62, "Dinámica", "mf", "", sk)
    kit.knob(c, x0 + 172, ky, 17, 0.25, "Aire", "+3,0", "dB", sk)
    kit.knob(c, x0 + 282, ky, 17, 0.5, "Ataque", "Natural", "", sk)
    kit.knob(c, x0 + 392, ky, 17, 0.5, "Afinación", "0", "¢", sk, bipolar=True)
    y += 158
    kit.section(c, x0, y, wcol, 112, "Vibrato", sk)
    ky = y + 66
    kit.knob(c, x0 + 82, ky, 17, 0.25, "Profundidad", "10", "¢", sk)
    kit.knob(c, x0 + 236, ky, 17, 0.46, "Velocidad", "4,85", "Hz", sk)
    kit.knob(c, x0 + 390, ky, 17, 0.25, "Entrada", "250", "ms", sk)
    y += 120
    kit.section(c, x0, y, wcol, 86, "Micrófono y sala", sk)
    kit.tabs(c, x0 + 12, y + 30, 230, 22, ["Campana", "Llaves", "Sala"], 0, sk)
    c.text(x0 + 258, y + 46, "Sala", size=11.5, fill=sk["text"], face="cond-m")
    c.rect(x0 + 288, y + 39, 120, 4, fill=sk["track"], r=2)
    c.rect(x0 + 288, y + 39, 46, 4, fill=sk["accent"], r=2)
    c.circle(x0 + 334, y + 41, 5, fill=sk["pointer"])
    c.text(x0 + 420, y + 46, "38", size=11, fill=sk["text"], face="sans")
    c.text(x0 + 436, y + 46, "%", size=11, fill=sk["unit"], face="sans")
    c.text(x0 + 12, y + 74, "Soplo desde  CC2 (soplo) ▾", size=10.5, fill=sk["text_dim"], face="sans")
    y += 94
    kit.section(c, x0, y, wcol, 490 - y, "Vista", sk)
    rows = (("Músico", ["Ella", "Él", "Ninguno"], 0), ("Movimiento", ["Quieto", "Sutil", "Vivo"], 1))
    for i, (lab, items, on) in enumerate(rows):
        yy = y + 30 + i * 28
        c.text(x0 + 14, yy + 15, lab, size=11.5, fill=sk["text"], face="cond-m")
        kit.tabs(c, x0 + 86, yy, 170, 21, items, on, sk)
    for i, (lab, val) in enumerate((("Acabado", "Laca oro ▾"), ("Cámara", "Plano medio ▾"))):
        yy = y + 30 + i * 28
        c.text(x0 + 276, yy + 15, lab, size=11.5, fill=sk["text"], face="cond-m")
        c.rect(x0 + 334, yy, 122, 21, fill=sk["well"], outline=sk["well_edge"], r=4, width=0.8)
        c.text(x0 + 344, yy + 15, val, size=11, fill=sk["text"], face="sans")
    # macros, modulation and the keyboard
    my = 498
    kit.section(c, 8, my, 700, 86, "Macros", sk)
    for i, (lab, val) in enumerate((("EXPRESIÓN", "100 %"), ("SOPLO", "72 %"), ("AIRE", "25 %"), ("VIBRATO", "25 %"))):
        kx = 44 + i * 168
        kit.knob(c, kx, my + 52, 15, [1.0, 0.72, 0.25, 0.25][i], "", "", "", sk)
        c.text(kx + 24, my + 50, lab, size=10.5, fill=sk["text"], face="cond-m")
        c.text(kx + 24, my + 64, val, size=10.5, fill=sk["text_dim"], face="sans")
    kit.section(c, 716, my, W - 724, 86, "Modulación", sk)
    xx = 728
    for s in ("Soplo CC2", "EXPR CC11", "MW", "AT"):
        xx += kit.chip(c, xx, my + 34, s, sk) + 6
    keyboard(c, 10, 604, W - 20, 70, sk)
    c.rect(0, H - 20, W, 20, fill=sk["status"])
    c.text(10, H - 6, "Señala un control para ver qué hace", size=10.5, fill=sk["text_dim"], face="sans")
    c.text(W - 200, H - 6, "Voces 1 / 1", size=10.5, fill=sk["text_dim"], face="sans")
    c.text(W - 110, H - 6, "SAL", size=10.5, fill=sk["text_dim"], face="sans")
    c.rect(W - 84, H - 13, 70, 6, fill=sk["well"], r=1)
    c.rect(W - 84, H - 13, 44, 6, fill="#5fbf73", r=1)
    img = c.done()
    img.save(out)
    return img


def main():
    rd, od = sys.argv[1], sys.argv[2]
    os.makedirs(od, exist_ok=True)
    night = Image.open(os.path.join(rd, "view-alto.png"))
    day = Image.open(os.path.join(rd, "view-alto-dia.png")) if os.path.exists(os.path.join(rd, "view-alto-dia.png")) else night
    for (skin, theme), sk in SKINS.items():
        img = night if theme == "noche" else day
        window(img, skin, theme, os.path.join(od, f"view-{skin}-{theme}.png"))
        res = check(sk)
        bad = [(fg, bg, round(r, 2)) for fg, bg, r in res
               if r < (3.0 if fg in ("accent arc", "track") else 4.5)]
        text = min(r for fg, bg, r in res if fg not in ("accent arc", "track"))
        print(skin, theme, "lowest text %.2f:1" % text, "| under the floor:", bad or "none")


if __name__ == "__main__":
    main()
