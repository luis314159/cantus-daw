"""Resolve Cantus kit tokens for Slate Lapis Calm / Night (Intense) / Paper from the Rust
source (read-only), and derive the state colours the components use. Writes tokens.json."""
import json, re, sys, colorsys

SRC = "F:/projects/daw-r47/integration/crates/cantus-ui/src/"

def read(p):
    return open(SRC + p, encoding="utf-8").read()

CONSTS = {
    "NIGHT_LAPIS": (0x7e, 0xa2, 0xf6, 255), "NIGHT_LAPIS_BRIGHT": (0xa5, 0xbe, 0xf9, 255),
    "NIGHT_GOLD": (0xe2, 0xb8, 0x5a, 255), "NIGHT_GOLD_SOFT": (0xc9, 0xa5, 0x5a, 255),
    "PAPER_LAPIS": (0x24, 0x43, 0xa8, 255), "PAPER_LAPIS_BRIGHT": (0x47, 0x61, 0xb6, 255),
    "PAPER_GOLD": (0x9a, 0x6e, 0x1c, 255), "PAPER_GOLD_INK": (0x6e, 0x50, 0x08, 255),
    "PAPER_GOLD_INK_SOFT": (0x72, 0x53, 0x04, 255),
}
NUMS = {"NIGHT_VEIL": 32, "NIGHT_TINT": 46, "PAPER_TINT": 26}

def parse_expr(e):
    e = e.strip().rstrip(",").strip()
    m = re.match(r"hex\(0x([0-9a-fA-F]{6})\)", e)
    if m:
        v = int(m.group(1), 16); return ((v >> 16) & 255, (v >> 8) & 255, v & 255, 255)
    m = re.match(r"alpha\(0x([0-9a-fA-F]{6}),\s*(\w+)\)", e)
    if m:
        v = int(m.group(1), 16); a = m.group(2)
        a = NUMS[a] if a in NUMS else int(a)
        return ((v >> 16) & 255, (v >> 8) & 255, v & 255, a)
    m = re.match(r"Color32::from_rgba_(?:un)?(?:multiplied|premultiplied)(?:_const)?\(([^)]*)\)", e)
    if m:
        parts = [int(x.strip(), 0) for x in m.group(1).split(",")]
        return tuple(parts)
    if e == "Color32::TRANSPARENT":
        return (0, 0, 0, 0)
    if e in CONSTS:
        return CONSTS[e]
    return None

def fn_body(text, name):
    i = text.index(f"fn {name}() -> Tokens {{")
    j = text.index("Tokens {", i + 10) + len("Tokens {")
    depth, k = 1, j
    while depth:
        if text[k] == "{": depth += 1
        elif text[k] == "}": depth -= 1
        k += 1
    return text[j:k - 1]

def tokens_of(file, name, base=None):
    body = fn_body(read(file), name)
    out = dict(base or {})
    for line in body.splitlines():
        line = line.split("//")[0].strip()
        m = re.match(r"(\w+):\s*(.+)", line)
        if not m: continue
        f, e = m.groups()
        if f in ("dark", "radius", "round", "depth", "density", "text_scale", "generation", "system"):
            out["_" + f] = e.rstrip(",")
            continue
        c = parse_expr(e)
        if c is None:
            print("unparsed", name, f, e, file=sys.stderr); continue
        out[f] = c
    return out

slate_night = tokens_of("theme_slate.rs", "slate_night_tokens")
slate_paper = tokens_of("theme_slate.rs", "slate_paper_tokens")
lapis_night = tokens_of("theme_slate_lapis.rs", "slate_lapis_night_tokens", slate_night)
lapis_paper = tokens_of("theme_slate_lapis.rs", "slate_lapis_paper_tokens", slate_paper)
calm = tokens_of("theme_slate_lapis_calm.rs", "slate_lapis_calm_tokens", lapis_night)

# field -> key from tokens.rs macro
keys = {}
for m in re.finditer(r"^\s+(\w+) (\w+) \"([a-z_.]+)\",", read("kit/tokens.rs"), re.M):
    keys[m.group(2)] = m.group(3)

def mix(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3)) + (255,)

def opaque(c): return c[:3] + (255,)

def lum(c):
    def ch(v):
        v /= 255
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = (ch(x) for x in c[:3])
    return 0.2126 * r + 0.7152 * g + 0.0722 * b

def contrast(a, b):
    la, lb = lum(a), lum(b)
    return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)

def shade(c, dl):
    h, l, s = colorsys.rgb_to_hls(*(x / 255 for x in c[:3]))
    l = min(1, max(0, l + dl))
    r, g, b = colorsys.hls_to_rgb(h, l, s)
    return (round(r * 255), round(g * 255), round(b * 255), c[3])

def ensure(fg, bg, need):
    if contrast(fg, bg) >= need: return fg
    h, l, s = colorsys.rgb_to_hls(*(x / 255 for x in fg[:3]))
    up = lum(fg) >= lum(bg)
    for direction in (up, not up):
        ll = l
        for _ in range(101):
            ll = min(1, max(0, ll + (0.01 if direction else -0.01)))
            r, g, b = colorsys.hls_to_rgb(h, ll, s)
            c = (round(r * 255), round(g * 255), round(b * 255), 255)
            if contrast(c, bg) >= need: return c
    return fg

