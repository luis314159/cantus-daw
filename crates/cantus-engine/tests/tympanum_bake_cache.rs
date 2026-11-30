//! **A bake kept between sessions**, through the engine's own path (round 43, ADR 0169
//! amended, BACKLOG §4c.3 item 1): the worker that bakes a piece writes it into the
//! instrument's cache folder, and the next session's worker *reads* it instead of rendering
//! it again — milliseconds instead of seconds, and the same sound to the bit, because a bake
//! is deterministic.
//!
//! Its own test binary, as `warp_boot` and `pitch_boot` are: the cache folder is one setting
//! for the whole process, so nothing else in it may be reading it meanwhile. Its two tests
//! share one folder — two live Cantus windows share one too — and take turns, because they
//! both drive the same registry of slots.

use cantus_dsp::pulsus::bake::{bake, BakeSpec, Baked};
use cantus_engine::inst::tympanum_bake as bakes;
use cantus_engine::inst::tympanum_bake_disk as disk;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

/// The kick's measured table, where a struck piece stands (ADR 0168).
const KICK: u8 = 4;
const SR: f32 = 48_000.0;

/// One folder for this binary, named after the process and emptied once: another binary
/// sharing the data folder never reads this one's files (RELEASING L5).
fn cache() -> &'static PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let d = std::env::temp_dir().join(format!("cantus-bake-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        bakes::set_cache_dir(Some(d.clone()));
        assert_eq!(bakes::cache_dir().as_ref(), Some(&d));
        d
    })
}

/// They take turns: both drive the one registry of slots and the one folder.
fn turn() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// Small but real: two layers, one take each, short tails — the whole path in a second.
fn spec() -> BakeSpec {
    BakeSpec {
        velocities: vec![40, 100],
        takes: 1,
        longest_s: 0.3,
        ..BakeSpec::default()
    }
}

#[test]
fn a_bake_the_engine_made_is_written_out_and_reads_back_the_same() {
    let _turn = turn();
    let dir = cache();
    let (s, kit) = (spec(), "studio");
    let key = bakes::Key::of(kit, 0, KICK, &s, SR);
    let name = disk::Name::of(kit, 0, KICK, &s, SR);
    let file = name.file(dir);
    let _ = std::fs::remove_file(&file);

    assert!(bakes::start(&key, &s, SR), "the bake did not start");
    bakes::settle(120_000);
    let made = bakes::ready(&key).expect("the piece was baked");

    // The worker wrote it where the next session will look, and what is there is what plays.
    assert!(
        file.is_file(),
        "the bake was not written to {}",
        dir.display()
    );
    let back = disk::read(&file, &name).expect("the file reads as this bake");
    assert_eq!(
        &back,
        made.as_ref(),
        "the cached bake is not the one played"
    );
    // And it is the physics, not a copy of a copy: the same as baking it here and now.
    let fresh = bake(KICK, &s, SR).expect("the kick is a struck piece");
    assert_eq!(back, fresh, "a cached bake is not what the voice renders");
    assert!(disk::held(dir) >= back.bytes() as u64);
}

#[test]
fn a_bake_another_session_left_is_read_instead_of_rendered_again() {
    let _turn = turn();
    let dir = cache();
    let (s, kit) = (spec(), "jazz-that-is-really-the-studio-kick");
    let key = bakes::Key::of(kit, 0, KICK, &s, SR);
    let name = disk::Name::of(kit, 0, KICK, &s, SR);
    let file = name.file(dir);

    // What another session's cache looks like — except that every sample is inverted, which
    // **no render could produce**. So if this comes back from the registry, the file was
    // read and the piece was not baked again: the one unambiguous way to say it without
    // timing anything (RELEASING L3).
    let real = bake(KICK, &s, SR).expect("the kick");
    let (takes, press): (Vec<Vec<f32>>, Vec<Vec<f32>>) = (0..real.count())
        .map(|i| {
            let (sound, air) = real.nth(i);
            (
                sound.iter().map(|x| -x).collect::<Vec<f32>>(),
                air.iter().map(|x| -x).collect::<Vec<f32>>(),
            )
        })
        .unzip();
    let planted = Baked::from_parts(
        real.velocities.clone(),
        real.per_layer,
        real.ratio,
        real.decay,
        real.gain,
        real.levels.clone(),
        takes,
        press,
    )
    .expect("a well-formed bake");
    disk::write(&file, &name, &planted).expect("written as another session would");

    assert!(bakes::start(&key, &s, SR), "it did not start");
    bakes::settle(120_000);
    let got = bakes::ready(&key).expect("the piece has a bake");
    assert_eq!(
        got.as_ref(),
        &planted,
        "the bake in hand is not the one that was cached"
    );
    let (a, _) = got.nth(0);
    let (b, _) = real.nth(0);
    assert!(
        a.iter().zip(b).all(|(x, y)| *x == -*y),
        "the piece was rendered again instead of read"
    );
}
