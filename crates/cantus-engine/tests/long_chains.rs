//! r47:inserts — chains past FL's ten (ADR 0181). A strip and the master hold 32 inserts
//! (latent ones past the tenth among them) and render the same at every block size, in real
//! time as offline, on the pool as serially — to the bit; the inserts past the tenth are
//! heard; a chain grown past the engine's room while playing is heard from the next
//! snapshot, the room sent ahead of it by the application's handle; and a snapshot whose
//! room never came waits, the one before it playing on, and asks for it once.

mod support;
use cantus_core::*;
use cantus_engine::*;
use std::sync::Arc;
use support::*;

const SR: f64 = 48_000.0;

/// `n` inserts on `strip`'s chain: a light saturation, every fifth a limiter (latent, its
/// look-ahead), so compensation runs past the tenth place too.
fn grow(p: &mut Project, strip: StripId, n: usize) -> Vec<EffectId> {
    (0..n)
        .map(|i| {
            let mut slot = if i % 5 == 3 {
                p.make_effect(EffectKind::Limiter)
            } else {
                let mut s = p.make_effect(EffectKind::Saturator);
                s.spec.set("drive", 0.25 + (i % 4) as f32 * 0.25);
                s
            };
            slot.mix = if i % 7 == 6 { 0.5 } else { 1.0 };
            let id = slot.id;
            p.effects_of_mut(strip).unwrap().push(slot);
            id
        })
        .collect()
}

fn lead(p: &Project) -> StripId {
    p.tracks[0].strip.unwrap()
}

fn bass(p: &Project) -> StripId {
    p.tracks[1].strip.unwrap()
}

/// The demo song with 32 inserts on the lead's strip, 24 on the bass's, 12 on the master's.
fn long_song() -> Project {
    let mut p = demo_project();
    let (l, b) = (lead(&p), bass(&p));
    grow(&mut p, l, 32);
    grow(&mut p, b, 24);
    grow(&mut p, StripId::MASTER, 12);
    p
}

fn same_bits(a: &[f32], b: &[f32], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}: lengths");
    if let Some(i) = a
        .iter()
        .zip(b)
        .position(|(x, y)| x.to_bits() != y.to_bits())
    {
        panic!("{what}: sample {i} differs: {} vs {}", a[i], b[i]);
    }
    assert!(a.iter().any(|x| *x != 0.0), "{what}: silent");
}

fn differs(a: &[f32], b: &[f32]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f32::max)
}

#[test]
fn thirty_two_inserts_render_the_same_at_every_block_size() {
    let p = long_song();
    assert_eq!(p.effects_of(lead(&p)).unwrap().len(), 32);
    let at = render_with(&p, 256);
    for block in [64, 1000, 17] {
        same_bits(&render_with(&p, block), &at, &format!("block {block}"));
    }
}

#[test]
fn the_inserts_past_the_tenth_are_heard() {
    let p = long_song();
    let full = render_of(&p);
    // The chain cut back to its first ten is another sound.
    let mut ten = p.clone();
    ten.effects_of_mut(lead(&p)).unwrap().truncate(10);
    assert!(
        differs(&full, &render_of(&ten)) > 1e-3,
        "inserts 11-32 unheard"
    );
    // The thirty-second alone: loud, and bypassing it is the chain without it.
    let mut last = p.clone();
    let mut sat = last.make_effect(EffectKind::Saturator);
    sat.spec.set("drive", 18.0);
    *last.effects_of_mut(lead(&p)).unwrap().last_mut().unwrap() = sat;
    let loud = render_of(&last);
    assert!(differs(&loud, &full) > 1e-3, "the 32nd insert unheard");
    let mut off = last.clone();
    off.effects_of_mut(lead(&p)).unwrap()[31].bypass = true;
    let mut without = last.clone();
    without.effects_of_mut(lead(&p)).unwrap().pop();
    same_bits(&render_of(&off), &render_of(&without), "the 32nd bypassed");
}

