//! The note's techniques and the instrument's playing profile (round 45, ADR 0170).
//!
//! A technique is a [`TechId`] — an **open set**: the MIDI 2.0 Note-On Orchestral
//! Articulation Profile's own codes where it has one (M2-123-UM v1.0, Tables 7–15), a Cantus
//! range for what it lacks (the guitar's), and a track's own (a hosted map's). Techniques
//! fall in eight exclusive [`Group`]s, so a note holds at most one of each: palm mute **with**
//! a harmonic, sul ponticello **with** tremolo. [`NoteTech`] is `Copy` and rides in the
//! snapshot's note events to the instrument without an allocation.
//!
//! Stored by **name**, never by number: the registry [`TECHS`] is append only.

use crate::note_art::{Articulation, Bow, BowPart, BowStart, NoteArt};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A technique's id. `0` is none.
///
/// - `0x1000`–`0x1FFF`: a MIDI 2.0 profile code, `classification << 8 | subclass << 4 |
///   variation` — the Note On's attribute type, and the top byte of its attribute data.
/// - `0x8000`–`0xBFFF`: Cantus's own, for what the profile lacks.
/// - `0xC000`–`0xFFFF`: a track's own techniques, named in its hosted map
///   ([`crate::play_profile_map::TechMap`]).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TechId(pub u16);

impl TechId {
    pub const NONE: TechId = TechId(0);

    /// A MIDI 2.0 profile code: classification `0x10`–`0x1F`, subclass and variation 0–15.
    pub const fn m2(class: u8, sub: u8, var: u8) -> TechId {
        TechId(((class as u16) << 8) | (((sub & 15) as u16) << 4) | (var & 15) as u16)
    }
    /// Cantus's own technique `n` (`n` < `0x4000`).
    pub const fn cantus(n: u16) -> TechId {
        TechId(0x8000 | (n & 0x3FFF))
    }
    /// A track's own technique `n`, as its map names it. Bits 13–11 of `n` are its group
    /// (r45 fix-engine, review A-M5: [`Self::own`]), so `user:3` is a stroke, as round 45's
    /// first maps stored it.
    pub const fn user(n: u16) -> TechId {
        TechId(0xC000 | (n & 0x3FFF))
    }
    /// r45 fix-engine (review A-M5) — a track's own technique number `k` (< 2048) of `group`:
    /// the group rides in the id, so a note places it in its group's slot with no map at
    /// hand (an own colour combines with a stroke, as the map's `OwnTech::group` says).
    pub const fn own(group: Group, k: u16) -> TechId {
        TechId::user(((group as u16) << 11) | (k & 0x7FF))
    }
    pub fn is_none(self) -> bool {
        self.0 == 0
    }
    pub fn is_user(self) -> bool {
        self.0 >= 0xC000
    }
    /// The MIDI 2.0 Note On attribute for this technique, when it is a profile code: the
    /// attribute type (the classification) and the attribute data's subclass and variation
    /// (bits 15–8; the direction and the string go in bits 7–6 and 2–0 — [`NoteTech::midi2`]).
    pub fn midi2(self) -> Option<(u8, u16)> {
        (0x1000..=0x1FFF)
            .contains(&self.0)
            .then_some(((self.0 >> 8) as u8, (self.0 & 0xFF) << 8))
    }
    /// Its definition in the registry.
    pub fn def(self) -> Option<&'static TechDef> {
        TECHS.iter().find(|d| d.id == self)
    }
    /// Its group: the registry's, a profile code's by its classification, a track's own as
    /// its map says (stroke until it says otherwise).
    pub fn group(self) -> Group {
        if let Some(d) = self.def() {
            return d.group;
        }
        if self.is_user() {
            return Group::ALL[usize::from((self.0 >> 11) & 7)]; // r45 fix-engine (A-M5)
        }
        match self.0 >> 8 {
            0x14 => Group::Colour,
            0x15 => Group::Pitch,
            _ => Group::Stroke,
        }
    }
    /// The name it is stored under.
    pub fn name(self) -> String {
        if let Some(d) = self.def() {
            return d.name.to_string();
        }
        if self.is_user() {
            return format!("user:{}", self.0 & 0x3FFF);
        }
        if self.midi2().is_some() {
            return format!("m2:{:04x}", self.0);
        }
        format!("c:{:04x}", self.0)
    }
    /// The id a stored name names (`None`: not a technique's name).
    pub fn parse(name: &str) -> Option<TechId> {
        if let Some(d) = TECHS.iter().find(|d| d.name == name) {
            return Some(d.id);
        }
        if let Some(n) = name.strip_prefix("user:") {
            return n
                .parse::<u16>()
                .ok()
                .filter(|n| *n < 0x4000)
                .map(TechId::user);
        }
        let hex = |s: &str| u16::from_str_radix(s, 16).ok();
        if let Some(h) = name.strip_prefix("m2:").and_then(hex) {
            return (0x1000..=0x1FFF).contains(&h).then_some(TechId(h));
        }
        if let Some(h) = name.strip_prefix("c:").and_then(hex) {
            return (0x8000..0xC000).contains(&h).then_some(TechId(h));
        }
        None
    }
    /// Its locale key (`areas/roll.*`), or `None` for a track's own (its map names it).
    pub fn name_key(self) -> Option<&'static str> {
        self.def().map(|d| d.key)
    }
}

/// The eight exclusive groups (ADR 0170): a note holds at most one technique of each.
/// **Never reorder** — a [`NoteTech`] keeps one slot per group by this index.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Group {
    /// How the note is struck or drawn.
    Stroke = 0,
    /// A colour over the stroke: palm mute, sul ponticello, sul tasto, a mute.
    Colour = 1,
    Harmonic = 2,
    /// How it joins the note before it: hammer-on, pull-off, a slide.
    Connect = 3,
    /// A pitch gesture: a bend, a released bend, vibrato.
    Pitch = 4,
    /// Where the bow comes from (ADR 0162).
    BowStart = 5,
    /// Which part of the bow plays (ADR 0162).
    BowPart = 6,
    /// Stress, over any duration: an accent, marcato (round 45, the roll-views review —
    /// MuseScore's `testArticulationCombination`: accent with staccato, as a score writes it).
    Accent = 7,
}

