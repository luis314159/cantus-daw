//! Piano roll: the dense view, drawn with the kit (ADR 0024). Everything is painted on
//! the visible range only (ADR 0003 guardrail), never one widget per note — and, since
//! round 18, without copying the clip: the view paints with the project borrowed and acts
//! on the pointer afterwards (`piano_roll_paint.rs`).
//!
//! Mouse tools follow FL Studio's toolbar and letter shortcuts (P B E D T C Y); the number
//! keys 1–7 work too, and always, even while the typing keyboard plays notes. Hit testing
//! always uses the *press origin*, never the current pointer position, so a drag that
//! leaves a note's rectangle still acts on that note.
//!
//! Moving around is FL's: the wheel scrolls both ways (Shift+wheel is time), Ctrl+wheel
//! zooms time and Ctrl+Alt+wheel the rows, the middle button pans, and the bars on top
//! and at the right scroll by their thumb and zoom by its ends.

use super::clips_chrome::{self as chrome, Span, Toolbar, BAR};
use super::{beats_to_ticks, ticks_to_beats};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::icons::Icon;
use crate::kit::hint::{self, Caps};
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use crate::kit::text::Src;
use crate::kit::{self, Style};
use crate::note_names::name as pitch_name; // r45:integration — the owner's Note names setting
use crate::theme;
use cantus_core::{
    Clip, ClipId, Command, InstrumentSpec, MergeKey, Note, NoteId, Pitch, Ticks, TrackId,
};
use egui::{pos2, vec2, PointerButton, Pos2, Rect, Sense};

/// The event lanes under the notes (ADR 0068).
#[path = "piano_roll_lanes.rs"]
pub mod lanes;
use lanes::LaneRow;
/// The other clips' notes, faint, behind this one (round 39, des-views).
#[path = "piano_roll_ghosts.rs"]
mod ghosts;
/// The keyboard as an instrument (round 39, des-views).
#[path = "piano_roll_keys.rs"]
mod keys;
#[path = "piano_roll_paint.rs"]
mod paint;
/// The song's key in the piano roll (round 31, ADR 0069).
#[path = "piano_roll_scale.rs"]
pub mod scale;

#[path = "piano_roll_expr.rs"]
pub mod expr;

// r42:strings-rec — the articulation lane and the note's menu (ADR 0158).
#[path = "piano_roll_art.rs"]
pub mod art;
// r48:motor — the notes' chance, repeats, pan and fine pitch (ADR 0188).
#[path = "piano_roll_step.rs"]
pub mod step;

// r45:roll — the strum tool (ADR 0170).
#[path = "piano_roll_strum.rs"]
pub mod strum;
// r45:roll — the technique brush, the held keys, paste between instruments (ADR 0170).
#[path = "piano_roll_glyph.rs"]
pub mod glyph;
// r45:roll — the editor of a hosted instrument's technique map (ADR 0170).
#[path = "piano_roll_map.rs"]
pub mod map;
#[path = "piano_roll_tech.rs"]
pub mod tech; // r45:roll — a technique's mark

// r48:drum — the drum grid's calm rows and their toolbar (ADR 0185).
#[path = "drum_grid_calm.rs"]
pub mod calm;
#[path = "drum_grid_bar.rs"]
pub mod drum_bar;

const KEYS_W: f32 = 64.0;
/// Wider when the lanes are named: "Closed hat" does not fit in the width of "F#2".
const PAD_KEYS_W: f32 = 104.0;
/// Tallest a kit's row grows when the rows are stretched to fill the grid.
const PAD_ROW_MAX: f32 = 44.0;
const RULER_H: f32 = 20.0;
/// The velocity lane: its height by default and how far its splitter may move it.
const VEL_H: f32 = 80.0;
const VEL_MIN: f32 = 36.0;
const VEL_MAX: f32 = 520.0;
/// The splitter between the grid and the velocity lane.
const SPLIT_H: f32 = 6.0;
/// The rows' zoom range, in points per row.
const KEY_MIN: f32 = 6.0;
const KEY_MAX: f32 = 40.0;
const RESIZE_GRIP: f32 = 8.0;

/// What the head's selection readout was built for: the song's revision, the clip's note
/// count, the selection's size and a sum of its ids, the language.
type ReadoutKey = (u64, usize, usize, u64, crate::i18n::Locale);

/// Mouse tools. FL letters (when the typing piano is off) or number keys 1–7.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Tool {
    Draw,
    Paint,
    Select,
    Delete,
    Mute,
    Slice,
    Playback,
}

impl Tool {
    pub const ALL: [Tool; 7] = [
        Tool::Draw,
        Tool::Paint,
        Tool::Select,
        Tool::Delete,
        Tool::Mute,
        Tool::Slice,
        Tool::Playback,
    ];

    pub fn label_key(self) -> &'static str {
        match self {
            Tool::Draw => "tool.draw",
            Tool::Paint => "tool.paint",
            Tool::Select => "tool.select",
            Tool::Delete => "tool.delete",
            Tool::Mute => "tool.mute",
            Tool::Slice => "tool.slice",
            Tool::Playback => "tool.playback",
        }
    }

    pub fn hint_key(self) -> &'static str {
        match self {
            Tool::Draw => "tool.draw.hint",
            Tool::Paint => "tool.paint.hint",
            Tool::Select => "tool.select.hint",
            Tool::Delete => "tool.delete.hint",
            Tool::Mute => "tool.mute.hint",
            Tool::Slice => "tool.slice.hint",
            Tool::Playback => "tool.playback.hint",
        }
    }

    /// The tool's essentials (`<hint_key>.short`): what the grid says under the pointer.
    pub fn short_hint_key(self) -> &'static str {
        match self {
            Tool::Draw => "tool.draw.hint.short",
            Tool::Paint => "tool.paint.hint.short",
            Tool::Select => "tool.select.hint.short",
            Tool::Delete => "tool.delete.hint.short",
            Tool::Mute => "tool.mute.hint.short",
            Tool::Slice => "tool.slice.hint.short",
            Tool::Playback => "tool.playback.hint.short",
        }
    }

    pub fn icon(self) -> crate::icons::Icon {
        use crate::icons::Icon;
        match self {
            Tool::Draw => Icon::Draw,
            Tool::Paint => Icon::Paint,
            Tool::Select => Icon::Select,
            Tool::Delete => Icon::Delete,
            Tool::Mute => Icon::Mute,
            Tool::Slice => Icon::Slice,
            Tool::Playback => Icon::Playback,
        }
    }

    /// Number-key shortcut (works even while the typing piano is on).
    pub fn number(self) -> u8 {
        Tool::ALL.iter().position(|t| *t == self).unwrap_or(0) as u8 + 1
    }

    /// The keymap action that selects this tool, so the toolbar can show whatever
    /// shortcut is actually bound rather than a hard-coded letter.
    pub fn action(self) -> crate::keymap::Action {
        use crate::keymap::Action;
        match self {
            Tool::Draw => Action::ToolDraw,
            Tool::Paint => Action::ToolPaint,
            Tool::Select => Action::ToolSelect,
            Tool::Delete => Action::ToolDelete,
            Tool::Mute => Action::ToolMute,
            Tool::Slice => Action::ToolSlice,
            Tool::Playback => Action::ToolPlayback,
        }
    }

    pub fn key(self) -> egui::Key {
        match self {
            Tool::Draw => egui::Key::P,
            Tool::Paint => egui::Key::B,
            Tool::Select => egui::Key::E,
            Tool::Delete => egui::Key::D,
            Tool::Mute => egui::Key::T,
            Tool::Slice => egui::Key::C,
            Tool::Playback => egui::Key::Y,
        }
    }
}

/// The piano roll's vertical axis: what each row is, for the instrument being edited.
///
/// A keyboard has 128 rows and calls them `C4`; a kit has one row per pad and calls them
/// `Kick`. The view asks the instrument (`InstrumentSpec::lanes`) rather than assuming,
/// which is what makes drum mode a property of the kit instead of a switch the user has
/// to find.
///
/// **The clip has a say too.** A kit's rows are its pads — but a clip may hold notes on
/// pitches the kit has no pad for, most often because the track used to be a synth. Those
/// get a row of their own, named the way a keyboard would name it, so that changing a
/// track's instrument can never make music *invisible*. Editing them is how you get them
/// back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Axis {
    /// Ascending pitches, one per row. **Empty means chromatic**, where row and pitch are
    /// the same number and no vector is built at all — the common case must not allocate
    /// 128 entries every frame.
    pitches: Vec<Pitch>,
    names: Vec<String>,
    /// The instrument named these rows, so this is a kit and not a keyboard.
    pads: bool,
    /// r46:drum-song (ADR 0179) — a kit's strokes grouped under their piece: each lane's
    /// piece, keys and kind, bottom up. `None`: one row per key.
    groups: Option<std::sync::Arc<Vec<crate::views::drum_grid_groups::GLane>>>, // r46:drum-song
    /// r48:drum (ADR 0185) — a kit's rows' families, bottom up; a row past the end (a kit
    /// built otherwise) takes General MIDI's for its key.
    families: Vec<crate::kit::tokens::Function>,
}

/// r46:drum-song (ADR 0179) — the grouped grid: a folded piece's lane holds every stroke's
/// key and plays the stroke brush's; an unfolded piece's head holds none.
impl Axis {
    pub fn grouped(
        pitches: Vec<Pitch>,
        names: Vec<String>,
        lanes: Vec<crate::views::drum_grid_groups::GLane>,
    ) -> Axis {
        Axis {
            families: lanes.iter().map(|l| l.family).collect(), // r48:drum
            pitches,
            names,
            pads: true,
            groups: Some(std::sync::Arc::new(lanes)),
        }
    }

    /// r48:drum — the family of a kit's row: the function hue its notes and its mark take.
    pub fn family(&self, lane: usize) -> crate::kit::tokens::Function {
        match self.families.get(lane) {
            Some(f) => *f,
            None => crate::views::drum_grid_groups::family_of_key(self.pitch(lane)),
        }
    }

    /// The grouped lane `lane` is, when the strokes are grouped.
    pub fn group(&self, lane: usize) -> Option<&crate::views::drum_grid_groups::GLane> {
        self.groups.as_ref().and_then(|g| g.get(lane))
    }

    /// Whether `lane` is an unfolded piece's head (nothing is drawn on it).
    pub fn is_head(&self, lane: usize) -> bool {
        self.group(lane)
            .is_some_and(|g| g.kind == crate::views::drum_grid_groups::LaneKind::Head)
    }
}

impl Axis {
    /// r45:roll-views — the roll's axis for a track: the drum grid's rows when it gives them
    /// (ADR 0172), else the instrument's ([`Self::build`]).
    ///
    /// `extra` are pieces the user added with *+ Row* (fix-ui, review B-H1): shown even
    /// before a note is on them.
    pub fn build_for(track: &cantus_core::Track, clip: &Clip, extra: &[Pitch]) -> Axis {
        if let Some(rows) = crate::views::drum_grid::axis_rows(track, clip, extra) {
            let (pitches, names): (Vec<Pitch>, Vec<String>) = rows.into_iter().unzip();
            return Axis {
                families: crate::views::drum_grid_groups::families(track, &pitches), // r48:drum
                pitches,
                names,
                pads: true,
                groups: None, // r46:drum-song
            };
        }
        Axis::build(&track.instrument, clip)
    }

    pub fn build(instrument: &InstrumentSpec, clip: &Clip) -> Axis {
        Axis::build_with(instrument, clip, &[])
    }

    /// [`Self::build`], with rows of their own for the pitches `extra`. // r48:motor
    pub fn build_with(instrument: &InstrumentSpec, clip: &Clip, extra: &[Pitch]) -> Axis {
        let lanes = instrument.lanes();
        if lanes.is_chromatic() {
            return Axis::default();
        }
        let mut pitches: Vec<Pitch> = (0..lanes.count()).filter_map(|i| lanes.pitch(i)).collect();
        // Anything in the clip the kit cannot play still gets a row.
        let notes = clip.notes.iter().map(|n| n.pitch);
        for p in notes.chain(extra.iter().copied()) {
            if !pitches.contains(&p) {
                pitches.push(p);
            }
        }
        pitches.sort_unstable();
        let names = pitches
            .iter()
            .map(|p| match lanes.lane_of(*p) {
                // An Exemplar kit's names in the interface's language (round 28); a
                // Pulsus pad keeps the name it was given.
                Some(lane) if matches!(lanes, cantus_core::Lanes::Keys(_)) => {
                    crate::views::drum_names::row_name(&lanes.name(lane), *p)
                }
                Some(lane) => lanes.name(lane),
                None => pitch_name(*p),
            })
            .collect();
        Axis {
            pitches,
            names,
            pads: true,
            groups: None,         // r46:drum-song
            families: Vec::new(), // r48:drum
        }
    }

    /// Whether every pitch is a row. True for a keyboard.
    pub fn is_chromatic(&self) -> bool {
        self.pitches.is_empty()
    }

    /// Whether the rows are named pads — the one thing the drawing branches on.
    pub fn pads(&self) -> bool {
        self.pads
    }

    pub fn len(&self) -> usize {
        if self.pitches.is_empty() {
            128
        } else {
            self.pitches.len()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The pitch a row plays. Out-of-range rows clamp to the nearest, so a pointer just
    /// past the top of the grid edits the top row rather than nothing.
    pub fn pitch(&self, lane: usize) -> Pitch {
        if self.pitches.is_empty() {
            lane.min(127) as Pitch
        } else {
            self.pitches[lane.min(self.pitches.len() - 1)]
        }
    }

    pub fn lane_of(&self, pitch: Pitch) -> Option<usize> {
        if self.pitches.is_empty() {
            Some(pitch as usize)
        } else if let Some(g) = &self.groups {
            // r46:drum-song — a stroke's notes stand on its piece's folded lane or its own.
            g.iter().position(|l| l.keys.contains(&pitch))
        } else {
            self.pitches.iter().position(|p| *p == pitch)
        }
    }

    pub fn name(&self, lane: usize) -> String {
        if self.pitches.is_empty() {
            pitch_name(lane.min(127) as Pitch)
        } else {
            self.names
                .get(lane)
                .cloned()
                .unwrap_or_else(|| pitch_name(self.pitch(lane)))
        }
    }

    /// Move a pitch by `rows`, in **rows** rather than semitones.
    ///
    /// On a keyboard the two are the same thing. On a kit they are emphatically not: one
    /// row above a snare is the next pad, and a "semitone" is a pitch the kit has no drum
    /// for. Every vertical move — dragging, transposing — goes through here, so the two
    /// axes can never disagree about what up means.
    pub fn moved(&self, pitch: Pitch, rows: i32) -> Pitch {
        let Some(lane) = self.lane_of(pitch) else {
            return pitch;
        };
        if rows == 0 {
            return pitch; // r46:drum-song — a stroke on a folded lane keeps its key
        }
        let target = (lane as i32 + rows).clamp(0, self.len() as i32 - 1);
        self.pitch(target as usize)
    }
}

impl Axis {
    /// A row's name without allocating: the kit's pad names, or a keyboard's pitch names
    /// from a table built once.
    pub fn name_ref(&self, lane: usize) -> &str {
        if self.pitches.is_empty() {
            pitch_label(lane.min(127) as Pitch)
        } else {
            match self.names.get(lane) {
                Some(n) => n,
                None => pitch_label(self.pitch(lane)),
            }
        }
    }
}

/// "C4", "F#2": every pitch's name, built once, so the keyboard and the notes can label
/// themselves every frame without formatting a string.
pub fn pitch_label(p: Pitch) -> &'static str {
    // r45:integration — one table per naming system (C D E / Do Re Mi), each built once.
    static NAMES: [std::sync::OnceLock<Vec<String>>; 2] =
        [std::sync::OnceLock::new(), std::sync::OnceLock::new()];
    let solfege = crate::note_names::solfege();
    let table = NAMES[usize::from(solfege)].get_or_init(|| {
        let n = if solfege {
            crate::note_names::NoteNames::Solfege
        } else {
            crate::note_names::NoteNames::Letters
        };
        crate::note_names::with(n, || (0..=127u8).map(pitch_name).collect())
    });
    &table[p.min(127) as usize]
}

/// The selected notes as a sorted set, rebuilt only when the selection changes. The
/// selection is a list, and asking a list once per note is quadratic: with everything
/// selected on the stress project that was 400 million comparisons a frame.
#[derive(Debug, Default)]
pub(crate) struct SelSet {
    sig: (usize, u64),
    sorted: Vec<NoteId>,
}

impl SelSet {
    /// Below this many, a plain scan is quicker than keeping a copy.
    const SMALL: usize = 16;

