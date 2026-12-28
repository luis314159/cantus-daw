//! r45:roll-views — playing a technique live (ADR 0172; BACKLOG §3e "Playing it live"):
//! while recording, a track's key-switch zone (its score settings' `live.keys`) latches a
//! technique until another zone key is pressed — the zone's ordinario key clears it — and a
//! pedal (a controller held at half or more) adds its technique while it is down. The zone's
//! keys are never recorded as notes; every note recorded meanwhile carries what was chosen
//! at its note-on (Cubase's *remote keys*, Reaticulate's latching groups).
//!
//! Pure state, no I/O: the recorder's frame goes through [`LiveTech::frame`] before the
//! notes are paired, and the finished notes take their techniques by their note-on.

use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use cantus_core::notation::LiveTech as Settings;
use cantus_core::play_profile::{NoteTech, Tech, TechId};
use cantus_core::{LaneKind, Ticks, TrackId};
use cantus_engine::{ControlInput, NoteInput};
use std::collections::HashMap;

/// One track's live choice.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
struct Held {
    latched: Option<TechId>,
    pedal: bool,
}

/// What each track's zone and pedal have chosen, and the techniques of the notes played
/// while recording, by their note-on.
#[derive(Debug, Default)]
pub struct LiveTech {
    held: HashMap<TrackId, Held>,
    /// (note-on tick, pitch) → the track whose choice it was and the techniques chosen then
    /// (every armed track records the same input; only the chooser's take keeps them).
    born: HashMap<(i64, u8), (TrackId, NoteTech)>,
}

/// The most notes whose techniques are remembered between frames (a long take's).
const MAX_BORN: usize = 65_536;

impl LiveTech {
    pub fn clear(&mut self) {
        self.held.clear();
        self.born.clear();
    }

    /// fix-ui (review A-H2) — a take starts: the notes of the last one are forgotten, each
    /// track's latch and pedal are **kept** (what the player chose before pressing record is
    /// what he hears, and so what the take carries).
    pub fn clear_take(&mut self) {
        self.born.clear();
    }

    /// fix-ui (review A-H2) — the engine's live choice for `track` (its
    /// `EngineEvent::LiveChoice`, sent on every change, recording or not): `latched` the
    /// zone's technique (`TechId::NONE` the ordinario), `pedal` whether the pedal is down.
    pub fn sync(&mut self, track: TrackId, latched: TechId, pedal: bool) {
        let h = self.held.entry(track).or_default();
        h.latched = (!latched.is_none()).then_some(latched);
        h.pedal = pedal;
    }

    /// The techniques `track`'s live choice gives a note now (its latch, and its pedal's
    /// technique while the pedal is down), `None` when nothing is chosen.
    pub fn current(&self, track: TrackId, settings: Option<&Settings>) -> Option<NoteTech> {
        let s = settings?;
        let h = self.held.get(&track).copied().unwrap_or_default();
        let mut t = NoteTech::EMPTY;
        if let Some(id) = h.latched {
            t = t.with(Tech::of(id));
        }
        if h.pedal {
            if let Some(id) = s.pedal.as_ref().and_then(|p| TechId::parse(&p.tech)) {
                t = t.with(Tech::of(id));
            }
        }
        t.non_empty()
    }

    /// fix-ui (review A-H2) — MPE notes (recorded by channel, past the zone's keys) take the
    /// live track's choice as it stands.
    pub fn mark_mpe(
        &self,
        notes: &mut [crate::recording::RecordedNote],
        track: Option<TrackId>,
        settings: Option<&Settings>,
    ) {
        let Some(track) = track else {
            return;
        };
        let Some(t) = self.current(track, settings) else {
            return;
        };
        for n in notes.iter_mut().filter(|n| n.tech.is_none()) {
            n.tech = Some((track, t));
        }
    }

    /// The live choice the UI holds for `track`: its latch and its pedal.
    pub fn choice(&self, track: TrackId) -> (Option<TechId>, bool) {
        let h = self.held.get(&track).copied().unwrap_or_default();
        (h.latched, h.pedal)
    }

