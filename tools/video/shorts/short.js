// A short's titles, moved by one time variable (tools/video/shorts/README.md). Nothing here
// reads the clock: window.shortSetTime(t) sets every moving value for time t (seconds into
// the short), so render.mjs steps it frame by frame and each frame is exact.
// ?short=<id>&lang=en|es&times=<the scene's JSON notes, URI-encoded>&dur=<s>
"use strict";

const Q = new URLSearchParams(location.search);
const LANG = Q.get("lang") === "es" ? "es" : "en";
const TIMES = JSON.parse(Q.get("times") || "{}");
const W = (o) => (typeof o === "string" ? o : o[LANG]);

// The end card's words, shared by every short.
const END = {
  line1: { en: "Free and open source", es: "Gratis y de código abierto" },
  os: {
    en: "<b>Windows</b> · <b>Linux</b> · <b>macOS</b> (preview)",
    es: "<b>Windows</b> · <b>Linux</b> · <b>macOS</b> (vista previa)",
  },
};

// Each short: its band, its captions (from, words, a step number or none) and its credit.
// A caption's `from` is seconds, or the name of a time the scene wrote in its JSON
// (film.rs's notes); it lasts until the next caption, or the end card.
const SHORTS = {
  stems: {
    kicker: { en: "Cantus · a 30-second how-to", es: "Cantus · tutorial de 30 s" },
    title: { en: "Split any song into stems with AI", es: "Separa cualquier canción en pistas con IA" },
    end: 3.6,
    captions: [
      { from: 0.25, words: { en: "A whole song on one track", es: "Una canción completa en una pista" } },
      { from: 2.7, step: 1, words: { en: "Right-click ▸ <em>Separate stems…</em>", es: "Clic derecho ▸ <em>Separar stems…</em>" } },
      { from: 5.4, step: 2, words: { en: "Six parts, best quality ▸ <em>Separate</em>", es: "Seis partes, calidad máxima ▸ <em>Separar</em>" } },
      { from: "separate_at", words: { en: "The AI runs <em>on your computer</em>: nothing is uploaded", es: "La IA corre <em>en tu computadora</em>: no se sube nada" } },
      { from: "stems_at", words: { en: "Six tracks, <em>on your PC, no cloud</em>", es: "Seis pistas, <em>en tu PC, sin nube</em>" } },
      { from: "solo_vocals_at", words: { en: "Just the <em>vocals</em>", es: "Solo la <em>voz</em>" } },
      { from: "solo_drums_at", words: { en: "Just the <em>drums</em>", es: "Solo la <em>batería</em>" } },
      { from: "solo_bass_at", words: { en: "The <em>bass</em>", es: "El <em>bajo</em>" } },
      { from: "solo_guitar_at", words: { en: "The <em>guitar</em>", es: "La <em>guitarra</em>" } },
      { from: "solo_piano_at", words: { en: "The <em>piano</em>", es: "El <em>piano</em>" } },
      { from: "karaoke_at", words: { en: "<em>Karaoke</em>: everything but the voice", es: "<em>Karaoke</em>: todo menos la voz" } },
    ],
    credit: {
      en: "Music: Josh Woodward, “Morning Blue” (CC BY 3.0) · joshwoodward.com",
      es: "Música: Josh Woodward, «Morning Blue» (CC BY 3.0) · joshwoodward.com",
    },
  },
  master: {
    kicker: { en: "Cantus · a 30-second how-to", es: "Cantus · tutorial de 30 s" },
    title: { en: "Master your song for Spotify", es: "Masteriza tu canción para Spotify" },
    end: 3.6,
    captions: [
      { from: 0.25, words: { en: "Your mix sounds <em>quiet</em>", es: "Tu mezcla suena <em>baja</em>" } },
      { from: 2.7, step: 1, words: { en: "Master ▸ <em>Mastering assistant…</em>", es: "Máster ▸ <em>Asistente de mastering…</em>" } },
      { from: "panel_at", step: 2, words: { en: "Spotify ▸ <em>Listen and propose</em>", es: "Spotify ▸ <em>Escuchar y proponer</em>" } },
      { from: "listen_at", words: { en: "It listens to the whole song and <em>picks the effects</em>", es: "Escucha la canción entera y <em>elige los efectos</em>" } },
      { from: "proposed_at", words: { en: "From <em>{mix_lufs} LUFS</em> to <em>{mastered_lufs}</em>", es: "De <em>{mix_lufs} LUFS</em> a <em>{mastered_lufs}</em>" } },
      { from: "ab_mix_at", words: { en: "A/B <em>at the same loudness</em> · A: the mix", es: "A/B <em>al mismo volumen</em> · A: la mezcla" } },
      { from: "ab_master_at", words: { en: "B: the master · <em>the real difference</em>", es: "B: el máster · <em>la diferencia real</em>" } },
      { from: "applied_at", step: 3, words: { en: "<em>Apply to master</em>: ready for Spotify", es: "<em>Aplicar al máster</em>: listo para Spotify" } },
      { from: "applied_at", plus: 3.2, words: { en: "Cantus's own effects · <em>all editable by hand</em>", es: "Efectos de Cantus · <em>todo editable a mano</em>" } },
    ],
    credit: {
      en: "Song: “Sunday Strut”, a Cantus demo song",
      es: "Canción: «Sunday Strut», una demo de Cantus",
    },
  },
  shido: {
    kicker: { en: "Cantus · step by step", es: "Cantus · paso a paso" },
    title: { en: "A cool track from scratch in a minute", es: "Un tema shido desde cero en un minuto" },
    end: 3.6,
    captions: [
      { from: "hook_at", words: { en: "From <em>an empty song</em>…", es: "De <em>una canción vacía</em>…" } },
      { from: "beat_at", step: 1, words: { en: "The <em>beat</em> in the channel rack", es: "El <em>beat</em> en el rack de canales" } },
      { from: "bass_at", step: 2, words: { en: "A <em>bass</em> off the beat", es: "Un <em>bajo</em> a contratiempo" } },
      { from: "chords_at", step: 3, words: { en: "<em>Chords</em> on an electric piano", es: "<em>Acordes</em> con piano eléctrico" } },
      { from: "melody_at", step: 4, words: { en: "The <em>melody</em>: a hook", es: "La <em>melodía</em>: un gancho" } },
      { from: "master_at", step: 5, words: { en: "<em>Master</em> with the assistant", es: "<em>Máster</em> con el asistente" } },
      { from: "dance_at", words: { en: "And now… <em>let's dance!</em>", es: "Y ahora… <em>¡a bailar!</em>" } },
      { from: "alone_at", words: { en: "<em>Made in Cantus</em>, in a minute", es: "<em>Hecho en Cantus</em>, en un minuto" } },
    ],
    credit: {
      en: "The song: made in this video, in Cantus · Dancing: Onda, from Cantus",
      es: "La canción: hecha en este video, en Cantus · Baila: Onda, de Cantus",
    },
  },
  sidechain: {
    kicker: { en: "Cantus · a 30-second how-to", es: "Cantus · tutorial de 30 s" },
    title: { en: "Sidechain with one cable", es: "Sidechain con un cable" },
    end: 3.6,
    captions: [
      { from: 0.25, words: { en: "No sidechain: the pad <em>sits on the kick</em>", es: "Sin sidechain: el pad <em>tapa al bombo</em>" } },
      { from: "drag_at", step: 1, words: { en: "<em>Alt</em> + drag a cable from the kick to the chords", es: "<em>Alt</em> + arrastra un cable del bombo a los acordes" } },
      { from: "menu_at", step: 2, words: { en: "<em>Add a ducking compressor</em>", es: "<em>Añadir un compresor de ducking</em>" } },
      { from: "keyed_at", words: { en: "Now the pad <em>ducks under every kick</em>", es: "Ahora el pad <em>se aparta en cada bombo</em>" } },
      { from: "keyed_at", plus: 3.4, words: { en: "Comprimo shows <em>every duck</em>, live", es: "Comprimo te muestra <em>cada agachada</em>, en vivo" } },
    ],
    credit: {
      en: "Song: “Neon Tide”, a Cantus demo song",
      es: "Canción: «Neon Tide», una demo de Cantus",
    },
  },
  midi: {
    kicker: { en: "Cantus · a 30-second how-to", es: "Cantus · tutorial de 30 s" },
    title: { en: "Turn a voice into MIDI notes", es: "Convierte una voz en notas MIDI" },
    end: 3.6,
    captions: [
      { from: 0.25, words: { en: "The vocal <em>we split</em>…", es: "La voz que <em>separamos</em>…" } },
      { from: "menu_at", step: 1, words: { en: "Right-click ▸ <em>Convert to MIDI…</em>", es: "Clic derecho ▸ <em>Convertir a MIDI…</em>" } },
      { from: "convert_at", step: 2, words: { en: "<em>Melody</em> ▸ Convert", es: "<em>Melodía</em> ▸ Convertir" } },
      { from: "notes_at", words: { en: "The notes, <em>on a new track</em>", es: "Las notas, <em>en una pista nueva</em>" } },
      { from: "roll_at", step: 3, words: { en: "Every note <em>in the piano roll</em>", es: "Cada nota <em>en el piano roll</em>" } },
      { from: "synth_at", words: { en: "Now <em>a synth sings it</em>", es: "Ahora <em>la canta un sinte</em>" } },
      { from: "both_at", words: { en: "Voice, synth <em>and the band</em>", es: "Voz, sinte <em>y la banda</em>" } },
    ],
    credit: {
      en: "Music: Josh Woodward, “Morning Blue” (CC BY 3.0) · joshwoodward.com",
      es: "Música: Josh Woodward, «Morning Blue» (CC BY 3.0) · joshwoodward.com",
    },
  },
  score: {
    kicker: { en: "Cantus · a 30-second how-to", es: "Cantus · tutorial de 30 s" },
    title: { en: "See your melody as sheet music", es: "Ve tu melodía como partitura" },
    end: 3.6,
    captions: [
      { from: 0.25, words: { en: "Notes in the <em>piano roll</em>…", es: "Notas en el <em>piano roll</em>…" } },
      { from: "score_at", step: 1, words: { en: "One click: <em>Score</em>", es: "Un clic: <em>Partitura</em>" } },
      { from: "edit_at", step: 2, words: { en: "Draw a note, <em>it lands on the staff</em>", es: "Dibuja una nota y <em>cae en el pentagrama</em>" } },
    ],
    credit: {
      en: "Song: “Morning Light”, a Cantus demo song",
      es: "Canción: «Morning Light», una demo de Cantus",
    },
  },
};

