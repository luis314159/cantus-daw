"""Round 51, Halitus: linear light to the screen (a filmic shoulder, hue kept)."""
import numpy as np
from PIL import Image


def curve(x):
    a, b, c, d, e = 2.51, .03, 2.43, .59, .14
    return np.clip(x * (a * x + b) / (x * (c * x + d) + e), 0, 1)


def srgb(x):
    x = np.clip(x, 0, 1)
    return np.where(x <= .0031308, 12.92 * x, 1.055 * x ** (1 / 2.4) - .055)


def rgba(im, ev=0.0):
    rgb, a = im[..., :3], np.clip(im[..., 3], 0, 1)
    un = rgb / np.maximum(a[..., None], 1e-4)
    un = np.where(a[..., None] > 1e-3, un, 0) * 2.0 ** ev * .90
    return np.dstack([srgb(curve(un)), a])


def save(im, path, ev=0.0, ground=(20, 17, 20)):
    q = rgba(im, ev)
    g = np.array(ground) / 255
    out = q[..., :3] * q[..., 3:] + g * (1 - q[..., 3:])
    Image.fromarray((out * 255 + .5).astype(np.uint8)).save(path)
