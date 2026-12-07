//! r46:grooves — the groove library for the owner's ear (ADR 0178):
//! `cargo run -p cantus-ui --example grooves_listen -- <out> [style …]` (or
//! `tools/grooves/listen.sh`). Into `<out>`, per style, every groove rendered through
//! Tympanum's studio kit and through a General MIDI kit (Pulsus's studio kit) at the middle
//! of the style's tempo range — a groove twice round; a fill after a bar of the style's
//! first verse, landing on a crash — as `<style>-tympanum.mp3` and `<style>-gm.mp3` (VBR V2),
//! and `<style>.html`: one row per groove (its name in Spanish and English, section,
//! length, tempo range, intensity, tags) with a player for each kit that plays that groove
//! alone. `index.html` lists the styles.

use cantus_core::drumgroove::{DrumGroove, Role, SectionKind};
use cantus_core::drumgroove_kit::place;
use cantus_core::drumgroove_lib::{GrooveLib, STYLES};
use cantus_core::pads::PulsusParams;
use cantus_core::*;
use cantus_engine::{render, RenderOptions, SampleCache};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const RATE: u32 = 48_000;
/// Silence between two grooves in a style's file, seconds.
const GAP: f64 = 0.7;

/// A drum project at `bpm` on one track.
fn song(inst: InstrumentSpec, bpm: f64, meter: TimeSignature) -> Project {
    let mut p = Project::new("listen");
    p.tempo_bpm = bpm;
    p.time_signature = meter;
    let mut t = p.make_track("Drums");
    t.instrument = inst;
    p.tracks.push(t);
    p
}

/// The notes one groove's turn plays: a groove twice; a fill after a bar of `verse`,
/// landing on a crash and a kick. In song ticks, from 0; and where the turn ends.
fn turn(
    g: &DrumGroove,
    verse: Option<&DrumGroove>,
    map: &cantus_core::drumgroove_kit::KitMap,
) -> (Vec<(Ticks, Ticks, u8, u8)>, Ticks) {
    let mut out = Vec::new();
    let mut put = |at: Ticks, x: &DrumGroove, until: Option<Ticks>| {
        for n in place(x, map, at).notes {
            if until.is_none_or(|u| n.start < u) {
                out.push((n.start, n.length, n.pitch, n.velocity));
            }
        }
    };
    let bar = g.bar();
    if !g.is_fill() {
        put(Ticks::ZERO, g, None);
        put(g.length, g, None);
        return (out, g.length * 2);
    }
    // A fill of a bar or less ends bar 2 (bar 1 and the start of bar 2 the verse's); a fill
    // of two bars follows one bar of verse.
    let short = g.length <= bar;
    let start = if short { bar * 2 - g.length } else { bar };
    if let Some(v) = verse {
        put(Ticks::ZERO, v, Some(bar));
        if short {
            put(bar, v, Some(start));
        }
    }
    put(start, g, None);
    let land = start + g.length;
    for role in [Role::Crash, Role::Kick] {
        if let Some(k) = map.key(role) {
            out.push((land, Ticks(120), k, 118));
        }
    }
    (out, land + bar)
}

fn render_turn(
    inst: &InstrumentSpec,
    bpm: f64,
    meter: TimeSignature,
    notes: &[(Ticks, Ticks, u8, u8)],
    end: Ticks,
) -> Vec<f32> {
    let mut p = song(inst.clone(), bpm, meter);
    let mut c = p.make_clip("g", Ticks::ZERO, end);
    for &(s, l, k, v) in notes {
        let n = p.make_note(s, l, k, v);
        c.notes.push(n);
    }
    c.notes.sort_by_key(|n| (n.start, n.pitch, n.id));
    p.tracks[0].clips.push(c);
    let mut snap = Snapshot::compile(&p, 1);
    let _ = SampleCache::new().attach(&mut snap);
    render(
        Arc::new(snap),
        &RenderOptions {
            sample_rate: RATE,
            end: Some(end),
            tail_seconds: 0.6,
            ..Default::default()
        },
    )
    .unwrap()
    .samples
}

