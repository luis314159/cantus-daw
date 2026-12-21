"""ground_ok.py <png> <calm|night|paper>: exit 0 if the export's ground is that look's surface.ink (a theme switch can lag)."""
import sys, json, os
from PIL import Image
L = {"calm": "Slate Lapis Calm", "night": "Slate Lapis Intense", "paper": "Slate Lapis Paper"}[sys.argv[2]]
D = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "tokens.json")))[L]
want = {**D["base"], **D["derived"]}["surface.ink"][:7].upper()
got = "#%02X%02X%02X" % Image.open(sys.argv[1]).convert("RGB").getpixel((3, 3))
print("ground", got, want)
sys.exit(0 if all(abs(int(got[i:i+2], 16) - int(want[i:i+2], 16)) <= 2 for i in (1, 3, 5)) else 1)
