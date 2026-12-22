"""Tympanum (the drums, 1219 × 711, the Kit view) — round 51 faces, batch 8: the last pass,
the owner's approved round-49 face «Proscenio» polished to 10 (design only).

Improve, don't redesign. The stage stays exactly: the arch, its curtain shading, moulding and
footlights, the room chip, *Show mics* and the kit picture (ADR 0126's projected vectors, the
Drawn default — the owner loved the kits in round 40) are today's pixels, cropped from today's
200 % shot in the same theme and placed where they are. Everything round it keeps its place and
its parts and is lifted where it kept the face under 10 (round 49's calibration: C5 P5 K4 D5 L4):

- K: the piece's Sound knobs and the Kit knobs were ≈ 28 px visible; the Feel, Openness and
  «where it is struck» sliders were hairlines with their values far off; the two experimental
  model switches were dots on an invisible track.
- L: the kits' lines, licences and notes, the piece row's keys, the articulations' note and the
  stage's tag were 9.5–10 px; a dead gap sat in the kits column; DRSKit's button dropped its
  «Get» for room (tympanum_kits.rs: the long name and the button shared one line).

A «Proscenio, pulido»: the same face with those fixed — the console 10 px taller so its knobs
stand at 40 px with their values under them (the piece row gives the 10 px: its discs keep
their true sizes); sliders with a 4-px track, a 14-px thumb and their value in a well at their
end; the experimental switches drawn as real switches; every word ≥ 11 px; each recorded kit's
row on two lines (name; licence and its *Get · size*), so every button says the same thing.
No B: no alternative was found that would be worth the owner's choice over the approved face.

Today's state (the shot): Studio Maple, Generated, room Stage; the snare chosen (Centre, D2 38);
from centre +0 %, spread ±6 %; Tune +0.0 st, Damping 0 %, Wires 1.00×, Level 0.0 dB; Feel:
timing 0 ms, strength ±0 %, never the same hit twice on; the pedal on controller 4, openness
15 %, foot chick on; Kit: Tune +0.0 st, Ring 1.00×, Level 0.0 dB; models 7 and 6 off.
Ranges and defaults from cantus-core/src/inst/tympanum.rs.
"""
import math
import os
import pathlib

from PIL import Image

from common8 import frame, save, standard_sheets, data_open, data_close, tw, today, WORK, ROOT, OUT, HERE
from svgkit import Svg, SANS, MONO, COND, mix, arc, ang, pt, well  # noqa: F401


def _locale(lang):
    d = {}
    for f in ("tympanum", "face_tympanum"):
        path = ROOT / "crates" / "cantus-ui" / "locales" / "areas" / f"{f}.{lang}.txt"
        for line in path.read_text(encoding="utf-8").splitlines():
            if "=" in line and not line.lstrip().startswith("#"):
                k, v = line.split("=", 1)
                d[k.strip()] = v.strip()
    return d


LOC = {"en": _locale("en"), "es": _locale("es")}
LANG = "en"
# Words the board draws that are not single keys (read off today's shots in each language).
EXTRA_WORDS = {"en": {"modelled_word": "Modelled", "kit_word": "Kit"},
               "es": {"modelled_word": "Modelado", "kit_word": "Kit",
                      "tympanum.damp": "Amortig."}}  # the locale's own short form (make.damping)
ES_SHOTS = pathlib.Path(os.environ.get("R51F8_ES_SHOTS", WORK.parent / "t" / "es"))


def L(key, **kw):
    """A word in the board's language, from the app's own locale files."""
    s = EXTRA_WORDS[LANG].get(key) or LOC[LANG].get(key) or LOC["en"].get(key) or key
    for k, v in kw.items():
        s = s.replace("{" + k + "}", str(v))
    return s

UNIT = "tympanum"
NAME_ES = "Tympanum (batería)"
DIRS = {"A": "«Proscenio, pulido»"}
PICK = "A"
W, H, HEAD, FOOT = 1219, 711, 29, 24
LEFT_W = 214          # the kits column
STAGE = (214, 29, 980, 497)   # today's stage, cropped (100 % px)
RIGHT_X = 980         # the piece's panel
CONSOLE_Y = 610       # the console's brass rule (today 620: 10 px taller)

# Colours read off today's shots (Slate Lapis, Paper, Night): the stage sheet's brass on the
# theme's ground, the console a step lighter.
THEMES = {
    "slate": dict(GROUND="#141820", CONSOLE="#202634", BRASS="#e2ba69", BRASS_T="#e0b968", LABEL="#e3e8ed",
                  DIM="#babec7", BTN="#2c3340", BTN_HI="#363e4c", EDGE="#0b0e13", SEL="#3b4250",
                  TRACK="#677184", TRACK_HI="#748099", RULE="#a58a54", WELL="#0c0f15", WELL_EDGE="#000000",
                  KNOB="#191c22", KNOB_HI="#2b3038", RIM="#c0a362", KTRACK="#6a7180", THUMB_RING="#e6e9ee", SW_OFF="#3a4252",
                  SW_EDGE="#8a93a3", PILL="#2e3542", PILL_INK="#e3e8ed", HEAD_CREAM="#ece4d2",
                  HEAD_EDGE="#b98b4a", LUG="#4d5360", SHADE=0.45),
    "paper": dict(GROUND="#b4c9f3", CONSOLE="#edf2fa", BRASS="#614200", BRASS_T="#5c3f05", LABEL="#17202a",
                  DIM="#3a4656", BTN="#dbe5f8", BTN_HI="#eef3fc", EDGE="#7f95c2", SEL="#ced7e7",
                  TRACK="#5e6d8d", TRACK_HI="#637fb7", RULE="#7b6c49", WELL="#ffffff", WELL_EDGE="#8d9fc4",
                  KNOB="#191c22", KNOB_HI="#2b3038", RIM="#846a2e", KTRACK="#5e6e92", THUMB_RING="#5e6e90", SW_OFF="#c6d2e9",
                  SW_EDGE="#304e8c", PILL="#cdd4e2", PILL_INK="#17202a", HEAD_CREAM="#f3ecdc",
                  HEAD_EDGE="#a87a3a", LUG="#4d5360", SHADE=0.12),
    "night": dict(GROUND="#050c1a", CONSOLE="#152646", BRASS="#e2ba69", BRASS_T="#e0b968", LABEL="#e3e8ed",
                  DIM="#b5bfce", BTN="#16233d", BTN_HI="#1f2e4c", EDGE="#02060e", SEL="#2f4166",
                  TRACK="#5b739c", TRACK_HI="#6581b9", RULE="#a08653", WELL="#030812", WELL_EDGE="#000000",
                  KNOB="#14171d", KNOB_HI="#262b33", RIM="#c0a362", KTRACK="#5d7199", THUMB_RING="#e6e9ee", SW_OFF="#1c2a47",
                  SW_EDGE="#8ea4d1", PILL="#223457", PILL_INK="#e3e8ed", HEAD_CREAM="#e4dccb",
                  HEAD_EDGE="#b28546", LUG="#4a505c", SHADE=0.55),
}
THEME = "slate"


