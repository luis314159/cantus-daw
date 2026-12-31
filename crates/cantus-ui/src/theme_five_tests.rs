//! The five themes of round 51: their files, their names, their colours for tracks.

use super::*;
use crate::kit::appearance::{Appearance, Mode, PRESETS};
use crate::kit::oklab::oklab;
use crate::kit::tokens::Tok;
use crate::theme::parse_hex;

/// The designer's own files (`docs/round51/theme/files/`), read as *Import* reads a file a
/// user picks, are the built-in themes: every colour, the form, the system, the picture and
/// the tracks' colours.
#[test]
fn each_file_imported_is_the_built_in_theme() {
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/round51/theme/files/"
    );
    for (id, _) in FILES {
        let json = std::fs::read_to_string(format!("{dir}{id}.json")).expect(id);
        let (_, make) = PRESETS.iter().find(|(k, _)| *k == id).expect(id);
        let built = make();
        let mut file = import_theme(&json).expect(id);
        assert_eq!(file.kit_tokens(), built.kit_tokens(), "{id}: the tokens");
        assert_eq!(file.palette(), built.palette(), "{id}: the palette");
        for (key, hex) in &file.kit {
            assert_eq!(built.kit.get(key), Some(hex), "{id}: {key}");
        }
        file.kit = built.kit.clone();
        assert_eq!(
            file, built,
            "{id}: the name, the form, the picture, the tracks"
        );

        // Imported in the application's own list, it is a theme of the user's that looks
        // the same and keeps both abilities after a save and a load.
        let mut a = Appearance::default();
        let name = a.import(&json).expect(id);
        a.assign(Mode::Dark, format!("user:{name}"));
        let back = Appearance::from_json(&a.to_json()).expect(id);
        let shown = back.resolve_mode(Mode::Dark);
        assert_eq!(shown.kit_tokens(), built.kit_tokens(), "{id}: saved");
        assert_eq!((&shown.light, &shown.tracks), (&built.light, &built.tracks));
    }
}

/// Every colour of the five is written in its file, but the two a theme may leave to the
/// program: only Stained Glass has a top bar of its own, only Talavera a chosen strip.
#[test]
fn no_colour_of_the_five_is_a_guess() {
    for (id, json) in FILES {
        let file = import_theme(json).expect(id);
        for tok in Tok::ALL {
            let hex = file.kit.get(tok.key());
            let left = match tok {
                Tok::TopBar => id != "vitral",
                Tok::StripChosen => id != "talavera",
                _ => false,
            };
            if left {
                assert_eq!(hex, None, "{id}: {} is the program's", tok.key());
                continue;
            }
            assert!(
                hex.and_then(|h| parse_hex(h)).is_some(),
                "{id}: {}",
                tok.key()
            );
        }
        for key in file.kit.keys() {
            assert!(Tok::from_key(key).is_some(), "{id}: {key} names no token");
        }
        assert_eq!(file.light, id, "its own picture");
    }
}

/// Eight colours for tracks in each, all told apart: the closest pair 0.09 in OKLab.
#[test]
fn the_tracks_colours_are_eight_and_told_apart() {
    let mut themes = 0;
    for (id, make) in PRESETS {
        let theme = make();
        let Some(tracks) = theme.track_colours() else {
            assert!(theme.tracks.is_empty(), "{id}: colours that do not read");
            continue;
        };
        themes += 1;
        for (i, a) in tracks.iter().enumerate() {
            for b in &tracks[i + 1..] {
                let of = |c: &cantus_core::Color| oklab(egui::Color32::from_rgb(c.r, c.g, c.b));
                let (x, y) = (of(a), of(b));
                let d = (0..3).map(|k| (x[k] - y[k]).powi(2)).sum::<f32>().sqrt();
                assert!(d >= 0.09, "{id}: {a:?} and {b:?} are {d:.3} apart");
            }
        }
    }
    assert_eq!(themes, FILES.len());
}

/// A theme file may be a hand's: colours for tracks that are not eight, or do not read,
/// are none, and a picture no release ships is none — neither is an error.
#[test]
fn a_hand_s_mistake_leaves_the_program_s_own_colours() {
    let mut t = vitral();
    t.tracks.pop();
    assert_eq!(t.track_colours(), None);
    let mut t = vitral();
    t.tracks[3] = "green".into();
    assert_eq!(t.track_colours(), None);
    let mut t = vitral();
    t.light = "a picture of mine".into();
    let back = import_theme(&crate::kit::appearance::export_theme(&t)).expect("reads");
    assert_eq!(back, t);
}

/// Neither field is written for a theme without it: the files of the other themes, and a
/// user's, stay as they were.
#[test]
fn a_theme_without_them_writes_neither() {
    for (id, make) in PRESETS {
        if FILES.iter().any(|(k, _)| *k == id) {
            continue;
        }
        let t = make();
        assert!(t.light.is_empty() && t.tracks.is_empty(), "{id}");
        let json = crate::kit::appearance::export_theme(&t);
        assert!(!json.contains("\"tracks\""), "{id}");
        let v: serde_json::Value = serde_json::from_str(&json).expect("json");
        assert!(v.get("light").is_none(), "{id}");
    }
}
