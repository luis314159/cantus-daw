//! The notes a hosted plug-in sends out — an arpeggiator's, a sequencer's, a chord
//! generator's — on their way to the tracks that take them (ADR 0191).
//!
//! Each format's own events become the host's [`NoteEvent`]s where they are read
//! (`clap/events.rs`, `vst3/audio_thread.rs`; a MIDI message by [`midi_note`] here), and
//! [`NotesOut`] makes of them what the engine hears: every note with an id of its own that
//! pairs its end with its start, whatever the plug-in said — an id, a channel and a key, or
//! only that everything is let go. A note started again while it sounds is ended first, an
//! end of nothing is not passed on: a follower is never left holding a note.
//!
//! On the audio thread: fixed memory, nothing allocated (ADR 0005).

use crate::backend::{NoteEvent, NoteExpression, NoteKind};
use cantus_engine::inst::{Controller, NoteExpression as Expr, NoteOut};

/// Notes a plug-in may hold out at once, over every channel.
const SOUNDING: usize = 256;
/// What one segment hands the engine: a start may first end a note, and an "all notes off"
/// end everything that sounds.
const OUTS: usize = 2 * crate::backend::ParamOut::NOTES + SOUNDING;

/// A MIDI 1.0 channel message a plug-in sent, as the host's note: `None` for what is not one.
/// A note-on with velocity 0 is an end (MIDI 1.0, "Note On").
pub(crate) fn midi_note(offset: u32, [status, data1, data2]: [u8; 3]) -> Option<NoteEvent> {
    let (a, b) = (data1 & 127, data2 & 127);
    let unit = |v: u8| f32::from(v) / 127.0;
    let kind = match status & 0xF0 {
        0x90 if b > 0 => NoteKind::On { velocity: unit(b) },
        0x80 | 0x90 => NoteKind::Off { velocity: unit(b) },
        0xA0 => NoteKind::Expression {
            expression: NoteExpression::Pressure,
            value: f64::from(unit(b)),
        },
        0xB0 | 0xC0 | 0xD0 | 0xE0 => NoteKind::Midi {
            status: status & 0xF0,
            data1: a,
            data2: b,
        },
        _ => return None,
    };
    let key = if status & 0xF0 < 0xB0 { a } else { 0 };
    Some(NoteEvent {
        offset,
        note_id: -1,
        channel: status & 15,
        key,
        kind,
    })
}

#[derive(Copy, Clone, Debug)]
struct Sounding {
    note_id: i32,
    channel: u8,
    key: u8,
    id: u64,
}

/// See the module's docs.
#[derive(Debug)]
pub(crate) struct NotesOut {
    wanted: bool,
    sounding: Vec<Sounding>,
    outs: Vec<NoteOut>,
    /// Counts the notes: an id is never used twice.
    next: u64,
}

impl NotesOut {
    /// Main thread: allocates.
    pub fn new() -> Self {
        NotesOut {
            wanted: false,
            sounding: Vec::with_capacity(SOUNDING),
            outs: Vec::with_capacity(OUTS),
            next: 1,
        }
    }

    /// Whether a track takes them. What sounded when nobody listened is nobody's.
    pub fn want(&mut self, on: bool) {
        if self.wanted != on {
            self.wanted = on;
            self.sounding.clear();
            self.outs.clear();
        }
    }

    pub fn outs(&self) -> &[NoteOut] {
        &self.outs
    }

    pub fn clear(&mut self) {
        self.outs.clear();
    }

