//! r47:drummer — a kit track's feel, row by row (ADR 0183, BACKLOG §6n item 52): each key's
//! own swing and humanise (Cubase's Pattern Editor lanes, Maschine's swing per sound, FPC's
//! pads), and how the kit hears the hi-hat's openness. Stored per **track** and key, not per
//! clip: a drummer's hats lean the same way in every bar of the song, and a part laid by the
//! drum song (ADR 0179) or a pattern copied to a new clip keeps the feel without carrying it.
//! It is heard the same way in a render and live (`snapshot::compile_events`).
//!
//! Note repeat ([`repeat`]) writes real notes: the strokes stay editable afterwards (the
//! owner's word, 2026-12-08); a roll stays one note with its technique.
//!
//! A track with none of it is not stored, and a row at its defaults moves no tick and no
//! velocity, to the bit.

use crate::model::{NoteId, Project, TrackId};
use crate::time::{Ticks, PPQ};
use serde::{Deserialize, Serialize};

/// Swing's straight value (%): the off-beat halfway, nothing moved.
pub const STRAIGHT: u8 = 50;
/// The most swing a row takes (%): past a triplet's 66.7, short of a dotted note's 75.
pub const MAX_SWING: u8 = 75;
/// The most timing a row's humanise moves a note, either way (ms).
pub const MAX_TIMING_MS: u8 = 40;
/// The most a row's humanise moves a velocity, either way (% of it).
pub const MAX_LEVEL_PCT: u8 = 50;
/// The most rows one track's feel holds (one per key).
pub const MAX_ROWS: usize = 128;

/// The off-beats a row's swing moves: the eighths' or the sixteenths'.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SwingGrid {
    Eighths,
    #[default]
    Sixteenths,
}

impl SwingGrid {
    /// The grid's step in ticks (an off-beat stands one step after its beat).
    pub fn step(self) -> i64 {
        match self {
            SwingGrid::Eighths => PPQ / 2,
            SwingGrid::Sixteenths => PPQ / 4,
        }
    }
}

/// One key's feel.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RowFeel {
    pub key: u8,
    /// Where the off-beat falls in its pair, % (50 straight … 75).
    #[serde(default = "straight", skip_serializing_if = "is_straight")]
    pub swing: u8,
    #[serde(default, skip_serializing_if = "is_sixteenths")]
    pub grid: SwingGrid,
    /// Humanise: how far a note may move, ms either way, and its velocity, % either way.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub timing_ms: u8,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub level_pct: u8,
    /// The variation: each number a different humanise, the same every time it is heard.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub seed: u32,
    // r48:kits (ADR 0189) — the row's own M and S ([`DrumFeel::silent_keys`]).
    #[serde(default, skip_serializing_if = "is_off")]
    pub mute: bool,
    #[serde(default, skip_serializing_if = "is_off")]
    pub solo: bool,
}

fn is_off(v: &bool) -> bool {
    !*v
}

fn straight() -> u8 {
    STRAIGHT
}
fn is_straight(v: &u8) -> bool {
    *v == STRAIGHT
}
fn is_sixteenths(g: &SwingGrid) -> bool {
    *g == SwingGrid::Sixteenths
}
fn is_zero(v: &u8) -> bool {
    *v == 0
}
fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

impl RowFeel {
    /// A key's feel at its defaults: straight, not humanised.
    pub fn new(key: u8) -> RowFeel {
        RowFeel {
            key,
            swing: STRAIGHT,
            grid: SwingGrid::Sixteenths,
            timing_ms: 0,
            level_pct: 0,
            seed: 0,
            mute: false,
            solo: false,
        }
    }

    /// Whether it changes nothing (a row a command may drop): no note moved, none silent.
    pub fn is_default(&self) -> bool {
        self.is_still() && !self.mute && !self.solo
    }

    /// Whether it moves no note: straight, not humanised (it may be muted or soloed).
    pub fn is_still(&self) -> bool {
        self.swing == STRAIGHT && self.timing_ms == 0 && self.level_pct == 0
    }

    /// The same M and S, the swing and the humanise at their defaults (*Reset the row*).
    pub fn stilled(&self) -> RowFeel {
        RowFeel {
            mute: self.mute,
            solo: self.solo,
            ..RowFeel::new(self.key)
        }
    }