/// r45 fix-engine — the highest string a note may name: the most strings a tuning holds.
pub const MAX_STRING: u8 = crate::tab::MAX_STRINGS as u8;

/// How many groups, so how many slots a [`NoteTech`] has.
pub const GROUPS: usize = 8;

impl Group {
    pub const ALL: [Group; GROUPS] = [
        Group::Stroke,
        Group::Colour,
        Group::Harmonic,
        Group::Connect,
        Group::Pitch,
        Group::BowStart,
        Group::BowPart,
        Group::Accent,
    ];
    /// Its locale key (`areas/roll.*`).
    pub fn name_key(self) -> &'static str {
        match self {
            Group::Stroke => "roll.group.stroke",
            Group::Colour => "roll.group.colour",
            Group::Harmonic => "roll.group.harmonic",
            Group::Connect => "roll.group.connect",
            Group::Pitch => "roll.group.pitch",
            Group::BowStart => "roll.group.bow_start",
            Group::BowPart => "roll.group.bow_part",
            Group::Accent => "roll.group.accent",
        }
    }
}

/// What a technique's value means.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Param {
    /// None: the value is 0.
    None,
    /// Cents, signed (a bend's amount: ±1200; 0 is the instrument's default, a whole tone).
    Cents,
    /// Semitones from the note, signed (a slide's target; 0: from the note before).
    Semitones,
    /// A harmonic's partial, 2–8 (0 is the instrument's choice: the 12th fret's, 2).
    Partial,
    /// r47:drummer (ADR 0183) — a grace note's lead in milliseconds: how far before the
    /// main stroke a flam's grace, and a drag's or ruff's first, is played (0 the
    /// rudiment's default; else 8–80).
    GraceMs,
    /// r47:drummer (ADR 0183) — a roll's strokes per beat (0 the default, 32nds: 8; else
    /// 2–16; 6 and 12 are triplets).
    Rate,
}

impl Param {
    /// The values a technique of this kind may hold.
    pub fn range(self) -> (i16, i16) {
        match self {
            Param::None => (0, 0),
            Param::Cents => (-1200, 1200),
            Param::Semitones => (-24, 24),
            Param::Partial => (0, 8),
            Param::GraceMs => (0, 80), // r47:drummer
            Param::Rate => (0, 16),    // r47:drummer
        }
    }

    /// r47:drummer — the least value past 0 (the default) a kind allows: a partial's 2, a
    /// grace's 8 ms, a roll's 2 strokes a beat; `None` when every value of the range is one.
    fn floor(self) -> Option<i16> {
        match self {
            Param::Partial => Some(2),
            Param::GraceMs => Some(8),
            Param::Rate => Some(2),
            _ => None,
        }
    }

    /// r45 fix-engine (review A-L2/C-4) — whether a technique of this kind may hold `v`: within
    /// [`Self::range`], and a partial is 0 (the instrument's choice) or 2–8 (1 is the
    /// fundamental, no harmonic). r47:drummer — a grace 0 or 8–80 ms, a rate 0 or 2–16.
    pub fn allows(self, v: i16) -> bool {
        let (lo, hi) = self.range();
        (lo..=hi).contains(&v) && self.floor().is_none_or(|f| v == 0 || v >= f)
    }

    /// The nearest value it allows.
    pub fn clamp(self, v: i16) -> i16 {
        let (lo, hi) = self.range();
        let v = v.clamp(lo, hi);
        match self.floor() {
            Some(f) if v > 0 && v < f => f,
            _ => v,
        }
    }
}

/// How the roll marks a technique on a note (drawn by the UI's own painter, ADR 0024).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Glyph {
    /// A line over the note (tenuto): sustain, legato's tie.
    Line,
    Tie,
    /// A dot (staccato), a wedge (spiccato, staccatissimo), an accent's wedge.
    Dot,
    Wedge,
    Accent,
    /// A plus (pizzicato).
    Plus,
    /// Three slashes (tremolo).
    Slashes,
    /// A chop's bar.
    Bar,
    /// Col legno: a stick.
    Stick,
    /// An ✕ (a dead note).
    Cross,
    /// A tap's circle.
    Ring,
    /// Palm mute's bracket ("P.M.").
    Bracket,
    /// Sul ponticello's and sul tasto's position marks; a mute's.
    Bridge,
    Neck,
    Mute,
    /// A diamond (a harmonic).
    Diamond,
    /// An arc (hammer-on, pull-off).
    ArcUp,
    ArcDown,
    /// A slash (a slide), rising into or falling out of the note.
    Slide,
    SlideIn,
    SlideOut,
    /// A curved arrow (a bend), the released bend's falling one.
    Bend,
    Release,
    /// A wavy line (vibrato).
    Wave,
    /// The bow's start (from the string, from the air) and part (a bracket's place).
    OnString,
    FromAir,
    Part,
    /// A track's own: its initial in a box.
    Letter,
    /// Marcato's roof (^).
    Marcato,
    /// r47:drummer (ADR 0183) — grace notes before the note, as a score writes them: one
    /// slashed (a flam), two beamed (a drag), three beamed (a ruff).
    Grace1,
    Grace2,
    Grace3,
}

/// One technique's definition.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TechDef {
    pub id: TechId,
    /// The name it is stored under (append only, never renamed).
    pub name: &'static str,
    /// Its locale key (`areas/roll.*`).
    pub key: &'static str,
    pub group: Group,
    pub param: Param,
    pub glyph: Glyph,
}

