from PIL import Image, ImageDraw, ImageFont
import sys
R = "F:/projects/daw-r47/integration/"
D = "C:/projects/daw-r47/design/drum-grid/"
S = R + "research/ui/screenshots/"
top = [
    ("Hoy (grid-night-es-100)", R + "docs/round47/drummer/built/grid-night-es-100.png"),
    ("A · Filas serenas", D + "A-night.png"),
    ("B · Pads y pasos", D + "B-night.png"),
]
refs = [
    ("FL Studio · Channel rack (38)", S + "fl-studio/38-channel-rack-loop-starter-closeup.png"),
    ("FL Studio · Channel rack (12)", S + "fl-studio/12-channel-rack-annotated.png"),
    ("Bitwig · track headers", S + "bitwig-studio/crop-07-bws6-track-headers.png"),
    ("Ableton · MIDI clip view", S + "ableton-live/clip-view-midi.png"),
]
W1 = 900   # width of each top cell
H2 = 420   # height of the reference row
PAD = 24
CAP = 30
BG = (20, 26, 36)
FG = (220, 226, 236)
try:
    font = ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", 20)
except Exception:
    font = ImageFont.load_default()

def fit_w(im, w):
    return im.resize((w, round(im.height * w / im.width)), Image.LANCZOS)

def fit_h(im, h):
    return im.resize((round(im.width * h / im.height), h), Image.LANCZOS)

tops = [(c, fit_w(Image.open(p).convert("RGB"), W1)) for c, p in top]
rs = [(c, fit_h(Image.open(p).convert("RGB"), H2)) for c, p in refs]
row1w = PAD + sum(im.width + PAD for _, im in tops)
row2w = PAD + sum(im.width + PAD for _, im in rs)
# shrink the reference row to the top row's width if it is wider
if row2w > row1w:
    k = (row1w - PAD * (len(rs) + 1)) / (row2w - PAD * (len(rs) + 1))
    rs = [(c, im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS)) for c, im in rs]
    row2w = PAD + sum(im.width + PAD for _, im in rs)
h1 = max(im.height for _, im in tops)
h2 = max(im.height for _, im in rs)
W = max(row1w, row2w)
H = PAD + CAP + h1 + PAD + CAP + h2 + PAD
out = Image.new("RGB", (W, H), BG)
dr = ImageDraw.Draw(out)
x = PAD
y = PAD
for c, im in tops:
    dr.text((x, y), c, fill=FG, font=font)
    out.paste(im, (x, y + CAP))
    x += im.width + PAD
x = PAD
y = PAD + CAP + h1 + PAD
for c, im in rs:
    dr.text((x, y), c, fill=FG, font=font)
    out.paste(im, (x, y + CAP))
    x += im.width + PAD
out.save(D + "compare.png")
print(out.size)
