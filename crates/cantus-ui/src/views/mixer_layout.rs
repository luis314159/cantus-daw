//! The desk's geometry (ADR 0024 §6, ADR 0041): the width modes, the rows every strip
//! shares so they line up across the desk, and **fit first, then scroll**.
//!
//! Pure arithmetic, no egui: given the height the desk has and which rows are on, [`fit`]
//! says where each row goes — des-mixer's rows (round 39), in signal order: the sound
//! (head, inserts, EQ, polarity · swap · width), the mix (pan, M · S · arm, the fader with
//! its meter beside it, the level), the route (sends, the output, the socket). When the
//! desk is short, rows leave in des-mixer's order (the EQ, the polarity row, the inserts
//! fold to one line, the sends, the socket, the level, the output) and the fader keeps the
//! rest; when even the minimum does not fit, the desk scrolls vertically.

use serde::{Deserialize, Serialize};

/// How wide every strip is (FL's layouts, reduced to three). Ctrl+wheel over the desk
/// steps through them; the choice is kept per window layout.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WidthMode {
    /// 30 pt (des-mixer): a 12-px name runs up the strip, two keys fit.
    #[default]
    Compact,
    /// 60 pt: names across, four insert rows, the EQ curve, the level, two sends.
    Wide,
    /// 94 pt ("Large"): unit names, the EQ's bands, pan and send values, the scale.
    Xl,
}

impl WidthMode {
    pub const ALL: [WidthMode; 3] = [WidthMode::Compact, WidthMode::Wide, WidthMode::Xl];

    /// The strip's pitch in points at 100 %: its body (des-mixer: 30 / 60 / 94) and the 2 pt
    /// of the desk after it.
    pub fn pitch(self) -> f32 {
        match self {
            WidthMode::Compact => 32.0,
            WidthMode::Wide => 62.0,
            WidthMode::Xl => 96.0,
        }
    }

    /// Its name (an i18n key with a `.short` form).
    pub fn key(self) -> &'static str {
        match self {
            WidthMode::Compact => "kit.mixer.width.compact",
            WidthMode::Wide => "kit.mixer.width.wide",
            WidthMode::Xl => "kit.mixer.width.xl",
        }
    }

    pub fn index(self) -> usize {
        match self {
            WidthMode::Compact => 0,
            WidthMode::Wide => 1,
            WidthMode::Xl => 2,
        }
    }

    pub fn from_index(i: usize) -> WidthMode {
        WidthMode::ALL[i.min(2)]
    }

    /// One step wider (`+1`) or narrower (`-1`), stopping at the ends as a zoom does.
    pub fn step(self, dir: i32) -> WidthMode {
        let i = self.index() as i32 + dir.signum();
        WidthMode::from_index(i.clamp(0, 2) as usize)
    }

    /// Whether a strip this wide sets its name on its side (ADR 0024 §3: below 36 pt).
    pub fn rotated_names(self) -> bool {
        self.pitch() < 36.0
    }
}

/// FL's *Colourful mixer*: how strongly a whole strip takes its track's colour.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Colourful {
    Off,
    Low,
    /// The default since round 37 (finish): the whole strip in its colour. // r37:finish
    #[default]
    Medium,
    High,
}

impl Colourful {
    pub const ALL: [Colourful; 4] = [
        Colourful::Off,
        Colourful::Low,
        Colourful::Medium,
        Colourful::High,
    ];

    /// The tint's alpha at the top of the strip (`fl-studio.md` §12.5).
    pub fn alpha(self) -> f32 {
        match self {
            Colourful::Off => 0.0,
            Colourful::Low => 0.12,    // r37:finish
            Colourful::Medium => 0.24, // r37:finish
            Colourful::High => 0.40,   // r37:finish
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Colourful::Off => "mixer.colourful.off",
            Colourful::Low => "mixer.colourful.low",
            Colourful::Medium => "mixer.colourful.medium",
            Colourful::High => "mixer.colourful.high",
        }
    }
}

/// A row of the strip, top to bottom. Every strip has the same rows at the same height,
/// so a row reads straight across the desk and the legend names it once.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Row {
    Number,
    Name,
    Meter,
    MuteSolo,
    Pan,
    Fader,
    /// The fader's value in dB (Wide and Extra large).
    Readout,
    PhaseSwap,
    Width,
    /// The strip's own three-band EQ, as three bipolar bars.
    Eq,
    FxRec,
    /// The insert chain in one line, "EQ · Comp · +1" (Extra large; round 25, the owner's
    /// answer 7): a click opens the inspector, where the inserts live.
    Chain,
    /// Where the strip's output goes, as a chip: "→ 12" (Wide and Extra large).
    Output,
    /// The strip's own sends, one row each with its switch, destination, tap and level
    /// (Extra large).
    SendList,
    /// FL's row relative to the selected strip: "can the selected strip go here?"
    Sends,
    /// The cable band (round 25): every strip's port and the routes as cables. On while
    /// the desk's cable view is not *Off*.
    Cables,
    /// r46:input-well - the input well under the head (ADR 0176 §5): on while Settings ▸
    /// Appearance shows it (`owner_look_more::input_well`), never in Compact.
    Input,
}

/// How many rows there are.
pub const ROWS: usize = 17; // r46:input-well

impl Row {
    pub const ALL: [Row; ROWS] = [
        Row::Number,
        Row::Name,
        Row::Meter,
        Row::MuteSolo,
        Row::Pan,
        Row::Fader,
        Row::Readout,
        Row::PhaseSwap,
        Row::Width,
        Row::Eq,
        Row::FxRec,
        Row::Chain,
        Row::Output,
        Row::SendList,
        Row::Sends,
        Row::Cables,
        Row::Input, // r46:input-well
    ];

    /// The families the desk's ▾ menu can switch off. The number, the meter and the
    /// fader are the strip; they stay. The cable band follows the cable view instead.
    pub const TOGGLES: [Row; 9] = [
        Row::Chain,
        Row::Eq,
        Row::PhaseSwap,
        Row::Pan,
        Row::MuteSolo,
        Row::Readout,
        Row::SendList,
        Row::Output,
        Row::Sends,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// What the legend column calls it (an i18n key).
    pub fn legend_key(self) -> &'static str {
        match self {
            Row::Number => "mixer.legend.number",
            Row::Name => "mixer.legend.name",
            Row::Meter => "mixer.legend.meter",
            Row::MuteSolo => "mixer.legend.mute",
            Row::Pan => "mixer.legend.pan",
            Row::Fader => "mixer.legend.fader",
            Row::Readout => "mixer.legend.readout",
            Row::PhaseSwap => "mixer.legend.phase",
            Row::Width => "mixer.legend.width",
            Row::Eq => "mixer.legend.eq",
            Row::FxRec => "mixer.legend.fx",
            Row::Chain => "mixer.legend.chain",
            Row::Output => "mixer.legend.output",
            Row::SendList => "mixer.legend.sends",
            Row::Sends => "mixer.legend.from_selected",
            Row::Cables => "cables.legend",
            Row::Input => "input_well.legend", // r46:input-well
        }
    }

