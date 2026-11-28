#!/usr/bin/env python3
"""A ladder of surfaces at one hue, by WCAG luminance (round 43, polish).

    python tools/polish/ladder.py <hue> name=<luminance>:<saturation> ...

Prints `name=rrggbb,...` for `shoot_polish --tok=` (the HSL lightness that gives each
luminance is found by bisection, as `theme_slate_lapis::turned` finds it) and, on stderr,
each colour with its contrast to the one before.
"""
import colorsys
import sys


def lum(rgb):
    def f(v):
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = rgb
    return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)


def at(hue, sat, target):
    lo, hi = 0.0, 1.0
    for _ in range(40):
        mid = (lo + hi) / 2
        if lum(colorsys.hls_to_rgb(hue / 360, mid, sat)) < target:
            lo = mid
        else:
            hi = mid
    r, g, b = colorsys.hls_to_rgb(hue / 360, (lo + hi) / 2, sat)
    return "%02x%02x%02x" % (round(r * 255), round(g * 255), round(b * 255))


def main():
    hue = float(sys.argv[1])
    out, before = [], None
    for spec in sys.argv[2:]:
        name, rest = spec.split("=")
        target, sat = [float(v) for v in rest.split(":")]
        colour = at(hue, sat, target)
        note = "" if before is None else "  %.2f:1" % ((max(target, before) + 0.05) / (min(target, before) + 0.05))
        print(f"{name:16s} #{colour}{note}", file=sys.stderr)
        for n in name.split("+"):
            out.append(f"{n}={colour}")
        before = target
    print(",".join(out))


if __name__ == "__main__":
    main()
