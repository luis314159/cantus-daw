//! The station's phosphor screens (round 51): the key × velocity map over its keyboard, the
//! chosen zone's sample with its start, end and loop, and the seam magnified. Each draws the
//! instrument's real zones and the chosen zone's real audio; each is also the control it
//! was on the classic face (the map's drags and keys, the waveform's handles and zoom).

use super::super::map::{self, Geo};
use super::super::wave::{self, Which};
use super::{caps, mono, name, press, sans, screen, Hits, Map};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::color::with_alpha;
use crate::kit::skin::boards::ExemplarInk;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use crate::note_names::name as pitch_name;
use cantus_core::inst::sampler::{self as model, zf, Zone};
use cantus_core::{NativeSpec, TrackId};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

/// The map's screen and the keyboard under it (board x, y, w, h).
const MAP: (f32, f32, f32, f32) = (14.0, 92.0, 612.0, 250.0);
/// The gutter for the velocity marks, the keyboard's height.
const GUT: f32 = 30.0;
const KB: f32 = 26.0;
const SAMPLE: (f32, f32, f32, f32) = (14.0, 374.0, 420.0, 152.0);
const SEAM: (f32, f32, f32, f32) = (452.0, 374.0, 174.0, 152.0);

/// A screen point's board coordinates.
fn bx(m: &Map, x: f32) -> f32 {
    (x - m.p(0.0, 0.0).x) / m.k
}
fn by(m: &Map, y: f32) -> f32 {
    (y - m.p(0.0, 0.0).y) / m.k
}

fn is_black(k: u8) -> bool {
    matches!(k % 12, 1 | 3 | 6 | 8 | 10)
}

/// The keys the map shows: the zoom, or the zones fitted to whole octaves (C0 … C8 for an
/// instrument across the keyboard), at least two octaves.
fn keys(app: &CantusApp, zones: &[(usize, Zone)]) -> (u8, u8) {
    if let Some(k) = app.inst.sampler.keys {
        return k;
    }
    if zones.is_empty() {
        return (36, 96);
    }
    let lo = zones.iter().map(|(_, z)| z.lo()).min().unwrap_or(0) as i32;
    let hi = zones.iter().map(|(_, z)| z.hi()).max().unwrap_or(127) as i32;
    let mut lo = (lo / 12) * 12;
    let mut hi = ((hi + 11) / 12 * 12).min(127);
    while hi - lo < 24 {
        if lo >= 12 {
            lo -= 12;
        } else {
            hi = (hi + 12).min(127);
        }
    }
    (lo as u8, hi as u8)
}

/// The glow rings of a lit plate in Night (the kit's light recipe: rings of falling alpha,
/// never a blur).
fn bloom(b: &mut Brush, r: Rect, c: Color32, glow: f32, k: f32) {
    if glow <= 0.0 {
        return;
    }
    let n = 5;
    for i in 1..=n {
        let f = i as f32 / n as f32;
        let a = 0.22 * glow / 2.2 * (1.0 - f).powi(2);
        b.rrect_stroke(
            r.expand(f * (glow + 2.0) * 2.0 * k),
            3.0 * k,
            1.6 * k,
            with_alpha(c, a),
        );
    }
}

