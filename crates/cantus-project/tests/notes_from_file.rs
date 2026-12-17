//! r50:notes — the track whose notes a track takes, in the project file (schema 105, ADR 0191):
//! the v105 fixture opens with them and saves and opens the same; every older fixture opens
//! with none; a hand-edited loop, a source that is not there and a transposition past the
//! bound are put right.

use cantus_core::notes_from::{NoteTap, NotesFrom, MAX_NOTES_TRANSPOSE};
use cantus_core::*;

fn fixtures() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn text(name: &str) -> String {
    std::fs::read_to_string(fixtures().join(name)).unwrap()
}

fn read(name: &str, text: &str) -> Project {
    cantus_project::parse(text, true)
        .unwrap_or_else(|e| panic!("{name}: {e}"))
        .file
        .project
}

fn taken(p: &Project) -> Vec<(&str, NotesFrom)> {
    p.tracks
        .iter()
        .filter_map(|t| Some((t.name.as_str(), t.notes_from?)))
        .collect()
}

#[test]
fn the_v105_fixture_opens_with_its_layers_and_saves_them() {
    let p = read("v105.cantus", &text("v105.cantus"));
    let keys = p.tracks.iter().find(|t| t.name == "Keys").unwrap().id;
    let low = NotesFrom {
        track: keys,
        tap: NoteTap::Written,
        transpose: -12,
    };
    assert_eq!(
        taken(&p),
        vec![("Bass", low), ("Organ", NotesFrom::of(keys))]
    );
    let saved = cantus_project::ProjectFile::wrap(p.clone(), "test")
        .unwrap()
        .to_json()
        .unwrap();
    assert_eq!(read("saved", &saved), p);
}

#[test]
fn every_older_fixture_opens_with_none() {
    let mut seen = 0;
    for v in 1..105u32 {
        let name = format!("v{v}.cantus");
        if fixtures().join(&name).exists() {
            assert!(taken(&read(&name, &text(&name))).is_empty(), "{name}");
            seen += 1;
        }
    }
    assert!(seen > 80, "only {seen} older fixtures found");
}

#[test]
fn a_hand_edited_source_is_put_right() {
    let p = read("v105.cantus", &text("v105.cantus"));
    let id = |name: &str| p.tracks.iter().find(|t| t.name == name).unwrap().id;
    let edit = |f: &dyn Fn(&mut Project)| {
        let mut q = p.clone();
        f(&mut q);
        let json = cantus_project::ProjectFile::wrap(q, "by hand")
            .unwrap()
            .to_json()
            .unwrap();
        cantus_project::parse(&json, false).unwrap().file.project
    };
    let (keys, bass, organ) = (id("Keys"), id("Bass"), id("Organ"));
    // Round in a circle: keys from the organ, which takes the keys'.
    let q = edit(&|q| q.track_mut(keys).unwrap().notes_from = Some(NotesFrom::of(organ)));
    for t in &q.tracks {
        let chain = q.notes_chain(t.id);
        assert!(chain.len() < q.tracks.len());
        assert!(t.notes_from.is_none() || !chain.is_empty(), "{}", t.name);
    }
    // A track that is not there, and itself.
    for gone in [TrackId(999_999), bass] {
        let q = edit(&|q| q.track_mut(bass).unwrap().notes_from = Some(NotesFrom::of(gone)));
        assert_eq!(q.track(bass).unwrap().notes_from, None);
    }
    let q = edit(&|q| {
        let from = q.track_mut(bass).unwrap().notes_from.as_mut().unwrap();
        from.transpose = 100;
    });
    let from = q.track(bass).unwrap().notes_from.unwrap();
    assert_eq!(from.transpose, MAX_NOTES_TRANSPOSE);
}
