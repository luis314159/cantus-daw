"""The desk's «Calma» tokens (audit K1, K2, K4, K6), per look, from the mock-up's own formulas
(desk-audit/scripts/knobdraw.py). desk_tokens.py json | js <first> <count> <look>"""
import sys, os, json, colorsys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import notes as N  # mix, contrast, hexc
import oklab as K

BASE = {  # knobdraw.THEMES (strip = mixer.strip, panel = surface.panel)
    "calm": dict(strip="#2E3847", panel="#1E2736", well="#181E29", inner="#111722", text="#E3E8ED", dim="#BBBFC8",
                 accent="#7EA2F6", auto="#B48DF4", disabled="#758197", light="#FFFFFF", dark=True),
    "night": dict(strip="#1E356A", panel="#112452", well="#061332", inner="#010818", text="#E3E8ED", dim="#B6C0CF",
                  accent="#7EA2F6", auto="#B48DF4", disabled="#5F7FCA", light="#FFFFFF", dark=True),
    "paper": dict(strip="#DBE2F7", panel="#EDF1FC", well="#C8D1EF", inner="#A9B7E6", text="#17202A", dim="#36424F",
                  accent="#2443A8", auto="#6C3DCE", disabled="#647DD2", light="#FFFFFF", dark=False),
}
SETS = {"calm": ("Slate Lapis Calm", "Look/Slate Lapis Calm"), "night": ("Slate Lapis Intense", "Look/Slate Lapis Intense"),
        "paper": ("Slate Lapis Paper", "Look/Slate Lapis Paper")}


# The kit's ambers (owner 2026-12-10): fixed colours, because any mix of amber into the slate cancels toward
# grey. The rule (amber_rule.py): the mean OKLab lightness and chroma of the cool families' colour for the same
# part, in amber's own hue; Night takes Calm's chroma, for its navy inflates the cool families' own. A selected
# kit body takes the selected cool bodies' lightness and keeps the amber: the blue is left to the outline.
AMBER = {
    "calm": dict(t10="#4D422E", t18="#594B33", t26="#645437", t10_sel="#5F533F", t18_sel="#695B42", top="#655330", foot="#55452A", sub="#493C25",
                 top18="#735D35", foot18="#62502F", sub18="#56472A", beat=(0.448, 0.031)),
    "night": dict(t10="#4D422E", t18="#584B33", t26="#645437", t10_sel="#5F543F", t18_sel="#695B42", top="#655230", foot="#544529", sub="#493C25",
                  top18="#735D35", foot18="#62502F", sub18="#56462A", beat=(0.448, 0.031)),
    "paper": dict(t10="#E6D4BF", t18="#DCC6AA", t26="#D5BA98", top="#D4B896", foot="#D2B794", sub="#E5D4C0",
                  top18="#CCAB82", foot18="#CCAE88", sub18="#DDC7AD", beat=(0.818, 0.025)),
}


def warm(hue):
    """A hue of 0-70 degrees (red, orange, amber, yellow): the family takes the fixed ambers."""
    r, g, b = (int(hue[i:i + 2], 16) / 255 for i in (1, 3, 5))
    h, _, sat = colorsys.rgb_to_hls(r, g, b)
    return h * 360 <= 70 and sat > 0.1


def ensure(c, on, target, toward):
    for i in range(101):
        x = N.mix(c, toward, i / 100)
        if N.contrast(x, on) >= target:
            return x
    return toward


