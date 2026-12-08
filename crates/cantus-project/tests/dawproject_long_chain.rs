//! r47:inserts — DAWproject past ten inserts (ADR 0181). A Cantus strip of 32 inserts goes
//! out valid against the official schema and comes back whole, in order, with its
//! switches; a file from another application (the format's own README example, Bitwig
//! Studio 5.0, with a vocal chain of fourteen devices and a master of eleven) is read device
//! by device past the tenth — what Cantus keeps kept, every other one named in the report,
//! none cut by a count.

mod support;
use cantus_core::*;
use cantus_project::dawproject::{self, zip::ZipWriter};
use support::xsd::Schema;

fn project_xsd() -> Schema {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/dawproject/");
    Schema::parse(&std::fs::read_to_string(format!("{dir}Project.xsd")).unwrap())
}

/// A song with one track whose strip carries 32 inserts of eight kinds, set, one bypassed
/// past the tenth and one at half mix.
fn long_song() -> Project {
    let mut p = Project::new("Long chain");
    let t = p.make_track("Vocal");
    let strip = t.strip.unwrap();
    p.tracks.push(t);
    let kinds = [
        EffectKind::Eq,
        EffectKind::Compressor,
        EffectKind::Saturator,
        EffectKind::Delay,
        EffectKind::Gate,
        EffectKind::Limiter,
        EffectKind::DeEsser,
        EffectKind::Stereo,
    ];
    for i in 0..32 {
        let mut slot = p.make_effect(kinds[i % kinds.len()]);
        if slot.spec.kind == EffectKind::Saturator {
            slot.spec.set("drive", 1.0 + i as f32 / 4.0);
        }
        slot.bypass = i == 20;
        slot.mix = if i == 25 { 0.5 } else { 1.0 };
        p.strip_mut(strip).unwrap().effects.push(slot);
    }
    p
}

/// What a chain is, to compare: each insert's kind, settings, switch and mix.
fn chain_view(p: &Project, track: usize) -> Vec<(EffectKind, String, bool, f32)> {
    let strip = p.tracks[track].strip.unwrap();
    p.strip(strip)
        .unwrap()
        .effects
        .iter()
        .map(|e| {
            let mut params: Vec<_> = e.spec.params.iter().collect();
            params.sort_by(|a, b| a.0.cmp(b.0));
            (e.spec.kind, format!("{params:?}"), e.bypass, e.mix)
        })
        .collect()
}

#[test]
fn a_strip_of_thirty_two_inserts_goes_out_valid_and_comes_back_whole() {
    let before = long_song();
    let parts = dawproject::write::parts(&before, "0.1.0");
    let errors = project_xsd().validate(&parts.project_xml);
    assert!(errors.is_empty(), "project.xml:\n{}", errors.join("\n"));
    let doc = roxmltree::Document::parse(&parts.project_xml).unwrap();
    let devices = doc
        .descendants()
        .find(|n| n.has_tag_name("Devices"))
        .expect("the vocal's devices");
    let written = devices
        .children()
        .filter(|d| d.attribute("deviceRole") == Some("audioFX"))
        .filter(|d| {
            d.attribute("deviceID")
                .is_some_and(|i| i.starts_with("cantus."))
        })
        .count();
    assert_eq!(written, 32, "every insert a device");

    let back = dawproject::import(&dawproject::export(&before, "0.1.0").bytes).unwrap();
    assert!(
        !back.report.has("interop.report.d_device"),
        "none left out: {:?}",
        back.report.dropped_items().collect::<Vec<_>>()
    );
    assert_eq!(chain_view(&back.project, 0), chain_view(&before, 0));
}

/// The fixture in an archive, as the other application zips it (state files included).
fn archive() -> Vec<u8> {
    let xml = include_str!("fixtures/dawproject/long-chain.xml");
    let mut z = ZipWriter::new();
    z.add("project.xml", xml.as_bytes(), true);
    z.add(
        "metadata.xml",
        b"<?xml version=\"1.0\"?><MetaData><Title>Long chain</Title></MetaData>",
        false,
    );
    for n in 1..=10 {
        z.add(
            &format!("plugins/vocal-{n:02}.vstpreset"),
            &[n as u8; 8],
            false,
        );
        z.add(
            &format!("plugins/vocal-{n:02}.clap-preset"),
            &[n as u8; 8],
            false,
        );
    }
    z.finish()
}

#[test]
fn a_long_chain_from_another_application_is_read_past_the_tenth_device() {
    let xml = include_str!("fixtures/dawproject/long-chain.xml");
    let errors = project_xsd().validate(xml);
    assert!(errors.is_empty(), "the fixture: {errors:?}");

    let imported = dawproject::import(&archive()).unwrap();
    let p = &imported.project;
    let r = &imported.report;
    // The vocal (an audio track with no clips: a strip only, as ADR 0021 reads one); the
    // built-in equaliser, its sixth device, is the strip's own EQ.
    let strip = p
        .strips
        .iter()
        .find(|s| s.name == "Vocal")
        .expect("the vocal's strip");
    assert_eq!(strip.eq.bands[0].freq_hz, 90.0);
    assert_eq!(strip.eq.bands[0].gain_db, -4.0);
    assert_eq!(strip.eq.bands[2].gain_db, 2.0);
    // Every other device of the vocal's fourteen is named, in the file's order — the
    // eleventh to the fourteenth too.
    let named: Vec<&str> = r
        .dropped_items()
        .filter(|i| i.key == "interop.report.d_plugin" || i.key == "interop.report.d_device")
        .filter(|i| i.arg("track") == Some("Vocal"))
        .filter_map(|i| i.arg("name"))
        .collect();
    assert_eq!(
        named,
        [
            "Gate",
            "Pro-Q 3",
            "DeEsser",
            "Compressor",
            "Console7Channel",
            "Surge XT Effects",
            "Dragonfly Plate Reverb",
            "Supermassive",
            "Density",
            "Stereo Tool",
            "Tube2",
            "Peak Limiter",
            "Loudness Meter",
        ]
    );
    // And the master's eleven, each by name.
    let master = r
        .dropped_items()
        .filter(|i| i.key == "interop.report.d_master_device")
        .count();
    assert_eq!(master, 11);
}
