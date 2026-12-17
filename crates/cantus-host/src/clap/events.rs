//! CLAP event lists: what the host sends into a `process` (or `flush`) call, and what the
//! plug-in sends back. Both are fixed-capacity and filled without allocating, so they work
//! on the audio thread (ADR 0005).

use super::instance::NoteDialects;
use crate::backend::{NoteEvent, NoteExpression, NoteKind, ParamChange, ParamEvent, ParamOut};
use clap_sys::events::{
    clap_event_header, clap_event_midi, clap_event_note, clap_event_note_expression,
    clap_event_param_gesture, clap_event_param_value, clap_input_events, clap_note_expression,
    clap_output_events, CLAP_CORE_EVENT_SPACE_ID, CLAP_EVENT_MIDI, CLAP_EVENT_NOTE_CHOKE,
    CLAP_EVENT_NOTE_EXPRESSION, CLAP_EVENT_NOTE_OFF, CLAP_EVENT_NOTE_ON,
    CLAP_EVENT_PARAM_GESTURE_BEGIN, CLAP_EVENT_PARAM_GESTURE_END, CLAP_EVENT_PARAM_VALUE,
    CLAP_NOTE_EXPRESSION_BRIGHTNESS, CLAP_NOTE_EXPRESSION_EXPRESSION, CLAP_NOTE_EXPRESSION_PAN,
    CLAP_NOTE_EXPRESSION_PRESSURE, CLAP_NOTE_EXPRESSION_TUNING, CLAP_NOTE_EXPRESSION_VIBRATO,
    CLAP_NOTE_EXPRESSION_VOLUME,
};
use std::ffi::c_void;

/// One input event of any kind the host sends, in the space the largest needs.
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) union InEvent {
    header: clap_event_header,
    param: clap_event_param_value,
    note: clap_event_note,
    expression: clap_event_note_expression,
    midi: clap_event_midi,
}

/// The events of one call, in time order.
pub(crate) struct InEvents {
    events: Vec<InEvent>,
    len: usize,
    list: clap_input_events,
    /// Events that found the list full, since the owner last took them.
    pub lost: u64,
}

// `list.ctx` points at the struct itself (boxed, never moved), and the events hold no
// pointers the host keeps: the list moves between threads with its owner.
unsafe impl Send for InEvents {}

/// How many events one call can carry; the rest of a block's events are dropped (and the
/// host sends at most one per parameter and a few notes, far below this).
/// Room for a full pass of automation (ADR 0057: a value per 16 samples, for several
/// parameters) and the notes beside it.
pub(crate) const IN_CAPACITY: usize = cantus_engine::modulator::HOSTED_QUEUE + 1024;

fn header(size: usize, time: u32, type_: u16) -> clap_event_header {
    clap_event_header {
        size: size as u32,
        time,
        space_id: CLAP_CORE_EVENT_SPACE_ID,
        type_,
        flags: 0,
    }
}

impl InEvents {
    pub fn new() -> Box<InEvents> {
        // SAFETY: an all-zero header is a valid (if meaningless) event; it is never read
        // before being written.
        let blank: InEvent = unsafe { std::mem::zeroed() };
        let mut list = Box::new(InEvents {
            events: vec![blank; IN_CAPACITY],
            len: 0,
            list: clap_input_events {
                ctx: std::ptr::null_mut(),
                size: Some(in_size),
                get: Some(in_get),
            },
            lost: 0,
        });
        let ptr: *mut InEvents = &mut *list;
        list.list.ctx = ptr.cast();
        list
    }

