//! What a kit written out must be (BACKLOG §4c.3 item 2): a folder **our own reader** takes,
//! shaped the way the **real DRSKit** is shaped (`tests/fixtures/drskit_minimal`, the published
//! format as somebody else wrote it, not as we imagine it), with the samples it says it has and
//! the physics beside them.
//!
//! The last test is the one that matters: the kit is read back by `drumgizmo`, which was
//! written against that fixture and knows nothing of this writer, and every sample it names is
//! compared with the bake it came from, sample for sample.

use super::*;
use cantus_dsp::pulsus::bake::{bake, BakeSpec};

/// The kick's measured table, where a struck piece stands (ADR 0168).
const KICK: u8 = 4;
const SR: f32 = 48_000.0;

fn dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("cantus-tymp-pack-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

/// Two layers, two takes, short tails: the whole writer in a second.
fn small() -> Baked {
    bake(
        KICK,
        &BakeSpec {
            velocities: vec![40, 100],
            takes: 2,
            longest_s: 0.2,
            ..BakeSpec::default()
        },
        SR,
    )
    .expect("the kick is a struck piece")
}

fn no_stop() -> AtomicBool {
    AtomicBool::new(false)
}

#[test]
fn a_kit_is_written_whole_with_every_sample_it_names() {
    let d = dir("whole");
    let b = small();
    let pieces = vec![
        Piece {
            name: "Kick".into(),
            key: 36,
            bake: &b,
        },
        Piece {
            name: "Tom 1!".into(),
            key: 48,
            bake: &b,
        },
    ];
    let mut seen: Vec<(usize, usize)> = Vec::new();
    let w = export(
        &d,
        "My Kit",
        &pieces,
        48_000,
        "{}",
        &no_stop(),
        &mut |a, b| seen.push((a, b)),
    )
    .expect("written");

    assert_eq!(w.kit_file, "My_Kit.xml", "a space is not a file name");
    assert_eq!(w.samples, 8, "two pieces of four takes");
    assert!(w.bytes > 44 * 8, "the files are empty");
    assert_eq!(w.clipped, 0, "something was clamped");
    // The bar counts every sample once, in order, against the same total.
    assert_eq!(seen.len(), 8);
    assert_eq!(seen.first(), Some(&(1, 8)));
    assert_eq!(seen.last(), Some(&(8, 8)));

    // A name another program's reader can take: the space and the bang are gone.
    assert!(d.join("Tom_1_").join("Tom_1_.xml").is_file(), "the name");
    for f in [
        "My_Kit.xml",
        "Midimap.xml",
        "README.md",
        "cantus-physics.json",
    ] {
        assert!(d.join(f).is_file(), "{f} is missing");
    }
    for i in 1..=4 {
        assert!(d
            .join("Kick")
            .join("samples")
            .join(format!("{i}-Kick.wav"))
            .is_file());
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn it_is_shaped_as_the_real_drskit_is_shaped() {
    let d = dir("shape");
    let b = small();
    let pieces = vec![Piece {
        name: "Kick".into(),
        key: 36,
        bake: &b,
    }];
    let w = export(
        &d,
        "Shape",
        &pieces,
        48_000,
        "{}",
        &no_stop(),
        &mut |_, _| {},
    )
    .expect("w");

    // The published format as the DrumGizmo team wrote it, read from their own kit: the same
    // elements and the same attributes, so this is their format and not our dialect of it.
    let real = std::path::Path::new("tests/fixtures/drskit_minimal");
    let theirs = std::fs::read_to_string(real.join("DRSKit_minimal.xml")).expect("the fixture");
    let ours = std::fs::read_to_string(d.join(&w.kit_file)).unwrap();
    for bit in [
        "<drumkit name=",
        "<channels>",
        "<channel name=",
        "<instruments>",
        "<instrument name=",
        "<channelmap in=",
        "out=",
        "main=\"true\"",
    ] {
        assert!(theirs.contains(bit), "the fixture has no {bit:?}");
        assert!(ours.contains(bit), "ours has no {bit:?}");
    }
    let their_inst =
        std::fs::read_to_string(real.join("Tom1").join("Tom1.xml")).expect("the fixture");
    let our_inst = std::fs::read_to_string(d.join("Kick").join("Kick.xml")).unwrap();
    for bit in [
        "<instrument version=\"2.0\" name=",
        "<samples>",
        "<sample name=",
        "power=",
        "<audiofile channel=",
        "file=",
        "filechannel=",
    ] {
        assert!(their_inst.contains(bit), "the fixture has no {bit:?}");
        assert!(our_inst.contains(bit), "ours has no {bit:?}");
    }
    // Their `filechannel` counts from one. Ours must too, or every sample reads as silence
    // (or as the wrong microphone) in their player.
    assert!(
        their_inst.contains("filechannel=\"1\""),
        "the fixture's channels are not 1-based"
    );
    assert!(our_inst.contains("filechannel=\"1\""));
    assert!(!our_inst.contains("filechannel=\"0\""));
    // And their midimap's shape.
    let their_map = std::fs::read_to_string(real.join("Midimap_minimal.xml")).expect("fixture");
    let our_map = std::fs::read_to_string(d.join("Midimap.xml")).unwrap();
    for bit in ["<midimap>", "<map note=", "instr="] {
        assert!(their_map.contains(bit), "the fixture has no {bit:?}");
        assert!(our_map.contains(bit), "ours has no {bit:?}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn our_reader_takes_it_and_every_sample_is_the_bake_to_the_bit() {
    let d = dir("read");
    let b = small();
    let pieces = vec![
        Piece {
            name: "Kick".into(),
            key: 36,
            bake: &b,
        },
        Piece {
            name: "Snare".into(),
            key: 38,
            bake: &b,
        },
    ];
    let w = export(
        &d,
        "Read Back",
        &pieces,
        48_000,
        "{\"model\":7}",
        &no_stop(),
        &mut |_, _| {},
    )
    .expect("written");
    assert_eq!(w.gain, 1.0, "nothing to scale here");

    // The reader written for the real DRSKit, which knows nothing of this writer.
    let kit = crate::drumgizmo::read_kit(&d, &w.kit_file).expect("our reader takes it");
    assert_eq!(kit.channels, vec!["Kick", "Snare"]);
    assert_eq!(kit.instruments.len(), 2);
    let map = crate::drumgizmo::read_midimap(&d, "Midimap.xml").expect("the keys");
    assert!(map.contains(&(36, "Kick".to_string())), "{map:?}");
    assert!(map.contains(&(38, "Snare".to_string())), "{map:?}");

    let inst = &kit.instruments[0];
    assert_eq!(inst.name, "Kick");
    assert_eq!(inst.main, vec!["Kick"]);
    assert_eq!(inst.samples.len(), b.count());
    // The powers rise with the layers, and the takes of one layer share theirs (DrumGizmo's
    // round robin, which is what our takes are).
    let powers: Vec<f32> = inst.samples.iter().map(|s| s.power).collect();
    assert_eq!(powers[0], powers[1], "one layer, two takes");
    assert!(powers[2] > powers[0], "the louder layer: {powers:?}");

    // And the sound itself: every sample's file read back and compared with the take it came
    // from, to the bit that 24 bits can hold.
    for (i, s) in inst.samples.iter().enumerate() {
        let a = &s.audio[0];
        assert_eq!(a.channel, "Kick");
        assert_eq!(a.file_channel, 0, "the reader counts from zero");
        let audio = crate::wav::read(&d.join(&a.file)).expect("the sample reads");
        assert_eq!(audio.channels, 1);
        assert_eq!(audio.rate, 48_000);
        let take = b.nth(i).0;
        assert_eq!(audio.frames(), take.len(), "sample {i} is another length");
        for (k, (x, y)) in audio.samples.iter().zip(take).enumerate() {
            // 24 bits: one step is 2^-23, and a round trip may not lose more than one.
            assert!(
                (x - y).abs() <= 1.2e-7,
                "sample {i}, frame {k}: {x} against {y}"
            );
        }
    }
    // The physics went with it.
    assert_eq!(
        std::fs::read_to_string(d.join("cantus-physics.json")).unwrap(),
        "{\"model\":7}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn nothing_clips_and_the_pieces_keep_their_balance() {
    let d = dir("gain");
    // A piece that stands over full scale: the whole kit is scaled by one number, so the
    // quiet piece falls by exactly as much as the loud one.
    let quiet = small();
    let loud = {
        let (takes, press): (Vec<Vec<f32>>, Vec<Vec<f32>>) = (0..quiet.count())
            .map(|i| {
                let (s, a) = quiet.nth(i);
                (s.iter().map(|x| x * 40.0).collect::<Vec<f32>>(), a.to_vec())
            })
            .unzip();
        Baked::from_parts(
            quiet.velocities.clone(),
            quiet.per_layer,
            quiet.ratio,
            quiet.decay,
            quiet.gain,
            quiet.levels.clone(),
            takes,
            press,
        )
        .expect("a bake")
    };
    let pieces = vec![
        Piece {
            name: "Quiet".into(),
            key: 36,
            bake: &quiet,
        },
        Piece {
            name: "Loud".into(),
            key: 38,
            bake: &loud,
        },
    ];
    let w = export(
        &d,
        "Gain",
        &pieces,
        48_000,
        "{}",
        &no_stop(),
        &mut |_, _| {},
    )
    .expect("w");
    assert!(w.gain < 1.0, "a kit over full scale was not scaled");
    assert!(
        std::fs::read_to_string(d.join("README.md"))
            .unwrap()
            .contains("so that nothing clips"),
        "the README does not say it was scaled"
    );
    let read = |piece: &str| -> f32 {
        let a = crate::wav::read(&d.join(piece).join("samples").join(format!("1-{piece}.wav")))
            .expect("the sample");
        a.samples.iter().fold(0.0f32, |m, x| m.max(x.abs()))
    };
    let (q, l) = (read("Quiet"), read("Loud"));
    assert!(l <= 1.0 && q <= 1.0, "it clipped: {q}, {l}");
    assert_eq!(w.clipped, 0, "the gain did not keep it inside 24 bits");
    // 40 times louder before, 40 times louder after: one gain for the kit.
    assert!((l / q - 40.0).abs() < 0.05, "the balance moved: {q}, {l}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_kit_with_nothing_in_it_is_refused_and_a_stop_is_obeyed() {
    let d = dir("refuse");
    let b = small();
    assert!(export(&d, "None", &[], 48_000, "{}", &no_stop(), &mut |_, _| {}).is_err());
    let stop = AtomicBool::new(true);
    let pieces = vec![Piece {
        name: "Kick".into(),
        key: 36,
        bake: &b,
    }];
    assert_eq!(
        export(&d, "Stopped", &pieces, 48_000, "{}", &stop, &mut |_, _| {}),
        Err("stopped".into()),
        "a stop was not obeyed"
    );
    // Stopped before the first sample, so it never claims to be a kit: no kit file.
    assert!(!d.join("Stopped.xml").exists());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn two_pieces_of_one_name_are_two_folders() {
    let d = dir("names");
    let b = small();
    // A kit's own names are not ours: two toms both called "Tom" must not land in one folder,
    // where the second's samples would overwrite the first's.
    let pieces = vec![
        Piece {
            name: "Tom".into(),
            key: 48,
            bake: &b,
        },
        Piece {
            name: "Tom".into(),
            key: 45,
            bake: &b,
        },
    ];
    let w = export(
        &d,
        "Toms",
        &pieces,
        48_000,
        "{}",
        &no_stop(),
        &mut |_, _| {},
    )
    .expect("w");
    assert_eq!(w.samples, 8);
    let kit = crate::drumgizmo::read_kit(&d, &w.kit_file).expect("read");
    assert_eq!(kit.channels, vec!["Tom", "Tom-2"]);
    assert_eq!(kit.instruments.len(), 2);
    let map = crate::drumgizmo::read_midimap(&d, "Midimap.xml").expect("keys");
    assert!(
        map.contains(&(48, "Tom".into())) && map.contains(&(45, "Tom-2".into())),
        "{map:?}"
    );
    let _ = std::fs::remove_dir_all(&d);

    // And the number has to climb, not repeat: a kit holding "Tom" twice *and* a "Tom-2"
    // would otherwise ask for a name that is already taken, for ever (it hung).
    let d = dir("names2");
    let three = vec![
        Piece {
            name: "Tom-2".into(),
            key: 50,
            bake: &b,
        },
        Piece {
            name: "Tom".into(),
            key: 48,
            bake: &b,
        },
        Piece {
            name: "Tom".into(),
            key: 45,
            bake: &b,
        },
    ];
    let w = export(
        &d,
        "Three",
        &three,
        48_000,
        "{}",
        &no_stop(),
        &mut |_, _| {},
    )
    .expect("w");
    let kit = crate::drumgizmo::read_kit(&d, &w.kit_file).expect("read");
    assert_eq!(kit.channels, vec!["Tom-2", "Tom", "Tom-3"]);
    let _ = std::fs::remove_dir_all(&d);
}
