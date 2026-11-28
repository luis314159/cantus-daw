"""The owner's page and blind test for a folder of listen_piece.py's files: every
`<label>-<stroke>-grabado.wav` beside its `-modelo7.wav`, in Spanish, and an `abx` folder
(tools/listen/abx_blind.py, 4 trials a pair).

    python -I listen_page.py <dir> "<title>" ["<a note, HTML>"]
"""
import sys, os, glob, shutil, subprocess

if __name__ == '__main__':
    out, title = sys.argv[1], sys.argv[2]
    note = sys.argv[3] if len(sys.argv) > 3 else ''
    rows, specs = [], []
    order = dict(suave=0, medio=1, fuerte=2, figura=3)
    files = sorted(glob.glob(os.path.join(out, '*-grabado.wav')),
                   key=lambda f: (os.path.basename(f).split('-')[0], order.get(os.path.basename(f).split('-')[1], 9)))
    for fa in files:
        fb = fa.replace('-grabado.wav', '-modelo7.wav')
        if not os.path.exists(fb):
            continue
        label, stroke = os.path.basename(fa).split('-')[:2]
        rows.append(f'<tr><td>{label}</td><td>{stroke}</td><td><audio controls preload="none" src="{os.path.basename(fa)}"></audio></td>'
                    f'<td><audio controls preload="none" src="{os.path.basename(fb)}"></audio></td></tr>')
        specs.append(f'{label}-{stroke}={fa},{fb}')
    abx = os.path.join(out, 'abx')
    shutil.rmtree(abx, ignore_errors=True)
    tool = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'listen', 'abx_blind.py')
    subprocess.run([sys.executable, '-I', tool, abx, '4'] + specs, check=True, stdin=subprocess.DEVNULL)
    open(os.path.join(out, 'escuchar.html'), 'w', encoding='utf-8').write(f'''<!doctype html>
<html lang="es"><meta charset="utf-8"><title>{title}</title>
<style>body{{font:16px/1.5 system-ui,sans-serif;max-width:900px;margin:2em auto;padding:0 1em;background:#14161a;color:#e6e6e6}}
td,th{{padding:.4em .8em;text-align:left}}audio{{width:290px}}code{{background:#22252b;padding:0 .3em}}</style>
<h1>{title}</h1>
<p>A la izquierda, la pieza grabada de DRSKit (sus micrófonos cercanos sumados). A la derecha, la pieza
<b>generada</b> por el modelo 7: parches, aire y una maza o baqueta que choca; nada de la grabación suena aquí,
solo se midió contra ella. Cada par está a la misma sonoridad.</p>
{note}
<table><tr><th>pieza</th><th>golpe</th><th>grabado</th><th>modelo 7</th></tr>
{''.join(rows)}</table>
<h2>La prueba a ciegas</h2>
<p>En la carpeta <code>abx</code> hay {4 * len(specs)} pruebas (4 por par). En cada una escucha <code>A</code>,
<code>B</code> y <code>X</code> y anota en <code>hoja.txt</code> si X es A o B, y cuál te suena más real. La clave está
en <code>abx/clave</code>: mírala solo al terminar. Una pieza se da por buena si aciertas menos de 12 de 16.</p>
</html>''')
    print('page and', 4 * len(specs), 'trials in', out)