/// The techniques Cantus names, as constants.
pub mod tech {
    use super::TechId;
    // Stroke — the seven of ADR 0158 first (their MIDI 2.0 codes; the chop is Cantus's).
    pub const SUSTAIN: TechId = TechId::m2(0x10, 0x0, 0);
    pub const LEGATO: TechId = TechId::m2(0x10, 0x2, 0);
    pub const STACCATO: TechId = TechId::m2(0x11, 0x0, 0);
    pub const SPICCATO: TechId = TechId::m2(0x11, 0x5, 0);
    pub const PIZZICATO: TechId = TechId::m2(0x11, 0xA, 0);
    pub const TREMOLO: TechId = TechId::m2(0x12, 0x0, 0);
    pub const CHOP: TechId = TechId::cantus(0x001);
    pub const STACCATISSIMO: TechId = TechId::m2(0x11, 0x4, 0);
    pub const MARCATO: TechId = TechId::m2(0x10, 0x6, 0);
    pub const DETACHE: TechId = TechId::m2(0x10, 0x5, 0);
    pub const BARTOK: TechId = TechId::m2(0x11, 0xB, 0);
    pub const COL_LEGNO: TechId = TechId::m2(0x11, 0xC, 0);
    pub const COL_LEGNO_TRATTO: TechId = TechId::m2(0x14, 0x2, 0);
    pub const TAP: TechId = TechId::m2(0x11, 0xE, 0);
    pub const DEAD_NOTE: TechId = TechId::cantus(0x003);
    /// Long staccato, louré (mezzo staccato) and portato: what a tenuto and a staccato
    /// together are (MIDI 2.0 Table 9: `0x11/0x8`, `0x11/0x9`).
    pub const LOURE: TechId = TechId::m2(0x11, 0x8, 0);
    pub const PORTATO: TechId = TechId::m2(0x11, 0x9, 0);
    // Stress (its own group: combines with any duration).
    /// An accent (>): MIDI 2.0 has none of its own (`0x10/0x6` is "marcato and accented",
    /// `0x11/0x3` an accented staccato), so it is Cantus's.
    pub const ACCENT: TechId = TechId::cantus(0x060);
    // Colour.
    pub const PALM_MUTE: TechId = TechId::cantus(0x002);
    pub const SUL_PONTICELLO: TechId = TechId::cantus(0x010);
    pub const SUL_TASTO: TechId = TechId::cantus(0x011);
    pub const CON_SORDINO: TechId = TechId::cantus(0x012);
    pub const FLAUTANDO: TechId = TechId::m2(0x14, 0x3, 0);
    // Harmonic.
    pub const HARMONIC: TechId = TechId::m2(0x14, 0x0, 0);
    pub const HARMONIC_ARTIFICIAL: TechId = TechId::m2(0x14, 0x1, 0);
    // Connection.
    pub const HAMMER_ON: TechId = TechId::cantus(0x020);
    pub const PULL_OFF: TechId = TechId::cantus(0x021);
    pub const SLIDE: TechId = TechId::cantus(0x022);
    pub const SLIDE_IN: TechId = TechId::m2(0x15, 0x3, 0);
    pub const SLIDE_OUT: TechId = TechId::m2(0x15, 0x0, 0);
    // Pitch.
    pub const BEND: TechId = TechId::cantus(0x030);
    pub const RELEASE_BEND: TechId = TechId::cantus(0x031);
    pub const VIBRATO: TechId = TechId::m2(0x10, 0x9, 0);
    // The bow (ADR 0162).
    pub const BOW_START_STRING: TechId = TechId::cantus(0x040);
    pub const BOW_START_AIR: TechId = TechId::cantus(0x041);
    pub const BOW_PART_FROG: TechId = TechId::cantus(0x050);
    pub const BOW_PART_MIDDLE: TechId = TechId::cantus(0x051);
    pub const BOW_PART_TIP: TechId = TechId::cantus(0x052);
    pub const BOW_PART_WHOLE: TechId = TechId::cantus(0x053);
    // r47:drummer (ADR 0183) — the drummer's rudiments: MIDI 2.0's same-note repeats (Table
    // 10, classification 0x12): "2 Repeats (percussion: grace/flam)", "3 Repeats (drags,
    // ruffs)", "4 Repeats" (the four-stroke ruff), and a roll as the tremolo's variation 1
    // ("percussion single-note rolls"; a receiver without it falls back to the tremolo, §6.1).
    pub const FLAM: TechId = TechId::m2(0x12, 0x4, 0);
    pub const DRAG: TechId = TechId::m2(0x12, 0x5, 0);
    pub const RUFF: TechId = TechId::m2(0x12, 0x6, 0);
    pub const ROLL: TechId = TechId::m2(0x12, 0x0, 1);
}

const fn def(
    id: TechId,
    name: &'static str,
    key: &'static str,
    group: Group,
    param: Param,
    glyph: Glyph,
) -> TechDef {
    TechDef {
        id,
        name,
        key,
        group,
        param,
        glyph,
    }
}

use Glyph as G;
use Group::{
    Accent as GAccent, BowPart as GPart, BowStart as GStart, Colour, Connect, Harmonic, Pitch,
    Stroke,
};
use Param::{Cents, None as P0, Partial, Semitones};