    pub fn is_valid(&self) -> bool {
        self.key <= 127
            && (STRAIGHT..=MAX_SWING).contains(&self.swing)
            && self.timing_ms <= MAX_TIMING_MS
            && self.level_pct <= MAX_LEVEL_PCT
    }
}

/// How a hosted kit hears the openness lane: its controller and the values it calls closed
/// and open. Kits disagree (Superior Drummer 3: 127 closed; Addictive Drums 2: 0 closed; a
/// Roland TD-02: 0–90, open to closed — `docs/round47/drummer/references.md`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HatCc {
    pub cc: u8,
    pub closed: u8,
    pub open: u8,
}

impl HatCc {
    /// What a kit with no map of its own is sent: CC 4, 0 closed … 127 open (Tympanum's own
    /// way, Addictive Drums', and what the lane stores).
    pub const PLAIN: HatCc = HatCc {
        cc: OPENNESS_CC,
        closed: 0,
        open: 127,
    };

    pub fn is_valid(&self) -> bool {
        self.cc <= crate::clip_lanes::MAX_CC && self.closed <= 127 && self.open <= 127
    }

    /// The controller's value (0…1) for an openness (0 closed … 1 open).
    pub fn value(&self, openness: f32) -> f32 {
        let (c, o) = (f32::from(self.closed), f32::from(self.open));
        ((c + (o - c) * openness.clamp(0.0, 1.0)) / 127.0).clamp(0.0, 1.0)
    }

    /// The openness (0 closed … 1 open) a value the kit sends (0…1) stands for: [`value`]'s
    /// inverse, what a played or imported pedal is stored as. A map whose closed and open
    /// are one value reads every value as closed.
    ///
    /// [`value`]: HatCc::value
    pub fn openness(&self, value: f32) -> f32 {
        let (c, o) = (f32::from(self.closed), f32::from(self.open));
        if c == o {
            return 0.0;
        }
        ((value.clamp(0.0, 1.0) * 127.0 - c) / (o - c)).clamp(0.0, 1.0)
    }
}

/// The lane the drum grid calls the hi-hat's openness: CC 4's, stored as openness (0
/// closed … 1 open) whatever the kit calls it.
pub const OPENNESS_CC: u8 = 4;

/// A kit track's feel: its rows (sorted by key, none at its defaults) and its hi-hat map.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DrumFeel {
    pub track: TrackId,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<RowFeel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hat: Option<HatCc>,
}

impl DrumFeel {
    pub fn new(track: TrackId) -> DrumFeel {
        DrumFeel {
            track,
            rows: Vec::new(),
            hat: None,
        }
    }

    /// Whether it says nothing (not stored).
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty() && self.hat.is_none()
    }

    /// Whether a command may set it: rows valid, sorted by key, one per key, none at its
    /// defaults; its map valid.
    pub fn is_valid(&self) -> bool {
        self.rows.len() <= MAX_ROWS
            && self.rows.iter().all(|r| r.is_valid() && !r.is_default())
            && self.rows.windows(2).all(|w| w[0].key < w[1].key)
            && self.hat.is_none_or(|h| h.is_valid())
    }

    /// A key's feel, if it has one of its own.
    pub fn row(&self, key: u8) -> Option<&RowFeel> {
        self.rows
            .binary_search_by_key(&key, |r| r.key)
            .ok()
            .map(|i| &self.rows[i])
    }

    /// r48:kits (ADR 0189) — the keys its rows' M and S keep silent, a bit a key: a muted
    /// row's; and, while any row is soloed, every key that is not (a muted row stays muted
    /// when it is soloed, as a track does).
    pub fn silent_keys(&self) -> u128 {
        let of = |on: fn(&RowFeel) -> bool| {
            self.rows
                .iter()
                .filter(|r| on(r))
                .fold(0u128, |m, r| m | 1 << (r.key & 127))
        };
        let soloed = of(|r| r.solo);
        of(|r| r.mute) | if soloed == 0 { 0 } else { !soloed }
    }

    /// This feel with `row` set (dropped where it is at its defaults).
    pub fn with_row(mut self, row: RowFeel) -> DrumFeel {
        match self.rows.binary_search_by_key(&row.key, |r| r.key) {
            Ok(i) if row.is_default() => {
                self.rows.remove(i);
            }
            Ok(i) => self.rows[i] = row,
            Err(_) if row.is_default() => {}
            Err(i) => self.rows.insert(i, row),
        }
        self
    }
}

