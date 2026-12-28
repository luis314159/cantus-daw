"""OKLab, both ways. hexc(L, C, hue in radians) -> (hex, in the sRGB gamut?); fit() pulls the chroma in until it is."""
import math


def lab(h):
    r, g, b = [(c / 12.92 if c <= .04045 else ((c + .055) / 1.055) ** 2.4) for c in (int(h[i:i+2], 16) / 255 for i in (1, 3, 5))]
    l = (.4122214708*r + .5363325363*g + .0514459054*b) ** (1/3); m = (.2119034982*r + .6806995451*g + .1073969566*b) ** (1/3); s = (.0883024619*r + .2817188376*g + .6299787005*b) ** (1/3)
    return (.2104542553*l + .793617785*m - .0040720468*s, 1.9779984951*l - 2.428592205*m + .4505937099*s, .0259040371*l + .7827717662*m - .808675766*s)


def rgb(L, a, b):
    l = (L + .3963377774*a + .2158037573*b) ** 3; m = (L - .1055613458*a - .0638541728*b) ** 3; s = (L - .0894841775*a - 1.291485548*b) ** 3
    return [4.0767416621*l - 3.3077115913*m + .2309699292*s, -1.2684380046*l + 2.6097574011*m - .3413193965*s, -.0041960863*l - .7034186147*m + 1.707614701*s]


def hexc(L, C, h):
    lin = rgb(L, C * math.cos(h), C * math.sin(h))
    ok = all(-.0005 <= c <= 1.0005 for c in lin)
    f = lambda c: max(0, min(255, round(255 * (12.92*c if c <= .0031308 else 1.055 * max(c, 0) ** (1/2.4) - .055))))
    return "#%02X%02X%02X" % tuple(f(c) for c in lin), ok


def lch(h):
    L, a, b = lab(h)
    return L, math.hypot(a, b), math.atan2(b, a)


def fit(L, C, hue):
    while C > 0 and not hexc(L, C, hue)[1]:
        C -= .0005
    return hexc(L, max(C, 0), hue)[0]
