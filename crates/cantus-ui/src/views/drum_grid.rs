//! r45:roll-views — the drum grid (ADR 0172): a kit's notes on **named rows**, the same
//! notes as the roll. The names come from, first to last: the track's own drum map (a
//! user's, in its score settings), the instrument's playing profile (Tympanum's and
//! Exemplar's kits by General MIDI, Pulsus's pads by their names), and for a hosted
//! instrument nothing until the user says it is a General MIDI kit. Only the rows the part
//! uses are shown by default (a kit has 47 named keys, a groove uses six); *All rows*
//! shows every named key.
//!
//! The roll draws the rows (its pads mode, ADR 0024's keys): this module says which rows,
//! in which order, with which names.

use crate::app::CantusApp;
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use cantus_core::notation::DrumName;
use cantus_core::play_profile_inst::{profile_of, Family};
use cantus_core::{Clip, Track, TrackId};

/// One row of the grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub key: u8,
    /// In the interface's language.
    pub name: String,
    /// The part plays it.
    pub used: bool,
}

/// The names a track's keys take, as written (translated by [`row_names`]).
pub fn names(track: &Track) -> Vec<(u8, String)> {
    let mut out: Vec<(u8, String)> = track
        .score
        .drum_names
        .iter()
        .map(|d| (d.key, d.name.clone()))
        .collect();
    let p = profile_of(&track.instrument, track.tech_map.as_deref());
    for k in &p.key_names {
        if !out.iter().any(|(key, _)| *key == k.key) {
            out.push((k.key, k.name.clone()));
        }
    }
    // Tympanum's own keys (its articulations past General MIDI's, on 88–106).
    for (key, name) in tympanum_names(track).unwrap_or_default() {
        if !out.iter().any(|(k, _)| *k == key) {
            out.push((key, name));
        }
    }
    out.sort_by_key(|(k, _)| *k);
    out
}

/// Whether the track is played as a kit: its instrument names its keys, or the user did.
pub fn is_kit(track: &Track) -> bool {
    !track.score.drum_names.is_empty()
        || profile_of(&track.instrument, track.tech_map.as_deref()).family == Family::Drums
}

/// A kit's standard pieces by General MIDI's keys: kick, snare, the hi-hat closed and open,
/// the six toms, crash and ride (fix-ui, review B-H1).
pub const STANDARD: [u8; 12] = [36, 38, 42, 46, 41, 43, 45, 47, 48, 50, 49, 51];

/// A kit naming fewer of the standard pieces than this (Pulsus's own pads under other keys)
/// gives every named key instead.
pub const FEW: usize = 4;

/// A kit naming at most this many keys is a pad kit (Pulsus's pads, a small sampled kit):
/// every pad is always a row, as FL's channel rack shows every channel.
pub const PAD_KIT: usize = 16;

/// The kit's standard pieces among its named keys; a kit that names fewer than [`FEW`] of
/// them (Pulsus's own pads) gives every named key.
fn standard(named: &[(u8, String)]) -> Vec<u8> {
    let std: Vec<u8> = named
        .iter()
        .map(|(k, _)| *k)
        .filter(|k| STANDARD.contains(k))
        .collect();
    if std.len() >= FEW {
        std
    } else {
        named.iter().map(|(k, _)| *k).collect()
    }
}

