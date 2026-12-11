#!/usr/bin/env python3
"""Round 48's gate for the channel rack (ADR 0187): the app over the approved board 6, 1 px = 1 pt.

    cargo run -p cantus-ui --example shoot_rack -- <shots> board --lane --hover=82,227
    python tools/shots/rack_gate.py <shots> <out>

writes <out>/gate-{calm,night,paper}.png: the app above, the board below. Needs Pillow; run
from the root.
"""
import os
import sys

from PIL import Image

BOARD = "docs/round48/design/desk/6v2-rack-%s.png"
GREY = (128, 128, 128)


def main(src, out):
    os.makedirs(out, exist_ok=True)
    for look in ("calm", "night", "paper"):
        a = Image.open(f"{src}/board-{look}-es.png").convert("RGB")
        b = Image.open(BOARD % look).convert("RGB").crop((20, 62, 709, 374))
        o = Image.new("RGB", (max(a.width, b.width), a.height + b.height + 10), GREY)
        o.paste(a, (0, 0))
        o.paste(b, (0, a.height + 10))
        o.save(f"{out}/gate-{look}.png")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(sys.argv[1], sys.argv[2])
