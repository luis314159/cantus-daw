//! The playing profile of each instrument (round 45, ADR 0170): what the one piano roll offers
//! for a track — its techniques, whether a note takes a direction and a string, its continuous
//! expressions, its key names and its tools. Computed from the instrument (and a hosted
//! instrument's map), never stored.

use crate::inst::InstrumentKind;
use crate::instrument::InstrumentSpec;
use crate::play_profile::{tech, Group, NoteTech, TechId};
use crate::play_profile_map::TechMap;

/// The family a profile belongs to: what the roll's defaults follow (the strum tool for a
/// plucked instrument, the drum names for a kit).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    /// A synth, an organ, an electric piano: no techniques of its own.
    Plain,
    /// Arcus: the bowed string.
    Bowed,
    /// Exemplar's recorded strings (ADR 0158): the seven articulations and the bow.
    RecordedStrings,
    /// A guitar, a bass, a plucked string (Exemplar's plucks; a preset that says so).
    Plucked,
    /// Chorda: its pedals are controllers, not techniques.
    Piano,
    /// Pulsus, Tympanum, a sampled kit: key names, the drum grid's rows.
    Drums,
    /// A hosted instrument: what its map lists.
    Hosted,
}

/// A continuous expression the instrument answers.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Expression {
    /// The note's own bend, pressure and timbre (MPE, ADR 0080).
    NoteBend,
    NotePressure,
    NoteTimbre,
    /// The mod wheel (a bowed instrument's dynamic, a recorded string's crossfade).
    ModWheel,
    /// The sustain pedal; Chorda's soft and sostenuto pedals are CC 67 and 66.
    Sustain,
    SoftPedal,
    Sostenuto,
}

/// A tool the roll offers for this profile beyond the usual ones.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    /// The strum tool: a chord or a drawn line becomes a down or up strum.
    Strum,
}

/// A key's name (a drum piece, a pad).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyName {
    pub key: u8,
    pub name: String,
}

/// An instrument's playing profile (ADR 0170).
#[derive(Clone, Debug, PartialEq)]
pub struct PlayProfile {
    pub family: Family,
    /// The techniques it offers, in the order the brush shows them.
    pub techs: Vec<TechId>,
    /// A note takes a direction (the bow's, the pick's).
    pub dir: bool,
    /// How many strings a note may name (0: none).
    pub strings: u8,
    pub expressions: Vec<Expression>,
    /// Its keys' names (drums); empty for a pitched instrument.
    pub key_names: Vec<KeyName>,
    /// A key-switch zone the roll hides (a hosted map's keys), inclusive.
    pub hidden_keys: Option<(u8, u8)>,
    pub tools: Vec<Tool>,
    /// r45 fix-engine (review B-M2) — the tuning the instrument itself plays (Gravis's
    /// strings), when it has one; `None`: the standard one for its strings.
    pub tuning: Option<crate::tab::Tuning>,
}

/// What [`PlayProfile::keep`] dropped from a note: each technique, and whether the direction
/// or the string went with them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dropped {
    pub techs: Vec<TechId>,
    pub dir: bool,
    pub string: bool,
}

impl Dropped {
    pub fn is_empty(&self) -> bool {
        self.techs.is_empty() && !self.dir && !self.string
    }
    /// Add another note's to these (each technique once).
    pub fn merge(&mut self, other: &Dropped) {
        for t in &other.techs {
            if !self.techs.contains(t) {
                self.techs.push(*t);
            }
        }
        self.dir |= other.dir;
        self.string |= other.string;
    }
}

/// The bowed string's techniques: the seven articulations first (ADR 0158), then what round
/// 45 adds to Arcus (ADR 0171), then the bow (ADR 0162).
const BOWED: &[TechId] = &[
    tech::SUSTAIN,
    tech::LEGATO,
    tech::STACCATO,
    tech::SPICCATO,
    tech::PIZZICATO,
    tech::TREMOLO,
    tech::CHOP,
    tech::COL_LEGNO,
    tech::COL_LEGNO_TRATTO,
    tech::HARMONIC,
    tech::BOW_START_STRING,
    tech::BOW_START_AIR,
    tech::BOW_PART_FROG,
    tech::BOW_PART_MIDDLE,
    tech::BOW_PART_TIP,
    tech::BOW_PART_WHOLE,
];