    /// The bit a [`RowSet`] keeps it in. Fixed, not the row's place, so a desk saved
    /// before a row was added reads the same: the round-25 rows took the insert slots'
    /// old bit (12, now the chain that replaced them) and the free ones after it.
    pub(crate) fn bit(self) -> u32 {
        let b = match self {
            Row::Number => 0,
            Row::Name => 1,
            Row::Meter => 2,
            Row::MuteSolo => 3,
            Row::Pan => 4,
            Row::Fader => 5,
            Row::Readout => 6,
            Row::PhaseSwap => 7,
            Row::Width => 8,
            Row::Eq => 9,
            Row::FxRec => 10,
            Row::Sends => 11,
            Row::Chain => 12,
            Row::Output => 13,
            Row::SendList => 14,
            Row::Cables => 15,
            Row::Input => 16, // r46:input-well
        };
        1 << b
    }
}

/// Which cables the band draws: none (round 39's default, the owner's option C: a strip
/// says where it goes, its destinations light), the selection's (the default again since
/// round 43, the owner's "por default solo los cables de salida del canal seleccionado"),
/// or every one — those away from the selection faint ("Show all"). A desk preference,
/// kept per window layout, never project data.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CableView {
    Off,
    #[default]
    Selected,
    All,
}

impl CableView {
    pub const ALL: [CableView; 3] = [CableView::Off, CableView::Selected, CableView::All];

    /// Its name (an i18n key with a `.short` form).
    pub fn key(self) -> &'static str {
        match self {
            CableView::Off => "cables.view.off",
            CableView::Selected => "cables.view.selected",
            CableView::All => "cables.view.all",
        }
    }

    pub fn index(self) -> usize {
        match self {
            CableView::Off => 0,
            CableView::Selected => 1,
            CableView::All => 2,
        }
    }

    pub fn from_index(i: usize) -> CableView {
        CableView::ALL[i.min(2)]
    }
}

/// Which of the selection's cables count as its own (round 25, the owner's request of
/// 2026-10-11): what goes *out* of the selected strips (their output, sends and keys), what
/// comes *in* (their feeders' outputs, sends and keys arriving at them), or both. What
/// goes out is the default since round 43 (the owner: only the selected channel's way
/// out). In *Selected* it decides what is drawn; in *All* what is lit.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CableScope {
    #[default]
    Out,
    In,
    Both,
}

impl CableScope {
    pub const ALL: [CableScope; 3] = [CableScope::Out, CableScope::In, CableScope::Both];

    /// Its menu row (an i18n key).
    pub fn key(self) -> &'static str {
        match self {
            CableScope::Out => "cables.scope.out",
            CableScope::In => "cables.scope.in",
            CableScope::Both => "cables.scope.both",
        }
    }

    /// Whether a cable belongs to the selection, given whether its source (`from`) and
    /// its destination (`to`) are selected.
    pub fn takes(self, from: bool, to: bool) -> bool {
        match self {
            CableScope::Out => from,
            CableScope::In => to,
            CableScope::Both => from || to,
        }
    }
}

/// A kind of cable the band can hide (the options menu's switches).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum CableKindSel {
    Outputs,
    Sends,
    Keys,
}

impl CableKindSel {
    pub const ALL: [CableKindSel; 3] = [
        CableKindSel::Outputs,
        CableKindSel::Sends,
        CableKindSel::Keys,
    ];

    /// Its menu row (an i18n key).
    pub fn key(self) -> &'static str {
        match self {
            CableKindSel::Outputs => "cables.kinds.outputs",
            CableKindSel::Sends => "cables.kinds.sends",
            CableKindSel::Keys => "cables.kinds.keys",
        }
    }
}

/// A one-click set-up of the options menu ("Quick views").
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum CablePreset {
    /// What goes out of the selection, the pointer bringing nothing: the default.
    Outgoing,
    /// Every kind, both ways, every detail, the hovered strip's too.
    Everything,
    /// Only what the selection sends (the owner's "only the current channel's sends").
    Sends,
    /// Only what arrives at the selection: its feeders.
    Feeders,
}

impl CablePreset {
    pub const ALL: [CablePreset; 4] = [
        CablePreset::Outgoing,
        CablePreset::Everything,
        CablePreset::Sends,
        CablePreset::Feeders,
    ];

    /// Its menu row (an i18n key).
    pub fn key(self) -> &'static str {
        match self {
            CablePreset::Outgoing => "cables.preset.outgoing",
            CablePreset::Everything => "cables.preset.everything",
            CablePreset::Sends => "cables.preset.sends",
            CablePreset::Feeders => "cables.preset.feeders",
        }
    }

    /// The options it sets.
    pub fn opts(self) -> CableOpts {
        let all = CableOpts::default();
        match self {
            CablePreset::Outgoing => all,
            CablePreset::Everything => CableOpts {
                scope: CableScope::Both,
                hover: true,
                ..all
            },
            CablePreset::Sends => CableOpts {
                scope: CableScope::Out,
                outputs: false,
                keys: false,
                ..all
            },
            CablePreset::Feeders => CableOpts {
                scope: CableScope::In,
                ..all
            },
        }
    }
}

/// The cable band's view options beside the *Off · Selected · All* switch (the options
/// menu): whose cables, which kinds, how much detail. A desk preference kept with the
/// rest of [`super::DeskPrefs`]; a desk saved before them reads as the default, which is
/// the band as round 25 drew it.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct CableOpts {
    pub scope: CableScope,
    /// The kinds drawn: a hidden kind is neither drawn nor hit-tested (nor removed by
    /// Delete, which only removes a cable the band drew).
    pub outputs: bool,
    pub sends: bool,
    pub keys: bool,
    /// The level pills on the sends (with their *PRE* tag and, when selected, the tap
    /// chip beside them).
    pub levels: bool,
    /// The selection's outputs into the master (one per selected strip, all converging).
    pub master: bool,
    /// The strip under the pointer brings its cables too (off by default since round 43:
    /// the selected channel's alone, never what the pointer passes over).
    pub hover: bool,
}

impl Default for CableOpts {
    fn default() -> Self {
        CableOpts {
            scope: CableScope::Out,
            outputs: true,
            sends: true,
            keys: true,
            levels: false, // r39:el-mixer — des-mixer: the band is the sockets' row
            master: true,
            hover: false,
        }
    }
}

impl CableOpts {
    /// Whether a kind is drawn.
    pub fn shows(&self, k: CableKindSel) -> bool {
        match k {
            CableKindSel::Outputs => self.outputs,
            CableKindSel::Sends => self.sends,
            CableKindSel::Keys => self.keys,
        }
    }

    /// Show or hide a kind.
    pub fn toggle(&mut self, k: CableKindSel) {
        let on = !self.shows(k);
        match k {
            CableKindSel::Outputs => self.outputs = on,
            CableKindSel::Sends => self.sends = on,
            CableKindSel::Keys => self.keys = on,
        }
    }

    /// Whether anything differs from the default (the title row's options key is lit).
    pub fn filtered(&self) -> bool {
        *self != CableOpts::default()
    }

    /// The quick view these options are, if any.
    pub fn preset(&self) -> Option<CablePreset> {
        CablePreset::ALL.into_iter().find(|p| p.opts() == *self)
    }
}

/// Which row families are switched on (the desk's ▾ menu), as bits.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RowSet(pub u32); // r46:input-well - u16 was full; a saved u16 reads the same

