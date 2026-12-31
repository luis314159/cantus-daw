//! How a track's part is written as a score (schema 45, ADR 0075): the clef or *Auto*, one
//! staff or a grand staff and where its hands split, a transposition for a transposing
//! instrument, dynamics read from velocity, the reading grid and the part's name.
//!
//! Plain data on [`Track::score`](crate::model::Track::score): the engraver
//! (`cantus-score`) reads it; nothing here touches what a track plays. Every field's
//! default is what a track without settings meant, so a project before schema 45 opens
//! unchanged and saves nothing new.

use serde::{Deserialize, Serialize};

/// The clef a part is written in.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ClefChoice {
    /// The clef that needs the fewest ledger lines for the part's range.
    #[default]
    Auto,
    Treble,
    Bass,
    Alto,
    Tenor,
    /// A treble clef an octave down (guitar, tenor voice).
    Treble8vb,
    /// A treble clef an octave up (piccolo, glockenspiel).
    Treble8va,
    /// A bass clef an octave down (double bass, sub bass).
    Bass8vb,
}

impl ClefChoice {
    pub const ALL: [ClefChoice; 8] = [
        ClefChoice::Auto,
        ClefChoice::Treble,
        ClefChoice::Bass,
        ClefChoice::Alto,
        ClefChoice::Tenor,
        ClefChoice::Treble8vb,
        ClefChoice::Treble8va,
        ClefChoice::Bass8vb,
    ];

    /// The `score.clef.*` string naming it.
    pub fn label_key(self) -> &'static str {
        match self {
            ClefChoice::Auto => "score.clef.auto",
            ClefChoice::Treble => "score.clef.treble",
            ClefChoice::Bass => "score.clef.bass",
            ClefChoice::Alto => "score.clef.alto",
            ClefChoice::Tenor => "score.clef.tenor",
            ClefChoice::Treble8vb => "score.clef.treble_8vb",
            ClefChoice::Treble8va => "score.clef.treble_8va",
            ClefChoice::Bass8vb => "score.clef.bass_8vb",
        }
    }
}

/// One staff or a grand staff.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum StaffChoice {
    /// A grand staff when the part spans both hands' ranges at once, else one staff.
    #[default]
    Auto,
    Single,
    Grand,
}

impl StaffChoice {
    pub const ALL: [StaffChoice; 3] = [StaffChoice::Auto, StaffChoice::Single, StaffChoice::Grand];

    pub fn label_key(self) -> &'static str {
        match self {
            StaffChoice::Auto => "score.staves.auto",
            StaffChoice::Single => "score.staves.single",
            StaffChoice::Grand => "score.staves.grand",
        }
    }
}

/// r45:tab-staff (schema 96, ADR 0172's amendment) — how a fretted part is engraved: its
/// staff, its staff with a rhythmic tablature staff under it (Guitar Pro's and MuseScore's
/// linked staves), or the tablature alone.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TabStaff {
    Staff,
    StaffAndTab,
    TabOnly,
}

impl TabStaff {
    pub const ALL: [TabStaff; 3] = [TabStaff::Staff, TabStaff::StaffAndTab, TabStaff::TabOnly];

    /// What a fretted part is written as when its settings name nothing.
    pub const FRETTED_DEFAULT: TabStaff = TabStaff::StaffAndTab;

    /// The `score.tab_staff.*` string naming it.
    pub fn label_key(self) -> &'static str {
        match self {
            TabStaff::Staff => "score.tab_staff.staff",
            TabStaff::StaffAndTab => "score.tab_staff.staff_and_tab",
            TabStaff::TabOnly => "score.tab_staff.tab_only",
        }
    }

    /// Whether the staff of notes is drawn.
    pub fn has_staff(self) -> bool {
        self != TabStaff::TabOnly
    }

    /// Whether the tablature staff is drawn.
    pub fn has_tab(self) -> bool {
        self != TabStaff::Staff
    }
}

/// The grid a part is read on: what the notes are rounded to *for reading* (the notes
/// themselves never move).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ReadingGrid {
    /// Per beat, straight values or triplets (and sextuplets, quintuplets), whichever the
    /// notes fit.
    #[default]
    Auto,
    Eighth,
    Sixteenth,
    ThirtySecond,
    EighthTriplet,
    SixteenthTriplet,
}

impl ReadingGrid {
    pub const ALL: [ReadingGrid; 6] = [
        ReadingGrid::Auto,
        ReadingGrid::Eighth,
        ReadingGrid::Sixteenth,
        ReadingGrid::ThirtySecond,
        ReadingGrid::EighthTriplet,
        ReadingGrid::SixteenthTriplet,
    ];