/// The registry: every technique Cantus names. **Append only**; a name is never changed.
pub static TECHS: &[TechDef] = &[
    def(
        tech::SUSTAIN,
        "sustain",
        "roll.tech.sustain",
        Stroke,
        P0,
        G::Line,
    ),
    def(
        tech::LEGATO,
        "legato",
        "roll.tech.legato",
        Stroke,
        P0,
        G::Tie,
    ),
    def(
        tech::STACCATO,
        "staccato",
        "roll.tech.staccato",
        Stroke,
        P0,
        G::Dot,
    ),
    def(
        tech::SPICCATO,
        "spiccato",
        "roll.tech.spiccato",
        Stroke,
        P0,
        G::Wedge,
    ),
    def(
        tech::PIZZICATO,
        "pizzicato",
        "roll.tech.pizzicato",
        Stroke,
        P0,
        G::Plus,
    ),
    def(
        tech::TREMOLO,
        "tremolo",
        "roll.tech.tremolo",
        Stroke,
        P0,
        G::Slashes,
    ),
    def(tech::CHOP, "chop", "roll.tech.chop", Stroke, P0, G::Bar),
    def(
        tech::STACCATISSIMO,
        "staccatissimo",
        "roll.tech.staccatissimo",
        Stroke,
        P0,
        G::Wedge,
    ),
    def(
        tech::MARCATO,
        "marcato",
        "roll.tech.marcato",
        GAccent,
        P0,
        G::Marcato,
    ),
    def(
        tech::DETACHE,
        "detache",
        "roll.tech.detache",
        Stroke,
        P0,
        G::Line,
    ),
    def(
        tech::BARTOK,
        "bartok_pizzicato",
        "roll.tech.bartok_pizzicato",
        Stroke,
        P0,
        G::Plus,
    ),
    def(
        tech::COL_LEGNO,
        "col_legno",
        "roll.tech.col_legno",
        Stroke,
        P0,
        G::Stick,
    ),
    def(
        tech::COL_LEGNO_TRATTO,
        "col_legno_tratto",
        "roll.tech.col_legno_tratto",
        Stroke,
        P0,
        G::Stick,
    ),
    def(tech::TAP, "tap", "roll.tech.tap", Stroke, P0, G::Ring),
    def(
        tech::DEAD_NOTE,
        "dead_note",
        "roll.tech.dead_note",
        Stroke,
        P0,
        G::Cross,
    ),
    def(
        tech::PALM_MUTE,
        "palm_mute",
        "roll.tech.palm_mute",
        Colour,
        P0,
        G::Bracket,
    ),
    def(
        tech::SUL_PONTICELLO,
        "sul_ponticello",
        "roll.tech.sul_ponticello",
        Colour,
        P0,
        G::Bridge,
    ),
    def(
        tech::SUL_TASTO,
        "sul_tasto",
        "roll.tech.sul_tasto",
        Colour,
        P0,
        G::Neck,
    ),
    def(
        tech::CON_SORDINO,
        "con_sordino",
        "roll.tech.con_sordino",
        Colour,
        P0,
        G::Mute,
    ),
    def(
        tech::FLAUTANDO,
        "flautando",
        "roll.tech.flautando",
        Colour,
        P0,
        G::Neck,
    ),
    def(
        tech::HARMONIC,
        "harmonic",
        "roll.tech.harmonic",
        Harmonic,
        Partial,
        G::Diamond,
    ),
    def(
        tech::HARMONIC_ARTIFICIAL,
        "harmonic_artificial",
        "roll.tech.harmonic_artificial",
        Harmonic,
        Partial,
        G::Diamond,
    ),
    def(
        tech::HAMMER_ON,
        "hammer_on",
        "roll.tech.hammer_on",
        Connect,
        P0,
        G::ArcUp,
    ),
    def(
        tech::PULL_OFF,
        "pull_off",
        "roll.tech.pull_off",
        Connect,
        P0,
        G::ArcDown,
    ),
    def(
        tech::SLIDE,
        "slide",
        "roll.tech.slide",
        Connect,
        Semitones,
        G::Slide,
    ),
    def(
        tech::SLIDE_IN,
        "slide_in",
        "roll.tech.slide_in",
        Connect,
        Semitones,
        G::SlideIn,
    ),
    def(
        tech::SLIDE_OUT,
        "slide_out",
        "roll.tech.slide_out",
        Connect,
        Semitones,
        G::SlideOut,
    ),
    def(tech::BEND, "bend", "roll.tech.bend", Pitch, Cents, G::Bend),
    def(
        tech::RELEASE_BEND,
        "release_bend",
        "roll.tech.release_bend",
        Pitch,
        Cents,
        G::Release,
    ),
    def(
        tech::VIBRATO,
        "vibrato",
        "roll.tech.vibrato",
        Pitch,
        Cents,
        G::Wave,
    ),
    def(
        tech::BOW_START_STRING,
        "bow.start.string",
        "roll.tech.bow_start_string",
        GStart,
        P0,
        G::OnString,
    ),
    def(
        tech::BOW_START_AIR,
        "bow.start.air",
        "roll.tech.bow_start_air",
        GStart,
        P0,
        G::FromAir,
    ),
    def(
        tech::BOW_PART_FROG,
        "bow.part.frog",
        "roll.tech.bow_part_frog",
        GPart,
        P0,
        G::Part,
    ),
    def(
        tech::BOW_PART_MIDDLE,
        "bow.part.middle",
        "roll.tech.bow_part_middle",
        GPart,
        P0,
        G::Part,
    ),
    def(
        tech::BOW_PART_TIP,
        "bow.part.tip",
        "roll.tech.bow_part_tip",
        GPart,
        P0,
        G::Part,
    ),
    def(
        tech::BOW_PART_WHOLE,
        "bow.part.whole",
        "roll.tech.bow_part_whole",
        GPart,
        P0,
        G::Part,
    ),
    // r45:roll — the review's additions (append only): louré, portato, the accent.
    def(tech::LOURE, "loure", "roll.tech.loure", Stroke, P0, G::Line),
    def(
        tech::PORTATO,
        "portato",
        "roll.tech.portato",
        Stroke,
        P0,
        G::Tie,
    ),
    def(
        tech::ACCENT,
        "accent",
        "roll.tech.accent",
        GAccent,
        P0,
        G::Accent,
    ),
    // r47:drummer (ADR 0183) — the rudiments (append only).
    def(
        tech::FLAM,
        "flam",
        "drummer.tech.flam",
        Stroke,
        Param::GraceMs,
        G::Grace1,
    ),
    def(
        tech::DRAG,
        "drag",
        "drummer.tech.drag",
        Stroke,
        Param::GraceMs,
        G::Grace2,
    ),
    def(
        tech::RUFF,
        "ruff",
        "drummer.tech.ruff",
        Stroke,
        Param::GraceMs,
        G::Grace3,
    ),
    def(
        tech::ROLL,
        "roll",
        "drummer.tech.roll",
        Stroke,
        Param::Rate,
        G::Slashes,
    ),
];

/// One technique on a note, and its value (its [`Param`]; 0 the default).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Tech {
    pub id: TechId,
    pub value: i16,
}

