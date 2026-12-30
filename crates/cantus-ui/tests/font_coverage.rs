//! Every character Cantus can put on screen has a glyph in the fonts it installs
//! (`design::install_fonts`): each text face's chain — IBM Plex (SIL OFL 1.1) and the
//! emoji-icon-font fallback (MIT) — covers every character of every locale string (both
//! languages, the instruments' and effects' areas, the verse files) and every non-ASCII
//! character or `\u{…}` escape written in the interface's source. Round 26: egui's other
//! default fonts (Ubuntu Light under the Ubuntu Font Licence, Hack under the Bitstream Vera
//! licence, Noto Emoji) were never in a chain, and they are no longer built in; this test
//! is what proves nothing depended on them.

//! Drawn text only: locale lines that are not `#` comments, the content manifest's strings,
//! and in the source of the crates whose text the interface shows (`cantus-ui`,
//! `cantus-plugins`, `cantus-core`, `cantus-content`, `cantus-host`, `cantus-export`) the
//! string literals and the char literals that are not
//! match patterns — a pattern (`Some('♯') | … =>`) is a parsing table, input never shown.

use cantus_ui::design::{self, role::Role};
use egui::FontFamily;
use std::collections::BTreeMap;
use std::path::Path;

fn files(dir: &Path, ext: &str, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            files(&p, ext, out);
        } else if p.extension().is_some_and(|x| x == ext) {
            out.push(p);
        }
    }
}

/// The character a `\u{…}` escape stands for, and the bytes it spans after the backslash.
fn escape_at(s: &[char], i: usize) -> Option<(char, usize)> {
    // s[i] == '\\'
    match s.get(i + 1)? {
        'u' if s.get(i + 2) == Some(&'{') => {
            let end = (i + 3..s.len()).find(|&j| s[j] == '}')?;
            let hex: String = s[i + 3..end].iter().collect();
            let c = u32::from_str_radix(&hex, 16)
                .ok()
                .and_then(char::from_u32)?;
            Some((c, end + 1 - i))
        }
        'n' | 't' | 'r' | '0' => Some(('\n', 2)),
        &c => Some((c, 2)),
    }
}