/// Drive a processor through the application's handle — the room sent ahead of the
/// snapshot as the app sends it — at irregular block sizes, `frames` long.
fn real_time(p: &Project, frames: usize) -> Vec<f32> {
    let (mut h, mut proc_) = EngineHandle::manual(SR);
    let mut snap = (*h.compile(p, 1)).clone();
    snap.loop_region = None;
    h.set_snapshot(Arc::new(snap));
    h.seek(Ticks::ZERO);
    h.play();
    let sizes = [128usize, 333, 512, 96, 1024, 17];
    let mut out = Vec::with_capacity(frames * 2);
    let mut i = 0;
    while out.len() / 2 < frames {
        let n = sizes[i % sizes.len()].min(frames - out.len() / 2);
        i += 1;
        let mut buf = vec![0f32; n * 2];
        proc_.process(&mut buf, 2);
        h.poll();
        out.extend_from_slice(&buf);
    }
    assert_eq!(proc_.chain_room(), 32, "the room the handle sent");
    assert_eq!(h.chain_room_sent(), 32);
    out
}

#[test]
fn thirty_two_inserts_play_in_real_time_as_they_render() {
    let p = long_song();
    let offline = render_of(&p);
    let rt = real_time(&p, offline.len() / 2);
    same_bits(&rt, &offline, "real time vs offline");
}

/// Play `snap` on `workers` for `blocks` blocks of 256, the room held here.
fn on_workers(snap: &Arc<Snapshot>, workers: Workers, blocks: usize) -> (Vec<f32>, EngineStats) {
    let effects = snap.effect_slots().count();
    let (mut tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(64 + effects);
    let (tx_engine, mut rx) = rtrb::RingBuffer::<EngineEvent>::new(8192);
    let mut p = Processor::without_midi(SR, rx_engine, tx_engine);
    p.set_workers(workers);
    p.set_offline(true);
    p.hold_parts_for(snap);
    for slot in snap.effect_slots() {
        tx.push(EngineMessage::AddEffect(Box::new(EffectUnit::new(
            slot, SR as f32,
        ))))
        .ok();
    }
    for unit in cantus_engine::inst::units_for(snap, SR as f32, |_, _| false) {
        tx.push(EngineMessage::AddInstrument(unit)).ok();
    }
    tx.push(EngineMessage::Automation(AutomationRuntime::build(snap)))
        .ok();
    tx.push(EngineMessage::SetSnapshotPlanned(
        snap.clone(),
        cantus_engine::graph::compile(snap),
    ))
    .ok();
    p.settle();
    while let Ok(ev) = rx.pop() {
        if let EngineEvent::PdcNeed { count, delay } = ev {
            tx.push(EngineMessage::PdcLines(cantus_engine::pdc::lines_for(
                count, delay,
            )))
            .ok();
            p.settle();
        }
    }
    tx.push(EngineMessage::Seek(Ticks::ZERO)).ok();
    tx.push(EngineMessage::Play).ok();
    let mut buf = vec![0f32; 256 * 2];
    let mut out = Vec::with_capacity(256 * blocks * 2);
    for _ in 0..blocks {
        p.process(&mut buf, 2);
        out.extend_from_slice(&buf);
        while rx.pop().is_ok() {}
    }
    (out, *p.stats())
}

#[test]
fn thirty_two_inserts_on_the_pool_are_the_serial_engines() {
    let p = long_song();
    let snap = Arc::new(Snapshot::compile(&p, 1));
    let (serial, _) = on_workers(&snap, Workers::SERIAL, 500);
    for w in [1, 3] {
        let (pool, stats) = on_workers(&snap, Workers::parallel(w), 500);
        same_bits(&pool, &serial, &format!("W = {w}"));
        assert_eq!(stats.schedule_conflicts, 0);
    }
}

/// The peak of `x`.
fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |m, v| m.max(v.abs()))
}