def values(look):
    t = BASE[look]
    dark = t["dark"]
    m = N.mix
    v = {}
    plate = m(t["strip"], t["well"], 0.40 if dark else 0.55)
    v["desk.plate"] = plate
    v["desk.socket"] = m(plate, t["inner"], 0.65)
    v["desk.socket_disabled"] = m(plate, t["inner"], 0.30)
    v["desk.socket_lip"] = m(plate, t["light"], 0.10 if dark else 0.50)
    v["desk.track_hover"] = m(v["desk.socket"], t["dim"], 0.45)
    if dark:
        top, bot = m(t["strip"], t["light"], 0.13), m(t["strip"], t["inner"], 0.30)
    else:
        top, bot = "#FFFFFF", m(t["strip"], t["inner"], 0.12)
    body = m(top, bot, 0.5)
    v["desk.knob.top"], v["desk.knob.foot"], v["desk.knob.body"] = top, bot, body
    v["desk.knob.top_hover"] = m(top, t["light"], 0.06)
    v["desk.knob.foot_hover"] = m(bot, t["light"], 0.06)
    v["desk.knob.body_disabled"] = m(t["strip"], plate, 0.5)
    edge = t["inner"] if dark else m(t["inner"], t["text"], 0.30)
    v["desk.knob.edge"] = edge
    v["desk.knob.edge_disabled"] = m(edge, plate, 0.5)
    v["desk.knob.shadow"] = t["inner"]
    v["desk.pointer.rest"] = ensure(m(body, t["text"], 0.45), body, 3.0, t["text"])
    v["desk.pointer.disabled"] = ensure(t["disabled"], v["desk.knob.body_disabled"], 3.0, t["text"])
    v["desk.pointer.auto"] = ensure(t["auto"], body, 3.0, t["light"] if dark else t["text"])
    v["desk.arc"] = ensure(t["accent"], plate, 3.0, t["light"] if dark else t["text"])
    v["desk.arc_auto"] = ensure(t["auto"], plate, 3.0, t["light"] if dark else t["text"])
    # the plain Mini knob (K4), on the rack's panel and on a strip
    for key, bg in (("panel", t["panel"]), ("strip", t["strip"])):
        if dark:
            mt, mb = m(bg, t["light"], 0.10), m(bg, t["inner"], 0.45)
        else:
            mt, mb = "#FFFFFF", m(bg, t["inner"], 0.15)
        v[f"desk.mini.{key}.top"], v[f"desk.mini.{key}.foot"] = mt, mb
        v[f"desk.mini.{key}.body"] = m(mt, mb, 0.5)
        v[f"desk.mini.{key}.arc_hover"] = ensure(m(t["dim"], bg, 0.25), bg, 3.0, t["light"] if dark else t["text"])
        v[f"desk.mini.{key}.disabled"] = m(bg, t["inner"], 0.15)
    v["desk.mini.edge"] = t["inner"] if dark else m(t["inner"], t["text"], 0.3)
    # the rack (R2, R3, R5): number field, name keys and beat tints per family, on the panel
    import json as _j
    D = _j.load(open(os.path.join(HERE, "tokens.bak.json")))[SETS[look][0]]
    T = {**D["base"], **D["derived"]}
    row = t["panel"]
    v["desk.rack.number"] = m(row, t["well"], 0.45)
    v["desk.rack.number_ink"] = ensure(t["dim"], v["desk.rack.number"], 4.5, t["text"])
    LIT = T["steps.odd_lit"][:7] if dark else "#455FB6"  # Paper's desk.rack.step.lit (RA4, below)
    for f in ("dynamics", "modulation", "tone", "space", "source", "output"):
        hue = T["hue." + f][:7]
        w = warm(hue)
        top = AMBER[look]["top"] if w else m(row, hue, 0.34)
        v[f"desk.rack.key.{f}.top"] = top
        v[f"desk.rack.key.{f}.foot"] = AMBER[look]["foot"] if w else (m(row, hue, 0.24) if dark else m(top, t["inner"], 0.35))
        v[f"desk.rack.key.{f}.ink"] = ensure(t["text"], top, 4.5, t["light"] if dark else "#000000")
        v[f"desk.rack.beat.{f}"] = ensure(m(T["steps.odd"][:7], hue, 0.16 if dark else 0.12), T["steps.odd_lit"][:7], 3.0,
                                          t["inner"] if dark else "#FFFFFF")  # a lit step stays 3:1 on it
        if w:  # the kit's tinted steps: the cool ones' lightness, three quarters of the pads' keys' chroma
            L, C = AMBER[look]["beat"]
            while True:
                beat = K.fit(L, C, K.lch(hue)[2])
                if min(N.contrast(T["steps.odd_lit"][:7], beat), N.contrast(LIT, beat)) >= 3.0:
                    break
                L += -0.002 if dark else 0.002
            v[f"desk.rack.beat.{f}"] = beat
        # M1: the strip body tinted toward its track's hue (10 %, Paper 8 %; and 18 %)
        v[f"desk.strip.{f}.t10"] = m(t["strip"], hue, 0.10 if dark else 0.08)
        v[f"desk.strip.{f}.t18"] = m(t["strip"], hue, 0.18)
        if w:
            v[f"desk.strip.{f}.t10"], v[f"desk.strip.{f}.t18"] = AMBER[look]["t10"], AMBER[look]["t18"]
    # the secondary ink lifted until it reads 4.5:1 on every 18 % body (audit M1: ensure_contrast)
    ink = t["dim"]
    for f in ("dynamics", "modulation", "tone", "space", "source", "output"):
        ink = ensure(ink, v[f"desk.strip.{f}.t18"], 4.5, t["light"] if dark else t["text"])
    v["desk.strip.ink_t18"] = ink
    # the arrangement's clips (A3 + A5): body, name strip, its ink, notes at 3:1 on the body, seams
    lane = T["surface.ink"][:7]
    white, black = "#FFFFFF", "#000000"

    def ink_on(bg):
        x = ensure(t["text"], bg, 4.5, t["light"] if dark else black)
        return x if N.contrast(x, bg) >= 4.5 else ensure(t["text"] if not dark else "#121723", bg, 4.5, black)

    for f in ("dynamics", "modulation", "tone", "space", "source", "output"):
        hue = T["hue." + f][:7]
        body = m(lane, hue, 0.30 if dark else 0.14)
        name = m(lane, hue, 0.50 if dark else 0.30)
        v[f"desk.clip.{f}.body"] = body
        v[f"desk.clip.{f}.name"] = name
        v[f"desk.clip.{f}.ink"] = ink_on(name)
        v[f"desk.clip.{f}.note"] = ensure(m(hue, white, 0.35) if dark else hue, body, 3.0, white if dark else black)
        v[f"desk.clip.{f}.seam"] = m(body, t["text"], 0.20)
    # A2: a kit keeps one hue and steps its lightness by about 8 %
    kb = v["desk.clip.dynamics.body"]
    v["desk.clip.dynamics.body_up"] = m(kb, white, 0.08)
    v["desk.clip.dynamics.body_down"] = m(kb, black, 0.10 if dark else 0.06)
    # a muted clip: the hue goes, the content stays legible
    mb = m(lane, t["disabled"], 0.16 if dark else 0.10)
    v["desk.clip.muted.body"] = mb
    v["desk.clip.muted.name"] = m(lane, t["disabled"], 0.30 if dark else 0.22)
    v["desk.clip.muted.ink"] = ink_on(v["desk.clip.muted.name"])
    v["desk.clip.muted.note"] = ensure(t["disabled"], mb, 3.0, white if dark else black)
    # an automation clip: its filled curve
    ab = m(lane, t["auto"], 0.16 if dark else 0.10)
    v["desk.clip.auto.body"] = ab
    v["desk.clip.auto.fill"] = m(ab, t["auto"], 0.30)
    v["desk.clip.auto.line"] = ensure(t["auto"], ab, 3.0, white if dark else black)
    v["desk.clip.auto.ink"] = ink_on(ab)
    # R3's kit pads (the same hue at half the mix) and the selected key (raised 8 % lighter)
    for f in ("dynamics", "modulation", "tone", "space", "source", "output"):
        hue = T["hue." + f][:7]
        sub = AMBER[look]["sub"] if warm(hue) else m(row, hue, 0.17)
        v[f"desk.rack.key.{f}.sub"] = sub
        v[f"desk.rack.key.{f}.sub_ink"] = ensure(t["text"], sub, 4.5, t["light"] if dark else black)
        lit = m(v[f"desk.rack.key.{f}.top"], white, 0.08)
        v[f"desk.rack.key.{f}.lit"] = lit
        v[f"desk.rack.key.{f}.lit_ink"] = ink_on(lit)
    # ---- v2 rack (desk-v2/ideas.md RA1–RA4, RB1)
    odd, lit0 = T["steps.odd"][:7], T["steps.odd_lit"][:7]
    v["desk.rack.tree"] = m(row, t["dim"], 0.45)
    for f in ("dynamics", "modulation", "tone", "space", "source", "output"):
        v[f"desk.rack.band.{f}"] = m(row, v[f"desk.rack.beat.{f}"], 0.45)
    if dark:
        slit, sedge = lit0, T["steps.even_lit"][:7]
    else:  # RA4: Paper's lit step toward the off step until about 3.8:1, with a darker top edge
        slit = lit0
        for i in range(60):
            c = m(lit0, odd, i / 100)
            if N.contrast(c, odd) < 3.8:
                break
            slit = c
        sedge = lit0
    v["desk.rack.step.lit"], v["desk.rack.step.edge"] = slit, sedge
    v["desk.rack.playing"] = m(row, t["accent"], 0.06)
    lane_bg = m(row, t["accent"], 0.07)
    v["desk.rack.lane"] = lane_bg
    v["desk.rack.lane_base"] = ensure(m(lane_bg, t["dim"], 0.35), lane_bg, 1.5, t["dim"])
    v["desk.rack.lane_low"] = ensure(m(slit, lane_bg, 0.35), lane_bg, 3.0, t["light"] if dark else black)
    v["desk.rack.hit_base"] = m(row, T["hue.dynamics"][:7], 0.18)
    # ---- v2 arrangement (ideas.md A2, A3, A5, A7, B1)
    for f in ("dynamics", "modulation", "tone", "space", "source", "output"):
        mb2 = m(v["desk.clip.muted.body"], v[f"desk.clip.{f}.body"], 0.30)
        v[f"desk.clip.{f}.muted_body"] = mb2
        v[f"desk.clip.{f}.muted_name"] = m(v["desk.clip.muted.name"], v[f"desk.clip.{f}.name"], 0.30)
        v[f"desk.clip.{f}.muted_note"] = ensure(v["desk.clip.muted.note"], mb2, 3.0, white if dark else black)
    v["desk.clip.auto.fill2"] = m(v["desk.clip.auto.body"], v["desk.clip.auto.line"], 0.20)
    v["desk.arr.beat"] = m(lane, T["lines.beat"][:7], 0.40)
    v["desk.arr.phrase"] = m(lane, white, 0.025) if dark else m(lane, "#1E2A55", 0.025)
    v["desk.arr.ghost"] = m(lane, T["lines.control_edge"][:7], 0.50)
    v["desk.arr.snap"] = m(lane, t["accent"], 0.60)
    FAMS = ("dynamics", "modulation", "tone", "space", "source", "output")
    for f in FAMS:  # the header under the hand when «Color de pista» is at 18 %
        hue = T["hue." + f][:7]
        v[f"desk.strip.{f}.t26"] = AMBER[look]["t26"] if warm(hue) else m(t["strip"], hue, 0.26)
    st = T["accent.selection_tint"]
    sa = int(st[7:9], 16) / 255
    rest = [v[f"desk.strip.{f}.{k}"] for f in FAMS for k in ("t10", "t18", "t26")]
    # selected: the body's own colour lifted, with no blue in it (the outline has it). On a dark look to the
    # lightness the blue tint gave; on Paper 0.05 lighter than at rest, so it parts from the hover, which is darker.
    for f in FAMS:
        for k in ("t10", "t18"):
            b = v[f"desk.strip.{f}.{k}"]
            L, C, hu = K.lch(b)
            own = K.fit(K.lch(m(b, st[:7], sa))[0] if dark else L + 0.05, C, hu)
            v[f"desk.strip.{f}.{k}_sel"] = AMBER[look].get(k + "_sel", own) if f == "dynamics" else own
    sel = [v[f"desk.strip.{f}.{k}_sel"] for f in FAMS for k in ("t10", "t18")]
    grounds = rest + sel + [T["mixer.strip"][:7], T["mixer.strip_selected"][:7]]
    up = white if dark else black

    def mark(c0, ink=None):
        """A mark's colour: the theme's own until it reads 3:1 on every ground (and its letter 4.5:1 on it)."""
        for i in range(101):
            c = m(c0, up, i / 100)
            if all(N.contrast(c, g) >= 3.0 for g in grounds) and (ink is None or N.contrast(ink, c) >= 4.5):
                break
        return c

    sink = T["accent.primary_ink"][:7]
    v["desk.meter.header"] = mark(T["meters.low"][:7])
    # the secondary ink on a selected strip or header, and on a hovered header at 18 %
    for name, gs in (("ink_sel", sel), ("ink_t26", [v[f"desk.strip.{f}.t26"] for f in FAMS])):
        ink = t["dim"]
        for g in gs:
            ink = ensure(ink, g, 4.5, t["light"] if dark else t["text"])
        v[f"desk.strip.{name}"] = ink
    # the rack's keys under «Color de pista» (to be confirmed): 10 % is today's; 18 % goes 8 points further; at 0 %
    # every key is plain, as light as a coloured one in the rack's own colour
    for f in FAMS:
        hue = T["hue." + f][:7]
        if warm(hue):
            a = AMBER[look]["top18"], AMBER[look]["foot18"], AMBER[look]["sub18"]
        else:
            top = m(row, hue, 0.42)
            a = top, m(row, hue, 0.32) if dark else m(top, t["inner"], 0.35), m(row, hue, 0.25)
        for part, c in zip(("top18", "foot18", "sub18"), a):
            v[f"desk.rack.key.{f}.{part}"] = c
    COOL = ("modulation", "tone", "space", "source")
    _, C, hu = K.lch(row)
    for part in ("top", "foot", "sub"):
        v[f"desk.rack.key.plain.{part}"] = K.fit(sum(K.lch(v[f"desk.rack.key.{f}.{part}"])[0] for f in COOL) / 4, C, hu)
    v["desk.badge.solo"] = mark(T["accent.led_on"][:7], sink)
    v["desk.badge.auto"] = mark(T["accent.automated"][:7], sink)
    v["desk.led.modulation"] = mark(T["hue.modulation"][:7])
    return v


