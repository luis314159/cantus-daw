//! The groove library (ADR 0178): Cantus's own grooves — written for Cantus, CC0, free
//! forever — and the lookups the browser, song blocks (ADR 0179) and MCP read.
//!
//! The built-in grooves are text files in `crates/cantus-core/grooves/`, one a style,
//! compiled in (a few kilobytes each: content like the presets, not a sample pack —
//! ADR 0030). A user's saved grooves are read from disk by the app and joined to these
//! with [`GrooveLib::with`].

use crate::drumgroove::{DrumGroove, SectionKind};
use crate::drumgroove_text::{self as text, GrooveFile, ParseError};
use crate::time::{Ticks, TimeSignature};
use std::sync::OnceLock;

/// Which shelf of the browser a style sits on.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum StyleFamily {
    Church,
    PopRock,
    SoulUrban,
    Electronic,
    Latin,
    JazzBlues,
    Traditional,
}

impl StyleFamily {
    pub const ALL: [StyleFamily; 7] = [
        StyleFamily::Church,
        StyleFamily::PopRock,
        StyleFamily::SoulUrban,
        StyleFamily::Electronic,
        StyleFamily::Latin,
        StyleFamily::JazzBlues,
        StyleFamily::Traditional,
    ];

    /// Its locale key (`grooves.family.pop_rock`).
    pub fn label_key(self) -> &'static str {
        match self {
            StyleFamily::Church => "grooves.family.church",
            StyleFamily::PopRock => "grooves.family.pop_rock",
            StyleFamily::SoulUrban => "grooves.family.soul_urban",
            StyleFamily::Electronic => "grooves.family.electronic",
            StyleFamily::Latin => "grooves.family.latin",
            StyleFamily::JazzBlues => "grooves.family.jazz_blues",
            StyleFamily::Traditional => "grooves.family.traditional",
        }
    }
}

/// A built-in style: its id (the file's `style` line), its shelf and its file.
#[derive(Copy, Clone, Debug)]
pub struct StyleDef {
    pub id: &'static str,
    pub family: StyleFamily,
    /// The file's text.
    pub text: &'static str,
    /// The file's name, for the validator's messages.
    pub file: &'static str,
}

impl StyleDef {
    /// Its locale key (`grooves.style.worship_68`).
    pub fn label_key(&self) -> String {
        style_label_key(self.id)
    }
}

/// A style id's locale key.
pub fn style_label_key(id: &str) -> String {
    format!("grooves.style.{}", id.replace('-', "_"))
}

macro_rules! style {
    ($id:literal, $fam:ident) => {
        StyleDef {
            id: $id,
            family: StyleFamily::$fam,
            text: include_str!(concat!("../grooves/", $id, ".groove")),
            file: concat!("grooves/", $id, ".groove"),
        }
    };
}

/// The built-in styles, in the browser's order.
pub const STYLES: &[StyleDef] = &[
    style!("worship", Church),
    style!("worship-68", Church),
    style!("gospel", Church),
    style!("pop", PopRock),
    style!("rock", PopRock),
    style!("metal", PopRock),
    style!("punk", PopRock),
    style!("country", PopRock),
    style!("funk", SoulUrban),
    style!("soul", SoulUrban),
    style!("hiphop", SoulUrban),
    style!("trap", SoulUrban),
    style!("house", Electronic),
    style!("techno", Electronic),
    style!("dnb", Electronic),
    style!("reggae", Latin),
    style!("ska", Latin),
    style!("cumbia", Latin),
    style!("bossa", Latin),
    style!("samba", Latin),
    style!("jazz", JazzBlues),
    style!("blues-shuffle", JazzBlues),
    style!("blues-128", JazzBlues),
    style!("march", Traditional),
    style!("waltz", Traditional),
];

/// A set of grooves and the questions asked of it.
#[derive(Clone, Debug, Default)]
pub struct GrooveLib {
    grooves: Vec<DrumGroove>,
}

/// What the browser filters by. Every `None` (and an empty text or tag list) lets all
/// through.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filter {
    /// Words that must each be in the name, id, style or a tag (any case).
    pub text: String,
    pub style: Option<String>,
    pub meter: Option<TimeSignature>,
    /// A [`crate::drumgroove::Feel::family`]: `straight`, `swing`, `shuffle`.
    pub feel: Option<&'static str>,
    pub kind: Option<SectionKind>,
    /// Inclusive, 1 … 5.
    pub intensity: Option<(u8, u8)>,
    /// A tempo the groove must be written for, BPM.
    pub tempo: Option<f64>,
    /// Tags it must all carry.
    pub tags: Vec<String>,
    /// Only the user's own (*Mine*).
    pub mine: bool,
}