fn mp3(path: &Path, x: &[f32]) {
    let peak = x.iter().fold(0f32, |m, v| m.max(v.abs())).max(1e-9);
    let g = cantus_dsp::math::powf(10f32, -1.0 / 20.0) / peak;
    let a = cantus_export::process::Audio {
        rate: RATE,
        channels: 2,
        samples: x.iter().map(|v| v * g).collect(),
    };
    let mut f = std::io::Cursor::new(Vec::new());
    cantus_export::encode::mp3(
        &mut f,
        &a,
        cantus_export::settings::Mp3Mode::Vbr(2),
        &Default::default(),
        "Cantus",
        &mut |_| true,
    )
    .unwrap();
    std::fs::write(path, f.into_inner()).unwrap();
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The Spanish name a groove carries in the locale file (`grooves.name.<key>`).
fn spanish(es: &str, g: &DrumGroove) -> String {
    let key = format!("grooves.name.{} = ", g.id.replace(['/', '-'], "_"));
    es.lines()
        .find_map(|l| l.strip_prefix(&key))
        .unwrap_or(&g.name)
        .to_string()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().unwrap_or_else(|| "grooves-listen".into()));
    let only: Vec<String> = args.collect();
    std::fs::create_dir_all(&out).expect("out");
    let es = include_str!("../locales/areas/grooves.es.txt");
    let lib = GrooveLib::builtin();
    let kits = [
        (
            "tympanum",
            "Tympanum · Studio",
            cantus_ui::grooves::tympanum_spec(),
        ),
        (
            "gm",
            "General MIDI (Pulsus Studio)",
            InstrumentSpec::Pulsus(PulsusParams::studio()),
        ),
    ];
    let mut index = String::new();
    for def in STYLES
        .iter()
        .filter(|d| only.is_empty() || only.iter().any(|o| o == d.id))
    {
        let grooves: Vec<&DrumGroove> = lib
            .all()
            .iter()
            .filter(|g| g.meta.style == def.id)
            .collect();
        let Some(first) = grooves.first() else {
            continue;
        };
        let bpm = (((first.meta.tempo.min as f64 + first.meta.tempo.max as f64) / 2.0) / 5.0)
            .round()
            * 5.0;
        let meter = first.meta.meter;
        let verse = lib.grooves_of(def.id, SectionKind::Verse).first().copied();
        let spb = 60.0 / bpm / PPQ as f64;
        let mut spans: Vec<Vec<(f64, f64)>> = vec![Vec::new(); kits.len()];
        for (ki, (kid, _, inst)) in kits.iter().enumerate() {
            let mut track = Project::new("map").make_track("m");
            track.instrument = inst.clone();
            let map = cantus_ui::grooves::kit_map(&track);
            let mut all: Vec<f32> = Vec::new();
            for g in &grooves {
                let (notes, end) = turn(g, verse.filter(|v| v.id != g.id), &map);
                let x = render_turn(inst, bpm, meter, &notes, end);
                let t0 = all.len() as f64 / 2.0 / RATE as f64;
                let len = end.0 as f64 * spb + 0.5;
                all.extend_from_slice(&x);
                spans[ki].push((t0, t0 + len));
                all.extend(std::iter::repeat_n(0.0, (GAP * RATE as f64) as usize * 2));
            }
            mp3(&out.join(format!("{}-{kid}.mp3", def.id)), &all);
            println!(
                "{} {kid}: {} grooves, {:.0} s",
                def.id,
                grooves.len(),
                all.len() as f64 / 2.0 / RATE as f64
            );
        }
        let mut h = String::new();
        let title = format!("{} — {} BPM, {}", spanish_style(es, def.id), bpm, meter);
        let _ = write!(
            h,
            "<!doctype html><meta charset=utf-8><title>{}</title><style>{CSS}</style><h1>{}</h1>",
            esc(&title),
            esc(&title)
        );
        let _ = write!(h, "<p class=sub>Grooves de Cantus (CC0). Cada fila suena sola; los rellenos, tras un compás del verso, caen en un crash. <a href=index.html>Todos los estilos</a></p>");
        let _ = write!(h, "<table><tr><th>Groove</th><th>Sección</th><th>Largo</th><th>Tempo</th><th>Int.</th><th>Etiquetas</th>");
        for (_, name, _) in &kits {
            let _ = write!(h, "<th>{}</th>", esc(name));
        }
        let _ = write!(h, "</tr>");
        for (i, g) in grooves.iter().enumerate() {
            let len = match g.fill_length().filter(|_| g.is_fill()) {
                Some(l) => l.id().to_string(),
                None => format!("{} c.", g.length.0 / g.bar().0),
            };
            let _ = write!(h, "<tr class={}><td><b>{}</b><br><small>{} · {}</small></td><td>{}</td><td>{}</td><td>{}–{}</td><td>{}</td><td><small>{}</small></td>",
                g.meta.kind.id(), esc(&spanish(es, g)), esc(&g.name), esc(&g.id), g.meta.kind.id(), len, g.meta.tempo.min, g.meta.tempo.max, "●".repeat(g.meta.intensity as usize), esc(&g.meta.tags.join(", ")));
            for (ki, (kid, _, _)) in kits.iter().enumerate() {
                let (a, b) = spans[ki][i];
                let _ = write!(h, "<td><button data-f=\"{}-{kid}.mp3\" data-a=\"{a:.3}\" data-b=\"{b:.3}\">▶</button></td>", def.id);
            }
            let _ = write!(h, "</tr>");
        }
        let _ = write!(h, "</table><script>{JS}</script>");
        std::fs::write(out.join(format!("{}.html", def.id)), h).unwrap();
        let _ = write!(
            index,
            "<li><a href=\"{}.html\">{}</a> <small>({} grooves, {bpm} BPM, {meter})</small></li>",
            def.id,
            esc(&spanish_style(es, def.id)),
            grooves.len()
        );
    }
    let page = format!("<!doctype html><meta charset=utf-8><title>Grooves de Cantus</title><style>{CSS}</style><h1>Grooves de Cantus — para escuchar</h1><p class=sub>Cada estilo en Tympanum (Studio) y en un kit General MIDI. Escritos para Cantus, CC0.</p><ul>{index}</ul>");
    std::fs::write(out.join("index.html"), page).unwrap();
    println!("wrote {}", out.display());
}