def use(theme):
    global THEME
    THEME = theme
    globals().update(THEMES[theme])


use("slate")


def turn(v, lo, hi):
    return (v - lo) / (hi - lo)


# Every knob at its real turn and default (cantus-core inst/tympanum.rs).
SOUND = [("tympanum.tune", "+0.0", "st", turn(0, -12, 12), 0.5), ("tympanum.damp", "0", "%", 0.0, 0.0),
         ("tympanum.wires", "1.00", "×", turn(1, 0, 2), 0.5), ("tympanum.level", "0.0", "dB", turn(0, -96, 12), turn(0, -96, 12))]
KIT = [("tympanum.kit_tune", "+0.0", "st", turn(0, -12, 12), 0.5), ("tympanum.kit_ring", "1.00", "×", turn(1, 0, 2), 0.5),
       ("tympanum.kit_level", "0.0", "dB", turn(0, -24, 12), turn(0, -24, 12))]


# ------------------------------------------------------------------ painters
def ground(s):
    s.rect(0, HEAD, W, H - HEAD - FOOT, fill=GROUND)
    s.rect(0, CONSOLE_Y, W, H - FOOT - CONSOLE_Y, fill=CONSOLE)
    s.line(0, CONSOLE_Y + 0.5, W, CONSOLE_Y + 0.5, RULE, 1)


def heading(s, x, y, text, note=None, right=None):
    """A tracked brass capital heading (the stage sheet's), a note at the right."""
    s.text(x, y, text.upper(), 11.5, BRASS_T, SANS, 600, track=0.12)
    if note:
        s.text(right, y, note, 11, DIM, SANS, 400, "end")


def button(s, x, y, w, h, text, icon=None, on=False, size=12):
    s.rect(x, y, w, h, 4, fill=s.lin([(0, BTN_HI if not on else SEL), (1, BTN if not on else SEL)]),
           stroke=EDGE, sw=1)
    tx = x + w / 2
    if icon == "get":
        ix, iy = x + 11, y + h / 2
        s.line(ix, iy - 5, ix, iy + 2, LABEL, 1.4)
        s.poly([(ix - 3.5, iy - 1), (ix, iy + 2.5), (ix + 3.5, iy - 1)], stroke=LABEL, sw=1.4)
        s.line(ix - 5, iy + 5, ix + 5, iy + 5, LABEL, 1.4)
        tx = x + 19 + (w - 19) / 2
    elif icon == "hear":
        ix, iy = x + 13, y + h / 2
        s.poly([(ix - 4, iy - 2.5), (ix - 1, iy - 2.5), (ix + 2.5, iy - 5.5), (ix + 2.5, iy + 5.5), (ix - 1, iy + 2.5),
                (ix - 4, iy + 2.5)], fill=LABEL, closed=True)
        s.path(arc(ix + 2, iy, 6, -0.7, 0.7), stroke=LABEL, sw=1.2)
        tx = x + 22 + (w - 22) / 2
    s.text(tx, y + h / 2 + size * 0.36, text, size, LABEL, SANS, 600 if on else 500, "middle")


def switch(s, x, y, on, w=30, h=16):
    """A real switch: a rounded track with its border, the thumb at its end (brass when on)."""
    s.rect(x, y, w, h, h / 2, fill=BRASS if on else SW_OFF, stroke=BRASS if on else SW_EDGE, sw=1.2)
    cx = x + w - h / 2 if on else x + h / 2
    s.circle(cx, y + h / 2, h / 2 - 2.5, fill=GROUND if on else SW_EDGE)


def vwell(s, cx, y, w, value, unit, size=12, h=18, anchor="middle"):
    x0 = cx - w / 2 if anchor == "middle" else cx
    well(s, x0, y, w, h, 3, ground=WELL, edge=WELL_EDGE)
    vw = tw(value, size, MONO, 500)
    uw = tw(unit, 11, SANS, 500) if unit else 0
    tx = x0 + (w - vw - (4 + uw if unit else 0)) / 2
    s.text(tx, y + h / 2 + 4.3, value, size, LABEL, MONO, 500)
    if unit:
        s.text(tx + vw + 4, y + h / 2 + 4.3, unit, 11, DIM, SANS, 500)


