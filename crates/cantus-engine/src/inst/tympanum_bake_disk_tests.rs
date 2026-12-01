//! What a bake kept on disk must be (BACKLOG §4c.3 item 1): **the same bake**, bit for bit;
//! a file that holds another drum, or half of one, refused rather than played; and a folder
//! that lets the oldest go without touching what another window may still be writing.

use super::*;
use cantus_dsp::pulsus::bake::{bake, BakeSpec};

/// The kick's measured table, where a struck piece stands.
const KICK: u8 = 4;
const SR: f32 = 48_000.0;

/// A folder of this test's own: named after the test and the process, and emptied first, so
/// two binaries sharing a data folder never read each other's files (RELEASING L5).
fn dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("cantus-bake-disk-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Small but real: two layers, two takes, short tails — the whole file format exercised in a
/// second or two instead of a minute.
fn spec() -> BakeSpec {
    BakeSpec {
        velocities: vec![40, 100],
        takes: 2,
        longest_s: 0.3,
        ..BakeSpec::default()
    }
}

#[test]
fn a_bake_read_back_is_the_bake_that_was_written() {
    let d = dir("roundtrip");
    let s = spec();
    let made = bake(KICK, &s, SR).expect("the kick is a struck piece");
    let name = Name::of("studio", 0, KICK, &s, SR);
    let file = name.file(&d);
    write(&file, &name, &made).expect("written");
    let back = read(&file, &name).expect("read back");
    // Bit for bit: the samples, the air beside them, the levels and what it was baked at.
    assert_eq!(back, made, "a cached bake is not the bake that was made");
    assert_eq!(back.bytes(), made.bytes());
    // And the sound itself, take by take, so a change of field order could never pass.
    for i in 0..made.count() {
        let (a, aa) = made.nth(i);
        let (b, bb) = back.nth(i);
        assert_eq!(a, b, "take {i}");
        assert_eq!(aa, bb, "the air of take {i}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_file_is_refused_unless_it_holds_the_drum_that_was_asked_for() {
    let d = dir("identity");
    let s = spec();
    let made = bake(KICK, &s, SR).expect("the kick");
    let name = Name::of("studio", 0, KICK, &s, SR);
    let file = name.file(&d);
    write(&file, &name, &made).expect("written");
    assert!(read(&file, &name).is_some(), "its own name reads it");

    // Each of these is another sound, so each must be another file *and* be refused if it
    // ever met this one's: the piece, the kit, the table, the tuning, the ring, the gain, the
    // grid, the rate and the trim.
    let others: Vec<Name> = vec![
        Name::of("studio", 1, KICK, &s, SR),
        Name::of("jazz", 0, KICK, &s, SR),
        Name::of("studio", 0, 5, &s, SR),
        Name::of("studio", 0, KICK, &s, 44_100.0),
        Name::of(
            "studio",
            0,
            KICK,
            &BakeSpec {
                ratio: 1.01,
                ..spec()
            },
            SR,
        ),
        Name::of(
            "studio",
            0,
            KICK,
            &BakeSpec {
                decay: 1.2,
                ..spec()
            },
            SR,
        ),
        Name::of(
            "studio",
            0,
            KICK,
            &BakeSpec {
                gain: 0.5,
                ..spec()
            },
            SR,
        ),
        Name::of(
            "studio",
            0,
            KICK,
            &BakeSpec {
                velocities: vec![40, 90],
                ..spec()
            },
            SR,
        ),
        Name::of("studio", 0, KICK, &BakeSpec { takes: 3, ..spec() }, SR),
        Name::of(
            "studio",
            0,
            KICK,
            &BakeSpec {
                floor_db: -60.0,
                ..spec()
            },
            SR,
        ),
        Name::of(
            "studio",
            0,
            KICK,
            &BakeSpec {
                longest_s: 0.4,
                ..spec()
            },
            SR,
        ),
    ];
    for other in &others {
        assert_ne!(other, &name, "{other:?} must be another bake");
        assert_ne!(
            other.file(&d),
            file,
            "{other:?} must be another file than {name:?}"
        );
        // The name is a hint; the file is the proof. Even handed this file by name, a
        // different drum is refused, so no collision can serve one drum's sound for another.
        assert!(
            read(&file, other).is_none(),
            "{other:?} was served the sound of {name:?}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// A bake's identity is the grid it is really made on, floors and all: a spec asking for no
/// velocities and no takes is made on one layer of one take (`BakeSpec::layers`,
/// `per_layer`), so it must name the **same file** as the spec that asks for exactly that.
/// Otherwise the cache holds two files of one sound and misses half the time.
#[test]
fn the_identity_is_the_grid_the_bake_is_really_made_on() {
    let d = dir("floors");
    let bare = BakeSpec {
        velocities: Vec::new(),
        takes: 0,
        longest_s: 0.2,
        ..BakeSpec::default()
    };
    // What those floors fix: one layer at velocity 100, one take.
    let asked = BakeSpec {
        velocities: vec![100],
        takes: 1,
        ..bare.clone()
    };
    let (a, b) = (
        Name::of("studio", 0, KICK, &bare, SR),
        Name::of("studio", 0, KICK, &asked, SR),
    );
    assert_eq!(a, b, "one sound, two identities");
    assert_eq!(a.file(&d), b.file(&d));
    // And the same the other way: more takes than a bake will make is the same bake.
    let many = BakeSpec {
        takes: 99,
        ..asked.clone()
    };
    let most = BakeSpec {
        takes: 16,
        ..asked.clone()
    };
    assert_eq!(
        Name::of("studio", 0, KICK, &many, SR),
        Name::of("studio", 0, KICK, &most, SR),
        "sixteen takes is the most a bake makes"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn half_a_file_is_refused_rather_than_played() {
    let d = dir("truncated");
    let s = spec();
    let made = bake(KICK, &s, SR).expect("the kick");
    let name = Name::of("studio", 0, KICK, &s, SR);
    let file = name.file(&d);
    write(&file, &name, &made).expect("written");
    let whole = std::fs::read(&file).unwrap();

    // A file cut short anywhere: nothing may read as a bake, at any length.
    for cut in [
        0usize,
        3,
        8,
        40,
        whole.len() / 4,
        whole.len() / 2,
        whole.len() - 4,
        whole.len() - 1,
    ] {
        std::fs::write(&file, &whole[..cut]).unwrap();
        assert!(read(&file, &name).is_none(), "{cut} bytes read as a bake");
    }
    // And a file with something appended is not whole either.
    let mut more = whole.clone();
    more.extend_from_slice(&[0u8; 8]);
    std::fs::write(&file, &more).unwrap();
    assert!(read(&file, &name).is_none(), "a longer file read as a bake");
    // A file of pure rubbish, and one whose magic alone is right.
    std::fs::write(&file, b"not a bake at all, not even close").unwrap();
    assert!(read(&file, &name).is_none());
    std::fs::write(&file, b"CBK1\xff\xff\xff\xffrubbish").unwrap();
    assert!(read(&file, &name).is_none(), "a nonsense length was read");

    // Written again, it reads again: nothing above left state behind.
    std::fs::write(&file, &whole).unwrap();
    assert_eq!(read(&file, &name).as_ref(), Some(&made));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn the_oldest_bakes_are_let_go_and_a_fresh_one_is_left_alone() {
    let d = dir("sweep");
    // Files of a known size, aged by hand: the sweep reads what the file system says.
    let mut files = Vec::new();
    for i in 0..4u32 {
        let f = d.join(format!("{i:016x}.cbake"));
        std::fs::write(&f, vec![i as u8; 1024]).unwrap();
        files.push(f);
    }
    // Something that is not a bake, which the sweep must not touch.
    let other = d.join("notes.txt");
    std::fs::write(&other, b"not mine").unwrap();
    assert_eq!(held(&d), 4 * 1024, "only the bakes are counted");

    // Everything here is younger than the spare time, so nothing may go however small the
    // budget: another window may be writing it (RELEASING L5).
    assert_eq!(sweep(&d, 0), 0, "a fresh bake was taken");
    assert_eq!(held(&d), 4 * 1024);

    // Aged past it, the oldest go first and only until the budget is met.
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(SPARE_SECS + 60);
    for (i, f) in files.iter().enumerate() {
        let t = old - std::time::Duration::from_secs(100 * (4 - i) as u64);
        filetime(f, t);
    }
    assert_eq!(sweep(&d, 2 * 1024), 2, "two bakes let go");
    assert_eq!(held(&d), 2 * 1024);
    assert!(!files[0].exists() && !files[1].exists(), "the oldest two");
    assert!(files[2].exists() && files[3].exists(), "the newest two");
    assert!(other.exists(), "a file that is not a bake was removed");
    // Inside the budget, nothing is touched at all.
    assert_eq!(sweep(&d, 2 * 1024), 0);

    // *Clear* is not the sweep: the user asked in so many words, so even a bake written a
    // moment ago goes, and nothing that is not a bake does.
    std::fs::write(d.join("fresh.cbake"), vec![1u8; 512]).unwrap();
    assert_eq!(empty(&d), 3, "Clear left bakes behind");
    assert_eq!(held(&d), 0);
    assert!(other.exists(), "Clear removed a file that is not a bake");
    assert!(d.is_dir(), "the folder itself must stay");
    let _ = std::fs::remove_dir_all(&d);
}

/// Set a file's modification time (the sweep's only clock).
fn filetime(path: &std::path::Path, t: std::time::SystemTime) {
    let f = std::fs::OpenOptions::new().write(true).open(path).unwrap();
    f.set_modified(t).unwrap();
}

#[test]
fn with_no_folder_nothing_is_written_and_nothing_breaks() {
    // What a plug-in in another host has, and what a test has: no folder of its own.
    let had = super::super::tympanum_bake::cache_dir();
    super::super::tympanum_bake::set_cache_dir(None);
    assert!(super::super::tympanum_bake::cache_dir().is_none());
    // A folder that cannot be made is the same thing: it must not panic, and the bakes then
    // live in memory for the session, as they did before this existed.
    let gone = std::env::temp_dir()
        .join(format!("cantus-bake-gone-{}", std::process::id()))
        .join("a\0b");
    super::super::tympanum_bake::set_cache_dir(Some(gone.clone()));
    assert_eq!(super::super::tympanum_bake::cache_dir(), Some(gone));
    super::super::tympanum_bake::set_cache_dir(had);
}
