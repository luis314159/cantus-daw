//! Tympanum's own face, *Proscenium* (round 49, ADR 0190; the approved boards
//! `docs/round49/design/tympanum-A-*`): the kit on a stage between an arch and a lip, the
//! words standing on the walls like a programme (no cards), the pieces at their true sizes
//! along the lip ([`super::row`]) and a low console under them ([`super::console`]).
//!
//! The controls are the classic face's own (the same functions, the same ids): only where
//! they stand and how they are painted differ. *Classic* (the ⋯ menu's *Face*) keeps the
//! round-40 editor.

use super::{def, Look};
use crate::app::CantusApp;
use crate::kit::skin::Skin;
use crate::kit::text::{self, Face, Role, Text};
use crate::kit::{with_brush, Brush, Style};
use crate::views::fx::unit_view;
use crate::views::mixer::look::Pal;
use cantus_core::inst::tympanum_kit::KitDef;
use cantus_core::inst::InstrumentKind;
use cantus_core::{NativeSpec, TrackId};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Shape};

/// Tympanum in the settings' unit views.
pub const UNIT: &str = "tympanum";
/// The view id of the new face.
pub const NEW: &str = "proscenium";

/// Whether the editor shows its own face (not *Classic*, and units wear their faces).
pub fn on() -> bool {
    !unit_view::face::classic(UNIT)
}

/// The skin the editor wears: the stage's on the new face, else Tympanum's sheet.
pub fn skin() -> &'static Skin {
    let worn = crate::kit::skin::of_instrument(InstrumentKind::AcousticDrums);
    if worn.key == "inst.tympanum" && on() {
        &crate::kit::skin::stage_look::TYMPANUM_STAGE
    } else {
        worn
    }
}

/// Every word the face says about a kit, made once for what they depend on (the kit's
/// pieces and names, the language, the face): a frame asks for them and allocates nothing.
pub struct KitWords {
    /// What these words were made for ([`words_key`]).
    pub key: u64,
    /// The name painted on the bass drum.
    pub painted: Option<std::sync::Arc<str>>,
    /// The kit tag's one line.
    pub tag: String,
    /// Each piece's name, and its note and key (`D2 \u{b7} 38`).
    pub names: Vec<String>,
    pub keys: Vec<String>,
}

/// What the words of `kit` depend on, as a number.
fn words_key(kit: &KitDef) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (on(), crate::i18n::locale().code(), kit.modelled).hash(&mut h);
    kit.name.hash(&mut h);
    (kit.pieces.len(), kit.mics.len()).hash(&mut h);
    for p in &kit.pieces {
        (
            p.index,
            p.label.as_str(),
            p.name.as_str(),
            p.diameter.to_bits(),
        )
            .hash(&mut h);
        p.articulations.first().map(|a| a.key).hash(&mut h);
    }
    if let cantus_core::inst::tympanum::KitRef::Modelled(id) = &kit.kit {
        id.hash(&mut h);
    }
    h.finish()
}

/// The words of `kit` (a few kits are kept: several editors may be open).
pub fn words(kit: &KitDef) -> std::sync::Arc<KitWords> {
    type Kept = Vec<(u64, std::sync::Arc<KitWords>)>;
    thread_local! {
        static KEPT: std::cell::RefCell<Kept> = const { std::cell::RefCell::new(Vec::new()) };
    }
    let key = words_key(kit);
    KEPT.with(|k| {
        let mut k = k.borrow_mut();
        if let Some((_, w)) = k.iter().find(|(n, _)| *n == key) {
            return w.clone();
        }
        let w = std::sync::Arc::new(make_words(kit, key));
        if k.len() >= 6 {
            k.remove(0);
        }
        k.push((key, w.clone()));
        w
    })
}

fn make_words(kit: &KitDef, key: u64) -> KitWords {
    let painted = (on() && kit.modelled).then(|| def::kit_name(kit).to_uppercase().into());
    KitWords {
        key,
        tag: tag_text(kit, painted.is_some()),
        painted,
        names: kit.pieces.iter().map(def::piece_name).collect(),
        keys: kit
            .pieces
            .iter()
            .map(|p| def::key_text(p.articulations.first().map(|a| a.key).unwrap_or(0)))
            .collect(),
    }
}

