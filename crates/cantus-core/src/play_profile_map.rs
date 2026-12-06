//! A hosted instrument's technique map (round 45, ADR 0170; schema 92): what the user makes —
//! or an import builds — so a library's key-switches, CCs and programs answer the note's
//! techniques. Stored with the track (`Track::tech_map`); set by `Command::SetTechMap`.

use crate::command::{Command, CommandError};
use crate::model::{Project, TrackId};
use crate::play_profile::{Group, NoteTech, TechId};
use crate::play_profile_inst::{Family, PlayProfile};
use serde::{Deserialize, Serialize};

/// One message sent before a note.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum TechOut {
    /// A key-switch: the key pressed (and released at once) with its velocity.
    Key { key: u8, velocity: u8 },
    /// A controller and its value.
    Cc { cc: u8, value: u8 },
    /// A program change.
    Program { program: u8 },
}

impl TechOut {
    pub fn is_valid(&self) -> bool {
        match *self {
            TechOut::Key { key, velocity } => key < 128 && (1..128).contains(&velocity),
            TechOut::Cc { cc, value } => cc < 120 && value < 128,
            TechOut::Program { program } => program < 128,
        }
    }
}

/// At most this many messages per technique (Logic's articulation sets send three).
pub const MAX_OUTS: usize = 3;
/// At most this many techniques in one map (the snapshot's fixed table).
pub const MAX_ENTRIES: usize = 64;
/// At most this many of the track's own techniques.
pub const MAX_OWN: usize = 32;

/// What one technique sends.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TechMapEntry {
    #[serde(with = "tech_name")]
    pub tech: TechId,
    pub out: Vec<TechOut>,
}

/// One of the track's own techniques: a library's articulation Cantus has no name for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnTech {
    /// Its number: the technique is `TechId::user(n)`.
    /// Bits 13–11 are its group, the same as [`Self::group`] (r45 fix-engine, A-M5:
    /// `TechId::own(group, k)` makes it).
    pub n: u16,
    pub name: String,
    #[serde(default = "stroke")]
    pub group: u8,
}

fn stroke() -> u8 {
    Group::Stroke as u8
}

/// A hosted instrument's map.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TechMap {
    /// What each technique sends, in the order the brush shows them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entries: Vec<TechMapEntry>,
    /// What a note without a technique of the map sends (the ordinario), when it differs
    /// from the last sent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub default: Vec<TechOut>,
    /// The track's own techniques.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub own: Vec<OwnTech>,
    /// The keys the roll hides (the library's key-switch zone), inclusive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden_keys: Option<(u8, u8)>,
}

impl TechMap {
    /// The profile it gives: the techniques it maps, in its order.
    pub fn profile(&self) -> PlayProfile {
        let mut p = PlayProfile::plain();
        p.family = Family::Hosted;
        p.techs = self.entries.iter().map(|e| e.tech).collect();
        p.hidden_keys = self.hidden_keys;
        p
    }

    /// The name the map gives one of its own techniques.
    pub fn own_name(&self, id: TechId) -> Option<&str> {
        id.is_user()
            .then(|| self.own.iter().find(|o| TechId::user(o.n) == id))
            .flatten()
            .map(|o| o.name.as_str())
    }

    /// What a note with these techniques sends: the first entry, in the map's order, the note
    /// holds — so a map orders its combinations first — else the default.
    pub fn outs_for(&self, n: Option<&NoteTech>) -> &[TechOut] {
        n.and_then(|n| self.entries.iter().find(|e| n.has(e.tech)))
            .map_or(&self.default[..], |e| &e.out[..])
    }

