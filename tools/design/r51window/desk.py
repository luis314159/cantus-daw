"""Page «03 Desk»: the six boards of desk-audit/audit.md §6, drawn from the kit's tokens and the
desk.* tokens (desk_tokens.py). Every colour is a token where one exists, so one board shows
the three looks by the theme switch; the only plain hex is the theme-neutral shading (the
knob's light from above and its soft shadow, white and near-black at low alpha).

Each board: parts(), a list of (part name, Pic factory, x, y); sizes in BOARDS."""
import math
from svgkit import Pic

SHADOW = "#070B14"


def ang(p):
    return 135 + 270 * max(0.0, min(1.0, p))


def pol(cx, cy, r, a):
    return cx + r * math.cos(math.radians(a)), cy + r * math.sin(math.radians(a))


# ------------------------------------------------------------------ the calm desk knob (K1 + K2)
def calm_knob(p, pre, cx, cy, br, value, default=0.5, state="rest", gap=4.5, mod=None):
    """K1: no dish, no centre dot; the socket line is the value's track; one soft shadow (K2)."""
    rs = br + gap
    hot = state in ("hover", "drag")
    p.grad_disc(f"{pre} / Shadow", cx, cy + 2.0, br + 1.6,
                [(0, SHADOW, 0.42), (0.72, SHADOW, 0.34), (1, SHADOW, 0)], radial=("50%", "50%", "50%"))
    p.ring(f"{pre} / Socket", cx, cy, rs, "desk.socket_disabled" if state == "disabled" else "desk.socket", 1.0)
    p.arc(f"{pre} / Socket lip", cx, cy, rs + 1.0, 25, 155, "desk.socket_lip", 0.8, cap="butt")
    if hot:
        p.arc(f"{pre} / Track", cx, cy, rs, ang(0), ang(1), "desk.track_hover", 1.0, cap="butt")
    p.disc(f"{pre} / Body", cx, cy, br, "desk.knob.body_disabled" if state == "disabled" else "desk.knob.body")
    if state != "disabled":
        lift = 0.06 if hot else 0.0
        p.grad_disc(f"{pre} / Light", cx, cy, br, [(0, "#FFFFFF", 0.07 + lift), (0.5, "#FFFFFF", lift * 0.5),
                                                   (0.5, "#000000", 0), (1, "#000000", 0.14)])
    p.ring(f"{pre} / Edge", cx, cy, br - 0.45, "desk.knob.edge_disabled" if state == "disabled" else "desk.knob.edge", 0.9)
    if state != "disabled" and abs(value - default) > 0.002:
        a0, a1 = sorted((ang(default), ang(value)))
        if state == "drag":
            p.arc(f"{pre} / Halo", cx, cy, rs - 0.5, a0, a1, "accent.selection_tint", 4.0, cap="round")
        p.arc(f"{pre} / Value", cx, cy, rs, a0, a1, "desk.arc_auto" if state == "auto" else "desk.arc", 2.0, cap="butt")
    pc = {"disabled": "desk.pointer.disabled", "auto": "desk.pointer.auto", "hover": "text.primary",
          "drag": "text.primary"}.get(state, "desk.pointer.rest")
    a = ang(value)
    x0, y0 = pol(cx, cy, br * 0.48, a)
    x1, y1 = pol(cx, cy, br * 0.80, a)
    p.line(f"{pre} / Pointer", x0, y0, x1, y1, pc, 1.7)
    if state == "auto":
        p.disc(f"{pre} / Automated", cx, cy + rs + 2.6, 1.5, "accent.automated")
    if state == "mod":
        lo, hi = max(0, value - 0.14), min(1, value + 0.14)
        p.arc(f"{pre} / Mod range", cx, cy, rs + 2.6, ang(lo), ang(hi), "accent.modulated", 1.4, cap="round")
        mx, my = pol(cx, cy, rs + 2.6, ang(min(1, value + 0.09)))
        p.disc(f"{pre} / Mod now", mx, my, 1.6, "accent.modulated")


HEADS = {"Wide": (62, 110, 5, 10, 4.5), "Compact": (32, 90, 2, 8, 3.5), "Large": (72, 110, 5, 11, 4.5)}
STATES = [("rest", 0.5, "Reposo C"), ("rest", 0.325, "Reposo 35 L"), ("hover", 0.325, "Bajo la mano"),
          ("drag", 0.325, "Arrastre"), ("auto", 0.325, "Automatizado"), ("disabled", 0.325, "Inactivo"),
          ("mod", 0.325, "Modulado")]


def head(p, pre, x, y, kind, br, state, value):
    """A strip head as K1 + K2 draw it: the plate, the knob, M and S unboxed."""
    w, h, inset, rad, gap = HEADS[kind]
    rs = br + gap
    p.rect(f"{pre} / Strip", x, y, w, h, "mixer.strip")
    ptop = y + 20
    ph = 2 * rs + 10
    p.rect(f"{pre} / Plate", x + inset, ptop, w - 2 * inset, ph, "desk.plate", rad)
    cx, cy = x + w / 2, ptop + ph / 2
    calm_knob(p, f"{pre} / Knob", cx, cy, br, value, 0.5, state, gap)
    if state == "drag":
        pw = min(w - 4, 34)
        p.rect(f"{pre} / Pill", cx - pw / 2, y + 3, pw, 14, "device.value_pill", 3)
        p.text(f"{pre} / Pill value", "35 L", "value", "text.primary", cx - pw / 2, y + 3, pw, 14, "center")
    my = ptop + ph + 6
    cw = 16 if kind != "Compact" else 13
    p.text(f"{pre} / M", "M", "label", "text.secondary", cx - cw - 1, my, cw, 16, "center")
    p.text(f"{pre} / S", "S", "label", "text.secondary", cx + 1, my, cw, 16, "center")


def group(name, kind, br, labels=True, note=""):
    w, h = HEADS[kind][:2]
    step = w + (6 if kind != "Compact" else 6)
    p = Pic(name, 7 * step - 6, h + 34)
    p.text(f"{name} / Caption", {"Wide": f"Ancho 62 × 110 · cuerpo Ø{2*br:g}", "Large": f"Grande 72 × 110 · cuerpo Ø{2*br:g}",
                                 "Compact": f"Compacto 32 × 90 · Ø{2*br:g}"}[kind] + note, "label",
           "text.primary" if "elegido" in note else "text.secondary", 0, 0, 7 * step, 16, "left")
    for i, (st, v, word) in enumerate(STATES):
        x = i * step
        head(p, f"{name} / {i+1}", x, 18, kind, br, st, v)
        p.text(f"{name} / {i+1} / State", word if kind != "Compact" else str(i + 1), "micro", "text.placeholder",
               x - 4, 18 + h + 2, w + 8, 14, "center")
    return p


def title(name, w, big, small):
    p = Pic(name, w, 44)
    p.text(f"{name} / Title", big, "title", "text.primary", 0, 0, w, 20, "left")
    p.text(f"{name} / Subtitle", small, "label", "text.secondary", 0, 22, w, 16, "left")
    return p


def notes_pic(name, w, lines):
    p = Pic(name, w, 16 * len(lines))
    for i, t in enumerate(lines):
        p.text(f"{name} / Line {i+1}", t, "label", "text.secondary", 0, 16 * i, w, 16, "left")
    return p


def board1():
    return [
        ("Title", lambda: title("Title", 1060, "Mando · Escritorio · Calma (K1 + K2 + K6)",
                                "1:1. Un tercer acabado junto a Glow y Crisp (Estilo de mando ▸ Calma). Placa por cabeza, una sola sombra, "
                                "la línea del zócalo es la pista del valor."), 20, 14),
        ("Wide 28", lambda: group("Wide 28", "Wide", 14, note=" · elegido (2026-12-09)"), 20, 66),
        ("Wide 24", lambda: group("Wide 24", "Wide", 12, note=" · solo comparación (hoy)"), 560, 66),
        ("Large 28", lambda: group("Large 28", "Large", 14, note=" · elegido"), 20, 228),
        ("Compact 20", lambda: group("Compact 20", "Compact", 10, note=" · elegido (2026-12-10)"), 590, 228),
        ("Large 24", lambda: group("Large 24", "Large", 12, note=" · solo comparación"), 20, 390),
        ("Compact 18", lambda: group("Compact 18", "Compact", 9, note=" · solo comparación (hoy)"), 590, 390),
        ("Legend", lambda: notes_pic("Legend", 220, ["Compacto, columnas 1–7:", "reposo C · reposo 35 L · bajo la mano ·",
                                                     "arrastre · automatizado · inactivo ·", "modulado."]), 868, 250),
        ("Notes", lambda: notes_pic("Notes", 1060, [
            "Contraste (Calma / Noche / Papel): puntero en reposo 3.1 / 3.1 / 3.0 · bajo la mano 5.5 / 5.6 / 16.5 · automatizado 4.0 / 4.2 / 5.7 · "
            "inactivo 3.2 / 3.4 / 3.0 · luz del valor en la placa 5.5 / 5.8 / 6.1.",
            "En reposo, un mando centrado muestra una sola marca (el puntero); fuera del centro, dos (puntero y luz). "
            "El dueño eligió Ø28 en anchas (2026-12-09) y Ø20 en compactas (2026-12-10); Ø24 y Ø18, los de hoy, quedan como comparación."]), 20, 560),
    ]


# ------------------------------------------------------------------ the plain Mini knob (K4 / R1)
def mini_knob(p, pre, cx, cy, value, default, state="rest", br=8.5, on="panel", k=1.0):
    """K4: one body, one pointer, one shadow; no groove and no arc at rest."""
    br *= k
    p.grad_disc(f"{pre} / Shadow", cx, cy + 1.6 * k, br + 1.2 * k,
                [(0, SHADOW, 0.5), (0.7, SHADOW, 0.38), (1, SHADOW, 0)], radial=("50%", "50%", "50%"))
    p.disc(f"{pre} / Body", cx, cy, br, f"desk.mini.{on}.disabled" if state == "disabled" else f"desk.mini.{on}.body")
    if state != "disabled":
        lift = 0.06 if state in ("hover", "drag") else 0.0
        p.grad_disc(f"{pre} / Light", cx, cy, br, [(0, "#FFFFFF", 0.06 + lift), (0.5, "#FFFFFF", lift * 0.5),
                                                   (0.5, "#000000", 0), (1, "#000000", 0.18)])
    p.ring(f"{pre} / Edge", cx, cy, br - 0.4 * k, "desk.mini.edge", 0.8 * k)
    if state in ("hover", "drag", "auto") and abs(value - default) > 0.002:
        col = {"hover": f"desk.mini.{on}.arc_hover", "drag": "desk.arc", "auto": "desk.arc_auto"}[state]
        a0, a1 = sorted((ang(default), ang(value)))
        p.arc(f"{pre} / Arc", cx, cy, br + 2.3 * k, a0, a1, col, 1.4 * k, cap="butt")
    if state == "mod":
        lo, hi = max(0, value - 0.16), min(1, value + 0.16)
        p.arc(f"{pre} / Mod range", cx, cy, br + 2.3 * k, ang(lo), ang(hi), "accent.modulated", 1.4 * k, cap="round")
    pc = {"disabled": "text.disabled", "auto": "desk.pointer.auto"}.get(state, "text.primary")
    a = ang(value)
    x0, y0 = pol(cx, cy, br * 0.38, a)
    x1, y1 = pol(cx, cy, br * 0.86, a)
    p.line(f"{pre} / Pointer", x0, y0, x1, y1, pc, 1.8 * k)


