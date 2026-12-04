//! Chorda's candidate 19 end to end (round 44, `DSP_VERSION` 23–24, ADR 0098's ninth amendment,
//! `docs/round44/chorda-c19.md`), on the boot path: a Chorda track added the way the instrument
//! picker adds one, played at a ladder of velocities through the real engine's offline render,
//! **opens up with the stroke the way a piano does** — the energy over 2 kHz grows about two and
//! a half decibels for every decibel under it at C2 (two recorded grands: 2.78–3.25; candidate 18:
//! 2.20; candidate 19 through the voicing lab: 2.54). Each stroke is measured only after its own margin over what rings before it is checked,
//! because a soft stroke inside a loud one's tail measures the tail (round 44 lost two numbers to
//! it). Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::{render, EngineHandle, RenderOptions};
use cantus_ui::app::Files;
use cantus_ui::picker::{PickChoice, PickPurpose};
use cantus_ui::CantusApp;
use std::sync::Arc;

fn data() -> &'static std::path::Path {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        d
    })
    .path()
}

const FS: f64 = 48_000.0;
const N: usize = 16_384;

/// The energy of `x[a..a + N]` under 2 kHz and from 2 to 12 kHz (dB), Hann-windowed.
fn bands(x: &[f64], a: usize) -> (f64, f64) {
    let mut re = vec![0.0f32; N];
    let mut im = vec![0.0f32; N];
    for (i, r) in re.iter_mut().enumerate() {
        let w = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / (N - 1) as f64).cos();
        *r = (x.get(a + i).copied().unwrap_or(0.0) * w) as f32;
    }
    cantus_dsp::spectrum::fft(&mut re, &mut im);
    let (mut lo, mut hi) = (0.0f64, 0.0f64);
    for k in 1..N / 2 {
        let f = k as f64 * FS / N as f64;
        let e = re[k] as f64 * re[k] as f64 + im[k] as f64 * im[k] as f64;
        if f < 2_000.0 {
            lo += e;
        } else if f < 12_000.0 {
            hi += e;
        }
    }
    (10.0 * lo.log10(), 10.0 * hi.log10())
}

/// Mean power of `x[a..b]` (dB).
fn power(x: &[f64], a: usize, b: usize) -> f64 {
    10.0 * (x[a..b].iter().map(|s| s * s).sum::<f64>() / (b - a) as f64).log10()
}

#[test]
fn a_new_chorda_opens_up_with_the_stroke_the_way_a_piano_does() {
    let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    let (engine, _proc) = EngineHandle::manual(48_000.0);
    let mut app = CantusApp::assemble(&ctx, files, None, engine, None, None, None, false);
    app.apply_pick(
        PickPurpose::AddInstrument { index: None },
        PickChoice::Instrument(InstrumentKind::Chorda),
    );
    let track = app
        .project()
        .tracks
        .iter()
        .find(|t| {
            t.instrument
                .native()
                .is_some_and(|n| n.kind == InstrumentKind::Chorda)
        })
        .map(|t| t.id)
        .expect("the new Chorda track");
    // C2 at six velocities, soft to hard, each held a beat and released, three bars apart so a
    // stroke's dampers have stopped the last one long before it.
    const VELS: [u8; 6] = [30, 50, 70, 90, 110, 127];
    let every = 12i64;
    let mut clip = app.bus.new_clip(
        "Keys",
        Ticks::ZERO,
        Ticks::beats(every * VELS.len() as i64 + 4),
    );
    for (i, v) in VELS.iter().enumerate() {
        let at = Ticks::beats(every * i as i64);
        clip.notes
            .push(app.bus.new_note(at, Ticks::beats(1), 36, *v));
    }
    assert!(app.exec(Command::InsertClip {
        track,
        clip: Box::new(clip),
    }));
    let others: Vec<TrackId> = app
        .project()
        .tracks
        .iter()
        .map(|t| t.id)
        .filter(|t| *t != track)
        .collect();
    for id in others {
        assert!(app.exec(Command::RemoveTrack { id }));
    }
    let p = app.project().clone();
    let beat = 60.0 / p.tempo_bpm;
    let r = render(
        Arc::new(Snapshot::compile(&p, 1)),
        &RenderOptions {
            tail_seconds: 0.5,
            ..Default::default()
        },
    )
    .unwrap();
    let x: Vec<f64> = r
        .samples
        .chunks(2)
        .map(|c| c[0] as f64 + c[1] as f64)
        .collect();
    let mut pts = Vec::new();
    for (i, v) in VELS.iter().enumerate() {
        let due = (every as f64 * i as f64 * beat * FS) as usize;
        let window = &x[due..due + (0.2 * FS) as usize];
        let peak = window.iter().fold(0.0f64, |m, s| m.max(s.abs()));
        let on = due
            + window
                .iter()
                .position(|s| s.abs() > 0.03 * peak)
                .expect("it sounds");
        if i > 0 {
            // What rings in the 300 ms before it must be far under it, or this stroke is a tail.
            let before = power(&x, on - (0.35 * FS) as usize, on - (0.05 * FS) as usize);
            let own = power(&x, on, on + (0.4 * FS) as usize);
            assert!(
                own - before > 30.0,
                "velocity {v}: only {:.1} dB over what rang before it",
                own - before
            );
        }
        pts.push(bands(&x, on));
    }
    let n = pts.len() as f64;
    let (mx, my) = (
        pts.iter().map(|q| q.0).sum::<f64>() / n,
        pts.iter().map(|q| q.1).sum::<f64>() / n,
    );
    let sxy: f64 = pts.iter().map(|q| (q.0 - mx) * (q.1 - my)).sum();
    let sxx: f64 = pts.iter().map(|q| (q.0 - mx) * (q.0 - mx)).sum();
    let law = sxy / sxx;
    let opens = (pts[5].1 - pts[5].0) - (pts[0].1 - pts[0].0);
    eprintln!("C2 through the app: the law {law:.2}, the balance opens {opens:+.1} dB pp to ff");
    // The voicing lab reads candidate 19 at 2.54 and candidate 18 at 2.20 (velocities 30-127,
    // 0-400 ms); the grands 2.78-3.25. Through the app, six strokes, a 341 ms window.
    assert!(law > 2.35, "C2's law through the app is {law:.2}");
}
