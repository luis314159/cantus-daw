//! Renders a short excerpt of each demo song to MP3, for the website's player
//! (`cargo run --release -p cantus-ui --example render_demos -- <out-dir>`).
//!
//! The excerpt is the window where the whole band plays (the same windows the demo tests
//! measure). Nothing is added to the mix: the songs are already mastered on their own
//! master channel, so the file is what the program plays.
//!
//! r43:arcus-ship — `render_demos -- <out-dir> --whole [id…]` writes each named demo (all
//! of them when none is named) whole, as the export writes it: a 24-bit WAV of the song,
//! and under `<id>-stems/` every track soloed (its strip, its sends and the master chain,
//! as the export's stems are heard), measured — the song's integrated loudness, true peak
//! and longest near-silence inside the music, and each track's level where it plays.

use std::path::PathBuf;
use std::sync::Arc;

use cantus_core::Snapshot;
use cantus_engine::{render, RenderOptions};
use cantus_export::job::Control;
use cantus_export::settings::Tags;
use cantus_export::{export_rendered, Audio, ExportSettings, Format, Mp3Mode, Rate};
use cantus_ui::demos;

/// Where each demo's whole band plays, in bars (start, end).
fn window(id: &str) -> (i64, i64) {
    match id {
        "ballad" => (12, 20),
        "house" => (16, 24),
        "funk" => (12, 20),
        "lofi" => (20, 28),
        "ambient" => (16, 24),
        "trap" => (4, 12),
        "heart" => (32, 40),
        "fiddle" => (42, 50), // r43:arcus-ship
        "canon" => (16, 24),  // r43:arcus-ship
        _ => (0, 8),
    }
}

#[path = "../tests/measure/mod.rs"]
mod measure;

fn main() {
    let out: PathBuf = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .expect("usage: render_demos <out-dir> [--whole [id…]]");
    std::fs::create_dir_all(&out).expect("create the output folder");
    cantus_ui::i18n::set_locale(cantus_ui::i18n::Locale::En);
    let rest: Vec<String> = std::env::args().skip(2).collect();
    if rest.first().map(String::as_str) == Some("--whole") {
        whole(&out, &rest[1..]);
        return;
    }

    std::thread::scope(|scope| {
        for d in demos::ALL.iter() {
            let out = out.clone();
            scope.spawn(move || {
                let p = (d.build)();
                let bar = p.time_signature.ticks_per_bar();
                let (a, b) = window(d.id);
                let r = render(
                    Arc::new(Snapshot::compile(&p, 0)),
                    &RenderOptions {
                        start: bar * a,
                        end: Some(bar * b),
                        tail_seconds: 1.5,
                        ..Default::default()
                    },
                )
                .expect("the demo renders");
                let audio = Audio {
                    rate: r.sample_rate,
                    channels: r.channels,
                    samples: r.samples,
                };
                let s = ExportSettings {
                    format: Format::Mp3,
                    mp3: Mp3Mode::Cbr(128),
                    rate: Rate::Hz(44_100),
                    ..Default::default()
                };
                let tags = Tags {
                    title: d.id.to_string(),
                    artist: "Cantus".into(),
                    album: "Demo songs".into(),
                    comment: "Rendered by Cantus; excerpt of a demo song.".into(),
                    ..Default::default()
                };
                let path = out.join(format!("{}.mp3", d.id));
                let done = export_rendered(audio, &s, &tags, &path, &Control::new())
                    .expect("the file is written");
                println!(
                    "{}: {:.1} s, peak {:.1} dBFS -> {}",
                    d.id,
                    done.seconds,
                    done.peak_db,
                    path.display()
                );
            });
        }
    });
}

/// A render written as the export writes a WAV: 24-bit, the session's rate, as mixed.
fn write_wav(r: &cantus_engine::Rendered, title: &str, path: &std::path::Path) {
    let audio = Audio {
        rate: r.sample_rate,
        channels: r.channels,
        samples: r.samples.clone(),
    };
    let s = ExportSettings {
        format: Format::Wav,
        depth: cantus_export::Depth::Int24,
        rate: Rate::Session,
        ..Default::default()
    };
    let tags = Tags {
        title: title.to_string(),
        artist: "Cantus".into(),
        album: "Demo songs".into(),
        comment: "Rendered by Cantus; a demo song.".into(),
        ..Default::default()
    };
    export_rendered(audio, &s, &tags, path, &Control::new()).expect("the file is written");
}