/// What a Rust source can draw: the characters of its string literals and of the char
/// literals that are not match patterns. Comments, attribute arguments (`reason = "…"`),
/// char literals in a pattern (`Some('♯') | … =>`, a parsing table: input, never output)
/// and range bounds (`'\u{300}'..='\u{36f}'`, a filter's comparison) are left out. `where` gets the first place each character was seen.
fn drawable_in_source(text: &str, file: &str, out: &mut BTreeMap<char, String>) {
    let mut in_str = false;
    let lines: Vec<&str> = text.lines().collect();
    for (n, line) in lines.iter().enumerate() {
        if !in_str {
            let t = line.trim_start();
            // A file's unit tests (`#[cfg(test)] mod …`, at its end by the house style)
            // hold test data and assertion messages, never drawn.
            if t.starts_with("#[cfg(test)]")
                && lines[n + 1..]
                    .iter()
                    .map(|l| l.trim_start())
                    .find(|l| !l.is_empty())
                    .is_some_and(|l| l.starts_with("mod ") || l.starts_with("pub mod "))
            {
                break;
            }
            if t.starts_with("//") || t.starts_with("#[") || t.starts_with("reason =") {
                continue;
            }
        }
        let s: Vec<char> = line.chars().collect();
        let mut i = 0;
        let put = |c: char, out: &mut BTreeMap<char, String>| {
            out.entry(c).or_insert_with(|| format!("{file}:{}", n + 1));
        };
        while i < s.len() {
            let c = s[i];
            if in_str {
                match c {
                    '\\' => {
                        let (e, len) = escape_at(&s, i).unwrap_or(('\\', 1));
                        put(e, out);
                        i += len;
                        continue;
                    }
                    '"' => in_str = false,
                    _ => put(c, out),
                }
                i += 1;
                continue;
            }
            match c {
                '/' if s.get(i + 1) == Some(&'/') => break,
                '"' => in_str = true,
                '\'' => {
                    // A char literal: 'x' or '\u{…}' / '\n'; anything else is a lifetime.
                    let lit = if s.get(i + 1) == Some(&'\\') {
                        escape_at(&s, i + 1)
                            .filter(|&(_, len)| s.get(i + 1 + len) == Some(&'\''))
                            .map(|(e, len)| (e, i + 1 + len + 1))
                    } else if s.get(i + 2) == Some(&'\'') {
                        s.get(i + 1).map(|&e| (e, i + 3))
                    } else {
                        None
                    };
                    if let Some((e, next)) = lit {
                        let rest: String = s[next..].iter().collect();
                        let rest = rest.trim_start().trim_start_matches(')').trim_start();
                        let pattern = rest.starts_with('|') || rest.starts_with("=>");
                        // A range's bound (`'a'..='z'`, `..'z'`): compared, never drawn.
                        let before: String = s[..i].iter().collect();
                        let bound = rest.starts_with("..")
                            || before.trim_end().ends_with("..")
                            || before.trim_end().ends_with("..=");
                        if !pattern && !bound {
                            put(e, out);
                        }
                        i = next;
                        continue;
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }
}

/// The manifests whose strings the interface draws (r34:stems: the models' too).
const MANIFESTS: [&str; 2] = [
    "cantus-content/manifest/content.json",
    "cantus-content/manifest/models.json", // r34:stems
];

fn used_characters() -> BTreeMap<char, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut chars = BTreeMap::new();
    let mut texts = Vec::new();
    files(&root.join("locales"), "txt", &mut texts);
    assert!(
        texts.len() > 60,
        "the locale files were found: {}",
        texts.len()
    );
    for f in &texts {
        let name = f.strip_prefix(root).unwrap_or(f).display().to_string();
        for (n, line) in std::fs::read_to_string(f).unwrap().lines().enumerate() {
            // `#` lines are the files' comments; everything else is shown.
            if line.trim_start().starts_with('#') {
                continue;
            }
            for c in line.chars() {
                chars
                    .entry(c)
                    .or_insert_with(|| format!("{name}:{}", n + 1));
            }
        }
    }
    let mut sources = Vec::new();
    files(&root.join("src"), "rs", &mut sources);
    files(&root.join("../cantus-plugins/src"), "rs", &mut sources);
    // Crates whose strings the interface draws as they are: parameter names and units
    // (`cantus-core`'s descriptors: °, ×…), the content manager's messages, the plug-in
    // host's scan reports, the export's summaries (round 26, the second review).
    for other in [
        "cantus-core",
        "cantus-content",
        "cantus-host",
        "cantus-export",
    ] {
        files(&root.join("..").join(other).join("src"), "rs", &mut sources);
    }
    for f in &sources {
        let name = f.strip_prefix(root).unwrap_or(f).display().to_string();
        drawable_in_source(&std::fs::read_to_string(f).unwrap(), &name, &mut chars);
    }
    // The sound packs' names, descriptions and credits come from the manifest; the
    // models' names, descriptions, licence and provenance rows from theirs (r34:stems).
    fn strings(v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::String(s) => out.push(s.clone()),
            serde_json::Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
            serde_json::Value::Object(o) => o.values().for_each(|x| strings(x, out)),
            _ => {}
        }
    }
    for file in MANIFESTS {
        let manifest = root.join("..").join(file);
        let json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&manifest).unwrap()).unwrap();
        let mut texts = Vec::new();
        strings(&json, &mut texts);
        assert!(texts.len() > 50, "{file}'s strings were found");
        for t in texts {
            for c in t.chars() {
                chars.entry(c).or_insert_with(|| file.to_string());
            }
        }
    }
    chars.retain(|c, _| !c.is_control() && *c != '\u{feff}');
    chars
}

