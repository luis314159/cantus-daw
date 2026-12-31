//! The top bar's own face (round 51, ADR 0201 §1): absent it is the toolbar's, whatever
//! moves the toolbar; given, it is held as every ground is. (That a unit's skin and displays
//! leave it out of their floor is `skin::displays`' own test over every shipped theme.)

use super::*;
use crate::kit::appearance::{import_theme, PRESETS};
use crate::kit::color::contrast;

/// A ruby bar over Slate Lapis Calm, dark enough for the theme's inks.
fn ruby() -> Color32 {
    crate::theme::parse_hex("#430f18").expect("a colour")
}

#[test]
fn a_theme_without_the_token_wears_the_toolbar_s_face() {
    for (id, make) in PRESETS {
        let t = make().kit_tokens();
        if t.top_bar.a() == 0 {
            assert_eq!(t.top_bar_face(), t.toolbar, "{id}");
        }
        // A file saved before the token: the key is not there at all.
        let mut old = make();
        old.kit.remove(Tok::TopBar.key());
        let json = serde_json::to_string(&old).expect("write");
        let back = import_theme(&json).expect("read").kit_tokens();
        assert_eq!(back.top_bar.a(), 0, "{id}: nothing is made up");
        assert_eq!(back.top_bar_face(), back.toolbar, "{id}");
        // It follows the toolbar wherever the user takes it.
        old.kit
            .insert(Tok::Toolbar.key().into(), "#123456".to_string());
        let t = old.kit_tokens();
        assert_eq!(t.top_bar_face(), t.toolbar, "{id}: recoloured");
        old.knobs.hue = 60.0;
        old.knobs.brightness = 0.2;
        let t = old.kit_tokens();
        assert_eq!(t.top_bar.a(), 0, "{id}: the knobs leave it clear");
        assert_eq!(t.top_bar_face(), t.toolbar, "{id}: under the knobs");
    }
}

#[test]
fn a_bar_of_its_own_is_kept_and_what_is_read_on_it_reads() {
    let mut theme = crate::theme::default_theme();
    theme
        .kit
        .insert(Tok::TopBar.key().into(), crate::theme::to_hex(ruby()));
    let t = theme.kit_tokens();
    assert_eq!(t.top_bar_face(), ruby());
    assert_ne!(t.top_bar_face(), t.toolbar);
    assert!(
        t.pairings().iter().any(|(w, ..)| w.contains("top bar")),
        "it is measured"
    );
    // The knobs turn it with the ladder, and the floor holds its words whatever they say.
    for (hue, brightness) in [(0.0, 1.0), (120.0, 0.6), (-60.0, -1.0), (0.0, -0.4)] {
        theme.knobs.hue = hue;
        theme.knobs.brightness = brightness;
        let t = theme.kit_tokens();
        let bad: Vec<_> = t
            .legibility_failures()
            .into_iter()
            .filter(|(w, _)| w.contains("text") && w.contains("top bar"))
            .collect();
        assert!(bad.is_empty(), "{hue}/{brightness}: {bad:?}");
        assert!(contrast(t.text, t.top_bar_face()) >= 4.5 - 1e-3);
    }
}