    /// A frame of input: the zone keys and the pedal update each track's choice, in time
    /// order with the notes; the notes left (the zone's keys taken out) are returned, and each
    /// note-on played with a choice remembers it. `settings` gives a track's live settings.
    pub fn frame<'s>(
        &mut self,
        notes: &[NoteInput],
        controls: &[ControlInput],
        settings: impl Fn(TrackId) -> Option<&'s Settings>,
    ) -> Vec<NoteInput> {
        // Controls and notes in time order; at one tick, a pedal before the notes.
        let mut order: Vec<(i64, bool, usize)> = controls
            .iter()
            .enumerate()
            .map(|(i, c)| (c.tick.0, false, i))
            .chain(notes.iter().enumerate().map(|(i, n)| (n.tick.0, true, i)))
            .collect();
        order.sort_by_key(|(t, is_note, i)| (*t, *is_note, *i));
        let mut out = Vec::with_capacity(notes.len());
        for (_, is_note, i) in order {
            if !is_note {
                let c = &controls[i];
                let Some(s) = settings(c.track) else { continue };
                if let (Some(p), LaneKind::Cc(cc)) = (&s.pedal, c.kind) {
                    if p.cc == cc {
                        self.held.entry(c.track).or_default().pedal = c.value >= 0.5;
                    }
                }
                continue;
            }
            let n = notes[i];
            let Some(s) = settings(n.track) else {
                out.push(n);
                continue;
            };
            if let Some(k) = s.keys.iter().find(|k| k.key == n.pitch) {
                if n.velocity > 0 {
                    self.held.entry(n.track).or_default().latched =
                        k.tech.as_deref().and_then(TechId::parse);
                }
                continue;
            }
            if n.velocity > 0 {
                let h = self.held.get(&n.track).copied().unwrap_or_default();
                let mut t = NoteTech::EMPTY;
                if let Some(id) = h.latched {
                    t = t.with(Tech::of(id));
                }
                if h.pedal {
                    if let Some(id) = s.pedal.as_ref().and_then(|p| TechId::parse(&p.tech)) {
                        t = t.with(Tech::of(id));
                    }
                }
                if let Some(t) = t.non_empty() {
                    if self.born.len() < MAX_BORN {
                        self.born.insert((n.tick.0, n.pitch), (n.track, t));
                    }
                }
            }
            out.push(n);
        }
        out
    }

    /// Whether a controller is a track's live pedal: a choice, never recorded as a lane.
    pub fn is_pedal(c: &ControlInput, settings: Option<&Settings>) -> bool {
        matches!((settings.and_then(|s| s.pedal.as_ref()), c.kind),
            (Some(p), LaneKind::Cc(cc)) if p.cc == cc)
    }

    /// The techniques a note played at `start` on `pitch` was born with.
    pub fn of(&self, start: Ticks, pitch: u8) -> Option<NoteTech> {
        self.born.get(&(start.0, pitch)).map(|(_, t)| *t)
    }

    /// Give each recorded note the techniques it was born with.
    pub fn mark(&self, notes: &mut [crate::recording::RecordedNote]) {
        if self.born.is_empty() {
            return;
        }
        for n in notes {
            if n.tech.is_none() {
                n.tech = self.born.get(&(n.start.0, n.pitch)).copied();
            }
        }
    }
}

/// The live zone's starting keys offered (C-1, C0, C1, C6, C7), and the pedals.
const ZONE_STARTS: [u8; 5] = [0, 12, 24, 84, 96];
const PEDALS: [u8; 3] = [64, 66, 67];

/// The zone a track's profile gets from `start`: the ordinario, then each technique the
/// instrument offers, one key each.
pub fn zone_from(start: u8, techs: &[TechId]) -> Vec<cantus_core::notation::LiveKey> {
    std::iter::once(None)
        .chain(techs.iter().map(|t| Some(t.name())))
        .take(cantus_core::notation::MAX_LIVE_KEYS)
        .enumerate()
        .filter_map(|(i, tech)| {
            let key = start as usize + i;
            (key <= 127).then_some(cantus_core::notation::LiveKey {
                key: key as u8,
                tech,
            })
        })
        .collect()
}

/// A pedal row's words: its controller and its technique — a hosted map's own technique by
/// the name its map gives it (fix-ui, review B-L4: it was blank).
pub fn pedal_label(
    cc: u8,
    id: TechId,
    map: Option<&cantus_core::play_profile_map::TechMap>,
) -> String {
    let name = crate::views::piano_roll::tech::tech_name(id, map);
    crate::i18n::tf("roll_views.live.pedal", &[("cc", &cc), ("tech", &name)])
}

