//! r47:drummer (ADR 0183) — the drummer's tools for the owner's ear:
//! `cargo run -p cantus-ui --example drummer_listen -- <out>` (or `tools/drummer/listen.sh`).
//! Into `<out>`, rendered offline as 24-bit WAVs at 48 kHz (each peak-normalised to −1 dBFS),
//! and `index.html` in Spanish — one row per take with a player and one line of what to
//! listen for:
//! - each rudiment (flam, drag, ruff, roll) beside the plain stroke, at 84 and 132 BPM,
//!   through Tympanum's modelled studio kit (its own flam, drag and roll strokes) and through
//!   a General MIDI kit (Pulsus Studio: Cantus's grace notes, the path a hosted kit takes);
//! - a hi-hat row's swing off and on (the kick and snare straight);
//! - humanise off and at two Variation numbers;
//! - note repeat with a ramp (a snare build into a crash);
//! - the hi-hat openness lane opening and closing (Tympanum's recorded openness).

use cantus_core::clip_lanes::{ClipLane, LaneKind};
use cantus_core::drumfeel::{self, DrumFeel, RepeatVelocity, RowFeel, SwingGrid};
use cantus_core::pads::PulsusParams;
use cantus_core::play_profile::{tech, NoteTech, TechId};
use cantus_core::*;
use cantus_engine::{render, RenderOptions, SampleCache};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;

const RATE: u32 = 48_000;
const KICK: u8 = 36;
const SNARE: u8 = 38;
const HAT: u8 = 42;
const CRASH: u8 = 49;

/// A note: start and length in ticks, key, velocity, technique.
type N = (i64, i64, u8, u8, Option<NoteTech>);

/// One take on the page.
struct Take {
    file: String,
    title: String,
    listen: String,
}

fn kits() -> [(&'static str, &'static str, InstrumentSpec); 2] {
    [
        (
            "tympanum",
            "Tympanum · Studio (modelado)",
            cantus_ui::grooves::tympanum_spec(),
        ),
        (
            "gm",
            "General MIDI (Pulsus Studio)",
            InstrumentSpec::Pulsus(PulsusParams::studio()),
        ),
    ]
}

/// A one-track project at `bpm` holding `notes` (and `lanes`) in one clip of `bars` bars,
/// with `feel` on the track; rendered offline.
fn render_take(
    inst: &InstrumentSpec,
    bpm: f64,
    bars: i64,
    notes: &[N],
    lanes: Vec<ClipLane>,
    feel: Option<DrumFeel>,
) -> Vec<f32> {
    let mut p = Project::new("drummer");
    p.tempo_bpm = bpm;
    let mut t = p.make_track("Drums");
    t.instrument = inst.clone();
    let track = t.id;
    let end = Ticks(bars * 4 * PPQ);
    let mut c = p.make_clip("take", Ticks::ZERO, end);
    for &(s, l, k, v, tech) in notes {
        let mut n = p.make_note(Ticks(s), Ticks(l), k, v);
        n.tech = tech;
        c.notes.push(n);
    }
    c.notes.sort_by_key(|n| (n.start, n.pitch, n.id));
    c.lanes = lanes;
    t.clips.push(c);
    p.tracks.push(t);
    if let Some(mut f) = feel {
        f.track = track;
        Command::SetDrumFeel {
            track,
            feel: Some(Box::new(f)),
        }
        .apply(&mut p)
        .expect("a valid feel");
    }
    let mut snap = Snapshot::compile(&p, 1);
    let _ = SampleCache::new().attach(&mut snap);
    render(
        Arc::new(snap),
        &RenderOptions {
            sample_rate: RATE,
            end: Some(end),
            tail_seconds: 1.2,
            ..Default::default()
        },
    )
    .expect("render")
    .samples
}

