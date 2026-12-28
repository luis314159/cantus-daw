"""Every component family as variant specs (svgkit.Pic), measured from the kit's code."""
import math
from svgkit import Pic, well, focus_ring, icon

STATES = ["rest", "hover", "pressed", "on", "disabled", "focused"]
LABEL_W = {"Cuantizar": 46, "Seguir": 31, "Imán": 23}  # Barlow Semi Condensed 11, measured later in Penpot


def button():
    out = []
    ink = {"rest": "text.secondary", "hover": "text.primary", "pressed": "text.primary", "on": "accent.selection", "disabled": "text.disabled", "focused": "text.secondary"}
    key_fill = {"rest": "surface.well", "hover": "toolbar.well_hi", "pressed": "control.well.pressed", "on": "control.well.on", "disabled": "surface.well", "focused": "surface.well"}
    for st in STATES:
        dis = st == "disabled"
        # Text key: h 20, w = text + 16, radius 3, a 1-px edge all round, Label centred.
        w = LABEL_W["Cuantizar"] + 16
        p = Pic("Button", w, 20)
        p.rect("Key", 0, 0, w, 20, key_fill[st], 3, stroke="control.edge")
        p.text("Label", "Cuantizar", "label", "text.primary" if st == "on" else ink[st], 0, 0, w, 20, "center")
        if st == "focused": focus_ring(p, -2, -2, w + 4, 24, 5)
        out.append((p, {"Content": "Text", "State": st}, dis))
        # Icon key: cell 26 × 20, tile inset 1 (24 × 18) radius 4, 16-px glyph.
        p = Pic("Button", 26, 20)
        tile = {"hover": "toolbar.key_hover", "pressed": "control.well.pressed", "on": "toolbar.key_on"}.get(st)
        if tile: p.rect("Tile", 1, 1, 24, 18, tile, 4)
        icon(p, "Icon", "pencil", 5, 2, ink[st])
        if st == "focused": focus_ring(p, -1, -1, 28, 22, 6)
        out.append((p, {"Content": "Icon", "State": st}, dis))
        # Icon + text: a 24 × 20 key (radius 3, edge, well), the word 6 to its right.
        lw = LABEL_W["Seguir"]
        p = Pic("Button", 24 + 6 + lw, 20)
        p.rect("Key", 0, 0, 24, 20, key_fill[st], 3, stroke="control.edge")
        icon(p, "Icon", "follow", 4, 2, "accent.selection" if st == "on" else ink[st])
        word = "text.primary" if st in ("on", "hover", "pressed") else "text.disabled" if dis else "text.secondary"
        p.text("Label", "Seguir", "label", word, 30, 0, lw + 4, 20, "left")
        if st == "focused": focus_ring(p, -2, -2, 28, 24, 5)
        out.append((p, {"Content": "Icon+Text", "State": st}, dis))
    return out


def toggle():
    out = []
    for st in STATES:
        dis, on = st == "disabled", st == "on"
        word = "text.disabled" if dis else "text.primary" if st in ("on", "hover", "pressed") else "text.secondary"
        # Dot (Toolbar::led): h 20, word + 22, radius 3, edge all round; dot r 2.5 at x 10; word at x 17.
        w = LABEL_W["Imán"] + 22
        p = Pic("Toggle", w, 20)
        fill = {"hover": "toolbar.well_hi", "pressed": "control.well.pressed"}.get(st, "surface.well")
        p.rect("Key", 0, 0, w, 20, fill, 3, stroke="control.edge")
        if on: p.disc("Dot", 10, 10, 2.5, "accent.selection")
        else: p.disc("Dot", 10, 10, 2.5, "toolbar.led_off", 0.55)
        p.text("Label", "Imán", "label", word, 17, 0, w - 17, 20, "left")
        if st == "focused": focus_ring(p, -2, -2, w + 4, 24, 5)
        out.append((p, {"Kind": "Dot", "State": st}, dis))
        # Lamp (kit LED button): 100 × 20 well, radius 4, an 8-pt lamp at x 11, word from x 20.
        p = Pic("Toggle", 100, 20)
        wf = {"hover": "control.well.hover", "pressed": "control.well.pressed"}.get(st, "surface.well")
        well(p, 0, 0, 100, 20, wf)
        if on:
            p.disc("Lamp rim", 11, 10, 4, "lamp.rim")
            p.disc("Lamp bezel", 11, 10, 3.1, "lamp.bezel")
            p.disc("Lamp lens", 11, 10, 2.1, "accent.led_on")
            p.disc("Lamp glint", 10.37, 9.29, 0.6, "depth.light", 0.75)
        else:
            p.ring("Lamp off", 11, 10, 3.25, "text.secondary" if st == "hover" else "text.disabled", 1.5)
        p.text("Label", "Tresillo", "label", word, 20, 0, 75, 20, "left")
        if st == "focused": focus_ring(p, -2, -2, 104, 24, 6)
        out.append((p, {"Kind": "Lamp", "State": st}, dis))
    return out