    fn update(&mut self, ids: &[NoteId]) {
        if ids.len() <= Self::SMALL {
            return;
        }
        let sig = (
            ids.len(),
            ids.iter().fold(0u64, |a, i| {
                a.wrapping_mul(0x100_0000_01b3).wrapping_add(i.0)
            }),
        );
        if sig != self.sig {
            self.sorted.clear();
            self.sorted.extend_from_slice(ids);
            self.sorted.sort_unstable();
            self.sig = sig;
        }
    }

    pub(crate) fn contains(&self, ids: &[NoteId], id: NoteId) -> bool {
        if ids.len() <= Self::SMALL {
            ids.contains(&id)
        } else {
            self.sorted.binary_search(&id).is_ok()
        }
    }
}

/// What a kit's *Fold* depends on: the project's epoch and revision, the track, one row a
/// piece. // r48:kits
pub type FoldsOf = (u64, u64, u64, bool);
/// How many times it was worked out, and what it last was. // r48:kits
pub type Folds = (u32, Option<(FoldsOf, Option<bool>)>);

#[derive(Debug)]
pub struct PianoRollView {
    /// The other clips' notes shown faintly behind this one (round 39), and whose they
    /// are, as the head names them.
    pub ghosts: bool,
    pub ghost_names: String,
    /// How far the toolbar folded on the last frame (`clips_chrome::fold`, r39:el-views).
    pub bar_fold: u8,
    pub px_per_beat: f32,
    pub scroll_beats: f32,
    pub key_height: f32,
    /// The **row** at the top edge, fractional for smooth scrolling.
    ///
    /// Rows, not pitches: on a kit the two are different numbers and the scroll position
    /// has to mean the same thing in both. On a keyboard they coincide, which is why the
    /// default reads as a pitch.
    pub top_lane: f32,
    pub grid: Ticks,
    pub snap: bool,
    pub last_note_length: Ticks,
    pub tool: Tool,
    /// The velocity lane's height; its splitter moves it.
    pub vel_h: f32,
    drag: Option<NoteDrag>,
    marquee: Option<(Pos2, Pos2)>,
    /// Slice tool: x position of the cut line while dragging.
    slice_x: Option<f32>,
    /// Paint tool: last cell painted in this stroke.
    paint_last: Option<(Ticks, u8)>,
    /// Gesture counter so each paint/erase stroke merges into its own undo step.
    stroke: u64,
    /// r47:drummer — the notes this Paint stroke's note repeat wrote (its velocities are
    /// laid across them when the stroke ends).
    pub paint_run: Vec<NoteId>,
    sel: SelSet,
    /// The axis last built, and the edit and clip it was built for.
    /// The axis and what it was built for — the language too (a kit's rows are named in
    /// it; sound review 2).
    axis: Option<((u64, TrackId, ClipId, crate::i18n::Locale), Axis)>,
    /// The grid's size last frame, for zoom-to-notes.
    last_grid: (f32, f32),
    /// The grid's place on the screen last frame (the shorts' films aim their clicks by it:
    /// `tools/video/shorts`).
    pub grid_rect: egui::Rect,
    /// The toolbar's note count, rebuilt when the count or the language changes (review of
    /// fix3: it kept the old language after a switch).
    count: (Option<ReadoutKey>, String, String),
    /// r39:lo-arrange — the grid follows the zoom (the grid menu's "Follow the zoom").
    pub grid_auto: bool,
    /// A clip opened from the arrangement, to fit to the grid the next time it is laid out
    /// ([`fit_clip`]).
    fit_pending: Option<(TrackId, ClipId)>,
    /// The event lanes' own state (ADR 0068).
    pub lanes: lanes::LanesView,
    /// r45:roll — the technique lane's stroke takes the brush away (it started on a note
    /// holding it; fix-ui, review B-H3). The brush itself is remembered per playing family
    /// in the settings (`tech::brush`, review B-H2).
    pub tech_erase: bool,
    /// r45:roll — the strum tool's settings and its rhythm strip (`D-DU-UDU`).
    pub strum: strum::Strum,
    pub strip: String,
    /// r45:roll — the technique a held key asks for this frame (M, X), and the track's
    /// playing profile, built once per edit.
    pub held: Option<cantus_core::play_profile::TechId>,
    /// r45:roll — the technique lane's stroke counter (each stroke one undo step).
    pub tech_stroke: u64,
    pub(crate) profile: Option<(
        u64,
        TrackId,
        std::sync::Arc<cantus_core::play_profile_inst::PlayProfile>,
    )>,
    /// fix-ui (review B-H1) — the kit's pieces the user added as rows (*+ Row*) before a
    /// note is on them, by track.
    pub extra_rows: Vec<(TrackId, Pitch)>,
    /// The rows' height last frame (`point_of`).
    last_key_h: f32,
    /// fix-ui (review B-M1) — the card a paste that left techniques out shows.
    pub paste_report: Option<tech::PasteReport>,
    /// fix-ui (review B-M4) — the strum line is armed (the next drag over the chords
    /// strums them), and the line being drawn.
    pub strum_line: bool,
    /// The track it was armed on (`None`: armed by a tool, for whatever track is open).
    pub strum_track: Option<TrackId>,
    strum_drag: Option<(Pos2, Pos2)>,
    /// fix-ui (review B-L1) — the pass the roll was last drawn in (its held keys count only
    /// while it is on screen).
    pub shown_pass: u64,
    /// The technique lane's body last frame (tests and films aim by it).
    pub art_lane: Rect,
    /// r48:drum (ADR 0185) — the calm drum grid's chosen row, by its track and a key on it;
    /// and whether the grid was drawn calm last frame.
    pub drum_row: Option<(TrackId, Pitch)>,
    pub calm: bool,
    /// r48:kits — how many times the kit's *Fold* was worked out, and for what: the project's
    /// epoch and revision, the track, one row a piece — and what it was.
    pub folds: std::cell::Cell<Folds>,
    /// r45:roll — the technique map's editor, while it is open (a hosted instrument's).
    pub map_edit: Option<map::MapEdit>,
    /// r51:w-editors — how many keys the keyboard named last frame (the tests read it).
    pub keys_named: usize,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum DragKind {
    Move,
    Resize,
    Velocity,
}

#[derive(Debug)]
struct NoteDrag {
    kind: DragKind,
    originals: Vec<Note>,
    press: Pos2,
    track: TrackId,
    clip: ClipId,
    /// A move's clip lanes when it began, when they follow the notes (ADR 0068).
    lanes: Vec<cantus_core::ClipLane>,
}

impl PianoRollView {
    /// The note grid's size when it was last laid out, in points (zero before).
    pub fn grid_size(&self) -> (f32, f32) {
        self.last_grid
    }

    /// fix-ui — where a pitch's row and a beat of the clip's content were on the screen
    /// last frame (the middle of the row), `None` before a frame or for a pitch with no
    /// row. What the tests and the films aim their pointer by.
    pub fn point_of(&self, pitch: Pitch, beat: f32) -> Option<Pos2> {
        let (_, axis) = self.axis.as_ref()?;
        let lane = axis.lane_of(pitch)? as f32;
        let g = self.grid_rect;
        Some(pos2(
            g.left() + (beat - self.scroll_beats) * self.px_per_beat,
            g.top() + (self.top_lane - lane - 0.5) * self.last_key_h,
        ))
    }

    /// fix-ui — the rows the roll showed last frame, bottom up (empty before a frame).
    pub fn shown_rows(&self) -> Vec<Pitch> {
        self.axis
            .as_ref()
            .map(|(_, a)| (0..a.len()).map(|l| a.pitch(l)).collect())
            .unwrap_or_default()
    }

    /// fix-ui — the axis is built again on the next frame (a row added, a setting changed).
    pub fn forget_axis(&mut self) {
        self.axis = None;
    }
}

impl PianoRollView {
    /// r47:drummer — the Paint stroke's number (its undo step's merge key).
    pub fn paint_stroke(&self) -> u64 {
        self.stroke
    }
}

impl Default for PianoRollView {
    fn default() -> Self {
        PianoRollView {
            px_per_beat: 48.0,
            scroll_beats: 0.0,
            key_height: 16.0, // r51:w-editors — the board's rows (round 45: 14)
            ghosts: true,
            ghost_names: String::new(),
            bar_fold: 0,
            top_lane: 84.0,
            grid: Ticks::SIXTEENTH,
            snap: true,
            last_note_length: Ticks::SIXTEENTH,
            tool: Tool::Draw,
            vel_h: VEL_H,
            drag: None,
            marquee: None,
            slice_x: None,
            paint_last: None,
            stroke: 0,
            paint_run: Vec::new(), // r47:drummer
            sel: SelSet::default(),
            axis: None,
            last_grid: (0.0, 0.0),
            grid_rect: egui::Rect::NOTHING,
            count: (None, String::new(), String::new()),
            grid_auto: false,
            fit_pending: None,
            lanes: lanes::LanesView::default(),
            tech_erase: false,              // fix-ui
            strum: strum::Strum::default(), // r45:roll
            strip: "D-DU-UDU".to_string(),  // r45:roll
            held: None,                     // r45:roll
            tech_stroke: 0,                 // r45:roll
            profile: None,                  // r45:roll
            extra_rows: Vec::new(),
            last_key_h: 14.0,
            paste_report: None,
            strum_line: false,
            strum_track: None,
            strum_drag: None,
            shown_pass: 0,
            art_lane: Rect::NOTHING,
            drum_row: None, // r48:drum
            calm: false,    // r48:drum
            folds: Default::default(),
            map_edit: None, // r45:roll
            keys_named: 0,  // r51:w-editors
        }
    }
}

pub(crate) struct Geo<'a> {
    grid: Rect,
    px_per_beat: f32,
    scroll_beats: f32,
    key_h: f32,
    top_lane: f32,
    axis: &'a Axis,
    /// r47:drummer (ADR 0183) — points per millisecond at the song's tempo (a grace note's
    /// place before its stroke), and how a rudiment reads (`RollPrefs::drum_tech_look`).
    pub(crate) px_per_ms: f32, // r47:drummer
    pub(crate) tech_look: u8, // r47:drummer
    /// r48:drum (ADR 0185) — the grid is the calm rows', and how far right of a note's start
    /// its stem stands in the velocity lane.
    pub(crate) calm: bool, // r48:drum
    pub(crate) stem: f32,     // r48:drum
    /// r48:kits (ADR 0189) — the keys the kit's rows keep silent, a bit a key.
    pub(crate) silent: u128, // r48:kits
    /// r51:w-editors — every key named on the keyboard (the setting «All»), not only each C.
    pub(crate) all_names: bool,
    /// r51:w-editors — the board's look («Rejilla que se lee», the default) or round 45's.
    pub(crate) lined: bool,
}

// r48:kits
impl Geo<'_> {
    /// Whether the row of `pitch` is silent: its M, or another's S.
    pub(crate) fn is_silent(&self, pitch: Pitch) -> bool {
        self.silent >> (pitch & 127) & 1 == 1
    }
}

impl Geo<'_> {
    fn x(&self, beats: f32) -> f32 {
        self.grid.left() + (beats - self.scroll_beats) * self.px_per_beat
    }
    fn beats(&self, x: f32) -> f32 {
        (x - self.grid.left()) / self.px_per_beat + self.scroll_beats
    }
    /// Screen y of a row boundary. Row `l` occupies `y(l + 1) ..= y(l)`.
    fn y(&self, lane: f32) -> f32 {
        self.grid.top() + (self.top_lane - lane) * self.key_h
    }
    fn lane(&self, y: f32) -> f32 {
        self.top_lane - (y - self.grid.top()) / self.key_h
    }
    fn lane_at(&self, y: f32) -> usize {
        self.lane(y)
            .floor()
            .clamp(0.0, self.axis.len() as f32 - 1.0) as usize
    }
    /// Screen y of the top of the row a pitch lives on, or `None` when this axis has no
    /// row for it — a live note being recorded onto a pitch the kit cannot play.
    /// r47:drummer — the lanes on screen, each with its band from `x0` to `x1`.
    fn lane_bands(&self, x0: f32, x1: f32) -> Vec<(usize, Rect)> {
        let lo = self.lane(self.grid.bottom()).floor().max(0.0) as usize;
        let hi = (self.lane(self.grid.top()).ceil().max(0.0) as usize).min(self.axis.len());
        (lo..hi)
            .map(|l| {
                let (top, bottom) = (self.y(l as f32 + 1.0), self.y(l as f32));
                let band = Rect::from_min_max(pos2(x0, top), pos2(x1, bottom));
                (
                    l,
                    band.intersect(Rect::from_x_y_ranges(x0..=x1, self.grid.y_range())),
                )
            })
            .filter(|(_, r)| r.height() > 0.0)
            .collect()
    }
    fn y_of_pitch(&self, pitch: Pitch) -> Option<f32> {
        self.axis.lane_of(pitch).map(|l| self.y(l as f32 + 1.0))
    }
    fn pitch_at(&self, y: f32) -> Pitch {
        self.axis.pitch(self.lane_at(y))
    }
    fn tick_at(&self, x: f32) -> Ticks {
        beats_to_ticks(self.beats(x))
    }
    fn note_rect(&self, n: &Note) -> Rect {
        let x0 = self.x(ticks_to_beats(n.start));
        let x1 = self.x(ticks_to_beats(n.end()));
        // Every pitch in the clip has a row (`Axis::build`), so the fallback is only ever
        // reached by a note that is not in the clip yet.
        let y0 = match self.y_of_pitch(n.pitch) {
            Some(y) => y,
            None => return Rect::NOTHING,
        };
        Rect::from_min_max(
            pos2(x0, y0 + 1.0),
            pos2(x1.max(x0 + 2.0), y0 + self.key_h - 1.0),
        )
    }
    /// Note under `pos` and whether the pointer is on its resize grip.
    fn hit(&self, notes: &[Note], pos: Pos2) -> Option<(NoteId, bool)> {
        // Later notes are drawn on top, so search from the end.
        notes.iter().rev().find_map(|n| {
            let r = self.note_rect(n);
            if r.contains(pos) {
                Some((n.id, pos.x > r.right() - RESIZE_GRIP.min(r.width() * 0.5)))
            } else {
                None
            }
        })
    }
}