MSTATES = [("rest", "Reposo"), ("hover", "Bajo la mano"), ("drag", "Arrastre"), ("auto", "Automatizado"),
           ("disabled", "Inactivo"), ("mod", "Modulado")]
MVALUES = [("Pan C", 0.5, 0.5), ("Pan 35 L", 0.325, 0.5), ("Vol 78 %", 0.78, 0.78), ("Vol 50 %", 0.5, 0.78)]


def mini_grid(name, k):
    cell = 20 * k
    gx = cell + (14 if k > 1 else 18)
    gy = cell + (12 if k > 1 else 14)
    p = Pic(name, 78 + 6 * gx, 18 + 4 * gy)
    p.rect(f"{name} / Ground", 0, 0, 78 + 6 * gx, 18 + 4 * gy, "surface.panel", 6)
    for j, (_, word) in enumerate(MSTATES):
        p.text(f"{name} / Head {j+1}", word if k > 1 else str(j + 1), "micro", "text.placeholder", 78 + j * gx + cell / 2 - 6 - gx / 2, 2, gx, 14, "center")
    for i, (word, v, d) in enumerate(MVALUES):
        y = 18 + i * gy
        p.text(f"{name} / Row {i+1}", word, "label", "text.secondary", 8, y, 66, cell, "left")
        for j, (st, _) in enumerate(MSTATES):
            mini_knob(p, f"{name} / {i+1}.{j+1}", 78 + j * gx + cell / 2 - 6, y + cell / 2, v, d, st, k=k)
    return p


def name_key(p, pre, x, y, w, h, fam, word, selected=False, sub=False):
    """R3: a raised key in the channel's colour (row mixed 34 % toward the hue), lit top, darker foot."""
    f = f"desk.rack.key.{fam}"
    face, ink = (f + ".sub", f + ".sub_ink") if sub else ((f + ".lit", f + ".lit_ink") if selected else (f + ".top", f + ".ink"))
    p.rect(f"{pre}", x, y, w, h, face, 3)
    p.grad_rect(f"{pre} / Shade", x, y, w, h, 3, [(0, "#FFFFFF", 0.05 if not sub else 0), (1, "#000000", 0.10)])
    p.rect(f"{pre} / Top light", x + 2, y, w - 4, 1, "#FFFFFF", 0, opacity=0.16)
    p.rect(f"{pre} / Foot", x + 2, y + h - 1, w - 4, 1, f + ".foot")
    if selected:
        p.rect(f"{pre} / Selected", x, y, w, h, None, 3, stroke="accent.selection", sw=1.5)
    p.text(f"{pre} / Name", word, "title" if not sub else "control", ink, x + 8, y, w - 12, h, "left")


def rack_row_ctx(name):
    """One rack row at 1:1, the plain knob in place (board 6 draws the whole rack)."""
    w = 320
    p = Pic(name, w, 64)
    p.text(f"{name} / Caption", "En una fila del rack (1:1)", "label", "text.secondary", 0, 0, w, 16, "left")
    y = 22
    p.rect(f"{name} / Row", 0, y, w, 30, "surface.panel", 3)
    p.disc(f"{name} / LED", 14, y + 15, 4.5, "accent.led_on")
    p.ring(f"{name} / LED ring", 14, y + 15, 4.5, "desk.mini.edge", 1.0)
    mini_knob(p, f"{name} / Pan", 38, y + 15, 0.5, 0.5)
    mini_knob(p, f"{name} / Vol", 62, y + 15, 0.78, 0.78)
    p.rect(f"{name} / Number", 80, y + 6, 22, 18, "desk.rack.number", 3)
    p.text(f"{name} / Number value", "3", "value", "desk.rack.number_ink", 80, y + 6, 22, 18, "center")
    name_key(p, f"{name} / Key", 108, y + 4, 110, 22, "source", "Bombo")
    for s in range(4):
        p.rect(f"{name} / Step {s+1}", 226 + s * 21, y + 5, 18, 20, "steps.odd", 2)
    return p


def strip_ctx(name):
    """Two send knobs on a mixer strip (1:1)."""
    p = Pic(name, 150, 100)
    p.text(f"{name} / Caption", "Envíos en una tira (1:1)", "label", "text.secondary", 0, 0, 150, 16, "left")
    p.rect(f"{name} / Strip", 0, 22, 62, 76, "mixer.strip")
    for i, (word, v) in enumerate((("Rev", 0.62), ("Dly", 0.0))):
        y = 34 + i * 34
        mini_knob(p, f"{name} / Send {i+1}", 16, y + 6, v, 0.0, "rest", on="strip")
        p.text(f"{name} / Send {i+1} name", word, "label", "text.secondary", 30, y - 2, 30, 16, "left")
    return p


def board2():
    return [
        ("Title", lambda: title("Title", 860, "Mando · Mini · liso (K4 / R1)",
                                "Celda de 20 pt, cuerpo Ø17, un puntero, una sombra. Sin surco ni arco en reposo; el arco aparece bajo la mano."), 20, 14),
        ("Grid 2.5x", lambda: mini_grid("Grid 2.5x", 2.5), 20, 62),
        ("Grid 1x", lambda: mini_grid("Grid 1x", 1.0), 560, 62),
        ("Rack row", lambda: rack_row_ctx("Rack row"), 560, 226),
        ("Strip", lambda: strip_ctx("Strip"), 560, 292),
        ("Notes", lambda: notes_pic("Notes", 520, ["A 2,5× y a 1:1, columnas 1–6: reposo · bajo la mano · arrastre · automatizado · inactivo · modulado.",
                                                   "Puntero sobre el cuerpo 11.0 / 11.7 / 14.9; arco bajo la mano 5.3 / 5.2 / 4.6 (Calma / Noche / Papel).",
                                                   "El mando del rack sigue el ajuste «Mandos del mezclador y del rack»; Glow o Crisp conservan el aspecto de hoy."]), 20, 340),
    ]


BOARDS = {
    "D1": ("Knob · Desk · Calma", 0, 0, 1100, 620, board1),
    "D2": ("Knob · Mini · plain", 1200, 0, 900, 400, board2),
}


# ------------------------------------------------------------------ board 3: the strip head (M3 + M4 + M7 + the plate)
FX = {"EQ": "tone", "Comp": "dynamics", "Reverb": "space", "Delay": "modulation", "Sat": "output", "Gate": "source"}


def led(fam):
    """An insert's LED: the family's hue; violet's own token reads 3:1 on every strip body."""
    return "desk.led.modulation" if fam == "modulation" else "hue." + fam


ON_FILL = {"M": "hue.dynamics", "S": "desk.badge.solo", "∅": "accent.selection_tint", "⇄": "accent.selection_tint"}


def record_dot(p, name, cx, cy, r, ring=1.5):
    """The red record dot with a thin ring of the band's ink, so it reads 3:1 on any track colour."""
    p.disc(f"{name} ring", cx, cy, r + ring, "accent.primary_ink")
    p.disc(name, cx, cy, r, "accent.record")


def glyph_key(p, pre, x, y, w, h, word, state, ink="text.secondary"):
    """M3: a toggle as a glyph on the strip; the key's outline on hover; a filled key when on."""
    if state == "hover":
        p.rect(f"{pre} / Key", x, y, w, h, None, 3, stroke="lines.control_edge", sw=1)
        ink = "text.primary"
    elif state == "on":
        fill = ON_FILL[word]
        p.rect(f"{pre} / Key", x, y, w, h, fill, 3)
        ink = "accent.primary_ink" if word in ("M", "S") else "text.primary"
    elif state == "disabled":
        ink = "text.disabled"
    p.text(f"{pre} / Glyph", word, "label", ink, x, y, w, h, "center")


def meter_fill(p, pre, x, y, w, h, level):
    """A playing meter: green to 70 %, amber to 88 %, red above, filled from the bottom."""
    for lo, hi, t, nm in ((0, 0.70, "meters.low", "Low"), (0.70, 0.88, "meters.mid", "Mid"), (0.88, 1.0, "meters.high", "High")):
        top = min(level, hi)
        if top > lo:
            p.rect(f"{pre} / {nm}", x, y + h * (1 - top), w, h * (top - lo), t, 0)


def eq_line(p, pre, x0, x1, y, ink="text.placeholder"):
    w = x1 - x0
    pts = [(0, 6), (0.18, 6), (0.3, 9), (0.45, 7), (0.6, 2), (0.72, 5), (0.85, 6), (1, 6)]
    p.path(pre, lambda X, Y: "M " + " L ".join(f"{X(x0 + a * w):.2f} {Y(y + b):.2f}" for a, b in pts), ink, 1.0)


def fader_ctx(p, pre, x, y, w, h, fam, level, selected, compact=False, cap="linea", meter=None):
    """Below the head: the groove, the meter slots and the quiet cap (Studio — línea)."""
    gx = x + (w * 0.38 if not compact else w * 0.42)
    p.rect(f"{pre} / Groove", gx - 1.5, y, 3, h, "fader.groove", 1.5)
    for i in range(2):
        mx = x + w * (0.66 if not compact else 0.74) + i * 4
        p.rect(f"{pre} / Meter {i+1}", mx, y, 3, h, "meters.well", 1)
        if meter:
            meter_fill(p, f"{pre} / Meter {i+1}", mx, y, 3, h, meter[i])
    cy = y + h * (1 - level)
    cw = 24 if not compact else 18
    p.rect(f"{pre} / Cap", gx - cw / 2, cy - 7, cw, 14, "fader.cap_body_mid", 2, stroke="fader.cap_body_foot", sw=1)
    p.rect(f"{pre} / Cap top", gx - cw / 2 + 1, cy - 6, cw - 2, 3, "fader.cap_body_top", 1)
    if selected or cap == "studio":
        p.rect(f"{pre} / Cap insert", gx - cw / 2 + 3, cy - 3, cw - 6, 6, "hue." + fam, 1)
    else:
        p.rect(f"{pre} / Cap line", gx - cw / 2 + 2, cy - 1, cw - 4, 2, "hue." + fam)