#[test]
fn a_chain_grown_past_ten_while_playing_is_heard_from_the_next_snapshot() {
    let mut p = demo_project();
    let l = lead(&p);
    let b = bass(&p);
    p.strip_mut(b).unwrap().muted = true;
    grow(&mut p, l, 10);
    let (mut h, mut proc_) = EngineHandle::manual(SR);
    let snap = h.compile(&p, 1);
    h.set_snapshot(snap);
    h.seek(Ticks::ZERO);
    h.play();
    let mut buf = vec![0f32; 256 * 2];
    let mut before = Vec::new();
    for _ in 0..40 {
        proc_.process(&mut buf, 2);
        h.poll();
        before.extend_from_slice(&buf);
    }
    assert_eq!(proc_.chain_room(), 10, "ten needs no more room");
    // The eleventh: a limiter pushing the lead up 12 dB.
    let mut lim = p.make_effect(EffectKind::Limiter);
    lim.spec.set("gain", 12.0);
    p.effects_of_mut(l).unwrap().push(lim);
    let snap = h.compile(&p, 1);
    h.set_snapshot(snap);
    let mut after = Vec::new();
    for _ in 0..40 {
        proc_.process(&mut buf, 2);
        h.poll();
        after.extend_from_slice(&buf);
    }
    assert_eq!(h.chain_room_sent(), 16, "room for 16 went ahead of it");
    assert_eq!(proc_.chain_room(), 16);
    assert_eq!(proc_.stats().cells_waiting, 0, "nothing waits");
    // The second half of what played after the change (past the limiter's look-ahead and
    // the block it came in) is the louder chain's.
    let tail = &after[after.len() / 2..];
    assert!(
        peak(tail) > 2.0 * peak(&before[before.len() / 2..]),
        "the eleventh insert is not heard: {} vs {}",
        peak(tail),
        peak(&before)
    );
    // Back to ten: the room stays (a chain may grow again), the sound goes back.
    p.effects_of_mut(l).unwrap().pop();
    let snap = h.compile(&p, 1);
    h.set_snapshot(snap);
    for _ in 0..4 {
        proc_.process(&mut buf, 2);
        h.poll();
    }
    assert_eq!(proc_.chain_room(), 16);
}

#[test]
fn a_snapshot_whose_room_never_came_waits_and_asks_once() {
    let mut p = demo_project();
    let l = lead(&p);
    grow(&mut p, l, 4);
    let short = Arc::new(Snapshot::compile(&p, 1));
    grow(&mut p, l, 9);
    let long = Arc::new(Snapshot::compile(&p, 1));
    assert_eq!(chain_room::longest(&long), 13);
    let (mut tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(256);
    let (tx_engine, mut rx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
    let mut proc_ = Processor::without_midi(SR, rx_engine, tx_engine);
    proc_.hold_parts_for(&short);
    for slot in long.effect_slots() {
        tx.push(EngineMessage::AddEffect(Box::new(EffectUnit::new(
            slot, SR as f32,
        ))))
        .unwrap();
    }
    tx.push(EngineMessage::SetSnapshot(short.clone())).unwrap();
    tx.push(EngineMessage::Seek(Ticks::ZERO)).unwrap();
    tx.push(EngineMessage::Play).unwrap();
    let mut buf = vec![0f32; 256 * 2];
    proc_.process(&mut buf, 2);
    // The long one, its room lost on the way.
    tx.push(EngineMessage::SetSnapshot(long.clone())).unwrap();
    let mut asked = Vec::new();
    for _ in 0..8 {
        proc_.process(&mut buf, 2);
        while let Ok(ev) = rx.pop() {
            if let EngineEvent::ChainNeed { inserts } = ev {
                asked.push(inserts);
            }
        }
    }
    assert_eq!(asked, vec![13], "asked once, for its longest chain");
    assert!(proc_.stats().cells_waiting > 0, "it waits");
    assert!(peak(&buf) > 0.0, "the one before it plays on");
    assert_eq!(proc_.chain_room(), 10);
    // The room arrives: it installs, and the old room comes back to be dropped.
    tx.push(EngineMessage::ChainRoom(Box::new(
        chain_room::ChainRoom::new(chain_room::room_for(13), MAX_STRIPS),
    )))
    .unwrap();
    let mut garbage = 0;
    for _ in 0..2 {
        proc_.process(&mut buf, 2);
        while let Ok(ev) = rx.pop() {
            if let EngineEvent::GarbageChains(old) = ev {
                assert_eq!(old.cap(), 10, "the room it replaced");
                garbage += 1;
            }
        }
    }
    assert_eq!(garbage, 1);
    assert_eq!(proc_.chain_room(), 16);
    assert_eq!(proc_.stats().cells_waiting, 0, "installed");
}
