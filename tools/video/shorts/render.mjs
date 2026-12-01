#!/usr/bin/env node
// Renders a short's titles (short.html) to transparent 1080 x 1920 PNG frames with headless
// Chrome, through the site's harness (web/tools/cdp.mjs), as tools/video/cards/render.mjs
// renders the launch video's cards:
//
//   node tools/video/shorts/render.mjs <out-dir> --short stems [--lang en|es] [--fps 30]
//        [--times <scene>.json] [--dur <s>] [--still <s>]...
//
// --times is the film's JSON for the short's scene (film.rs writes when each thing
// happened); --dur defaults to its frames / fps. Writes <out-dir>/00000.png …, or with
// --still one <out-dir>/still-<s>.png per time. Served from the repository's root by a
// server of this script's own (only files under the root).

import { createServer } from "node:http";
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { extname, join, normalize, resolve } from "node:path";
import { launch, openTab } from "../../../web/tools/cdp.mjs";

const ROOT = resolve(import.meta.dirname, "..", "..", "..");
const MIME = { ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".mjs": "text/javascript", ".svg": "image/svg+xml", ".woff2": "font/woff2", ".png": "image/png" };

const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const many = (n) => args.flatMap((a, i) => (a === n ? [args[i + 1]] : []));
const outDir = resolve(args[0] ?? "short-out");
const short = opt("--short", "stems");
const lang = opt("--lang", "en");
const fps = Number(opt("--fps", 30));
const timesFile = opt("--times", null);
const times = timesFile ? JSON.parse(readFileSync(timesFile, "utf8")) : {};
const dur = Number(opt("--dur", times.frames && times.fps ? times.frames / times.fps : 32));
const stills = many("--still").map(Number);

const server = createServer((req, res) => {
  const path = decodeURIComponent(new URL(req.url, "http://x").pathname);
  const file = normalize(join(ROOT, path));
  if (!file.startsWith(ROOT) || !existsSync(file) || statSync(file).isDirectory()) { res.writeHead(404); return res.end(); }
  res.writeHead(200, { "content-type": MIME[extname(file).toLowerCase()] ?? "application/octet-stream" });
  res.end(readFileSync(file));
});
await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
const origin = `http://127.0.0.1:${server.address().port}`;

const browser = await launch();
const tab = await openTab(browser);
try {
  await tab.send("Emulation.setDeviceMetricsOverride", { width: 1080, height: 1920, deviceScaleFactor: 1, mobile: false });
  await tab.send("Emulation.setDefaultBackgroundColorOverride", { color: { r: 0, g: 0, b: 0, a: 0 } });
  const url = `${origin}/tools/video/shorts/short.html?short=${short}&lang=${lang}&dur=${dur}&times=${encodeURIComponent(JSON.stringify(times))}`;
  const loaded = tab.once("Page.loadEventFired", 60000);
  await tab.send("Page.navigate", { url });
  await loaded;
  await tab.eval(async () => { await window.shortReady; return true; });
  mkdirSync(outDir, { recursive: true });
  const shot = async (t, file) => {
    await tab.eval((t) => new Promise((ok) => { window.shortSetTime(t); requestAnimationFrame(() => requestAnimationFrame(ok)); }), t);
    const { data } = await tab.send("Page.captureScreenshot", { format: "png", fromSurface: true });
    writeFileSync(file, Buffer.from(data, "base64"));
  };
  if (stills.length) {
    for (const t of stills) await shot(t, join(outDir, `still-${t}.png`));
    console.log(short, lang, stills.length, "stills");
  } else {
    const frames = Math.round(dur * fps);
    for (let f = 0; f < frames; f++) await shot(f / fps, join(outDir, `${String(f).padStart(5, "0")}.png`));
    writeFileSync(join(outDir, "titles.json"), JSON.stringify({ short, lang, fps, frames, seconds: dur }, null, 1));
    console.log(short, lang, frames, "frames");
  }
} finally {
  await browser.close();
  server.close();
}
