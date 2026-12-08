//! The callback histogram and the dropout detector with blame (round 20, bench;
//! `crate::profile`): the profiler changes no sample, every block is counted, and when a
//! block overruns, the node that ran long is the one named — an insert, a master insert,
//! an instrument — by its ids in the project.

mod support;
use cantus_core::*;
use cantus_dsp::nulltest::assert_null;
use cantus_engine::*;
use std::sync::Arc;
use std::time::{Duration, Instant};
use support::*;

/// An effect that does nothing to the sound and takes `spin` of wall time per call: the
/// node a dropout must be blamed on.
#[derive(Debug)]
struct Slow {
    spin: Duration,
}

impl FxUnit for Slow {
    fn configure(&mut self, _spec: &EffectSpec) {}
    fn process(&mut self, l: &mut [f32], _r: &mut [f32], _key: Option<(&[f32], &[f32])>) {
        if l.is_empty() {
            return;
        }
        let t = Instant::now();
        while t.elapsed() < self.spin {
            std::hint::spin_loop();
        }
    }
    fn reset(&mut self) {}
}

/// A processor playing `p`, with `slow` effects spinning for `spin` each, and its rings.
fn rig(p: &Project, slow: &[EffectId], spin: Duration) -> Processor {
    let snap = Snapshot::compile(p, 1);
    let (mut tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(256);
    let (tx_engine, _rx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
    let mut proc = Processor::without_midi(48_000.0, rx_engine, tx_engine);
    for slot in snap.effect_slots() {
        let unit = if slow.contains(&slot.id) {
            EffectUnit::from_fx(slot, Box::new(Slow { spin }))
        } else {
            EffectUnit::new(slot, 48_000.0)
        };
        tx.push(EngineMessage::AddEffect(Box::new(unit))).unwrap();
    }
    for unit in cantus_engine::inst::units_for(&snap, 48_000.0, |_, _| false) {
        tx.push(EngineMessage::AddInstrument(unit)).unwrap();
    }
    tx.push(EngineMessage::SetSnapshot(Arc::new(snap))).unwrap();
    tx.push(EngineMessage::Seek(Ticks::ZERO)).unwrap();
    tx.push(EngineMessage::Play).unwrap();
    // The producer must outlive the first block, which drains it.
    proc.process(&mut [0.0; 2], 2);
    drop(tx);
    proc
}

fn play(proc: &mut Processor, blocks: usize, frames: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(blocks * frames * 2);
    let mut buf = vec![0f32; frames * 2];
    for _ in 0..blocks {
        proc.process(&mut buf, 2);
        out.extend_from_slice(&buf);
    }
    out
}

/// A project with work on every kind of node: two instruments, inserts on a strip, and a
/// master chain.
fn busy() -> Project {
    let mut p = demo_project();
    add_effect(&mut p, EffectKind::Compressor);
    add_effect(&mut p, EffectKind::Space);
    let lim = p.make_effect(EffectKind::Limiter);
    p.master.effects.push(lim);
    p
}

#[test]
fn profiling_changes_no_sample() {
    let p = busy();
    let mut on = rig(&p, &[], Duration::ZERO);
    let mut off = rig(&p, &[], Duration::ZERO);
    off.set_profiling(false);
    let a = play(&mut on, 400, 128);
    let b = play(&mut off, 400, 128);
    assert_null(&a, &b, 0.0, "profiler on against off");
    assert!(a.iter().any(|x| *x != 0.0), "the project is heard");
    // And the offline render, which runs without the profiler, is the same music (the
    // rig's first block was one frame long, so `a` starts at frame 1).
    let rendered = render_with(&p, 128);
    let m = (rendered.len() - 2).min(a.len());
    assert_null(&a[..m], &rendered[2..m + 2], 0.0, "live against offline");
}

#[test]
fn every_block_is_counted_in_the_histogram() {
    let p = busy();
    let mut proc = rig(&p, &[], Duration::ZERO);
    play(&mut proc, 300, 64);
    let s = *proc.stats();
    assert_eq!(s.histogram.count(), s.blocks_processed);
    assert!(s.histogram.quantile(0.5) > 0.0);
    assert!(s.histogram.quantile(1.0) >= s.histogram.quantile(0.5));
    // Every nanosecond of the measured blocks is charged to some node, and the nodes the
    // project has are among them.
    let prof = proc.profiler();
    assert_eq!(prof.total_blocks(), s.blocks_processed);
    let nodes: Vec<_> = prof.totals().map(|(n, _)| n).collect();
    use cantus_engine::profile::Node;
    assert!(nodes.contains(&Node::Engine));
    assert!(nodes.iter().any(|n| matches!(n, Node::Track(_))));
    assert!(nodes.iter().any(|n| matches!(n, Node::Insert(_, 1))));
    assert!(nodes.iter().any(|n| matches!(n, Node::MasterInsert(0))));
}

/// Nine blocks, one at a time, each overrunning: the dropouts that blamed `culprit`, and
/// the last of them. A shared machine (GitHub's four-core runner with the pool's three
/// workers) can preempt the audio thread inside another insert now and then, and that
/// block blames it: most blocks must blame the slow one, not every one.
fn blamed(proc: &mut Processor, culprit: Culprit) -> (usize, Option<Dropout>) {
    let mut n = 0;
    let mut last = None;
    for _ in 0..9 {
        play(proc, 1, 128);
        if let Some(d) = proc.stats().last_dropout.filter(|d| d.culprit == culprit) {
            n += 1;
            last = Some(d);
        }
    }
    (n, last)
}

#[test]
fn an_overrun_is_blamed_on_the_insert_that_ran_long() {
    let mut p = busy();
    let slow = add_effect(&mut p, EffectKind::Gate);
    let strip = p.tracks[0].strip.unwrap();
    // 128 frames at 48 kHz is 2.67 ms: a 30 ms insert overruns every block — and by more
    // than a shared runner's preemption inside another insert (a Windows quantum is
    // 15.6 ms) usually costs, so a preempted neighbour seldom outlasts it (GitHub's Windows
    // runner blamed it in only 3 of 9 blocks at 4 ms, round 30).
    let mut proc = rig(&p, &[slow], Duration::from_millis(30));
    let culprit = Culprit::Insert {
        strip,
        effect: slow,
        index: 2,
    };
    let (n, d) = blamed(&mut proc, culprit);
    let s = *proc.stats();
    assert!(s.overruns >= 9, "{} overruns", s.overruns);
    assert!(n >= 6, "{n} of 9 blocks blamed the slow insert");
    let d = d.expect("a dropout blamed it");
    assert!(d.culprit_us >= 29_900.0, "{} µs", d.culprit_us);
    assert!(d.block_us >= d.culprit_us && d.block_us > d.budget_us);
    assert!((d.budget_us - 2_666.7).abs() < 1.0, "{}", d.budget_us);
    assert!(d.block < s.blocks_processed);
}

#[test]
fn an_overrun_on_the_master_is_blamed_on_the_master() {
    let mut p = busy();
    let slot = p.make_effect(EffectKind::Stereo);
    let slow = slot.id;
    p.master.effects.push(slot);
    let mut proc = rig(&p, &[slow], Duration::from_millis(4));
    let culprit = Culprit::MasterInsert {
        effect: slow,
        index: 1,
    };
    let (n, _) = blamed(&mut proc, culprit);
    assert!(n >= 6, "{n} of 9 blocks blamed the slow master insert");
}

#[test]
fn with_the_profiler_off_overruns_are_counted_but_nobody_is_blamed() {
    let mut p = busy();
    let slow = add_effect(&mut p, EffectKind::Gate);
    let mut proc = rig(&p, &[slow], Duration::from_millis(4));
    // The rig's first block ran with the profiler on; what it blamed stays as it was.
    let before = proc.stats().last_dropout;
    proc.set_profiling(false);
    play(&mut proc, 2, 128);
    let s = proc.stats();
    assert!(s.overruns >= 2);
    assert_eq!(s.last_dropout, before, "nobody new is blamed");
    assert_eq!(s.histogram.count(), s.blocks_processed);
}

/// r47:inserts - a processor playing `p` with `slow` spinning, its chains' room taken the
/// way `room` says: sent as the application's handle sends it (a message ahead of the
/// snapshot) or held here (`hold_parts_for`, an offline render's way), on `workers`.
fn rig_long(
    p: &Project,
    slow: &[EffectId],
    spin: Duration,
    workers: Workers,
    by_message: bool,
) -> Processor {
    let snap = Arc::new(Snapshot::compile(p, 1));
    let (mut tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(256);
    let (tx_engine, _rx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
    let mut proc = Processor::without_midi(48_000.0, rx_engine, tx_engine);
    proc.set_workers(workers);
    let longest = chain_room::longest(&snap);
    if by_message {
        tx.push(EngineMessage::ChainRoom(Box::new(
            chain_room::ChainRoom::new(
                chain_room::room_for(longest),
                cantus_engine::messages::MAX_STRIPS,
            ),
        )))
        .unwrap();
    } else {
        proc.hold_parts_for(&snap);
    }
    for slot in snap.effect_slots() {
        let unit = if slow.contains(&slot.id) {
            EffectUnit::from_fx(slot, Box::new(Slow { spin }))
        } else {
            EffectUnit::new(slot, 48_000.0)
        };
        tx.push(EngineMessage::AddEffect(Box::new(unit))).unwrap();
    }
    for unit in cantus_engine::inst::units_for(&snap, 48_000.0, |_, _| false) {
        tx.push(EngineMessage::AddInstrument(unit)).unwrap();
    }
    tx.push(EngineMessage::SetSnapshot(snap)).unwrap();
    tx.push(EngineMessage::Seek(Ticks::ZERO)).unwrap();
    tx.push(EngineMessage::Play).unwrap();
    proc.process(&mut [0.0; 2], 2);
    drop(tx);
    proc
}

/// r47:inserts (ADR 0181 §2) - every insert of a long chain is timed in its own place: with
/// 32 inserts on a strip and the 20th heavy, the profiler's totals and the dropout name the
/// 20th — not a tenth place holding the tail — serially with the room sent as the
/// application sends it, and on the pool with the room held here.
#[test]
fn the_twentieth_of_thirty_two_inserts_is_timed_and_blamed_at_twenty() {
    use cantus_engine::profile::Node;
    let mut p = busy();
    let strip = p.tracks[0].strip.unwrap();
    let have = p.effects_of(strip).unwrap().len();
    for _ in have..32 {
        let mut slot = p.make_effect(EffectKind::Saturator);
        slot.spec.set("drive", 0.5);
        p.effects_of_mut(strip).unwrap().push(slot);
    }
    assert_eq!(p.effects_of(strip).unwrap().len(), 32);
    let heavy = p.effects_of(strip).unwrap()[19].id;
    for (workers, by_message) in [(Workers::SERIAL, true), (Workers::parallel(2), false)] {
        let what = if by_message { "serial" } else { "pool" };
        let mut proc = rig_long(&p, &[heavy], Duration::from_millis(30), workers, by_message);
        assert_eq!(proc.chain_room(), 32, "{what}: the room");
        assert_eq!(proc.profiler().cap(), 32, "{what}: the profiler's room");
        let culprit = Culprit::Insert {
            strip,
            effect: heavy,
            index: 19,
        };
        let (n, d) = blamed(&mut proc, culprit);
        assert!(n >= 6, "{what}: {n} of 9 blocks blamed the 20th insert");
        assert!(d.expect("blamed").culprit_us >= 29_900.0, "{what}");
        // The totals: the 20th's place holds its 30 ms a block, and no place past the
        // tenth holds the tail together.
        let prof = proc.profiler();
        let at = |i: usize| {
            prof.totals()
                .filter(|(n, _)| matches!(n, Node::Insert(_, k) if *k == i))
                .map(|(_, ns)| ns)
                .sum::<u64>()
        };
        assert!(
            at(19) >= 9 * 29_900_000,
            "{what}: the 20th's total {}",
            at(19)
        );
        // A majority, as `blamed` counts blocks (RELEASING L3): a runner's preemption inside
        // one neighbour (a Windows quantum is 15.6 ms, more than a twentieth of the 20th's
        // 270 ms) may lift it once or twice, never to half the 20th's.
        let others: Vec<(usize, u64)> = (0..32).filter(|i| *i != 19).map(|i| (i, at(i))).collect();
        let loud: Vec<_> = others.iter().filter(|(_, ns)| ns * 20 >= at(19)).collect();
        assert!(
            loud.len() <= 2,
            "{what}: {} of 31 inserts over a twentieth of the 20th's {} ns: {loud:?}",
            loud.len(),
            at(19)
        );
        for (i, ns) in &others {
            assert!(
                ns * 2 < at(19),
                "{what}: insert {} took {ns} ns, the 20th {}",
                i + 1,
                at(19)
            );
        }
        assert!(
            prof.totals()
                .any(|(n, ns)| matches!(n, Node::Insert(_, 31)) && ns > 0),
            "{what}: the 32nd timed in its own place"
        );
    }
}
