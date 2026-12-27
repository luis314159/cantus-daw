//! A selected note in a theme with a colour of its own for it (round 51, ADR 0201 §11):
//! its fill whatever the track, told from every other note, its name dark and read, and a ring
//! that carries it where the fill is as pale as the rows. A theme without one is as it was.

use super::*;
use crate::kit::color::contrast;

fn hues(theme: &crate::theme::Theme) -> Vec<Color32> {
    let mut all = cantus_core::Color::PALETTE.to_vec();
    all.extend(theme.track_colours().into_iter().flatten());
    let of = |c: &cantus_core::Color| Color32::from_rgb(c.r, c.g, c.b);
    all.iter().map(of).collect()
}

#[test]
fn a_theme_s_own_selected_note_stands_and_reads_on_every_track() {
    let mut found = Vec::new();
    let mut least = f32::MAX;
    for (id, make) in crate::kit::appearance::PRESETS {
        let theme = make();
        let s = Style::new(theme.kit_tokens());
        let own = s.t.note_selected;
        if own.a() == 0 {
            // The mix of the tint and the note's own colour, as before.
            let ink = NoteInk::of(Color32::from_rgb(0x4F, 0xA3, 0xC7), &s);
            assert!(!ink.pale && ink.own_selected.is_none(), "{id}");
            assert_eq!(ink.ring, crate::views::room::Room::of(&s.t).ink1, "{id}");
            continue;
        }
        found.push(id);
        for h in hues(&theme) {
            let ink = NoteInk::of(h, &s);
            assert_eq!(ink.selected(), own, "{id}: whatever the track");
            for v in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let c = contrast(own, ink.fill(v));
                least = least.min(c);
                assert!(c >= 3.0, "{id} {h:?} at {v}: {c:.2}:1 from another note");
            }
            let name = contrast(ink.name_on(own), own);
            assert!(name >= 4.5, "{id}: the name at {name:.2}:1");
            assert!(
                crate::kit::color::luminance(ink.name_on(own)) < crate::kit::color::luminance(own),
                "{id}: a dark name"
            );
            // Its fill or its ring stands on both rows, and so does its stem.
            for row in [s.t.row_white, s.t.row_black] {
                let by = if ink.pale { ink.ring } else { own };
                let c = contrast(by, row);
                assert!(c >= 3.0, "{id}: {c:.2}:1 on its row");
                let c = contrast(ink.selected_mark(), row);
                assert!(c >= 3.0, "{id}: its stem at {c:.2}:1");
            }
            if ink.pale {
                let c = contrast(ink.ring, own);
                assert!(c >= 3.0, "{id}: the ring at {c:.2}:1 on the note");
            }
        }
    }
    eprintln!("a selected note stands {least:.2}:1 from every other");
    assert_eq!(found, ["vitral", "obsidiana", "talavera", "aurora", "neon"]);
}

/// Zoomed far out, Talavera's selected notes are still told from a blue track's: yellow with
/// a line of the ring's along the foot, and the line alone under two pixels.
#[test]
fn a_speck_too_pale_for_its_row_keeps_both_colours() {
    let (_, make) = crate::kit::appearance::PRESETS
        .iter()
        .find(|(k, _)| *k == "talavera")
        .expect("it");
    let theme = make();
    let s = Style::new(theme.kit_tokens());
    let [_, _, _, _, _, _, blue, _] = theme.track_colours().expect("eight");
    let ink = NoteInk::of(Color32::from_rgb(blue.r, blue.g, blue.b), &s);
    let drawn = |h: f32| {
        let ctx = egui::Context::default();
        let mut seen = Vec::new();
        let mut out = ctx.run_ui(Default::default(), |ui| {
            let r = Rect::from_min_size(pos2(10.0, 10.0), vec2(20.0, h));
            crate::kit::with_brush(ui.painter(), |b| {
                note(b, r, &ink, Look::Selected, false, None, false, &s);
            });
        });
        out.textures_delta.clear();
        for c in &out.shapes {
            if let egui::Shape::Mesh(m) = &c.shape {
                for v in &m.vertices {
                    if !seen.contains(&v.color) {
                        seen.push(v.color);
                    }
                }
            }
        }
        seen
    };
    let (own, ring) = (s.t.note_selected, s.t.selection);
    assert_eq!(drawn(3.0), [own, ring]);
    assert_eq!(drawn(2.0), [own, ring]);
    assert_eq!(drawn(1.0), [ring]);
    let block = drawn(6.0);
    assert!(block.contains(&own) && block.contains(&ring), "{block:?}");
}

/// In the velocity lane a selected stem of Talavera's is yellow edged in cobalt from three
/// pixels wide, and cobalt alone under that; the other themes' stems are of one colour.
#[test]
fn a_selected_stem_keeps_both_colours_where_it_has_room() {
    for (id, make) in crate::kit::appearance::PRESETS {
        let s = Style::new(make().kit_tokens());
        let ink = NoteInk::of(Color32::from_rgb(0x4F, 0xA3, 0xC7), &s);
        for px in [1.0f32, 0.8, 0.5] {
            let own = (id == "talavera").then_some(s.t.note_selected);
            assert_eq!(ink.stem_inside(3.0 * px, px), own, "{id} at {px}");
            assert_eq!(ink.stem_inside(6.0 * px, px), own, "{id} at {px}");
            assert_eq!(ink.stem_inside(2.0 * px, px), None, "{id} at {px}");
        }
        if id == "talavera" {
            assert_eq!(ink.selected_mark(), s.t.selection, "its edge");
        }
    }
}

#[test]
fn a_ring_that_carries_the_note_is_a_whole_point_at_least() {
    let ring = |id: &str, px: f32| {
        let (_, make) = crate::kit::appearance::PRESETS
            .iter()
            .find(|(k, _)| *k == id)
            .expect("a theme");
        let s = Style::new(make().kit_tokens());
        let w = NoteInk::of(Color32::from_rgb(0x4F, 0xA3, 0xC7), &s).ring_width(px, &s);
        (w, s.k)
    };
    for ppp in [1.0f32, 1.25, 1.5, 2.0] {
        let px = 1.0 / ppp;
        let (w, k) = ring("talavera", px);
        assert!(w >= k - 1e-3 && w < k + px, "{ppp}: {w}");
        assert!(((w / px).round() - w / px).abs() < 1e-3, "whole pixels");
        assert_eq!(ring("vitral", px).0, px, "as it was");
    }
}
