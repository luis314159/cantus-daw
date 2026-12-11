//! A note clip's content in the arrangement's calm dress (round 48, ADR 0186; the desk
//! audit's A3): drum hits as ticks that stand on their row's foot, as tall as they are
//! loud; notes as 3-pt bars with rounded ends, the clip's own pitches over its height. From
//! six points a beat; farther out the contour and the pulse of `clip_content` stay.

use super::super::clip_content::{self, Midi, Summary, Zoom};
use super::super::TimelineGeometry;
use crate::kit::{Brush, Fill};
use crate::views::ticks_to_beats;
use cantus_core::Ticks;
use egui::{pos2, vec2, Rect};

/// A clip of more notes than this draws them square: a song of one clip costs what it did.
const ROUND_MOST: usize = 2_000;

/// How a clip's pitches lie over `h` points (`k` the scale): the top of the highest note
/// from the area's top, a pitch's place under it, the bars' height.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Lie {
    pub pad: f32,
    pub per: f32,
    pub bar: f32,
    /// Places by rank among the pitches in use, not by pitch: a clip too wide for both its
    /// thirds to part.
    pub ranked: bool,
}

/// The lie of the pitches in `mask` over `h` points.
pub fn lie(mask: u128, h: f32, k: f32) -> Lie {
    let lo = mask.trailing_zeros().min(127) as f32;
    let hi = 127.0 - mask.leading_zeros().min(127) as f32;
    let bar = if h >= 44.0 * k { 4.0 } else { 3.0 } * k;
    let room = (h - bar).max(0.0);
    let most = 3.5 * k;
    let span = (hi - lo).max(1.0);
    let per = (room / span).min(most);
    // A third apart, two bars would overlap: one row a pitch in use.
    let ranked = per * 3.0 < bar;
    let (per, span) = if ranked {
        let n = (mask.count_ones() as f32 - 1.0).max(1.0);
        ((room / n).min(most), n)
    } else {
        (per, if hi > lo { span } else { 0.0 })
    };
    Lie {
        pad: ((h - bar - per * span) * 0.5).max(0.0),
        per,
        bar,
        ranked,
    }
}

/// Paint them. `k` is the interface's scale.
pub fn midi(
    b: &mut Brush,
    geo: &TimelineGeometry,
    m: &Midi<'_>,
    k: f32,
    at: &mut Vec<Ticks>,
    cols: &mut Vec<(f32, f32)>,
) {
    let Summary { mask, .. } = m.sum;
    if mask == 0 {
        return;
    }
    if Zoom::of(m.px_per_beat) == Zoom::Far {
        clip_content::midi(b, geo, m, at, cols);
        return;
    }
    let inner = m.inner;
    let px = b.px();
    let above = |p: u8| {
        mask.checked_shr(u32::from(p & 127) + 1)
            .unwrap_or(0)
            .count_ones() as f32
    };
    let hi_p = 127.0 - mask.leading_zeros() as f32;
    let rows = mask.count_ones().max(1) as f32;
    let row_h = inner.height() / rows;
    let l = lie(mask, inner.height(), k);
    let round = m.clip.notes.len() <= ROUND_MOST;
    let x_of = |t: Ticks| geo.x(ticks_to_beats(t));
    let (vis_l, vis_r) = m.vis;
    // Sorted by start: a clip that does not repeat begins at the first note that can reach
    // the left edge (a long look back for held notes) and stops past the right one.
    let to_content =
        |beats: f32| crate::views::beats_to_ticks(beats.max(0.0)) - m.shown.start + m.shown.offset;
    let once = m.shown.period().is_none();
    let skip = if once {
        let first = to_content(vis_l) - Ticks::beats(64);
        m.clip.notes.partition_point(|n| n.start < first)
    } else {
        0
    };
    let last_on = to_content(vis_r);
    let mut last_end = [f32::NEG_INFINITY; 128];
    for n in &m.clip.notes[skip..] {
        if once && n.start > last_on {
            break;
        }
        m.shown.timeline_positions(n.start, at);
        let lane = usize::from(n.pitch & 127);
        for on in at.iter().copied() {
            let (b0, b1) = (ticks_to_beats(on), ticks_to_beats(on + n.length));
            if b1 < vis_l || b0 > vis_r {
                continue;
            }
            let x0 = x_of(on);
            if m.drums {
                let x = b.snap(x0.max(m.left));
                let w = (2.0 * k).max(px);
                if x >= m.right || x < last_end[lane] + px {
                    continue;
                }
                last_end[lane] = x + w;
                // Its row's foot, and as tall as it is loud: the row's height at 127.
                let foot = inner.top() + row_h * (above(n.pitch) + 1.0)
                    - if rows > 1.0 { px } else { 0.0 };
                let tall = (row_h - if rows > 1.0 { 2.0 * px } else { 0.0 }).max(px);
                let h = (tall * f32::from(n.velocity) / 127.0).max((tall * 0.2).max(2.0 * px));
                let r = Rect::from_min_max(pos2(x, foot - h), pos2((x + w).min(m.right), foot));
                b.rect(b.snap_rect(r), Fill::Solid(m.ink));
                continue;
            }
            let x0 = x0.max(m.left);
            let full = x_of(on + n.length).min(m.right);
            let x1 = full.max(x0 + l.bar).min(m.right);
            // A pixel of ground between two notes that follow each other on a row.
            let x0 = if x0 < last_end[lane] + px {
                if x1 <= last_end[lane] + 2.0 * px {
                    continue;
                }
                last_end[lane] + px
            } else {
                x0
            };
            if x0 >= m.right || x1 <= x0 {
                continue;
            }
            last_end[lane] = x1;
            let place = if l.ranked {
                above(n.pitch)
            } else {
                hi_p - f32::from(n.pitch & 127)
            };
            let top = b.snap(inner.top() + l.pad + l.per * place);
            let r = Rect::from_min_max(pos2(x0, top), pos2(x1, top + l.bar));
            if round {
                bar(b, r, m.ink);
            } else {
                b.rect(b.snap_rect(r), Fill::Solid(m.ink));
            }
        }
    }
}

