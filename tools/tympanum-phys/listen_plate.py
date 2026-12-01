"""**A listening page for two sounds, with the analyser's picture at chosen instants.**

Writes one self-contained HTML file: both sounds playable and pausable, a live analyser while
either plays, and — the part that matters — a set of **snapshots computed here in Python**, the
same window and the same bands for both files, so what is compared at an instant is a measurement
and not whatever the browser's analyser happened to be doing.

    python -I listen_plate.py <a.wav> <b.wav> [--labels "recording,the model"]
                              [--times 0,2,5,10,20,50,100,200,400,800,1600,3200]
                              [--out <page.html>] [--per-octave 6] [--title "..."]

One gain is applied to the second file, the one that minimises the mean absolute difference over
the snapshots from 500 Hz up, so the two are compared on shape and not on level — the same choice
`pair.py --match` makes, and the page says what the gain was.

The snapshot window starts at the instant and its length grows with it (10 ms under 20 ms, 40 ms
under 200, 150 ms after), because a 150 ms window at 2 ms would smear the attack into silence and
a 10 ms window at 3 s has nothing in it. Each snapshot prints its own window on the page.

Nothing is loaded from the network: the sounds are embedded and the page draws its own axes.
"""
import base64
import io as _io
import json
import os
import sys

import numpy as np
import soundfile as sf


def onset(x):
    e = np.abs(x)
    return int(np.argmax(e > 0.03 * e.max()))


def win_ms(t_ms):
    if t_ms < 20:
        return 10.0
    if t_ms < 200:
        return 40.0
    return 150.0


def bands_of(per_oct, lo=50.0, hi=16000.0):
    n = int(round(per_oct * np.log2(hi / lo)))
    return lo * 2.0 ** (np.arange(n + 1) / per_oct)


def spectra(x, sr, times, centres, per_oct):
    """One row a snapshot: the band levels in dB, from a Hann window starting at the instant."""
    edge = 2.0 ** (0.5 / per_oct)
    out = []
    for t in times:
        w = win_ms(t) / 1000.0
        a = int(t / 1000.0 * sr)
        b = min(a + int(w * sr), len(x))
        seg = x[a:b]
        if len(seg) < 32:
            out.append([None] * len(centres))
            continue
        n = 1 << 16
        S = np.abs(np.fft.rfft(seg * np.hanning(len(seg)), n)) ** 2
        f = np.fft.rfftfreq(n, 1 / sr)
        row = []
        for c in centres:
            m = (f >= c / edge) & (f < c * edge)
            if not m.any() or c * edge > 0.5 * sr:
                row.append(None)
            else:
                row.append(round(float(10 * np.log10(S[m].sum() + 1e-30)), 2))
        out.append(row)
    return out


def wav_bytes(x, sr):
    buf = _io.BytesIO()
    sf.write(buf, np.clip(x, -1.0, 1.0).astype('float32'), sr, format='WAV', subtype='PCM_16')
    return buf.getvalue()