    pub fn label_key(self) -> &'static str {
        match self {
            ReadingGrid::Auto => "score.grid.auto",
            ReadingGrid::Eighth => "score.grid.eighth",
            ReadingGrid::Sixteenth => "score.grid.sixteenth",
            ReadingGrid::ThirtySecond => "score.grid.thirty_second",
            ReadingGrid::EighthTriplet => "score.grid.eighth_triplet",
            ReadingGrid::SixteenthTriplet => "score.grid.sixteenth_triplet",
        }
    }
}

/// The widest transposition a part may be written at, in semitones either way.
pub const MAX_TRANSPOSE: i8 = 36;
/// The longest part name kept.
pub const MAX_NAME: usize = 120;

/// A track's score settings. `Default` is every older track's: everything automatic, no
/// transposition, no dynamics, the track's own name.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub struct ScoreSettings {
    #[serde(default, skip_serializing_if = "is_default")]
    pub clef: ClefChoice,
    #[serde(default, skip_serializing_if = "is_default")]
    pub staves: StaffChoice,
    /// Where a grand staff splits: `None` follows the hands; `Some(p)` puts pitches `p` and
    /// above on the upper staff.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split: Option<u8>,
    /// Written = sounding + `transpose` semitones (a B♭ clarinet is +2, a horn in F +7).
    #[serde(default, skip_serializing_if = "is_default")]
    pub transpose: i8,
    /// Dynamics (pp … ff) written from the notes' velocities.
    #[serde(default, skip_serializing_if = "is_default")]
    pub dynamics: bool,
    #[serde(default, skip_serializing_if = "is_default")]
    pub grid: ReadingGrid,
    /// The part's name on the score; `None` is the track's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// r45:roll-views (schema 94, ADR 0172) — a fretted part's tablature: its tuning and
    /// capo. `None` is the instrument's standard (`Tuning::standard`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tab: Option<crate::tab::Tuning>, // r45:roll-views
    /// r45:roll-views (schema 94) — the user's names for a kit's keys (a hosted drum
    /// library's, or a kit renamed): they win over the instrument's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drum_names: Vec<DrumName>, // r45:roll-views
    /// r45:roll-views (schema 94) — the drum grid shows every row the kit names, not only
    /// the rows the part uses.
    #[serde(default, skip_serializing_if = "is_default")]
    pub all_rows: bool, // r45:roll-views
    /// r45:roll-views (schema 94) — playing techniques live: a key-switch zone and a pedal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live: Option<LiveTech>, // r45:roll-views
    /// fix-ui (round 45, schema 95; review B-L5) — whether this track's tab lane is open
    /// under the roll: `None` follows the instrument (open for a fretted part), each track
    /// its own, kept with the song as the take and pitch lanes are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tab_open: Option<bool>, // fix-ui
    /// r45:tab-staff (schema 96) — a fretted part's staves in the score and the PDF: `None`
    /// is the instrument's default ([`TabStaff::FRETTED_DEFAULT`] for a fretted part, the
    /// staff alone for any other); a part that is not fretted is always its staff.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tab_staff: Option<TabStaff>, // r45:tab-staff
    /// r46:drum-song (schema 99, ADR 0179) — the drum grid's pieces the user folded or
    /// unfolded (a piece's stable id, whether it is open); a piece not here takes the
    /// grid's default.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drum_folds: Vec<DrumFold>, // r46:drum-song
}

/// r45:roll-views — the longest drum name kept, and the most names a track holds.
pub const MAX_DRUM_NAME: usize = 40;
pub const MAX_DRUM_NAMES: usize = 128;

/// r46:drum-song — the most pieces a track remembers folded or unfolded, and the longest id.
pub const MAX_DRUM_FOLDS: usize = 128;
pub const MAX_DRUM_PIECE_ID: usize = 64;

/// r46:drum-song (ADR 0179) — one piece of the drum grid folded or unfolded by the user.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DrumFold {
    /// The piece's stable id (`p3` a Tympanum piece, `gm:hihat`, `u:Snare` a user's).
    pub piece: String,
    pub open: bool,
}

impl DrumFold {
    fn is_valid(&self) -> bool {
        !self.piece.is_empty() && self.piece.chars().count() <= MAX_DRUM_PIECE_ID
    }
}

/// r45:roll-views — one key's name in a user's drum map.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DrumName {
    pub key: u8,
    pub name: String,
}

