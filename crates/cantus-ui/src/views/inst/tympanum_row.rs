//! The new face's row of pieces (round 49): each piece a disc seen from above at its true
//! size, its name and key under it, along the stage's lip. A click selects and plays it,
//! Alt-click its articulations in turn, as the classic tiles do (same ids, same words). A
//! kit of more or wider pieces than the room draws them smaller, and past that scrolls.

use super::{cards, def, Look};
use crate::app::CantusApp;
use crate::kit::skin::stage_look as sheet;
use crate::kit::{with_brush, Brush, Fill, Style};
use crate::views::mixer::look::{Pal, W};
use cantus_core::inst::tympanum_kit::{KitDef, PieceKind};
use cantus_core::TrackId;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

/// Points a piece's inch is drawn in, at 100 % and full size.
pub const PER_INCH: f32 = 3.08;
/// r51 faces8: a piece's name and its key, at 100 % (none under 11).
const NAME: f32 = 12.5;
const KEY: f32 = 11.0;
/// The discs' centres under the row's top, at 100 %: one line (the board's), 10 higher than
/// round 49's bow so the console below has the 10 it took.
const DISC_Y: f32 = 44.0;
/// The widest and tightest room between two columns, at 100 %.
const GAP: f32 = 15.5;
/// The sizes tried, widest first: (share of full size, least gap).
const TRIES: [(f32, f32); 4] = [(1.0, 8.0), (0.9, 6.0), (0.8, 5.0), (0.7, 4.0)];

/// Where the columns stand in a row.
#[derive(Clone, Debug, PartialEq)]
pub struct RowFit {
    /// The discs' share of full size.
    pub size: f32,
    /// Each column: its left, from the row's left, and its width.
    pub cols: Vec<(f32, f32)>,
    /// The width the columns take: more than the row's when it scrolls.
    pub total: f32,
}

/// Lay out columns for discs `inches` wide with words `texts` wide under them in a row
/// `width` wide, at style scale `k`: each column as wide as the wider of the two, the
/// whole centred; the discs shrink before the row scrolls.
pub fn fit(inches: &[f32], texts: &[f32], width: f32, k: f32) -> RowFit {
    let cols = |size: f32| -> Vec<f32> {
        inches
            .iter()
            .zip(texts)
            .map(|(d, t)| (d * PER_INCH * k * size).max(t + 6.0 * k))
            .collect()
    };
    let gaps = inches.len().saturating_sub(1) as f32;
    let (size, widths, gap) = TRIES
        .iter()
        .find_map(|&(size, least)| {
            let w = cols(size);
            let free = width - w.iter().sum::<f32>();
            let gap = if gaps > 0.0 { free / gaps } else { 0.0 };
            (free >= 0.0 && (gaps == 0.0 || gap >= least * k)).then(|| (size, w, gap.min(GAP * k)))
        })
        .unwrap_or_else(|| {
            let (size, least) = TRIES[TRIES.len() - 1];
            (size, cols(size), least * k)
        });
    let total = widths.iter().sum::<f32>() + gap * gaps;
    let mut x = ((width - total) * 0.5).max(0.0);
    let cols = widths
        .iter()
        .map(|w| {
            let at = (x, *w);
            x += w + gap;
            at
        })
        .collect();
    RowFit { size, cols, total }
}

