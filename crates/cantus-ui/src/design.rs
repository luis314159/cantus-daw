//! The design system: typography, the 4-px spacing grid, elevation and focus rings.
//!
//! [`theme`](crate::theme) owns *colour* — which is user data, editable in `theme.json`.
//! This module owns *form*: the type scale, the spacing rhythm, how deep a surface sits
//! and how keyboard focus is shown. Those are product decisions, not user settings, so
//! they live in code and stay consistent across every theme.
//!
//! Three rules hold the look together:
//!
//! 1. **Everything lands on a 4-px grid.** Use [`space`] constants, never a bare literal.
//! 2. **Numbers are monospaced.** Bars, beats, dB, hertz and milliseconds must not shift
//!    horizontally as they count, so they use [`mono`] / [`readout`], not the body font.
//! 3. **Focus is always visible.** egui renders a keyboard-focused widget with the same
//!    visuals as a pressed one, so [`paint_focus_ring`] draws an accent ring around
//!    whatever holds focus, once per frame, for every widget in the app.

use crate::theme::Palette;
use egui::{Context, CornerRadius, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle, Vec2};
use std::sync::Arc;
use std::sync::OnceLock;

// ---- spacing ------------------------------------------------------------------------

/// The 4-px grid. Every margin, gap and control height in Cantus is a multiple of it.
pub mod space {
    /// The base unit. All other spacing is a whole multiple of this.
    pub const GRID: f32 = 4.0;

    /// `GRID` × 1 — hairline gaps, the space inside a dense control.
    pub const S1: f32 = GRID;
    /// `GRID` × 2 — the default gap between related controls.
    pub const S2: f32 = GRID * 2.0;
    /// `GRID` × 3 — padding inside a card.
    pub const S3: f32 = GRID * 3.0;
    /// `GRID` × 4 — padding inside a panel.
    pub const S4: f32 = GRID * 4.0;
    /// `GRID` × 6 — the gap between sections.
    pub const S6: f32 = GRID * 6.0;
    /// `GRID` × 8 — the gap between major regions.
    pub const S8: f32 = GRID * 8.0;

    /// Height of a standard interactive row (button, drag value, combo).
    pub const ROW: f32 = GRID * 6.0;
    /// Height of a compact row used in dense strips (mixer, track headers).
    pub const ROW_DENSE: f32 = GRID * 5.0;

    /// Snap a length to the grid, so runtime-computed sizes stay in rhythm.
    pub fn snap(v: f32) -> f32 {
        (v / GRID).round() * GRID
    }
}

/// Size of an icon-only button, on the grid.
pub const ICON_BUTTON: Vec2 = Vec2::new(space::S8, space::ROW);

// ---- typography ---------------------------------------------------------------------

/// `font_data` keys for the bundled IBM Plex faces (SIL OFL 1.1, see
/// `assets/fonts/LICENSE-OFL.txt`).
const SANS: &str = "cantus-sans";
const SANS_STRONG: &str = "cantus-sans-strong";
const MONO: &str = "cantus-mono";
const MONO_STRONG: &str = "cantus-mono-strong";
/// IBM Plex Mono SemiBold (round 51): the boards' mono at 600, a unit's readout set in
/// [`Weight::SemiBold`](crate::kit::skin::Weight::SemiBold). Medium stays the 500.
const MONO_SEMIBOLD: &str = "cantus-mono-semibold";
/// IBM Plex Sans SemiBold Italic (round 51): the units' lettering's one italic of the sans,
/// for a word set apart as the kit sets an edited preset's name (Comprimo's edited style).
const SANS_STRONG_ITALIC: &str = "cantus-sans-strong-italic";
/// The music font: Bravura (SMuFL, SIL OFL 1.1), the score's (ADR 0075).
const MUSIC: &str = "cantus-music";

static PLEX_SANS: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf");
static PLEX_SANS_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans-SemiBold.ttf");
static PLEX_COND_ITALIC: &[u8] = include_bytes!("../assets/fonts/IBMPlexSansCondensed-Italic.ttf");
/// As IBM publishes it (IBM Plex 6.4.0, Plex Sans 3.005), unmodified: "Plex" is a Reserved
/// Font Name, so a subset — a Modified Version under the OFL — could not keep the name.
static PLEX_SANS_SEMIBOLD_ITALIC: &[u8] =
    include_bytes!("../assets/fonts/IBMPlexSans-SemiBoldItalic.ttf");

/// The family the score's music glyphs are drawn in.
pub fn family_music() -> FontFamily {
    static F: OnceLock<FontFamily> = OnceLock::new();
    F.get_or_init(|| FontFamily::Name(MUSIC.into())).clone()
}

/// The score's music font at `size` points (an em is four staff spaces): the music role
/// of ADR 0075. Its size follows the staff's, so it is not one of the fixed roles.
pub fn music_font(size: f32) -> FontId {
    FontId::new(size.max(1.0), family_music())
}

/// The score's words (title, tempo, part names, bar numbers) in `face` at `size` points —
/// the same faces the score's layout measures and its PDF embeds.
pub fn score_text_font(face: cantus_score::text::Face, size: f32) -> FontId {
    use cantus_score::text::Face;
    let family = match face {
        // IBM Plex whatever the theme's face: the faces the layout measured and the PDF
        // embeds ([`score_faces`]).
        Face::Regular => FontFamily::Name(role::PLEX_SANS.into()),
        Face::Bold => FontFamily::Name(role::PLEX_SANS_STRONG.into()),
        Face::Italic => FontFamily::Name(role::PLEX_COND_ITALIC.into()),
    };
    FontId::new(size.max(1.0), family)
}

