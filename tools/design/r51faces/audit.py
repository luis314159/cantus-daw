"""Round 51's audit of every unit face: the scores, the ranking and the overview sheet.

Scores, 1–5 each, judged on the 100 % Slate Lapis shot beside the references
(research/ui/plugin-instrument-uis.md, research/fabfilter, research/ui/fl-look-2026-11):
C composition (one focal point, a silhouette of its own), P personality (its skin reads),
K controls (knob size and finish, hit targets, label/value units), D display (says what
the unit does, FabFilter-class clarity), L legibility and space (nothing empty, crowded,
cut or colliding). The total is out of 25, shown out of 10.

python audit.py  →  docs/round51/faces/00-auditoria.jpg
"""
from PIL import Image, ImageDraw

from common import OUT, SHOTS, font

# unit, family, C, P, K, D, L, note (es), note (en)
UNITS = [
    ("vibrans", "mod", 1, 1, 2, 2, 3, "Dos senos en un LCD pálido; la misma silueta que 5 hermanos; 5 perillas en un mar vacío",
     "two sines on a pale LCD; the same silhouette as five siblings; five knobs in empty space"),
    ("tremor", "mod", 2, 2, 2, 2, 2, "Papel con manchas que ensucia la curva; perillas pequeñas; nada de amplificador",
     "stained paper muddies the curve; small knobs; nothing of the amp it recalls"),
    ("fluctus", "mod", 2, 2, 2, 2, 3, "Una curva ocupa 2/3 de la ventana sin el sonido que moldea; controles en una tira",
     "one curve fills two thirds of the window without the sound it shapes; controls in a strip"),
    ("impetus", "dyn", 2, 3, 3, 1, 3, "Pantalla gris ilegible (dientes de sierra); rosa y lima chillones; lo esencial (Attack/Sustain) no domina",
     "an unreadable grey sawtooth display; garish pink and lime; Attack and Sustain do not lead"),
    ("tonsor", "dyn", 2, 3, 3, 2, 3, "No se ve lo que recorta: curva de transferencia vacía y barras; controles dispersos",
     "you never see what it cuts: an empty transfer curve and bars; scattered controls"),
    ("aula", "tone", 2, 3, 2, 3, 3, "Genérica: IR + lista + fila de perillas pequeñas", "generic: IR, list, a row of small knobs"),
    ("anulus", "mod", 2, 3, 2, 3, 3, "«Dos ciclos de LFO» otra vez; tarjetas con perillas chicas", "two LFO cycles again; small knobs in cards"),
    ("translatio", "mod", 2, 3, 2, 3, 3, "Igual silueta que Anulus; espectro sin escala clara", "Anulus's silhouette; a spectrum without a clear scale"),
    ("phasis", "mod", 2, 3, 2, 3, 3, "Igual silueta; tarjeta «Stages» medio vacía", "the same silhouette; a half-empty Stages card"),
    ("delay", "tone", 3, 3, 2, 3, 2, "Columna de lecturas como formulario; solo 4 perillas", "a column of readouts like a form; four knobs"),
    ("speculum", "tone", 3, 2, 3, 3, 2, "LCD salvia pálido en toda la ventana; poca jerarquía", "pale sage LCD everywhere; little hierarchy"),
    ("discrimen", "dyn", 2, 2, 3, 3, 3, "Barras turquesa/rosa sin jerarquía; tarjetas genéricas", "teal and pink bars without hierarchy; generic cards"),
    ("nitor", "tone", 3, 3, 2, 3, 2, "Gran zona oscura vacía; textos diminutos; perillas pequeñas", "a large empty dark area; tiny words; small knobs"),
    ("flexus", "mod", 2, 3, 3, 3, 3, "Silueta de la familia; la tarjeta Envelope casi siempre apagada", "the family's silhouette; an Envelope card mostly off"),
    ("saltus", "fx", 3, 3, 2, 3, 3, "Mucho negro vacío; perillas pequeñas abajo", "much empty black; small knobs at the foot"),
    ("exemplar", "inst", 3, 3, 2, 3, 3, "Rejilla densa de perillas pequeñas", "a dense grid of small knobs"),
    ("porta", "dyn", 3, 3, 3, 4, 2, "Muy densa; madera y gráficas compiten", "very dense; wood and graphs compete"),
    ("tonus", "tone", 3, 3, 3, 3, 3, "Rejilla de tono correcta; teclado y tarjetas sin peso", "a sound pitch grid; keys and cards without weight"),
    ("culmen", "dyn", 3, 3, 3, 4, 2, "Información rica pero apretada", "rich but cramped"),
    ("lamina", "inst", 3, 3, 3, 3, 3, "Pantallas grandes con poco dentro", "large displays with little in them"),
    ("fides", "inst", 3, 3, 3, 3, 3, "Papel y barras correctas; tarjetas genéricas", "paper and bars fine; generic cards"),
    ("pulsus", "inst", 3, 3, 3, 3, 3, "Rejilla de pads correcta; resto genérico", "pads fine; the rest generic"),
    ("fractus", "fx", 3, 3, 2, 4, 3, "Secuenciador claro; controles diminutos", "a clear sequencer; tiny controls"),
    ("rota", "fx", 3, 4, 2, 3, 3, "Gabinete bonito; mucha zona oscura vacía", "a fine cabinet; much empty dark space"),
    ("comparatio", "fx", 3, 4, 2, 4, 2, "Mucho texto pequeño", "a lot of small text"),
    ("spatium", "tone", 3, 3, 3, 4, 3, "Buena tabla de decay; tarjetas genéricas", "a good decay table; generic cards"),
    ("terminus", "dyn", 3, 3, 3, 4, 3, "Correcta; lecturas en tabla", "sound; readouts as a table"),
    ("sibilus", "dyn", 3, 3, 3, 4, 3, "Historia clara; el resto genérico", "a clear history; the rest generic"),
    ("latitudo", "tone", 3, 3, 3, 4, 3, "Buena; muchas tarjetas pequeñas", "good; many small cards"),
    ("fervor", "tone", 3, 3, 3, 4, 3, "Curva y armónicos claros", "curve and harmonics clear"),
    ("multiplex", "dyn", 3, 3, 3, 4, 3, "Pantalla rica; controles apretados", "a rich display; tight controls"),
    ("comprimo", "dyn", 3, 4, 3, 4, 2, "Carácter fuerte; muy densa", "strong character; very dense"),
    ("cribrum", "fx", 3, 3, 3, 4, 3, "Correcta", "sound"),
    ("lapsus", "fx", 3, 3, 3, 4, 3, "Correcta", "sound"),
    ("calor", "inst", 3, 3, 3, 4, 3, "Correcta; tarjetas genéricas", "sound; generic cards"),
    ("modulus", "inst", 3, 3, 3, 4, 3, "Correcta", "sound"),
    ("gravis", "inst", 3, 3, 3, 4, 3, "Correcta", "sound"),
    ("unda", "inst", 3, 3, 3, 4, 3, "Correcta", "sound"),
    ("loquax", "fx", 4, 4, 2, 4, 3, "Micrófono y bandas con carácter; controles chicos", "mic and bands with character; small controls"),
    ("lenis", "fx", 4, 4, 2, 4, 3, "Buen equipo; tira de controles diminuta", "good hardware; a tiny control strip"),
    ("purus", "fx", 4, 4, 2, 4, 3, "Buen banco; controles diminutos", "a good bench; tiny controls"),
    ("aequalis", "tone", 4, 3, 3, 5, 3, "La mejor pantalla de la casa", "the house's best display"),
    ("libra", "fx", 4, 4, 3, 4, 3, "Balanza con carácter", "a balance with character"),
    ("vetus", "fx", 4, 4, 3, 4, 3, "Casete con carácter", "a cassette with character"),
    ("caelum", "fx", 4, 5, 2, 4, 3, "Astrolabio bonito; controles chicos", "a fine astrolabe; small controls"),
    ("vinculum", "fx", 4, 5, 2, 4, 3, "Rack con carácter; banda inferior diminuta", "a rack with character; a tiny lower band"),
    ("cedo", "fx", 4, 5, 2, 4, 3, "Máquina con carácter; controles chicos", "a machine with character; small controls"),
    ("organum", "inst", 4, 4, 3, 4, 3, "Tiradores con carácter", "drawbars with character"),
    ("arca", "fx", 4, 5, 3, 4, 3, "Amplificador con carácter", "an amp with character"),
    ("chorda", "inst", 4, 4, 3, 5, 3, "Escena del piano", "the piano's scene"),
    ("arcus", "inst", 4, 5, 3, 5, 3, "Escena del violonchelo", "the cello's scene"),
    ("concentus", "mod", 5, 4, 4, 5, 4, "Aprobada en la ronda 49", "approved in round 49"),
    ("fragor", "fx", 5, 5, 4, 4, 4, "Aprobada en la ronda 49", "approved in round 49"),
    ("tympanum", "inst", 5, 5, 4, 5, 4, "Aprobada en la ronda 49", "approved in round 49"),
]

