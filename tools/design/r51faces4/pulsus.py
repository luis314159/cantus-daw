"""Pulsus III (drum machine, Edit view, 1040 × 680) — round 51 faces, fourth batch (design only).

Its skin kept (kit/skin/instruments.rs PULSUS): a dark carbon case (light carbon on Paper), lamp
keys that glow 808 yellow with an orange second voice, the hit on a yellow vacuum-fluorescent
display (dark in every theme), soft rubber knobs, a screen-printed legend in condensed wide
capitals, screws, rules.

A «La caja» (pick): the pads as a bank of lamp keys (each its name, its rendered hit, its note
    and model; the one selected lit 808 yellow, the choke group's chip and links in the orange
    second voice, the empty places «+ Pad»); beside them the hit on the VFD — the rendered hit,
    its amplitude envelope (orange) and its pitch on a log-Hz axis (yellow), the readout of what
    the tail is tuned to — its handles on the display's rails (A, H and D on the time rails, P
    and T on the pitch rails), never on the curves; under both, the 808's front panel: one
    screen-printed legend, each section bracketed by its printed line, every control of the pad
    as a soft knob ≥ 44 px in two rows (Voice, Character; Envelope, Filter, Shape), the rest of
    the Edit view (Velocity, Choke and voices, Layers, Kit) under the fold as today.
B «Tira 808»: an 808's strip — one column per pad across the window (its lamp key at the foot,
    its Level, Tune and Decay knobs over it), the selected pad's hit as a slim VFD band on top.
"""
import math
import random

from common4 import frame, save, standard_sheets, data_open, data_close, tw
from svgkit import SANS, MONO, COND, mix, arc, ang, pt, well, screw  # noqa: F401

UNIT = "pulsus"
NAME_ES = "Pulsus (caja de ritmos)"
DIRS = {"A": "«El golpe al centro»", "B": "«Tira 808»"}
PICK = "A"
W, H = 1040, 680
HEAD, FOOT = 28, 24

THEMES = {
    "slate": dict(CASE="#25282c", SPECK="#3a3e44", PRINT="#e2e5e9", DIM="#b3b9c1", RULE="#9aa1aa",
                  KEY_T="#41454b", KEY_B="#2b2e33", KEY_EDGE="#0d0e10", KEY_INK="#f0f2f4", KEY_DIM="#bcc2ca",
                  SEL="#f2d21f", SEL_INK="#f6dc3c", CHOKE="#fab09c", WELL="#111316", WELL_EDGE="#000000",
                  VAL="#f1f3f5", UINK="#b0b7bf", BODY="#2e3136", RIM="#a9b0b9", CAP="#3a3e44", DOT="#f2d21f",
                  ARC="#f2d21f", TRACK="#4a4f56", SHADE=0.5, WAVE_PAD="#c7ccd3", SCREW="#8e959d", GLOW=0,
                  VFD="#0d0e08", VFD_EDGE="#000000", LENS_OFF="#5a5530", CHOKE_INK="#1d0d07"),
    "paper": dict(CASE="#dfe2e6", SPECK="#c4c9cf", PRINT="#202327", DIM="#4b5159", RULE="#5d636b",
                  KEY_T="#fbfbfc", KEY_B="#e6e9ec", KEY_EDGE="#8d939b", KEY_INK="#1b1e22", KEY_DIM="#4a5058",
                  SEL="#6b5d00", SEL_INK="#5e5200", CHOKE="#ad3510", WELL="#fbfbfc", WELL_EDGE="#9aa0a8",
                  VAL="#15181b", UINK="#4f555d", BODY="#f3f4f6", RIM="#5a6169", CAP="#e4e6e9", DOT="#6b5d00",
                  ARC="#8a7800", TRACK="#b9bec5", SHADE=0.16, WAVE_PAD="#3d434b", SCREW="#8e959d", GLOW=0,
                  VFD="#0d0e08", VFD_EDGE="#6d737b", LENS_OFF="#c9c3a0", CHOKE_INK="#ffffff"),
    "night": dict(CASE="#16181b", SPECK="#24272b", PRINT="#d3d8de", DIM="#a7aeb6", RULE="#858c95",
                  KEY_T="#30333a", KEY_B="#1e2125", KEY_EDGE="#000000", KEY_INK="#e6e9ec", KEY_DIM="#aeb4bc",
                  SEL="#f2d21f", SEL_INK="#f6dc3c", CHOKE="#fab09c", WELL="#0a0b0d", WELL_EDGE="#000000",
                  VAL="#e9ecef", UINK="#a7aeb6", BODY="#202327", RIM="#959ca5", CAP="#2c2f34", DOT="#f2d21f",
                  ARC="#f2d21f", TRACK="#3b4046", SHADE=0.6, WAVE_PAD="#b9bfc7", SCREW="#6f767e", GLOW=2.4,
                  VFD="#090a05", VFD_EDGE="#000000", LENS_OFF="#4a4628", CHOKE_INK="#1d0d07"),
}
# The VFD's inks, the same in every theme (the display stays dark): the pitch in the 808
# yellow, the envelope in the second voice, the hit in a neutral phosphor.
LIT, LIT_T, LIT_INK = "#f2d21f", "#f8e45a", "#1d1a05"  # the lit lamp key, the same in every theme
V_YEL, V_DIM, V_GRID, V_WAVE, V_ENV, V_INK = "#f5e04a", "#c2b347", "#38351a", "#d8d5bf", "#fab09c", "#f7ecb0"
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")

# ------------------------------------------------------------------ the kit (today's Studio kit)
# (name, note, model, choke) in the grid's places; None an empty place.
PADS = [
    [("Cowbell", "G#3", "808 cowbell", None), ("Claves", "D#5", "Wood", None), None, None],
    [("Mid tom", "B2", "Membrane", None), ("Crash", "C#3", "808 cymbal", None), ("High tom", "D3", "Membrane", None),
     ("Ride", "D#3", "Modal cymbal", None)],
    [("Closed hat", "F#2", "Hi-hat", "A"), ("Pedal hat", "G#2", "Hi-hat", "A"), ("Low tom", "A2", "Membrane", None),
     ("Open hat", "A#2", "Hi-hat", "A")],
    [("Kick", "C2", "Pulsus", None), ("Rim", "C#2", "Pulsus", None), ("Snare", "D2", "Modal", None),
     ("Clap", "D#2", "Clap", None)],
]
SELECTED = (3, 0)
# The kick's settings (today's): Tune 0 st, Decay 360 ms, Level 0 dB, Pan C; Pitch drop +15.5 st,
# Pitch fall 40 ms, Click 35 %, Start phase 0°, Tone 2.40 kHz; Attack 0, Hold 0, Curve 0; the
# filter off; Shape Soft, Transient 0, Sustain 0, Drive 20 %.
KICK = dict(tune=0.0, decay=0.36, drop=15.5, fall=0.040, click=0.35, attack=0.0, hold=0.0, curve=0.0)
KICK_F1 = 43.65  # cantus_dsp::pulsus::KICK_F1_HZ: Tune 0 is F1


