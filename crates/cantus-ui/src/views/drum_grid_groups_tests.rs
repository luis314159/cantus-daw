//! r46:drum-song — the grouped grid's model (ADR 0179): which keys are a piece's, the main
//! stroke, the order, folding, and what a note drawn on a folded piece becomes.

use super::*;
use cantus_core::notation::DrumName;
use cantus_core::{InstrumentKind, InstrumentSpec, NativeSpec, Project};

fn tympanum() -> Track {
    let mut p = Project::new("Drums");
    let mut t = p.make_track("Kit");
    t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::AcousticDrums));
    t
}

fn by_main(pieces: &[Piece], key: u8) -> &Piece {
    pieces.iter().find(|p| p.strokes[0].key == key).unwrap()
}

#[test]
fn tympanums_pieces_hold_their_strokes_main_first_every_key_once() {
    let ps = pieces(&tympanum()).unwrap();
    let snare = by_main(&ps, 38);
    let ids: Vec<&str> = snare.strokes.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "center",
            "rimshot",
            "sidestick",
            "flam",
            "drag",
            "buzz",
            "roll"
        ]
    );
    let hat = by_main(&ps, 42);
    assert_eq!(
        hat.strokes.iter().map(|s| s.key).collect::<Vec<_>>(),
        [42, 44, 46, 95]
    );
    let ride = by_main(&ps, 51);
    assert_eq!(
        ride.strokes.iter().map(|s| s.key).collect::<Vec<_>>(),
        [51, 53, 59]
    );
    // Every key in exactly one piece.
    let mut keys: Vec<u8> = ps
        .iter()
        .flat_map(|p| p.strokes.iter().map(|s| s.key))
        .collect();
    let n = keys.len();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), n, "a key in two pieces");
    // A stroke is named without its piece.
    assert!(
        !snare.strokes[1].name.contains('·'),
        "{:?}",
        snare.strokes[1]
    );
    assert!(groups(&tympanum()));
}

#[test]
fn a_folded_piece_writes_its_main_stroke_or_the_brushs() {
    let ps = pieces(&tympanum()).unwrap();
    let snare = by_main(&ps, 38);
    assert_eq!(snare.key_for(None), 38);
    assert_eq!(snare.key_for(Some("rimshot")), 40);
    assert_eq!(snare.key_for(Some("flam")), 91);
    // A brush the piece does not have writes its main stroke.
    assert_eq!(snare.key_for(Some("bell")), 38);
    let ride = by_main(&ps, 51);
    assert_eq!(ride.key_for(Some("bell")), 53);
    assert_eq!(ride.key_for(Some("rimshot")), 51);
}

#[test]
fn the_layout_stands_kick_snare_hat_at_the_bottom_and_folds() {
    let mut ps = pieces(&tympanum()).unwrap();
    let shown = shown(&mut ps, &crate::views::drum_grid::STANDARD, &|k| {
        k.to_string()
    });
    let rows = layout(&ps, &shown, &|_| false);
    // Top down: the last rows are the hi-hat, the snare and the kick, each folded.
    let n = rows.len();
    let main = |r: &GRow| ps[r.piece()].strokes[0].key;
    assert_eq!(
        [main(&rows[n - 3]), main(&rows[n - 2]), main(&rows[n - 1])],
        [42, 38, 36]
    );
    assert!(matches!(rows[n - 1], GRow::Folded { .. }));
    // One row per piece, no heads, no children; a one-stroke piece is a single row.
    assert!(rows
        .iter()
        .all(|r| matches!(r, GRow::Folded { .. } | GRow::Single { .. })));
    let crash = rows.iter().find(|r| main(r) == 49).unwrap();
    assert!(matches!(crash, GRow::Single { .. }));
    // A lower tom stands lower: the floor toms under the rack toms, each by its key.
    let at = |k: u8| rows.iter().position(|r| main(r) == k).unwrap();
    assert!(
        at(41) > at(43) && at(43) > at(45) && at(45) > at(48),
        "{rows:?}"
    );
    // A folded row holds every stroke's key.
    let snare = rows.iter().find(|r| main(r) == 38).unwrap();
    assert_eq!(snare.keys(&ps), [38, 40, 37, 91, 92, 93, 94]);
}