/// A track's feel, if it has one.
pub fn feel_of(project: &Project, track: TrackId) -> Option<&DrumFeel> {
    project.drum_feel.iter().find(|f| f.track == track)
}

// ---- M and S (r48:kits, ADR 0189) --------------------------------------------------------

/// Whether a track is played as a kit — its instrument names its keys, or the user did —
/// and so has rows with an M and an S. A song's feel outlives a kit swapped for a piano:
/// its mutes do not.
pub fn is_kit(track: &crate::model::Track) -> bool {
    use crate::play_profile_inst::{profile_of, Family};
    !track.instrument.is_chromatic()
        || !track.score.drum_names.is_empty()
        || profile_of(&track.instrument, track.tech_map.as_deref()).family == Family::Drums
}

/// The keys `track` keeps silent, a bit a key: its rows' M and S, on a kit, and the pads
/// muted on a Pulsus's own face. What the compile leaves out (`snapshot::compile_events`)
/// and whatever shows or writes the notes as they are heard.
pub fn silent_keys(track: &crate::model::Track, feel: Option<&DrumFeel>) -> u128 {
    let rows = match feel.map_or(0, DrumFeel::silent_keys) {
        0 => 0,
        keys if is_kit(track) => keys,
        _ => 0,
    };
    rows | muted_pads(track)
}

/// The keys of a Pulsus's pads muted on their own, a bit a key; 0 for anything else.
pub fn muted_pads(track: &crate::model::Track) -> u128 {
    let pads = track.instrument.pulsus().into_iter().flat_map(|k| &k.pads);
    pads.filter(|p| p.muted)
        .fold(0, |m, p| m | 1 << (p.pitch & 127))
}

/// Whether a Pulsus pad of `track` plays `key`: the pad's own *muted* is that row's M.
pub fn has_pad(track: &crate::model::Track, key: u8) -> bool {
    pads_of(track, &[key]).next().is_some()
}

/// What a row says: muted, soloed, and silent — muted, or out of another's solo.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct RowState {
    pub muted: bool,
    pub soloed: bool,
    pub silent: bool,
}

/// The Pulsus pads playing one of `keys`. A pad's own *muted* is its row's M.
fn pads_of<'a>(
    track: &'a crate::model::Track,
    keys: &'a [u8],
) -> impl Iterator<Item = &'a crate::pads::DrumPad> {
    let kit = track.instrument.pulsus();
    kit.into_iter()
        .flat_map(|k| &k.pads)
        .filter(|p| keys.contains(&p.pitch))
}

/// The state of the row that plays `keys` (a folded piece's, several): what each of its
/// keys is, if they all are.
pub fn row_state(project: &Project, track: TrackId, keys: &[u8]) -> RowState {
    let Some(t) = project.track(track) else {
        return RowState::default();
    };
    let feel = feel_of(project, track);
    row_state_of(t, feel, silent_keys(t, feel), keys)
}

/// [`row_state`], with what it asks of the track once for every row.
pub fn row_state_of(
    t: &crate::model::Track,
    feel: Option<&DrumFeel>,
    silent: u128,
    keys: &[u8],
) -> RowState {
    if keys.is_empty() {
        return RowState::default();
    }
    let row = |k: u8| feel.and_then(|f| f.row(k));
    let pad = |k: u8| pads_of(t, &[k]).next().is_some() && pads_of(t, &[k]).all(|p| p.muted);
    let muted = keys
        .iter()
        .all(|k| pad(*k) || row(*k).is_some_and(|r| r.mute));
    RowState {
        muted,
        soloed: keys.iter().all(|k| row(*k).is_some_and(|r| r.solo)),
        silent: keys.iter().all(|k| pad(*k) || silent >> (k & 127) & 1 == 1),
    }
}

/// `keys`' rows changed by `f`, as a command; `None` when that changes nothing.
fn rows_set(
    project: &Project,
    track: TrackId,
    keys: &[u8],
    f: impl Fn(&mut RowFeel),
) -> Option<crate::command::Command> {
    let now = feel_of(project, track);
    let mut feel = now.cloned().unwrap_or_else(|| DrumFeel::new(track));
    for k in keys {
        let mut r = feel.row(*k).copied().unwrap_or_else(|| RowFeel::new(*k));
        f(&mut r);
        feel = feel.with_row(r);
    }
    let same = now.map_or(feel.is_empty(), |n| *n == feel);
    (!same).then(|| crate::command::Command::SetDrumFeel {
        track,
        feel: (!feel.is_empty()).then(|| Box::new(feel)),
    })
}

