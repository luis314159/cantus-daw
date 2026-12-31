"""Generate the Penpot JS that builds Cantus's token catalog, library colours and typographies."""
import json

d = json.load(open("tokens.json"))

core = []  # (type, name, value)
def add(t, n, v): core.append((t, n, v))

for k, v in [("1", 4), ("2", 8), ("3", 12), ("4", 16), ("6", 24), ("8", 32),
             ("row", 24), ("row_dense", 20), ("half", 2), ("inset", 6), ("pad", 10)]:
    add("spacing", f"space.{k}", str(v))
for k, v in [("none", 0), ("1", 1), ("2", 2), ("3", 3), ("4", 4), ("6", 6), ("8", 8),
             ("control", 4), ("toolbar", 3), ("pill", 2), ("menu", 6), ("menu_row", 4),
             ("dialog", 8), ("focus", 6), ("tab", 6), ("slot", 3), ("round", 999)]:
    add("borderRadius", f"radius.{k}", str(v))
for k, v in [("hairline", 1), ("focus", 1), ("focus_strong", 2), ("chevron", 1.25),
             ("check", 1.6), ("lamp_off", 1.5), ("glyph", 1.2), ("knob_ring", 2), ("knob_pointer", 2),
             ("plus", 1.2)]:
    add("borderWidth", f"stroke.{k}", str(v))
for k, v in [("control", 24), ("control_toolbar", 20), ("key", 28), ("tool_key_w", 26),
             ("button", 28), ("button_compact", 24), ("menu_row", 24), ("menu_head", 24),
             ("tab", 24), ("slot", 22), ("slot_pitch", 24), ("toolbar", 28), ("panel_header", 28),
             ("knob_mini", 20), ("knob_s", 28), ("knob_m", 32), ("knob_ml", 42), ("knob_l", 52), ("knob_xl", 76),
             ("lamp", 8), ("led_dot", 5), ("insert_panel_w", 196), ("strip_wide", 60), ("strip_compact", 30)]:
    add("sizing", f"size.{k}", str(v))

add("fontFamilies", "font.family.ui", "Barlow Semi Condensed")
for k, v in [("micro", 9), ("label", 11), ("body", 12), ("title", 13), ("hero", 18), ("display", 30), ("unit", 10), ("scale", 9)]:
    add("fontSizes", f"font.size.{k}", str(v))
for k, v in [("extralight", 200), ("light", 300), ("regular", 400), ("medium", 500), ("semibold", 600)]:
    add("fontWeights", f"font.weight.{k}", str(v))
add("letterSpacing", "font.tracking.none", "0")
add("letterSpacing", "font.tracking.micro", "0.3")

# kit text roles (faces.rs, Barlow)
ROLES = [
    ("micro", "micro", "semibold", "micro", "uppercase"),
    ("label", "label", "regular", "none", "none"),
    ("body", "body", "regular", "none", "none"),
    ("control", "body", "medium", "none", "none"),
    ("title", "title", "medium", "none", "none"),
    ("section", "label", "semibold", "none", "none"),
    ("value", "body", "regular", "none", "none"),
    ("hero", "hero", "light", "none", "none"),
    ("display", "display", "extralight", "none", "none"),
    ("placeholder", "body", "regular", "none", "none"),
]
for name, size, weight, track, case in ROLES:
    add("typography", f"type.{name}", {
        "fontFamilies": "{font.family.ui}", "fontSizes": "{font.size.%s}" % size,
        "fontWeight": "{font.weight.%s}" % weight, "lineHeight": "1.2",
        "letterSpacing": "{font.tracking.%s}" % ("micro" if track == "micro" else "none"),
        "textCase": case, "textDecoration": "none"})

def look_tokens(theme):
    t = d[theme]
    out = []
    for k, v in t["base"].items():
        out.append(("color", "color." + k, v))
    for k, v in t["derived"].items():
        out.append(("color", "color." + k, v))
    dark = t["meta"]["dark"] == "true"
    menu_a = "80" if dark else "2E"   # 50 % / 18 %
    dlg_a = "8C" if dark else "33"
    out += [
        ("shadow", "shadow.menu", [{"color": "#000000" + menu_a, "inset": "false", "offsetX": "0", "offsetY": "6", "spread": "0", "blur": "18"}]),
        ("shadow", "shadow.card", [{"color": "#000000" + menu_a, "inset": "false", "offsetX": "0", "offsetY": "6", "spread": "0", "blur": "18"}]),
        ("shadow", "shadow.dialog", [{"color": "#000000" + dlg_a, "inset": "false", "offsetX": "0", "offsetY": "14", "spread": "0", "blur": "44"}]),
        ("shadow", "shadow.button", [{"color": "#00000059", "inset": "false", "offsetX": "0", "offsetY": "1", "spread": "0", "blur": "0"}]),
        ("shadow", "shadow.button_primary", [{"color": "#0000004D", "inset": "false", "offsetX": "0", "offsetY": "1", "spread": "0", "blur": "0"}]),
        ("shadow", "shadow.knob_cap", [{"color": t["base"]["depth.drop"], "inset": "false", "offsetX": "0", "offsetY": "1.5", "spread": "1", "blur": "1"}]),
        ("shadow", "shadow.fader_cap", [{"color": "#00000047", "inset": "false", "offsetX": "0", "offsetY": "2", "spread": "1", "blur": "1"}]),
        ("shadow", "shadow.slider_cap", [{"color": "#00000073", "inset": "false", "offsetX": "0", "offsetY": "1", "spread": "0", "blur": "0"}]),
    ]
    return out

SETS = [("Look/Slate Lapis Calm", "Slate Lapis Calm", "Slate Lapis"),
        ("Look/Slate Lapis Intense", "Slate Lapis Intense", "Lapis Night"),
        ("Look/Slate Lapis Paper", "Slate Lapis Paper", "Paper")]

payload = {
    "core": core,
    "looks": [{"set": s, "theme": th, "tokens": look_tokens(k)} for s, k, th in SETS],
    "libcolors": [(k, v) for k, v in d["Slate Lapis Calm"]["base"].items() if not (len(v) == 9 and v.endswith("00"))],
    "roles": ROLES,
}
js = "const P = " + json.dumps(payload) + ";\n" + open("tokens_build_tpl.js").read()
open("tokens_build.js", "w").write(js)
print(len(core), [len(l["tokens"]) for l in payload["looks"]], len(payload["libcolors"]))