def slider(s, x, y, w, v, fill_from=None):
    """A slider: a 4-px track, the value's fill in brass from where it starts, a 14-px thumb."""
    s.rect(x, y - 2, w, 4, 2, fill=TRACK)
    if fill_from is not None and abs(v - fill_from) > 1e-3:
        a, b = sorted((fill_from, v))
        s.rect(x + w * a, y - 2, w * (b - a), 4, 2, fill=BRASS)
    cx = x + w * v
    s.circle(cx, y + 1, 7, fill="#000", op=0.35)
    s.circle(cx, y, 7, fill=s.rad([(0, "#ffffff"), (1, "#c9ced6")], cx=0.4, cy=0.35), stroke=THUMB_RING, sw=1.4)


def ktrack(s, cx, cy, rr):
    """The knob's 270° track (a circle dashed to three quarters from 7 o'clock)."""
    c = 2 * math.pi * rr
    s.circle(cx, cy, rr, fill="none", stroke=KTRACK, sw=3,
             extra=f' stroke-dasharray="{0.75 * c:.2f} {0.25 * c:.2f}" stroke-dashoffset="{0.625 * c:.2f}" stroke-linecap="round"')


def knob(s, cx, cy, r, v, default):
    """The stage's footlight knob (kit/skin/tympanum_stage.rs): a black dome, a brass rim, the
    value a brass arc from the default, the default's notch, a light pointer."""
    ktrack(s, cx, cy, r + 5)
    if abs(v - default) > 1e-3:
        s.path(arc(cx, cy, r + 5, ang(min(v, default)), ang(max(v, default))), stroke=BRASS, sw=3,
               extra=' stroke-linecap="round"')
    if 0.01 < default < 0.99:
        a = ang(default)
        s.line(*pt(cx, cy, r + 7.5, a), *pt(cx, cy, r + 10, a), DIM, 1.5, cap="butt")
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.5, filt=s.shadow(2, 2, 0.5))
    s.circle(cx, cy, r, fill=s.rad([(0, KNOB_HI), (1, KNOB)], cx=0.4, cy=0.32, r=0.85))
    s.circle(cx, cy, r - 0.8, fill="none", stroke=RIM, sw=1.6)
    a = ang(v)
    s.line(*pt(cx, cy, r * 0.15, a), *pt(cx, cy, r - 3, a), "#f3eee2", max(2.0, r * 0.12))


def knob_cell(s, cx, top, label, r, value, unit, v, default, ww=58):
    """Label over the knob, the value in a well under it."""
    s.text(cx, top + 10, label, 11.5, LABEL, SANS, 500, "middle")
    cy = top + 16 + r + 6
    knob(s, cx, cy, r, v, default)
    vwell(s, cx, cy + r + 9, ww, value, unit)
    return cy


# ------------------------------------------------------------------ the stage (today's, untouched)
def stage_src(theme):
    """Today's 100 % shot: the scene renderer frames the kit by the picture's size in pixels, so
    the 200 % shot frames it closer than a 100 % window does — the board shows what 100 % shows."""
    return (ES_SHOTS / f"tympanum-{theme}-100.png") if LANG == "es" else today(UNIT, theme, 100)


def stage(s, theme):
    """Today's stage — arch, curtain shading, footlights, the room chip, *Show mics*, the hover
    tag and the kit picture — cropped from today's 100 % shot in this theme and language, pixel
    for pixel; only the tag line at its foot is re-set at 11 px (today 9.5 px), same words."""
    WORK.mkdir(parents=True, exist_ok=True)
    out = WORK / f"tympanum-stage-{theme}-{LANG}.png"
    x0, y0, x1, y1 = STAGE
    Image.open(stage_src(theme)).convert("RGB").crop((x0, y0, x1, y1)).save(out)
    s.image(x0, y0, x1 - x0, y1 - y0, out)
    tag = f"{L('modelled_word')} · {L('tympanum.kit.studio.tag')} · {L('tympanum.tag_about', pieces=12, mics=12)}"
    w = tw(tag, 11, SANS, 500) + 24
    s.rect(233, 439, w, 25, 12.5, fill=PILL)
    s.text(233 + 12, 455.5, tag, 11, PILL_INK, SANS, 500)


# ------------------------------------------------------------------ the kits (left)
RECORDED = [("Gogodze Phu Vol. II", "CC0-1.0", "484 MB"), ("Big Rusty Drums", "CC0-1.0", "707 MB"),
            ("Virtuosity Drums", "CC0-1.0", "1.5 GB")]


