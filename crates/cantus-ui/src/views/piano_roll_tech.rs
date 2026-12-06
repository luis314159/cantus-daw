//! r45:roll — the piano roll's techniques (ADR 0170): the technique brush (what a drawn note
//! takes; the last one stays chosen), the held keys while drawing (M a palm mute, X a dead
//! note — where the profile offers them), and copy and paste between instruments keeping what
//! the target offers and reporting the rest.

use crate::i18n::{t, tf};
use crate::kit;
use crate::kit::menu::{Check, Item};
use crate::kit::text::Src;
use cantus_core::model::Note;
use cantus_core::play_profile::{tech, Group, NoteTech, Tech, TechId};
use cantus_core::play_profile_inst::{Dropped, PlayProfile};
use cantus_core::play_profile_map::TechMap;

/// The track's playing profile (ADR 0170), built once per edit of the song.
pub fn profile(
    app: &mut crate::app::CantusApp,
    track: cantus_core::TrackId,
) -> std::sync::Arc<PlayProfile> {
    let rev = app.bus.revision();
    if let Some((r, t, p)) = &app.piano_roll.profile {
        if *r == rev && *t == track {
            return p.clone();
        }
    }
    let p = std::sync::Arc::new(
        app.project()
            .track(track)
            .map(|t| {
                cantus_core::play_profile_inst::profile_of(&t.instrument, t.tech_map.as_deref())
            })
            .unwrap_or_else(PlayProfile::plain),
    );
    app.piano_roll.profile = Some((rev, track, p.clone()));
    p
}

/// A technique's name in the interface's language (a track's own: its map's name).
pub fn tech_name(id: TechId, map: Option<&TechMap>) -> String {
    match id.name_key() {
        Some(k) => t(k),
        None => map
            .and_then(|m| m.own_name(id))
            .map(str::to_owned)
            .unwrap_or_else(|| id.name()),
    }
}

/// What the brush menu chose: a technique, or none (`Some(None)`); `None` when nothing was
/// clicked.
pub fn brush_menu(
    ui: &mut egui::Ui,
    profile: &PlayProfile,
    map: Option<&TechMap>,
    current: Option<TechId>,
) -> Option<Option<TechId>> {
    let names: Vec<String> = profile.techs.iter().map(|id| tech_name(*id, map)).collect();
    let mut items: Vec<Item<'_>> = vec![Item::Action {
        label: Src::Key("roll.brush.none"),
        check: Check::Radio(current.is_none()),
        shortcut: None,
        submenu: false,
        enabled: true,
    }];
    // Where each clickable item lands in `profile.techs` (the header bands take no clicks).
    let mut order: Vec<Option<TechId>> = vec![None];
    for g in Group::ALL {
        let ids: Vec<usize> = (0..profile.techs.len())
            .filter(|i| profile.techs[*i].group() == g)
            .collect();
        if ids.is_empty() {
            continue;
        }
        items.push(Item::Band(Src::Key(g.name_key())));
        order.push(None);
        for i in ids {
            items.push(Item::Action {
                label: Src::Str(&names[i]),
                check: Check::Radio(current == Some(profile.techs[i])),
                shortcut: match profile.techs[i] {
                    tech::PALM_MUTE => Some("M"),
                    tech::DEAD_NOTE => Some("X"),
                    _ => None,
                },
                submenu: false,
                enabled: true,
            });
            order.push(Some(profile.techs[i]));
        }
    }
    let (_, clicks) = kit::widgets::menu_list(ui, &items, 200.0);
    clicks.clicked.map(|i| order.get(i).copied().flatten())
}

/// The technique a held key asks for while drawing (M a palm mute, X a dead note), when the
/// profile offers it and no modifier is down.
pub fn held(ctx: &egui::Context, profile: &PlayProfile) -> Option<TechId> {
    ctx.input(|i| {
        if !i.modifiers.is_none() {
            return None;
        }
        if i.key_down(egui::Key::M) && profile.offers(tech::PALM_MUTE) {
            Some(tech::PALM_MUTE)
        } else if i.key_down(egui::Key::X) && profile.offers(tech::DEAD_NOTE) {
            Some(tech::DEAD_NOTE)
        } else {
            None
        }
    })
}