def lin(v, lo, hi):
    return (v - lo) / (hi - lo)


def lg(v, lo, hi):
    return math.log(v / lo) / math.log(hi / lo)


# (turn, default's turn) of each control at today's values: PadField::info for the kick
TURN = dict(
    tune=(lin(0, -24, 24),) * 2, decay=(lg(0.36, 0.02, 4.0),) * 2, level=(lin(0, -24, 12),) * 2,
    pan=(0.5, 0.5), drop=(lin(15.5, 0, 48),) * 2, fall=(lg(0.04, 0.005, 0.4),) * 2, click=(0.35, 0.35),
    phase=(0.0, 0.0), tone=(lg(2400, 300, 8000), lg(1800, 300, 8000)), attack=(0.0, 0.0), hold=(0.0, 0.0),
    curve=(0.5, 0.5), cutoff=(lg(1000, 20, 20000),) * 2, res=(0.1, 0.1), fenv=(0.5, 0.5), trans=(0.5, 0.5),
    sus=(0.5, 0.5), drive=(0.2, 0.2))


def pitch_at(t, k=KICK):
    """pulsus_editor_display::pitch_at, the kick of model 3: base · 2^(drop · fall(t) / 12)."""
    fall = 10 ** (-3 * t / max(0.0005, k["fall"]))
    return KICK_F1 * 2 ** (k["tune"] / 12) * 2 ** (k["drop"] * fall / 12)


def env_at(t, k=KICK):
    """pulsus_editor_display::env_at: attack, hold, then the decay with its curve."""
    a, h = k["attack"], k["hold"]
    if t < a:
        return t / max(a, 1e-6)
    if t < a + h:
        return 1.0
    d = (t - a - h) / max(0.001, k["decay"])
    e = 10 ** (-3 * d)
    c = k["curve"]
    if c > 0:
        return (1 - c) * e + c * max(0.0, 1 - d)
    if c < 0:
        return (1 + c) * e - c * e ** 3
    return e


SPAN = min(4.0, max(0.15, KICK["decay"] * 1.15 + KICK["attack"] + KICK["hold"]))  # display::span


def hit_line(n):
    """The kick's hit at n points over the span: the sine at the falling pitch times the envelope,
    and the click (35 %: a short bright burst, 8 ms)."""
    out, ph = [], 0.0
    dt = SPAN / n
    rnd = random.Random(3)
    for i in range(n):
        t = i * dt
        ph += 2 * math.pi * pitch_at(t) * dt
        v = math.sin(ph) * env_at(t)
        v += KICK["click"] * 0.6 * 10 ** (-3 * t / 0.008) * rnd.uniform(-1, 1)
        out.append(v)
    return out


# ------------------------------------------------------------------ parts
def case(s):
    """Carbon (Material::Carbon): a woven speckle on the case, screws in its corners."""
    g = s.grain(CASE, SPECK, n=900, size=64, seed=4, rmax=0.8, op=0.45)
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=g)
    tw_ = s.uid("cw")
    s.defs.append(f'<pattern id="{tw_}" width="8" height="8" patternUnits="userSpaceOnUse">'
                  f'<path d="M0,8 L8,0" stroke="{SPECK}" stroke-width="1.2" opacity="0.35"/></pattern>')
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=f"url(#{tw_})")
    for sx, sy in ((10, HEAD + 9), (W - 10, HEAD + 9), (10, H - FOOT - 9), (W - 10, H - FOOT - 9)):
        screw(s, sx, sy, 3.6, SCREW)


def legend(s, x, y, w, title, size=11.5):
    """The 808's printed bracket: the section's name in condensed wide capitals, a rule to the
    section's end, short down-ticks at both ends."""
    s.text(x, y + 4, title, size, PRINT, COND, 600, track=0.2, upper=True)
    tx = x + tw(title.upper(), size, COND, 600, 0.2) + 10
    s.line(tx, y, x + w, y, RULE, 1.3)
    s.line(x + w, y, x + w, y + 8, RULE, 1.3)
    s.line(x - 6, y, x - 6, y + 8, RULE, 1.3)
    s.line(x - 6, y, x - 2, y, RULE, 1.3)


def soft(s, cx, cy, r, v, default=0.0, live=True):
    """KnobShape::Soft: a matte rubber body with a satin rim that stands off the carbon, a soft
    cap, the pointer a lit 808-yellow dot; the value an arc from its default."""
    s.path(arc(cx, cy, r + 4, ang(0), ang(1)), stroke=TRACK, sw=2.6, extra=' stroke-linecap="round"')
    if 0.01 < default < 0.99:
        x0, y0 = pt(cx, cy, r + 7, ang(default))
        x1, y1 = pt(cx, cy, r + 11, ang(default))
        s.line(x0, y0, x1, y1, DIM if live else mix(DIM, CASE, 0.35), 1.6)
    if abs(v - default) > 1e-3 and live:
        s.path(arc(cx, cy, r + 4, ang(min(v, default)), ang(max(v, default))), stroke=ARC, sw=2.6,
               extra=' stroke-linecap="round"')
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.5, filt=s.shadow(2.2, 2.4, 0.5))
    off = 0.2 if THEME == "paper" else 0.35
    body = BODY if live else mix(BODY, CASE, off)
    rim = RIM if live else mix(RIM, CASE, off)
    cap = CAP if live else mix(CAP, CASE, off)
    s.circle(cx, cy, r, fill=s.rad([(0, mix(body, "#ffffff", 0.14)), (0.7, body), (1, mix(body, "#000000", 0.25))],
                                   cx=0.42, cy=0.32, r=0.75))
    s.circle(cx, cy, r - 0.8, fill="none", stroke=rim, sw=1.6)
    s.circle(cx, cy, r * 0.70, fill=s.rad([(0, mix(cap, "#ffffff", 0.12)), (1, cap)], cx=0.4, cy=0.3, r=0.8))
    px, py = pt(cx, cy, r * 0.52, ang(v))
    s.circle(px, py, 2.8, fill=DOT if live else UINK)


