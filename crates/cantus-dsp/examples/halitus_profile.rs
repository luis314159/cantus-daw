//! Where one Halitus voice's time goes (round 51, ADR 0193): the whole voice timed, then each
//! of its stages alone on the same note's own signals (the player's outputs feed the reed, the
//! reed's the decimator, and so on), so the shares add up to about the whole.
//!
//! cargo run -p cantus-dsp --release --example halitus_profile [-- <alto|tenor> <midi> <dyn 0..4> <s>]

use cantus_dsp::aula_conv::{Convolver, State};
use cantus_dsp::halitus::bore::{layout, tables};
use cantus_dsp::halitus::guard::Guard;
use cantus_dsp::halitus::noise::BandNoise;
use cantus_dsp::halitus::player::Player;
use cantus_dsp::halitus::reed::{Decimator, Reed, MAX_MODES};
use cantus_dsp::halitus::voice::{by_dynamic, Ladder, Start, Voice, OUT_TICK};
use cantus_dsp::halitus::{BoreSource, Instrument, SR, SR_LOOP, TICK};
use cantus_dsp::math;
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 5;

/// Best of [`RUNS`] of `f`, in ns per output frame.
fn best(frames: usize, mut f: impl FnMut()) -> f64 {
    let mut b = f64::MAX;
    for _ in 0..RUNS {
        let t = Instant::now();
        f();
        b = b.min(t.elapsed().as_nanos() as f64 / frames as f64);
    }
    b
}

/// How much of each radiation response lies past 1 024, 2 048 and 4 096 taps (dB re the
/// whole), the worst over every note and dynamic.
fn tails() {
    use cantus_dsp::halitus::{bore::tilt_filter, data};
    for inst in Instrument::ALL {
        let eqs = match inst {
            Instrument::Alto => &data::ALTO_EQ,
            Instrument::Tenor => &data::TENOR_EQ,
        };
        let mut worst = [f64::MIN; 3];
        let mut at = [(0u8, 0usize); 3];
        for nd in inst.notes() {
            for (d, eq) in eqs.iter().enumerate() {
                let ir = tilt_filter(inst, nd, data::TILT[d], Some(eq));
                let all: f64 = ir.iter().map(|v| v * v).sum();
                for (k, n) in [1024usize, 2048, 4096].into_iter().enumerate() {
                    let past: f64 = ir[n..].iter().map(|v| v * v).sum();
                    let db = 10.0 * math::log10(past / all);
                    if db > worst[k] {
                        worst[k] = db;
                        at[k] = (nd.midi, d);
                    }
                }
            }
        }
        println!(
            "{inst:?}: energy past 1024 taps {:.1} dB ({:?}), past 2048 {:.1} dB ({:?}), past 4096 {:.1} dB ({:?})",
            worst[0], at[0], worst[1], at[1], worst[2], at[2]
        );
    }
}