/// Whether `face` (a font file and its index) maps `c` to a glyph.
fn maps(data: &egui::FontData, c: char) -> bool {
    use skrifa::MetadataProvider;
    skrifa::FontRef::from_index(&data.font, data.index)
        .map(|f| f.charmap().map(c).is_some())
        .unwrap_or(false)
}

#[test]
fn every_character_the_interface_shows_has_a_glyph() {
    let chars = used_characters();
    assert!(
        chars.contains_key(&'ñ') && chars.contains_key(&'…'),
        "the scan found text"
    );
    let defs = design::font_definitions();
    let mut families = vec![
        FontFamily::Proportional,
        FontFamily::Monospace,
        design::family_strong(),
        design::family_mono_strong(),
        // Round 51: the lettering's semi-bold italic (Comprimo's edited style).
        design::family_sans_strong_italic(),
    ];
    families.extend(Role::ALL.iter().map(|r| r.family()));
    let mut missing = Vec::new();
    for family in &families {
        let chain = &defs.families[family];
        assert!(!chain.is_empty(), "{family:?} has no font");
        for (&c, at) in &chars {
            // Spaces are laid out by advance, not drawn; egui handles them without a glyph.
            if c.is_whitespace() {
                continue;
            }
            if !chain.iter().any(|k| maps(&defs.font_data[k], c)) {
                missing.push(format!("{family:?}: {c:?} (U+{:04X}) at {at}", c as u32));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "{} characters without a glyph (a replacement box on screen):\n{}",
        missing.len(),
        missing.join("\n")
    );
}

/// The scanner reads drawn text, not parsing tables, comments or attributes.
#[test]
fn the_scan_takes_strings_and_shown_chars_but_not_patterns_comments_or_attributes() {
    let src = r#"
// a comment with ▾
#[expect(dead_code, reason = "▼ chips")]
    reason = "▼ chips"
fn f(c: Option<char>) -> &'static str {
    match c {
        Some('♯') | Some('#') => "sharp",
        Some('♭') => "flat \u{3c4}",
        _ => "x",
    }
}
fn g(s: &mut String) { s.push('•'); s.push_str("Ü\u{2026}"); } // trailing ●
fn h(s: &str) -> String { s.chars().filter(|c| !('\u{300}'..='\u{36f}').contains(c)).collect() }
fn k(c: char) -> bool { matches!(c, 'α'..'ω' | '\u{2190}'..) || ('Ā'..='ž').contains(&c) }
#[cfg(test)]
mod tests {
    fn data() -> &'static str { "日本 ⇝" }
}
"#;
    let mut got = BTreeMap::new();
    drawable_in_source(src, "t.rs", &mut got);
    let chars: String = got.keys().filter(|c| !c.is_ascii()).collect();
    assert_eq!(chars, "Üτ•…");
    assert!(got.contains_key(&'s') && !got.contains_key(&'♯'));
}

/// Only fonts whose licences are OSI-approved are built in (SignPath's condition,
/// `docs/signing/README.md` §2): IBM Plex, Barlow and Sofia Sans (all SIL OFL-1.1) and
/// emoji-icon-font (MIT), and the music signs subset from Noto Music (SIL OFL-1.1, round 51).
/// egui's own defaults — Ubuntu Light (Ubuntu Font Licence) and Hack
/// (Bitstream Vera licence) are not OSI-approved — are compiled out (`default_fonts` off for
/// egui and eframe).
///
/// Round 39 (ADR 0111) updated this test: the kit bundles Barlow Semi Condensed and Sofia
/// Sans for its faces (`kit/faces.rs`), so it no longer holds "only Plex"; it holds every
/// built-in file is one of the bundled OFL/MIT files, and every chain is the face's file,
/// then (when it differs) the Plex file of the same role, then the emoji fallback.
#[test]
fn only_ofl_faces_and_the_emoji_fallback_are_built_in() {
    assert_eq!(
        egui::FontDefinitions::builtin_font_names(),
        &[] as &[&str],
        "egui's default fonts are compiled in (a dependency turned `default_fonts` on)"
    );
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/fonts");
    for licence in [
        "LICENSE-OFL.txt",
        "LICENSE-OFL-Barlow.txt",
        "LICENSE-OFL-Sofia-Sans.txt",
        "LICENSE-OFL-Noto-Music.txt", // r51:w-editors
        "LICENSE-emoji-icon-font.txt",
    ] {
        let text = std::fs::read_to_string(dir.join(licence)).unwrap();
        assert!(
            text.contains("SIL OPEN FONT LICENSE") || licence.contains("emoji"),
            "{licence} is the OFL"
        );
    }
    // The bundled files with an OSI-approved licence, by their bytes.
    let allowed: Vec<(String, Vec<u8>)> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "ttf"))
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            assert!(
                [
                    "IBMPlex",
                    "BarlowSemiCondensed-",
                    "SofiaSans",
                    "NotoMusic-Signs", // r51:w-editors
                    "emoji-icon-font"
                ]
                .iter()
                .any(|w| name.starts_with(w)),
                "{name} is bundled without a known OFL/MIT licence"
            );
            (name, std::fs::read(&p).unwrap())
        })
        .collect();
    let known = |bytes: &[u8]| allowed.iter().any(|(_, b)| b == bytes);
    // Every face's own files (not only the current theme's) are bundled OFL files.
    for face in cantus_ui::kit::system::Face::ALL {
        for (key, bytes) in cantus_ui::kit::faces::data(face) {
            assert!(known(bytes), "{face:?}: {key} is not a bundled OFL file");
        }
    }
    let defs = design::font_definitions();
    for (key, data) in &defs.font_data {
        assert!(
            known(&data.font),
            "{key} is built in but is not a bundled OFL/MIT file"
        );
    }
    assert!(defs.font_data.contains_key("emoji-icon-font"));
    // Every chain: the face's file, the Plex file of its role when that differs, the music
    // signs (r51:w-editors), then the emoji fallback — so a character the face lacks is drawn
    // by Plex, a ♯ by the signs, never by nothing.
    for (family, chain) in &defs.families {
        assert!((3..=4).contains(&chain.len()), "{family:?}: {chain:?}");
        assert_eq!(
            chain.last().map(String::as_str),
            Some("emoji-icon-font"),
            "{family:?}: {chain:?}"
        );
        assert_eq!(
            chain[chain.len() - 2],
            design::music_signs_for(&chain[0]),
            "{family:?}: {chain:?}"
        );
        for key in chain {
            assert!(
                defs.font_data.contains_key(key),
                "{family:?}: {key} is not registered"
            );
        }
    }
}