impl Default for RowSet {
    /// Every row but FL's "from the selected strip" row (des-mixer: the cables and the
    /// sends list carry the routing; the Rows menu brings FL's row back).
    fn default() -> Self {
        RowSet(!Row::Sends.bit())
    }
}

impl RowSet {
    pub fn has(self, r: Row) -> bool {
        self.0 & r.bit() != 0
    }

    pub fn set(&mut self, r: Row, on: bool) {
        if on {
            self.0 |= r.bit();
        } else {
            self.0 &= !r.bit();
        }
    }

    pub fn toggle(&mut self, r: Row) {
        let on = !self.has(r);
        self.set(r, on);
    }
}

/// The gap between rows, in points at 100 % (Large: [`GAP_LARGE`]).
pub const GAP: f32 = 4.0;
pub const GAP_LARGE: f32 = 6.0;
/// The space below the last row.
pub const FOOT: f32 = 0.0;
/// The fader's least travel per width mode (des-mixer: 120 / 112 / 150), and the cap's
/// overhang above and below the travel (10 each).
pub fn fader_min(mode: WidthMode) -> f32 {
    // Round 43, `polish`: 14 pt each less than round 39's (120, 112, 150), the 7 pt the
    // taller cap's overhang took from each end, so a short desk keeps the rows it kept.
    match mode {
        WidthMode::Compact => 106.0,
        WidthMode::Wide => 98.0,
        WidthMode::Xl => 136.0,
    }
}
pub const OVERHANG: f32 = 17.0; // r43:polish — holds the 34-pt fader cap (was 10)
/// r51:auto — the overhang the flat cap needs (13 points high), the meter's clip light over
/// the travel included.
pub const OVERHANG_LINE: f32 = 10.0;
/// The longest travel a hand wants; the desk's height beyond it stays below the strips.
pub const FADER_MAX: f32 = 520.0;
/// Kept for the saved desks' `ratio` (the meter now stands beside the fader: no split).
pub const DEFAULT_RATIO: f32 = 0.30;
/// A send row: Wide 14, Large 20 (des-mixer), and how many each shows.
pub fn send_row(mode: WidthMode) -> f32 {
    match mode {
        WidthMode::Xl => 20.0,
        // r51:desk — a send's name at 11 pt beside its knob (board «Calma que se lee»).
        WidthMode::Wide => 16.0,
        WidthMode::Compact => 14.0,
    }
}
pub fn send_rows(mode: WidthMode) -> usize {
    match mode {
        WidthMode::Compact => 3,
        WidthMode::Wide => 2,
        WidthMode::Xl => 3,
    }
}
/// The socket row, where the cable band hangs (des-mixer: 18).
pub const BAND: f32 = 18.0;
pub const BAND_MIN: f32 = 18.0;
pub const BAND_MAX: f32 = 18.0;
/// The deepest the cable band grows (r39:el-cables: Subway's lanes on a dense desk).
pub const BAND_DEEPEST: f32 = 160.0;
/// The insert list folded to one summary line ("Comp · EQ").
pub const INSERTS_FOLDED: f32 = 14.0;
/// The least a strip's click target is, in points at 100 % (round 37).
pub const TARGET: f32 = 24.0;

/// What the rows that size themselves ask for: the band's depth (des-mixer's 18, or 40
/// while the level pills show).
#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub struct Wants {
    pub send_rows: usize,
    pub band: f32,
    /// r51:desk — a strip on the desk shows Monitor's headphones: Compact gives them a line
    /// of their own under M and S (three keys in 30 points touched).
    pub monitor: bool,
}

/// r51:desk — Compact's M · S row and, under it, the headphones' line when a strip has them.
pub const MONITOR_LINE: f32 = 14.0;

/// What a short desk gives up inside its rows.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
struct Short {
    /// The insert list is one summary line.
    folded: bool,
    /// r48:desk — the pan knob has no plate, and a row as high as before round 48.
    bare: bool,
    /// r48:desk — a Compact head under *Bright band* gives up its full name row; it
    /// shows what still fits of the name (r49, `name_room`).
    nameless: bool,
    /// r51:desk — [`Wants::monitor`].
    monitor: bool,
    /// r51:auto — Compact with room (46 pt): the name across, under the band; a knob Ø24.
    across: bool,
    /// r51:auto — Wide with room (90 pt): the polarity keys stand at the knob's sides, not on
    /// a row of their own; the EQ and the fader have what that row took.
    flank: bool,
}

/// r49 — the name up a short Compact strip (the owner, 2026-12-13: where it fits): the
/// height a head under its band may take, the least worth showing (the icon and a few
/// letters), and what the fader keeps above its minimum before the name takes any.
pub(super) const NAME_FULL: f32 = 94.0;
const NAME_LEAST: f32 = 46.0;
const NAME_SPARES: f32 = 24.0;

/// A bright head's band (round 48, the owner's board 3): Wide and Large, Compact.
pub const HEAD_BAND: f32 = 24.0;
pub const HEAD_BAND_COMPACT: f32 = 18.0;
/// r51:auto — a Compact name set across, under its band (46 pt and up), and that strip's
/// knob and plate.
pub(super) const NAME_ACROSS: f32 = 19.0;
pub(super) const ACROSS_KNOB: f32 = 12.0;
const ACROSS_PLATE: f32 = 42.0;
/// r51:auto — what the EQ's line on a Wide strip with room (90 pt) grows by where the desk
/// has height to spare: to 28 points, a docked Large's scale ([`EQ_PER_DB`]) with 6 dB each
/// way, so a cut of a few dB reads as one.
pub(crate) const EQ_GROWS: f32 = 16.0;
/// That strip's plate: its knob keeps its size, the plate less of a rim.
const FLANK_PLATE: f32 = 42.0;

