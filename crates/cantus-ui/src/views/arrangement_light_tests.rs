//! The quiet light's edge, meshes and memory. (What it does in the app is
//! `tests/themes51_e2e.rs`; what it costs, `tests/arrange_frame.rs`.)

use super::*;
use crate::theme_light::{of, LIGHTS};

fn lanes() -> Rect {
    Rect::from_min_size(pos2(200.0, 100.0), vec2(1200.0, 420.0))
}

fn made(from: f32, ppp: f32) -> Painted {
    Painted {
        lanes: lanes(),
        from,
        share: 1.0,
        picture: TextureId::Managed(7),
        ppp,
    }
}

/// The edge goes right at once and comes back left smoothly in [`BACK`] seconds, never past
/// where it is going; one that turns back on its way goes on from where it was.
#[test]
fn the_edge_goes_right_at_once_and_comes_back_in_time() {
    let mut e = Edge::default();
    assert_eq!(e.at(16.0, 0.0), (16.0, false));
    assert_eq!(e.at(40.0, 0.1), (40.0, false));
    assert_eq!(e.at(16.0, 0.2), (40.0, true));
    let mut was = 40.0;
    for i in 1..10 {
        let (at, moving) = e.at(16.0, 0.2 + BACK * i as f64 / 10.0);
        assert!(moving && at < was && at > 16.0, "{i}: {at}");
        was = at;
    }
    assert_eq!(e.at(16.0, 0.2 + BACK + 1e-6), (16.0, false));
    // Turned back half way.
    e.at(8.0, 1.0);
    let (half, _) = e.at(8.0, 1.0 + BACK / 2.0);
    let (on, moving) = e.at(4.0, 1.0 + BACK / 2.0);
    assert!((on - half).abs() < 1e-5 && moving, "{half} then {on}");
    // The song grows past it while it comes: at once.
    assert_eq!(e.at(20.0, 1.2), (20.0, false));
}

/// No vertex is left of the edge or right of the lanes; nothing shows at the edge itself;
/// light adds (no alpha), paint covers; the picture is read inside itself.
#[test]
fn every_mesh_begins_at_nothing_at_the_edge() {
    let v = lanes();
    for light in &LIGHTS {
        for from in [-300.0, 200.0, 460.0, 1000.0] {
            for ppp in [1.0, 1.25, 2.0] {
                let mut m = Mesh::default();
                pictures(&mut m, light, &made(from, ppp));
                assert!(m.is_valid() && !m.is_empty(), "{} {from}", light.id);
                let mut lit = 0;
                for p in &m.vertices {
                    assert!(p.pos.x >= from.max(v.left()) - 1e-3, "{}", light.id);
                    assert!(p.pos.x <= v.right() && p.pos.y >= v.top() && p.pos.y <= v.bottom());
                    for c in [p.uv.x, p.uv.y] {
                        assert!((-1e-3..=1.001).contains(&c), "{}: {:?}", light.id, p.uv);
                    }
                    if p.pos.x <= from {
                        assert_eq!(p.color, Color32::TRANSPARENT, "{}", light.id);
                    }
                    assert_eq!(p.color.a() > 0, light.paint && p.color.r() > 0);
                    lit += usize::from(p.color.r() > 0);
                }
                assert!(lit > 0, "{} {from}", light.id);
            }
        }
    }
}

/// The copies of a picture that repeats cover the empty ground whole, none over another.
#[test]
fn the_tiles_cover_the_ground_once() {
    let v = lanes();
    let from = 460.0;
    let mut m = Mesh::default();
    pictures(&mut m, of("talavera").expect("talavera"), &made(from, 1.25));
    let area: f32 = m
        .triangles()
        .map(|t| {
            let [a, b, c] = t.map(|i| m.vertices[i as usize].pos);
            ((b - a).x * (c - a).y - (b - a).y * (c - a).x).abs() * 0.5
        })
        .sum();
    let ground = (v.right() - from) * v.height();
    assert!((area / ground - 1.0).abs() < 1e-3, "{area} of {ground}");
}

/// The candle is Obsidian & Marigold's, light alone, brightest at the foot.
#[test]
fn the_candle_is_light_alone() {
    let light = of("obsidiana").expect("obsidiana");
    let (hue, strength) = light.glow.expect("a candle");
    let mut m = Mesh::default();
    candle_glow(&mut m, light, &made(460.0, 1.0), hue, strength);
    assert!(m.is_valid() && !m.is_empty());
    let best = m.vertices.iter().max_by_key(|p| p.color.r()).expect("some");
    assert!(best.pos.y > lanes().bottom() - 40.0, "{:?}", best.pos);
    let most = (255.0 * strength) as u8;
    assert!(best.color.r() > most / 2 && best.color.r() <= most + 1);
    assert!(m.vertices.iter().all(|p| p.color.a() == 0));
    let right = m.vertices.iter().map(|p| p.pos.x).fold(0.0, f32::max);
    assert_eq!(right, lanes().right(), "it reaches the lanes' edge");
    for other in LIGHTS.iter().filter(|l| l.id != "obsidiana") {
        assert!(other.glow.is_none(), "{}", other.id);
    }
}

/// The same lanes and edge are the same meshes, not made again; another edge is not.
#[test]
fn a_still_frame_keeps_its_meshes() {
    let light = of("obsidiana").expect("obsidiana");
    let mut st = State::default();
    st.lay(light, made(460.0, 1.0));
    let first = st.meshes.clone();
    st.lay(light, made(460.0, 1.0));
    for (a, b) in st.meshes.iter().zip(&first) {
        assert!(Arc::ptr_eq(a, b) && !a.is_empty());
    }
    st.lay(light, made(480.0, 1.0));
    assert!(!Arc::ptr_eq(&st.meshes[0], &first[0]), "a frame holds it");
}

/// One picture in memory, made off this thread and freed when another light is worn or
/// none is; the same light worn again keeps it.
#[test]
fn a_picture_is_freed_with_its_theme() {
    let ctx = Context::default();
    let count = || ctx.tex_manager().read().num_allocated();
    let none = count();
    let mut st = State::default();
    let light = of("talavera").expect("talavera");
    st.wear(Some(light));
    assert!(!st.has_picture());
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !st.has_picture() && std::time::Instant::now() < until {
        st.picture(&ctx, light, [96, 96], 0.0);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert!(st.has_picture() && count() == none + 1);
    st.wear(Some(light));
    assert!(st.has_picture(), "kept");
    // Another size: the old one shows until the new one lands, then goes.
    st.picture(&ctx, light, [120, 120], 0.0);
    assert!(st.has_picture() && st.coming.is_some());
    while st.coming.is_some() && std::time::Instant::now() < until {
        st.picture(&ctx, light, [120, 120], 0.0);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert_eq!(count(), none + 1);
    st.wear(None);
    assert!(!st.has_picture() && count() == none, "freed");
}