/// The row in `r`.
pub fn pieces(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    def: &KitDef,
    s: &Style,
    r: Rect,
    lk: &mut Look,
) {
    // The words, and the layout they and the room make: one slot a track, its key stored in
    // it and the slot replaced when the key changes (a resize leaves nothing behind).
    let kw = super::face::words(def);
    let key = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (kw.key, s.tk().to_bits(), r.width().to_bits()).hash(&mut h);
        h.finish()
    };
    let slot = egui::Id::new(("tymp-face-row", track.0));
    let kept = ui
        .ctx()
        .data(|d| d.get_temp::<(u64, std::sync::Arc<RowFit>)>(slot));
    let fitted = match kept {
        Some((k, f)) if k == key => f,
        _ => {
            let inches: Vec<f32> = def.pieces.iter().map(|p| p.diameter / 2.54).collect();
            let texts: Vec<f32> = kw
                .names
                .iter()
                .zip(&kw.keys)
                .map(|(name, kt)| {
                    let name = super::iu::width(ui, s, name, NAME, W::SemiBold);
                    let kt = super::iu::width(ui, s, kt, KEY, W::Regular);
                    name.max(kt)
                })
                .collect();
            let f = std::sync::Arc::new(fit(&inches, &texts, r.width() - 8.0 * s.k, s.k));
            ui.ctx().data_mut(|d| d.insert_temp(slot, (key, f.clone())));
            f
        }
    };
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(r)
            .id_salt(("tymp-row", track.0)),
    );
    child.set_clip_rect(r.intersect(ui.clip_rect()));
    let alt = ui.input(|i| i.modifiers.alt);
    let mut tiles = |ui: &mut egui::Ui, row: Rect| {
        for (i, (pd, &(x, w))) in def.pieces.iter().zip(&fitted.cols).enumerate() {
            let x = row.left() + 4.0 * s.k + x;
            let tr = Rect::from_min_size(pos2(x, row.top()), vec2(w, row.height()));
            // The column takes half the room to its neighbours.
            let hit = tr.expand2(vec2(2.0 * s.k, 0.0));
            let resp = ui.interact(
                hit,
                ui.id().with(("tile", pd.index)),
                Sense::click_and_drag(),
            );
            let resp = cards::tile_hint(resp, pd);
            if super::pressed(&resp) {
                cards::tile_press(app, track, lk, pd, alt);
            }
            let lit = lk.piece == pd.index;
            let sounding = lk.held.is_some() && lk.hit.is_some_and(|h| h.0 == pd.index);
            let (name, kt) = (&kw.names[i], &kw.keys[i]);
            // r51 faces8 — the discs on one line (the board's), clear of the lip's bow.
            let cy = row.top() + DISC_Y * s.k;
            let rad = pd.diameter / 2.54 * PER_INCH * fitted.size * s.k * 0.5;
            let c = pos2(tr.center().x, cy);
            with_brush(ui.painter(), |b| {
                let p = Pal::of(s);
                if lit {
                    let glow = rad + s.s(10.0);
                    b.radial(
                        Rect::from_center_size(c, vec2(glow, glow) * 2.0),
                        c,
                        vec2(glow, glow),
                        &[
                            (0.6, crate::kit::color::with_alpha(p.accent, 0.45)),
                            (1.0, crate::kit::color::with_alpha(p.accent, 0.0)),
                        ],
                        12,
                    );
                }
                disc(b, s, c, rad, pd.kind);
                if lit {
                    b.circle_stroke(c, rad + s.s(5.0), s.s(2.6), p.accent);
                } else if resp.hovered() {
                    b.circle_stroke(c, rad + s.s(4.0), s.s(1.2), p.ink2);
                }
                if sounding {
                    let at = c + vec2(rad - s.s(2.0), -rad + s.s(2.0));
                    b.circle(at, s.s(6.0), Fill::Solid(s.t.device_ground));
                    b.circle(at, s.s(4.5), Fill::Solid(p.play));
                }
                // The name's baseline 15 under the disc (17 for the chosen one, clear of its
                // ring), the key's 13 under the name's.
                let base = c.y + rad + s.s(if lit { 17.0 } else { 15.0 });
                let nr = Rect::from_center_size(
                    pos2(c.x, base - NAME * 0.36 * s.k),
                    vec2(tr.width() + s.s(8.0), s.s(17.0)),
                );
                super::iu::words(
                    b,
                    s,
                    name,
                    nr,
                    Align2::CENTER_CENTER,
                    NAME,
                    W::SemiBold,
                    if lit { p.accent } else { p.ink1 },
                );
                let kr = Rect::from_center_size(
                    pos2(c.x, base + s.s(13.0) - KEY * 0.36 * s.k),
                    vec2(tr.width() + s.s(8.0), s.s(15.0)),
                );
                super::iu::words(
                    b,
                    s,
                    kt,
                    kr,
                    Align2::CENTER_CENTER,
                    KEY,
                    W::Regular,
                    if lit { p.ink2 } else { p.ink3 },
                );
            });
        }
    };
    let total = fitted.total + 8.0 * s.k;
    if total <= r.width() + 0.5 {
        tiles(&mut child, r);
    } else {
        egui::ScrollArea::horizontal()
            .id_salt(("tymp-row-scroll", track.0))
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                let (row, _) = ui.allocate_exact_size(vec2(total, r.height()), Sense::hover());
                tiles(ui, row);
            });
    }
}

