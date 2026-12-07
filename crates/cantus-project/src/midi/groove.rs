//! A drum groove in and out of a Standard MIDI File (round 46, ADR 0178 §8): a `.mid`
//! dropped on the Grooves panel becomes a saved groove — its keys back to roles through the
//! kit's map, then General MIDI's — and a groove exports as a type 0 file on channel 10.

use super::import::{self, ImportOptions};
use super::smf::{self, Division, Event, Smf, TimedEvent};
use super::MidiError;
use cantus_core::drumgroove::{DrumGroove, Feel, GrooveMeta, SectionKind, TempoRange};
use cantus_core::drumgroove_capture::{capture, Captured, Played};
use cantus_core::drumgroove_kit::{place, KitMap};
use cantus_core::time::{Ticks, TimeSignature, PPQ};

/// What a `.mid` read as a groove gives.
#[derive(Clone, Debug, PartialEq)]
pub struct GrooveIn {
    pub captured: Captured,
    /// The file's tempo at its start (its groove's range is written around it).
    pub bpm: f64,
}

/// Read `bytes` as a groove: the drum tracks' notes (channel 10), or every track's when
/// none is on channel 10; from the bar of the first note; whole bars. `map` is the kit the
/// file was made for (the track it is dropped on), General MIDI's when unknown.
pub fn read_groove(
    bytes: &[u8],
    map: &KitMap,
    id: String,
    name: String,
) -> Result<GrooveIn, MidiError> {
    // The file's first metre as it is written (the song import reads one no project can
    // hold — a 64th-note beat — as 4/4 and counts it; a groove's bars would be wrong):
    // refused, saying so (review r46 #7).
    if let Ok(raw) = smf::read(bytes) {
        let first = raw
            .tracks
            .iter()
            .flat_map(|t| t.iter())
            .filter_map(|e| match e.event {
                Event::TimeSignature {
                    numerator,
                    denominator_pow,
                    ..
                } => Some((e.tick, numerator, denominator_pow)),
                _ => None,
            })
            .min_by_key(|m| m.0);
        if let Some((_, n, pow)) = first {
            let d = 1u32.checked_shl(u32::from(pow)).unwrap_or(0);
            let held = u8::try_from(d)
                .is_ok_and(|d| cantus_core::drumgroove_text::metre_held(TimeSignature::new(n, d)));
            if !held {
                return Err(MidiError::Metre(n, d));
            }
        }
    }
    let file = import::read(bytes, &ImportOptions::default())?;
    let drums: Vec<_> = file.tracks.iter().filter(|t| t.drums).collect();
    let tracks: Vec<_> = if drums.is_empty() {
        file.tracks.iter().collect()
    } else {
        drums
    };
    let played: Vec<Played> = tracks
        .iter()
        .flat_map(|t| t.notes.iter())
        .map(|n| Played {
            start: n.start,
            key: n.pitch,
            velocity: n.velocity,
        })
        .collect();
    let meter = file.time_signature.unwrap_or_default();
    if !cantus_core::drumgroove_text::metre_held(meter) {
        return Err(MidiError::Metre(
            meter.numerator,
            u32::from(meter.denominator),
        ));
    }
    let bar = meter.ticks_per_bar().0.max(1);
    let first = played
        .iter()
        .map(|p| p.start.0)
        .min()
        .ok_or(MidiError::Empty)?;
    let origin = Ticks(first.div_euclid(bar) * bar);
    let bpm = file.tempo_bpm;
    let lo = (bpm * 0.85).round().clamp(30.0, 290.0) as u16;
    let hi = ((bpm * 1.15).round() as u16).clamp(lo + 10, 300);
    let meta = GrooveMeta {
        style: String::new(),
        meter,
        feel: Feel::Straight,
        tempo: TempoRange { min: lo, max: hi },
        kind: SectionKind::Verse,
        intensity: 3,
        tags: vec!["imported".into()],
    };
    let captured =
        capture(&played, map, origin, Ticks(0), meta, id, name).ok_or(MidiError::Empty)?;
    Ok(GrooveIn { captured, bpm })
}

/// The channel a groove is written on: General MIDI's drums (10, counted from 1).
pub const DRUM_CHANNEL: u8 = 9;

/// Write `g` as a type 0 file at `bpm`, its notes on `map`'s keys (General MIDI's for a
/// file meant for anywhere), at Cantus's resolution (960 a quarter).
pub fn write_groove(g: &DrumGroove, map: &KitMap, bpm: f64) -> Vec<u8> {
    let placed = place(g, map, Ticks(0));
    let mut ev: Vec<(u64, u8, Event)> = Vec::new();
    ev.push((0, 0, Event::TrackName(g.name.clone())));
    let us = (60_000_000.0 / bpm.clamp(20.0, 999.0)).round() as u32;
    ev.push((0, 0, Event::Tempo(us)));
    let TimeSignature {
        numerator,
        denominator,
    } = g.meta.meter;
    ev.push((
        0,
        0,
        Event::TimeSignature {
            numerator,
            denominator_pow: denominator.max(1).trailing_zeros() as u8,
            clocks: 24,
            n32: 8,
        },
    ));
    for n in &placed.notes {
        let on = n.start.0.max(0) as u64;
        ev.push((
            on,
            2,
            Event::NoteOn {
                channel: DRUM_CHANNEL,
                key: n.pitch,
                velocity: n.velocity,
            },
        ));
        ev.push((
            on + n.length.0.max(1) as u64,
            1,
            Event::NoteOff {
                channel: DRUM_CHANNEL,
                key: n.pitch,
                velocity: 0,
            },
        ));
    }
    let end = (g.length.0.max(0) as u64).max(ev.iter().map(|e| e.0).max().unwrap_or(0));
    ev.push((end, 3, Event::EndOfTrack));
    // At one tick: the metas, then the offs, then the ons, then the end.
    ev.sort_by_key(|e| (e.0, e.1));
    let track = ev
        .into_iter()
        .map(|(tick, _, event)| TimedEvent { tick, event })
        .collect();
    smf::write(&Smf {
        format: 0,
        division: Division::Ppq(PPQ as u16),
        tracks: vec![track],
    })
}
