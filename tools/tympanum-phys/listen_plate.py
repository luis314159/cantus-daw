"""**A listening page for two sounds, with both analysers running live.**

Writes one self-contained HTML file: the two sounds play **in step**, both spectra move in real
time, and only the one you choose is audible. Pause, seek, swap which one you hear, peak hold, and
a live reading of how far apart they are.

    python -I listen_plate.py <a.wav> <b.wav> [--labels "recording,the model"]
                              [--out <page.html>] [--per-octave 6] [--title "..."]
                              [--snapshots] [--times 0,2,5,10,20,50,100,200,400,800,1600,3200]

How both can be seen while one is heard: each file goes `source -> analyser -> gain -> output`,
and the gain of the one you are not listening to is zero. Both graphs are therefore pulled every
block and both analysers read real data; muting by `audio.muted` would not do, because an element
that is muted is still mixed and a node that reaches nothing may not be processed at all.

One gain is applied to the second file's **displayed** curve — the median difference over the
snapshot grid from 500 Hz up — so the two are compared on shape and not on level, the same choice
`pair.py --match` makes. The page says what it was. The audio itself is untouched.

**The filter** is there to hunt: pick a mode — band-pass to isolate a region, a peaking boost
to highlight it without losing the rest, low-pass, high-pass or a notch to take something out —
set its frequency by the slider or by clicking the spectrum, and it is applied **identically to
both files**, before the analysers, so what you hear and what you see are the same thing and the
comparison stays fair. Two biquads in series for the band-pass and the notch, so their skirts fall
24 dB an octave and a band really is isolated.

**What a live analyser cannot show you**, and it is worth knowing before reading one: it has a
window, so the first milliseconds are not resolvable in it. The attack differences this round
measured — the stick's click, 6 dB in the first millisecond over 5.7 kHz — are invisible here by
construction. `--snapshots` adds the frozen pair computed in Python, which can see them, as a
faint pair of reference curves behind the live ones.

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
            row.append(None if (not m.any() or c * edge > 0.5 * sr)
                       else round(float(10 * np.log10(S[m].sum() + 1e-30)), 2))
        out.append(row)
    return out


def wav_bytes(x, sr):
    buf = _io.BytesIO()
    sf.write(buf, np.clip(x, -1.0, 1.0).astype('float32'), sr, format='WAV', subtype='PCM_16')
    return buf.getvalue()


PAGE = r"""<!doctype html>
<html lang="es"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>__TITLE__</title>
<style>
:root{--bg:#0e1116;--fg:#e8edf4;--dim:#8b97a8;--grid:#1e2733;--a:#5bc8ff;--b:#ffb454;--d:#7ee081;
      --card:#151a21;--edge:#232c38}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--fg);
     font:14px/1.5 ui-sans-serif,system-ui,"Segoe UI",Roboto,sans-serif}
.wrap{max-width:1140px;margin:0 auto;padding:20px 16px 48px}
h1{font-size:20px;font-weight:600;margin:0 0 4px}
.sub{color:var(--dim);margin:0 0 18px;font-size:13px}
.card{background:var(--card);border:1px solid var(--edge);border-radius:10px;padding:14px;margin:0 0 14px}
canvas{width:100%;height:auto;display:block;border-radius:6px}
.row{display:flex;flex-wrap:wrap;gap:8px;align-items:center}
button{background:#1d2632;color:var(--fg);border:1px solid var(--edge);border-radius:7px;
       padding:7px 12px;font:inherit;cursor:pointer}