def kits(s):
    x, r = 14, LEFT_W - 6
    s.text(x, 57, L("tympanum.kits"), 19, LABEL, SANS, 600)
    s.rect(r - 30, 37, 30, 28, 4, fill=s.lin([(0, BTN_HI), (1, BTN)]), stroke=EDGE, sw=1)
    s.circle(r - 16, 49, 4.5, fill="none", stroke=LABEL, sw=1.5)
    s.line(r - 12.6, 52.4, r - 9.5, 55.5, LABEL, 1.6)
    tx = x
    for i, k in enumerate(("tympanum.kits.all", "tympanum.kits.recorded", "tympanum.kits.modelled")):
        wd = L(k)
        ww = tw(wd, 12, SANS, 600 if i == 0 else 500)
        s.text(tx, 87, wd, 12, LABEL if i == 0 else DIM, SANS, 600 if i == 0 else 500)
        if i == 0:
            s.rect(tx, 92, ww, 2.5, 1, fill=BRASS)
        tx += ww + 20
    s.line(x, 96, r, 96, TRACK, 1, op=0.6)

    def group(y, key, note_key):
        """A group's heading with its note beside it, or on the next line when they do not fit
        side by side (Spanish): returns how far the rows below move down."""
        head, note = L(key), L(note_key)
        if tw(head.upper(), 11.5, SANS, 600, 0.12) + 10 + tw(note, 11, SANS, 400) <= r - x:
            heading(s, x, y, head, note, r)
            return 0
        heading(s, x, y, head)
        s.text(x, y + 15, note, 11, DIM, SANS, 400)
        return 15

    dy = group(116, "tympanum.kits.modelled", "tympanum.kits.modelled_note")
    s.rect(4, 128 + dy, 3, 34, 1.5, fill=BRASS)
    s.text(x, 143 + dy, L("tympanum.kit.studio"), 14, LABEL, SANS, 600)
    about = lambda k: L("tympanum.kits.modelled_about", style=L(k), pieces=12, mics=12)
    s.text(x, 159 + dy, about("tympanum.kit.studio.about"), 11, DIM, SANS, 400)
    sw_ = r - x
    s.rect(x, 168 + dy, sw_, 24, 4, fill=mix(GROUND, "#000000", 0.25) if THEME != "paper" else mix(GROUND, "#ffffff", 0.35),
           stroke=EDGE, sw=1)
    s.rect(x + 2, 170 + dy, sw_ / 2 - 2, 20, 3, fill=SEL if THEME != "paper" else "#ffffff")
    s.text(x + sw_ / 4, 184 + dy, L("tympanum.voice.generated"), 12, LABEL, SANS, 600, "middle")
    s.text(x + 3 * sw_ / 4, 184 + dy, L("tympanum.voice.hybrid"), 12, DIM, SANS, 500, "middle")
    g6 = L("tympanum.kits.get", size="6 MB")
    button(s, x, 198 + dy, tw(g6, 11.5, SANS, 500) + 30, 24, g6, icon="get", size=11.5)
    s.text(x, 245 + dy, L("tympanum.kit.jazz"), 13, LABEL, SANS, 600)
    s.text(x, 261 + dy, about("tympanum.kit.jazz.about"), 11, DIM, SANS, 400)
    # Recorded: each kit on two lines (name; licence and its Get · size), every button alike
    dy += group(291 + dy, "tympanum.kits.recorded", "tympanum.kits.recorded_note")
    rec = RECORDED + [("DRSKit, " + ("every microphone" if LANG == "en" else "cada micrófono"), "CC-BY-4.0", "2.8 GB")]
    y = 298 + dy
    pitch = min(50.0, (522 - y) / len(rec))     # the rows take the room there is (50 in English)
    for name, lic, size in rec:
        s.text(x, y + 15, name, 12.5, LABEL, SANS, 600)
        s.text(x, y + 36, lic, 11, DIM, SANS, 400)
        label = L("tympanum.kits.get", size=size)
        bw = tw(label, 11.5, SANS, 500) + 30
        button(s, r - bw, y + 21, bw, 22, label, icon="get", size=11.5)
        y += pitch
    assert y <= 522.5, f"the kits list runs into the models: {y}"
    # the experimental models: real switches
    s.line(x, 526, r, 526, TRACK, 1, op=0.6)
    for i, k in enumerate(("tympanum.model_7", "tympanum.model_6")):
        yy = 546 + i * 25
        s.text(x, yy, L(k), 12, LABEL, SANS, 500)
        switch(s, r - 30, yy - 12, False)
    s.line(x, 580, r, 580, TRACK, 1, op=0.6)
    s.text(x, 599, L("tympanum.kits.on_disk", size="0 MB"), 11.5, DIM, SANS, 400)
    s.text(r, 599, L("tympanum.kits.manage"), 12, LABEL, SANS, 600, "end")


# ------------------------------------------------------------------ the pieces row
# (key, MIDI key, kind, centre x, disc radius): today's true sizes and places (tympanum_row.rs).
PIECES = [("kick", "C2 · 36", "kick", 257, 32), ("snare", "D2 · 38", "snare", 328, 27),
          ("tom1", "C3 · 48", "tom", 383, 17), ("tom2", "A2 · 45", "tom", 433, 19),
          ("floor1", "G2 · 43", "tom", 489, 22), ("floor2", "F2 · 41", "tom", 550, 25),
          ("hihat", "F#2 · 42", "cym", 613, 22), ("crash1", "C#3 · 49", "cym", 674, 25),
          ("crash2", "A3 · 57", "cym", 742, 28), ("ride", "D#3 · 51", "cym", 816, 31),
          ("splash", "G3 · 55", "cym", 880, 15), ("china", "E3 · 52", "cym", 942, 28)]
ROW_CY = 537


def drum(s, cx, cy, r, kind):
    """A piece seen from above, as the row draws it: a hoop with its lugs round a coated head
    (the kick's head black with its port), a cymbal's brass in grooves round its bell."""
    s.circle(cx, cy + 1.5, r, fill="#000", op=0.45)
    if kind == "cym":
        s.circle(cx, cy, r, fill=s.rad([(0, "#f1cf7c"), (0.55, "#d2a548"), (1, "#a77a2a")], cx=0.42, cy=0.38, r=0.75))
        for k in range(1, 5):
            s.circle(cx, cy, r * (0.28 + 0.17 * k), fill="none", stroke="#7a5518", sw=0.8, op=0.45)
        s.circle(cx, cy, r * 0.24, fill=s.rad([(0, "#f6dc98"), (1, "#c6973c")]), stroke="#7a5518", sw=0.8)
        s.circle(cx, cy, max(1.6, r * 0.06), fill="#3a2a10")
        return
    s.circle(cx, cy, r, fill=s.lin([(0, "#e3e6ea"), (1, "#8c929c")]))            # the hoop
    n = 8 if r > 20 else 6
    for i in range(n):
        lx, ly = pt(cx, cy, r - 2.2, 2 * math.pi * i / n - math.pi / 2)
        s.circle(lx, ly, max(1.4, r * 0.07), fill=LUG)
    s.circle(cx, cy, r - 4.2, fill=HEAD_EDGE)                                    # the shell's edge
    if kind == "kick":
        s.circle(cx, cy, r - 6, fill=s.rad([(0, "#3a3e46"), (1, "#15171b")], cx=0.4, cy=0.35))
        s.circle(cx, cy, r * 0.62, fill="none", stroke=RIM, sw=1.2)
        s.circle(cx + r * 0.3, cy - r * 0.3, r * 0.14, fill="#0a0b0d", stroke="#e8e8e8", sw=1.2)
    else:
        s.circle(cx, cy, r - 6, fill=s.rad([(0, "#fbf7ee"), (1, HEAD_CREAM)], cx=0.42, cy=0.38))
        s.circle(cx, cy, (r - 6) * 0.55, fill="none", stroke="#c9bfa8", sw=0.8)