WIDE = [  # name, family, inserts [(name, on)], strip state, toggles {key: state}, pan, knob state, level
    ("Bombo", "source", [("EQ", 1), ("Comp", 1)], "rest", {}, 0.5, "rest", 0.72),
    ("Caja", "space", [("EQ", 1), ("Gate", 1), ("Reverb", 1)], "rest", {"M": "hover"}, 0.42, "rest", 0.66),
    ("Hi-hat", "tone", [("EQ", 1)], "selected", {"S": "on"}, 0.5, "rest", 0.6),
    ("Toms", "modulation", [("Comp", 1), ("Reverb", 1)], "routed", {"M": "on"}, 0.62, "rest", 0.58),
    ("Bajo", "output", [("Sat", 1), ("Comp", 1), ("EQ", 1), ("Delay", 1)], "armed", {"∅": "on"}, 0.5, "rest", 0.7),
    ("Acordes", "dynamics", [("EQ", 1), ("Delay", 1)], "auto", {"⇄": "on"}, 0.3, "auto", 0.55),
    ("Lead", "source", [("EQ", 1), ("Reverb", 1)], "rest", {"∅": "disabled", "⇄": "disabled", "M": "disabled", "S": "disabled"}, 0.5, "disabled", 0.62),
    ("Coro", "modulation", [("EQ", 1), ("Comp", 0), ("Reverb", 1)], "routed", {"S": "hover"}, 0.7, "rest", 0.5),
]
WORD = {"rest": "Reposo", "selected": "Elegida", "routed": "A la elegida", "armed": "Armada", "auto": "Automatizada"}
TOGW = {"hover": "mano", "on": "on", "disabled": "inactivo"}


def strip_wide(p, pre, x, y, i, row, H=360, tint=None, cap="linea", meter=None):
    name, fam, ins, st, tog, pan, kst, level = row
    w = 62
    sec = "desk.strip.ink_sel" if st == "selected" else ("desk.strip.ink_t18" if tint == "t18" else "text.secondary")
    body = f"desk.strip.{fam}.{tint}" if tint else ("mixer.strip_selected" if st == "selected" else "mixer.strip")
    sel = st == "selected"  # its own colour lifted: the blue stays in the outline
    p.rect(f"{pre} / Body", x, y, w, H, body + ("_sel" if sel and tint else ""))
    p.rect(f"{pre} / Gap", x + w - 1, y, 1, H, "panel.divider")
    p.rect(f"{pre} / Band", x, y, w - 1, 24, "hue." + fam)
    nx = 14 if i < 9 else 19  # two digits push the name over
    p.text(f"{pre} / Number", str(i + 1), "micro", "accent.primary_ink", x + 3, y, nx - 2, 24, "left")
    p.text(f"{pre} / Name", name, "control", "accent.primary_ink", x + nx, y, w - nx - 4, 24, "left")
    if st == "armed":
        record_dot(p, f"{pre} / Armed", x + w - 8, y + 12, 3.2)
    if st == "routed":
        p.rect(f"{pre} / Routed", x + 4, y + 25, w - 9, 2, "accent.brand", 1)
    sy = y + 30
    for j, (fx, on) in enumerate(ins):
        ry = sy + j * 14
        if on:
            p.rect(f"{pre} / Slot {j+1} / LED", x + 6, ry + 5, 4, 4, led(FX[fx]), 1)
        else:
            p.rect(f"{pre} / Slot {j+1} / LED", x + 6.5, ry + 5.5, 3, 3, None, 1, stroke="lines.control_edge", sw=1)
        p.text(f"{pre} / Slot {j+1} / Name", fx, "label", sec if on else "text.placeholder", x + 14, ry, w - 18, 14, "left")
    p.text(f"{pre} / Slot add", "+", "label", sec if st == "selected" else "text.placeholder", x + 4, sy + len(ins) * 14, 12, 14, "center")
    eq_line(p, f"{pre} / EQ", x + 6, x + w - 7, y + 106, sec if st == "selected" else "text.placeholder")
    cx = x + (w - 1) / 2
    for k, word in enumerate(("∅", "⇄")):
        glyph_key(p, f"{pre} / {word}", cx - 21 + k * 22, y + 120, 20, 18, word, tog.get(word, "rest"), sec)
    ptop, br, gap = y + 142, 14, 4.5  # Ø28, the owner's size (2026-12-09)
    rs = br + gap
    ph = 2 * rs + 10
    p.rect(f"{pre} / Plate", x + 5, ptop, w - 11, ph, "desk.plate", 10)
    calm_knob(p, f"{pre} / Knob", cx, ptop + ph / 2, br, pan, 0.5, kst, gap)
    for k, word in enumerate(("M", "S")):
        glyph_key(p, f"{pre} / {word}", cx - 21 + k * 22, ptop + ph + 4, 20, 18, word, tog.get(word, "rest"), sec)
    fader_ctx(p, f"{pre} / Fader", x, y + 222, w - 1, H - 232, fam, level, st == "selected", cap=cap, meter=meter)
    if sel:
        p.rect(f"{pre} / Outline", x, y, w - 1, H, None, 0, stroke="accent.highlight", sw=1)


COMPACT = [("source", "rest", {}, 0.5, "rest", 2), ("space", "rest", {"M": "hover"}, 0.42, "rest", 3), ("tone", "selected", {}, 0.5, "rest", 1),
           ("modulation", "routed", {}, 0.6, "rest", 2), ("output", "armed", {}, 0.5, "rest", 3), ("dynamics", "auto", {}, 0.3, "auto", 2),
           ("source", "rest", {"M": "disabled", "S": "disabled"}, 0.5, "disabled", 1), ("modulation", "routed", {}, 0.66, "rest", 2),
           ("space", "rest", {"M": "on"}, 0.5, "rest", 1), ("tone", "rest", {"S": "on"}, 0.45, "rest", 0), ("output", "rest", {}, 0.5, "rest", 2),
           ("dynamics", "routed", {}, 0.55, "rest", 1), ("source", "rest", {}, 0.5, "rest", 0), ("space", "rest", {}, 0.4, "rest", 1),
           ("tone", "rest", {}, 0.5, "rest", 2), ("modulation", "rest", {}, 0.5, "rest", 1)]


def strip_compact(p, pre, x, y, i, row, H=300, tint=None, cap="linea", meter=None, level=None, number=None, bypass=(4, 2)):
    fam, st, tog, pan, kst, nfx = row
    w = 32
    sec = "desk.strip.ink_sel" if st == "selected" else ("desk.strip.ink_t18" if tint == "t18" else "text.secondary")
    body = f"desk.strip.{fam}.{tint}" if tint else ("mixer.strip_selected" if st == "selected" else "mixer.strip")
    sel = st == "selected"  # its own colour lifted: the blue stays in the outline
    p.rect(f"{pre} / Body", x, y, w, H, body + ("_sel" if sel and tint else ""))
    p.rect(f"{pre} / Gap", x + w - 1, y, 1, H, "panel.divider")
    p.rect(f"{pre} / Band", x, y, w - 1, 18, "hue." + fam)
    p.text(f"{pre} / Number", str(number or i + 1), "micro", "accent.primary_ink", x, y, w - 1, 18, "center")
    if st == "routed":
        p.rect(f"{pre} / Routed", x + 3, y + 19, w - 7, 2, "accent.brand", 1)
    if st == "armed":
        record_dot(p, f"{pre} / Armed", x + w - 6, y + 9, 2.5)
    for j in range(nfx):
        if (i, j) == bypass:  # one bypassed insert
            p.rect(f"{pre} / LED {j+1}", x + 5.5 + j * 7, y + 26.5, 3, 3, None, 1, stroke="lines.control_edge", sw=1)
        else:
            p.rect(f"{pre} / LED {j+1}", x + 5 + j * 7, y + 26, 4, 4, led(list(FX.values())[(i + j) % 6]), 1)
    ptop, br, gap = y + 36, 10, 3.5  # Ø20, the owner's size (2026-12-10)
    rs = br + gap
    ph = 2 * rs + 8
    cx = x + (w - 1) / 2
    p.rect(f"{pre} / Plate", x + 1, ptop, w - 3, ph, "desk.plate", 8)
    calm_knob(p, f"{pre} / Knob", cx, ptop + ph / 2, br, pan, 0.5, kst, gap)
    for k, word in enumerate(("M", "S")):
        glyph_key(p, f"{pre} / {word}", x + 2 + k * 14, ptop + ph + 4, 13, 16, word, tog.get(word, "rest"), sec)
    fader_ctx(p, f"{pre} / Fader", x, y + 104, w - 1, H - 114, fam, level if level is not None else 0.45 + 0.04 * (i % 5),
              st == "selected", compact=True, cap=cap, meter=meter)
    if sel:
        p.rect(f"{pre} / Outline", x, y, w - 1, H, None, 0, stroke="accent.highlight", sw=1)


def wide_block(name):
    p = Pic(name, 496, 360 + 34)
    for i, row in enumerate(WIDE):
        strip_wide(p, f"{name} / {i+1}", i * 62, 0, i, row)
        tog = ", ".join(f"{k} {TOGW[v]}" for k, v in row[4].items() if v != "disabled") or ("todo inactivo" if row[4] else "")
        if row[4] and all(v == "disabled" for v in row[4].values()):
            tog = "inactivos"
        p.text(f"{name} / {i+1} / State", WORD[row[3]], "micro", "text.placeholder", i * 62, 362, 62, 14, "center")
        p.text(f"{name} / {i+1} / Toggles", tog, "micro", "text.placeholder", i * 62 - 2, 376, 66, 14, "center")
    return p


def compact_block(name, first=0, last=15):
    p = Pic(name, 32 * (last - first + 1), 300)
    for i in range(first, last + 1):
        strip_compact(p, f"{name} / {i+1}", (i - first) * 32, 0, i, COMPACT[i])
    return p


