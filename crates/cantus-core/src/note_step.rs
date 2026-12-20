//! r48:motor — **a step's chance, repeat, pan and fine pitch** (ADR 0188, BACKLOG §C 18):
//! what a note says about *how* it plays beyond its velocity. One field on the note
//! ([`crate::model::Note::step`]), `None` where all four are at their defaults, so a song
//! without them serialises and plays to the bit as it did before schema 104.
//!
//! **Chance** is a pure function ([`StepPlay::plays`]) of a fixed seed, the note's voice
//! tag, where it is heard and which pass of a loop it is heard in: no state is drawn from,
//! so an export is the same file each time, playing from the top is the export, and a loop
//! varies from pass to pass. **Repeat** is compiled ([`strikes`]): the note's length in equal
//! strikes, before the groove and the drummer's feel. **Pan** and **fine pitch** go to the
//! voice as it starts.

use crate::command::{edit_shared, Command, CommandError};
use crate::instrument::InstrumentSpec;
use crate::model::{Clip, ClipId, Note, NoteId, Project, Track, TrackId};
use crate::time::Ticks;
use serde::{Deserialize, Serialize};

/// The most strikes a note repeats.
pub const MAX_REPEAT: u8 = 8;
/// Full pan either way, and the widest fine pitch (cents).
pub const MAX_PAN: i8 = 100;
pub const MAX_FINE: i8 = 100;

/// One note's four step properties.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NoteStep {
    /// How likely it is to play, % (100 always, 0 never).
    #[serde(default = "full", skip_serializing_if = "is_full")]
    pub chance: u8,
    /// How many equal strikes its length is played as, 1…[`MAX_REPEAT`].
    #[serde(default = "once", skip_serializing_if = "is_once")]
    pub repeat: u8,
    /// Where its voice stands, −100 left … 100 right.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub pan: i8,
    /// Cents above or below its key, −100…100.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub fine: i8,
}

fn full() -> u8 {
    100
}
fn once() -> u8 {
    1
}
fn is_full(v: &u8) -> bool {
    *v == 100
}
fn is_once(v: &u8) -> bool {
    *v == 1
}
fn is_zero(v: &i8) -> bool {
    *v == 0
}

impl Default for NoteStep {
    fn default() -> Self {
        NoteStep::PLAIN
    }
}

impl NoteStep {
    /// Every property at its default: an ordinary note, stored as `None`.
    pub const PLAIN: NoteStep = NoteStep {
        chance: 100,
        repeat: 1,
        pan: 0,
        fine: 0,
    };

    /// `None` where it says nothing.
    pub fn stored(self) -> Option<NoteStep> {
        (self != NoteStep::PLAIN).then_some(self)
    }

    pub fn is_valid(&self) -> bool {
        self.clamped() == *self
    }

    /// Every value brought into its range.
    pub fn clamped(self) -> NoteStep {
        NoteStep {
            chance: self.chance.min(100),
            repeat: self.repeat.clamp(1, MAX_REPEAT),
            pan: self.pan.clamp(-MAX_PAN, MAX_PAN),
            fine: self.fine.clamp(-MAX_FINE, MAX_FINE),
        }
    }

    pub fn get(&self, p: StepProp) -> i32 {
        match p {
            StepProp::Chance => i32::from(self.chance),
            StepProp::Repeat => i32::from(self.repeat),
            StepProp::Pan => i32::from(self.pan),
            StepProp::Fine => i32::from(self.fine),
        }
    }

    /// This with `p` at `v` (brought into its range).
    pub fn with(mut self, p: StepProp, v: i32) -> NoteStep {
        let (lo, hi) = p.range();
        let v = v.clamp(lo, hi);
        match p {
            StepProp::Chance => self.chance = v as u8,
            StepProp::Repeat => self.repeat = v as u8,
            StepProp::Pan => self.pan = v as i8,
            StepProp::Fine => self.fine = v as i8,
        }
        self
    }
}

/// One of the four properties: what a lane edits and what the history names.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepProp {
    Chance,
    Repeat,
    Pan,
    Fine,
}

impl StepProp {
    pub const ALL: [StepProp; 4] = [
        StepProp::Chance,
        StepProp::Repeat,
        StepProp::Pan,
        StepProp::Fine,
    ];

    pub fn range(self) -> (i32, i32) {
        match self {
            StepProp::Chance => (0, 100),
            StepProp::Repeat => (1, i32::from(MAX_REPEAT)),
            StepProp::Pan => (-i32::from(MAX_PAN), i32::from(MAX_PAN)),
            StepProp::Fine => (-i32::from(MAX_FINE), i32::from(MAX_FINE)),
        }
    }