impl Tech {
    pub const NONE: Tech = Tech {
        id: TechId::NONE,
        value: 0,
    };
    pub const fn of(id: TechId) -> Tech {
        Tech { id, value: 0 }
    }
    pub const fn with(id: TechId, value: i16) -> Tech {
        Tech { id, value }
    }
    /// What its value means (a technique the registry does not name takes none).
    pub fn param(self) -> Param {
        self.id.def().map_or(Param::None, |d| d.param)
    }
    /// r45 fix-engine (review A-L2/C-4) — whether its value is one its [`Param`] allows.
    pub fn in_range(self) -> bool {
        self.param().allows(self.value)
    }
    /// The word it is stored as: its name, and `=value` when it has one.
    pub fn word(self) -> String {
        if self.value == 0 {
            self.id.name()
        } else {
            format!("{}={}", self.id.name(), self.value)
        }
    }
}

/// A note's techniques (ADR 0170): one per [`Group`], the direction (the bow's or the pick's:
/// MIDI 2.0's Direction field) and the string (MusicXML's numbering, 1 the highest; MIDI 2.0's
/// String Assignment). `Copy`, so it rides to the instrument without an allocation.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct NoteTech {
    slots: [Tech; GROUPS],
    pub dir: Option<Bow>,
    pub string: Option<u8>,
}

impl NoteTech {
    pub const EMPTY: NoteTech = NoteTech {
        slots: [Tech::NONE; GROUPS],
        dir: None,
        string: None,
    };

    /// One technique alone.
    pub fn of(id: TechId) -> NoteTech {
        NoteTech::EMPTY.with(Tech::of(id))
    }

    /// Nothing set: the same as no techniques at all (`Note::tech` holds `None` instead).
    pub fn is_empty(&self) -> bool {
        self.slots.iter().all(|t| t.id.is_none()) && self.dir.is_none() && self.string.is_none()
    }

    /// `Some(self)` unless it is empty — what a note stores.
    pub fn non_empty(self) -> Option<NoteTech> {
        (!self.is_empty()).then_some(self)
    }

    /// The technique of a group.
    pub fn get(&self, group: Group) -> Option<Tech> {
        let t = self.slots[group as usize];
        (!t.id.is_none()).then_some(t)
    }

    pub fn has(&self, id: TechId) -> bool {
        !id.is_none() && self.slots[id.group() as usize].id == id
    }

    /// The value of `id` when the note holds it.
    pub fn value_of(&self, id: TechId) -> Option<i16> {
        self.has(id).then(|| self.slots[id.group() as usize].value)
    }

    /// With `t` set, replacing whatever its group held (`Tech::NONE` changes nothing).
    pub fn with(mut self, t: Tech) -> NoteTech {
        if !t.id.is_none() {
            self.slots[t.id.group() as usize] = t;
        }
        self
    }

    /// Without `id` (nothing changes when the note does not hold it).
    pub fn without(mut self, id: TechId) -> NoteTech {
        if self.has(id) {
            self.slots[id.group() as usize] = Tech::NONE;
        }
        self
    }

    /// With the group emptied.
    pub fn cleared(mut self, group: Group) -> NoteTech {
        self.slots[group as usize] = Tech::NONE;
        self
    }

    /// r45 fix-engine (review A-L2/C-4) — the one range check every way in shares (the
    /// words parsed, `Command::SetNoteTech`, the MCP server): each technique's value as its
    /// [`Param`] allows, a string the most strings a tuning holds (`tab::MAX_STRINGS`) can
    /// name. `Err` says what is out of range.
    pub fn check(&self) -> Result<(), String> {
        if let Some(t) = self.iter().find(|t| !t.in_range()) {
            let (lo, hi) = t.param().range();
            return Err(format!("{} out of range ({lo} to {hi})", t.word()));
        }
        if let Some(s) = self.string.filter(|s| !(1..=MAX_STRING).contains(s)) {
            return Err(format!("string.{s} out of range (1 to {MAX_STRING})"));
        }
        Ok(())
    }

    /// The nearest techniques [`Self::check`] passes: each value brought into its range, a
    /// string no tuning has dropped — what a hand-edited file loads as.
    pub fn repaired(mut self) -> NoteTech {
        for t in self.slots.iter_mut().filter(|t| !t.id.is_none()) {
            t.value = t.param().clamp(t.value);
        }
        self.string = self.string.filter(|s| (1..=MAX_STRING).contains(s));
        self
    }