def board3():
    return [
        ("Title", lambda: title("Title", 1060, "Mezclador · cabeza de tira (M3 + M4 + M7 + la placa)",
                                "Botones sin caja en reposo (contorno bajo la mano, tecla llena al encender), inserciones como columna de ranuras con LED, "
                                "ecualizador como una línea, la placa del tablero 1."), 20, 14),
        ("Wide", lambda: wide_block("Wide"), 20, 84),
        ("Wide caption", lambda: notes_pic("Wide caption", 496, ["8 tiras anchas · 496 × 360 · mando Ø28 (elegido; Ø24 solo en el tablero 1)"]), 20, 62),
        ("Compact 1", lambda: compact_block("Compact 1", 0, 3), 556, 84),
        ("Compact 2", lambda: compact_block("Compact 2", 4, 7), 684, 84),
        ("Compact 3", lambda: compact_block("Compact 3", 8, 11), 812, 84),
        ("Compact 4", lambda: compact_block("Compact 4", 12, 15), 940, 84),
        ("Compact caption", lambda: notes_pic("Compact caption", 512, ["16 tiras compactas · 512 × 300 · mando Ø20 (elegido)"]), 556, 62),
        ("Legend", lambda: notes_pic("Legend", 512, [
            "Compacto: 3 elegida · 4, 8, 12 enviadas a la elegida (marca de 2 pt) · 5 armada (un insert en bypass) ·",
            "6 automatizada · 7 botones inactivos · 2 M bajo la mano · 9 M encendido · 10 S encendido.",
            "Marcas en reposo (tira ancha, banda a M/S): banda, nombre, LED por insert, línea de EQ, mando: 5 (hoy 11, FL 4).",
            "Las ranuras vacías no se dibujan; un «+» discreto sigue a la última. El tapón «Studio — línea» lleva el color",
            "en una línea de 2 pt; la tira elegida muestra el insert entero."]), 556, 396),
    ]


BOARDS["D3"] = ("Mixer · strip head", 0, 800, 1100, 500, board3)


# ------------------------------------------------------------------ board 4: the whole window (M1 + M2 + M5 + M6)
# name, family, inserts, strip state, toggles, pan, knob state, fader level, meter (L, R); None = an empty strip
TRACKS = [
    ("Bombo", "dynamics", [("EQ", 1), ("Comp", 1)], "routed", {}, 0.5, "rest", 0.70, (0.78, 0.76)),
    ("Caja", "dynamics", [("EQ", 1), ("Gate", 1), ("Comp", 1)], "routed", {}, 0.46, "rest", 0.66, (0.72, 0.70)),
    ("Hi-hat", "dynamics", [("EQ", 1)], "routed", {}, 0.62, "rest", 0.58, (0.52, 0.58)),
    ("Toms", "dynamics", [("EQ", 1), ("Comp", 1)], "routed", {}, 0.5, "rest", 0.60, (0.30, 0.34)),
    ("Batería", "dynamics", [("Comp", 1), ("Sat", 1)], "selected", {}, 0.5, "rest", 0.72, (0.86, 0.84)),
    ("Bajo", "source", [("EQ", 1), ("Comp", 1)], "rest", {}, 0.5, "rest", 0.68, (0.74, 0.74)),
    ("Acordes", "tone", [("EQ", 1), ("Reverb", 1)], "auto", {}, 0.36, "auto", 0.56, (0.60, 0.64)),
    ("Pad", "tone", [("EQ", 1), ("Delay", 1)], "rest", {"M": "on"}, 0.64, "rest", 0.50, (0.0, 0.0)),
    ("Lead", "modulation", [("EQ", 1), ("Delay", 1)], "rest", {}, 0.56, "rest", 0.62, (0.66, 0.62)),
    ("Arpa", "modulation", [("EQ", 1)], "rest", {}, 0.40, "rest", 0.54, (0.50, 0.56)),
    ("Voz", "space", [("EQ", 1), ("Comp", 1), ("Reverb", 1)], "armed", {"S": "hover"}, 0.5, "rest", 0.66, (0.70, 0.68)),
    ("Coros", "space", [("EQ", 1), ("Reverb", 1)], "rest", {}, 0.5, "rest", 0.52, (0.44, 0.48)),
    None,
    ("Sala", "output", [("Reverb", 1)], "rest", {}, 0.5, "rest", 0.58, (0.40, 0.42)),
    ("Eco", "output", [("Delay", 1)], "rest", {}, 0.5, "rest", 0.56, (0.32, 0.36)),
    ("Voces", "space", [("Comp", 1), ("EQ", 1)], "rest", {}, 0.5, "rest", 0.64, (0.72, 0.70)),
    None, None, None, None,
]
WIN_X, WIN_Y, WIN_W = 20, 62, 1364
STRIP_Y, STRIP_H = 128, 528   # board coordinates of the strips' top and their height
MASTER_W = 93


def strip_empty(p, pre, x, y, i, w, H, hover=False, band=24):
    """M5: an empty strip at the strip value; only its number (and a «+» under the hand)."""
    p.rect(f"{pre} / Body", x, y, w, H, "mixer.strip")
    p.rect(f"{pre} / Gap", x + w - 1, y, 1, H, "panel.divider")
    p.text(f"{pre} / Number", str(i + 1), "micro", "text.placeholder", x, y, w - 1, band, "center")
    if hover:
        p.rect(f"{pre} / Hover", x + 4, y + band + 4, w - 9, 22, None, 3, stroke="lines.control_edge", sw=1)
        p.text(f"{pre} / Add", "+", "control", "text.primary", x + 4, y + band + 4, w - 9, 22, "center")


def master_wide(p, pre, x, y, H, tint=None):
    """M6: 1.5 × the strip, the readout-gold band, the tall stereo meter with LUFS under it."""
    w = MASTER_W
    p.rect(f"{pre} / Body", x, y, w, H, "mixer.strip")
    p.rect(f"{pre} / Band", x, y, w, 24, "text.readout")
    p.text(f"{pre} / Name", "Máster", "control", "accent.primary_ink", x + 6, y, w - 12, 24, "left")
    sy = y + 30
    for j, fx in enumerate(("EQ", "Comp", "Limit")):
        fam = {"EQ": "tone", "Comp": "dynamics", "Limit": "output"}[fx]
        p.rect(f"{pre} / Slot {j+1} / LED", x + 6, sy + j * 14 + 5, 4, 4, "hue." + fam, 1)
        p.text(f"{pre} / Slot {j+1} / Name", fx, "label", "text.secondary", x + 14, sy + j * 14, w - 18, 14, "left")
    p.text(f"{pre} / Slot add", "+", "label", "text.placeholder", x + 4, sy + 42, 12, 14, "center")
    eq_line(p, f"{pre} / EQ", x + 6, x + w - 7, y + 106)
    cx = x + w / 2
    ptop, br, gap = y + 142, 14, 4.5
    ph = 2 * (br + gap) + 10
    p.rect(f"{pre} / Plate", x + 16, ptop, w - 32, ph, "desk.plate", 10)
    calm_knob(p, f"{pre} / Knob", cx, ptop + ph / 2, br, 0.5, 0.5, "rest", gap)
    glyph_key(p, f"{pre} / M", cx - 10, ptop + ph + 4, 20, 18, "M", "rest")
    fy, fh = y + 222, H - 232 - 40
    gx = x + 26
    p.rect(f"{pre} / Fader / Groove", gx - 1.5, fy, 3, fh, "fader.groove", 1.5)
    cy = fy + fh * (1 - 0.7)
    p.rect(f"{pre} / Fader / Cap", gx - 12, cy - 7, 24, 14, "fader.cap_body_mid", 2, stroke="fader.cap_body_foot", sw=1)
    p.rect(f"{pre} / Fader / Cap top", gx - 11, cy - 6, 22, 3, "fader.cap_body_top", 1)
    p.rect(f"{pre} / Fader / Cap line", gx - 10, cy - 1, 20, 2, "text.readout")
    for i, lv in enumerate((0.84, 0.81)):
        mx = x + 50 + i * 10
        p.rect(f"{pre} / Meter {i+1}", mx, fy, 7, fh, "meters.well", 1)
        meter_fill(p, f"{pre} / Meter {i+1}", mx, fy, 7, fh, lv)
        p.rect(f"{pre} / Meter {i+1} / Peak", mx, fy + fh * (1 - lv - 0.05), 7, 1, "text.secondary")
    p.text(f"{pre} / LUFS value", "−9,8", "value", "text.readout", x + 6, y + H - 44, w - 12, 18, "center")
    p.text(f"{pre} / LUFS unit", "LUFS", "micro", "text.secondary", x + 6, y + H - 26, w - 12, 14, "center")
    p.rect(f"{pre} / Gap", x + w, y, 6, H, "surface.panel")


def window_frame(name):
    """The window round the Wide mixer: the top bar, the panel header with the four settings as label/value units."""
    p = Pic(name, WIN_W, STRIP_Y + STRIP_H + 8 - WIN_Y)
    p.rect(f"{name} / Ground", 0, 0, WIN_W, p.h, "surface.panel", 6)
    p.rect(f"{name} / Top bar", 0, 0, WIN_W, 36, "surface.toolbar", 6)
    p.rect(f"{name} / Top bar foot", 0, 30, WIN_W, 6, "surface.toolbar")
    p.rect(f"{name} / Top bar line", 0, 36, WIN_W, 1, "panel.divider")
    # transport: play, stop, record as glyphs; the clock in readout gold; label/value units
    p.path(f"{name} / Play", lambda X, Y: f"M {X(16)} {Y(11)} L {X(27)} {Y(18)} L {X(16)} {Y(25)} Z", "text.primary", 1.2, fill="text.primary")
    p.rect(f"{name} / Stop", 38, 12, 11, 11, "text.secondary", 1.5)
    p.disc(f"{name} / Record", 66, 18, 5.5, "accent.record")
    p.text(f"{name} / Clock", "0:12:03", "hero", "text.readout", 86, 6, 90, 24, "left")
    for k, (lab, val) in enumerate((("Tempo", "128"), ("Compás", "4/4"), ("Patrón", "Estribillo"))):
        x0 = 196 + k * 118
        p.text(f"{name} / Unit {k+1} / Label", lab, "label", "text.secondary", x0, 10, 52, 16, "left")
        p.text(f"{name} / Unit {k+1} / Value", val, "value", "text.primary", x0 + 52, 10, 64, 16, "left")
    p.text(f"{name} / CPU / Label", "CPU", "label", "text.secondary", WIN_W - 110, 10, 30, 16, "left")
    p.text(f"{name} / CPU / Value", "14 %", "value", "text.primary", WIN_W - 78, 10, 60, 16, "left")
    # the panel header
    hy = 40
    p.text(f"{name} / Panel", "Mezclador", "section", "text.primary", 12, hy, 90, 22, "left")
    for k, (lab, val) in enumerate((("Vista", "Ancha"), ("Color de pista", "Banda y cuerpo 10 %"),
                                    ("Tapón", "Studio — línea"), ("Tiras vacías", "Discretas"))):
        x0 = 140 + k * 250
        p.text(f"{name} / Setting {k+1} / Label", lab, "label", "text.secondary", x0, hy + 3, 86, 16, "left")
        p.text(f"{name} / Setting {k+1} / Value", val, "value", "text.primary", x0 + 86, hy + 3, 150, 16, "left")
    return p