def segmented():
    out = []
    sets = [("3", 320, ["Como se toca", "Crece", "Decrece"], 1), ("4", 320, ["25 %", "50 %", "75 %", "100 %"], 2),
            ("5", 216, ["No", "1/4", "1/8", "1/16", "1/32"], 3)]
    for n_, w, labels, ch in sets:
        for st in ["rest", "hover", "pressed", "disabled", "focused"]:
            h, n = 24, len(labels)
            p = Pic("Segmented", w, h)
            well(p, 0, 0, w, h, "surface.well")
            hov = (ch + 2) % n if st in ("hover", "pressed") else -1
            for i in range(n):
                x0, x1 = round(1 + (w - 2) * i / n), round(1 + (w - 2) * (i + 1) / n)
                sw = x1 - x0
                if i == ch:
                    p.rect(f"Segment {i+1} frame", x0 + 1, 2, sw - 2, h - 4, "segment.frame", 2)
                    p.rect(f"Segment {i+1} pill", x0 + 2, 3, sw - 4, h - 6, "segment.chosen", 2)
                    p.rect(f"Segment {i+1} top line", x0 + 3, 2, sw - 6, 1, "segment.chosen_line")
                elif i == hov:
                    p.rect(f"Segment {i+1} hover", x0 + 1, 2, sw - 2, h - 4, "control.well.pressed" if st == "pressed" else "control.well.hover", 2)
                if i > 0 and i != ch and i != ch + 1:
                    p.rect(f"Divider {i}", x0, 6, 1, h - 12, "segment.divider")
                ink = "text.disabled" if st == "disabled" else "segment.ink_chosen" if i == ch else "text.secondary" if i == hov else "segment.ink"
                p.text(f"Segment {i+1}", labels[i], "control", ink, x0 + 4, 1, sw - 8, h - 2, "center")
            if st == "focused": focus_ring(p, -2, -2, w + 4, h + 4, 6)
            out.append((p, {"Segments": n_, "State": st}, st == "disabled"))
    return out


def knob_draw(p, cx, cy, v, st, bipolar):
    k = 1.08 if st in ("hover", "pressed") else 1.0
    r_out, ring, gr, cap = 16 * k, 2 * k, 15 * k, 11 * k
    f = 0.74 * cap
    ang = 135 + 270 * v
    frm = 270 if bipolar else 135
    dis = st == "disabled"
    p.arc("Groove", cx, cy, gr, 135, 405, "knob.groove", ring, 0.5 if dis else 1)
    if bipolar:
        p.rect("Centre notch", cx - 0.5, cy - gr - ring / 2 - 2, 1, 2, "text.disabled" if dis else "text.placeholder")
    arc = {"disabled": "text.disabled", "pressed": "accent.focus", "automated": "accent.automated", "focused": "text.primary", "hover": "knob.arc.hover"}.get(st, "knob.arc.rest")
    if abs(ang - frm) > 0.5:
        p.arc("Value arc", cx, cy, gr, min(frm, ang), max(frm, ang), arc, ring)
    W, K = "#FFFFFF", "#000000"
    if not dis:
        for i, (g, a) in enumerate([(2, 0.35), (1, 0.6), (0, 1.0)]):
            p.disc(f"Drop {i+1}", cx, cy + 1.5, cap + g, "depth.drop", a)
        p.disc("Rim", cx, cy, cap, "knob.rim_slate")
        p.disc("Skirt", cx, cy, cap - 1, "knob.cap_lit")
        p.grad_disc("Skirt light", cx, cy, cap - 1, [(0, W, 0.10), (0.55, W, 0), (1, K, 0.18)])
        p.disc("Chamfer", cx, cy, f + 1, "knob.rim_slate", 0.85)
        p.disc("Face", cx, cy, f, "knob.cap_middle")
        p.grad_disc("Face light", cx, cy, f, [(0, W, 0.12), (0.55, W, 0), (1, K, 0.22)], radial=(0.4, 0.28, 0.78))
        p.arc("Crescent", cx, cy, f - 0.5, 270 - 58, 270 + 58, "knob.crescent", 1, 0.75)
        if st == "hover": p.disc("Hover veil", cx, cy, cap - 1, "text.primary", 0.07)
    else:
        p.disc("Rim", cx, cy, cap, "knob.rim_slate")
        p.disc("Face", cx, cy, cap - 1, "knob.disabled_face")
    p0, p1, a = 0.28 * cap, cap - k - 1.5, math.radians(ang)
    x0, y0, x1, y1 = cx + p0 * math.cos(a), cy + p0 * math.sin(a), cx + p1 * math.cos(a), cy + p1 * math.sin(a)
    if not dis: p.line("Pointer seat", x0, y0, x1, y1, "control.edge", 2 * k + 2, 0.7)
    ptr = "text.disabled" if dis else "accent.automated" if st == "automated" else "knob.pointer_hover" if st in ("hover", "pressed") else "text.primary"
    p.line("Pointer", x0, y0, x1, y1, ptr, 2 * k)
    if st == "focused": p.ring("Focus ring", cx, cy, r_out + 2.5, "accent.focus", 1, 0.85)


