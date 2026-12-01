//! What the job must do (BACKLOG §4c.3 item 2): bake every piece, write every take, say how
//! far it has got, obey a *Stop*, and leave `cantus-physics.json` saying exactly which physics
//! made the files.

use super::*;

/// The kick's measured table, where a struck piece stands (ADR 0168).
const KICK: u8 = 4;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cantus-pack-job-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

/// Two layers, one take, short tails.
fn spec() -> BakeSpec {
    BakeSpec {
        velocities: vec![40, 100],
        takes: 1,
        longest_s: 0.2,
        ..BakeSpec::default()
    }
}

fn asked(name: &str, key: u8, piece: u16) -> Asked {
    Asked {
        name: name.into(),
        key,
        table: KICK,
        piece,
        spec: spec(),
    }
}

#[test]
fn a_kit_is_baked_then_written_and_the_bar_reaches_its_end() {
    let d = dir("whole");
    let mut job = Job::start(
        "Job Kit",
        d.clone(),
        vec![asked("Kick", 36, 0), asked("Snare", 38, 1)],
        48_000.0,
    )
    .expect("it started");
    // Two pieces of two takes, baked and written: eight steps.
    assert_eq!(job.progress(), (0, 8));
    job.settle(240_000);
    let w = job.result.clone().expect("it finished").expect("it wrote");
    assert_eq!(w.samples, 4);
    assert_eq!(w.clipped, 0);
    assert_eq!(job.progress(), (8, 8), "the bar did not reach its end");
    assert!(!job.running());

    // The folder another program is handed.
    let kit = cantus_content::drumgizmo::read_kit(&d, &w.kit_file).expect("it reads as a kit");
    assert_eq!(kit.channels, vec!["Kick", "Snare"]);
    assert_eq!(kit.instruments.len(), 2);
    assert_eq!(kit.instruments[0].samples.len(), 2);

    // And what made it: the model, the version, and each piece's table and settings.
    let physics = std::fs::read_to_string(d.join("cantus-physics.json")).expect("the physics");
    for want in [
        "\"made_by\"",
        "model 7",
        &format!("\"dsp_version\": {}", cantus_dsp::DSP_VERSION),
        "\"kit\": \"Job Kit\"",
        "\"rate\": 48000",
        "\"name\": \"Kick\"",
        "\"table\": 4",
        "\"velocities\": [40, 100]",
    ] {
        assert!(physics.contains(want), "{want} is not in {physics}");
    }
    // It is JSON, not a string that looks like it: every brace closed, nothing trailing.
    assert_eq!(
        physics.matches('{').count(),
        physics.matches('}').count(),
        "{physics}"
    );
    assert!(!physics.contains("]},\n  ]"), "a trailing comma: {physics}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn no_pieces_is_not_a_job_and_an_empty_grid_is_the_bake_spec_s_own_floor() {
    assert!(Job::start("Empty", dir("empty"), Vec::new(), 48_000.0).is_none());
    // A piece whose grid is empty is **not** nothing: `BakeSpec` has a floor of one layer and
    // one take (`layers()`, `takes.clamp(1, 16)`), so the job writes exactly that rather than
    // refusing or counting a bar it cannot fill. Held here because the bar's total and the
    // bake's own floor have to agree, or the bar stops short of its end.
    let bare = Asked {
        spec: BakeSpec {
            velocities: Vec::new(),
            takes: 0,
            ..spec()
        },
        ..asked("Kick", 36, 0)
    };
    let d = dir("bare");
    let mut job = Job::start("Bare", d.clone(), vec![bare], 48_000.0).expect("one layer, one take");
    assert_eq!(job.progress(), (0, 2));
    job.settle(240_000);
    let w = job.result.clone().expect("finished").expect("wrote");
    assert_eq!(w.samples, 1);
    assert_eq!(job.progress(), (2, 2), "the bar did not reach its end");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_stop_gives_up_and_says_so() {
    let d = dir("stop");
    let mut job = Job::start("Stop Kit", d.clone(), vec![asked("Kick", 36, 0)], 48_000.0)
        .expect("it started");
    job.stop();
    job.settle(240_000);
    let r = job.result.clone().expect("it finished");
    assert!(r.is_err(), "a stop was not obeyed: {r:?}");
    // And it never leaves something that reads as a whole kit.
    assert!(
        !d.join("Stop_Kit.xml").exists(),
        "a half kit was left named"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_piece_with_no_struck_voice_is_a_reason_and_not_a_panic() {
    let d = dir("nostruck");
    // Table 0 holds no struck piece, so it cannot be baked: the job must say which piece.
    let mut job = Job::start(
        "No Kit",
        d.clone(),
        vec![Asked {
            table: 0,
            ..asked("Ghost", 36, 0)
        }],
        48_000.0,
    )
    .expect("it started");
    job.settle(60_000);
    let e = job
        .result
        .clone()
        .expect("it finished")
        .expect_err("it must refuse");
    assert!(
        e.contains("Ghost"),
        "the reason does not name the piece: {e}"
    );
    let _ = std::fs::remove_dir_all(&d);
}
