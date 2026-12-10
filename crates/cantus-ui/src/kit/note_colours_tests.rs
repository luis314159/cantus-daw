//! The drum grid's note colours (ADR 0185): the approved values in the three looks, and the
//! contrast of every note and letter in every theme Cantus ships.

use super::*;
use crate::theme::parse_hex;

/// The design's table (`docs/round48/design/drum-grid/note.md`, «The note tokens»): a token,
/// its value in Calm, in Night and in Paper.
const APPROVED: &str = "\
accent.soft #2D4A91 #2D4A91 #B4C1EB
accent.loud #C6D6FC #C6D6FC #16307F
accent.edge #7EA2F6 #7EA2F6 #2443A8
accent.ink #121723 #121723 #FFFFFF
neutral.fill #A9B3C4 #A9B3C4 #566174
neutral.selected #7EA2F6 #7EA2F6 #2443A8
neutral.ink #121723 #121723 #FFFFFF
neutral.ink_selected #121723 #121723 #FFFFFF
jewel.dynamics.body #3F2B12 #3F2B12 #EDD7B9
jewel.dynamics.fill #A76004 #A76004 #864E03
jewel.dynamics.edge #EBB64D #EBB64D #4A2F0B
jewel.dynamics.ring #EBB64D #EBB64D #864E03
jewel.modulation.body #391E68 #391E68 #E1D5F4
jewel.modulation.fill #874FE9 #874FE9 #6D27E7
jewel.modulation.edge #B99AF5 #B99AF5 #40148C
jewel.modulation.ring #B99AF5 #B99AF5 #6D27E7
jewel.tone.body #0F3532 #0F3532 #9FE7E2
jewel.tone.fill #107F77 #107F77 #0B6760
jewel.tone.edge #4FC6C0 #4FC6C0 #093C38
jewel.tone.ring #4FC6C0 #4FC6C0 #0B6760
jewel.space.body #541834 #541834 #F3D0E1
jewel.space.fill #D81B73 #D81B73 #AF135C
jewel.space.edge #EC9AC6 #EC9AC6 #670F38
jewel.space.ring #EC9AC6 #EC9AC6 #AF135C
jewel.source.body #172F4F #172F4F #CADBF2
jewel.source.fill #1B6EDB #1B6EDB #1458B2
jewel.source.edge #86B6F2 #86B6F2 #0F3466
jewel.source.ring #86B6F2 #86B6F2 #1458B2
jewel.output.body #1C350F #1C350F #B9E8A1
jewel.output.fill #368110 #368110 #2B690C
jewel.output.edge #A3D277 #A3D277 #1A3C09
jewel.output.ring #A3D277 #A3D277 #2B690C
jewel.ink #FFFFFF #FFFFFF #FFFFFF
velocity.soft #6E7A8E #6E7A8E #9AA3B3
velocity.dynamics.loud #C18B1F #C18B1F #835F17
velocity.modulation.loud #A881EA #A881EA #7A40DD
velocity.tone.loud #1BA79D #1BA79D #14716A
velocity.space.loud #E76AA5 #E76AA5 #BD216A
velocity.source.loud #5B97E4 #5B97E4 #2163BB
velocity.output.loud #4BAA1C #4BAA1C #347314
velocity.ink_dark #121723 #121723 #121723
velocity.ink_light #FFFFFF #FFFFFF #FFFFFF
";

/// A token's colour by the design's name.
fn named(n: &NoteTokens, name: &str) -> Color32 {
    let family = |w: &str| {
        family_index(match w {
            "dynamics" => Function::Dynamics,
            "modulation" => Function::Mod,
            "tone" => Function::Tone,
            "space" => Function::Space,
            "source" => Function::Source,
            "output" => Function::Output,
            w => panic!("no family {w}"),
        })
    };
    let parts: Vec<&str> = name.split('.').collect();
    match parts.as_slice() {
        ["accent", "soft"] => n.accent_soft,
        ["accent", "loud"] => n.accent_loud,
        ["accent", "edge"] => n.accent_edge,
        ["accent", "ink"] => n.accent_ink,
        ["neutral", "fill"] => n.neutral_fill,
        ["neutral", "selected"] => n.neutral_selected,
        ["neutral", "ink"] => n.neutral_ink,
        ["neutral", "ink_selected"] => n.neutral_ink_selected,
        ["jewel", "ink"] => n.jewel_ink,
        ["jewel", f, part] => {
            let j = n.jewel[family(f)];
            match *part {
                "body" => j.body,
                "fill" => j.fill,
                "edge" => j.edge,
                "ring" => j.ring,
                p => panic!("no part {p}"),
            }
        }
        ["velocity", "soft"] => n.velocity_soft,
        ["velocity", "ink_dark"] => n.velocity_ink_dark,
        ["velocity", "ink_light"] => n.velocity_ink_light,
        ["velocity", f, "loud"] => n.velocity_loud[family(f)],
        _ => panic!("no token {name}"),
    }
}