def knob():
    out = []
    for pol, v, label, value in [("Unipolar", 0.75, "Mezcla", "75 %"), ("Bipolar", 0.35, "Ganancia", "−4.5 dB")]:
        for st in ["rest", "hover", "pressed", "disabled", "focused", "automated"]:
            p = Pic("Knob", 64, 86)
            lab = "text.primary" if st in ("hover", "pressed", "focused") else "text.disabled" if st == "disabled" else "text.secondary"
            p.text("Label", label, "label", lab, 2, 6, 60, 16, "center")
            knob_draw(p, 32, 44, v, st, pol == "Bipolar")
            val = {"disabled": "text.disabled", "pressed": "accent.focus", "automated": "accent.automated"}.get(st, "text.primary")
            p.text("Value", value, "value", val, 0, 66, 64, 14, "center")
            out.append((p, {"Polarity": pol, "State": st}, st == "disabled"))
    return out


LAW = [(6, 0), (0, 0.16), (-6, 0.31), (-12, 0.45), (-18, 0.56), (-24, 0.65), (-36, 0.79), (-48, 0.88), (-999, 1)]


def fader():
    out = []
    T0, TR, GX, CW, CH = 17, 160, 21, 20, 34
    yat = lambda f: T0 + f * TR
    W, K = "#FFFFFF", "#000000"
    for st in STATES:
        H = T0 * 2 + TR + 16
        p = Pic("Fader", 60, H)
        p.rect("Strip", 0, 0, 60, H, "mixer.strip")
        if st == "on": p.rect("Selection tint", 0, 0, 60, H, "accent.selection_tint", 0, 0.55)
        p.rect("Groove", GX - 2, T0 - 3, 4, TR + 6, "fader.groove", 2)
        p.rect("Groove wall", GX - 2, T0 + 2, 1, TR - 4, "control.edge", 0, 0.8)
        p.rect("Groove lit wall", GX + 1, T0 + 2, 1, TR - 4, "depth.lip", 0, 0.55)
        p.rect("Groove foot", GX - 1, T0 + TR + 2, 2, 1, "depth.lip", 0, 0.7)
        for db, f in LAW:
            p.rect("Tick 0 dB" if db == 0 else "Tick", GX + 12, round(yat(f)), 3 if db == 0 else 2, 1, "text.placeholder" if db == 0 else "fader.tick")
        mx, bw = 37, 4
        p.rect("Meter well", mx - 1, T0 - 4, 2 * bw + 3, TR + 8, "meter.groove", 1.5)
        p.rect("Meter wall", mx - 1, T0 - 4, 1, TR + 8, "control.edge", 0, 0.9)
        p.rect("Meter foot", mx, T0 + TR + 3, 2 * bw + 1, 1, "depth.lip", 0, 0.7)
        for c, lv in enumerate([0.357, 0.403]):
            x = mx + c * (bw + 1)
            top, m12 = round(yat(lv)), round(yat(0.45))
            p.rect("Bar", x, T0 - 3, bw, TR + 6, "meter.bar_off", 1)
            p.rect("Level low", x, m12, bw, T0 + TR + 3 - m12, "meters.low")
            p.rect("Level mid", x, top, bw, m12 - top, "meter.mid_zone")
            p.rect("Peak hold", x, top - 4, bw, 1, "text.primary", 0, 0.45)
        cx, cy = GX - CW / 2, round(yat(0.16) - CH / 2)
        for i, (g, a) in enumerate([(2, 0.10), (1, 0.16), (0, 0.28)]):
            p.rect(f"Cap shadow {i+1}", cx - g, cy + 2 - g, CW + 2 * g, CH + 2 * g, "depth.dark", 3 + g, a)
        p.rect("Cap rim", cx, cy, CW, CH, "control.edge", 3)
        p.rect("Cap body", cx + 1, cy + 1, CW - 2, CH - 2, "fader.cap_body_mid", 2)
        p.grad_rect("Cap light", cx + 1, cy + 1, CW - 2, CH - 2, 2, [(0, W, 0.10), (0.5, W, 0), (1, K, 0.10)])
        p.grad_rect("Cap cross-shade", cx + 1, cy + 1, CW - 2, CH - 2, 2,
                    [(0, K, 0.40), (0.18, K, 0.08), (0.34, W, 0.14), (0.55, K, 0), (0.85, K, 0.16), (1, K, 0.48)], vertical=False)
        if st in ("hover", "pressed"): p.rect("Cap hot veil", cx + 1, cy + 1, CW - 2, CH - 2, "fader.catch", 2, 0.10)
        p.rect("Cap insert", cx + 4, cy + 4, CW - 8, 10, "mixer.fader_cap_middle", 2)
        p.grad_rect("Cap insert light", cx + 4, cy + 4, CW - 8, 10, 2, [(0, W, 0.14), (1, K, 0.14)])
        p.rect("Cap insert top line", cx + 5, cy + 4, CW - 10, 1, "fader.catch", 0, 0.55)
        iy = cy + math.floor(CH / 2 + 2)
        p.rect("Index outline L", cx - 3, iy - 1, 3, 3, "control.edge", 0, 0.55)
        p.rect("Index outline R", cx + CW, iy - 1, 3, 3, "control.edge", 0, 0.55)
        p.rect("Index", cx - 3, iy, CW + 6, 1, "text.primary")
        for i in range(3):
            p.rect("Grip", cx + 4, iy + 1 + 3 * i, CW - 8, 1, "control.edge", 0, 0.5)
            p.rect("Grip light", cx + 4, iy + 2 + 3 * i, CW - 8, 1, "fader.catch", 0, 0.12)
        if st == "focused": focus_ring(p, cx - 2, cy - 2, CW + 4, CH + 4, 5)
        p.text("Readout", "0.0", "label", "text.primary" if st == "on" else "text.disabled" if st == "disabled" else "text.secondary", 0, T0 * 2 + TR, 60, 16, "center")
        out.append((p, {"State": st}, st == "disabled"))
    return out