/// The key × velocity map: its head is the face's; here the screen, the zones, their roots
/// and names, the chosen one's grips, the keyboard under it — and the map's gestures.
#[allow(clippy::too_many_arguments)]
pub(super) fn map(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    let (x, y, w, h) = MAP;
    let k = m.k;
    let zones: Vec<(usize, Zone)> = model::zones(spec)
        .into_iter()
        .filter(|(_, z)| !map::by_controller(z))
        .collect();
    let (k0, k1) = keys(app, &zones);
    let (mx0, mx1) = (x + GUT, x + w - 8.0);
    let (my0, my1) = (y + 10.0, y + h - KB - 22.0);
    let area = Rect::from_min_max(m.p(mx0, my0), m.p(mx1, my1));
    let geo = Geo::new(area, k0, k1);
    let selected = app.inst.sampler.selected;
    let lit: Vec<(usize, f64)> = map::sounding(app);
    hits.lit.extend(lit.iter().map(|(n, _)| *n));
    hits.map = area;
    let resp = ui.allocate_rect(area, Sense::click_and_drag());
    crate::samples::drop::publish(
        ui.ctx(),
        area,
        crate::samples::drop::Target::Exemplar { track, k0, k1 },
    );
    let held = app.inst.held.clone();
    let chosen = selected.and_then(|n| zones.iter().find(|(i, _)| *i == n).cloned());
    with_brush(
        &ui.painter_at(m.r(x - 4.0, y - 4.0, w + 8.0, h + 8.0)),
        |b| {
            screen(b, m, p, (x, y, w, h - KB - 6.0));
            let kx = |key: f32| geo.key_x(key);
            let fill_of = |n: usize| {
                if lit.iter().any(|(i, _)| *i == n) {
                    0.42
                } else {
                    0.20
                }
            };
            // The names first laid out (one per stack of equal plates, wrapped at their
            // spaces into the lines the plate holds): no line of the glass and no other
            // zone's edge runs through one — they stop at it, as a printed legend's rule does.
            let mut labels: Vec<Label> = Vec::new();
            for (n, z) in &zones {
                let zr = geo.zone_rect(z).intersect(area);
                if zr.width() < 14.0 * k
                    || zr.height() < 16.0 * k
                    || labels.iter().any(|l| {
                        let r = geo
                            .zone_rect(&zones.iter().find(|(i, _)| *i == l.0).unwrap().1)
                            .intersect(area);
                        (r.min - zr.min).length() < 0.5 && (r.max - zr.max).length() < 0.5
                    })
                {
                    continue;
                }
                let stack = zones
                    .iter()
                    .filter(|(_, o)| {
                        let or = geo.zone_rect(o).intersect(area);
                        (or.min - zr.min).length() < 0.5 && (or.max - zr.max).length() < 0.5
                    })
                    .count();
                let mut nm = map::zone_name(z);
                if stack > 1 {
                    nm = format!("\u{00d7}{stack} {nm}");
                }
                let zw = zr.width() / k - 9.0;
                // A word wider than its plate at 11.5 points is set at 11 (never under).
                let wide = nm.split(' ').any(|wd| {
                    super::tw(b.ctx(), s, m, &sans(11.5, p.ph_ink, true), Src::Str(wd)) > zw
                });
                let size = if wide { 11.0 } else { 11.5 };
                let words = sans(size, p.ph_ink, true);
                let at = (bx(m, zr.left()) + 6.0, by(m, zr.top()) + 17.0);
                let most = ((zr.height() / k - 6.0) / 14.0).floor().clamp(1.0, 3.0) as usize;
                let lines = wrap(b.ctx(), s, m, &words, &nm, zw, most);
                let pw = lines
                    .iter()
                    .map(|l| super::tw(b.ctx(), s, m, &words, Src::Str(l)))
                    .fold(0.0f32, f32::max)
                    .min(zw);
                let ph = 14.0 + 14.0 * (lines.len() as f32 - 1.0);
                let pr = m.r(at.0 - 3.0, at.1 - 12.0, pw + 6.0, ph);
                labels.push((*n, lines, at, zw, pr, size));
            }
            let holes = |not: Option<usize>| -> Vec<Rect> {
                labels
                    .iter()
                    .filter(|l| Some(l.0) != not)
                    .map(|l| l.4)
                    .collect()
            };
            let all = holes(None);
            // The velocity's quarters, dashed; every C's line.
            for v in [32.0, 64.0, 96.0, 127.0] {
                let yy = geo.vel_y(v);
                for (a, bb) in gaps(
                    area.left(),
                    area.right(),
                    all.iter()
                        .filter(|r| r.top() <= yy && yy <= r.bottom())
                        .map(|r| (r.left(), r.right())),
                ) {
                    b.dashed(&[pos2(a, yy), pos2(bb, yy)], k, p.grid, 2.0 * k, 4.0 * k);
                }
                mono(11.0, p.ph_dim).put(
                    b,
                    s,
                    m,
                    (mx0 - 6.0, by(m, yy) + 4.0),
                    26.0,
                    Align2::RIGHT_CENTER,
                    Src::Str(&format!("{}", v as u32)),
                );
            }
            for key in (k0..=k1).filter(|k| k % 12 == 0) {
                let xx = kx(key as f32);
                for (a, bb) in gaps(
                    area.top(),
                    area.bottom(),
                    all.iter()
                        .filter(|r| r.left() <= xx && xx <= r.right())
                        .map(|r| (r.top(), r.bottom())),
                ) {
                    b.vline(xx, a, bb, k, p.grid);
                }
                let last = key + 12 > k1;
                let cx = bx(m, xx);
                let (ax, al) = if last {
                    (cx - 2.0, Align2::RIGHT_CENTER)
                } else {
                    (cx + 2.0, Align2::LEFT_CENTER)
                };
                mono(11.0, p.ph_dim).put(
                    b,
                    s,
                    m,
                    (ax, my1 + 15.0),
                    26.0,
                    al,
                    Src::Str(&pitch_name(key)),
                );
            }
            // The zones: the others first, then the chosen one over them, bright.
            for (n, z) in &zones {
                if Some(*n) == selected {
                    continue;
                }
                let zr = geo.zone_rect(z).intersect(area).shrink(k);
                if zr.width() <= 0.0 || zr.height() <= 0.0 {
                    continue;
                }
                plate(b, &geo, z, zr, with_alpha(p.vio, fill_of(*n)), p, k);
                let hot = lit.iter().any(|(i, _)| i == n);
                let c = with_alpha(if hot { p.vio_hi } else { p.vio }, 0.75);
                outline(b, zr, 1.2 * k, 2.0 * k, c, &holes(Some(*n)));
            }
            if let Some((n, z)) = &chosen {
                let zr = geo.zone_rect(z).intersect(area).shrink(k);
                if zr.width() > 0.0 && zr.height() > 0.0 {
                    bloom(b, zr, p.vio, p.glow, k);
                    // Its words stay 4.5:1 on its top (the board's pair: white on the glass half
                    // lit); sounding, its edge glows instead.
                    let a = 0.5;
                    if lit.iter().any(|(i, _)| i == n) {
                        bloom(b, zr, p.vio_hi, 2.2, k);
                    }
                    b.rrect(
                        zr,
                        2.0 * k,
                        Fill::V(with_alpha(p.vio_hi, a), with_alpha(p.vio, 0.40)),
                    );
                    fades(b, &geo, z, zr, p);
                    outline(b, zr, 2.0 * k, 2.0 * k, p.vio_hi, &holes(Some(*n)));
                }
            }
            // Each zone's root: a teal mark on its plate's foot (how far each sample stretches).
            for (_, z) in &zones {
                let rk = z.root();
                if (z.lo()..=z.hi()).contains(&rk) && z.vlo() <= 1 && (k0..=k1).contains(&rk) {
                    let rx = kx(rk as f32 + 0.5);
                    let yy = geo.vel_y(z.vlo() as f32);
                    b.polygon(
                        &[
                            pos2(rx - 4.5 * k, yy - 2.0 * k),
                            pos2(rx, yy - 9.0 * k),
                            pos2(rx + 4.5 * k, yy - 2.0 * k),
                        ],
                        p.teal,
                    );
                }
            }
            for (n, lines, (nx, ny), zw, _, size) in &labels {
                let ink = if Some(*n) == selected {
                    p.white
                } else {
                    p.ph_ink
                };
                for (li, l) in lines.iter().enumerate() {
                    sans(*size, ink, true).put(
                        b,
                        s,
                        m,
                        (*nx, ny + 14.0 * li as f32),
                        *zw,
                        Align2::LEFT_CENTER,
                        Src::Str(l),
                    );
                }
            }
            // The chosen zone's grips, on the edges they move.
            if let Some((_, z)) = &chosen {
                let zr = geo.zone_rect(z).intersect(area).shrink(k);
                if zr.width() > 0.0 && zr.height() > 0.0 {
                    let grip = |b: &mut Brush, c: Pos2, gw: f32, gh: f32| {
                        let r = Rect::from_center_size(c, vec2(gw, gh) * k);
                        b.rrect(r, gw.min(gh) * 0.5 * k, Fill::Solid(p.white));
                        b.rrect_stroke(r, gw.min(gh) * 0.5 * k, k, p.vio);
                    };
                    let mid = zr.center().y;
                    let gh = (zr.height() / k - 6.0).clamp(8.0, 28.0);
                    grip(b, pos2(zr.left(), mid), 6.0, gh);
                    grip(b, pos2(zr.right(), mid), 6.0, gh);
                    let gw = (zr.width() / k - 6.0).clamp(8.0, 28.0);
                    grip(b, pos2(zr.center().x, zr.top() + 0.5 * k), gw, 6.0);
                }
            }
            if zones.is_empty() {
                sans(12.0, p.ph_dim, false).put_in(
                    b,
                    s,
                    m.tk,
                    area.shrink(12.0 * k),
                    egui::Align::Center,
                    Src::Key("smp.drop_here"),
                );
            }
            // Files hovering over the map from the system: the key they land on.
            let hovering =
                ui.ctx().input(|i| !i.raw.hovered_files.is_empty()) && resp.contains_pointer();
            if hovering {
                b.rrect_stroke(area.shrink(1.0), 2.0 * k, 2.0 * k, p.vio_hi);
                if let Some(key) = resp.hover_pos().and_then(|q| geo.key_at(q)) {
                    let xx = kx(key as f32);
                    b.rect(
                        Rect::from_min_max(
                            pos2(xx, area.top()),
                            pos2(xx + geo.key_w(), area.bottom()),
                        ),
                        Fill::Solid(with_alpha(p.vio, 0.4)),
                    );
                }
            }
        },
    );
    map::gestures(app, ui, track, spec, &geo, &zones, &resp, true);
    if let Some((files, key)) = super::super::take_drop(ui, area, |q| geo.key_at(q)) {
        super::super::drop_files(app, track, &files, key);
    }
    hits.note("map", area);
    keyboard(
        app,
        ui,
        m,
        p,
        hits,
        track,
        &geo,
        (mx0, y + h - KB, mx1 - mx0, KB),
        chosen.as_ref().map(|(_, z)| z),
        &held,
    );
}

