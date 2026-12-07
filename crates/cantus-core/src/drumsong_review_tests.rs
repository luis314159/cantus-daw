//! r46:drum-song — the integrated review's findings on song blocks, each as the user meets
//! it (ADR 0179's amendment): a part removed and made again, a section renamed, a split clip
//! put back, a deleted clip, time inserted, a clip grown into the next slot, a long section
//! name, a track deleted with its part, one kit map for both paths, names from the caller.

use super::*;
use crate::arrange::{ArrangeCommand, Section, SectionId};
use crate::bus::CommandBus;
use crate::command::{Command, Origin};
use crate::drumgroove_lib::GrooveLib;
use crate::inst::{InstrumentKind, NativeSpec};
use crate::instrument::InstrumentSpec;
use crate::model::{ClipId, Project, TrackId};

fn lib() -> &'static GrooveLib {
    GrooveLib::builtin()
}

fn song(sections: &[(&str, i64)]) -> (Project, TrackId) {
    let mut p = Project::new("Song");
    let mut t = p.make_track("Drums");
    t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::AcousticDrums));
    let id = t.id;
    p.tracks.push(t);
    let bar = p.time_signature.ticks_per_bar();
    let mut at = Ticks::ZERO;
    for (i, (name, bars)) in sections.iter().enumerate() {
        let s = Section {
            id: SectionId(p.alloc_id()),
            start: at,
            length: Ticks(bar.0 * bars),
            name: name.to_string(),
            color: None,
        };
        at += s.length;
        Command::Arrange(ArrangeCommand::InsertSection {
            index: i,
            section: s,
        })
        .apply(&mut p)
        .unwrap();
    }
    (p, id)
}

fn run(p: &mut Project, cmd: Option<Command>, next: u64) {
    p.next_id = p.next_id.max(next);
    if let Some(c) = cmd {
        c.apply(p).expect("applied");
    }
}

fn lay(p: &mut Project, part: &DrumPart, only: Option<&str>, force: &[ClipId]) -> Plan {
    let (cmd, next, plan) = lay_command(p, part, only, force, &Naming::plain());
    assert!(plan.refused.is_none(), "{:?}", plan.refused);
    run(p, cmd, next);
    plan
}

fn part(p: &Project, t: TrackId) -> DrumPart {
    part_of(p, t).unwrap().clone()
}

/// No two clips on the playing lane sound at once (a crash after a fill excepted: it goes
/// over the next bar's groove by design).
fn assert_no_doubling(p: &Project, t: TrackId) {
    let crashes: Vec<ClipId> = part_of(p, t)
        .map(|q| {
            q.laid
                .iter()
                .filter(|l| l.kind == LaidKind::Crash)
                .map(|l| l.clip)
                .collect()
        })
        .unwrap_or_default();
    let mut spans: Vec<(Ticks, Ticks, ClipId)> = p
        .track(t)
        .unwrap()
        .clips
        .iter()
        .filter(|c| c.lane == 0 && !crashes.contains(&c.id))
        .map(|c| (c.start, c.start + c.length, c.id))
        .collect();
    spans.sort();
    for w in spans.windows(2) {
        assert!(w[0].1 <= w[1].0, "doubled drums: {:?} and {:?}", w[0], w[1]);
    }
}

#[test]
fn f1_a_part_removed_and_made_again_does_not_double() {
    let (mut p, t) = song(&[("Verse", 8), ("Chorus", 8)]);
    let first = from_sections(&p, t, lib(), DEFAULT_STYLE);
    lay(&mut p, &first, None, &[]);
    let laid = p.track(t).unwrap().clips.len();
    let (cmd, next) = (remove_command(&p, t), p.next_id);
    run(&mut p, cmd, next);
    assert!(part_of(&p, t).is_none());
    assert!(
        p.track(t).unwrap().clips.is_empty(),
        "its unedited clips go with it"
    );
    let again = from_sections(&p, t, lib(), DEFAULT_STYLE);
    lay(&mut p, &again, None, &[]);
    assert_eq!(p.track(t).unwrap().clips.len(), laid);
    assert_no_doubling(&p, t);
    // Even when the old clips stayed (a part dropped by an older build), nothing doubles.
    let (mut q, t2) = song(&[("Verse", 8)]);
    let a = from_sections(&q, t2, lib(), DEFAULT_STYLE);
    lay(&mut q, &a, None, &[]);
    q.drum_parts.clear();
    let fresh = from_sections(&q, t2, lib(), DEFAULT_STYLE);
    lay(&mut q, &fresh, None, &[]);
    assert_no_doubling(&q, t2);
}