/// The height of a row in `mode` (des-mixer's table, README "Rows"), 0 for a row the mode
/// does not have. The fader is flexible (0 here).
fn fixed(r: Row, mode: WidthMode, short: Short, band: f32) -> f32 {
    use WidthMode::*;
    // r48:desk — the head the user chose: a bright band with the name on it, or the heads of
    // the rounds before, the name under the number.
    let bright = super::head::bright();
    match (r, mode) {
        (Row::Number, Compact) if short.across => HEAD_BAND_COMPACT + NAME_ACROSS,
        (Row::Number, Compact) if bright && short.nameless => HEAD_BAND_COMPACT,
        (Row::Number, Compact) if bright => HEAD_BAND_COMPACT + NAME_FULL,
        (Row::Number, Wide) if bright => HEAD_BAND,
        (Row::Number, Xl) if bright => HEAD_BAND + 14.0,
        (Row::Number, Compact) => 112.0,
        (Row::Number, Wide) => 36.0,
        (Row::Number, Xl) => 44.0,
        (Row::Chain, Compact) => 10.0,
        (Row::Chain, _) if short.folded => INSERTS_FOLDED,
        (Row::Chain, Wide) => 72.0, // r48:desk — five rows of 14
        (Row::Chain, Xl) => 94.0,
        // r48:desk — the EQ a line, the keys unboxed (board 3).
        (Row::Eq, Wide) => 12.0,
        (Row::Eq, Xl) => 24.0,
        // Round 43, `polish` (the look plan): the keys bare, the row a little shorter; the
        // pan's one larger knob in its socket a row of 32, the mute and solo keys 20 (the desk keeps its rows at 288).
        (Row::PhaseSwap, Wide) => 18.0,
        (Row::PhaseSwap, Xl) => 20.0,
        // r48:desk — the knob's plate (board 3: Ø20 in 35, Ø28 in 47); Large its value under.
        (Row::Pan, Compact) if short.bare => 22.0,
        (Row::Pan, Wide) if short.bare => 32.0,
        (Row::Pan, Xl) if short.bare => 40.0,
        (Row::Pan, Compact) if short.across => ACROSS_PLATE,
        (Row::Pan, Wide) if short.flank => FLANK_PLATE,
        (Row::Pan, Compact) => 35.0,
        (Row::Pan, Wide) => 47.0,
        (Row::Pan, Xl) => 61.0,
        (Row::MuteSolo, Compact) if short.monitor => 16.0 + MONITOR_LINE,
        (Row::MuteSolo, Compact) => 16.0,
        (Row::MuteSolo, Wide) => 18.0,
        (Row::MuteSolo, Xl) => 20.0,
        // r51:desk — the level in a well (board «Calma que se lee»: 18 high, Compact 16);
        // Compact had no level before.
        (Row::Readout, Compact) => 18.0,
        (Row::Readout, Wide) => 20.0,
        (Row::Readout, Xl) => 18.0,
        (Row::SendList, Compact) => 12.0,
        (Row::SendList, Wide) => 32.0, // r51:desk — two rows of 16
        (Row::SendList, Xl) => 60.0,
        (Row::Output, Compact) => 12.0,
        (Row::Output, Wide) => 16.0, // r51:desk — the route at 11 pt
        (Row::Output, Xl) => 18.0,
        (Row::Sends, _) => TARGET + 2.0,
        (Row::Cables, _) => band,
        // r46:input-well
        (Row::Input, Wide | Xl) => crate::views::input_well::row::WELL_ROW,
        _ => 0.0,
    }
}

/// The rows a width mode has, top to bottom, in signal order: the sound (head, inserts,
/// EQ, polarity · swap · width), the mix (pan, M · S · arm, the fader with its meter, the
/// level), the route (sends, the output, FL's row when switched on, the socket).
pub const ORDER: [Row; 13] = [
    Row::Number,
    Row::Input, // r46:input-well
    Row::Chain,
    Row::Eq,
    Row::PhaseSwap,
    Row::Pan,
    Row::MuteSolo,
    Row::Fader,
    Row::Readout,
    Row::SendList,
    Row::Output,
    Row::Sends,
    Row::Cables,
];

/// Where every row of a strip goes.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Fit {
    /// Each row's `(top, bottom)` from the top of the strips, in points at 100 %; `None`
    /// for a row that is off, dropped, or not in this width mode. The fader's span holds
    /// the cap's overhang: its travel is [`Fit::travel`].
    pub rows: [Option<(f32, f32)>; ROWS],
    /// The strips' whole height: the desk's height when everything fits, more when the
    /// desk has to scroll.
    pub height: f32,
    /// How many of the drop steps were taken.
    pub dropped: usize,
    /// The desk is shorter than the minimum: it scrolls vertically.
    pub scrolls: bool,
    /// Names run up the strip.
    pub rotated: bool,
    /// Send rows shown (0 without the list).
    pub send_rows: usize,
    /// The cable band's height (0 without it).
    pub band: f32,
    /// The insert list is folded to one summary line.
    pub folded: bool,
    /// r51:auto — insert rows shown (the last a "+n" when there are more).
    pub chain_rows: usize,
    /// r51:auto — the cap's overhang at each end of the travel: [`OVERHANG`], and
    /// [`OVERHANG_LINE`] on a Wide strip with room and the flat cap.
    pub over: f32,
}

impl Fit {
    pub fn row(&self, r: Row) -> Option<(f32, f32)> {
        self.rows[r.index()]
    }

    /// The centre line of a row.
    pub fn mid(&self, r: Row) -> Option<f32> {
        self.row(r).map(|(a, b)| (a + b) * 0.5)
    }

    /// r51:auto — these rows for an empty place, 32 points wide, on a desk of docked Large
    /// strips ([`beside`]): the inserts and the sends have no column of their own there, so
    /// they stand over and under the mix's rows, and no point is two targets.
    pub fn of_place(&self) -> Fit {
        const PLUS: f32 = 22.0;
        let mut own = *self;
        if let Some((a, _)) = self.row(Row::Chain) {
            own.rows[Row::Chain.index()] = Some((a, a + PLUS));
            if let Some((p, z)) = self.row(Row::Pan) {
                own.rows[Row::Pan.index()] = Some((p.max(a + PLUS + GAP), z));
            }
        }
        // (The level's row: an empty strip shows no level.)
        own.rows[Row::SendList.index()] =
            self.row(Row::SendList).and_then(|_| self.row(Row::Readout));
        own
    }

    /// The fader's travel: its row less the cap's overhang at each end.
    pub fn travel(&self) -> Option<(f32, f32)> {
        self.row(Row::Fader)
            .map(|(a, z)| (a + self.over, (z - self.over).max(a + self.over + 1.0)))
    }
}

/// The order rows give way in when the desk is short (des-mixer, "When the desk is
/// short"): the EQ, the polarity row, the inserts fold to one line, Compact's name up the
/// strip, the sends, the pan knob's plate, the level, the output. Then the desk scrolls. The cable band stays: since round 39 it shows only
/// when asked for (the header's Cables key), and then it is what was asked for.
const DROPS: [Drop; 8] = [
    Drop::Off(Row::Eq),
    Drop::Off(Row::PhaseSwap),
    Drop::Fold,
    Drop::Nameless, // r48:desk
    Drop::Off(Row::SendList),
    Drop::Bare, // r48:desk
    Drop::Off(Row::Readout),
    Drop::Off(Row::Output),
];

#[derive(Copy, Clone)]
enum Drop {
    Off(Row),
    Fold,
    /// r48:desk — the pan knob's plate.
    Bare,
    /// r48:desk — Compact's name up the strip, under *Bright band*.
    Nameless,
}

/// Lay the rows out in `avail` points of height. `shown` is the Rows menu's switches and
/// the cable view (the band's bit); `_ratio` and `_wants` are kept for the callers.
pub fn fit(avail: f32, mode: WidthMode, shown: RowSet, ratio: f32, wants: Wants) -> Fit {
    stacked(avail, mode, shown, ratio, wants, Short::default())
}

/// r51:auto — [`fit`] at one of the desk's widths (`mixer_width`): a docked Large sets its
/// sound and its sends beside the fader ([`beside`]), Compact with room its name across.
pub fn fit_step(
    avail: f32,
    step: super::width::Step,
    shown: RowSet,
    ratio: f32,
    wants: Wants,
) -> Fit {
    if step.beside() {
        return beside(avail, shown, wants);
    }
    let start = Short {
        across: step == super::width::Step::CompactRoomy,
        flank: step == super::width::Step::WideRoomy,
        ..Short::default()
    };
    stacked(avail, step.parts(), shown, ratio, wants, start)
}

