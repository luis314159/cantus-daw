"""scales.py <board> <first> <count>: writes out.js drawing a slice of the Type, Spacing, Radius, Stroke or Shadow board."""
import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
D = json.load(open(os.path.join(HERE, "tokens.json"), encoding="utf-8"))
B = D["Slate Lapis Calm"]["base"]
INK, INK2, INK3 = B["text.primary"], B["text.secondary"], B["text.placeholder"]
PANEL, EDGE, ACC = B["surface.panel"], B["lines.control_edge"], B["accent.brand"]
board = sys.argv[1]
I, W, H = [], 1536, 200
def T(name, chars, role, fill, x, y, size=None): I.append(dict(k="text", name=name, chars=chars, role=role, fill=fill, x=x, y=y, size=size))
def R(name, x, y, w, h, **kw): I.append(dict(k="rect", name=name, x=x, y=y, w=w, h=h, **kw))
if board == "type":
    roles = [("micro", "Micro", "9 · SemiBold · mayúsculas · +0.3", "CUANTIZAR"),
             ("label", "Label", "11 · Regular", "Etiqueta de control"),
             ("body", "Body", "12 · Regular", "El patrón se repite cada compás."),
             ("control", "Control", "12 · Medium", "Repetir"),
             ("title", "Title", "13 · Medium", "Inserciones del mezclador"),
             ("section", "Section", "11 · SemiBold", "Ritmo"),
             ("value", "Value", "12 · Regular · cifras tabulares", "-6.0 dB  120.00 BPM"),
             ("hero", "Hero", "18 · Light", "Batería 1"),
             ("display", "Display", "30 · ExtraLight", "128.00"),
             ("placeholder", "Placeholder", "12 · Regular · tinta tenue", "Buscar…")]
    H = 28 + 10 * 44
    T("Heading", "Type · Barlow Semi Condensed", "title", INK, 0, 0)
    for i, (role, name, spec, sample) in enumerate(roles):
        y = 28 + i * 44
        T(f"{name} / Name", "type." + role, "label", INK2, 0, y + 10)
        T(f"{name} / Sample", sample, role, INK3 if role == "placeholder" else INK, 160, y + (0 if role == "display" else 8))
        T(f"{name} / Spec", spec, "label", INK3, 560, y + 10)
elif board == "spacing":
    sp = [("1", 4), ("2", 8), ("3", 12), ("4", 16), ("6", 24), ("8", 32), ("half", 2), ("inset", 6), ("pad", 10), ("row_dense", 20), ("row", 24)]
    H = 28 + 70
    T("Heading", "Spacing · 4-px grid", "title", INK, 0, 0)
    for i, (k, v) in enumerate(sp):
        x = i * 132
        R(f"space.{k} / Bar", x, 28 + 32 - v, v, v, fill=ACC)
        T(f"space.{k} / Name", f"space.{k}", "label", INK, x, 66)
        T(f"space.{k} / Value", f"{v} px", "value", INK2, x + 84, 66)
elif board == "radius":
    rd = [("none", 0), ("1", 1), ("pill", 2), ("toolbar", 3), ("control", 4), ("menu", 6), ("dialog", 8), ("round", 999)]
    H = 28 + 84
    T("Heading", "Radius", "title", INK, 0, 0)
    for i, (k, v) in enumerate(rd):
        x = i * 150
        R(f"radius.{k} / Sample", x, 28, 48, 48, r=min(v, 24), fill=PANEL, stroke=EDGE)
        T(f"radius.{k} / Name", f"radius.{k}", "label", INK, x, 82)
        T(f"radius.{k} / Value", f"{v} px", "value", INK2, x + 90, 82)
elif board == "stroke":
    st = [("hairline", 1), ("focus", 1), ("chevron", 1.25), ("lamp_off", 1.5), ("check", 1.6), ("focus_strong", 2), ("knob_ring", 2), ("knob_pointer", 2)]
    H = 28 + 60
    T("Heading", "Stroke", "title", INK, 0, 0)
    for i, (k, v) in enumerate(st):
        x = i * 150
        R(f"stroke.{k} / Sample", x, 40, 120, v, fill=INK)
        T(f"stroke.{k} / Name", f"stroke.{k}", "label", INK, x, 58)
        T(f"stroke.{k} / Value", f"{v} px", "value", INK2, x + 90, 58)
elif board == "shadow":
    sh = [("menu", 0, 6, 18, 0, "#00000080"), ("dialog", 0, 14, 44, 0, "#0000008C"), ("button", 0, 1, 0, 0, "#00000059"),
          ("knob_cap", 0, 1.5, 1, 1, B["depth.drop"]), ("fader_cap", 0, 2, 1, 1, "#00000047"), ("slider_cap", 0, 1, 0, 0, "#00000073")]
    H = 28 + 120
    T("Heading", "Shadow", "title", INK, 0, 0)
    for i, (k, ox, oy, bl, spr, c) in enumerate(sh):
        x = i * 200
        R(f"shadow.{k} / Sample", x, 36, 120, 48, r=4, fill=B["surface.raised"] if "surface.raised" in B else PANEL, shadow=[ox, oy, bl, spr, c])
        T(f"shadow.{k} / Name", f"shadow.{k}", "label", INK, x, 100)
        T(f"shadow.{k} / Value", f"{ox} {oy} {bl} {spr} {c}", "value", INK2, x, 116, 10)
first, count = int(sys.argv[2]), int(sys.argv[3])
items = I[first:first + count]
name = {"type": "Type", "spacing": "Spacing", "radius": "Radius", "stroke": "Stroke", "shadow": "Shadow"}[board]
js = f"const NAME = {json.dumps('Scale / ' + name)};\nconst W = {W};\nconst H = {H};\nconst ITEMS = {json.dumps(items, ensure_ascii=False)};\n" + open(os.path.join(HERE, "draw_tpl.js"), encoding="utf-8").read()
open(os.path.join(HERE, "out2.js"), "w", encoding="utf-8").write(js)
print(name, len(I), "items; slice", first, "..", first + len(items) - 1)