pub(crate) fn is_black(pitch: u8) -> bool {
    matches!(pitch % 12, 1 | 3 | 6 | 8 | 10)
}

/// Zoom limits, in pixels per beat.
///
/// The lower bound used to be 4.0, which showed about 80 bars — the limit was there
/// because drawing that many notes was ruinous. Since notes below a few pixels became two
/// triangles in a shared mesh (ADR 0011), 20 000 of them cost about 7 ms, so the limit can
/// be what a musician actually wants: at 0.5 a 1 300-px grid shows some 650 bars, which is
/// most of an hour of music, and the whole piece fits on screen.
const MIN_PX_PER_BEAT: f32 = 0.5;
const MAX_PX_PER_BEAT: f32 = 800.0;

/// Least space between two bar numbers in the ruler. Wide enough for four digits and a
/// gap, so the numbers stay separate at any zoom.
const RULER_LABEL_GAP: f32 = 44.0;

/// Where the view's regions are this frame.
#[derive(Copy, Clone, Debug)]
struct Frame {
    /// Above the keyboard: FL's note-colour tab.
    corner: Rect,
    hbar: Rect,
    ruler: Rect,
    keys: Rect,
    grid: Rect,
    vbar: Rect,
    vcorner: Rect,
    split: Rect,
    /// The velocity lane, and the cell beside it naming what it edits.
    vel: Rect,
    vel_label: Rect,
    vel_corner: Rect,
}

impl Frame {
    fn of(full: Rect, keys_w: f32, vel_h: f32, s: &Style) -> Frame {
        let bar = s.s(BAR);
        let (l, r) = (full.left(), full.right() - bar);
        let kx = l + keys_w;
        let vel_h = vel_h.clamp(VEL_MIN, (full.height() * 0.6).max(VEL_MIN));
        let hbar = Rect::from_min_max(pos2(kx, full.top()), pos2(r, full.top() + bar));
        let ruler = Rect::from_min_max(pos2(kx, hbar.bottom()), pos2(r, hbar.bottom() + RULER_H));
        let split_top = (full.bottom() - vel_h - SPLIT_H).max(ruler.bottom() + 40.0);
        let grid = Rect::from_min_max(pos2(kx, ruler.bottom()), pos2(r, split_top));
        let split = Rect::from_min_max(pos2(l, split_top), pos2(full.right(), split_top + SPLIT_H));
        let vel = Rect::from_min_max(pos2(kx, split.bottom()), pos2(r, full.bottom()));
        Frame {
            corner: Rect::from_min_max(full.min, pos2(kx, ruler.bottom())),
            hbar,
            ruler,
            keys: Rect::from_min_max(pos2(l, grid.top()), pos2(kx, grid.bottom())),
            grid,
            vbar: Rect::from_min_max(pos2(r, ruler.top()), pos2(full.right(), grid.bottom())),
            vcorner: Rect::from_min_max(pos2(r, full.top()), pos2(full.right(), ruler.top())),
            split,
            vel,
            vel_label: Rect::from_min_max(pos2(l, vel.top()), pos2(kx, vel.bottom())),
            vel_corner: Rect::from_min_max(pos2(r, vel.top()), full.max),
        }
    }
}

impl Frame {
    /// r48:drum (ADR 0185) — the calm drum grid's regions: a 24-point head (the ruler, its
    /// scroll bar a hairline along its top), thin bars, the lanes to the window's edge.
    fn calm(full: Rect, keys_w: f32, vel_h: f32, s: &Style) -> Frame {
        let (l, r) = (full.left(), full.right() - s.s(calm::VBAR_W));
        let kx = l + keys_w;
        let vel_h = vel_h.clamp(VEL_MIN, (full.height() * 0.6).max(VEL_MIN));
        let head = full.top() + s.s(calm::HEAD_H);
        let bar = full.top() + s.s(calm::HBAR_H);
        let split_h = s.s(calm::SPLIT_H);
        let split_top = (full.bottom() - vel_h - split_h).max(head + 40.0);
        let grid = Rect::from_min_max(pos2(kx, head), pos2(r, split_top));
        let split = Rect::from_min_max(pos2(l, split_top), pos2(full.right(), split_top + split_h));
        let vel = Rect::from_min_max(pos2(kx, split.bottom()), full.max);
        Frame {
            corner: Rect::from_min_max(full.min, pos2(kx, head)),
            hbar: Rect::from_min_max(pos2(kx, full.top()), pos2(r, bar)),
            ruler: Rect::from_min_max(pos2(kx, bar), pos2(r, head)),
            keys: Rect::from_min_max(pos2(l, head), pos2(kx, split_top)),
            grid,
            vbar: Rect::from_min_max(pos2(r, head), pos2(full.right(), split_top)),
            vcorner: Rect::from_min_max(pos2(r, full.top()), pos2(full.right(), head)),
            split,
            vel,
            vel_label: Rect::from_min_max(pos2(l, vel.top()), pos2(kx, vel.bottom())),
            vel_corner: Rect::from_min_max(pos2(full.right(), vel.top()), full.max),
        }
    }
}

/// A press of any button inside the editor's area hands it the edit focus. The rack and
/// the piano roll edit the same notes, so both claim [`crate::app::EditFocus::PianoRoll`]; the
/// arrangement and the mixer say so themselves.
pub fn claim_focus(app: &mut CantusApp, ui: &egui::Ui) {
    if ui.input(|i| i.pointer.any_pressed()) && ui.rect_contains_pointer(ui.max_rect()) {
        app.focus_piano_roll();
    }
}

/// The clip being edited, borrowed from the project.
fn clip_of(app: &CantusApp, track: TrackId, clip: ClipId) -> Option<&Clip> {
    app.project().track(track)?.clip(clip)
}