/// Whether the roll takes a bare key's action this frame (ADR 0170): the mixer's M (mute the
/// selected strip) is a palm mute while the pointer is over the roll's grid with a drawing
/// tool, on an instrument that plays one. X is bound bare to nothing.
pub fn takes(
    app: &crate::app::CantusApp,
    ctx: &egui::Context,
    action: crate::keymap::Action,
) -> bool {
    use super::Tool;
    if action != crate::keymap::Action::ToggleStripMute {
        return false;
    }
    let v = &app.piano_roll;
    if !matches!(v.tool, Tool::Draw | Tool::Paint) {
        return false;
    }
    let over = ctx
        .pointer_hover_pos()
        .is_some_and(|p| v.grid_rect.contains(p));
    over && v
        .profile
        .as_ref()
        .is_some_and(|(_, _, p)| p.offers(tech::PALM_MUTE))
}

/// The techniques a note drawn now is born with: the brush's, and a held key's over it.
pub fn born_with(brush: Option<TechId>, held: Option<TechId>) -> Option<NoteTech> {
    let mut n = NoteTech::EMPTY;
    for id in [brush, held].into_iter().flatten() {
        n = n.with(Tech::of(id));
    }
    n.non_empty()
}

/// Notes pasted on a track with this profile: each keeps what the profile offers; what it
/// drops is gathered for the report.
pub fn keep_on_paste(notes: &mut [Note], profile: &PlayProfile) -> Dropped {
    let mut all = Dropped::default();
    for n in notes.iter_mut() {
        if let Some(tq) = n.tech {
            let (kept, dropped) = profile.keep(&tq);
            n.tech = kept;
            all.merge(&dropped);
        }
    }
    all
}