def strips_part(name, first, last, tint="t10", cap="linea"):
    """Wide strips first..last (1-based) of TRACKS, side by side; empty ones drawn quietly."""
    n = last - first + 1
    p = Pic(name, n * 62, STRIP_H)
    for k, i in enumerate(range(first - 1, last)):
        row = TRACKS[i]
        pre = f"{name} / {i+1}"
        if row is None:
            strip_empty(p, pre, k * 62, 0, i, 62, STRIP_H, hover=(i == 17))
        else:
            strip_wide(p, pre, k * 62, 0, i, row[:8], H=STRIP_H, tint=tint, cap=cap, meter=row[8])
    return p


def master_part(name):
    p = Pic(name, MASTER_W + 6, STRIP_H)
    master_wide(p, name, 0, 0, STRIP_H)
    return p


VAR_X = 1414


def tint_variants(name, only=None):
    """M1: the body at 0, 10 and 18 % toward the track hue; two strips each."""
    rows = [TRACKS[0][:8], TRACKS[6][:8]]  # the kit's fixed amber and a cool family
    gw, gap, H = 124, 24, 300
    p = Pic(name, 3 * gw + 2 * gap, H + 40)
    for g, (tint, lab) in enumerate(((None, "Solo banda (0 %)"), ("t10", "Banda y cuerpo 10 %"), ("t18", "Banda y cuerpo 18 %"))):
        if only is not None and g != only:
            continue
        gx = g * (gw + gap)
        for k, row in enumerate(rows):
            r = (row[0], row[1], row[2], "rest", {}, row[5], "rest" if row[6] != "auto" else "auto", row[7])
            strip_wide(p, f"{name} / {g+1} / {k+1}", gx + k * 62, 0, [0, 6][k], r, H=H, tint=tint, meter=(0.5, 0.55))
        p.text(f"{name} / {g+1} / Label", lab, "label", "text.secondary", gx, H + 6, gw + gap - 4, 16, "left")
        if g == 1:
            p.text(f"{name} / {g+1} / Default", "por defecto · aprobado", "micro", "text.placeholder", gx, H + 22, gw + gap, 14, "left")
    return p


def cap_variants(name):
    """M2: Studio (today) against Studio — línea; the fader area of three strips each."""
    rows = [TRACKS[0], TRACKS[5], TRACKS[10]]
    gw, gap, H = 186, 48, 150
    p = Pic(name, 2 * gw + gap, H + 24)
    for g, (cap, lab) in enumerate((("studio", "Studio (hoy)"), ("linea", "Studio — línea (propuesta)"))):
        gx = g * (gw + gap)
        for k, row in enumerate(rows):
            x = gx + k * 62
            pre = f"{name} / {g+1} / {k+1}"
            p.rect(f"{pre} / Body", x, 0, 62, H, f"desk.strip.{row[1]}.t10")
            p.rect(f"{pre} / Gap", x + 61, 0, 1, H, "panel.divider")
            fader_ctx(p, f"{pre} / Fader", x, 10, 61, H - 20, row[1], 0.55, False, cap=cap, meter=row[8])
        p.text(f"{name} / {g+1} / Label", lab, "label", "text.secondary", gx, H + 6, gw + gap - 4, 16, "left")
    return p


def compact_rows():
    out = []
    for i, row in enumerate(TRACKS):
        if row is None:
            out.append(None)
            continue
        nm, fam, ins, st, tog, pan, kst, level, meter = row
        out.append(((fam, st, tog, pan, kst, len(ins)), level, meter))
    return out


C_H = 300


def master_compact(p, pre, x, y, H):
    w = 48
    p.rect(f"{pre} / Body", x, y, w, H, "mixer.strip")
    p.rect(f"{pre} / Band", x, y, w, 18, "text.readout")
    p.text(f"{pre} / Name", "Máster", "micro", "accent.primary_ink", x, y, w, 18, "center")
    for j, fam in enumerate(("tone", "dynamics", "output")):
        p.rect(f"{pre} / LED {j+1}", x + 9 + j * 11, y + 26, 4, 4, "hue." + fam, 1)
    fy, fh = y + 40, H - 50 - 30
    gx = x + 14
    p.rect(f"{pre} / Groove", gx - 1.5, fy, 3, fh, "fader.groove", 1.5)
    cy = fy + fh * 0.3
    p.rect(f"{pre} / Cap", gx - 9, cy - 7, 18, 14, "fader.cap_body_mid", 2, stroke="fader.cap_body_foot", sw=1)
    p.rect(f"{pre} / Cap line", gx - 7, cy - 1, 14, 2, "text.readout")
    for i, lv in enumerate((0.84, 0.81)):
        mx = x + 28 + i * 8
        p.rect(f"{pre} / Meter {i+1}", mx, fy, 5, fh, "meters.well", 1)
        meter_fill(p, f"{pre} / Meter {i+1}", mx, fy, 5, fh, lv)
    p.text(f"{pre} / LUFS", "−9,8", "label", "text.readout", x, y + H - 34, w, 16, "center")
    p.text(f"{pre} / Unit", "LUFS", "micro", "text.secondary", x, y + H - 18, w, 14, "center")
    p.rect(f"{pre} / Gap", x + w, y, 6, H, "surface.panel")


def compact_part(name, first, last, with_master=False, fold=None):
    rows = compact_rows()
    lead = 54 if with_master else 0
    n = last - first + 1
    p = Pic(name, lead + n * 32 + (32 if fold else 0), C_H)
    if with_master:
        master_compact(p, f"{name} / Master", 0, 0, C_H)
    for k, i in enumerate(range(first - 1, last)):
        pre, x = f"{name} / {i+1}", lead + k * 32
        if rows[i] is None:
            strip_empty(p, pre, x, 0, i, 32, C_H, band=18)
        else:
            row, level, meter = rows[i]
            strip_compact(p, pre, x, 0, i, row, H=C_H, tint="t10", level=level, meter=meter, bypass=(-1, -1))
    if fold:
        x = lead + n * 32
        pre = f"{name} / Fold"
        p.rect(f"{pre} / Body", x, 0, 32, C_H, "mixer.strip")
        p.text(f"{pre} / Range", fold[0], "micro", "text.placeholder", x, 0, 31, 18, "center")
        p.rect(f"{pre} / Key", x + 3, 24, 25, 40, None, 3, stroke="lines.control_edge", sw=1)
        p.text(f"{pre} / Add", fold[1], "label", "text.secondary", x + 3, 26, 25, 18, "center")
        p.text(f"{pre} / More", "más", "micro", "text.secondary", x + 3, 44, 25, 14, "center")
    return p


def compact_frame(name, w):
    p = Pic(name, w, C_H + 16)
    p.rect(f"{name} / Ground", 0, 0, w, C_H + 16, "surface.panel", 6)
    return p


def board4():
    cy = 724
    fold_w = 54 + 16 * 32 + 32 + 16
    show_w = 54 + 20 * 32 + 16
    return [
        ("Title", lambda: title("Title", 1880, "Mezclador · ventana entera (M1 + M2 + M5 + M6) — el tablero que decide el dueño",
                                "20 tiras y el máster a 100 %: cuerpo teñido 10 %, tapón «Studio — línea», tiras vacías discretas, "
                                "el máster como punto de partida. A la derecha, las variantes; abajo, Compacto."), 20, 14),
        ("Window", lambda: window_frame("Window"), WIN_X, WIN_Y),
        ("Master", lambda: master_part("Master"), WIN_X + 8, STRIP_Y),
        ("Strips 1-4", lambda: strips_part("Strips 1-4", 1, 4), WIN_X + 8 + MASTER_W + 6 + 0 * 62, STRIP_Y),
        ("Strips 5-8", lambda: strips_part("Strips 5-8", 5, 8), WIN_X + 8 + MASTER_W + 6 + 4 * 62, STRIP_Y),
        ("Strips 9-12", lambda: strips_part("Strips 9-12", 9, 12), WIN_X + 8 + MASTER_W + 6 + 8 * 62, STRIP_Y),
        ("Strips 13-16", lambda: strips_part("Strips 13-16", 13, 16), WIN_X + 8 + MASTER_W + 6 + 12 * 62, STRIP_Y),
        ("Strips 17-20", lambda: strips_part("Strips 17-20", 17, 20), WIN_X + 8 + MASTER_W + 6 + 16 * 62, STRIP_Y),
        ("Tint caption", lambda: notes_pic("Tint caption", 480, ["M1 · Color de pista (ajuste, aprobado 2026-12-10; 10 % por defecto)"]), VAR_X, WIN_Y),
        ("Tint variants 1", lambda: tint_variants("Tint variants 1", 0), VAR_X, WIN_Y + 22),
        ("Tint variants 2", lambda: tint_variants("Tint variants 2", 1), VAR_X, WIN_Y + 22),
        ("Tint variants 3", lambda: tint_variants("Tint variants 3", 2), VAR_X, WIN_Y + 22),
        ("Cap caption", lambda: notes_pic("Cap caption", 480, ["M2 · Tapón del fader (ajuste)"]), VAR_X, 432),
        ("Cap variants", lambda: cap_variants("Cap variants"), VAR_X, 454),
        ("Fold caption", lambda: notes_pic("Fold caption", 620, ["Compacto · tiras vacías plegadas: 13 discreta, 17–20 en «+ 4 más»"]), 20, cy - 22),
        ("Fold frame", lambda: compact_frame("Fold frame", fold_w), 20, cy),
        ("Fold A", lambda: compact_part("Fold A", 1, 4, with_master=True), 28, cy + 8),
        ("Fold B", lambda: compact_part("Fold B", 5, 8), 28 + 54 + 4 * 32, cy + 8),
        ("Fold C", lambda: compact_part("Fold C", 9, 12), 28 + 54 + 8 * 32, cy + 8),
        ("Fold D", lambda: compact_part("Fold D", 13, 16, fold=("17–20", "+ 4")), 28 + 54 + 12 * 32, cy + 8),
        ("Show caption", lambda: notes_pic("Show caption", 700, ["Compacto · tiras vacías a la vista (discretas)"]), 40 + fold_w, cy - 22),
        ("Show frame", lambda: compact_frame("Show frame", show_w), 40 + fold_w, cy),
        ("Show A", lambda: compact_part("Show A", 1, 4, with_master=True), 48 + fold_w, cy + 8),
        ("Show B", lambda: compact_part("Show B", 5, 8), 48 + fold_w + 54 + 4 * 32, cy + 8),
        ("Show C", lambda: compact_part("Show C", 9, 12), 48 + fold_w + 54 + 8 * 32, cy + 8),
        ("Show D", lambda: compact_part("Show D", 13, 16), 48 + fold_w + 54 + 12 * 32, cy + 8),
        ("Show E", lambda: compact_part("Show E", 17, 20), 48 + fold_w + 54 + 16 * 32, cy + 8),
        ("Legend", lambda: notes_pic("Legend", 480, [
            "Estado en la ventana: 5 Batería elegida; 1–4 enviadas a ella",
            "(marca de 2 pt arriba); 7 Acordes automatizada; 8 Pad en M;",
            "11 Voz armada, S bajo la mano; 18 vacía bajo la mano («+»).",
            "Tiras vacías: sin surco, sin medidor, sin placa; solo su número.",
            "Máster: 1,5 × de ancho, separado 6 pt, banda en el oro del reloj,",
            "medidor estéreo alto con LUFS debajo.",
            "Marcas en reposo por tira ancha: 5 (hoy 11, FL 4).",
            "Mando elegido: Ø28 en las anchas, Ø20 en las compactas.",
            "Color de pista (0 / 10 / 18 %): aprobado el 2026-12-10, 10 % por defecto;",
            "la batería, un ámbar fijo. La elegida aclara su color; el azul, solo en el contorno.",
            "Propuestos: Tapón (Studio / Studio — línea), Tiras vacías.",
            "Tinta secundaria ≥ 4,5:1: en el cuerpo, a 18 % (desk.strip.ink_t18)",
            "y en la tira elegida (desk.strip.ink_sel)."]), VAR_X, cy - 22 + 0),
    ]


