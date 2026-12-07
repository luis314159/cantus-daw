//! Song blocks for drums (round 46, ADR 0179; BACKLOG §6n item 51): a drum track's part laid
//! over the arrangement's sections (ADR 0113) — each block a groove (ADR 0178) laid as linked
//! clips over every section of its name (ADR 0037), made simpler or busier by *Vary*
//! ([`crate::drumsong_vary`]), with a fill at the end of every 4 or 8 bars and a crash on the
//! bar after it.
//!
//! **Kept on the project, not on the track or the clip** (`Project::drum_parts`): a part
//! names its track; what it laid is a list of clip ids with the content and place each had
//! when laid. A clip whose notes, place or length differ from that was **edited by hand**:
//! laying the block again leaves it as it is (it shows «a mano»), and its menu puts it back
//! in the block or takes it out of it.
//!
//! [`plan`] is pure: the project, the part and a kit map in, the clips to remove and insert
//! out. The interface makes one `Command::Batch` of it (one undo step).

use crate::arrange::Section;
use crate::drumgroove::{DrumGroove, FillLength, Role};

use crate::model::{Clip, Note, Project};
use crate::model::{ClipId, TrackId};
use crate::time::Ticks;
use serde::{Deserialize, Serialize};

/// How far *Vary* goes either way: −3 the simplest … 3 the busiest.
pub const VARY_MAX: i8 = 3;
/// The phrase lengths a fill ends: off, 4 or 8 bars.
pub const FILL_EVERY: [u8; 3] = [0, 4, 8];
/// The most blocks a part holds, and the longest name.
pub const MAX_BLOCKS: usize = 64;
pub const MAX_NAME: usize = 80;

/// A drum track's part from the song's sections.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DrumPart {
    pub track: TrackId,
    pub blocks: Vec<SongBlock>,
    /// What it laid, and how each clip was when laid.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub laid: Vec<LaidClip>,
}

/// One block: what plays under every section of its name.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SongBlock {
    /// The sections' name (matched trimmed, in any case): two «Estribillo» share a block.
    pub name: String,
    /// A copy of the groove (the library's or the user's): the song sounds as laid even if
    /// the library changes.
    pub groove: DrumGroove,
    /// −[`VARY_MAX`] simpler … [`VARY_MAX`] busier; 0 the groove as written.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub vary: i8,
    /// What *Vary* draws its choices from: the same seed, the same notes.
    #[serde(default)]
    pub seed: u32,
    #[serde(default, skip_serializing_if = "FillPlan::is_off")]
    pub fill: FillPlan,
    /// The fills it plays at the phrases' ends, in turn (copies from the library).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fills: Vec<DrumGroove>,
}

fn is_zero(v: &i8) -> bool {
    *v == 0
}

/// *Fill every N bars*.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FillPlan {
    /// 0 (no fills), 4 or 8 bars.
    pub every: u8,
    pub length: FillLength,
    /// A crash on the downbeat after each fill.
    pub crash: bool,
}

impl Default for FillPlan {
    fn default() -> Self {
        FillPlan {
            every: 0,
            length: FillLength::Bar,
            crash: false,
        }
    }
}

impl FillPlan {
    pub fn is_off(&self) -> bool {
        *self == FillPlan::default()
    }
}

/// What a laid clip is.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LaidKind {
    Groove,
    Fill,
    Crash,
}

/// A clip a part laid, as it was when laid. Its place is kept **from its section's start**:
/// a section moved or time inserted before it (ripple, ADR 0116) moves the section and its
/// clips together, and the record follows without being rewritten.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LaidClip {
    pub clip: ClipId,
    /// Its block's [`key`].
    pub block: String,
    pub kind: LaidKind,
    /// The section it was laid in.
    pub section: crate::arrange::SectionId,
    /// Where it starts, from that section's start (a crash after a section's last fill
    /// starts at its end).
    pub offset: Ticks,
    pub length: Ticks,
    /// [`content_hash`] of its notes.
    pub hash: u64,
}

/// A section's or block's name as blocks match it: trimmed, in lower case, its first
/// [`MAX_NAME`] characters (a block's name is kept that long, so a longer section's name
/// still finds its block).
pub fn key(name: &str) -> String {
    name.trim().to_lowercase().chars().take(MAX_NAME).collect()
}

