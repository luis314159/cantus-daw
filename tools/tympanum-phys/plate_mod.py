"""**At what rate does each frequency range go up and down** — the modulation spectrum, band by
band, for two files side by side.

The owner asked for this in his own words: *a peak around 1.1 kHz in the model that rises and
falls, which the original does not have*. A spectrum cannot show that — it reads magnitudes and a
rise-and-fall is a matter of time — and the third-octave judge cannot either, which is why this
project has twice shipped an audible wobble that every spectral measure called fine.

What it does, per band: band-pass, take the envelope, divide out the decay (a straight line in dB
over the window, so what is left is the wobble and not the fade), and read the envelope's own
spectrum from 0.2 to 30 Hz. The number printed is the **depth** of that modulation in dB.

    python -I plate_mod.py <a.wav> <b.wav> [--win 0.3,4.3] [--per-octave 3]
                           [--from 100] [--to 16000] [--rates 0.5,1,2,4,8,16]
                           [--band 1100] [--csv out.csv] [--html page.html]

`--html` writes a page with the whole thing drawn: a map a file (band down, rate across, depth as
colour), the difference between them, the profile of one chosen band, and a plain explanation of
what a modulation spectrum is and how to read it.

The map prints a row a band and a column a modulation rate, in dB, for each file and then for the
difference. `--band` prints one band in full: its whole modulation spectrum in both files, and the
lines that are in it, because a deep slow wobble in one band is almost always **two partials close
together** and this says which ones.

A warning the project has earned twice over: the window sets what can be seen. A 4 s window cannot
resolve a modulation slower than about 0.25 Hz, and a rate near the edge of the window is read low.
Rates are reported only where the window holds at least three of their cycles.
"""
import json
import sys

import numpy as np
import soundfile as sf
from scipy import signal