/// Add the score's music font — Bravura, its family ending in the emoji face as every
/// chain does — to `defs`. Only the app's start-up asks for it (`font_fallback`), so the
/// exported plug-ins' editors, which install [`font_definitions`] alone, never carry it.
pub fn add_music_font(defs: &mut egui::FontDefinitions) {
    defs.font_data.insert(
        MUSIC.to_owned(),
        Arc::new(egui::FontData::from_static(cantus_score::BRAVURA)),
    );
    defs.families
        .insert(family_music(), vec![MUSIC.to_owned(), EMOJI.to_owned()]);
}

/// The text faces' bytes, for the score's layout and its PDF.
pub fn score_faces() -> cantus_score::text::TextFaces {
    cantus_score::text::TextFaces {
        regular: PLEX_SANS,
        bold: PLEX_SANS_SEMIBOLD,
        italic: PLEX_COND_ITALIC,
    }
}

/// Named [`FontFamily`] for semibold sans — headings and emphasis.
pub fn family_strong() -> FontFamily {
    static F: OnceLock<FontFamily> = OnceLock::new();
    F.get_or_init(|| FontFamily::Name("strong".into())).clone()
}

/// Named [`FontFamily`] for light mono — the large displays (the clock, the tempo, a
/// device's hero readout): thin numerals that read refined at size (round 37). // r37:finish
pub fn family_mono_light() -> FontFamily {
    static F: OnceLock<FontFamily> = OnceLock::new();
    F.get_or_init(|| FontFamily::Name("mono-light".into()))
        .clone()
}

/// The [`FontFamily`] of IBM Plex Sans SemiBold Italic (round 51): what a unit's lettering
/// in [`Weight::SemiBoldItalic`](crate::kit::skin::Weight::SemiBoldItalic) is set in.
pub fn family_sans_strong_italic() -> FontFamily {
    FontFamily::Name(role::PLEX_SANS_STRONG_ITALIC.into())
}

/// Named [`FontFamily`] for medium mono — numeric readouts that must carry weight.
pub fn family_mono_strong() -> FontFamily {
    static F: OnceLock<FontFamily> = OnceLock::new();
    F.get_or_init(|| FontFamily::Name("mono-strong".into()))
        .clone()
}

fn named(name: &'static str) -> TextStyle {
    TextStyle::Name(Arc::from(name))
}

/// Dense metadata: port names, counts, hints. Smallest legible size.
pub fn caption() -> TextStyle {
    named("caption")
}

/// Body text at semibold — section labels and the emphasised half of a pair.
pub fn strong() -> TextStyle {
    named("strong")
}

/// r45:polish — [`strong`] as a font at the pixel density `ppp` it is drawn at: a text
/// style is one size for every density, so a call site that wants the strong text with
/// its accents open (`role::legible`: Barlow's SemiBold and Medium fuse the «i» at 13 px)
/// asks for this instead.
pub fn strong_font(ppp: f32) -> FontId {
    let size = 13.0;
    let face = crate::kit::system::face();
    FontId::new(
        size,
        FontFamily::Name(role::legible::family(face, "strong", size * ppp).into()),
    )
}

/// Monospace at caption size — inline numbers inside dense strips.
pub fn mono_small() -> TextStyle {
    named("mono-small")
}

/// The hero numeric display: the transport position. Monospace so digits never shift.
pub fn readout() -> TextStyle {
    named("readout")
}

/// A secondary numeric display: tempo, dB values in the mixer.
pub fn readout_small() -> TextStyle {
    named("readout-small")
}

/// Every named style this module installs. Views must only ask for these; the unit test
/// asserts the list matches what [`install`] actually puts in the style map.
pub fn named_styles() -> Vec<TextStyle> {
    vec![
        caption(),
        strong(),
        mono_small(),
        readout(),
        readout_small(),
    ]
}

/// The type scale. Sizes are chosen against IBM Plex's x-height, not picked at random:
/// each step is far enough from the last to read as a different level at 100 % scaling.
fn text_styles() -> std::collections::BTreeMap<TextStyle, FontId> {
    use FontFamily::{Monospace, Proportional};
    [
        (named("caption"), FontId::new(10.5, Proportional)),
        (TextStyle::Small, FontId::new(11.0, Proportional)),
        (TextStyle::Body, FontId::new(13.0, Proportional)),
        (TextStyle::Button, FontId::new(13.0, Proportional)),
        (named("strong"), FontId::new(13.0, family_strong())),
        (TextStyle::Heading, FontId::new(16.0, family_strong())),
        (TextStyle::Monospace, FontId::new(12.0, Monospace)),
        (named("mono-small"), FontId::new(10.5, Monospace)),
        (
            named("readout-small"),
            FontId::new(13.0, family_mono_strong()),
        ),
        (named("readout"), FontId::new(19.0, family_mono_strong())),
    ]
    .into_iter()
    .collect()
}

/// Install the bundled fonts ([`font_definitions`]), and the system faces the fallback has
/// added so far (`font_fallback`; none unless the real window armed it).
pub fn install_fonts(ctx: &Context) {
    let face = crate::kit::system::face();
    ctx.set_fonts(crate::font_fallback::definitions());
    ctx.data_mut(|d| d.insert_temp(face_id(), face));
}

fn face_id() -> egui::Id {
    egui::Id::new("cantus.design.face")
}

/// Make `face` the one text roles resolve to and, when `ctx` was given another, install
/// its fonts there (round 39: a theme carries its face, ADR 0111). Returns whether fonts
/// were installed.
pub fn use_face(ctx: &Context, face: crate::kit::system::Face) -> bool {
    crate::kit::system::set_face(face);
    let had: Option<crate::kit::system::Face> = ctx.data(|d| d.get_temp(face_id()));
    if had == Some(face) {
        return false;
    }
    install_fonts(ctx);
    true
}