BOARDS["D4"] = ("Mixer · whole window", 1200, 800, 1920, 1080, board4)
# board 4's «Tint variants» alone, to rebuild them in place
BOARDS["D4T"] = ("Mixer · whole window", 1200, 800, 1920, 1080, lambda: [q for q in board4() if q[0].startswith("Tint variants")])


# ------------------------------------------------------------------ board 5: arrangement headers and clips (A1 + A2 + A3 + A5)
from svgkit import esc as _esc


def fill_path(p, name, d_fn, fill):
    """A filled path whose fill is bound to a token (svgkit's path binds the stroke only)."""
    c, a = p._paint(fill)
    p.els.append(f'<path id="{_esc(name)}" d="{d_fn(p.X, p.Y)}" fill="{c}" stroke="none"/>')
    p._id(name, fill, "fill")


SECTIONS = [("Intro", 1, 3), ("Estrofa", 3, 7), ("Estribillo", 7, 10)]
# name, family (None = automation), instrument line, header state, clips [(first bar, end bar, kind, state)]
ARR = [
    ("Bombo", "dynamics", "Tympanum · kit", "rest", [(1, 7, "kick", "rest"), (7, 10, "kick", "rest")], "up"),
    ("Caja", "dynamics", "Tympanum · kit", "hover", [(3, 7, "snare", "rest"), (7, 10, "snare", "rest")], None),
    ("Hi-hat", "dynamics", "Tympanum · kit", "muted", [(1, 10, "hat", "muted")], "down"),
    ("Bajo", "source", "Fides", "soloed", [(3, 7, "bass", "rest"), (7, 10, "bass", "rest")], None),
    ("Acordes", "output", "Chorda", "selected", [(3, 7, "chords", "rest"), (7, 10, "chords", "selected")], None),
    ("Lead", "modulation", "Nitor", "rest", [(1, 3, "lead", "muted"), (7, 10, "lead", "rest")], None),
    ("Pad", "tone", "Nitor", "automated", [(1, 10, "pad", "rest")], None),
    ("Voz", "space", "Audio · 48 kHz", "armed", [(3, 10, "audio", "rest")], None),
    ("Arpa", "source", "Arcus", "rest", [(3, 5, "arp", "ghost"), (5, 7, "arp", "dragged"), (7, 10, "arp", "rest")], None),
    ("Filtro · Pad", None, "Automatización", "rest", [(1, 10, "auto", "rest")], None),
]
CLIPNAME = {"kick": "Bombo", "snare": "Caja", "hat": "Hi-hat", "bass": "Bajo", "chords": "Acordes", "lead": "Lead",
            "pad": "Pad", "audio": "Voz toma 3", "arp": "Arpa", "auto": "Corte"}


def hdr_keys(p, pre, x, y, h, st):
    """A1: at rest only the buttons that are on; under the hand all four as glyphs, unboxed."""
    keys = []
    if st == "hover":
        for w in ("M", "S", "●", "A"):
            keys.append((w, "rest"))
    elif st == "muted":
        keys = [("M", "on")]
    elif st == "soloed":
        keys = [("S", "on")]
    elif st == "armed":
        keys = [("●", "on")]
    elif st == "automated":
        keys = [("A", "on")]
    kx = x - len(keys) * 20
    for k, (w, s) in enumerate(keys):
        bx, by = kx + k * 20, y + (h - 18) / 2
        if w == "●":
            if s == "on":
                p.disc(f"{pre} / Arm", bx + 9, by + 9, 5, "accent.record")
            else:
                p.ring(f"{pre} / Arm", bx + 9, by + 9, 4.5, "text.secondary", 1.2)
            continue
        if s == "on":
            fill = {"M": "hue.dynamics", "S": "accent.led_on", "A": "accent.automated"}[w]
            p.rect(f"{pre} / {w} / Key", bx, by, 18, 18, fill, 3)
            p.text(f"{pre} / {w} / Glyph", w, "label", "accent.primary_ink", bx, by, 18, 18, "center")
        else:
            p.text(f"{pre} / {w} / Glyph", w, "label", "text.secondary", bx, by, 18, 18, "center")


def arr_header(p, pre, x, y, w, h, i, row, st=None):
    name, fam, inst, hst, clips, kit = row
    st = st or hst
    body = (f"desk.strip.{fam}.t18" if st == "hover" else f"desk.strip.{fam}.t10") if fam else ("control.well.hover" if st == "hover" else "surface.tile")
    p.rect(f"{pre} / Tile", x, y, w, h - 1, body)
    if st == "selected":
        p.rect(f"{pre} / Selection", x, y, w, h - 1, "accent.selection_tint")
        p.rect(f"{pre} / Outline", x, y, w, h - 1, None, 0, stroke="accent.highlight", sw=1)
    p.rect(f"{pre} / Colour", x, y, 3, h - 1, f"hue.{fam}" if fam else "accent.automated")
    ny = y + (h - 32) / 2
    p.text(f"{pre} / Number", str(i + 1), "micro", "text.placeholder", x + 7, ny + 1, 14, 14, "left")
    nk = {"hover": 4, "rest": 0, "selected": 0}.get(st, 1)
    p.text(f"{pre} / Name", name, "control", "text.primary", x + 22, ny, w - 30 - nk * 20, 16, "left")
    p.text(f"{pre} / Instrument", inst, "label", "text.secondary", x + 22, ny + 16, w - 30 - nk * 20, 14, "left")
    hdr_keys(p, pre, x + w - 6, y, h, st)


def clip_tokens(fam, kind, state, kit):
    if kind == "auto":
        return "desk.clip.auto.body", "desk.clip.auto.body", "desk.clip.auto.ink", "desk.clip.auto.line", None
    if state == "muted":
        return "desk.clip.muted.body", "desk.clip.muted.name", "desk.clip.muted.ink", "desk.clip.muted.note", "desk.clip.muted.note"
    body = f"desk.clip.{fam}.body" + ({"up": "_up", "down": "_down"}.get(kit, "") if fam == "dynamics" else "")
    return body, f"desk.clip.{fam}.name", f"desk.clip.{fam}.ink", f"desk.clip.{fam}.note", f"desk.clip.{fam}.seam"


def _rng(seed):
    s = [seed]

    def r():
        s[0] = (s[0] * 1103515245 + 12345) & 0x7FFFFFFF
        return s[0] / 0x7FFFFFFF
    return r


def clip_content(p, pre, kind, b0, b1, cx0, bw, top, bot, note, seed=7):
    """A3: notes as music in the clip's own range; drums as ticks from the bottom, height by velocity."""
    H = bot - top
    beat = bw / 4
    out = []  # (x, y, w, h) note rects
    if kind in ("kick", "snare", "hat"):
        for b in range(b0, b1):
            bx = cx0 + (b - b0) * bw
            hits = {"kick": [(0, 1.0), (1.5, 0.55), (2, 0.9)] if b % 2 == 0 else [(0, 1.0), (2, 0.9), (3.5, 0.5)],
                    "snare": [(1, 0.95), (3, 0.95), (3.75, 0.35)] if b % 2 else [(1, 0.95), (2.25, 0.3), (3, 0.95)],
                    "hat": [(k / 2, 0.9 if k % 2 == 0 else 0.5) for k in range(8)]}[kind]
            for t, v in hits:
                hh = max(4, H * v)
                p.rect(f"{pre} / Hit {b}.{t:g}", bx + t * beat + 1, bot - hh, 2, hh, note, 0)
        return
    lo, hi, seq = {
        "bass": (28, 40, lambda b: [(k / 2, 0.45, [28, 28, 31, 28, 33, 31, 28, 35][(k + b) % 8]) for k in range(8)]),
        "chords": (55, 72, lambda b: [(0, 1.9, n) for n in ([60, 64, 67], [57, 60, 64], [62, 65, 69], [59, 62, 67])[(b * 2) % 4]] +
                   [(2, 1.9, n) for n in ([60, 64, 67], [57, 60, 64], [62, 65, 69], [59, 62, 67])[(b * 2 + 1) % 4]]),
        "lead": (67, 81, lambda b: [(0, 0.9, 72), (1, 0.45, 74), (1.5, 0.45, 76), (2, 1.4, 79), (3.5, 0.45, 77)] if b % 2 else
                 [(0, 0.9, 76), (1, 0.9, 74), (2, 0.45, 72), (2.5, 0.45, 71), (3, 0.9, 69)]),
        "pad": (48, 64, lambda b: [(0, 3.9, n) for n in ([48, 55, 60], [45, 52, 57], [50, 57, 62], [47, 55, 59])[b % 4]]),
        "arp": (60, 76, lambda b: [(k / 4, 0.22, [60, 64, 67, 72, 76, 72, 67, 64][k % 8]) for k in range(16)]),
    }.get(kind, (0, 1, lambda b: []))
    nh = max(3.0, H / (hi - lo + 1))
    for b in range(b0, b1):
        bx = cx0 + (b - b0) * bw
        for k, (t, d, n) in enumerate(seq(b)):
            y = bot - nh - (n - lo) / (hi - lo) * (H - nh)
            p.rect(f"{pre} / Note {b}.{k}", bx + t * beat + 0.5, y, max(2.5, d * beat - 1), nh, note, min(1.5, nh / 2))