def slot():
    out = []
    w, h = 184, 22
    W, K = "#FFFFFF", "#000000"
    kinds = [("Filled", "1", "Aequalis", 1.0, False), ("Mix", "2", "Comprimo", 0.6, False), ("Bypassed", "3", "Sibilus", 1.0, True),
             ("Empty", "4", "Hueco 4", None, False), ("Add", "4", "Añadir un efecto", None, False)]
    for kind, n, name, mix, off in kinds:
        for st in ["rest", "hover"]:
            p = Pic("Insert slot", w, h)
            if mix is not None:
                p.rect("Silhouette", 0, 0, w, h, "slot.silhouette", 3)
                p.rect("Face", 1, 1, w - 2, h - 2, "slot.face.hover" if st == "hover" else "slot.face.rest", 2)
                p.grad_rect("Face light", 1, 1, w - 2, h - 2, 2, [(0, W, 0.05), (1, K, 0.06)])
                p.rect("Bevel", 2, 1, w - 4, 1, "depth.bevel")
                p.rect("Bevel shade", 2, h - 2, w - 4, 1, "depth.bevel_shade")
                p.text("Number", n, "label", "text.secondary", 0, 0, 20, h, "center")
                end = w - 40 - (38 if kind == "Mix" else 0)
                p.text("Name", name, "body", "text.secondary" if off else "text.primary", 24, 0, end - 24, h, "left")
                if kind == "Mix": p.text("Mix value", "60 %", "label", "text.secondary", end + 2, 0, 34, h, "right")
                cx, cy = w - 28, h / 2
                p.disc("Mix socket", cx, cy, 10, "slot.mix_socket")
                p.arc("Mix groove", cx, cy, 8.6, 135, 405, "text.secondary", 1.4, 0.18)
                if mix < 1: p.arc("Mix arc", cx, cy, 8.6, 135, 135 + 270 * mix, "accent.highlight", 1.8)
                cr = 7.4 * (1.06 if st == "hover" else 1)
                p.disc("Mix cap", cx, cy, cr, "slot.mix_cap")
                p.disc("Mix cap top", cx, cy - 0.18 * cr, 0.78 * cr, "slot.mix_cap_inner")
                a = math.radians(135 + 270 * mix)
                p.line("Mix pointer", cx + 0.25 * cr * math.cos(a), cy + 0.25 * cr * math.sin(a), cx + 0.92 * cr * math.cos(a), cy + 0.92 * cr * math.sin(a), "text.primary", 1.5)
                lx = w - 10
                if not off:
                    p.disc("Lamp rim", lx, cy, 4, "lamp.rim")
                    p.disc("Lamp bezel", lx, cy, 3.1, "lamp.bezel")
                    p.disc("Lamp lens", lx, cy, 2.1, "accent.led_on")
                    p.disc("Lamp glint", lx - 0.63, cy - 0.71, 0.6, "depth.light", 0.75)
                else:
                    p.ring("Lamp off", lx, cy, 3.25, "text.disabled", 1.5)
            else:
                if st == "hover": p.rect("Hover", 0, 0, w, h, "panel.grow_hover", 3)
                else: p.rect("Hit area", 0, 0, w, h, "panel.grow_hover", 3, 0.0)
                p.text("Number", n, "label", "text.secondary", 0, 0, 20, h, "center")
                if kind == "Empty":
                    p.text("Placeholder", name, "placeholder", "text.secondary", 24, 0, w - 30, h, "left", 0.7)
                else:
                    icon(p, "Plus", "plus", 29, h / 2, "text.primary" if st == "hover" else "text.secondary", 1.2, 1 if st == "hover" else 0.85)
                    p.text("Label", name, "placeholder", "text.primary" if st == "hover" else "text.secondary", 38, 0, w - 44, h, "left")
            out.append((p, {"Kind": kind, "State": st}, False))
    return out