/// The emoji fallback every chain ends with: emoji-icon-font (MIT, © 2014 John Slegers),
/// the face egui's defaults carried, now bundled here because egui's other default fonts
/// are compiled out (round 26: Ubuntu Light and Hack are not under OSI-approved licences,
/// and no chain ever used them). Same bytes, same 0.9 scale as egui gave it.
const EMOJI: &str = "emoji-icon-font";

/// r51:w-editors — the music signs ♭ ♮ ♯ (Noto Music, SIL OFL 1.1, subset to those three by
/// `tools/fonts/music_signs.py`): none of the interface's faces has them, so every chain
/// holds them before the emoji fallback and a note named «C♯4» never shows a box.
///
/// One file for each family of faces (IBM Plex, Barlow, Sofia Sans), with that family's own
/// ascent and descent: egui centres a fallback's row on the main face's instead of aligning
/// the baselines, so a chain takes the signs whose row is its first face's
/// ([`music_signs_for`]) and the baselines meet to the pixel. The script also places the
/// signs — ♯ and ♮ on the figures' middle, ♭ on the baseline — so they need no tweak.
pub const MUSIC_SIGNS: &str = "music-signs";
const MUSIC_SIGNS_FILES: [(&str, &[u8]); 3] = [
    (
        MUSIC_SIGNS,
        include_bytes!("../assets/fonts/NotoMusic-Signs.ttf"),
    ),
    (
        "music-signs-barlow",
        include_bytes!("../assets/fonts/NotoMusic-Signs-Barlow.ttf"),
    ),
    (
        "music-signs-sofia",
        include_bytes!("../assets/fonts/NotoMusic-Signs-Sofia.ttf"),
    ),
];

/// The music signs for a chain that starts with the face registered as `first`.
pub fn music_signs_for(first: &str) -> &'static str {
    if first.starts_with("barlow-") {
        "music-signs-barlow"
    } else if first.starts_with("sofia-") {
        "music-signs-sofia"
    } else {
        MUSIC_SIGNS
    }
}

/// The fonts Cantus draws with: the bundled IBM Plex faces, each family's chain falling
/// back to the emoji face so a stray symbol still resolves to something rather than a
/// tofu box. `tests/font_coverage.rs` checks every character the interface shows against
/// these chains.
pub fn font_definitions() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::empty();
    fonts.font_data.insert(
        EMOJI.to_owned(),
        Arc::new(
            egui::FontData::from_static(include_bytes!("../assets/fonts/emoji-icon-font.ttf"))
                .tweak(egui::FontTweak {
                    scale: 0.90,
                    ..Default::default()
                }),
        ),
    );
    let mut add = |key: &str, bytes: &'static [u8]| {
        fonts
            .font_data
            .insert(key.to_owned(), Arc::new(egui::FontData::from_static(bytes)));
    };
    add(SANS, PLEX_SANS);
    add(SANS_STRONG, PLEX_SANS_SEMIBOLD);
    add(SANS_STRONG_ITALIC, PLEX_SANS_SEMIBOLD_ITALIC);
    add(
        MONO,
        include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf"),
    );
    add(
        MONO_STRONG,
        include_bytes!("../assets/fonts/IBMPlexMono-Medium.ttf"),
    );
    // As IBM publishes it, unmodified ("Plex" is a Reserved Font Name): IBM/plex at commit
    // 73100777cf169aeaf7a71a2648dbc936d1defbaf, packages/plex-mono/fonts/complete/ttf,
    // Version 2.005 — the build of the Medium beside it. sha256 f04d7c48…0c96a172.
    add(
        MONO_SEMIBOLD,
        include_bytes!("../assets/fonts/IBMPlexMono-SemiBold.ttf"),
    );
    add(
        "mono-light",
        include_bytes!("../assets/fonts/IBMPlexMono-Light.ttf"), // r37:finish
    );
    // ADR 0024 §3: the condensed UI face, which is what lets FL's labels fit.
    for (key, bytes) in role::FACES {
        add(key, bytes);
    }

    for (key, bytes) in MUSIC_SIGNS_FILES {
        add(key, bytes); // r51:w-editors
    }

    // Round 39 (ADR 0111): the theme's face. IBM Plex stays registered whatever it is —
    // the units' own lettering (ADR 0074) and the fallback after every other face.
    let face = crate::kit::system::face();
    for (key, bytes) in crate::kit::faces::data(face) {
        add(key, bytes);
    }
    let plex = role::plex();
    let chain = |family: &str| {
        let first = crate::kit::faces::first(face, family, &plex);
        let back = crate::kit::faces::fallback(family, &plex);
        let mut v = vec![first.to_owned()];
        if back != first {
            v.push(back.to_owned());
        }
        v.push(music_signs_for(first).to_owned()); // r51:w-editors
        v.push(EMOJI.to_owned());
        v
    };
    fonts
        .families
        .insert(FontFamily::Proportional, chain("proportional"));
    fonts
        .families
        .insert(FontFamily::Monospace, chain("monospace"));
    for name in crate::kit::faces::FAMILIES {
        fonts
            .families
            .insert(FontFamily::Name(name.into()), chain(name));
    }
    // The units' lettering (ADR 0074) and the plain mono readout: IBM Plex, whatever the
    // theme's face.
    let plain = |first: &str| {
        vec![
            first.to_owned(),
            MUSIC_SIGNS.to_owned(), // r51:w-editors
            EMOJI.to_owned(),
        ]
    };
    for (name, key) in [
        (role::PLEX_SANS, SANS),
        (role::PLEX_SANS_STRONG, SANS_STRONG),
        (role::PLEX_SANS_STRONG_ITALIC, SANS_STRONG_ITALIC),
        (role::PLEX_MONO, MONO),
        (role::PLEX_MONO_STRONG, MONO_STRONG),
        (role::PLEX_MONO_SEMIBOLD, MONO_SEMIBOLD),
        (role::PLEX_COND, role::COND),
        (role::PLEX_COND_MEDIUM, role::COND_MEDIUM),
        (role::PLEX_COND_SEMIBOLD, role::COND_SEMIBOLD),
        (role::PLEX_COND_ITALIC, role::COND_ITALIC),
    ] {
        fonts
            .families
            .insert(FontFamily::Name(name.into()), plain(key));
    }
    fonts
}