/// The name painted on the bass drum's head: a modelled kit's, on the new face.
pub fn painted_name(kit: &KitDef) -> Option<std::sync::Arc<str>> {
    words(kit).painted.clone()
}

/// The kit tag's one line over the picture: how it plays, what it is made of, how much.
/// A recorded kit, whose drum wears no name, leads with its name.
pub fn tag_line(kit: &KitDef) -> String {
    words(kit).tag.clone()
}

fn tag_text(kit: &KitDef, named: bool) -> String {
    let mut parts = Vec::new();
    if !named {
        parts.push(def::kit_name(kit));
    }
    parts.push(crate::i18n::t(if kit.modelled {
        "tympanum.modelled"
    } else {
        "tympanum.recorded"
    }));
    if let Some(tag) = def::kit_tag(kit) {
        parts.push(tag);
    }
    parts.push(crate::i18n::tf(
        "tympanum.tag_about",
        &[("pieces", &kit.pieces.len()), ("mics", &kit.mics.len())],
    ));
    parts.join(" \u{b7} ")
}

/// A programme heading's lettering: tracked small capitals.
const TRACKED: Face = Face {
    letters: None,
    tracking_milli: 110,
    mono: false,
};

/// How wide [`heading`] sets `title`.
pub fn heading_width(ctx: &egui::Context, s: &Style, title: &str) -> f32 {
    let t = Text::new(title, Role::Section, s.t.text)
        .caps(true)
        .align(Align2::LEFT_CENTER);
    text::measure_face(ctx, &t, s.tk(), TRACKED).x
}

/// A heading in `r`, brass tracked capitals at its left; `note` (quiet, 11 pt — r51
/// faces8: no word under 11) at its right when it fits beside it. Returns the heading's
/// width.
pub fn heading(b: &mut Brush, s: &Style, r: Rect, title: &str, note: &str) -> f32 {
    let p = Pal::of(s);
    let k = s.tk();
    let t = Text::new(title, Role::Section, p.accent)
        .caps(true)
        .align(Align2::LEFT_CENTER);
    let w = text::paint_face(b, r, &t, k, TRACKED).map_or(0.0, |d| d.rect.width());
    if !note.is_empty() {
        let room = Rect::from_min_max(pos2(r.left() + w + s.s(8.0), r.top()), r.max);
        super::iu::note(
            b,
            s,
            note,
            room,
            Align2::RIGHT_CENTER,
            NOTE,
            crate::views::mixer::look::W::Regular,
            p.ink3,
        );
    }
    w
}

/// A heading's note, at 100 %.
pub const NOTE: f32 = 11.0;

/// Whether `note` fits beside the heading `title` in a row `room` wide (a Spanish group's
/// note goes under its heading when not).
pub fn note_fits(ui: &egui::Ui, s: &Style, title: &str, note: &str, room: f32) -> bool {
    note.is_empty()
        || heading_width(ui.ctx(), s, title)
            + s.s(8.0)
            + super::iu::width(ui, s, note, NOTE, crate::views::mixer::look::W::Regular)
            <= room
}

/// The thin rule under a heading.
pub fn rule(b: &mut Brush, s: &Style, x0: f32, x1: f32, y: f32) {
    let p = Pal::of(s);
    b.hline(x0, x1, b.snap(y), b.px(), p.line);
}

/// The brass that draws the arch and the console's top: the accent toward the ground.
pub fn brass_dim(s: &Style) -> Color32 {
    let p = Pal::of(s);
    crate::kit::color::mix(p.accent, s.t.device_ground, 0.30)
}

/// The arch's top edge and the lip under the picture `r`, at `u` across it (−1…1 from side
/// to side): the arch's crown touches the picture's top and falls to its corners, the lip
/// bows down to the picture's foot.
pub fn arch_at(r: Rect, sag_top: f32, sag_lip: f32, u: f32) -> (f32, f32) {
    let u2 = u * u;
    (r.top() + sag_top * u2, r.bottom() - sag_lip * u2)
}