/// The rows of the design's table.
fn table() -> Vec<(String, [Color32; 3])> {
    APPROVED
        .lines()
        .map(|l| {
            let mut w = l.split(' ');
            let name = w.next().unwrap_or_default().to_string();
            let mut hex = || parse_hex(w.next().unwrap_or_default()).expect("a colour");
            (name, [hex(), hex(), hex()])
        })
        .collect()
}

#[test]
fn the_three_approved_looks_hold_the_designs_forty_two_values() {
    let table = table();
    assert_eq!(table.len(), 42, "the design's table");
    let looks = [
        ("Calm", crate::theme::slate_lapis_calm()),
        ("Night", crate::theme::slate_lapis_night()),
        ("Paper", crate::theme::slate_lapis_paper()),
    ];
    let mut bad = Vec::new();
    for (i, (look, theme)) in looks.iter().enumerate() {
        let n = NoteTokens::of(&theme.kit_tokens());
        for (name, want) in &table {
            let (got, want) = (named(&n, name), want[i]);
            let off = [
                got.r().abs_diff(want.r()),
                got.g().abs_diff(want.g()),
                got.b().abs_diff(want.b()),
            ];
            if off.iter().any(|d| *d > 2) {
                bad.push(format!("{look} {name}: {got:?}, approved {want:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn every_theme_reads_its_notes_and_the_letters_on_them() {
    let mut bad = Vec::new();
    for (id, make) in crate::kit::appearance::PRESETS {
        let t = make().kit_tokens();
        let set = NoteSet::of(&t);
        let [w, b, cw, cb] = grounds(&t);
        for c in NoteColours::ALL {
            for f in Function::ALL {
                for chosen in [false, true] {
                    let ground = if chosen { [cw, cb] } else { [w, b] };
                    for v in 0..=127u8 {
                        let n = set.note(c, f, v, chosen);
                        // What parts a note from the grid: its outline or its edge (a solid
                        // note's own fill, when nothing outlines it).
                        let mark = ground
                            .iter()
                            .map(|g| {
                                let e = n.edge.map_or(0.0, |e| contrast(e, *g));
                                contrast(n.stroke, *g).max(e)
                            })
                            .fold(f32::MAX, f32::min);
                        // (A solid note softer than a ghost's is drawn as its outline.)
                        let outline = c == NoteColours::Velocity && v < GHOST;
                        if mark < MARK && !outline {
                            bad.push(format!("{id} {c:?} {f:?} {v} {chosen}: edge {mark:.2}"));
                        }
                        let ink = contrast(n.ink, n.fill).min(contrast(n.well_ink, n.well));
                        if ink < LETTER {
                            bad.push(format!("{id} {c:?} {f:?} {v} {chosen}: letter {ink:.2}"));
                        }
                    }
                    let g = set.ghost(c, f, chosen);
                    let ghost = ground.map(|x| contrast(g, x));
                    if ghost.iter().any(|r| *r < MARK) && !(chosen && c == NoteColours::Velocity) {
                        bad.push(format!("{id} {c:?} {f:?} {chosen}: ghost {ghost:?}"));
                    }
                }
                // The lanes' caps and curve, and the row's mark in its header.
                let (_, cap) = set.lane(c, f);
                if contrast(cap, t.row_white) < MARK {
                    bad.push(format!("{id} {c:?} {f:?}: cap"));
                }
                if contrast(set.row_mark(f), t.panel) < MARK {
                    bad.push(format!("{id} {f:?}: row mark"));
                }
            }
        }
    }
    bad.sort();
    bad.dedup();
    let n = bad.len();
    bad.truncate(60);
    assert!(
        bad.is_empty(),
        "{n} under their contrast:\n{}",
        bad.join("\n")
    );
}

#[test]
fn the_settings_number_names_a_colouring_and_jewel_is_the_default() {
    assert_eq!(NoteColours::of(NoteColours::DEFAULT), NoteColours::Jewel);
    assert_eq!(NoteColours::default(), NoteColours::Jewel);
    for c in NoteColours::ALL {
        assert_eq!(NoteColours::of(c.index()), c);
    }
    assert_eq!(NoteColours::of(200), NoteColours::Jewel);
}

#[test]
fn a_themes_set_is_worked_out_once() {
    let t = crate::theme::slate_lapis_calm().kit_tokens();
    let a = NoteSet::current(&t);
    let b = NoteSet::current(&t);
    assert!(Rc::ptr_eq(&a, &b));
    let p = NoteSet::current(&crate::theme::slate_lapis_paper().kit_tokens());
    assert!(!Rc::ptr_eq(&a, &p));
    assert!(Rc::ptr_eq(&a, &NoteSet::current(&t)));
}