/// The type roles of ADR 0024 §3 — **roles, and only roles**. Every text the kit paints
/// names one; the size, weight, case and tracking come from here, and a test bans
/// `FontId::new` anywhere but this file.
///
/// | Role | Size | Face | Case |
/// |---|---|---|---|
/// | `Micro` | 8.5 | Condensed SemiBold | CAPS +0.4 |
/// | `Label` | 11 | Condensed Medium | CAPS +0.5 in devices |
/// | `Body` | 12.5 | Condensed Regular | as named |
/// | `Control` | 12 | Condensed Medium | Title |
/// | `Title` | 13 | Condensed Medium | Title |
/// | `Section` | 11 | Condensed SemiBold | CAPS +0.8 |
/// | `Value` | 12 | Condensed Medium (tabular figures) | — |
/// | `Hero` | 18 | Condensed (tabular figures) | — |
/// | `Display` | 26 | Condensed (tabular figures) | — |
/// | `Placeholder` | 12.5 | Condensed Italic | as named |
pub mod role {
    use super::{FontFamily, FontId};
    pub use crate::kit::skin::Weight;

    // r45:polish — the pixel density the text being laid out will be drawn at, the painting
    // thread's: the brush sets it as it begins a pass (`Brush::begin_with`). Per thread, so
    // the tests that draw at 1×, 1.5× and 2× side by side never read each other's.
    thread_local! {
        static PPP: std::cell::Cell<f32> = const { std::cell::Cell::new(1.0) };
    }

    /// r45:polish — set the pixel density text roles resolve their weight at.
    pub fn set_pixels_per_point(ppp: f32) {
        PPP.with(|p| p.set(ppp.max(0.25)));
    }

    /// r45:polish — where a small bold weight closes its accents (round 44's review: «Equallzer»,
    /// «Plano roll», «Orígenes» — the «i»'s dot and the acute fused onto their stems in
    /// SemiBold at 125 %). Measured on the bundled files through egui's own rasteriser and
    /// hinting (`examples/accent_gap.rs`, `tools/fonts/accent_gap.py`): per file, 7–24 px by
    /// half pixels, `.` where «i» and «í» stand clear of their stems (a row under 45 % of
    /// the glyph's peak between them), `#` where they fuse. From 24 px every file is clear.
    pub mod legible {
        const FIRST_PX: f32 = 7.0;
        // Barlow Semi Condensed (Slate's face).
        const BARLOW_SEMIBOLD: &str = "###....########....####.##.........";
        const BARLOW_MEDIUM: &str = "###....########....................";
        const BARLOW_REGULAR: &str = "####...............................";
        // Sofia Sans Semi Condensed (Graphite's face): 650, 600 and 500 (its lightest).
        const SOFIA_650: &str = "####....####....########........###";
        const SOFIA_600: &str = "####....####.......................";
        const SOFIA_500: &str = "####....####.......................";

        /// Whether the glyphs of a file's `mask` stand clear at `px` pixels.
        pub fn clear(mask: &str, px: f32) -> bool {
            if px >= 24.0 {
                return true;
            }
            let i = ((px - FIRST_PX) / 0.5).floor();
            if i < 0.0 {
                return false;
            }
            mask.as_bytes().get(i as usize).is_none_or(|c| *c == b'.')
        }

        /// The family a role in `family` is set in at `px` pixels in `face`: a **SemiBold**
        /// or **Medium** whose accents close at that size steps down to the heaviest weight
        /// of its face that keeps them open (a SemiBold to Medium, else Regular; a Medium to
        /// Regular); when none does, it stays. IBM Plex is clear from 8 px in every weight
        /// and never steps; Regular is left as the face sets it.
        ///
        /// Barlow (Slate): its Medium fuses the «i» from 10.5 to 14 px, so Slate's titles
        /// (13 pt) and controls (12 pt) are Regular at 100 % and Medium from 125 %. Sofia
        /// (Graphite): its 600 and 500 fuse at the same sizes (11–12.5 px), so its 12-pt
        /// controls keep their 600 — there is no lighter file to step to.
        pub fn family(
            face: crate::kit::system::Face,
            family: &'static str,
            px: f32,
        ) -> &'static str {
            use crate::kit::system::Face;
            let steps: [(&str, &'static str); 3] = match (face, family) {
                (Face::Barlow, "cond-semibold" | "strong") => [
                    (BARLOW_SEMIBOLD, family),
                    (BARLOW_MEDIUM, "cond-medium"),
                    (BARLOW_REGULAR, "cond"),
                ],
                (Face::Barlow, "cond-medium") => [
                    (BARLOW_MEDIUM, family),
                    (BARLOW_REGULAR, "cond"),
                    (BARLOW_REGULAR, "cond"),
                ],
                // Sofia's "strong" and "cond-medium" are its 600; its "cond-semibold" the 650.
                (Face::Sofia, "cond-semibold") => [
                    (SOFIA_650, family),
                    (SOFIA_600, "cond-medium"),
                    (SOFIA_500, "cond"),
                ],
                (Face::Sofia, "cond-medium" | "strong") => [
                    (SOFIA_600, family),
                    (SOFIA_500, "cond"),
                    (SOFIA_500, "cond"),
                ],
                _ => return family,
            };
            steps
                .iter()
                .find(|(mask, _)| clear(mask, px))
                .map_or(family, |(_, f)| f)
        }
    }