/// M on the row that plays `keys`: muted, or not. A Pulsus pad's own *muted* is its M (the
/// rack's lamp, its face's key and the grid's are one state); every other key's is in the
/// track's feel. One undo step; `None` when it is so already.
pub fn mute_row(
    project: &Project,
    track: TrackId,
    keys: &[u8],
    on: bool,
) -> Option<crate::command::Command> {
    use crate::command::Command;
    let t = project.track(track)?;
    let mut commands: Vec<Command> = pads_of(t, keys)
        .filter(|p| p.muted != on)
        .map(|p| Command::SetInstrumentParam {
            track,
            param: crate::InstrumentParam::Pulsus {
                pad: p.id,
                field: crate::PadField::Mute,
            },
            value: f32::from(u8::from(on)),
        })
        .collect();
    // Unmuted, nothing keeps it silent; muted, a key no pad plays is the feel's.
    let rows = keys.iter().copied().filter(|k| !on || !has_pad(t, *k));
    let rows: Vec<u8> = rows.collect();
    commands.extend(rows_set(project, track, &rows, |r| r.mute = on));
    (!commands.is_empty()).then(|| Command::Batch {
        label_key: "cmd.row_mute".into(),
        commands,
    })
}

/// S on the row that plays `keys`: soloed — with the others soloed already, as a track's S
/// — or not. One undo step; `None` when it is so already.
pub fn solo_row(
    project: &Project,
    track: TrackId,
    keys: &[u8],
    on: bool,
) -> Option<crate::command::Command> {
    let c = rows_set(project, track, keys, |r| r.solo = on)?;
    Some(crate::command::Command::Batch {
        label_key: "cmd.row_solo".into(),
        commands: vec![c],
    })
}

/// A row's lamp clicked (the rack's): a row that sounds is muted; a silent one is heard —
/// unmuted and, where another's solo keeps it out, soloed with it.
pub fn toggle_heard(
    project: &Project,
    track: TrackId,
    keys: &[u8],
) -> Option<crate::command::Command> {
    use crate::command::Command;
    let now = row_state(project, track, keys);
    if !now.silent {
        return mute_row(project, track, keys, true);
    }
    let soloing = feel_of(project, track).is_some_and(|f| f.rows.iter().any(|r| r.solo));
    let Some(unmute) = mute_row(project, track, keys, false) else {
        return solo_row(project, track, keys, true);
    };
    if !soloing || now.soloed {
        return Some(unmute);
    }
    // Both: the feel is set once, with the two.
    let pads = match unmute {
        Command::Batch { commands, .. } => commands
            .into_iter()
            .filter(|c| !matches!(c, Command::SetDrumFeel { .. }))
            .collect::<Vec<_>>(),
        _ => Vec::new(),
    };
    let feel = rows_set(project, track, keys, |r| {
        r.mute = false;
        r.solo = true;
    });
    Some(Command::Batch {
        label_key: "cmd.row_mute".into(),
        commands: pads.into_iter().chain(feel).collect(),
    })
}

/// `Command::SetDrumFeel`: the feel set whole (`None`, or an empty one, takes it away), kept
/// sorted by track; the inverse holds the old one.
pub fn set_feel(
    project: &mut Project,
    track: TrackId,
    feel: Option<Box<DrumFeel>>,
) -> Result<crate::command::Command, crate::command::CommandError> {
    use crate::command::{Command, CommandError};
    let feel = feel.filter(|f| !f.is_empty());
    if feel.is_some() && project.track(track).is_none() {
        return Err(CommandError::TrackNotFound(track));
    }
    if let Some(f) = &feel {
        if f.track != track || !f.is_valid() {
            return Err(CommandError::InvalidValue("drum feel".into()));
        }
    }
    let at = project.drum_feel.iter().position(|f| f.track == track);
    let old = match (at, feel) {
        (Some(i), Some(f)) => Some(Box::new(std::mem::replace(&mut project.drum_feel[i], *f))),
        (Some(i), None) => Some(Box::new(project.drum_feel.remove(i))),
        (None, Some(f)) => {
            let i = project.drum_feel.partition_point(|q| q.track < track);
            project.drum_feel.insert(i, *f);
            None
        }
        (None, None) => None,
    };
    Ok(Command::SetDrumFeel { track, feel: old })
}