const S = SHORTS[Q.get("short") || "stems"];
const DUR = Number(Q.get("dur") || 32);
const $ = (s) => document.querySelector(s);
const clamp = (x) => Math.max(0, Math.min(1, x));
const ease = (x) => (x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2);
// The wait shown sped up (film.rs: lapse_at to stems_at, lapse_speed times real time).
const LAPSE_TO = [TIMES.lapse_end, TIMES.stems_at, TIMES.proposed_at].find((x) => typeof x === "number");
const LAPSE = typeof TIMES.lapse_at === "number" && typeof LAPSE_TO === "number"
  ? { from: TIMES.lapse_at, to: LAPSE_TO, speed: Math.round(TIMES.lapse_speed || 0) } : null;
// A caption's {name}: a number the take measured, as said (LUFS to whole decibels, a true
// minus sign).
const fill = (words) =>
  words.replace("{secs}", secs).replace(/\{(\w+_lufs)\}/g, (_, k) =>
    typeof TIMES[k] === "number" ? String(Math.round(TIMES[k])).replace("-", "−") : "?");
const secs = TIMES.separation_seconds ? String(Math.round(TIMES.separation_seconds)) : "40";

const caps = S.captions
  .map((c) => ({ ...c, at: (typeof c.from === "number" ? c.from : TIMES[c.from]) + (c.plus || 0) }))
  .filter((c) => typeof c.at === "number")
  .sort((a, b) => a.at - b.at);