def pieces_row(s):
    for key, midi, kind, cx, r in PIECES:
        chosen = key == "snare"
        if chosen:
            s.circle(cx, ROW_CY, r + 4.5, fill="none", stroke=BRASS, sw=2.6)
            s.circle(cx, ROW_CY, r + 8, fill="none", stroke=BRASS, sw=4, op=0.18)
        drum(s, cx, ROW_CY, r, kind)
        ny = ROW_CY + r + (17 if chosen else 15)
        s.text(cx, ny, L(f"tympanum.piece.{key}"), 12.5, BRASS_T if chosen else LABEL, SANS, 600, "middle")
        s.text(cx, ny + 13, midi, 11, DIM, SANS, 400, "middle")


# ------------------------------------------------------------------ the piece (right)
ARTICULATIONS = [("center", "D2", "38"), ("rimshot", "E2", "40"), ("sidestick", "C#2", "37"), ("flam", "G6", "91"),
                 ("drag", "G#6", "92"), ("buzz", "A6", "93"), ("roll", "A#6", "94")]


def wrap(text, size, width, weight=400):
    """The words in lines no wider than `width` (as the panel wraps them)."""
    out, cur = [], ""
    for wd in text.split(" "):
        nxt = (cur + " " + wd).strip()
        if cur and tw(nxt, size, SANS, weight) > width:
            out.append(cur)
            cur = wd
        else:
            cur = nxt
    return out + ([cur] if cur else [])


def piece_panel(s):
    x, r = RIGHT_X + 4, W - 12
    s.text(x, 58, L("tympanum.piece.snare"), 21, LABEL, SANS, 600)
    s.text(x, 75, L("tympanum.size_in", d=14, depth=6.5), 11, DIM, SANS, 400)
    hw = tw(L("tympanum.hear"), 12, SANS, 500) + 36
    button(s, r - hw, 40, hw, 28, L("tympanum.hear"), icon="hear")
    heading(s, x, 100, L("tympanum.articulations"), L("tympanum.key"), r)
    s.line(x, 106, r, 106, TRACK, 1, op=0.6)
    y = 109
    for i, (k, note, num) in enumerate(ARTICULATIONS):
        if i == 0:
            s.rect(x - 4, y, r - x + 8, 21, 4, fill=SEL)
        s.poly([(x + 3, y + 6.5), (x + 9, y + 10.5), (x + 3, y + 14.5)], fill=BRASS if i == 0 else DIM, closed=True)
        s.text(x + 17, y + 15, L(f"tympanum.art.{k}"), 12, LABEL, SANS, 600 if i == 0 else 500)
        s.text(r - 30, y + 15, note, 11, LABEL if i == 0 else DIM, MONO, 400, "end")
        s.text(r, y + 15, num, 11, LABEL if i == 0 else DIM, MONO, 400, "end")
        y += 21
    for j, line in enumerate(wrap(L("tympanum.modelled_note"), 11, r - x)[:3]):
        s.text(x, y + 15 + 14 * j, line, 11, DIM, SANS, 400)
    # where it is struck
    heading(s, x, 316, L("tympanum.struck"), L("tympanum.struck_hint"), r)
    hx, hy, hr = x + 44, 364, 42
    drum(s, hx, hy, hr, "snare")
    s.circle(hx, hy, (hr - 6) * 0.85, fill="none", stroke="#9a8f78", sw=0.8, extra=' stroke-dasharray="2 2"')
    data_open(s)
    sp = hx + 0.3 * hr       # the model's own spot for the snare at «from centre +0 %» (today's face)
    s.circle(sp, hy - 1, 7, fill="#d84a2a", op=0.25)        # the spread round it (±6 %)
    s.circle(sp, hy - 1, 3.6, fill="#d84a2a")
    data_close(s)
    sx = x + 98
    s.text(sx, 336, L("tympanum.from_centre"), 11.5, LABEL, SANS, 500)
    slider(s, sx, 350, r - sx - 50, 0.5)
    vwell(s, r - 44, 341, 44, "+0", "%", h=18, anchor="start")
    s.text(sx, 372, L("tympanum.spread"), 11.5, LABEL, SANS, 500)
    slider(s, sx, 386, r - sx - 50, 0.06)
    vwell(s, r - 44, 377, 44, "±6", "%", h=18, anchor="start")
    s.text(sx, 409, L("tympanum.last_hit"), 11.5, LABEL, SANS, 500)
    s.text(r - 4, 409, "—", 12, LABEL, SANS, 600, "end")
    # sound: four footlight knobs at full size, each cell as wide as its word (today's way)
    heading(s, x, 434, L("tympanum.sound"))
    s.line(x + tw(L("tympanum.sound").upper(), 11.5, SANS, 600, 0.12) + 10, 430, r, 430, TRACK, 1, op=0.6)
    words = [L(k) for k, *_ in SOUND]
    need = [max(tw(wd, 11.5, SANS, 500) + 6, 48) for wd in words]
    extra = (r - x - sum(need)) / 4
    assert extra > -2, f"the Sound labels do not fit: {sum(need):.0f} > {r - x}"
    cx = x
    for (k, val, unit, v, d), nd, wd in zip(SOUND, need, words):
        cw = nd + extra
        knob_cell(s, cx + cw / 2, 440, wd, 15, val, unit, v, d, ww=min(cw - 6, 58))
        cx += cw
    # heard by
    heading(s, x, 551, L("tympanum.heard_by"))
    s.text(r, 551, L("tympanum.open_mixer"), 12, BRASS_T, SANS, 600, "end")
    names = [L(f"tympanum.mic_name.{m}") for m in ("snare_top", "overheads", "room_near", "mono_room")]
    lines, cur = [], ""
    for i, nm in enumerate(names):          # broken only between the mics' names
        piece = nm + ("," if i < len(names) - 1 else "")
        nxt = (cur + " " + piece).strip()
        if cur and tw(nxt, 11.5, SANS, 400) > r - x:
            lines.append(cur)
            cur = piece
        else:
            cur = nxt
    lines.append(cur)
    for j, line in enumerate(lines[:2]):
        s.text(x, 569 + 15 * j, line, 11.5, LABEL, SANS, 400)