pub fn show(app: &mut CantusApp, ui: &mut egui::Ui) {
    let s = Style::current();
    // Before the early returns, so an empty or audio clip's piano roll claims it too.
    claim_focus(app, ui);
    map::window(app, ui.ctx()); // r45:roll — a hosted instrument's technique map
    let Some((track_id, clip_id)) = app.selected_track.zip(app.selected_clip) else {
        empty(ui, "clip.none_selected", &s);
        return;
    };
    match clip_of(app, track_id, clip_id) {
        None => {
            app.selected_clip = None;
            return;
        }
        // An audio clip in its Warp mode (round 29, ADR 0061).
        Some(c) if c.audio.is_some() && app.warp.view.open => {
            super::warp::show(app, ui, track_id, clip_id);
            return;
        }
        // An audio clip: its notes in the pitch editor (round 28, ADR 0054); its fades,
        // gain and file stay in the inspector (ADR 0025 §1).
        Some(c) if c.audio.is_some() => {
            super::pitch::show(app, ui, track_id, clip_id);
            return;
        }
        // An automation clip: its curve in the large editor (ADR 0027).
        Some(c) if c.automation.is_some() => {
            super::auto_editor::show(app, ui, track_id, clip_id);
            return;
        }
        Some(_) => {}
    }
    // r45:roll — the track's playing profile and the held key (ADR 0170).
    let prof = tech::profile(app, track_id);
    app.piano_roll.held = tech::held(ui.ctx(), &prof);
    // r48:drum (ADR 0185) — the calm drum grid's own toolbar; its rows start at its foot.
    let foot = if calm::on_track(app, track_id) {
        Some(drum_bar::toolbar(app, ui, track_id, clip_id))
    } else {
        toolbar(app, ui, track_id, clip_id);
        None
    };

    // The vertical axis comes from the *instrument*, once per frame, before anything is
    // laid out: it decides how wide the key strip has to be as well as what is in it.
    // Built once per edit, not once per frame: a kit's axis names every pad.
    let key = (app.bus.revision(), track_id, clip_id, crate::i18n::locale());
    // fix-ui (review B-H1): while a button is held (a Delete or Paint stroke, a drag) the
    // rows stay where they were, so no row moves under the pointer when a stroke empties
    // one; the axis catches up when the button is let go. Only while every note of the
    // clip still has a row in it.
    let held = ui.input(|i| i.pointer.any_down());
    let axis = match app.piano_roll.axis.take() {
        Some((k, a)) if k == key => (k, a),
        Some((k, a))
            if held
                && (k.1, k.2, k.3) == (key.1, key.2, key.3)
                && clip_of(app, track_id, clip_id)
                    .is_some_and(|c| c.notes.iter().all(|n| a.lane_of(n.pitch).is_some())) =>
        {
            (k, a)
        }
        _ => (key, axis_for(app, track_id, clip_id)),
    };
    let (key, axis) = axis;
    // r39:el-views — the keyboard's depth follows its rows (56 at 8, 72 at 12, 88 at 18).
    let calm_on = calm::on(app, &axis); // r48:drum
    app.piano_roll.calm = calm_on;
    app.piano_roll.lanes.calm = calm_on;
    let lined = tech::lined(&app.settings.roll) && !calm_on; // r51:w-editors
    app.piano_roll.lanes.lined = lined;
    let keys_w = s.s(if calm_on {
        calm::keys_width(ui.ctx(), &axis, &s) // r48:drum
    } else if axis.pads() {
        pad_keys_width(ui.ctx(), &axis, &s)
    } else if axis.is_chromatic() {
        keys::width_for(app.piano_roll.key_height).max(keys::NARROWEST * s.t.text_scale)
    } else {
        KEYS_W
    });
    // r47:drummer (ADR 0183 §7) — a kit's feel column, between its keys and the grid.
    let feel_w = if calm_on {
        s.s(calm::FEEL_W) // r48:drum
    } else {
        crate::views::drum_grid_feel::width(&axis, &s)
    };
    app.piano_roll.lanes.kit = axis.pads(); // r47:drummer: CC 4 is the hi-hat's openness
    let keys_w = keys_w + feel_w; // r47:drummer

    // The staff under the piano roll when it is open (round 32, ADR 0075).
    let mut full = ui.available_rect_before_wrap();
    if let (true, Some(y)) = (calm_on, foot) {
        full.min.y = y; // r48:drum: no gap under the calm grid's toolbar
    }
    let full = super::score_view::carve(app, ui, track_id, clip_id, full);
    if full.height() < 120.0 || full.width() < keys_w + 80.0 {
        return;
    }
    // r47:drummer — `mut`: the feel column out of the keys' right, its header out of the
    // corner's.
    let mut f = if calm_on {
        Frame::calm(full, keys_w, app.piano_roll.vel_h, &s) // r48:drum
    } else {
        Frame::of(full, keys_w, app.piano_roll.vel_h, &s)
    };
    let feel_col = Rect::from_min_max(pos2(f.keys.right() - feel_w, f.keys.top()), f.keys.max);
    let feel_head = Rect::from_min_max(
        pos2(f.corner.right() - feel_w, f.corner.top()),
        f.corner.max,
    );
    f.keys.max.x -= feel_w; // r47:drummer
    f.corner.max.x -= feel_w; // r47:drummer

    // The lanes under the grid (ADR 0068): velocity, the release, the clip's own lanes.
    app.piano_roll.lanes.plays = cantus_core::note_step::StepProp::ALL.map(|p| {
        let track = app.project().track(track_id);
        track.is_some_and(|t| p.plays_on(app.project(), t)) // r48:motor
    });
    let lane_rows = clip_of(app, track_id, clip_id)
        .map(|c| lanes::rows(&app.piano_roll.lanes, c))
        .unwrap_or_default();
    let (rows, max_scroll) = lanes::layout(
        f.vel,
        f.vel_label,
        &lane_rows,
        app.piano_roll.lanes.scroll,
        &s,
    );
    app.piano_roll.last_grid = (f.grid.width(), f.grid.height());
    app.piano_roll.grid_rect = f.grid;
    app.piano_roll.shown_pass = crate::windows::pass_nr(ui.ctx()); // fix-ui (review B-L1)
                                                                   // A clip opened from the arrangement (round 27, ADR 0051): fitted to this grid before
                                                                   // it is drawn, so the first frame shows it.
    if app.piano_roll.fit_pending == Some((track_id, clip_id)) {
        app.piano_roll.fit_pending = None;
        fit_now(app, &axis, track_id, clip_id);
    }

    let resp = ui.allocate_rect(f.grid, Sense::click_and_drag());
    let row_resps: Vec<egui::Response> = rows
        .iter()
        .map(|r| ui.allocate_rect(r.body, Sense::click_and_drag()))
        .collect();
    let ruler_resp = ui.allocate_rect(f.ruler, Sense::click());
    let keys_resp = ui.allocate_rect(f.keys, Sense::click_and_drag());
    navigate(app, ui, &f, &axis);
    split(app, ui, &f, &s);

    // A kit's rows grow to fill the grid. Seven pads at keyboard height are a strip along
    // the top of an empty canvas; seven pads at a sixth of the height each are a drum
    // editor. The stored `key_height` stays the keyboard's zoom, untouched.
    let max_top = axis.len() as f32;
    let tempo_bpm = app.project().tempo_bpm; // r47:drummer
    let tech_look = app.settings.roll.drum_tech_look; // r47:drummer
                                                      // r48:kits — the rows' M and S.
    let silent = app.project().track(track_id).map_or(0, |t| {
        use cantus_core::drumfeel as df;
        df::silent_keys(t, df::feel_of(app.project(), track_id))
    });
    let v = &mut app.piano_roll;
    if v.top_lane > max_top || v.top_lane < 1.0 {
        v.top_lane = max_top;
    }
    let key_h = row_height(&axis, f.grid, v.key_height, calm_on.then(|| s.s(calm::ROW)));
    if axis.pads() && key_h * axis.len() as f32 <= f.grid.height() + 0.5 {
        // Everything fits: pin the top row to the top so nothing scrolls off.
        v.top_lane = max_top;
    }
    let geo = Geo {
        grid: f.grid,
        px_per_beat: v.px_per_beat,
        scroll_beats: v.scroll_beats,
        key_h,
        top_lane: v.top_lane,
        axis: &axis,
        px_per_ms: v.px_per_beat * (tempo_bpm / 60_000.0) as f32, // r47:drummer
        tech_look,                                                // r47:drummer
        calm: calm_on,                                            // r48:drum
        stem: if calm_on {
            calm::notes::stem_dx(v.px_per_beat, &s) // r48:drum
        } else {
            0.0
        },
        silent,                                     // r48:kits
        all_names: app.settings.roll.key_names_all, // r51:w-editors
        lined,                                      // r51:w-editors
    };
    // r47:drummer — the kit's rows on screen, for the feel column.
    let feel_rows = if feel_w > 0.0 {
        geo.lane_bands(feel_col.left(), feel_col.right())
    } else {
        Vec::new()
    };
    let selected = std::mem::take(&mut app.selected_notes);
    app.piano_roll.sel.update(&selected);
    app.selected_notes = selected;

    // ---- paint: everything read, nothing edited ---------------------------------------
    // r39:el-views — the row under the pointer, on the keyboard or in the grid: its key
    // and its row are lit.
    let hover_key = keys_resp
        .hover_pos()
        .map(|p| key_at(&geo, f.keys, p))
        .or_else(|| resp.hover_pos().map(|p| geo.lane_at(p.y)));
    let mut ghost_names = std::mem::take(&mut app.piano_roll.ghost_names);
    // r48:drum — what the calm rows draw with, and the pointer over their headers' keys.
    let calm_view = calm_on.then(|| calm::Calm::of(app, &axis, track_id, &s));
    let at = ui.input(|i| i.pointer.hover_pos());
    let hits = {
        let a: &CantusApp = app;
        let v = &a.piano_roll;
        let clip = clip_of(a, track_id, clip_id).expect("checked above");
        let track_color = a
            .project()
            .track(track_id)
            .map(|t| theme::track_color(t.color))
            .unwrap_or(s.t.brand);
        let ph = clip
            .content_shown_at(a.engine.position())
            .unwrap_or_else(|| clip.content_of(a.engine.position()));
        let ph_x = geo.x(ticks_to_beats(ph));
        let grid_p = ui.painter().with_clip_rect(f.grid);
        let drawn = kit::with_brush(&grid_p, |b| {
            match &calm_view {
                Some(c) => calm::grid(b, a, &geo, clip, v.grid, c, hover_key, &s), // r48:drum
                None => paint::grid(b, a, &geo, clip, v.grid, hover_key, &s),
            }
            scale::rows(b, a, &geo, &s); // r31 midi: the key's rows lit
            if v.ghosts {
                ghosts::paint(b, a, &geo, track_id, clip_id, &mut ghost_names, &s);
            } else {
                ghost_names.clear();
            }
            let over = resp
                .hover_pos()
                .and_then(|p| geo.hit(&clip.notes, p))
                .map(|h| h.0);
            let drawn = match &calm_view {
                // r48:drum
                Some(c) => {
                    let pass = calm::notes::Pass {
                        sel: &v.sel,
                        selected: &a.selected_notes,
                        hover: over,
                        track: track_color,
                    };
                    calm::notes::notes(b, &geo, clip, c, &pass, &s)
                }
                None => paint::notes(
                    b,
                    &geo,
                    clip,
                    &v.sel,
                    &a.selected_notes,
                    track_color,
                    over,
                    &s,
                ),
            };
            // Their per-note expression on them (ADR 0080).
            expr::paint_on_notes(b, &geo, clip, v.lanes.on_notes, &s);
            paint::recording(b, a, &geo, clip, &s);
            if let Some((p0, p1)) = v.marquee {
                let r = Rect::from_two_pos(p0, p1);
                b.rect(
                    r,
                    kit::Fill::Solid(kit::color::with_alpha(s.t.selection, 0.15)),
                );
                b.rrect_stroke(r, 0.0, b.px(), s.t.selection);
            }
            tech::paint_strum_line(b, v, &s); // fix-ui (review B-M4)
            if let Some(x) = v.slice_x {
                b.vline(x, f.grid.top(), f.grid.bottom(), 1.5 * s.k, s.t.danger);
            }
            if ph_x >= f.grid.left() && ph_x <= f.grid.right() {
                // r51:w-editors — the board's playhead in the accent, as the arrangement's.
                let c = if geo.lined {
                    s.t.highlight
                } else {
                    s.t.playhead
                };
                b.vline(ph_x, f.grid.top(), f.grid.bottom(), 1.5 * s.k, c);
            }
            drawn
        });
        let mut named = 0;
        kit::with_brush(&ui.painter().with_clip_rect(f.keys), |b| {
            let light = keys::KeyLight {
                hover: hover_key,
                heard: a.auditioned(track_id),
                sounding: if a.engine.is_playing() {
                    sounding(clip, ph) & !silent // r48:kits
                } else {
                    0
                },
                hue: track_color,
            };
            match &calm_view {
                // r48:drum
                Some(c) => {
                    let heard = calm::rows::heard(&axis, a.project(), track_id);
                    let h = calm::Headers {
                        hover: hover_key,
                        pointer: at,
                        heard: &heard,
                    };
                    calm::headers(b, &geo, f.keys, c, &h, &s);
                }
                None => {
                    // r51:w-editors — how many keys it named (published for the tests).
                    named = paint::keys(b, &geo, f.keys, &light, &s);
                }
            }
            scale::keys(b, a, &geo, f.keys, &s); // r31 midi: the key on the keyboard
                                                 // fix-ui (review B-M4): the live zone's keys, greyed.
            tech::paint_hidden(b, &geo, f.keys, &tech::hidden_keys(a, track_id), &s);
        });
        kit::with_brush(&ui.painter().with_clip_rect(f.ruler), |b| {
            if calm_on {
                calm::ruler(b, a, &geo, f.ruler, clip, Some(ph_x), &s) // r48:drum
            } else {
                paint::ruler(b, a, &geo, f.ruler, clip, Some(ph_x), &s)
            }
        });
        // The lanes, each in its own row (ADR 0068), the playhead through them.
        for rr in &rows {
            kit::with_brush(&ui.painter().with_clip_rect(rr.body), |b| {
                let field = match rr.row {
                    LaneRow::Velocity => Some(paint::NoteField::Velocity),
                    LaneRow::Release => Some(paint::NoteField::Release),
                    LaneRow::Ctl(_) | LaneRow::Expr(_) | LaneRow::Art | LaneRow::Step(_) => None,
                };
                match (field, rr.row) {
                    // r48:drum — the chosen row's notes, in its colour.
                    (Some(field), _) if calm_view.is_some() => {
                        if let Some(c) = &calm_view {
                            let rel = field == paint::NoteField::Release;
                            let ids = &a.selected_notes;
                            calm::notes::velocity(b, &geo, rr.body, clip, c, &v.sel, ids, rel, &s);
                        }
                    }
                    (Some(field), _) => paint::velocity(
                        b,
                        a,
                        &geo,
                        rr.body,
                        clip,
                        &v.sel,
                        &a.selected_notes,
                        track_color,
                        v.grid,
                        field,
                        &s,
                    ),
                    (None, LaneRow::Art) => art::paint(
                        b,
                        &geo,
                        rr.body,
                        clip,
                        &v.sel,
                        &a.selected_notes,
                        track_color,
                        &s,
                    ), // r42:strings-rec
                    (None, LaneRow::Step(p)) => step::paint(
                        b,
                        a,
                        &geo,
                        rr.body,
                        clip,
                        p,
                        (&v.sel, &a.selected_notes),
                        track_color,
                        v.grid,
                        calm_view.as_ref(),
                        &s,
                    ), // r48:motor
                    (None, LaneRow::Expr(k)) => {
                        expr::paint(b, a, &geo, rr.body, clip, k, track_color, v.grid, &s)
                    }
                    (None, LaneRow::Ctl(k)) => {
                        if let Some(l) = clip.lanes.iter().find(|l| l.kind == k) {
                            // r48:drum
                            let ink = calm_view.as_ref().map_or(track_color, |c| {
                                calm::notes::curve_ink(&geo, c, lanes::is_hat(k), track_color)
                            });
                            lanes::paint_ctl(
                                b,
                                a,
                                &geo,
                                rr.body,
                                clip,
                                l,
                                v.lanes.selected(k),
                                track_id,
                                ink,
                                v.grid,
                                &s,
                            );
                        }
                    }
                    _ => {}
                }
                if calm_on && rr.body.top() > f.vel.top() + 1.0 {
                    calm::notes::seam(b, rr.body, &s); // r48:drum
                }
                if ph_x >= rr.body.left() && ph_x <= rr.body.right() {
                    let c = if geo.lined {
                        s.t.highlight
                    } else {
                        s.t.playhead
                    };
                    b.vline(ph_x, rr.body.top(), rr.body.bottom(), s.k, c); // r51:w-editors
                }
                let (kit, calm) = (v.lanes.kit, v.lanes.calm); // r48:drum
                                                               // r51:w-editors — the board's velocity lane has its name in the head.
                if !(lined && rr.row == LaneRow::Velocity) {
                    lanes::paint_name(b, rr.row, rr.body, kit, calm, &s); // r47:drummer
                }
            });
        }
        let pointer = resp.hover_pos();
        let press = ui.input(|i| i.pointer.press_origin());
        let in_notes_lane = |p: &Pos2| {
            rows.iter().any(|r| {
                matches!(r.row, LaneRow::Velocity | LaneRow::Release) // r42:strings-rec
                    && r.body.contains(*p)
            })
        };
        Hits {
            drawn,
            named,
            hover: pointer.and_then(|p| geo.hit(&clip.notes, p)),
            press: press.and_then(|p| geo.hit(&clip.notes, p)),
            vel_press: press.filter(in_notes_lane).and_then(|p| {
                let chosen = calm_view.as_ref().and_then(|c| c.chosen); // r48:drum
                clip.notes
                    .iter()
                    .rev()
                    .filter(|n| {
                        let picked = v.sel.contains(&a.selected_notes, n.id);
                        calm::notes::in_lane(&geo, chosen, n, picked) // r48:drum
                    })
                    .find(|n| (geo.x(ticks_to_beats(n.start)) + geo.stem - p.x).abs() < 5.0)
                    .map(|n| n.id)
            }),
            to_timeline: clip.start - clip.offset,
        }
    };
    app.piano_roll_notes_drawn = hits.drawn;
    app.piano_roll.keys_named = hits.named; // r51:w-editors
    app.piano_roll.ghost_names = ghost_names;
    chrome_parts(app, ui, &f, &hits, axis.len(), &s);
    rows_field(app, ui, &f, &s);
    kit::with_brush(&ui.painter().with_clip_rect(f.vel_label), |b| {
        match &calm_view {
            // r48:drum
            Some(c) => {
                let row = c.chosen.map(|l| axis.name_ref(l));
                calm::notes::cells(b, &app.piano_roll.lanes, &rows, row, &s)
            }
            None => lanes::paint_cells(b, &app.piano_roll.lanes, &rows, &s),
        }
        // r51:w-editors — the velocity's scale beside its lane.
        if lined {
            for rr in rows.iter().filter(|r| r.row == LaneRow::Velocity) {
                paint::velocity_scale(b, rr.cell, rr.body, &s);
            }
        }
    });

    // ---- act ------------------------------------------------------------------------
    for (rr, r) in rows.iter().zip(&row_resps) {
        match rr.row {
            LaneRow::Velocity | LaneRow::Release => {
                let field = if rr.row == LaneRow::Velocity {
                    paint::NoteField::Velocity
                } else {
                    paint::NoteField::Release
                };
                // The calm grid's stems begin under the lane's caption.
                let top = if calm_on {
                    calm::notes::stems_top(rr.body, &s)
                } else {
                    rr.body.top() + 8.0
                };
                let span = (rr.body, top);
                velocity_input(app, ui, &geo, span, r, &hits, track_id, clip_id, field);
            }
            LaneRow::Ctl(k) => lanes::ctl_input(app, ui, &geo, rr.body, r, k, track_id, clip_id),
            LaneRow::Expr(k) => expr::input(app, ui, &geo, rr.body, r, k, track_id, clip_id),
            LaneRow::Art => art::input(app, ui, &geo, r, track_id, clip_id), // r42:strings-rec
            LaneRow::Step(p) => step::input(app, ui, &geo, rr.body, r, p, track_id, clip_id), // r48:motor
        }
    }
    lanes::cell_input(app, ui, &rows, max_scroll, f.vel_label, track_id, clip_id);
    if feel_w > 0.0 {
        // r47:drummer (ADR 0183 §7) — each row's swing and humanise, and its card.
        let open = crate::views::drum_grid_feel::take_open(ui.ctx());
        let hover = ui.input(|i| i.pointer.hover_pos());
        kit::with_brush(
            &ui.painter().with_clip_rect(feel_col.union(feel_head)),
            |b| {
                let feel = cantus_core::drumfeel::feel_of(app.project(), track_id);
                match &calm_view {
                    // r48:drum
                    Some(c) => calm::feel(
                        b, feel_col, feel_head, feel, &axis, &feel_rows, c.chosen, hover, open, &s,
                    ),
                    None => crate::views::drum_grid_feel::paint(
                        b, feel_col, feel_head, feel, &axis, &feel_rows, hover, open, &s,
                    ),
                }
            },
        );
        crate::views::drum_grid_feel::input(app, ui, &axis, feel_col, &feel_rows, track_id);
    }
    if calm_on {
        calm::rows::keys_input(app, ui, &geo, f.keys, track_id); // r48:drum: M and S
    }
    if keys_resp.clicked() {
        if let Some(pos) = keys_resp.interact_pointer_pos() {
            let lane = key_at(&geo, f.keys, pos);
            // r46:drum-song — a piece's key folds or unfolds it (a folded key's fold mark;
            // a head anywhere); elsewhere the key plays its row.
            if !crate::views::drum_grid_paint::key_click(
                app, geo.axis, lane, f.keys, pos, &s, track_id,
            ) {
                app.audition(track_id, geo.axis.pitch(lane));
                if calm_on {
                    calm::rows::choose(app, geo.axis, lane, track_id); // r48:drum
                }
            }
        }
    }
    if keys_resp.hovered() && calm_on {
        // r48:drum
        hint::set_text(ui.ctx(), chrome::word("drum_look.row_tip"), "", Caps::NONE);
    } else if keys_resp.hovered() {
        hint::set_text(ui.ctx(), chrome::word("pianoroll.keys_tip"), "", Caps::NONE);
    }
    // r48:drum — a note clicked, drawn or dragged chooses its row: the lanes under the grid
    // show what is being edited.
    if calm_on {
        let tool = app.piano_roll.tool;
        let edits = matches!(tool, Tool::Draw | Tool::Paint | Tool::Select);
        let on = (resp.clicked() && (tool != Tool::Select || hits.hover.is_some()))
            || (resp.drag_started_by(PointerButton::Primary)
                && (tool == Tool::Paint || hits.press.is_some()));
        if let (true, true, Some(p)) = (edits, on, resp.interact_pointer_pos()) {
            calm::rows::choose(app, geo.axis, geo.lane_at(p.y), track_id);
        }
    }
    // fix-ui (review B-M4): an armed strum line takes the grid's drag.
    if !tech::strum_line_input(app, ui, &geo, &resp, track_id, clip_id) {
        interact(app, ui, &geo, &resp, &ruler_resp, &hits, track_id, clip_id);
    }
    art::grid_menu(app, ui, &geo, &resp, track_id, clip_id); // r42:strings-rec — the note's menu

    // Cursor.
    if resp.hover_pos().is_some() {
        let dragging = app.piano_roll.drag.as_ref().map(|d| d.kind);
        let icon = match (app.piano_roll.tool, hits.hover, dragging) {
            (_, _, Some(DragKind::Resize)) => egui::CursorIcon::ResizeHorizontal,
            (_, _, Some(DragKind::Move)) => egui::CursorIcon::Grabbing,
            (Tool::Draw | Tool::Select, Some((_, true)), None) => {
                egui::CursorIcon::ResizeHorizontal
            }
            (Tool::Draw | Tool::Select, Some(_), None) => egui::CursorIcon::Grab,
            (Tool::Delete, _, _) => egui::CursorIcon::NotAllowed,
            (Tool::Slice, _, _) => egui::CursorIcon::VerticalText,
            (Tool::Paint, _, _) | (Tool::Draw, None, _) => egui::CursorIcon::Crosshair,
            (Tool::Playback, _, _) | (Tool::Mute, _, _) => egui::CursorIcon::PointingHand,
            _ => egui::CursorIcon::Default,
        };
        ui.ctx().set_cursor_icon(icon);
        // The tool's essentials (final review: the whole Draw list was cut at a laptop's
        // width); the whole is the idle hint and the hint panel's tooltip.
        hint::set_text(
            ui.ctx(),
            chrome::word(app.piano_roll.tool.short_hint_key()),
            "",
            Caps::NONE,
        );
    }
    app.piano_roll.last_key_h = key_h;
    app.piano_roll.axis = Some((key, axis));
}

