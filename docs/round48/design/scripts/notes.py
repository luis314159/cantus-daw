"""Four note-colour options for direction A (item 58, owner's request 2026-12-09), per look.
note(opt, look, row, vel, kind, selected) -> a style dict; lane(opt, look) -> the lanes' colour.
Colours are plain hex (proposals: the chosen one becomes tokens)."""
import colorsys
from svgkit import tok

LOOKS = {"calm": "Slate Lapis Calm", "paper": "Slate Lapis Paper", "night": "Slate Lapis Intense"}
FAMILY_HUE = {"hue.dynamics": 40, "hue.modulation": 262, "hue.tone": 176, "hue.space": 332, "hue.source": 214, "hue.output": 100}
JSAT = {"hue.dynamics": 0.95}
JHUE = {"hue.dynamics": 34}  # the jewel amber leans to orange  # amber needs more saturation to read as a jewel, not bronze
FAMS = ["dynamics", "modulation", "tone", "space", "source", "output"]
USE_TOKENS = False  # option 3 answers token names (notes.jewel.*) instead of hex


def rgb(h):
    return tuple(int(h[i:i + 2], 16) / 255 for i in (1, 3, 5))


def hexc(c):
    return "#" + "".join(f"{max(0, min(255, round(v * 255))):02X}" for v in c)


def lum(h):
    def ch(v):
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = (ch(v) for v in rgb(h))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a, b):
    la, lb = lum(a), lum(b)
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)


def mix(a, b, t):
    A, B = rgb(a), rgb(b)
    return hexc(tuple(x + (y - x) * t for x, y in zip(A, B)))


def at_lum(hue_deg, sat, target):
    """The HSL colour of this hue and saturation whose relative luminance is target."""
    lo, hi = 0.0, 1.0
    for _ in range(40):
        l = (lo + hi) / 2
        c = hexc(colorsys.hls_to_rgb(hue_deg / 360, l, sat))
        if lum(c) < target:
            lo = l
        else:
            hi = l
    return hexc(colorsys.hls_to_rgb(hue_deg / 360, (lo + hi) / 2, sat))


def T(name, look):
    return tok(name, LOOKS[look])[0]


def best_ink(bg):
    dark, light = "#121723", "#FFFFFF"
    return dark if contrast(dark, bg) >= contrast(light, bg) else light


def note(opt, look, hue, vel, selected):
    """Style of one note: well (full-height body fill or None), stroke, fill (velocity fill),
    full (fill spans the whole height), edge (2-px top edge or None), ink (text and roll ticks),
    meter (velocity bar colour or None), outline (extra outline for the selected row or None)."""
    t = vel / 127
    dark = look != "paper"
    s = dict(well=T("editor.row_black", look), stroke=None, fill=None, full=False, edge=None, ink=None, meter=None, outline=None)
    if opt == 1:  # one accent: height and brightness
        acc = T("accent.brand", look)
        if dark:
            s["fill"] = mix("#2D4A91", "#C6D6FC", t)
        else:
            s["fill"] = mix("#B4C1EB", "#16307F", t)
        s["stroke"] = acc
    elif opt == 2:  # neutral slate; the selected row in the accent
        c = (T("accent.brand", look) if selected else ("#A9B3C4" if dark else "#566174"))
        s["fill"], s["stroke"] = c, c
    elif opt == 3 and USE_TOKENS:
        f = "notes.jewel." + hue.split(".")[1]
        s.update(well=f + ".body", fill=f + ".fill", edge=f + ".edge", stroke=f + (".ring" if selected else ".fill"), ink="notes.jewel.ink")
        return s
    elif opt == 3:  # deep family colours: jewel fill, deep body, bright top edge (= the tokens)
        v, f = token_values(look), "notes.jewel." + hue.split(".")[1]
        s.update(well=v[f + ".body"], fill=v[f + ".fill"], edge=v[f + ".edge"], stroke=v[f + (".ring" if selected else ".fill")])
    elif opt == 4:  # velocity as intensity (FL, Ableton) + a meter on each note
        h = FAMILY_HUE[hue]
        if dark:
            grey, full = "#6E7A8E", at_lum(h, 0.72, 0.30)
        else:
            grey, full = "#9AA3B3", at_lum(h, 0.70, 0.13)
        c = mix(grey, full, t)
        s.update(well=None, fill=c, full=True, stroke=c)
        if selected:
            s["outline"] = T("text.primary", look)
    s["ink"] = best_ink(s["fill"])
    if opt == 4:
        s["meter"] = s["ink"]
    return s


def lane(opt, look, hue):
    if opt == 3 and USE_TOKENS:
        return "notes.jewel." + hue.split(".")[1] + ".fill"
    if opt in (1, 2):
        return T("accent.brand", look)
    if opt == 3:
        return token_values(look)["notes.jewel." + hue.split(".")[1] + ".fill"]
    return at_lum(FAMILY_HUE[hue], 0.72, 0.30) if look != "paper" else at_lum(FAMILY_HUE[hue], 0.70, 0.13)


def token_values(look):
    """Every note-colour token of the four options in one look (names without 'color.')."""
    dark = look != "paper"
    v = {}
    # 1 · one accent: the velocity fill runs from soft to loud; the edge is the accent
    v["notes.accent.soft"], v["notes.accent.loud"] = ("#2D4A91", "#C6D6FC") if dark else ("#B4C1EB", "#16307F")
    v["notes.accent.edge"] = T("accent.brand", look)
    v["notes.accent.ink"] = "#121723" if dark else "#FFFFFF"
    # 2 · neutral; the selected row takes the accent
    v["notes.neutral.fill"] = "#A9B3C4" if dark else "#566174"
    v["notes.neutral.selected"] = T("accent.brand", look)
    v["notes.neutral.ink"] = best_ink(v["notes.neutral.fill"])
    v["notes.neutral.ink_selected"] = best_ink(v["notes.neutral.selected"])
    # 3 · jewel: deep body, jewel fill, bright top edge; ring = the selected row's outline
    for f in FAMS:
        hue = "hue." + f
        h = JHUE.get(hue, FAMILY_HUE[hue])
        if dark:
            fill, body, edge = at_lum(h, JSAT.get(hue, 0.78), 0.165), at_lum(h, 0.55, 0.028), tok(hue, LOOKS[look])[0]
            ring = edge
        else:
            fill, body, edge = at_lum(h, JSAT.get(hue, 0.80), 0.105), at_lum(h, 0.60, 0.70), at_lum(h, 0.75, 0.035)
            ring = fill
        v[f"notes.jewel.{f}.body"], v[f"notes.jewel.{f}.fill"], v[f"notes.jewel.{f}.edge"], v[f"notes.jewel.{f}.ring"] = body, fill, edge, ring
    v["notes.jewel.ink"] = "#FFFFFF"
    # 4 · velocity as intensity: soft grey to the loud family colour; the ink with more contrast
    v["notes.velocity.soft"] = "#6E7A8E" if dark else "#9AA3B3"
    for f in FAMS:
        h = FAMILY_HUE["hue." + f]
        v[f"notes.velocity.{f}.loud"] = at_lum(h, 0.72, 0.30) if dark else at_lum(h, 0.70, 0.13)
    v["notes.velocity.ink_dark"], v["notes.velocity.ink_light"] = "#121723", "#FFFFFF"
    return v