/// Exemplar's recorded strings: what its zones can be marked with (ADR 0158).
const RECORDED: &[TechId] = &[
    tech::SUSTAIN,
    tech::LEGATO,
    tech::STACCATO,
    tech::SPICCATO,
    tech::PIZZICATO,
    tech::TREMOLO,
    tech::CHOP,
];

/// The plucked string's (ADR 0171): what Exemplar's guitar plays.
const PLUCKED: &[TechId] = &[
    tech::PALM_MUTE,
    tech::DEAD_NOTE,
    tech::HARMONIC,
    tech::HAMMER_ON,
    tech::PULL_OFF,
    tech::SLIDE,
    tech::BEND,
];

/// r47:drummer (ADR 0183) — a kit's: the four rudiments.
const DRUMS: &[TechId] = &[tech::FLAM, tech::DRAG, tech::RUFF, tech::ROLL];

impl PlayProfile {
    fn new(family: Family, techs: &[TechId]) -> PlayProfile {
        PlayProfile {
            family,
            techs: techs.to_vec(),
            dir: false,
            strings: 0,
            expressions: Vec::new(),
            key_names: Vec::new(),
            hidden_keys: None,
            tools: Vec::new(),
            tuning: None,
        }
    }

    /// r45 fix-engine (review B-M2) — the tuning a fretted part's tablature takes when its
    /// track names none: the instrument's own, else the standard one for its strings.
    pub fn default_tuning(&self) -> crate::tab::Tuning {
        self.tuning
            .clone()
            .unwrap_or_else(|| crate::tab::Tuning::standard(self.strings))
    }

    /// r45 fix-engine (review B-M2) — Gravis's String engine: a fretted bass of its 4–6
    /// strings in its tuning, the tab and the strum tool. It plays no technique (no palm mute,
    /// dead note, slide, harmonic …) and no stroke direction, so it offers none.
    pub fn fretted_bass(strings: u8, open_low_first: &[u8]) -> PlayProfile {
        let mut p = PlayProfile::new(Family::Plucked, &[]);
        p.strings = strings;
        p.expressions = vec![Expression::NoteBend, Expression::ModWheel];
        p.tools = vec![Tool::Strum];
        p.tuning = Some(crate::tab::Tuning {
            open: open_low_first.iter().rev().copied().collect(),
            capo: 0,
        });
        p
    }

    /// The plain profile: no techniques, the note's own expression.
    pub fn plain() -> PlayProfile {
        let mut p = PlayProfile::new(Family::Plain, &[]);
        p.expressions = vec![
            Expression::NoteBend,
            Expression::NotePressure,
            Expression::NoteTimbre,
            Expression::ModWheel,
            Expression::Sustain,
        ];
        p
    }

    pub fn bowed() -> PlayProfile {
        let mut p = PlayProfile::new(Family::Bowed, BOWED);
        p.dir = true;
        p.strings = 4;
        p.expressions = vec![Expression::ModWheel, Expression::NoteBend];
        p
    }

    pub fn recorded_strings() -> PlayProfile {
        let mut p = PlayProfile::new(Family::RecordedStrings, RECORDED);
        p.dir = true;
        p.expressions = vec![Expression::ModWheel];
        p
    }

    pub fn plucked() -> PlayProfile {
        let mut p = PlayProfile::new(Family::Plucked, PLUCKED);
        p.dir = true;
        p.strings = 6;
        p.expressions = vec![Expression::NoteBend, Expression::ModWheel];
        p.tools = vec![Tool::Strum];
        p
    }

    pub fn piano() -> PlayProfile {
        let mut p = PlayProfile::new(Family::Piano, &[]);
        p.expressions = vec![
            Expression::Sustain,
            Expression::SoftPedal,
            Expression::Sostenuto,
        ];
        p
    }

