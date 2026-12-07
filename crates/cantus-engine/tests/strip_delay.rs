//! r46:input-well — a strip's own time offset (ADR 0176 §4, schema 97), planned by delay
//! compensation:
//!
//! - 0 ms touches no sample, to the bit, and asks no latency;
//! - a later strip (+) is its own signal exactly that many frames later, at every block
//!   size, and makes nothing else wait;
//! - an earlier strip (−) is waited for: every other path is held back by as much (the plan
//!   is the same, to the bit, as the others played later by hand), and the latency a take is
//!   moved back by grows by it;
//! - offline equals real time at irregular block sizes.

mod support;
use cantus_core::*;
use cantus_dsp::nulltest::assert_null;
use cantus_engine::*;
use std::sync::Arc;
use support::*;

/// 2.5 ms at 48 kHz.
const MS: f32 = 2.5;
const FRAMES: usize = 120;

/// The lead alone on its strip (the bass muted), the lead's strip offset by `ms`.
fn lead_alone(ms: f32) -> Project {
    let mut p = demo_project();
    p.tracks[1].muted = true;
    strip_of(&mut p, 0).delay_ms = ms;
    p
}

/// Lead and bass, each strip with its own offset.
fn both(lead: f32, bass: f32) -> Project {
    let mut p = demo_project();
    strip_of(&mut p, 0).delay_ms = lead;
    strip_of(&mut p, 1).delay_ms = bass;
    p
}

fn latency_of(p: &Project) -> u64 {
    let (_, l) = play(p, 1, &[512]);
    l
}

