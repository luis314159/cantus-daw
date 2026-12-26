//! **Five themes of round 51** (the owner, 2026-12-26; ADR 0201), each with a picture past
//! the end of the song (`crate::views::quiet_light`) and eight colours for its new tracks
//! (`crate::track_colours`):
//!
//! - **Stained Glass** (`vitral`, dark): blue panels leaded in violet, amber light on the
//!   keys, a ruby bar over the window;
//! - **Obsidian & Marigold** (`obsidiana`, dark): black glass and orange petal;
//! - **Talavera** (`talavera`, light): cobalt on white glaze;
//! - **Aurora** (`aurora`, dark): a night room, its lights green;
//! - **Neon Rain** (`neon`, dark): magenta and cyan signs over a wet street.
//!
//! They are written as a user's own themes are: a JSON file each (`assets/themes/`, the
//! designer's from `docs/round51/theme/files/`), read here the way *Import* reads one. The
//! tests hold that no colour in them is a guess and that a file imported is the built-in.

use crate::kit::appearance::import_theme;
use crate::kit::tokens::{to_map, Tokens};
use crate::theme::Theme;
use std::sync::OnceLock;

/// The files, by the themes' ids, in the order the Appearance page lists them.
pub const FILES: [(&str, &str); 5] = [
    ("vitral", include_str!("../assets/themes/vitral.json")),
    ("obsidiana", include_str!("../assets/themes/obsidiana.json")),
    ("talavera", include_str!("../assets/themes/talavera.json")),
    ("aurora", include_str!("../assets/themes/aurora.json")),
    ("neon", include_str!("../assets/themes/neon.json")),
];

/// The five read, once: each theme with its tokens.
fn made(i: usize) -> &'static (Theme, Tokens) {
    static ALL: OnceLock<[(Theme, Tokens); 5]> = OnceLock::new();
    &ALL.get_or_init(|| FILES.map(|(_, json)| read(json)))[i]
}

fn read(json: &str) -> (Theme, Tokens) {
    // The files are part of the program and the tests read them: the fallback is for the
    // compiler.
    let mut theme = import_theme(json).unwrap_or_else(|_| crate::theme::default_theme());
    let tokens = theme.kit_tokens();
    // A shipped theme spells out every token, the ones its file leaves to the toolbar too.
    for (key, hex) in to_map(&tokens) {
        theme.kit.entry(key).or_insert(hex);
    }
    (theme, tokens)
}

/// Stained Glass.
pub fn vitral() -> Theme {
    made(0).0.clone()
}

/// Stained Glass's tokens, as its theme resolves to them.
pub fn vitral_tokens() -> Tokens {
    made(0).1
}

/// Obsidian & Marigold.
pub fn obsidiana() -> Theme {
    made(1).0.clone()
}

/// Obsidian & Marigold's tokens.
pub fn obsidiana_tokens() -> Tokens {
    made(1).1
}

/// Talavera.
pub fn talavera() -> Theme {
    made(2).0.clone()
}

/// Talavera's tokens.
pub fn talavera_tokens() -> Tokens {
    made(2).1
}

/// Aurora.
pub fn aurora() -> Theme {
    made(3).0.clone()
}

/// Aurora's tokens.
pub fn aurora_tokens() -> Tokens {
    made(3).1
}

/// Neon Rain.
pub fn neon() -> Theme {
    made(4).0.clone()
}

/// Neon Rain's tokens.
pub fn neon_tokens() -> Tokens {
    made(4).1
}

#[cfg(test)]
#[path = "theme_five_tests.rs"]
mod tests;