/// fix-ui (review D1) — a kit's row header as wide as its longest name needs (ADR 0175: no
/// cut words), from [`PAD_KEYS_W`] up to a third of a laptop's roll; points at 100 %.
pub fn pad_keys_width(ctx: &egui::Context, axis: &Axis, s: &Style) -> f32 {
    use crate::kit::text::{measure, Role, Text};
    let widest = (0..axis.len())
        .map(|l| {
            measure(
                ctx,
                &Text::new(axis.name_ref(l), Role::Label, s.t.text),
                s.tk(),
            )
            .x / s.k
                + crate::views::drum_grid_paint::extra_w(axis, l, s, ctx) // r46:drum-song
        })
        .fold(0.0f32, f32::max);
    // The name sits 6 points in from each side of the key.
    (widest + 14.0).clamp(PAD_KEYS_W, 260.0)
}

/// The rows a kit shows besides its own and its notes': the ones added by hand (*+ Row*),
/// and one muted or soloed — or nothing would say why it is silent. // r48:kits
pub(super) fn rows_added(app: &CantusApp, track: TrackId) -> Vec<Pitch> {
    let added = app.piano_roll.extra_rows.iter();
    let added = added.filter(|(t, _)| *t == track).map(|(_, p)| *p);
    let feel = cantus_core::drumfeel::feel_of(app.project(), track);
    let rows = feel.into_iter().flat_map(|f| &f.rows);
    added
        .chain(rows.filter(|r| r.mute || r.solo).map(|r| r.key))
        .collect()
}

/// fix-ui (review B-H1): the axis the roll lays out for a clip — the drum grid's rows (with
/// the rows the user added) or the instrument's, folded to the key when asked. The screen,
/// the arrow keys' transpose and the fit on open all ask this one function.
pub fn axis_for(app: &CantusApp, track: TrackId, clip: ClipId) -> Axis {
    match (app.project().track(track), clip_of(app, track, clip)) {
        (Some(t), Some(c)) => {
            let extra = rows_added(app, track);
            // r46:drum-song — a kit's strokes grouped under their piece (ADR 0179).
            if let Some(a) = crate::views::drum_grid_groups::axis(t, c, &extra, &app.settings.roll)
            {
                return a;
            }
            // r31 midi: folded to the key when asked.
            scale::fold(app, Axis::build_for(t, c, &extra), c) // r45:roll-views
        }
        _ => Axis::default(),
    }
}

/// The pitches of the clip's notes under content tick `at`, as a 128-bit set.
fn sounding(clip: &cantus_core::Clip, at: Ticks) -> u128 {
    let from = clip
        .notes
        .partition_point(|n| n.start < at - Ticks::beats(32));
    let to = clip.notes.partition_point(|n| n.start <= at);
    let mut set = 0u128;
    for n in &clip.notes[from..to.max(from)] {
        if !n.muted && n.end() > at && n.pitch < 128 {
            set |= 1u128 << n.pitch;
        }
    }
    set
}

/// What the painting pass found, for the input pass.
struct Hits {
    drawn: usize,
    /// r51:w-editors — the keys the keyboard named.
    named: usize,
    /// The note under the pointer now, and whether it is on the resize grip.
    hover: Option<(NoteId, bool)>,
    /// The note under the pointer when the button went down.
    press: Option<(NoteId, bool)>,
    /// The velocity stem nearest the press, in the lane.
    vel_press: Option<NoteId>,
    /// Content ticks to the arrangement's: the ruler counts the arrangement's bars.
    to_timeline: Ticks,
}

/// An empty view's one line, in a box of its own.
fn empty(ui: &mut egui::Ui, key: &str, s: &Style) {
    let r = ui.available_rect_before_wrap();
    kit::with_brush(ui.painter(), |b| {
        b.register(r, "empty", &[kit::Tok::Panel, kit::Tok::TextDim], &[]);
        b.rect(b.snap_rect(r), kit::Fill::Solid(s.t.panel));
        let tx = kit::text::Text::key(key, kit::text::Role::Title, s.t.text_dim)
            .policy(kit::text::Policy::Elide(kit::text::Elide::End));
        let _ = kit::text::paint(b, r.shrink(16.0), &tx, s.tk());
    });
}

/// How tall a row is: the keyboard's zoom, or for a kit, what fills the grid.
///
/// r48:drum — `calm`: the calm rows' tallest (ADR 0185), where the grid is drawn so.
fn row_height(axis: &Axis, grid: Rect, key_height: f32, calm: Option<f32>) -> f32 {
    if axis.pads() {
        let fit = grid.height() / axis.len().max(1) as f32;
        let most = calm.unwrap_or(PAD_ROW_MAX);
        fit.clamp(key_height.min(most), most)
    } else {
        key_height
    }
}

/// The row a point on the keyboard plays: on a black key's row, the white key beside it
/// when the point is past the black key's end, as on a piano.
fn key_at(geo: &Geo<'_>, keys: Rect, p: Pos2) -> usize {
    let lane = geo.lane_at(p.y);
    if geo.axis.pads() || p.x < keys.left() + keys.width() * 0.60 {
        return lane;
    }
    let pitch = geo.axis.pitch(lane);
    if !is_black(pitch) {
        return lane;
    }
    // Upper half of the black row belongs to the white key above, lower half below.
    let mid = geo.y(lane as f32 + 0.5);
    let up = p.y < mid;
    let target = if up { lane + 1 } else { lane.saturating_sub(1) };
    target.min(geo.axis.len() - 1)
}

/// The wheel, the middle button and the two bars.
fn navigate(app: &mut CantusApp, ui: &mut egui::Ui, f: &Frame, axis: &Axis) {
    let area = Rect::from_min_max(pos2(f.keys.left(), f.ruler.top()), f.vel.max);
    let over = ui.rect_contains_pointer(area) && !ui.rect_contains_pointer(f.split);
    let pointer = ui.input(|i| i.pointer.hover_pos());
    let rows = axis.len() as f32;
    let calm = app.piano_roll.calm.then(|| Style::current().s(calm::ROW)); // r48:drum
    let key_h = row_height(axis, f.grid, app.piano_roll.key_height, calm);
    if over {
        let w = chrome::wheel(ui);
        let v = &mut app.piano_roll;
        if w.zoom_x != 1.0 {
            let at_x = pointer
                .map(|p| p.x.max(f.grid.left()))
                .unwrap_or(f.grid.left());
            let anchor = (at_x - f.grid.left()) / v.px_per_beat + v.scroll_beats;
            v.px_per_beat = (v.px_per_beat * w.zoom_x).clamp(MIN_PX_PER_BEAT, MAX_PX_PER_BEAT);
            v.scroll_beats = (anchor - (at_x - f.grid.left()) / v.px_per_beat).max(0.0);
        }
        if w.zoom_y != 1.0 && !axis.pads() {
            // Keep the row under the pointer under it.
            let at_y = pointer.map(|p| p.y).unwrap_or(f.grid.center().y) - f.grid.top();
            let lane_at = v.top_lane - at_y / v.key_height;
            v.key_height = (v.key_height * w.zoom_y).clamp(KEY_MIN, KEY_MAX);
            v.top_lane = (lane_at + at_y / v.key_height).clamp(1.0, rows);
        }
        // Alt+wheel over a note is velocity, handled with the notes.
        if !w.alt && w.scroll != egui::Vec2::ZERO {
            // Shift+wheel arrives as `x`: there is nothing to ask about Shift.
            v.scroll_beats = (v.scroll_beats - w.scroll.x / v.px_per_beat).max(0.0);
            v.top_lane = (v.top_lane + w.scroll.y / key_h).clamp(1.0, rows);
        }
    }
    let (middle, origin, delta) = ui.input(|i| {
        (
            i.pointer.middle_down(),
            i.pointer.press_origin(),
            i.pointer.delta(),
        )
    });
    if middle && origin.is_some_and(|o| area.contains(o)) && delta != egui::Vec2::ZERO {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        let v = &mut app.piano_roll;
        v.scroll_beats = (v.scroll_beats - delta.x / v.px_per_beat).max(0.0);
        v.top_lane = (v.top_lane + delta.y / key_h).clamp(1.0, rows);
    }

    // The bars.
    let total = content_beats(app)
        .max(app.piano_roll.scroll_beats + f.grid.width() / app.piano_roll.px_per_beat);
    let v = &mut app.piano_roll;
    let span = Span::new(v.scroll_beats, f.grid.width() / v.px_per_beat, total);
    let zoom = Some((
        f.grid.width() / MAX_PX_PER_BEAT,
        f.grid.width() / MIN_PX_PER_BEAT,
    ));
    if let Some(n) = chrome::bar(
        ui,
        f.hbar,
        ui.id().with("pr-hbar"),
        span,
        zoom,
        "views.nav.hbar",
    ) {
        v.scroll_beats = n.start.max(0.0);
        v.px_per_beat = (f.grid.width() / n.len).clamp(MIN_PX_PER_BEAT, MAX_PX_PER_BEAT);
    }
    // Rows count from the top here: the bar's start is the top row's distance from the
    // highest one.
    let shown = (f.grid.height() / key_h).min(rows);
    let span = Span::new((rows - v.top_lane).max(0.0), shown, rows);
    let zoom = (!axis.pads()).then(|| (f.grid.height() / KEY_MAX, f.grid.height() / KEY_MIN));
    if let Some(n) = chrome::bar(
        ui,
        f.vbar,
        ui.id().with("pr-vbar"),
        span,
        zoom,
        "views.nav.vbar",
    ) {
        if !axis.pads() {
            v.key_height = (f.grid.height() / n.len).clamp(KEY_MIN, KEY_MAX);
        }
        v.top_lane = (rows - n.start).clamp(1.0, rows);
    }
}

/// How far the piano roll can scroll: the clip's content, and four bars past it.
fn content_beats(app: &CantusApp) -> f32 {
    let clip = app
        .selected_track
        .zip(app.selected_clip)
        .and_then(|(t, c)| clip_of(app, t, c));
    // The bar where the clip's content starts, through the metre changes (ADR 0060).
    let bar = ticks_to_beats(
        clip.map_or(app.project().time_signature.ticks_per_bar(), |c| {
            crate::views::bars::bar_len(app.project(), c.start - c.offset)
        }),
    );
    let end = clip
        .map(|c| {
            let notes = c.notes.last().map(|n| n.end()).unwrap_or(Ticks::ZERO);
            ticks_to_beats(c.content_start() + c.length).max(ticks_to_beats(notes))
        })
        .unwrap_or(0.0);
    end + 4.0 * bar
}

/// The splitter over the velocity lane: drag to resize it, right-click to reset,
/// double-click to toggle its last two heights (FL's event-lane handle).
fn split(app: &mut CantusApp, ui: &mut egui::Ui, f: &Frame, s: &Style) {
    let id = ui.id().with("pr-vel-split");
    let calm = app.piano_roll.calm; // r48:drum: a thin seam, as easy to take hold of
    let area = f.split.expand2(vec2(0.0, if calm { 3.0 } else { 0.0 }));
    let resp = ui.interact(area, id, Sense::click_and_drag());
    let v = &mut app.piano_roll;
    if resp.dragged_by(PointerButton::Primary) {
        v.vel_h = (v.vel_h - resp.drag_delta().y).clamp(VEL_MIN, VEL_MAX);
    }
    if resp.secondary_clicked() {
        v.vel_h = VEL_H;
    }
    if resp.double_clicked() {
        let last = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(VEL_MIN);
        ui.data_mut(|d| d.insert_temp(id, v.vel_h));
        v.vel_h = last;
    }
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        hint::set_text(
            ui.ctx(),
            chrome::word("pianoroll.split_tip"),
            "",
            Caps::NONE,
        );
    }
    let st = kit::State::of(&resp, false);
    kit::with_brush(ui.painter(), |b| {
        if calm {
            calm::splitter(b, f.split, st.hovered || st.active, s); // r48:drum
            return;
        }
        b.register(f.split, "split_ground", &[kit::Tok::Panel], &[]);
        b.rect(b.snap_rect(f.split), kit::Fill::Solid(s.t.panel));
        kit::chrome::splitter(b, f.split, s, st);
    });
}

/// The small parts around the grid: FL's note-colour tab over the keyboard, the corners
/// beside the bars, and the cell naming what the lower lane edits.
fn chrome_parts(
    app: &CantusApp,
    ui: &egui::Ui,
    f: &Frame,
    hits: &Hits,
    rows: usize, // r48:drum
    s: &Style,
) {
    let _ = hits;
    if app.piano_roll.calm {
        // r48:drum (ADR 0185)
        kit::with_brush(ui.painter(), |b| {
            chrome::corner(b, f.vcorner, s);
            let hot = ui.rect_contains_pointer(calm::corner_cells(f.corner, s).0);
            calm::corner(b, f.corner, rows, hot, s);
        });
        return;
    }
    kit::with_brush(ui.painter(), |b| {
        chrome::corner(b, f.vcorner, s);
        chrome::corner(b, f.vel_corner, s);
        // r39:lo-arrange — des-views' corner over the keyboard: "Rows" and the rows' height
        // in a well (it was FL's note-colour tab, a slanted swatch that said nothing).
        let room = crate::views::room::Room::of(&s.t);
        b.register(f.corner, "rows_corner", &[kit::Tok::Toolbar], &[]);
        b.rect(b.snap_rect(f.corner), kit::Fill::Solid(room.surface));
        let (well, label) = rows_cells(f.corner, s);
        if well.width() > 4.0 {
            let st = if ui.rect_contains_pointer(well) {
                kit::State::HOVER
            } else {
                kit::State::REST
            };
            let n = app.piano_roll.key_height.round() as i64;
            let mut digits = super::clips_chrome::Digits::default();
            kit::well::readout(b, well, s, st, digits.fmt(n), true);
        }
        let t = kit::text::Text::key("pianoroll.rows", kit::text::Role::Label, room.ink3)
            .caps(false)
            .align(egui::Align2::RIGHT_CENTER);
        // r45:roll — the word whole or not at all: a narrow keyboard shows the number alone.
        if label.width() >= kit::text::measure(ui.ctx(), &t, s.tk()).x {
            let _ = kit::text::paint(b, label, &t, s.tk());
        }
    });
}

/// Where the corner's well and its word are: the well 30 × 18 at the right, the word
/// before it.
fn rows_cells(corner: Rect, s: &Style) -> (Rect, Rect) {
    let well = Rect::from_min_size(
        pos2(corner.right() - s.s(36.0), corner.center().y - s.s(9.0)),
        vec2(s.s(30.0), s.s(18.0)),
    );
    let label = Rect::from_min_max(
        pos2(corner.left() + s.s(4.0), corner.top()),
        pos2(well.left() - s.s(6.0), corner.bottom()),
    );
    (well, label)
}