    pub fn raw(&self) -> *const clap_input_events {
        &self.list
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    fn push(&mut self, e: InEvent) {
        if self.len < self.events.len() {
            self.events[self.len] = e;
            self.len += 1;
        } else {
            self.lost += 1;
        }
    }

    /// Fill with `params` and `notes`, each sorted by offset, merged into one time order.
    /// A parameter's offset is counted from `base` (the piece of a longer block this call
    /// is); offsets at or past `frames` are moved to the last frame.
    pub fn fill(
        &mut self,
        params: &[ParamChange],
        notes: &[NoteEvent],
        frames: u32,
        dialects: NoteDialects,
        base: u32,
    ) {
        self.clear();
        let last = frames.saturating_sub(1);
        let (mut i, mut j) = (0, 0);
        while i < params.len() || j < notes.len() {
            let take_param = j >= notes.len()
                || (i < params.len() && params[i].offset.saturating_sub(base) <= notes[j].offset);
            if take_param {
                let p = params[i];
                i += 1;
                self.push(InEvent {
                    param: clap_event_param_value {
                        header: header(
                            size_of::<clap_event_param_value>(),
                            p.offset.saturating_sub(base).min(last),
                            CLAP_EVENT_PARAM_VALUE,
                        ),
                        param_id: p.id,
                        cookie: std::ptr::null_mut(),
                        note_id: -1,
                        port_index: -1,
                        channel: -1,
                        key: -1,
                        value: p.value,
                    },
                });
            } else {
                let n = notes[j];
                j += 1;
                if let Some(e) = note_event(&n, n.offset.min(last), dialects) {
                    self.push(e);
                }
            }
        }
    }
}

fn midi(time: u32, status: u8, data1: u8, data2: u8) -> InEvent {
    InEvent {
        midi: clap_event_midi {
            header: header(size_of::<clap_event_midi>(), time, CLAP_EVENT_MIDI),
            port_index: 0,
            data: [status, data1 & 127, data2 & 127],
        },
    }
}

/// A contract note as a CLAP event in the dialect the plug-in's note port speaks; `None`
/// for what that dialect cannot say.
fn note_event(n: &NoteEvent, time: u32, dialects: NoteDialects) -> Option<InEvent> {
    let channel = n.channel & 15;
    if let NoteKind::Midi {
        status,
        data1,
        data2,
    } = n.kind
    {
        let status = (status & 0xF0) | channel;
        if dialects.midi {
            return Some(midi(time, status, data1, data2));
        }
        // No MIDI: a pitch bend can still travel as tuning on every note of the channel.
        if status & 0xF0 == 0xE0 {
            let raw = (i32::from(data2 & 127) << 7 | i32::from(data1 & 127)) - 8192;
            return Some(InEvent {
                expression: clap_event_note_expression {
                    header: header(
                        size_of::<clap_event_note_expression>(),
                        time,
                        CLAP_EVENT_NOTE_EXPRESSION,
                    ),
                    expression_id: CLAP_NOTE_EXPRESSION_TUNING,
                    note_id: -1,
                    port_index: 0,
                    channel: i16::from(channel),
                    key: -1,
                    value: f64::from(raw) / 8192.0 * 2.0,
                },
            });
        }
        return None;
    }
    if dialects.notes_as_midi() {
        let velocity = |v: f32| (v * 127.0).round().clamp(0.0, 127.0) as u8;
        return match n.kind {
            NoteKind::On { velocity: v } => {
                Some(midi(time, 0x90 | channel, n.key, velocity(v).max(1)))
            }
            NoteKind::Off { velocity: v } => Some(midi(time, 0x80 | channel, n.key, velocity(v))),
            NoteKind::Choke => Some(midi(time, 0x80 | channel, n.key, 0)),
            NoteKind::Expression {
                expression: NoteExpression::Pressure,
                value,
            } => Some(midi(
                time,
                0xA0 | channel,
                n.key,
                velocity(value.clamp(0.0, 1.0) as f32),
            )),
            _ => None,
        };
    }
    note_event_clap(n, time)
}

fn note_event_clap(n: &NoteEvent, time: u32) -> Option<InEvent> {
    let note = |type_, velocity: f64| InEvent {
        note: clap_event_note {
            header: header(size_of::<clap_event_note>(), time, type_),
            note_id: n.note_id,
            port_index: 0,
            channel: i16::from(n.channel),
            key: i16::from(n.key),
            velocity,
        },
    };
    Some(match n.kind {
        NoteKind::On { velocity } => note(CLAP_EVENT_NOTE_ON, f64::from(velocity)),
        NoteKind::Off { velocity } => note(CLAP_EVENT_NOTE_OFF, f64::from(velocity)),
        NoteKind::Choke => note(CLAP_EVENT_NOTE_CHOKE, 0.0),
        NoteKind::Expression { expression, value } => InEvent {
            expression: clap_event_note_expression {
                header: header(
                    size_of::<clap_event_note_expression>(),
                    time,
                    CLAP_EVENT_NOTE_EXPRESSION,
                ),
                expression_id: match expression {
                    NoteExpression::Tuning => CLAP_NOTE_EXPRESSION_TUNING,
                    NoteExpression::Pressure => CLAP_NOTE_EXPRESSION_PRESSURE,
                    NoteExpression::Brightness => CLAP_NOTE_EXPRESSION_BRIGHTNESS,
                    NoteExpression::Pan => CLAP_NOTE_EXPRESSION_PAN,
                    NoteExpression::Volume => CLAP_NOTE_EXPRESSION_VOLUME,
                    NoteExpression::Vibrato => CLAP_NOTE_EXPRESSION_VIBRATO,
                    NoteExpression::Expression => CLAP_NOTE_EXPRESSION_EXPRESSION,
                },
                note_id: n.note_id,
                port_index: 0,
                channel: i16::from(n.channel),
                key: i16::from(n.key),
                value,
            },
        },
        NoteKind::Midi { .. } => return None,
    })
}

unsafe extern "C" fn in_size(list: *const clap_input_events) -> u32 {
    let events = &*((*list).ctx as *const InEvents);
    events.len as u32
}

unsafe extern "C" fn in_get(
    list: *const clap_input_events,
    index: u32,
) -> *const clap_event_header {
    let events = &*((*list).ctx as *const InEvents);
    match events.events.get(index as usize) {
        Some(e) if (index as usize) < events.len => &e.header,
        _ => std::ptr::null(),
    }
}

/// The output list of one call: parameter gestures and values go into the [`ParamOut`]
/// given to [`OutEvents::bind`]; everything else the plug-in says is ignored.
pub(crate) struct OutEvents {
    list: clap_output_events,
    target: *mut ParamOut,
}

// `target` is set only for the length of one call, on the calling thread; `list.ctx`
// points at the struct itself.
unsafe impl Send for OutEvents {}

impl OutEvents {
    pub fn new() -> Box<OutEvents> {
        let mut list = Box::new(OutEvents {
            list: clap_output_events {
                ctx: std::ptr::null_mut(),
                try_push: Some(out_try_push),
            },
            target: std::ptr::null_mut(),
        });
        let ptr: *mut OutEvents = &mut *list;
        list.list.ctx = ptr.cast::<c_void>();
        list
    }

