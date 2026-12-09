//! Inserts copied and pasted between strips (round 43, `polish`; the second sweep: there was
//! no way to copy an insert, a chain or a strip's effects to another strip — FL's mixer
//! saves and loads a track's state, Bitwig and Ableton copy devices between tracks).
//!
//! *Copy insert* and *Copy chain* keep the slots (their settings, bypass, dry/wet, key)
//! in the app's clipboard state; *Paste inserts* puts a copy of each at the end of the
//! strip's chain — of every selected strip when the strip is one of them — all as one
//! undo step; *Duplicate* puts a copy right after the insert. Each copy takes a new id;
//! a chain that would pass [`MAX_INSERTS`] takes what fits and says so. Built on
//! [`Command::InsertEffect`] in a [`Command::Batch`]: no new command, the undo fuzz's
//! arms already hold them.

use crate::app::CantusApp;
use crate::i18n::{t, tf};
use cantus_core::{Command, EffectId, EffectSlot, StripId, MAX_INSERTS};

impl CantusApp {
    /// Whether inserts are copied, ready to paste.
    pub fn inserts_copied(&self) -> usize {
        self.clipboard.inserts.len()
    }

    /// Keep a copy of `strip`'s insert `effect`.
    pub fn copy_insert(&mut self, strip: StripId, effect: EffectId) {
        let Some(slot) = self
            .project()
            .effects_of(strip)
            .and_then(|e| e.iter().find(|x| x.id == effect))
            .cloned()
        else {
            return;
        };
        self.clipboard.inserts = vec![slot];
        self.set_status(t("inserts.copied_one"));
    }

    /// Keep a copy of `strip`'s whole chain.
    pub fn copy_chain(&mut self, strip: StripId) {
        let chain = self
            .project()
            .effects_of(strip)
            .cloned()
            .unwrap_or_default();
        if chain.is_empty() {
            return;
        }
        let n = chain.len();
        self.clipboard.inserts = chain;
        self.set_status(tf("inserts.copied_chain", &[("n", &n)]));
    }

    /// The strips a paste on `strip` goes to: every selected strip when `strip` is one of
    /// them, else `strip` alone; never a VCA (it has no audio).
    fn paste_targets(&self, strip: StripId) -> Vec<StripId> {
        let sel = self.strip_selection();
        let mut to = if sel.contains(&strip) {
            sel
        } else {
            vec![strip]
        };
        to.retain(|s| !self.project().is_vca(*s));
        to
    }

    /// A copy of `slot` with a new id. A recorder's copy starts empty (r47:recorder): its
    /// takes are the original's recordings, whose files may be another project's (the
    /// clipboard outlives an open) — the settings travel, the takes stay where they were.
    fn fresh(&mut self, slot: &EffectSlot) -> EffectSlot {
        let id = self.bus.new_effect(slot.spec.kind).id;
        let mut copy = EffectSlot { id, ..slot.clone() };
        copy.spec.takes = None;
        copy
    }

    /// Paste the copied inserts at the end of `strip`'s chain (and every selected strip's
    /// when it is selected): one undo step. Returns how many inserts were placed.
    pub fn paste_inserts(&mut self, strip: StripId) -> usize {
        let copied = self.clipboard.inserts.clone();
        if copied.is_empty() {
            return 0;
        }
        let mut commands = Vec::new();
        let mut short = false;
        for to in self.paste_targets(strip) {
            let start = self.project().effects_of(to).map_or(0, Vec::len);
            let room = MAX_INSERTS.saturating_sub(start);
            short |= copied.len() > room;
            for (k, slot) in copied.iter().take(room).enumerate() {
                let slot = self.fresh(slot);
                commands.push(Command::InsertEffect {
                    strip: to,
                    index: start + k,
                    slot: Box::new(slot),
                });
            }
        }
        let n = commands.len();
        if n == 0 {
            self.set_error(t("inserts.full"));
            return 0;
        }
        let done = self.exec(Command::Batch {
            label_key: "cmd.paste_inserts".into(),
            commands,
        });
        if !done {
            return 0;
        }
        if short {
            self.set_error(t("inserts.full"));
        }
        n
    }

    /// A copy of `strip`'s insert `effect` right after it: one undo step.
    pub fn duplicate_insert(&mut self, strip: StripId, effect: EffectId) {
        let Some((index, slot)) = self.project().effects_of(strip).and_then(|e| {
            e.iter()
                .position(|x| x.id == effect)
                .map(|i| (i, e[i].clone()))
        }) else {
            return;
        };
        if self.project().effects_of(strip).map_or(0, Vec::len) >= MAX_INSERTS {
            self.set_error(t("inserts.full"));
            return;
        }
        let slot = self.fresh(&slot);
        self.exec(Command::InsertEffect {
            strip,
            index: index + 1,
            slot: Box::new(slot),
        });
    }
}
