//! Notes in, the logical score out: bars and their metres, tempo marks, and each part's
//! staves (see `staff.rs` for one staff's work).

use crate::hands;
use crate::metre::Metre;
use crate::model::{Bar, Dur, Dynamic, Kind, Part, Score, TempoMark};
use crate::read::{self, BarSpan, ReadNote, SourceNote};
use crate::spell::Speller;
use crate::staff::{self, StaffPlan};
use cantus_core::notation::{ScoreSettings, StaffChoice};
use cantus_core::scale::Key;
use cantus_core::tempo::TempoMap;
use cantus_core::time::Ticks;

/// The song a score is made from.
pub struct Song<'a> {
    pub title: String,
    pub composer: String,
    pub tempo: &'a TempoMap,
    pub key: Option<Key>,
}

/// One part's notes and settings.
#[derive(Clone, Debug, PartialEq)]
pub struct PartSource {
    pub name: String,
    pub notes: Vec<SourceNote>,
    pub settings: ScoreSettings,
    /// r45:roll-views (ADR 0172) — each note's techniques, by its id (a note without any is
    /// not here).
    pub techs: Techs,
}

/// r45:roll-views — the notes' techniques by id.
pub type Techs = std::collections::HashMap<u64, cantus_core::play_profile::NoteTech>;

/// The bars from `from`'s bar to the one holding `to - 1` (at least one).
pub fn bars_between(tempo: &TempoMap, from: i64, to: i64) -> Vec<BarSpan> {
    let mut out = Vec::new();
    let mut t = tempo.bar_start(Ticks(from)).0;
    let to = to.max(t + 1);
    while t < to && out.len() < 100_000 {
        let end = tempo.bar_end(Ticks(t)).0;
        let sig = tempo.signature_at(Ticks(t));
        out.push(BarSpan {
            start: t,
            metre: Metre::new(sig, end - t),
        });
        t = end;
    }
    out
}

/// The tempo marks: the first bar's, and one where the tempo changes (rounded as written),
/// with *accel.* / *rit.* where a ramp starts.
fn tempo_marks(tempo: &TempoMap, bars: &mut [Bar]) {
    let mut last_written: Option<f64> = None;
    let points = tempo.points();
    let first = bars.first().map(|b| b.start).unwrap_or(0);
    let end = bars.last().map(|b| b.start + b.len).unwrap_or(0);
    let mark = |bar: &Bar, quarter_bpm: f64, ramp: Option<bool>| {
        let compound = Metre::new(bar.sig, bar.len).compound;
        let (unit, per_minute) = if compound {
            (Dur::new(2, 1), (quarter_bpm / 1.5 * 10.0).round() / 10.0)
        } else {
            (Dur::new(2, 0), (quarter_bpm * 10.0).round() / 10.0)
        };
        TempoMark {
            unit,
            per_minute,
            quarter_bpm,
            ramp,
        }
    };
    // What holds at the first bar, and whether a ramp is under way there.
    let ramp_at = |i: usize| -> Option<bool> {
        let p = points.get(i)?;
        if !p.ramp {
            return None;
        }
        points.get(i + 1).map(|n| n.bpm > p.bpm)
    };
    let at_first = points.iter().rposition(|p| p.tick.0 <= first);
    if let Some(b) = bars.first_mut() {
        let bpm = tempo.bpm_at(first as f64);
        let m = mark(b, bpm, at_first.and_then(ramp_at));
        last_written = Some(m.per_minute);
        b.tempo = Some(m);
    }
    for (i, p) in points.iter().enumerate() {
        if p.tick.0 <= first || p.tick.0 >= end {
            continue;
        }
        let Some(bi) = bars.iter().rposition(|b| b.start <= p.tick.0) else {
            continue;
        };
        let m = mark(&bars[bi], p.bpm, ramp_at(i));
        if last_written == Some(m.per_minute) && m.ramp.is_none() {
            continue;
        }
        last_written = Some(m.per_minute);
        bars[bi].tempo = Some(m);
    }
}

/// The logical score of `parts` over `[from, to)` (widened to whole bars), or over the
/// parts' notes when no range is given.
pub fn build(song: &Song, parts: &[PartSource], range: Option<(i64, i64)>) -> Score {
    build_with(song, reach(song, parts, range), |spans, start, end| {
        parts
            .iter()
            .map(|p| build_part(song, p, spans, start, end))
            .collect()
    })
}