# ------------------------------------------------------------------ the console (foot)
def two_lines(text, size=11.5):
    """A switch's words on two lines, split where the two halves are closest in width."""
    wd = text.split(" ")
    best = None
    for i in range(1, len(wd)):
        a, b = " ".join(wd[:i]), " ".join(wd[i:])
        m = max(tw(a, size, SANS, 500), tw(b, size, SANS, 500))
        if best is None or m < best[0]:
            best = (m, a, b)
    return best[1], best[2], best[0]


def console(s):
    """Feel, Hi-hat pedal and Kit in one low band (round 49), 10 px taller: sliders with a real
    track, thumb and their value's well; switches; the Kit knobs at 40 px with their values."""
    top, r = CONSOLE_Y, W - 12
    r1, r2 = top + 25, top + 52          # the two rows' baselines
    x = 14

    def group_title(x, key, note_key, **kw):
        title, note = L(key), L(note_key, **kw)
        s.text(x, top + 32, title, 15, LABEL, SANS, 600)
        s.text(x, top + 49, note, 11, DIM, SANS, 400)
        return x + max(tw(title, 15, SANS, 600), tw(note, 11, SANS, 400)) + 14

    def divider(x):
        s.line(x, top + 12, x, top + 66, TRACK, 1, op=0.55)

    def toggle(x, key, on):
        a, b, w = two_lines(L(key))
        switch(s, x, top + 31, on)
        s.text(x + 38, top + 36, a, 11.5, LABEL, SANS, 500)
        s.text(x + 38, top + 50, b, 11.5, LABEL, SANS, 500)
        return x + 38 + w

    # Feel
    lx = group_title(x, "tympanum.feel", "tympanum.feel_note")
    labels = [L("tympanum.timing"), L("tympanum.strength")]
    sx = lx + max(tw(t, 11.5, SANS, 500) for t in labels) + 10
    for lab, yb, val, unit in ((labels[0], r1, "0", "ms"), (labels[1], r2, "±0", "%")):
        s.text(lx, yb, lab, 11.5, LABEL, SANS, 500)
        slider(s, sx, yb - 4, 92, 0.0)
        vwell(s, sx + 100, yb - 13, 46, val, unit, size=11.5, h=18, anchor="start")
    x = toggle(sx + 162, "tympanum.never_twice", True) + 14
    divider(x)
    # Hi-hat pedal
    x += 14
    lx = group_title(x, "tympanum.pedal", "tympanum.pedal_note", cc=4)
    op = L("tympanum.openness")
    sx = lx + tw(op, 11.5, SANS, 500) + 10
    s.text(lx, r1, op, 11.5, LABEL, SANS, 500)
    slider(s, sx, r1 - 4, 96, 0.15, fill_from=0.0)
    vwell(s, sx + 104, r1 - 13, 46, "15", "%", size=11.5, h=18, anchor="start")
    keys = [L(f"tympanum.open.{k}") for k in ("tight", "closed", "half", "open")]
    kx0, kx1 = lx, sx + 150
    kw = (kx1 - kx0 - 3 * 4) / 4
    for i, k in enumerate(keys):
        bx = kx0 + i * (kw + 4)
        button(s, bx, top + 40, kw, 22, k, size=11.5 if tw(k, 12, SANS, 500) < kw - 8 else 11)
    x = toggle(kx1 + 16, "tympanum.foot_chick", True) + 14
    divider(x)
    # Kit
    x += 14
    lx = group_title(x, "kit_word", "tympanum.kit_card_note")
    words = [L(k) for k, *_ in KIT]
    need = [max(tw(wd, 11.5, SANS, 500) + 10, 52) for wd in words]
    extra = max(0.0, (r - lx - sum(need)) / 3)
    cx = lx
    for (k, val, unit, v, d), nd, wd in zip(KIT, need, words):
        cw = nd + extra
        c = cx + cw / 2
        s.text(c, top + 13, wd, 11.5, LABEL, SANS, 500, "middle")
        knob(s, c, top + 35, 14, v, d)
        vwell(s, c, top + 57, min(cw - 4, 56), val, unit, size=11.5, h=17)
        cx += cw
    assert cx <= r + 1, f"the console overflows: {cx:.0f} > {r}"
    return cx