const endAt = DUR - S.end;

$("#top .kicker").textContent = W(S.kicker);
$("#top .title").textContent = W(S.title);
$("#end .line1").textContent = W(END.line1);
$("#end .os").innerHTML = W(END.os);
$("#end .credit").textContent = W(S.credit);
if (LAPSE) $("#lapse .x").textContent = LAPSE.speed > 1 ? `×${LAPSE.speed}` : "";
document.documentElement.lang = LANG;

let shown = -1;
window.shortSetTime = (t) => {
  document.documentElement.style.setProperty("--t", t);
  // The caption in force, and how long since it came (its rise) and until the next.
  let i = -1;
  for (let k = 0; k < caps.length; k++) if (caps[k].at <= t) i = k;
  const chip = $("#chip");
  if (i !== shown) {
    shown = i;
    if (i >= 0) {
      $("#chip .step").textContent = caps[i].step ? String(caps[i].step) : "";
      $("#chip .words").innerHTML = fill(W(caps[i].words));
    }
  }
  const since = i >= 0 ? t - caps[i].at : 0;
  const rise = ease(clamp(since / 0.28));
  const out = 1 - ease(clamp((t - (endAt - 0.25)) / 0.25));
  chip.style.opacity = i >= 0 ? rise * out : 0;
  chip.style.transform = `translateY(${(1 - rise) * 16}px)`;
  // The sped-up badge while the wait runs fast, a fade at each end.
  if (LAPSE) {
    const a = ease(clamp((t - LAPSE.from) / 0.2)) * (1 - ease(clamp((t - LAPSE.to + 0.15) / 0.2)));
    $("#lapse").style.opacity = a;
  }
  // The end card fades in over 0.5 s.
  $("#end").style.opacity = ease(clamp((t - endAt) / 0.5));
};

window.shortReady = document.fonts.ready.then(() => {
  window.shortSetTime(0);
  return true;
});
window.shortDuration = DUR;
