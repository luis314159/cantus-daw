//! The Mixer view on the new face (round 49, board `tympanum-A-mixer`): the kit on a small
//! stage at the left of the selected mic, what it hears drawn over the pieces themselves,
//! the routes on a low console and, on each mic's strip, the piece it stands at. The strips,
//! the routes and the mic's controls are the classic view's own.

use super::{def, face, mics, strips, Look};
use crate::app::CantusApp;
use crate::kit::{with_brush, Brush, Fill, Style};
use crate::views::inst::inst_mixer::{ui as iu, Strip};
use crate::views::mixer::look::{Pal, W};
use cantus_core::inst::tympanum_kit::{KitDef, MicDef};
use cantus_core::{NativeSpec, TrackId};
use egui::{pos2, vec2, Align2, Rect};

/// The mic's band and the routes' row, at 100 %.
pub const BAND: f32 = 188.0;
pub const ACTIONS: f32 = 38.0;
/// The room a strip keeps under its name for its piece's picture.
pub const HEAD: f32 = 30.0;
/// The least desk that gives its strips that room.
const DESK_FOR_HEADS: f32 = 370.0;

/// The view in `ui`.
pub fn view(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    lk: &mut Look,
) {
    let s = &super::face::brassed(s);
    let def = def::def_of(spec);
    let area = ui.max_rect();
    let band = Rect::from_min_max(area.min, pos2(area.right(), area.top() + s.s(BAND)));
    let acts = Rect::from_min_max(
        pos2(area.left(), band.bottom()),
        pos2(area.right(), band.bottom() + s.s(ACTIONS)),
    );
    let desk = Rect::from_min_max(
        pos2(area.left() + s.s(8.0), acts.bottom() + s.s(4.0)),
        pos2(area.right() - s.s(8.0), area.bottom() - s.s(3.0)),
    );
    with_brush(ui.painter(), |b| {
        b.hline(
            area.left(),
            area.right(),
            area.top() + b.px() * 0.5,
            b.px(),
            face::brass_dim(s),
        );
    });
    mics::band(app, ui, track, spec, &def, s, band, lk);
    strips::actions(app, ui, track, spec, &def, s, acts, lk);
    strips::desk(app, ui, track, spec, &def, s, desk, lk);
}

/// The picture's place in the band `r`, and the mic card's beside it.
pub fn band_places(r: Rect, k: f32) -> (Rect, Rect) {
    let w = (r.width() * 0.25).clamp(250.0 * k, 340.0 * k);
    let pic = Rect::from_min_max(
        pos2(r.left() + 14.0 * k, r.top() + 6.0 * k),
        pos2(r.left() + 14.0 * k + w, r.bottom() - 4.0 * k),
    );
    let card = Rect::from_min_max(pos2(pic.right() + 4.0 * k, r.top()), r.max);
    (pic, card)
}

/// The room the strips keep under their names, for a desk `height` tall at scale `k`.
pub fn head_room(height: f32, k: f32) -> f32 {
    if face::on() && height >= DESK_FOR_HEADS * k {
        HEAD
    } else {
        0.0
    }
}

/// The piece a mic stands at: the first it is the main mic of; none for a mic of the
/// whole kit.
pub fn piece_of<'a>(
    def: &'a KitDef,
    m: &MicDef,
) -> Option<&'a cantus_core::inst::tympanum_kit::PieceDef> {
    let first = m.main_for.first()?;
    def.pieces.iter().find(|p| p.index == *first)
}

/// On each strip in sight, under its name: the piece its mic stands at, else the mics
/// that hear the whole kit (two for a pair).
pub fn strip_heads(
    ui: &egui::Ui,
    s: &Style,
    def: &KitDef,
    strips: &[Strip],
    at: &[Option<Rect>],
    clip: Rect,
) {
    with_brush(&ui.painter_at(clip), |b| {
        let p = Pal::of(s);
        for (st, r) in strips.iter().zip(at) {
            let (Some(id), Some(r)) = (st.id, r) else {
                continue;
            };
            let Some(m) = def.mics.iter().find(|m| m.output == id) else {
                continue;
            };
            let c = pos2(r.center().x, r.top() + s.s(48.0));
            match piece_of(def, m) {
                Some(pd) => {
                    let rad = (pd.diameter / 2.54 * 1.55 * 0.5).clamp(7.0, 14.0);
                    super::row::disc(b, s, c, s.s(rad), pd.kind);
                }
                None => {
                    let pair = m.channels == 2;
                    let xs: &[f32] = if pair { &[-8.0, 8.0] } else { &[0.0] };
                    for x in xs {
                        let at = c + vec2(s.s(*x), 0.0);
                        b.circle(at, s.s(9.0), Fill::Solid(p.raised));
                        iu::mic_glyph(b, s, at, s.s(12.0), p.ink1);
                    }
                }
            }
        }
    });
}