# ------------------------------------------------------------------ the board
def es_frame(theme):
    """The shell from today's Spanish 200 % shot (header in Spanish: Mezcla, Matriz…), halved."""
    big = Image.open(ES_SHOTS / f"tympanum-{theme}-200.png").convert("RGB")
    w, h = big.size[0] // 2, big.size[1] // 2
    im = big.resize((w, h), Image.LANCZOS)
    hp, fp = WORK / f"tympanum-{theme}-es-header.png", WORK / f"tympanum-{theme}-es-footer.png"
    im.crop((0, 0, w, HEAD)).save(hp)
    im.crop((0, h - FOOT, w, h)).save(fp)
    s = Svg(w, h, GROUND)
    s.image(0, 0, w, HEAD, hp)
    s.image(0, h - FOOT, w, FOOT, fp)
    return s


def option_a(theme="slate", lang="en"):
    global LANG
    LANG = lang
    use(theme)
    s = frame(UNIT, GROUND, theme=theme, header=HEAD, footer=FOOT) if lang == "en" else es_frame(theme)
    ground(s)
    stage(s, theme)
    kits(s)
    pieces_row(s)
    piece_panel(s)
    console(s)
    LANG = "en"
    return s


def pairs():
    return [
        ("words on the ground", LABEL, GROUND, "text"), ("dim words on the ground", DIM, GROUND, "text"),
        ("brass headings on the ground", BRASS_T, GROUND, "text"), ("words on the console", LABEL, CONSOLE, "text"),
        ("dim words on the console", DIM, CONSOLE, "text"), ("a value in its well", LABEL, WELL, "text"),
        ("a unit in its well", DIM, WELL, "text"), ("a button's word", LABEL, BTN, "text"),
        ("the chosen articulation", LABEL, SEL, "text"), ("the stage's tag", PILL_INK, PILL, "text"),
        ("the chosen piece's name", BRASS_T, GROUND, "text"), ("Open the mixer", BRASS_T, GROUND, "text"),
        ("a slider's track on the console", TRACK, CONSOLE, "ui"), ("a slider's track on the ground", TRACK, GROUND, "ui"),
        ("a slider's thumb ring on the console", THUMB_RING, CONSOLE, "ui"), ("a slider's thumb ring on the ground", THUMB_RING, GROUND, "ui"),
        ("a slider's brass fill on its track", BRASS, CONSOLE, "ui"),
        ("an off switch's edge on the ground", SW_EDGE, GROUND, "ui"), ("an off switch's thumb on its track", SW_EDGE, SW_OFF, "ui"),
        ("an on switch on the console", BRASS, CONSOLE, "ui"), ("an on switch's thumb on brass", GROUND, BRASS, "ui"),
        ("a knob's brass rim on the ground", RIM, GROUND, "ui"), ("a knob's brass rim on the console", RIM, CONSOLE, "ui"),
        ("a knob's track on the ground", KTRACK, GROUND, "ui"), ("a knob's track on the console", KTRACK, CONSOLE, "ui"),
        ("a knob's pointer on its dome", "#f3eee2", KNOB, "ui"), ("the default's notch on the ground", DIM, GROUND, "ui"),
        ("the chosen piece's brass ring", BRASS, GROUND, "ui"), ("the console's rule", RULE, CONSOLE, "decor"),
    ]


EXTRA = [("tympanum-A-es.png", "A en español (Slate): las palabras del locale, medidas")]

TEXT = dict(
    hoy_es="La cara «Proscenio» que aprobaste en la ronda 49: la batería en su escenario (arco, telón, candilejas, "
           "el nombre pintado en el parche del bombo), la lista de kits a la izquierda, la fila de piezas a su "
           "tamaño real, la pieza elegida a la derecha y la consola abajo. Lo que la dejaba en 9.2: las perillas de "
           "Sonido y de Kit se ven de unos 28 px; los deslizadores de Sensación, Apertura y «dónde se golpea» son "
           "hilos con el valor lejos; los interruptores de los modelos 6 y 7 son dos puntos; las líneas de los kits, "
           "las teclas de la fila, la nota de articulaciones y la etiqueta del escenario quedan en 9.5–10 px; un hueco "
           "muerto en la columna de kits; DRSKit pierde su «Bajar» por falta de sitio.",
    piel_es="Se conserva: el escenario de latón sobre azul noche (Paper: el fondo claro del tema, el latón en bronce "
            "oscuro), las perillas de candileja (cúpula negra, aro de latón, arco de latón), los rótulos de latón "
            "espaciados, las piezas vistas desde arriba; y el escenario tal cual, píxel por píxel.",
    A_es="La misma cara, pulida. El escenario no cambia (la imagen de hoy, sin tocar). La consola crece 10 px (se "
         "los da la fila de piezas, cuyos discos conservan su tamaño real) para que las perillas de Kit midan 40 px "
         "con su valor debajo; las de Sonido de la pieza también a 40 px, cada celda tan ancha como su palabra (como "
         "hoy). Deslizadores con pista de 4 px, botón de 14 px y su valor en un pozo al final. Los modelos "
         "experimentales con interruptores de verdad. Cada palabra a 11 px o más. Cada kit grabado en dos líneas "
         "(nombre; licencia y su «Bajar · tamaño»), así todos los botones dicen lo mismo. Sin B: no encontré una "
         "alternativa que valga tu elección frente a la cara aprobada.",
    why_es="Es la cara que aprobaste, con lo medido que la dejaba bajo 10 corregido y nada más.",
    fault_en="the approved round-49 face at 9.2 (C5 P5 K4 D5 L4): the Sound and Kit knobs ≈ 28 px visible; the Feel, "
             "Openness and «where it is struck» sliders hairlines with their values far off; the experimental model "
             "switches dots; kit lines, licences, notes, the row's keys, the articulations' note and the stage's tag "
             "at 9.5–10 px; a dead gap in the kits column; DRSKit's button dropping «Get» for room",
    A_en="«Proscenium, polished»: the same face. The stage untouched (today's pixels). The console 10 px taller (the "
         "piece row gives them; its discs keep their true sizes), so the Kit knobs stand at 40 px with their values "
         "under them; the piece's Sound knobs at 40 px too, each cell as wide as its word (as today); sliders with a "
         "4-px track, a 14-px thumb and their value in a well at their end; real switches for the experimental "
         "models; every word ≥ 11 px; each recorded kit on two lines (name; licence and its Get · size), so every "
         "button says the same; no B",
    why_en="the approved face, with what measured under 10 fixed and nothing else",
)