MODPAGE = r"""<!doctype html>
<html lang="es"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Espectro de modulación por banda</title>
<style>
:root{--bg:#0e1116;--fg:#e8edf4;--dim:#8b97a8;--card:#151a21;--edge:#232c38;--a:#5bc8ff;--b:#ffb454}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--fg);
     font:14.5px/1.65 ui-sans-serif,system-ui,"Segoe UI",Roboto,sans-serif}
.wrap{max-width:1000px;margin:0 auto;padding:22px 16px 56px}
h1{font-size:21px;margin:0 0 4px}h2{font-size:16px;margin:26px 0 8px;font-weight:600}
p{margin:0 0 12px}.dim{color:var(--dim)}
.card{background:var(--card);border:1px solid var(--edge);border-radius:10px;padding:14px;margin:0 0 14px}
canvas{display:block;width:100%;height:auto;border-radius:6px}
.lead{color:var(--dim);font-size:13.5px;margin:0 0 18px}
.k{display:flex;gap:14px;flex-wrap:wrap;color:var(--dim);font-size:12.5px;margin-top:8px;align-items:center}
.sw{display:inline-block;width:70px;height:10px;border-radius:2px;vertical-align:middle;margin-right:5px}
b{color:#fff;font-weight:600}
ul{margin:0 0 12px;padding-left:20px}li{margin:0 0 6px}
</style></head><body><div class="wrap">
<h1>El espectro de modulación, banda por banda</h1>
<p class="lead" id="lead"></p>

<h2>Qué es esto, en una frase</h2>
<p>Un espectro normal dice <b>cuánta energía hay en cada frecuencia</b>. Un espectro de
modulación dice, para cada rango de frecuencias, <b>a qué velocidad sube y baja su volumen y
cuánto</b>. Son dos preguntas distintas y la segunda no se puede contestar con la primera: dos
sonidos pueden tener exactamente el mismo espectro y uno temblar y el otro no, porque el temblor
está en el tiempo y no en la magnitud. Por eso un juez de terceras de octava dio este modelo por
bueno dos veces mientras su oído oía un bamboleo.</p>
<p>Cómo se mide cada casilla: se filtra la banda, se toma su envolvente (la curva de su volumen),
se le quita la caída —lo que interesa es el temblor, no el apagarse— y se mira el espectro de
<b>esa</b> curva. El número es la <b>profundidad</b> de la modulación en dB.</p>

<h2>Los mapas</h2>
<p class="dim">Hacia abajo, la banda de frecuencia. Hacia los lados, a qué velocidad tiembla,
de un cuarto de hercio a 28. El color es la profundidad: cuanto más claro, más tiembla.</p>
<div class="card"><canvas id="m0" width="960" height="520"></canvas>
  <div class="k"><span id="t0"></span><span id="k0"></span></div></div>
<div class="card"><canvas id="m1" width="960" height="520"></canvas>
  <div class="k"><span id="t1"></span><span id="k1"></span></div></div>
<div class="card"><canvas id="md" width="960" height="520"></canvas>
  <div class="k"><span id="td"></span><span id="kd"></span></div></div>

<h2 id="ph">Una banda en detalle</h2>
<div class="card"><canvas id="pf" width="960" height="300"></canvas>
  <div class="k"><span><span class="sw" style="background:#5bc8ff"></span><span id="pl0"></span></span>
    <span><span class="sw" style="background:#ffb454"></span><span id="pl1"></span></span></div></div>

<h2>Cómo leerlo</h2>
<ul>
<li><b>Un pico estrecho a una velocidad baja</b> (medio hercio a dos) casi siempre son
<b>dos parciales fuertes muy juntas</b>: su diferencia de frecuencia <i>es</i> la velocidad del
temblor. Dos líneas a 1,4 Hz de distancia dan un temblor de 1,4 Hz.</li>
<li><b>Una meseta ancha de 3 a 10 Hz</b> es una banda <b>apiñada</b>: muchas parciales de nivel
parecido, cada par con su propio batido, que se suman y dan un hervor rápido y poco profundo.</li>
<li><b>Mucha profundidad concentrada en una velocidad</b> es lo que el oído llama «algo que
resalta y va y viene». Repartida, es lo que llama «vivo».</li>
<li>La ventana manda: una ventana de <span id="spanw"></span> no puede ver nada más lento que
<span id="slowest"></span>, y eso está dicho en los huecos del mapa, no escondido.</li>
</ul>
</div>
<script>
const D = __DATA__;
document.getElementById('lead').textContent =
  'Ventana ' + D.win[0] + '–' + D.win[1] + ' s (' + D.span + ' s de solape), bandas de 1/'
  + D.per_oct + ' de octava, velocidades de ' + D.fine[0].toFixed(2) + ' a '
  + D.fine[D.fine.length-1].toFixed(0) + ' Hz.';
document.getElementById('spanw').textContent = D.span + ' s';
document.getElementById('slowest').textContent = (3/D.span).toFixed(2) + ' Hz';

const C = D.centres, R = D.fine;

/* The scale is a high percentile of BOTH maps and not their maximum. Normalising to the maximum
   put the whole map at the bottom of the ramp - the typical cell is 0.3-0.7 dB and one cell is
   5.5 - so every colour came out within a few points of the background and the page looked
   empty. One cell deciding the scale for nine hundred is not a scale. */
function pct(arr, q){
  const v = arr.slice().sort((x,y)=>x-y);
  return v.length? v[Math.min(v.length-1, Math.floor(q*v.length))] : 1;
}
const allv = [];
D.maps.forEach(m=>m.forEach(r=>r.forEach(v=>{ if(v!==null&&isFinite(v)) allv.push(v); })));
/* NOT `top`: window.top is a property of every browsing context, so a top-level
   `const top` is a SyntaxError in a browser - and a parse error kills the whole script,
   which is why this page came up blank while node ran it happily. */
const topDb = Math.max(0.5, pct(allv, 0.97));

/* Dark blue -> warm -> white, with a floor so an empty cell is still visibly a cell. */
function ramp(t){
  t = Math.max(0, Math.min(1, t));
  const s = Math.pow(t, 0.62);                       // lift the low end, where most cells are
  const r = Math.round( 18 + 237*Math.min(1, s*1.35));
  const g = Math.round( 24 + 231*Math.max(0, Math.min(1, s*1.35-0.30))/0.70*0.85 + 24*s);
  const b = Math.round( 46 + 60*Math.max(0, 0.35-s)/0.35 + 205*Math.max(0, s-0.72)/0.28);
  return 'rgb('+r+','+Math.min(g,255)+','+Math.min(b,255)+')';
}
function rampDif(d, span){
  const t = Math.max(-1, Math.min(1, d/span));
  const s = Math.pow(Math.abs(t), 0.62);
  return t>=0? 'rgba(255,170,60,'+(0.06+0.94*s)+')' : 'rgba(80,190,255,'+(0.06+0.94*s)+')';
}
const difSpan = Math.max(0.6, pct(
  D.maps[0].flatMap((r,j)=>r.map((v,i)=>{ const u=D.maps[1][j][i];
    return (v===null||u===null||!isFinite(v)||!isFinite(u))? null : Math.abs(u-v); })
  ).filter(v=>v!==null), 0.95));

/* A strip of colour with its numbers under it, so the map is readable and not decorative. */
function legend(id, span, diff){
  const host = document.getElementById(id);
  const w = 260, h = 12;
  const c = document.createElement('canvas');
  c.width = w; c.height = h; c.style.width = w+'px'; c.style.height = h+'px';
  c.style.borderRadius = '2px'; c.style.verticalAlign = 'middle';
  const q = c.getContext('2d');
  for(let i=0;i<w;i++){
    q.fillStyle = diff? rampDif(span*(2*i/(w-1)-1), span) : ramp(i/(w-1));
    q.fillRect(i,0,1,h);
  }
  host.innerHTML = '';
  host.appendChild(c);
  const lab = document.createElement('span');
  lab.style.marginLeft = '8px';
  lab.textContent = diff
    ? ('−'+span.toFixed(1)+' dB (el modelo tiembla menos)  …  0  …  +'+span.toFixed(1)
       +' dB (tiembla más)')
    : ('0  …  '+span.toFixed(1)+' dB de profundidad (más claro = tiembla más)');
  host.appendChild(lab);
}

function heat(id, tab, diff){
  const cv=document.getElementById(id), g=cv.getContext('2d');
  const P={l:62,r:14,t:16,b:34}, w=cv.width-P.l-P.r, h=cv.height-P.t-P.b;
  g.clearRect(0,0,cv.width,cv.height);
  const cw=w/R.length, ch=h/C.length;
  for(let j=0;j<C.length;j++) for(let i=0;i<R.length;i++){
    const v=tab[j][i];
    if(v===null||!isFinite(v)) g.fillStyle='#0a0e13';
    else g.fillStyle = diff? rampDif(v, difSpan) : ramp(v/topDb);
    g.fillRect(P.l+i*cw, P.t+j*ch, Math.ceil(cw)+0.5, Math.ceil(ch)+0.5);
  }
  g.fillStyle='#8b97a8'; g.font='10.5px ui-sans-serif,system-ui,sans-serif';
  g.textAlign='right';
  for(let j=0;j<C.length;j++){
    if(C.length>16 && j%2) continue;
    const hz=C[j];
    g.fillText(hz>=1000? (hz/1000).toFixed(1)+'k' : hz.toFixed(0), P.l-6, P.t+j*ch+ch/2+3); }
  g.textAlign='center';
  [0.25,0.5,1,2,4,8,16,28].forEach(r=>{
    let i=0; for(let k=0;k<R.length;k++) if(R[k]<=r) i=k;
    g.fillText(r+'', P.l+i*cw+cw/2, cv.height-P.b+14); });
  g.fillText('velocidad del temblor, Hz', P.l+w/2, cv.height-P.b+28);
  g.save(); g.translate(13, P.t+h/2); g.rotate(-Math.PI/2); g.textAlign='center';
  g.fillText('banda, Hz', 0, 0); g.restore();
}
heat('m0', D.maps[0], false);
heat('m1', D.maps[1], false);
const dif = D.maps[0].map((r,j)=>r.map((v,i)=>{ const u=D.maps[1][j][i];
  return (v===null||u===null||!isFinite(v)||!isFinite(u))? null : u-v; }));
heat('md', dif, true);
document.getElementById('t0').textContent = D.labels[0];
document.getElementById('t1').textContent = D.labels[1];
document.getElementById('td').textContent = 'la diferencia: ' + D.labels[1] + ' menos ' + D.labels[0];
legend('k0', topDb, false); legend('k1', topDb, false); legend('kd', difSpan, true);

if(D.prof){
  const cv=document.getElementById('pf'), g=cv.getContext('2d');
  const P={l:52,r:14,t:16,b:38}, w=cv.width-P.l-P.r, h=cv.height-P.t-P.b;
  const R2=D.prof.rates, lo=R2[0], hi=R2[R2.length-1];
  let mx=0; D.prof.d.forEach(r=>r.forEach(v=>{ if(isFinite(v)) mx=Math.max(mx,v); }));
  mx=Math.max(mx,0.5);
  const X=r=>P.l+w*Math.log2(r/lo)/Math.log2(hi/lo), Y=v=>P.t+h*(1-v/mx);
  g.clearRect(0,0,cv.width,cv.height);
  g.strokeStyle='#1c2531'; g.fillStyle='#8b97a8';
  g.font='10.5px ui-sans-serif,system-ui,sans-serif'; g.lineWidth=1;
  [0.25,0.5,1,2,4,8,16,28].forEach(r=>{ if(r<lo||r>hi) return;
    const x=X(r); g.beginPath(); g.moveTo(x,P.t); g.lineTo(x,P.t+h); g.stroke();
    g.textAlign='center'; g.fillText(r+'', x, cv.height-P.b+14); });
  for(let v=0; v<=mx; v+=Math.max(0.5,Math.round(mx/4*2)/2)){
    const y=Y(v); g.beginPath(); g.moveTo(P.l,y); g.lineTo(P.l+w,y); g.stroke();
    g.textAlign='right'; g.fillText(v.toFixed(1), P.l-6, y+3); }
  g.textAlign='center'; g.fillText('velocidad del temblor, Hz', P.l+w/2, cv.height-P.b+30);
  ['#5bc8ff','#ffb454'].forEach((col,k)=>{
    const r=D.prof.d[k]; if(!r) return;
    g.strokeStyle=col; g.lineWidth=2; g.beginPath();
    r.forEach((v,i)=>{ const x=X(R2[i]), y=Y(isFinite(v)?v:0);
      if(i===0) g.moveTo(x,y); else g.lineTo(x,y); });
    g.stroke(); });
  g.fillStyle='#8b97a8'; g.textAlign='left';
  g.fillText('profundidad, dB', 8, P.t-4);
  document.getElementById('ph').textContent =
    'La banda de ' + D.prof.lo.toFixed(0) + '–' + D.prof.hi.toFixed(0) + ' Hz en detalle';
  document.getElementById('pl0').textContent = D.labels[0];
  document.getElementById('pl1').textContent = D.labels[1];
}
</script></body></html>
"""