def derived(t):
    d = {}
    well, text, sec, ph = t["well"], t["text"], t["text_dim"], t["placeholder"]
    edge = opaque(t["inner_shadow"])
    hi = t["highlight"]
    d["control.well.hover"] = mix(well, text, 0.04)
    d["control.well.pressed"] = edge
    d["control.well.on"] = mix(well, hi, 0.20)
    d["control.edge"] = edge
    d["control.lip"] = opaque(t["lip"])
    d["control.ink.rest"] = sec
    d["control.ink.on"] = hi
    d["control.ink.dim"] = mix(sec, ph, 0.5)
    d["control.ink.soft"] = ensure(ph, well, 4.5)
    # segmented
    chosen = t["menu"]
    if contrast(chosen, well) < 2.0:
        h, l, s = colorsys.rgb_to_hls(*(x / 255 for x in chosen[:3]))
        up = lum(chosen) >= lum(well)
        c = chosen
        for _ in range(100):
            l = min(1, max(0, l + (0.01 if up else -0.01)))
            r, g, b = colorsys.hls_to_rgb(h, l, s)
            c = (round(r * 255), round(g * 255), round(b * 255), 255)
            if contrast(c, well) >= 2.0: break
        chosen = c
    d["segment.chosen"] = chosen
    d["segment.chosen_line"] = mix(chosen, text, 0.16)
    d["segment.divider"] = mix(well, ph, 0.35)
    # toolbar keys (clips_chrome Room)
    d["toolbar.well_hi"] = mix(well, t["toolbar"], 0.5)
    d["toolbar.key_on"] = mix(t["toolbar"], t["selection"], 0.24)
    d["toolbar.key_hover"] = mix(t["toolbar"], text, 0.07)
    d["toolbar.led_off"] = mix(sec, ph, 0.5)
    # dialog buttons
    f = t["focus"]
    d["button.primary.rest"] = f
    d["button.primary.hover"] = mix(f, t["light"], 0.12)
    d["button.primary.pressed"] = mix(f, t["dark_shade"], 0.18)
    d["button.secondary.rest"] = mix(t["menu"], text, 0.08)
    d["button.secondary.hover"] = mix(t["menu"], text, 0.14)
    d["button.disabled"] = mix(t["toolbar"], well, 0.6)
    # menu
    d["menu.edge"] = mix(t["menu"], text, 0.09)
    d["menu.row_hover"] = mix(t["menu"], f, 0.24)
    d["menu.separator"] = mix(t["menu"], t["disabled"], 0.5)
    d["menu.radio_off"] = mix(t["menu"], ph, 0.6)
    # tabs
    d["tab.hover"] = mix(t["toolbar"], t["menu"], 0.7)
    # knob (device, slate)
    d["knob.groove"] = well if t["_dark"] == "true" else mix(well, edge, 0.55)
    d["knob.arc.rest"] = mix(sec, ph, 0.25)
    d["knob.arc.hover"] = mix(sec, text, 0.6)
    d["knob.skirt_top"] = mix(t["cap_hi"], mix(t["cap_hi"], t["light"], 0.18), 0.35)
    d["knob.crescent"] = mix(t["cap_hi"], t["light"], 0.18) if t["_dark"] == "true" else t["light"]
    d["knob.disabled_face"] = mix(t["toolbar"], well, 0.6)
    # mixer
    d["fader.groove"] = mix(mix(well, t["edge"], 0.55), t["edge"], 0.15)
    d["fader.cap_body_top"] = mix(edge, t["fcap_mid"], 0.46)
    d["fader.cap_body_mid"] = mix(edge, t["fcap_lo"], 0.34)
    d["fader.cap_body_foot"] = mix(edge, t["fcap_lo"], 0.22)
    d["fader.catch"] = mix(t["fcap_hi"], t["light"], 0.6)
    d["fader.tick"] = mix(mix(ph, t["panel"], 0.5), t["panel"], 0.25)
    ink4 = mix(ph, t["panel"], 0.5)
    d["meter.groove"] = mix(mix(well, ink4, 0.22), t["edge"], 0.45)
    d["meter.bar_off"] = mix(well, ink4, 0.22)
    d["meter.mid_zone"] = mix(t["meter_low"], t["meter_high"], 0.5)
    # insert slot (chip on surface.tile)
    tile = t["panel_raised"]
    d["slot.face.rest"] = tile
    d["slot.face.hover"] = shade(tile, 0.05)
    d["slot.silhouette"] = shade(tile, -0.18)
    d["slot.face_top"] = shade(tile, 0.035)
    d["slot.face_foot"] = shade(tile, -0.03)
    d["slot.mix_socket"] = mix(tile, well, 0.55)
    d["slot.mix_cap"] = mix(t["cap_lo"], t["cap_hi"], 0.35)
    d["slot.mix_cap_inner"] = mix(t["cap_lo"], t["cap_hi"], 0.6)
    d["panel.recess"] = shade(t["panel"], -0.03)
    d["panel.divider"] = shade(t["panel"], -0.15)
    d["panel.grow_hover"] = shade(t["panel"], -0.015)
    d["card.edge"] = mix(t["menu"], text, 0.09)
    return d

def hexs(c):
    s = "#%02X%02X%02X" % c[:3]
    if len(c) > 3 and c[3] != 255:
        s += "%02X" % c[3]
    return s

out = {}
for name, t in (("Slate Lapis Calm", calm), ("Slate Lapis Intense", lapis_night), ("Slate Lapis Paper", lapis_paper)):
    base = {keys[f]: hexs(c) for f, c in t.items() if not f.startswith("_") and f in keys}
    der = {k: hexs(c) for k, c in derived(t).items()}
    out[name] = {"base": base, "derived": der, "meta": {k[1:]: v for k, v in t.items() if k.startswith("_")}}
missing = [f for f in keys if f not in calm]
print("missing", missing, file=sys.stderr)
json.dump(out, open(sys.argv[1], "w"), indent=1)
print(len(out["Slate Lapis Calm"]["base"]), len(out["Slate Lapis Calm"]["derived"]))