PAGE = """<!doctype html>
<html lang="es"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>__TITLE__</title>
<style>
:root{--bg:#0e1116;--fg:#e8edf4;--dim:#8b97a8;--grid:#1e2733;--a:#5bc8ff;--b:#ffb454;--d:#7ee081;
      --card:#151a21;--edge:#232c38}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--fg);
     font:14px/1.5 ui-sans-serif,system-ui,"Segoe UI",Roboto,sans-serif}
.wrap{max-width:1100px;margin:0 auto;padding:20px 16px 48px}
h1{font-size:20px;font-weight:600;margin:0 0 4px}
.sub{color:var(--dim);margin:0 0 20px;font-size:13px}
.card{background:var(--card);border:1px solid var(--edge);border-radius:10px;padding:14px;margin:0 0 14px}
canvas{width:100%;height:auto;display:block;border-radius:6px}
.row{display:flex;flex-wrap:wrap;gap:8px;align-items:center}
button{background:#1d2632;color:var(--fg);border:1px solid var(--edge);border-radius:7px;
       padding:7px 12px;font:inherit;cursor:pointer}
button:hover{background:#263241}
button.on{background:var(--a);color:#06202c;border-color:var(--a)}
button.bon{background:var(--b);color:#2a1b04;border-color:var(--b)}
.key{display:flex;gap:16px;align-items:center;margin:10px 0 0;font-size:13px;color:var(--dim);flex-wrap:wrap}
.key i{display:inline-block;width:22px;height:3px;border-radius:2px;margin-right:6px;vertical-align:middle}
.times{display:flex;flex-wrap:wrap;gap:6px;margin-top:10px}
.times button{padding:5px 9px;font-size:13px}
input[type=range]{flex:1;min-width:160px;accent-color:var(--a)}
.num{font-variant-numeric:tabular-nums;color:var(--dim)}
table{border-collapse:collapse;font-size:12px;width:100%}
th,td{padding:3px 6px;text-align:right;border-bottom:1px solid var(--edge);font-variant-numeric:tabular-nums}
th:first-child,td:first-child{text-align:left}
.note{color:var(--dim);font-size:12.5px;margin-top:10px}
</style></head><body><div class="wrap">
<h1>__TITLE__</h1>
<p class="sub">__SUB__</p>

<div class="card">
  <div class="row">
    <button id="pa">▶ __LA__</button>
    <button id="pb">▶ __LB__</button>
    <button id="stop">⏸ pausa</button>
    <input type="range" id="seek" min="0" max="1000" value="0">
    <span class="num" id="clock">0.00 s</span>
  </div>
  <div class="key">
    <span><i style="background:var(--a)"></i>__LA__</span>
    <span><i style="background:var(--b)"></i>__LB__</span>
    <span><i style="background:var(--d)"></i>diferencia (el modelo menos la grabación)</span>
    <span id="mode">foto fija</span>
  </div>
  <div class="times" id="times"></div>
  <p class="note" id="winnote"></p>
</div>

<div class="card"><canvas id="c" width="1040" height="400"></canvas>
  <p class="note">Las dos curvas juntas, para comparar. Abajo, los dos ecualizadores por
  separado: el que suena se mueve en vivo y el otro queda en la foto del instante.</p></div>

<div class="card" style="display:grid;grid-template-columns:1fr 1fr;gap:12px">
  <div><div class="key" style="margin:0 0 6px"><span><i style="background:var(--a)"></i>__LA__</span></div>
    <canvas id="ba" width="512" height="230"></canvas></div>
  <div><div class="key" style="margin:0 0 6px"><span><i style="background:var(--b)"></i>__LB__</span></div>
    <canvas id="bb" width="512" height="230"></canvas></div>
</div>

<div class="card">
  <div class="row"><button id="tog">mostrar la tabla del instante</button></div>
  <div id="tab" style="display:none;margin-top:10px;max-height:360px;overflow:auto"></div>
</div>
</div>
<script>
const D = __DATA__;
const cv = document.getElementById('c'), g = cv.getContext('2d');
const bars = {a:{cv:document.getElementById('ba')}, b:{cv:document.getElementById('bb')}};
for(const k in bars) bars[k].g = bars[k].cv.getContext('2d');
const F = D.centres, A = D.a.rows, B = D.b.rows, T = D.times;
let at = 0, live = null, playing = null;

const au = {a: new Audio(D.a.src), b: new Audio(D.b.src)};
let actx = null, nodes = {};
function analyser(k){
  if(!actx){ actx = new (window.AudioContext||window.webkitAudioContext)(); }
  if(!nodes[k]){
    const s = actx.createMediaElementSource(au[k]);
    const an = actx.createAnalyser(); an.fftSize = 4096; an.smoothingTimeConstant = 0.35;
    s.connect(an); an.connect(actx.destination);
    nodes[k] = an;
  }
  return nodes[k];
}

const LO = F[0], HI = F[F.length-1];
const PAD = {l:48, r:12, t:14, b:30};
function X(hz){ const w = cv.width-PAD.l-PAD.r;
  return PAD.l + w*Math.log2(hz/LO)/Math.log2(HI/LO); }
function Y(db, lo, hi){ const h = cv.height-PAD.t-PAD.b;
  return PAD.t + h*(1-(db-lo)/(hi-lo)); }

function draw(){
  const rows = [A[at]||[], B[at]||[]];
  let vals = [].concat(rows[0], rows[1]).filter(v=>v!==null);
  let top = vals.length? Math.max(...vals) : 0;
  const lo = top-70, hi = top+6;
  g.clearRect(0,0,cv.width,cv.height);
  // grid
  g.strokeStyle = getComputedStyle(document.body).getPropertyValue('--grid');
  g.fillStyle = '#8b97a8'; g.font = '11px ui-sans-serif,system-ui,sans-serif'; g.lineWidth = 1;
  [50,100,200,500,1000,2000,5000,10000,16000].forEach(hz=>{
    if(hz<LO||hz>HI) return;
    const x = X(hz); g.beginPath(); g.moveTo(x,PAD.t); g.lineTo(x,cv.height-PAD.b); g.stroke();
    g.textAlign='center';
    g.fillText(hz>=1000? (hz/1000)+'k' : hz, x, cv.height-PAD.b+16);
  });
  for(let d=Math.ceil(lo/10)*10; d<hi; d+=10){
    const y = Y(d,lo,hi); g.beginPath(); g.moveTo(PAD.l,y); g.lineTo(cv.width-PAD.r,y); g.stroke();
    g.textAlign='right'; g.fillText(d.toFixed(0), PAD.l-6, y+4);
  }
  const line = (row,col,wd)=>{
    g.strokeStyle = col; g.lineWidth = wd; g.beginPath(); let started=false;
    for(let i=0;i<F.length;i++){ const v=row[i]; if(v===null||v===undefined){started=false;continue;}
      const x=X(F[i]), y=Y(v,lo,hi);
      if(!started){g.moveTo(x,y);started=true;} else g.lineTo(x,y); }
    g.stroke();
  };
  line(rows[0], getComputedStyle(document.body).getPropertyValue('--a').trim(), 2);
  line(rows[1], getComputedStyle(document.body).getPropertyValue('--b').trim(), 2);
  // the difference, on its own zero line in the middle of the panel
  const dif = F.map((_,i)=> (rows[0][i]===null||rows[1][i]===null||rows[0][i]===undefined
                             ||rows[1][i]===undefined)? null : rows[1][i]-rows[0][i]);
  g.setLineDash([4,3]);
  line(dif.map(v=> v===null? null : lo + (hi-lo)*0.5 + v*0.5),
       getComputedStyle(document.body).getPropertyValue('--d').trim(), 1.5);
  g.setLineDash([]);
  g.strokeStyle = '#2b3542'; g.beginPath();
  g.moveTo(PAD.l, Y(lo+(hi-lo)*0.5,lo,hi)); g.lineTo(cv.width-PAD.r, Y(lo+(hi-lo)*0.5,lo,hi));
  g.stroke();
  // the live analyser on top of the frozen pair
  if(live && playing){
    const an = nodes[playing]; const buf = new Float32Array(an.frequencyBinCount);
    an.getFloatFrequencyData(buf);
    const sr = actx.sampleRate, df = sr/an.fftSize;
    const e = Math.pow(2, 0.5/D.per_oct);
    const row = F.map(c=>{
      const i0 = Math.max(1,Math.floor(c/e/df)), i1 = Math.min(buf.length-1, Math.ceil(c*e/df));
      if(i1<=i0) return null;
      let s=0,n=0; for(let i=i0;i<=i1;i++){ if(isFinite(buf[i])){ s+=Math.pow(10,buf[i]/10); n++; } }
      return n? 10*Math.log10(s)+D.live_offset : null;
    });
    g.globalAlpha = 0.9;
    line(row, playing==='a'? '#bfe9ff' : '#ffe0b0', 1.2);
    g.globalAlpha = 1;
  }
  g.fillStyle = '#e8edf4'; g.textAlign='left'; g.font='12px ui-sans-serif,system-ui,sans-serif';
  g.fillText('dB', 10, PAD.t+4);
  drawBars('a', rows[0], lo, hi);
  drawBars('b', rows[1], lo, hi);
}

/// One file's own analyser, as bars a band wide — the frozen snapshot, or the live reading when
/// that file is the one sounding.
function drawBars(k, frozen, lo, hi){
  const c = bars[k].cv, q = bars[k].g;
  const col = getComputedStyle(document.body).getPropertyValue(k==='a'? '--a':'--b').trim();
  q.clearRect(0,0,c.width,c.height);
  const P = {l:34,r:6,t:8,b:22}, w = c.width-P.l-P.r, h = c.height-P.t-P.b;
  q.strokeStyle = getComputedStyle(document.body).getPropertyValue('--grid');
  q.fillStyle = '#8b97a8'; q.font='10px ui-sans-serif,system-ui,sans-serif'; q.lineWidth=1;
  for(let d=Math.ceil(lo/20)*20; d<hi; d+=20){
    const y = P.t + h*(1-(d-lo)/(hi-lo));
    q.beginPath(); q.moveTo(P.l,y); q.lineTo(c.width-P.r,y); q.stroke();
    q.textAlign='right'; q.fillText(d.toFixed(0), P.l-5, y+3);
  }
  [100,1000,10000].forEach(hz=>{ if(hz<LO||hz>HI) return;
    const x = P.l + w*Math.log2(hz/LO)/Math.log2(HI/LO);
    q.textAlign='center'; q.fillText(hz>=1000?(hz/1000)+'k':hz, x, c.height-P.b+14); });
  let row = frozen;
  if(playing===k && nodes[k]){
    const an = nodes[k], buf = new Float32Array(an.frequencyBinCount);
    an.getFloatFrequencyData(buf);
    const sr = actx.sampleRate, df = sr/an.fftSize, e = Math.pow(2,0.5/D.per_oct);
    row = F.map(cc=>{ const i0=Math.max(1,Math.floor(cc/e/df)), i1=Math.min(buf.length-1,Math.ceil(cc*e/df));
      if(i1<=i0) return null; let s=0,n=0;
      for(let i=i0;i<=i1;i++){ if(isFinite(buf[i])){ s+=Math.pow(10,buf[i]/10); n++; } }
      return n? 10*Math.log10(s)+D.live_offset : null; });
  }
  const bw = w/F.length;
  q.fillStyle = col;
  for(let i=0;i<F.length;i++){
    const v = row? row[i] : null; if(v===null||v===undefined) continue;
    const y = P.t + h*(1-Math.min(Math.max((v-lo)/(hi-lo),0),1));
    q.fillRect(P.l + i*bw + 0.5, y, Math.max(bw-1.2,1), c.height-P.b-y);
  }
  q.fillStyle='#8b97a8'; q.textAlign='left';
  q.fillText(playing===k? 'en vivo' : 'foto', P.l+2, P.t+9);
}

function setAt(i){
  at = i;
  document.querySelectorAll('#times button').forEach((b,k)=>b.classList.toggle('on', k===i));
  document.getElementById('winnote').textContent =
    'foto a ' + T[i] + ' ms, ventana de ' + D.wins[i] + ' ms desde ese instante, bandas de 1/'
    + D.per_oct + ' de octava' + (D.gain!==0? '; al modelo se le aplicó ' + D.gain.toFixed(1)
    + ' dB para comparar forma y no nivel' : '');
  const t = T[i]/1000;
  ['a','b'].forEach(k=>{ if(au[k].duration && t < au[k].duration) au[k].currentTime = t; });
  document.getElementById('seek').value = Math.round(1000*t/D.span);
  document.getElementById('clock').textContent = t.toFixed(2)+' s';
  table(); draw();
}

function table(){
  if(document.getElementById('tab').style.display==='none') return;
  let h = '<table><tr><th>Hz</th><th>'+D.a.label+'</th><th>'+D.b.label+'</th><th>dif</th></tr>';
  for(let i=0;i<F.length;i++){
    const x=(A[at]||[])[i], y=(B[at]||[])[i];
    if(x===null||y===null||x===undefined||y===undefined) continue;
    h += '<tr><td>'+(F[i]>=1000? (F[i]/1000).toFixed(2)+'k' : F[i].toFixed(0))+'</td><td>'
      + x.toFixed(1)+'</td><td>'+y.toFixed(1)+'</td><td>'+(y-x>=0?'+':'')+(y-x).toFixed(1)+'</td></tr>';
  }
  document.getElementById('tab').innerHTML = h+'</table>';
}

const tb = document.getElementById('times');
T.forEach((t,i)=>{ const b=document.createElement('button');
  b.textContent = t>=1000? (t/1000)+' s' : t+' ms'; b.onclick=()=>{ stop(); setAt(i); };
  tb.appendChild(b); });

function play(k){
  stop();
  playing = k; live = true;
  analyser(k); if(actx.state==='suspended') actx.resume();
  au[k].play();
  document.getElementById(k==='a'?'pa':'pb').classList.add(k==='a'?'on':'bon');
  document.getElementById('mode').textContent = 'en vivo: '+D[k].label+' (la línea clara)';
  tick();
}
function stop(){
  ['a','b'].forEach(k=>{ au[k].pause(); });
  document.getElementById('pa').classList.remove('on');
  document.getElementById('pb').classList.remove('bon');
  playing=null; live=null;
  document.getElementById('mode').textContent='foto fija';
  draw();
}
function tick(){
  if(!playing) return;
  const t = au[playing].currentTime;
  document.getElementById('clock').textContent = t.toFixed(2)+' s';
  document.getElementById('seek').value = Math.round(1000*t/D.span);
  // the frozen pair follows the clock: the nearest snapshot at or before now
  let i=0; for(let k=0;k<T.length;k++){ if(T[k]/1000<=t+1e-9) i=k; }
  if(i!==at){ at=i;
    document.querySelectorAll('#times button').forEach((b,k)=>b.classList.toggle('on', k===i));
    table(); }
  draw();
  requestAnimationFrame(tick);
}
document.getElementById('pa').onclick=()=>play('a');
document.getElementById('pb').onclick=()=>play('b');
document.getElementById('stop').onclick=stop;
document.getElementById('seek').oninput=(e)=>{
  const t = D.span*e.target.value/1000;
  ['a','b'].forEach(k=>{ if(au[k].duration && t<au[k].duration) au[k].currentTime=t; });
  document.getElementById('clock').textContent=t.toFixed(2)+' s';
  let i=0; for(let k=0;k<T.length;k++){ if(T[k]/1000<=t+1e-9) i=k; }
  at=i; document.querySelectorAll('#times button').forEach((b,k)=>b.classList.toggle('on',k===i));
  table(); draw();
};
document.getElementById('tog').onclick=()=>{
  const el=document.getElementById('tab');
  el.style.display = el.style.display==='none'? 'block':'none';
  document.getElementById('tog').textContent = el.style.display==='none'
    ? 'mostrar la tabla del instante' : 'ocultar la tabla';
  table();
};
window.addEventListener('keydown',e=>{ if(e.code==='Space'){ e.preventDefault();
  if(playing) stop(); else play('a'); } });
setAt(0);
</script></body></html>
"""