/// The arch's two sags for a picture `r` at style scale `k`.
pub fn sags(r: Rect, k: f32) -> (f32, f32) {
    (
        (r.width() * 0.040).min(32.0 * k),
        (r.width() * 0.030).min(24.0 * k),
    )
}

const STEPS: usize = 40;

/// How far the lip runs past the picture at each side, at 100 %: to the brass moulding's
/// outer edge (its stroke is 2.2 wide, centred on the picture's edge), so lip and frame meet
/// flush at the corners.
pub const LIP_OUT: f32 = 1.1;

fn points(r: Rect, sags: (f32, f32), lip: bool, grow: f32) -> Vec<Pos2> {
    (0..=STEPS)
        .map(|i| {
            let u = i as f32 / STEPS as f32 * 2.0 - 1.0;
            let (a, l) = arch_at(r, sags.0, sags.1, u);
            let x = r.center().x + u * r.width() * 0.5;
            let y = if lip { l } else { a };
            pos2(x + grow * u.signum() * u.abs().powi(8), y)
        })
        .collect()
}

/// The stage round the picture in `r`: the wall above the arch and under the lip, the
/// curtain's edges, the brass moulding, the lip and its four footlights.
pub fn arch(ui: &egui::Ui, s: &Style, r: Rect) {
    let sg = sags(r, s.k);
    let top = points(r, sg, false, 0.0);
    let lip = points(r, sg, true, 0.0);
    // The wall: strips between the picture's edge and the curve (a concave shape), in the
    // ground's own colour at each height (r51 faces8 fix: a flat `device_ground` showed as a
    // pale box under the lip, ending straight at the picture's foot — the body's ground falls
    // from top to foot).
    let mut mesh = egui::Mesh::default();
    for (curve, edge) in [(&top, r.top() - 1.0), (&lip, r.bottom() + 1.0)] {
        for w in curve.windows(2) {
            let i = mesh.vertices.len() as u32;
            for q in [pos2(w[0].x, edge), pos2(w[1].x, edge), w[1], w[0]] {
                mesh.colored_vertex(q, crate::kit::shell::ground_at(s, q.y));
            }
            mesh.add_triangle(i, i + 1, i + 2);
            mesh.add_triangle(i, i + 2, i + 3);
        }
    }
    ui.painter().add(Shape::mesh(mesh));
    let shade = crate::kit::skin::stage_look::STAGE_SHADE;
    let brass = brass_dim(s);
    let p = Pal::of(s);
    with_brush(ui.painter(), |b| {
        // The curtain's edges fade into the wall.
        let fade = s.s(46.0).min(r.width() * 0.08);
        for (x0, x1) in [(r.left(), r.left() + fade), (r.right() - fade, r.right())] {
            let left = x0 <= r.left();
            let (a0, a1) = if left { (0.72, 0.0) } else { (0.0, 0.72) };
            b.hrect(
                Rect::from_min_max(pos2(x0, r.top() + sg.0), pos2(x1, r.bottom() - sg.1)),
                &[
                    (0.0, crate::kit::color::with_alpha(shade, a0)),
                    (1.0, crate::kit::color::with_alpha(shade, a1)),
                ],
            );
        }
        // The moulding: a dark reveal, then brass, down both sides to the lip.
        let mut frame = vec![lip[0]];
        frame.extend(top.iter().copied());
        frame.push(lip[STEPS]);
        b.polyline(&frame, s.s(7.0), crate::kit::color::with_alpha(shade, 0.35));
        b.polyline(&frame, s.s(2.2), brass);
        // The lip and its shadow. r51 faces8 fix: the lip ends at the moulding's outer edge
        // (the brass's half-width out from the picture), not 12 pt past it — a line that
        // overshot (the coordinator's ruling over the board).
        let under: Vec<Pos2> = lip.iter().map(|q| pos2(q.x, q.y + s.s(4.0))).collect();
        b.polyline(&under, s.s(5.0), crate::kit::color::with_alpha(shade, 0.22));
        let out = s.s(LIP_OUT);
        let mut edge = vec![pos2(r.left() - out, lip[0].y)];
        edge.extend(lip.iter().copied());
        edge.push(pos2(r.right() + out, lip[STEPS].y));
        b.polyline(&edge, s.s(3.0), p.accent);
        footlights(b, s, r);
    });
}