    /// Why it cannot be stored, if it cannot.
    pub fn check(&self) -> Result<(), String> {
        if self.entries.len() > MAX_ENTRIES || self.own.len() > MAX_OWN {
            return Err("too many techniques".into());
        }
        let outs_ok = |o: &[TechOut]| o.len() <= MAX_OUTS && o.iter().all(TechOut::is_valid);
        if !outs_ok(&self.default) {
            return Err("bad default".into());
        }
        for (i, e) in self.entries.iter().enumerate() {
            if e.tech.is_none() || !outs_ok(&e.out) {
                return Err("bad entry".into());
            }
            if self.entries[..i].iter().any(|o| o.tech == e.tech) {
                return Err("a technique mapped twice".into());
            }
            if e.tech.is_user() && self.own_name(e.tech).is_none() {
                return Err("an own technique without a name".into());
            }
        }
        for (i, o) in self.own.iter().enumerate() {
            if o.n >= 0x4000 || o.group as usize >= crate::play_profile::GROUPS {
                return Err("bad own technique".into());
            }
            // r45 fix-engine (review A-M5): its number carries its group (`TechId::own`).
            if TechId::user(o.n).group() as u8 != o.group {
                return Err("an own technique whose number is of another group".into());
            }
            if self.own[..i].iter().any(|p| p.n == o.n) {
                return Err("an own technique twice".into());
            }
        }
        if let Some((lo, hi)) = self.hidden_keys {
            if lo > hi || hi > 127 {
                return Err("bad key-switch zone".into());
            }
        }
        Ok(())
    }
}

/// A technique stored by its name.
mod tech_name {
    use super::TechId;
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(id: &TechId, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&id.name())
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<TechId, D::Error> {
        let name = String::deserialize(d)?;
        TechId::parse(&name)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown technique: {name}")))
    }
}

/// Apply `Command::SetTechMap`: the track's map as given (`None` removes it); refused for a
/// track that is not there or a map that cannot be stored. The inverse holds the old one.
pub(crate) fn apply(
    project: &mut Project,
    track: TrackId,
    map: Option<Box<TechMap>>,
) -> Result<Command, CommandError> {
    if let Some(m) = &map {
        m.check().map_err(CommandError::InvalidValue)?;
    }
    let t = project
        .track_mut(track)
        .ok_or(CommandError::TrackNotFound(track))?;
    let old = std::mem::replace(&mut t.tech_map, map);
    Ok(Command::SetTechMap { track, map: old })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play_profile::{tech, Tech};

    fn map() -> TechMap {
        TechMap {
            entries: vec![
                TechMapEntry {
                    tech: tech::PIZZICATO,
                    out: vec![TechOut::Key {
                        key: 25,
                        velocity: 100,
                    }],
                },
                TechMapEntry {
                    tech: TechId::user(0),
                    out: vec![TechOut::Cc { cc: 32, value: 12 }],
                },
            ],
            default: vec![TechOut::Key {
                key: 24,
                velocity: 100,
            }],
            own: vec![OwnTech {
                n: 0,
                name: "Tremolo muted".into(),
                group: Group::Stroke as u8,
            }],
            hidden_keys: Some((24, 35)),
        }
    }

    #[test]
    fn a_map_says_what_each_note_sends_and_round_trips() {
        let m = map();
        assert_eq!(m.check(), Ok(()));
        let pizz = NoteTech::of(tech::PIZZICATO).with(Tech::of(tech::HARMONIC));
        assert_eq!(
            m.outs_for(Some(&pizz)),
            &[TechOut::Key {
                key: 25,
                velocity: 100
            }]
        );
        assert_eq!(m.outs_for(None), &m.default[..]);
        assert_eq!(
            m.outs_for(Some(&NoteTech::of(tech::STACCATO))),
            &m.default[..]
        );
        assert_eq!(m.own_name(TechId::user(0)), Some("Tremolo muted"));
        let p = m.profile();
        assert_eq!(p.family, Family::Hosted);
        assert_eq!(p.techs, vec![tech::PIZZICATO, TechId::user(0)]);
        assert_eq!(p.hidden_keys, Some((24, 35)));
        let json = serde_json::to_string(&m).unwrap();
        assert!(json.contains(r#""tech":"pizzicato""#) && json.contains(r#""tech":"user:0""#));
        assert_eq!(serde_json::from_str::<TechMap>(&json).unwrap(), m);
    }

    #[test]
    fn a_map_that_cannot_be_stored_is_refused() {
        let mut m = map();
        m.entries.push(m.entries[0].clone());
        assert!(m.check().is_err(), "a technique mapped twice");
        let mut m = map();
        m.own.clear();
        assert!(m.check().is_err(), "an own technique without a name");
        let mut m = map();
        m.default = vec![TechOut::Key {
            key: 128,
            velocity: 1,
        }];
        assert!(m.check().is_err());
        let mut m = map();
        m.entries[0].out = vec![TechOut::Program { program: 1 }; 4];
        assert!(m.check().is_err(), "four messages");
        let mut m = map();
        m.hidden_keys = Some((40, 30));
        assert!(m.check().is_err());
    }
}
