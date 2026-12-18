"use strict";
// The page's views and events (data and the player's core are in escuchar.html).
const QS = f => {
  const q = (DATA.questions || []).slice();
  if (f.extra) q.push(f.extra);
  if (f.steps && stepsOf(f).length && DATA.best_question)
    q.push({id:"best", label:DATA.best_question, opts:(DATA.best_from||[]).filter(k=>LABEL[k]).map(k=>LABEL[k]).concat(stepsOf(f).map(st=>st.label))});
  return q;
};
const STEPQ = ["peor","igual","mejor"];
const GQ = DATA.general || [];
document.getElementById("ttl").textContent = DATA.title || "Escucha";
document.getElementById("sub").textContent = DATA.subtitle || "";

function navDraw(){
  const done = f => { const x = A.f[f.id]; return x && (Object.keys(x.q).length || x.note || Object.keys(x.blind).length || Object.values(x.c||{}).some(Boolean)); };
  document.getElementById("navlist").innerHTML = FOLDERS.map((f,i)=>
    `<button class="${i===view?"on":""}" data-nav="${i}"><span>${f.id.slice(0,2)} · ${esc(f.title)}</span><span class="tick">${done(f)?"✓":""}</span></button>`
  ).join("") + `<button class="${view===FOLDERS.length?"on":""}" data-nav="${FOLDERS.length}"><span>Resumen y envío</span></button>`;
}

function specBox(f, k, tag, id){
  const [s,e] = segRange(f, audios[k]);
  const segHtml = seg==="full" ? "" : `<div class="seg" style="left:${s/f.dur*100}%;width:${(e-s)/f.dur*100}%"></div>`;
  return `<div class="spec" data-spec="${id}"><img id="${id}" src="${k?img(f,k):""}" alt="">
    <div class="hold" style="left:${f.held/f.dur*100}%" title="aquí termina la nota sostenida"></div>${segHtml}
    <div class="ph"></div><span class="tag" id="${id}-tag">${esc(tag)}</span>
    ${id==="specCur" && blind && !blind.answered ? '<div class="hidden">imagen oculta durante la prueba a ciegas</div>' : ""}</div>
    <div class="axis"><span>0 s</span><span>0–6 kHz · línea punteada: fin de la nota sostenida</span><span>${f.dur.toFixed(1)} s</span></div>`;
}

function blindCard(f){
  const r = fa(f.id).blind;
  const score = o => r[o] ? `${r[o].ok} de ${r[o].n}` : "sin rondas";
  const opps = (DATA.blind || []).filter(o => clipsOf(f).includes(o));
  let body;
  if (!blind) {
    body = `<div class="row"><span class="lab">Contra</span>
      ${opps.map(o=>`<button class="btn" data-blind="${o}">Empezar: real vs ${esc(LABEL[o])}</button>`).join("")}</div>`;
  } else {
    const rd = blind.answered ? fa(f.id).rounds[blind.answered.i] : null;
    const res = blind.answered ? `<div class="blindres">${blind.answered.ok ? '<b class="good">Acertaste.</b>' : '<b class="badc">Fallaste:</b> te engañó.'}
      A era <b>${LABEL[blind.map.A]}</b>, B era <b>${LABEL[blind.map.B]}</b>.
      <div class="desc" style="margin-top:6px">${blind.answered.ok ? "¿Qué te delató? (qué oíste, en qué momento)" : "¿Qué te hizo creer que era el real?"}</div>
      <textarea data-why="${f.id}|${blind.answered.i}" placeholder="por ejemplo: el ataque, el final, más dulce, más áspero, el cuerpo grave…">${esc(rd && rd.why || "")}</textarea>
      <div class="row"><button class="btn" data-blind="${blind.opp}">Otra ronda<kbd>O</kbd></button> <button class="btn" data-blind="off">Terminar</button></div></div>` : "";
    body = `<div class="row"><span class="lab">Escucha</span>
      <button class="btn ${cur===blind.map.A?"on":""}" data-bplay="A">A<kbd>A</kbd></button>
      <button class="btn ${cur===blind.map.B?"on":""}" data-bplay="B">B<kbd>B</kbd></button>
      <span class="help">cambia entre A y B tantas veces como quieras</span></div>
      <div class="row"><span class="lab">¿Cuál es el real?</span>
      <button class="btn" data-bans="A" ${blind.answered?"disabled":""}>A es el real</button>
      <button class="btn" data-bans="B" ${blind.answered?"disabled":""}>B es el real</button></div>${res}`;
  }
  return `<div class="card"><h3><span class="n">2</span>A ciegas <small>para que el nombre no influya · varias rondas por nota · aciertos: ${opps.map(o=>esc(LABEL[o])+" "+score(o)).join(" · ")}</small></h3>
    <div class="desc">Si no distingues el real del modelo (cerca de la mitad de aciertos tras varias rondas), el modelo ya engaña al oído.</div>${body}</div>`;
}

