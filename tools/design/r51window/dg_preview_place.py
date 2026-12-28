FONTS = "file:///C:/projects/daw-r51/window/crates/cantus-ui/assets/fonts/"
WEIGHT = {"label": 400, "body": 400, "control": 500, "value": 400, "placeholder": 400, "section": 600, "title": 500, "micro": 600, "hero": 300}
SIZE = {"label": 11, "body": 12, "control": 12, "value": 12, "placeholder": 12, "section": 11, "title": 13, "micro": 9, "hero": 18}


def head(W, H, bg):
    return ["<html><head><style>",
            "".join(f"@font-face{{font-family:B;src:url('{FONTS}BarlowSemiCondensed-{n}.ttf');font-weight:{w}}}"
                    for n, w in [("Light", 300), ("Regular", 400), ("Medium", 500), ("SemiBold", 600)]),
            f"body{{margin:0;background:#000}}.b{{position:relative;width:{W}px;height:{H}px;overflow:hidden;background:{bg}}}"
            ".p{position:absolute}.p svg{position:absolute}.t{position:absolute;display:flex;align-items:center;font-family:B;white-space:nowrap;overflow:visible}"
            "</style></head><body><div class='b'>"]


def place(h, pic, x, y):
    m = pic.M
    h.append(f"<div class='p' style='left:{x}px;top:{y}px;width:{pic.w}px;height:{pic.h}px'>")
    h.append(pic.svg().replace("<svg ", f"<svg style='left:-{m}px;top:-{m}px' ", 1))
    for t in pic.texts:
        j = {"left": "flex-start", "center": "center", "right": "flex-end"}[t["align"]]
        caps = "text-transform:uppercase;letter-spacing:0.3px;" if t["role"] == "micro" else ""
        h.append(f"<div class='t' style='left:{t['x']}px;top:{t['y']}px;width:{t['w']}px;height:{t['h']}px;justify-content:{j};"
                 f"color:{t['color']};opacity:{t['opacity']};font-size:{SIZE.get(t['role'], 12)}px;font-weight:{WEIGHT.get(t['role'], 400)};{caps}'>{t['chars']}</div>")
    h.append("</div>")