    pub fn drums(key_names: Vec<KeyName>) -> PlayProfile {
        // r47:drummer (ADR 0183) — every kit plays the drummer's rudiments: its own
        // articulation where it has one (Tympanum's flam and roll), else grace notes.
        let mut p = PlayProfile::new(Family::Drums, DRUMS);
        p.key_names = key_names;
        p
    }

    /// Whether it offers `id`.
    pub fn offers(&self, id: TechId) -> bool {
        self.techs.contains(&id)
    }

    /// The techniques it offers in one group, in the brush's order.
    pub fn in_group(&self, group: Group) -> impl Iterator<Item = TechId> + '_ {
        self.techs
            .iter()
            .copied()
            .filter(move |t| t.group() == group)
    }

    /// Its name for a key, when it names keys.
    pub fn key_name(&self, key: u8) -> Option<&str> {
        self.key_names
            .iter()
            .find(|k| k.key == key)
            .map(|k| k.name.as_str())
    }

    /// The one rule of copy and paste between instruments (ADR 0170): what of `n` this
    /// profile keeps, and what it drops (reported, never silent).
    pub fn keep(&self, n: &NoteTech) -> (Option<NoteTech>, Dropped) {
        let mut kept = NoteTech::EMPTY;
        let mut dropped = Dropped::default();
        for t in n.iter() {
            if self.offers(t.id) {
                kept = kept.with(t);
            } else {
                dropped.techs.push(t.id);
            }
        }
        if n.dir.is_some() {
            if self.dir {
                kept.dir = n.dir;
            } else {
                dropped.dir = true;
            }
        }
        if let Some(s) = n.string {
            if s <= self.strings {
                kept.string = Some(s);
            } else {
                dropped.string = true;
            }
        }
        (kept.non_empty(), dropped)
    }
}

/// r47:drummer (ADR 0183) — a track's playing profile: its instrument's ([`profile_of`]),
/// and for a track the user plays as a kit (its keys named in the drum grid) on an
/// instrument that is not one — a hosted kit, a General MIDI module — the drummer's
/// rudiments too (played as grace notes, or as the hosted map has them) and those names.
pub fn track_profile(track: &crate::model::Track) -> PlayProfile {
    let mut p = profile_of(&track.instrument, track.tech_map.as_deref());
    if p.family != Family::Drums && !track.score.drum_names.is_empty() {
        for &t in DRUMS {
            if !p.offers(t) {
                p.techs.push(t);
            }
        }
        for d in &track.score.drum_names {
            if p.key_name(d.key).is_none() {
                p.key_names.push(KeyName {
                    key: d.key,
                    name: d.name.clone(),
                });
            }
        }
    }
    p
}

/// Exemplar's `profile` value (schema 93): 0 finds it from the zones, else the family.
pub const EXEMPLAR_PROFILE_KEY: &str = "profile";

/// The built-in sources that are plucked strings (`z{n}.gen`: Exemplar's `pluck_c2`, `_c4`,
/// `_c6`, and round 48's `nylon_c2` … `_c6`).
const PLUCK_GENS: [f32; 8] = [6.0, 7.0, 8.0, 22.0, 23.0, 24.0, 25.0, 26.0];

