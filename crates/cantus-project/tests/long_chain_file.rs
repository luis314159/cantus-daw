//! r47:inserts — a chain past ten in the project file (schema 101, ADR 0181): the v101
//! fixture opens with its twelve inserts in order, a chain of 32 saves and opens whole, a
//! project of ten round-trips as before, and an older file opens unchanged.

use cantus_core::*;

fn fixtures() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn open(name: &str) -> Project {
    let text = std::fs::read_to_string(fixtures().join(name)).unwrap();
    cantus_project::parse(&text, true)
        .unwrap_or_else(|e| panic!("{name}: {e}"))
        .file
        .project
}

fn round_trip(p: &Project) -> Project {
    let text = cantus_project::ProjectFile::wrap(p.clone(), "test")
        .unwrap()
        .to_json()
        .unwrap();
    assert!(text.contains(&format!(
        "\"schema_version\": {}",
        cantus_project::SCHEMA_VERSION
    )));
    cantus_project::parse(&text, true).unwrap().file.project
}

// The schema that carries long chains (ADR 0181 §3), held at compile time.
const _: () = assert!(cantus_project::SCHEMA_VERSION >= 101);

#[test]
fn the_v101_fixture_opens_with_its_twelve_inserts() {
    let p = open("v101.cantus");
    let s = p
        .strips
        .iter()
        .find(|s| s.name == "Long chain")
        .expect("the fixture's long chain");
    assert_eq!(s.effects.len(), 12);
    let kinds: Vec<EffectKind> = s.effects.iter().map(|e| e.spec.kind).collect();
    assert_eq!(
        &kinds[8..],
        [
            EffectKind::Eq,
            EffectKind::Compressor,
            EffectKind::Saturator,
            EffectKind::Delay
        ]
    );
    assert!(s.effects[10].bypass);
    assert_eq!(s.effects[11].mix, 0.5);
    // And it plays straight to the interface's outputs 3-4 (ADR 0181 §7); every other
    // strip of the fixture to its output, as before.
    assert_eq!(s.device_out, Some(cantus_core::DeviceOut::stereo(2)));
    assert!(p
        .strips
        .iter()
        .filter(|o| o.id != s.id)
        .all(|o| o.device_out.is_none()));
}

#[test]
fn a_device_output_saves_and_opens_and_older_files_have_none() {
    let mut p = Project::new("Outs");
    let strip = p.strips[0].id;
    Command::SetStripDeviceOut {
        id: strip,
        out: Some(cantus_core::DeviceOut::mono(5)),
    }
    .apply(&mut p)
    .unwrap();
    let text = cantus_project::to_string(&p).unwrap();
    let back = cantus_project::parse(&text, true).unwrap().file.project;
    assert_eq!(
        back.strip(strip).unwrap().device_out,
        Some(cantus_core::DeviceOut::mono(5))
    );
    let v100 = open("v100.cantus");
    assert!(v100.strips.iter().all(|s| s.device_out.is_none()));
}

#[test]
fn a_chain_of_thirty_two_saves_and_opens_whole() {
    let mut p = Project::new("Long");
    let strip = p.strips[0].id;
    for i in 0..32 {
        let mut slot = p.make_effect(if i % 2 == 0 {
            EffectKind::Saturator
        } else {
            EffectKind::Limiter
        });
        slot.bypass = i == 30;
        p.strip_mut(strip).unwrap().effects.push(slot);
    }
    for i in 0..16 {
        let slot = p.make_effect(if i % 2 == 0 {
            EffectKind::Eq
        } else {
            EffectKind::Compressor
        });
        p.master.effects.push(slot);
    }
    assert_eq!(round_trip(&p), p);
}

#[test]
fn a_project_of_ten_round_trips_and_an_older_file_opens_unchanged() {
    let mut p = Project::new("Ten");
    let strip = p.strips[0].id;
    for _ in 0..MAX_INSERTS.min(10) {
        let slot = p.make_effect(EffectKind::Delay);
        p.strip_mut(strip).unwrap().effects.push(slot);
    }
    assert_eq!(round_trip(&p), p);
    // The last file before round 47: its chains as they were (its fixture's side-round
    // strip already holds twenty, written straight into the model).
    let old = open("v100.cantus");
    assert!(old.strips.iter().all(|s| s.name != "Long chain"));
    let chains = |p: &Project| -> Vec<Vec<EffectSlot>> {
        p.strips
            .iter()
            .map(|s| s.effects.clone())
            .chain(std::iter::once(p.master.effects.clone()))
            .collect()
    };
    assert_eq!(chains(&round_trip(&old)), chains(&old));
}
