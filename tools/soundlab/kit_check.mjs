// A blind kit checked in a headless browser (Edge or Chrome, through web/tools/cdp.mjs): the page
// loads from disk with no error, every clip it names opens and has a length, the first question
// plays both its clips, an answer is kept in the browser and survives a reload, and after the
// last answer the results file downloads with every answer in it.
//
//     node tools/soundlab/kit_check.mjs <kit dir> [--lang es]
//
// Prints one JSON report and exits 1 on any failure. Node 22 or newer (its built-in WebSocket).

import { mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { launch, openTab } from "../../web/tools/cdp.mjs";

const args = process.argv.slice(2);
const kit = resolve(args[0] ?? ".");
const lang = args.includes("--lang") ? args[args.indexOf("--lang") + 1] : "es";
const url = pathToFileURL(join(kit, "index.html")).href;
const downloads = mkdtempSync(join(tmpdir(), "cantus-kit-dl-"));
const report = { kit, lang, checks: {} };
const fail = [];
const check = (name, ok, value) => { report.checks[name] = { ok: !!ok, value }; if (!ok) fail.push(name); };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const b = await launch();
try {
  await b.send("Browser.setDownloadBehavior", { behavior: "allow", downloadPath: downloads, eventsEnabled: true });
  const tab = await openTab(b);
  const errors = [];
  b.listeners.push((m) => {
    if (m.method === "Runtime.exceptionThrown") errors.push(m.params.exceptionDetails?.exception?.description ?? "exception");
    if (m.method === "Runtime.consoleAPICalled" && m.params.type === "error") errors.push(m.params.args.map((a) => a.value).join(" "));
  });
  const open = async () => { const l = tab.once("Page.loadEventFired", 60000); await tab.send("Page.navigate", { url }); await l; await sleep(300); };
  await open();
  // the language the listener reads, then the page as he first sees it
  const first = await tab.eval((lg) => {
    localStorage.clear(); st = fresh(); lang = lg; save(); render();
    return { kit: KIT, items: PHRASES.length, catches: TESTS.catch.length, pref: st.pref.length, help: tr("pref_help"),
             same: tr("same"), files: Object.keys(FILES).length, mode: audio.mode };
  }, lang);
  check("page loads (kit, items, questions)", first.kit && first.items > 0 && first.pref === first.items + first.catches, first);
  // every clip opens and has a length
  const clips = await tab.eval(async () => {
    const out = { n: 0, bad: [], min_s: 1e9, max_s: 0 };
    for (const f of new Set(Object.values(FILES))) {
      out.n++;
      const d = await new Promise((ok) => {
        const a = new Audio(); const t = setTimeout(() => ok(-1), 15000);
        a.onloadedmetadata = () => { clearTimeout(t); ok(a.duration); }; a.onerror = () => { clearTimeout(t); ok(-2); };
        a.preload = "metadata"; a.src = "audio/" + f;
      });
      if (!(d > 0)) out.bad.push(f); else { out.min_s = Math.min(out.min_s, d); out.max_s = Math.max(out.max_s, d); }
    }
    return out;
  });
  check("every clip opens", clips.n > 0 && clips.bad.length === 0, clips);
  // start, play both clips of the first question — with real mouse presses (the browser lets
  // a page play sound only after a gesture of the listener's; a script's click() is none)
  const press = async (id) => {
    const r = await tab.eval((i) => { const e = document.getElementById(i); e.scrollIntoView({ block: "center" });
                                       const b = e.getBoundingClientRect(); return { x: b.left + b.width / 2, y: b.top + b.height / 2 }; }, id);
    for (const type of ["mousePressed", "mouseReleased"]) {
      await tab.send("Input.dispatchMouseEvent", { type, x: r.x, y: r.y, button: "left", clickCount: 1 });
    }
  };
  await tab.eval(() => { st.about.device = "headphones"; save(); render(); });
  await press("start");
  await sleep(300);
  const view = await tab.eval(() => ({ view: st.view, says: document.getElementById("view").textContent.slice(0, 400) }));
  // a clip has played when its position passes 0.5 s (within 6 s: the first press also loads it);
  // the second clip carries on from where the first was (the page's switch), so it must pass
  // the first's position by 0.4 s
  const playedTo = async (k, beyond) => {
    for (let i = 0; i < 60; i++) {
      const r = await tab.eval(() => ({ key: audio.playing(), at: audio.position() }));
      if (r.key === k && r.at > beyond) return r;
      await sleep(100);
    }
    return tab.eval(() => ({ key: audio.playing(), at: audio.position(), late: true }));
  };
  await press("play-one");
  const one = await playedTo("one", 0.5);
  await press("play-two");
  const two = await playedTo("two", one.at + 0.4);
  await tab.eval(() => audio.stop());
  const played = { view: view.view, one, two, says: view.says };
  check("the first question plays both clips", played.view === "pref" && !played.one.late && !played.two.late, played);
  check("the page says: don't guess", played.says.includes(first.help.slice(0, 30)), first.help);
  // an answer kept, and kept across a reload
  const answered = await tab.eval(() => {
    const ph = st.pref[0].phrase; document.getElementById("choose-two").click();
    const kept = JSON.parse(localStorage.getItem(STORE));
    return { phrase: ph, choice: kept.pref.find((q) => q.phrase === ph && q.at)?.choice ?? null };
  });
  await open();
  const after = await tab.eval(() => ({ view: st.view, answered: st.pref.filter((q) => q.choice !== null).length }));
  check("an answer survives a reload", answered.choice === "two" && after.answered === 1 && after.view === "pref", { answered, after });
  // every other question answered "can't tell", the results downloaded
  const finished = await tab.eval(async () => {
    for (let n = 0; n < 1000 && st.view === "pref"; n++) {
      document.getElementById("choose-same").click();
      await new Promise((r) => setTimeout(r, 5));
    }
    const v = st.view;
    if (document.getElementById("see-results")) document.getElementById("see-results").click();
    await new Promise((r) => setTimeout(r, 200));
    document.getElementById("download").click();
    return { view_after_last: v, view: st.view };
  });
  let file = null;
  for (let i = 0; i < 100 && !file; i++) { await sleep(100); file = readdirSync(downloads).find((f) => f.endsWith(".json")); }
  const saved = file ? JSON.parse(readFileSync(join(downloads, file), "utf-8")) : null;
  check("the results download with every answer", saved && saved.kit === first.kit && saved.pref.length === first.pref
        && saved.pref.every((q) => q.choice !== null), { finished, file, answers: saved?.pref?.length });
  check("no error in the page", errors.length === 0, errors.slice(0, 5));
} catch (e) {
  fail.push("harness: " + e.message);
} finally {
  await b.close();
  rmSync(downloads, { recursive: true, force: true });
}
report.ok = fail.length === 0;
report.failed = fail;
console.log(JSON.stringify(report, null, 1));
process.exit(fail.length ? 1 : 0);