    /// The family `family` resolves to at `size` points on the painting thread's density.
    fn legible_family(family: &'static str, size: f32) -> &'static str {
        let px = size * PPP.with(|p| p.get());
        legible::family(crate::kit::system::face(), family, px)
    }

    /// The Plex faces' `font_data` keys. (Family names are [`crate::kit::faces::FAMILIES`];
    /// the theme's face points each at a file.)
    pub(super) const COND: &str = "plex-cond";
    pub(super) const COND_MEDIUM: &str = "plex-cond-medium";
    pub(super) const COND_SEMIBOLD: &str = "plex-cond-semibold";
    pub(super) const COND_ITALIC: &str = "plex-cond-italic";
    /// Families that are IBM Plex whatever the theme's face: the units' lettering.
    pub(super) const PLEX_SANS: &str = "plex:sans";
    pub(super) const PLEX_SANS_STRONG: &str = "plex:sans-strong";
    /// IBM Plex Sans SemiBold Italic: [`Weight::SemiBoldItalic`] in a unit's lettering.
    pub(super) const PLEX_SANS_STRONG_ITALIC: &str = "plex:sans-strong-italic";
    pub(super) const PLEX_MONO: &str = "plex:mono";
    /// The plain mono's medium weight (IBM Plex Mono Medium): a unit's readout set strong
    /// (round 51's faces: the boards' mono at 500).
    pub(super) const PLEX_MONO_STRONG: &str = "plex:mono-strong";
    /// The plain mono's semi-bold (IBM Plex Mono SemiBold): the boards' mono at 600.
    pub(super) const PLEX_MONO_SEMIBOLD: &str = "plex:mono-semibold";
    pub(super) const PLEX_COND: &str = "plex:cond";
    pub(super) const PLEX_COND_MEDIUM: &str = "plex:cond-medium";
    pub(super) const PLEX_COND_SEMIBOLD: &str = "plex:cond-semibold";
    pub(super) const PLEX_COND_ITALIC: &str = "plex:cond-italic";

    /// The Plex files' keys, for the face table.
    pub(super) fn plex() -> crate::kit::faces::Plex {
        crate::kit::faces::Plex {
            sans: super::SANS,
            sans_strong: super::SANS_STRONG,
            mono: super::MONO,
            mono_strong: super::MONO_STRONG,
            mono_light: "mono-light",
            cond: COND,
            cond_medium: COND_MEDIUM,
            cond_semibold: COND_SEMIBOLD,
            cond_italic: COND_ITALIC,
        }
    }

    /// The bundled IBM Plex Sans Condensed faces (SIL OFL 1.1, the same licence and
    /// family as the other Plex files in `assets/fonts`).
    pub(super) const FACES: &[(&str, &[u8])] = &[
        (
            COND,
            include_bytes!("../assets/fonts/IBMPlexSansCondensed-Regular.ttf"),
        ),
        (
            COND_MEDIUM,
            include_bytes!("../assets/fonts/IBMPlexSansCondensed-Medium.ttf"),
        ),
        (
            COND_SEMIBOLD,
            include_bytes!("../assets/fonts/IBMPlexSansCondensed-SemiBold.ttf"),
        ),
        (COND_ITALIC, super::PLEX_COND_ITALIC),
    ];

    /// What a piece of text is. The kit asks for a role, never a size.
    #[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
    pub enum Role {
        /// Captions under tiny controls.
        Micro,
        /// Knob and fader names, strip names.
        Label,
        /// Slot names, list rows, menus.
        Body,
        /// Buttons, segmented, menu fields, tabs.
        Control,
        /// Panel and window titles.
        Title,
        /// Section bands, card titles.
        Section,
        /// Value pills and wells: digits that must not move.
        Value,
        /// One hero readout per device.
        Hero,
        /// The transport clock.
        Display,
        /// "Slot 5": what an empty place is called.
        Placeholder,
    }

    impl Role {
        pub const ALL: [Role; 10] = [
            Role::Micro,
            Role::Label,
            Role::Body,
            Role::Control,
            Role::Title,
            Role::Section,
            Role::Value,
            Role::Hero,
            Role::Display,
            Role::Placeholder,
        ];

        /// How the role is set in the installed theme's face (round 39, ADR 0111).
        pub fn spec(self) -> crate::kit::faces::Spec {
            crate::kit::faces::of(crate::kit::system::face(), self)
        }

        /// Size in points at 100 %.
        pub fn size(self) -> f32 {
            self.spec().size
        }

        pub fn family(self) -> FontFamily {
            FontFamily::Name(self.spec().family.into())
        }

        /// The font at the per-window scale `k` (1.0 = 100 %).
        ///
        /// r45:polish — a bold role at a size where its face closes its accents is set a
        /// weight lighter ([`legible`]), so «Orígenes» never reads «Origenes».
        pub fn font(self, k: f32) -> FontId {
            let size = self.size() * k;
            FontId::new(
                size,
                FontFamily::Name(legible_family(self.spec().family, size).into()),
            )
        }

        /// The font of a role in a unit's own lettering (round 32, ADR 0074): its size, in
        /// the face `weight` and `condensed` name — IBM Plex Sans Condensed Regular, Medium
        /// or SemiBold, or IBM Plex Sans (whose Medium is set in its SemiBold, the bundled
        /// face nearest to it). [`Weight::SemiBoldItalic`] is IBM Plex Sans SemiBold Italic,
        /// condensed or not (the condensed family bundles no semi-bold italic).
        pub fn lettered(self, weight: Weight, condensed: bool, k: f32) -> FontId {
            let name = |n: &str| FontFamily::Name(n.into());
            let family = match (condensed, weight) {
                (_, Weight::SemiBoldItalic) => name(PLEX_SANS_STRONG_ITALIC),
                (true, Weight::Regular) => name(PLEX_COND),
                (true, Weight::Medium) => name(PLEX_COND_MEDIUM),
                (true, Weight::SemiBold) => name(PLEX_COND_SEMIBOLD),
                (false, Weight::Regular) => name(PLEX_SANS),
                (false, _) => name(PLEX_SANS_STRONG),
            };
            FontId::new(self.size() * k, family)
        }

        /// A value set in the plain mono face — a lab instrument's readout (a unit whose
        /// lettering asks for `mono_values`).
        pub fn mono_plain(self, k: f32) -> FontId {
            FontId::new(self.size() * k, FontFamily::Name(PLEX_MONO.into()))
        }

        /// [`Self::mono_plain`] in its medium weight, whatever the theme's face.
        pub fn mono_strong(self, k: f32) -> FontId {
            FontId::new(self.size() * k, FontFamily::Name(PLEX_MONO_STRONG.into()))
        }

        /// [`Self::mono_plain`] in its semi-bold, whatever the theme's face (the boards'
        /// mono at 600).
        pub fn mono_semibold(self, k: f32) -> FontId {
            FontId::new(self.size() * k, FontFamily::Name(PLEX_MONO_SEMIBOLD.into()))
        }

        /// Extra space between letters, in points at 100 %: for roles set in caps, and
        /// (less than none) for the monospaced numbers.
        pub fn tracking(self) -> f32 {
            self.spec().tracking
        }

        /// Whether the role is set in capitals (labels only inside devices; the caller
        /// decides that with `Label`'s own flag). Slate and its siblings never set a
        /// section in capitals (round 39).
        pub fn caps(self) -> bool {
            self.spec().caps
        }
    }
}

/// Fonts for text painted straight onto a canvas with a [`Painter`](egui::Painter) —
/// rulers, clip names, note labels. Those call sites have no widget to resolve a
/// [`TextStyle`] against, so they name a font here instead of inventing a size.
pub mod paint {
    use super::{family_mono_strong, FontFamily, FontId};

