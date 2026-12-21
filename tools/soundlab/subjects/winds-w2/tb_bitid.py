"""Round 11 (`docs/winds/w2-brass.md` section 11): a version's bit identity. One note's three
renders written again exactly as `deep_w2.models` writes them (0.5 x peak, `soundlab.audio`) and
compared byte for byte with the stored ones under W2_OUT's `renders/<tag>/`. A change to the
model's code that is meant to leave a version alone must print IDENTICAL for its 21 cells.

    python -I tb_bitid.py trombone:v27 41        # one process per note, 41 46 50 55 60 65 70
"""
import sys
import tempfile
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import w2common as C  # noqa: E402
import deep_w2 as D  # noqa: E402
from soundlab import audio  # noqa: E402


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    model, midi = argv[0], int(argv[1])
    inst = model.split(":")[0]
    fn = D.renderer(model)
    bad = 0
    for dyn in D.DYNS:
        ref = C.OUT / "renders" / D.tag(model) / f"{inst}-{midi}-{dyn}.wav"
        y, _ = fn(midi, dyn, D.DUR)
        y = np.asarray(y, float)
        t = Path(tempfile.gettempdir()) / f"tb-bitid-{D.tag(model)}-{midi}-{dyn}.wav"
        audio.write(t, (0.5 * y / (np.max(np.abs(y)) or 1.0))[:, None], D.SR)
        same = ref.exists() and t.read_bytes() == ref.read_bytes()
        bad += not same
        print(f"{model} {midi} {dyn}: {'IDENTICAL' if same else 'DIFFERENT' if ref.exists() else 'NO STORED RENDER'}",
              flush=True)
        t.unlink()
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