/// A zone's name laid out: its zone, its lines, where they start (board), its width, the
/// rect it covers and its size.
type Label = (usize, Vec<String>, (f32, f32), f32, Rect, f32);

/// The pieces of `a … b` left when `cuts` are taken out.
fn gaps(a: f32, b: f32, cuts: impl Iterator<Item = (f32, f32)>) -> Vec<(f32, f32)> {
    let mut out = vec![(a, b)];
    for (c0, c1) in cuts {
        out = out
            .into_iter()
            .flat_map(|(x0, x1)| {
                let mut v = Vec::with_capacity(2);
                if c1 <= x0 || c0 >= x1 {
                    v.push((x0, x1));
                } else {
                    if c0 > x0 {
                        v.push((x0, c0));
                    }
                    if c1 < x1 {
                        v.push((c1, x1));
                    }
                }
                v
            })
            .filter(|(x0, x1)| x1 - x0 > 0.5)
            .collect();
    }
    out
}

/// A zone's outline `w` wide, broken where a name (`holes`) sits on it; whole, its corners
/// rounded.
fn outline(b: &mut Brush, r: Rect, w: f32, rad: f32, c: Color32, holes: &[Rect]) {
    let crossing: Vec<&Rect> = holes
        .iter()
        .filter(|h| h.intersects(r.expand(w)) && !r.shrink(w).contains_rect(**h))
        .collect();
    if crossing.is_empty() {
        b.rrect_stroke(r, rad, w, c);
        return;
    }
    let half = w * 0.5;
    for (y, x0, x1) in [
        (r.top() + half, r.left(), r.right()),
        (r.bottom() - half, r.left(), r.right()),
    ] {
        for (a, bb) in gaps(
            x0,
            x1,
            crossing
                .iter()
                .filter(|h| h.top() <= y && y <= h.bottom())
                .map(|h| (h.left(), h.right())),
        ) {
            b.hline(a, bb, y, w, c);
        }
    }
    for (x, y0, y1) in [
        (r.left() + half, r.top(), r.bottom()),
        (r.right() - half, r.top(), r.bottom()),
    ] {
        for (a, bb) in gaps(
            y0,
            y1,
            crossing
                .iter()
                .filter(|h| h.left() <= x && x <= h.right())
                .map(|h| (h.top(), h.bottom())),
        ) {
            b.vline(x, a, bb, w, c);
        }
    }
}