def onset(x):
    e = np.abs(x)
    return int(np.argmax(e > 0.03 * e.max()))


def env_of(x, sr, lo, hi):
    """One band's envelope in dB, with its decay taken out."""
    hi = min(hi, 0.45 * sr)
    if hi <= lo:
        return None, None
    sos = signal.butter(6, [lo, hi], 'bandpass', fs=sr, output='sos')
    y = signal.sosfilt(sos, x)
    e = np.abs(signal.hilbert(y))
    k = max(1, int(0.004 * sr))
    e = np.convolve(e, np.ones(k) / k, 'same')
    d = max(1, int(sr / 200))          # 200 Hz is plenty for a 30 Hz wobble
    e = e[::d]
    srd = sr / d
    if len(e) < 64 or e.max() <= 0:
        return None, None
    lg = 20 * np.log10(e + 1e-30)
    t = np.arange(len(lg)) / srd
    # A quadratic, not a line: a band's fade is not straight in dB when several decays are in it,
    # and a curved fade left in would read as energy at the slowest rates.
    lg = lg - np.polyval(np.polyfit(t, lg, 2), t)
    return lg - lg.mean(), srd


def mod_spectrum(flat, srd):
    """The envelope's own spectrum, as a modulation depth in dB a rate."""
    w = np.hanning(len(flat))
    S = np.abs(np.fft.rfft(flat * w)) * 2.0 / (len(flat) * 0.5)
    f = np.fft.rfftfreq(len(flat), 1 / srd)
    return f, S


