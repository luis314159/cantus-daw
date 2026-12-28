//! Aula's halls for the owner's ear (round 51, `docs/round51/aula-bands.md`): the preset
//! browser's dry drum phrase (`preset_audition::source_project(Role::Drums)`, rendered by the
//! engine) through the concert hall, the large hall, the cathedral and the stone chamber —
//! Aula as an insert at the built's rate, mix 40 %, pre-delay 12 ms — each clip at −23 LUFS
//! integrated (Terminus's meter), 16-bit 48 kHz stereo, named `<room>-<tag>.wav`.
//!
//! ```text
//! cargo run -p cantus-ui --example aula_clips -- <out-dir> <tag>
//! ```
//!
//! Run once before a change to the generator (`antes`) and once after (`despues`).

use cantus_core::{EffectKind, EffectSpec, Snapshot};
use cantus_engine::fx::aula as unit;
use cantus_engine::{render, EffectMemory, FxUnit, RenderOptions};
use cantus_ui::preset_audition::source_project;
use cantus_ui::preset_tags::Role;
use std::path::PathBuf;
use std::sync::Arc;

const SR: f32 = 48_000.0;
/// Seconds of silence after the phrase: the cathedral's tail.
const TAIL: usize = 7;
const ROOMS: [(&str, f32); 4] = [
    ("concierto", 7.0),
    ("sala-grande", 8.0),
    ("catedral", 9.0),
    ("camara-piedra", 6.0),
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = PathBuf::from(args.first().expect("<out-dir>"));
    let tag = args.get(1).expect("<tag>");
    std::fs::create_dir_all(&out).expect("the folder");
    let p = source_project(Role::Drums);
    let r = render(
        Arc::new(Snapshot::compile(&p, 0)),
        &RenderOptions {
            tail_seconds: 0.2,
            ..Default::default()
        },
    )
    .expect("the phrase renders");
    let n = r.samples.len() / 2 + TAIL * SR as usize;
    let mut dry_l = vec![0.0f32; n];
    let mut dry_r = vec![0.0f32; n];
    for (i, f) in r.samples.chunks(2).enumerate() {
        dry_l[i] = f[0];
        dry_r[i] = f[1];
    }
    for (name, ir) in ROOMS {
        let mut spec = EffectSpec::new(EffectKind::Aula);
        spec.set("ir", ir);
        spec.set("mix", 0.4);
        spec.set("predelay", 12.0);
        let mut u = unit::Unit::new(SR);
        u.configure(&spec);
        if let Some(need) = u.memory_need() {
            let _ = u.supply(EffectMemory::build(need, SR));
        }
        let (mut l, mut rr) = (dry_l.clone(), dry_r.clone());
        let mut at = 0;
        while at < n {
            let end = (at + 512).min(n);
            u.process(&mut l[at..end], &mut rr[at..end], None);
            at = end;
        }
        let mut m = cantus_dsp::terminus::loudness::LoudnessMeter::new(SR);
        m.process(&l, &rr);
        let lufs = m.integrated().expect("a loudness");
        let g = cantus_dsp::math::powf(10.0f64, (-23.0 - lufs) / 20.0) as f32;
        let path = out.join(format!("{name}-{tag}.wav"));
        let mut w = hound::WavWriter::create(
            &path,
            hound::WavSpec {
                channels: 2,
                sample_rate: SR as u32,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            },
        )
        .expect("the file");
        let mut peak = 0.0f32;
        for (a, b) in l.iter().zip(&rr) {
            for v in [a * g, b * g] {
                peak = peak.max(v.abs());
                w.write_sample((v.clamp(-1.0, 1.0) * 32_767.0).round() as i16)
                    .expect("a sample");
            }
        }
        w.finalize().expect("the file");
        println!(
            "{name}: {lufs:.2} LUFS -> -23, gain {:+.2} dB, peak {:.3}",
            20.0 * cantus_dsp::math::log10(g),
            peak
        );
    }
}