/// The toast that reports what a paste dropped (`None` when it dropped nothing).
pub fn dropped_text(d: &Dropped, map: Option<&TechMap>) -> Option<String> {
    if d.is_empty() {
        return None;
    }
    let mut parts: Vec<String> = d.techs.iter().map(|id| tech_name(*id, map)).collect();
    if d.dir {
        parts.push(t("roll.paste.dir"));
    }
    if d.string {
        parts.push(t("roll.paste.string"));
    }
    Some(tf("roll.paste.dropped", &[("list", &parts.join(", "))]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::model::Project;
    use cantus_core::note_art::Bow;
    use cantus_core::time::Ticks;

    #[test]
    fn a_note_is_born_with_the_brush_and_the_held_key_over_it() {
        assert_eq!(born_with(None, None), None);
        let n = born_with(Some(tech::HARMONIC), Some(tech::PALM_MUTE)).unwrap();
        assert!(n.has(tech::HARMONIC) && n.has(tech::PALM_MUTE));
        let n = born_with(Some(tech::DEAD_NOTE), Some(tech::PALM_MUTE)).unwrap();
        assert!(
            n.has(tech::DEAD_NOTE) && n.has(tech::PALM_MUTE),
            "two groups"
        );
        let n = born_with(Some(tech::PALM_MUTE), Some(tech::PALM_MUTE)).unwrap();
        assert_eq!(n.iter().count(), 1);
    }

    #[test]
    fn a_paste_onto_a_piano_keeps_nothing_and_says_what_it_dropped() {
        let mut p = Project::new("p");
        let mut notes: Vec<Note> = (0..3)
            .map(|i| p.make_note(Ticks::beats(i), Ticks::QUARTER, 50, 100))
            .collect();
        let mut g = NoteTech::of(tech::PALM_MUTE);
        g.dir = Some(Bow::Down);
        notes[0].tech = Some(g);
        notes[1].tech = Some(NoteTech::of(tech::DEAD_NOTE));
        let d = keep_on_paste(&mut notes, &PlayProfile::piano());
        assert!(notes.iter().all(|n| n.tech.is_none()));
        assert_eq!(d.techs, vec![tech::PALM_MUTE, tech::DEAD_NOTE]);
        assert!(d.dir);
        let text = dropped_text(&d, None).unwrap();
        assert!(text.contains(&t("roll.tech.palm_mute")), "{text}");
        assert!(text.contains(&t("roll.tech.dead_note")), "{text}");
        assert_eq!(dropped_text(&Dropped::default(), None), None);
    }
}

/// The spreads the strum menu offers, ms.
const SPREADS: [f32; 4] = [8.0, 12.0, 20.0, 40.0];
/// The rhythm strips it offers: a folk pattern, quarters, eighths, with a chuck, chucks.
const STRIPS: [&str; 5] = ["D-DU-UDU", "D-D-D-D-", "DUDUDUDU", "D-DUXUDU", "X-X-X-X-"];

/// r45:roll — the toolbar's technique brush and strum tool (ADR 0170).
pub fn toolbar(
    app: &mut crate::app::CantusApp,
    ui: &mut egui::Ui,
    bar: &mut super::super::clips_chrome::Toolbar,
    id: egui::Id,
    track: cantus_core::TrackId,
    clip: cantus_core::ClipId,
) {
    let prof = profile(app, track);
    let map = app
        .project()
        .track(track)
        .and_then(|t| t.tech_map.as_deref().cloned());
    if !prof.techs.is_empty() {
        let value = app
            .piano_roll
            .brush
            .map_or_else(|| t("roll.brush.none"), |b| tech_name(b, map.as_ref()));
        let caption = t("roll.brush");
        if let Some(r) = bar.field(ui, id.with("brush"), Some(&caption), &value, 96.0, || {
            t("roll.brush.tip")
        }) {
            let current = app.piano_roll.brush;
            egui::Popup::menu(&r).frame(egui::Frame::NONE).show(|ui| {
                if let Some(pick) = brush_menu(ui, &prof, map.as_ref(), current) {
                    app.piano_roll.brush = pick;
                    ui.close();
                }
            });
        }
    }
    if !prof
        .tools
        .contains(&cantus_core::play_profile_inst::Tool::Strum)
    {
        return;
    }
    // The strip as its strokes (↓·↓↑·↑↓↑), never as the letters it is stored in.
    let value: String = super::strum::Stroke::parse(&app.piano_roll.strip)
        .iter()
        .map(|k| k.glyph())
        .collect();
    let caption = t("roll.strum");
    if let Some(r) = bar.field(ui, id.with("strum"), Some(&caption), &value, 84.0, || {
        t("roll.strum.tip")
    }) {
        egui::Popup::menu(&r).frame(egui::Frame::NONE).show(|ui| {
            if let Some(done) = strum_menu(app, ui, track, clip) {
                if done {
                    ui.close();
                }
            }
        });
    }
}

/// The strum menu; `Some(true)` when it did something that closes it.
fn strum_menu(
    app: &mut crate::app::CantusApp,
    ui: &mut egui::Ui,
    track: cantus_core::TrackId,
    clip: cantus_core::ClipId,
) -> Option<bool> {
    let spread_names: Vec<String> = SPREADS.iter().map(|v| format!("{v:.0} ms")).collect();
    let strip_names: Vec<String> = STRIPS
        .iter()
        .map(|s| {
            super::strum::Stroke::parse(s)
                .iter()
                .map(|k| k.glyph())
                .collect()
        })
        .collect();
    let v = &app.piano_roll;
    let mut items: Vec<Item<'_>> = Vec::new();
    fn act(label: Src<'_>, check: Check) -> Item<'_> {
        Item::Action {
            label,
            check,
            shortcut: None,
            submenu: false,
            enabled: true,
        }
    }
    items.push(act(Src::Key("roll.strum.down"), Check::Off));
    items.push(act(Src::Key("roll.strum.up"), Check::Off));
    items.push(Item::Band(Src::Key("roll.strum.spread")));
    for (i, n) in spread_names.iter().enumerate() {
        items.push(act(
            Src::Str(n),
            Check::Radio(v.strum.spread_ms == SPREADS[i]),
        ));
    }
    items.push(Item::Band(Src::Key("roll.strum.rhythm")));
    for (i, n) in strip_names.iter().enumerate() {
        items.push(act(Src::Str(n), Check::Radio(v.strip == STRIPS[i])));
    }
    items.push(Item::Separator);
    items.push(act(Src::Key("roll.strum.apply_rhythm"), Check::Off));
    let (_, clicks) = kit::widgets::menu_list(ui, &items, 220.0);
    let i = clicks.clicked?;
    let (n_s, n_r) = (SPREADS.len(), STRIPS.len());
    match i {
        0 | 1 => {
            let dir = if i == 0 {
                cantus_core::note_art::Bow::Down
            } else {
                cantus_core::note_art::Bow::Up
            };
            apply_strum(app, track, clip, dir);
            Some(true)
        }
        i if (3..3 + n_s).contains(&i) => {
            app.piano_roll.strum.spread_ms = SPREADS[i - 3];
            Some(false)
        }
        i if (4 + n_s..4 + n_s + n_r).contains(&i) => {
            app.piano_roll.strip = STRIPS[i - 4 - n_s].to_string();
            Some(false)
        }
        i if i == 5 + n_s + n_r => {
            apply_rhythm(app, track, clip);
            Some(true)
        }
        _ => None,
    }
}

/// The song's ticks a millisecond at its tempo.
fn ticks_per_ms(app: &crate::app::CantusApp) -> f64 {
    cantus_core::time::PPQ as f64 * app.project().tempo_bpm as f64 / 60_000.0
}

/// The selected notes of the clip.
fn selected(
    app: &crate::app::CantusApp,
    track: cantus_core::TrackId,
    clip: cantus_core::ClipId,
) -> Vec<Note> {
    let Some(c) = app.project().track(track).and_then(|t| t.clip(clip)) else {
        return Vec::new();
    };
    c.notes
        .iter()
        .filter(|n| app.selected_notes.contains(&n.id))
        .cloned()
        .collect()
}

/// Strum the selected chord (ADR 0170): one `SetNotes`, one undo step.
pub fn apply_strum(
    app: &mut crate::app::CantusApp,
    track: cantus_core::TrackId,
    clip: cantus_core::ClipId,
    dir: cantus_core::note_art::Bow,
) -> bool {
    let chord = selected(app, track, clip);
    if chord.len() < 2 {
        app.set_status(t("roll.strum.none"));
        return false;
    }
    let s = super::strum::Strum {
        dir,
        ..app.piano_roll.strum
    };
    let notes = super::strum::strum(&chord, &s, ticks_per_ms(app));
    app.exec(cantus_core::Command::SetNotes { track, clip, notes })
}

/// Fill the selection's span with the rhythm strip, a stroke a grid step (ADR 0170): the
/// selected notes are the chord; one `Batch`, one undo step.
pub fn apply_rhythm(
    app: &mut crate::app::CantusApp,
    track: cantus_core::TrackId,
    clip: cantus_core::ClipId,
) -> bool {
    use cantus_core::time::Ticks;
    let chord = selected(app, track, clip);
    if chord.is_empty() {
        app.set_status(t("roll.strum.none"));
        return false;
    }
    let from = chord.iter().map(|n| n.start).min().unwrap_or(Ticks::ZERO);
    let to = chord.iter().map(|n| n.end()).max().unwrap_or(from);
    let step = app.piano_roll.grid.max(Ticks(1));
    let strip = super::strum::Stroke::parse(&app.piano_roll.strip);
    let s = app.piano_roll.strum;
    let tpm = ticks_per_ms(app);
    // The chord's pitches once each, as the first stroke plays them.
    let mut pitches: Vec<Note> = Vec::new();
    for n in &chord {
        if !pitches.iter().any(|p| p.pitch == n.pitch) {
            pitches.push(n.clone());
        }
    }
    let bus = &mut app.bus;
    let notes = super::strum::pattern(&pitches, &strip, step, from, to, &s, tpm, || {
        bus.new_note(Ticks::ZERO, Ticks(1), 60, 1).id
    });
    let ids: Vec<_> = chord.iter().map(|n| n.id).collect();
    let new_ids: Vec<_> = notes.iter().map(|n| n.id).collect();
    let ok = app.exec(cantus_core::Command::Batch {
        label_key: "roll.strum".into(),
        commands: vec![
            cantus_core::Command::RemoveNotes { track, clip, ids },
            cantus_core::Command::InsertNotes { track, clip, notes },
        ],
    });
    if ok {
        app.selected_notes = new_ids;
    }
    ok
}