def main(argv):
    files, labels, out, per_oct, title = [], None, None, 6, None
    times = [0, 2, 5, 10, 20, 50, 100, 200, 400, 800, 1600, 3200]
    i = 0
    while i < len(argv):
        a = argv[i]
        if a in ('--labels', '--times', '--out', '--per-octave', '--title'):
            i += 1
            v = argv[i]
            if a == '--labels':
                labels = v.split(',')
            elif a == '--times':
                times = [float(z) for z in v.split(',')]
            elif a == '--out':
                out = v
            elif a == '--title':
                title = v
            else:
                per_oct = int(v)
        elif a.startswith('--'):
            print(__doc__)
            return 2
        else:
            files.append(a)
        i += 1
    if len(files) != 2:
        print(__doc__)
        return 2
    labels = labels or [os.path.basename(f)[:-4] for f in files]
    out = out or 'listen_plate.html'
    title = title or (labels[0] + ' contra ' + labels[1])

    edges = bands_of(per_oct)
    centres = [float(np.sqrt(edges[k] * edges[k + 1])) for k in range(len(edges) - 1)]

    got = []
    for p in files:
        x, sr = sf.read(p, always_2d=True)
        x = x[:, 0]
        x = x[max(onset(x) - 48, 0):]
        x = x / max(np.abs(x).max(), 1e-12) * 0.7
        got.append((x, sr))

    rows = [spectra(x, sr, times, centres, per_oct) for x, sr in got]
    # One gain on the second file, from the snapshots over 500 Hz up: shape, not level.
    ds = []
    for ra, rb in zip(rows[0], rows[1]):
        for c, va, vb in zip(centres, ra, rb):
            if c >= 500 and va is not None and vb is not None:
                ds.append(va - vb)
    gain = float(np.median(ds)) if ds else 0.0
    rows[1] = [[None if v is None else round(v + gain, 2) for v in r] for r in rows[1]]
    span = max(len(x) / sr for x, sr in got)

    data = {
        'centres': [round(c, 1) for c in centres],
        'times': times,
        'wins': [win_ms(t) for t in times],
        'per_oct': per_oct,
        'gain': gain,
        'span': span,
        'live_offset': 0.0,
        'a': {'label': labels[0], 'rows': rows[0],
              'src': 'data:audio/wav;base64,' + base64.b64encode(wav_bytes(*got[0])).decode()},
        'b': {'label': labels[1], 'rows': rows[1],
              'src': 'data:audio/wav;base64,' + base64.b64encode(wav_bytes(*got[1])).decode()},
    }
    sub = (f'{len(times)} fotos del analizador, calculadas aquí con la misma ventana y las mismas '
           f'bandas para los dos archivos. Al segundo se le aplicaron {gain:+.1f} dB para que se '
           f'compare la forma y no el nivel. La línea clara, mientras algo suena, es el analizador '
           f'en vivo.')
    html = (PAGE.replace('__DATA__', json.dumps(data))
            .replace('__TITLE__', title).replace('__SUB__', sub)
            .replace('__LA__', labels[0]).replace('__LB__', labels[1]))
    with open(out, 'w', encoding='utf-8') as fh:
        fh.write(html)
    print(f'wrote {out}  ({len(html) / 1e6:.2f} MB, {len(times)} snapshots, '
          f'{len(centres)} bands of 1/{per_oct} octave, gain {gain:+.1f} dB)')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