/// A hash of notes as a drummer hears them (start, length, key, velocity, mute), FNV-1a:
/// stable across runs and machines; ids are left out.
pub fn content_hash(notes: &[Note]) -> u64 {
    let mut v: Vec<(i64, i64, u8, u8, bool)> = notes
        .iter()
        .map(|n| (n.start.0, n.length.0, n.pitch, n.velocity, n.muted))
        .collect();
    v.sort_unstable();
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |b: u8| {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    };
    for (s, l, p, vel, m) in v {
        s.to_le_bytes().into_iter().for_each(&mut eat);
        l.to_le_bytes().into_iter().for_each(&mut eat);
        eat(p);
        eat(vel);
        eat(m as u8);
    }
    h
}

impl DrumPart {
    pub fn block(&self, name: &str) -> Option<&SongBlock> {
        let k = key(name);
        self.blocks.iter().find(|b| key(&b.name) == k)
    }

    pub fn laid_of(&self, clip: ClipId) -> Option<&LaidClip> {
        self.laid.iter().find(|l| l.clip == clip)
    }

    /// Whether a block's laid clip was edited by hand: its notes, place or length are not
    /// what was laid (its place read from its section's start). A clip not laid by this part
    /// is not; a clip whose section is gone is.
    pub fn edited(&self, project: &Project, clip: &Clip) -> bool {
        self.laid_of(clip.id).is_some_and(|l| {
            record_start(project, l) != Some(clip.start)
                || l.length != clip.length
                || l.hash != content_hash(&clip.notes)
        })
    }

    /// Whether the part is one a command may set ([`DrumPart::refusal`] says why not).
    pub fn is_valid(&self) -> bool {
        self.refusal().is_none()
    }

    /// Why a command would refuse the part: a locale key (`drum_song.refused.*`), or `None`.
    pub fn refusal(&self) -> Option<&'static str> {
        if self.blocks.len() > MAX_BLOCKS {
            return Some("drum_song.refused.blocks");
        }
        if self.laid.len() > MAX_LAID {
            return Some("drum_song.refused.too_many");
        }
        let mut seen = std::collections::BTreeSet::new();
        for b in &self.blocks {
            if let Some(r) = b.refusal() {
                return Some(r);
            }
            if !seen.insert(key(&b.name)) {
                return Some("drum_song.refused.same_name");
            }
        }
        None
    }
}

impl SongBlock {
    /// Why a command would refuse this block on its own (a locale key), or `None`.
    pub fn refusal(&self) -> Option<&'static str> {
        if self.name.trim().is_empty() || self.name.chars().count() > MAX_NAME {
            return Some("drum_song.refused.name");
        }
        if self.vary.abs() > VARY_MAX || !FILL_EVERY.contains(&self.fill.every) {
            return Some("drum_song.refused.settings");
        }
        if !groove_ok(&self.groove)
            || self.fills.len() > MAX_FILLS
            || !self.fills.iter().all(groove_ok)
        {
            return Some("drum_song.refused.groove");
        }
        None
    }
}

/// The shortest and the longest groove (or fill) a block may hold: a sixteenth … 64 bars of
/// 4/4. A crafted file's one-tick groove would lay hundreds of thousands of clips.
pub const MIN_GROOVE: Ticks = Ticks::SIXTEENTH;
pub const MAX_GROOVE: Ticks = Ticks(crate::time::PPQ * 4 * 64);
/// The most clips a part keeps a record of, and the most one lay may put in.
pub const MAX_LAID: usize = 20_000;

fn groove_ok(g: &DrumGroove) -> bool {
    g.length >= MIN_GROOVE && g.length <= MAX_GROOVE && g.hits.len() <= 100_000
}

/// The sections a block plays under, in time order.
pub fn sections_of<'a>(project: &'a Project, name: &str) -> Vec<&'a Section> {
    let k = key(name);
    let mut out: Vec<&Section> = project
        .sections
        .iter()
        .filter(|s| key(&s.name) == k)
        .collect();
    out.sort_by_key(|s| s.start);
    out
}

