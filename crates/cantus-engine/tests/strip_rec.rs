//! r47:recorder — the recorder on the strip through the engine (ADR 0182).
//!
//! - **It touches no sample**: offline (where it has no memory) and live (where it records),
//!   first, between and last in a chain, at blocks of 1 to 4096, parallel and serial, at its
//!   defaults and set otherwise — to the bit. Offline equals real time.
//! - **What it keeps is what reached its slot, to the sample, on the song's clock**: the
//!   input before the effects, the input through them, and through a latent insert before
//!   it — each frame where it was played.
//! - **A take** (record and stop) written by the take writer is the input to the bit.
//! - **Always listening** keeps exactly the last minutes: older frames are gone, never wrong.
//! - A render never gets a memory.

mod support;
use cantus_core::*;
use cantus_dsp::nulltest::assert_null;
use cantus_engine::fx::strip_rec_ring::{RecRing, RecState};
use cantus_engine::fx::strip_rec_take::{Span, TakeJob};
use cantus_engine::*;
use std::sync::Arc;
use support::*;

fn signal(frames: usize, seed: u32) -> Vec<f32> {
    let mut x = seed.wrapping_mul(2_654_435_761).max(1);
    (0..frames)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            (x as f32 / u32::MAX as f32) * 1.2 - 0.6
        })
        .collect()
}

fn recorder(p: &mut Project, kv: &[(&str, f32)]) -> EffectSlot {
    let mut s = p.make_effect(EffectKind::Recorder);
    for (k, v) in kv {
        s.spec.set(k, *v).unwrap();
    }
    s
}

/// The demo with recorders: on the lead's strip first, after a polarity flip and last; on
/// the bass's strip alone.
fn with_recorders(kv: &[(&str, f32)]) -> Project {
    let mut p = demo_project();
    let flip = {
        let mut s = p.make_effect(EffectKind::Utility);
        s.spec.set("pol.l", 1.0).unwrap();
        s
    };
    let (a, b, c, d) = (
        recorder(&mut p, kv),
        recorder(&mut p, kv),
        recorder(&mut p, kv),
        recorder(&mut p, kv),
    );
    let eq = {
        let mut s = p.make_effect(EffectKind::Eq);
        s.spec.set("b0.used", 1.0).unwrap();
        s.spec.set("b0.gain", 6.0).unwrap();
        s
    };
    let lead = strip_of(&mut p, 0);
    lead.effects.extend([a, flip.clone(), b, eq.clone(), c]);
    strip_of(&mut p, 1).effects.push(d);
    p
}

/// The same chains without the recorders.
fn without_recorders() -> Project {
    let mut p = with_recorders(&[]);
    for s in &mut p.strips {
        s.effects.retain(|e| e.spec.kind != EffectKind::Recorder);
    }
    p
}

#[test]
fn offline_it_touches_no_sample_wherever_it_is() {
    let plain = without_recorders();
    for kv in [
        &[][..],
        &[
            ("minutes", 1.0),
            ("listen", 0.0),
            ("thr", -6.0),
            ("send", 2.0),
        ][..],
    ] {
        let p = with_recorders(kv);
        for block in [1usize, 17, 64, 256, 4096] {
            assert_null(
                &render_with(&plain, block),
                &render_with(&p, block),
                0.0,
                &format!("recorders at {kv:?}, blocks of {block}"),
            );
        }
    }
}

/// Play `p` live through a manual engine for `frames`, the input `input` (mono) pushed as
/// a device would, blocks cycling through `sizes`; the output, and the handle (its
/// recorders' memories).
fn live(
    p: &Project,
    input: &[f32],
    frames: usize,
    sizes: &[usize],
    workers: Option<cantus_engine::processor::Workers>,
    rate: f64,
) -> (Vec<f32>, EngineHandle) {
    let (mut h, mut proc_) = EngineHandle::manual(rate);
    if let Some(w) = workers {
        proc_.set_workers(w);
    }
    let (mut ring, consumer) = rtrb::RingBuffer::<f32>::new(rate as usize * 4);
    proc_.attach_input(consumer, 1);
    let snap = h.compile(p, 1);
    h.set_snapshot(snap);
    // The units and their memories, before the song starts (as an app does).
    let mut quiet = vec![0f32; 256 * 2];
    for _ in 0..4 {
        for _ in 0..256 {
            ring.push(0.0).unwrap();
        }
        proc_.process(&mut quiet, 2);
        h.poll();
    }
    h.play();
    let mut out = Vec::with_capacity(frames * 2);
    let mut i = 0;
    let mut fed = 0;
    while out.len() < frames * 2 {
        let n = sizes[i % sizes.len()].min(frames - out.len() / 2);
        i += 1;
        for k in 0..n {
            ring.push(input.get(fed + k).copied().unwrap_or(0.0))
                .unwrap();
        }
        fed += n;
        let mut buf = vec![0f32; n * 2];
        proc_.process(&mut buf, 2);
        out.extend_from_slice(&buf);
        h.poll();
    }
    (out, h)
}