function vcol(f,k){
  const x = fa(f.id), locked = blind && !blind.answered;
  return `<div class="vcol ${cur===k?"on":""}">
    <button class="btn ${k} ${cur===k?"on":""}" data-play="${k}" ${locked?"disabled":""}>▶ ${LABEL[k]}<kbd>${VKEY[k]}</kbd></button>
    <div class="thumb" data-thumb="${k}"><img src="${img(f,k)}" alt=""><div class="ph" data-ph="${k}"></div></div>
    <div class="desc">${esc(DATA.rate_question || "¿Cuánto suena a real? (1-5)")}</div>${chips(f.id,"r_"+k,["1","2","3","4","5"])}
    <textarea data-cnote="${f.id}|${k}" placeholder="Tus comentarios sobre ${LABEL[k]}…">${esc(x.c[k]||"")}</textarea>
    <button class="btn small" data-stamp="${f.id}|${k}" title="Añade al comentario el instante que está sonando">＋ marcar el instante</button></div>`;
}
function playerCard(f){
  const sb = (v,t,kb) => `<button class="btn ${seg===v?"on":""}" data-seg="${v}">${t}<kbd>${kb}</kbd></button>`;
  return `<div class="card"><h3><span class="n">1</span>Comparar <small>al cambiar sigue en el mismo instante · califica y comenta cada uno</small></h3>
    ${(()=>{ const ks = DATA.columns.map(c=>c.key).filter(k=>clipsOf(f).includes(k)); return `<div class="vgrid" style="--cols:${ks.length}">${ks.map(k=>vcol(f,k)).join("")}</div>`; })()}
    <div class="row"><span class="lab">Tramo</span>${sb("full","Nota completa","F")}${sb("attack","Solo el ataque","T")}${sb("release","Solo el final","E")}
      <button class="btn ${loop?"on":""}" data-opt="loop">Repetir<kbd>L</kbd></button>
      <button class="btn ${keepPos?"on":""}" data-opt="keep">Mantener el instante al cambiar</button></div>
    <div class="now"><span id="nowName">${cur ? (blind&&!blind.answered ? "?" : LABEL[cur]) : "—"}</span><span class="t" id="tnow"></span>
      <span class="help"> · <kbd>Espacio</kbd> reproducir/pausa · <kbd>←</kbd> al inicio · clic en la imagen para saltar</span></div>
    ${specBox(f, blind&&!blind.answered ? null : (cur || MAIN), blind&&!blind.answered ? "?" : (cur ? LABEL[cur] : LABEL[MAIN]), "specCur")}
    <div style="height:10px"></div>
    ${specBox(f, REF, "Referencia: " + LABEL[REF], "specRef")}</div>`;
}

function stepsCard(f){
  const sts = stepsOf(f);
  if (!f.steps || !sts.length) return "";
  const rows = sts.map((st,i)=>{
    const qid = "step_"+st.version;
    const first = (DATA.best_from||[]).find(k=>LABEL[k]);
    const vs = i===0 ? (first ? "frente a: " + LABEL[first] : "") : "frente a: " + sts[i-1].label;
    return `<tr><td><button class="btn ${cur===st.key?"on":""}" data-play="${st.key}" ${blind&&!blind.answered?"disabled":""}>${esc(st.label)}${i<9?`<kbd>${i+1}</kbd>`:""}</button>
      <div class="desc">${esc(st.desc)}</div></td><td><div class="desc">${vs}</div>${chips(f.id, qid, STEPQ)}</td></tr>`;
  }).join("");
  return `<div class="card"><h3><span class="n">3</span>${esc(DATA.steps_title || "Los pasos")} <small>${esc(DATA.steps_help || "")}</small></h3>
    <table class="q">${rows}</table></div>`;
}