/// The models' manifest is scanned: its names, licence and provenance rows are drawn in
/// Settings ▸ Models and the stems panel (integration review #6). // r34:stems
#[test]
fn the_models_manifest_is_scanned() {
    assert!(MANIFESTS.contains(&"cantus-content/manifest/models.json"));
}

/// The lettering's semi-bold italic (round 51) is IBM Plex Sans SemiBold Italic as IBM
/// publishes it — "Plex" is a Reserved Font Name, so it is bundled unmodified — and a unit's
/// lettering in `Weight::SemiBoldItalic` is set in it, condensed or not.
#[test]
fn the_semi_bold_italic_is_plex_sans_as_published() {
    use cantus_ui::kit::skin::Weight;
    use skrifa::raw::types::NameId;
    use skrifa::MetadataProvider;
    let defs = design::font_definitions();
    let chain = &defs.families[&design::family_sans_strong_italic()];
    let data = &defs.font_data[&chain[0]];
    let font = skrifa::FontRef::from_index(&data.font, data.index).unwrap();
    let name = |id| {
        font.localized_strings(id)
            .english_or_first()
            .map(|s| s.chars().collect::<String>())
            .unwrap_or_default()
    };
    assert_eq!(name(NameId::TYPOGRAPHIC_FAMILY_NAME), "IBM Plex Sans");
    assert_eq!(name(NameId::TYPOGRAPHIC_SUBFAMILY_NAME), "SemiBold Italic");
    assert!(name(NameId::VERSION_STRING).starts_with("Version 3.005"));
    // The release's file, byte for byte (IBM/plex v6.4.0, IBM-Plex-Sans/fonts/complete/ttf).
    assert_eq!(data.font.len(), 211_072);
    for c in "AÁÉÍÑÓÚÜaáéíñóúü0123456789.,;:¿?¡!«»—–·%°".chars() {
        assert!(maps(data, c), "{c:?} has no glyph in the semi-bold italic");
    }
    for condensed in [false, true] {
        let f = Role::Body.lettered(Weight::SemiBoldItalic, condensed, 1.0);
        assert_eq!(f.family, design::family_sans_strong_italic());
    }
}