fn stacked(
    avail: f32,
    mode: WidthMode,
    shown: RowSet,
    _ratio: f32,
    wants: Wants,
    start: Short,
) -> Fit {
    let Short { across, flank, .. } = start;
    let band = wants.band.clamp(BAND, BAND_DEEPEST);
    let mut on = shown;
    for r in Row::ALL {
        if fixed(r, mode, Short::default(), band) == 0.0 && r != Row::Fader {
            on.set(r, false);
        }
    }
    on.set(Row::Number, true);
    on.set(Row::Fader, true);
    // r46:input-well - the well follows its look setting, not the Rows menu.
    on.set(
        Row::Input,
        mode != WidthMode::Compact
            && crate::views::owner_look_more::input_well()
                == crate::views::owner_look_more::InputWell::Shown,
    );
    let gap = if mode == WidthMode::Xl {
        GAP_LARGE
    } else {
        GAP
    };
    let mut short = Short {
        monitor: wants.monitor,
        ..start
    };
    // The polarity's keys, at the knob's sides: no row of their own, and none to give up.
    let beside_knob = flank && on.has(Row::PhaseSwap) && on.has(Row::Pan);
    if beside_knob {
        on.set(Row::PhaseSwap, false);
    }
    // A name across takes its line from the fader's least, so a desk that holds the narrow
    // strips holds these.
    let least = fader_min(mode) - if across { NAME_ACROSS } else { 0.0 };
    let line = crate::kit::fader::cap() == crate::kit::fader::FaderCap::StudioLine;
    let over = if flank && line {
        OVERHANG_LINE
    } else {
        OVERHANG
    };
    let need = |on: RowSet, short: Short| -> f32 {
        let (mut sum, mut n) = (0.0f32, 0usize);
        for r in ORDER.iter().filter(|r| on.has(**r)) {
            sum += fixed(*r, mode, short, band);
            n += 1;
        }
        sum + gap * n.saturating_sub(1) as f32 + 2.0 * over + least + FOOT
    };
    let mut dropped = 0;
    while need(on, short) > avail && dropped < DROPS.len() {
        match DROPS[dropped] {
            Drop::Off(r) => on.set(r, false),
            Drop::Fold => short.folded = mode != WidthMode::Compact && on.has(Row::Chain),
            Drop::Bare => short.bare = true,
            Drop::Nameless => short.nameless = true,
        }
        dropped += 1;
    }
    let minimum = need(on, short);
    let scrolls = minimum > avail + 0.5;
    let height = avail.max(minimum);
    let spare = avail - minimum - NAME_SPARES;
    let name = if short.nameless && !across && mode == WidthMode::Compact && spare >= NAME_LEAST {
        spare.min(NAME_FULL)
    } else {
        0.0
    };
    // The EQ's line and the fader share what is spare, until the line has its height.
    let grows = if flank && on.has(Row::Eq) {
        ((avail - minimum) * 0.5).clamp(0.0, EQ_GROWS)
    } else {
        0.0
    };
    let travel = (least + height - minimum - name - grows).min(FADER_MAX.max(least));
    let mut rows = [None; ROWS];
    let mut y = 0.0f32;
    let mut first = true;
    for r in ORDER {
        if !on.has(r) {
            continue;
        }
        if !first {
            y += gap;
        }
        first = false;
        let h = match r {
            Row::Fader => travel + 2.0 * over,
            Row::Number => fixed(r, mode, short, band) + name,
            Row::Eq => fixed(r, mode, short, band) + grows,
            _ => fixed(r, mode, short, band),
        };
        rows[r.index()] = Some((y, y + h));
        y += h;
    }
    if beside_knob {
        rows[Row::PhaseSwap.index()] = rows[Row::Pan.index()];
    }
    Fit {
        rows,
        height: height.max(y + FOOT),
        dropped,
        scrolls,
        rotated: mode.rotated_names() && !across,
        send_rows: if on.has(Row::SendList) {
            send_rows(mode)
        } else {
            0
        },
        band: if on.has(Row::Cables) { band } else { 0.0 },
        folded: short.folded,
        chain_rows: 5,
        over,
    }
}

/// r51:auto — a docked Large's rows beside its fader: an insert 17 pt high, a send 32 (its
/// name and value over a bar), the EQ a well of 60; and between two of them.
pub const WING_INSERT: f32 = 17.0;
pub const WING_SEND: f32 = 32.0;
pub const WING_EQ: f32 = 60.0;
/// r51:auto — its scale: ±12 dB in the well less its rims. The EQ's line at 90 pt has the
/// same, so a curve is the same curve at both widths.
pub(crate) const EQ_PER_DB: f32 = (WING_EQ - 8.0) / 24.0;
const WING_EQ_LEAST: f32 = 36.0;
const WING_GAP: f32 = 8.0;
/// Under the head, where the two columns start.
const WING_TOP: f32 = 8.0;