function notesCard(f){
  const x = fa(f.id);
  const rows = QS(f).map(q=>`<tr><td>${esc(q.label)}</td><td>${chips(f.id,q.id,q.opts)}</td></tr>`).join("");
  return `<div class="card"><h3><span class="n">${f.steps&&stepsOf(f).length?4:3}</span>Tus notas</h3><table class="q">${rows}</table>
    <div style="height:8px"></div><textarea data-note="${f.id}" placeholder="Lo que oyes: qué suena raro, en qué momento, comparado con qué…">${esc(x.note)}</textarea></div>`;
}

function summary(){
  const tot = o => FOLDERS.reduce((s,f)=>{ const r=(A.f[f.id]||{blind:{}}).blind[o]; return r?[s[0]+r.ok,s[1]+r.n]:s; },[0,0]);
  const pc = (o,n) => n ? ` (${Math.round(o/n*100)} %)` : "";
  const totals = (DATA.blind||[]).map(o => { const [k,n] = tot(o); return `vs ${esc(LABEL[o])}: <b>${k} de ${n}</b>${pc(k,n)}`; }).join(" · ");
  const rows = GQ.map(q=>`<tr><td>${esc(q.label)}</td><td>${chips("g",q.id,q.opts)}</td></tr>`).join("");
  return `<h2>Resumen y envío</h2><div class="meta">Responde lo general, revisa el texto y cópialo en el chat.</div>
    <div class="card"><h3>A ciegas, en total</h3>
      <div>${esc(LABEL[REF])} ${totals}</div>
      <div class="desc">Cerca del 50 % = no los distingues. Cerca del 100 % = se oye claramente cuál es el real.</div></div>
    <div class="card"><h3>En general</h3><table class="q">${rows}</table><div style="height:8px"></div>
      <textarea data-note="g" placeholder="${esc(DATA.general_placeholder || "Lo que más le falta al modelo…")}">${esc(A.g.note||"")}</textarea></div>
    <div class="card"><h3>Tus respuestas</h3><div class="row"><button class="btn on" id="copy2">Copiar respuestas</button><button class="btn" id="dl2">Descargar .txt</button>
      <button class="btn" id="wipe">Borrar todo</button></div><pre class="out">${esc(report())}</pre></div>`;
}

function render(){
  navDraw();
  const m = document.getElementById("main");
  if (view === FOLDERS.length) { m.innerHTML = summary(); return; }
  const f = FOLDERS[view];
  m.innerHTML = `<h2>${f.id.slice(0,2)} · ${esc(f.title)}</h2>
    <div class="meta">Toma real: ${esc(f.ref)} · ${esc(f.room)} · todo igualado a −23 LUFS: no toques el volumen</div>
    <div class="focus">${esc(f.focus)}</div>
    ${f.warn ? '<div class="warn">'+esc(f.warn)+'</div>' : ""}
    ${playerCard(f)}${blindCard(f)}${stepsCard(f)}${notesCard(f)}
    <div class="row">${view>0?'<button class="btn" data-nav="'+(view-1)+'">← Anterior<kbd>P</kbd></button>':""}
      <button class="btn" data-nav="${view+1}">${view+1<FOLDERS.length?"Siguiente →":"Ir al resumen →"}<kbd>N</kbd></button></div>`;
}
function drawNow(){ if (view < FOLDERS.length) { const y = scrollY; render(); scrollTo(0,y); } }

function go(i){ if (i<0||i>FOLDERS.length) return; stopAll(); view=i; seg="full"; if (i<FOLDERS.length) loadFolder(FOLDERS[i]); else { audios={}; cur=null; blind=null; } render(); scrollTo(0,0); }