fn wav(path: &Path, x: &[f32]) {
    let peak = x.iter().fold(0f32, |m, v| m.max(v.abs())).max(1e-9);
    let g = cantus_dsp::math::powf(10f32, -1.0 / 20.0) / peak;
    let a = cantus_export::process::Audio {
        rate: RATE,
        channels: 2,
        samples: x.iter().map(|v| v * g).collect(),
    };
    let mut f = Vec::new();
    cantus_export::encode::wav(
        &mut f,
        &a,
        cantus_export::settings::Depth::Int24,
        cantus_export::settings::Dither::Off,
        &Default::default(),
        "Cantus",
        &mut |_| true,
    )
    .expect("wav");
    std::fs::write(path, f).expect("write");
}

/// A bar of kick on 1 and 3, eighth hats; from `bar`.
fn bed(bar: i64, notes: &mut Vec<N>) {
    let b = bar * 4 * PPQ;
    notes.push((b, PPQ / 4, KICK, 100, None));
    notes.push((b + 2 * PPQ, PPQ / 4, KICK, 96, None));
    for k in 0..8 {
        let v = if k % 2 == 0 { 84 } else { 64 };
        notes.push((b + k * PPQ / 2, PPQ / 8, HAT, v, None));
    }
}

/// Two bars: the snare on 2 and 4 plain in the first, with `t` in the second (a roll a
/// beat long on 4).
fn rudiment_bars(t: TechId) -> Vec<N> {
    let mut notes = Vec::new();
    bed(0, &mut notes);
    bed(1, &mut notes);
    let tech = Some(NoteTech::of(t));
    for (bar, tech) in [(0i64, None), (1, tech)] {
        let b = bar * 4 * PPQ;
        notes.push((b + PPQ, PPQ / 4, SNARE, 100, tech));
        let roll = tech.is_some() && t == tech::ROLL;
        let len = if roll { PPQ } else { PPQ / 4 };
        notes.push((b + 3 * PPQ, len, SNARE, 100, tech));
    }
    notes
}

/// Two bars of sixteenth hats with the kick and snare: what swing and humanise move.
fn sixteenths() -> Vec<N> {
    let mut notes = Vec::new();
    for bar in 0..2 {
        let b = bar * 4 * PPQ;
        for k in 0..16 {
            let v = [92, 58, 74, 58][k as usize % 4];
            notes.push((b + k * PPQ / 4, PPQ / 8, HAT, v, None));
        }
        for beat in [0, 2] {
            notes.push((b + beat * PPQ, PPQ / 4, KICK, 100, None));
        }
        notes.push((b + 2 * PPQ + 3 * PPQ / 4, PPQ / 4, KICK, 80, None));
        for beat in [1, 3] {
            notes.push((b + beat * PPQ, PPQ / 4, SNARE, 104, None));
        }
    }
    notes
}