/// `text` wrapped at its spaces into at most `most` lines `w` wide (board points).
fn wrap(
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    words: &crate::views::fx::board::Words,
    text: &str,
    w: f32,
    most: usize,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split(' ') {
        let joined = lines.last().map(|last| format!("{last} {word}"));
        match joined {
            Some(j) if super::tw(ctx, s, m, words, Src::Str(&j)) <= w || lines.len() >= most => {
                if let Some(last) = lines.last_mut() {
                    *last = j;
                }
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

/// A plate's fill with its fades: the part that fades in or out ramps to nothing.
fn plate(b: &mut Brush, geo: &Geo, z: &Zone, zr: Rect, c: Color32, p: &ExemplarInk, k: f32) {
    let faint = with_alpha(c, 0.0);
    let (vfin, vfout) = (
        z.get(zf::VFIN) * geo.vel_h(),
        z.get(zf::VFOUT) * geo.vel_h(),
    );
    let (kfin, kfout) = (
        z.get(zf::KFIN) * geo.key_w(),
        z.get(zf::KFOUT) * geo.key_w(),
    );
    let core = Rect::from_min_max(
        pos2(zr.left() + kfin, zr.top() + vfout),
        pos2(zr.right() - kfout, zr.bottom() - vfin),
    );
    if core.width() > 0.0 && core.height() > 0.0 {
        b.rect(core, Fill::Solid(c));
    }
    if vfin > 0.0 {
        b.rect(
            Rect::from_min_max(
                pos2(core.left(), zr.bottom() - vfin),
                pos2(core.right(), zr.bottom()),
            ),
            Fill::V(c, faint),
        );
    }
    if vfout > 0.0 {
        b.rect(
            Rect::from_min_max(
                pos2(core.left(), zr.top()),
                pos2(core.right(), zr.top() + vfout),
            ),
            Fill::V(faint, c),
        );
    }
    for (x0, x1, from, to) in [
        (zr.left(), zr.left() + kfin, faint, c),
        (zr.right() - kfout, zr.right(), c, faint),
    ] {
        if x1 - x0 > 0.5 {
            let n = ((x1 - x0) / (3.0 * k)).ceil().clamp(1.0, 24.0) as usize;
            let sw = (x1 - x0) / n as f32;
            for i in 0..n {
                let col = from.lerp_to_gamma(to, (i as f32 + 0.5) / n as f32);
                b.rect(
                    Rect::from_min_size(pos2(x0 + sw * i as f32, zr.top()), vec2(sw, zr.height())),
                    Fill::Solid(col),
                );
            }
        }
    }
    let _ = p;
}

/// The chosen zone's fades drawn over its bright fill: what fades is darkened toward the
/// screen, so its ramps read on the lit plate too.
fn fades(b: &mut Brush, geo: &Geo, z: &Zone, zr: Rect, p: &ExemplarInk) {
    let dark = with_alpha(p.screen, 0.7);
    let clear = with_alpha(p.screen, 0.0);
    let (vfin, vfout) = (
        z.get(zf::VFIN) * geo.vel_h(),
        z.get(zf::VFOUT) * geo.vel_h(),
    );
    if vfin > 0.0 {
        b.rect(
            Rect::from_min_max(pos2(zr.left(), zr.bottom() - vfin), zr.right_bottom()),
            Fill::V(clear, dark),
        );
    }
    if vfout > 0.0 {
        b.rect(
            Rect::from_min_max(zr.left_top(), pos2(zr.right(), zr.top() + vfout)),
            Fill::V(dark, clear),
        );
    }
}

/// The real keyboard under the map: the chosen zone's keys tinted, its root a teal dot, the
/// keys held lit; it plays (lower on a key is louder), as the shell's keyboard does.
#[allow(clippy::too_many_arguments)]
fn keyboard(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    m: &Map,
    p: &ExemplarInk,
    hits: &mut Hits,
    track: TrackId,
    geo: &Geo,
    (x, y, w, h): (f32, f32, f32, f32),
    chosen: Option<&Zone>,
    held: &[u8],
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    hits.keyboard = r;
    let (k0, k1) = geo.keys();
    let kw = r.width() / (k1 as f32 - k0 as f32 + 1.0);
    let lit = |key: u8| chosen.is_some_and(|z| (z.lo()..=z.hi()).contains(&key));
    let whites: Vec<u8> = (k0..=k1).filter(|k| !is_black(*k)).collect();
    // The key under a point: a black key first (on top), else the white whose span has it.
    let key_at = |q: Pos2| -> Option<u8> {
        if !r.contains(q) {
            return None;
        }
        let i = ((q.x - r.left()) / kw).floor() as i32 + k0 as i32;
        let i = i.clamp(k0 as i32, k1 as i32) as u8;
        if q.y < r.top() + r.height() * 0.6 {
            for key in [i, i.saturating_sub(1)] {
                if is_black(key) {
                    let bx = r.left() + (key - k0) as f32 * kw;
                    if q.x >= bx && q.x <= bx + kw * 1.05 {
                        return Some(key);
                    }
                }
            }
        }
        let mut best = whites.first().copied();
        for &wk in &whites {
            let wx = r.left() + (wk - k0) as f32 * kw;
            if wx <= q.x {
                best = Some(wk);
            }
        }
        best
    };
    let resp = ui.interact(
        r,
        egui::Id::new(("smp-st-keys", track.0)),
        Sense::click_and_drag(),
    );
    let resp = crate::views::hint::said_with(resp, || t("ux.hint.keyboard"));
    let pointer = resp.interact_pointer_pos();
    let down = resp.is_pointer_button_down_on();
    let under = pointer.and_then(key_at);
    // The note this keyboard plays (another's held notes are theirs to let go).
    let mine = resp.id.with("playing");
    let playing = ui.data(|d| d.get_temp::<u8>(mine));
    if down && under != playing {
        if let Some(kk) = playing {
            app.engine.note_off(track, kk);
            app.inst.held.retain(|h| *h != kk);
            ui.data_mut(|d| d.remove::<u8>(mine));
        }
        if let (Some(kk), Some(q)) = (under, pointer) {
            let frac = ((q.y - r.top()) / r.height()).clamp(0.0, 1.0);
            app.engine
                .note_on(track, kk, (40.0 + 87.0 * frac).round() as u8);
            app.inst.held.push(kk);
            ui.data_mut(|d| d.insert_temp(mine, kk));
        }
    } else if !down {
        if let Some(kk) = playing {
            app.engine.note_off(track, kk);
            app.inst.held.retain(|h| *h != kk);
            ui.data_mut(|d| d.remove::<u8>(mine));
        }
    }
    hits.note("keyboard", r);
    with_brush(ui.painter(), |b| {
        for (i, &wk) in whites.iter().enumerate() {
            let next = whites
                .get(i + 1)
                .copied()
                .map_or(k1 as f32 + 1.0, |n| n as f32);
            let x0 = r.left() + (wk - k0) as f32 * kw;
            let x1 = r.left() + (next - k0 as f32) * kw;
            let f = if held.contains(&wk) {
                p.vio
            } else if lit(wk) {
                p.key_lit
            } else {
                p.key_white
            };
            let kr =
                Rect::from_min_max(pos2(x0 + 0.3 * k, r.top()), pos2(x1 - 0.3 * k, r.bottom()));
            b.rrect(kr, k, Fill::Solid(f));
            b.rrect_stroke(kr, k, 0.5 * k, p.key_edge);
        }
        for key in (k0..=k1).filter(|kk| is_black(*kk)) {
            let f = if held.contains(&key) {
                p.vio_hi
            } else if lit(key) {
                p.vio_dim
            } else {
                p.key_black
            };
            let bx = r.left() + (key - k0) as f32 * kw;
            b.rrect(
                Rect::from_min_size(
                    pos2(bx + 0.2 * k, r.top()),
                    vec2(kw * 1.05, r.height() * 0.6),
                ),
                k,
                Fill::Solid(f),
            );
        }
        if let Some(z) = chosen {
            let rk = z.root();
            if (k0..=k1).contains(&rk) {
                let rx = r.left() + (rk as f32 - k0 as f32 + 0.5) * kw;
                b.circle(pos2(rx, r.bottom() - 5.0 * k), 3.2 * k, Fill::Solid(p.teal));
            }
        }
    });
}

/// A nice step for the time axis: about six divisions of `span` seconds.
fn step_for(span: f64) -> f64 {
    let raw = span / 6.0;
    let mag = 10f64.powf(raw.log10().floor());
    for f in [1.0, 2.0, 2.5, 5.0, 10.0] {
        if raw <= f * mag {
            return f * mag;
        }
    }
    10.0 * mag
}

/// The chosen zone's sample: its name and lengths in the head, the waveform on the screen,
/// start and end flagged over it, the loop in teal with its crossfade, the seconds under it
/// — its handles dragged, Ctrl + wheel zooms, double-click fits.
#[allow(clippy::too_many_arguments)]
pub(super) fn sample(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    let (x, y, w, h) = SAMPLE;
    let k = m.k;
    let sel = wave::selected(app, spec);
    let title = wave::title(sel.as_ref().map(|(_, z, _)| z));
    let g = m.r(x, y, w, h);
    hits.sample = g;
    let (ax0, ax1) = (x + 12.0, x + w - 12.0);
    let (top, bot) = (y + 28.0, y + h - 44.0);
    let axis = Rect::from_min_max(m.p(ax0, top), m.p(ax1, bot));
    let Some((n, z, audio)) = sel else {
        with_brush(ui.painter(), |b| {
            name(
                b,
                s,
                m,
                p,
                (20.0, 364.0),
                260.0,
                Src::Key("smp.card.sample"),
            );
            screen(b, m, p, SAMPLE);
            sans(12.0, p.ph_dim, false).put_in(
                b,
                s,
                m.tk,
                g,
                egui::Align::Center,
                Src::Key("smp.select_zone"),
            );
        });
        return;
    };
    let Some(audio) = audio else {
        let reading = wave::wave_reading(app, &z);
        if reading {
            crate::views::workspace_ticker::wake_after(
                ui.ctx(),
                std::time::Duration::from_millis(50),
            );
        }
        with_brush(ui.painter(), |b| {
            name(b, s, m, p, (20.0, 364.0), 260.0, Src::Str(&title));
            screen(b, m, p, SAMPLE);
            let key = if reading {
                "smp.wave_reading"
            } else {
                "smp.unreadable"
            };
            sans(12.0, p.ph_dim, false).put_in(b, s, m.tk, g, egui::Align::Center, Src::Key(key));
        });
        return;
    };
    let frames = audio.frames() as f64;
    let rate = audio.rate as f64;
    let (looping, start, end, ls, le) = wave::points(&z, frames);
    let view = app.inst.sampler.view.unwrap_or((0.0, frames.max(2.0)));
    let fx = |f: f64| wave::marker_x(axis, view, f);
    let mut handles = vec![(Which::Start, start, "S"), (Which::End, end, "E")];
    if looping {
        handles.push((Which::LoopStart, ls, "L"));
        handles.push((Which::LoopEnd, le + 1.0, "R"));
    }
    let heads: Vec<f64> = map::sounding(app)
        .into_iter()
        .filter(|(zi, _)| *zi == n)
        .map(|(_, q)| q)
        .collect();
    hits.heads = heads.len();
    let info = if looping {
        crate::i18n::tf(
            "face.exemplar.sample_loop",
            &[
                ("len", &format!("{:.3}", frames / rate)),
                ("ls", &format!("{:.2}", ls / rate)),
                ("le", &format!("{:.2}", (le + 1.0) / rate)),
            ],
        )
    } else {
        crate::i18n::tf(
            "face.exemplar.sample_len",
            &[("len", &format!("{:.3}", frames / rate))],
        )
    };
    let xf = (z.get(zf::XF) as f64 * rate / 1000.0).min(ls);
    let resp = ui.interact(
        Rect::from_min_max(
            pos2(axis.left() - 8.0 * k, g.top()),
            pos2(axis.right() + 8.0 * k, g.bottom()),
        ),
        egui::Id::new(("smp-st-wave", track.0)),
        Sense::click_and_drag(),
    );
    with_brush(
        &ui.painter_at(m.r(x - 4.0, 350.0, w + 8.0, h + 30.0)),
        |b| {
            let dim = sans(11.5, p.dim, false);
            let iw = super::tw(b.ctx(), s, m, &dim, Src::Str(&info));
            name(
                b,
                s,
                m,
                p,
                (20.0, 364.0),
                (w - iw - 30.0).max(40.0),
                Src::Str(&title),
            );
            dim.put(
                b,
                s,
                m,
                (x + w, 364.0),
                iw + 4.0,
                Align2::RIGHT_CENTER,
                Src::Str(&info),
            );
            screen(b, m, p, SAMPLE);
            // The seconds: grid lines and their marks under the loop's flags.
            let (t0, t1) = (view.0 / rate, view.1 / rate);
            let step = step_for((t1 - t0).max(1e-3));
            let mut tt = (t0 / step).ceil() * step;
            let mut i = 0;
            while tt <= t1 + 1e-9 && i < 40 {
                let xx = fx(tt * rate);
                b.vline(xx, axis.top(), axis.bottom(), k, p.grid);
                let tx = bx(m, xx);
                let label = if tt.abs() < 1e-9 {
                    "0".to_string()
                } else if step < 0.1 {
                    format!("{tt:.2} s")
                } else {
                    format!("{tt:.1} s")
                };
                let (ax, al) = if (xx - axis.left()).abs() < 2.0 {
                    (tx + 3.0, Align2::LEFT_CENTER)
                } else if (axis.right() - xx).abs() < 20.0 * k {
                    (tx, Align2::RIGHT_CENTER)
                } else {
                    (tx, Align2::CENTER_CENTER)
                };
                mono(11.0, p.ph_dim).put(b, s, m, (ax, bot + 35.0), 50.0, al, Src::Str(&label));
                tt += step;
                i += 1;
            }
            let mid = axis.center().y;
            b.hline(axis.left(), axis.right(), mid, k, p.grid);
            if looping {
                let (l0, l1) = (fx(ls), fx(le + 1.0));
                let band = Rect::from_min_max(
                    pos2(l0.max(axis.left()), axis.top()),
                    pos2(l1.min(axis.right()), axis.bottom()),
                );
                if band.width() > 0.0 {
                    b.rect(band, Fill::Solid(with_alpha(p.teal, 0.07)));
                }
            }
            // The waveform: min and max per column, filled, its edges bright.
            let cols = ((axis.width() * b.ppp()) as usize).max(1);
            let peaks = cantus_dsp::exemplar::analysis::peaks(
                &audio.data,
                audio.channels,
                view.0.max(0.0) as usize,
                view.1.min(frames) as usize,
                cols,
            );
            let cw = axis.width() / peaks.len().max(1) as f32;
            // Scaled to the loudest in view, as a sampler's editor shows a sample's shape.
            let loud = peaks
                .iter()
                .map(|(lo, hi)| lo.abs().max(hi.abs()))
                .fold(1e-4f32, f32::max)
                .min(1.0);
            let amp = axis.height() * 0.5 * 0.92 / loud;
            let mut up = Vec::with_capacity(peaks.len());
            let mut dn = Vec::with_capacity(peaks.len());
            for (i, (lo, hi)) in peaks.iter().enumerate() {
                let xx = axis.left() + (i as f32 + 0.5) * cw;
                up.push(pos2(xx, mid - hi.clamp(-loud, loud) * amp));
                dn.push(pos2(xx, mid - lo.clamp(-loud, loud) * amp));
            }
            b.between(&up, &dn, with_alpha(p.vio, 0.55));
            b.polyline(&up, k, with_alpha(p.vio_hi, 0.9));
            b.polyline(&dn, k, with_alpha(p.vio_hi, 0.9));
            // What does not play, dimmed.
            let dim_c = with_alpha(p.screen, 0.62);
            let (sx, ex) = (fx(start), fx(end));
            if sx > axis.left() {
                b.rect(
                    Rect::from_min_max(axis.left_top(), pos2(sx.min(axis.right()), axis.bottom())),
                    Fill::Solid(dim_c),
                );
            }
            if ex < axis.right() {
                b.rect(
                    Rect::from_min_max(pos2(ex.max(axis.left()), axis.top()), axis.right_bottom()),
                    Fill::Solid(dim_c),
                );
            }
            if looping && xf > 0.0 {
                let (xa, l1) = (fx(le + 1.0 - xf), fx(le + 1.0));
                b.polygon(
                    &[
                        pos2(xa, axis.bottom()),
                        pos2(l1, axis.top()),
                        pos2(l1, axis.bottom()),
                    ],
                    with_alpha(p.teal, 0.12),
                );
            }
            // The flags: S and E over the wave in violet, L and R under it in teal.
            for (which, frame, tag) in &handles {
                let xx = fx(*frame);
                if xx < axis.left() - 1.0 || xx > axis.right() + 1.0 {
                    continue;
                }
                let at_top = matches!(which, Which::Start | Which::End);
                let c = if at_top { p.vio_hi } else { p.teal };
                let (y0, y1) = if at_top {
                    (axis.top() - 4.0 * k, axis.bottom())
                } else {
                    (axis.top(), axis.bottom() + 4.0 * k)
                };
                b.vline(xx, y0, y1, 1.6 * k, c);
                let fxx = if matches!(which, Which::End | Which::LoopEnd) {
                    xx - 16.0 * k
                } else {
                    xx
                };
                let fy = if at_top {
                    axis.top() - 22.0 * k
                } else {
                    axis.bottom() + 2.0 * k
                };
                let fr = Rect::from_min_size(pos2(fxx, fy), vec2(16.0, 16.0) * k);
                b.rrect(fr, 2.0 * k, Fill::Solid(c));
                sans(11.0, p.flag_ink, true).put_in(
                    b,
                    s,
                    m.tk,
                    fr,
                    egui::Align::Center,
                    Src::Str(tag),
                );
            }
            for q in &heads {
                let xx = fx(*q);
                if xx >= axis.left() && xx <= axis.right() {
                    b.vline(
                        xx,
                        axis.top(),
                        axis.bottom(),
                        1.2 * k,
                        with_alpha(p.ph_ink, 0.9),
                    );
                }
            }
        },
    );
    wave::gestures(app, ui, track, spec, n, &audio, axis, &resp, view, &handles);
    hits.note("wave", axis);
}

/// The seam magnified: the last frames before the loop end (violet) and the first after the
/// loop start (teal), joined at the middle, the join's error under it; Find best loop and
/// Snap to zero in its head — or, for a zone that does not loop, Loop the sustain.
#[allow(clippy::too_many_arguments)]
pub(super) fn seam(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    use cantus_dsp::exemplar::analysis;
    let (x, y, w, h) = SEAM;
    let k = m.k;
    let g = m.r(x, y, w, h);
    hits.seam = g;
    let ctx = ui.ctx().clone();
    let sel = wave::selected(app, spec);
    let looping = sel.as_ref().is_some_and(|(_, z, _)| z.get(zf::MODE) >= 2.0);
    // The head's keys, from the right.
    let keys: &[(&str, &str, &str)] = if looping {
        &[
            ("snap", "face.exemplar.snap", "smp.snap_tip"),
            ("find", "face.exemplar.find", "smp.find_loop_tip"),
        ]
    } else if sel.as_ref().is_some_and(|(_, _, a)| a.is_some()) {
        &[("make_loop", "face.exemplar.make_loop", "smp.make_loop")]
    } else {
        &[]
    };
    let mut right = x + w;
    let mut asked = None;
    let words_w = super::tw(
        &ctx,
        s,
        m,
        &super::title_words(p.label),
        Src::Key("face.exemplar.seam"),
    );
    for (what, word, tip) in keys {
        let pw = super::tw(
            &ctx,
            s,
            m,
            &sans(11.0, Color32::TRANSPARENT, true),
            Src::Key(word),
        ) + 18.0;
        let r = m.r(right - pw, 353.0, pw, 20.0);
        right -= pw + 4.0;
        let resp = press(
            ui,
            egui::Id::new(("smp-st-seam", track.0, *what)),
            r,
            &t(word),
            &t(tip),
        );
        let st = State::of(&resp, false);
        with_brush(ui.painter(), |b| {
            super::pill(b, s, m, p, r, Src::Key(word), false, st, 11.0)
        });
        if resp.clicked() {
            asked = Some(*what);
        }
        hits.note(*what, r);
    }
    with_brush(ui.painter(), |b| {
        name(
            b,
            s,
            m,
            p,
            (x, 364.0),
            words_w + 4.0,
            Src::Key("face.exemplar.seam"),
        );
        screen(b, m, p, SEAM);
    });
    let Some((n, z, Some(audio))) = sel else {
        return;
    };
    if let Some(what) = asked {
        let frames = audio.frames() as i64;
        let ls = z.get(zf::LS) as i64;
        let le = if z.get(zf::LE) > 0.0 {
            z.get(zf::LE) as i64
        } else {
            frames - 1
        };
        let set = |app: &mut CantusApp, f: &[(usize, f32)]| {
            map::set_fields(app, track, spec, n, f, false)
        };
        match what {
            "find" => {
                let (a, bb, _) =
                    analysis::find_best_loop(&audio.data, audio.channels, ls, le, 2_000);
                set(app, &[(zf::LS, a as f32), (zf::LE, bb as f32)]);
            }
            "snap" => {
                let a = analysis::zero_crossing(&audio.data, audio.channels, ls, 512);
                let bb = analysis::zero_crossing(&audio.data, audio.channels, le + 1, 512) - 1;
                if bb > a {
                    set(app, &[(zf::LS, a as f32), (zf::LE, bb as f32)]);
                }
            }
            _ => {
                let f = audio.frames() as f32;
                set(
                    app,
                    &[
                        (zf::MODE, 2.0),
                        (zf::LS, (f * 0.3).round()),
                        (zf::LE, (f * 0.9).round()),
                    ],
                );
            }
        }
    }
    with_brush(&ui.painter_at(g), |b| {
        if !looping {
            sans(12.0, p.ph_dim, false).put_in(
                b,
                s,
                m.tk,
                g,
                egui::Align::Center,
                Src::Key("smp.no_loop"),
            );
            return;
        }
        let cx = g.center().x;
        let (top, bot) = (m.p(0.0, y + 34.0).y, m.p(0.0, y + h - 36.0).y);
        let mid = (top + bot) * 0.5;
        caps(11.0, p.ph_dim, 0.06).put(
            b,
            s,
            m,
            (x + 10.0, y + 20.0),
            w - 20.0,
            Align2::LEFT_CENTER,
            Src::Key("face.exemplar.loop_end"),
        );
        caps(11.0, p.ph_dim, 0.06).put(
            b,
            s,
            m,
            (x + w - 10.0, y + 20.0),
            w - 20.0,
            Align2::RIGHT_CENTER,
            Src::Key("face.exemplar.loop_start"),
        );
        b.vline(
            cx,
            top - 6.0 * k,
            bot + 4.0 * k,
            1.2 * k,
            with_alpha(p.teal, 0.8),
        );
        b.hline(g.left() + 10.0 * k, g.right() - 10.0 * k, mid, k, p.grid);
        let frames = audio.frames() as i64;
        let ls = z.get(zf::LS) as i64;
        let le = if z.get(zf::LE) > 0.0 {
            z.get(zf::LE) as i64
        } else {
            frames - 1
        };
        let xf = (z.get(zf::XF) * audio.rate / 1000.0).round() as i64;
        let nf = wave::SEAM_FRAMES;
        let ch = audio.channels.max(1);
        let mono_at = |f: &dyn Fn(usize) -> f32| (0..ch).map(f).sum::<f32>() / ch as f32;
        let before = |j: i64| mono_at(&|c| wave::played(&audio, ls, le, xf, le + 1 + j, c));
        let after = |j: i64| mono_at(&|c| wave::at(&audio, ls + j, c));
        let peak = (-nf..nf)
            .map(|j| {
                if j < 0 {
                    before(j).abs()
                } else {
                    after(j).abs()
                }
            })
            .fold(1e-6f32, f32::max);
        let amp = (bot - top) * 0.5 * 0.8;
        let sx = (g.width() - 20.0 * k) / (2 * nf) as f32;
        let yv = |v: f32| mid - v / peak * amp;
        let pre: Vec<Pos2> = (-nf..=0)
            .map(|j| {
                pos2(
                    cx + j as f32 * sx,
                    yv(if j < 0 { before(j) } else { after(0) }),
                )
            })
            .collect();
        let post: Vec<Pos2> = (0..nf)
            .map(|j| pos2(cx + j as f32 * sx, yv(after(j))))
            .collect();
        b.polyline(&pre, 1.8 * k, p.vio_hi);
        b.polyline(&post, 1.8 * k, p.teal);
        let err = wave::seam_error(&z, &audio);
        caps(11.0, p.ph_dim, 0.06).put(
            b,
            s,
            m,
            (x + 10.0, y + h - 14.0),
            w * 0.5,
            Align2::LEFT_CENTER,
            Src::Key("face.exemplar.join"),
        );
        let mut v = String::new();
        crate::views::fx::modfx::signed_1(err, &mut v);
        v.push_str(" dB");
        mono(12.0, p.ph_ink).put(
            b,
            s,
            m,
            (x + w - 10.0, y + h - 14.0),
            w * 0.6,
            Align2::RIGHT_CENTER,
            Src::Str(&v),
        );
    });
    let _ = n;
}