function startBlind(opp){
  if (opp==="off") { blind=null; if(cur) audios[cur].pause(); cur=null; drawNow(); return; }
  if (cur) audios[cur].pause(); cur=null;
  const realA = Math.random() < 0.5;
  blind = {opp, map: realA ? {A:REF,B:opp} : {A:opp,B:REF}, answered:null};
  drawNow();
}
function answerBlind(which){
  if (!blind || blind.answered) return;
  const ok = blind.map[which]===REF, r = fa(FOLDERS[view].id).blind;
  r[blind.opp] = r[blind.opp] || {ok:0,n:0}; r[blind.opp].n++; if (ok) r[blind.opp].ok++;
  const rs = fa(FOLDERS[view].id).rounds; rs.push({opp:blind.opp, ok, why:""});
  blind.answered = {ok, i:rs.length-1}; save(); drawNow();
  const ta = document.querySelector("textarea[data-why]"); if (ta) ta.focus();
}

function report(){
  const L = [`${DATA.title || "Escucha"} — notas (${new Date().toLocaleString("es-MX")})`, ""];
  for (const f of FOLDERS) {
    const x = A.f[f.id]; if (!x) continue;
    const lines = [];
    for (const k of DATA.columns.map(c=>c.key)) { const r=x.q["r_"+k], c=(x.c||{})[k];
      if (r||c) lines.push(`- ${LABEL[k]}: ${r?r+"/5":"sin calificar"}${c?" — "+c.trim().replace(/\n+/g," / "):""}`); }
    for (const q of QS(f)) if (x.q[q.id]) lines.push(`- ${q.label}: ${x.q[q.id]}`);
    const st = stepsOf(f).filter(s=>x.q["step_"+s.version]).map(s=>`${s.label} ${x.q["step_"+s.version]}`);
    if (st.length) lines.push("- Pasos (cada uno frente al anterior): "+st.join("; "));
    for (const o of (DATA.blind||[])) if (x.blind[o]) {
      lines.push(`- A ciegas, ${LABEL[REF]} vs ${LABEL[o]}: ${x.blind[o].ok} de ${x.blind[o].n} aciertos`);
      (x.rounds||[]).forEach((rd,i)=>{ if (rd.opp===o) lines.push(`    ronda ${i+1}: ${rd.ok?"acertó":"falló"}${rd.why?" — "+rd.why.trim().replace(/\n+/g," / "):""}`); }); }
    if (x.note) lines.push("- Notas: "+x.note.trim().replace(/\n+/g," / "));
    if (lines.length) L.push(`== ${f.id} (${f.title}) ==`, ...lines, "");
  }
  const g = GQ.filter(q=>A.g[q.id]).map(q=>`- ${q.label} ${A.g[q.id]}`);
  if (A.g.note) g.push("- Lo que más le falta: "+A.g.note.trim().replace(/\n+/g," / "));
  if (g.length) L.push("== En general ==", ...g);
  return L.join("\n");
}
function toast(t){ const e=document.getElementById("toast"); e.textContent=t; e.style.display="block"; setTimeout(()=>e.style.display="none",1600); }
function copyOut(){ const t=report(); (navigator.clipboard ? navigator.clipboard.writeText(t) : Promise.reject()).then(()=>toast("Copiado: pégalo en el chat"),()=>{
  const ta=document.createElement("textarea"); ta.value=t; document.body.appendChild(ta); ta.select(); document.execCommand("copy"); ta.remove(); toast("Copiado: pégalo en el chat"); }); }
function download(){ const b=new Blob([report()],{type:"text/plain;charset=utf-8"}); const a=document.createElement("a"); a.href=URL.createObjectURL(b); a.download=(DATA.storage_key||"escucha")+"-notas.txt"; a.click(); }