    /// Its techniques, in group order.
    pub fn iter(&self) -> impl Iterator<Item = Tech> + '_ {
        self.slots.iter().copied().filter(|t| !t.id.is_none())
    }

    /// The MIDI 2.0 Note On attribute (M2-123-UM, Figure 1) for its stroke — or, without one,
    /// its first profile code: the attribute type and the 16-bit data, with the direction
    /// (bits 7–6: 1 down, 2 up) and the string (bits 2–0, 1–6; 7 any other). `None` when the
    /// note holds no profile code.
    pub fn midi2(&self) -> Option<(u8, u16)> {
        // A staccato with an accent is the profile's accented staccato (Table 9, `0x11/0x3`),
        // with a marcato its martellato (`0x11/0x7`, the short marcato — r45 fix-engine,
        // review C-5): one code for the pair.
        let (ty, mut data) = if self.has(tech::STACCATO) && self.has(tech::MARCATO) {
            (0x11, 0x7 << 12)
        } else if self.has(tech::STACCATO) && self.has(tech::ACCENT) {
            (0x11, 0x3 << 12)
        } else {
            self.iter().find_map(|t| t.id.midi2())?
        };
        data |= match self.dir {
            None => 0,
            Some(Bow::Down) => 1 << 6,
            Some(Bow::Up) => 2 << 6,
        };
        // Table 6: 1–6 the strings, 7 any other string (a seventh, an eighth …).
        if let Some(s) = self.string {
            data |= u16::from(s.clamp(1, 7));
        }
        Some((ty, data))
    }

    /// A MIDI 2.0 Note On attribute read back (M2-123-UM, Figure 1): its articulation —
    /// the accented staccato as the pair it is, a staccato and an accent — its direction and
    /// its string. `None` for an attribute type that is not the profile's.
    pub fn from_midi2(ty: u8, data: u16) -> Option<NoteTech> {
        if !(0x10..=0x1F).contains(&ty) {
            return None;
        }
        let sub = data >> 12;
        let mut n = if ty == 0x11 && sub == 0x3 {
            NoteTech::of(tech::STACCATO).with(Tech::of(tech::ACCENT))
        } else if ty == 0x11 && sub == 0x7 {
            // r45 fix-engine (review C-5): martellato, the short marcato.
            NoteTech::of(tech::STACCATO).with(Tech::of(tech::MARCATO))
        } else if ty == 0x10 && sub <= 0x1 {
            // Core sounds span subclasses 0 and 1 (§4.1): the ordinary sustain.
            NoteTech::of(tech::SUSTAIN)
        } else {
            // A variation Cantus does not name is its subclass's (§6.1's fallback).
            let id = TechId(((ty as u16) << 8) | (data >> 8));
            let base = TechId(id.0 & !0xF);
            NoteTech::of(if id.def().is_none() && base.def().is_some() {
                base
            } else {
                id
            })
        };
        n.dir = match (data >> 6) & 3 {
            1 => Some(Bow::Down),
            2 => Some(Bow::Up),
            _ => None,
        };
        // Table 6: 7 is "other string" — which one is not said (r45 fix-engine, C-7).
        n.string = match data & 7 {
            0 | 7 => None,
            s => Some(s as u8),
        };
        Some(n)
    }

    /// The words it is stored as, in a fixed order: the techniques by group, then the
    /// direction and the string.
    pub fn words(&self) -> Vec<String> {
        let mut w: Vec<String> = self.iter().map(Tech::word).collect();
        match self.dir {
            Some(Bow::Down) => w.push("dir.down".into()),
            Some(Bow::Up) => w.push("dir.up".into()),
            None => {}
        }
        if let Some(s) = self.string {
            w.push(format!("string.{s}"));
        }
        w
    }

    /// Read the words back. A word that is not a technique's, or two of one group, is an error.
    pub fn from_words<S: AsRef<str>>(words: &[S]) -> Result<NoteTech, String> {
        let mut n = NoteTech::EMPTY;
        for w in words {
            let w = w.as_ref();
            match w {
                "dir.down" => n.dir = Some(Bow::Down),
                "dir.up" => n.dir = Some(Bow::Up),
                _ => {
                    if let Some(s) = w.strip_prefix("string.") {
                        let s: u8 = s.parse().map_err(|_| format!("bad string: {w}"))?;
                        if s == 0 {
                            return Err(format!("bad string: {w}"));
                        }
                        // r45 fix-engine: past MAX_STRING, `check` below says so.
                        n.string = Some(s);
                        continue;
                    }
                    let (name, value) = match w.split_once('=') {
                        Some((a, v)) => {
                            (a, v.parse::<i16>().map_err(|_| format!("bad value: {w}"))?)
                        }
                        None => (w, 0),
                    };
                    let id =
                        TechId::parse(name).ok_or_else(|| format!("unknown technique: {w}"))?;
                    if n.get(id.group()).is_some() {
                        return Err(format!("two techniques of one group: {w}"));
                    }
                    n = n.with(Tech::with(id, value));
                }
            }
        }
        n.check()?; // r45 fix-engine (review A-L2/C-4)
        Ok(n)
    }

    /// The words of a stored note read back — never an error (r45 fix-engine, review E4: a
    /// hand edit never stops a song from loading). What can be read is kept, brought into
    /// range ([`Self::repaired`]); what cannot is dropped with a warning: a word no technique
    /// has, a second technique of one group, a direction no bow has, a string no tuning has.
    /// A value past any integer is its range's end on its side; a value that is no number is
    /// the technique's default.
    pub fn from_stored_words<S: AsRef<str>>(words: &[S]) -> Result<NoteTech, String> {
        let mut n = NoteTech::EMPTY;
        let mut dropped: Vec<&str> = Vec::new();
        for w in words {
            let w = w.as_ref();
            match w {
                "dir.down" => n.dir = Some(Bow::Down),
                "dir.up" => n.dir = Some(Bow::Up),
                _ => {
                    if let Some(s) = w.strip_prefix("string.") {
                        match s.parse::<u8>() {
                            Ok(s) if (1..=MAX_STRING).contains(&s) => n.string = Some(s),
                            _ => dropped.push(w),
                        }
                        continue;
                    }
                    let (name, value) = match w.split_once('=') {
                        Some((a, v)) => (a, Some(v)),
                        None => (w, None),
                    };
                    let Some(id) = TechId::parse(name) else {
                        dropped.push(w);
                        continue;
                    };
                    if n.get(id.group()).is_some() {
                        dropped.push(w);
                        continue;
                    }
                    let param = Tech::of(id).param();
                    let (lo, hi) = param.range();
                    let v = match value.map(str::trim) {
                        None => 0,
                        Some(v) => match v.parse::<i64>() {
                            Ok(x) => x.clamp(i64::from(lo), i64::from(hi)) as i16,
                            // Digits past any integer: the range's end on their side.
                            Err(_) if is_integer(v) => {
                                if v.starts_with('-') {
                                    lo
                                } else {
                                    hi
                                }
                            }
                            Err(_) => {
                                dropped.push(w);
                                0
                            }
                        },
                    };
                    n = n.with(Tech::with(id, param.clamp(v)));
                }
            }
        }
        if !dropped.is_empty() {
            log::warn!("a stored note's techniques: left out what cannot be read: {dropped:?}");
        }
        Ok(n.repaired())
    }

    /// The techniques a bowed or recorded-string note held before round 45 (ADR 0158, 0162),
    /// exactly.
    pub fn from_art(a: NoteArt) -> NoteTech {
        let mut n = NoteTech::of(art_tech(a.articulation));
        n.dir = a.bow;
        n.string = a.string;
        if let Some(s) = a.start {
            n = n.with(Tech::of(match s {
                BowStart::String => tech::BOW_START_STRING,
                BowStart::Air => tech::BOW_START_AIR,
            }));
        }
        if let Some(p) = a.part {
            n = n.with(Tech::of(match p {
                BowPart::Frog => tech::BOW_PART_FROG,
                BowPart::Middle => tech::BOW_PART_MIDDLE,
                BowPart::Tip => tech::BOW_PART_TIP,
                BowPart::Whole => tech::BOW_PART_WHOLE,
            }));
        }
        n
    }

    /// The bowed view (ADR 0158's `NoteArt`): `Some` when the stroke is one of the seven
    /// articulations, with the direction, the bow's start and part and the string as the note
    /// holds them. What every instrument that reads a note's articulation is handed, so a note
    /// marked before round 45 reaches it exactly as it did.
    pub fn art(&self) -> Option<NoteArt> {
        let stroke = self.get(Group::Stroke)?;
        let articulation = Articulation::ALL
            .into_iter()
            .find(|a| art_tech(*a) == stroke.id)?;
        Some(NoteArt {
            articulation,
            bow: self.dir,
            start: self.get(Group::BowStart).and_then(|t| match t.id {
                tech::BOW_START_STRING => Some(BowStart::String),
                tech::BOW_START_AIR => Some(BowStart::Air),
                _ => None,
            }),
            part: self.get(Group::BowPart).and_then(|t| match t.id {
                tech::BOW_PART_FROG => Some(BowPart::Frog),
                tech::BOW_PART_MIDDLE => Some(BowPart::Middle),
                tech::BOW_PART_TIP => Some(BowPart::Tip),
                tech::BOW_PART_WHOLE => Some(BowPart::Whole),
                _ => None,
            }),
            string: self.string,
        })
    }
}

