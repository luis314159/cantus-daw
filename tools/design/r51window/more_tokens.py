"""Derived tokens added after the first build: computes per-look values, updates tokens.json,
and writes upsert.js (adds or updates the tokens in each Look set)."""
import json, colorsys
d = json.load(open("tokens.json"))
def h2(c): c = c.lstrip('#'); return tuple(int(c[i:i + 2], 16) for i in (0, 2, 4))
def hx(t): return '#%02X%02X%02X' % t
def mix(a, b, t): a, b = h2(a), h2(b); return hx(tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3)))
def lum(c):
    def ch(v):
        v /= 255; return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = (ch(x) for x in h2(c)); return 0.2126 * r + 0.7152 * g + 0.0722 * b
def con(a, b):
    la, lb = lum(a), lum(b); return (max(la, lb) + .05) / (min(la, lb) + .05)
def ensure(fg, bg, need):
    if con(fg, bg) >= need: return fg
    h, l, s = colorsys.rgb_to_hls(*(x / 255 for x in h2(fg)))
    up = lum(fg) >= lum(bg)
    for dr in (up, not up):
        ll = l
        for _ in range(101):
            ll = min(1, max(0, ll + (0.01 if dr else -0.01)))
            c = hx(tuple(round(v * 255) for v in colorsys.hls_to_rgb(h, ll, s)))
            if con(c, bg) >= need: return c
    return fg
SETS = {'Slate Lapis Calm': 'Look/Slate Lapis Calm', 'Slate Lapis Intense': 'Look/Slate Lapis Intense', 'Slate Lapis Paper': 'Look/Slate Lapis Paper'}
E = {}
for name, t in d.items():
    b, dv = t['base'], t['derived']; dark = t['meta']['dark'] == 'true'
    o = lambda k: b[k][:7]
    ph = ensure(o('hue.tone'), o('knob.body'), 4.5)
    e = {
        'knob.rim_slate': o('depth.inner_shadow') if dark else mix(o('depth.inner_shadow'), o('text.placeholder'), 0.15),
        'knob.pointer_hover': ph,
        'knob.arc.hover': mix(o('text.secondary'), ph, 0.6),
        'field.hover': hx(tuple(round(v * 255) for v in colorsys.hls_to_rgb(*(lambda h, l, s: (h, min(1, l + 0.025), s))(*colorsys.rgb_to_hls(*(x / 255 for x in h2(o('surface.well')))))))),
        'unit.ink': ensure(o('text.placeholder'), o('device.card'), 4.5),
        'menu.shortcut_hover': ensure(o('text.secondary'), dv['menu.row_hover'], 4.5),
        'menu.disabled_row': ensure(o('text.disabled'), o('menu.face'), 2.6),
        'readout.clip_pill': mix(o('mixer.strip'), o('meters.clip'), 0.22),
    }
    dv.update(e); E[SETS[name]] = e
json.dump(d, open('tokens.json', 'w'), indent=1)
js = "const E = " + json.dumps(E) + """;
const cat = penpot.library.local.tokens; const out = [];
for (const s of cat.sets) { const e = E[s.name]; if (!e) continue;
  for (const k in e) { const n = 'color.' + k; const t = s.tokens.find(x => x.name === n);
    if (!t) { s.addToken({ type: 'color', name: n, value: e[k] }); out.push('+' + n); }
    else if (t.value !== e[k]) { t.value = e[k]; out.push('~' + n); } } }
return out.length;"""
open('upsert.js', 'w').write(js)
print(E)