/// Aula's convolver alone on noise, mono, at several lengths: where its levels cost.
fn conv_lengths() {
    use cantus_dsp::aula_kernel::{Format, Kernel, Layout};
    let frames = 480_000;
    let mut r = 1u64;
    let mut noise = || {
        r ^= r << 13;
        r ^= r >> 7;
        r ^= r << 17;
        (r >> 40) as f32 / (1u64 << 23) as f32 - 1.0
    };
    let x: Vec<f32> = (0..frames).map(|_| noise()).collect();
    for taps in [64usize, 1024, 2048, 4096, 8192] {
        let h: Vec<f32> = (0..taps)
            .map(|i| noise() * math::exp(-3.0 * i as f32 / taps as f32))
            .collect();
        let cap = Layout::for_taps(taps);
        let mut c = Convolver::new(
            Box::new(State::new(cap)),
            std::sync::Arc::new(Kernel::new(Format::Mono, &[h], cap)),
        );
        let mut y = x.clone();
        let ns = best(frames, || {
            c.reset();
            y.copy_from_slice(&x);
            for ch in y.chunks_mut(OUT_TICK) {
                c.process_mono(ch);
            }
            black_box(&y);
        });
        println!("  {taps:5} taps: {ns:6.1} ns/frame");
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.first().map(String::as_str) == Some("conv") {
        conv_lengths();
        return;
    }
    if a.first().map(String::as_str) == Some("tails") {
        tails();
        return;
    }
    let inst = if a.first().map(String::as_str) == Some("alto") {
        Instrument::Alto
    } else {
        Instrument::Tenor
    };
    let midi: u8 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(50);
    let dynamic: f64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(2.0);
    let secs: f64 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(10.0);
    let tb = tables(BoreSource::Unsw);
    let frames = ((secs * SR) as usize / TICK) * TICK;
    let loops = 2 * frames;
    let start = Start {
        inst,
        midi,
        dynamic,
        aire_db: 0.0,
        vib_cents: 0.0,
        vib_rate: 5.0,
        seed: 1,
        tune: None,
    };

    // the whole voice, in host blocks of 256
    let mut v = Voice::new(tb);
    let mut out = vec![0.0f32; frames];
    let whole = best(frames, || {
        v.start(tb, &start, midi, 1, 1);
        out.fill(0.0);
        for b in out.chunks_mut(256) {
            v.render(tb, b);
        }
        black_box(&out);
    });

    // the player: a tick per 32 loop samples, the loop's inputs per sample
    let note = tb.inst(inst).note(midi);
    let (scale, gamma, _, _) = by_dynamic(note, dynamic);
    let mut ins = vec![(0.0, 0.0, 0.0, 0.0); loops];
    let mut cents = vec![0.0f64; loops / TICK];
    let mut pl = Player::new();
    let player_ns = best(frames, || {
        pl.start(gamma, 0.0, 0.0, 5.0, 1);
        for (c, ch) in cents.iter_mut().zip(ins.chunks_mut(TICK)) {
            *c = pl.tick(&tb.breath).cents;
            for (k, o) in ch.iter_mut().enumerate() {
                *o = pl.sample(k);
            }
        }
        black_box(&ins);
    });

    // the reed loop on those inputs
    let n = note.w.len().min(MAX_MODES);
    let w: Vec<f64> = note.w[..n].iter().map(|w| w * scale).collect();
    let mut reed = Reed::new(SR_LOOP);
    let mut p = vec![0.0f64; loops];
    let reed_ns = best(frames, || {
        reed.load(&w, &note.data.q[..n], &note.c[..n], note.data.d);
        for ((ch, po), c) in ins.chunks(TICK).zip(p.chunks_mut(TICK)).zip(&cents) {
            reed.detune(math::exp2(c / 1200.0));
            for (&(g, z, nz, t), o) in ch.iter().zip(po.iter_mut()) {
                *o = reed.step(g, z, nz, t);
            }
        }
        black_box(&p);
    });

    // of which the modes' retuning, once per tick
    let detune_ns = best(frames, || {
        for c in &cents {
            reed.detune(math::exp2(c / 1200.0));
        }
        black_box(reed.modes());
    });

    // the decimator
    let mut dec = Decimator::default();
    let mut pm = vec![0.0f32; frames];
    let dec_ns = best(frames, || {
        dec.clear();
        for (o, ab) in pm.iter_mut().zip(p.chunks(2)) {
            *o = dec.push2(ab[0], ab[1]) as f32;
        }
        black_box(&pm);
    });

    // the guard
    let mut guard = Guard::new(SR);
    let guard_ns = best(frames, || {
        guard.start(note.data.f);
        for ch in pm.chunks(OUT_TICK) {
            guard.listen(ch);
            guard.end_tick(OUT_TICK as f64 / SR, false);
        }
        black_box(guard.dip(0.5));
    });

    // the radiation (Aula's convolver, the right side silent, in blocks of a tick)
    let kernel = note.kernels[(dynamic.round() as usize).min(4)].clone();
    let mut conv = Convolver::new(Box::new(State::new(layout())), kernel);
    let mut y = pm.clone();
    let stereo_ns = {
        let mut zero = [0.0f32; OUT_TICK];
        best(frames, || {
            conv.reset();
            y.copy_from_slice(&pm);
            for ch in y.chunks_mut(OUT_TICK) {
                conv.process(ch, &mut zero[..ch.len()]);
                zero.fill(0.0);
            }
            black_box(&y);
        })
    };
    let conv_ns = best(frames, || {
        conv.reset();
        y.copy_from_slice(&pm);
        for ch in y.chunks_mut(OUT_TICK) {
            conv.process_mono(ch);
        }
        black_box(&y);
    });

    // the moving tilt and the shimmer
    let mut ladder = Ladder::default();
    let mut shim = BandNoise::new(40.0, 1500.0, SR);
    let mut z = vec![0.0f64; frames];
    let ladder_ns = best(frames, || {
        ladder.load(note.data.f, note.data.shelf.pos, note.data.shelf.gains);
        for (k, (ch, o)) in y.chunks(OUT_TICK).zip(z.chunks_mut(OUT_TICK)).enumerate() {
            ladder.set(0.01 * (k % 7) as f64);
            for (x, o) in ch.iter().zip(o.iter_mut()) {
                *o = ladder.run(*x as f64);
            }
        }
        black_box(&z);
    });
    let ladder_run_ns = best(frames, || {
        ladder.load(note.data.f, note.data.shelf.pos, note.data.shelf.gains);
        ladder.set(0.02);
        for (ch, o) in y.chunks(OUT_TICK).zip(z.chunks_mut(OUT_TICK)) {
            for (x, o) in ch.iter().zip(o.iter_mut()) {
                *o = ladder.run(*x as f64);
            }
        }
        black_box(&z);
    });
    let shim_ns = best(frames, || {
        shim.seed(8);
        for o in z.iter_mut() {
            *o = shim.next();
        }
        black_box(&z);
    });

    let parts = [
        ("player (2 per frame)", player_ns),
        ("reed loop (2 per frame)", reed_ns),
        ("  of which detune", 0.0),
        ("decimator", dec_ns),
        ("guard", guard_ns),
        ("convolver (mono)", conv_ns),
        ("  stereo, right silent", stereo_ns),
        ("tilt ladder", ladder_ns),
        ("  of which filtering", ladder_run_ns),
        ("shimmer", shim_ns),
    ];
    let sum: f64 = parts
        .iter()
        .filter(|p| !p.0.starts_with(' '))
        .map(|p| p.1)
        .sum();
    let parts = parts.map(|p| {
        if p.0.ends_with("detune") {
            (p.0, detune_ns)
        } else {
            p
        }
    });
    println!(
        "{inst:?} {midi} dyn {dynamic}: {n} modes, {} shelves; whole voice {whole:.1} ns/frame ({:.2} % of a core)",
        note.data.shelf.pos.len(),
        whole * SR / 1e7
    );
    for (name, ns) in parts {
        println!("  {name:<26} {ns:7.1} ns/frame  {:5.1} %", 100.0 * ns / sum);
    }
    println!("  {:<26} {sum:7.1} ns/frame (the stages alone)", "sum");
}
