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
};

const S = SHORTS[Q.get("short") || "stems"];
const DUR = Number(Q.get("dur") || 32);
const $ = (s) => document.querySelector(s);
const clamp = (x) => Math.max(0, Math.min(1, x));
const ease = (x) => (x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2);
// The wait shown sped up (film.rs: lapse_at to stems_at, lapse_speed times real time).
const LAPSE = typeof TIMES.lapse_at === "number" && typeof TIMES.stems_at === "number"
  ? { from: TIMES.lapse_at, to: TIMES.stems_at, speed: Math.round(TIMES.lapse_speed || 0) } : null;
const secs = TIMES.separation_seconds ? String(Math.round(TIMES.separation_seconds)) : "40";

const caps = S.captions
  .map((c) => ({ ...c, at: typeof c.from === "number" ? c.from : TIMES[c.from] }))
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
      $("#chip .words").innerHTML = W(caps[i].words).replace("{secs}", secs);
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
