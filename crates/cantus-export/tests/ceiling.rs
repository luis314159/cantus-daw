//! What an export says of its true peak is what its file reads, and a file held at −1 dBTP
//! reads −1 (ADR 0033 §4 as amended in round 51): judged on the bytes written, read back by
//! `hound`, by a judge that shares nothing with the export's reader — the whole file
//! rebuilt at eight points a sample by one transform in f64 (`docs/round51/`
//! `terminus-ceiling.md`: "The judge").

mod common;

use cantus_export::{
    export_rendered, Audio, Control, Depth, Dither, Done, ExportSettings, Format, Loudness, Rate,
    Tags,
};
use common::*;
use std::path::Path;

/// The song of the other tests with something at the very edge of the band, as cymbals and
/// clipped masters have: hats of white noise, and corners.
fn bright(rate: u32, seconds: f64) -> Audio {
    let mut a = music(rate, seconds);
    let mut s = 0x0dd_ba11u64;
    let every = rate as usize / 4;
    for (i, f) in a.samples.chunks_exact_mut(2).enumerate() {
        let ring = (-((i % every) as f64) / (0.03 * rate as f64)).exp() as f32;
        for v in f {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let n = (s >> 40) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0;
            *v += 0.35 * ring * n;
        }
    }
    a
}

fn settings(format: Format, depth: Depth, dither: Dither, target: f32) -> ExportSettings {
    ExportSettings {
        format,
        depth,
        dither,
        rate: Rate::Session,
        loudness: Loudness {
            target_lufs: Some(target),
            ceiling_dbtp: -1.0,
            limit: true,
        },
        ..Default::default()
    }
}

fn written(a: &Audio, s: &ExportSettings, dir: &Path) -> (Done, std::path::PathBuf) {
    let path = dir.join(format!("x.{}", s.format.extension()));
    let done = export_rendered(a.clone(), s, &Tags::default(), &path, &Control::new()).unwrap();
    (done, path)
}

/// A WAV's samples as they are in the file.
fn samples(path: &Path) -> (usize, Vec<f64>) {
    let mut r = hound::WavReader::open(path).unwrap();
    let spec = r.spec();
    let x = match spec.sample_format {
        hound::SampleFormat::Float => r.samples::<f32>().map(|v| v.unwrap() as f64).collect(),
        hound::SampleFormat::Int => {
            let full = (1i64 << (spec.bits_per_sample - 1)) as f64;
            r.samples::<i32>()
                .map(|v| v.unwrap() as f64 / full)
                .collect()
        }
    };
    (spec.channels as usize, x)
}

#[test]
fn a_file_held_at_minus_one_reads_minus_one_and_the_report_is_never_kinder() {
    let dir = tempfile::tempdir().unwrap();
    let mut wrong = Vec::new();
    for rate in [44_100, 48_000, 96_000] {
        for (name, a) in [("song", music(rate, 3.0)), ("bright", bright(rate, 3.0))] {
            for (depth, dither) in [
                (Depth::Int16, Dither::Tpdf),
                (Depth::Int16, Dither::Shaped),
                (Depth::Int24, Dither::Tpdf),
                (Depth::Float32, Dither::Off),
            ] {
                let s = settings(Format::Wav, depth, dither, -9.0);
                let (done, path) = written(&a, &s, dir.path());
                let (ch, x) = samples(&path);
                let file = judge(&x, ch);
                let n = done.loudness.unwrap();
                let says = n.dbtp as f64;
                let line = format!(
                    "{name}, {rate} Hz, {depth:?} {dither:?}: the file {file:.4} dBTP, the report {says:.4}, {:.2} LUFS",
                    n.lufs.unwrap()
                );
                eprintln!("{line}");
                let held = n.limited && (-1.05..=-1.0).contains(&file);
                let honest = file <= says && says < file + 0.01;
                if !(held && honest) {
                    wrong.push(line);
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// Raised without reaching the ceiling, or stopped at it with the limiter off: the report
/// still says what the file reads.
#[test]
fn the_report_is_the_file_s_true_peak_when_nothing_is_limited() {
    let dir = tempfile::tempdir().unwrap();
    for (target, limit) in [(-30.0, true), (-6.0, false)] {
        let a = bright(44_100, 3.0);
        let mut s = settings(Format::Wav, Depth::Int16, Dither::Shaped, target);
        s.loudness.limit = limit;
        let (done, path) = written(&a, &s, dir.path());
        let (ch, x) = samples(&path);
        let (file, n) = (judge(&x, ch), done.loudness.unwrap());
        let says = n.dbtp as f64;
        assert!(!n.limited);
        assert!(
            file <= says && says < file + 0.01,
            "{target} LUFS: the file {file:.4} dBTP, the report {says:.4}"
        );
        if !limit {
            assert!((-1.05..=-1.0).contains(&file), "at the ceiling: {file:.4}");
        }
    }
}

/// The judge itself: a sine at a quarter of the rate whose samples all miss its top by
/// 3 dB, and one so near half the rate that short readers hear nothing of it.
#[test]
fn the_judge_reads_a_sine_s_height() {
    for cycles in [0.25f64, 0.49] {
        let x: Vec<f64> = (0..60_000)
            .map(|i| {
                let end = ((i.min(59_999 - i)) as f64 / 2_000.0).min(1.0);
                let fade = 0.5 - 0.5 * (std::f64::consts::PI * end).cos();
                fade * (std::f64::consts::TAU * cycles * i as f64 + std::f64::consts::FRAC_PI_4)
                    .sin()
            })
            .collect();
        assert!(judge(&x, 1).abs() < 0.002, "{:.4}", judge(&x, 1));
    }
}