def number_field():
    out = []
    for st in ["rest", "hover", "pressed", "editing", "disabled", "focused"]:
        p = Pic("Number field", 100, 24)
        f = "control.well.hover" if st in ("hover", "pressed") else "control.well.pressed" if st == "editing" else "surface.well"
        well(p, 14, 0, 72, 24, f)
        chev = "text.primary" if st in ("hover", "pressed") else "text.disabled" if st == "disabled" else "text.secondary"
        icon(p, "Step down", "chevron_left", 5, 8.5, "accent.focus" if st == "pressed" else chev, 1.25)
        icon(p, "Step up", "chevron_right", 91, 8.5, chev, 1.25)
        if st == "editing": p.rect("Selection", 21, 5, 34, 14, "surface.text_selection", 1)
        p.text("Value", "120.00", "body", "text.disabled" if st == "disabled" else "text.primary", 22, 0, 56, 24, "left")
        if st == "editing": p.rect("Editing ring", 10, -4, 80, 32, None, 7, stroke="accent.focus", sw=2, sopacity=0.55)
        if st == "focused": focus_ring(p, 12, -2, 76, 28, 6)
        out.append((p, {"State": st}, st == "disabled"))
    return out


def dropdown():
    out = []
    for st in ["rest", "hover", "pressed", "open", "disabled", "focused"]:
        p = Pic("Dropdown", 160, 24)
        well(p, 0, 0, 160, 24, {"hover": "control.well.hover", "pressed": "control.well.pressed"}.get(st, "surface.well"))
        p.text("Value", "Ninguna", "body", "text.disabled" if st == "disabled" else "text.primary", 8, 0, 134, 24, "left")
        chev = "text.primary" if st in ("hover", "open", "pressed") else "text.disabled" if st == "disabled" else "text.secondary"
        icon(p, "Chevron", "chevron_up" if st == "open" else "chevron_down", 147.5, 10, chev, 1.25)
        if st in ("open", "focused"): focus_ring(p, -2, -2, 164, 28, 6)
        out.append((p, {"State": st}, st == "disabled"))
    return out