/// A bar with round ends, on the pixel grid: a pixel of it cut at each corner (two at
/// 200 %, and so on) — two or three rects where a rounded rect's fans cost ten times that.
fn bar(b: &mut Brush, r: Rect, ink: egui::Color32) {
    let r = b.snap_rect(r);
    let px = b.px();
    let n = ((r.height() / px / 3.0).round() as usize).clamp(1, 4);
    // Too short to have ends: a square dot.
    if r.width() < (2 * n + 2) as f32 * px {
        b.rect(r, Fill::Solid(ink));
        return;
    }
    for i in 0..=n {
        let cut = vec2(i as f32 * px, (n - i) as f32 * px);
        b.rect(r.shrink2(cut), Fill::Solid(ink));
    }
}

#[cfg(test)]
mod tests {
    use super::lie;

    fn mask(pitches: &[u8]) -> u128 {
        pitches.iter().fold(0, |m, p| m | 1u128 << p)
    }

    /// The clip's own pitches fill its height, never past it; one pitch sits in its middle;
    /// a clip of five octaves lies by rank, so its thirds still part.
    #[test]
    fn the_pitches_fill_the_clip_and_stay_inside_it() {
        for (pitches, h) in [
            (vec![60u8], 24.0f32),
            (vec![60, 64, 67], 24.0),
            (vec![36, 60, 96], 24.0),
            (vec![48, 49, 50, 51], 60.0),
            (vec![0, 127], 10.0),
        ] {
            let m = mask(&pitches);
            let l = lie(m, h, 1.0);
            let span = if l.ranked {
                pitches.len() as f32 - 1.0
            } else {
                f32::from(*pitches.last().unwrap() - pitches[0])
            };
            assert!(l.pad >= 0.0 && l.bar >= 3.0, "{pitches:?} {l:?}");
            assert!(
                l.pad + l.per * span + l.bar <= h + 1e-3,
                "{pitches:?} {l:?} past {h}"
            );
        }
        assert!(lie(mask(&[36, 40, 43, 96]), 24.0, 1.0).ranked);
        assert!(!lie(mask(&[60, 64, 67]), 24.0, 1.0).ranked);
        let one = lie(mask(&[60]), 24.0, 1.0);
        assert!((one.pad - 10.5).abs() < 1e-3, "{one:?}");
    }
}