/// r45:roll-views (ADR 0172) — choosing a technique while playing: keys of a zone (hidden
/// from the roll and never recorded as notes) each latch one technique until another is
/// pressed, the zone's first key the ordinario; a pedal (a CC at 64 or more) holds one more
/// on top while it is down. Every note recorded meanwhile carries them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LiveTech {
    /// The zone's keys and the technique each latches (`None`: the ordinario, clearing).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<LiveKey>,
    /// The pedal's controller and what it holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pedal: Option<LivePedal>,
}

/// r45:roll-views — one key of the live zone.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LiveKey {
    pub key: u8,
    /// The technique by name (`"palm_mute"`), or none for the ordinario.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tech: Option<String>,
}

/// r45:roll-views — the live pedal.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LivePedal {
    pub cc: u8,
    pub tech: String,
}

/// r45:roll-views — the most keys a live zone holds.
pub const MAX_LIVE_KEYS: usize = 32;

impl LiveTech {
    /// Whether a command may store it: keys and controllers in MIDI's range, each key once,
    /// every technique a name Cantus knows.
    pub fn is_valid(&self) -> bool {
        let known = |n: &str| crate::play_profile::TechId::parse(n).is_some();
        let mut seen = [false; 128];
        self.keys.len() <= MAX_LIVE_KEYS
            && self.keys.iter().all(|k| {
                let ok = k.key <= 127
                    && !seen[usize::from(k.key.min(127))]
                    && k.tech.as_deref().is_none_or(known);
                seen[usize::from(k.key.min(127))] = true;
                ok
            })
            && self
                .pedal
                .as_ref()
                .is_none_or(|p| p.cc <= 127 && known(&p.tech))
    }

    /// Whether `key` belongs to the zone (it chooses, it is not played).
    pub fn in_zone(&self, key: u8) -> bool {
        self.keys.iter().any(|k| k.key == key)
    }
}

/// r51:conductor (schema 111, ADR 0202) — what the Score pane follows. It names the choice,
/// not the tracks: selecting others, or moving one into the folder, changes the score.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ScoreSource {
    /// The selected track's part.
    #[default]
    Track,
    /// The tracks selected in the arrangement (one alone: its part).
    Selection,
    Folder(crate::arrange::FolderId),
    Song,
}

/// r51:conductor (schema 111, ADR 0202) — how the Score pane was left: a view kept with its
/// song, written as the song is saved. Choosing another is no edit.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScoreView {
    #[serde(default, skip_serializing_if = "is_default")]
    pub source: ScoreSource,
    /// The parts in an orchestra's order rather than the song's.
    #[serde(default, skip_serializing_if = "is_default")]
    pub orchestral: bool,
}

impl ScoreView {
    pub fn is_default(&self) -> bool {
        *self == ScoreView::default()
    }
}

fn is_default<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

impl ScoreSettings {
    pub fn is_default(&self) -> bool {
        *self == ScoreSettings::default()
    }

    /// r45:tab-staff — the staves a part with these settings is engraved on, `fretted` when it
    /// has a tablature (a tuning of its own or its instrument's).
    pub fn tab_staff_for(&self, fretted: bool) -> TabStaff {
        if fretted {
            self.tab_staff.unwrap_or(TabStaff::FRETTED_DEFAULT)
        } else {
            TabStaff::Staff
        }
    }

    /// Whether a command may set these (a hand-edited file's are repaired on load).
    pub fn is_valid(&self) -> bool {
        self.transpose.abs() <= MAX_TRANSPOSE
            && self.split.is_none_or(|p| p <= 127)
            && self
                .name
                .as_ref()
                .is_none_or(|n| n.chars().count() <= MAX_NAME && !n.trim().is_empty())
            && self.tab.as_ref().is_none_or(|t| t.is_valid()) // r45:roll-views
            && self.drum_names.len() <= MAX_DRUM_NAMES // r45:roll-views
            && self.drum_names.iter().all(|d| {
                d.key <= 127 && !d.name.trim().is_empty() && d.name.chars().count() <= MAX_DRUM_NAME
            }) // r45:roll-views
            && self.live.as_ref().is_none_or(|l| l.is_valid()) // r45:roll-views
            && self.drum_folds.len() <= MAX_DRUM_FOLDS // r46:drum-song
            && self.drum_folds.iter().all(DrumFold::is_valid) // r46:drum-song
    }