/// r45 fix-engine — digits with an optional sign (a number too long for any integer).
fn is_integer(v: &str) -> bool {
    let d = v.strip_prefix(['-', '+']).unwrap_or(v);
    !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())
}

/// The technique an articulation of ADR 0158 is.
pub fn art_tech(a: Articulation) -> TechId {
    match a {
        Articulation::Sustain => tech::SUSTAIN,
        Articulation::Legato => tech::LEGATO,
        Articulation::Staccato => tech::STACCATO,
        Articulation::Spiccato => tech::SPICCATO,
        Articulation::Pizzicato => tech::PIZZICATO,
        Articulation::Tremolo => tech::TREMOLO,
        Articulation::Chop => tech::CHOP,
    }
}

impl Serialize for NoteTech {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.words().serialize(s)
    }
}

impl<'de> Deserialize<'de> for NoteTech {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let words = Vec::<String>::deserialize(d)?;
        // r45 fix-engine (review A-L2/C-4): a stored value out of range is repaired.
        NoteTech::from_stored_words(&words).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_registered_name_round_trips_and_is_unique() {
        for (i, d) in TECHS.iter().enumerate() {
            assert_eq!(TechId::parse(d.name), Some(d.id), "{}", d.name);
            assert_eq!(d.id.name(), d.name);
            assert_eq!(d.id.group(), d.group);
            // r47:drummer — the rudiments' names live in the drummer's own locale area.
            let area = d.key.starts_with("roll.tech.") || d.key.starts_with("drummer.tech.");
            assert!(area, "{}", d.key);
            assert!(
                TECHS[..i].iter().all(|o| o.id != d.id && o.name != d.name),
                "{} twice",
                d.name
            );
            let in_range =
                (0x1000..=0x1FFF).contains(&d.id.0) || (0x8000..0xC000).contains(&d.id.0);
            assert!(in_range, "{} {:04x}", d.name, d.id.0);
        }
        // Codes without a name, and a track's own, are stored by number.
        let m = TechId::m2(0x17, 0x9, 0);
        assert_eq!(m.name(), "m2:1790");
        assert_eq!(TechId::parse("m2:1790"), Some(m));
        assert_eq!(TechId::user(3).name(), "user:3");
        assert_eq!(TechId::parse("user:3"), Some(TechId::user(3)));
        assert_eq!(TechId::parse("m2:2000"), None, "not a profile code");
        assert_eq!(TechId::parse("nonsense"), None);
    }

    /// M2-123-UM v1.0, Figure 1 (p. 14): the attribute type is the classification; the data
    /// holds the subclass in bits 15–12, the variation in 11–8, the direction in 7–6 and the
    /// string in 2–0. Pizzicato is classification 0x11, subclass 0xA (Table 9).
    #[test]
    fn a_profile_code_is_the_note_on_attribute_as_the_profile_lays_it_out() {
        assert_eq!(tech::PIZZICATO.midi2(), Some((0x11, 0xA000)));
        assert_eq!(tech::HARMONIC.midi2(), Some((0x14, 0x0000)));
        assert_eq!(tech::COL_LEGNO.midi2(), Some((0x11, 0xC000)));
        assert_eq!(TechId::m2(0x13, 0x2, 0x3).midi2(), Some((0x13, 0x2300)));
        assert_eq!(
            tech::PALM_MUTE.midi2(),
            None,
            "the profile has no palm mute"
        );
        let mut n = NoteTech::of(tech::PIZZICATO);
        n.dir = Some(Bow::Up);
        n.string = Some(3);
        assert_eq!(n.midi2(), Some((0x11, 0xA000 | (2 << 6) | 3)));
        // A guitar's palm mute with a harmonic: the profile code is the harmonic's.
        let g = NoteTech::of(tech::PALM_MUTE).with(Tech::of(tech::HARMONIC));
        assert_eq!(g.midi2(), Some((0x14, 0)));
    }

    #[test]
    fn a_note_holds_one_technique_per_group_and_they_combine_across_groups() {
        let n = NoteTech::of(tech::PALM_MUTE)
            .with(Tech::of(tech::HARMONIC))
            .with(Tech::with(tech::BEND, 200));
        assert!(n.has(tech::PALM_MUTE) && n.has(tech::HARMONIC) && n.has(tech::BEND));
        assert_eq!(n.value_of(tech::BEND), Some(200));
        let n = n.with(Tech::of(tech::SUL_PONTICELLO));
        assert!(!n.has(tech::PALM_MUTE), "same group: replaced");
        assert!(n.has(tech::SUL_PONTICELLO));
        let t = NoteTech::of(tech::TREMOLO).with(Tech::of(tech::SUL_PONTICELLO));
        assert_eq!(t.iter().count(), 2, "sul ponticello with tremolo");
        assert!(t.without(tech::TREMOLO).has(tech::SUL_PONTICELLO));
        assert!(NoteTech::EMPTY.is_empty() && NoteTech::EMPTY.non_empty().is_none());
        assert_eq!(std::mem::size_of::<NoteTech>(), 36);
    }