    /// Where an ordinary note stands.
    pub fn rest(self) -> i32 {
        NoteStep::PLAIN.get(self)
    }

    /// The history's name for setting it.
    pub fn label_key(self) -> &'static str {
        match self {
            StepProp::Chance => "cmd.step.chance",
            StepProp::Repeat => "cmd.step.repeat",
            StepProp::Pan => "cmd.step.pan",
            StepProp::Fine => "cmd.step.fine",
        }
    }

    /// Whether `track`'s instrument plays it: what a lane's chooser offers. Chance and
    /// repeat are the sequencer's, so anything plays them; pan and fine pitch are the
    /// voice's.
    pub fn plays_on(self, project: &Project, track: &Track) -> bool {
        if !matches!(self, StepProp::Pan | StepProp::Fine) {
            return true;
        }
        // Its instrument is outboard (ADR 0094): the notes leave as plain MIDI.
        if project.external_units.iter().any(|u| {
            u.track == track.id && u.enabled && u.kind == crate::external_unit::UnitKind::Instrument
        }) {
            return false;
        }
        spec_plays(
            self,
            &crate::inst::chorda_source::snapshot_spec(&track.instrument),
        )
    }
}

/// Whether an instrument gives a note its own pan, or its own fine pitch.
fn spec_plays(p: StepProp, spec: &InstrumentSpec) -> bool {
    use crate::external::ExprRoute;
    use crate::InstrumentKind as K;
    let pan = p == StepProp::Pan;
    match spec {
        InstrumentSpec::Pulsus(_) => true,
        // Its voices are one mono sum: no place to stand each one.
        InstrumentSpec::Firmus(_) => !pan,
        InstrumentSpec::Native(n) => match n.kind {
            K::Wavetable | K::Analog | K::Fm | K::Sampler | K::AcousticDrums => true,
            K::Bass | K::Resonator | K::BowedString | K::Reed => !pan,
            K::ElectricPiano | K::Organ | K::Chorda | K::Dancer => false,
        },
        InstrumentSpec::External(e) => match e.expression {
            None | Some(ExprRoute::NoteExpression) => true,
            Some(ExprRoute::MpeMidi) => !pan,
            Some(ExprRoute::Off) => false,
        },
    }
}

// ---- Playing -----------------------------------------------------------------------------

/// What a compiled note-on and its note-off carry of it
/// ([`crate::snapshot::NoteEvent::step`]): `None` where it has no chance, pan or fine pitch
/// (its repeats are already events of their own).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct StepPlay {
    pub chance: u8,
    pub pan: i8,
    pub fine: i8,
    /// What its chance is drawn with: the seed, the voice tag and where it is heard, mixed.
    pub dice: u64,
}

impl StepPlay {
    /// Whether it plays in pass `pass` of a loop (0: before the first wrap, and in every
    /// export).
    #[inline]
    pub fn plays(&self, pass: u32) -> bool {
        if self.chance >= 100 {
            return true;
        }
        let h = mix(self.dice ^ mix(u64::from(pass)));
        (((h >> 32) * 100) >> 32) < u64::from(self.chance)
    }

    /// Whether it gives its voice a pan or a pitch.
    #[inline]
    pub fn voiced(&self) -> bool {
        self.pan != 0 || self.fine != 0
    }

    /// Its pan, −1…1.
    #[inline]
    pub fn pan(&self) -> f32 {
        f32::from(self.pan) / f32::from(MAX_PAN)
    }

    /// The step of a note made of one that plays: its pan and its fine pitch.
    pub fn as_note(&self) -> Option<NoteStep> {
        NoteStep {
            pan: self.pan,
            fine: self.fine,
            ..NoteStep::PLAIN
        }
        .stored()
    }

    /// Its fine pitch in semitones.
    #[inline]
    pub fn semitones(&self) -> f32 {
        f32::from(self.fine) / 100.0
    }
}

/// The draw's seed, the same in every song: a note's own id and place tell draws apart.
const SEED: u64 = 0xC0_55_1A_48;

fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// What note `n` heard at `heard` gives its events: every strike of it the one draw. Two
/// clips that share the note (ADR 0037) draw apart wherever they stand apart.
pub(crate) fn play_of(n: &Note, heard: Ticks) -> Option<StepPlay> {
    let s = n.step?;
    let p = StepPlay {
        chance: s.chance,
        pan: s.pan,
        fine: s.fine,
        dice: mix(SEED ^ mix(n.id.0 ^ mix(heard.0 as u64))),
    };
    (p.chance < 100 || p.voiced()).then_some(p)
}

