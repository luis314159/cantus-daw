"""Renders a PDF's pages to PNG with an independent renderer (pdfium, through pypdfium2) —
what the score's PDF looks like to a reader that is not Cantus (round 45, `tab-staff`).

    python -I tools/score/pdf_png.py <pypdfium2-dir> <in.pdf> <out-prefix> [scale]

<pypdfium2-dir> is the unpacked pypdfium2 wheel (BSD-3/Apache-2.0; pdfium's own licence
inside), downloaded once outside the repository, e.g.

    python -I -m pip download pypdfium2 --no-deps --only-binary=:all: -d <downloads>
    (unzip the .whl into <downloads>/pdfium)

Writes <out-prefix>-p1.png, -p2.png … (scale 2 is 144 dpi). Needs nothing else: the PNG is
written here (zlib), no Pillow.
"""

import struct
import sys
import zlib


def write_png(path, width, height, stride, rgb_rows):
    raw = bytearray()
    for y in range(height):
        raw.append(0)
        raw.extend(rgb_rows[y * stride: y * stride + width * 3])

    def chunk(kind, data):
        c = struct.pack(">I", len(data)) + kind + data
        return c + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)

    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n")
        f.write(chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)))
        f.write(chunk(b"IDAT", zlib.compress(bytes(raw), 9)))
        f.write(chunk(b"IEND", b""))


def main():
    sys.path.insert(0, sys.argv[1])
    import pypdfium2 as pdfium  # noqa: E402

    pdf = pdfium.PdfDocument(sys.argv[2])
    prefix = sys.argv[3]
    scale = float(sys.argv[4]) if len(sys.argv) > 4 else 2.0
    for i in range(len(pdf)):
        page = pdf[i]
        bitmap = page.render(scale=scale, rev_byteorder=True, fill_color=(255, 255, 255, 255))
        w, h, stride = bitmap.width, bitmap.height, bitmap.stride
        buf = bytes(bitmap.buffer)
        fmt = bitmap.format  # 3 bytes per pixel (RGB) or 4 (RGBA/RGBx)
        n = len(buf) // (stride * h) if stride else 3
        bpp = stride // w if w else 3
        if bpp == 4:
            rows = bytearray()
            for y in range(h):
                row = buf[y * stride: y * stride + w * 4]
                out = bytearray(w * 3)
                out[0::3] = row[0::4]
                out[1::3] = row[1::4]
                out[2::3] = row[2::4]
                rows.extend(out)
            write_png("%s-p%d.png" % (prefix, i + 1), w, h, w * 3, rows)
        else:
            write_png("%s-p%d.png" % (prefix, i + 1), w, h, stride, buf)
        print("%s-p%d.png (%dx%d, format %s, %d)" % (prefix, i + 1, w, h, fmt, n))


main()
