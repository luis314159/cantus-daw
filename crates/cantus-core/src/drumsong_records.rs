//! A drum part's records of what it laid, and what follows them (ADR 0179's amendment):
//! where a laid clip stands now (from its section), the holes the user made, a block's
//! hand edits, taking a part away, renaming a section with its block, and repairing a part
//! a hand-edited file holds.

use super::{key, DrumPart, LaidClip, MAX_LAID, MAX_NAME};
use crate::arrange::{ArrangeCommand, SectionId};
use crate::command::Command;
use crate::model::{ClipId, Project, TrackId};
use crate::time::Ticks;

/// Where a laid clip stands, read from its section's start; `None` when the section is gone.
pub fn record_start(project: &Project, l: &LaidClip) -> Option<Ticks> {
    project.section(l.section).map(|s| s.start + l.offset)
}

/// The part's holes: laid clips the user deleted (their section still there).
pub fn holes<'a>(project: &Project, part: &'a DrumPart) -> Vec<&'a LaidClip> {
    let track = project.track(part.track);
    part.laid
        .iter()
        .filter(|l| project.section(l.section).is_some())
        .filter(|l| track.is_none_or(|t| t.clip(l.clip).is_none()))
        .collect()
}

/// A block's hand edits in the sections it plays under: the clips edited by hand and the
/// holes, by the ids its records keep (what *Back to the block's groove* lays again).
pub fn block_edits(project: &Project, part: &DrumPart, block: &str) -> Vec<ClipId> {
    let k = key(block);
    let Some(track) = project.track(part.track) else {
        return Vec::new();
    };
    part.laid
        .iter()
        .filter(|l| l.block == k)
        .filter(|l| {
            project
                .section(l.section)
                .is_some_and(|s| key(&s.name) == k)
        })
        .filter(|l| match track.clip(l.clip) {
            Some(c) => part.edited(project, c),
            None => true,
        })
        .map(|l| l.clip)
        .collect()
}

/// *Remove the drum part*: its blocks go, and so do the clips it laid that nobody edited
/// (one undo step). Clips edited by hand stay, as the user's own.
pub fn remove_command(project: &Project, track: TrackId) -> Option<Command> {
    let part = super::part_of(project, track)?;
    let t = project.track(track);
    let mut commands: Vec<Command> = part
        .laid
        .iter()
        .filter_map(|l| t.and_then(|t| t.clip(l.clip)))
        .filter(|c| !part.edited(project, c))
        .map(|c| Command::RemoveClip { track, clip: c.id })
        .collect();
    commands.push(Command::SetDrumPart { track, part: None });
    Some(Command::Batch {
        label_key: "cmd.drum_part_remove".into(),
        commands,
    })
}

/// A section renamed — and the drum parts' blocks with it, in one undo step (the review's
/// C8): when the new name has a block already, the section simply joins it; else, when the
/// old block still plays under other sections, a copy of it (groove, Vary, fills) takes the
/// new name; else the block itself is renamed. Returns the batch, or the section's command
/// alone when no part changes.
pub fn rename_section(project: &Project, id: SectionId, name: &str) -> Option<Command> {
    let sec = project.section(id)?.clone();
    let set = Command::Arrange(ArrangeCommand::SetSection {
        section: crate::arrange::Section {
            name: name.to_string(),
            ..sec.clone()
        },
    });
    let (old, new) = (key(&sec.name), key(name));
    if old == new {
        return Some(set);
    }
    let mut commands = vec![set];
    for part in &project.drum_parts {
        let Some(i) = part.blocks.iter().position(|b| key(&b.name) == old) else {
            continue;
        };
        if part.blocks.iter().any(|b| key(&b.name) == new) {
            continue;
        }
        let shared = project
            .sections
            .iter()
            .any(|s| s.id != id && key(&s.name) == old);
        let mut p = part.clone();
        let mut b = p.blocks[i].clone();
        b.name = name.trim().chars().take(MAX_NAME).collect();
        if shared {
            p.blocks.push(b);
        } else {
            p.blocks[i] = b;
        }
        // The section's records follow it to the new block's name.
        for l in p
            .laid
            .iter_mut()
            .filter(|l| l.section == id && l.block == old)
        {
            l.block = new.clone();
        }
        commands.push(Command::SetDrumPart {
            track: part.track,
            part: Some(Box::new(p)),
        });
    }
    if commands.len() == 1 {
        return commands.pop();
    }
    Some(Command::Batch {
        label_key: "cmd.arrange.set_section".into(),
        commands,
    })
}

/// A loaded file's parts made valid (a hand edit, an older build's leftovers): parts of
/// tracks that are gone dropped, one per track, sorted; a block a command would refuse
/// dropped (a one-tick groove would lay hundreds of thousands of clips); the records cut
/// to [`MAX_LAID`]. Returns how many things it dropped.
pub fn repair(project: &mut Project) -> usize {
    let mut dropped = 0;
    let tracks: Vec<TrackId> = project.tracks.iter().map(|t| t.id).collect();
    let before = project.drum_parts.len();
    project.drum_parts.retain(|p| tracks.contains(&p.track));
    project.drum_parts.sort_by_key(|p| p.track);
    project.drum_parts.dedup_by_key(|p| p.track);
    dropped += before - project.drum_parts.len();
    for p in project.drum_parts.iter_mut() {
        let mut kept: Vec<super::SongBlock> = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for b in std::mem::take(&mut p.blocks) {
            if b.refusal().is_none() && kept.len() < super::MAX_BLOCKS && seen.insert(key(&b.name))
            {
                kept.push(b);
            } else {
                dropped += 1;
            }
        }
        p.blocks = kept;
        let n = p.laid.len();
        p.laid.retain(|l| l.length > Ticks::ZERO);
        p.laid.truncate(MAX_LAID);
        dropped += n - p.laid.len();
    }
    dropped
}
