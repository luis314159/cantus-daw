//! r46:drum-song — song blocks and *Vary* (ADR 0179): Vary's invariants on every built-in
//! groove (the backbeat and the downbeat kept, density monotonic in the amount, the same
//! seed the same notes), fills where asked ending on the bar, a shared block, a clip edited
//! by hand kept, the command's exact inverse.

use super::*;
use crate::arrange::{ArrangeCommand, Section, SectionId};
use crate::bus::CommandBus;
use crate::command::{Command, Origin};
use crate::drumgroove::{pulse, SectionKind};
use crate::drumgroove_lib::GrooveLib;
use crate::drumsong_vary::{vary, GHOST};
use crate::inst::{InstrumentKind, NativeSpec};
use crate::instrument::InstrumentSpec;

fn lib() -> &'static GrooveLib {
    GrooveLib::builtin()
}

fn grooves() -> Vec<&'static DrumGroove> {
    lib().all().iter().filter(|g| !g.is_fill()).collect()
}

#[test]
fn vary_keeps_the_backbeat_and_the_downbeat_at_every_amount() {
    for g in grooves() {
        let m = g.meta.meter;
        let (bar, p) = (m.ticks_per_bar().0, pulse(m).0);
        let must: Vec<_> = g
            .hits
            .iter()
            .filter(|h| {
                let x = h.at.0.rem_euclid(bar);
                x == 0
                    || matches!(h.role, Role::Snare | Role::SnareRim | Role::SnareCross)
                        && h.velocity >= GHOST
                        && x % p == 0
                        && (x / p) % 2 == 1
            })
            .collect();
        for a in -VARY_MAX..=VARY_MAX {
            let v = vary(g, a, 7);
            for h in &must {
                assert!(
                    v.hits.iter().any(|k| k.at == h.at && k.role == h.role),
                    "{} at {a}: lost {h:?}",
                    g.id
                );
            }
        }
    }
}

#[test]
fn vary_is_monotonic_in_density_and_the_same_seed_gives_the_same_notes() {
    for g in grooves() {
        let mut last = 0usize;
        for a in -VARY_MAX..=VARY_MAX {
            let v = vary(g, a, 11);
            assert!(
                v.hits.len() >= last,
                "{} at {a}: {} < {last}",
                g.id,
                v.hits.len()
            );
            last = v.hits.len();
            assert_eq!(v, vary(g, a, 11), "{} at {a}: not deterministic", g.id);
            assert!(v
                .hits
                .iter()
                .all(|h| h.at < g.length && h.at >= Ticks::ZERO));
        }
        assert_eq!(vary(g, 0, 3), *g, "0 is the groove as written");
    }
}

#[test]
fn simpler_drops_the_ghosts_and_busier_adds_them() {
    let ghosted = grooves()
        .into_iter()
        .find(|g| {
            g.hits
                .iter()
                .any(|h| h.role == Role::Snare && h.velocity < GHOST)
        })
        .expect("a groove with ghost notes");
    let s = vary(ghosted, -1, 1);
    assert!(!s
        .hits
        .iter()
        .any(|h| matches!(h.role, Role::Snare | Role::SnareRim) && h.velocity < GHOST));
    let plain = grooves()
        .into_iter()
        .find(|g| g.meta.meter.numerator == 4 && g.hits.iter().all(|h| h.velocity >= GHOST))
        .expect("a groove without ghosts");
    let b = vary(plain, 2, 1);
    assert!(b
        .hits
        .iter()
        .any(|h| h.role == Role::Snare && h.velocity < GHOST));
    assert!(b.hits.len() > plain.hits.len());
    // Different seeds choose differently somewhere in the library.
    assert!(grooves().iter().any(|g| vary(g, 1, 1) != vary(g, 1, 2)));
}

/// A song of named sections (bars) on a Tympanum track.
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

fn lay(p: &mut Project, part: &DrumPart) -> Plan {
    lay_some(p, part, None, &[])
}

/// Lay `part` (the block `only`, the clips `force` again) into `p`; the plan.
fn lay_some(p: &mut Project, part: &DrumPart, only: Option<&str>, force: &[ClipId]) -> Plan {
    let (cmd, next, plan) = lay_command(p, part, only, force, &Naming::plain());
    assert!(plan.refused.is_none(), "{:?}", plan.refused);
    p.next_id = p.next_id.max(next);
    if let Some(cmd) = cmd {
        cmd.apply(p).expect("laid");
    }
    plan
}

#[test]
fn a_part_from_sections_lays_each_block_under_its_sections_shared_by_name() {
    let (mut p, t) = song(&[("Intro", 4), ("Verse", 8), ("Chorus", 8), ("Verse", 8)]);
    let part = from_sections(&p, t, lib(), DEFAULT_STYLE);
    assert_eq!(
        part.blocks
            .iter()
            .map(|b| b.name.as_str())
            .collect::<Vec<_>>(),
        ["Intro", "Verse", "Chorus"]
    );
    assert_eq!(
        SectionKind::from_section_name(&part.blocks[2].name),
        Some(SectionKind::Chorus)
    );
    lay(&mut p, &part);
    let track = p.track(t).unwrap();
    let bar = p.time_signature.ticks_per_bar();
    // Every bar of the song has a clip; both verses' grooves are one linked group.
    let end = Ticks(bar.0 * 28);
    let mut covered = Ticks::ZERO;
    let mut clips: Vec<&Clip> = track.clips.iter().collect();
    clips.sort_by_key(|c| c.start);
    for c in &clips {
        assert_eq!(c.start, covered, "a gap or an overlap at {:?}", c.start);
        covered = c.start + c.length;
    }
    assert_eq!(covered, end);
    let verse_links: Vec<_> = clips
        .iter()
        .filter(|c| {
            (c.start >= Ticks(bar.0 * 4) && c.start < Ticks(bar.0 * 12))
                || c.start >= Ticks(bar.0 * 20)
        })
        .map(|c| c.link)
        .collect();
    assert!(verse_links
        .iter()
        .all(|l| l.is_some() && *l == verse_links[0]));
    assert!(crate::links::check(&p).is_ok());
}

