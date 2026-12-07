//! Laying a drum part over its sections (ADR 0179 and its amendment): grooves as linked
//! clips, fills at the phrases' ends, the crash after a fill — **around** whatever else is on
//! the track.
//!
//! The rules (the integrated review, round 46):
//! - **A slot holds what is there.** Every clip on the track's playing lane that this lay
//!   does not take away — made by hand, pasted, the right half of a split, a block's clip
//!   edited by hand, a clip grown over its neighbour — stays where it is, and the new clips
//!   are laid only in the free time around it: each window is trimmed to the free spans (its
//!   content offset follows, so the groove stays on the grid), and what could not be laid
//!   is reported (`Plan::held`).
//! - **A laid clip the user deleted is a hand edit**: its record stays as a *hole*, its span
//!   is held, and only *Back to the block's groove* (`force`) fills it again.
//! - **A clip belongs to the block of the section it lies in now** (the section's current
//!   name): laying that block takes away its unedited clips, even ones another block laid
//!   before the section was renamed. A section whose name has no block keeps its clips:
//!   nothing is taken away without something laid in its place.

use super::{content_hash, key, sections_of, DrumPart, LaidClip, LaidKind, Plan, MAX_LAID};
use crate::drumgroove::{DrumGroove, Role};
use crate::drumgroove_kit::{place, to_notes, KitMap};
use crate::model::{ClipId, LinkId, Note, NoteId, Project};
use crate::time::Ticks;

/// How a crash after a fill is struck.
const CRASH_VELOCITY: u8 = 112;

/// What laid clips are called: the interface's words (core sees no locale).
#[derive(Clone, Debug)]
pub struct Naming {
    /// A groove's or a fill's clip name.
    pub groove: fn(&DrumGroove) -> String,
    /// A crash clip's name.
    pub crash: String,
}

fn library_name(g: &DrumGroove) -> String {
    g.name.clone()
}

impl Naming {
    /// The library's own names and «Crash»: tests and agents without an interface.
    pub fn plain() -> Naming {
        Naming {
            groove: library_name,
            crash: "Crash".into(),
        }
    }
}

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

/// `[a, b)` without the spans in `taken`: the free pieces, in order.
pub fn free_pieces(a: Ticks, b: Ticks, taken: &[(Ticks, Ticks)]) -> Vec<(Ticks, Ticks)> {
    let mut out = vec![(a, b)];
    for &(s, e) in taken {
        if e <= a || s >= b {
            continue;
        }
        let mut next = Vec::with_capacity(out.len() + 1);
        for (x, y) in out {
            if e <= x || s >= y {
                next.push((x, y));
                continue;
            }
            if s > x {
                next.push((x, s));
            }
            if e < y {
                next.push((e, y));
            }
        }
        out = next;
    }
    out
}

/// One clip the plan wants, before it meets what is on the track.
struct Want {
    kind: LaidKind,
    start: Ticks,
    end: Ticks,
    name: String,
    notes: Vec<Note>,
    link: Option<LinkId>,
    section: crate::arrange::SectionId,
    section_start: Ticks,
}