def menu_row():
    out = []
    RW, RH = 200, 24
    for st in ["rest", "hover", "on", "disabled"]:
        p = Pic("Menu row", RW, RH)
        if st == "hover": p.rect("Hover", 0, 0, RW, RH, "menu.row_hover", 4)
        if st == "on": p.disc("Radio on", 10, RH / 2, 3, "accent.focus")
        else: p.ring("Radio off", 10, RH / 2, 3.5, "menu.radio_off", 1)
        ink = "menu.disabled_row" if st == "disabled" else "menu.text_hover" if st == "hover" else "menu.text"
        p.text("Label", "1/16", "body", ink, 22, 0, 110, RH, "left")
        p.text("Shortcut", "Ctrl+3", "label", "menu.text_hover" if st == "hover" else "menu.disabled_row" if st == "disabled" else "text.secondary", RW - 68, 0, 60, RH, "right")
        out.append((p, {"State": st}, False))
    return out


def tab():
    out = []
    w, h = 96, 24
    for st in ["rest", "hover", "active", "disabled", "focused"]:
        p = Pic("Tab", w, h)
        act = st in ("active", "focused")
        if act:
            p.rrect_top("Face", 0, 0, w, h, "surface.panel", 6)
            p.rect("Mark", 4, 0, w - 8, 2, "accent.focus" if st == "focused" else "accent.selection")
        elif st == "hover":
            p.rect("Hover pill", 1, 3, w - 2, h - 6, "tab.hover", 4)
        ink = "text.disabled" if st == "disabled" else "text.primary" if act else "text.secondary" if st == "hover" else "text.placeholder"
        p.text("Label", "Mezclador", "control" if act else "body", ink, 8, 0, w - 16, h, "center")
        out.append((p, {"State": st}, False))
    return out



def seg_at(p, x, y, w, labels, ch, pre):
    """A segmented control at rest drawn into a larger picture (the card's rows)."""
    h, n = 24, len(labels)
    p.rect(f"{pre} / Edge", x, y, w, h - 1, "control.edge", 4)
    p.rect(f"{pre} / Floor", x + 1, y + 1, w - 2, h - 3, "surface.well", 3)
    p.rect(f"{pre} / Lip", x + 2.4, y + h - 1, w - 4.8, 1, "control.lip")
    for i in range(n):
        x0, x1 = round(1 + (w - 2) * i / n), round(1 + (w - 2) * (i + 1) / n)
        sw = x1 - x0
        if i == ch:
            p.rect(f"{pre} / Segment {i+1} frame", x + x0 + 1, y + 2, sw - 2, h - 4, "segment.frame", 2)
            p.rect(f"{pre} / Segment {i+1} pill", x + x0 + 2, y + 3, sw - 4, h - 6, "segment.chosen", 2)
            p.rect(f"{pre} / Segment {i+1} top line", x + x0 + 3, y + 2, sw - 6, 1, "segment.chosen_line")
        if i > 0 and i != ch and i != ch + 1:
            p.rect(f"{pre} / Divider {i}", x + x0, y + 6, 1, h - 12, "segment.divider")
        p.text(f"{pre} / Segment {i+1}", labels[i], "control", "segment.ink_chosen" if i == ch else "segment.ink", x + x0 + 4, y + 1, sw - 8, h - 2, "center")