#[test]
fn an_unfolded_piece_is_its_head_and_a_row_per_stroke() {
    let mut ps = pieces(&tympanum()).unwrap();
    let shown = shown(&mut ps, &[36, 38, 42], &|k| k.to_string());
    let snare_id = by_main(&ps, 38).id.clone();
    let rows = layout(&ps, &shown, &|id| id == snare_id);
    let snare = ps.iter().position(|p| p.id == snare_id).unwrap();
    let head = rows
        .iter()
        .position(|r| *r == GRow::Head { piece: snare })
        .unwrap();
    for s in 0..7 {
        assert_eq!(
            rows[head + 1 + s],
            GRow::Child {
                piece: snare,
                stroke: s
            }
        );
    }
    assert!(rows[head].keys(&ps).is_empty());
    assert_eq!(rows[head + 2].keys(&ps), [40]);
    assert_eq!(rows.len(), 1 + 7 + 2, "{rows:?}");
}

#[test]
fn general_midis_keys_group_as_a_drummer_groups_them() {
    let keys: Vec<(u8, String)> = (35u8..=81).map(|k| (k, format!("k{k}"))).collect();
    let ps = gm_pieces(&keys);
    let of = |k: u8| ps.iter().find(|p| p.has(k)).unwrap();
    assert_eq!(
        of(46).strokes.iter().map(|s| s.key).collect::<Vec<_>>(),
        [42, 44, 46]
    );
    assert_eq!(of(40).strokes[0].key, 38);
    assert_eq!(
        of(53).strokes.iter().map(|s| s.key).collect::<Vec<_>>(),
        [51, 53]
    );
    // A second ride, a tom, a clap: pieces of their own.
    for k in [59u8, 45, 39] {
        assert_eq!(of(k).strokes.len(), 1, "{k}");
    }
    assert_eq!(
        of(80).strokes[0].key,
        81,
        "the open triangle is the main stroke"
    );
    // Every key once.
    assert_eq!(ps.iter().map(|p| p.strokes.len()).sum::<usize>(), 47);
    // A group of which the kit names one key stays a single piece.
    let ps = gm_pieces(&[(42, "hat".into()), (38, "snare".into())]);
    assert!(ps.iter().all(|p| p.strokes.len() == 1));
}

#[test]
fn a_users_names_group_by_their_piece() {
    assert_eq!(split_name("Snare · Rim"), Some(("Snare", "Rim")));
    assert_eq!(split_name("Snare - Rim"), Some(("Snare", "Rim")));
    assert_eq!(split_name("Snare"), None);
    assert_eq!(split_name(" · Rim"), None);
    let mut p = Project::new("Hosted");
    let mut t = p.make_track("Kit");
    let name = |key: u8, name: &str| DrumName {
        key,
        name: name.into(),
    };
    t.score.drum_names = vec![
        name(36, "Kick"),
        name(38, "Snare · Centre"),
        name(40, "Snare · Rim"),
        name(37, "Snare · Cross"),
        name(42, "Hat · Closed"),
        name(46, "Hat · Open"),
    ];
    let ps = pieces(&t).unwrap();
    let snare = ps.iter().find(|p| p.name == "Snare").unwrap();
    assert_eq!(
        snare.strokes.iter().map(|s| s.key).collect::<Vec<_>>(),
        [38, 40, 37]
    );
    assert_eq!(snare.strokes[1].name, "Rim");
    assert_eq!(snare.key_for(Some("rim")), 40);
    assert_eq!(ps.iter().find(|p| p.has(36)).unwrap().strokes.len(), 1);
    assert_eq!(
        ps.iter().find(|p| p.name == "Hat").unwrap().strokes.len(),
        2
    );
}

#[test]
fn a_hosted_gm_kit_groups_by_general_midi() {
    let mut p = Project::new("Hosted");
    let mut t = p.make_track("Kit");
    t.score.drum_names = crate::views::drum_grid::gm_map();
    let ps = pieces(&t).unwrap();
    let hat = ps.iter().find(|p| p.has(44)).unwrap();
    assert_eq!(
        hat.strokes.iter().map(|s| s.key).collect::<Vec<_>>(),
        [42, 44, 46]
    );
    assert!(groups(&t));
}

#[test]
fn a_key_no_piece_holds_is_shown_as_its_own() {
    let mut ps = pieces(&tympanum()).unwrap();
    let before = ps.len();
    let shown = shown(&mut ps, &[36, 12], &|k| format!("key {k}"));
    assert_eq!(ps.len(), before + 1);
    assert_eq!(shown.len(), 2);
    assert_eq!(ps[shown[1]].strokes[0].key, 12);
    let rows = layout(&ps, &shown, &|_| true);
    assert!(rows.iter().any(|r| *r == GRow::Single { piece: shown[1] }));
}
