//! Streaming under stress (ADR 0050 §5): forty voices on forty different samples start at
//! once while every block read takes 4 ms longer (a slow disk). Blocks come late; each late
//! voice is faded out over 5 ms — never cut — and every one is counted. Its own binary: the
//! slow disk is process-wide. Then the reader's latency without the slow disk, measured.

use cantus_core::inst::sampler::Zone;
use cantus_core::*;
use cantus_engine::inst as einst;
use cantus_engine::*;
use std::sync::Arc;
use std::time::{Duration, Instant};

const VOICES: usize = 40;
/// The slow disk is process-wide: one test at a time.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
const AMP: f32 = 0.02;

fn instrument(dir: &std::path::Path) -> NativeSpec {
    let mut spec = NativeSpec::new(InstrumentKind::Sampler);
    for n in 0..VOICES {
        let path = dir.join(format!("v{n}.wav"));
        let w = hound::WavSpec {
            channels: 1,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut wr = hound::WavWriter::create(&path, w).unwrap();
        // A slow sine (100 Hz + a little per voice): its steepest step is small, so a cut
        // would stand out against it.
        let f = 100.0 + n as f32;
        for i in 0..150_000 {
            let v = cantus_dsp::math::sin(i as f32 * f * std::f32::consts::TAU / 48_000.0);
            wr.write_sample((v * AMP * 32_767.0) as i16).unwrap();
        }
        wr.finalize().unwrap();
        let key = 20 + n as u8;
        let z = Zone::new(Some(path.to_string_lossy().into()), key, key, key);
        for (k, v) in z.values_for(n) {
            spec.set(&k, v).unwrap();
        }
        for (k, t) in z.texts_for(n) {
            spec.set_text(&k, Some(t)).unwrap();
        }
    }
    spec.set("amp.release", 2_000.0).unwrap();
    spec.set("voices", 64.0).unwrap();
    spec
}

fn streamed_unit(
    spec: &NativeSpec,
) -> (
    Box<dyn einst::InstrumentUnit>,
    Vec<Arc<cantus_dsp::exemplar::stream::Stream>>,
) {
    let mut p = Project::new("stress");
    let mut t = p.make_track("Exemplar");
    t.instrument = InstrumentSpec::Native(spec.clone());
    p.tracks.push(t);
    let mut cache = SampleCache::new();
    cache.set_streaming(true);
    let mut snap = Snapshot::compile(&p, 1);
    assert!(cache.attach(&mut snap).is_empty());
    let mut u = einst::make(InstrumentKind::Sampler, 48_000.0);
    u.configure(spec, &snap.tracks[0].assets);
    let streams = snap.tracks[0]
        .assets
        .iter()
        .filter_map(|(_, a)| einst::stream::lookup(a.as_ref()?))
        .collect::<Vec<_>>();
    assert_eq!(streams.len(), VOICES);
    // The cache is dropped; the streams stay registered (they never are freed).
    (u, streams)
}

fn all_on(u: &mut dyn einst::InstrumentUnit) {
    for n in 0..VOICES {
        u.note_on(einst::NoteOn {
            key: 20 + n as u8,
            velocity: 1.0,
            id: n as u64 + 1,
            channel: 0,
        });
    }
}

/// Real time: blocks of 256, each due at its time.
fn paced(u: &mut dyn einst::InstrumentUnit, frames: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; frames];
    let mut r = vec![0.0f32; 256];
    let start = Instant::now();
    for (i, l) in out.chunks_mut(256).enumerate() {
        let due = Duration::from_secs_f64(i as f64 * 256.0 / 48_000.0);
        if let Some(w) = due.checked_sub(start.elapsed()) {
            std::thread::sleep(w);
        }
        r[..l.len()].fill(0.0);
        u.process(l, &mut r[..l.len()]);
    }
    out
}