fn spanish_style(es: &str, id: &str) -> String {
    let key = format!("grooves.style.{} = ", id.replace('-', "_"));
    es.lines()
        .find_map(|l| l.strip_prefix(&key))
        .unwrap_or(id)
        .to_string()
}

const CSS: &str = "body{font:15px system-ui,sans-serif;background:#151b26;color:#e3e8ed;margin:24px}h1{font-size:22px}a{color:#7ea2f6}.sub{color:#bbbfc8}table{border-collapse:collapse;width:100%}td,th{padding:6px 8px;border-bottom:1px solid #273141;text-align:left;vertical-align:middle}th{color:#bbbfc8;font-weight:600;position:sticky;top:0;background:#1e2736}tr.fill td{background:#181e29}small{color:#97a5bf}button{font-size:15px;width:44px;height:30px;border:0;border-radius:6px;background:#2e3847;color:#e3e8ed;cursor:pointer}button.on{background:#7ea2f6;color:#121723}";

const JS: &str = "const players={};let cur=null;function stop(){if(cur){cur.a.pause();cur.btn.classList.remove('on');cur.btn.textContent='▶';cur=null;}}document.querySelectorAll('button[data-f]').forEach(b=>b.onclick=()=>{const same=cur&&cur.btn===b;stop();if(same)return;const f=b.dataset.f;const a=players[f]||(players[f]=new Audio(f));const s=+b.dataset.a,e=+b.dataset.b;a.currentTime=s;a.play();b.classList.add('on');b.textContent='■';cur={a,btn:b};a.ontimeupdate=()=>{if(cur&&cur.a===a&&a.currentTime>=e){a.currentTime=s;}};});";