/// The track's playing profile: from its instrument, and for a hosted one its map.
pub fn profile_of(spec: &InstrumentSpec, map: Option<&TechMap>) -> PlayProfile {
    match spec {
        InstrumentSpec::Firmus(_) => PlayProfile::plain(),
        InstrumentSpec::Pulsus(k) => PlayProfile::drums(
            k.pads
                .iter()
                .map(|p| KeyName {
                    key: p.pitch,
                    name: p.name.clone(),
                })
                .collect(),
        ),
        InstrumentSpec::External(_) => match map {
            Some(m) => m.profile(),
            None => {
                let mut p = PlayProfile::plain();
                p.family = Family::Hosted;
                p
            }
        },
        InstrumentSpec::Native(n) => match n.kind {
            InstrumentKind::BowedString => PlayProfile::bowed(),
            InstrumentKind::Chorda => PlayProfile::piano(),
            // r45 fix-engine (review B-M2): Gravis's String engine is a fretted bass.
            InstrumentKind::Bass if gravis_strings(n) => {
                use crate::inst::bass::PARAMS;
                let get = |k: &str| {
                    n.params.get(k).copied().unwrap_or_else(|| {
                        PARAMS
                            .iter()
                            .find(|p| p.key == k)
                            .map_or(0.0, |p| p.default)
                    })
                };
                let strings = (get("str.strings").round() as usize).clamp(4, 6);
                let open = cantus_dsp::gravis::string::open_strings(
                    strings,
                    get("str.tuning").round().max(0.0) as usize,
                );
                let keys: Vec<u8> = open[..strings]
                    .iter()
                    .map(|k| k.round().clamp(0.0, 127.0) as u8)
                    .collect();
                PlayProfile::fretted_bass(strings as u8, &keys)
            }
            InstrumentKind::AcousticDrums => PlayProfile::drums(gm_names()),
            InstrumentKind::Sampler => {
                let said = n.params.get(EXEMPLAR_PROFILE_KEY).copied().unwrap_or(0.0);
                match said as i32 {
                    1 => PlayProfile::plain(),
                    2 => PlayProfile::plucked(),
                    3 => PlayProfile::recorded_strings(),
                    4 => PlayProfile::drums(gm_names()),
                    _ => exemplar_found(n),
                }
            }
            _ => PlayProfile::plain(),
        },
    }
}

/// r45 fix-engine — Gravis plays its String engine (`engine` 2).
fn gravis_strings(n: &crate::inst::NativeSpec) -> bool {
    n.params.get("engine").copied().unwrap_or(0.0).round() as i32 == 2
}

/// Exemplar's profile found from its zones: articulations make it recorded strings, the
/// built-in plucks a plucked string.
fn exemplar_found(n: &crate::inst::NativeSpec) -> PlayProfile {
    let zone_key = |k: &str, suffix: &str| {
        k.strip_prefix('z')
            .and_then(|r| r.split_once('.'))
            .is_some_and(|(i, s)| s == suffix && i.parse::<u32>().is_ok())
    };
    let marked = n
        .params
        .iter()
        .any(|(k, v)| zone_key(k, "art") && *v != 0.0);
    if marked {
        return PlayProfile::recorded_strings();
    }
    let plucked = n
        .params
        .iter()
        .any(|(k, v)| zone_key(k, "gen") && PLUCK_GENS.contains(v));
    if plucked {
        return PlayProfile::plucked();
    }
    PlayProfile::plain()
}