impl Filter {
    pub fn accepts(&self, g: &DrumGroove) -> bool {
        let m = &g.meta;
        if self.mine && !g.is_mine() {
            return false;
        }
        if self.style.as_deref().is_some_and(|s| s != m.style) {
            return false;
        }
        if self.meter.is_some_and(|x| x != m.meter) {
            return false;
        }
        if self.feel.is_some_and(|f| f != m.feel.family()) {
            return false;
        }
        if self.kind.is_some_and(|k| k != m.kind) {
            return false;
        }
        if let Some((lo, hi)) = self.intensity {
            if m.intensity < lo || m.intensity > hi {
                return false;
            }
        }
        if self.tempo.is_some_and(|t| !m.tempo.contains(t)) {
            return false;
        }
        if !self.tags.iter().all(|t| m.has_tag(t)) {
            return false;
        }
        let hay = format!("{} {} {} {}", g.name, g.id, m.style, m.tags.join(" ")).to_lowercase();
        self.text
            .split_whitespace()
            .all(|w| hay.contains(&w.to_lowercase()))
    }
}

/// Every built-in file, parsed (the ids carry their style: `rock/verse-a`).
pub fn parse_builtin() -> Vec<(StyleDef, Result<GrooveFile, ParseError>)> {
    STYLES
        .iter()
        .map(|s| (*s, text::parse(s.text, "")))
        .collect()
}

impl GrooveLib {
    /// A library of these grooves; of two with one id, the first stays.
    pub fn new(grooves: Vec<DrumGroove>) -> GrooveLib {
        GrooveLib::default().with(grooves)
    }

    /// Cantus's own library, parsed once. A file that does not parse is left out (the
    /// validator's test fails on it long before a release).
    pub fn builtin() -> &'static GrooveLib {
        static LIB: OnceLock<GrooveLib> = OnceLock::new();
        LIB.get_or_init(|| {
            GrooveLib::new(
                parse_builtin()
                    .into_iter()
                    .filter_map(|(_, f)| f.ok())
                    .flat_map(|f| f.grooves)
                    .collect(),
            )
        })
    }

    /// This library and `more` (a user's saved grooves) as one; an id already here wins.
    pub fn with(&self, more: impl IntoIterator<Item = DrumGroove>) -> GrooveLib {
        let mut g = self.grooves.clone();
        for x in more {
            if !g.iter().any(|y| y.id == x.id) {
                g.push(x);
            }
        }
        GrooveLib { grooves: g }
    }

    pub fn all(&self) -> &[DrumGroove] {
        &self.grooves
    }

    pub fn get(&self, id: &str) -> Option<&DrumGroove> {
        self.grooves.iter().find(|g| g.id == id)
    }

    /// The styles it holds: the built-in order first, then any other (saved grooves').
    pub fn styles(&self) -> Vec<String> {
        let mut out: Vec<String> = STYLES
            .iter()
            .filter(|s| self.grooves.iter().any(|g| g.meta.style == s.id))
            .map(|s| s.id.to_string())
            .collect();
        for g in &self.grooves {
            if !g.meta.style.is_empty() && !out.contains(&g.meta.style) {
                out.push(g.meta.style.clone());
            }
        }
        out
    }

    /// **Song blocks' lookup:** the grooves (not fills) of a style and section kind, the
    /// calmest first (by intensity, then id).
    pub fn grooves_of(&self, style: &str, kind: SectionKind) -> Vec<&DrumGroove> {
        let mut v: Vec<&DrumGroove> = self
            .grooves
            .iter()
            .filter(|g| g.meta.style == style && g.meta.kind == kind && !g.is_fill())
            .collect();
        v.sort_by(|a, b| {
            a.meta
                .intensity
                .cmp(&b.meta.intensity)
                .then(a.id.cmp(&b.id))
        });
        v
    }

    /// **Song blocks' lookup:** the fills of a style in a metre that last exactly `length`
    /// ticks ([`crate::drumgroove::FillLength::ticks`]), the calmest first.
    pub fn fills_of(&self, style: &str, meter: TimeSignature, length: Ticks) -> Vec<&DrumGroove> {
        let mut v: Vec<&DrumGroove> = self
            .grooves
            .iter()
            .filter(|g| {
                g.is_fill() && g.meta.style == style && g.meta.meter == meter && g.length == length
            })
            .collect();
        v.sort_by(|a, b| {
            a.meta
                .intensity
                .cmp(&b.meta.intensity)
                .then(a.id.cmp(&b.id))
        });
        v
    }

    /// What passes a filter, in the library's order (style by style, as written).
    pub fn search(&self, f: &Filter) -> Vec<&DrumGroove> {
        self.grooves.iter().filter(|g| f.accepts(g)).collect()
    }
}

/// The built-in style an id names.
pub fn style(id: &str) -> Option<&'static StyleDef> {
    STYLES.iter().find(|s| s.id == id)
}
