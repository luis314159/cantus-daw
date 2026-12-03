//! **Does every key of a plucked Exemplar preset play in tune — each zone, each partial?**
//! (round 44; the owner, 2026-12-03: *"es A4 la que sigue sonando desafinado… y creo que C2…
//! checa de nuevo para asegurar que por nota ninguna componente desafine"*.)
//!
//! Round 43 measured the built-in plucks' *fundamentals* with the test's own player
//! (`exemplar_builtin_tests`). This renders the preset the way a track plays it — the factory
//! preset through `preset_spec`, a clip, the engine's offline render — every key of its range,
//! once with every zone and once with each zone alone (the others moved off the keyboard), and
//! writes each as a mono 32-bit float WAV with the keys' times, for
//! `tools/exemplar/pluck_tune.py` to measure partial by partial.
//!
//! `cargo run --release -p cantus-ui --example pluck_tune -- <out dir> [preset key]`
//! (default `smp.preset.nylon`).

use cantus_core::{InstrumentKind, InstrumentSpec, Snapshot, TrackIcon};
use cantus_engine::{render, RenderOptions};
use cantus_ui::demos::song::{colors, Feel, Song};
use cantus_ui::demos::theory::Ev;
use std::io::Write as _;
use std::sync::Arc;

/// Seconds between strokes, and each stroke's length: long enough apart that a stroke's
/// release has died before the next (the round's lesson: a soft stroke inside a loud one's
/// tail measures the tail).
const EVERY: f64 = 4.0;
const HELD: f64 = 1.5;
const BPM: f64 = 60.0;

fn wav(path: &std::path::Path, x: &[f32], rate: u32) {
    let mut f = std::fs::File::create(path).expect("create the wav");
    let data = (x.len() * 4) as u32;
    let mut h = Vec::new();
    h.extend_from_slice(b"RIFF");
    h.extend_from_slice(&(36 + data).to_le_bytes());
    h.extend_from_slice(b"WAVEfmt ");
    h.extend_from_slice(&16u32.to_le_bytes());
    h.extend_from_slice(&3u16.to_le_bytes()); // IEEE float
    h.extend_from_slice(&1u16.to_le_bytes()); // mono
    h.extend_from_slice(&rate.to_le_bytes());
    h.extend_from_slice(&(rate * 4).to_le_bytes());
    h.extend_from_slice(&4u16.to_le_bytes());
    h.extend_from_slice(&32u16.to_le_bytes());
    h.extend_from_slice(b"data");
    h.extend_from_slice(&data.to_le_bytes());
    f.write_all(&h).unwrap();
    for v in x {
        f.write_all(&v.to_le_bytes()).unwrap();
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = std::path::PathBuf::from(args.first().expect("an output folder"));
    let key = args
        .get(1)
        .map(String::as_str)
        .unwrap_or("smp.preset.nylon");
    std::fs::create_dir_all(&out).unwrap();
    let kind = InstrumentKind::Sampler;
    let preset = cantus_ui::views::inst::factory_presets(kind)
        .iter()
        .find(|p| p.label_key == key)
        .unwrap_or_else(|| panic!("no factory preset {key}"));
    let base = cantus_ui::views::inst::preset_spec(kind, preset);
    // The zones the preset uses and the keys they cover.
    let zones: Vec<usize> = (0..16)
        // A zone the preset uses: a built-in generator (the plucks) set on it.
        .filter(|z| base.get(&format!("z{z}.gen")) > 0.0)
        .collect();
    let lo = zones
        .iter()
        .map(|z| base.get(&format!("z{z}.lo")) as u8)
        .min()
        .unwrap_or(36);
    let hi = zones
        .iter()
        .map(|z| base.get(&format!("z{z}.hi")) as u8)
        .max()
        .unwrap_or(96);
    let keys: Vec<u8> = (lo..=hi).collect();
    let mut index = String::from("variant,zone_lo,zone_hi,root\n");
    let mut variants: Vec<(String, cantus_core::NativeSpec)> = vec![("all".into(), base.clone())];
    for &z in &zones {
        let mut alone = base.clone();
        for &o in zones.iter().filter(|o| **o != z) {
            // Off the keyboard: a zone that covers only key 127, which nothing plays.
            alone.set(&format!("z{o}.lo"), 127.0);
            alone.set(&format!("z{o}.hi"), 127.0);
        }
        index += &format!(
            "z{z},{},{},{}\n",
            base.get(&format!("z{z}.lo")),
            base.get(&format!("z{z}.hi")),
            base.get(&format!("z{z}.root"))
        );
        variants.push((format!("z{z}"), alone));
    }
    std::fs::write(out.join("zones.csv"), index).unwrap();
    std::fs::write(
        out.join("keys.csv"),
        keys.iter()
            .enumerate()
            .map(|(i, k)| format!("{k},{:.3}\n", i as f64 * EVERY))
            .collect::<String>(),
    )
    .unwrap();
    for (name, spec) in variants {
        let mut s = Song::new("pluck tune", BPM, 1);
        let part = s.part(
            "pluck",
            InstrumentSpec::Native(spec),
            colors::KEYS,
            TrackIcon::Keys,
        );
        s.feel(part, Feel::TIGHT);
        let evs: Vec<Ev> = keys
            .iter()
            .enumerate()
            .map(|(i, k)| Ev::new(i as f64 * EVERY * BPM / 60.0, HELD * BPM / 60.0, *k, 100))
            .collect();
        let bars = (keys.len() as f64 * EVERY * BPM / 60.0) / 4.0 + 1.0;
        s.clip(part, "keys", 0.0, bars, &evs);
        let p = s.finish();
        let r = render(
            Arc::new(Snapshot::compile(&p, 1)),
            &RenderOptions {
                tail_seconds: 1.0,
                ..Default::default()
            },
        )
        .expect("it renders");
        let mono: Vec<f32> = r.samples.chunks(2).map(|c| 0.5 * (c[0] + c[1])).collect();
        let file = out.join(format!("{}-{name}.wav", key.replace('.', "_")));
        wav(&file, &mono, r.sample_rate);
        println!("{} ({} keys) -> {}", name, keys.len(), file.display());
    }
}