def audio_wave(p, pre, x0, x1, top, bot, fill, seed=3):
    r = _rng(seed)
    mid, amp = (top + bot) / 2, (bot - top) / 2
    pts, n = [], int((x1 - x0) / 2)
    for k in range(n + 1):
        ph = k / max(1, n)
        env = 0.25 + 0.75 * abs(math.sin(ph * math.pi * 7.3)) ** 0.6
        if 0.46 < ph < 0.52:
            env = 0.05
        pts.append((x0 + k * 2, amp * env * (0.55 + 0.45 * r())))
    fill_path(p, f"{pre} / Wave", lambda X, Y: "M " + " L ".join(f"{X(x):.1f} {Y(mid - a):.1f}" for x, a in pts) + " L " +
              " L ".join(f"{X(x):.1f} {Y(mid + a):.1f}" for x, a in reversed(pts)) + " Z", fill)


def auto_curve(p, pre, x0, x1, top, bot, fill, line):
    n = 80
    pts = []
    for k in range(n + 1):
        ph = k / n
        v = 0.25 + 0.55 * (ph ** 1.6) if ph < 0.66 else 0.85 - 0.5 * (ph - 0.66) / 0.34
        pts.append((x0 + ph * (x1 - x0), bot - v * (bot - top)))
    fill_path(p, f"{pre} / Area", lambda X, Y: f"M {X(x0):.1f} {Y(bot):.1f} L " + " L ".join(f"{X(x):.1f} {Y(y):.1f}" for x, y in pts) +
              f" L {X(x1):.1f} {Y(bot):.1f} Z", fill)
    p.path(f"{pre} / Line", lambda X, Y: "M " + " L ".join(f"{X(x):.1f} {Y(y):.1f}" for x, y in pts), line, 1.5)
    for k in (0, 53, 80):
        x, y = pts[k]
        p.disc(f"{pre} / Point {k}", x, y, 2.6, line)


def clip(p, pre, x, y, w, h, fam, kind, state, kit, b0, b1, bw, first_bar):
    body, name, ink, note, seam = clip_tokens(fam, kind, state, kit)
    if state == "ghost":
        p.rect(f"{pre} / Ghost", x, y + 1, w, h - 2, None, 3, stroke="lines.control_edge", sw=1)
        return
    if state == "dragged":
        p.grad_rect(f"{pre} / Shadow", x + 1, y + 4, w, h - 2, 4, [(0, SHADOW, 0.0), (0.4, SHADOW, 0.35), (1, SHADOW, 0.5)])
        y -= 3
    p.rect(f"{pre} / Body", x, y + 1, w, h - 2, body, 3)
    sh = 12
    if kind != "auto":
        p.rect(f"{pre} / Name strip", x, y + 1, w, sh, name, 3)
        p.rect(f"{pre} / Name strip foot", x, y + sh - 2, w, 3, name)
    p.text(f"{pre} / Name", CLIPNAME[kind] + (" · Filtro" if kind == "auto" else ""), "micro", ink, x + 4, y + 1, w - 8, sh, "left")
    top, bot = y + sh + 3, y + h - 4
    if kind == "auto":
        auto_curve(p, f"{pre} / Curve", x + 2, x + w - 2, y + sh + 2, bot, "desk.clip.auto.fill", note)
    elif kind == "audio":
        audio_wave(p, pre, x + 3, x + w - 3, top, bot, note)
    else:
        clip_content(p, pre, kind, b0, b1, x, bw, top, bot, note)
    # A5: one body across the sections, seams as 1-pt lines
    for b in range(b0 + 1, b1):
        if b in (3, 7) and seam:
            p.rect(f"{pre} / Seam {b}", x + (b - b0) * bw, y + sh + 1, 1, h - sh - 3, seam)
    if state == "selected":
        p.rect(f"{pre} / Selected", x, y + 1, w, h - 2, None, 3, stroke="accent.highlight", sw=1.5)
    if state == "dragged":
        p.rect(f"{pre} / Lifted", x, y + 1, w, h - 2, None, 3, stroke="text.primary", sw=1)
        p.rect(f"{pre} / Pill", x + w - 62, y + 1, 60, 12, "device.value_pill", 3)
        p.text(f"{pre} / Pill value", "Compás 5", "label", "text.primary", x + w - 62, y + 1, 60, 12, "center")


def lane_part(name, i, h, hw, b_first, b_last, bw, header_only=False, clips_only=False):
    row = ARR[i]
    nm, fam, inst, hst, clips, kit = row
    p = Pic(name, hw + (b_last - b_first + 1) * bw, h)
    arr_header(p, f"{name} / Header", 0, 0, hw, h, i, row)
    for c, (c0, c1, kind, st) in enumerate(clips):
        a, b = max(c0, b_first), min(c1, b_last + 1)
        if a >= b:
            continue
        clip(p, f"{name} / Clip {c+1}", hw + (a - b_first) * bw + 1, 0, (b - a) * bw - 2, h, fam, kind, st, kit, a, b, bw, b_first)
    return p


def arr_frame(name, h_row, hw, b_first, b_last, bw, rows, caption=None):
    """The lanes' ground, the section lane, the ruler and the grid."""
    W = hw + (b_last - b_first + 1) * bw
    top = 36
    p = Pic(name, W, top + rows * h_row)
    p.rect(f"{name} / Ground", 0, 0, W, p.h, "surface.ink")
    p.rect(f"{name} / Header column", 0, 0, hw, p.h, "surface.panel")
    p.rect(f"{name} / Ruler", hw, 18, W - hw, 18, "surface.panel")
    p.rect(f"{name} / Ruler foot", 0, top - 1, W, 1, "panel.divider")
    if caption:
        p.text(f"{name} / Caption", caption, "label", "text.secondary", 8, 9, hw - 12, 18, "left")
    for s, a, b in SECTIONS:
        if b <= b_first or a > b_last:
            continue
        x = hw + (max(a, b_first) - b_first) * bw
        p.rect(f"{name} / Section {s} / Tick", x, 2, 1, 14, "lines.bar")
        p.text(f"{name} / Section {s}", s, "section", "text.primary", x + 6, 0, 120, 18, "left")
    for b in range(b_first, b_last + 1):
        x = hw + (b - b_first) * bw
        p.text(f"{name} / Bar {b}", str(b), "micro", "text.secondary", x + 4, 20, 24, 14, "left")
        p.rect(f"{name} / Bar line {b}", x, top, 1, p.h - top, "lines.bar")
        for q in (1, 2, 3):
            p.rect(f"{name} / Beat {b}.{q}", x + q * bw / 4, top, 1, p.h - top, "lines.beat")
    for r in range(1, rows):
        p.rect(f"{name} / Row {r}", hw, top + r * h_row - 1, W - hw, 1, "lines.beat")
    return p


def header_gallery(name):
    states = [("rest", "Reposo"), ("hover", "Bajo la mano"), ("muted", "Silenciada"), ("soloed", "Solo"),
              ("armed", "Armada"), ("automated", "Automatizada"), ("selected", "Elegida")]
    w, gap = 171, 7
    p = Pic(name, 7 * (w + gap) - gap, 44 + 18)
    for k, (st, lab) in enumerate(states):
        arr_header(p, f"{name} / {k+1}", k * (w + gap), 0, w, 44, 3, ARR[3], st)
        p.text(f"{name} / {k+1} / State", lab, "micro", "text.placeholder", k * (w + gap), 47, w, 14, "center")
    return p


AW_HW, AW_BW, AW_X, AW_Y, AW_ROW = 190, 74, 20, 64, 44
R56 = [4, 5, 6, 7, 9]  # the rows shown again at 56


def board5():
    parts = [
        ("Title", lambda: title("Title", 1240, "Arreglo · cabeceras y clips (A1 + A2 + A3 + A5)",
                                "Botones solo cuando están encendidos, colores separados por tono (la batería un solo tono), "
                                "el clip dibuja su música, una sección por bloque."), 20, 12),
        ("Frame", lambda: arr_frame("Frame", AW_ROW, AW_HW, 1, 9, AW_BW, 10, "Filas de 44 pt (hoy)"), AW_X, AW_Y),
    ]
    for i in range(10):
        parts.append((f"Lane {i+1}", (lambda i=i: lane_part(f"Lane {i+1}", i, AW_ROW, AW_HW, 1, 9, AW_BW)),
                      AW_X, AW_Y + 36 + i * AW_ROW))
    x56, hw56, bw56 = 900, 150, 70
    parts.append(("Frame 56", lambda: arr_frame("Frame 56", 56, hw56, 7, 9, bw56, 5, "Filas de 56 pt"), x56, AW_Y))
    for k, i in enumerate(R56):
        parts.append((f"Lane56 {i+1}", (lambda i=i: lane_part(f"Lane56 {i+1}", i, 56, hw56, 7, 9, bw56)), x56, AW_Y + 36 + k * 56))
    parts += [
        ("Gallery caption", lambda: notes_pic("Gallery caption", 860, ["Estados de la cabecera (pista 4, Bajo), 44 pt"]), 20, 554),
        ("Gallery", lambda: header_gallery("Gallery"), 20, 574),
        ("Legend", lambda: notes_pic("Legend", 360, [
            "Ventana: 1–3 la batería, un tono a ± 8 % de luz;",
            "2 bajo la mano: M S ● A como glifos, sin cápsula;",
            "3 silenciada (sus clips sin color), 4 en solo,",
            "5 elegida (su clip de 7–9 elegido), 6 clip 1–2",
            "silenciado, 7 automatizada, 8 armada (audio),",
            "9 un clip arrastrado de 3 a 5 (su hueco queda",
            "punteado), 10 un clip de automatización.",
            "Marcas en reposo por cabecera: 3 (hoy 7, FL 3).",
            "Notas ≥ 3 pt, a 3:1 sobre el cuerpo del clip",
            "(Calma ≥ 5,6, Noche ≥ 6,5, Papel ≥ 4,9).",
            "Nombre del clip ≥ 4,5:1 en su franja.",
        ]), 900, 388),
    ]
    return parts