button:hover{background:#263241}
button.on{background:var(--a);color:#06202c;border-color:var(--a)}
button.bon{background:var(--b);color:#2a1b04;border-color:var(--b)}
button.gon{background:#2b3a2e;border-color:#3d5a44;color:#bfe9c8}
.key{display:flex;gap:16px;align-items:center;margin:10px 0 0;font-size:13px;color:var(--dim);flex-wrap:wrap}
.key i{display:inline-block;width:22px;height:3px;border-radius:2px;margin-right:6px;vertical-align:middle}
input[type=range]{flex:1;min-width:150px;accent-color:var(--a)}
.num{font-variant-numeric:tabular-nums;color:var(--dim)}
.big{font-variant-numeric:tabular-nums;font-size:15px;color:var(--fg)}
.note{color:var(--dim);font-size:12.5px;margin-top:10px}
.grid2{display:grid;grid-template-columns:1fr 1fr;gap:12px}
@media(max-width:760px){.grid2{grid-template-columns:1fr}}
</style></head><body><div class="wrap">
<h1>__TITLE__</h1>
<p class="sub">__SUB__</p>

<div class="card">
  <div class="row">
    <button id="play">▶ sonar los dos en sincronía</button>
    <button id="stop">⏸ pausa</button>
    <span style="color:var(--dim)">se oye:</span>
    <button id="ha" class="on">__LA__</button>
    <button id="hb">__LB__</button>
    <input type="range" id="seek" min="0" max="1000" value="0">
    <span class="num" id="clock">0.00 s</span>
  </div>
  <div class="row" style="margin-top:10px">
    <button id="hold" class="gon">retener picos</button>
    <button id="dif" class="gon">mostrar la diferencia</button>
    <span style="color:var(--dim)">suavizado</span>
    <input type="range" id="sm" min="0" max="95" value="55" style="max-width:150px">
    <span class="num" id="smv">0.55</span>
    <span class="big" id="gap" style="margin-left:auto"></span>
  </div>
  <div class="row" style="margin-top:10px;border-top:1px solid var(--edge);padding-top:10px">
    <span style="color:var(--dim)">filtro</span>
    <button id="f0" class="gon">sin filtro</button>
    <button id="f1">pasa-banda</button>
    <button id="f2">realce</button>
    <button id="f3">pasa-bajos</button>
    <button id="f4">pasa-altos</button>
    <button id="f5">muesca</button>
  </div>
  <div class="row" style="margin-top:8px">
    <span style="color:var(--dim)">frecuencia</span>
    <input type="range" id="ff" min="0" max="1000" value="500">
    <span class="num" id="ffv" style="min-width:76px">1.00 kHz</span>
    <span style="color:var(--dim)">ancho</span>
    <input type="range" id="fq" min="5" max="200" value="40" style="max-width:120px">
    <span class="num" id="fqv" style="min-width:48px">Q 4.0</span>
    <span style="color:var(--dim)">realce</span>
    <input type="range" id="fg" min="-18" max="18" value="12" style="max-width:110px">
    <span class="num" id="fgv" style="min-width:52px">+12 dB</span>
  </div>
  <p class="note">Pinche el espectro grande para poner ahí la frecuencia; con el filtro puesto, se
  oye y se ve lo mismo, y va igual a los dos archivos. Teclas: espacio sonar/pausar, 1 y 2 cambiar
  de cuál se oye, 0 quitar el filtro, flechas mover la frecuencia.</p>
  <div class="key">
    <span><i style="background:var(--a)"></i>__LA__</span>
    <span><i style="background:var(--b)"></i>__LB__</span>
    <span><i style="background:var(--d)"></i>el modelo menos la grabación</span>
    <span id="state">en pausa</span>
  </div>
</div>

<div class="card"><canvas id="c" width="1100" height="400"></canvas>
  <p class="note">Los dos a la vez, en vivo. El analizador tiene ventana, así que los primeros
  milisegundos no se resuelven aquí: para el ataque está la página de fotos.__SNAPNOTE__</p></div>

<div class="card grid2">
  <div><div class="key" style="margin:0 0 6px"><span><i style="background:var(--a)"></i>__LA__</span>
    <span id="la2" class="num"></span></div>
    <canvas id="ba" width="540" height="240"></canvas></div>
  <div><div class="key" style="margin:0 0 6px"><span><i style="background:var(--b)"></i>__LB__</span>
    <span id="lb2" class="num"></span></div>
    <canvas id="bb" width="540" height="240"></canvas></div>
</div>
</div>
<script>
const D = __DATA__;
const F = D.centres, LO = F[0], HI = F[F.length-1];
const cv = document.getElementById('c'), g = cv.getContext('2d');
const bars = {a:{cv:document.getElementById('ba')}, b:{cv:document.getElementById('bb')}};
for(const k in bars) bars[k].g = bars[k].cv.getContext('2d');

const au = {a:new Audio(D.a.src), b:new Audio(D.b.src)};
for(const k in au){ au[k].preload='auto'; au[k].crossOrigin='anonymous'; }
let actx=null, an={}, gn={}, fl={}, hear='a', running=false, holdOn=true, difOn=true;
let fmode=0;
const hold = {a:null, b:null};

/* Both files are analysed at once while one is heard: each goes
   source -> analyser -> gain -> output, and the gain of the one not being heard is zero.
   `audio.muted` would not do - a muted element is still mixed, and a node that reaches
   nothing may not be processed at all, so its analyser would read silence. */
function build(){
  if(actx) return;
  actx = new (window.AudioContext||window.webkitAudioContext)();
  for(const k of ['a','b']){
    const s = actx.createMediaElementSource(au[k]);
    // Two biquads in series, so a band-pass or a notch falls 24 dB an octave and a band really
    // is isolated. They sit BEFORE the analyser, so what is heard and what is drawn are the
    // same signal, and they are set identically for both files so the comparison stays fair.
    fl[k] = [actx.createBiquadFilter(), actx.createBiquadFilter()];
    an[k] = actx.createAnalyser();
    an[k].fftSize = 8192;
    an[k].smoothingTimeConstant = +document.getElementById('sm').value/100;
    gn[k] = actx.createGain();
    gn[k].gain.value = (k===hear)? 1 : 0;
    s.connect(fl[k][0]); fl[k][0].connect(fl[k][1]); fl[k][1].connect(an[k]);
    an[k].connect(gn[k]); gn[k].connect(actx.destination);
  }
  applyFilter();
}

/* The filter, the same for both files. `allpass` is how a biquad is told to do nothing: it leaves
   the magnitude alone, and bypassing by reconnecting the graph while it plays would click. */
const MODES = ['off','bandpass','peaking','lowpass','highpass','notch'];
function applyFilter(){
  const m = MODES[fmode], hz = fhz(), q = +document.getElementById('fq').value/10,
        gdb = +document.getElementById('fg').value;
  for(const k in fl){
    fl[k].forEach((f,i)=>{
      if(m==='off'){ f.type='allpass'; f.frequency.value=1000; f.Q.value=1; f.gain.value=0; return; }
      if(m==='peaking'){
        // One peak does the lifting; the second does nothing, or the boost would double.
        f.type = i===0? 'peaking' : 'allpass';
        f.frequency.value = hz; f.Q.value = q; f.gain.value = gdb;
        return;
      }
      if(m==='lowpass'||m==='highpass'){ f.type=m; f.frequency.value=hz; f.Q.value=0.707; return; }
      f.type = m; f.frequency.value = hz; f.Q.value = q;   // bandpass, notch: both sections
    });
  }
  for(let i=0;i<MODES.length;i++)
    document.getElementById('f'+i).classList.toggle('gon', i===fmode);
  document.getElementById('ffv').textContent = hz>=1000? (hz/1000).toFixed(2)+' kHz'
                                                       : hz.toFixed(0)+' Hz';
  document.getElementById('fqv').textContent = 'Q '+q.toFixed(1);
  document.getElementById('fgv').textContent = (gdb>=0?'+':'')+gdb+' dB';
  if(!running) frame();
}
function fhz(){ const v=+document.getElementById('ff').value/1000;
  return LO*Math.pow(HI/LO, v); }
function setHear(k){
  hear = k; build();
  for(const q of ['a','b']) gn[q].gain.value = (q===k)? 1 : 0;
  document.getElementById('ha').classList.toggle('on', k==='a');
  document.getElementById('hb').classList.toggle('bon', k==='b');
}

/* The levels one analyser reads, folded into the page's bands. */
function read(k){
  if(!an[k]) return null;
  const buf = new Float32Array(an[k].frequencyBinCount);
  an[k].getFloatFrequencyData(buf);
  const df = actx.sampleRate/an[k].fftSize, e = Math.pow(2, 0.5/D.per_oct);
  const off = (k==='b')? D.gain : 0;
  return F.map(c=>{
    const i0 = Math.max(1, Math.round(c/e/df)), i1 = Math.min(buf.length-1, Math.round(c*e/df));
    if(i1 < i0) return null;
    let s=0, n=0;
    for(let i=i0;i<=i1;i++){ if(isFinite(buf[i])){ s += Math.pow(10, buf[i]/10); n++; } }
    return n? 10*Math.log10(s/1) + off : null;
  });
}

const PAD={l:48,r:12,t:14,b:30};
function X(hz){ return PAD.l + (cv.width-PAD.l-PAD.r)*Math.log2(hz/LO)/Math.log2(HI/LO); }
let lo=-110, hi=-20;
function autoscale(rows){
  let v=[]; rows.forEach(r=>{ if(r) r.forEach(x=>{ if(x!==null&&isFinite(x)) v.push(x); }); });
  if(!v.length) return;
  const top = Math.max(...v);
  const want = Math.ceil((top+8)/5)*5;
  hi += (want-hi)*0.08; lo = hi-90;
}
function Y(db){ return PAD.t + (cv.height-PAD.t-PAD.b)*(1-(db-lo)/(hi-lo)); }

function curve(row,col,wd,dash){
  if(!row) return;
  g.setLineDash(dash||[]); g.strokeStyle=col; g.lineWidth=wd; g.beginPath();
  let started=false;
  for(let i=0;i<F.length;i++){ const v=row[i];
    if(v===null||!isFinite(v)){ started=false; continue; }
    const x=X(F[i]), y=Y(v);
    if(!started){ g.moveTo(x,y); started=true; } else g.lineTo(x,y); }
  g.stroke(); g.setLineDash([]);
}

function drawBars(k,row){
  const c=bars[k].cv, q=bars[k].g;
  const col=getComputedStyle(document.body).getPropertyValue(k==='a'?'--a':'--b').trim();
  q.clearRect(0,0,c.width,c.height);
  const P={l:34,r:6,t:8,b:22}, w=c.width-P.l-P.r, h=c.height-P.t-P.b;
  q.strokeStyle=getComputedStyle(document.body).getPropertyValue('--grid');
  q.fillStyle='#8b97a8'; q.font='10px ui-sans-serif,system-ui,sans-serif'; q.lineWidth=1;
  for(let d=Math.ceil(lo/20)*20; d<hi; d+=20){
    const y=P.t+h*(1-(d-lo)/(hi-lo));
    q.beginPath(); q.moveTo(P.l,y); q.lineTo(c.width-P.r,y); q.stroke();
    q.textAlign='right'; q.fillText(d.toFixed(0), P.l-5, y+3); }
  [100,1000,10000].forEach(hz=>{ if(hz<LO||hz>HI) return;
    const x=P.l+w*Math.log2(hz/LO)/Math.log2(HI/LO);
    q.textAlign='center'; q.fillText(hz>=1000?(hz/1000)+'k':hz, x, c.height-P.b+14); });
  if(!row) return;
  const bw=w/F.length;
  q.fillStyle=col;
  for(let i=0;i<F.length;i++){ const v=row[i]; if(v===null||!isFinite(v)) continue;
    const y=P.t+h*(1-Math.min(Math.max((v-lo)/(hi-lo),0),1));
    q.fillRect(P.l+i*bw+0.5, y, Math.max(bw-1.2,1), c.height-P.b-y); }
  if(holdOn && hold[k]){
    q.strokeStyle='#ffffff88'; q.lineWidth=1.5; q.beginPath(); let st=false;
    for(let i=0;i<F.length;i++){ const v=hold[k][i]; if(v===null||!isFinite(v)){st=false;continue;}
      const x=P.l+i*bw+bw/2, y=P.t+h*(1-Math.min(Math.max((v-lo)/(hi-lo),0),1));
      if(!st){q.moveTo(x,y);st=true;} else q.lineTo(x,y); }
    q.stroke(); }
}

function frame(){
  const ra = read('a'), rb = read('b');
  if(holdOn){
    for(const [k,r] of [['a',ra],['b',rb]]){
      if(!r) continue;
      if(!hold[k]) hold[k]=r.slice();
      else hold[k]=hold[k].map((v,i)=>{
        const x=r[i]; if(x===null||!isFinite(x)) return v;
        return (v===null||!isFinite(v))? x : Math.max(x, v-0.12); });
    }
  }
  autoscale([ra,rb]);
  g.clearRect(0,0,cv.width,cv.height);
  g.strokeStyle=getComputedStyle(document.body).getPropertyValue('--grid');
  g.fillStyle='#8b97a8'; g.font='11px ui-sans-serif,system-ui,sans-serif'; g.lineWidth=1;
  [50,100,200,500,1000,2000,5000,10000,16000].forEach(hz=>{ if(hz<LO||hz>HI) return;
    const x=X(hz); g.beginPath(); g.moveTo(x,PAD.t); g.lineTo(x,cv.height-PAD.b); g.stroke();
    g.textAlign='center'; g.fillText(hz>=1000?(hz/1000)+'k':hz, x, cv.height-PAD.b+16); });
  for(let d=Math.ceil(lo/10)*10; d<hi; d+=10){
    const y=Y(d); g.beginPath(); g.moveTo(PAD.l,y); g.lineTo(cv.width-PAD.r,y); g.stroke();
    g.textAlign='right'; g.fillText(d.toFixed(0), PAD.l-6, y+4); }
  if(D.snap){
    const t = au.a.currentTime; let j=0;
    for(let k=0;k<D.times.length;k++) if(D.times[k]/1000<=t+1e-9) j=k;
    curve(D.snap.a[j], '#5bc8ff44', 1.5, [3,3]);
    curve(D.snap.b[j], '#ffb45444', 1.5, [3,3]);
  }
  const A=getComputedStyle(document.body).getPropertyValue('--a').trim();
  const B=getComputedStyle(document.body).getPropertyValue('--b').trim();
  if(holdOn){ curve(hold.a, A+'55', 1); curve(hold.b, B+'55', 1); }
  curve(ra, A, 2); curve(rb, B, 2);
  if(difOn && ra && rb){
    const mid = lo + (hi-lo)*0.5;
    const d = F.map((_,i)=>{ const x=ra[i], y=rb[i];
      return (x===null||y===null||!isFinite(x)||!isFinite(y))? null : mid + (y-x)*0.5; });
    g.strokeStyle='#2b3542'; g.beginPath(); g.moveTo(PAD.l,Y(mid)); g.lineTo(cv.width-PAD.r,Y(mid));
    g.stroke();
    curve(d, getComputedStyle(document.body).getPropertyValue('--d').trim(), 1.5, [4,3]);
  }
  // where the filter is working, so the eye knows what the ear is being given
  if(fmode!==0){
    const m=MODES[fmode], hz=fhz(), q=+document.getElementById('fq').value/10;
    g.fillStyle = m==='notch'? '#ff6b6b18' : '#5bc8ff14';
    if(m==='lowpass'){ g.fillRect(PAD.l, PAD.t, X(hz)-PAD.l, cv.height-PAD.t-PAD.b); }
    else if(m==='highpass'){ g.fillRect(X(hz), PAD.t, cv.width-PAD.r-X(hz), cv.height-PAD.t-PAD.b); }
    else { const bw=hz/Math.max(q,0.1);
      const x0=X(Math.max(LO, hz-bw/2)), x1=X(Math.min(HI, hz+bw/2));
      g.fillRect(x0, PAD.t, Math.max(x1-x0,2), cv.height-PAD.t-PAD.b); }
    g.strokeStyle = m==='notch'? '#ff6b6b99' : '#5bc8ff99'; g.lineWidth=1;
    g.beginPath(); g.moveTo(X(hz),PAD.t); g.lineTo(X(hz),cv.height-PAD.b); g.stroke();
    g.fillStyle='#cfe6f5'; g.textAlign='center'; g.font='11px ui-sans-serif,system-ui,sans-serif';
    g.fillText(m+' '+(hz>=1000? (hz/1000).toFixed(2)+'k' : hz.toFixed(0)), X(hz), PAD.t+12);
  }
  g.fillStyle='#e8edf4'; g.textAlign='left'; g.font='12px ui-sans-serif,system-ui,sans-serif';
  g.fillText('dB', 10, PAD.t+4);
  drawBars('a', ra); drawBars('b', rb);
  // how far apart they are right now, over 500 Hz up, where both have something to say
  if(ra && rb){
    let s=0, n=0, top=-1e9;
    for(let i=0;i<F.length;i++){ const x=ra[i], y=rb[i];
      if(x===null||y===null||!isFinite(x)||!isFinite(y)) continue;
      top=Math.max(top,x); }
    for(let i=0;i<F.length;i++){ const x=ra[i], y=rb[i];
      if(F[i]<500||x===null||y===null||!isFinite(x)||!isFinite(y)||x<top-60) continue;
      s+=Math.abs(y-x); n++; }
    document.getElementById('gap').textContent = n? ('ahora están a '+(s/n).toFixed(1)
      +' dB de media, de 500 Hz arriba') : '';
  }
  const t=au.a.currentTime;
  document.getElementById('clock').textContent=t.toFixed(2)+' s';
  if(!seeking) document.getElementById('seek').value=Math.round(1000*t/D.span);
  if(running) requestAnimationFrame(frame); else drawIdle();
}
function drawIdle(){ /* the last frame stays on screen when paused */ }

let seeking=false;
function play(){
  build(); if(actx.state==='suspended') actx.resume();
  const t=au.a.currentTime;
  for(const k of ['a','b']){ if(au[k].duration && t<au[k].duration) au[k].currentTime=t; au[k].play(); }
  running=true;
  document.getElementById('state').textContent='en vivo, los dos a la vez';
  document.getElementById('play').classList.add('on');
  requestAnimationFrame(frame);
  sync();
}
function stop(){
  for(const k of ['a','b']) au[k].pause();
  running=false;
  document.getElementById('state').textContent='en pausa';
  document.getElementById('play').classList.remove('on');
}
/* The two elements are kept in step: B is nudged if it drifts more than 30 ms from A. */
function sync(){
  if(!running) return;
  if(au.b.duration && Math.abs(au.b.currentTime-au.a.currentTime)>0.03
     && au.a.currentTime<au.b.duration) au.b.currentTime=au.a.currentTime;
  setTimeout(sync, 250);
}
document.getElementById('play').onclick=()=>{ running? stop() : play(); };
document.getElementById('stop').onclick=stop;
document.getElementById('ha').onclick=()=>setHear('a');
document.getElementById('hb').onclick=()=>setHear('b');
document.getElementById('hold').onclick=(e)=>{ holdOn=!holdOn; hold.a=hold.b=null;
  e.target.classList.toggle('gon',holdOn); if(!running) frame(); };
document.getElementById('dif').onclick=(e)=>{ difOn=!difOn; e.target.classList.toggle('gon',difOn);
  if(!running) frame(); };
document.getElementById('sm').oninput=(e)=>{
  const v=+e.target.value/100; document.getElementById('smv').textContent=v.toFixed(2);
  for(const k in an) an[k].smoothingTimeConstant=v; };
document.getElementById('seek').oninput=(e)=>{ seeking=true;
  const t=D.span*e.target.value/1000;
  for(const k of ['a','b']) if(au[k].duration && t<au[k].duration) au[k].currentTime=t;
  document.getElementById('clock').textContent=t.toFixed(2)+' s';
  if(!running) frame(); };
document.getElementById('seek').onchange=()=>{ seeking=false; };
for(let i=0;i<MODES.length;i++)
  document.getElementById('f'+i).onclick=()=>{ fmode=i; applyFilter(); };
['ff','fq','fg'].forEach(id=>document.getElementById(id).oninput=applyFilter);
cv.addEventListener('pointerdown', e=>{
  const r=cv.getBoundingClientRect(), x=(e.clientX-r.left)*cv.width/r.width;
  if(x<PAD.l||x>cv.width-PAD.r) return;
  const hz = LO*Math.pow(HI/LO, (x-PAD.l)/(cv.width-PAD.l-PAD.r));
  document.getElementById('ff').value =
    Math.round(1000*Math.log2(hz/LO)/Math.log2(HI/LO));
  if(fmode===0) fmode=1;
  applyFilter();
});
window.addEventListener('keydown',e=>{ if(e.code==='Space'){ e.preventDefault(); running?stop():play(); }
  if(e.key==='1') setHear('a'); if(e.key==='2') setHear('b');
  if(e.key==='0'){ fmode=0; applyFilter(); }
  if(e.key==='ArrowLeft'||e.key==='ArrowRight'){
    const el=document.getElementById('ff');
    el.value = Math.min(1000, Math.max(0, +el.value + (e.key==='ArrowRight'? 8 : -8)));
    if(fmode===0) fmode=1;
    applyFilter(); e.preventDefault(); } });
document.getElementById('la2').textContent=D.a.secs.toFixed(2)+' s · '+D.a.rate+' Hz';
document.getElementById('lb2').textContent=D.b.secs.toFixed(2)+' s · '+D.b.rate+' Hz';
applyFilter();
frame();
</script></body></html>
"""


def main(argv):
    files, labels, out, per_oct, title, snaps = [], None, None, 6, None, False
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
        elif a == '--snapshots':
            snaps = True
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
    ds = [va - vb
          for ra, rb in zip(rows[0], rows[1])
          for c, va, vb in zip(centres, ra, rb)
          if c >= 500 and va is not None and vb is not None]
    gain = float(np.median(ds)) if ds else 0.0

    data = {
        'centres': [round(c, 1) for c in centres],
        'times': times,
        'per_oct': per_oct,
        'gain': round(gain, 2),
        'span': max(len(x) / sr for x, sr in got),
        'a': {'label': labels[0], 'rate': got[0][1], 'secs': len(got[0][0]) / got[0][1],
              'src': 'data:audio/wav;base64,' + base64.b64encode(wav_bytes(*got[0])).decode()},
        'b': {'label': labels[1], 'rate': got[1][1], 'secs': len(got[1][0]) / got[1][1],
              'src': 'data:audio/wav;base64,' + base64.b64encode(wav_bytes(*got[1])).decode()},
    }
    if snaps:
        data['snap'] = {
            'a': rows[0],
            'b': [[None if v is None else round(v + gain, 2) for v in r] for r in rows[1]],
        }
    sub = (f'Los dos suenan en sincronía y los dos analizadores corren en vivo; se oye el que usted '
           f'elija. Al segundo se le aplicaron {gain:+.1f} dB en pantalla para que se compare la '
           f'forma y no el nivel — el sonido va intacto. Bandas de 1/{per_oct} de octava. '
           f'Con el filtro puede aislar o realzar lo que oiga, igual en los dos. '
           f'Espacio: sonar o pausar. 1 y 2: cambiar de cuál se oye. 0: quitar el filtro.')
    snapnote = (' Las curvas punteadas de fondo son las fotos calculadas en Python en el instante '
                'del reloj.' if snaps else '')
    html = (PAGE.replace('__DATA__', json.dumps(data))
            .replace('__TITLE__', title).replace('__SUB__', sub)
            .replace('__SNAPNOTE__', snapnote)
            .replace('__LA__', labels[0]).replace('__LB__', labels[1]))
    with open(out, 'w', encoding='utf-8') as fh:
        fh.write(html)
    print(f'wrote {out}  ({len(html) / 1e6:.2f} MB, live, {len(centres)} bands of '
          f'1/{per_oct} octave, gain {gain:+.1f} dB'
          + (f', {len(times)} snapshots behind' if snaps else '') + ')')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