/// A pill over the picture: the plate the chips and the tag stand on; `lit` rings it brass.
pub fn chip(b: &mut Brush, s: &Style, r: Rect, lit: bool) {
    let p = Pal::of(s);
    let r = b.snap_rect(r);
    let rad = r.height() * 0.5;
    let ground = if lit {
        super::iu::lit_face(s)
    } else {
        p.surface
    };
    b.rrect(
        r,
        rad,
        crate::kit::Fill::Solid(crate::kit::color::with_alpha(ground, 0.92)),
    );
    if lit {
        b.rrect_stroke(r, rad, s.s(1.0), brass_dim(s));
    }
}

/// Where the four footlights stand on the lip.
pub fn footlight_points(r: Rect, s_k: f32) -> [Pos2; 4] {
    let sg = sags(r, s_k);
    let k = (r.width() / (744.0 * s_k)).min(1.0) * s_k;
    [
        r.left() + 60.0 * k,
        r.left() + 190.0 * k,
        r.right() - 190.0 * k,
        r.right() - 60.0 * k,
    ]
    .map(|x| {
        let u = (x - r.center().x) / (r.width() * 0.5);
        pos2(x, arch_at(r, sg.0, sg.1, u).1 - 3.0 * s_k)
    })
}

fn footlights(b: &mut Brush, s: &Style, r: Rect) {
    use crate::kit::color::with_alpha;
    let glow = crate::kit::skin::stage_look::STAGE_GLOW;
    let brass = brass_dim(s);
    for at in footlight_points(r, s.k) {
        let c = at - vec2(0.0, s.s(4.0));
        let radii = vec2(s.s(30.0), s.s(9.0));
        b.radial(
            Rect::from_center_size(c, radii * 2.0),
            c,
            radii,
            &[(0.0, with_alpha(glow, 0.40)), (1.0, with_alpha(glow, 0.0))],
            8,
        );
        let dome: Vec<Pos2> = (0..=10)
            .map(|i| {
                let a = std::f32::consts::PI * (1.0 + i as f32 / 10.0);
                at + vec2(
                    cantus_dsp::math::cos(a) * s.s(7.0),
                    s.s(3.0) + cantus_dsp::math::sin(a) * s.s(5.0),
                )
            })
            .collect();
        b.polygon(&dome, brass);
        b.rrect(
            Rect::from_center_size(at - vec2(0.0, s.s(1.0)), vec2(s.s(7.0), s.s(2.8))),
            s.s(1.4),
            crate::kit::Fill::Solid(crate::kit::skin::stage_look::STAGE_LAMP),
        );
    }
}

/// r51 faces8 — where the piece's *From centre* slider row stands (for the tests).
pub fn struck_slider_id(track: TrackId) -> egui::Id {
    egui::Id::new(("tymp-face-struck-slider", track.0))
}

/// r51 faces8 — where the console stands (for the tests).
pub fn console_id(track: TrackId) -> egui::Id {
    egui::Id::new(("tymp-face-console", track.0))
}

/// The console as last drawn on the new face.
pub fn console_rect(ctx: &egui::Context, track: TrackId) -> Option<Rect> {
    ctx.data(|d| d.get_temp::<Rect>(console_id(track)))
}

/// The piece's *From centre* slider row as last drawn on the new face.
pub fn struck_slider_rect(ctx: &egui::Context, track: TrackId) -> Option<Rect> {
    ctx.data(|d| d.get_temp::<Rect>(struck_slider_id(track)))
}

/// r51 faces8 — where the piece's struck head stands and its spot (for the tests).
pub fn struck_head_id(track: TrackId) -> egui::Id {
    egui::Id::new(("tymp-face-struck-head", track.0))
}

/// The piece's struck head as last drawn (either face), with its spot if one is drawn
/// (the last hit's; none before the piece is hit).
pub fn struck_head(ctx: &egui::Context, track: TrackId) -> Option<(Rect, Option<Pos2>)> {
    ctx.data(|d| d.get_temp::<(Rect, Option<Pos2>)>(struck_head_id(track)))
}