/// The rows' well opens their heights (des-views: compact 8, default 12, tall 18);
/// Ctrl+Alt+wheel over the grid still zooms them freely.
fn rows_field(app: &mut CantusApp, ui: &mut egui::Ui, f: &Frame, s: &Style) {
    let (well, _) = if app.piano_roll.calm {
        calm::corner_cells(f.corner, s) // r48:drum
    } else {
        rows_cells(f.corner, s)
    };
    if well.width() <= 4.0 {
        return;
    }
    let resp = ui.interact(well, ui.id().with("pianoroll-rows"), Sense::click());
    if resp.hovered() {
        hint::set_text(ui.ctx(), chrome::word("pianoroll.rows_tip"), "", Caps::NONE);
    }
    egui::Popup::menu(&resp)
        .frame(egui::Frame::NONE)
        .show_fit(|ui| {
            use kit::menu::{Check, Item};
            const HEIGHTS: [(&str, f32); 3] = [
                ("pianoroll.rows_compact", 8.0),
                ("pianoroll.rows_default", 12.0),
                ("pianoroll.rows_tall", 18.0),
            ];
            let now = app.piano_roll.key_height.round();
            let items: Vec<Item<'_>> = HEIGHTS
                .iter()
                .map(|(k, h)| Item::Action {
                    label: kit::text::Src::Key(k),
                    check: Check::Radio(now == *h),
                    shortcut: None,
                    submenu: false,
                    enabled: true,
                })
                .collect();
            let (_, clicks) = kit::widgets::menu_list(ui, &items, 150.0);
            if let Some(i) = clicks.clicked {
                app.piano_roll.key_height = HEIGHTS[i].1;
                ui.close();
            }
        });
}

/// One entry of the "⋯" menu's view band.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum More {
    Snap,
    Ghosts,
    Tab,
    AllRows,
    GmNames,
    ExpressionMap,
    TechniqueMap,
    /// r46:clip-make — the selected notes as an audio clip, or a riser made of them.
    ClipFromNotes,
    RiserFromNotes,
    /// r51:w-editors — the keyboard's names: only each C, or every key (the owner's request).
    KeyNamesC,
    KeyNamesAll,
}

/// The "⋯" menu's view band for `track`: the keys the toolbar drops first on a short row,
/// each with its full name (and its state checked). What it offers depends on the track.
pub fn more_items(app: &CantusApp, track: TrackId) -> Vec<(More, String, Option<bool>)> {
    let Some(tr) = app.project().track(track) else {
        return Vec::new();
    };
    let hosted = matches!(tr.instrument, InstrumentSpec::External(_));
    let kit = super::drum_grid::is_kit(tr);
    let mut v = vec![
        (More::Snap, t("pianoroll.snap"), Some(app.piano_roll.snap)),
        (
            More::Ghosts,
            t("pianoroll.ghosts"),
            Some(app.piano_roll.ghosts),
        ),
    ];
    if super::tab_view::offered(app, track) {
        v.push((
            More::Tab,
            t("roll_views.tab_show"),
            Some(super::tab_view::is_open(app, track)),
        ));
    }
    if kit || hosted && !tr.score.drum_names.is_empty() {
        v.push((
            More::AllRows,
            t("roll_views.all_rows"),
            Some(tr.score.all_rows),
        ));
    }
    if hosted {
        v.push((
            More::GmNames,
            t("roll_views.gm_names"),
            Some(!tr.score.drum_names.is_empty()),
        ));
        v.push((More::ExpressionMap, t("roll_views.emap"), None));
        v.push((More::TechniqueMap, t("roll.map.open"), None));
    }
    // r46:clip-make — with notes selected: *Clip from selection* and *Make… riser*
    // (ADR 0180; the piano roll's right-click erases, so they live here).
    if !app.selected_notes.is_empty() {
        v.push((More::ClipFromNotes, t("clip_make.menu.clip"), None));
        v.push((More::RiserFromNotes, t("clip_make.menu.riser"), None));
    }
    // r51:w-editors — the keyboard's names, a pair of choices under their band (a keyboard,
    // not a kit's named rows).
    if !kit {
        let all = app.settings.roll.key_names_all;
        v.push((More::KeyNamesC, t("key_names.only_c"), Some(!all)));
        v.push((More::KeyNamesAll, t("key_names.all"), Some(all)));
    }
    v
}

/// Do an entry of the "⋯" menu's view band.
pub fn more(app: &mut CantusApp, track: TrackId, what: More) {
    match what {
        More::Snap => app.piano_roll.snap = !app.piano_roll.snap,
        More::Ghosts => app.piano_roll.ghosts = !app.piano_roll.ghosts,
        More::Tab => {
            let open = super::tab_view::is_open(app, track);
            super::tab_view::set_open(app, track, !open);
        }
        More::AllRows | More::GmNames => {
            if let Some(mut st) = app.project().track(track).map(|t| t.score.clone()) {
                if what == More::AllRows {
                    st.all_rows = !st.all_rows;
                } else {
                    st.drum_names = if st.drum_names.is_empty() {
                        super::drum_grid::gm_map()
                    } else {
                        Vec::new()
                    };
                }
                app.set_track_score(track, st);
            }
        }
        More::ExpressionMap => {
            app.import_expression_map(track);
        }
        More::TechniqueMap => map::open(app, track),
        More::KeyNamesC => tech::set_key_names(app, false), // r51:w-editors
        More::KeyNamesAll => tech::set_key_names(app, true), // r51:w-editors
        // r46:clip-make
        More::ClipFromNotes | More::RiserFromNotes => {
            if let Some(clip) = app.selected_clip {
                let then = if what == More::ClipFromNotes {
                    crate::bounce::Then::Clip
                } else {
                    crate::bounce::Then::Riser
                };
                let notes = app.selected_notes.clone();
                app.clip_from(track, crate::bounce::Pick::Notes(clip, notes, then));
            }
        }
    }
}

/// The band in the menu; `true` when an entry was taken.
fn overflow_menu(app: &mut CantusApp, ui: &mut egui::Ui, track: TrackId) -> bool {
    use kit::menu::{Check, Item};
    let entries = more_items(app, track);
    let mut items: Vec<Item<'_>> = vec![Item::Separator];
    // Which entry each row is (a band is none).
    let mut of: Vec<Option<usize>> = vec![None];
    for (i, (what, words, on)) in entries.iter().enumerate() {
        if *what == More::KeyNamesC {
            // r51:w-editors — «Key names on the keyboard», its two choices under it.
            items.push(Item::Band(Src::Key("key_names.band")));
            of.push(None);
        }
        of.push(Some(i));
        items.push(Item::Action {
            label: Src::Str(words),
            check: match on {
                Some(true) => Check::On,
                Some(false) => Check::Off,
                None => Check::None,
            },
            shortcut: None,
            submenu: false,
            enabled: true,
        });
    }
    let (_, clicks) = kit::widgets::menu_list(ui, &items, 220.0);
    let Some(i) = clicks.clicked.and_then(|i| of.get(i).copied().flatten()) else {
        return false;
    };
    let what = entries[i].0;
    more(app, track, what);
    true
}

/// A tool key's tooltip: its name and the shortcut bound right now.
fn tool_tip(app: &CantusApp, tool: Tool) -> String {
    let keys = app.keymap.display_for(tool.action());
    if keys.is_empty() {
        t(tool.label_key())
    } else {
        format!("{} ({keys})", t(tool.label_key()))
    }
}

/// The toolbar: FL's piano-roll row — ▸, the clip and its track, the tools as keys, the
/// grid and snap, quantize, zoom to the notes, and the count at the right end.
fn toolbar(app: &mut CantusApp, ui: &mut egui::Ui, track: TrackId, clip: ClipId) {
    use crate::keymap::Action;
    let id = ui.id().with("pianoroll-toolbar");
    let mut bar = Toolbar::new(ui).named(kit::glyph::Glyph::PianoRoll);
    // r39:lo-arrange — des-views' head: the panel's menu at the right end (dir-a's "…"),
    // then the selection readout before it.
    if let Some(r) = bar.menu_right(ui, id.with("menu"), || t("pianoroll.menu")) {
        egui::Popup::menu(&r).show_fit(|ui| {
            for (action, key) in [
                (Action::SelectAll, "menu.select_all"),
                (Action::InvertSelection, "action.invert-selection"), // r51:window
                (Action::Quantize, "menu.quantize"),
                (Action::TransposeOctaveUp, "action.transpose-octave-up"),
                (Action::TransposeOctaveDown, "action.transpose-octave-down"),
            ] {
                if super::arrangement::action_item(app, ui, action, key) {
                    ui.close();
                }
            }
            // fix-ui (ADR 0175): every key of the row's right half, whole, whatever the row
            // had room for — a short row drops a key, never cuts its word.
            if overflow_menu(app, ui, track) {
                ui.close();
            }
            // r46:grooves — *Save as groove…*: the selected notes (every note when none is).
            if super::grooves_save::menu_row(app, ui, track, clip, true) {
                // r46:grooves
                ui.close(); // r46:grooves
            } // r46:grooves
        });
    }
    head_readout(app, ui, &mut bar, track, clip);
    bar.title(ui, Src::Key("pianoroll.title"), None);
    // r39:lo-arrange — the clip menu (des-views): the track's stripe, its name › the clip's.
    let menu = {
        let a: &CantusApp = app;
        let clip_name = clip_of(a, track, clip)
            .map(|c| c.name.as_str())
            .unwrap_or("");
        let (track_name, stripe) = a
            .project()
            .track(track)
            .map(|t| (t.name.as_str(), theme::track_color(t.color)))
            .unwrap_or(("", crate::views::room::Room::of(&Style::current().t).ink3));
        bar.clip_menu(ui, id.with("clip"), stripe, track_name, clip_name, || {
            t("pianoroll.clip_menu.tip")
        })
    };
    if let Some(r) = menu {
        egui::Popup::menu(&r)
            .frame(egui::Frame::NONE)
            .show_fit(|ui| clip_menu(app, ui, track, clip));
    }
    // r51:w-editors — the board's five units (what is edited · tools · grid and snap ·
    // what is seen · key · actions), each parted by a line.
    let lined = tech::lined(&app.settings.roll);
    if lined {
        unit_line(&mut bar, ui);
    }
    // r39:el-views — one radio set, folded to the chosen tool when the row runs short.
    let set = Tool::ALL.map(|t| (t.icon(), t.label_key()));
    let chosen = Tool::ALL
        .iter()
        .position(|t| *t == app.piano_roll.tool)
        .unwrap_or(0);
    if let Some(i) = bar.tools(ui, id.with("tools"), &set, chosen, |i| {
        tool_tip(app, Tool::ALL[i])
    }) {
        app.piano_roll.tool = Tool::ALL[i];
    }
    tech::toolbar(app, ui, &mut bar, id, track, clip); // r45:roll — the brush, the strum tool
    if lined {
        unit_line(&mut bar, ui);
    } else {
        bar.divider(ui);
    }
    let caption = t("pianoroll.grid");
    grid_field(app, ui, &mut bar, id, Some(&caption), 54.0); // r48:drum
    snap_key(app, ui, &mut bar, id); // r48:drum
    if lined {
        unit_line(&mut bar, ui);
    }
    ghosts_key(app, ui, &mut bar, id); // r48:drum
    if app.piano_roll.ghosts && !app.piano_roll.ghost_names.is_empty() {
        let s = Style::current();
        let names = kit::text::Text::new(
            &app.piano_roll.ghost_names,
            kit::text::Role::Label,
            crate::views::room::Room::of(&s.t).ink3,
        )
        .align(egui::Align2::LEFT_CENTER);
        let w = kit::text::measure(ui.ctx(), &names, s.tk())
            .x
            .min(180.0 * s.k)
            + 6.0 * s.k;
        // r39:lo-arrange — whose ghosts they are is the first word the row folds away.
        if let Some(r) = bar.take_left_until(w / s.k, 20.0, chrome::fold::WORDS) {
            kit::with_brush(ui.painter(), |b| {
                let _ = kit::text::paint(
                    b,
                    r,
                    &names.policy(kit::text::Policy::Elide(kit::text::Elide::End)),
                    s.tk(),
                );
            });
        }
    }
    if lined {
        unit_line(&mut bar, ui);
    }
    scale::toolbar(app, ui, &mut bar, id); // r31 midi: the key, Scale, Fold, Snap
    if lined {
        unit_line(&mut bar, ui);
    }
    let q = t("menu.quantize");
    let quant = bar.word(ui, id.with("quantize"), &q, 72.0, || {
        let keys = app.keymap.display_for(Action::Quantize);
        if keys.is_empty() {
            t("menu.quantize")
        } else {
            format!("{} ({keys})", t("menu.quantize"))
        }
    });
    if quant.is_some_and(|r| r.clicked()) {
        app.quantize_selection();
    }
    // The score under the roll (round 32, ADR 0075).
    let score = bar.led(
        ui,
        id.with("score"),
        app.score.split_open,
        "score.show",
        70.0,
        || {
            let keys = app.keymap.display_for(Action::ShowScore);
            if keys.is_empty() {
                t("score.show_tip")
            } else {
                format!("{} ({keys})", t("score.show_tip"))
            }
        },
    );
    if score.is_some_and(|r| r.clicked()) {
        app.score.split_open = !app.score.split_open;
    }
    super::tab_view::toolbar(app, ui, &mut bar, id, track); // r45:roll-views
    super::drum_grid::toolbar(app, ui, &mut bar, id, track); // r45:roll-views
    map::toolbar(app, ui, &mut bar, id, track); // r45:roll — the technique map's editor
    let zoom = bar.key(ui, id.with("zoom"), Icon::Zoom, false, true, || {
        t("pianoroll.zoom_notes")
    });
    if zoom.is_some_and(|r| r.clicked()) {
        zoom_to_notes(app, track, clip);
    }
    app.piano_roll.bar_fold = bar.fold();
}

/// r51:w-editors — a line between two of the toolbar's units: 1 px, 16 pt tall, in the
/// lines' ink, 5 pt clear each side (the board's dividers; `Toolbar::divider` is a gap).
fn unit_line(bar: &mut Toolbar, ui: &egui::Ui) {
    let Some(r) = bar.take_left(11.0, 16.0) else {
        return;
    };
    let s = Style::current();
    kit::with_brush(ui.painter(), |b| {
        b.register(r, "toolbar_unit_line", &[kit::Tok::Edge], &[]);
        let x = b.snap_mid(r.center().x);
        b.vline(x, r.top(), r.bottom(), b.px(), s.t.edge);
    });
}

// r48:drum — the toolbar's parts the calm drum grid's shares, each its own function.

/// r39:lo-arrange — the grid menu in musical order, Triplets, "Follow the zoom".
fn grid_field(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    bar: &mut Toolbar,
    id: egui::Id,
    caption: Option<&str>,
    w: f32,
) {
    use super::arrangement::tools as grid;
    use crate::keymap::Action;
    let value = grid::field_value(app.piano_roll.grid, app.piano_roll.grid_auto, true);
    let field = bar.field(ui, id.with("grid"), caption, &value, w, || {
        t("pianoroll.grid_tip")
    });
    if let Some(r) = field {
        let keys = app.keymap.display_for(Action::GridTriplets);
        let keys = (!keys.is_empty()).then_some(keys);
        egui::Popup::menu(&r)
            .frame(egui::Frame::NONE)
            .show_fit(|ui| {
                let v = &mut app.piano_roll;
                if let Some(pick) = grid::grid_menu(ui, v.grid, v.grid_auto, keys.as_deref()) {
                    grid::apply(&mut v.grid, &mut v.grid_auto, pick);
                    ui.close();
                }
            });
    }
}