    /// Point the list at `out` for one call; [`Self::unbind`] after it.
    pub fn bind(&mut self, out: &mut ParamOut) {
        self.target = out;
    }

    pub fn unbind(&mut self) {
        self.target = std::ptr::null_mut();
    }

    pub fn raw(&self) -> *const clap_output_events {
        &self.list
    }
}

/// The expression a CLAP id names (the reverse of what `InEvents` sends).
fn expression_of(id: clap_note_expression) -> Option<NoteExpression> {
    Some(match id {
        CLAP_NOTE_EXPRESSION_TUNING => NoteExpression::Tuning,
        CLAP_NOTE_EXPRESSION_PRESSURE => NoteExpression::Pressure,
        CLAP_NOTE_EXPRESSION_BRIGHTNESS => NoteExpression::Brightness,
        CLAP_NOTE_EXPRESSION_PAN => NoteExpression::Pan,
        CLAP_NOTE_EXPRESSION_VOLUME => NoteExpression::Volume,
        CLAP_NOTE_EXPRESSION_VIBRATO => NoteExpression::Vibrato,
        CLAP_NOTE_EXPRESSION_EXPRESSION => NoteExpression::Expression,
        _ => return None,
    })
}

/// A note the plug-in sent out. In CLAP −1 stands for "any": an end may name its note by the
/// id alone, by a key on every channel, or mean all the notes there are.
fn note_out(
    out: &mut ParamOut,
    offset: u32,
    (note_id, channel, key): (i32, i16, i16),
    kind: NoteKind,
) {
    if channel > 15 || key > 127 {
        return;
    }
    let channels = if channel < 0 {
        0..=15u8
    } else {
        channel as u8..=channel as u8
    };
    let one = |channel: u8, key: u8, kind| NoteEvent {
        offset,
        note_id,
        channel,
        key,
        kind,
    };
    match kind {
        // A start names its key; with no channel said, the first.
        NoteKind::On { .. } => {
            if key >= 0 {
                out.push_note(one(*channels.start(), key as u8, kind));
            }
        }
        // By its id, whatever else is said.
        _ if note_id >= 0 => {
            out.push_note(one(*channels.start(), key.max(0) as u8, kind));
        }
        _ if key >= 0 => {
            for c in channels {
                out.push_note(one(c, key as u8, kind));
            }
        }
        NoteKind::Off { .. } | NoteKind::Choke => {
            for c in channels {
                let all = NoteKind::Midi {
                    status: 0xB0,
                    data1: 123,
                    data2: 0,
                };
                out.push_note(one(c, 0, all));
            }
        }
        _ => {}
    }
}

unsafe extern "C" fn out_try_push(
    list: *const clap_output_events,
    event: *const clap_event_header,
) -> bool {
    if list.is_null() || event.is_null() {
        return false;
    }
    let me = &*((*list).ctx as *const OutEvents);
    let Some(out) = me.target.as_mut() else {
        return false;
    };
    let h = &*event;
    if h.space_id != CLAP_CORE_EVENT_SPACE_ID {
        return true; // not ours to understand; accepted and ignored
    }
    match h.type_ {
        // r50:notes — the notes it makes, of its first note port (ADR 0191). `NOTE_END`
        // tells the host that a voice of a note the host sent is over: it is no note-off.
        CLAP_EVENT_NOTE_ON | CLAP_EVENT_NOTE_OFF | CLAP_EVENT_NOTE_CHOKE
            if h.size as usize >= size_of::<clap_event_note>() =>
        {
            let e = &*(event as *const clap_event_note);
            if e.port_index <= 0 {
                let velocity = e.velocity as f32;
                let kind = match h.type_ {
                    CLAP_EVENT_NOTE_ON => NoteKind::On { velocity },
                    CLAP_EVENT_NOTE_OFF => NoteKind::Off { velocity },
                    _ => NoteKind::Choke,
                };
                note_out(out, h.time, (e.note_id, e.channel, e.key), kind);
            }
        }
        CLAP_EVENT_NOTE_EXPRESSION
            if h.size as usize >= size_of::<clap_event_note_expression>() =>
        {
            let e = &*(event as *const clap_event_note_expression);
            if let (true, Some(expression)) = (e.port_index <= 0, expression_of(e.expression_id)) {
                let value = e.value;
                let kind = NoteKind::Expression { expression, value };
                note_out(out, h.time, (e.note_id, e.channel, e.key), kind);
            }
        }
        CLAP_EVENT_MIDI if h.size as usize >= size_of::<clap_event_midi>() => {
            let e = &*(event as *const clap_event_midi);
            if e.port_index == 0 {
                if let Some(n) = crate::note_out::midi_note(h.time, e.data) {
                    out.push_note(n);
                }
            }
        }
        CLAP_EVENT_PARAM_VALUE if h.size as usize >= size_of::<clap_event_param_value>() => {
            let e = &*(event as *const clap_event_param_value);
            out.push(ParamEvent::Value(e.param_id, e.value));
        }
        CLAP_EVENT_PARAM_GESTURE_BEGIN
            if h.size as usize >= size_of::<clap_event_param_gesture>() =>
        {
            let e = &*(event as *const clap_event_param_gesture);
            out.push(ParamEvent::Begin(e.param_id));
        }
        CLAP_EVENT_PARAM_GESTURE_END
            if h.size as usize >= size_of::<clap_event_param_gesture>() =>
        {
            let e = &*(event as *const clap_event_param_gesture);
            out.push(ParamEvent::End(e.param_id));
        }
        _ => {}
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An event as `clap/events.h` lays it out: the header (size, time, space id, type,
    /// flags) and what follows it, in bytes.
    #[repr(C, align(8))]
    struct Bytes([u8; 40]);

    fn bytes(size: u32, time: u32, type_: u16, body: &[u8]) -> Bytes {
        let mut b = [0u8; 40];
        b[0..4].copy_from_slice(&size.to_ne_bytes());
        b[4..8].copy_from_slice(&time.to_ne_bytes());
        b[10..12].copy_from_slice(&type_.to_ne_bytes());
        b[16..16 + body.len()].copy_from_slice(body);
        Bytes(b)
    }

    /// `clap_event_note`: note_id, port, channel, key, padding, velocity (a double).
    fn note(type_: u16, time: u32, id: i32, (port, ch, key): (i16, i16, i16), v: f64) -> Bytes {
        let mut body = Vec::new();
        body.extend(id.to_ne_bytes());
        for x in [port, ch, key] {
            body.extend(x.to_ne_bytes());
        }
        body.extend([0u8; 6]);
        body.extend(v.to_ne_bytes());
        bytes(40, time, type_, &body)
    }

    fn sent(events: &[Bytes]) -> Vec<NoteEvent> {
        let mut out = ParamOut::new();
        let mut list = OutEvents::new();
        list.bind(&mut out);
        for e in events {
            // SAFETY: a valid list bound to `out`, and an event of the size it says.
            let taken = unsafe { out_try_push(list.raw(), e.0.as_ptr().cast()) };
            assert!(taken);
        }
        list.unbind();
        out.notes().to_vec()
    }

    /// The notes a CLAP plug-in pushes, from the published layout and numbers
    /// (`CLAP_EVENT_NOTE_ON` 0, `_OFF` 1, `_CHOKE` 2, `_END` 3, `_MIDI` 10).
    #[test]
    fn the_notes_a_clap_plug_in_sends_out_are_read() {
        let midi = |data: [u8; 3]| {
            let body = [0, 0, data[0], data[1], data[2], 0, 0, 0];
            bytes(24, 12, 10, &body)
        };
        let got = sent(&[
            note(0, 3, 5, (0, 2, 60), 0.75),
            // The voice of a note of the host's is over: no note-off.
            note(3, 4, 5, (0, 2, 60), 0.0),
            note(1, 8, 5, (0, 2, 60), 0.25),
            // Its second port is another instrument's business.
            note(0, 9, 6, (1, 0, 40), 1.0),
            midi([0x91, 64, 127]),
        ]);
        let e = |offset, note_id, channel, key, kind| NoteEvent {
            offset,
            note_id,
            channel,
            key,
            kind,
        };
        assert_eq!(
            got,
            [
                e(3, 5, 2, 60, NoteKind::On { velocity: 0.75 }),
                e(8, 5, 2, 60, NoteKind::Off { velocity: 0.25 }),
                e(12, -1, 1, 64, NoteKind::On { velocity: 1.0 }),
            ]
        );
    }

    /// −1 is "any" (`clap/events.h`): an end may name a key on every channel, or them all.
    #[test]
    fn a_wildcard_end_reaches_every_note_it_means() {
        let key = sent(&[note(1, 0, -1, (-1, -1, 60), 0.0)]);
        assert_eq!(key.len(), 16);
        assert!(key
            .iter()
            .enumerate()
            .all(|(i, n)| usize::from(n.channel) == i && n.key == 60));
        let all = sent(&[note(2, 0, -1, (-1, 4, -1), 0.0)]);
        assert_eq!(all.len(), 1);
        assert_eq!(
            (all[0].channel, all[0].kind),
            (
                4,
                NoteKind::Midi {
                    status: 0xB0,
                    data1: 123,
                    data2: 0
                }
            )
        );
        // By its id alone.
        let one = sent(&[note(1, 0, 33, (-1, -1, -1), 0.0)]);
        assert_eq!((one.len(), one[0].note_id), (1, 33));
    }
}