/// Where a note heard at `tick` lands under `swing` % on `grid`: each pair of steps from the
/// beat is bent so its middle falls at `swing` % of the pair — the beat itself never moves,
/// and 50 % moves nothing.
pub fn swung(tick: Ticks, swing: u8, grid: SwingGrid) -> Ticks {
    if swing == STRAIGHT {
        return tick;
    }
    let step = grid.step();
    let pair = 2 * step;
    let base = tick.0.div_euclid(pair) * pair;
    let r = tick.0 - base;
    let split = pair * i64::from(swing) / 100;
    let moved = if r < step {
        r * split / step
    } else {
        split + (r - step) * (pair - split) / (pair - step)
    };
    Ticks(base + moved)
}

/// A row's humanise for one note heard at `tick`: how far it moves (ms, either way) and its
/// velocity's factor. A pure function of the seed, the note and where it is heard, so a
/// looped bar varies bar by bar and every render hears the same.
pub fn humanise(row: &RowFeel, note: NoteId, tick: Ticks) -> (f32, f32) {
    if row.timing_ms == 0 && row.level_pct == 0 {
        return (0.0, 1.0);
    }
    let h = mix(u64::from(row.seed) ^ mix(note.0 ^ mix(tick.0 as u64)));
    // Two draws in −1…1, each the sum of two uniforms (a triangle: small moves likelier).
    let u = |shift: u32| ((h >> shift) & 0xFFFF) as f32 / 65_535.0;
    let t = u(0) + u(16) - 1.0;
    let l = u(32) + u(48) - 1.0;
    (
        f32::from(row.timing_ms) * t,
        1.0 + f32::from(row.level_pct) / 100.0 * l,
    )
}

/// A note as its row plays it: where it lands and how hard, from where the groove put it
/// (`on`, `velocity`). Its row's swing bends `on`, its humanise moves it by milliseconds
/// through the tempo map (never before tick 0) and scales the velocity; a key with no row of
/// its own — and every track with no feel — is handed back as it came. A note pulled early
/// keeps where it was written: a play that starts there still sounds it
/// (`TrackSnapshot::first_event_due_from`).
pub fn felt(
    feel: Option<&DrumFeel>,
    tempo: &crate::tempo::TempoMap,
    note: &crate::model::Note,
    heard_at: Ticks,
    on: Ticks,
    velocity: u8,
) -> (Ticks, u8) {
    let Some(row) = feel.and_then(|f| f.row(note.pitch)) else {
        return (on, velocity);
    };
    let mut on = swung(on, row.swing, row.grid);
    let (ms, gain) = humanise(row, note.id, heard_at);
    if ms != 0.0 {
        let s = tempo.seconds_at(on.0 as f64) + f64::from(ms) / 1000.0;
        // Never before the song's start: a kick on its first tick pulled early sounds there.
        on = Ticks((tempo.tick_at_seconds(s).round() as i64).max(0));
    }
    let velocity = if gain == 1.0 {
        velocity
    } else {
        (f32::from(velocity) * gain).round().clamp(1.0, 127.0) as u8
    };
    (on, velocity)
}

/// The map the openness lane ([`OPENNESS_CC`]) is heard through on `track`'s kit: Tympanum
/// on its own openness controller (`hat.cc`, 0 closed … 127 open, the lane's own way), a
/// hosted kit through its [`HatCc`]; `None` — the lane as drawn — for any other track, a kit
/// with no map, and a map that is the plain one.
pub fn hat_map(track: &crate::model::Track, feel: Option<&DrumFeel>) -> Option<HatCc> {
    let map = match track.instrument.native() {
        Some(n) if n.kind == crate::InstrumentKind::AcousticDrums => HatCc {
            cc: (n
                .get("hat.cc")
                .round()
                .clamp(0.0, f32::from(crate::clip_lanes::MAX_CC))) as u8,
            ..HatCc::PLAIN
        },
        _ => feel.and_then(|f| f.hat)?,
    };
    (map != HatCc::PLAIN).then_some(map)
}

/// The openness lane as `track`'s kit hears it (see [`hat_map`]): each of its events on
/// the map's controller, at the map's value.
pub fn hear_hat(
    track: &crate::model::Track,
    feel: Option<&DrumFeel>,
    controls: &mut [crate::clip_lanes::CtlEvent],
) {
    use crate::clip_lanes::LaneKind;
    let Some(map) = hat_map(track, feel) else {
        return;
    };
    for e in controls.iter_mut() {
        if e.kind == LaneKind::Cc(OPENNESS_CC) {
            e.kind = LaneKind::Cc(map.cc);
            e.value = map.value(e.value);
        }
    }
}