#[test]
fn f2_a_renamed_section_takes_its_new_blocks_drums_without_doubling() {
    let (mut p, t) = song(&[("Verse", 8), ("Chorus", 8), ("Verse 2", 8)]);
    let fresh = from_sections(&p, t, lib(), DEFAULT_STYLE);
    lay(&mut p, &fresh, None, &[]);
    // Renamed by a plain section command (an agent, an older path): «Verse 2» → «Chorus».
    let mut s = p.sections[2].clone();
    s.name = "Chorus".into();
    Command::Arrange(ArrangeCommand::SetSection { section: s })
        .apply(&mut p)
        .unwrap();
    let mut q = part(&p, t);
    q.blocks
        .iter_mut()
        .find(|b| b.name == "Chorus")
        .unwrap()
        .vary = -1;
    lay(&mut p, &q, Some("Chorus"), &[]);
    assert_no_doubling(&p, t);
    let third = p.sections[2].id;
    assert!(part(&p, t)
        .laid
        .iter()
        .filter(|l| l.section == third)
        .all(|l| l.block == "chorus"));
}

#[test]
fn f3_a_split_clip_put_back_fills_its_half_and_leaves_the_other() {
    let (mut p, t) = song(&[("Verse", 8)]);
    let fresh = from_sections(&p, t, lib(), DEFAULT_STYLE);
    lay(&mut p, &fresh, None, &[]);
    let rec = part(&p, t).laid[0].clone();
    let c = p.track(t).unwrap().clip(rec.clip).unwrap().clone();
    // Split in two: the left keeps its id, the right is a new clip.
    let half = Ticks(c.length.0 / 2);
    let mut right = c.clone();
    right.id = ClipId(p.alloc_id());
    right.start = c.start + half;
    right.length = c.length - half;
    right.offset = c.offset + half;
    p.track_mut(t).unwrap().clip_mut(c.id).unwrap().length = half;
    p.track_mut(t).unwrap().clips.push(right.clone());
    assert!(part(&p, t).edited(&p, p.track(t).unwrap().clip(c.id).unwrap()));
    let fresh = part(&p, t);
    lay(&mut p, &fresh, Some("Verse"), &[c.id]);
    assert_no_doubling(&p, t);
    assert_eq!(
        p.track(t).unwrap().clip(right.id),
        Some(&right),
        "the right half stays"
    );
    assert!(p
        .track(t)
        .unwrap()
        .clips
        .iter()
        .any(|x| x.start == c.start && x.length == half));
}

#[test]
fn f4_a_deleted_clip_is_a_hole_until_put_back() {
    let (mut p, t) = song(&[("Verse", 8)]);
    let fresh = from_sections(&p, t, lib(), DEFAULT_STYLE);
    lay(&mut p, &fresh, None, &[]);
    let rec = part(&p, t).laid[1].clone();
    let span = (
        record_start(&p, &rec).unwrap(),
        record_start(&p, &rec).unwrap() + rec.length,
    );
    p.track_mut(t).unwrap().clips.retain(|c| c.id != rec.clip);
    let mut q = part(&p, t);
    q.blocks[0].vary = 1;
    let plan = lay(&mut p, &q, Some("Verse"), &[]);
    assert!(
        plan.held.contains(&span),
        "the break stays a break: {:?}",
        plan.held
    );
    assert!(!p
        .track(t)
        .unwrap()
        .clips
        .iter()
        .any(|c| c.start < span.1 && span.0 < c.start + c.length));
    assert_eq!(block_edits(&p, &part(&p, t), "Verse"), vec![rec.clip]);
    // *Back to the block's groove* fills it.
    let fresh = part(&p, t);
    lay(&mut p, &fresh, Some("Verse"), &[rec.clip]);
    assert!(p.track(t).unwrap().clips.iter().any(|c| c.start == span.0));
    assert!(block_edits(&p, &part(&p, t), "Verse").is_empty());
    assert_no_doubling(&p, t);
}