/// The readouts' semi-bold mono (round 51: the boards' mono at 600) is IBM Plex Mono
/// SemiBold as IBM publishes it, of the same build (Version 2.005) as the Medium beside it,
/// and a unit's mono readout in `Weight::SemiBold` is set in it while `Weight::Medium` keeps
/// the Medium (the boards' 500).
#[test]
fn the_semi_bold_mono_is_plex_mono_as_published() {
    use skrifa::raw::types::NameId;
    use skrifa::MetadataProvider;
    let defs = design::font_definitions();
    let file = |family: &egui::FontFamily| {
        let chain = &defs.families[family];
        &defs.font_data[&chain[0]]
    };
    let semi = file(&Role::Value.mono_semibold(1.0).family);
    let medium = file(&Role::Value.mono_strong(1.0).family);
    let names = |data: &egui::FontData| {
        let font = skrifa::FontRef::from_index(&data.font, data.index).unwrap();
        let name = |id| {
            font.localized_strings(id)
                .english_or_first()
                .map(|s| s.chars().collect::<String>())
                .unwrap_or_default()
        };
        (name(NameId::FAMILY_NAME), name(NameId::VERSION_STRING))
    };
    assert_eq!(
        names(semi),
        ("IBM Plex Mono SmBld".into(), "Version 2.005".into())
    );
    assert_eq!(
        names(medium),
        ("IBM Plex Mono Medm".into(), "Version 2.005".into())
    );
    // The published file, byte for byte (IBM/plex 73100777, packages/plex-mono/fonts/
    // complete/ttf/IBMPlexMono-SemiBold.ttf).
    assert_eq!(semi.font.len(), 174_608);
    for c in "AÁÉÍÑÓÚÜaáéíñóúü0123456789.,;:¿?¡!«»—–·%°−±×".chars() {
        assert!(maps(semi, c), "{c:?} has no glyph in the semi-bold mono");
    }
}

/// A character as a row of text sets it, in em of its size: its ink's left, top, right and
/// bottom, from the row's start and up from the row's first letter's baseline; and the
/// baseline it stands on, in points down the row.
struct Set {
    chr: char,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    base: f32,
}

fn set(
    fonts: &mut egui::epaint::text::Fonts,
    family: &FontFamily,
    text: &str,
    size: f32,
    ppp: f32,
) -> Vec<Set> {
    let galley = fonts.with_pixels_per_point(ppp).layout_no_wrap(
        text.to_owned(),
        egui::FontId::new(size, family.clone()),
        egui::Color32::WHITE,
    );
    let glyphs = &galley.rows[0].glyphs;
    let line = glyphs[0].pos.y;
    glyphs
        .iter()
        .map(|g| {
            let min = g.pos + g.uv_rect.offset;
            let max = min + g.uv_rect.size;
            Set {
                chr: g.chr,
                left: min.x / size,
                top: (line - min.y) / size,
                right: max.x / size,
                bottom: (line - max.y) / size,
                base: g.pos.y,
            }
        })
        .collect()
}

