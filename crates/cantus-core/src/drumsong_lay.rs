//! Laying a drum part over its sections (ADR 0179): grooves as linked clips, fills at the
//! phrases' ends, the crash after a fill, clips edited by hand left where they are.

use super::{content_hash, key, sections_of, DrumPart, LaidClip, LaidKind, Plan, SongBlock};
use crate::drumgroove::{DrumGroove, Role};
use crate::drumgroove_kit::{place, to_notes, KitMap};
use crate::model::{Clip, ClipId, LinkId, Note, NoteId, Project};
use crate::time::Ticks;

/// How a crash after a fill is struck.
const CRASH_VELOCITY: u8 = 112;

/// Where `block`'s fills end in a section starting at `start` and ending at `end`: every
/// `every` bars from its start, while the phrase fits.
pub fn phrase_ends(start: Ticks, end: Ticks, every: u8, bar: Ticks) -> Vec<Ticks> {
    let mut out = Vec::new();
    if every == 0 || bar <= Ticks::ZERO {
        return out;
    }
    let phrase = Ticks(bar.0 * every as i64);
    let mut e = start + phrase;
    while e <= end {
        out.push(e);
        e += phrase;
    }
    out
}

/// Where the crash after a fill ending at `end` goes: on `end` itself, when the song goes on
/// there (inside the section, or a section starts there).
pub fn crash_at(project: &Project, section_end: Ticks, end: Ticks) -> Option<Ticks> {
    (end < section_end || project.sections.iter().any(|s| s.start == end)).then_some(end)
}

/// What laying `part` does: every block, or only the one named `only`. A clip edited by
/// hand stays as it is unless it is in `force` (*Back to the block's groove*). New ids are
/// taken from `project.next_id` up; the plan says where they stopped (`next_id`).
pub fn plan(
    project: &Project,
    part: &DrumPart,
    only: Option<&str>,
    force: &[ClipId],
    map: &KitMap,
) -> (Plan, u64) {
    let mut next = project.next_id;
    let mut id = || {
        let v = next;
        next += 1;
        v
    };
    let mut out = Plan::default();
    let Some(track) = project.track(part.track) else {
        return (out, next);
    };
    let in_scope = |block: &str| only.is_none_or(|o| key(o) == block);
    // What was laid: kept when edited by hand (or out of scope), else taken away.
    for l in &part.laid {
        let Some(clip) = track.clip(l.clip) else {
            continue;
        };
        if !in_scope(&l.block) {
            out.laid.push(l.clone());
            continue;
        }
        if part.edited(clip) && !force.contains(&clip.id) {
            out.kept.push(clip.id);
            out.laid.push(l.clone());
        } else {
            out.remove.push(clip.id);
        }
    }
    let kept: Vec<(Ticks, Ticks)> = out
        .kept
        .iter()
        .filter_map(|c| track.clip(*c))
        .map(|c| (c.start, c.start + c.length))
        .collect();
    let free = |s: Ticks, e: Ticks| !kept.iter().any(|(a, b)| s < *b && *a < e);
    let meter = project.time_signature;
    let bar = meter.ticks_per_bar();
    let mut scratch = Project::new("");
    let mut note_scratch = Project::new("");
    let mut make = |name: &str, start: Ticks, length: Ticks, id: u64| {
        let mut c = scratch.make_clip(name, start, length);
        c.id = ClipId(id);
        c
    };
    for b in part.blocks.iter().filter(|b| in_scope(&key(&b.name))) {
        let bk = key(&b.name);
        let varied = crate::drumsong_vary::vary(&b.groove, b.vary, b.seed);
        let placed = place(&varied, map, Ticks::ZERO);
        for r in &placed.missing {
            if !out.missing.contains(r) {
                out.missing.push(*r);
            }
        }
        let content: Vec<Note> = to_notes(&placed, || NoteId(id()));
        let link = LinkId(id());
        let glen = b.groove.length.max(Ticks(1));
        let fill_len = b.fill.length.ticks(meter);
        let fills_on = b.fill.every > 0 && !b.fills.is_empty();
        let opens_with_crash = varied
            .hits
            .iter()
            .any(|h| h.at == Ticks::ZERO && matches!(h.role, Role::Crash | Role::Crash2));
        let mut turn = 0usize;
        for s in sections_of(project, &b.name) {
            let (start, end) = (s.start, s.end());
            let ends = if fills_on {
                phrase_ends(start, end, b.fill.every, bar)
            } else {
                Vec::new()
            };
            let fill_starts: Vec<Ticks> = ends.iter().map(|e| (*e - fill_len).max(start)).collect();
            let mut t = start;
            while t < end {
                if let Some(i) = fill_starts.iter().position(|f| *f == t) {
                    let fill = &b.fills[turn % b.fills.len()];
                    turn += 1;
                    let fe = ends[i];
                    if free(t, fe) {
                        let mut c = make(&fill.name, t, fe - t, id());
                        let p = place(fill, map, Ticks::ZERO);
                        c.notes = to_notes(&p, || NoteId(id()));
                        push(&mut out, c, &bk, LaidKind::Fill);
                    }
                    if b.fill.crash && !(fe < end && opens_with_crash) {
                        if let (Some(at), Some(key)) =
                            (crash_at(project, end, fe), map.key(Role::Crash))
                        {
                            let beat = meter.ticks_per_beat();
                            if free(at, at + beat) {
                                let mut c = make("Crash", at, beat, id());
                                c.notes = vec![Note {
                                    id: NoteId(id()),
                                    ..crash_note(&mut note_scratch, key)
                                }];
                                push(&mut out, c, &bk, LaidKind::Crash);
                            }
                        }
                    }
                    t = fe;
                    continue;
                }
                let next_fill = fill_starts
                    .iter()
                    .copied()
                    .filter(|f| *f > t)
                    .min()
                    .unwrap_or(end);
                let e = (t + glen).min(next_fill).min(end);
                if free(t, e) {
                    let mut c = make(&b.groove.name, t, e - t, id());
                    c.notes = content.clone();
                    c.link = Some(link);
                    push(&mut out, c, &bk, LaidKind::Groove);
                }
                t = e;
            }
        }
    }
    out.insert.sort_by_key(|c| (c.start, c.id));
    (out, next)
}

fn crash_note(scratch: &mut Project, key: u8) -> Note {
    scratch.make_note(Ticks::ZERO, Ticks::SIXTEENTH, key, CRASH_VELOCITY)
}

fn push(out: &mut Plan, c: Clip, block: &str, kind: LaidKind) {
    out.laid.push(LaidClip {
        clip: c.id,
        block: block.to_string(),
        kind,
        start: c.start,
        length: c.length,
        hash: content_hash(&c.notes),
    });
    out.insert.push(c);
}

/// The groove a block lays, as *Vary* makes it.
pub fn varied(b: &SongBlock) -> DrumGroove {
    crate::drumsong_vary::vary(&b.groove, b.vary, b.seed)
}