#[test]
fn f5_time_inserted_before_a_section_keeps_its_clips_the_blocks() {
    let (mut p, t) = song(&[("Intro", 4), ("Verse", 8)]);
    let fresh = from_sections(&p, t, lib(), DEFAULT_STYLE);
    lay(&mut p, &fresh, None, &[]);
    let mut next = p.next_id;
    let mut ids = || {
        next += 1;
        next
    };
    let bar = p.time_signature.ticks_per_bar();
    // Two bars inserted inside the intro: the verse and its clips move together.
    let cmd = crate::ripple::insert_time(&p, bar, Ticks(bar.0 * 2), &mut ids).unwrap();
    p.next_id = next + 1;
    cmd.apply(&mut p).unwrap();
    let q = part(&p, t);
    let verse = p.sections[1].id;
    for l in q.laid.iter().filter(|l| l.section == verse) {
        let c = p.track(t).unwrap().clip(l.clip).unwrap();
        assert!(
            !q.edited(&p, c),
            "moved by ripple, not by hand: {:?}",
            c.start
        );
    }
    let plan = lay(&mut p, &q, Some("Verse"), &[]);
    assert!(plan.kept.is_empty() && plan.held.is_empty(), "{plan:?}");
    assert_no_doubling(&p, t);
}

#[test]
fn c2_a_clip_grown_over_a_fill_leaves_the_fill_what_is_free_and_says_so() {
    let (mut p, t) = song(&[("Verse", 8)]);
    let mut q = from_sections(&p, t, lib(), DEFAULT_STYLE);
    let meter = p.time_signature;
    q.blocks[0].fill = FillPlan {
        every: 4,
        length: FillLength::Bar,
        crash: false,
    };
    q.blocks[0].fills = fills_for(
        lib(),
        &q.blocks[0].groove.meta.style.clone(),
        meter,
        FillLength::Bar,
    );
    lay(&mut p, &q, None, &[]);
    let bar = meter.ticks_per_bar();
    // The clip before the first fill grown half a bar into it (a drop that grew it).
    let before = part(&p, t)
        .laid
        .iter()
        .find(|l| record_start(&p, l).unwrap() + l.length == Ticks(bar.0 * 3))
        .unwrap()
        .clip;
    p.track_mut(t).unwrap().clip_mut(before).unwrap().length += Ticks(bar.0 / 2);
    let fresh = part(&p, t);
    let plan = lay(&mut p, &fresh, Some("Verse"), &[]);
    assert_no_doubling(&p, t);
    assert!(!plan.held.is_empty(), "what could not be laid is said");
    // The fill's free half is laid, ending on its bar.
    assert!(
        p.track(t)
            .unwrap()
            .clips
            .iter()
            .any(|c| c.start == Ticks(bar.0 * 3 + bar.0 / 2)
                && c.start + c.length == Ticks(bar.0 * 4))
    );
}

#[test]
fn f12_a_long_section_name_finds_its_block() {
    let long = "Verse ".repeat(20);
    let (mut p, t) = song(&[(long.as_str(), 4), (long.as_str(), 4)]);
    let q = from_sections(&p, t, lib(), DEFAULT_STYLE);
    assert_eq!(q.blocks.len(), 1);
    assert!(q.is_valid());
    lay(&mut p, &q, None, &[]);
    let bar = p.time_signature.ticks_per_bar();
    let covered: i64 = p.track(t).unwrap().clips.iter().map(|c| c.length.0).sum();
    assert_eq!(covered, bar.0 * 8, "both long-named sections have drums");
}

#[test]
fn f9_a_deleted_track_takes_its_part_and_undo_brings_both_back() {
    let (p, t) = song(&[("Verse", 4)]);
    let mut bus = CommandBus::new(p);
    let q = from_sections(bus.project(), t, lib(), DEFAULT_STYLE);
    let (cmd, next, _) = lay_command(bus.project(), &q, None, &[], &Naming::plain());
    bus.reserve_ids(next);
    bus.execute(cmd.unwrap(), Origin::User).unwrap();
    let with = bus.project().clone();
    bus.execute(Command::RemoveTrack { id: t }, Origin::User)
        .unwrap();
    assert!(bus.project().drum_parts.is_empty());
    bus.undo();
    assert_eq!(bus.project(), &with);
    bus.redo();
    assert!(bus.project().drum_parts.is_empty());
    // A part left behind by an older build can always be taken away.
    let mut orphan = with.clone();
    orphan.tracks.clear();
    assert!(Command::SetDrumPart {
        track: t,
        part: None
    }
    .apply(&mut orphan)
    .is_ok());
}