MOCKED = ["vibrans", "tremor", "fluctus", "impetus", "tonsor"]


def scored():
    rows = []
    for u, fam, c, p, k, d, l, es, en in UNITS:
        tot = c + p + k + d + l
        rows.append(dict(unit=u, fam=fam, c=c, p=p, k=k, d=d, l=l, total=tot, score=round(tot / 2.5, 1), es=es, en=en))
    rows.sort(key=lambda r: (r["total"], r["unit"]))
    return rows


def overview():
    rows = scored()
    cols, tw, th, gap = 6, 250, 160, 14
    top = 120
    W = cols * tw + (cols + 1) * gap
    nrows = (len(rows) + cols - 1) // cols
    H = top + nrows * (th + 46 + gap) + 40
    S = Image.new("RGB", (W, H), (236, 238, 242))
    d = ImageDraw.Draw(S)
    d.text((gap, 18), "Ronda 51 — auditoría de las caras: 54 unidades, de la peor a la mejor (Slate Lapis, 100 %)",
           fill=(20, 24, 30), font=font(30))
    d.text((gap, 64), "Puntuación /10 = composición + personalidad + controles + pantalla + legibilidad (1–5 cada una). "
           "Rojo: las 5 con maqueta en esta ronda · ámbar: el siguiente lote · verde: aprobadas.",
           fill=(60, 66, 76), font=font(18, "IBMPlexSans-Regular.ttf"))
    for i, r in enumerate(rows):
        x = gap + (i % cols) * (tw + gap)
        y = top + (i // cols) * (th + 46 + gap)
        im = Image.open(SHOTS / f"{r['unit']}-slate-100.png").convert("RGB")
        k = min(tw / im.width, th / im.height)
        im = im.resize((int(im.width * k), int(im.height * k)), Image.LANCZOS)
        if r["unit"] in MOCKED:
            col = (200, 40, 40)
        elif i < 16:
            col = (220, 150, 20)
        elif r["score"] >= 8.5:
            col = (40, 150, 80)
        else:
            col = (150, 156, 166)
        d.rectangle([x - 4, y - 4, x + tw + 4, y + th + 42], fill=col)
        d.rectangle([x, y, x + tw, y + th + 38], fill=(255, 255, 255))
        S.paste(im, (x + (tw - im.width) // 2, y + (th - im.height) // 2))
        d.text((x + 6, y + th + 6), f"{i + 1}. {r['unit'].capitalize()}", fill=(20, 24, 30), font=font(18))
        d.text((x + tw - 6, y + th + 6), f"{r['score']:.1f}", fill=col, font=font(22), anchor="ra")
    S.save(OUT / "00-auditoria.jpg", quality=90)
    return rows


if __name__ == "__main__":
    for i, r in enumerate(overview()):
        print(f"{i + 1:2d} {r['unit']:11s} {r['fam']:4s} {r['c']}{r['p']}{r['k']}{r['d']}{r['l']} {r['total']:2d} {r['score']}")