/// What laying a part (or one of its blocks) does to its track.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// Clips laid before and not edited since: taken away.
    pub remove: Vec<ClipId>,
    /// The new clips, sorted by start.
    pub insert: Vec<Clip>,
    /// The part's new list of laid clips (the edited ones kept in it).
    pub laid: Vec<LaidClip>,
    /// Clips edited by hand that stay as they are.
    pub kept: Vec<ClipId>,
    /// The roles the kit has no key for: their hits are left out.
    pub missing: Vec<Role>,
    /// Spans the plan left empty because something else is there (a clip made or edited by
    /// hand, a laid clip the user deleted): the block shows them.
    pub held: Vec<(Ticks, Ticks)>,
    /// Why the lay cannot be made (a locale key), when it cannot.
    pub refused: Option<&'static str>,
}

#[path = "drumsong_lay.rs"]
mod lay;
pub use lay::{crash_at, free_pieces, phrase_ends, plan, varied, Naming};

#[path = "drumsong_records.rs"]
mod records;
pub use records::{block_edits, holes, record_start, remove_command, rename_section, repair};

/// The kit map a track's drums are laid on: the one the Grooves panel places on too
/// ([`crate::drumgroove_kit::for_track`]), so a groove sounds the same from both.
pub fn kit_map(track: &crate::model::Track) -> crate::drumgroove_kit::KitMap {
    crate::drumgroove_kit::for_track(track)
}

/// `Command::SetDrumPart`: the part set whole (or taken away), kept sorted by track; the
/// inverse holds the old one.
pub fn set_part(
    project: &mut Project,
    track: TrackId,
    part: Option<Box<DrumPart>>,
) -> Result<crate::command::Command, crate::command::CommandError> {
    use crate::command::{Command, CommandError};
    // A part may always be taken away (a track gone in an older build left one behind).
    if part.is_some() && project.track(track).is_none() {
        return Err(CommandError::TrackNotFound(track));
    }
    if let Some(p) = &part {
        if p.track != track || !p.is_valid() {
            return Err(CommandError::InvalidValue("drum part".into()));
        }
    }
    let at = project.drum_parts.iter().position(|p| p.track == track);
    let old = match (at, part) {
        (Some(i), Some(p)) => Some(Box::new(std::mem::replace(&mut project.drum_parts[i], *p))),
        (Some(i), None) => Some(Box::new(project.drum_parts.remove(i))),
        (None, Some(p)) => {
            let i = project.drum_parts.partition_point(|q| q.track < track);
            project.drum_parts.insert(i, *p);
            None
        }
        (None, None) => None,
    };
    Ok(Command::SetDrumPart { track, part: old })
}

/// A track's part, if it has one.
pub fn part_of(project: &Project, track: TrackId) -> Option<&DrumPart> {
    project.drum_parts.iter().find(|p| p.track == track)
}

/// The one undo step that lays `part` (all its blocks, or the block `only`; the clips and
/// holes in `force` laid again even if edited by hand), named by `naming`: the clips taken
/// away and put in, and the part with its new records. `None` (with the plan saying why in
/// `refused`) when there is nothing to do or it cannot be done — an empty batch is never
/// made.
pub fn lay_command(
    project: &Project,
    part: &DrumPart,
    only: Option<&str>,
    force: &[ClipId],
    naming: &lay::Naming,
) -> (Option<crate::command::Command>, u64, Plan) {
    use crate::command::Command;
    let Some(track) = project.track(part.track) else {
        let p = Plan {
            refused: Some("drum_song.refused.track"),
            ..Plan::default()
        };
        return (None, project.next_id, p);
    };
    let map = kit_map(track);
    let (plan, next) = plan(project, part, only, force, &map, naming);
    if plan.refused.is_some() {
        return (None, project.next_id, plan);
    }
    let mut commands: Vec<Command> = plan
        .remove
        .iter()
        .map(|c| Command::RemoveClip {
            track: part.track,
            clip: *c,
        })
        .collect();
    commands.extend(plan.insert.iter().map(|c| Command::InsertClip {
        track: part.track,
        clip: Box::new(c.clone()),
    }));
    let mut new = part.clone();
    new.laid = plan.laid.clone();
    if commands.is_empty() && part_of(project, part.track) == Some(&new) {
        return (None, next, plan);
    }
    commands.push(Command::SetDrumPart {
        track: part.track,
        part: Some(Box::new(new)),
    });
    (
        Some(Command::Batch {
            label_key: "cmd.drum_part".into(),
            commands,
        }),
        next,
        plan,
    )
}

