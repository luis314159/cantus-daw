//! Sidechain from the selection (round 45, `looks`, ADR 0177 §6; the owner's answer to the
//! FL study, item 9). FL's strip menu has *Selected tracks to this track ▸ Sidechain* and
//! *This track to selected tracks ▸ Sidechain*; Cantus keyed a strip only by an Alt-drag per
//! strip (n gestures for n strips). Two rows of the strip's menu now do it, each one undo
//! step (one batch of commands that already exist, so the undo fuzz's batch arm holds it):
//!
//! - *Sidechain the selected strips to this one*: every other selected strip keys this one.
//! - *This strip to the selected ones*: this strip keys every other selected strip.
//!
//! **What a key lands on**, for each (source, host): an insert of the host that takes a key
//! and is not keyed yet, in chain order, each used once; one already keyed from the source
//! counts as done; with none left, a ducking Comprimo goes in at the end of the host's
//! chain, keyed from the source (as the Alt-drag onto a strip with nothing to key does). A
//! pair the routing refuses (a loop, the master as a source, a full chain) is skipped; the
//! rest still land.

use crate::app::CantusApp;
use cantus_core::routing::RouteKind;
use cantus_core::{Command, EffectId, EffectSlot, Project, StripId, MAX_INSERTS};

/// The batch that keys each `(source, host)` of `pairs`, `slot` making a fresh ducking
/// insert where a host has nothing left to key. `None` when nothing would change.
pub fn plan(
    project: &Project,
    pairs: &[(StripId, StripId)],
    mut slot: impl FnMut() -> EffectSlot,
    label: &str,
) -> Option<Command> {
    // Per host: the inserts used by this batch, and how many it adds.
    let mut used: Vec<(StripId, Vec<EffectId>, usize)> = Vec::new();
    let mut commands = Vec::new();
    for &(from, host) in pairs {
        if from == host || from.is_master() {
            continue;
        }
        let Some(chain) = project.effects_of(host) else {
            continue;
        };
        if chain.iter().any(|e| e.sidechain == Some(from)) {
            continue; // already keyed from it
        }
        let entry = match used.iter().position(|u| u.0 == host) {
            Some(i) => i,
            None => {
                used.push((host, Vec::new(), 0));
                used.len() - 1
            }
        };
        let free = chain.iter().find(|e| {
            e.spec.takes_sidechain()
                && e.sidechain.is_none()
                && !used[entry].1.contains(&e.id)
                && project
                    .route_check(from, host, RouteKind::Key(Some(e.id)))
                    .is_ok()
        });
        match free {
            Some(e) => {
                used[entry].1.push(e.id);
                commands.push(Command::SetEffectSidechain {
                    strip: host,
                    effect: e.id,
                    source: Some(from),
                });
            }
            None => {
                let index = chain.len() + used[entry].2;
                if index >= MAX_INSERTS
                    || project
                        .route_check(from, host, RouteKind::Key(None))
                        .is_err()
                {
                    continue;
                }
                let s = slot();
                let effect = s.id;
                used[entry].2 += 1;
                commands.push(Command::InsertEffect {
                    strip: host,
                    index,
                    slot: Box::new(s),
                });
                commands.push(Command::SetEffectSidechain {
                    strip: host,
                    effect,
                    source: Some(from),
                });
            }
        }
    }
    (!commands.is_empty()).then(|| Command::Batch {
        label_key: label.to_string(),
        commands,
    })
}

impl CantusApp {
    /// The selected strips other than `id`, in the desk's order.
    fn others_selected(&self, id: StripId) -> Vec<StripId> {
        self.strip_selection()
            .into_iter()
            .filter(|s| *s != id)
            .collect()
    }

    /// *Sidechain the selected strips to this one*: every other selected strip keys `host`.
    /// One undo step; whether anything changed.
    pub fn key_selection_into(&mut self, host: StripId) -> bool {
        let pairs: Vec<_> = self
            .others_selected(host)
            .into_iter()
            .map(|from| (from, host))
            .collect();
        self.run_keys(&pairs, "cmd.key_selection_here")
    }

    /// *This strip to the selected ones*: `source` keys every other selected strip. One
    /// undo step; whether anything changed.
    pub fn key_into_selection(&mut self, source: StripId) -> bool {
        let pairs: Vec<_> = self
            .others_selected(source)
            .into_iter()
            .map(|host| (source, host))
            .collect();
        self.run_keys(&pairs, "cmd.key_to_selection")
    }

    fn run_keys(&mut self, pairs: &[(StripId, StripId)], label: &str) -> bool {
        // The fresh inserts are made first (each takes a new id), then the plan reads the
        // project; unused ones are dropped.
        let mut spare: Vec<EffectSlot> = (0..pairs.len())
            .map(|_| self.ducking_compressor())
            .collect();
        spare.reverse();
        let cmd = plan(
            self.project(),
            pairs,
            || spare.pop().expect("one per pair"),
            label,
        );
        cmd.is_some_and(|c| self.exec(c))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::{EffectKind, EffectSpec};

    fn project(n: usize) -> Project {
        let mut p = Project::default();
        for i in 0..n {
            p.strips
                .push(cantus_core::MixerStrip::fresh(StripId(i as u64 + 1)));
        }
        p
    }

    fn comp(id: u64) -> EffectSlot {
        EffectSlot {
            id: EffectId(id),
            bypass: false,
            spec: EffectSpec::new(EffectKind::Compressor),
            mix: 1.0,
            sidechain: None,
            midi_from: None,
        }
    }

    #[test]
    fn a_free_keyable_insert_is_keyed_and_a_bare_strip_gets_a_ducker() {
        let mut p = project(3);
        p.strips[0].effects.push(comp(100)); // S0 has a compressor
        let (a, b, c) = (p.strips[0].id, p.strips[1].id, p.strips[2].id);
        let mut next = 500;
        let cmd = plan(
            &p,
            &[(b, a), (c, a)],
            || {
                next += 1;
                comp(next)
            },
            "cmd.key_selection_here",
        )
        .expect("a batch");
        let Command::Batch {
            commands,
            label_key,
        } = cmd
        else {
            panic!("a batch")
        };
        assert_eq!(label_key, "cmd.key_selection_here");
        // B keys the existing compressor; C, with it taken, gets a new one at the end.
        assert!(matches!(
            commands[0],
            Command::SetEffectSidechain { strip, effect: EffectId(100), source: Some(s) } if strip == a && s == b
        ));
        assert!(
            matches!(&commands[1], Command::InsertEffect { strip, index: 1, .. } if *strip == a)
        );
        assert!(matches!(
            commands[2],
            Command::SetEffectSidechain { strip, effect: EffectId(501), source: Some(s) } if strip == a && s == c
        ));
    }

    #[test]
    fn a_strip_already_keyed_from_the_source_and_itself_are_skipped() {
        let mut p = project(2);
        let (a, b) = (p.strips[0].id, p.strips[1].id);
        let mut k = comp(100);
        k.sidechain = Some(b);
        p.strips[0].effects.push(k);
        assert!(plan(&p, &[(b, a), (a, a)], || comp(9), "x").is_none());
    }
}