/// r51:conductor — [`build`], keeping the parts it built: after an edit only the parts whose
/// notes or settings changed are read again (an orchestra's 24 parts cost 24 times a part's).
/// The score is always the one [`build`] gives.
#[derive(Default)]
pub struct Builder {
    /// What every kept part was read under: the tempo, the key and the bars.
    under: Option<(TempoMap, Option<Key>, Vec<BarSpan>)>,
    parts: Vec<(PartSource, Part)>,
    /// How many parts the last build read again.
    pub read: usize,
}

impl Builder {
    pub fn build(
        &mut self,
        song: &Song,
        parts: Vec<PartSource>,
        range: Option<(i64, i64)>,
    ) -> Score {
        let (kept, under, read) = (&mut self.parts, &mut self.under, &mut self.read);
        let to = reach(song, &parts, range);
        build_with(song, to, |spans, start, end| {
            let same = under
                .as_ref()
                .is_some_and(|(t, k, s)| t == song.tempo && *k == song.key && s == spans);
            if !same {
                kept.clear();
                *under = Some((song.tempo.clone(), song.key, spans.to_vec()));
            }
            let mut old = std::mem::take(kept);
            *read = 0;
            for src in parts {
                let part = match old.iter().position(|(s, _)| *s == src) {
                    Some(i) => old.swap_remove(i).1,
                    None => {
                        *read += 1;
                        build_part(song, &src, spans, start, end)
                    }
                };
                kept.push((src, part));
            }
            kept.iter().map(|(_, p)| p.clone()).collect()
        })
    }
}

/// The ticks a score of `parts` covers: `range`, or their notes.
fn reach(song: &Song, parts: &[PartSource], range: Option<(i64, i64)>) -> (i64, i64) {
    range.unwrap_or_else(|| {
        let lo = parts
            .iter()
            .flat_map(|p| p.notes.iter().map(|n| n.start))
            .min()
            .unwrap_or(0)
            .max(0);
        let hi = parts
            .iter()
            .flat_map(|p| p.notes.iter().map(|n| n.start + n.len.max(1)))
            .max()
            .unwrap_or(1);
        (song.tempo.bar_start(Ticks(lo)).0, hi)
    })
}

/// The score from `from` to `to`, its parts made by `make` from the bars' spans and the
/// first and last tick they cover.
fn build_with(
    song: &Song,
    (from, to): (i64, i64),
    make: impl FnOnce(&[BarSpan], i64, i64) -> Vec<Part>,
) -> Score {
    let spans = bars_between(song.tempo, from, to);
    let mut bars: Vec<Bar> = spans
        .iter()
        .enumerate()
        .map(|(i, s)| Bar {
            start: s.start,
            len: s.metre.len,
            sig: s.metre.sig,
            show_sig: i == 0 || spans[i - 1].metre.sig != s.metre.sig,
            tempo: None,
            number: song.tempo.bbt(Ticks(s.start)).0.max(1) as u32,
        })
        .collect();
    tempo_marks(song.tempo, &mut bars);
    let key = crate::spell::key_signature(song.key);
    let start = spans.first().map(|s| s.start).unwrap_or(0);
    let end = spans.last().map(|s| s.start + s.metre.len).unwrap_or(0);
    let parts = make(&spans, start, end);
    Score {
        title: song.title.clone(),
        composer: song.composer.clone(),
        key,
        bars,
        parts,
        groups: Vec::new(), // r51:conductor
    }
}