fn row(key: u8, f: impl FnOnce(&mut RowFeel)) -> RowFeel {
    let mut r = RowFeel::new(key);
    f(&mut r);
    r
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn main() {
    let out = std::path::PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "drummer-listen".into()),
    );
    std::fs::create_dir_all(&out).expect("out");
    let mut sections: Vec<(&str, Vec<Take>)> = Vec::new();
    let take = |takes: &mut Vec<Take>, file: String, title: String, listen: &str, x: Vec<f32>| {
        wav(&out.join(&file), &x);
        println!("{file}");
        takes.push(Take {
            file,
            title,
            listen: listen.to_string(),
        });
    };

    // 1 — the rudiments.
    let rudiments: [(&str, &str, TechId, &str); 4] = [
        ("flam", "Flam", tech::FLAM, "Compás 2: un golpe suave justo antes de cada caja (unos 25–30 ms); el golpe fuerte sigue en su pulso, como en el compás 1."),
        ("drag", "Drag", tech::DRAG, "Compás 2: dos golpes suaves seguidos antes de la caja (unos 40 y 20 ms); el principal, en su sitio."),
        ("ruff", "Ruff", tech::RUFF, "Compás 2: tres golpes suaves que suben hacia la caja, más abiertos que el drag."),
        ("roll", "Redoble", tech::ROLL, "Compás 2: el segundo golpe de caja es un redoble de un pulso entero; el primero es un golpe normal. Escucha que cada golpe del redoble sea parejo y que acabe en el pulso siguiente."),
    ];
    let mut takes = Vec::new();
    for (kid, kname, inst) in kits() {
        for (rid, rname, t, listen) in rudiments {
            for bpm in [84.0, 132.0] {
                let x = render_take(&inst, bpm, 2, &rudiment_bars(t), Vec::new(), None);
                take(
                    &mut takes,
                    format!("rudiment-{rid}-{kid}-{bpm:.0}.wav"),
                    format!("{rname} · {kname} · {bpm:.0} BPM"),
                    listen,
                    x,
                );
            }
        }
    }
    sections.push(("Rudimentos: compás 1 sin, compás 2 con", takes));

    // 2 — a row's swing, and 3 — humanise at two Variations, through both kits.
    let mut swing = Vec::new();
    let mut human = Vec::new();
    for (kid, kname, inst) in kits() {
        let x = render_take(&inst, 96.0, 2, &sixteenths(), Vec::new(), None);
        take(
            &mut swing,
            format!("swing-off-{kid}.wav"),
            format!("Charles en semicorcheas, recto · {kname}"),
            "La referencia: todo recto (y la de humanizar: cada golpe exacto, cada nivel igual).",
            x,
        );
        for (pct, listen) in [
            (58, "Swing 58 % solo en la fila del charles: un vaivén ligero; bombo y caja siguen exactamente donde estaban."),
            (66, "Swing 66 % (tresillo) en el charles: el contratiempo cae en la tercera parte del tresillo; bombo y caja, rectos."),
        ] {
            let feel = DrumFeel::new(TrackId(0)).with_row(row(HAT, |r| {
                r.swing = pct;
                r.grid = SwingGrid::Sixteenths;
            }));
            let x = render_take(&inst, 96.0, 2, &sixteenths(), Vec::new(), Some(feel));
            take(
                &mut swing,
                format!("swing-hat-{pct}-{kid}.wav"),
                format!("Swing de la fila del charles: {pct} % · {kname}"),
                listen,
                x,
            );
        }
        for seed in [1u32, 2] {
            let feel = DrumFeel::new(TrackId(0))
                .with_row(row(HAT, |r| {
                    r.timing_ms = 8;
                    r.level_pct = 20;
                    r.seed = seed;
                }))
                .with_row(row(SNARE, |r| {
                    r.timing_ms = 6;
                    r.level_pct = 10;
                    r.seed = seed;
                }));
            let x = render_take(&inst, 96.0, 2, &sixteenths(), Vec::new(), Some(feel));
            take(
                &mut human,
                format!("humanise-variation-{seed}-{kid}.wav"),
                format!("Humanizar charles (8 ms, 20 %) y caja (6 ms, 10 %) · Variación {seed} · {kname}"),
                "Más vivo que la referencia recta sin sonar descuidado; las dos variaciones difieren entre sí, y cada una suena igual cada vez que se renderiza.",
                x,
            );
        }
    }
    sections.push(("Swing por fila (el charles de Tympanum suena bajo frente a su bombo: escúchalo también en el kit General MIDI)", swing));
    sections.push((
        "Humanizar por fila (la referencia es la toma recta de arriba)",
        human,
    ));

    // 4 — note repeat with a ramp.
    let mut takes = Vec::new();
    for (kid, kname, inst) in kits() {
        let mut notes = Vec::new();
        bed(0, &mut notes);
        notes.push((PPQ, PPQ / 4, SNARE, 100, None));
        notes.push((3 * PPQ, PPQ / 4, SNARE, 100, None));
        let mut hits = drumfeel::repeat(
            Ticks(4 * PPQ),
            Ticks(7 * PPQ),
            4,
            50,
            RepeatVelocity::Ramp { from: 30, to: 120 },
        );
        hits.extend(drumfeel::repeat(
            Ticks(7 * PPQ),
            Ticks(8 * PPQ),
            8,
            50,
            RepeatVelocity::Ramp { from: 90, to: 127 },
        ));
        for (at, len, v) in hits {
            notes.push((at.0, len.0, SNARE, v, None));
        }
        notes.push((8 * PPQ, PPQ, CRASH, 120, None));
        notes.push((8 * PPQ, PPQ / 4, KICK, 120, None));
        let x = render_take(&inst, 120.0, 3, &notes, Vec::new(), None);
        take(
            &mut takes,
            format!("repeat-build-{kid}.wav"),
            format!("Repetición de notas: subida de caja · {kname}"),
            "Compás 2: semicorcheas de caja que crecen de pp a ff, el último pulso en fusas, y el platillo en el uno: cada golpe a tiempo exacto, la rampa pareja.",
            x,
        );
    }
    sections.push(("Repetición de notas", takes));

    // 5 — the hi-hat openness lane.
    let tym = cantus_ui::grooves::tympanum_spec();
    let mut takes = Vec::new();
    let mut notes = Vec::new();
    for bar in 0..4 {
        let b = bar * 4 * PPQ;
        for k in 0..8 {
            notes.push((b + k * PPQ / 2, PPQ / 8, HAT, 80, None));
        }
        notes.push((b, PPQ / 4, KICK, 100, None));
        notes.push((b + 2 * PPQ, PPQ / 4, SNARE, 100, None));
    }
    let bar = 4 * PPQ;
    let lane = ClipLane::new(
        LaneKind::Cc(drumfeel::OPENNESS_CC),
        vec![
            AutoPoint::new(Ticks(0), 0.0),
            AutoPoint::new(Ticks(bar), 0.0),
            AutoPoint::new(Ticks(2 * bar), 1.0),
            AutoPoint::new(Ticks(3 * bar), 0.0),
            AutoPoint::new(Ticks(4 * bar), 0.0),
        ],
    );
    let x = render_take(&tym, 100.0, 4, &notes, vec![lane], None);
    take(
        &mut takes,
        "hat-lane-open-close.wav".into(),
        "Carril de apertura del charles: cerrado, se abre, se cierra".into(),
        "Compás 1 cerrado; en el compás 2 el charles se abre poco a poco hasta sonar abierto al empezar el 3, y se vuelve a cerrar a lo largo del 3; el 4, cerrado otra vez.",
        x,
    );
    sections.push(("El carril de apertura del charles", takes));

    let mut html = String::from(
        "<!DOCTYPE html><html lang=\"es\"><meta charset=\"utf-8\"><title>Ronda 47 · el baterista</title>\
         <style>body{font:15px system-ui;margin:2em auto;max-width:60em;background:#1d2027;color:#e4e6ea}\
         h2{margin-top:1.6em;border-bottom:1px solid #3a3f4a}div.t{margin:.9em 0}\
         b{display:block}span{color:#aab0bb;display:block;margin:.2em 0}audio{width:100%}</style>\
         <h1>Ronda 47 · las herramientas del baterista</h1>\
         <p>Renderizado sin conexión (48 kHz, 24 bits, cada toma normalizada a −1 dBFS). Cada fila dice qué escuchar.</p>",
    );
    for (name, takes) in &sections {
        let _ = write!(html, "<h2>{}</h2>", esc(name));
        for t in takes {
            let _ = write!(
                html,
                "<div class=t><b>{}</b><span>{}</span><audio controls preload=none src=\"{}\"></audio></div>",
                esc(&t.title),
                esc(&t.listen),
                esc(&t.file)
            );
        }
    }
    html.push_str("</html>\n");
    std::fs::write(out.join("index.html"), html).expect("index");
    println!("{}", out.join("index.html").display());
}