fn ids_of(p: &Project) -> Vec<EffectId> {
    p.strips
        .iter()
        .flat_map(|s| s.effects.iter())
        .filter(|e| e.spec.kind == EffectKind::Recorder)
        .map(|e| e.id)
        .collect()
}

#[test]
fn live_it_records_and_touches_no_sample_serial_or_parallel_and_offline_is_real_time() {
    let p = with_recorders(&[("minutes", 1.0)]);
    let plain = without_recorders();
    let frames = 48_000;
    let sizes = [128usize, 333, 512, 96, 1024, 17];
    let (heard, h) = live(&p, &[], frames, &sizes, None, 48_000.0);
    let (bare, _) = live(&plain, &[], frames, &sizes, None, 48_000.0);
    assert_null(&bare, &heard, 0.0, "live, with recorders and without");
    for id in ids_of(&p) {
        let r = h.strip_rec(id).expect("the live engine gave it its memory");
        assert!(r.written() >= frames as u64, "{id} kept what reached it");
    }
    let (par, hp) = live(
        &p,
        &[],
        frames,
        &sizes,
        Some(cantus_engine::processor::Workers::parallel(3)),
        48_000.0,
    );
    assert_null(&heard, &par, 0.0, "parallel = serial");
    // What each recorder kept is the same in both: what reached it.
    for id in ids_of(&p) {
        let (a, b) = (h.strip_rec(id).unwrap(), hp.strip_rec(id).unwrap());
        let (wa, wb) = (a.written(), b.written());
        let n = wa.min(wb) as usize;
        let (mut xa, mut xb) = (vec![0.0; n * 2], vec![0.0; n * 2]);
        a.read(wa - n as u64, &mut xa);
        b.read(wb - n as u64, &mut xb);
        let (ma, mb) = (a.marks(), b.marks());
        // The song's frame 0 in each ring, so the two are compared where the song was.
        let start = |m: &[cantus_engine::fx::strip_rec_ring::Mark]| {
            m.iter().find(|m| m.playing).map(|m| m.frame).unwrap()
        };
        let (sa, sb) = (start(&ma), start(&mb));
        let len = (wa - sa).min(wb - sb) as usize;
        let (mut ya, mut yb) = (vec![0.0; len * 2], vec![0.0; len * 2]);
        a.read(sa, &mut ya);
        b.read(sb, &mut yb);
        assert_eq!(ya, yb, "{id}: the same frames serial and parallel");
    }
    // Offline is real time: the offline render of the same project, from the top.
    let off = render_with(&p, 256);
    let n = heard.len().min(off.len());
    assert_null(&off[..n], &heard[..n], 0.0, "offline = real time");
}

/// One track playing its mono input (monitored, on), on a strip at unity (centred, its own
/// law 0 dB), the inserts `chain`.
fn input_project(chain: Vec<EffectSlot>) -> Project {
    let mut p = Project::new("rec");
    p.tempo_bpm = 120.0;
    let mut t = p.make_track("Voice");
    let mut input = TrackInput::mono(0);
    input.monitor = MonitorMode::On;
    t.input = Some(input);
    let strip = t.strip.unwrap();
    p.tracks.push(t);
    let s = p.strip_mut(strip).unwrap();
    s.pan_law = Some(PanLaw::ZeroDb);
    s.effects = chain;
    p
}

