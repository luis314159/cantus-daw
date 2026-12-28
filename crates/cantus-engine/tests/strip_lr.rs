//! Each strip's meter, left and right apart (round 51, `Meters::strip_lr`): the strip's one
//! peak (`Meters::strips`) reads exactly as before — the larger of its two sides, to the bit,
//! the same running max over both sides it always was — and a strip panned hard left reads
//! on the left only.

mod support;
use cantus_core::*;
use cantus_engine::*;
use std::sync::Arc;
use support::*;

/// Play `p` for `blocks` blocks of 512 frames; each block's meters.
fn play(p: &Project, blocks: usize) -> Vec<Meters> {
    let (mut tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(64);
    let (tx_engine, mut rx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
    let mut proc = Processor::without_midi(48_000.0, rx_engine, tx_engine);
    tx.push(EngineMessage::SetSnapshot(Arc::new(Snapshot::compile(
        p, 1,
    ))))
    .unwrap();
    tx.push(EngineMessage::Play).unwrap();
    let mut out = Vec::with_capacity(blocks);
    let mut buf = vec![0f32; 512 * 2];
    for _ in 0..blocks {
        proc.process(&mut buf, 2);
        while rx.pop().is_ok() {}
        out.push(proc.meters().clone());
    }
    out
}

/// The null test: in every block, every strip's one peak is the larger of its two sides, to
/// the bit — what the desk and the inspector read is what they read before.
#[test]
fn a_strips_one_peak_is_the_larger_of_its_sides_to_the_bit() {
    let p = demo_project();
    let mut heard = 0;
    for m in play(&p, 120) {
        for si in 0..m.strip_count {
            let [l, r] = m.strip_lr[si];
            assert_eq!(
                m.strips[si].to_bits(),
                l.max(r).to_bits(),
                "strip {si}: {} vs {l} / {r}",
                m.strips[si]
            );
            if m.strips[si] > 0.0 {
                heard += 1;
            }
        }
    }
    assert!(heard > 50, "the strips sounded ({heard} readings)");
}

/// A strip panned hard left: its left side carries the sound, its right reads nothing.
#[test]
fn a_strip_panned_hard_left_reads_on_the_left_only() {
    let mut p = demo_project();
    strip_of(&mut p, 0).pan = -1.0;
    let lead = p.tracks[0].strip.unwrap();
    let si = p.strips.iter().position(|s| s.id == lead).unwrap();
    let (mut left, mut right) = (0f32, 0f32);
    for m in play(&p, 120) {
        left = left.max(m.strip_lr[si][0]);
        right = right.max(m.strip_lr[si][1]);
    }
    assert!(left > 0.01, "the left side carries the lead: {left}");
    assert_eq!(right, 0.0, "the right side reads nothing");
}