/// General MIDI's drum names, keys 35–81.
fn gm_names() -> Vec<KeyName> {
    (35u8..=81)
        .map(|key| KeyName {
            key,
            name: crate::pads::import::gm_name(key).to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inst::NativeSpec;
    use crate::note_art::Bow;
    use crate::play_profile::Tech;

    fn native(kind: InstrumentKind) -> InstrumentSpec {
        InstrumentSpec::Native(NativeSpec::new(kind))
    }

    #[test]
    fn each_native_instrument_has_its_profile() {
        assert_eq!(
            profile_of(&native(InstrumentKind::BowedString), None).family,
            Family::Bowed
        );
        assert_eq!(
            profile_of(&native(InstrumentKind::Chorda), None).family,
            Family::Piano
        );
        let t = profile_of(&native(InstrumentKind::AcousticDrums), None);
        assert_eq!(t.family, Family::Drums);
        assert_eq!(t.key_name(36), Some("Bass Drum"));
        assert_eq!(t.key_name(42), Some("Closed Hi-Hat"));
        for k in [
            InstrumentKind::Wavetable,
            InstrumentKind::Analog,
            InstrumentKind::Fm,
            InstrumentKind::Bass,
            InstrumentKind::ElectricPiano,
            InstrumentKind::Organ,
            InstrumentKind::Resonator,
        ] {
            let p = profile_of(&native(k), None);
            assert_eq!(p.family, Family::Plain, "{k:?}");
            assert!(p.techs.is_empty());
        }
        let pulsus = profile_of(&InstrumentSpec::Pulsus(Default::default()), None);
        assert_eq!(pulsus.family, Family::Drums);
        // Arcus offers the seven articulations, col legno and the harmonic, and a bow.
        let a = profile_of(&native(InstrumentKind::BowedString), None);
        for t in [
            tech::PIZZICATO,
            tech::CHOP,
            tech::COL_LEGNO,
            tech::HARMONIC,
            tech::BOW_START_AIR,
        ] {
            assert!(a.offers(t), "{t:?}");
        }
        assert!(!a.offers(tech::PALM_MUTE));
        assert!(a.dir && a.strings == 4);
    }

    #[test]
    fn exemplar_finds_its_profile_from_its_zones_or_is_told() {
        let mut n = NativeSpec::new(InstrumentKind::Sampler);
        assert_eq!(exemplar_found(&n).family, Family::Plain);
        n.params.insert("z0.gen".into(), 7.0); // pluck_c4
        assert_eq!(exemplar_found(&n).family, Family::Plucked);
        n.params.insert("z1.art".into(), 5.0); // pizzicato zones: recorded strings
        assert_eq!(exemplar_found(&n).family, Family::RecordedStrings);
        n.params.insert(EXEMPLAR_PROFILE_KEY.into(), 2.0);
        let p = profile_of(&InstrumentSpec::Native(n), None);
        assert_eq!(p.family, Family::Plucked);
        assert!(p.tools.contains(&Tool::Strum));
        for t in [
            tech::PALM_MUTE,
            tech::DEAD_NOTE,
            tech::HARMONIC,
            tech::SLIDE,
            tech::BEND,
            tech::HAMMER_ON,
            tech::PULL_OFF,
        ] {
            assert!(p.offers(t), "{t:?}");
        }
    }

    /// The one rule of copy and paste (ADR 0170): what the target offers stays, the rest is
    /// reported.
    #[test]
    fn a_note_pasted_on_another_instrument_keeps_what_it_offers_and_reports_the_rest() {
        let mut guitar = NoteTech::of(tech::PALM_MUTE)
            .with(Tech::of(tech::HARMONIC))
            .with(Tech::with(tech::BEND, 200));
        guitar.dir = Some(Bow::Down);
        guitar.string = Some(6);
        let (kept, dropped) = PlayProfile::bowed().keep(&guitar);
        let kept = kept.expect("the harmonic stays");
        assert!(kept.has(tech::HARMONIC));
        assert_eq!(kept.dir, Some(Bow::Down));
        assert_eq!(kept.string, None, "a violin has four strings");
        assert_eq!(dropped.techs, vec![tech::PALM_MUTE, tech::BEND]);
        assert!(dropped.string && !dropped.dir);
        let (kept, dropped) = PlayProfile::piano().keep(&guitar);
        assert_eq!(kept, None);
        assert_eq!(dropped.techs.len(), 3);
        assert!(dropped.dir && dropped.string);
        let (kept, dropped) = PlayProfile::plucked().keep(&guitar);
        assert_eq!(kept, Some(guitar));
        assert!(dropped.is_empty());
        let mut all = Dropped::default();
        all.merge(&dropped);
        all.merge(&PlayProfile::piano().keep(&guitar).1);
        all.merge(&PlayProfile::piano().keep(&guitar).1);
        assert_eq!(all.techs.len(), 3, "each technique reported once");
    }

    /// r47:drummer — a hosted kit whose keys the user named plays the rudiments; a hosted
    /// synth with no names does not; a native kit keeps its own names first.
    #[test]
    fn a_track_named_as_a_kit_offers_the_rudiments() {
        let mut p = crate::Project::new("t");
        let mut t = p.make_track("Kit");
        t.instrument = native(InstrumentKind::Sampler);
        assert!(track_profile(&t).techs.is_empty());
        t.score.drum_names.push(crate::notation::DrumName {
            key: 38,
            name: "Snare".into(),
        });
        let k = track_profile(&t);
        assert_eq!(k.family, Family::Plain);
        assert!(DRUMS.iter().all(|d| k.offers(*d)));
        assert_eq!(k.key_name(38), Some("Snare"));
        t.instrument = native(InstrumentKind::AcousticDrums);
        let own = track_profile(&t);
        assert_eq!(own.techs, DRUMS);
        assert_eq!(
            own.key_name(38),
            profile_of(&t.instrument, None).key_name(38)
        );
    }
}