/// Every playing frame of `ring` against `want`, by where on the song it was played.
fn on_the_clock(ring: &RecRing, want: impl Fn(usize) -> f32, len: usize, what: &str) -> usize {
    let w = ring.written();
    let from = ring.valid_from();
    let mut buf = vec![0.0; ((w - from) * 2) as usize];
    ring.read(from, &mut buf);
    let marks = ring.marks();
    let mut checked = 0;
    for f in from..w {
        let Some(s) = RecRing::secs_in(&marks, f, ring.rate()) else {
            continue;
        };
        // Heard before the song's start (a latent insert before it: the start's silence).
        if s < -0.5 / f64::from(ring.rate()) {
            continue;
        }
        let i = (s * f64::from(ring.rate())).round() as usize;
        if i >= len {
            continue;
        }
        let k = ((f - from) * 2) as usize;
        let x = want(i);
        assert_eq!(
            buf[k].to_bits(),
            x.to_bits(),
            "{what}: frame {f} (song {i})"
        );
        assert_eq!(
            buf[k + 1].to_bits(),
            x.to_bits(),
            "{what}: right, frame {f}"
        );
        checked += 1;
    }
    checked
}

#[test]
fn it_keeps_what_reached_its_slot_on_the_songs_clock_to_the_sample() {
    let x = signal(24_000, 3);
    let sizes = [480usize, 97, 1024];
    // First: the input.
    let mut p = input_project(Vec::new());
    let first = recorder(&mut p, &[]);
    let id = first.id;
    let strip = p.tracks[0].strip.unwrap();
    p.strip_mut(strip).unwrap().effects = vec![first];
    let (_, h) = live(&p, &x, 24_000, &sizes, None, 48_000.0);
    let n = on_the_clock(&h.strip_rec(id).unwrap(), |i| x[i], x.len(), "first");
    assert!(n > 23_000, "{n} frames on the clock");
    // After a polarity flip on both sides: the input through it.
    let mut p = input_project(Vec::new());
    let mut flip = p.make_effect(EffectKind::Utility);
    flip.spec.set("pol.l", 1.0).unwrap();
    flip.spec.set("pol.r", 1.0).unwrap();
    let after = recorder(&mut p, &[]);
    let id = after.id;
    p.strip_mut(strip).unwrap().effects = vec![flip, after];
    let (_, h) = live(&p, &x, 24_000, &sizes, None, 48_000.0);
    let n = on_the_clock(
        &h.strip_rec(id).unwrap(),
        |i| -x[i],
        x.len(),
        "after a flip",
    );
    assert!(n > 23_000, "{n}");
    // After a latent insert (a compressor that hears 5 ms ahead and cannot compress: a
    // delay of its latency): the frames come 240 later, and so does their place on the
    // song — each is still where it was played.
    let mut p = input_project(Vec::new());
    let mut late = p.make_effect(EffectKind::Compressor);
    late.spec.set("look", 5.0).unwrap();
    late.spec.set("ratio", 1.0).unwrap();
    let rec = recorder(&mut p, &[]);
    let id = rec.id;
    p.strip_mut(strip).unwrap().effects = vec![late, rec];
    let (_, h) = live(&p, &x, 24_000, &sizes, None, 48_000.0);
    let n = on_the_clock(&h.strip_rec(id).unwrap(), |i| x[i], x.len(), "after 5 ms");
    assert!(n > 23_000 - 240, "{n}");
}