def vwell(s, cx, y, w, value, unit, h=20, size=12.5, live=True):
    well(s, cx - w / 2, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    ink, uink = (VAL, UINK) if live else (UINK, UINK)
    if unit:
        vw = tw(value, size, MONO, 500)
        uw = tw(unit, 11, SANS, 500)
        x0 = cx - (vw + 4 + uw) / 2
        s.text(x0, y + h / 2 + 4.4, value, size, ink, MONO, 500)
        s.text(x0 + vw + 4, y + h / 2 + 4.4, unit, 11, uink, SANS, 500)
    else:
        s.text(cx, y + h / 2 + 4.4, value, size, ink, MONO, 500, "middle")


def cell(s, cx, top, label, v, value, unit, r=22, default=0.0, live=True, well_w=70):
    """A legend cell: the printed name, the soft knob, the value in its well."""
    s.text(cx, top + 10, label, 11.5, PRINT if live else DIM, COND, 600, "middle", track=0.1, upper=True)
    ky = top + 22 + r
    soft(s, cx, ky, r, v, default, live)
    vwell(s, cx, ky + r + 10, well_w, value, unit, live=live)


def stepper(s, x, y, w, value, h=24, menu=True):
    """A choice stepped with ‹ › (today's), its menu in the well."""
    well(s, x, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    for cx, d in ((x + 10, -1), (x + w - 10, 1)):
        s.poly([(cx - 2.5 * d, y + h / 2 - 5), (cx + 2.5 * d, y + h / 2), (cx - 2.5 * d, y + h / 2 + 5)], stroke=DIM,
               sw=1.6)
    s.text(x + 22, y + h / 2 + 4.4, value, 12.5, VAL, SANS, 500)
    if menu:
        mx = x + w - 30
        s.poly([(mx - 4, y + h / 2 - 2), (mx, y + h / 2 + 2.5), (mx + 4, y + h / 2 - 2)], stroke=DIM, sw=1.4)


def pad_wave(kind, n=60, sub=8):
    """A pad's rendered hit as the grid draws it (min/max columns over the pad's own span, its
    decay × 1.15, so each hit fills its key): tonal voices a ringing sine, the rest noise."""
    rnd = random.Random(sum(map(ord, kind)))
    noisy = kind in ("Hi-hat", "808 cymbal", "Modal cymbal", "Clap", "Modal")
    cyc = {"808 cowbell": 40, "Wood": 30, "Membrane": 14, "Pulsus": 9}.get(kind, 20)
    out = []
    for i in range(n):
        seg = []
        for j in range(sub):
            tt = (i + j / sub) / n
            e = 10 ** (-3 * tt * 1.15)
            if kind == "Clap":
                e *= 1.0 if (tt < 0.18 and (tt * 40) % 2 < 1.1) or tt >= 0.18 else 0.3
            if kind == "Pulsus":
                e = min(1.0, e * 1.2)
            v = rnd.uniform(-1, 1) if noisy else math.sin(2 * math.pi * cyc * tt * (1 + 0.6 * (1 - tt)))
            if kind == "Modal":
                v = 0.6 * v + 0.4 * math.sin(2 * math.pi * 18 * tt)
            seg.append(v * e)
        out.append((min(seg), max(seg)))
    return out


def pad_key(s, x, y, w, h, pad, sel):
    """A pad as a lamp key: its lamp strip, its name, its rendered hit, its note and model."""
    s.rect(x, y + 2, w, h, 5, fill="#000", op=SHADE)
    if sel:  # the lamp key lit whole, as the 808's step key under its lamp
        if GLOW:  # Night: the lit key glows on the dark carbon (the kit's glow rings)
            s.rect(x - 5, y - 5, w + 10, h + 10, 9, fill="none", stroke=LIT, sw=5, op=0.16)
        s.rect(x, y, w, h, 5, fill=s.lin([(0, LIT_T), (1, LIT)]), stroke=SEL, sw=1.6)
        s.rect(x + 8, y + 5, w - 16, 3.5, 1.75, fill="#fffbe0")
    else:
        s.rect(x, y, w, h, 5, fill=s.lin([(0, KEY_T), (1, KEY_B)]), stroke=KEY_EDGE, sw=1)
        s.rect(x + 8, y + 5, w - 16, 3.5, 1.75, fill=LENS_OFF)
    ink, dim = (LIT_INK, LIT_INK) if sel else (KEY_INK, KEY_DIM)
    name, note, model, choke = pad
    s.text(x + 9, y + 21, name, 12.5, ink, SANS, 600)
    s.text(x + 9, y + h - 5, note, 11, dim, MONO, 500)
    s.text(x + w - 8, y + h - 5, model, 11, dim, COND, 500, "end")
    if choke:
        cx = x + w - 20
        s.rect(cx, y + 10, 13, 14, 3, fill=CHOKE)
        s.text(cx + 6.5, y + 21, choke, 11, CHOKE_INK, SANS, 700, "middle")
    data_open(s)
    wav = pad_wave(model)
    wx0, wx1 = x + 9, x + w - 9 - (24 if choke else 0)
    mid = y + 31
    ww = (wx1 - wx0) / (len(wav) - 1)
    top = [(wx0 + i * ww, mid - hi * 5.5 - 0.4) for i, (lo, hi) in enumerate(wav)]
    bot = [(wx0 + i * ww, mid - lo * 5.5 + 0.4) for i, (lo, hi) in enumerate(wav)]
    s.poly(top + bot[::-1], fill=LIT_INK if sel else WAVE_PAD, closed=True)
    data_close(s)


def empty_key(s, x, y, w, h, label=None):
    s.rect(x, y, w, h, 5, fill="none", stroke=RULE, sw=1.1, extra=' stroke-dasharray="4 3"')
    if label:  # today's «+ Pad» is a menu (the voice to add): its caret
        lw = tw(label, 12.5, SANS, 600)
        lx = x + w / 2 - (lw + 14) / 2
        s.text(lx, y + h / 2 + 5, label, 12.5, DIM, SANS, 600)
        mx = lx + lw + 10
        s.poly([(mx - 4, y + h / 2 - 1), (mx, y + h / 2 + 3.5), (mx + 4, y + h / 2 - 1)], stroke=DIM, sw=1.4)


def bloom(s):
    if not GLOW:
        return None
    i = s.uid("bl")
    s.defs.append(f'<filter id="{i}" x="-5%" y="-20%" width="110%" height="140%"><feGaussianBlur stdDeviation="{GLOW}"/>'
                  f'</filter>')
    return f"url(#{i})"


def handle(s, cx, cy, letter, col=V_YEL):
    """A rail handle: a ring with its letter, a ring the VFD lights (dragged along its rail)."""
    s.circle(cx, cy, 8.5, fill=VFD, stroke=col, sw=1.6)
    s.text(cx, cy + 4, letter, 11, col, SANS, 600, "middle")


def vfd(s, x, y, w, h, words):
    """The hit on the VFD: the rendered hit (neutral phosphor), its envelope (orange), its pitch
    on a log-Hz axis (yellow); the handles on the rails round the plot, each with a faint guide
    to where it acts: A, H and D on the time rails, P and T on the pitch rails."""
    s.rect(x - 2, y - 2, w + 4, h + 4, 7, fill=VFD_EDGE)
    s.rect(x, y, w, h, 6, fill=s.lin([(0, mix(VFD, "#3a3612", 0.25)), (1, VFD)]))
    # the VFD's fine mesh
    mid_ = s.uid("mesh")
    s.defs.append(f'<pattern id="{mid_}" width="4" height="4" patternUnits="userSpaceOnUse">'
                  f'<rect width="4" height="4" fill="none"/><circle cx="2" cy="2" r="0.5" fill="#ffffff" opacity="0.05"/></pattern>')
    s.rect(x, y, w, h, 6, fill=f"url(#{mid_})")
    flt = bloom(s)
    s.text(x + 16, y + 24, words["readout"], 14, V_YEL, SANS, 600)
    px0, px1 = x + 40, x + w - 64
    py0, py1 = y + 58, y + h - 44
    for i in range(1, 10):
        xx = px0 + (px1 - px0) * i / 10
        s.line(xx, py0, xx, py1, V_GRID, 0.8)
    ly = lambda hz: py1 - (math.log10(max(hz, 20) / 20) / 2) * (py1 - py0)
    for hz, lab in ((30, "30"), (50, "50"), (100, "100"), (200, "200"), (500, "500"), (1000, "1k"), (2000, "2k")):
        s.line(px0, ly(hz), px1, ly(hz), V_GRID, 0.8)
        s.text(px1 + 30, ly(hz) + 4, lab, 11, V_DIM, MONO, 500)
    s.rect(px0, py0, px1 - px0, py1 - py0, 0, fill="none", stroke=V_GRID, sw=1)
    xt = lambda t: px0 + t / SPAN * (px1 - px0)
    # the hit: min/max columns and the line
    n = int(px1 - px0)
    sub = 24
    line = hit_line(n * sub)
    peak = max(abs(v) for v in line)
    mid = (py0 + py1) / 2
    sc = (py1 - py0) * 0.46 / peak
    data_open(s)
    cols = []
    for i in range(n):
        seg = line[i * sub:(i + 1) * sub]
        cols.append((min(seg), max(seg)))
    d = "M" + " L".join(f"{px0 + i:.1f},{mid - hi * sc:.1f}" for i, (lo, hi) in enumerate(cols))
    d += " L" + " L".join(f"{px0 + i:.1f},{mid - lo * sc:.1f}" for i, (lo, hi) in reversed(list(enumerate(cols)))) + " Z"
    s.path(d, fill=V_WAVE, op=0.13)
    s.poly([(px0 + i + 0.5, mid - line[i * sub] * sc) for i in range(n)], stroke=V_WAVE, sw=1.0, op=0.5)
    env = [(xt(SPAN * i / 160), py1 - env_at(SPAN * i / 160) * (py1 - py0)) for i in range(161)]
    pit = [(xt(SPAN * i / 160), ly(pitch_at(SPAN * i / 160))) for i in range(161)]
    if flt:
        s.raw(f'<g filter="{flt}" opacity="0.75">')
        s.poly(env, stroke=V_ENV, sw=1.8)
        s.poly(pit, stroke=V_YEL, sw=3.4)
        s.raw("</g>")
    s.poly(env, stroke=V_ENV, sw=1.5)
    s.poly(pit, stroke=V_YEL, sw=2.6)
    data_close(s)
    # the rails and their handles
    rt, rb, rl, rr = py0 - 14, py1 + 14, px0 - 18, px1 + 14
    for a, b in (((px0, rt), (px1, rt)), ((px0, rb), (px1, rb)), ((rl, py0), (rl, py1)), ((rr, py0), (rr, py1))):
        s.line(a[0], a[1], b[0], b[1], V_GRID, 2.2)
    ta, th, td = KICK["attack"], KICK["attack"] + KICK["hold"], KICK["attack"] + KICK["hold"] + KICK["decay"]
    xa, xh, xd = xt(ta), xt(th), xt(td)
    xh = max(xh, xa + 19)  # at rest the hold's handle sits beside the attack's (both at 0 ms)
    s.line(xd, rb - 8, xd, py1 - (env_at(td) * (py1 - py0)), V_ENV, 1, dash="2 3", op=0.7)
    y_p, y_t = ly(pitch_at(0)), ly(pitch_at(SPAN))
    s.line(rl + 8, y_p, px0, y_p, V_YEL, 1, dash="2 3", op=0.7)
    s.line(px1, y_t, rr - 8, y_t, V_YEL, 1, dash="2 3", op=0.7)
    handle(s, xa, rt, "A", V_ENV)
    handle(s, xh, rt, "H", V_ENV)
    handle(s, xd, rb, "D", V_ENV)
    handle(s, rl, y_p, "P")
    handle(s, rr, y_t, "T")
    for f in (0.0, 0.5, 1.0):
        lab = "0.0 ms" if f == 0 else f"{SPAN * f * 1000:.0f} ms"
        s.text(px0 + f * (px1 - px0), y + h - 10, lab, 11, V_DIM, MONO, 500,
               "start" if f == 0 else ("end" if f == 1 else "middle"))
    s.text(px1 + 30, py0 - 20, "Hz", 11, V_DIM, SANS, 500)
    return dict(xd=xd, rb=rb, y_t=y_t, rr=rr, y_p=y_p, rl=rl, xa=xa, xh=xh, rt=rt)


WORDS = {
    "en": dict(pads="Pads", add="+ Pad", chain="Chain", insert="Add insert", model="Model 3 · Pulsus III",
               readout="Kick  ·  43.7 Hz = F1 +0 ct", voice="Voice", character="Character", envelope="Envelope",
               filter="Filter", shape="Shape", v_voice="Kick", v_model="Pulsus", f_type="Off", s_mode="Soft",
               tune="Tune", decay="Decay", level="Level", pan="Pan", drop="Pitch drop", fall="Pitch fall",
               click="Click", phase="Start phase", tone="Tone", attack="Attack", hold="Hold", curve="Curve",
               cutoff="Cutoff", res="Resonance", fenv="Env → cutoff", trans="Transient", sus="Sustain",
               drive="Drive", more="Below: Velocity · Choke and voices · Layers · Kit"),
    "es": dict(pads="Pads", add="+ Pad", chain="Cadena", insert="Añadir inserto", model="Modelo 3 · Pulsus III",
               readout="Bombo  ·  43.7 Hz = Fa1 +0 ct", voice="Voz", character="Carácter", envelope="Envolvente",
               filter="Filtro", shape="Forma", v_voice="Bombo", v_model="Pulsus", f_type="Apagado", s_mode="Suave",
               tune="Afinación", decay="Caída", level="Nivel", pan="Paneo", drop="Bajada", fall="T. bajada",
               click="Clic", phase="Fase inicial", tone="Tono", attack="Ataque", hold="Retención", curve="Curva",
               cutoff="Corte", res="Resonancia", fenv="Env → corte", trans="Transitorio", sus="Sostenido",
               drive="Saturación", more="Debajo: Velocidad · Corte y voces · Capas · Kit"),
}


def hero(s, cx, cy, label, v, value, unit, default, lead):
    """A hero knob (Tune, Decay): 68 px, its name above, its value below; `lead` the side its
    leader comes from (the display's rail it acts on)."""
    r = 34
    s.text(cx, cy - r - 12, label, 13, PRINT, COND, 600, "middle", track=0.12, upper=True)
    soft(s, cx, cy, r, v, default)
    vwell(s, cx, cy + r + 10, 86, value, unit, h=22, size=13.5)


def keys_row(s, x0, y, kw, kh, gap, pads, sel_name, add=None):
    for i, pad in enumerate(pads):
        pad_key(s, x0 + i * (kw + gap), y, kw, kh, pad, pad[0] == sel_name)
    if add:
        i = len(pads)
        empty_key(s, x0 + i * (kw + gap), y, kw, kh, add)


def option_a(theme="slate", lang="en"):
    """«The hit at the centre»: the VFD in the middle, the heroes on its rails — Tune by the
    pitch rail (T), Decay under the time rail (D) — Character on the pitch-drop side (P),
    Voice on the right; Envelope, Filter, Shape on one legend row; the pads along the foot as
    the 808's lamp keys, two rows of eight."""
    use(theme)
    w = WORDS[lang]
    s = frame(UNIT, CASE, theme=theme, header=HEAD, footer=FOOT)
    case(s)
    # row A: Character | the hit | Voice
    legend(s, 24, 46, 222, w["character"])
    at = vfd(s, 262, 40, 506, 278, w)
    # the tone's colour on top; the pitch's two below, Pitch drop level with the P handle it sets
    for i, (key, val, unit) in enumerate((("click", "35", "%"), ("phase", "0°", ""), ("tone", "2.40", "kHz"))):
        v, dflt = TURN[key]
        cell(s, 54 + i * 78, 56, w[key], v, val, unit, default=dflt, well_w=70)
    py_ = at["y_p"]
    cell(s, 92, py_ - 44, w["fall"], *TURN["fall"][:1], "40", "ms", default=TURN["fall"][1], well_w=70)
    cell(s, 208, py_ - 44, w["drop"], *TURN["drop"][:1], "+15.5", "st", default=TURN["drop"][1], well_w=70)
    s.line(234, py_, 258, py_, SEL, 2)
    s.circle(258, py_, 2.6, fill=SEL)
    legend(s, 790, 46, 228, w["voice"])
    stepper(s, 786, 58, 236, w["v_voice"])
    stepper(s, 786, 88, 236, w["v_model"])
    cell(s, 962, 120, w["level"], TURN["level"][0], "+0.0", "dB", default=TURN["level"][1])
    cell(s, 962, 220, w["pan"], 0.5, "C", "", default=0.5)
    # Tune, level with the T handle: the tail's pitch it sets
    ty = at["y_t"]
    s.line(770, ty, 788, ty, SEL, 2)
    s.circle(770, ty, 2.6, fill=SEL)
    hero(s, 826, ty, w["tune"], *TURN["tune"][:1], "+0.0", "st", TURN["tune"][1], "left")
    # row B: Filter | Envelope · Decay | Shape
    r2 = 342
    legend(s, 24, r2, 276, w["filter"])
    stepper(s, 196, r2 - 12, 104, w["f_type"], menu=False)
    for i, (key, val, unit) in enumerate((("cutoff", "1.00", "kHz"), ("res", "10", "%"), ("fenv", "+0.0", "st"))):
        v, dflt = TURN[key]
        cell(s, 66 + i * 94, r2 + 12, w[key], v, val, unit, r=20, default=dflt, live=False, well_w=74)
    legend(s, 322, r2, 262, w["envelope"])
    for i, (lab, v, val, unit, dflt) in enumerate(((w["attack"], 0.0, "0.0", "ms", 0.0), (w["hold"], 0.0, "0.0", "ms", 0.0),
                                                   (w["curve"], 0.5, "+0.00", "", 0.5))):
        cell(s, 364 + i * 90, r2 + 12, lab, v, val, unit, default=dflt)
    # Decay, straight under the D handle: the time the hit takes to die
    dx = at["xd"]
    s.line(dx, 320, dx, 340, CHOKE, 2)
    s.circle(dx, 320, 2.6, fill=CHOKE)
    hero(s, dx, 402, w["decay"], TURN["decay"][0], "360", "ms", TURN["decay"][1], "up")
    legend(s, 730, r2, 288, w["shape"])
    stepper(s, 914, r2 - 12, 104, w["s_mode"], menu=False)
    for i, (lab, v, val, unit, dflt) in enumerate(((w["trans"], 0.5, "+0.0", "dB", 0.5), (w["sus"], 0.5, "+0.0", "dB", 0.5),
                                                   (w["drive"], 0.2, "20", "%", 0.2))):
        cell(s, 780 + i * 94, r2 + 12, lab, v, val, unit, r=20, default=dflt, well_w=74)
    # row C: the pads, the 808's lamp keys in two rows of eight, in the kit's order; the kit's
    # model and the chain on the legend's line
    py = 496
    mw = tw(w["model"], 12, SANS, 500) + 24
    cw = tw(w["chain"].upper(), 11.5, COND, 600, 0.2)
    ex = W - 22
    well(s, ex - 172, py - 12, 172, 24, 3, ground=WELL, edge=WELL_EDGE)
    s.text(ex - 160, py + 4.4, w["insert"], 12.5, VAL, SANS, 500)
    s.poly([(ex - 18, py - 2), (ex - 14, py + 2.5), (ex - 10, py - 2)], stroke=DIM, sw=1.4)
    s.text(ex - 182, py + 4, w["chain"], 11.5, PRINT, COND, 600, "end", track=0.2, upper=True)
    mx = ex - 172 - cw - 28 - mw
    well(s, mx, py - 12, mw, 24, 3, ground=WELL, edge=WELL_EDGE)
    s.text(mx + mw / 2, py + 4.4, w["model"], 12, UINK, SANS, 500, "middle")
    legend(s, 24, py, mx - 34, w["pads"])
    pads = [p for row in reversed(PADS) for p in row if p]
    kw, kh, gap = 119, 50, 6
    x0 = 18 + (W - 36 - 8 * kw - 7 * gap) / 2
    y1, y2 = py + 14, py + 14 + kh + 12
    keys_row(s, x0, y1, kw, kh, gap, pads[:8], pads[0][0])
    keys_row(s, x0, y2, kw, kh, gap, pads[8:], None, add=w["add"])
    # the choke group: a bus in the second voice under its keys, a drop into each member
    members = [i for i, p in enumerate(pads[:8]) if p[3]]
    by = y1 + kh + 6
    cxs = [x0 + i * (kw + gap) + kw - 13.5 for i in members]
    s.line(cxs[0], by, cxs[-1], by, CHOKE, 2)
    for c in cxs:
        s.line(c, by - 6, c, by, CHOKE, 2)
    # the fold: the rest of the Edit view scrolls under it, as today
    fy = 632
    s.line(18, fy, W - 18, fy, RULE, 1, dash="3 4")
    s.poly([(W / 2 - 150, fy + 8), (W / 2 - 144, fy + 14), (W / 2 - 138, fy + 8)], stroke=DIM, sw=1.6)
    s.text(W / 2 - 128, fy + 16, w["more"], 11.5, DIM, SANS, 500)
    return s


def option_b():
    """«Tira 808»: one column per pad across the window — its lamp key at the foot, Level, Tune
    and Decay over it — the selected pad's hit as a slim VFD band on top."""
    use("slate")
    w = WORDS["en"]
    s = frame(UNIT, CASE, header=HEAD, footer=FOOT)
    case(s)
    vfd(s, 18, 42, 1004, 196, w)
    pads = [p for row in PADS for p in row if p]
    order = sorted(range(len(pads)), key=lambda i: ["C2", "C#2", "D2", "D#2", "F#2", "G#2", "A2", "A#2", "B2", "C#3",
                                                     "D3", "D#3", "G#3", "D#5"].index(pads[i][1]))
    cw = (W - 36) / len(pads)
    for j, i in enumerate(order):
        name, note, model, choke = pads[i]
        cx = 18 + cw * j + cw / 2
        sel = name == "Kick"
        for k, (lab, v) in enumerate((("Level", 0.75), ("Tune", 0.5), ("Decay", 0.3 + 0.03 * j))):
            yy = 290 + k * 96
            s.text(cx, yy - 18, lab, 11, PRINT, COND, 600, "middle", track=0.1, upper=True)
            soft(s, cx, yy + 16, 21, v)
        s.rect(cx - cw / 2 + 4, 572, cw - 8, 50, 5, fill=s.lin([(0, KEY_T), (1, KEY_B)]),
               stroke=SEL if sel else KEY_EDGE, sw=2 if sel else 1)
        s.rect(cx - cw / 2 + 10, 577, cw - 20, 4, 2, fill=V_YEL if sel else mix(KEY_B, "#000000", 0.35))
        s.text(cx, 600, name.split()[0], 11.5, KEY_INK, SANS, 600, "middle")
        s.text(cx, 615, note, 11, KEY_DIM, MONO, 500, "middle")
    return s


def pairs():
    key_mid = mix(KEY_T, KEY_B, 0.5)
    vfd_mid = mix(mix(VFD, "#3a3612", 0.25), VFD, 0.5)
    return [
        ("legend print on carbon", PRINT, CASE, "text"), ("dim legend (off controls)", DIM, CASE, "text"),
        ("pad name", KEY_INK, key_mid, "text"), ("pad note and model", KEY_DIM, key_mid, "text"),
        ("choke chip letter", CHOKE_INK, CHOKE, "text"), ("lit key words and hit", LIT_INK, mix(LIT_T, LIT, 0.5), "text"),
        ("well value", VAL, WELL, "text"),
        ("well unit", UINK, WELL, "text"), ("fold words", DIM, CASE, "text"),
        ("VFD readout", V_YEL, vfd_mid, "text"), ("VFD scale", V_DIM, VFD, "text"),
        ("handle letter (pitch)", V_YEL, VFD, "text"), ("handle letter (envelope)", V_ENV, VFD, "text"),
        ("knob rim on carbon", RIM, CASE, "ui"), ("off knob rim on carbon", mix(RIM, CASE, 0.2 if THEME == "paper" else 0.35), CASE, "ui"),
        ("knob pointer on cap", DOT, CAP, "ui"), ("value arc on carbon", ARC, CASE, "ui"),
        ("lit key's frame on carbon", SEL, CASE, "ui"), ("leader to Tune and Pitch drop", SEL, CASE, "ui"),
        ("leader to Decay", CHOKE, CASE, "ui"), ("default notch on carbon", DIM, CASE, "ui"), ("choke chip on its key", CHOKE, key_mid, "ui"),
        ("lens off on its key", LENS_OFF, key_mid, "decor"), ("pad key edge on carbon", KEY_EDGE if THEME == "paper" else KEY_T, CASE, "decor"),
("pad hit", WAVE_PAD, key_mid, "ui"),
        ("choke link", CHOKE, CASE, "ui"), ("legend rule", RULE, CASE, "ui"),
        ("pitch curve on VFD", V_YEL, vfd_mid, "ui"), ("envelope on VFD", V_ENV, vfd_mid, "ui"),
        ("hit on VFD", V_WAVE, vfd_mid, "ui"), ("rail on VFD", V_GRID, VFD, "decor"),
        ("empty place outline", RULE, CASE, "ui"),
    ]


TEXT = dict(
    hoy_es="La rejilla de pads y la pantalla del golpe están bien, pero el resto es genérico: cinco tarjetas iguales "
           "de perillas sin carácter, los menús de voz y modelo sueltos, y las asas del golpe con su letra encima de "
           "las curvas.",
    piel_es="Se conserva: la caja de carbono (carbono claro en Paper), las teclas con piloto que brillan en amarillo "
            "808 con una segunda voz naranja, el golpe en una pantalla fluorescente amarilla (oscura en todos los "
            "temas), las perillas de goma blanda, la leyenda serigrafiada en mayúsculas anchas condensadas, tornillos "
            "y reglas.",
    A_es="«El golpe al centro»: la pantalla fluorescente en medio de la caja y, en sus rieles, los dos "
         "protagonistas del pad — Afinación (68 px) a la altura del asa T, en el riel del tono, unida a ella por "
         "un trazo amarillo, y Caída (68 px) justo bajo el asa D, en el riel del tiempo, con su trazo naranja —; "
         "a la izquierda, Carácter, con Bajada a la altura del asa P que mueve; a la derecha, Voz (voz y modelo, "
         "Nivel, Paneo). Debajo, una fila de leyenda: Filtro, Envolvente (Ataque y Retención bajo sus asas A y H) "
         "y Forma. Al pie, los pads como las teclas con piloto de una 808, dos filas de ocho en el orden del kit: "
         "la elegida se enciende entera en amarillo, el grupo de corte lleva su ficha naranja y un bus naranja "
         "bajo sus teclas (pasa por debajo de Low tom, que no es del grupo), un solo «+ Pad»; el modelo del kit y "
         "la cadena en la línea de la leyenda. Lo demás de la vista Editar (Velocidad, Corte y voces, Capas, Kit) "
         "sigue debajo, como hoy.",
    B_es="Una tira de 808: una columna por pad a lo ancho (su tecla con piloto al pie, y encima Nivel, Afinación y "
         "Caída), el golpe del pad elegido como una franja fluorescente arriba.",
    why_es="A pone el golpe en el centro y los dos controles que más lo cambian sobre sus propios rieles, de "
           "modo que se ve qué mueve cada uno; las teclas leen como una 808. B es muy 808 pero solo da tres "
           "controles por pad y el golpe queda aplastado.",
    fault_en="pads and the hit are fine, the rest generic: five equal cards of plain knobs, loose voice and model "
             "menus, the hit's handles with their letters on the curves",
    A_en="«The hit at the centre»: the VFD in the middle of the case and, on its rails, the pad's two heroes — "
         "Tune (68 px) level with the T handle on the pitch rail, joined to it by a yellow lead, and Decay (68 px) "
         "straight under the D handle on the time rail, its lead orange; Character on the left with Pitch drop "
         "level with the P handle it moves; Voice on the right (voice and model, Level, Pan); one legend row "
         "under it — Filter, Envelope (Attack and Hold under their A and H), Shape; along the foot the pads as "
         "the 808's lamp keys, two rows of eight in the kit's order: the selected lit whole in the 808 yellow, the "
         "choke group's chips and a bus under its keys in the orange second voice (passing under Low tom, which "
         "is not in it), one «+ Pad»; the kit's model and the chain on the legend's line; Velocity, Choke and "
         "voices, Layers and Kit under the fold as today",
    B_en="«808 strip»: one column per pad across the window (its lamp key at the foot, Level, Tune and Decay over "
         "it), the selected pad's hit a slim VFD band on top",
    why_en="A puts the hit at the centre and the two controls that change it most on its own rails, so what "
           "each moves is seen; the keys read as an 808's. B is very 808 but gives each pad three controls and "
           "flattens the hit",
)

PASSES = [
    dict(n=1, lenses=(5, 5, 5, 4, 4), score=9.2,
         changed=["First board: the pads as lamp keys (choke chips and links in the orange second voice, the empty "
                  "places «+ Pad»), the chain and the kit's model under them; the hit on the VFD with its handles on "
                  "the rails; the 808 front panel — one legend, bracketed sections, 18 soft knobs in two rows; the "
                  "fold naming what scrolls under it",
                  "an off section (Filter Off) keeps its knobs' rims (dimmed in colour, not opacity): every knob 44 px "
                  "visible in Slate, Paper and Night",
                  "measure2 in the three themes: covered none, smallest text 11 px, densest 200 × 200 22 items "
                  "(the pads) against a median of 11"],
         still=["the pads' rendered hits read faint at 100 %", "the choke links missed the Pedal hat – Low tom gap",
                "the VFD's pitch spends most of its height above 1 kHz (the law's fixed 20 Hz … 20 kHz axis)",
                "Night is Slate a step darker"]),
    dict(n=2, lenses=(5, 5, 5, 5, 4), score=9.6,
         changed=["the pads' rendered hits drawn solid and taller (10 px), the selected in the 808 yellow",
                  "the choke links on every gap of the hats' row (through Low tom, as today's links run)",
                  "the pitch axis 20 Hz … 2 kHz for the voices that have a pitch (kick, tom, snare): the kick's "
                  "drop from 106 Hz to 43.7 Hz now spans a third of the glass (was a sixth); the hats and cymbals, "
                  "which have none, keep the hit and the envelope only (pitch_at returns None)",
                  "Paper: the off knobs' rims mixed 20 % toward the carbon (35 % on the dark themes): 3:1 on the "
                  "light carbon",
                  "Spanish measured: «AFINACIÓN», «FASE INICIAL», «SATURACIÓN», «Añadir inserto», «Apagado» fit "
                  "their cells; the locale's short forms Bajada / T. bajada for the pitch's two knobs"],
         still=["Night is Slate a step darker (its VFD blooms; the case does not)"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["Review (mine) — inventory against today's Edit view, all on A: the 14 pads with their names, "
                  "notes, models, rendered hits, choke chips and links; + Pad; the kit's model; the chain's Add "
                  "insert; the hit's readout, its handles A, H, D, P, T and both axes; Voice (voice and model with "
                  "‹ › and their menus, Tune, Decay, Level, Pan); Character (Pitch drop, Pitch fall, Click, Start "
                  "phase, Tone); Envelope (Attack, Hold, Curve); Filter (‹ Off ›, Cutoff, Resonance, Env → cutoff, "
                  "dimmed while off as today); Shape (‹ Soft ›, Transient, Sustain, Drive); what scrolls under the "
                  "fold named",
                  "the pads' hits drawn as the grid renders them (min/max columns over each pad's own span): the "
                  "kick rings, the hats hiss, the clap claps — no longer thin wedges",
                  "Night its own: the lit pad glows on the darker carbon (and the VFD blooms)",
                  "measure2 in Slate, Paper and Night: covered none (13 325 data points; the handles live on the "
                  "rails, off the curves); smallest text 11 px; all 18 knobs 44 px visible (the off filter's "
                  "included); densest 200 × 200 the pads, 22 items against a median of 11 (each key's name, note "
                  "and model): earned; contrast 27 pairs × 3 themes, none below the bar"],
         still=["nothing on the board I would change; for the code: the handles move from the curves to the "
                "rails (pulsus_editor_display::handles), the pitch axis 20 Hz … 2 kHz for the voices with a pitch, "
                "the empty grid places become «+ Pad»"]),
    dict(n=4, lenses=(4, 5, 4, 5, 5), score=9.2,
         changed=["Review by the coordinator, 2026-12-21: the 10 withdrawn"],
         still=["the silhouette is today's (pads top left, the hit top right, two rows of cards): a polish, not a "
                "direction", "no hero control: all 18 knobs 44 px; Tune and Decay of the selected voice should "
                "lead at ≥ 64 px where they act on the hit (Tune with the pitch rail, Decay with the D handle), "
                "the rest not below 40 px",
                "the pads read as dark cards with an outline, not as the 808's lamp keys: light the selected key "
                "whole in yellow, the choke links in the orange second voice",
                "the second, empty dashed place beside «+ Pad» earns nothing"]),
    dict(n=5, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["a new silhouette, «The hit at the centre»: the VFD in the middle (506 × 278), Character to its "
                  "left, Voice to its right, one legend row under it (Filter, Envelope, Shape), the pads along the "
                  "foot as two rows of eight lamp keys in the kit's order (Kick … Open hat, Mid tom … Claves, "
                  "+ Pad)",
                  "two heroes at 68 px: Tune level with the T handle (y of the tail's pitch, 43.7 Hz), a yellow "
                  "lead from the VFD's edge; Decay straight under the D handle (x of 360 ms on the 414-ms span), "
                  "an orange lead down from the time rail; Pitch drop level with the P handle, Attack and Hold "
                  "under A and H; the others 44 px, Filter and Shape 40 px",
                  "the selected pad's whole key lit in the 808 yellow (#f2d21f, dark ink, its lens white-hot, a "
                  "glow ring on Night), the others with an unlit lens; the choke chips filled in the orange "
                  "second voice and a bus under the group's keys with a drop into each member, passing under Low "
                  "tom (not a member)",
                  "one «+ Pad», no empty place; the kit's model and the chain moved to the pads' legend line",
                  "Spanish rendered (Paper): «AFINACIÓN», «CAÍDA», «TRANSITORIO», «SATURACIÓN», «Añadir inserto», "
                  "«Modelo 3 · Pulsus III» fit their places",
                  "measure2 in Slate, Paper and Night: covered none (9 031 data points; Night 10 103); smallest "
                  "text 11 px; knobs Tune 68 / Decay 68 px visible, Character, Voice and Envelope 44, Filter and "
                  "Shape 40; densest 200 × 200 25 items at Character against a median of 13; contrast 31 pairs × "
                  "3 themes, text ≥ 6.17:1, marks ≥ 3.29:1, none below the bar"],
         still=["Pitch fall stands left of Pitch drop (today's order is drop, fall) so that Pitch drop meets its P "
                "handle; on purpose"]),
    dict(n=6, lenses=(5, 5, 4, 5, 5), score=9.6,
         changed=["Review by the coordinator, 2026-12-21: A against today's 200 % shot, mark by mark"],
         still=["knobs at the wrong turn for their values: Decay, Level, Pitch drop, Pitch fall, Tone and Cutoff "
                "drawn at guessed turns, not at their values in cantus-core's ranges",
                "value arcs from the minimum on Pitch drop, Click and Drive, which sit at their defaults (15.5 st, "
                "35 %, 20 %): today draws no arc there; Tone's arc must start at its 1.8 kHz default",
                "the kit's default notches missing on every knob whose default is not an end",
                "«+ Pad» lost its menu caret (today a menu); the hit's start time «0 ms» (today «0.0 ms»); "
                "Start phase «0 °» (today «0°»)"]),
    dict(n=7, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["every turn from cantus-core (pads_field.rs PadField::info, the kick): Tune −24 … +24 st at 0 "
                  "(0.5); Decay 0.02 … 4 s log at 0.36 (0.546); Level −24 … +12 dB at 0 (0.667); Pan 0.5; "
                  "Pitch drop 0 … 48 st at 15.5 (0.323); Pitch fall 5 … 400 ms log at 40 (0.475); Click 0.35; "
                  "Start phase 0 … 90° at 0; Tone 300 … 8 000 Hz log at 2.40 kHz (0.633) from its 1.8 kHz "
                  "default (0.546) — the only arc, as today; Attack, Hold 0; Curve 0.5; Cutoff 20 Hz … 20 kHz "
                  "log at 1 kHz (0.566); Resonance 0.1; Env → cutoff 0.5; Transient, Sustain 0.5; Drive 0.2",
                  "the kit's default notch on every knob whose default is not an end (Start phase, Attack and "
                  "Hold have none, as today), dimmed on the off Filter",
                  "«+ Pad ▾» a menu as today; «0.0 ms»; «0°»",
                  "viewed whole in Slate, Paper and Night; measure2 in the three: covered none (9 031 data "
                  "points; Night 10 103); smallest text 11 px; Tune and Decay 68 px visible, 44 and 40 px the "
                  "rest; densest 200 × 200 24 items at Character against a median of 13; contrast 32 pairs × 3 "
                  "themes, text ≥ 6.17:1, marks ≥ 3.29:1, none below the bar"],
         still=["kept from the approved direction, on purpose: the pitch axis 20 Hz … 2 kHz for a voice with a "
                "pitch (today 20 Hz … 20 kHz, labelled 50 … 10k); the choke group in the orange second voice "
                "(today a blue chip and dashed links), as the review asked; the pads in two rows of eight in "
                "the kit's order (today a 4 × 4 grid from the bottom); the 808's bracketed legends in condensed "
                "capitals (today a bar and sentence-case labels)",
                "today's «HIT» section title is not printed: the VFD has no head room under the header, and its "
                "readout names the voice and its pitch",
                "Pitch fall stands left of Pitch drop so that Pitch drop meets its P handle"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_b(), UNIT, "B")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (254, 34, 1030, 322), "Slate: el golpe, con Afinación a la altura de su asa T"),
                     ("slate", (10, 484, 1030, 656), "Slate: los pads como teclas con piloto de una 808"),
                     ("paper", (10, 34, 320, 460), "Paper: carácter (Bajada junto a su asa) y filtro apagado"),
                     ("night", (314, 318, 1030, 478), "Night: envolvente, Caída bajo su asa D, forma")],
                    note="Misma ventana (1040 × 680) y marco real (cabecera y pie de hoy, vista Editar); solo cambia "
                         "el cuerpo.")


if __name__ == "__main__":
    main()