def at_rates(f, S, rates, span_s):
    """The depth at each asked rate, averaged over a sixth-octave around it; None when the window
    cannot hold three cycles of it."""
    out = []
    for r in rates:
        if r * span_s < 3.0:
            out.append(None)
            continue
        m = (f >= r / 1.12) & (f <= r * 1.12)
        out.append(float(np.sqrt((S[m] ** 2).sum())) if m.any() else None)
    return out


def main(argv):
    files, win, per_oct, f0, f1 = [], (0.3, 4.3), 3, 100.0, 16000.0
    rates = [0.5, 1, 2, 4, 8, 16]
    one, csv, html = None, None, None
    i = 0
    while i < len(argv):
        a = argv[i]
        if a in ('--win', '--per-octave', '--from', '--to', '--rates', '--band', '--csv',
                 '--html'):
            i += 1
            v = argv[i]
            if a == '--win':
                win = tuple(float(z) for z in v.split(','))
            elif a == '--per-octave':
                per_oct = int(v)
            elif a == '--from':
                f0 = float(v)
            elif a == '--to':
                f1 = float(v)
            elif a == '--rates':
                rates = [float(z) for z in v.split(',')]
            elif a == '--band':
                one = float(v)
            elif a == '--csv':
                csv = v
            else:
                html = v
        elif a.startswith('--'):
            print(__doc__)
            return 2
        else:
            files.append(a)
        i += 1
    if len(files) != 2:
        print(__doc__)
        return 2

    n = int(round(per_oct * np.log2(f1 / f0)))
    edges = f0 * 2.0 ** (np.arange(n + 1) / per_oct)
    centres = [float(np.sqrt(edges[k] * edges[k + 1])) for k in range(n)]

    got = []
    for p in files:
        x, sr = sf.read(p, always_2d=True)
        x = x[:, 0]
        x = x[max(onset(x) - 48, 0):]
        a, b = int(win[0] * sr), int(min(win[1], len(x) / sr) * sr)
        got.append((x[a:b], sr, p.replace('\\', '/').split('/')[-1]))

    span = min(len(x) / sr for x, sr, _ in got)
    print(f'ventana {win[0]}-{win[1]} s ({span:.2f} s de solape), bandas de 1/{per_oct} de octava, '
          f'profundidad de modulación en dB')
    print('una modulación más lenta que ~{:.2f} Hz no cabe en la ventana'.format(3.0 / span))

    rows = []
    for x, sr, _ in got:
        tab = []
        for k in range(n):
            flat, srd = env_of(x, sr, edges[k], edges[k + 1])
            if flat is None:
                tab.append([None] * len(rates))
                continue
            f, S = mod_spectrum(flat, srd)
            tab.append(at_rates(f, S, rates, span))
        rows.append(tab)

    head = '%9s ' % 'Hz' + ' '.join('%6s' % (f'{r:g}Hz') for r in rates)
    for (x, sr, name), tab in zip(got, rows):
        print(f'\n== {name}')
        print(head)
        for c, r in zip(centres, tab):
            print('%9.0f ' % c + ' '.join('    --' if v is None else '%6.2f' % v for v in r))
    print('\n== la diferencia (el segundo menos el primero), en dB de profundidad')
    print(head)
    worst = (0.0, 0.0, 0.0)
    for c, ra, rb in zip(centres, rows[0], rows[1]):
        line = []
        for r, va, vb in zip(rates, ra, rb):
            if va is None or vb is None:
                line.append('    --')
                continue
            d = vb - va
            line.append('%+6.2f' % d)
            if abs(d) > abs(worst[0]):
                worst = (d, c, r)
        print('%9.0f ' % c + ' '.join(line))
    print(f'\nlo más distinto: {worst[0]:+.2f} dB a {worst[1]:.0f} Hz, '
          f'moviéndose a {worst[2]:g} Hz')

    if csv:
        with open(csv, 'w', encoding='utf-8') as fh:
            fh.write('hz,rate,' + ','.join(g[2] for g in got) + ',dif\n')
            for j, c in enumerate(centres):
                for k, r in enumerate(rates):
                    va, vb = rows[0][j][k], rows[1][j][k]
                    if va is None or vb is None:
                        continue
                    fh.write(f'{c:.1f},{r:g},{va:.3f},{vb:.3f},{vb - va:.3f}\n')
        print(f'escrito {csv}')

    if html:
        fine = [0.25 * 1.12 ** k for k in range(42)]       # 0.25 Hz to 28 Hz, a twelfth of an
        fine = [r for r in fine if r <= 28.0]              # octave apart
        maps = []
        for x, sr, _ in got:
            tab = []
            for k in range(n):
                flat, srd = env_of(x, sr, edges[k], edges[k + 1])
                if flat is None:
                    tab.append([None] * len(fine))
                    continue
                f, S = mod_spectrum(flat, srd)
                tab.append(at_rates(f, S, fine, span))
            maps.append(tab)
        prof = None
        if one:
            k = int(np.argmin([abs(np.log(c / one)) for c in centres]))
            prof = {'hz': centres[k], 'lo': edges[k], 'hi': edges[k + 1], 'rates': [], 'd': []}
            for x, sr, name in got:
                flat, srd = env_of(x, sr, edges[k], edges[k + 1])
                if flat is None:
                    continue
                f, S = mod_spectrum(flat, srd)
                m = (f > 0.2) & (f < 28)
                prof['rates'] = [round(float(z), 3) for z in f[m]]
                prof['d'].append([round(float(z), 3) for z in S[m]])
        data = {
            'labels': [gg[2] for gg in got],
            'centres': [round(c, 1) for c in centres],
            'fine': [round(r, 3) for r in fine],
            'maps': maps,
            'prof': prof,
            'win': list(win),
            'span': round(span, 2),
            'per_oct': per_oct,
        }
        with open(html, 'w', encoding='utf-8') as fh:
            fh.write(MODPAGE.replace('__DATA__', json.dumps(data)))
        print(f'escrito {html}')

    if one:
        print(f'\n=== la banda de {one:.0f} Hz en detalle')
        k = int(np.argmin([abs(np.log(c / one)) for c in centres]))
        lo, hi = edges[k], edges[k + 1]
        print(f'la banda es {lo:.0f}-{hi:.0f} Hz')
        for x, sr, name in got:
            flat, srd = env_of(x, sr, lo, hi)
            if flat is None:
                continue
            f, S = mod_spectrum(flat, srd)
            m = (f > 0.2) & (f < 30)
            j = np.argmax(S[m])
            print(f'  {name}: se mueve sobre todo a {f[m][j]:.2f} Hz con {S[m][j]:.2f} dB de '
                  f'profundidad; el bamboleo total es {np.sqrt((flat ** 2).mean()):.2f} dB rms')
            top = sorted(zip(S[m], f[m]), reverse=True)[:6]
            print('     los seis más fuertes: '
                  + '  '.join(f'{ff:.2f}Hz {ss:.2f}dB' for ss, ff in top))
            # Two partials close together are what makes a deep slow wobble: name them.
            nn = 1 << 20
            P = np.abs(np.fft.rfft(x * np.hanning(len(x)), nn))
            ff = np.fft.rfftfreq(nn, 1 / sr)
            kk = (ff >= lo) & (ff <= hi)
            db = 20 * np.log10(P[kk] + 1e-30)
            db -= db.max()
            pk, _ = signal.find_peaks(db, prominence=6,
                                      distance=max(1, int(0.8 / (ff[1] - ff[0]))))
            pk = [p for p in pk if db[p] > -30]
            if len(pk) > 1:
                fs = ff[kk][pk]
                ds = db[pk]
                print('     sus parciales (dB bajo la más fuerte de la banda): '
                      + '  '.join(f'{a:.1f}:{b:.0f}' for a, b in zip(fs, ds)))
                gaps = np.diff(fs)
                print('     huecos entre ellos: ' + ' '.join(f'{z:.2f}' for z in gaps)
                      + '  <- un hueco pequeño entre dos parciales fuertes ES el bamboleo')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