#[test]
fn a_take_recorded_and_written_is_the_input_to_the_bit() {
    let x = signal(48_000, 9);
    let mut p = input_project(Vec::new());
    let rec = recorder(&mut p, &[]);
    let id = rec.id;
    let strip = p.tracks[0].strip.unwrap();
    p.strip_mut(strip).unwrap().effects = vec![rec];
    // Play, then record from 0.25 s to 0.75 s while the take writer follows it.
    let (mut h, mut proc_) = EngineHandle::manual(48_000.0);
    let (mut input, consumer) = rtrb::RingBuffer::<f32>::new(48_000 * 2);
    proc_.attach_input(consumer, 1);
    let snap = h.compile(&p, 1);
    h.set_snapshot(snap);
    let mut buf = vec![0f32; 480 * 2];
    for _ in 0..2 {
        for _ in 0..480 {
            input.push(0.0).unwrap();
        }
        proc_.process(&mut buf, 2);
        h.poll();
    }
    h.play();
    let ring = h.strip_rec(id).expect("its memory");
    let dir = tempfile::tempdir().unwrap();
    let mut job = None;
    for (b, chunk) in x.chunks(480).enumerate() {
        if b == 25 {
            ring.record();
        }
        if b == 75 {
            ring.stop();
        }
        for v in chunk {
            input.push(*v).unwrap();
        }
        proc_.process(&mut buf, 2);
        h.poll();
        if job.is_none() && ring.state() == RecState::Recording {
            let (from, _) = ring.take_span();
            let span = Span::Live {
                from,
                serial: ring.serial(),
            };
            job = Some(TakeJob::spawn(ring.clone(), span, dir.path().join("take.wav")).unwrap());
        }
    }
    let take = job.expect("a take began").wait().unwrap();
    assert_eq!(
        take.frames,
        50 * 480,
        "from the block it was asked at to the stop"
    );
    assert_eq!(take.lost, 0);
    let secs = ring.song_secs_at(take.from).expect("played on the song");
    let at = (secs * 48_000.0).round() as usize;
    assert_eq!(at, 25 * 480, "where on the song it began");
    let mut r = hound::WavReader::open(&take.path).unwrap();
    let s: Vec<f32> = r.samples::<f32>().map(|v| v.unwrap()).collect();
    for k in 0..take.frames as usize {
        assert_eq!(s[2 * k].to_bits(), x[at + k].to_bits(), "frame {k}");
        assert_eq!(
            s[2 * k + 1].to_bits(),
            x[at + k].to_bits(),
            "right, frame {k}"
        );
    }
}

#[test]
fn always_listening_keeps_exactly_the_last_minutes() {
    // At 8 kHz, so a minute is 480 000 frames.
    let rate = 8_000.0;
    let x = signal(560_000, 11);
    let mut p = input_project(Vec::new());
    let rec = recorder(&mut p, &[("minutes", 1.0)]);
    let id = rec.id;
    let strip = p.tracks[0].strip.unwrap();
    p.strip_mut(strip).unwrap().effects = vec![rec];
    let (_, h) = live(&p, &x, x.len(), &[4096, 1000], None, rate);
    let ring = h.strip_rec(id).unwrap();
    assert_eq!(ring.capacity(), 480_000, "a minute");
    let w = ring.written();
    assert!(w > 480_000, "it wrapped ({w})");
    assert_eq!(
        ring.valid_from(),
        w + 64 - 480_000,
        "the newest minute, and no more"
    );
    let n = on_the_clock(&ring, |i| x[i], x.len(), "the last minute");
    assert_eq!(
        n as u64,
        480_000 - 64,
        "every frame it holds is the input's"
    );
}

#[test]
fn a_render_never_gets_a_memory() {
    let p = with_recorders(&[]);
    let snap = Snapshot::compile(&p, 1);
    for s in snap.effect_slots() {
        if s.spec.kind != EffectKind::Recorder {
            continue;
        }
        let mut u = EffectUnit::new(s, 48_000.0);
        let need = u.memory_need().expect("it asks");
        let m = cantus_engine::effects::EffectMemory::build(need, 48_000.0);
        assert!(u.supply(m).is_none());
        // Answered with none, it asks no more: a render that kept answering would never
        // start (its settling loop answers every ask).
        assert!(
            u.memory_need().is_none(),
            "answered: a render records nothing and is not asked again"
        );
    }
}

#[test]
fn another_length_keeps_what_it_held() {
    let mut store = cantus_engine::fx::strip_rec_ring::RecStore::default();
    let id = EffectId(5);
    let a = store.ring(id, 10_000, 48_000);
    assert!(Arc::ptr_eq(&a, &store.ring(id, 10_000, 48_000)), "the same");
    let b = store.ring(id, 20_000, 48_000);
    assert_eq!(b.capacity(), 20_000);
    assert_eq!(b.written(), a.written());
    store.set_cap_bytes(Some(30_000 * 8));
    let c = store.ring(EffectId(6), 960_000 * 2, 48_000);
    assert_eq!(
        c.capacity(),
        960_000,
        "the short ring at least, past the cap"
    );
    store.forget();
    assert!(store.get(id).is_none());
}