/// What laying `part` does: every block, or only the block `only`. A clip edited by hand
/// (or a hole the user made) stays unless it is in `force` (*Back to the block's groove*).
/// New ids are taken from `project.next_id` up; the second value is where they stopped.
pub fn plan(
    project: &Project,
    part: &DrumPart,
    only: Option<&str>,
    force: &[ClipId],
    map: &KitMap,
    naming: &Naming,
) -> (Plan, u64) {
    let mut next = project.next_id;
    let mut out = Plan::default();
    let Some(track) = project.track(part.track) else {
        out.refused = Some("drum_song.refused.track");
        return (out, next);
    };
    if let Some(r) = part.refusal() {
        out.refused = Some(r);
        return (out, next);
    }
    // A block in scope: the one asked for (or every one), and only if the part has it.
    let in_scope = |k: &str| {
        only.is_none_or(|o| key(o) == k) && part.blocks.iter().any(|b| key(&b.name) == k)
    };
    let mut holes: Vec<(Ticks, Ticks)> = Vec::new();
    for l in &part.laid {
        let Some(sec) = project.section(l.section) else {
            continue; // its section is gone: the clip (if any) is the user's now
        };
        let home = key(&sec.name);
        let clip = track.clip(l.clip);
        if !in_scope(&home) {
            if clip.is_some() || l.block == home {
                out.laid.push(l.clone());
            }
            continue;
        }
        let forced = force.contains(&l.clip);
        match clip {
            None if forced || l.block != home => {}
            None => {
                let s = sec.start + l.offset;
                holes.push((s, s + l.length));
                out.held.push((s, s + l.length));
                out.laid.push(l.clone());
            }
            Some(c) if part.edited(project, c) && !forced && l.block == home => {
                out.kept.push(c.id);
                out.laid.push(l.clone());
            }
            // An edited clip another block laid before its section was renamed: kept, and
            // no longer a block's — the user's own clip now.
            Some(c) if part.edited(project, c) && !forced => out.kept.push(c.id),
            Some(c) => out.remove.push(c.id),
        }
    }
    // Everything that stays on the playing lane holds its time, and so does every hole.
    let mut taken: Vec<(Ticks, Ticks)> = track
        .clips
        .iter()
        .filter(|c| c.lane == 0 && c.automation.is_none() && !out.remove.contains(&c.id))
        .map(|c| (c.start, c.start + c.length))
        .collect();
    taken.extend(holes.iter().copied());
    // A crash goes over the next bar's groove by design: it gives way only to what the user
    // made or edited (and holes), not to a block's own unedited clips.
    let laid_plain = |c: &crate::model::Clip| {
        part.laid_of(c.id).is_some() && !part.edited(project, c)
    };
    let mut taken_hard: Vec<(Ticks, Ticks)> = track
        .clips
        .iter()
        .filter(|c| c.lane == 0 && c.automation.is_none() && !out.remove.contains(&c.id))
        .filter(|c| !laid_plain(c))
        .map(|c| (c.start, c.start + c.length))
        .collect();
    taken_hard.extend(holes.iter().copied());
    let meter = project.time_signature;
    let bar = meter.ticks_per_bar();
    let mut id = || {
        let v = next;
        next += 1;
        v
    };
    let mut scratch = Project::new("");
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
        let glen = b.groove.length.max(Ticks::SIXTEENTH);
        let fill_len = b.fill.length.ticks(meter);
        let fills_on = b.fill.every > 0 && !b.fills.is_empty();
        let opens_with_crash = varied
            .hits
            .iter()
            .any(|h| h.at == Ticks::ZERO && matches!(h.role, Role::Crash | Role::Crash2));
        let mut turn = 0usize;
        let mut wants: Vec<Want> = Vec::new();
        for s in sections_of(project, &b.name) {
            let (start, end) = (s.start, s.end());
            let ends = if fills_on {
                phrase_ends(start, end, b.fill.every, bar)
            } else {
                Vec::new()
            };
            let fill_starts: Vec<Ticks> =
                ends.iter().map(|e| (*e - fill_len).max(start)).collect();
            let mut t = start;
            while t < end {
                if wants.len() + out.insert.len() > MAX_LAID {
                    out.refused = Some("drum_song.refused.too_many");
                    out.insert.clear();
                    out.remove.clear();
                    return (out, next);
                }
                if let Some(i) = fill_starts.iter().position(|f| *f == t) {
                    let fill = &b.fills[turn % b.fills.len()];
                    turn += 1;
                    let fe = ends[i];
                    let p = place(fill, map, Ticks::ZERO);
                    wants.push(Want {
                        kind: LaidKind::Fill,
                        start: t,
                        end: fe,
                        name: (naming.groove)(fill),
                        notes: to_notes(&p, || NoteId(id())),
                        link: None,
                        section: s.id,
                        section_start: start,
                    });
                    if b.fill.crash && !(fe < end && opens_with_crash) {
                        if let (Some(at), Some(k)) =
                            (crash_at(project, end, fe), map.key(Role::Crash))
                        {
                            let mut n = scratch.make_note(
                                Ticks::ZERO,
                                Ticks::SIXTEENTH,
                                k,
                                CRASH_VELOCITY,
                            );
                            n.id = NoteId(id());
                            wants.push(Want {
                                kind: LaidKind::Crash,
                                start: at,
                                end: at + meter.ticks_per_beat(),
                                name: naming.crash.clone(),
                                notes: vec![n],
                                link: None,
                                section: s.id,
                                section_start: start,
                            });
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
                wants.push(Want {
                    kind: LaidKind::Groove,
                    start: t,
                    end: e,
                    name: (naming.groove)(&b.groove),
                    notes: content.clone(),
                    link: Some(link),
                    section: s.id,
                    section_start: start,
                });
                t = e;
            }
        }
        for w in wants {
            let against = if w.kind == LaidKind::Crash {
                &taken_hard
            } else {
                &taken
            };
            let pieces = free_pieces(w.start, w.end, against);
            // A crash is one stroke: laid whole or not at all; a sliver is not laid.
            let pieces: Vec<(Ticks, Ticks)> = pieces
                .into_iter()
                .filter(|(a, z)| {
                    *z - *a >= Ticks::SIXTEENTH
                        && (w.kind != LaidKind::Crash || (*a, *z) == (w.start, w.end))
                })
                .collect();
            // What could not be laid, said: the spans the slot lost.
            let mut lost = vec![(w.start, w.end)];
            for p in &pieces {
                lost = lost
                    .into_iter()
                    .flat_map(|(a, z)| free_pieces(a, z, &[*p]))
                    .collect();
            }
            out.held.extend(lost);
            for (a, z) in pieces {
                let mut c = scratch.make_clip(&w.name, a, z - a);
                c.id = ClipId(id());
                c.offset = a - w.start;
                c.notes = w.notes.clone();
                c.link = w.link;
                out.laid.push(LaidClip {
                    clip: c.id,
                    block: bk.clone(),
                    kind: w.kind,
                    section: w.section,
                    offset: a - w.section_start,
                    length: c.length,
                    hash: content_hash(&c.notes),
                });
                out.insert.push(c);
            }
        }
    }
    if out.laid.len() > MAX_LAID {
        out.refused = Some("drum_song.refused.too_many");
        out.insert.clear();
        out.remove.clear();
    }
    out.insert.sort_by_key(|c| (c.start, c.id));
    out.held.sort_unstable();
    (out, next)
}

/// The groove a block lays, as *Vary* makes it.
pub fn varied(b: &super::SongBlock) -> DrumGroove {
    crate::drumsong_vary::vary(&b.groove, b.vary, b.seed)
}