/// The Kit view on the new face.
/// `s` as the stage's parts paint with it: the choice marks (which the kit paints in the
/// theme's highlight) in the sheet's brass, like every value on this face.
pub fn brassed(s: &Style) -> Style {
    let mut out = *s;
    out.t.highlight = out.t.hue_tone;
    out
}

pub fn kit_view(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    lk: &mut Look,
) {
    let s = &brassed(s);
    let def = def::def_of(spec);
    let at = layout(ui.max_rect(), s.k);
    // The header's brass line, and the ground the stage stands on.
    with_brush(ui.painter(), |b| {
        let r = ui.max_rect();
        b.hline(
            r.left(),
            r.right(),
            r.top() + b.px() * 0.5,
            b.px(),
            brass_dim(s),
        );
    });
    super::kits::list(app, ui, track, spec, &def, s, at.kits, lk);
    super::stage::picture(app, ui, track, spec, &def, s, at.picture, lk);
    super::row::pieces(app, ui, track, &def, s, at.row, lk);
    super::console::show(app, ui, track, spec, &def, s, at.console, lk);
    super::piece::panel(app, ui, track, spec, &def, s, at.piece, lk);
}

/// Where the new Kit view's parts stand.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct KitAreas {
    pub kits: Rect,
    pub picture: Rect,
    pub row: Rect,
    pub piece: Rect,
    pub console: Rect,
}

/// The console's height and the piece row's, at 100 %. r51 faces8: the console 10 taller
/// so its knobs stand at 41 with their values in wells under them; the row gives the 10
/// (its discs keep their true sizes, on one line), the picture keeps its place.
pub const CONSOLE: f32 = 77.0;
pub const LIP_ROW: f32 = 118.0;

/// The new Kit view laid out in `area` at style scale `k`.
pub fn layout(area: Rect, k: f32) -> KitAreas {
    let w = area.width();
    let left_w = (w * 0.180).clamp(214.0 * k, 232.0 * k);
    let right_w = (w * 0.205).clamp(244.0 * k, 280.0 * k);
    let gap = 6.0 * k;
    let console = Rect::from_min_max(pos2(area.left(), area.bottom() - CONSOLE * k), area.max);
    let upper = console.top();
    let kits = Rect::from_min_max(area.min, pos2(area.left() + left_w, upper));
    let piece = Rect::from_min_max(
        pos2(area.right() - right_w, area.top()),
        pos2(area.right(), upper),
    );
    let picture = Rect::from_min_max(
        pos2(kits.right() + gap, area.top() + gap),
        pos2(piece.left(), upper - LIP_ROW * k),
    );
    let row = Rect::from_min_max(
        pos2(kits.right(), picture.bottom()),
        pos2(piece.left() + gap, upper),
    );
    KitAreas {
        kits,
        picture,
        row,
        piece,
        console,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_board_s_size_lays_out_as_the_board() {
        let a = layout(
            Rect::from_min_size(pos2(0.0, 0.0), vec2(1219.0, 659.0)),
            1.0,
        );
        assert!((a.kits.width() - 220.0).abs() < 1.0);
        assert!((a.piece.left() - 970.0).abs() < 1.5);
        // r51 faces8: the console 10 taller, the row 10 shorter, the picture where it was.
        assert_eq!(a.console.top(), 582.0);
        assert_eq!(a.picture.bottom(), 464.0);
        assert_eq!(a.row.top(), 464.0);
        assert_eq!(a.row.height(), 118.0);
        assert!((a.picture.width() - 744.0).abs() < 2.0);
    }

    #[test]
    fn the_arch_leaves_the_middle_of_the_picture_free() {
        let r = Rect::from_min_size(pos2(226.0, 6.0), vec2(744.0, 458.0));
        let (top, lip) = sags(r, 1.0);
        assert!((top - 29.8).abs() < 0.5 && (lip - 22.3).abs() < 0.5);
        assert_eq!(arch_at(r, top, lip, 0.0), (r.top(), r.bottom()));
        let (a, l) = arch_at(r, top, lip, 1.0);
        assert!(a > r.top() + 29.0 && l < r.bottom() - 22.0);
        for q in footlight_points(r, 1.0) {
            assert!(r.contains(q), "{q:?}");
        }
    }
}