#[test]
fn c8_a_renamed_section_carries_its_block_and_its_settings() {
    let (mut p, t) = song(&[("Verse", 4), ("Chorus", 4), ("Verse", 4)]);
    let mut q = from_sections(&p, t, lib(), DEFAULT_STYLE);
    q.blocks[0].vary = 2;
    lay(&mut p, &q, None, &[]);
    // The last verse renamed «Bridge»: a copy of the verse's block (Vary +2) takes the name.
    let id = p.sections[2].id;
    rename_section(&p, id, "Bridge")
        .unwrap()
        .apply(&mut p)
        .unwrap();
    let now = part(&p, t);
    assert_eq!(now.block("Bridge").unwrap().vary, 2);
    assert!(now.block("Verse").is_some());
    // The first verse, alone now, renamed «Intro»: the block itself is renamed.
    let id = p.sections[0].id;
    rename_section(&p, id, "Intro")
        .unwrap()
        .apply(&mut p)
        .unwrap();
    let now = part(&p, t);
    assert!(now.block("Verse").is_none() && now.block("Intro").unwrap().vary == 2);
    // Every clip still belongs to a block; laying any block takes nothing it does not lay.
    let n = p.track(t).unwrap().clips.len();
    lay(&mut p, &now, Some("Bridge"), &[]);
    assert_eq!(p.track(t).unwrap().clips.len(), n);
    assert_no_doubling(&p, t);
}

#[test]
fn c8_a_section_with_no_block_keeps_its_clips() {
    let (mut p, t) = song(&[("Verse", 4), ("Chorus", 4)]);
    let fresh = from_sections(&p, t, lib(), DEFAULT_STYLE);
    lay(&mut p, &fresh, None, &[]);
    let mut s = p.sections[0].clone();
    s.name = "Solo".into();
    Command::Arrange(ArrangeCommand::SetSection { section: s })
        .apply(&mut p)
        .unwrap();
    let n = p.track(t).unwrap().clips.len();
    let fresh = part(&p, t);
    lay(&mut p, &fresh, None, &[]);
    assert_eq!(
        p.track(t).unwrap().clips.len(),
        n,
        "nothing taken without a replacement"
    );
}

#[test]
fn c5_laid_clips_take_the_callers_names() {
    let (mut p, t) = song(&[("Verse", 4)]);
    let q = from_sections(&p, t, lib(), DEFAULT_STYLE);
    let naming = Naming {
        groove: |g| format!("«{}»", g.id),
        crash: "Platillo".into(),
    };
    let (cmd, next, _) = lay_command(&p, &q, None, &[], &naming);
    run(&mut p, cmd, next);
    assert!(p
        .track(t)
        .unwrap()
        .clips
        .iter()
        .all(|c| c.name.starts_with('«')));
}

#[test]
fn f8_one_kit_map_a_sampler_naming_only_its_shaker_plays_its_kick_on_36() {
    let mut p = Project::new("GM");
    let mut t = p.make_track("Sampler");
    t.score.drum_names = vec![crate::notation::DrumName {
        key: 82,
        name: "Shaker".into(),
    }];
    let map = crate::drumgroove_kit::for_track(&t);
    assert_eq!(map.key(crate::drumgroove::Role::Kick), Some(36));
    assert_eq!(map.key(crate::drumgroove::Role::Shaker), Some(82));
    assert_eq!(
        kit_map(&t).key(crate::drumgroove::Role::Snare),
        map.key(crate::drumgroove::Role::Snare)
    );
    p.tracks.push(t);
}

#[test]
fn a_crafted_one_tick_groove_is_refused_not_laid() {
    let (p, t) = song(&[("Verse", 64)]);
    let mut q = from_sections(&p, t, lib(), DEFAULT_STYLE);
    q.blocks[0].groove.length = Ticks(1);
    let (cmd, _, plan) = lay_command(&p, &q, None, &[], &Naming::plain());
    assert!(cmd.is_none());
    assert_eq!(plan.refused, Some("drum_song.refused.groove"));
    let mut bad = p.clone();
    bad.drum_parts.push(q);
    assert_eq!(repair(&mut bad), 1);
    assert!(bad.drum_parts[0].blocks.is_empty());
}