/// Snap, on or off.
fn snap_key(app: &mut CantusApp, ui: &mut egui::Ui, bar: &mut Toolbar, id: egui::Id) {
    let snap = bar.led(
        ui,
        id.with("snap"),
        app.piano_roll.snap,
        "pianoroll.snap",
        58.0,
        || t("pianoroll.snap_tip"),
    );
    if snap.is_some_and(|r| r.clicked()) {
        app.piano_roll.snap = !app.piano_roll.snap;
    }
}

/// r39:el-views — the ghosts, on or off.
fn ghosts_key(app: &mut CantusApp, ui: &mut egui::Ui, bar: &mut Toolbar, id: egui::Id) {
    let ghosts = bar.led(
        ui,
        id.with("ghosts"),
        app.piano_roll.ghosts,
        "pianoroll.ghosts",
        70.0,
        || {
            let v = &app.piano_roll;
            let tip = t("pianoroll.ghosts_tip");
            if v.calm && v.ghosts && !v.ghost_names.is_empty() {
                // r48:drum: whose they are, which the calm toolbar has no word for.
                format!("{tip} · {}", v.ghost_names)
            } else {
                tip
            }
        },
    );
    if ghosts.is_some_and(|r| r.clicked()) {
        app.piano_roll.ghosts = !app.piano_roll.ghosts;
    }
}

/// r39:lo-arrange — des-views' selection readout: "8 notes selected" in ink 1, then its
/// range in ink 3 ("F3 – F4 · velocity 89 – 102"); with nothing selected, the clip's count.
/// Rebuilt only when the song, the selection or the language changes.
fn head_readout(
    app: &mut CantusApp,
    ui: &egui::Ui,
    bar: &mut Toolbar,
    track: TrackId,
    clip: ClipId,
) {
    let Some(c) = clip_of(app, track, clip) else {
        return;
    };
    let sel = &app.selected_notes;
    let lang = crate::i18n::locale();
    let key = (
        app.bus.revision(),
        c.notes.len(),
        sel.len(),
        sel.iter()
            .fold(0u64, |h, n| h.wrapping_mul(31).wrapping_add(n.0)),
        lang,
    );
    if app.piano_roll.count.0 != Some(key) {
        let picked = c.notes.iter().filter(|n| sel.contains(&n.id));
        let (mut lo, mut hi, mut vlo, mut vhi, mut n) = (u8::MAX, 0u8, u8::MAX, 0u8, 0usize);
        for note in picked {
            lo = lo.min(note.pitch);
            hi = hi.max(note.pitch);
            vlo = vlo.min(note.velocity);
            vhi = vhi.max(note.velocity);
            n += 1;
        }
        let (count, range) = if n == 0 {
            (
                tf("pianoroll.notes", &[("n", &c.notes.len())]),
                String::new(),
            )
        } else {
            let pitch = if lo == hi {
                crate::controllers::note_name(lo)
            } else {
                format!(
                    "{} – {}",
                    crate::controllers::note_name(lo),
                    crate::controllers::note_name(hi)
                )
            };
            let vel = if vlo == vhi {
                vlo.to_string()
            } else {
                format!("{vlo} – {vhi}")
            };
            (
                tf("pianoroll.selected_notes", &[("n", &n)]),
                tf(
                    "pianoroll.selected_range",
                    &[("pitch", &pitch), ("vel", &vel)],
                ),
            )
        };
        app.piano_roll.count = (Some(key), count, range);
    }
    let (_, count, range) = &app.piano_roll.count;
    bar.selection_right(ui, count, range);
}

/// r39:lo-arrange — the clip menu (des-views: the track's stripe › the clip): the track's
/// note clips with a check on the one open, then the other tracks that have notes — a
/// pick opens it here.
fn clip_menu(app: &mut CantusApp, ui: &mut egui::Ui, track: TrackId, clip: ClipId) {
    use kit::menu::{Check, Item};
    let mut picks: Vec<(TrackId, ClipId)> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    let mut bands: Vec<(usize, String)> = Vec::new();
    {
        let p = app.project();
        let notes =
            |c: &cantus_core::Clip| c.audio.is_none() && c.automation.is_none() && c.lane == 0;
        if let Some(t) = p.track(track) {
            bands.push((0, t.name.clone()));
            for c in t.clips.iter().filter(|c| notes(c)) {
                let (bar_n, _, _) = crate::views::bars::bbt(p, c.start);
                let name = if c.name.is_empty() {
                    t.name.as_str()
                } else {
                    c.name.as_str()
                };
                labels.push(tf(
                    "pianoroll.clip_menu.at",
                    &[("name", &name), ("bar", &bar_n)],
                ));
                picks.push((t.id, c.id));
            }
        }
        let others: Vec<_> = p
            .tracks
            .iter()
            .filter(|t| t.id != track)
            .filter_map(|t| t.clips.iter().find(|c| notes(c)).map(|c| (t, c)))
            .collect();
        if !others.is_empty() {
            bands.push((picks.len(), t("pianoroll.clip_menu.others")));
            for (t, c) in others {
                labels.push(t.name.clone());
                picks.push((t.id, c.id));
            }
        }
    }
    let mut items: Vec<Item<'_>> = Vec::new();
    let mut at: Vec<Option<usize>> = Vec::new();
    for (i, label) in labels.iter().enumerate() {
        for (_, band) in bands.iter().filter(|(b, _)| *b == i) {
            if i > 0 {
                items.push(Item::Separator);
                at.push(None);
            }
            items.push(Item::Band(kit::text::Src::Str(band)));
            at.push(None);
        }
        items.push(Item::Action {
            label: kit::text::Src::Str(label),
            check: Check::Radio(picks[i] == (track, clip)),
            shortcut: None,
            submenu: false,
            enabled: true,
        });
        at.push(Some(i));
    }
    let (_, clicks) = kit::widgets::menu_list(ui, &items, 220.0);
    if let Some(i) = clicks.clicked.and_then(|k| at.get(k).copied().flatten()) {
        let (t, c) = picks[i];
        if (t, c) != (track, clip) {
            app.open_clip_editor(t, c);
        }
        ui.close();
    }
}

/// A clip opened from the arrangement (round 27, ADR 0051): its window — one period of a
/// clip that repeats, else its length — across the grid from the content's start, and its
/// notes' rows in the middle, the keys made smaller only when they would not fit. Done the
/// next time the piano roll is laid out, where the grid's size is known (a piano roll
/// behind another tab has none yet).
pub fn fit_clip(app: &mut CantusApp, track: TrackId, clip: ClipId) {
    app.piano_roll.fit_pending = Some((track, clip));
    if let Some(c) = clip_of(app, track, clip) {
        app.piano_roll.scroll_beats = ticks_to_beats(c.content_start()).max(0.0);
    }
}

/// [`fit_clip`] on the grid just laid out.
fn fit_now(app: &mut CantusApp, axis: &Axis, track: TrackId, clip: ClipId) {
    let Some(c) = clip_of(app, track, clip) else {
        return;
    };
    let beats = ticks_to_beats(c.period().unwrap_or(c.length)).max(0.25);
    let start = ticks_to_beats(c.content_start()).max(0.0);
    let lanes = c.notes.iter().fold(None, |acc: Option<(usize, usize)>, n| {
        let Some(l) = axis.lane_of(n.pitch) else {
            return acc;
        };
        Some(acc.map_or((l, l), |(a, b)| (a.min(l), b.max(l))))
    });
    let rows = axis.len() as f32;
    let chromatic = axis.is_chromatic();
    let (w, h) = app.piano_roll.last_grid;
    let v = &mut app.piano_roll;
    if w > 0.0 {
        v.px_per_beat = (w * 0.95 / beats).clamp(MIN_PX_PER_BEAT, MAX_PX_PER_BEAT);
    }
    v.scroll_beats = start;
    // A kit's rows already fill the grid; a keyboard's are centred on the notes.
    if let (true, Some((lo, hi)), true) = (chromatic, lanes, h > 0.0) {
        let span = (hi - lo) as f32 + 3.0;
        if span * v.key_height > h {
            v.key_height = (h / span).clamp(KEY_MIN, KEY_MAX);
        }
        let shown = h / v.key_height;
        let mid = (lo + hi) as f32 * 0.5;
        v.top_lane = (mid + shown * 0.5 + 0.5).clamp(1.0, rows.max(1.0));
    }
}

/// Show the selected notes — or every note when none is selected — filling the grid:
/// the piano roll's zoom to selection. It runs on the next frame's layout, which is the
/// grid this frame drew.
fn zoom_to_notes(app: &mut CantusApp, track: TrackId, clip: ClipId) {
    let Some(c) = clip_of(app, track, clip) else {
        return;
    };
    let sel = &app.selected_notes;
    let mut span: Option<(Ticks, Ticks, Pitch, Pitch)> = None;
    for n in c
        .notes
        .iter()
        .filter(|n| sel.is_empty() || sel.contains(&n.id))
    {
        span = Some(match span {
            None => (n.start, n.end(), n.pitch, n.pitch),
            Some((a, b, lo, hi)) => (
                a.min(n.start),
                b.max(n.end()),
                lo.min(n.pitch),
                hi.max(n.pitch),
            ),
        });
    }
    let Some((from, to, lo, hi)) = span else {
        return;
    };
    let chromatic = app
        .project()
        .track(track)
        .is_some_and(|t| t.instrument.is_chromatic());
    let (w, h) = app.piano_roll.last_grid;
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let beats = (ticks_to_beats(to) - ticks_to_beats(from)).max(0.25);
    let v = &mut app.piano_roll;
    v.px_per_beat = (w * 0.9 / beats).clamp(MIN_PX_PER_BEAT, MAX_PX_PER_BEAT);
    v.scroll_beats = (ticks_to_beats(from) - beats * 0.05).max(0.0);
    // Rows are pitches only on a keyboard; a kit's rows already fill the grid.
    if chromatic {
        let rows = (hi - lo) as f32 + 3.0;
        v.key_height = (h / rows).clamp(KEY_MIN, KEY_MAX);
        v.top_lane = hi as f32 + 2.0;
    }
}

/// Dragging a velocity stem, in the lane under the grid.
#[allow(clippy::too_many_arguments)]
fn velocity_input(
    app: &mut CantusApp,
    ui: &egui::Ui,
    geo: &Geo<'_>,
    (vel, top): (Rect, f32),
    resp: &egui::Response,
    hits: &Hits,
    track: TrackId,
    clip_id: ClipId,
    field: paint::NoteField,
) {
    let bottom = vel.bottom() - 3.0;
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            chrome::word(match field {
                paint::NoteField::Velocity => "pianoroll.velocity_tip",
                paint::NoteField::Release => "automodes.lane.release_tip",
            }),
            "",
            Caps::NONE,
        );
    }
    if resp.drag_started_by(PointerButton::Primary) {
        let press = ui.input(|i| i.pointer.press_origin());
        if let (Some(press), Some(id)) = (press, hits.vel_press) {
            if !app.selected_notes.contains(&id) {
                app.selected_notes = vec![id];
            }
            let originals: Vec<Note> = clip_of(app, track, clip_id)
                .map(|c| {
                    c.notes
                        .iter()
                        .filter(|n| app.selected_notes.contains(&n.id))
                        .cloned()
                        .collect()
                })
                .unwrap_or_default();
            app.piano_roll.drag = Some(NoteDrag {
                kind: DragKind::Velocity,
                originals,
                press,
                track,
                clip: clip_id,
                lanes: Vec::new(),
            });
        }
    }
    if resp.dragged_by(PointerButton::Primary) {
        if let (Some(pos), Some(d)) = (resp.interact_pointer_pos(), app.piano_roll.drag.as_ref()) {
            if d.kind == DragKind::Velocity {
                let dv = -(pos.y - d.press.y) / (bottom - top) * 127.0;
                let notes: Vec<Note> = d
                    .originals
                    .iter()
                    .map(|n| match field {
                        paint::NoteField::Velocity => Note {
                            velocity: (n.velocity as f32 + dv).round().clamp(1.0, 127.0) as u8,
                            ..n.clone()
                        },
                        // A release drawn from none starts where the press is (ADR 0068).
                        paint::NoteField::Release => {
                            let from = if n.release == 0 {
                                (bottom - d.press.y) / (bottom - top) * 127.0
                            } else {
                                n.release as f32
                            };
                            Note {
                                release: (from + dv).round().clamp(1.0, 127.0) as u8,
                                ..n.clone()
                            }
                        }
                    })
                    .collect();
                let (track, clip_id) = (d.track, d.clip);
                app.exec_merging(
                    Command::SetNotes {
                        track,
                        clip: clip_id,
                        notes,
                    },
                    MergeKey::of(&("vel", clip_id.0)),
                );
            }
        }
    }
    if resp.drag_stopped()
        && app.piano_roll.drag.as_ref().map(|d| d.kind) == Some(DragKind::Velocity)
    {
        app.piano_roll.drag = None;
        app.end_gesture();
    }
    let _ = geo;
}

/// The notes of `ids` in the clip, with `f` applied: for the edits that rewrite a few
/// notes (velocity by the wheel, a drag). Borrowed only for the copy.
fn edited(
    app: &CantusApp,
    track: TrackId,
    clip: ClipId,
    ids: &[NoteId],
    f: impl Fn(&Note) -> Note,
) -> Vec<Note> {
    clip_of(app, track, clip)
        .map(|c| {
            c.notes
                .iter()
                .filter(|n| ids.contains(&n.id))
                .map(f)
                .collect()
        })
        .unwrap_or_default()
}

