//! What reading the true peak exactly costs an export, and how far over it a decoded MP3 or
//! Ogg goes (`docs/round51/terminus-ceiling.md`). Measurements, run by hand:
//!
//! ```text
//! cargo test --release -p cantus-export --test ceiling_cost -- --ignored --nocapture --test-threads=1
//! ```

mod common;

use cantus_dsp::terminus::loudness::LoudnessMeter;
use cantus_dsp::terminus::{LimSettings, Terminus};
use cantus_export::process::{measure, normalise, settle};
use cantus_export::{
    export_rendered, Audio, Control, Dither, ExportSettings, Format, Loudness, Mp3Mode, Rate, Tags,
};
use common::*;
use std::time::Instant;

/// The song of the other tests with noise at the edge of the band, squared a little.
fn hard(rate: u32, seconds: f64) -> Audio {
    let mut a = music(rate, seconds);
    let mut s = 0x0dd_ba11u32;
    for v in &mut a.samples {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        let n = s as f32 / u32::MAX as f32 * 2.0 - 1.0;
        *v = (3.0 * *v + 0.1 * n).clamp(-0.8, 0.8);
    }
    a
}

/// One pass as it was before round 51: the limiter, then the short meter.
fn pass_before(a: &Audio) -> f32 {
    let mut t = Terminus::new(a.rate as f32);
    t.set(&LimSettings {
        ceiling_db: -1.0,
        lookahead_ms: 5.0,
        ..LimSettings::default()
    });
    t.reset();
    let mut m = LoudnessMeter::new(a.rate as f32);
    for b in a.samples.chunks(8_192) {
        let mut l: Vec<f32> = b.iter().step_by(2).copied().collect();
        let mut r: Vec<f32> = b.iter().skip(1).step_by(2).copied().collect();
        t.process(&mut l, &mut r, None);
        m.process(&l, &r);
    }
    m.true_peak_db()
}

/// Four minutes of stereo at 48 kHz: a target that needs no limiting, one the limiter reaches,
/// and one out of its reach, for which every pass there is, is made.
#[test]
#[ignore = "a measurement: release, by hand"]
fn four_minutes() {
    let a = hard(48_000, 240.0);
    for round in 0..3 {
        let t = Instant::now();
        std::hint::black_box(pass_before(&a));
        let before = t.elapsed().as_secs_f64();
        let t = Instant::now();
        std::hint::black_box(measure(&a));
        let read = t.elapsed().as_secs_f64();
        let mut all = [0f64; 3];
        for (all, target) in all.iter_mut().zip([-9.0, -7.5, -2.0]) {
            let mut b = a.clone();
            let l = Loudness {
                target_lufs: Some(target),
                ceiling_dbtp: -1.0,
                limit: true,
            };
            let t = Instant::now();
            let mut r = normalise(&mut b, &l, &mut || false).unwrap();
            settle(&mut b, &l, Some((16, Dither::Tpdf)), &mut r, &mut || false).unwrap();
            *all = t.elapsed().as_secs_f64();
            eprintln!("  to {target} LUFS: {:?} LUFS, {:.3} dBTP", r.lufs, r.dbtp);
        }
        eprintln!(
            "round {round}: a pass before {before:.2} s (six {:.1}); loudness and exact peak {read:.2} s; \
             to -9 LUFS {:.1} s; to -7.5 {:.1} s; eight passes and the last word {:.1} s",
            6.0 * before,
            all[0],
            all[1],
            all[2]
        );
    }
}

/// How far over its report the decoded file goes, and what decoding it takes.
#[test]
#[ignore = "a measurement: release, by hand"]
fn decoded() {
    let dir = tempfile::tempdir().unwrap();
    for (name, a) in [("song", music(44_100, 30.0)), ("hard", hard(44_100, 30.0))] {
        for (format, mp3) in [
            (Format::Mp3, Mp3Mode::Cbr(320)),
            (Format::Mp3, Mp3Mode::Cbr(128)),
            (Format::Ogg, Mp3Mode::Cbr(320)),
        ] {
            let s = ExportSettings {
                format,
                mp3,
                rate: Rate::Session,
                loudness: Loudness {
                    target_lufs: Some(-9.0),
                    ceiling_dbtp: -1.0,
                    limit: true,
                },
                ..Default::default()
            };
            let path = dir.path().join(format!("x.{}", format.extension()));
            let done =
                export_rendered(a.clone(), &s, &Tags::default(), &path, &Control::new()).unwrap();
            let t = Instant::now();
            let (rate, ch, x) = match format {
                Format::Mp3 => decode_mp3(&path),
                _ => {
                    let (rate, ch, x, _) = decode_ogg(&path);
                    (rate, ch, x)
                }
            };
            let took = t.elapsed().as_secs_f64();
            let back = Audio {
                rate,
                channels: ch as u16,
                samples: x,
            };
            eprintln!(
                "{name}, {format:?} {mp3:?}: said {}, decoded {:.2} dBTP; decoding 30 s takes {took:.3} s",
                done.loudness.unwrap().dbtp_said(),
                measure(&back).1
            );
        }
    }
}
