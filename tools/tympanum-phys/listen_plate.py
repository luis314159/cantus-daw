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
:root{--bg:#0e1116;--fg:#e8edf4;--dim:#8b97a8;--grid:#1c2531;--grid2:#141b24;
      --a:#5bc8ff;--b:#ffb454;--d:#7ee081;--eq:#c9a6ff;--card:#151a21;--edge:#232c38}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--fg);
     font:14px/1.5 ui-sans-serif,system-ui,"Segoe UI",Roboto,sans-serif;-webkit-user-select:none;user-select:none}
.wrap{max-width:1180px;margin:0 auto;padding:18px 14px 40px}
h1{font-size:19px;font-weight:600;margin:0 0 3px}
.sub{color:var(--dim);margin:0 0 14px;font-size:13px}
.card{background:var(--card);border:1px solid var(--edge);border-radius:10px;padding:12px;margin:0 0 12px}
canvas{display:block;width:100%;height:auto;border-radius:7px;touch-action:none}
#eq{cursor:crosshair}
.row{display:flex;flex-wrap:wrap;gap:7px;align-items:center}
button,select{background:#1d2632;color:var(--fg);border:1px solid var(--edge);border-radius:7px;
       padding:6px 11px;font:inherit;cursor:pointer}
button:hover{background:#263241}
button.on{background:var(--a);color:#06202c;border-color:var(--a)}
button.bon{background:var(--b);color:#2a1b04;border-color:var(--b)}
button.gon{background:#2b3a2e;border-color:#3d5a44;color:#bfe9c8}
button.eon{background:#3a2f55;border-color:#5b4a86;color:#e2d4ff}
.key{display:flex;gap:14px;align-items:center;margin:9px 0 0;font-size:12.5px;color:var(--dim);flex-wrap:wrap}
.key i{display:inline-block;width:20px;height:3px;border-radius:2px;margin-right:5px;vertical-align:middle}
input[type=range]{flex:1;min-width:120px;accent-color:var(--a)}
.num{font-variant-numeric:tabular-nums;color:var(--dim)}
.big{font-variant-numeric:tabular-nums;font-size:15px;color:var(--fg)}
.bands{display:grid;gap:6px;margin-top:4px}
.band{display:grid;grid-template-columns:30px 112px 1fr 92px 1fr 72px 1fr 62px 62px;gap:7px;
      align-items:center;background:#11161d;border:1px solid var(--edge);border-radius:8px;padding:6px 8px}
.band.off{opacity:.45}
.dot{width:20px;height:20px;border-radius:50%;display:grid;place-items:center;font-size:11px;
     font-weight:700;color:#0b1016}
.band select{padding:4px 6px;font-size:13px}
.band .num{font-size:12.5px;text-align:right}
.band button{padding:4px 8px;font-size:12.5px}
.note{color:var(--dim);font-size:12.5px;margin-top:9px}
@media(max-width:820px){.band{grid-template-columns:28px 1fr 1fr;row-gap:5px}}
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
  <div class="key">
    <span><i style="background:var(--a)"></i>__LA__ <span class="num" id="la2"></span></span>
    <span><i style="background:var(--b)"></i>__LB__ <span class="num" id="lb2"></span></span>
    <span><i style="background:var(--d)"></i>el modelo menos la grabación</span>
    <span><i style="background:var(--eq)"></i>la curva del EQ</span>
    <span id="state">en pausa</span>
    <span class="big" id="gap" style="margin-left:auto"></span>
  </div>
</div>

<div class="card">
  <canvas id="eq" width="1140" height="430"></canvas>
  <p class="note" id="hint">Arrastre un nodo: a los lados la frecuencia, arriba y abajo la
  ganancia. La rueda del ratón sobre un nodo cambia su anchura (Q). Doble clic lo apaga o lo
  enciende. El relleno morado es exactamente lo que el filtro hace, y va igual a los dos archivos.</p>
</div>

<div class="card">
  <div class="row" style="margin-bottom:8px">
    <button id="byp" class="eon">EQ activo</button>
    <button id="hold" class="gon">retener picos</button>
    <button id="dif" class="gon">mostrar la diferencia</button>
    <button id="flat">aplanar el EQ</button>
    <span style="color:var(--dim)">suavizado</span>
    <input type="range" id="sm" min="0" max="95" value="55" style="max-width:130px">
    <span class="num" id="smv">0.55</span>
  </div>
  <div class="bands" id="bands"></div>
  <p class="note">«solo» deja oír únicamente esa banda, con faldas de 24 dB por octava: es para
  buscar. Teclas: espacio sonar/pausar, 1 y 2 cambiar de cuál se oye, B puentear el EQ.</p>
</div>

<div class="card" style="display:grid;grid-template-columns:1fr 1fr;gap:12px">
  <div><div class="key" style="margin:0 0 6px"><span><i style="background:var(--a)"></i>__LA__</span></div>
    <canvas id="ba" width="552" height="220"></canvas></div>
  <div><div class="key" style="margin:0 0 6px"><span><i style="background:var(--b)"></i>__LB__</span></div>
    <canvas id="bb" width="552" height="220"></canvas></div>
</div>
</div>
<script>
const D = __DATA__;
const F = D.centres, LO = F[0], HI = F[F.length-1];
const cv = document.getElementById('eq'), g = cv.getContext('2d');
const bars = {a:{cv:document.getElementById('ba')}, b:{cv:document.getElementById('bb')}};
for(const k in bars) bars[k].g = bars[k].cv.getContext('2d');

/* ---------------------------------------------------------------- the EQ's own state */
const TYPES = [['peaking','campana'],['lowshelf','estante bajo'],['highshelf','estante alto'],
               ['lowpass','pasa-bajos'],['highpass','pasa-altos'],['notch','muesca'],
               ['bandpass','pasa-banda']];
const HASGAIN = {peaking:1, lowshelf:1, highshelf:1};
const COLS = ['#c9a6ff','#7ee081','#ff8fb1','#ffd166'];
const eqBands = [
  {on:false, type:'highpass', hz:120,   gain:0,  q:0.71, solo:false},
  {on:false, type:'peaking',  hz:400,   gain:0,  q:1.4,  solo:false},
  {on:false, type:'peaking',  hz:2500,  gain:0,  q:1.4,  solo:false},
  {on:false, type:'highshelf',hz:8000,  gain:0,  q:0.71, solo:false},
];
let bypass = false, holdOn = true, difOn = true;
const EQSPAN = 24;              // the EQ's own dB scale, +-24

/* ---------------------------------------------------------------- audio */
const au = {a:new Audio(D.a.src), b:new Audio(D.b.src)};
for(const k in au){ au[k].preload='auto'; }
let actx=null, an={}, gn={}, fl={}, solo={}, hear='a', running=false;

function build(){
  if(actx) return;
  actx = new (window.AudioContext||window.webkitAudioContext)();
  for(const k of ['a','b']){
    const s = actx.createMediaElementSource(au[k]);
    // One biquad a band, in series, plus two more for the solo (24 dB an octave each side).
    fl[k] = eqBands.map(()=>actx.createBiquadFilter());
    solo[k] = [actx.createBiquadFilter(), actx.createBiquadFilter()];
    an[k] = actx.createAnalyser();
    an[k].fftSize = 8192;
    an[k].smoothingTimeConstant = +document.getElementById('sm').value/100;
    gn[k] = actx.createGain();
    gn[k].gain.value = (k===hear)? 1 : 0;
    let node = s;
    for(const f of fl[k]){ node.connect(f); node = f; }
    for(const f of solo[k]){ node.connect(f); node = f; }
    // The filters sit BEFORE the analyser, so what is heard and what is drawn are one signal.
    node.connect(an[k]); an[k].connect(gn[k]); gn[k].connect(actx.destination);
  }
  push();
}
function setHear(k){
  hear = k; build();
  for(const q of ['a','b']) gn[q].gain.value = (q===k)? 1 : 0;
  document.getElementById('ha').classList.toggle('on', k==='a');
  document.getElementById('hb').classList.toggle('bon', k==='b');
}

/* Every band to both chains. A band that is off is `allpass`, which is how a biquad is told to
   do nothing: rewiring a running graph would click. */
function push(){
  if(!actx) return;
  const s = eqBands.findIndex(b=>b.solo);
  for(const k of ['a','b']){
    eqBands.forEach((b,i)=>{
      const f = fl[k][i];
      if(bypass || !b.on){ f.type='allpass'; f.frequency.value=1000; f.Q.value=1; f.gain.value=0; }
      else { f.type=b.type; f.frequency.value=b.hz; f.Q.value=b.q;
             f.gain.value = HASGAIN[b.type]? b.gain : 0; }
    });
    solo[k].forEach(f=>{
      if(s<0 || bypass){ f.type='allpass'; f.frequency.value=1000; f.Q.value=1; f.gain.value=0; }
      else { f.type='bandpass'; f.frequency.value=eqBands[s].hz;
             f.Q.value=Math.max(eqBands[s].q, 2.0); }
    });
  }
}

/* The chain's magnitude, exactly as the browser will apply it — asked of the nodes themselves. */
const PROBE = 320;
const probeHz = new Float32Array(PROBE);
for(let i=0;i<PROBE;i++) probeHz[i] = LO*Math.pow(HI/LO, i/(PROBE-1));
const magBuf = new Float32Array(PROBE), phBuf = new Float32Array(PROBE);
function response(){
  const out = new Float32Array(PROBE).fill(1);
  if(bypass || !actx) return out;
  const k = 'a';
  for(const f of fl[k].concat(solo[k])){
    f.getFrequencyResponse(probeHz, magBuf, phBuf);
    for(let i=0;i<PROBE;i++) out[i] *= magBuf[i];
  }
  return out;
}

function read(k){
  if(!an[k]) return null;
  const buf = new Float32Array(an[k].frequencyBinCount);
  an[k].getFloatFrequencyData(buf);
  const df = actx.sampleRate/an[k].fftSize, e = Math.pow(2, 0.5/D.per_oct);
  const off = (k==='b')? D.gain : 0;
  return F.map(c=>{
    const i0=Math.max(1,Math.round(c/e/df)), i1=Math.min(buf.length-1,Math.round(c*e/df));
    if(i1<i0) return null;
    let s=0,n=0;
    for(let i=i0;i<=i1;i++){ if(isFinite(buf[i])){ s+=Math.pow(10,buf[i]/10); n++; } }
    return n? 10*Math.log10(s)+off : null;
  });
}

/* ---------------------------------------------------------------- drawing */
const PAD={l:46,r:46,t:16,b:28};
function X(hz){ return PAD.l + (cv.width-PAD.l-PAD.r)*Math.log2(hz/LO)/Math.log2(HI/LO); }
function hzAt(x){ return LO*Math.pow(HI/LO,(x-PAD.l)/(cv.width-PAD.l-PAD.r)); }
let lo=-110, hi=-20;
function Y(db){ return PAD.t + (cv.height-PAD.t-PAD.b)*(1-(db-lo)/(hi-lo)); }
function Ye(db){ const h=cv.height-PAD.t-PAD.b;
  return PAD.t + h*0.5 - h*0.5*(db/EQSPAN); }
const hold = {a:null,b:null};

function fill(row,col){
  if(!row) return;
  g.beginPath(); let started=false, lastX=0;
  for(let i=0;i<F.length;i++){ const v=row[i];
    if(v===null||!isFinite(v)){ continue; }
    const x=X(F[i]), y=Y(v);
    if(!started){ g.moveTo(x,cv.height-PAD.b); g.lineTo(x,y); started=true; } else g.lineTo(x,y);
    lastX=x; }
  if(!started) return;
  g.lineTo(lastX, cv.height-PAD.b); g.closePath(); g.fillStyle=col; g.fill();
}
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
  const P={l:32,r:6,t:8,b:20}, w=c.width-P.l-P.r, h=c.height-P.t-P.b;
  q.strokeStyle='#1c2531'; q.fillStyle='#8b97a8';
  q.font='10px ui-sans-serif,system-ui,sans-serif'; q.lineWidth=1;
  for(let d=Math.ceil(lo/20)*20; d<hi; d+=20){
    const y=P.t+h*(1-(d-lo)/(hi-lo));
    q.beginPath(); q.moveTo(P.l,y); q.lineTo(c.width-P.r,y); q.stroke();
    q.textAlign='right'; q.fillText(d.toFixed(0), P.l-5, y+3); }
  [100,1000,10000].forEach(hz=>{ if(hz<LO||hz>HI) return;
    const x=P.l+w*Math.log2(hz/LO)/Math.log2(HI/LO);
    q.textAlign='center'; q.fillText(hz>=1000?(hz/1000)+'k':hz, x, c.height-P.b+13); });
  if(!row) return;
  const bw=w/F.length; q.fillStyle=col;
  for(let i=0;i<F.length;i++){ const v=row[i]; if(v===null||!isFinite(v)) continue;
    const y=P.t+h*(1-Math.min(Math.max((v-lo)/(hi-lo),0),1));
    q.fillRect(P.l+i*bw+0.5, y, Math.max(bw-1.2,1), c.height-P.b-y); }
  if(holdOn && hold[k]){
    q.strokeStyle='#ffffff77'; q.lineWidth=1.4; q.beginPath(); let st=false;
    for(let i=0;i<F.length;i++){ const v=hold[k][i]; if(v===null||!isFinite(v)){st=false;continue;}
      const x=P.l+i*bw+bw/2, y=P.t+h*(1-Math.min(Math.max((v-lo)/(hi-lo),0),1));
      if(!st){q.moveTo(x,y);st=true;} else q.lineTo(x,y); }
    q.stroke(); }
}

let drag = null, hoverBand = -1;
function frame(){
  const ra=read('a'), rb=read('b');
  if(holdOn){
    for(const [k,r] of [['a',ra],['b',rb]]){
      if(!r) continue;
      if(!hold[k]) hold[k]=r.slice();
      else hold[k]=hold[k].map((v,i)=>{ const x=r[i];
        if(x===null||!isFinite(x)) return v;
        return (v===null||!isFinite(v))? x : Math.max(x, v-0.12); });
    }
  }
  // the vertical scale follows the loudest band, gently
  let vals=[]; [ra,rb].forEach(r=>{ if(r) r.forEach(x=>{ if(x!==null&&isFinite(x)) vals.push(x); }); });
  if(vals.length){ const want=Math.ceil((Math.max(...vals)+8)/5)*5; hi+=(want-hi)*0.08; lo=hi-90; }

  g.clearRect(0,0,cv.width,cv.height);
  // grid
  g.strokeStyle='#141b24'; g.lineWidth=1;
  [63,80,125,160,250,315,500,630,1250,1600,2500,3150,5000,6300,12500].forEach(hz=>{
    if(hz<LO||hz>HI) return; const x=X(hz);
    g.beginPath(); g.moveTo(x,PAD.t); g.lineTo(x,cv.height-PAD.b); g.stroke(); });
  g.strokeStyle='#1c2531'; g.fillStyle='#8b97a8';
  g.font='11px ui-sans-serif,system-ui,sans-serif';
  [50,100,200,400,1000,2000,4000,8000,16000].forEach(hz=>{ if(hz<LO||hz>HI) return;
    const x=X(hz); g.beginPath(); g.moveTo(x,PAD.t); g.lineTo(x,cv.height-PAD.b); g.stroke();
    g.textAlign='center'; g.fillText(hz>=1000?(hz/1000)+'k':hz, x, cv.height-PAD.b+15); });
  for(let d=Math.ceil(lo/10)*10; d<hi; d+=10){
    const y=Y(d); g.beginPath(); g.moveTo(PAD.l,y); g.lineTo(cv.width-PAD.r,y); g.stroke();
    g.textAlign='right'; g.fillText(d.toFixed(0), PAD.l-6, y+4); }
  // the EQ's own scale on the right
  g.strokeStyle='#241d33'; g.fillStyle='#9a86c4';
  for(let d=-EQSPAN; d<=EQSPAN; d+=6){
    const y=Ye(d); g.beginPath(); g.moveTo(cv.width-PAD.r,y); g.lineTo(cv.width-PAD.r+6,y); g.stroke();
    g.textAlign='left'; g.fillText((d>0?'+':'')+d, cv.width-PAD.r+9, y+4); }
  g.strokeStyle='#2e2742'; g.beginPath();
  g.moveTo(PAD.l,Ye(0)); g.lineTo(cv.width-PAD.r,Ye(0)); g.stroke();

  if(D.snap){
    const t=au.a.currentTime; let j=0;
    for(let k=0;k<D.times.length;k++) if(D.times[k]/1000<=t+1e-9) j=k;
    curve(D.snap.a[j], '#5bc8ff33', 1.4, [3,3]);
    curve(D.snap.b[j], '#ffb45433', 1.4, [3,3]);
  }
  fill(ra,'#5bc8ff1c'); fill(rb,'#ffb4541c');
  if(holdOn){ curve(hold.a,'#5bc8ff55',1); curve(hold.b,'#ffb45455',1); }
  curve(ra,'#5bc8ff',2); curve(rb,'#ffb454',2);
  if(difOn && ra && rb){
    const mid=lo+(hi-lo)*0.5;
    const d=F.map((_,i)=>{ const x=ra[i],y=rb[i];
      return (x===null||y===null||!isFinite(x)||!isFinite(y))? null : mid+(y-x)*0.5; });
    curve(d,'#7ee081',1.4,[4,3]);
  }

  // ---- the EQ: its response, filled from the 0 dB line, and its handles
  if(actx){
    const m = response();
    g.beginPath(); g.moveTo(X(probeHz[0]), Ye(0));
    for(let i=0;i<PROBE;i++){
      const db = Math.max(-EQSPAN, Math.min(EQSPAN, 20*Math.log10(Math.max(m[i],1e-7))));
      g.lineTo(X(probeHz[i]), Ye(db)); }
    g.lineTo(X(probeHz[PROBE-1]), Ye(0)); g.closePath();
    g.fillStyle = bypass? '#c9a6ff10' : '#c9a6ff30'; g.fill();
    g.strokeStyle = bypass? '#c9a6ff55' : '#c9a6ff'; g.lineWidth=2; g.beginPath();
    for(let i=0;i<PROBE;i++){
      const db = Math.max(-EQSPAN, Math.min(EQSPAN, 20*Math.log10(Math.max(m[i],1e-7))));
      const x=X(probeHz[i]), y=Ye(db);
      if(i===0) g.moveTo(x,y); else g.lineTo(x,y); }
    g.stroke();
  }
  eqBands.forEach((b,i)=>{
    const x=X(b.hz), y=Ye(HASGAIN[b.type]? b.gain : 0);
    const r = (i===hoverBand || (drag&&drag.i===i))? 11 : 8.5;
    g.beginPath(); g.arc(x,y,r,0,6.2832);
    g.fillStyle = b.on? COLS[i] : '#2a3442';
    g.globalAlpha = b.on? 1 : 0.8; g.fill(); g.globalAlpha=1;
    g.lineWidth=2; g.strokeStyle='#0e1116'; g.stroke();
    g.fillStyle = b.on? '#0b1016' : '#8b97a8';
    g.font='bold 11px ui-sans-serif,system-ui,sans-serif';
    g.textAlign='center'; g.textBaseline='middle'; g.fillText(String(i+1), x, y+0.5);
    g.textBaseline='alphabetic';
    if(i===hoverBand || (drag&&drag.i===i)){
      const label = (b.hz>=1000? (b.hz/1000).toFixed(2)+' kHz' : b.hz.toFixed(0)+' Hz')
        + (HASGAIN[b.type]? '  '+(b.gain>=0?'+':'')+b.gain.toFixed(1)+' dB' : '')
        + '  Q '+b.q.toFixed(2);
      g.font='11px ui-sans-serif,system-ui,sans-serif';
      const w=g.measureText(label).width+10;
      g.fillStyle='#0e1116dd';
      g.fillRect(Math.min(Math.max(x-w/2,PAD.l),cv.width-PAD.r-w), y-30, w, 18);
      g.fillStyle='#e8edf4'; g.textAlign='center';
      g.fillText(label, Math.min(Math.max(x,PAD.l+w/2),cv.width-PAD.r-w/2), y-17);
    }
  });
  g.fillStyle='#8b97a8'; g.textAlign='left';
  g.font='11px ui-sans-serif,system-ui,sans-serif';
  g.fillText('dB (espectro)', 8, PAD.t-4);
  g.textAlign='right'; g.fillText('dB (EQ)', cv.width-6, PAD.t-4);

  drawBars('a',ra); drawBars('b',rb);
  if(ra&&rb){
    let top=-1e9; for(let i=0;i<F.length;i++){ const x=ra[i]; if(x!==null&&isFinite(x)) top=Math.max(top,x); }
    let s=0,n=0;
    for(let i=0;i<F.length;i++){ const x=ra[i],y=rb[i];
      if(F[i]<500||x===null||y===null||!isFinite(x)||!isFinite(y)||x<top-60) continue;
      s+=Math.abs(y-x); n++; }
    document.getElementById('gap').textContent = n? ('ahora: '+(s/n).toFixed(1)
      +' dB de diferencia media, de 500 Hz arriba') : '';
  }
  const t=au.a.currentTime;
  document.getElementById('clock').textContent=t.toFixed(2)+' s';
  if(!seeking) document.getElementById('seek').value=Math.round(1000*t/D.span);
  if(running) requestAnimationFrame(frame);
}

/* ---------------------------------------------------------------- the band rows */
function rows(){
  const host=document.getElementById('bands'); host.innerHTML='';
  eqBands.forEach((b,i)=>{
    const el=document.createElement('div');
    el.className='band'+(b.on?'':' off');
    el.innerHTML =
      '<div class="dot" style="background:'+(b.on?COLS[i]:'#2a3442')+'">'+(i+1)+'</div>'
      + '<select data-t="'+i+'">' + TYPES.map(t=>'<option value="'+t[0]+'"'
          +(t[0]===b.type?' selected':'')+'>'+t[1]+'</option>').join('') + '</select>'
      + '<input type="range" data-f="'+i+'" min="0" max="1000" value="'
          + Math.round(1000*Math.log2(b.hz/LO)/Math.log2(HI/LO)) + '">'
      + '<span class="num" id="fz'+i+'"></span>'
      + '<input type="range" data-g="'+i+'" min="-240" max="240" value="'+Math.round(b.gain*10)+'">'
      + '<span class="num" id="gz'+i+'"></span>'
      + '<input type="range" data-q="'+i+'" min="20" max="2400" value="'+Math.round(b.q*100)+'">'
      + '<button data-on="'+i+'" class="'+(b.on?'eon':'')+'">'+(b.on?'puesta':'apagada')+'</button>'
      + '<button data-s="'+i+'" class="'+(b.solo?'on':'')+'">solo</button>';
    host.appendChild(el);
  });
  host.querySelectorAll('select').forEach(s=>s.onchange=e=>{
    const i=+e.target.dataset.t; eqBands[i].type=e.target.value;
    eqBands[i].on=true; push(); rows(); if(!running) frame(); });
  host.querySelectorAll('[data-f]').forEach(s=>s.oninput=e=>{
    const i=+e.target.dataset.f;
    eqBands[i].hz = LO*Math.pow(HI/LO, +e.target.value/1000);
    eqBands[i].on=true; push(); labels(); if(!running) frame(); });
  host.querySelectorAll('[data-g]').forEach(s=>s.oninput=e=>{
    const i=+e.target.dataset.g; eqBands[i].gain=+e.target.value/10;
    eqBands[i].on=true; push(); labels(); if(!running) frame(); });
  host.querySelectorAll('[data-q]').forEach(s=>s.oninput=e=>{
    const i=+e.target.dataset.q; eqBands[i].q=+e.target.value/100;
    eqBands[i].on=true; push(); labels(); if(!running) frame(); });
  host.querySelectorAll('[data-on]').forEach(s=>s.onclick=e=>{
    const i=+e.target.dataset.on; eqBands[i].on=!eqBands[i].on;
    if(!eqBands[i].on) eqBands[i].solo=false; push(); rows(); if(!running) frame(); });
  host.querySelectorAll('[data-s]').forEach(s=>s.onclick=e=>{
    const i=+e.target.dataset.s; const was=eqBands[i].solo;
    eqBands.forEach(b=>b.solo=false); eqBands[i].solo=!was;
    if(eqBands[i].solo) eqBands[i].on=true; push(); rows(); if(!running) frame(); });
  labels();
}
function labels(){
  eqBands.forEach((b,i)=>{
    document.getElementById('fz'+i).textContent =
      b.hz>=1000? (b.hz/1000).toFixed(2)+' kHz' : b.hz.toFixed(0)+' Hz';
    document.getElementById('gz'+i).textContent = HASGAIN[b.type]
      ? ((b.gain>=0?'+':'')+b.gain.toFixed(1)+' dB') : 'Q '+b.q.toFixed(2);
  });
}

/* ---------------------------------------------------------------- dragging the nodes */
function near(x,y){
  let best=-1, bd=18*18;
  eqBands.forEach((b,i)=>{
    const dx=x-X(b.hz), dy=y-Ye(HASGAIN[b.type]? b.gain : 0);
    const d=dx*dx+dy*dy; if(d<bd){ bd=d; best=i; } });
  return best;
}
function pos(e){ const r=cv.getBoundingClientRect();
  return [(e.clientX-r.left)*cv.width/r.width, (e.clientY-r.top)*cv.height/r.height]; }
cv.addEventListener('pointerdown', e=>{
  build();
  const [x,y]=pos(e); const i=near(x,y);
  if(i<0) return;
  drag={i}; eqBands[i].on=true; cv.setPointerCapture(e.pointerId); push(); rows();
  if(!running) frame();
});
cv.addEventListener('pointermove', e=>{
  const [x,y]=pos(e);
  if(!drag){ const i=near(x,y); if(i!==hoverBand){ hoverBand=i; if(!running) frame(); }
    cv.style.cursor = i>=0? 'grab' : 'crosshair'; return; }
  const b=eqBands[drag.i];
  b.hz = Math.min(HI, Math.max(LO, hzAt(Math.min(Math.max(x,PAD.l),cv.width-PAD.r))));
  if(HASGAIN[b.type]){
    const h=cv.height-PAD.t-PAD.b;
    b.gain = Math.max(-EQSPAN, Math.min(EQSPAN, (PAD.t+h*0.5-y)/(h*0.5)*EQSPAN));
  }
  push(); rows(); if(!running) frame();
});
cv.addEventListener('pointerup', e=>{ drag=null; cv.releasePointerCapture(e.pointerId); });
cv.addEventListener('pointerleave', ()=>{ hoverBand=-1; if(!running) frame(); });
cv.addEventListener('wheel', e=>{
  const [x,y]=pos(e); const i = (drag? drag.i : near(x,y)); if(i<0) return;
  e.preventDefault();
  const b=eqBands[i];
  b.q = Math.max(0.2, Math.min(24, b.q*(e.deltaY>0? 0.88 : 1/0.88)));
  b.on=true; push(); rows(); if(!running) frame();
}, {passive:false});
cv.addEventListener('dblclick', e=>{
  const [x,y]=pos(e); const i=near(x,y); if(i<0) return;
  eqBands[i].on=!eqBands[i].on; if(!eqBands[i].on) eqBands[i].solo=false;
  push(); rows(); if(!running) frame();
});

/* ---------------------------------------------------------------- transport */
let seeking=false;
function play(){
  build(); if(actx.state==='suspended') actx.resume();
  const t=au.a.currentTime;
  for(const k of ['a','b']){ if(au[k].duration && t<au[k].duration) au[k].currentTime=t; au[k].play(); }
  running=true;
  document.getElementById('state').textContent='en vivo, los dos a la vez';
  document.getElementById('play').classList.add('on');
  requestAnimationFrame(frame); sync();
}
function stop(){
  for(const k of ['a','b']) au[k].pause();
  running=false;
  document.getElementById('state').textContent='en pausa';
  document.getElementById('play').classList.remove('on');
}
function sync(){
  if(!running) return;
  if(au.b.duration && Math.abs(au.b.currentTime-au.a.currentTime)>0.03
     && au.a.currentTime<au.b.duration) au.b.currentTime=au.a.currentTime;
  setTimeout(sync,250);
}
document.getElementById('play').onclick=()=>{ running? stop() : play(); };
document.getElementById('stop').onclick=stop;
document.getElementById('ha').onclick=()=>setHear('a');
document.getElementById('hb').onclick=()=>setHear('b');
document.getElementById('byp').onclick=e=>{ bypass=!bypass;
  e.target.classList.toggle('eon',!bypass);
  e.target.textContent = bypass? 'EQ puenteado' : 'EQ activo'; push(); if(!running) frame(); };
document.getElementById('hold').onclick=e=>{ holdOn=!holdOn; hold.a=hold.b=null;
  e.target.classList.toggle('gon',holdOn); if(!running) frame(); };
document.getElementById('dif').onclick=e=>{ difOn=!difOn;
  e.target.classList.toggle('gon',difOn); if(!running) frame(); };
document.getElementById('flat').onclick=()=>{
  eqBands.forEach(b=>{ b.on=false; b.gain=0; b.solo=false; });
  push(); rows(); if(!running) frame(); };
document.getElementById('sm').oninput=e=>{
  const v=+e.target.value/100; document.getElementById('smv').textContent=v.toFixed(2);
  for(const k in an) an[k].smoothingTimeConstant=v; };
document.getElementById('seek').oninput=e=>{ seeking=true;
  const t=D.span*e.target.value/1000;
  for(const k of ['a','b']) if(au[k].duration && t<au[k].duration) au[k].currentTime=t;
  document.getElementById('clock').textContent=t.toFixed(2)+' s'; if(!running) frame(); };
document.getElementById('seek').onchange=()=>{ seeking=false; };
window.addEventListener('keydown',e=>{
  if(e.code==='Space'){ e.preventDefault(); running?stop():play(); }
  if(e.key==='1') setHear('a'); if(e.key==='2') setHear('b');
  if(e.key==='b'||e.key==='B') document.getElementById('byp').click(); });
document.getElementById('la2').textContent=D.a.secs.toFixed(2)+' s · '+D.a.rate+' Hz';
document.getElementById('lb2').textContent=D.b.secs.toFixed(2)+' s · '+D.b.rate+' Hz';
rows(); frame();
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
    html = (PAGE.replace('__DATA__', json.dumps(data))
            .replace('__TITLE__', title).replace('__SUB__', sub)
            .replace('__LA__', labels[0]).replace('__LB__', labels[1]))
    with open(out, 'w', encoding='utf-8') as fh:
        fh.write(html)
    print(f'wrote {out}  ({len(html) / 1e6:.2f} MB, live, {len(centres)} bands of '
          f'1/{per_oct} octave, gain {gain:+.1f} dB'
          + (f', {len(times)} snapshots behind' if snaps else '') + ')')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