#[allow(clippy::too_many_arguments)]
fn interact(
    app: &mut CantusApp,
    ui: &egui::Ui,
    geo: &Geo<'_>,
    resp: &egui::Response,
    ruler_resp: &egui::Response,
    hits: &Hits,
    track: TrackId,
    clip_id: ClipId,
) {
    let (mods, press, alt_wheel) = ui.input(|i| {
        (
            i.modifiers,
            i.pointer.press_origin(),
            if i.modifiers.alt {
                i.smooth_scroll_delta.y
            } else {
                0.0
            },
        )
    });
    let ctrl = mods.command;
    let grid_ticks = app.piano_roll.grid;
    let snapping = app.piano_roll.snap && !mods.alt;
    // Content ticks, snapped through the timeline's bars when the metre changes (ADR 0060).
    let to_tl = hits.to_timeline;
    let snapper = crate::views::bars::Snapper::of(app.project());
    let snap_floor = |t: Ticks| {
        if snapping {
            snapper.content_floor(t, grid_ticks, to_tl)
        } else {
            t
        }
    };
    let snap_round = |t: Ticks| {
        if snapping {
            snapper.content(t, grid_ticks, to_tl)
        } else {
            t
        }
    };
    let tool = app.piano_roll.tool;
    let (hover_hit, press_hit) = (hits.hover, hits.press);
    let pitch_of = |app: &CantusApp, id: NoteId| {
        clip_of(app, track, clip_id)
            .and_then(|c| c.note(id))
            .map(|n| n.pitch)
    };

    // r39:ux-a — what the ruler does, on the help line (ADR 0109).
    if ruler_resp.hovered() {
        crate::kit::hint::fallback(
            ui.ctx(),
            &crate::i18n::t("ux.hint.roll_ruler"),
            "",
            crate::kit::hint::Caps::NONE,
        );
    }
    if ruler_resp.clicked() {
        if let Some(pos) = ruler_resp.interact_pointer_pos() {
            let tick = geo.tick_at(pos.x).max(Ticks::ZERO);
            // The beat under the click, through the metre changes (ADR 0060).
            let tick = crate::views::bars::map(app.project())
                .snap_floor(tick + hits.to_timeline, Ticks::QUARTER);
            app.seek(tick);
        }
    }

    // Alt + wheel over a note: velocity.
    if alt_wheel != 0.0 && resp.hovered() {
        if let Some((id, _)) = hover_hit {
            let ids: Vec<NoteId> = if app.selected_notes.contains(&id) {
                app.selected_notes.clone()
            } else {
                vec![id]
            };
            let delta = (alt_wheel / 10.0).round().clamp(-16.0, 16.0) as i32;
            if delta != 0 {
                let notes = edited(app, track, clip_id, &ids, |n| Note {
                    velocity: (n.velocity as i32 + delta).clamp(1, 127) as u8,
                    ..n.clone()
                });
                app.exec_merging(
                    Command::SetNotes {
                        track,
                        clip: clip_id,
                        notes,
                    },
                    MergeKey::of(&("wheelvel", clip_id.0)),
                );
            }
        }
    }

    // ---- clicks -------------------------------------------------------------------------
    if resp.clicked() {
        // Which note this click draws, if any: the note's menu skips it for the second click
        // of the same double-click, which keeps what the first drew (review 12).
        if !resp.double_clicked() {
            art::set_drawn(ui.ctx(), None);
        }
        if let Some(pos) = resp.interact_pointer_pos() {
            let hit = hover_hit
                .filter(|_| resp.hover_pos() == Some(pos))
                .or_else(|| clip_of(app, track, clip_id).and_then(|c| geo.hit(&c.notes, pos)));
            match tool {
                Tool::Draw | Tool::Paint => match hit {
                    Some((id, _)) => {
                        select_note(app, id, ctrl);
                        if let Some(p) = pitch_of(app, id) {
                            app.audition(track, p);
                        }
                    }
                    // r46:drum-song — an unfolded piece's head takes no note.
                    None if !ctrl && !geo.axis.is_head(geo.lane_at(pos.y)) => {
                        let start = snap_floor(geo.tick_at(pos.x)).max(Ticks::ZERO);
                        let pitch = scale::snap(app, geo.axis, geo.pitch_at(pos.y)); // r31 midi
                        let length = drawn_note_length(
                            geo.axis,
                            snapping,
                            crate::views::bars::grid_len(app.project(), grid_ticks, to_tl + start),
                            app.piano_roll.last_note_length,
                        );
                        let mut note = app.bus.new_note(start, length, pitch, 100);
                        note.tech = tech::born_with(tech::brush(app, track), app.piano_roll.held); // r45:roll
                        let id = note.id;
                        if app.exec(Command::InsertNotes {
                            track,
                            clip: clip_id,
                            notes: vec![note],
                        }) {
                            app.selected_notes = vec![id];
                            app.audition(track, pitch);
                            art::set_drawn(ui.ctx(), Some(id));
                        }
                    }
                    None => app.selected_notes.clear(),
                },
                Tool::Select => match hit {
                    Some((id, _)) => select_note(app, id, ctrl),
                    None if !ctrl => app.selected_notes.clear(),
                    None => {}
                },
                Tool::Delete => {
                    if let Some((id, _)) = hit {
                        app.erase_notes(vec![id], None);
                    }
                }
                Tool::Mute => {
                    if let Some((id, _)) = hit {
                        let ids = if app.selected_notes.contains(&id) {
                            app.selected_notes.clone()
                        } else {
                            vec![id]
                        };
                        app.toggle_mute_notes(ids);
                    }
                }
                Tool::Slice => {
                    let tick = snap_round(geo.tick_at(pos.x));
                    app.slice_at(tick);
                }
                Tool::Playback => {
                    let pitch = hit
                        .and_then(|(id, _)| pitch_of(app, id))
                        .unwrap_or_else(|| geo.pitch_at(pos.y));
                    app.audition(track, pitch);
                }
            }
        }
    }
    // Right-click deletes in every editing tool (FL convention).
    if resp.secondary_clicked() {
        let hit = resp
            .interact_pointer_pos()
            .and_then(|p| clip_of(app, track, clip_id).and_then(|c| geo.hit(&c.notes, p)));
        if let Some((id, _)) = hit {
            let ids = if app.selected_notes.contains(&id) {
                app.selected_notes.clone()
            } else {
                vec![id]
            };
            app.erase_notes(ids, None);
        }
    }

    // ---- drags --------------------------------------------------------------------------
    if resp.drag_started_by(PointerButton::Primary) {
        let press = press.unwrap_or_default();
        match tool {
            Tool::Draw | Tool::Select => match press_hit {
                Some((id, resize)) if !(ctrl && tool == Tool::Select) => {
                    if !app.selected_notes.contains(&id) {
                        app.selected_notes = vec![id];
                    }
                    let ids = app.selected_notes.clone();
                    let originals = edited(app, track, clip_id, &ids, Note::clone);
                    // The lanes under them move with them (ADR 0068), when they follow.
                    let lanes = match clip_of(app, track, clip_id) {
                        Some(c) if !resize && app.piano_roll.lanes.follow => c.lanes.clone(),
                        _ => Vec::new(),
                    };
                    app.piano_roll.drag = Some(NoteDrag {
                        kind: if resize {
                            DragKind::Resize
                        } else {
                            DragKind::Move
                        },
                        originals,
                        press,
                        track,
                        clip: clip_id,
                        lanes,
                    });
                }
                _ => {
                    app.piano_roll.marquee = Some((press, press));
                    if !ctrl {
                        app.selected_notes.clear();
                    }
                }
            },
            Tool::Paint => {
                app.piano_roll.stroke += 1;
                app.piano_roll.paint_last = None;
                app.piano_roll.paint_run.clear(); // r47:drummer
                paint_cell(app, geo, track, clip_id, press, snapping, grid_ticks);
            }
            Tool::Delete => {
                app.piano_roll.stroke += 1;
                if let Some((id, _)) = press_hit {
                    let key = MergeKey::of(&("erase", app.piano_roll.stroke));
                    app.erase_notes(vec![id], Some(key));
                }
            }
            Tool::Slice => {
                let x = geo.x(ticks_to_beats(snap_round(geo.tick_at(press.x))));
                app.piano_roll.slice_x = Some(x);
            }
            Tool::Mute | Tool::Playback => {}
        }
    }
    if resp.dragged_by(PointerButton::Primary) {
        if let Some(pos) = resp.interact_pointer_pos() {
            match tool {
                Tool::Draw | Tool::Select => {
                    if let Some(d) = app.piano_roll.drag.as_ref() {
                        let d_beats = (pos.x - d.press.x) / geo.px_per_beat;
                        let raw = beats_to_ticks(d_beats);
                        // Rows, not semitones: on a kit one row up is the next pad.
                        let d_rows = -((pos.y - d.press.y) / geo.key_h).round() as i32;
                        let notes: Vec<Note> = match d.kind {
                            DragKind::Move => {
                                // Shift locks pitch, Ctrl locks time (FL convention).
                                let dt = if ctrl { Ticks::ZERO } else { snap_round(raw) };
                                let dp = if mods.shift { 0 } else { d_rows };
                                d.originals
                                    .iter()
                                    .map(|n| Note {
                                        start: (n.start + dt).max(Ticks::ZERO),
                                        pitch: scale::moved_with(
                                            app,
                                            geo.axis,
                                            &d.originals,
                                            n.pitch,
                                            dp,
                                        ), // r31 midi
                                        ..n.clone()
                                    })
                                    .collect()
                            }
                            DragKind::Resize => d
                                .originals
                                .iter()
                                .map(|n| {
                                    let end = snap_round(n.end() + raw);
                                    let min_len = if snapping {
                                        crate::views::bars::grid_len(
                                            app.project(),
                                            grid_ticks,
                                            to_tl + n.start,
                                        )
                                    } else {
                                        Ticks(10)
                                    };
                                    Note {
                                        length: (end - n.start).max(min_len),
                                        ..n.clone()
                                    }
                                })
                                .collect(),
                            DragKind::Velocity => return,
                        };
                        if d.kind == DragKind::Resize {
                            if let Some(first) = notes.first() {
                                app.piano_roll.last_note_length = first.length;
                            }
                        }
                        let (track, clip_id) = (d.track, d.clip);
                        // The controllers under the notes move with them (ADR 0068): the
                        // stretch from the first note's start to the last's end, by as much.
                        let lanes_cmd = (d.kind == DragKind::Move && !d.lanes.is_empty())
                            .then(|| {
                                let a = d.originals.iter().map(|n| n.start).min()?;
                                let b = d.originals.iter().map(Note::end).max()?;
                                let moved = notes.iter().map(|n| n.start).min()?;
                                Some(Command::SetClipLanes {
                                    track,
                                    clip: clip_id,
                                    lanes: cantus_core::clip_lanes::edit::shift(
                                        &d.lanes,
                                        a,
                                        b,
                                        moved - a,
                                    ),
                                })
                            })
                            .flatten();
                        let set = Command::SetNotes {
                            track,
                            clip: clip_id,
                            notes,
                        };
                        let cmd = match lanes_cmd {
                            Some(l) => Command::Batch {
                                label_key: set.label_key().to_string(),
                                commands: vec![set, l],
                            },
                            None => set,
                        };
                        app.exec_merging(cmd, MergeKey::of(&("notes", clip_id.0)));
                    } else if let Some((a, _)) = app.piano_roll.marquee {
                        app.piano_roll.marquee = Some((a, pos));
                        let r = Rect::from_two_pos(a, pos);
                        let mut sel: Vec<NoteId> = if ctrl {
                            app.selected_notes.clone()
                        } else {
                            Vec::new()
                        };
                        if let Some(c) = clip_of(app, track, clip_id) {
                            for n in &c.notes {
                                if r.intersects(geo.note_rect(n)) && !sel.contains(&n.id) {
                                    sel.push(n.id);
                                }
                            }
                        }
                        app.selected_notes = sel;
                    }
                }
                Tool::Paint => paint_cell(app, geo, track, clip_id, pos, snapping, grid_ticks),
                Tool::Delete => {
                    let hit = clip_of(app, track, clip_id).and_then(|c| geo.hit(&c.notes, pos));
                    if let Some((id, _)) = hit {
                        let key = MergeKey::of(&("erase", app.piano_roll.stroke));
                        app.erase_notes(vec![id], Some(key));
                    }
                }
                Tool::Slice => {
                    let x = geo.x(ticks_to_beats(snap_round(geo.tick_at(pos.x))));
                    app.piano_roll.slice_x = Some(x);
                }
                Tool::Mute | Tool::Playback => {}
            }
        }
    }
    if resp.drag_stopped() {
        if let Some(d) = app.piano_roll.drag.take() {
            if d.kind == DragKind::Move {
                if let Some(first) = d.originals.first() {
                    if let Some(p) = pitch_of(app, first.id) {
                        app.audition(track, p);
                    }
                }
            }
        }
        if let Some(x) = app.piano_roll.slice_x.take() {
            let tick = geo.tick_at(x);
            app.slice_at(tick);
        }
        app.piano_roll.marquee = None;
        app.piano_roll.paint_last = None;
        crate::views::drum_grid_repeat::finish(app, track, clip_id); // r47:drummer
        app.end_gesture();
    }
}

/// How long a note drawn by hand should be.
///
/// On a kit it is a fixed short mark, and deliberately not the grid: a drum has no
/// note-off worth aiming at, so its length carries no musical information, and a note as
/// long as the grid would tile the row into a solid block the moment somebody used a
/// coarse grid. A 1/16 stays legible at every zoom and reads as a *hit*.
fn drawn_note_length(axis: &Axis, snapping: bool, grid: Ticks, last: Ticks) -> Ticks {
    if axis.pads() {
        Ticks::SIXTEENTH.min(grid)
    } else if snapping {
        last.max(grid)
    } else {
        last
    }
}

fn select_note(app: &mut CantusApp, id: NoteId, toggle: bool) {
    if toggle {
        if let Some(i) = app.selected_notes.iter().position(|n| *n == id) {
            app.selected_notes.remove(i);
        } else {
            app.selected_notes.push(id);
        }
    } else {
        app.selected_notes = vec![id];
    }
}

/// Paint tool: add a grid-length note at the cell under `pos` unless that cell was the
/// last one painted in this stroke or already holds a note at that pitch.
#[allow(clippy::too_many_arguments)]
fn paint_cell(
    app: &mut CantusApp,
    geo: &Geo<'_>,
    track: TrackId,
    clip_id: ClipId,
    pos: Pos2,
    snapping: bool,
    grid_ticks: Ticks,
) {
    let raw = geo.tick_at(pos.x);
    let to_tl = clip_of(app, track, clip_id).map_or(Ticks::ZERO, |c| c.start - c.offset);
    // r47:drummer (ADR 0183 §7) — note repeat on a kit: a stroke at each step of its rate.
    let repeat = crate::views::drum_grid_repeat::active(&app.settings.roll)
        .filter(|_| geo.axis.pads())
        .map(|(rate, gate, _)| crate::views::drum_grid_repeat::cell(raw, to_tl, rate, gate));
    let start = if let Some((at, _)) = repeat {
        at // r47:drummer
    } else if snapping {
        crate::views::bars::snap_content_floor(app.project(), raw, grid_ticks, to_tl)
    } else {
        raw
    }
    .max(Ticks::ZERO);
    if geo.axis.is_head(geo.lane_at(pos.y)) {
        return; // r46:drum-song — an unfolded piece's head takes no note
    }
    let pitch = scale::snap(app, geo.axis, geo.pitch_at(pos.y)); // r31 midi: snap to scale
    if app.piano_roll.paint_last == Some((start, pitch)) {
        return;
    }
    app.piano_roll.paint_last = Some((start, pitch));
    let occupied = clip_of(app, track, clip_id).is_some_and(|c| {
        c.notes
            .iter()
            .any(|n| n.pitch == pitch && n.start <= start && n.end() > start)
    });
    if occupied {
        return;
    }
    let grid_here = crate::views::bars::grid_len(app.project(), grid_ticks, to_tl + start);
    let length = match repeat {
        Some((_, len)) => len, // r47:drummer
        None => drawn_note_length(geo.axis, snapping, grid_here, grid_here),
    };
    let velocity = if repeat.is_some() {
        crate::views::drum_grid_repeat::PLAYED // r47:drummer
    } else {
        100
    };
    let mut note = app.bus.new_note(start, length, pitch, velocity);
    note.tech = tech::born_with(tech::brush(app, track), app.piano_roll.held); // r45:roll
    if repeat.is_some() {
        app.piano_roll.paint_run.push(note.id); // r47:drummer
    }
    let key = MergeKey::of(&("paint", app.piano_roll.stroke));
    app.exec_merging(
        Command::Batch {
            label_key: "cmd.paint".into(),
            commands: vec![Command::InsertNotes {
                track,
                clip: clip_id,
                notes: vec![note],
            }],
        },
        key,
    );
}
