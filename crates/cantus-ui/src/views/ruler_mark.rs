//! Where a ruler's mark of the playhead lies (round 51): the arrangement's tab, the piano
//! roll's marker and the pitch editor's, by one rule. The mark is centred on the playhead and
//! slides along at the ruler's ends so that it stays whole, while its point stays on the exact
//! time; a bar number it would cover is left out whole; a playhead out of view has none.

use crate::kit::text::{self, Text};
use crate::kit::{Brush, Style};
use egui::{pos2, Color32, Rect};

/// The span a mark takes across its ruler, and the playhead it points at.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct RulerMark {
    pub x: f32,
    pub left: f32,
    pub right: f32,
}

impl RulerMark {
    /// A mark `width` wide for a playhead at `x` of `ruler`; none out of view.
    pub fn at(x: f32, width: f32, ruler: Rect) -> Option<RulerMark> {
        // Half a point: a playhead on the first line in view is in view.
        if x < ruler.left() - 0.5 || x > ruler.right() + 0.5 {
            return None;
        }
        let left = (x - width * 0.5)
            .min(ruler.right() - width)
            .max(ruler.left());
        Some(RulerMark {
            x,
            left,
            right: left + width,
        })
    }

    /// Whether it lies over words `width` wide from `left`, or within `gap` of them.
    pub fn covers(&self, left: f32, width: f32, gap: f32) -> bool {
        left < self.right + gap && left + width > self.left - gap
    }

    /// [`RulerMark::covers`] for a label a ruler writes from `left`, to a point.
    pub fn over(&self, b: &Brush, left: f32, label: &Text<'_>, s: &Style) -> bool {
        // Measured only beside the mark.
        left < self.right + s.k && self.covers(left, text::measure(b.ctx(), label, s.tk()).x, s.k)
    }

    /// The marker: a triangle `height` tall pointing at the playhead on `foot`.
    pub fn paint(&self, b: &mut Brush, foot: f32, height: f32, ink: Color32) {
        let top = foot - height;
        b.polygon(
            &[
                pos2(self.left, top),
                pos2(self.right, top),
                pos2(self.x, foot),
            ],
            ink,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ruler() -> Rect {
        Rect::from_min_max(pos2(100.0, 0.0), pos2(300.0, 20.0))
    }

    #[test]
    fn a_mark_is_whole_inside_its_ruler_and_points_at_the_time() {
        for width in [8.5f32, 10.0, 54.0] {
            for x in [100.0f32, 101.0, 104.9, 200.0, 296.0, 300.0] {
                let m = RulerMark::at(x, width, ruler()).expect("in view");
                assert!((m.right - m.left - width).abs() < 1e-3);
                assert!(m.left >= 100.0 && m.right <= 300.0 + 1e-3, "{x}: {m:?}");
                assert!(m.x == x && m.left <= x && x <= m.right + 1e-3, "{m:?}");
            }
            let m = RulerMark::at(200.0, width, ruler()).expect("in view");
            assert_eq!((m.left + m.right) * 0.5, 200.0, "centred in the middle");
        }
        assert_eq!(RulerMark::at(98.0, 10.0, ruler()), None);
        assert_eq!(RulerMark::at(302.0, 10.0, ruler()), None);
    }

    #[test]
    fn it_covers_what_it_touches() {
        let m = RulerMark::at(200.0, 10.0, ruler()).expect("in view"); // 195 to 205
        assert!(m.covers(203.0, 6.0, 0.0) && m.covers(190.0, 6.0, 0.0));
        assert!(!m.covers(205.0, 6.0, 0.0) && !m.covers(180.0, 15.0, 0.0));
        assert!(m.covers(205.5, 6.0, 1.0), "within the gap");
    }
}