/// What is wrong with the music signs in `defs`' chains, one line for each: a sign whose ink
/// is not centred on the figure beside it, a flat off the baseline, one much smaller or larger
/// than the capitals, one that touches a neighbour, and — at the sizes and scales the
/// interface uses — one set on another pixel row than the letters.
fn badly_set_signs(defs: egui::FontDefinitions) -> Vec<String> {
    let mut bad = Vec::new();
    let families: Vec<FontFamily> = defs
        .families
        .keys()
        .filter(|f| **f != design::family_music())
        .cloned()
        .collect();
    let italic = |f: &FontFamily| format!("{f:?}").contains("italic");
    let mut fonts = egui::epaint::text::Fonts::new(Default::default(), defs);
    for family in &families {
        for text in ["C\u{266f}4", "A\u{266d}5", "F\u{266e}5"] {
            // Large, so that a pixel is a two-hundredth of an em.
            let g = set(&mut fonts, family, text, 200.0, 1.0);
            let [letter, sign, figure] = &g[..] else {
                panic!("{family:?}: {text} laid out as {} glyphs", g.len());
            };
            let mut say = |what: String| bad.push(format!("{family:?} {text}: {what}"));
            let middle = |s: &Set| 0.5 * (s.top + s.bottom);
            if sign.chr == '\u{266d}' {
                if sign.bottom.abs() > 0.015 {
                    say(format!("the bowl's foot at {:.3} em", sign.bottom));
                }
            } else if (middle(sign) - middle(figure)).abs() > 0.015 {
                say(format!(
                    "its middle at {:.3} em, the figure's at {:.3}",
                    middle(sign),
                    middle(figure)
                ));
            }
            let tall = (sign.top - sign.bottom) / (letter.top - letter.bottom);
            if !(1.0..=1.15).contains(&tall) {
                say(format!("{tall:.2} of the letter's height"));
            }
            // (An italic's C and F lean over what follows.)
            let least = if italic(family) { 0.005 } else { 0.04 };
            for (side, gap) in [
                ("letter", sign.left - letter.right),
                ("figure", figure.left - sign.right),
            ] {
                if gap < least {
                    say(format!("{gap:.3} em from the {side}"));
                }
            }
            for ppp in [1.0, 1.25, 1.5, 2.0] {
                for size in [8.5, 10.5, 11.0, 12.0, 12.5, 13.0, 18.0, 26.0] {
                    let g = set(&mut fonts, family, text, size, ppp);
                    if g.iter().any(|s| s.base != g[0].base) {
                        let at: Vec<f32> = g.iter().map(|s| s.base * ppp).collect();
                        say(format!("{size} pt at {ppp}: baselines on pixels {at:?}"));
                    }
                }
            }
        }
    }
    bad
}

/// A ♯, a ♭ and a ♮ stand beside letters and figures in every family of every face, as they do
/// in print (round 51: egui centres a fallback face's row on the main face's, and the signs'
/// own metrics hung them under the baseline: «C♯3» with the sharp's middle at half the
/// figure's).
#[test]
fn the_music_signs_stand_beside_letters_and_figures() {
    use cantus_ui::kit::system::{face, set_face, Face};
    let was = face();
    let mut bad = Vec::new();
    for f in Face::ALL {
        // (The other tests here hold of any face's fonts.)
        set_face(f);
        let defs = design::font_definitions();
        bad.extend(
            badly_set_signs(defs)
                .into_iter()
                .map(|b| format!("{f:?}, {b}")),
        );
    }
    set_face(was);
    assert!(
        bad.is_empty(),
        "{} signs badly set:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// The check above sees what it is for: signs set 0.17 em low, as they were.
#[test]
fn a_sign_that_hangs_is_seen() {
    let mut defs = design::font_definitions();
    let signs = defs.font_data.get_mut(design::MUSIC_SIGNS).unwrap();
    std::sync::Arc::make_mut(signs).tweak.y_offset_factor = 0.17;
    let bad = badly_set_signs(defs);
    assert!(bad.iter().any(|b| b.contains("the bowl's foot")), "{bad:?}");
    assert!(bad.iter().any(|b| b.contains("its middle")), "{bad:?}");
}