    /// Bar numbers and pitch names. Monospaced: a ruler whose digits change width as it
    /// scrolls reads as jitter.
    pub fn ruler() -> FontId {
        FontId::new(10.0, FontFamily::Monospace)
    }

    /// A name drawn inside a shape: a clip, a track header.
    pub fn label() -> FontId {
        FontId::new(11.0, FontFamily::Proportional)
    }

    /// A lane's own caption, drawn in its corner.
    pub fn caption() -> FontId {
        FontId::new(10.0, FontFamily::Proportional)
    }

    /// Empty-state text drawn in the middle of a canvas.
    pub fn empty_state() -> FontId {
        FontId::new(13.0, family_mono_strong())
    }
}

// ---- style --------------------------------------------------------------------------

/// Install the type scale and the spacing grid. Colour comes separately from
/// [`theme::apply`](crate::theme::apply), which is called on every theme reload; this is
/// called once at startup and whenever the fonts change.
pub fn install_style(ctx: &Context) {
    // The type scale and the grid are the same in every theme — only colour swaps — so
    // this writes both of egui's light and dark styles.
    ctx.all_styles_mut(|style| {
        style.text_styles = text_styles();

        let s = &mut style.spacing;
        s.item_spacing = Vec2::new(space::S2, space::S1);
        s.button_padding = Vec2::new(space::S2, space::S1);
        s.menu_margin = Margin::same(space::S1 as i8);
        s.indent = space::S4;
        s.interact_size = Vec2::new(space::S8, space::ROW);
        s.slider_width = space::GRID * 32.0;
        s.combo_width = space::GRID * 24.0;
        s.text_edit_width = space::GRID * 45.0;
        s.icon_width = space::S4;
        s.icon_width_inner = space::S2;
        s.icon_spacing = space::S1;
        s.window_margin = Margin::same(space::S3 as i8);
        s.scroll.bar_width = space::S2;
        s.scroll.bar_inner_margin = space::S1;
        s.scroll.bar_outer_margin = 0.0;

        // Faders, not trackbars. egui defaults to a chunky rectangle on a thick rail, which
        // is what makes a slider look like a Windows 95 control. A console fader is a slim
        // cap riding a thin groove, and that is what the mixer wants a hundred of.
        style.visuals.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 0.38 };
        s.slider_rail_height = space::S1;

        // A DAW is read at a glance: tooltips should not make the user wait.
        style.interaction.tooltip_delay = 0.35;
        style.interaction.show_tooltips_only_when_still = false;
    });
}

// ---- elevation ----------------------------------------------------------------------

/// How far a surface sits above the window's ground. Higher levels get a lighter fill and
/// a stronger edge — never a drop shadow inside the layout, which would smear the dense
/// grids the piano roll and arrangement draw.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Elevation {
    /// The ground: the canvas that the piano roll and arrangement paint on.
    Canvas,
    /// A chrome panel: the transport, the status bar, the inspector.
    Panel,
    /// A card inside a panel: an effect slot, a mixer strip, a settings group.
    Card,
}

impl Elevation {
    /// The frame for this surface, in the given palette.
    pub fn frame(self, pal: &Palette) -> egui::Frame {
        match self {
            Elevation::Canvas => egui::Frame::NONE.fill(pal.ink),
            Elevation::Panel => egui::Frame::NONE
                .fill(pal.panel)
                .inner_margin(Margin::symmetric(space::S2 as i8, space::S1 as i8)),
            Elevation::Card => egui::Frame::NONE
                .fill(pal.panel_raised)
                .stroke(Stroke::new(1.0, pal.grid_strong))
                .corner_radius(CornerRadius::same(pal.corner_radius))
                .inner_margin(Margin::same(space::S2 as i8))
                .outer_margin(Margin::symmetric(0, space::S1 as i8)),
        }
    }
}

/// A hairline separating two surfaces. Painting it as part of a panel's frame — rather
/// than as an `ui.separator()` inside it — keeps it flush with the panel edge.
pub fn hairline(pal: &Palette) -> Stroke {
    Stroke::new(1.0, pal.grid_strong)
}

