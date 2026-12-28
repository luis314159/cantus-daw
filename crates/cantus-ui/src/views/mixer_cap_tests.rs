//! The default fader cap (*Studio, line*) as it is seen: its coloured line is what shows the
//! fader's place, so it stands at 3:1 on both sides — the cap above and below it, the strip
//! at the cap's left and right — on every strip in every theme, read from the drawn pixels.
//! (The colour a theme gives the cap is held apart: `fader_cap` in `arrangement_legibility`.)

use super::*;
use crate::kit::appearance::PRESETS;
use crate::kit::color::contrast;
use crate::kit::desk_tokens::{self, with_track_colour, TrackColour};
use crate::kit::Style;
use crate::views::mixer::head;
use tiny_skia::Pixmap;

/// The line, the cap over it, the cap under it and the strip beside the cap, as drawn on a
/// strip of `p` at `k` pixels a point.
fn seen(p: &Pal, hue: Option<Color32>, chosen: bool, hot: bool, k: f32) -> [Color32; 4] {
    // A Wide strip's cap with its rim (`look::geom`).
    let (w, h) = ((24.0 * k).round(), (15.0 * k).round());
    let m = (4.0 * k).round();
    let (pw, ph) = ((w + 2.0 * m) as u32, (h + 2.0 * m) as u32);
    let mut pix = Pixmap::new(pw, ph).expect("a cap's pixels");
    pix.fill(ts(p.surface, 1.0));
    let d = designs::studio_line(p, hue, hot);
    designs::draw_studio_line(&mut pix, (m, m), w, h, k, chosen, &d);
    let at = |x: u32, y: u32| {
        let c = pix.pixel(x, y).expect("inside").demultiply();
        Color32::from_rgb(c.red(), c.green(), c.blue())
    };
    // From the cap's middle up and down to where the line ends.
    let (x, mid) = (pw / 2, ph / 2);
    let line = at(x, mid);
    let over = (0..mid).rev().map(|y| at(x, y)).find(|c| *c != line);
    let under = (mid..ph).map(|y| at(x, y)).find(|c| *c != line);
    [
        line,
        over.expect("the cap over the line"),
        under.expect("the cap under the line"),
        at(1, mid),
    ]
}

#[test]
fn the_cap_s_line_stands_on_both_sides_on_every_strip_in_every_theme() {
    let mut bad = Vec::new();
    // Themes where the line held on its cap alone would be lost on the strip.
    let mut lost = std::collections::BTreeSet::new();
    let mut table = String::new();
    for (id, make) in PRESETS {
        let theme = make();
        let s = Style::new(theme.kit_tokens());
        let desk = Pal::of(&s);
        // Every colour a strip can wear: the program's, the theme's own, white and black (a
        // colour is the user's to pick), and none.
        let mut hues = cantus_core::Color::PALETTE.to_vec();
        hues.extend(theme.track_colours().into_iter().flatten());
        let mut hues: Vec<Option<Color32>> = hues
            .iter()
            .map(|c| Some(Color32::from_rgb(c.r, c.g, c.b)))
            .collect();
        hues.extend([Some(s.t.light), Some(s.t.ink), None]);
        let (mut on_cap, mut on_strip, mut body) = (f32::MAX, f32::MAX, f32::MAX);
        for level in TrackColour::ALL {
            with_track_colour(level, || {
                let master = Some(desk_tokens::of(&s.t).master_band);
                // A strip in its colour; a VCA's and the master's, on the plain body.
                let strips = hues
                    .iter()
                    .flat_map(|h| [(*h, *h), (None, *h)])
                    .chain([(None, master)]);
                for (ground, hue) in strips {
                    for (chosen, hot) in [(false, false), (true, false), (false, true)] {
                        let p = desk.strip(&s, ground, chosen);
                        // As `mixer_rows` gives it: the strip's band.
                        let worn = hue.map(|h| head::bright_band(&s, h).0);
                        let raw = ensure_contrast(
                            worn.unwrap_or(p.metal[0]),
                            designs::studio(&p, worn, false, hot).body[1],
                            3.0,
                        );
                        if contrast(raw, p.surface) < 3.0 {
                            lost.insert(id);
                        }
                        for k in [1.0, 1.5, 2.0] {
                            let [line, over, under, strip] = seen(&p, worn, chosen, hot, k);
                            assert_eq!(strip, p.surface, "{id}: the strip beside the cap");
                            let cap = contrast(line, over).min(contrast(line, under));
                            let side = contrast(line, strip);
                            on_cap = on_cap.min(cap);
                            on_strip = on_strip.min(side);
                            body = body.min(contrast(over, strip));
                            if cap.min(side) + 1e-3 < 3.0 {
                                bad.push(format!(
                                    "{id} {level:?} {hue:?} on {strip:?}, chosen {chosen}, hot \
                                     {hot}, x{k}: {cap:.2} on the cap, {side:.2} on the strip"
                                ));
                            }
                        }
                    }
                }
            });
        }
        table += &format!("{id:<18} {on_cap:>5.2} {on_strip:>5.2} {body:>5.2}\n");
    }
    println!("theme: the line on the cap, on the strip; the cap on the strip\n{table}");
    println!("lost on the strip if held on the cap alone: {lost:?}");
    // Every theme that fails is named, a few of its strips each.
    let mut each = std::collections::BTreeMap::<String, usize>::new();
    let all = bad.len();
    bad.retain(|b| {
        let n = each.entry(b.split(' ').next().unwrap_or("").into());
        let n = n.or_default();
        *n += 1;
        *n <= 8
    });
    assert!(all == 0, "{all}: {each:?}\n{}", bad.join("\n"));
}