fn build_part(song: &Song, src: &PartSource, spans: &[BarSpan], start: i64, end: i64) -> Part {
    let s = &src.settings;
    let notes: Vec<SourceNote> = src
        .notes
        .iter()
        .filter(|n| n.start >= start && n.start < end && n.len > 0)
        .map(|n| SourceNote {
            len: n.len.min(end - n.start),
            ..*n
        })
        .collect();
    let mut notes = notes;
    unspread(&mut notes, &src.techs); // r45:tab-staff
    let (read, windows) = read::read(&notes, spans, s.grid);
    // r45:tab-staff — a part written with its tablature reads on one staff (the tab's
    // rhythm is that staff's).
    let tab_staff = s.tab_staff_for(s.tab.is_some());
    let grand = match s.staves {
        _ if tab_staff.has_tab() => false,
        StaffChoice::Grand => true,
        StaffChoice::Single => false,
        StaffChoice::Auto => hands::wants_grand(&read),
    };
    let (speller, written_key) = Speller::transposed(song.key, s.transpose as i32);
    let mut plans: Vec<(StaffPlan, Vec<ReadNote>)> = Vec::new();
    if grand {
        let which = hands::split(&read, s.split);
        let upper: Vec<ReadNote> = read
            .iter()
            .zip(&which)
            .filter(|(_, w)| **w == 0)
            .map(|(n, _)| *n)
            .collect();
        let lower: Vec<ReadNote> = read
            .iter()
            .zip(&which)
            .filter(|(_, w)| **w == 1)
            .map(|(n, _)| *n)
            .collect();
        plans.push((StaffPlan::upper(), upper));
        plans.push((StaffPlan::lower(), lower));
    } else {
        plans.push((StaffPlan::single(s.clef), read));
    }
    let staves = plans
        .into_iter()
        .map(|(plan, notes)| {
            staff::build_staff(&plan, &notes, spans, &windows, &speller, s.transpose)
        })
        .collect();
    let mut part = Part {
        name: s.name.clone().unwrap_or_else(|| src.name.clone()),
        staves,
        transpose: s.transpose,
        key: written_key,
        techs: src.techs.clone(),                           // r45:roll-views
        tab: s.tab.clone(),                                 // r45:roll-views
        tab_staff,                                          // r45:tab-staff
        places: places(s.tab.as_ref(), &notes, &src.techs), // r45:tab-staff
        short: String::new(),                               // r51:conductor
    };
    if s.dynamics {
        place_dynamics(&mut part, spans);
    }
    part
}

/// r45:tab-staff — a strummed chord (notes with a stroke's direction, started within a
/// thirty-second of the first: `cantus_core::tab::CHORD_WINDOW`, the spread the strum tool
/// gives them) reads as one chord at its first note's start, each note ending where it ends —
/// as Guitar Pro writes a strum: one chord, its arrow, not a run of thirty-seconds tied over.
fn unspread(notes: &mut [SourceNote], techs: &crate::build::Techs) {
    let strum = |n: &SourceNote| techs.get(&n.id).is_some_and(|t| t.dir.is_some());
    notes.sort_by_key(|n| (n.start, n.pitch, n.id));
    let mut i = 0;
    while i < notes.len() {
        if !strum(&notes[i]) {
            i += 1;
            continue;
        }
        let first = notes[i].start;
        let mut j = i + 1;
        while j < notes.len()
            && notes[j].start - first < cantus_core::tab::CHORD_WINDOW.0
            && strum(&notes[j])
        {
            notes[j].len += notes[j].start - first;
            notes[j].start = first;
            j += 1;
        }
        i = j;
    }
}

/// r45:tab-staff — each note's string and fret, as the tab lane finds them: the part's own
/// notes (their starts as played, not as read) through `cantus_core::tab::finger`. A note a
/// looping clip repeats keeps its first place.
fn places(
    tuning: Option<&cantus_core::tab::Tuning>,
    notes: &[SourceNote],
    techs: &crate::build::Techs,
) -> std::collections::HashMap<u64, cantus_core::tab::Place> {
    use cantus_core::tab::{finger, TabNote};
    let mut out = std::collections::HashMap::new();
    let Some(tuning) = tuning else {
        return out;
    };
    let tab: Vec<TabNote> = notes
        .iter()
        .map(|n| TabNote::of(Ticks(n.start), n.pitch, techs.get(&n.id)))
        .collect();
    for (n, p) in notes.iter().zip(finger(tuning, &tab)) {
        if let Some(p) = p {
            out.entry(n.id).or_insert(p);
        }
    }
    out
}

