//! r47:inserts — a chain has no fixed length (ADR 0181). The model holds a strip's or the
//! master's chain past FL's ten, every insert command works at any place of a long chain
//! and undoes exactly, and only a sanity bound ([`MAX_INSERTS`], far above any chain a
//! user builds) refuses one more.

use cantus_core::*;

fn bus() -> (CommandBus, StripId) {
    let p = Project::new("long chains");
    let strip = p.strips[0].id;
    (CommandBus::new(p), strip)
}

/// `cmd`, then undo (exactly the project before) and redo (exactly the one after).
fn round_trip(bus: &mut CommandBus, cmd: Command) {
    let before = bus.project().clone();
    bus.execute(cmd.clone(), Origin::User)
        .unwrap_or_else(|e| panic!("{cmd:?}: {e}"));
    let after = bus.project().clone();
    bus.undo().expect("undo");
    assert_eq!(*bus.project(), before, "undo of {cmd:?}");
    bus.redo().expect("redo");
    assert_eq!(*bus.project(), after, "redo of {cmd:?}");
}

fn fill(bus: &mut CommandBus, strip: StripId, n: usize) -> Vec<EffectId> {
    (0..n)
        .map(|i| {
            let kind = if i % 2 == 0 {
                EffectKind::Eq
            } else {
                EffectKind::Delay
            };
            let slot = bus.new_effect(kind);
            let id = slot.id;
            let index = bus.project().effects_of(strip).unwrap().len();
            round_trip(
                bus,
                Command::InsertEffect {
                    strip,
                    index,
                    slot: Box::new(slot),
                },
            );
            id
        })
        .collect()
}

#[test]
fn the_bound_is_far_past_ten_and_never_a_taste() {
    // FL's 2026 mixer grows to 25; ours must hold more than any of them.
    const { assert!(MAX_INSERTS >= 128) };
}

#[test]
fn a_strip_and_the_master_take_thirty_two_inserts() {
    let (mut bus, strip) = bus();
    let ids = fill(&mut bus, strip, 32);
    assert_eq!(bus.project().effects_of(strip).unwrap().len(), 32);
    let order: Vec<EffectId> = bus
        .project()
        .effects_of(strip)
        .unwrap()
        .iter()
        .map(|e| e.id)
        .collect();
    assert_eq!(order, ids, "in the order they went in");
    fill(&mut bus, StripId::MASTER, 32);
    assert_eq!(bus.project().master.effects.len(), 32);
}

#[test]
fn every_command_works_past_the_tenth_place() {
    let (mut bus, strip) = bus();
    let ids = fill(&mut bus, strip, 14);
    // In at the eleventh place, in the middle of a long chain.
    let slot = bus.new_effect(EffectKind::Compressor);
    let new = slot.id;
    round_trip(
        &mut bus,
        Command::InsertEffect {
            strip,
            index: 10,
            slot: Box::new(slot),
        },
    );
    assert_eq!(bus.project().effects_of(strip).unwrap()[10].id, new);
    // Move the thirteenth to the first place and the first to the last.
    round_trip(
        &mut bus,
        Command::MoveEffect {
            strip,
            effect: ids[12],
            index: 0,
        },
    );
    let last = bus.project().effects_of(strip).unwrap().len() - 1;
    round_trip(
        &mut bus,
        Command::MoveEffect {
            strip,
            effect: ids[12],
            index: last,
        },
    );
    // Bypass and remove one past the tenth.
    round_trip(
        &mut bus,
        Command::SetEffectBypass {
            strip,
            effect: ids[13],
            bypass: true,
        },
    );
    round_trip(
        &mut bus,
        Command::RemoveEffect {
            strip,
            effect: ids[11],
        },
    );
    assert_eq!(bus.project().effects_of(strip).unwrap().len(), 14);
}

#[test]
fn only_the_sanity_bound_refuses_one_more() {
    let (mut bus, strip) = bus();
    for _ in 0..MAX_INSERTS {
        let slot = bus.new_effect(EffectKind::Eq);
        let index = bus.project().effects_of(strip).unwrap().len();
        bus.execute(
            Command::InsertEffect {
                strip,
                index,
                slot: Box::new(slot),
            },
            Origin::User,
        )
        .unwrap();
    }
    let slot = bus.new_effect(EffectKind::Eq);
    let before = bus.project().clone();
    let r = bus.execute(
        Command::InsertEffect {
            strip,
            index: 0,
            slot: Box::new(slot),
        },
        Origin::User,
    );
    assert!(matches!(r, Err(CommandError::TooManyInserts(_))), "{r:?}");
    assert_eq!(*bus.project(), before);
}