    /// What the plug-in sent out of a call of `frames`.
    pub fn take(&mut self, notes: &[NoteEvent], frames: usize) {
        if !self.wanted {
            return;
        }
        let last = frames.saturating_sub(1) as u32;
        for n in notes {
            let offset = n.offset.min(last);
            let (channel, key) = (n.channel & 15, n.key & 127);
            match n.kind {
                NoteKind::On { velocity } => {
                    if let Some(i) = self.held(-1, channel, key) {
                        self.end(i, offset, 0);
                    }
                    let Some(velocity) = seven(velocity).filter(|v| *v > 0) else {
                        continue;
                    };
                    if self.sounding.len() == SOUNDING || self.outs.len() == OUTS {
                        continue;
                    }
                    let id = self.next;
                    self.next += 1;
                    self.sounding.push(Sounding {
                        note_id: n.note_id,
                        channel,
                        key,
                        id,
                    });
                    self.push(NoteOut::Note {
                        offset,
                        on: true,
                        key,
                        velocity,
                        release: 0,
                        id,
                    });
                }
                NoteKind::Off { velocity } => {
                    if let Some(i) = self.held(n.note_id, channel, key) {
                        self.end(i, offset, seven(velocity).unwrap_or(0));
                    }
                }
                NoteKind::Choke => {
                    if let Some(i) = self.held(n.note_id, channel, key) {
                        self.end(i, offset, 0);
                    }
                }
                NoteKind::Expression { expression, value } if value.is_finite() => {
                    if let Some(i) = self.held(n.note_id, channel, key) {
                        let (expression, value) = engine_expression(expression, value as f32);
                        self.push(NoteOut::Expression {
                            offset,
                            id: self.sounding[i].id,
                            expression,
                            value,
                        });
                    }
                }
                NoteKind::Expression { .. } => {}
                NoteKind::Midi {
                    status,
                    data1,
                    data2,
                } => self.midi(offset, channel, [status & 0xF0, data1 & 127, data2 & 127]),
            }
        }
    }

    fn midi(&mut self, offset: u32, channel: u8, [status, data1, data2]: [u8; 3]) {
        let unit = |v: u8| f32::from(v) / 127.0;
        let (controller, value) = match (status, data1) {
            // All sound off, all notes off, and the mode changes that imply it.
            (0xB0, 120 | 123..=127) => {
                let mut i = 0;
                while i < self.sounding.len() {
                    if self.sounding[i].channel == channel {
                        self.end(i, offset, 0);
                    } else {
                        i += 1;
                    }
                }
                return;
            }
            (0xB0, 121 | 122) => return,
            (0xB0, 1) => (Controller::ModWheel, unit(data2)),
            (0xB0, 11) => (Controller::Expression, unit(data2)),
            (0xB0, 64) => (Controller::Sustain, unit(data2)),
            (0xB0, n) => (Controller::Cc(n), unit(data2)),
            (0xD0, v) => (Controller::Pressure, unit(v)),
            (0xE0, lsb) => {
                // As the engine's own input scales plain MIDI: two semitones each way.
                let raw = f32::from(u16::from(data2) << 7 | u16::from(lsb));
                (Controller::PitchBend, (raw - 8192.0) / 8192.0 * 2.0)
            }
            _ => return,
        };
        self.push(NoteOut::Control {
            offset,
            controller,
            value,
        });
    }

    /// The sounding note meant: by its id where the plug-in gives one, else by its channel
    /// and key.
    fn held(&self, note_id: i32, channel: u8, key: u8) -> Option<usize> {
        let by_id = |s: &Sounding| note_id >= 0 && s.note_id == note_id;
        self.sounding.iter().position(by_id).or_else(|| {
            self.sounding
                .iter()
                .position(|s| s.channel == channel && s.key == key)
        })
    }

    fn end(&mut self, i: usize, offset: u32, release: u8) {
        let s = self.sounding.swap_remove(i);
        self.push(NoteOut::Note {
            offset,
            on: false,
            key: s.key,
            velocity: 0,
            release,
            id: s.id,
        });
    }

    fn push(&mut self, o: NoteOut) {
        // `OUTS` has room for the most a block's events make: nothing is lost here.
        if self.outs.len() < self.outs.capacity() {
            self.outs.push(o);
        }
    }
}

/// 0…1 as MIDI's seven bits; `None` for what is no number.
fn seven(v: f32) -> Option<u8> {
    v.is_finite()
        .then(|| (v.clamp(0.0, 1.0) * 127.0).round() as u8)
        // A start however soft is a start.
        .map(|b| if v > 0.0 { b.max(1) } else { b })
}

fn engine_expression(e: NoteExpression, v: f32) -> (Expr, f32) {
    match e {
        NoteExpression::Tuning => (Expr::Tuning, v),
        NoteExpression::Pressure => (Expr::Pressure, v),
        NoteExpression::Brightness => (Expr::Brightness, v),
        // Both standards' pan is 0…1, the engine's −1…1.
        NoteExpression::Pan => (Expr::Pan, v * 2.0 - 1.0),
        NoteExpression::Volume => (Expr::Volume, v),
        NoteExpression::Vibrato => (Expr::Vibrato, v),
        NoteExpression::Expression => (Expr::Expression, v),
    }
}

#[cfg(test)]
#[path = "note_out_tests.rs"]
mod tests;
