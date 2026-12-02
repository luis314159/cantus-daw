//! r42:arcus-p5 — Arcus's presets at one level in music (`docs/round42/arcus-match.md`,
//! *Pass 5*): every bowed factory preset — the violin's, the viola's, the cello's and the
//! bass's — plays the common phrase with CC1 dynamics in its instrument's register
//! (`cantus_ui::arcus_level`) through the real engine's render, as the preset browser loads
//! it, and lands within [`arcus_level::PARITY_LU`] of the others and of the target. The demo
//! heard the violin and the viola 6–7 LU under the cello and the bass at equal faders: the
//! presets' gains had been fitted on velocity-only audition phrases outside the instruments'
//! registers.
//!
//! r43:arcus-fix — since the presets also meet the browser's level windows (`preset_render`),
//! each instrument's presets are held together (within [`arcus_level::PARITY_LU`] of each
//! other) at their instrument's level on the phrase (`arcus_level::level`: the violin a
//! little under the cello, the bass over it, as the windows ask).

use cantus_core::{InstrumentKind, Ticks, PPQ};
use cantus_engine::{render, RenderOptions};
use cantus_ui::arcus_level;
use cantus_ui::preset_catalog::{entries, Payload, Unit};
use cantus_ui::preset_measure::lufs;
use std::sync::Arc;

const RATE: u32 = 48_000;

#[test]
fn every_bowed_preset_is_at_one_level_in_music() {
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    let mut levels = Vec::new();
    for e in entries(Unit::Instrument(InstrumentKind::BowedString), false) {
        let Payload::Native(spec) = &e.payload else {
            continue;
        };
        if !arcus_level::is_bowed(spec) {
            continue;
        }
        let p = arcus_level::project(spec);
        let snap = Arc::new(cantus_core::Snapshot::compile(&p, 0));
        let out = render(
            snap,
            &RenderOptions {
                sample_rate: RATE,
                start: Ticks::ZERO,
                end: Some(Ticks((arcus_level::BEATS * PPQ as f64) as i64)),
                tail_seconds: 1.0,
                compensate_latency: true,
                ..Default::default()
            },
        )
        .expect("a render")
        .samples;
        let l = lufs(&out, 2, RATE as f32);
        let want = arcus_level::level(spec.get("inst"));
        println!(
            "{:40} {l:6.1} LUFS ({:+.2} LU off its instrument's)",
            e.id,
            l - want
        );
        levels.push((l, e.id.clone(), spec.get("inst").round() as i32, want));
    }
    assert!(levels.len() >= 28, "{} bowed presets", levels.len());
    for inst in 0..4 {
        let mut mine: Vec<&(f64, String, i32, f64)> =
            levels.iter().filter(|x| x.2 == inst).collect();
        assert!(
            mine.len() >= 5,
            "instrument {inst}: {} bowed presets",
            mine.len()
        );
        mine.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (lo, hi) = (mine[0], mine[mine.len() - 1]);
        println!(
            "instrument {inst}: spread {:.2} LU ({} {:.1} … {} {:.1})",
            hi.0 - lo.0,
            lo.1,
            lo.0,
            hi.1,
            hi.0
        );
        assert!(
            hi.0 - lo.0 <= arcus_level::PARITY_LU,
            "instrument {inst}'s presets spread {:.2} LU: {} at {:.1}, {} at {:.1}",
            hi.0 - lo.0,
            lo.1,
            lo.0,
            hi.1,
            hi.0
        );
    }
    for (l, id, _, want) in &levels {
        assert!(
            (l - want).abs() <= arcus_level::PARITY_LU,
            "{id}: {l:.1} LUFS against its instrument's {want:.1}"
        );
    }
}

/// r43:arcus-fix — every Arcus preset on both measures beside each other: the music phrase
/// (`arcus_level`, bowed presets) and the browser's role phrase (`preset_render`'s window),
/// LU off each one's target. The table the gains are fitted from:
/// `cargo test -p cantus-ui --test arcus_level_e2e -- --ignored --nocapture`.
#[test]
#[ignore = "a table for fitting, not a check"]
fn both_level_measures_table() {
    use cantus_ui::preset_audition::{self as aud, Target};
    use cantus_ui::preset_measure::target;
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    let all = entries(Unit::Instrument(InstrumentKind::BowedString), false);
    let empty = cantus_core::Project::new("none");
    let rows: Vec<String> = std::thread::scope(|scope| {
        let hs: Vec<_> = all
            .chunks(all.len().div_ceil(6).max(1))
            .map(|chunk| {
                let empty = &empty;
                scope.spawn(move || {
                    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
                    let mut out = Vec::new();
                    for e in chunk {
                        let Payload::Native(spec) = &e.payload else {
                            continue;
                        };
                        let music = if arcus_level::is_bowed(spec) {
                            let p = arcus_level::project(spec);
                            let snap = Arc::new(cantus_core::Snapshot::compile(&p, 0));
                            let r = render(
                                snap,
                                &RenderOptions {
                                    sample_rate: RATE,
                                    start: Ticks::ZERO,
                                    end: Some(Ticks((arcus_level::BEATS * PPQ as f64) as i64)),
                                    tail_seconds: 1.0,
                                    compensate_latency: true,
                                    ..Default::default()
                                },
                            )
                            .expect("a render");
                            Some(lufs(&r.samples, 2, RATE as f32) - arcus_level::TARGET)
                        } else {
                            None
                        };
                        let prep = aud::prepare(empty, Target::None, e, None, aud::TEMPO);
                        let snap = Arc::new(cantus_core::Snapshot::compile(&prep.project, 0));
                        let r = render(
                            snap,
                            &RenderOptions {
                                start: prep.start,
                                end: Some(prep.end),
                                tail_seconds: aud::TAIL,
                                compensate_latency: true,
                                ..Default::default()
                            },
                        )
                        .expect("a render");
                        let role =
                            lufs(&r.samples, r.channels as usize, r.sample_rate as f32) - target(e);
                        out.push(format!(
                            "{:36} {:8} gain {:5.1}  music {:>6}  role {:+6.2}",
                            e.id,
                            e.role().id(),
                            spec.get("gain"),
                            music.map_or("-".into(), |m| format!("{m:+.2}")),
                            role
                        ));
                    }
                    out
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    for r in rows {
        println!("{r}");
    }
}