/// RMS in dBFS of interleaved frames `a..b`.
fn rms_db(x: &[f32], ch: usize, a: usize, b: usize) -> f64 {
    let (a, b) = (a.min(x.len() / ch), b.min(x.len() / ch));
    if b <= a {
        return -200.0;
    }
    let e: f64 = x[a * ch..b * ch]
        .iter()
        .map(|v| f64::from(*v).powi(2))
        .sum();
    10.0 * (e / ((b - a) * ch) as f64).max(1e-20).log10()
}

/// The whole songs as WAVs, each track soloed beside them, every one measured.
fn whole(out: &std::path::Path, only: &[String]) {
    for d in demos::ALL.iter() {
        if !only.is_empty() && !only.iter().any(|o| o == d.id) {
            continue;
        }
        let p = (d.build)();
        let opts = RenderOptions {
            tail_seconds: 4.0,
            ..Default::default()
        };
        let r = render(Arc::new(Snapshot::compile(&p, 0)), &opts).expect("the demo renders");
        let ch = r.channels as usize;
        let sr = r.sample_rate as f64;
        let music = demos::seconds(&p);
        write_wav(&r, d.id, &out.join(format!("{}.wav", d.id)));
        // The longest stretch of 100 ms windows under −50 dBFS inside the music.
        let win = (0.1 * sr) as usize;
        let (mut run, mut longest) = (0usize, 0usize);
        for w in 0..((music * sr) as usize / win) {
            if rms_db(&r.samples, ch, w * win, (w + 1) * win) < -50.0 {
                run += 1;
                longest = longest.max(run);
            } else {
                run = 0;
            }
        }
        println!(
            "== {} ({:.1} s of music): {:.1} LUFS, {:.2} dBTP, peak {:.2} dBFS, the longest              near-silence {:.1} s",
            d.id,
            music,
            measure::lufs(&r),
            measure::true_peak_db(&r),
            20.0 * f64::from(r.peak).max(1e-9).log10(),
            longest as f64 * 0.1,
        );
        let stems = out.join(format!("{}-stems", d.id));
        std::fs::create_dir_all(&stems).expect("the stems folder");
        let tm = p.tempo_map();
        for (i, t) in p.tracks.iter().enumerate() {
            let mut q = p.clone();
            for (j, u) in q.tracks.iter_mut().enumerate() {
                u.soloed = j == i;
            }
            let s = render(Arc::new(Snapshot::compile(&q, 0)), &opts).expect("a stem renders");
            write_wav(
                &s,
                &t.name,
                &stems.join(format!("{:02}-{}.wav", i + 1, t.name)),
            );
            // Where the track plays: the share of its notes' time it is heard (−45 dBFS over
            // 100 ms), and its level there.
            let (mut heard, mut all, mut e) = (0usize, 0usize, Vec::new());
            for c in &t.clips {
                for n in &c.notes {
                    let a = tm.seconds_at((c.start + n.start).0 as f64);
                    let b = tm.seconds_at((c.start + n.start + n.length).0 as f64);
                    let (fa, fb) = ((a * sr) as usize, (b.max(a + 0.1) * sr) as usize);
                    let l = rms_db(&s.samples, ch, fa, fa + win.min(fb - fa).max(1));
                    all += 1;
                    if l > -45.0 {
                        heard += 1;
                    }
                    e.push(rms_db(&s.samples, ch, fa, fb));
                }
            }
            let kind = match &t.instrument {
                cantus_core::InstrumentSpec::Native(n) => format!("{:?}", n.kind),
                other => cantus_ui::i18n::t(match other {
                    cantus_core::InstrumentSpec::Pulsus(_) => "picker.dev.pulsus.name",
                    _ => "picker.dev.firmus.name",
                }),
            };
            e.sort_by(|a, b| a.total_cmp(b));
            println!(
                "   {:<14} {:<12} {:>5.1} LUFS  {:>6.1} dBTP  notes heard {heard}/{all}                   note level median {:>6.1} dBFS",
                t.name,
                kind,
                measure::lufs(&s),
                measure::true_peak_db(&s),
                e.get(e.len() / 2).copied().unwrap_or(-200.0),
            );
        }
    }
}