/// The grid's rows for a clip, lowest key first (the roll's order, bottom up). A pad kit
/// (at most [`PAD_KIT`] named keys) shows every pad. A larger kit (General MIDI's 47) shows
/// its standard pieces and the used ones, always; `all` every named one; `extra` the pieces the user added as
/// rows (*+ Row*) in every case. A key the part plays that nothing names keeps a row under
/// its note name. `None` when the track is not a kit (the roll stays a keyboard).
pub fn rows(track: &Track, clip: &Clip, all: bool, extra: &[u8]) -> Option<Vec<Row>> {
    if !is_kit(track) {
        return None;
    }
    let named = names(track);
    let tympanum = tympanum_names(track);
    let mut used: Vec<u8> = clip.notes.iter().map(|n| n.pitch).collect();
    used.sort_unstable();
    used.dedup();
    // fix-ui (review N3): no threshold — the standard pieces stay however many are used,
    // so no row vanishes when a piece is drawn.
    let mut keys: Vec<u8> = if all || named.len() <= PAD_KIT {
        named.iter().map(|(k, _)| *k).collect()
    } else {
        standard(&named)
    };
    keys.extend(used.iter().copied());
    keys.extend(extra.iter().copied());
    keys.sort_unstable();
    keys.dedup();
    if keys.is_empty() {
        // A kit that names nothing still shows a keyboard's worth to draw into.
        keys = named.iter().map(|(k, _)| *k).collect();
    }
    Some(
        keys.into_iter()
            .map(|key| Row {
                key,
                name: match tympanum
                    .as_ref()
                    .and_then(|t| t.iter().find(|(k, _)| *k == key))
                    .filter(|_| !track.score.drum_names.iter().any(|d| d.key == key))
                {
                    Some((_, own)) => own.clone(),
                    None => row_name(key, &named),
                },
                used: used.binary_search(&key).is_ok(),
            })
            .collect(),
    )
}

/// A key's row name past Tympanum's own: the name the track or the profile gives it (General
/// MIDI's in the interface's language), else its note name. `named` is [`names`]'s.
pub fn row_name(key: u8, named: &[(u8, String)]) -> String {
    match named.iter().find(|(k, _)| *k == key) {
        // The playing profile's General MIDI names (Tympanum's, Exemplar's kits)
        // in the same locale keys the kits' rows always used (`drums.gm.*`).
        Some((_, raw)) if raw == cantus_core::pads::import::gm_name(key) => {
            crate::i18n::t(&format!("drums.gm.{key}"))
        }
        Some((_, raw)) => super::drum_names::row_name(raw, key),
        None => crate::note_names::name(key), // r45:integration
    }
}

/// Tympanum's own names for its keys, from its kit's definition and the locale keys its
/// editor shows (`tympanum.piece.*`, `tympanum.art.*`): "Bombo", "Hi-hat · Cerrado". A
/// row is always the piece and its stroke (fix-ui, review D2). `None` for any other instrument.
pub fn tympanum_names(track: &Track) -> Option<Vec<(u8, String)>> {
    use cantus_core::inst::tympanum::{cmd, KitRef};
    let cantus_core::InstrumentSpec::Native(n) = &track.instrument else {
        return None;
    };
    if n.kind != cantus_core::InstrumentKind::AcousticDrums {
        return None;
    }
    let def = cmd::definition(&KitRef::of(n))?;
    let said = |label: &str, raw: &str| {
        if label.is_empty() {
            raw.to_string()
        } else {
            crate::i18n::t(label)
        }
    };
    let mut out: Vec<(u8, String)> = Vec::new();
    for p in &def.pieces {
        let piece = said(&p.label, &p.name);
        for a in &p.articulations {
            if out.iter().any(|(k, _)| *k == a.key) {
                continue;
            }
            // fix-ui (review D2): every row says its piece and how it is struck («Base 1 ·
            // Centro», not «Base 1»), as the pieces of several strokes always did.
            let name = if !a.label.is_empty() {
                let art = if a.label.contains('.') {
                    crate::i18n::t(&a.label)
                } else {
                    a.label.clone()
                };
                format!("{piece} · {art}")
            } else {
                piece.clone()
            };
            out.push((a.key, name));
        }
    }
    (!out.is_empty()).then_some(out)
}

/// The rows the roll shows for the selected clip of `track` (its settings' *All rows*, and
/// the pieces the user added).
pub fn axis_rows(track: &Track, clip: &Clip, extra: &[u8]) -> Option<Vec<(u8, String)>> {
    rows(track, clip, track.score.all_rows, extra)
        .map(|r| r.into_iter().map(|r| (r.key, r.name)).collect())
}

