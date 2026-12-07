# Round 46 (input-well, integration): after `bash tools/input-well/check.sh record 1,2,1-2 --out=<dir>`,
# check that the pair's take is its two mono inputs, sample for sample: L == In 1, R == In 2,
# and that In 1 and In 2 differ (two channels, not one copied).
#
#   python -I tools/input-well/compare_pair.py <dir>
#
# Reads 16/24-bit PCM and 32-bit float WAVs; no third-party module.
import struct, sys, glob, os

def read(path):
    b = open(path, "rb").read()
    if b[:4] != b"RIFF" or b[8:12] != b"WAVE":
        sys.exit("not a wav: " + path)
    i, fmt, data = 12, None, None
    while i + 8 <= len(b):
        cid, size = b[i:i + 4], struct.unpack("<I", b[i + 4:i + 8])[0]
        body = b[i + 8:i + 8 + size]
        if cid == b"fmt ":
            fmt = struct.unpack("<HHIIHH", body[:16])
        elif cid == b"data":
            data = body
        i += 8 + size + (size & 1)
    tag, ch, rate, _, align, bits = fmt
    if tag == 0xFFFE:
        tag = 3 if bits == 32 else 1  # WAVE_FORMAT_EXTENSIBLE: float at 32 bits, PCM below
    n = len(data) // align
    if bits == 32 and tag == 3:
        vals = struct.unpack("<%df" % (n * ch), data[:n * align])
    elif bits == 24:
        vals = [int.from_bytes(data[k:k + 3], "little", signed=True) / 8388608.0 for k in range(0, n * align, 3)]
    elif bits == 16:
        vals = [v / 32768.0 for v in struct.unpack("<%dh" % (n * ch), data[:n * align])]
    else:
        sys.exit("format %d/%d bits" % (tag, bits))
    return ch, [vals[c::ch] for c in range(ch)]

d = sys.argv[1]
f = {k: glob.glob(os.path.join(d, "strip0%d-*.wav" % k))[0] for k in (1, 2, 3)}
_, (a,) = read(f[1])
_, (b,) = read(f[2])
ch, (l, r) = read(f[3])
n = min(len(a), len(b), len(l))
def best(x, y):
    # the offset at which y matches x best (takes start together; allow a few blocks)
    res = []
    for off in range(-2048, 2049, 1):
        s = sum(1 for k in range(4096, min(n, 4096 + 20000)) if 0 <= k + off < n and x[k] == y[k + off])
        res.append((s, off))
    return max(res)
print("frames", n)
print("L vs In 1: equal samples %d of 20000 at offset %d" % best(a, l))
print("R vs In 2: equal samples %d of 20000 at offset %d" % best(b, r))
print("L vs In 2: equal samples %d of 20000 at offset %d" % best(b, l))