    #[test]
    fn the_words_round_trip_and_refuse_what_is_not_a_technique() {
        let mut n = NoteTech::of(tech::DEAD_NOTE)
            .with(Tech::of(tech::PALM_MUTE))
            .with(Tech::with(tech::BEND, -150));
        n.dir = Some(Bow::Down);
        n.string = Some(6);
        let w = n.words();
        assert_eq!(
            w,
            [
                "dead_note",
                "palm_mute",
                "bend=-150",
                "dir.down",
                "string.6"
            ]
        );
        assert_eq!(NoteTech::from_words(&w), Ok(n));
        let json = serde_json::to_string(&n).unwrap();
        assert_eq!(
            json,
            r#"["dead_note","palm_mute","bend=-150","dir.down","string.6"]"#
        );
        assert_eq!(serde_json::from_str::<NoteTech>(&json).unwrap(), n);
        assert!(
            NoteTech::from_words(&["palm_mute", "sul_tasto"]).is_err(),
            "one group twice"
        );
        assert!(NoteTech::from_words(&["wobble"]).is_err());
        assert!(NoteTech::from_words(&["string.0"]).is_err());
        assert!(NoteTech::from_words(&["bend=x"]).is_err());
    }

    /// Every note marked before round 45 reads back exactly (ADR 0158, 0162).
    #[test]
    fn the_bowed_view_is_exact_for_every_old_combination() {
        let bows = [None, Some(Bow::Down), Some(Bow::Up)];
        let starts = [None, Some(BowStart::String), Some(BowStart::Air)];
        let parts = [
            None,
            Some(BowPart::Frog),
            Some(BowPart::Middle),
            Some(BowPart::Tip),
            Some(BowPart::Whole),
        ];
        let strings = [None, Some(1), Some(4)];
        let mut seen = 0;
        for articulation in Articulation::ALL {
            for bow in bows {
                for start in starts {
                    for part in parts {
                        for string in strings {
                            let a = NoteArt {
                                articulation,
                                bow,
                                start,
                                part,
                                string,
                            };
                            let n = NoteTech::from_art(a);
                            assert_eq!(n.art(), Some(a));
                            assert_eq!(NoteTech::from_words(&n.words()), Ok(n));
                            seen += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(seen, 7 * 3 * 3 * 5 * 3);
        // A guitar's techniques have no bowed view; a harmonic beside a pizzicato keeps it.
        assert_eq!(NoteTech::of(tech::PALM_MUTE).art(), None);
        let p = NoteTech::of(tech::PIZZICATO).with(Tech::of(tech::HARMONIC));
        assert_eq!(p.art(), Some(NoteArt::of(Articulation::Pizzicato)));
    }

    #[test]
    fn set_art_keeps_the_techniques_the_bowed_view_does_not_hold() {
        let mut p = crate::model::Project::new("t");
        let mut n = p.make_note(
            crate::time::Ticks::ZERO,
            crate::time::Ticks::QUARTER,
            60,
            100,
        );
        n.tech = Some(NoteTech::of(tech::HARMONIC));
        n.set_art(Some(NoteArt::of(Articulation::Tremolo)));
        assert!(n.tech.unwrap().has(tech::HARMONIC));
        assert_eq!(n.art(), Some(NoteArt::of(Articulation::Tremolo)));
        n.set_art(None);
        assert_eq!(n.tech, Some(NoteTech::of(tech::HARMONIC)));
        n.tech = Some(NoteTech::of(tech::COL_LEGNO));
        n.set_art(None);
        assert_eq!(
            n.tech,
            Some(NoteTech::of(tech::COL_LEGNO)),
            "col legno is not the bowed view's"
        );
        n.tech = None;
        n.set_art(None);
        assert_eq!(n.tech, None);
    }

    /// r45:roll (the roll-views review: MuseScore's `testArticulationCombination`) — stress
    /// is its own group, so an accent or marcato combines with any duration; a tenuto with a
    /// staccato is one stroke of its own (louré, portato); MIDI 2.0's accented staccato is the
    /// pair, both ways.
    #[test]
    fn stress_combines_with_any_duration_and_the_profile_s_combined_codes_map_to_pairs() {
        for d in [
            tech::STACCATO,
            tech::STACCATISSIMO,
            tech::SPICCATO,
            tech::SUSTAIN,
            tech::PORTATO,
        ] {
            for a in [tech::ACCENT, tech::MARCATO] {
                let n = NoteTech::of(d).with(Tech::of(a));
                assert!(n.has(d) && n.has(a), "{d:?} with {a:?}");
                assert_eq!(NoteTech::from_words(&n.words()), Ok(n));
            }
        }
        assert_eq!(tech::ACCENT.group(), Group::Accent);
        assert_eq!(tech::MARCATO.group(), Group::Accent);
        assert_eq!(tech::PORTATO.group(), Group::Stroke);
        // The accented staccato: one code out, the pair back.
        let mut n = NoteTech::of(tech::STACCATO).with(Tech::of(tech::ACCENT));
        n.dir = Some(Bow::Up);
        let (ty, data) = n.midi2().unwrap();
        assert_eq!((ty, data >> 12), (0x11, 0x3));
        assert_eq!(NoteTech::from_midi2(ty, data), Some(n));
        // A marcato alone is the profile's "marcato and accented"; portato its own code.
        assert_eq!(NoteTech::of(tech::MARCATO).midi2(), Some((0x10, 0x6000)));
        assert_eq!(NoteTech::of(tech::PORTATO).midi2(), Some((0x11, 0x9000)));
        assert_eq!(
            NoteTech::from_midi2(0x11, 0x9000),
            Some(NoteTech::of(tech::PORTATO))
        );
        assert_eq!(NoteTech::from_midi2(0x02, 0), None, "not the profile's");
        // The bowed view does not see the accent; an old note reads as it did.
        let pizz = NoteTech::of(tech::PIZZICATO).with(Tech::of(tech::ACCENT));
        assert_eq!(pizz.art(), Some(NoteArt::of(Articulation::Pizzicato)));
    }
}