/// The roll's toolbar field for playing techniques live (shown when the instrument offers
/// any): where the zone starts (or none) and what the pedal holds; each a command on the
/// track's score settings.
pub fn toolbar(
    app: &mut crate::app::CantusApp,
    ui: &mut egui::Ui,
    bar: &mut crate::views::clips_chrome::Toolbar,
    id: egui::Id,
    track: TrackId,
) {
    use crate::i18n::t;
    let Some(tr) = app.project().track(track) else {
        return;
    };
    let profile = cantus_core::play_profile_inst::track_profile(tr); // r47:drummer
    if profile.techs.is_empty() {
        return;
    }
    let st = tr.score.clone();
    let start = st.live.as_ref().and_then(|l| l.keys.first()).map(|k| k.key);
    let value = match start {
        Some(k) => crate::note_names::name(k),
        None => t("roll_views.live.off"),
    };
    let Some(r) = bar.field(
        ui,
        id.with("live"),
        Some(&t("roll_views.live")),
        &value,
        64.0,
        || t("roll_views.live_tip"),
    ) else {
        return;
    };
    egui::Popup::menu(&r)
        .frame(egui::Frame::NONE)
        .show_fit(|ui| {
            if menu(app, ui, track) {
                ui.close();
            }
        });
}

/// The field's menu: the key-switch zone's start and the pedal's technique; `true` when an
/// entry was taken (a function of its own since r48:drum: the calm drum grid's "⋯" has it).
pub fn menu(app: &mut crate::app::CantusApp, ui: &mut egui::Ui, track: TrackId) -> bool {
    use crate::i18n::t;
    use crate::kit::menu::{Check, Item};
    use crate::kit::text::Src;
    let Some(tr) = app.project().track(track) else {
        return false;
    };
    let profile = cantus_core::play_profile_inst::track_profile(tr); // r47:drummer
    let st = tr.score.clone();
    let map = tr.tech_map.as_deref().cloned();
    let start = st.live.as_ref().and_then(|l| l.keys.first()).map(|k| k.key);
    {
        let mut labels: Vec<String> = vec![t("roll_views.live.off")];
        labels.extend(ZONE_STARTS.iter().map(|k| {
            crate::i18n::tf(
                "roll_views.live.zone",
                &[("key", &crate::note_names::name(*k))],
            )
        }));
        let pedal = st.live.as_ref().and_then(|l| l.pedal.as_ref());
        for cc in PEDALS {
            for tid in profile.techs.iter().take(6) {
                labels.push(pedal_label(cc, *tid, map.as_ref()));
            }
        }
        let mut items: Vec<Item<'_>> = Vec::new();
        for (i, l) in labels.iter().enumerate() {
            let checked = match i {
                0 => start.is_none(),
                i if i <= ZONE_STARTS.len() => start == Some(ZONE_STARTS[i - 1]),
                i => {
                    let k = i - 1 - ZONE_STARTS.len();
                    let n = profile.techs.len().min(6);
                    pedal.is_some_and(|p| {
                        p.cc == PEDALS[k / n] && p.tech == profile.techs[k % n].name()
                    })
                }
            };
            items.push(Item::Action {
                label: Src::Str(l),
                check: Check::Radio(checked),
                shortcut: None,
                submenu: false,
                enabled: true,
            });
        }
        let (_, clicks) = crate::kit::widgets::menu_list(ui, &items, 220.0);
        if let Some(i) = clicks.clicked {
            let mut s2 = st.clone();
            let mut live = s2.live.clone().unwrap_or_default();
            match i {
                0 => live.keys.clear(),
                i if i <= ZONE_STARTS.len() => {
                    live.keys = zone_from(ZONE_STARTS[i - 1], &profile.techs)
                }
                i => {
                    let k = i - 1 - ZONE_STARTS.len();
                    let n = profile.techs.len().min(6);
                    let p = cantus_core::notation::LivePedal {
                        cc: PEDALS[k / n],
                        tech: profile.techs[k % n].name(),
                    };
                    live.pedal = if pedal == Some(&p) { None } else { Some(p) };
                }
            }
            s2.live = (!live.keys.is_empty() || live.pedal.is_some()).then_some(live);
            app.set_track_score(track, s2);
        }
        clicks.clicked.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::notation::{LiveKey, LivePedal};
    use cantus_core::play_profile::tech;

    fn on(t: i64, p: u8) -> NoteInput {
        NoteInput {
            track: TrackId(1),
            tick: Ticks(t),
            pitch: p,
            velocity: 100,
            release: 0,
        }
    }
    fn off(t: i64, p: u8) -> NoteInput {
        NoteInput {
            velocity: 0,
            ..on(t, p)
        }
    }
    fn cc(t: i64, n: u8, v: f32) -> ControlInput {
        ControlInput {
            track: TrackId(1),
            tick: Ticks(t),
            kind: LaneKind::Cc(n),
            value: v,
        }
    }
    fn zone() -> Settings {
        Settings {
            keys: vec![
                LiveKey {
                    key: 24,
                    tech: None,
                },
                LiveKey {
                    key: 25,
                    tech: Some("palm_mute".into()),
                },
                LiveKey {
                    key: 26,
                    tech: Some("dead_note".into()),
                },
            ],
            pedal: Some(LivePedal {
                cc: 64,
                tech: "harmonic".into(),
            }),
        }
    }

    #[test]
    fn zone_keys_latch_and_are_never_recorded() {
        let s = zone();
        let mut lt = LiveTech::default();
        let notes = [
            on(0, 25),
            off(10, 25),
            on(20, 40),
            off(100, 40),
            on(120, 24),
            on(130, 45),
            off(200, 45),
        ];
        let out = lt.frame(&notes, &[], |_| Some(&s));
        assert!(
            out.iter().all(|n| n.pitch != 24 && n.pitch != 25),
            "{out:?}"
        );
        assert_eq!(out.len(), 4);
        assert_eq!(lt.of(Ticks(20), 40), Some(NoteTech::of(tech::PALM_MUTE)));
        // The ordinario key cleared it.
        assert_eq!(lt.of(Ticks(130), 45), None);
    }

    #[test]
    fn the_pedal_adds_its_technique_while_down_in_time_order() {
        let s = zone();
        let mut lt = LiveTech::default();
        let notes = [on(0, 26), on(10, 50), on(30, 52), on(60, 55)];
        let controls = [cc(20, 64, 1.0), cc(50, 64, 0.0), cc(5, 1, 1.0)];
        lt.frame(&notes, &controls, |_| Some(&s));
        let dead = NoteTech::of(tech::DEAD_NOTE);
        assert_eq!(lt.of(Ticks(10), 50), Some(dead));
        assert_eq!(
            lt.of(Ticks(30), 52),
            Some(dead.with(Tech::of(tech::HARMONIC)))
        );
        assert_eq!(lt.of(Ticks(60), 55), Some(dead));
    }

    #[test]
    fn a_zone_from_a_key_is_the_ordinario_then_each_technique() {
        let z = super::zone_from(24, &[tech::PALM_MUTE, tech::DEAD_NOTE]);
        assert_eq!(z.len(), 3);
        assert_eq!((z[0].key, z[0].tech.clone()), (24, None));
        assert_eq!(z[2].tech.as_deref(), Some("dead_note"));
        let s = Settings {
            keys: z,
            pedal: None,
        };
        assert!(s.is_valid());
        // Never past the keyboard's top.
        assert_eq!(
            super::zone_from(126, &[tech::PALM_MUTE, tech::DEAD_NOTE]).len(),
            2
        );
    }

    #[test]
    fn a_hosted_maps_own_technique_names_its_pedal_row() {
        use cantus_core::play_profile_map::{OwnTech, TechMap};
        let map = TechMap {
            own: vec![OwnTech {
                n: 3,
                name: "Harmonics FX".into(),
                group: 0,
            }],
            ..Default::default()
        };
        let label = pedal_label(64, TechId::user(3), Some(&map));
        assert!(label.contains("Harmonics FX"), "{label}");
        assert!(
            pedal_label(64, tech::PALM_MUTE, None).contains(&crate::i18n::t("roll.tech.palm_mute"))
        );
    }

    #[test]
    fn a_latch_synced_from_the_engine_survives_a_take_start() {
        let mut lt = LiveTech::default();
        lt.sync(TrackId(1), tech::PALM_MUTE, true);
        lt.clear_take();
        assert_eq!(lt.choice(TrackId(1)), (Some(tech::PALM_MUTE), true));
        let s = zone();
        let out = lt.frame(&[on(5, 40)], &[], |_| Some(&s));
        assert_eq!(out.len(), 1);
        assert!(lt.of(Ticks(5), 40).is_some_and(|q| q.has(tech::PALM_MUTE)));
        lt.sync(TrackId(1), TechId::NONE, false);
        assert_eq!(lt.choice(TrackId(1)), (None, false));
    }

    #[test]
    fn a_track_without_live_settings_passes_through_untouched() {
        let mut lt = LiveTech::default();
        let notes = [on(0, 25), on(5, 40)];
        let out = lt.frame(&notes, &[cc(1, 64, 1.0)], |_| None);
        assert_eq!(out, notes.to_vec());
        assert_eq!(lt.of(Ticks(5), 40), None);
    }
}
