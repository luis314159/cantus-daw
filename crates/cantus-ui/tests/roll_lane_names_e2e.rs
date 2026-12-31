//! r51:theme — the lanes' names beside the piano roll's keys, through `CantusApp::assemble`:
//! zoomed out to the narrowest keyboard every lane's name is whole, or a whole short word with
//! the full one in the tip, in both languages.

mod paths_rig;

use cantus_core::clip_lanes::LaneKind;
use cantus_core::model::note_expr::ExprKind;
use cantus_core::{Project, Ticks};
use cantus_ui::i18n::{set_thread_locale, t, Locale};
use cantus_ui::kit::text::probe;
use cantus_ui::views::piano_roll::lanes;
use egui::{pos2, vec2};
use paths_rig::*;

const LANES: [LaneKind; 6] = [
    LaneKind::PitchBend,
    LaneKind::Pressure,
    LaneKind::Cc(1),
    LaneKind::Cc(4),
    LaneKind::Cc(20),
    LaneKind::Cc(64),
];

fn song() -> Project {
    let mut p = Project::new("Lanes");
    let mut t = p.make_track("Lead");
    let mut c = p.make_clip("Tune", Ticks::ZERO, Ticks::beats(8));
    for (i, k) in [60u8, 64, 67, 72].into_iter().enumerate() {
        let n = p.make_note(Ticks::beats(i as i64), Ticks::QUARTER, k, 100);
        c.notes.push(n);
    }
    t.clips.push(c);
    p.tracks.push(t);
    p
}

/// What the lanes shown are called, and the velocity's word as the keyboard has room for it.
fn names(r: &Rig, velocity: &str) -> Vec<String> {
    let mut out = vec![
        t(velocity),
        t("automodes.lane.release"),
        t("roll.lane.tech"),
    ];
    let steps = ["chance", "repeat", "pan", "fine"];
    for (key, plays) in steps.iter().zip(r.app.piano_roll.lanes.plays) {
        if plays {
            out.push(t(&format!("rack_look.lane.{key}")));
        }
    }
    out.extend(ExprKind::ALL.iter().map(|k| t(k.key())));
    out.extend(LANES.iter().map(|k| lanes::lane_name(*k)));
    out
}

#[test]
fn every_lane_s_name_is_whole_zoomed_out_and_the_tip_has_the_full_one() {
    let mut r = Rig::new(song());
    r.size = vec2(1920.0, 1400.0);
    r.pointer = pos2(900.0, 20.0);
    let (track, clip) = {
        let t = &r.app.project().tracks[0];
        (t.id, t.clips[0].id)
    };
    r.app.open_clip_editor(track, clip);
    r.idle(4);
    for k in LANES {
        assert!(lanes::add_lane(&mut r.app, track, clip, k), "{k:?}");
    }
    let v = &mut r.app.piano_roll;
    v.vel_h = 520.0;
    v.lanes.release = true;
    v.lanes.art = true;
    v.lanes.step = [true; 4];
    v.lanes.expr = [true; 3];
    // The velocity's word: short on the narrowest keyboard, whole on a wide one.
    for (key_height, word) in [
        (6.0, "pianoroll.velocity.short"),
        (24.0, "pianoroll.velocity"),
    ] {
        for locale in [Locale::En, Locale::Es] {
            set_thread_locale(locale);
            let mut seen = Vec::new();
            for scroll in [0.0, 260.0, 1.0e4] {
                r.app.piano_roll.key_height = key_height;
                r.app.piano_roll.lanes.scroll = scroll;
                r.idle(3);
                assert_eq!(r.app.piano_roll.key_height, key_height, "the zoom holds");
                probe::start();
                r.idle(1);
                let full = names(&r, "pianoroll.velocity");
                let cut: Vec<_> = probe::take()
                    .into_iter()
                    .filter(|c| {
                        full.iter()
                            .any(|n| n.to_uppercase() == c.full.to_uppercase())
                    })
                    .collect();
                assert!(cut.is_empty(), "{locale:?} at {key_height}: {cut:?}");
                let shown = r.texts.iter().filter(|t| t.seen.is_positive());
                seen.extend(shown.map(|t| t.text.trim().to_uppercase()));
                if scroll == 0.0 {
                    r.shot(&format!("roll-lanes-{key_height}-{locale:?}"));
                    // The velocity's head: its word beside the grid, and its tip.
                    let grid = r.app.piano_roll.grid_rect;
                    let at = r
                        .texts
                        .iter()
                        .filter(|p| p.text.trim() == t(word) && p.rect.right() <= grid.left())
                        .max_by(|a, b| a.rect.top().total_cmp(&b.rect.top()))
                        .cloned()
                        .unwrap_or_else(|| panic!("{locale:?} at {key_height}: no {:?}", t(word)));
                    assert!(!at.elided && at.rect.top() >= grid.bottom());
                    let tip = r.hint_at(at.rect.center());
                    assert_eq!(tip, Some(t("pianoroll.velocity")), "the full word");
                }
            }
            for name in names(&r, word) {
                assert!(
                    seen.contains(&name.to_uppercase()),
                    "{locale:?} at {key_height}: {name:?} is not on screen"
                );
            }
        }
    }
    set_thread_locale(Locale::En);
}