    /// The nearest valid settings (a hand edit's): the transposition clamped, a split
    /// past the keyboard and an empty or overlong name dropped or cut.
    pub fn repaired(&self) -> ScoreSettings {
        let mut s = self.clone();
        s.transpose = s.transpose.clamp(-MAX_TRANSPOSE, MAX_TRANSPOSE);
        s.split = s.split.filter(|p| *p <= 127);
        s.name = s
            .name
            .map(|n| n.trim().chars().take(MAX_NAME).collect::<String>())
            .filter(|n| !n.is_empty());
        s.tab = s.tab.filter(|t| t.is_valid()); // r45:roll-views
        s.drum_names.retain(|d| {
            d.key <= 127 && !d.name.trim().is_empty() && d.name.chars().count() <= MAX_DRUM_NAME
        }); // r45:roll-views
        s.drum_names.truncate(MAX_DRUM_NAMES); // r45:roll-views
        s.live = s.live.filter(|l| l.is_valid()); // r45:roll-views
        s.drum_folds.retain(DrumFold::is_valid); // r46:drum-song
        s.drum_folds.truncate(MAX_DRUM_FOLDS); // r46:drum-song
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_serialises_to_nothing_and_reads_back() {
        let s = ScoreSettings::default();
        assert_eq!(serde_json::to_string(&s).unwrap(), "{}");
        let back: ScoreSettings = serde_json::from_str("{}").unwrap();
        assert!(back.is_default());
    }

    /// r45:tab-staff — a fretted part is written with its tablature unless it says otherwise;
    /// any other part is its staff whatever it says; the choice reads back by name.
    #[test]
    fn the_tab_staff_follows_the_instrument_until_chosen() {
        let s = ScoreSettings::default();
        assert_eq!(s.tab_staff_for(true), TabStaff::StaffAndTab);
        assert_eq!(s.tab_staff_for(false), TabStaff::Staff);
        let only = ScoreSettings {
            tab_staff: Some(TabStaff::TabOnly),
            ..Default::default()
        };
        assert_eq!(only.tab_staff_for(true), TabStaff::TabOnly);
        assert_eq!(only.tab_staff_for(false), TabStaff::Staff);
        let json = serde_json::to_string(&only).unwrap();
        assert_eq!(json, r#"{"tab_staff":"tab_only"}"#);
        assert_eq!(serde_json::from_str::<ScoreSettings>(&json).unwrap(), only);
        assert!(TabStaff::StaffAndTab.has_staff() && TabStaff::StaffAndTab.has_tab());
        assert!(!TabStaff::TabOnly.has_staff() && !TabStaff::Staff.has_tab());
    }

    #[test]
    fn invalid_settings_are_refused_and_repaired() {
        let bad = ScoreSettings {
            transpose: 100,
            name: Some("   ".into()),
            ..Default::default()
        };
        assert!(!bad.is_valid());
        let r = bad.repaired();
        assert!(r.is_valid());
        assert_eq!(r.transpose, MAX_TRANSPOSE);
        assert_eq!(r.name, None);
    }
}

/// r45:roll-views — the live zone compiled for the audio thread (ADR 0172): fixed arrays, no
/// names, so the engine reads it without an allocation. Built from a track's [`LiveTech`]
/// into its snapshot.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LiveZone {
    /// The zone's keys and the technique each latches (`TechId::NONE`: the ordinario).
    keys: [(u8, crate::play_profile::TechId); MAX_LIVE_KEYS],
    n: usize,
    /// The pedal's controller and what it holds.
    pub pedal: Option<(u8, crate::play_profile::TechId)>,
}

impl LiveZone {
    /// The zone of `live`, `None` when it chooses nothing.
    pub fn of(live: &LiveTech) -> Option<LiveZone> {
        use crate::play_profile::TechId;
        let mut z = LiveZone {
            keys: [(0, TechId::NONE); MAX_LIVE_KEYS],
            n: 0,
            pedal: live
                .pedal
                .as_ref()
                .and_then(|p| TechId::parse(&p.tech).map(|id| (p.cc.min(127), id))),
        };
        for k in live.keys.iter().take(MAX_LIVE_KEYS) {
            let id = k
                .tech
                .as_deref()
                .and_then(TechId::parse)
                .unwrap_or(TechId::NONE);
            z.keys[z.n] = (k.key.min(127), id);
            z.n += 1;
        }
        (z.n > 0 || z.pedal.is_some()).then_some(z)
    }

    /// What `key` latches when it is the zone's (`Some(TechId::NONE)`: the ordinario).
    pub fn key(&self, key: u8) -> Option<crate::play_profile::TechId> {
        self.keys[..self.n]
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, t)| *t)
    }
}