def checks(look):
    """The ratios the audit names, measured on the token values."""
    t, v = BASE[look], values(look)
    c = N.contrast
    return {
        "pointer rest on body": c(v["desk.pointer.rest"], v["desk.knob.body"]),
        "pointer hover on body": c(t["text"], v["desk.knob.top_hover"]),
        "pointer auto on body": c(v["desk.pointer.auto"], v["desk.knob.body"]),
        "pointer disabled on body": c(v["desk.pointer.disabled"], v["desk.knob.body_disabled"]),
        "arc on plate": c(v["desk.arc"], v["desk.plate"]),
        "auto arc on plate": c(v["desk.arc_auto"], v["desk.plate"]),
        "mini pointer on body (panel)": c(t["text"], v["desk.mini.panel.body"]),
        "mini hover arc on panel": c(v["desk.mini.panel.arc_hover"], t["panel"]),
    }


if __name__ == "__main__":
    names = list(values("calm"))
    if sys.argv[1] == "json":
        p = os.path.join(HERE, "tokens.json")
        D = json.load(open(p))
        for k, (look, _) in SETS.items():
            D[look]["derived"].update(values(k))
        json.dump(D, open(p, "w"), indent=1)
        print(len(names), "desk tokens written")
        for k in SETS:
            print(k, {a: round(b, 2) for a, b in checks(k).items()})
    else:
        a, n, k = int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
        V = values(k)
        E = {SETS[k][1]: {nm: V[nm] for nm in names[a:a + n]}}
        js = ("const t0 = Date.now();\nconst E = " + json.dumps(E) + ";\n"
              "const cat = penpot.library.local.tokens; const out = [];\n"
              "for (const s of cat.sets) { const e = E[s.name]; if (!e) continue;\n"
              "  for (const k in e) { const n = 'color.' + k; const t = s.tokens.find(x => x.name === n);\n"
              "    if (!t) { s.addToken({ type: 'color', name: n, value: e[k] }); out.push('+'); }\n"
              "    else if (t.value !== e[k]) { t.value = e[k]; out.push('~'); } else out.push('='); } }\n"
              "return { done: out.join(''), ms: Date.now() - t0 };\n")
        open(os.path.join(HERE, "out_tok.js"), "w").write(js)
        print(len(names), "names; slice", a, a + n - 1, k)
