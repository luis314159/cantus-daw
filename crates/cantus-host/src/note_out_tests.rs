//! What plug-ins send out as notes, from the bytes each format publishes to what the engine
//! hears (ADR 0191).

use super::*;
use crate::backend::ParamOut;

fn at(offset: u32, note_id: i32, channel: u8, key: u8, kind: NoteKind) -> NoteEvent {
    NoteEvent {
        offset,
        note_id,
        channel,
        key,
        kind,
    }
}

const ON: NoteKind = NoteKind::On { velocity: 0.5 };
const OFF: NoteKind = NoteKind::Off { velocity: 0.0 };

/// `(offset, on, key, id)` of every note in `outs`.
fn notes(outs: &[NoteOut]) -> Vec<(u32, bool, u8, u64)> {
    outs.iter()
        .filter_map(|o| match *o {
            NoteOut::Note {
                offset,
                on,
                key,
                id,
                ..
            } => Some((offset, on, key, id)),
            _ => None,
        })
        .collect()
}

fn listened() -> NotesOut {
    let mut n = NotesOut::new();
    n.want(true);
    n
}

#[test]
fn an_end_finds_its_note_by_its_id_or_by_its_key() {
    let mut o = listened();
    o.take(
        &[
            at(0, 7, 0, 60, ON),
            at(0, -1, 1, 60, ON),
            // By the id alone (CLAP lets the rest be "any"), then by channel and key.
            at(5, 7, 0, 0, OFF),
            at(6, -1, 1, 60, OFF),
            // An end of nothing.
            at(7, -1, 1, 60, OFF),
        ],
        64,
    );
    assert_eq!(
        notes(o.outs()),
        [
            (0, true, 60, 1),
            (0, true, 60, 2),
            (5, false, 60, 1),
            (6, false, 60, 2)
        ]
    );
}

#[test]
fn a_note_started_twice_is_ended_first_and_all_notes_off_ends_its_channel() {
    let mut o = listened();
    o.take(
        &[
            at(0, -1, 0, 60, ON),
            at(9, -1, 0, 60, ON),
            at(9, -1, 3, 64, ON),
        ],
        64,
    );
    assert_eq!(
        notes(o.outs()),
        [
            (0, true, 60, 1),
            (9, false, 60, 1),
            (9, true, 60, 2),
            (9, true, 64, 3)
        ]
    );
    o.clear();
    // MIDI 1.0's "all notes off" (CC 123) on channel 1, past the block's end.
    let all = midi_note(99, [0xB0, 123, 0]).unwrap();
    o.take(&[all], 64);
    assert_eq!(notes(o.outs()), [(63, false, 60, 2)]);
}

#[test]
fn nobody_listening_nothing_is_kept_and_nothing_hangs_later() {
    let mut o = NotesOut::new();
    o.take(&[at(0, -1, 0, 60, ON)], 64);
    assert!(o.outs().is_empty());
    o.want(true);
    // The end of a note nobody heard start.
    o.take(&[at(0, -1, 0, 60, OFF)], 64);
    assert!(o.outs().is_empty());
}

#[test]
fn a_whole_blocks_worst_case_fits() {
    let mut o = listened();
    let capacity = o.outs.capacity();
    let mut out = ParamOut::new();
    for i in 0..ParamOut::NOTES as u32 * 2 {
        out.push_note(at(i, -1, (i / 128 % 16) as u8, (i % 128) as u8, ON));
    }
    o.take(out.notes(), 4096);
    o.clear();
    // Every one started again, then all let go.
    o.take(out.notes(), 4096);
    out.clear();
    out.push_notes_off();
    o.take(out.notes(), 4096);
    assert_eq!(o.outs.capacity(), capacity, "never grows");
    assert!(o.sounding.is_empty());
    let (on, off) = notes(o.outs()).iter().fold(
        (0, 0),
        |(a, b), n| if n.1 { (a + 1, b) } else { (a, b + 1) },
    );
    assert_eq!(
        off,
        2 * on,
        "each ended before it started again, and at the end"
    );
}

#[test]
fn notes_are_kept_in_time_order_with_places_for_the_ends() {
    let mut out = ParamOut::new();
    out.push_note(at(9, -1, 0, 60, ON));
    out.push_note(at(3, -1, 0, 61, ON));
    out.push_note(at(9, -1, 0, 60, OFF));
    let order: Vec<(u32, u8)> = out.notes().iter().map(|n| (n.offset, n.key)).collect();
    assert_eq!(order, [(3, 61), (9, 60), (9, 60)]);
    assert_eq!(out.notes()[2].kind, OFF, "after its start");
    for _ in 0..ParamOut::NOTES {
        out.push_note(at(10, -1, 0, 62, ON));
    }
    let before = out.notes().len();
    out.push_note(at(11, -1, 0, 62, OFF));
    assert_eq!(out.notes().len(), before + 1);
}

#[test]
fn midi_bytes_say_what_midi_1_0_says() {
    let kind = |b| midi_note(0, b).map(|n| (n.channel, n.key, n.kind));
    assert_eq!(
        kind([0x92, 60, 127]),
        Some((2, 60, NoteKind::On { velocity: 1.0 }))
    );
    // A note-on of velocity 0 is a note-off.
    assert_eq!(kind([0x90, 60, 0]), Some((0, 60, OFF)));
    assert_eq!(kind([0x80, 60, 0]), Some((0, 60, OFF)));
    assert_eq!(kind([0xF8, 0, 0]), None, "the clock is no note");

    let mut o = listened();
    let msgs = [[0xE0, 0x00, 0x40], [0xE0, 0x7F, 0x7F], [0xB0, 64, 127]];
    for m in msgs {
        o.take(&[midi_note(0, m).unwrap()], 64);
    }
    let values: Vec<(Controller, f32)> = o
        .outs()
        .iter()
        .filter_map(|o| match *o {
            NoteOut::Control {
                controller, value, ..
            } => Some((controller, value)),
            _ => None,
        })
        .collect();
    assert_eq!(
        values[0],
        (Controller::PitchBend, 0.0),
        "0x2000 is the centre"
    );
    assert_eq!(values[1].0, Controller::PitchBend);
    assert!((values[1].1 - 2.0).abs() < 1e-3, "up: two semitones");
    assert_eq!(values[2], (Controller::Sustain, 1.0));
}

#[test]
fn an_expression_reaches_its_note_in_the_engines_units() {
    let mut o = listened();
    let x = |expression, value| NoteKind::Expression { expression, value };
    o.take(
        &[
            at(0, 4, 0, 60, ON),
            at(1, 4, 0, 0, x(NoteExpression::Tuning, -1.5)),
            at(2, 4, 0, 0, x(NoteExpression::Pan, 0.0)),
            at(3, 4, 0, 0, x(NoteExpression::Pan, f64::NAN)),
            at(3, 9, 5, 0, x(NoteExpression::Tuning, 1.0)),
        ],
        64,
    );
    let got: Vec<NoteOut> = o.outs()[1..].to_vec();
    assert_eq!(
        got,
        [
            NoteOut::Expression {
                offset: 1,
                id: 1,
                expression: Expr::Tuning,
                value: -1.5
            },
            NoteOut::Expression {
                offset: 2,
                id: 1,
                expression: Expr::Pan,
                value: -1.0
            }
        ]
    );
}