/// A piece seen from above, `rad` round `c`: a drum's hoop, shell and head with its lugs, a
/// bass drum's black head with its port, a cymbal's bronze with its grooves and bell.
pub fn disc(b: &mut Brush, s: &Style, c: Pos2, rad: f32, kind: PieceKind) {
    if def::is_cymbal(kind) {
        cymbal(b, s, c, rad, kind);
        return;
    }
    let kick = kind == PieceKind::Kick;
    b.circle(c, rad, Fill::V(sheet::CHROME_HI, sheet::CHROME_LO));
    b.circle(c, rad * 0.88, Fill::V(sheet::MAPLE_HI, sheet::MAPLE_LO));
    let head = rad * 0.76;
    if kick {
        b.circle(c, head, Fill::V(sheet::KICK_HEAD_HI, sheet::KICK_HEAD_LO));
        b.circle_stroke(c, head * 0.78, s.s(1.0), sheet::KICK_RING);
        let port = c + vec2(0.3, -0.3) * head;
        b.circle(port, head * 0.17, Fill::Solid(sheet::HOLE));
        b.circle_stroke(port, head * 0.19, s.s(1.0), sheet::CHROME_HI);
    } else {
        b.circle(c, head, Fill::V(sheet::HEAD_HI, sheet::HEAD_LO));
        b.circle_stroke(c, head * 0.52, s.s(0.8), sheet::HEAD_MARK);
    }
    let lugs = if matches!(kind, PieceKind::Kick | PieceKind::Snare) {
        10
    } else {
        8
    };
    for i in 0..lugs {
        let a = std::f32::consts::TAU * (i as f32 + 0.5) / lugs as f32;
        let at = c + vec2(cantus_dsp::math::cos(a), cantus_dsp::math::sin(a)) * rad * 0.92;
        b.circle(at, (rad * 0.07).max(s.s(1.2)), Fill::Solid(sheet::LUG));
    }
}

fn cymbal(b: &mut Brush, s: &Style, c: Pos2, rad: f32, kind: PieceKind) {
    let plate = Fill::V(sheet::BRONZE_HI, sheet::BRONZE_LO);
    if kind == PieceKind::HiHat {
        // The bottom plate shows under the top one.
        b.circle(c + vec2(0.0, s.s(3.0)), rad, Fill::Solid(sheet::GROOVE));
    }
    b.circle(c, rad, plate);
    let groove = |b: &mut Brush, at: f32, col: Color32| b.circle_stroke(c, rad * at, s.s(0.8), col);
    for at in [0.82, 0.64, 0.46] {
        groove(b, at, sheet::GROOVE);
    }
    if kind == PieceKind::China {
        b.circle_stroke(c, rad * 0.90, s.s(2.0), sheet::GROOVE);
    }
    b.circle(c, rad * 0.26, Fill::V(sheet::BRONZE_HI, sheet::BRONZE_MID));
    b.circle(c, (rad * 0.07).max(s.s(1.4)), Fill::Solid(sheet::HOLE));
}

#[cfg(test)]
mod tests {
    use super::*;

    const STUDIO: [f32; 12] = [
        22.0, 14.0, 10.0, 12.0, 16.0, 18.0, 14.0, 16.0, 18.0, 20.0, 10.0, 18.0,
    ];

    fn inside(f: &RowFit, width: f32) {
        for w in f.cols.windows(2) {
            assert!(w[0].0 + w[0].1 <= w[1].0, "columns overlap: {w:?}");
        }
        if f.total <= width {
            let last = f.cols[f.cols.len() - 1];
            assert!(f.cols[0].0 >= 0.0 && last.0 + last.1 <= width + 0.01);
        }
    }

    #[test]
    fn the_studio_kit_fits_its_stage_at_true_size() {
        let f = fit(&STUDIO, &[38.0; 12], 736.0, 1.0);
        assert_eq!(f.size, 1.0);
        assert!(f.total <= 736.0);
        inside(&f, 736.0);
    }

    #[test]
    fn a_narrower_row_draws_them_smaller_then_scrolls() {
        let f = fit(&STUDIO, &[30.0; 12], 620.0, 1.0);
        assert!(f.size < 1.0 && f.total <= 620.0, "{f:?}");
        inside(&f, 620.0);
        let many = [16.0; 30];
        let f = fit(&many, &[40.0; 30], 700.0, 1.0);
        assert!(f.total > 700.0, "a long kit scrolls");
        assert_eq!(f.cols.len(), 30);
        inside(&f, 700.0);
        // Twice the scale needs twice the room, no more.
        let f = fit(&STUDIO, &[76.0; 12], 1472.0, 2.0);
        assert_eq!(f.size, 1.0);
        inside(&f, 1472.0);
    }

    #[test]
    fn an_empty_or_single_kit_lays_out() {
        assert!(fit(&[], &[], 500.0, 1.0).cols.is_empty());
        let one = fit(&[22.0], &[20.0], 500.0, 1.0);
        assert!((one.cols[0].0 + one.cols[0].1 * 0.5 - 250.0).abs() < 0.5);
    }
}