BOARDS["D5"] = ("Arrangement · headers and clips", 0, 2000, 1280, 640, board5)


# ------------------------------------------------------------------ board 6: rack rows (R2–R6 with board 2's knob)
def glass_led(p, pre, cx, cy, on):
    """R4: a 9-pt LED, a dark 1-pt ring, a small specular dot; no halo. Off: the ring round a dark lens."""
    p.disc(f"{pre} / Lens", cx, cy, 4.5, "accent.led_on" if on else "meters.well")
    p.ring(f"{pre} / Ring", cx, cy, 4.5, "desk.mini.edge", 1.0)
    p.disc(f"{pre} / Glint", cx - 1.4, cy - 1.5, 1.1, "#FFFFFF", opacity=0.55 if on else 0.22)


ST_X, ST_W, ST_H = 262, 22, 24


def step_x(s):
    return ST_X + s * 25 + (s // 4) * 6


PLAYING = 6  # the playing step (0-based)
# name, family, kind (kit | pad | row), state, steps {index: velocity}
RACK = [
    ("Tympanum", "dynamics", "kit", "rest", {}),
    ("Bombo", "dynamics", "pad", "rest", {0: 1.0, 4: 1.0, 8: 1.0, 10: 0.4, 12: 1.0}),
    ("Caja", "dynamics", "pad", "rest", {4: 1.0, 7: 0.7, 12: 1.0, 15: 0.4}),
    ("Bajo", "source", "row", "selected", {0: 1.0, 3: 0.7, 6: 1.0, 8: 1.0, 11: 0.7, 14: 0.4}),
    ("Acordes", "output", "row", "hover", {0: 0.7, 8: 0.7}),
    ("Lead", "modulation", "row", "muted", {2: 1.0, 6: 0.7, 10: 1.0, 14: 0.7}),
    ("Arpa", "tone", "row", "rest", {k: (1.0, 0.4, 0.7, 0.4)[(k // 2) % 4] for k in range(0, 16, 2)}),
]
RK_ROW = 34


def step_cell(p, pre, x, y, fam, beat, vel, muted=False, playing=False):
    """R5: off steps alternate by beat (plain, then tinted toward the channel); on steps lit to their velocity."""
    off = f"desk.rack.beat.{fam}" if beat % 2 else "steps.odd"
    p.rect(f"{pre}", x, y, ST_W, ST_H, off, 2)
    if vel:
        lit = "text.disabled" if muted else "steps.odd_lit"
        hh = ST_H * vel
        p.rect(f"{pre} / Lit", x, y + ST_H - hh, ST_W, hh, lit, 2)
        p.rect(f"{pre} / Level", x + 2, y + ST_H - hh, ST_W - 4, 1.5, "steps.even_lit" if not muted else "text.placeholder")
    if playing:
        p.rect(f"{pre} / Playing", x, y, ST_W, ST_H, None, 2, stroke="text.primary", sw=1.2)


def rack_row(p, pre, y, i, row, W):
    name, fam, kind, st, steps = row
    ground = {"hover": "surface.tile", "selected": "surface.panel"}.get(st, "surface.panel")
    p.rect(f"{pre} / Ground", 0, y, W, RK_ROW - 1, ground)
    if st == "selected":
        p.rect(f"{pre} / Selection", 0, y, W, RK_ROW - 1, "accent.selection_tint")
    cy = y + (RK_ROW - 1) / 2
    ind = 16 if kind == "pad" else 0
    glass_led(p, f"{pre} / LED", 12 + ind, cy, st != "muted")
    mini_knob(p, f"{pre} / Pan", 34 + ind, cy, 0.36 if st == "hover" else (0.5 if i % 3 else 0.42), 0.5, "hover" if st == "hover" else "rest")
    mini_knob(p, f"{pre} / Vol", 56 + ind, cy, 0.78 if i % 2 else 0.66, 0.78, "rest")
    if kind != "pad":
        nb = "desk.rack.number"
        p.rect(f"{pre} / Number", 72, cy - 10, 22, 20, nb, 3)
        if st == "hover":
            p.rect(f"{pre} / Number edge", 72, cy - 10, 22, 20, None, 3, stroke="lines.control_edge", sw=1)
        p.text(f"{pre} / Number value", str(i + 1), "value", "desk.rack.number_ink", 72, cy - 10, 22, 20, "center")
    kx = 100 + (16 if kind == "pad" else 0)
    word = name + ("  ▾" if kind == "kit" else "")
    name_key(p, f"{pre} / Key", kx, cy - 12, 248 - kx, 24, fam, word, selected=(st == "selected"), sub=(kind == "pad"))
    if kind == "kit":
        p.text(f"{pre} / Pads", "2 de 8 pads abiertos", "label", "text.secondary", ST_X, cy - 8, 240, 16, "left")
        return
    for s in range(16):
        step_cell(p, f"{pre} / Step {s+1}", step_x(s), cy - ST_H / 2, fam, s // 4, steps.get(s), muted=(st == "muted"),
                  playing=(s == PLAYING))


RK_W = step_x(15) + ST_W + 12


def rack_ground(name):
    p = Pic(name, RK_W, 34 + len(RACK) * RK_ROW)
    p.rect(f"{name} / Ground", 0, 0, RK_W, p.h, "surface.panel", 6)
    return p


def rack_rows(name, first, last):
    """Rows first..last (0-based) on their own, so one call stays small."""
    p = Pic(name, RK_W, (last - first + 1) * RK_ROW)
    for i in range(first, last + 1):
        rack_row(p, f"{name} / {i+1}", (i - first) * RK_ROW, i, RACK[i], RK_W)
    return p


def rack_part(name, last=2):
    W = RK_W
    p = Pic(name, W, 34 + (last + 1) * RK_ROW)
    p.rect(f"{name} / Header ground", 0, 0, W, 33, "surface.panel", 6)
    p.rect(f"{name} / Header line", 0, 33, W, 1, "panel.divider")
    # R6: the header as label/value units, no boxes at rest; «Rejilla» under the hand shows its box and chevron
    units = [("Patrón", "Estribillo", 64), ("Rejilla", "1/16", 40), ("Velocidad", "100", 28), ("Groove", "Ninguno", 56)]
    x = 12
    for k, (lab, val, vw) in enumerate(units):
        lw = 8 + 6.2 * len(lab)
        p.text(f"{name} / Unit {k+1} / Label", lab, "label", "text.secondary", x, 8, lw, 18, "left")
        if k == 1:
            p.rect(f"{name} / Unit {k+1} / Box", x + lw - 4, 7, vw + 18, 20, "control.well.hover", 3, stroke="lines.control_edge", sw=1)
            p.text(f"{name} / Unit {k+1} / Chevron", "▾", "label", "text.primary", x + lw + vw - 2, 7, 12, 20, "center")
        p.text(f"{name} / Unit {k+1} / Value", val, "value", "text.primary", x + lw, 8, vw, 18, "left")
        x += lw + vw + (30 if k == 1 else 14)
    p.text(f"{name} / Swing / Label", "Swing", "label", "text.secondary", x, 8, 40, 18, "left")
    mini_knob(p, f"{name} / Swing / Knob", x + 52, 17, 0.62, 0.5, "rest")
    p.text(f"{name} / Swing / Value", "12 %", "value", "text.primary", x + 66, 8, 40, 18, "left")
    x += 110
    p.text(f"{name} / Steps / Label", "Pasos", "label", "text.secondary", x, 8, 40, 18, "left")
    p.text(f"{name} / Steps / Value", "16", "value", "text.primary", x + 42, 8, 24, 18, "left")
    for i in range(last + 1):
        rack_row(p, f"{name} / {i+1}", 34 + i * RK_ROW, i, RACK[i], W)
    return p


def step_key(name):
    """The step states, each drawn once, with its name."""
    rows = [("off0", "Apagado · tiempo liso"), ("off1", "Apagado · tiempo teñido"), ("v1", "Encendido · 100 %"),
            ("v7", "Encendido · 70 %"), ("v4", "Encendido · 40 %"), ("play", "Sonando (paso 7)")]
    p = Pic(name, 230, len(rows) * 28)
    for k, (key, lab) in enumerate(rows):
        y = k * 28
        vel = {"v1": 1.0, "v7": 0.7, "v4": 0.4, "play": 1.0}.get(key)
        step_cell(p, f"{name} / {k+1}", 0, y, "source", 1 if key == "off1" else 0, vel, playing=(key == "play"))
        p.text(f"{name} / {k+1} / Label", lab, "label", "text.secondary", ST_W + 12, y + 3, 190, 18, "left")
    return p


def board6():
    return [
        ("Title", lambda: title("Title", 1200, "Rack · filas (R2–R6 con el mando del tablero 2)",
                                "Número discreto, tecla de nombre en el color del canal, LED de vidrio sin halo, pasos agrupados por tiempo, "
                                "cabecera como pares etiqueta/valor."), 20, 12),
        ("Rack ground", lambda: rack_ground("Rack ground"), 20, 62),
        ("Rack", lambda: rack_part("Rack"), 20, 62),
        ("Rack rows 4-7", lambda: rack_rows("Rack rows 4-7", 3, 6), 20, 62 + 34 + 3 * RK_ROW),
        ("Key caption", lambda: notes_pic("Key caption", 300, ["Estados del paso (canal Bajo)"]), 760, 62),
        ("Step key", lambda: step_key("Step key"), 760, 84),
        ("Legend", lambda: notes_pic("Legend", 440, [
            "Filas: 1 kit con 2 pads abiertos (2, 3: tecla a media mezcla,",
            "sangrada); 4 elegida (tecla 8 % más clara, contorno); 5 bajo",
            "la mano (número con borde, arco del mando); 6 silenciada",
            "(LED apagado, pasos sin color); 7 en reposo.",
            "Marcas en reposo antes de los pasos: 5 (hoy 8, FL 5).",
            "Tinta de la tecla ≥ 4,5:1 (elegida ≥ 4,52, pad ≥ 8,29);",
            "Número ≥ 7,98:1. Paso encendido sobre apagado liso 3,56 / 3,56 / 5,66,",
            "sobre tiempo teñido ≥ 3,00 / 3,01 / 4,82 (Calma / Noche / Papel).",
        ]), 760, 262),
    ]


BOARDS["D6"] = ("Rack · rows", 1400, 2000, 1240, 400, board6)