/// General MIDI's names (keys 35–81) as a user's drum map: what a hosted kit takes.
pub fn gm_map() -> Vec<DrumName> {
    (35u8..=81)
        .filter_map(|k| {
            cantus_core::inst::sampler::gm_drum_name(k).map(|n| DrumName {
                key: k,
                name: n.to_string(),
            })
        })
        .collect()
}

/// The roll's toolbar items for a kit: *All rows*, and for a hosted instrument *GM names*
/// (each a command on the track's score settings, one undo step).
pub fn toolbar(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    bar: &mut super::clips_chrome::Toolbar,
    id: egui::Id,
    track: TrackId,
) {
    use crate::i18n::t;
    let Some(tr) = app.project().track(track) else {
        return;
    };
    let hosted = matches!(tr.instrument, cantus_core::InstrumentSpec::External(_));
    let kit = is_kit(tr);
    let st = tr.score.clone();
    // Playing techniques live: the key-switch zone and the pedal (ADR 0172).
    crate::live_tech::toolbar(app, ui, bar, id, track);
    if hosted {
        // Cubase's Expression Map onto the track (ADR 0172).
        let r = bar.word(ui, id.with("emap"), &t("roll_views.emap"), 120.0, || {
            t("roll_views.emap_tip")
        });
        if r.is_some_and(|r| r.clicked()) {
            app.import_expression_map(track);
        }
        let gm = !st.drum_names.is_empty();
        let r = bar.led(
            ui,
            id.with("gm-names"),
            gm,
            "roll_views.gm_names",
            92.0,
            || t("roll_views.gm_names_tip"),
        );
        if r.is_some_and(|r| r.clicked()) {
            let mut s2 = st.clone();
            s2.drum_names = if gm { Vec::new() } else { gm_map() };
            app.set_track_score(track, s2);
        }
    }
    if kit || hosted && !st.drum_names.is_empty() {
        let r = bar.led(
            ui,
            id.with("all-rows"),
            st.all_rows,
            "roll_views.all_rows",
            84.0,
            || t("roll_views.all_rows_tip"),
        );
        let all = st.all_rows;
        if r.is_some_and(|r| r.clicked()) {
            let mut s2 = st;
            s2.all_rows = !s2.all_rows;
            app.set_track_score(track, s2);
        }
        if !all {
            add_row(app, ui, bar, id, track);
        }
        grouped_toolbar(app, ui, bar, id, track); // r46:drum-song
    }
}

/// r46:drum-song (ADR 0179) — *By piece* (the strokes grouped under their piece, a setting
/// kept across sessions) and, grouped, the stroke brush: what a note drawn on a folded
/// piece's row becomes.
fn grouped_toolbar(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    bar: &mut super::clips_chrome::Toolbar,
    id: egui::Id,
    track: TrackId,
) {
    use super::drum_grid_groups as gg;
    use crate::i18n::{t, tf};
    use crate::kit::menu::{Check, Item};
    use crate::kit::text::Src;
    let Some(pieces) = app.project().track(track).and_then(gg::pieces) else {
        return;
    };
    if !pieces.iter().any(|p| p.strokes.len() > 1) {
        return;
    }
    let on = app.settings.roll.drum_by_piece;
    let r = bar.led(
        ui,
        id.with("by-piece"),
        on,
        "drum_song.by_piece",
        80.0,
        || t("drum_song.by_piece_tip"),
    );
    if r.is_some_and(|r| r.clicked()) {
        gg::set_by_piece(app, !on);
    }
    if !on {
        return;
    }
    let strokes = gg::kit_strokes(&pieces);
    let now = app.settings.roll.drum_stroke.clone();
    let main = t("drum_song.stroke_main");
    let name = strokes
        .iter()
        .find(|(sid, _)| *sid == now)
        .map_or(main.clone(), |(_, n)| n.clone());
    let word = tf("drum_song.stroke_word", &[("name", &name)]);
    let Some(r) = bar.word(ui, id.with("stroke"), &word, 96.0, || {
        t("drum_song.stroke_tip")
    }) else {
        return;
    };
    egui::Popup::menu(&r)
        .frame(egui::Frame::NONE)
        .show_fit(|ui| {
            let mut labels: Vec<(String, String)> = vec![(String::new(), main.clone())];
            labels.extend(strokes.iter().cloned());
            let items: Vec<Item<'_>> = labels
                .iter()
                .map(|(sid, label)| Item::Action {
                    label: Src::Str(label),
                    check: Check::Radio(*sid == now),
                    shortcut: None,
                    submenu: false,
                    enabled: true,
                })
                .collect();
            let (_, clicks) = crate::kit::widgets::menu_list(ui, &items, 200.0);
            if let Some(i) = clicks.clicked {
                gg::set_stroke(app, &labels[i].0);
                ui.close();
            }
        });
}