/// The strikes a note of `length` is played as: `(k, from its start, length)`, in order. One
/// strike, the note itself, where it does not repeat.
pub fn strikes(
    step: Option<NoteStep>,
    length: Ticks,
) -> impl Iterator<Item = (usize, Ticks, Ticks)> {
    // (No more strikes than it has ticks.)
    let n = step.map_or(1, |s| i64::from(s.repeat.clamp(1, MAX_REPEAT)));
    let n = n.min(length.0.max(1));
    let at = move |k: i64| length.0 * k / n;
    (0..n).map(move |k| (k as usize, Ticks(at(k)), Ticks(at(k + 1) - at(k))))
}

/// Strike `k`'s voice tag: the note's own for the first, its own drawn from it for the rest.
pub(crate) fn strike_tag(note: NoteId, k: usize) -> NoteId {
    if k == 0 {
        note
    } else {
        NoteId(crate::snapshot::voice_tag(note.0, 0x57E9_0000 + k as u64))
    }
}

// ---- Editing -----------------------------------------------------------------------------

/// Apply `Command::SetNoteSteps`: refused whole (nothing changed) for a note that is not in
/// the clip, a note named twice or a value out of range. Four defaults are stored as `None`;
/// the inverse holds the old values.
pub(crate) fn apply(
    project: &mut Project,
    track: TrackId,
    clip: ClipId,
    prop: StepProp,
    steps: Vec<(NoteId, Option<NoteStep>)>,
) -> Result<Command, CommandError> {
    for (i, (id, s)) in steps.iter().enumerate() {
        if steps[..i].iter().any(|(o, _)| o == id) {
            return Err(CommandError::DuplicateId(id.0));
        }
        if s.is_some_and(|s| !s.is_valid()) {
            return Err(CommandError::InvalidValue(format!("note {id} step")));
        }
    }
    let old = edit_shared(project, track, clip, |c: &mut Clip| {
        for (id, _) in &steps {
            if c.note(*id).is_none() {
                return Err(CommandError::NoteNotFound(*id));
            }
        }
        let mut old = Vec::with_capacity(steps.len());
        for (id, s) in &steps {
            if let Some(n) = c.note_mut(*id) {
                let s = s.and_then(NoteStep::stored);
                old.push((*id, std::mem::replace(&mut n.step, s)));
            }
        }
        Ok(old)
    })?;
    Ok(Command::SetNoteSteps {
        track,
        clip,
        prop,
        steps: old,
    })
}

/// The command that gives each of `values` (notes of `clip`) its `prop`; `None` when nothing
/// would change.
pub fn command_for(
    project: &Project,
    track: TrackId,
    clip: ClipId,
    prop: StepProp,
    values: &[(NoteId, i32)],
) -> Option<Command> {
    let c = project.track(track)?.clip(clip)?;
    let mut steps: Vec<(NoteId, Option<NoteStep>)> = Vec::new();
    for (id, v) in values {
        let Some(n) = c.note(*id) else { continue };
        let s = n.step.unwrap_or_default().with(prop, *v).stored();
        if s != n.step && !steps.iter().any(|(o, _)| o == id) {
            steps.push((*id, s));
        }
    }
    (!steps.is_empty()).then_some(Command::SetNoteSteps {
        track,
        clip,
        prop,
        steps,
    })
}

/// Every note's step put right as a command would accept it (a hand-edited file): brought
/// into range, dropped at its defaults. How many it changed; run on every load.
pub fn repair_project(project: &mut Project) -> usize {
    let mut n = 0;
    for t in &mut project.tracks {
        let windows = t.comps.iter_mut().flat_map(|c| c.windows.iter_mut());
        let slots = t
            .slots
            .iter_mut()
            .filter_map(|s| s.clip.as_mut().map(|sc| &mut sc.clip));
        for c in t.clips.iter_mut().chain(windows).chain(slots) {
            for note in c.notes.iter_mut().filter(|n| n.step.is_some()) {
                let s = note.step.and_then(|s| s.clamped().stored());
                if s != note.step {
                    note.step = s;
                    n += 1;
                }
            }
        }
    }
    n
}

#[cfg(test)]
#[path = "note_step_tests.rs"]
mod tests;