#[test]
fn late_blocks_fade_their_voices_out_and_are_counted() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let dir = tempfile::tempdir().unwrap();
    einst::stream::hub().set_cache_dir(dir.path().join("cache"));
    let spec = instrument(dir.path());
    let (mut u, _) = streamed_unit(&spec);
    einst::stream::set_read_delay(Duration::from_millis(4));
    all_on(u.as_mut());
    let out = paced(u.as_mut(), 48_000 * 2);
    einst::stream::set_read_delay(Duration::ZERO);
    let late = u.take_late_reads();
    eprintln!("slow disk (4 ms a block), {VOICES} voices: {late} voices ended late");
    assert!(late > 0, "a disk this slow cannot keep up");
    assert!(late as usize <= VOICES);
    // No cut: the steepest step is what the voices' sines and 5 ms fades make, far below
    // what one voice cut off would (up to AMP).
    let slope = VOICES as f32 * AMP * (std::f32::consts::TAU * 140.0 / 48_000.0 + 1.0 / 240.0);
    let steepest = out.windows(2).fold(0f32, |m, w| m.max((w[1] - w[0]).abs()));
    eprintln!("steepest step {steepest:.5} (sines and fades allow {slope:.5})");
    assert!(steepest <= slope, "a voice was cut, not faded: {steepest}");
}

/// Without the slow disk: how long from forty voices starting at once to the first block
/// after each one's head being in the pool — the number the head is sized from
/// (`sampler.md`): it must stay well inside the head at the fastest a level is read.
///
/// Best of five starts, each of forty samples never read before (RELEASING L3): a reader too
/// slow for the head is too slow every time; a runner busy for a tenth of a second is not
/// the reader (GitHub's Windows: 150 ms once in round 51's second rehearsal, 52683256856,
/// the same code inside the bound an hour before; 18-21 ms on a quiet machine).
#[test]
fn the_reader_answers_forty_new_voices_well_within_the_head() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let head = cantus_dsp::exemplar::stream::HEAD_FRAMES as f64 / 2.0 / 48_000.0;
    // Half the head is the margin the head is sized with. A Mac reads through its own
    // layers in about the head (GitHub's runner, a virtual disk: 150–180 ms): there the
    // bound is the head itself, and one and a half heads inside a Mac virtual machine —
    // what proves the voices in time is `take_late_reads` below; the number on a real Mac
    // is measured in `docs/mac-session.md`.
    let bound = if cantus_rt::thread::in_a_virtual_mac() {
        head * 1.5
    } else if cfg!(target_os = "macos") {
        head
    } else {
        head / 2.0
    };
    let mut tries = Vec::new();
    let mut last = None;
    for _ in 0..5 {
        let dir = tempfile::tempdir().unwrap();
        einst::stream::hub().set_cache_dir(dir.path().join("cache"));
        let spec = instrument(dir.path());
        let (mut u, streams) = streamed_unit(&spec);
        all_on(u.as_mut());
        let (mut l, mut r) = (vec![0.0f32; 256], vec![0.0f32; 256]);
        let looks = einst::stream::looks_begun();
        u.process(&mut l, &mut r); // the voices publish their cursors
        let t0 = Instant::now();
        let first = |s: &cantus_dsp::exemplar::stream::Stream| {
            s.resident(0, s.head_frames(0) / cantus_dsp::exemplar::stream::BLOCK)
        };
        while !streams.iter().all(|s| first(s)) && t0.elapsed() < Duration::from_secs(5) {
            std::hint::spin_loop();
        }
        let took = t0.elapsed().as_secs_f64();
        eprintln!(
            "forty new voices: every first block after the head in {:.1} ms, {} looks (the head lasts {:.0} ms at twice the rate)",
            took * 1e3,
            einst::stream::looks_begun() - looks,
            head * 1e3
        );
        tries.push(took);
        last = Some((u, dir));
        if took < bound {
            break;
        }
    }
    assert!(
        tries.last().is_some_and(|t| *t < bound),
        "over {bound:.3} s in every start: {tries:.3?}"
    );
    let (mut u, _dir) = last.expect("a start");
    // Best of three seconds, as the CPU measurements are (round 23): a disk that cannot
    // feed forty voices is late every second; a shared machine's hiccup (GitHub's Windows
    // runner: 2 late reads in one second, 2026-10-23) is not.
    let mut lates = Vec::new();
    for _ in 0..3 {
        let out = paced(u.as_mut(), 48_000);
        assert!(out.iter().any(|x| *x != 0.0));
        lates.push(u.take_late_reads());
        if lates.last() == Some(&0) {
            break;
        }
    }
    assert_eq!(
        lates.last(),
        Some(&0),
        "a plain disk keeps forty voices fed: late reads per second {lates:?}"
    );
}
