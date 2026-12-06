//! r45 fix-engine — the piano roll's first integrated review (`docs/round45/review-roll-1.md`):
//! A-M5 (a track's own technique keeps its map's group) and B-M2's model side (Gravis's String
//! engine is a fretted bass).

use cantus_core::inst::NativeSpec;
use cantus_core::play_profile::{tech, Group, NoteTech, Tech, TechId};
use cantus_core::play_profile_inst::{profile_of, Family, Tool};
use cantus_core::play_profile_map::{OwnTech, TechMap, TechMapEntry, TechOut};
use cantus_core::*;

// ---- A-M5: a track's own technique in its map's group ----

#[test]
fn a_track_s_own_technique_keeps_its_group() {
    let colour = TechId::own(Group::Colour, 0);
    let stroke = TechId::own(Group::Stroke, 1);
    assert_eq!(colour.group(), Group::Colour);
    assert_eq!(stroke.group(), Group::Stroke);
    assert!(colour.is_user() && stroke.is_user());
    // A Cantus stroke, an own stroke and an own colour: the colour combines with either.
    let n = NoteTech::of(tech::STACCATO).with(Tech::of(colour));
    assert!(n.has(tech::STACCATO) && n.has(colour));
    let n = n.with(Tech::of(stroke));
    assert!(n.has(stroke) && n.has(colour) && !n.has(tech::STACCATO));
    // Stored by name and read back in the same group.
    let words = n.words();
    assert_eq!(NoteTech::from_words(&words).unwrap(), n);
    // The words of round 45's first maps (group stroke) still mean the same technique.
    assert_eq!(TechId::parse("user:3"), Some(TechId::own(Group::Stroke, 3)));
}

#[test]
fn a_map_s_own_technique_and_its_id_agree_on_the_group() {
    let map = |n: u16, group: Group| TechMap {
        entries: vec![TechMapEntry {
            tech: TechId::user(n),
            out: vec![TechOut::Cc { cc: 1, value: 1 }],
        }],
        own: vec![OwnTech {
            n,
            name: "Sordino".into(),
            group: group as u8,
        }],
        ..TechMap::default()
    };
    let colour = TechId::own(Group::Colour, 0);
    assert!(map(colour.0 & 0x3FFF, Group::Colour).check().is_ok());
    assert!(
        map(0, Group::Colour).check().is_err(),
        "a colour stored under a stroke's number"
    );
}

// ---- B-M2: Gravis's String engine is a fretted bass ----

#[test]
fn gravis_s_string_engine_offers_the_tab_and_nothing_it_does_not_play() {
    let mut spec = NativeSpec::new(InstrumentKind::Bass);
    let synth = profile_of(&InstrumentSpec::Native(spec.clone()), None);
    assert_eq!(
        synth.family,
        Family::Plain,
        "the 808 engine is no fretted bass"
    );
    spec.set("engine", 2.0);
    let p = profile_of(&InstrumentSpec::Native(spec.clone()), None);
    assert_eq!(p.family, Family::Plucked);
    assert_eq!(p.strings, 4);
    assert!(p.tools.contains(&Tool::Strum));
    assert_eq!(
        p.default_tuning().open,
        vec![43, 38, 33, 28],
        "G D A E, string 1 first"
    );
    // Gravis plays no palm mute, dead note, slide or any other technique: none offered.
    assert!(p.techs.is_empty(), "{:?}", p.techs);
    assert!(!p.dir, "nor a direction");
    // Five strings, dropped: B0 a tone down.
    spec.set("str.strings", 5.0);
    spec.set("str.tuning", 1.0);
    let p = profile_of(&InstrumentSpec::Native(spec), None);
    assert_eq!(p.strings, 5);
    assert_eq!(p.default_tuning().open, vec![43, 38, 33, 28, 21]);
}