/// The bars' figures, 0 to \u{2212}40 dB, spelled once (a frame formats nothing).
const DB: [&str; 41] = [
    "0",
    "−1",
    "−2",
    "−3",
    "−4",
    "−5",
    "−6",
    "−7",
    "−8",
    "−9",
    "−10",
    "−11",
    "−12",
    "−13",
    "−14",
    "−15",
    "−16",
    "−17",
    "−18",
    "−19",
    "−20",
    "−21",
    "−22",
    "−23",
    "−24",
    "−25",
    "−26",
    "−27",
    "−28",
    "−29",
    "−30",
    "−31",
    "−32",
    "−33",
    "−34",
    "−35",
    "−36",
    "−37",
    "−38",
    "−39",
    "−40",
];

/// Each piece in the mic `m`, against the piece in its own mic: a bar from −40 dB with its
/// figure over it, the piece itself and its name under it; the mic's own pieces in brass.
pub fn hears(ui: &egui::Ui, spec: &NativeSpec, def: &KitDef, m: &MicDef, s: &Style, r: Rect) {
    let p = Pal::of(s);
    let n = def.pieces.len().max(1);
    let cw = r.width() / n as f32;
    let kw = face::words(def);
    let names = &kw.names;
    let name_size = [10.0, 9.5, 9.0, 8.5]
        .into_iter()
        .find(|z| {
            names
                .iter()
                .all(|n| iu::width(ui, s, n, *z, W::SemiBold) <= cw - s.s(2.0))
        })
        .unwrap_or(8.5);
    let values = Rect::from_min_size(r.min, vec2(r.width(), s.s(13.0)));
    let name_top = r.bottom() - s.s(13.0);
    let disc_y = name_top - s.s(16.0);
    let plot = Rect::from_min_max(
        pos2(r.left(), values.bottom() + s.s(2.0)),
        pos2(r.right(), disc_y - s.s(16.0)),
    );
    with_brush(ui.painter(), |b| {
        for (i, pd) in def.pieces.iter().enumerate() {
            let rel = mics::relative_db(def, spec, pd.index, m).clamp(-40.0, 0.0);
            let own = m.main_for.contains(&pd.index);
            let x = r.left() + cw * (i as f32 + 0.5);
            let bw = (cw * 0.36).clamp(s.s(5.0), s.s(16.0));
            let top = plot.top() + plot.height() * (-rel / 40.0);
            let col = |from: f32| {
                Rect::from_min_max(pos2(x - bw * 0.5, from), pos2(x + bw * 0.5, plot.bottom()))
            };
            column(b, s, col(plot.top()), Fill::Solid(p.bar_track));
            let ink = if own {
                p.accent
            } else {
                crate::kit::color::mix(p.accent, s.t.device_ground, 0.30)
            };
            column(b, s, col(top), Fill::Solid(ink));
            let v = if own || -rel < 0.5 {
                DB[0]
            } else {
                DB[((-rel).round() as usize).min(40)]
            };
            let vr = Rect::from_center_size(pos2(x, values.center().y), vec2(cw, values.height()));
            iu::words(
                b,
                s,
                v,
                vr,
                Align2::CENTER_CENTER,
                10.0,
                W::SemiBold,
                if own { p.accent } else { p.ink2 },
            );
            let rad = (pd.diameter / 2.54 * 1.35 * 0.5).clamp(6.0, 13.0);
            super::row::disc(b, s, pos2(x, disc_y), s.s(rad), pd.kind);
            let nr = Rect::from_min_size(pos2(x - cw * 0.5, name_top), vec2(cw, s.s(13.0)));
            iu::words(
                b,
                s,
                &names[i],
                nr,
                Align2::CENTER_CENTER,
                name_size,
                if own { W::SemiBold } else { W::Regular },
                if own { p.accent } else { p.ink1 },
            );
        }
    });
}

fn column(b: &mut Brush, s: &Style, r: Rect, fill: Fill<'_>) {
    b.rrect(b.snap_rect(r), s.s(2.0), fill);
}

/// The console under the routes: the face's low band, a brass line along its top.
pub fn console_ground(b: &mut Brush, s: &Style, r: Rect) {
    b.rect(r, Fill::Solid(s.t.panel));
    b.rect(
        Rect::from_min_size(r.min, vec2(r.width(), s.s(1.5))),
        Fill::Solid(face::brass_dim(s)),
    );
}

/// The brass edge round the two pinned strips.
pub fn pinned(b: &mut Brush, s: &Style, r: Rect) {
    b.rrect_stroke(b.snap_rect(r), s.s(4.0), s.s(1.2), face::brass_dim(s));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_band_s_picture_leaves_the_card_its_room() {
        let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(1219.0, 188.0));
        let (pic, card) = band_places(r, 1.0);
        assert!((pic.width() - 304.75).abs() < 1.0);
        assert!(card.left() > pic.right() && card.width() > 850.0);
        assert!(r.contains_rect(pic) && r.contains_rect(card));
    }

    #[test]
    fn every_mic_of_the_studio_kit_shows_its_piece_or_the_room() {
        let def = cantus_core::inst::tympanum_kit::modelled_kit("studio").expect("studio");
        let (mut close, mut room) = (0, 0);
        for m in &def.mics {
            match piece_of(&def, m) {
                Some(pd) => {
                    assert!(m.main_for.contains(&pd.index));
                    close += 1;
                }
                None => room += 1,
            }
        }
        assert!(close >= 8 && room >= 2, "{close} close, {room} room");
    }
}