/// r51:auto — the rows of a Large strip on a docked desk (ADR 0199): a desk under the
/// arrangement has width to spare, not height, so what a tall Large stacks over its fader
/// stands beside it. Two columns under the head, each row's span its own column's:
///
/// * the mix — polarity, pan, M · S, the fader, the level, FL's row — with the Wide strip's
///   parts at their sizes;
/// * beside it the inserts, the EQ and the sends, the output on the level's own line.
///
/// Short of height, the mix gives up the polarity row, the pan's plate and the level (with
/// the output on its line), then the desk scrolls; the column beside it gives up sends,
/// EQ height and inserts by turns, then the EQ.
fn beside(avail: f32, shown: RowSet, wants: Wants) -> Fit {
    use super::super::owner_look_more::{input_well, InputWell};
    let mode = WidthMode::Wide;
    let band = wants.band.clamp(BAND, BAND_DEEPEST);
    let mut on = shown;
    on.set(Row::Number, true);
    on.set(Row::Fader, true);
    on.set(Row::Input, input_well() == InputWell::Shown);
    const MIX: [Row; 9] = [
        Row::Number,
        Row::Input,
        Row::PhaseSwap,
        Row::Pan,
        Row::MuteSolo,
        Row::Fader,
        Row::Readout,
        Row::Sends,
        Row::Cables,
    ];
    let mut short = Short::default();
    let gap = |r: Row| if r == Row::Number { WING_TOP } else { GAP };
    let need = |on: RowSet, short: Short| -> f32 {
        let shown = MIX.iter().filter(|r| on.has(**r));
        let mut sum = 2.0 * OVERHANG + fader_min(mode);
        let mut last = 0.0;
        for r in shown {
            last = gap(*r);
            sum += fixed(*r, mode, short, band) + last;
        }
        sum - last
    };
    let mut dropped = 0;
    while need(on, short) > avail && dropped < 3 {
        match dropped {
            0 => on.set(Row::PhaseSwap, false),
            1 => short.bare = true,
            _ => {
                on.set(Row::Readout, false);
                on.set(Row::Output, false);
            }
        }
        dropped += 1;
    }
    let minimum = need(on, short);
    let height = avail.max(minimum);
    let travel = (fader_min(mode) + height - minimum).min(FADER_MAX);
    let mut rows = [None; ROWS];
    let (mut y, mut top, mut last) = (0.0f32, 0.0f32, 0.0f32);
    for r in MIX {
        if !on.has(r) {
            continue;
        }
        y += last;
        let h = match r {
            Row::Fader => travel + 2.0 * OVERHANG,
            _ => fixed(r, mode, short, band),
        };
        rows[r.index()] = Some((y, y + h));
        y += h;
        last = gap(r);
        if matches!(r, Row::Number | Row::Input) {
            top = y + last;
        }
    }
    // Beside the mix: down to the output, on the level's line (the fader's foot without it).
    let foot = rows[Row::Fader.index()].map_or(y, |r| r.1);
    let out = fixed(Row::Output, mode, short, band);
    let mut end = foot;
    if on.has(Row::Output) {
        let at = match rows[Row::Readout.index()] {
            Some((a, z)) => (a + z - out) * 0.5,
            None => foot - out,
        };
        rows[Row::Output.index()] = Some((at, at + out));
        end = end.min(at - GAP);
    }
    // [inserts, sends, the EQ's height]: by turns until the column holds them.
    let mut have = [
        if on.has(Row::Chain) { 6usize } else { 0 },
        if on.has(Row::SendList) { 4 } else { 0 },
    ];
    let mut eq = if on.has(Row::Eq) { WING_EQ } else { 0.0 };
    let chain_h = |n: usize| {
        if n > 0 {
            n as f32 * WING_INSERT + 4.0
        } else {
            0.0
        }
    };
    let holds = |have: [usize; 2], eq: f32| {
        let parts = [chain_h(have[0]), eq, have[1] as f32 * WING_SEND];
        let n = parts.iter().filter(|h| **h > 0.0).count();
        top + parts.iter().sum::<f32>() + WING_GAP * n.saturating_sub(1) as f32 <= end + 0.5
    };
    let steps: [fn(&mut [usize; 2], &mut f32); 9] = [
        |h, _| h[1] = h[1].min(3),
        |h, _| h[0] = h[0].min(5),
        |h, _| h[1] = h[1].min(2),
        |_, e| *e = e.min(WING_EQ_LEAST),
        |h, _| h[0] = h[0].min(4),
        |_, e| *e = 0.0,
        |h, _| h[0] = h[0].min(3),
        |h, _| h[1] = h[1].min(1),
        |h, _| h[0] = h[0].min(2),
    ];
    for step in steps {
        if holds(have, eq) {
            break;
        }
        step(&mut have, &mut eq);
    }
    let mut y = top;
    for (r, h) in [
        (Row::Chain, chain_h(have[0])),
        (Row::Eq, eq),
        (Row::SendList, have[1] as f32 * WING_SEND),
    ] {
        if h > 0.0 {
            rows[r.index()] = Some((y, y + h));
            y += h + WING_GAP;
        }
    }
    Fit {
        rows,
        height,
        dropped,
        scrolls: minimum > avail + 0.5,
        rotated: false,
        send_rows: have[1],
        band: if on.has(Row::Cables) { band } else { 0.0 },
        folded: false,
        chain_rows: have[0],
        over: OVERHANG,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(f: &Fit, r: Row) -> f32 {
        f.row(r).map(|(a, b)| b - a).unwrap_or(0.0)
    }

    fn fit_at(h: f32, mode: WidthMode) -> Fit {
        fit(h, mode, RowSet::default(), DEFAULT_RATIO, Wants::default())
    }

    /// des-mixer's redline at 616 px of strip: every row of each density at its measured
    /// height, in signal order, 4 apart (Large 6); the fader takes the rest.
    #[test]
    fn the_rows_are_the_redlines_heights_in_signal_order() {
        let w = fit_at(616.0, WidthMode::Wide);
        assert_eq!(w.dropped, 0);
        for (r, h) in [
            // r48:desk — the owner's board 3.
            (Row::Number, 24.0),
            (Row::Chain, 72.0),
            (Row::Eq, 12.0),
            (Row::PhaseSwap, 18.0),
            (Row::Pan, 47.0),
            (Row::MuteSolo, 18.0),
            (Row::Readout, 20.0), // r51:desk — the level's well
            (Row::SendList, 32.0),
            (Row::Output, 16.0),
            (Row::Cables, 18.0),
        ] {
            assert_eq!(span(&w, r), h, "{r:?}");
        }
        assert_eq!(w.row(Row::Number), Some((0.0, 24.0)));
        assert_eq!(w.row(Row::Chain), Some((28.0, 100.0)));
        let (a, z) = w.travel().unwrap();
        assert!(z - a >= fader_min(WidthMode::Wide));
        assert!((w.height - 616.0).abs() < 0.5 && !w.scrolls);
        let mut last = -1.0;
        for r in ORDER {
            if let Some((a, b)) = w.row(r) {
                assert!(a >= last && b > a, "{r:?}");
                last = b;
            }
        }
        // No label column's rows, no separate meter, no FL row by default.
        for r in [Row::Name, Row::Meter, Row::Width, Row::FxRec, Row::Sends] {
            assert!(w.row(r).is_none(), "{r:?}");
        }
        let c = fit_at(616.0, WidthMode::Compact);
        assert_eq!(span(&c, Row::Number), 112.0);
        assert_eq!(span(&c, Row::Chain), 10.0);
        assert_eq!(span(&c, Row::MuteSolo), 16.0, "M beside S (board 3)");
        assert_eq!(
            span(&c, Row::SendList),
            12.0,
            "a dot per send (the owner's choice 3)"
        );
        for r in [Row::Eq, Row::PhaseSwap] {
            assert!(c.row(r).is_none(), "Compact has no {r:?}");
        }
        assert_eq!(
            span(&c, Row::Readout),
            18.0,
            "r51:desk — the level in a well"
        );
        assert!(c.rotated);
        let l = fit_at(616.0, WidthMode::Xl);
        assert_eq!(span(&l, Row::Chain), 94.0);
        assert_eq!(span(&l, Row::SendList), 60.0);
        assert_eq!(l.row(Row::Chain).unwrap().0, 38.0 + GAP_LARGE);
        assert_eq!(l.send_rows, 3);
    }

    /// r51:desk — Compact gives Monitor's headphones a line of their own under M and S when a
    /// strip has them; Wide and Large keep the three side by side.
    #[test]
    fn compact_s_headphones_get_a_line_of_their_own() {
        let with = |mode| {
            fit(
                616.0,
                mode,
                RowSet::default(),
                DEFAULT_RATIO,
                Wants {
                    monitor: true,
                    ..Wants::default()
                },
            )
        };
        assert_eq!(
            span(&with(WidthMode::Compact), Row::MuteSolo),
            16.0 + MONITOR_LINE
        );
        assert_eq!(
            span(&fit_at(616.0, WidthMode::Compact), Row::MuteSolo),
            16.0
        );
        assert_eq!(span(&with(WidthMode::Wide), Row::MuteSolo), 18.0);
    }

    /// The short desk (`strips-*`: Wide at 440 keeps everything, at 288 the EQ, polarity,
    /// sends and socket leave and the inserts fold), then it scrolls.
    #[test]
    fn a_short_desk_drops_rows_in_des_mixers_order_then_scrolls() {
        // Option C's 24-pt keys: Wide held every row from 460; round 48's rows (board 3), from 445.
        // Round 51's board 1 (`mixer51.py`, `strip_wide51`) writes the level in a 20-pt well
        // (16 before), two send rows of 16 (28) and the route at 11 pt in 16 (14): the
        // board's own rows total 449 with the least fader, so Wide keeps every row from 449
        // and drops the EQ first below it (measured: 24 + 72 + 12 + 18 + 47 + 18 + the fader's
        // 132 + 20 + 32 + 16 + the cable band's 18, 4 apart).
        let tall = fit_at(449.0, WidthMode::Wide);
        assert_eq!(tall.dropped, 0, "Wide at 449: nothing leaves");
        assert_eq!(
            fit_at(448.5, WidthMode::Wide).dropped,
            1,
            "a half point less and the EQ leaves first"
        );
        // At rest the cable band is off (the owner's option C).
        let mut rest = RowSet::default();
        rest.set(Row::Cables, false);
        let docked = fit(
            288.0,
            WidthMode::Wide,
            rest,
            DEFAULT_RATIO,
            Wants::default(),
        );
        assert!(docked.row(Row::Eq).is_none() && docked.row(Row::PhaseSwap).is_none());
        assert!(docked.folded && span(&docked, Row::Chain) == INSERTS_FOLDED);
        assert!(docked.row(Row::SendList).is_none() && docked.row(Row::Cables).is_none());
        assert!(docked.row(Row::Readout).is_some() && docked.row(Row::Output).is_some());
        // r48:desk — the pan knob's plate gives way before the numbers do.
        assert_eq!(span(&docked, Row::Pan), 32.0);
        // Asked for, the band stays: the rows above it give way.
        let asked = fit_at(288.0, WidthMode::Wide);
        assert!(
            asked.row(Row::Cables).is_some(),
            "the band, when asked for, stays"
        );
        assert!(!docked.scrolls);
        let tiny = fit_at(150.0, WidthMode::Wide);
        assert_eq!(tiny.dropped, DROPS.len());
        assert!(tiny.row(Row::Output).is_none() && tiny.row(Row::Readout).is_none());
        assert!(tiny.scrolls && tiny.height > 150.0);
        assert!(tiny.row(Row::Pan).is_some() && tiny.row(Row::MuteSolo).is_some());
    }

    /// r48:desk — a head as rounds 43–47 drew it keeps its rows; under *Bright band* a short
    /// Compact desk keeps its number and lets the name up the strip go.
    #[test]
    fn the_head_s_row_follows_the_head_chosen_and_the_desk_s_height() {
        use crate::views::owner_look_more::{with_edit, StripHead};
        with_edit(
            |m| m.strip_head = StripHead::Equal,
            || {
                for (mode, h) in [
                    (WidthMode::Compact, 112.0),
                    (WidthMode::Wide, 36.0),
                    (WidthMode::Xl, 44.0),
                ] {
                    assert_eq!(span(&fit_at(900.0, mode), Row::Number), h, "{mode:?}");
                }
            },
        );
        let short = fit_at(290.0, WidthMode::Compact);
        assert_eq!(span(&short, Row::Number), HEAD_BAND_COMPACT);
        assert!(short.row(Row::Pan).is_some() && short.row(Row::MuteSolo).is_some());
    }

    /// r49 — a Compact desk too short for the whole name row still shows what fits of the
    /// name: never less than is worth reading, never at the fader's expense below its
    /// minimum; the very short desk keeps its number alone.
    #[test]
    fn a_short_compact_desk_shows_the_name_where_it_fits() {
        let mut shown_short = 0;
        for h in (150..900).step_by(2) {
            let f = fit_at(h as f32, WidthMode::Compact);
            let under = span(&f, Row::Number) - HEAD_BAND_COMPACT;
            assert!(
                under == 0.0 || (NAME_LEAST..=NAME_FULL).contains(&under),
                "{h}: {under}"
            );
            let (a, z) = f.travel().expect("a fader");
            assert!(
                z - a >= fader_min(WidthMode::Compact) - 0.5,
                "{h}: {}",
                z - a
            );
            if under > 0.0 && under < NAME_FULL {
                shown_short += 1;
            }
        }
        assert!(
            shown_short > 0,
            "some short desk shows part of the name row"
        );
        let tiny = fit_at(150.0, WidthMode::Compact);
        assert_eq!(span(&tiny, Row::Number), HEAD_BAND_COMPACT);
    }

    #[test]
    fn switched_off_rows_are_gone_and_fl_s_row_comes_back_on_request() {
        let mut shown = RowSet::default();
        shown.set(Row::Pan, false);
        shown.set(Row::Sends, true);
        let f = fit(900.0, WidthMode::Xl, shown, DEFAULT_RATIO, Wants::default());
        assert!(f.row(Row::Pan).is_none());
        let (out, fl, band) = (
            f.row(Row::Output).unwrap(),
            f.row(Row::Sends).unwrap(),
            f.row(Row::Cables).unwrap(),
        );
        assert!(
            out.1 <= fl.0 && fl.1 <= band.0,
            "FL's row between the output and the socket"
        );
        // The head and the fader cannot be switched off.
        let f = fit(
            900.0,
            WidthMode::Wide,
            RowSet(0),
            DEFAULT_RATIO,
            Wants::default(),
        );
        assert!(f.row(Row::Fader).is_some() && f.row(Row::Number).is_some());
        // The cable view off: no band.
        let mut shown = RowSet::default();
        shown.set(Row::Cables, false);
        let off = fit(
            900.0,
            WidthMode::Wide,
            shown,
            DEFAULT_RATIO,
            Wants::default(),
        );
        assert!(off.row(Row::Cables).is_none() && off.band == 0.0);
    }

    /// A desk saved before reads the same: the old rows keep their bits.
    #[test]
    fn saved_row_switches_keep_their_meaning() {
        let old = RowSet(!(1 << 11) & !(1 << 12) & !(1 << 9));
        assert!(!old.has(Row::Sends) && !old.has(Row::Chain) && !old.has(Row::Eq));
        assert!(old.has(Row::Output) && old.has(Row::SendList) && old.has(Row::Cables));
        let bits: std::collections::BTreeSet<u32> = Row::ALL.iter().map(|r| r.bit()).collect();
        assert_eq!(bits.len(), ROWS, "every row has its own bit");
        assert!(!Row::TOGGLES.contains(&Row::Cables));
        assert!(
            !RowSet::default().has(Row::Sends),
            "FL's row is off by default"
        );
    }

    #[test]
    fn width_modes_step_and_stop_at_the_ends() {
        assert_eq!(WidthMode::Compact.step(1), WidthMode::Wide);
        assert_eq!(WidthMode::Xl.step(1), WidthMode::Xl);
        assert_eq!(WidthMode::Compact.step(-1), WidthMode::Compact);
        assert!(WidthMode::Compact.rotated_names() && !WidthMode::Wide.rotated_names());
        assert_eq!(WidthMode::Wide.pitch(), 62.0);
        assert_eq!(
            CableView::default(),
            CableView::Selected,
            "the selection's (round 43)"
        );
        assert_eq!(CableView::from_index(2), CableView::All);
    }

    /// The options default to the selection's way out (round 43), every kind, levels left
    /// out (des-mixer: the band is the sockets' row), the pointer bringing nothing; the
    /// quick views are what they say.
    #[test]
    fn cable_options_default_to_the_way_out_and_presets_say_what_they_are() {
        let d = CableOpts::default();
        assert_eq!(d.scope, CableScope::Out);
        assert!(d.outputs && d.sends && d.keys && d.master && !d.hover);
        assert_eq!(d.preset(), Some(CablePreset::Outgoing));
        let e = CablePreset::Everything.opts();
        assert!(e.scope == CableScope::Both && e.hover && e.filtered());
        let s = CablePreset::Sends.opts();
        assert!(s.sends && !s.outputs && !s.keys && s.scope == CableScope::Out);
        assert!(s.filtered());
        assert_eq!(s.preset(), Some(CablePreset::Sends));
        let f = CablePreset::Feeders.opts();
        assert_eq!(f.scope, CableScope::In);
        let mut o = d;
        o.toggle(CableKindSel::Keys);
        assert!(!o.keys && o.filtered() && o.preset().is_none());
        o.toggle(CableKindSel::Keys);
        assert_eq!(o, d);
        assert!(CableScope::Out.takes(true, false) && !CableScope::Out.takes(false, true));
        assert!(CableScope::In.takes(false, true) && !CableScope::In.takes(true, false));
        assert!(CableScope::Both.takes(true, false) && CableScope::Both.takes(false, true));
    }

    /// r51:auto — a docked Large at every height it can have: the head over both columns,
    /// each column's rows in order and apart, everything within the strip; the output on the
    /// level's line; and what a short desk gives up.
    #[test]
    fn a_docked_large_sets_the_sound_beside_the_fader_at_every_height() {
        use super::super::width::Step;
        let wants = Wants {
            band: 64.0,
            ..Wants::default()
        };
        for h in (180..900).step_by(7) {
            let f = fit_step(
                h as f32,
                Step::Beside,
                RowSet::default(),
                DEFAULT_RATIO,
                wants,
            );
            for column in [
                &[
                    Row::Number,
                    Row::PhaseSwap,
                    Row::Pan,
                    Row::MuteSolo,
                    Row::Fader,
                    Row::Readout,
                    Row::Cables,
                ][..],
                &[Row::Number, Row::Chain, Row::Eq, Row::SendList, Row::Output][..],
            ] {
                let mut last = -1.0;
                for (a, z) in column.iter().filter_map(|r| f.row(*r)) {
                    assert!(a >= last && z > a && z <= f.height + 0.5, "{h}: {column:?}");
                    last = z;
                }
            }
            // An empty place is one column: none of its rows stands over another.
            let place = f.of_place();
            let mut last = -1.0;
            for r in [
                Row::Number,
                Row::Chain,
                Row::Pan,
                Row::MuteSolo,
                Row::Fader,
                Row::SendList,
                Row::Sends,
                Row::Cables,
            ] {
                if let Some((a, z)) = place.row(r) {
                    assert!(a >= last && z > a, "{h}: {r:?} of a place");
                    last = z;
                }
            }
            // The Route-here plate, over the knob's and the keys' rows, stays big enough to hit.
            if let (Some((a, _)), Some((_, z))) = (place.row(Row::Pan), place.row(Row::MuteSolo)) {
                assert!(z - a >= 24.0, "{h}: a plate {} high", z - a);
            }
            assert!(f.scrolls || (f.height - h as f32).abs() < 0.5);
            let (a, z) = f.travel().unwrap();
            assert!(z - a >= fader_min(WidthMode::Wide) - 0.5, "{h}");
            if let (Some(l), Some(o)) = (f.row(Row::Readout), f.row(Row::Output)) {
                assert!(
                    (l.0 + l.1 - o.0 - o.1).abs() < 0.01,
                    "{h}: on the level's line"
                );
            }
            // An insert's row and a send's always show.
            assert!(f.chain_rows >= 2 && f.send_rows >= 1, "{h}");
        }
        let tall = fit_step(500.0, Step::Beside, RowSet::default(), DEFAULT_RATIO, wants);
        assert_eq!((tall.dropped, tall.chain_rows, tall.send_rows), (0, 6, 4));
        assert_eq!(span(&tall, Row::Eq), 60.0);
        let short = fit_step(292.0, Step::Beside, RowSet::default(), DEFAULT_RATIO, wants);
        assert!(!short.scrolls, "a desk 300 high still holds a docked Large");
    }

    /// r51:auto — Compact with room says its name across at every height, and the narrow
    /// and the undocked fits are the ones there were.
    #[test]
    fn compact_with_room_keeps_its_name_and_the_other_fits_are_as_before() {
        use super::super::width::Step;
        for h in (150..700).step_by(9) {
            let at = |s: Step| {
                fit_step(
                    h as f32,
                    s,
                    RowSet::default(),
                    DEFAULT_RATIO,
                    Wants::default(),
                )
            };
            let f = at(Step::CompactRoomy);
            assert_eq!(
                span(&f, Row::Number),
                HEAD_BAND_COMPACT + NAME_ACROSS,
                "{h}"
            );
            assert!(!f.rotated);
            for m in WidthMode::ALL {
                assert_eq!(at(Step::alone(m)), fit_at(h as f32, m));
            }
            // It scrolls no sooner than the narrow strips.
            assert!(!f.scrolls || at(Step::Compact).scrolls, "{h}");
        }
    }

    /// r51:auto — Wide with room keeps its polarity keys at every height, at the knob's
    /// sides; the EQ and the fader have the row they took, and nothing else moves.
    #[test]
    fn wide_with_room_sets_the_polarity_beside_the_knob() {
        use super::super::width::Step;
        let wants = Wants {
            band: 64.0,
            ..Wants::default()
        };
        let at = |h: f32, s: Step| fit_step(h, s, RowSet::default(), DEFAULT_RATIO, wants);
        for h in (180..900).step_by(7) {
            let (roomy, wide) = (at(h as f32, Step::WideRoomy), at(h as f32, Step::Wide));
            assert_eq!(roomy.row(Row::PhaseSwap), roomy.row(Row::Pan), "{h}");
            assert!(roomy.row(Row::Pan).is_some(), "{h}");
            let travel = |f: &Fit| f.travel().map_or(0.0, |(a, z)| z - a);
            assert!(!roomy.scrolls || wide.scrolls, "{h}");
            // It keeps every row the narrower one does.
            for r in Row::ALL {
                assert!(
                    roomy.row(r).is_some() || wide.row(r).is_none(),
                    "{h}: {r:?}"
                );
            }
            // The polarity's row and its gap (22), the plate's rim (5) and what the cap leaves
            // free go to the EQ's line, up to 28 points, and the rest to the fader.
            if wide.dropped == 0 {
                let line = span(&roomy, Row::Eq);
                assert!((11.9..=28.1).contains(&line), "{h}: {line}");
                let more = travel(&roomy) - travel(&wide);
                let free = 27.0 + 2.0 * (OVERHANG - roomy.over) - (line - 12.0);
                let capped = travel(&roomy) >= FADER_MAX - 0.01;
                assert!(capped || (more - free).abs() < 0.01, "{h}: {more}, {free}");
                assert!(capped || more > 10.0, "{h}: the fader has the most of it");
                assert!(line > 27.9 || h < 540, "{h}: {line}");
            }
            assert!(
                travel(&roomy) >= travel(&wide) - 0.01 || roomy.dropped < wide.dropped,
                "{h}"
            );
        }
    }
}