/// The style a new part starts in when the user has not chosen one.
pub const DEFAULT_STYLE: &str = "rock";
/// The most fills a block keeps to play in turn.
pub const MAX_FILLS: usize = 4;

/// A groove of `style` for a section `kind`: the calmest for an intro, a verse or an ending,
/// the busiest for a chorus, a pre-chorus or a bridge; a verse's when the style has none for
/// the kind, the default style's when the style has none at all.
pub fn pick_groove(
    lib: &crate::drumgroove_lib::GrooveLib,
    style: &str,
    kind: crate::drumgroove::SectionKind,
) -> Option<DrumGroove> {
    use crate::drumgroove::SectionKind as K;
    let busy = matches!(kind, K::Chorus | K::PreChorus | K::Bridge);
    for (s, k) in [
        (style, kind),
        (style, K::Verse),
        (DEFAULT_STYLE, kind),
        (DEFAULT_STYLE, K::Verse),
    ] {
        let list = lib.grooves_of(s, k);
        let g = if busy { list.last() } else { list.first() };
        if let Some(g) = g {
            return Some((*g).clone());
        }
    }
    lib.all().iter().find(|g| !g.is_fill()).cloned()
}

/// The fills a block plays at its phrases' ends: its style's of the length asked in the
/// song's metre, else any style's, the calmest first (at most [`MAX_FILLS`]).
pub fn fills_for(
    lib: &crate::drumgroove_lib::GrooveLib,
    style: &str,
    meter: crate::time::TimeSignature,
    length: FillLength,
) -> Vec<DrumGroove> {
    let len = length.ticks(meter);
    let mut out: Vec<DrumGroove> = lib
        .fills_of(style, meter, len)
        .into_iter()
        .cloned()
        .collect();
    if out.is_empty() {
        for s in lib.styles() {
            out.extend(lib.fills_of(&s, meter, len).into_iter().cloned());
            if out.len() >= MAX_FILLS {
                break;
            }
        }
    }
    out.truncate(MAX_FILLS);
    out
}

/// A seed from a block's name: the same name, the same choices.
pub fn seed_of(name: &str) -> u32 {
    (content_hash(&[])
        ^ key(name).bytes().fold(0x811c_9dc5u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x0100_0193)
        })) as u32
}

/// *Drum part from sections*: a block for every section name (in the song's order), each
/// the groove its name suggests in `style`, no *Vary*, no fills.
pub fn from_sections(
    project: &Project,
    track: TrackId,
    lib: &crate::drumgroove_lib::GrooveLib,
    style: &str,
) -> DrumPart {
    let mut secs: Vec<&Section> = project.sections.iter().collect();
    secs.sort_by_key(|s| s.start);
    let mut blocks: Vec<SongBlock> = Vec::new();
    for s in secs {
        if s.name.trim().is_empty() || blocks.iter().any(|b| key(&b.name) == key(&s.name)) {
            continue;
        }
        let kind = crate::drumgroove::SectionKind::from_section_name(&s.name)
            .unwrap_or(crate::drumgroove::SectionKind::Verse);
        let Some(groove) = pick_groove(lib, style, kind) else {
            continue;
        };
        let name: String = s.name.trim().chars().take(MAX_NAME).collect();
        blocks.push(SongBlock {
            seed: seed_of(&name),
            name,
            groove,
            vary: 0,
            fill: FillPlan::default(),
            fills: Vec::new(),
        });
        if blocks.len() == MAX_BLOCKS {
            break;
        }
    }
    DrumPart {
        track,
        blocks,
        laid: Vec::new(),
    }
}

#[cfg(test)]
#[path = "drumsong_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "drumsong_review_tests.rs"]
mod review_tests;