PASSES = [
    dict(n=1, lenses=(5, 5, 4, 5, 4), score=9.2,
         changed=["today: the round-49 «Proscenium» face as built (approved 2026-12-15), at its calibration score — "
                  "the starting point"],
         still=["K: the Sound knobs (Tune, Damping, Wires, Level) and the Kit knobs ≈ 28 px visible; the Feel, "
                "Openness and struck sliders 2-px hairlines with their values 30–40 px away; the model 6/7 switches "
                "two grey dots",
                "L: the kits' lines and licences, the notes («instant · no download»), the row's keys (C2 · 36), "
                "the articulations' note and the stage's tag at 9.5–10 px; ≈ 70 px of dead space in the kits column; "
                "DRSKit's button reads «2.8 GB» where the others read «Get · …» (the long name took its room)"]),
    dict(n=2, lenses=(5, 5, 5, 4, 4), score=9.2,
         changed=["first board: the stage today's pixels; the kits column, the pieces row, the piece's panel and the "
                  "console redrawn round it with every word ≥ 11 px; the console 10 px taller (the row gives them) so "
                  "the Kit knobs reach 40 px; the Sound knobs at 40 px; sliders with a 4-px track, a 14-px thumb and "
                  "their value's well; real switches; each recorded kit on two lines with its Get · size"],
         still=["the stage was cropped from the 200 % shot, whose scene the renderer frames closer than a 100 % "
                "window does (the kit drawn bigger): the board must show what 100 % shows",
                "Spanish: «MODELADOS» and «GRABADOS» ran into their notes; the four Sound labels touched "
                "(«Amortiguación» 79 px in a 56-px cell)",
                "contrast: the slider and knob tracks 1.6–2.7:1 in the three themes, Paper's brass rim 2.1:1",
                "«Heard by» broke inside a mic's name («Mono / Room»)"]),
    dict(n=3, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["the stage cropped from today's 100 % shot, pixel for pixel: the kit framed exactly as a user sees it",
                  "a group's note goes under its heading when the two do not fit side by side (Spanish), the "
                  "recorded rows taking the room there is (50 px in English, 48 in Spanish)",
                  "the Sound cells as wide as their words, as today's code lays them; Damping's Spanish label the "
                  "locale's own short form «Amortig.» (make.damping)",
                  "tracks, thumbs' rings and Paper's rim retuned: 87 pairs in Slate, Paper and Night, none below the "
                  "bar (text ≥ 4.5:1, marks ≥ 3:1)",
                  "«Heard by» wraps between the mics' names only",
                  "measure2 in Slate, Paper and Night: covered none; smallest text 11 px; Sound knobs 43 px, Kit "
                  "knobs 41 px visible; the struck head 84 px; the only rounds under 36 px are the Tom 1 and Splash "
                  "discs (34 and 30 px), the pieces at their true sizes — a piece's target is its whole column "
                  "(round 49); densest 200 × 200 the struck section and the articulations (34 items against a "
                  "median of 11): the piece's own controls, earned"],
         still=["for code: Damping's Spanish label needs the short key (tympanum.damp.short = Amortig.); the console's "
                "10 px come from the pieces row (its discs keep their sizes)"]),
    dict(n=4, lenses=(5, 5, 5, 5, 5), score=10.0,
         changed=["my review, trying to withdraw the 10: today's face against A control by control — the kits list "
                  "(tabs, both groups, Generated/Hybrid, Get · 6 MB, four recorded kits, models 7 and 6, on disk, "
                  "Manage…), the stage, the twelve pieces with the snare's ring, the piece (name, size, Hear, seven "
                  "articulations with keys, the note, the struck head and its spot, From centre, Spread, Last hit, "
                  "four Sound knobs, Heard by, Open the mixer), the console (Timing, Strength, Never the same hit "
                  "twice, the pedal's controller, Openness, four keys, Foot chick, Kit Tune, Ring, Level): all there, "
                  "every turn and default from cantus-core (all at their defaults: no value arc, the Level notches "
                  "shown), every switch in today's state",
                  "read at 100 % in Slate, Paper and Night in full and at 2× in the details; the Spanish board too: "
                  "no word on a line, none touching"],
         still=["nothing I know to change on the board; the stage's tag pill is 50 px longer than today's (the same "
                "words at 11 px), over the picture's floor as today's is",
                "for code: Damping's Spanish short key (tympanum.damp.short = Amortig.); the console 10 px taller"]),
]


def main():
    for th in ("slate", "paper", "night"):
        save(option_a(th), UNIT, "A" if th == "slate" else f"A-{th}")
    save(option_a("slate", "es"), UNIT, "A-es")
    use("slate")
    standard_sheets(UNIT, NAME_ES, PICK, DIRS,
                    [("slate", (0, 29, 216, 609), "Slate: los kits"),
                     ("slate", (976, 29, 1219, 609), "Slate: la pieza (Sonido a 40 px)"),
                     ("paper", (0, 606, 610, 687), "Paper: la consola, Sensación y pedal"),
                     ("night", (610, 606, 1219, 687), "Night: la consola, el Kit")],
                    note="Misma ventana (1219 × 711) y marco real; el escenario es la imagen de hoy, sin tocar.")


if __name__ == "__main__":
    main()