/// The kit's pieces the grid does not show for the selected clip: what *+ Row* offers.
pub fn missing(app: &CantusApp, track: TrackId) -> Vec<Row> {
    let Some(tr) = app.project().track(track) else {
        return Vec::new();
    };
    let Some(clip) = app.selected_clip.and_then(|c| tr.clip(c)) else {
        return Vec::new();
    };
    let extra = extra_of(app, track);
    let shown = rows(tr, clip, false, &extra).unwrap_or_default();
    let mut out: Vec<Row> = rows(tr, clip, true, &[])
        .unwrap_or_default()
        .into_iter()
        .filter(|r| !shown.iter().any(|s| s.key == r.key))
        .collect();
    // The standard pieces first (a kick, a snare, the hats …), then the rest by key.
    out.sort_by_key(|r| (!STANDARD.contains(&r.key), r.key));
    out
}

fn extra_of(app: &CantusApp, track: TrackId) -> Vec<u8> {
    app.piano_roll
        .extra_rows
        .iter()
        .filter(|(t, _)| *t == track)
        .map(|(_, k)| *k)
        .collect()
}

/// A piece added as a row (shown from now on, before a note is on it).
pub fn add_piece(app: &mut CantusApp, track: TrackId, key: u8) {
    if !app.piano_roll.extra_rows.contains(&(track, key)) {
        app.piano_roll.extra_rows.push((track, key));
    }
    app.piano_roll.forget_axis();
}

/// fix-ui (review B-H1) — *+ Row*: a piece of the kit the grid does not show yet, added as a
/// row to draw into (there is always a way to add one without showing all of them).
fn add_row(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    bar: &mut super::clips_chrome::Toolbar,
    id: egui::Id,
    track: TrackId,
) {
    use crate::i18n::t;
    use crate::kit::menu::{Check, Item};
    use crate::kit::text::Src;
    let missing = missing(app, track);
    if missing.is_empty() {
        return;
    }
    let Some(r) = bar.word(
        ui,
        id.with("add-row"),
        &t("roll_views.add_row"),
        64.0,
        || t("roll_views.add_row_tip"),
    ) else {
        return;
    };
    egui::Popup::menu(&r)
        .frame(egui::Frame::NONE)
        .show_fit(|ui| {
            let items: Vec<Item<'_>> = missing
                .iter()
                .map(|row| Item::Action {
                    label: Src::Str(&row.name),
                    check: Check::None,
                    shortcut: None,
                    submenu: false,
                    enabled: true,
                })
                .collect();
            let (_, clicks) = crate::kit::widgets::menu_list(ui, &items, 220.0);
            if let Some(i) = clicks.clicked {
                add_piece(app, track, missing[i].key);
                ui.close();
            }
        });
}