document.addEventListener("click", ev => {
  const t = ev.target.closest("button, .spec, .thumb"); if (!t) return;
  const d = t.dataset;
  if (d.nav!==undefined) return go(+d.nav);
  if (d.stamp) { const [fid,k]=d.stamp.split("|"); const ta=document.querySelector(`textarea[data-cnote="${d.stamp}"]`);
    const t = cur ? audios[cur].currentTime : 0; const add = `[${t.toFixed(1)} s] `;
    ta.value = ta.value + (ta.value && !ta.value.endsWith("\n") ? "\n" : "") + add; fa(fid).c[k]=ta.value; save(); ta.focus(); ta.setSelectionRange(ta.value.length, ta.value.length); return; }
  if (d.thumb) { if (blind && !blind.answered) return; const f=FOLDERS[view], r=t.getBoundingClientRect();
    if (cur!==d.thumb) play(d.thumb); const a=audios[cur]; a.currentTime=Math.max(0,Math.min((ev.clientX-r.left)/r.width*f.dur,(a.duration||f.dur)-0.01)); if (a.paused) a.play(); return; }
  if (d.play) return play(d.play);
  if (d.bplay) return play(blind.map[d.bplay]);
  if (d.bans) return answerBlind(d.bans);
  if (d.blind) return startBlind(d.blind);
  if (d.seg) { seg=d.seg; if (cur) { const a=audios[cur]; a.currentTime=segRange(FOLDERS[view],a)[0]; } return drawNow(); }
  if (d.opt==="loop") { loop=!loop; return drawNow(); }
  if (d.opt==="keep") { keepPos=!keepPos; return drawNow(); }
  if (d.q) { const store = d.f==="g" ? A.g : fa(d.f).q; store[d.q] = store[d.q]===d.v ? undefined : d.v; if (store[d.q]===undefined) delete store[d.q]; save();
    if (view===FOLDERS.length) { const y=scrollY; render(); scrollTo(0,y); } else drawNow(); return; }
  if (t.id==="copyBtn"||t.id==="copy2") return copyOut();
  if (t.id==="dlBtn"||t.id==="dl2") return download();
  if (t.id==="wipe") { if (confirm("¿Borrar todas tus respuestas?")) { A={f:{},g:{}}; save(); render(); } return; }
  if (t.classList.contains("spec") && view<FOLDERS.length) {
    const f=FOLDERS[view]; if (!cur) play(t.dataset.spec==="specRef"?REF:(blind?blind.map.A:MAIN));
    const r=t.getBoundingClientRect(), a=audios[cur]; a.currentTime=Math.max(0,Math.min((ev.clientX-r.left)/r.width*f.dur, (a.duration||f.dur)-0.01)); if (a.paused) a.play();
  }
});
document.addEventListener("input", ev => {
  const d = ev.target.dataset;
  if (d.cnote) { const [fid,k]=d.cnote.split("|"); fa(fid).c[k]=ev.target.value; save(); navDraw(); return; }
  if (d.why) { const [fid,i]=d.why.split("|"); const rd=fa(fid).rounds[+i]; if (rd) { rd.why=ev.target.value; save(); } return; }
  if (d.note===undefined) return;
  if (d.note==="g") A.g.note = ev.target.value; else fa(d.note).note = ev.target.value;
  save(); navDraw();
  if (view===FOLDERS.length) { const p=document.querySelector("pre.out"); if (p) p.textContent=report(); }
});
document.addEventListener("keydown", ev => {
  if (ev.target.tagName==="TEXTAREA"||ev.ctrlKey||ev.metaKey||ev.altKey) return;
  const k = ev.key.toLowerCase(), f = FOLDERS[view];
  if (k==="n") return go(view+1);
  if (k==="p") return go(view-1);
  if (!f) return;
  const locked = blind && !blind.answered;
  if (k===" ") { ev.preventDefault(); return togglePlay(); }
  if (k==="arrowleft"||k==="home") { ev.preventDefault(); return restart(); }
  if (!locked) { const c = DATA.columns.find(c => (c.kbd||"").toLowerCase()===k && clipsOf(f).includes(c.key)); if (c) return play(c.key); }
  if (!locked && f.steps && k>="1" && k<="9") { const st = stepsOf(f)[+k-1]; if (st) return play(st.key); }
  if (blind && blind.answered && k==="o") return startBlind(blind.opp);
  if (blind && (k==="a"||k==="b")) return play(blind.map[k.toUpperCase()]);
  if (k==="f"||k==="t"||k==="e") { seg={f:"full",t:"attack",e:"release"}[k]; if (cur) audios[cur].currentTime=segRange(f,audios[cur])[0]; return drawNow(); }
  if (k==="l") { loop=!loop; return drawNow(); }
});

go(0);
requestAnimationFrame(tick);