def card():
    """The drum grid's Repeat card (drum_grid_repeat.rs): menu frame, inner margin 10,
    title 24, rows of 24 with 4 between, captions 92, controls 320 wide."""
    out = []
    W, H = 432, 204
    p = Pic("Card", W, H)
    p.M = 24
    for i, (dy, a) in enumerate([(6, 0.10), (4, 0.14), (2, 0.18)]):
        p.rect(f"Shadow {i+1}", -2 + i, dy, W + 4 - 2 * i, H, "#000000", 7, a)
    p.rect("Frame", 0, 0, W, H, "menu.face", 6, stroke="card.edge")
    p.text("Title", "Repetir notas", "section", "menu.text", 10, 10, 412, 24, "left")
    rows = [("Ritmo", 38), ("Duración", 66), ("Velocidad", 94), ("", 122)]
    for cap, y in rows:
        if cap: p.text(f"Caption {cap}", cap, "label", "text.secondary", 10, y, 92, 24, "left")
    seg_at(p, 102, 38, 216, ["No", "1/4", "1/8", "1/16", "1/32"], 3, "Rate")
    x = 102 + 216 + 4
    well(p, x, 40, 100, 20, "surface.well")
    p.ring("Triplet / Lamp off", x + 11, 50, 3.25, "text.disabled", 1.5)
    p.text("Triplet / Label", "Tresillo", "label", "text.secondary", x + 20, 40, 75, 20, "left")
    seg_at(p, 102, 66, 320, ["25 %", "50 %", "75 %", "100 %"], 2, "Gate")
    seg_at(p, 102, 94, 320, ["Como se toca", "Crece", "Decrece"], 1, "Velocity")
    p.rect("Readout / Well", 102, 122, 150, 24, "device.value_pill", 4)
    p.text("Readout / Value", "De 60 a 112", "body", "device.value_pill_text", 110, 122, 136, 24, "left")
    p.text("Note line 1", "Con la herramienta Pintar, arrastra por una fila de la batería: una nota en cada paso, cada una", "label", "text.secondary", 10, 152, 412, 20, "left")
    p.text("Note line 2", "editable después. El swing y el humanizado de la fila las tocan como a todas sus notas.", "label", "text.secondary", 10, 172, 412, 20, "left")
    out.append((p, {"Card": "Repeat", "State": "rest"}, False))
    return out


def menu():
    """The open dropdown's menu: menu frame radius 6, rows of 24, a radio on the chosen one."""
    out = []
    RW, items = 200, [("Ninguna", None, "on"), ("1/4", "Ctrl+1", "rest"), ("1/8", "Ctrl+2", "hover"), ("1/16", "Ctrl+3", "rest"), ("1/32", "Ctrl+4", "disabled")]
    H = 8 + 24 * len(items)
    p = Pic("Menu", RW + 8, H)
    p.M = 24
    for i, (dy, a) in enumerate([(6, 0.10), (4, 0.14), (2, 0.18)]):
        p.rect(f"Shadow {i+1}", -2 + i, dy, RW + 12 - 2 * i, H, "#000000", 7, a)
    p.rect("Frame", 0, 0, RW + 8, H, "menu.face", 6, stroke="card.edge")
    for i, (lab, sc, st) in enumerate(items):
        y = 4 + 24 * i
        if st == "hover": p.rect(f"Row {i+1} / Hover", 4, y, RW, 24, "menu.row_hover", 4)
        if st == "on": p.disc(f"Row {i+1} / Radio on", 14, y + 12, 3, "accent.focus")
        else: p.ring(f"Row {i+1} / Radio off", 14, y + 12, 3.5, "menu.radio_off", 1)
        ink = "menu.disabled_row" if st == "disabled" else "menu.text_hover" if st == "hover" else "menu.text"
        p.text(f"Row {i+1} / Label", lab, "body", ink, 26, y, 110, 24, "left")
        if sc: p.text(f"Row {i+1} / Shortcut", sc, "label", "menu.text_hover" if st == "hover" else "menu.disabled_row" if st == "disabled" else "text.secondary", RW - 64, y, 60, 24, "right")
    out.append((p, {"State": "open"}, False))
    return out

FAMILIES = {"Button": button, "Toggle": toggle, "Segmented": segmented, "Knob": knob, "Fader": fader,
            "Insert slot": slot, "Number field": number_field, "Dropdown": dropdown, "Menu row": menu_row, "Tab": tab, "Card": card, "Menu": menu}
CONTAINER_FILL = {"Button": "surface.toolbar", "Toggle": "surface.toolbar", "Segmented": "menu.face", "Knob": "device.card",
                  "Fader": "surface.panel", "Insert slot": "surface.panel", "Number field": "device.card",
                  "Dropdown": "surface.toolbar", "Menu row": "menu.face", "Tab": "surface.toolbar", "Card": "surface.panel", "Menu": "surface.panel"}