/// Dynamics from velocity: the first attack's, then a new marking where the level moves
/// two steps, or one step that the next attack confirms — or that one long note holds
/// ([`holds_a_level`]), with nobody after it to confirm it.
fn place_dynamics(part: &mut Part, spans: &[BarSpan]) {
    // (absolute time, velocity, staff, bar, voice, event)
    let mut onsets: Vec<(i64, u8, usize, usize, usize, usize)> = Vec::new();
    for (si, st) in part.staves.iter().enumerate() {
        for (bi, bar) in st.bars.iter().enumerate() {
            for (vi, v) in bar.voices.iter().enumerate() {
                for (ei, e) in v.events.iter().enumerate() {
                    if let Kind::Chord(h) = &e.kind {
                        let fresh: Vec<u8> = h
                            .iter()
                            .filter(|h| !h.tied_from)
                            .map(|h| h.velocity)
                            .collect();
                        if let Some(&vel) = fresh.iter().max() {
                            onsets.push((spans[bi].start + e.start, vel, si, bi, vi, ei));
                        }
                    }
                }
            }
        }
    }
    onsets.sort_by_key(|o| (o.0, o.2, o.4));
    let mut merged: Vec<(i64, u8, usize, usize, usize, usize)> = Vec::with_capacity(onsets.len());
    for o in onsets {
        match merged.last_mut() {
            Some(m) if m.0 == o.0 => m.1 = m.1.max(o.1),
            _ => merged.push(o),
        }
    }
    let levels: Vec<Dynamic> = merged.iter().map(|o| Dynamic::of_velocity(o.1)).collect();
    let ends = sounding_ends(part, spans);
    let mut current: Option<Dynamic> = None;
    let mut marked_at = 0; // the velocity the marking in force was written for
    for (i, &l) in levels.iter().enumerate() {
        let write = match current {
            None => true,
            Some(c) if c == l => false,
            Some(c) => {
                let step = (l as i32 - c as i32).abs();
                step >= 2
                    || levels.get(i + 1).is_some_and(|&n| {
                        n != c && (n as i32 - c as i32).signum() == (l as i32 - c as i32).signum()
                    })
                    || (merged[i].1.abs_diff(marked_at) >= CLEAR_STEP
                        && holds_a_level(
                            merged[i].0,
                            ends.get(&merged[i].0).copied().unwrap_or(merged[i].0),
                            merged.get(i + 1).map(|n| n.0),
                            spans[merged[i].3].metre.len,
                        ))
            }
        };
        if write {
            current = Some(l);
            marked_at = merged[i].1;
            let (t, _, mut si, bi, mut vi, mut ei) = merged[i];
            // r51:conductor — a keyboard's dynamics stand between its staves, under the
            // right hand, over its rest too (Gould, "Dynamics"); a whole bar's rest has no
            // place in the bar to stand at.
            if si == 1 {
                let upper = part.staves[0].bars[bi].voices.first();
                let at = upper
                    .filter(|v| v.events.len() > 1)
                    .and_then(|v| v.events.iter().position(|e| spans[bi].start + e.start == t));
                if let Some(e) = at {
                    (si, vi, ei) = (0, 0, e);
                }
            }
            part.staves[si].bars[bi].voices[vi].events[ei].dynamic = Some(l);
        }
    }
}

/// r51:conductor — how far (in velocity) a long note alone must be from the note the marking
/// in force was written for: half a level. Long notes played by hand around the border of two
/// levels would otherwise change marking at every bar.
const CLEAR_STEP: u8 = 8;

/// r51:conductor — whether a note from `t` to `end` is a level by itself, not an accent: it
/// lasts about a bar, or half a bar and closes the phrase (a bar of silence, or the end).
fn holds_a_level(t: i64, end: i64, next: Option<i64>, bar: i64) -> bool {
    let len = end - t;
    len * 4 >= bar * 3 || (len * 2 >= bar && next.is_none_or(|n| n - end >= bar))
}

/// Where the longest note of each attack stops, its ties followed.
fn sounding_ends(part: &Part, spans: &[BarSpan]) -> std::collections::HashMap<i64, i64> {
    let mut ends = std::collections::HashMap::new();
    // The attack of the note that sounds at each pitch of a staff.
    let mut from = std::collections::HashMap::new();
    for (si, st) in part.staves.iter().enumerate() {
        for (bar, span) in st.bars.iter().zip(spans) {
            for e in bar.voices.iter().flat_map(|v| &v.events) {
                for h in e.heads() {
                    let t = span.start + e.start;
                    let attack = from.entry((si, h.pitch)).or_insert(t);
                    if !h.tied_from {
                        *attack = t;
                    }
                    let end = ends.entry(*attack).or_insert(t);
                    *end = (*end).max(t + e.len);
                }
            }
        }
    }
    ends
}