#[test]
fn fills_every_four_bars_land_at_each_phrases_end_and_end_on_the_bar() {
    let (p, t) = song(&[("Verse", 8), ("Chorus", 8)]);
    let mut part = from_sections(&p, t, lib(), DEFAULT_STYLE);
    let meter = p.time_signature;
    for len in [FillLength::Bar, FillLength::Beat] {
        let b = &mut part.blocks[0];
        b.fill = FillPlan {
            every: 4,
            length: len,
            crash: true,
        };
        b.fills = fills_for(lib(), &b.groove.meta.style, meter, len);
        assert!(!b.fills.is_empty(), "the library has {len:?} fills");
        let mut q = p.clone();
        lay(&mut q, &part);
        let part_now = part_of(&q, t).unwrap();
        let bar = meter.ticks_per_bar();
        let fills: Vec<&LaidClip> = part_now
            .laid
            .iter()
            .filter(|l| l.kind == LaidKind::Fill)
            .collect();
        assert_eq!(fills.len(), 2, "{len:?}");
        for (k, f) in fills.iter().enumerate() {
            let phrase_end = Ticks(bar.0 * 4 * (k as i64 + 1));
            let start = record_start(&q, f).unwrap();
            assert_eq!(start + f.length, phrase_end, "ends on the bar");
            assert_eq!(f.length, len.ticks(meter));
        }
        // The crash on the downbeat after each fill: bar 5 and the chorus's first.
        let crashes: Vec<Ticks> = part_now
            .laid
            .iter()
            .filter(|l| l.kind == LaidKind::Crash)
            .filter_map(|l| record_start(&q, l))
            .collect();
        for k in [4i64, 8] {
            let at = Ticks(bar.0 * k);
            let opens = q.track(t).unwrap().clips.iter().any(|c| {
                c.start == at
                    && c.notes
                        .iter()
                        .any(|n| n.start == Ticks::ZERO && n.pitch == 49)
            });
            assert!(crashes.contains(&at) || opens, "no crash at bar {}", k + 1);
        }
        // Nothing in the chorus's block changed.
        let chorus: Vec<&LaidClip> = part_now
            .laid
            .iter()
            .filter(|l| l.block == "chorus")
            .collect();
        assert!(chorus.iter().all(|l| l.kind == LaidKind::Groove));
    }
}

#[test]
fn a_clip_edited_by_hand_stays_when_the_block_is_laid_again() {
    let (mut p, t) = song(&[("Verse", 8)]);
    let mut part = from_sections(&p, t, lib(), DEFAULT_STYLE);
    lay(&mut p, &part);
    let laid = part_of(&p, t).unwrap().clone();
    let target = laid.laid[1].clip;
    // Made its own and edited: one note moved.
    {
        let c = p.track_mut(t).unwrap().clip_mut(target).unwrap();
        c.link = None;
        c.notes[0].velocity = c.notes[0].velocity.saturating_sub(20).max(1);
    }
    let before = p.track(t).unwrap().clip(target).unwrap().clone();
    assert!(laid.edited(&p, &before));
    part.blocks[0].vary = 2;
    let mut part2 = laid.clone();
    part2.blocks = part.blocks.clone();
    let plan = lay(&mut p, &part2);
    assert_eq!(plan.kept, vec![target]);
    let after = p.track(t).unwrap();
    assert_eq!(
        after.clip(target),
        Some(&before),
        "the edited clip is as it was"
    );
    for c in &after.clips {
        if c.id != target {
            assert!(c.start + c.length <= before.start || c.start >= before.start + before.length);
        }
    }
    // *Back to the block's groove*: laid again by force.
    let now = part_of(&p, t).unwrap().clone();
    let plan = lay_some(&mut p, &now, Some("Verse"), &[target]);
    assert!(plan.kept.is_empty());
    assert!(p.track(t).unwrap().clip(target).is_none());
}

#[test]
fn laying_is_one_undo_step_back_to_the_bit() {
    let (p, t) = song(&[("Intro", 4), ("Verse", 8), ("Chorus", 8)]);
    let mut bus = CommandBus::new(p);
    let start = bus.project().clone();
    let part = from_sections(bus.project(), t, lib(), DEFAULT_STYLE);
    let (cmd, next, _) = lay_command(bus.project(), &part, None, &[], &Naming::plain());
    bus.reserve_ids(next);
    bus.execute(cmd.unwrap(), Origin::User).unwrap();
    assert!(bus.project().track(t).unwrap().clips.len() > 3);
    bus.undo();
    let mut back = bus.project().clone();
    back.next_id = start.next_id;
    assert_eq!(back, start);
}

#[test]
fn a_part_that_is_not_valid_is_refused() {
    let (mut p, t) = song(&[("Verse", 4)]);
    let mut part = from_sections(&p, t, lib(), DEFAULT_STYLE);
    part.blocks[0].vary = 9;
    let r = Command::SetDrumPart {
        track: t,
        part: Some(Box::new(part.clone())),
    }
    .apply(&mut p);
    assert!(r.is_err());
    part.blocks[0].vary = 0;
    part.blocks.push(part.blocks[0].clone());
    assert!(
        Command::SetDrumPart {
            track: t,
            part: Some(Box::new(part))
        }
        .apply(&mut p)
        .is_err(),
        "two blocks of one name"
    );
}