/// The scale a pedal played into `track` speaks: the feel's map when it has one (a hosted
/// kit's own scale, or — on Tympanum — the e-kit's that plays it), else Tympanum's own
/// controller; `None` (as it came) for any other track and a plain map.
pub fn hat_input(track: &crate::model::Track, feel: Option<&DrumFeel>) -> Option<HatCc> {
    match feel.and_then(|f| f.hat) {
        Some(m) => (m != HatCc::PLAIN).then_some(m),
        None => hat_map(track, feel),
    }
}

/// A controller message played into `track` (a take's, an imported file's) as its lanes
/// store it: the pedal — the input map's controller ([`hat_input`]) — as the openness lane,
/// through the map's inverse; anything else as it came.
pub fn hat_in(
    track: &crate::model::Track,
    feel: Option<&DrumFeel>,
    kind: crate::clip_lanes::LaneKind,
    value: f32,
) -> (crate::clip_lanes::LaneKind, f32) {
    use crate::clip_lanes::LaneKind;
    match hat_input(track, feel) {
        Some(m) if kind == LaneKind::Cc(m.cc) => (LaneKind::Cc(OPENNESS_CC), m.openness(value)),
        _ => (kind, value),
    }
}

/// How a pedal played live reaches `track`'s kit, as a recorded one would (live = recorded):
/// read on the input map ([`hat_input`]), sent on the kit's ([`hat_map`], or CC 4 as drawn).
/// `None` when the two are one map — a hosted kit hears its own pedal as it came.
pub fn live_hat(track: &crate::model::Track, feel: Option<&DrumFeel>) -> Option<(HatCc, HatCc)> {
    let input = hat_input(track, feel)?;
    let output = hat_map(track, feel).unwrap_or(HatCc::PLAIN);
    (input != output).then_some((input, output))
}

/// Where the mapped controller rests — a closed hi-hat, on the kit's own scale — when the
/// lane is heard through a map: what a seek before the lane, a stop, and a lane taken away
/// send (a plain controller would rest at 0, which on Superior Drummer's scale is open).
pub fn hat_rest(
    track: &crate::model::Track,
    feel: Option<&DrumFeel>,
) -> Option<(crate::clip_lanes::LaneKind, f32)> {
    hat_map(track, feel).map(|m| (crate::clip_lanes::LaneKind::Cc(m.cc), m.value(0.0)))
}

/// SplitMix64's finaliser.
fn mix(z: u64) -> u64 {
    let mut z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// How note repeat sets its velocities.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepeatVelocity {
    /// Every stroke at one velocity.
    Flat(u8),
    /// From the first stroke's to the last's, in a straight line.
    Ramp { from: u8, to: u8 },
}

/// The rates note repeat offers, in strokes per beat (1/4 … 1/32 and their triplets).
pub const REPEAT_RATES: [u8; 9] = [1, 2, 3, 4, 6, 8, 12, 16, 24];

/// Note repeat from `start` to `end` at `per_beat` strokes a beat, each `gate` % of its step
/// long: the strokes' starts, lengths and velocities. The steps are whole ticks (960 a
/// beat divides by every rate offered), so each stroke stands on the grid to the tick.
pub fn repeat(
    start: Ticks,
    end: Ticks,
    per_beat: u8,
    gate: u8,
    velocity: RepeatVelocity,
) -> Vec<(Ticks, Ticks, u8)> {
    let step = PPQ / i64::from(per_beat.clamp(1, 32));
    if end <= start {
        return Vec::new();
    }
    let n = ((end.0 - start.0) + step - 1) / step;
    let len = (step * i64::from(gate.clamp(1, 100)) / 100).max(1);
    (0..n)
        .map(|k| {
            let v = match velocity {
                RepeatVelocity::Flat(v) => v,
                RepeatVelocity::Ramp { from, to } => {
                    let f = if n > 1 {
                        k as f32 / (n - 1) as f32
                    } else {
                        0.0
                    };
                    (f32::from(from) + (f32::from(to) - f32::from(from)) * f).round() as u8
                }
            };
            (Ticks(start.0 + k * step), Ticks(len), v.clamp(1, 127))
        })
        .collect()
}

#[cfg(test)]
#[path = "drumfeel_tests.rs"]
mod tests;