/// The shadow used for surfaces that float over the layout: windows and menus.
pub fn overlay_shadow(pal: &Palette) -> Shadow {
    Shadow {
        offset: [0, 2],
        blur: 12,
        spread: 0,
        color: pal.shadow,
    }
}

// ---- focus --------------------------------------------------------------------------

/// Width of the focus ring's stroke.
const FOCUS_WIDTH: f32 = 2.0;
/// How far the ring sits outside the widget, so it reads as a ring and not a border.
const FOCUS_OFFSET: f32 = 1.5;

/// The rectangle the focus ring is drawn on for a widget occupying `rect`.
pub fn focus_ring_rect(rect: egui::Rect) -> egui::Rect {
    rect.expand(FOCUS_OFFSET)
}

/// Draw a ring around whatever widget currently holds keyboard focus.
///
/// egui's [`Widgets::style`](egui::style::Widgets::style) returns the *active* visuals for
/// a focused widget, which makes a tabbed-to button look pressed and an untabbed one look
/// the same as it did — so keyboard navigation is invisible without this. Painting it once
/// per frame on a foreground layer, from the focused id's stored response, covers every
/// widget in the app including ones added later, with no call-site changes.
///
/// Call at the end of the frame, after every panel has been laid out, so the response for
/// the focused widget exists in this frame's memory.
pub fn paint_focus_ring(ctx: &Context, pal: &Palette) {
    let Some(id) = ctx.memory(|m| m.focused()) else {
        return;
    };
    let Some(resp) = ctx.read_response(id) else {
        return;
    };
    // Text edits draw their own focus indication and are usually flush against a label;
    // an extra ring around them reads as a rendering bug.
    if !resp.sense.interactive() || resp.rect.width() <= 0.0 {
        return;
    }
    // A text edit: the kit's field (`kit::field`) shows its focus as its lit well — one
    // indication, not a ring around the well's edge (round 26).
    if egui::text_edit::TextEditState::load(ctx, id).is_some() {
        return;
    }
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("cantus-focus-ring"),
    ));
    painter.rect_stroke(
        focus_ring_rect(resp.rect),
        CornerRadius::same(pal.corner_radius + 2),
        Stroke::new(FOCUS_WIDTH, pal.focus),
        egui::StrokeKind::Outside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// r45:polish — small SemiBold at 125 % (round 44's review: «Equallzer», «Plano roll»,
    /// «Orígenes»): a bold role steps to the heaviest weight of its face whose accents stand
    /// clear at the pixel size it is drawn at — Slate's section title (Barlow SemiBold 11 pt)
    /// is set in Regular at 100 % and 125 %, where Barlow's Medium fuses its «i» too, and
    /// stays SemiBold from 20 px; IBM Plex never steps.
    #[test]
    fn a_small_bold_steps_to_a_weight_whose_accents_stand_clear() {
        use crate::kit::system::Face;
        use role::legible::family;
        assert_eq!(family(Face::Barlow, "cond-semibold", 11.0), "cond");
        assert_eq!(family(Face::Barlow, "cond-semibold", 13.75), "cond");
        assert_eq!(family(Face::Barlow, "cond-semibold", 17.0), "cond-medium");
        assert_eq!(family(Face::Barlow, "cond-semibold", 22.0), "cond-semibold");
        assert_eq!(family(Face::Barlow, "cond", 13.0), "cond");
        assert_eq!(family(Face::Sofia, "cond-semibold", 17.5), "cond-medium");
        assert_eq!(family(Face::Sofia, "cond-semibold", 14.0), "cond-semibold");
        for px in [8.0, 10.625, 11.0, 13.75, 16.0] {
            assert_eq!(family(Face::Plex, "cond-semibold", px), "cond-semibold");
        }
        // Through the role, on the painting thread's density.
        let was = crate::kit::system::face();
        crate::kit::system::set_face(Face::Barlow);
        role::set_pixels_per_point(1.25);
        let f = role::Role::Section.font(1.0);
        role::set_pixels_per_point(2.0);
        let g = role::Role::Section.font(1.0);
        role::set_pixels_per_point(1.0);
        crate::kit::system::set_face(was);
        assert_eq!(f.family, FontFamily::Name("cond".into()));
        assert_eq!(g.family, FontFamily::Name("cond-semibold".into()));
    }

    /// r45:polish — the same rule for Medium (the integrator's decision of 2026-12-06):
    /// Barlow's Medium fuses the «i» from 10.5 to 14 px (`examples/accent_gap.rs`), so
    /// Slate's titles (13 pt) and controls (12 pt) are set in Regular at 100 % and stay
    /// Medium at 125 % (15 and 16.25 px); Sofia's 600 has no lighter file that opens its
    /// accents (its 500 fuses at the same sizes) and keeps; the strong text style's font
    /// follows the window's density too.
    #[test]
    fn a_medium_steps_to_regular_where_its_accents_close() {
        use crate::kit::system::Face;
        use role::legible::family;
        for px in [10.5, 12.0, 13.0, 14.0] {
            assert_eq!(family(Face::Barlow, "cond-medium", px), "cond", "{px} px");
        }
        for px in [9.0, 14.5, 15.0, 16.25, 20.0] {
            assert_eq!(
                family(Face::Barlow, "cond-medium", px),
                "cond-medium",
                "{px} px"
            );
        }
        assert_eq!(family(Face::Sofia, "cond-medium", 12.0), "cond-medium");
        assert_eq!(family(Face::Sofia, "cond-medium", 13.0), "cond-medium");
        for px in [12.0, 13.0, 15.0] {
            assert_eq!(family(Face::Plex, "cond-medium", px), "cond-medium");
            assert_eq!(family(Face::PlexInk, "cond-medium", px), "cond-medium");
        }
        let was = crate::kit::system::face();
        crate::kit::system::set_face(Face::Barlow);
        let at = |ppp: f32, r: role::Role| {
            role::set_pixels_per_point(ppp);
            let f = r.font(1.0).family;
            role::set_pixels_per_point(1.0);
            f
        };
        let title_100 = at(1.0, role::Role::Title);
        let control_100 = at(1.0, role::Role::Control);
        let title_125 = at(1.25, role::Role::Title);
        let control_125 = at(1.25, role::Role::Control);
        let strong_100 = strong_font(1.0).family;
        let strong_125 = strong_font(1.25).family;
        crate::kit::system::set_face(was);
        let name = |n: &str| FontFamily::Name(n.into());
        assert_eq!(title_100, name("cond"));
        assert_eq!(control_100, name("cond"));
        assert_eq!(title_125, name("cond-medium"));
        assert_eq!(control_125, name("cond-medium"));
        // 13 px: SemiBold and Medium fuse; 16.25 px: SemiBold stands clear.
        assert_eq!(strong_100, name("cond"));
        assert_eq!(strong_125, name("strong"));
    }

    #[test]
    fn every_named_style_is_installed() {
        let ctx = Context::default();
        install_style(&ctx);
        let style = ctx.style_of(egui::Theme::Dark);
        for name in named_styles() {
            assert!(
                style.text_styles.contains_key(&name),
                "views can ask for {name:?} but install_style does not define it"
            );
        }
        // And the built-in styles keep their Cantus sizes rather than egui's defaults.
        assert_eq!(style.text_styles[&TextStyle::Body].size, 13.0);
        assert_eq!(
            style.text_styles[&TextStyle::Heading].family,
            family_strong()
        );
    }

    #[test]
    fn spacing_lands_on_the_grid() {
        let ctx = Context::default();
        install_style(&ctx);
        let style = ctx.style_of(egui::Theme::Dark);
        let s = &style.spacing;
        let on_grid = |v: f32| (v / space::GRID).fract() == 0.0;
        for (what, v) in [
            ("item_spacing.x", s.item_spacing.x),
            ("item_spacing.y", s.item_spacing.y),
            ("button_padding.x", s.button_padding.x),
            ("button_padding.y", s.button_padding.y),
            ("indent", s.indent),
            ("interact_size.y", s.interact_size.y),
            ("slider_width", s.slider_width),
            ("icon_width", s.icon_width),
            ("scroll.bar_width", s.scroll.bar_width),
        ] {
            assert!(on_grid(v), "{what} = {v} is off the 4-px grid");
        }
        assert_eq!(space::snap(13.0), 12.0);
        assert_eq!(space::snap(14.0), 16.0);
    }

    #[test]
    fn fonts_load_and_resolve_latin_and_accents() {
        let ctx = Context::default();
        install_fonts(&ctx);
        install_style(&ctx);
        // Fonts are only realized once a frame has run; no GPU here, so acknowledge the
        // font-atlas upload epaint expects a renderer to take.
        ctx.run_ui(Default::default(), |_| {})
            .textures_delta
            .clear();
        // Spanish needs the accented forms; a missing face would lay out as zero width.
        for family in [
            FontFamily::Proportional,
            FontFamily::Monospace,
            family_strong(),
            family_mono_strong(),
        ] {
            let w = ctx.fonts_mut(|f| {
                f.layout_no_wrap(
                    "Añadir efecto 1234".into(),
                    FontId::new(13.0, family.clone()),
                    egui::Color32::WHITE,
                )
                .size()
                .x
            });
            assert!(w > 50.0, "{family:?} laid out suspiciously narrow: {w}");
        }
    }

    /// Every rect stroked in `color`, however deeply nested in the shape tree.
    fn strokes_of(shapes: &[egui::epaint::ClippedShape], color: egui::Color32) -> usize {
        fn walk(shape: &egui::Shape, color: egui::Color32, n: &mut usize) {
            match shape {
                egui::Shape::Rect(r) if r.stroke.color == color => *n += 1,
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, color, n)),
                _ => {}
            }
        }
        let mut n = 0;
        for s in shapes {
            walk(&s.shape, color, &mut n);
        }
        n
    }

    #[test]
    fn a_focused_widget_gets_a_ring_and_an_unfocused_one_does_not() {
        // egui paints a focused widget with its *active* visuals, so without this ring
        // keyboard navigation is invisible. This is the test that says it is not.
        let ctx = Context::default();
        install_style(&ctx);
        let pal = crate::theme::ink_and_gold_palette();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(400.0, 200.0),
            )),
            ..Default::default()
        };

        // Nothing focused: no ring.
        let mut out = ctx.run_ui(input.clone(), |ui| {
            let _ = ui.button("focus me");
            paint_focus_ring(ui.ctx(), &pal);
        });
        out.textures_delta.clear();
        assert_eq!(
            strokes_of(&out.shapes, pal.focus),
            0,
            "a ring was painted with nothing focused"
        );

        // Focus the button, the way Tab would.
        let mut out = ctx.run_ui(input.clone(), |ui| {
            ui.button("focus me").request_focus();
        });
        out.textures_delta.clear();

        // Now it wears the ring.
        let mut out = ctx.run_ui(input, |ui| {
            let _ = ui.button("focus me");
            paint_focus_ring(ui.ctx(), &pal);
        });
        out.textures_delta.clear();
        assert_eq!(
            strokes_of(&out.shapes, pal.focus),
            1,
            "the focused widget should wear exactly one focus ring"
        );
    }

    #[test]
    fn focus_ring_sits_outside_the_widget() {
        let r = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(40.0, 24.0));
        let ring = focus_ring_rect(r);
        assert!(ring.contains_rect(r));
        assert!(ring.min.x < r.min.x && ring.max.y > r.max.y);
    }
}
