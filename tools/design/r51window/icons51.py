"""The app's own icons (kit/icons_data.rs, approved round 39 and 44) placed on a board: each
drawing at the key height it was drawn for, its named inks set to tokens."""
import re
from pathlib import Path
from mixer51 import T

SRC = Path(__file__).resolve().parents[3] / "crates" / "cantus-ui" / "src" / "kit" / "icons_data.rs"
_D = {}
for m in re.finditer(r'\(\s*"(\w+)",\s*(\d+),\s*r#"(.*?)"#,\s*\)', SRC.read_text(encoding="utf-8"), re.S):
    _D[(m.group(1), int(m.group(2)))] = m.group(3)


def ink(t):
    return t if t.startswith("#") else T(t)


def app_icon(p, name, size, x, y, main="text.primary", second="text.secondary", rec="accent.record", cut="surface.well"):
    body = _D[(name, size)]
    m, s2, r, c = ink(main), ink(second), ink(rec), ink(cut)
    body = body.replace("var(--main)", m).replace("var(--second)", s2).replace("var(--rec)", r).replace("var(--cut)", c)
    cls = {"f1": f'fill="{m}"', "f2": f'fill="{s2}"', "fr": f'fill="{r}"', "s1": f'fill="none" stroke="{m}"',
           "s2": f'fill="none" stroke="{s2}"', "cut": f'fill="{c}"', "scut": f'fill="none" stroke="{c}"'}
    body = re.sub(r'class="(\w+)"', lambda mm: cls.get(mm.group(1), ""), body)
    p.els.append(f'<g transform="translate({p.X(x):.2f},{p.Y(y):.2f})">{body}</g>')


NAMES = sorted({k[0] for k in _D})
