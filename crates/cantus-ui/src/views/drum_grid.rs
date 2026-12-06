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

/// The grid's rows for a clip, lowest key first (the roll's order, bottom up): the used
/// rows, or every named one with `all`; a key the part plays that nothing names keeps a row
/// under its note name. `None` when the track is not a kit (the roll stays a keyboard).
pub fn rows(track: &Track, clip: &Clip, all: bool) -> Option<Vec<Row>> {
    if !is_kit(track) {
        return None;
    }
    let named = names(track);
    let tympanum = tympanum_names(track);
    let mut used: Vec<u8> = clip.notes.iter().map(|n| n.pitch).collect();
    used.sort_unstable();
    used.dedup();
    let mut keys: Vec<u8> = if all {
        named
            .iter()
            .map(|(k, _)| *k)
            .chain(used.iter().copied())
            .collect()
    } else {
        used.clone()
    };
    keys.sort_unstable();
    keys.dedup();
    if keys.is_empty() {
        // An empty part still shows its kit to draw into.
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
                    None => match named.iter().find(|(k, _)| *k == key) {
                        // The playing profile's General MIDI names (Tympanum's, Exemplar's kits)
                        // in the same locale keys the kits' rows always used (`drums.gm.*`).
                        Some((_, raw)) if raw == cantus_core::pads::import::gm_name(key) => {
                            crate::i18n::t(&format!("drums.gm.{key}"))
                        }
                        Some((_, raw)) => super::drum_names::row_name(raw, key),
                        None => crate::note_names::name(key), // r45:integration
                    },
                },
                used: used.binary_search(&key).is_ok(),
            })
            .collect(),
    )
}

/// Tympanum's own names for its keys, from its kit's definition and the locale keys its
/// editor shows (`tympanum.piece.*`, `tympanum.art.*`): "Bombo", "Charles · Cerrado". A
/// piece of one way of striking is its name alone. `None` for any other instrument.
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
            let name = if p.articulations.len() > 1 {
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

/// The rows the roll shows for the selected clip of `track` (its settings' *All rows*).
pub fn axis_rows(track: &Track, clip: &Clip) -> Option<Vec<(u8, String)>> {
    rows(track, clip, track.score.all_rows)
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
        if r.is_some_and(|r| r.clicked()) {
            let mut s2 = st;
            s2.all_rows = !s2.all_rows;
            app.set_track_score(track, s2);
        }
    }
}
