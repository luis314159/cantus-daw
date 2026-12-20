"""Round 51 design: the sheets for the owner (Spanish), composed from the renders, the view
mock-ups and today's real captures.

python sheets.py <work dir> <out dir>
  <work dir>/renders/*.png (renders.py), <work dir>/views/*.png (view_mock.py)
Writes <out dir>/NN-*.jpg.
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw

import kit
import shade

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
BG = (15, 16, 20)
INK = (236, 230, 220)
DIM = (160, 156, 148)
GOLD = (226, 184, 90)
LAPIS = (126, 162, 246)
W = 2400


def F(size, face="sans"):
    return kit.font(face, size)


class Sheet:
    def __init__(self, title, sub, h=9000):
        self.im = Image.new("RGB", (W, h), BG)
        self.d = ImageDraw.Draw(self.im)
        self.y = 60
        self.d.text((80, self.y), title, font=F(54, "sans-b"), fill=INK)
        self.y += 76
        for line in sub.split("\n"):
            self.d.text((80, self.y), line, font=F(26), fill=DIM)
            self.y += 36
        self.y += 30
        self.d.line([(80, self.y), (W - 80, self.y)], fill=(60, 60, 66), width=2)
        self.y += 40

    def head(self, s, x=80, y=None, col=GOLD, size=34):
        y = self.y if y is None else y
        self.d.rectangle([x, y + 6, x + 6, y + 38], fill=col)
        self.d.text((x + 20, y), s, font=F(size, "sans-b"), fill=INK)
        if y == self.y:
            self.y += 60

    def text(self, x, y, s, size=24, fill=DIM, width=None, face="sans", gap=1.42):
        f = F(size, face)
        lines = []
        for para in s.split("\n"):
            if width is None:
                lines.append(para)
                continue
            words, cur = para.split(" "), ""
            for w in words:
                t = (cur + " " + w).strip()
                if f.getlength(t) > width and cur:
                    lines.append(cur)
                    cur = w
                else:
                    cur = t
            lines.append(cur)
        for i, l in enumerate(lines):
            kit.draw_text(self.d, (x, y + i * size * gap + size), l, f,
                          kit.ImageFont.truetype(kit.SYMBOL, size), fill, "ls")
        return y + len(lines) * size * gap

    def pic(self, im, x, y, w=None, h=None, label=None, sub=None, frame=True):
        if isinstance(im, str):
            im = Image.open(im).convert("RGB")
        if w and not h:
            h = int(im.height * w / im.width)
        elif h and not w:
            w = int(im.width * h / im.height)
        im = im.resize((int(w), int(h)), Image.LANCZOS)
        self.im.paste(im, (int(x), int(y)))
        if frame:
            self.d.rectangle([x - 1, y - 1, x + w, y + h], outline=(70, 70, 78), width=2)
        yy = y + h + 12
        if label:
            kit.draw_text(self.d, (x, yy + 26), label, F(26, "sans-b"),
                          kit.ImageFont.truetype(kit.SYMBOL, 26), INK, "ls")
            yy += 36
        if sub:
            yy = self.text(x, yy, sub, size=21, width=w)
        return yy

    def tag(self, x, y, s, col=GOLD):
        f = F(22, "sans-b")
        w = f.getlength(s) + 24
        self.d.rounded_rectangle([x, y, x + w, y + 36], radius=8, fill=col)
        self.d.text((x + 12, y + 27), s, font=f, fill=(20, 18, 14), anchor="ls")
        return w

    def save(self, path, h=None):
        im = self.im.crop((0, 0, W, int(h or self.y + 60)))
        im.save(path, quality=88, optimize=True, progressive=True)
        print(path, im.size, os.path.getsize(path) // 1024, "KB")


# ----------------------------------------------------------------------------------------
# The light's treatment on today's captures (a direction, not a render)


def grade(im, focus=(0.5, 0.58), pool=0.4, haze_to=0.42, warm=1.0):
    x = (np.asarray(im.convert("RGB"), float) / 255.0) ** 2.2
    H, Wd = x.shape[:2]
    yy, xx = np.mgrid[0:H, 0:Wd]
    r = np.hypot((xx / Wd - focus[0]) * Wd / H, yy / H - focus[1])
    spot = 0.42 + 0.95 * np.exp(-(r / pool) ** 2)
    x = x * spot[..., None]
    L = (x * [0.2126, 0.7152, 0.0722]).sum(-1, keepdims=True)
    t = np.clip(L * 3.0, 0, 1)
    tint = (1 - t) * np.array([0.9, 0.96, 1.1]) + t * np.array([1.0 + 0.07 * warm, 1.0, 1.0 - 0.1 * warm])
    x = x * tint
    # the far room softened (depth)
    m = shade.smooth(haze_to, haze_to - 0.3, yy / H)[..., None] * 0.85
    x = x * (1 - m) + shade.blur(x, 3.0) * m * 0.9
    hi = np.clip(x - 0.55, 0, None)
    x = x + shade.blur(hi, 6) * 0.5 + shade.blur(hi, 22) * 0.35
    v = shade.smooth(0.5, 1.25, np.hypot((xx - Wd / 2) / (Wd / 2), (yy - H / 2) / (H / 2)))
    x = x * (1 - 0.45 * v)[..., None]
    out = shade.to_srgb(shade.aces(x * 1.5))
    return Image.fromarray((out * 255 + 0.5).astype(np.uint8))


# ----------------------------------------------------------------------------------------


def main():
    work, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    R = lambda n: os.path.join(work, "renders", n + ".png")  # noqa: E731
    V = lambda n: os.path.join(work, "views", n + ".png")  # noqa: E731
    D = lambda p: os.path.join(ROOT, p)  # noqa: E731
    today = {
        "chorda": Image.open(D("docs/images/units/chorda-dark.png")).convert("RGB").crop((246, 92, 838, 464)),
        "tympanum": Image.open(D("docs/images/units/tympanum-dark.png")).convert("RGB").crop((228, 40, 968, 470)),
        "arcus": Image.open(D("docs/images/units/arcus-dark.png")).convert("RGB").crop((10, 60, 602, 497)),
        "arcus-real": Image.open(D("docs/round42/arcus-upper/sheet-v13-polish2/full-photo-night-100.png")).convert("RGB").crop((598, 20, 1190, 445)),
    }

    # ---------------------------------------------------------------- 01 today
    s = Sheet("1 · Hoy: las escenas de Cantus",
              "Capturas reales de la aplicación (README de la ronda 49, 16-dic; Arcus con músico: hoja v13 de la ronda 42).\n"
              "El motor de escenas (ADR 0126) dibuja cada instrumento como un modelo 3-D en cm, proyectado; Arcus añade músicos realistas (ADR 0159).")
    y0 = s.y
    s.pic(D("docs/images/units/chorda-dark.png"), 80, y0, w=1100, label="Chorda — el piano en su sala",
          sub="Bien: el piano lacado, el suelo que refleja, las salas y los micrófonos.")
    s.pic(D("docs/images/units/tympanum-dark.png"), 1220, y0, w=1100, label="Tympanum — la batería",
          sub="Bien: los platos de bronce, el cromo, los micrófonos con su cono.")
    y1 = y0 + 760
    s.pic(D("docs/images/units/arcus-dark.png"), 80, y1, w=1100, label="Arcus — el violonchelo en su sala",
          sub="Bien: la madera, la alfombra, el arco y la cuerda que suena dibujados en vivo.")
    s.pic(today["arcus-real"], 1220, y1, w=1100, label="Arcus con su violinista realista",
          sub="Bien: la figura toca de verdad (dedos en la nota, el arco en la cuerda).")
    s.y = y1 + 950
    s.head("Lo que falta para «gráficos espectaculares»")
    notes = [
        ("Luz", "Hoy cada escena está iluminada de forma pareja: no hay un foco que guíe la mirada, ni penumbra, ni contraluz."),
        ("Profundidad", "La sala del fondo está tan nítida como el instrumento; nada separa el primer plano del fondo."),
        ("Movimiento", "Sólo Arcus se mueve al tocar. El piano, la batería y sus salas quedan quietos cuando suena una nota."),
        ("Un solo escenario", "Cada instrumento vive en su propia sala; no hay un lugar común donde puedan reunirse (el camino a la orquesta)."),
    ]
    for i, (h, t) in enumerate(notes):
        x = 80 + (i % 2) * 1160
        y = s.y + (i // 2) * 130
        s.d.text((x, y), h, font=F(28, "sans-b"), fill=GOLD)
        s.text(x, y + 34, t, size=23, width=1060)
    s.y += 290
    s.save(os.path.join(out, "01-hoy.jpg"))

    # ---------------------------------------------------------------- 02 the saxophone
    s = Sheet("2 · El saxofón: alto y tenor, en el motor de escenas",
              "Modelo 3-D en cm, revisado contra fotos reales: el cono que se ensancha, unas 24 tapas con sus brazos, varillas largas y postes,\n"
              "perlas de nácar (1,3 cm, a la distancia de las fotos), guardas perforadas en los graves, la campana corta y abierta. Laca amarilla con reflejos de espejo.")
    y0 = s.y
    a = s.pic(R("alto-front"), 80, y0, w=720, label="Alto (Mi♭)", sub="66 cm sin la boquilla · campana Ø 12 cm · visto como en las fotos de catálogo")
    b = s.pic(R("tenor-front"), 840, y0, w=720, label="Tenor (Si♭)", sub="86 cm · campana Ø 14,5 cm · el tudel con su joroba en S")
    c = s.pic(R("alto-side"), 1600, y0, w=720, label="Alto de perfil", sub="El tudel se curva hacia el músico; las perlas miran al público.")
    y = max(a, b, c) + 60
    s.head("Detalles", y=y)
    y += 60
    a = s.pic(R("detail-neck"), 80, y, w=720, label="Tudel, boquilla, abrazadera", sub="La llave de octava sobre el tudel, el corcho, la caña bajo la mesa.")
    b = s.pic(R("detail-keys"), 840, y, w=720, label="Las perlas y las zapatillas", sub="Las tapas cerradas (Si, La, Sol) asientan; las abiertas se levantan y se inclinan.")
    c = s.pic(R("detail-bell"), 1600, y, w=720, label="La campana", sub="El labio enrollado, el interior que refleja la sala.")
    y = max(a, b, c) + 60
    s.head("Acabados (un ajuste del instrumento, como los de Chorda; nunca se oyen)", y=y)
    y += 70
    names = [("oro", "Laca oro · por defecto"), ("vintage", "Laca vintage"), ("plata", "Plateado"),
             ("negro", "Níquel negro"), ("cobre", "Bronce fosforado")]
    ys = [s.pic(R("finish-" + k), 80 + i * 456, y, w=420, label=n) for i, (k, n) in enumerate(names)]
    s.y = max(ys) + 20
    s.save(os.path.join(out, "02-saxofon.jpg"))

    # ---------------------------------------------------------------- 03 the player
    s = Sheet("3 · El músico que lo toca",
              "Las figuras realistas de Arcus (ADR 0159: la mujer con su vestido de terciopelo, el hombre de traje), las mismas, posadas para el saxofón:\n"
              "la boquilla en los labios, los pulgares en su apoyo y su gancho, los dedos de la nota sobre sus perlas, los demás suspendidos encima.")
    y0 = s.y
    a = s.pic(R("hero-alto"), 80, y0, w=1130, label="Ella, con el alto", sub="El alto cuelga de la correa delante, algo a la derecha; el peso en una pierna; el micrófono a la campana.")
    b = s.pic(R("hero-tenor"), 1250, y0, w=1070, label="Él, con el tenor", sub="El tenor al costado derecho, inclinado, la campana junto al muslo; la boquilla sube a los labios.")
    y = max(a, b) + 60
    s.head("Los dedos siguen la nota (digitación escrita)", y=y)
    y += 70
    for i, (n, lab, fing) in enumerate((("D4", "Re4", "● ● ● | ● ● ●"), ("G4", "Sol4", "● ● ● | ○ ○ ○"),
                                         ("A4", "La4", "● ● ○ | ○ ○ ○"), ("Cs5", "Do♯5", "○ ○ ○ | ○ ○ ○"))):
        a = s.pic(R("hands-" + n), 80 + i * 570, y, w=520, label=f"{lab}   {fing}",
              sub="Todas las llaves cerradas" if i == 0 else ("Sólo la mano izquierda" if i == 1 else ("Índice y medio" if i == 2 else "Ninguna: los dedos esperan sobre las perlas")))
    y = a + 60
    s.head("Movimiento al tocar: sutil, nunca un baile", y=y)
    y += 70
    for i, (n, lab, t) in enumerate((("motion-inhala", "Antes de la frase: inhala", "Los hombros y el pecho suben un poco; la boquilla ya en los labios."),
                                      ("motion-ataque", "El ataque", "Quieta; los dedos ya en la nota antes de que suene."),
                                      ("motion-vibrato", "Nota larga con vibrato", "Un leve balanceo del tronco, al ritmo de la frase, no del vibrato."))):
        a = s.pic(R(n), 80 + i * 520, y, w=480, label=lab, sub=t)
    b = s.text(1660, y + 10, "Reglas del movimiento\n"
           "· «Quieto», «Sutil» (por defecto) o «Vivo».\n"
           "· Los dedos cambian 25–40 ms antes de la nota, como un músico.\n"
           "· La respiración sigue a los silencios de la parte (la toma de aire antes de cada frase).\n"
           "· El vibrato no mueve el cuerpo; mueve la mandíbula, invisible a esta distancia.\n"
           "· Nada se mueve en reposo: la escena no pide redibujar (ADR 0126).", size=23, width=660, fill=INK)
    s.y = max(a, b) + 20
    s.save(os.path.join(out, "03-musico.jpg"))

    # ---------------------------------------------------------------- 04 the view
    s = Sheet("4 · La vista del instrumento: Halitus, con la piel «Club»",
              "Lo que usted eligió (19-12): el nombre Halitus, la piel «Club» (azul petróleo y latón), Ella al alto, movimiento sutil, sala Escenario,\n"
              "laca oro y plano medio. La escena arriba a la izquierda, los controles a la derecha, macros y teclado abajo. La selección sigue en lapislázuli.")
    y0 = s.y
    a = s.pic(V("view-club-noche"), 80, y0, w=2240, label="Club · noche (con Slate Lapis Night, el tema por defecto) — sala Escenario",
              sub="Lo propio de la unidad: el filete de latón bajo la barra de título y el bisel de latón alrededor de la escena; los arcos de las perillas en latón.")
    y = a + 50
    pa = s.pic(V("view-club-papel"), 80, y, w=1300, label="Club · papel (temas claros) — la escena de día: el estudio")
    xx = 1440
    s.d.text((xx, y), "Los controles", font=F(34, "sans-b"), fill=INK)
    rows = [
        ("Del modelo (modal_sax.py y port-plan.md §4)", None),
        ("Aire · 0 … +12 dB", "el ruido del soplo en la caña"),
        ("Vibrato: profundidad 0–40 ¢, velocidad 3–7 Hz", "por defecto 4,85 Hz, como medido"),
        ("Soplo (CC2 / CC11 / velocidad)", "dentro de la ventana segura de cada nota"),
        ("Afinación ±100 ¢", "la del proyecto por defecto"),
        ("Alto / Tenor", "soprano y barítono: cuando estén modelados"),
        ("Adivinados por mí (a confirmar)", None),
        ("Dinámica como perilla (pp … ff)", "el modelo la tiene por nota; aquí como control"),
        ("Ataque (suave · natural · marcado)", "la lengua del modelo v4; usted pidió ataques más rápidos"),
        ("Vibrato: entrada (ms)", "el modelo lo empieza a 0,25 s; aquí ajustable"),
        ("Micrófono: Campana · Llaves · Sala; Sala %", "como la perspectiva de Chorda"),
        ("Vista: músico, movimiento, acabado, cámara", "se guardan con el instrumento, nunca se oyen"),
        ("No inventados: legato, growl, subtono, altísimo", "el modelo aún no los tiene (port-plan §4)"),
    ]
    yy = y + 56
    for a, b in rows:
        if b is None:
            s.d.text((xx, yy), a, font=F(25, "sans-b"), fill=GOLD if "modelo" in a and "Del" in a else LAPIS)
            yy += 40
            continue
        s.d.text((xx, yy), "· " + a, font=F(22, "sans-b"), fill=INK)
        s.d.text((xx + 22, yy + 29), b, font=F(20), fill=DIM)
        yy += 62
    y = max(pa, yy) + 50
    s.head("La luz de escenario, configurable (Ajustes › Escenas 3D)", y=y)
    y += 70
    lz = Image.open(os.path.join(work, "views", "luz.png")).convert("RGB")
    a = s.pic(lz, 80, y, w=1400, label="Usarla en: Sólo Halitus (por defecto) · Todas las escenas · A elegir",
              sub="Mostrado en «A elegir»: un interruptor por escena con su imagen de hoy y la vista previa con la receta (contraluz, color en el fondo, foco "
                  "sobre el instrumento). Las vistas previas son un retoque 2-D de las capturas de hoy, una dirección, no un render. Se guarda en las preferencias.")
    xx = 1540
    s.d.text((xx, y), "Las otras pieles, como referencia", font=F(30, "sans-b"), fill=INK)
    b1 = s.pic(V("view-humo-noche"), xx, y + 50, w=780, label="«Humo y laca» (la propuesta)")
    b2 = s.pic(V("view-burdeos-noche"), xx, b1 + 30, w=780, label="«Burdeos»")
    s.y = max(a, b2) + 30
    s.text(80, s.y, "Contraste medido (view_mock.py): Club noche texto ≥ 5,82:1, Club papel ≥ 5,20:1 (mínimo 4,5); latón sobre fondo 7,98:1 en noche y "
           "3,74:1 en papel, el filete 5,8:1 y 3,34:1 (mínimo 3:1 para lo que no es texto).", size=22, width=2240)
    s.y += 80
    s.save(os.path.join(out, "04-vista.jpg"))

    # ---------------------------------------------------------------- 05 direction
    s = Sheet("5 · Dirección: «gráficos espectaculares» con calma",
              "Espectacular por la calidad de la luz, del material y del movimiento; no por llenar la pantalla. La misma receta para todas las escenas.\n"
              "Columna «Propuesta»: retoque de dirección sobre la captura real (luz, tono, profundidad) — muestra el rumbo, no es el render final.")
    y0 = s.y
    principles = [
        ("1  Luz que guía", "Un foco cálido sobre el instrumento, la sala en penumbra; contraluces cálidos que dibujan el contorno. La luz sigue al tema: noche en Night, día en Paper."),
        ("2  Materiales con verdad", "Laca y latón con reflejos largos de las luces de tira; madera con veta; terciopelo con brillo rasante; piel con luz que la atraviesa."),
        ("3  Profundidad", "El fondo un poco desenfocado y más oscuro; reflejo en el suelo; sombra de contacto bajo cada pie y cada pata."),
        ("4  Movimiento al sonar", "Sólo lo que suena se mueve: el martillo y el apagador, el parche que se hunde y el plato que tiembla, la cuerda que vibra, las llaves y la respiración."),
        ("5  Salas con carácter", "Escenario, club, estudio, iglesia: cada una con su luz; se eligen por instrumento y se comparten en el escenario común."),
    ]
    for i, (h, t) in enumerate(principles):
        x = 80 + (i % 3) * 760
        y = y0 + (i // 3) * 190
        s.d.text((x, y), h, font=F(28, "sans-b"), fill=GOLD)
        s.text(x, y + 36, t, size=22, width=700)
    y = y0 + 420
    rows = (("chorda", (0.48, 0.55), "Chorda", "El foco sobre el teclado y el arpa; el fondo en penumbra; el reflejo del lacado más largo."),
            ("tympanum", (0.5, 0.52), "Tympanum", "La luz sobre la caja y los platos; los soportes del fondo se apagan; el bronce brilla."),
            ("arcus-real", (0.55, 0.45), "Arcus", "La luz en la cara y las manos; el contraluz en el pelo y el arco; la pared se aleja."))
    s.d.text((80, y), "Hoy", font=F(30, "sans-b"), fill=DIM)
    s.d.text((1220, y), "Propuesta (retoque de dirección)", font=F(30, "sans-b"), fill=GOLD)
    y += 50
    for k, focus, name, t in rows:
        im = today[k]
        g = grade(im, focus=focus)
        h1 = s.pic(im, 80, y, w=1100, label=name)
        s.pic(g, 1220, y, w=1100, sub=t)
        y = max(h1, y + int(im.height * 1100 / im.width) + 60) + 30
    s.head("Las salas del saxofón (render real del diseño)", y=y)
    y += 70
    for i, (k, n) in enumerate((("escenario", "Escenario · telón rojo y foco (la elegida)"), ("club", "Club de jazz · ladrillo y lámparas"), ("estudio", "Estudio · listones de madera, de día"))):
        a = s.pic(R("room-" + k), 80 + i * 760, y, w=720, label=n)
    s.y = a + 20
    s.save(os.path.join(out, "05-direccion.jpg"))

    # ---------------------------------------------------------------- 06 shared stage
    s = Sheet("6 · El escenario común: el diseño para construirlo después del saxofón",
              "Usted pidió diseñarlo ahora y construirlo después de Halitus. Un escenario en cm con una luz; cada instrumento tiene su silla, su músico y su cámara;\n"
              "su vista es esa cámara, con su sala propia o con el escenario común detrás (un ajuste). Cuerdas (Arcus) → vientos (Halitus) → metales → la orquesta.")
    y0 = s.y
    a = s.pic(R("stage-shared"), 80, y0, w=2240, label="El escenario común (render del diseño)",
          sub="Los dos saxofonistas en el lugar de los vientos; las sillas y atriles de las secciones que vendrán. La luz es una sola; cada instrumento recibe su foco.")
    y = a + 60
    # the plan, drawn
    plan = Image.new("RGB", (1100, 760), (22, 24, 30))
    d = ImageDraw.Draw(plan)
    cx, cy = 550, 690          # the conductor; the audience below the plan

    def band(r0, r1, a0, a1, col):
        """An annular sector; angles in degrees from straight up, positive to the right."""
        n = 48
        pts = []
        for k in range(n + 1):
            t = np.radians(a0 + (a1 - a0) * k / n)
            pts.append((cx + r1 * np.sin(t), cy - r1 * np.cos(t)))
        for k in range(n, -1, -1):
            t = np.radians(a0 + (a1 - a0) * k / n)
            pts.append((cx + r0 * np.sin(t), cy - r0 * np.cos(t)))
        d.polygon(pts, fill=tuple(int(c * 0.30) for c in col), outline=tuple(int(c * 0.75) for c in col))

    LAP, GLD, BRS, GRY, WHT = (126, 162, 246), (226, 184, 90), (214, 136, 100), (170, 170, 182), (220, 220, 230)
    band(150, 330, -78, -6, LAP)     # violins
    band(150, 330, 6, 78, LAP)       # violas, cellos
    band(340, 470, -40, 40, GLD)     # woodwinds: the saxophones' places
    band(480, 590, -46, 46, BRS)     # brass
    band(600, 670, -32, 32, GRY)     # percussion
    d.rounded_rectangle([20, 610, 200, 690], radius=10, fill=(44, 44, 52), outline=(110, 110, 120))
    d.ellipse([cx - 12, cy - 12, cx + 12, cy + 12], fill=(200, 200, 210))
    labels = [((392, 500), LAP, "Cuerdas · Arcus", "hecho"), ((708, 500), LAP, "Cuerdas · Arcus", "hecho"),
              ((cx, 280), GLD, "Vientos · Halitus", "esta ronda: saxofón"),
              ((cx, 160), BRS, "Metales", "después"), ((cx, 50), GRY, "Percusión · Tympanum", "hecho"),
              ((110, 642), WHT, "Piano · Chorda", "hecho")]
    for (x, yv), col, t1, t2 in labels:
        d.text((x, yv), t1, font=F(25, "sans-b"), fill=col, anchor="ms")
        d.text((x, yv + 28), t2, font=F(20), fill=DIM, anchor="ms")
    d.text((cx, 742), "Director · la cámara de conjunto · el público detrás", font=F(21), fill=DIM, anchor="ms")
    a = s.pic(plan, 80, y, w=1100, label="La disposición (vista desde arriba; el público abajo)")
    b = s.pic(R("stage-cam-alto"), 1240, y, w=1080, label="La cámara de Ella sobre el escenario común",
              sub="La misma cámara que su vista (plano medio, 250 cm, 28°), con el tenor y las sillas de las secciones detrás, desenfocados. "
                  "Con «sala propia», la misma cámara ve la sala Escenario de hoy.")
    y = max(a, b) + 50

    def table(y, title, cols, rows, widths):
        s.head(title, y=y)
        y += 64
        x = 80
        for cname, wd in zip(cols, widths):
            s.d.text((x, y), cname, font=F(22, "sans-b"), fill=GOLD)
            x += wd
        y += 38
        for r in rows:
            x, hmax = 80, y
            for cell, wd in zip(r, widths):
                hmax = max(hmax, s.text(x, y - 4, cell, size=21, width=wd - 30, fill=INK if x == 80 else DIM))
                x += wd
            y = hmax + 12
            s.d.line([(80, y - 6), (2320, y - 6)], fill=(44, 44, 50), width=1)
        return y + 30

    y = table(y, "Las sillas y sus cámaras (cm; x a la derecha del público, z hacia el público; el director en z = 260)",
              ("Silla", "Lugar (x, z) · giro", "Músico (ADR 0159)", "Cámara de su vista", "Estado"),
              [("Halitus · alto", "(−48, 30) · 14°", "Ella, de pie", "plano medio: 250 cm, az 28°, a 104 cm, fov 30°", "esta ronda (sala propia)"),
               ("Halitus · tenor", "(95, −55) · −16°, detrás y a un lado: el campo de la cámara del alto queda libre", "Él, de pie", "plano medio: 280 cm, az 10°, a 112 cm, fov 30°", "esta ronda (sala propia)"),
               ("Arcus · solista", "(−230, 110) · 20°", "Ella o Él, de pie (violín) o sentado (cello)", "la de hoy de Arcus (retrato 3/4)", "hecho; se le da silla"),
               ("Arcus · secciones", "arcos r 150–330 alrededor del director", "formas del fondo (hall de hoy)", "—  (sólo en el conjunto)", "hecho como fondo"),
               ("Chorda · piano", "(−420, 60) · 35°, la tapa al público", "sin músico (piano solo)", "la de hoy de Chorda", "hecho; se le da silla"),
               ("Tympanum · batería", "(0, −420) · 0°, sobre tarima de 40 cm", "sin músico por ahora", "la de hoy de Tympanum", "hecho; se le da silla"),
               ("Maderas · metales", "arcos r 340–590", "sillas y atriles vacíos hasta modelarlos", "—", "después"),
               ("Conjunto «Escenario»", "—", "todos los que suenan en la canción", "director: 560 cm, az −8°, a 95 cm, fov 32°", "con la primera silla")],
              (330, 420, 470, 640, 380))
    y = table(y, "La luz: una receta, cada silla su foco",
              ("Pieza", "Qué hace", "De dónde sale hoy"),
              [("Foco de silla (la llave)", "alto y al lado del público, estrecho; la cara, las manos y el instrumento cálidos; la sala cae a oscuro", "figure/concert.rs (la luz de concierto de Arcus) y px_light::Key"),
               ("Contraluces", "dos, altos detrás: el borde del pelo, los hombros y el metal", "concert.rs (rims) y px_light::Rig.rims"),
               ("El telón", "terciopelo rojo bajo los conos cálidos de la parrilla; el músico en su foco, el fondo en penumbra", "nuevo: Tex::Curtain ya existe (px_shade); sus conos, un Panel más en px_light"),
               ("Sala", "el hall de hoy en 3-D, desenfocado: paneles de madera, atriles con lamparita", "chorda_scene_px_hall (Arcus)"),
               ("La receta, configurable", "Sólo Halitus (por defecto) · Todas · A elegir por escena; en preferencias, nunca en el proyecto", "nuevo: graphics_options (ver hoja 4)")],
              (420, 1000, 820))
    s.head("El modelo de datos (propuesta)", y=y)
    y += 64
    code = ("// cantus-ui, scene::stage (nuevo): sólo datos de dibujo, nada se oye\n"
            "pub struct Seat { unit: UnitKind, at_cm: [f32; 2], yaw_deg: f32, riser_cm: f32, figure: Option<FigureId>, cam: SeatCam }\n"
            "pub struct SeatCam { dist_cm: f32, az_deg: f32, target_y_cm: f32, fov_deg: f32 }\n"
            "pub const SEATS: &[Seat] = &[ /* la tabla de arriba */ ];\n"
            "// preferencias (no el proyecto: ningún cambio de esquema)\n"
            "pub enum StageLight { OnlyHalitus, All, Pick(UnitSet) }      // por defecto OnlyHalitus\n"
            "pub enum SeatRoom { Own, SharedStage }                       // por unidad; por defecto Own\n"
            "// el conjunto: las pistas de la canción cuyo instrumento tiene silla, y sus notas de ahora")
    y = s.text(80, y, code, size=21, width=2240, fill=INK, face="mono") + 30
    s.head("Presupuesto y orden de construcción", y=y)
    y += 64
    t1 = ("Presupuesto (metas, a medir al construir)\n"
          "· El escenario fijo (suelo, telón, hall, sillas) se hornea una vez por tamaño y tema en el pool de horneado de hoy (px_pool: núcleos − 2, "
          "debajo de lo normal, nunca MMCSS) y se guarda como textura; en reposo, nada se repinta.\n"
          "· Sonando, sólo se rehacen los músicos que suenan, cada uno en su caja; el hilo de la interfaz sólo compone.\n"
          "· La vista de una silla cuesta lo mismo que hoy su vista propia; el conjunto, a lo más la suma de los músicos que suenan.\n"
          "· Una prueba nula: con la receta apagada y «sala propia», el horneado de Chorda, Tympanum y Arcus es idéntico al bit al de hoy.")
    t2 = ("Orden\n"
          "1. Halitus en su sala (esta ronda), con el mismo pipeline de figuras que Arcus.\n"
          "2. scene::stage: la tabla de sillas, el hall de px_hall y la luz de concert.rs sacados a un módulo común; Arcus y Halitus sentados en él.\n"
          "3. «Sala propia / escenario común» por unidad; la receta de luz configurable (hoja 4).\n"
          "4. La vista de conjunto «Escenario»: una pestaña del espacio de trabajo; la cámara viaja entre sillas al elegir una pista.\n"
          "5. Chorda y Tympanum con silla; después maderas, metales y la capa de orquesta.")
    a = s.text(80, y, t1, size=22, width=1080, fill=INK)
    b = s.text(1240, y, t2, size=22, width=1080, fill=INK)
    s.y = max(a, b) + 20
    s.save(os.path.join(out, "06-escenario-comun.jpg"))

    # ---------------------------------------------------------------- 07 other areas
    s = Sheet("7 · ¿Qué otras áreas reciben este trato después?",
              "Capturas reales de hoy. La misma receta (luz, material, profundidad, movimiento con calma) se puede llevar a cada una; usted elige el orden.")
    y0 = s.y
    shots = [("docs/images/mixer.png", "A · El mezclador", "Faders y perillas como piezas con material: el brillo del tapón metálico, la luz en los medidores."),
             ("docs/images/window-night.png", "B · El arreglo (la ventana entera)", "Clips con relieve suave, la línea de reproducción como luz, el fondo de pista con profundidad."),
             ("docs/manual/img/browser.png", "C · El navegador", "Portadas de paquetes con luz de escena; el instrumento elegido aparece en 3-D al pasar el ratón."),
             ("docs/round43/polish-audit/06a-topbar-left.png", "D · La barra superior", "El reloj en cristal LCD ya existe: más profundidad en el vidrio, la luz del medidor maestro."),
             ("docs/images/units/delay-dark.png", "E · Las caras de los plug-ins", "Cada unidad con su piel: materiales reales (metal cepillado, madera, cristal) y luz propia.")]
    ims = [Image.open(D(p_)).convert("RGB") for p_, _, _ in shots]
    lab = [(l_, t_) for _, l_, t_ in shots]
    # row 1: the mixer and the arrangement side by side
    a1 = s.pic(ims[0], 80, y0, w=1100, label=lab[0][0], sub=lab[0][1])
    a2 = s.pic(ims[1], 1220, y0, w=1100, label=lab[1][0], sub=lab[1][1])
    y = max(a1, a2) + 60
    # row 2: the browser (tall), the plug-in face, the top bar
    hb = 760
    wb = int(ims[2].width * hb / ims[2].height)
    b1 = s.pic(ims[2], 80, y, h=hb, w=wb, label=lab[2][0], sub=lab[2][1])
    xe = 80 + wb + 60
    we = 2320 - xe
    he = int(ims[4].height * we / ims[4].width)
    if he > hb:
        he = hb
        we = int(ims[4].width * he / ims[4].height)
    b2 = s.pic(ims[4], xe, y, w=we, h=he, label=lab[4][0], sub=lab[4][1])
    xd = xe + we + 60
    if 2320 - xd < 500:          # no room beside: the top bar goes below the row
        y = max(b1, b2) + 60
        b3 = s.pic(ims[3], 80, y, w=2240, label=lab[3][0], sub=lab[3][1])
    else:
        b3 = s.pic(ims[3], xd, y, w=2320 - xd, label=lab[3][0], sub=lab[3][1])
    s.y = max(b1, b2, b3) + 20
    s.save(os.path.join(out, "07-otras-areas.jpg"))


if __name__ == "__main__":
    main()
