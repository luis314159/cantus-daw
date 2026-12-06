//! r45 fix-engine — the roll's second review, E3: a technique map stored by a round-45 build
//! before A-M5 (an own technique's number said nothing of its group: `OwnTech { n: 0, group:
//! colour }`) loads repaired — the technique renumbered into its group, and the track's
//! entries, notes and live zone following it — so the map is one `SetTechMap` accepts. A
//! hand-made schema-94 song, as those builds wrote it.

use cantus_core::play_profile::{Group, TechId};
use cantus_core::play_profile_map::{OwnTech, TechMap, TechMapEntry, TechOut};
use cantus_core::*;

#[test]
fn an_old_map_s_own_techniques_are_renumbered_into_their_group_on_load() {
    let mut p = Project::new("old map");
    let mut t = p.make_track("Library");
    t.instrument =
        InstrumentSpec::External(ExternalPlugin::new(PluginFormat::Clap, "test.lib", "Lib"));
    let mut c = p.make_clip("line", Ticks::ZERO, Ticks::beats(1));
    c.notes.push(p.make_note(Ticks::ZERO, Ticks(100), 60, 100));
    t.clips.push(c);
    t.score.live = Some(cantus_core::notation::LiveTech {
        keys: vec![cantus_core::notation::LiveKey {
            key: 0,
            tech: Some("user:0".into()),
        }],
        pedal: Some(cantus_core::notation::LivePedal {
            cc: 64,
            tech: "user:1".into(),
        }),
    });
    p.tracks.push(t);
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("old.cantus");
    cantus_project::save(&p, &path, "test").unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let mut json: serde_json::Value = serde_json::from_str(&text).unwrap();
    // As an r45 build before A-M5 wrote it: own 0 a colour ("Sordino", Cubase group 1), own 1
    // a stroke; the note holds both.
    json["schema_version"] = serde_json::json!(94);
    let track = &mut json["project"]["tracks"][0];
    track["tech_map"] = serde_json::json!({
        "entries": [
            {"tech": "user:0", "out": [{"kind": "key", "key": 25, "velocity": 100}]},
            {"tech": "user:1", "out": [{"kind": "key", "key": 26, "velocity": 100}]}
        ],
        "own": [
            {"n": 0, "name": "Sordino", "group": 1},
            {"n": 1, "name": "Octave runs", "group": 0}
        ]
    });
    track["clips"][0]["notes"][0]["tech"] = serde_json::json!(["user:0"]);
    let r = cantus_project::parse(&serde_json::to_string(&json).unwrap(), false)
        .unwrap_or_else(|e| panic!("{e}"));
    let t = &r.file.project.tracks[0];
    let map = t.tech_map.as_deref().expect("the map");
    let colour = TechId::own(Group::Colour, 0);
    let stroke = TechId::own(Group::Stroke, 1);
    assert_eq!(
        map.own,
        vec![
            OwnTech {
                n: colour.0 & 0x3FFF,
                name: "Sordino".into(),
                group: Group::Colour as u8
            },
            OwnTech {
                n: 1,
                name: "Octave runs".into(),
                group: Group::Stroke as u8
            },
        ]
    );
    assert_eq!(
        map.entries,
        vec![
            TechMapEntry {
                tech: colour,
                out: vec![TechOut::Key {
                    key: 25,
                    velocity: 100
                }]
            },
            TechMapEntry {
                tech: stroke,
                out: vec![TechOut::Key {
                    key: 26,
                    velocity: 100
                }]
            },
        ]
    );
    assert!(map.check().is_ok(), "{:?}", map.check());
    let note = t.clips[0].notes[0].tech.expect("its technique");
    assert!(note.has(colour) && note.get(Group::Colour).is_some_and(|t| t.id == colour));
    let live = t.score.live.as_ref().unwrap();
    assert_eq!(live.keys[0].tech.as_deref(), Some(colour.name().as_str()));
    assert_eq!(live.pedal.as_ref().unwrap().tech, stroke.name());
    // The map a command stores: accepted as loaded.
    let mut q = r.file.project.clone();
    let id = q.tracks[0].id;
    let again: Option<Box<TechMap>> = q.tracks[0].tech_map.clone();
    assert!(Command::SetTechMap {
        track: id,
        map: again
    }
    .apply(&mut q)
    .is_ok());
}
