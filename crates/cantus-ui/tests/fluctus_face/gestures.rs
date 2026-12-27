//! The pointer on Fluctus's curve: a point goes with it from where it was taken, and a segment
//! that holds its level does not bend.

use super::*;
use egui::CursorIcon;

/// The place `u` (0 … 2, over both cycles) at the level `v` on the glass.
fn at(plot: Rect, u: f32, v: f32) -> Pos2 {
    plot.left_bottom() + Vec2::new(plot.width() * u * 0.5, -plot.height() * v)
}

/// The glass with a point at the cycle's start and one in its middle, both at 50 %, and no
/// grid.
fn two_points() -> Rig {
    let mut r = Rig::new();
    r.app.set_unit_view("fluctus", "editor");
    r.set(&[
        ("p0.x", 0.0),
        ("p0.y", 0.5),
        ("p0.s", 0.0),
        ("p1.x", 0.5),
        ("p1.y", 0.5),
        ("p1.s", 0.0),
    ]);
    r.frames(2);
    r.click(r.hits().grid[0].center());
    r
}

/// Taken off its centre, in either cycle, a point moves by what the pointer moves: it never
/// jumps under it, nor from one end of the cycle to the other.
#[test]
fn a_point_taken_off_its_centre_keeps_its_distance() {
    let _turn = turn();
    let mut r = two_points();
    let plot = r.hits().plot;
    let (wide, high) = (plot.width() * 0.5, plot.height());
    for (u, x, y, off, by) in [
        (
            0.5,
            "p1.x",
            "p1.y",
            Vec2::new(4.0, -4.0),
            Vec2::new(0.0, 40.0),
        ),
        (
            0.5,
            "p1.x",
            "p1.y",
            Vec2::new(-4.0, 3.0),
            Vec2::new(60.0, -30.0),
        ),
        (
            1.5,
            "p1.x",
            "p1.y",
            Vec2::new(5.0, 2.0),
            Vec2::new(-50.0, 0.0),
        ),
        (
            1.0,
            "p0.x",
            "p0.y",
            Vec2::new(3.0, 3.0),
            Vec2::new(0.0, -40.0),
        ),
        (
            1.0,
            "p0.x",
            "p0.y",
            Vec2::new(-3.0, 0.0),
            Vec2::new(-40.0, 0.0),
        ),
    ] {
        let was = (r.get(x), r.get(y));
        r.drag(at(plot, u, was.1) + off, by);
        let want = (
            (was.0 + by.x / wide).clamp(0.0, 1.0),
            (was.1 - by.y / high).clamp(0.0, 1.0),
        );
        let now = (r.get(x), r.get(y));
        assert!(
            (now.0 - want.0).abs() < 1e-3 && (now.1 - want.1).abs() < 1e-3,
            "taken {off:?} off at {u}, moved {by:?}: {now:?}, not {want:?}"
        );
        r.app.undo();
        assert_eq!((r.get(x), r.get(y)), was, "one step of undo");
        r.frames(24);
    }
}

/// A drag on a held segment changes nothing and leaves no step to undo, and the pointer says
/// so; over one that bends it shows which way.
#[test]
fn a_held_segment_does_not_bend_and_the_pointer_says_so() {
    let _turn = turn();
    let mut r = two_points();
    let plot = r.hits().plot;
    let out = r.get("out");
    r.set(&[("p0.s", 2.0), ("out", -3.0)]);
    r.frames(2);
    let bend = r.get("p0.t");
    let held = at(plot, 0.25, 0.3);
    r.frame(vec![Event::PointerMoved(held)]);
    r.frame(vec![Event::PointerMoved(held)]);
    assert_ne!(r.cursor, CursorIcon::ResizeVertical, "it does not bend");
    r.frame(vec![Rig::button(held, true)]);
    for i in 1..=4 {
        let to = held - Vec2::new(0.0, 15.0 * i as f32);
        r.frame(vec![Event::PointerMoved(to)]);
    }
    assert_eq!(r.cursor, CursorIcon::NotAllowed, "the drag is refused");
    r.frame(vec![Rig::button(held - Vec2::new(0.0, 60.0), false)]);
    r.frames(2);
    assert_ne!(r.cursor, CursorIcon::NotAllowed, "let go");
    assert_eq!(r.get("p0.t"), bend, "nothing changed");
    r.app.undo();
    assert_eq!(r.get("out"), out, "and no step before the last one made");

    // The next segment bends, and shows it.
    let free = at(plot, 0.75, 0.3);
    r.frame(vec![Event::PointerMoved(free)]);
    r.frame(vec![Event::PointerMoved(free)]);
    assert_eq!(r.cursor, CursorIcon::ResizeVertical);
    let bend = r.get("p1.t");
    r.drag(free, Vec2::new(0.0, -40.0));
    assert_ne!(r.get("p1.t"), bend, "bent");
    r.app.undo();
    assert_eq!(r.get("p1.t"), bend, "one step of undo");
}