/// Play through a processor driven by hand at `sizes` (cycled), the compensation lines
/// answered as the backend answers them, settled before the first block as a render is.
fn play(p: &Project, seconds: u32, sizes: &[usize]) -> (Vec<f32>, u64) {
    let (mut tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(64);
    let (tx_engine, mut rx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
    let mut proc = Processor::without_midi(48_000.0, rx_engine, tx_engine);
    let mut snap = Snapshot::compile(p, 1);
    snap.loop_region = None;
    for strip in &snap.strips {
        for slot in &strip.effects {
            tx.push(EngineMessage::AddEffect(Box::new(EffectUnit::new(
                slot, 48_000.0,
            ))))
            .unwrap();
        }
    }
    let snap = Arc::new(snap);
    tx.push(EngineMessage::Automation(AutomationRuntime::build(&snap)))
        .unwrap();
    tx.push(EngineMessage::SetSnapshot(snap)).unwrap();
    let answer = |rx: &mut rtrb::Consumer<EngineEvent>, tx: &mut rtrb::Producer<EngineMessage>| {
        let mut answered = false;
        while let Ok(ev) = rx.pop() {
            if let EngineEvent::PdcNeed { count, delay } = ev {
                let lines = cantus_engine::pdc::lines_for(count, delay);
                tx.push(EngineMessage::PdcLines(lines)).unwrap();
                answered = true;
            }
        }
        answered
    };
    proc.settle();
    while answer(&mut rx, &mut tx) {
        proc.settle();
    }
    tx.push(EngineMessage::Seek(Ticks::ZERO)).unwrap();
    tx.push(EngineMessage::Play).unwrap();
    let total = seconds as usize * 48_000;
    let mut out = Vec::with_capacity(total * 2);
    let mut i = 0;
    while out.len() / 2 < total {
        let n = sizes[i % sizes.len()].min(total - out.len() / 2);
        i += 1;
        let mut buf = vec![0f32; n * 2];
        proc.process(&mut buf, 2);
        out.extend_from_slice(&buf);
        answer(&mut rx, &mut tx);
    }
    (out, proc.stats().latency_samples)
}

#[test]
fn no_offset_touches_no_sample_and_asks_no_latency() {
    let plain = demo_project();
    let mut zero = demo_project();
    strip_of(&mut zero, 0).delay_ms = 0.0;
    strip_of(&mut zero, 1).delay_ms = -0.0;
    assert_null(
        &render_of(&zero),
        &render_of(&plain),
        0.0,
        "an offset of 0 changed the song",
    );
    assert_eq!(latency_of(&zero), 0);
    // Set and set back: the plan is the plan it was.
    let (a, _) = play(&plain, 2, &[128, 333, 512]);
    let (b, _) = play(&zero, 2, &[128, 333, 512]);
    assert_null(&b, &a, 0.0, "0 ms through the live engine");
}

#[test]
fn a_later_strip_is_its_own_signal_exactly_that_much_later_at_every_block_size() {
    let dry = render_with(&lead_alone(0.0), 512);
    for block in [64usize, 333, 512, 1024] {
        let late = render_with(&lead_alone(MS), block);
        let n = dry.len().min(late.len()) / 2 - FRAMES;
        assert!(
            late[..FRAMES * 2].iter().all(|x| *x == 0.0),
            "block {block}: silence before the lead"
        );
        assert_null(
            &late[FRAMES * 2..(FRAMES + n) * 2],
            &dry[..n * 2],
            0.0,
            &format!("block {block}: the lead {FRAMES} frames later"),
        );
    }
    assert_eq!(
        latency_of(&lead_alone(MS)),
        0,
        "a later strip makes nothing wait"
    );
    assert_ne!(peak_of(&dry), 0.0);
}

#[test]
fn an_earlier_strip_holds_the_others_back_by_as_much() {
    // The lead 2.5 ms earlier is the bass 2.5 ms later: the same lines, to the bit.
    let early = render_with(&both(-MS, 0.0), 333);
    let late = render_with(&both(0.0, MS), 333);
    assert_null(&early, &late, 0.0, "lead earlier = bass later");
    assert_eq!(
        latency_of(&both(-MS, 0.0)),
        FRAMES as u64,
        "every other path waits"
    );
    assert_eq!(latency_of(&both(0.0, MS)), 0);
    // A whole offset is exact in frames: 100 ms each way is 4 800 frames.
    assert_eq!(latency_of(&both(-STRIP_DELAY_MAX_MS, 0.0)), 4_800);
}

#[test]
fn offline_equals_real_time() {
    for p in [lead_alone(MS), both(-MS, 1.0), both(7.3, -12.6)] {
        let (live, _) = play(&p, 2, &[128, 333, 512, 96, 1024, 17]);
        let offline = render_with(&p, 512);
        assert_null(&live, &offline[..live.len()], 0.0, "live = offline");
    }
}

#[test]
fn an_earlier_strip_moves_a_take_back_by_as_much_a_later_one_does_not() {
    for (p, want) in [
        (both(-MS, 0.0), FRAMES as u32),
        (both(MS, 0.0), 0),
        (both(0.0, 0.0), 0),
    ] {
        let (mut h, mut proc) = EngineHandle::manual(48_000.0);
        let snap = h.compile(&p, 1);
        h.set_snapshot(snap);
        let mut out = vec![0f32; 512 * 2];
        for _ in 0..4 {
            proc.process(&mut out, 2);
            h.poll();
        }
        assert_eq!(
            h.record_latency().plugin,
            want,
            "the take's plug-in latency"
        );
    }
}

fn peak_of(v: &[f32]) -> f32 {
    v.iter().fold(0.0, |m, x| m.max(x.abs()))
}

/// r46 integration (review A6): a project with nothing latent asks no compensation lines —
/// until a strip has its own offset, which delays the other paths: the lines are asked with
/// the snapshot, not after a round trip through the UI thread (a pass started in between
/// would place its take off by the offset).
#[test]
fn an_offset_alone_asks_compensation_lines() {
    let mut p = Project::new("Audio only");
    for name in ["Vox", "Gtr"] {
        let t = p.make_track(name);
        p.tracks.push(t);
    }
    assert!(p.strips.iter().all(|s| s.effects.is_empty()));
    assert_eq!(
        pdc::lines_needed(&Snapshot::compile(&p, 1)),
        0,
        "nothing latent, no lines"
    );
    let strip = p.tracks[0].strip.expect("a strip");
    p.strip_mut(strip).unwrap().delay_ms = -20.0;
    assert!(
        pdc::lines_needed(&Snapshot::compile(&p, 2)) > 0,
        "an earlier strip makes the others wait: lines asked"
    );
}
