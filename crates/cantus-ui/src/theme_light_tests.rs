//! The quiet lights: the pictures are whole and small, and each stands where the designer's
//! table says (`theme-build.md` §2, `tools/themes/five/quiet.py`).

use super::*;
use crate::kit::appearance::PRESETS;

fn place(id: &str) -> Place {
    of(id).expect(id).place
}

/// Every shipped theme that names a light has it, only round 51's five do, and an unknown
/// name is no light.
#[test]
fn the_five_have_a_light_and_no_other_theme_does() {
    let mut lit = Vec::new();
    for (id, make) in PRESETS {
        let name = make().light;
        assert_eq!(of(&name).is_some(), !name.is_empty(), "{id}: {name}");
        if !name.is_empty() {
            lit.push(id);
        }
    }
    assert_eq!(lit, LIGHTS.iter().map(|l| l.id).collect::<Vec<_>>());
    assert!(of("").is_none() && of("a picture of mine").is_none());
}

/// The five assets decode at the sizes the table gives, draw something, and together stay
/// under 1.5 MB.
#[test]
fn the_pictures_decode_and_are_small() {
    let mut bytes = 0;
    for l in &LIGHTS {
        let (want, n) = match l.picture {
            Picture::Png(b) => {
                assert_eq!(l.picture.raster(vec2(300.0, 200.0), 2.0), [0, 0]);
                let size = match l.id {
                    "vitral" => [1144, 598],
                    "aurora" => [1448, 480],
                    _ => [1755, 1120],
                };
                (size, b.len())
            }
            Picture::Svg(s) => {
                let of = if l.id == "talavera" {
                    vec2(96.0, 96.0)
                } else {
                    vec2(678.0, 170.0)
                };
                let px = l.picture.raster(of, 1.5);
                (px.map(|v| v as usize), s.len())
            }
        };
        bytes += n;
        let img = l.picture.draw(want.map(|v| v as u32)).expect(l.id);
        assert_eq!(img.size, want, "{}", l.id);
        let shown = |c: &Color32| c.r().max(c.g()).max(c.b()) > 40;
        let n = img.pixels.iter().filter(|c| shown(c)).count();
        assert!(n * 50 > img.pixels.len(), "{}: {n} pixels lit", l.id);
        if l.paint {
            let clear = img.pixels.iter().filter(|c| c.a() < 255).count();
            assert!(clear > 0, "{}: its paint lets the glaze through", l.id);
        }
    }
    assert!(bytes < 1_500_000, "{bytes} bytes");
}

/// The places in lanes of 702 × 349 points, the approved sheet's.
#[test]
fn each_picture_stands_where_the_sheet_has_it() {
    let v = Rect::from_min_size(pos2(200.0, 100.0), vec2(702.0, 349.0));
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    let r = place("vitral").put(v, 1.0);
    assert!(near(r.first.width(), 2.60 * 349.0) && near(r.first.height(), 1.36 * 349.0));
    assert!(near(r.first.center().x, 902.0 - 0.805 * 349.0));
    assert!(near(r.first.center().y, 100.0 + 174.5) && !r.left && !r.down);
    let r = place("obsidiana").put(v, 1.0);
    assert_eq!(r.first.size(), vec2(678.0, 170.0));
    assert_eq!(r.first.right_top(), v.right_top());
    assert!(r.left && !r.down);
    let r = place("talavera").put(v, 1.0);
    assert_eq!(r.first.size(), vec2(96.0, 96.0));
    assert!(r.first.right_top() == v.right_top() && r.left && r.down);
    let r = place("aurora").put(v, 1.0);
    assert!(near(r.first.width(), 3.017 * 349.0) && near(r.first.height(), 349.0));
    assert_eq!(r.first.right_top(), v.right_top());
    let r = place("neon").put(v, 1.0);
    assert!(near(r.first.width(), 702.0) && near(r.first.right(), 902.0));
    assert!(near(r.first.top() + 217.3, 100.0 + 0.485 * 349.0));
}

/// A picture drawn in shapes is a whole number of pixels at every size of the lanes and
/// every scale, and its raster is that size.
#[test]
fn a_drawn_picture_lands_on_the_pixels() {
    for id in ["obsidiana", "talavera"] {
        let l = of(id).expect(id);
        for ppp in [1.0f32, 1.25, 1.5, 2.0] {
            for h in [120.0f32, 349.0, 411.0, 900.0] {
                let v = Rect::from_min_size(Pos2::ZERO, vec2(1000.0, h));
                let size = l.place.put(v, ppp).first.size();
                let px = l.picture.raster(size, ppp);
                for (points, px) in [(size.x, px[0]), (size.y, px[1])] {
                    assert!((points * ppp - px as f32).abs() < 1e-2, "{id} {ppp} {h}");
                }
            }
        }
    }
}

/// Each fade is nothing at the song's edge, never falls as it goes, and is flat past its
/// steps; the light is nothing in a small room and whole in a large one.
#[test]
fn the_fades_begin_at_nothing() {
    for l in &LIGHTS {
        for room in [200.0f32, 702.0, 1900.0] {
            let (over, n) = l.place.steps(room);
            assert!(n >= 8, "{}", l.id);
            assert_eq!(l.place.fade(0.0, 1.0, room), 0.0, "{}", l.id);
            let mut was = 0.0;
            for i in 0..=200 {
                let f = l.place.fade(i as f32 * room / 200.0, 1.0, room);
                assert!((was - 1e-6..=1.0).contains(&f), "{}: {f}", l.id);
                was = f;
            }
            let last = l.place.fade(over, 1.0, room);
            assert_eq!(last, l.place.fade(over * 3.0, 1.0, room), "{}", l.id);
        }
    }
    let tiles = place("talavera");
    let (top, foot) = (tiles.fade(900.0, 0.0, 936.0), tiles.fade(900.0, 1.0, 936.0));
    assert!((top - 0.55).abs() < 1e-6 && (foot - 1.0).abs() < 1e-6);
    assert_eq!(presence(160.0, 400.0), 0.0);
    assert_eq!(presence(400.0, 120.0), 0.0);
    assert_eq!(presence(360.0, 220.0), 1.0);
}

/// The candle burns under the lanes' foot, left of their right edge, at any size (a low and
/// narrow room crosses its limits).
#[test]
fn the_candle_burns_at_the_foot() {
    for size in [vec2(702.0, 349.0), vec2(300.0, 130.0), vec2(3000.0, 560.0)] {
        let g = size.x.min(2.0 * size.y).max(400.0);
        let x = size.x - 0.45 * g;
        let at = |x: f32, y: f32| glow(vec2(x, y), size, 500.0);
        assert!(at(x, size.y) > 0.9, "{size:?}: {}", at(x, size.y));
        assert!(at(x, 0.0) < at(x, size.y * 0.5));
        assert!(at(x - 0.5 * g, size.y) < at(x, size.y));
        assert_eq!(glow(vec2(x, size.y), size, 0.0), 0.0);
    }
}
