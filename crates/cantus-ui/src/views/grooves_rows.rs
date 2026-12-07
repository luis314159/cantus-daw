//! The Grooves panel's list (ADR 0178): shelves, styles, section kinds and grooves — each a
//! row with its button (hear it; stop it), its name, its length and tempo range, its
//! intensity and a thumbnail drawn from its hits (cymbals and hats above, snare and toms in
//! the middle, the kick below; a stroke as tall and as strong as it is loud). The list is
//! virtualised: only the rows in view are sensed and painted.

use super::grooves::{rows, Landing, Row};
use super::grooves_paint::{Picked, PAD};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::with_alpha;
use crate::kit::glyph::{self, Glyph};
use crate::kit::hint::{self, Caps};
use crate::kit::text::{self, Elide, Policy, Role, Text};
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_core::drumgroove::{DrumGroove, RolePiece};
use egui::{pos2, vec2, Align2, Color32, Context, Id, Pos2, Rect, Sense, Ui};

const FAMILY: f32 = 22.0;
const STYLE: f32 = 25.0;
const KIND: f32 = 18.0;
const GROOVE: f32 = 42.0;
const GROOVE_OPEN: f32 = 62.0;

fn height(r: &Row, selected: Option<&str>) -> f32 {
    match r {
        Row::Family(_) => FAMILY,
        Row::Mine(_) | Row::Style(..) => STYLE,
        Row::Kind(..) => KIND,
        Row::Groove(id) if Some(id.as_str()) == selected => GROOVE_OPEN,
        Row::Groove(_) | Row::Unreadable(_) => GROOVE,
    }
}

/// The length of a groove in words: its bars, or a fill's length.
pub fn length_words(g: &DrumGroove) -> String {
    match g.fill_length() {
        Some(l) if g.is_fill() => t(&format!("grooves.length.{}", l.id())),
        _ => {
            let bars = (g.length.0 / g.bar().0.max(1)).max(1);
            if bars == 1 {
                t("grooves.bars.one")
            } else {
                tf("grooves.bars.many", &[("n", &bars)])
            }
        }
    }
}

pub(super) fn list(app: &mut CantusApp, ui: &mut Ui, s: &Style, area: Rect, out: &mut Picked) {
    let k = s.k;
    let bpm = app.project().tempo_bpm;
    let lib = app.groove_lib();
    let st = &app.grooves;
    let list = rows(&lib, st, bpm);
    let selected = st.selected.clone();
    let mut ys = Vec::with_capacity(list.len() + 1);
    let mut y = 0.0;
    for r in &list {
        ys.push(y);
        y += height(r, selected.as_deref()) * k;
    }
    let total = y;
    if list.is_empty() {
        with_brush(ui.painter(), |b| {
            let tx = Text::key("grooves.none", Role::Body, s.t.placeholder)
                .align(Align2::CENTER_TOP)
                .policy(Policy::Elide(Elide::End));
            let _ = text::paint(b, area.shrink2(vec2(PAD * k, 12.0 * k)), &tx, s.tk());
        });
        return;
    }
    let lane = Rect::from_min_max(pos2(area.right() - 5.0 * k, area.top()), area.max);
    let rows_rect = Rect::from_min_max(area.min, pos2(lane.left() - 2.0 * k, area.bottom()));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rows_rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rows_rect.intersect(ui.clip_rect()));
    let mut scroll = egui::ScrollArea::vertical()
        .id_salt("cantus-grooves-list")
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
    if let Some(y) = app.grooves.scroll_to.take() {
        scroll = scroll.vertical_scroll_offset(y);
    }
    let phase = app.grooves.preview.phase();
    let playing = app.grooves.preview.playing.clone();
    let mut clicked_row: Option<Row> = None;
    let mut menu_for: Option<(String, Pos2)> = None;
    let mut drawn: Vec<(Row, Rect)> = Vec::new();
    let shown = scroll.show_viewport(&mut child, |ui, view| {
        ui.set_height(total);
        let (top, left, w) = (
            ui.max_rect().top(),
            ui.max_rect().left(),
            ui.max_rect().width(),
        );
        for (i, r) in list.iter().enumerate() {
            let h = height(r, selected.as_deref()) * k;
            if ys[i] + h < view.min.y || ys[i] > view.max.y {
                continue;
            }
            let rect = Rect::from_min_size(pos2(left, top + ys[i]), vec2(w, h));
            let id = Id::new(("cantus-groove-row", i, format!("{r:?}")));
            let sense = match r {
                Row::Groove(_) => Sense::click_and_drag(),
                Row::Family(_) | Row::Kind(..) | Row::Unreadable(_) => Sense::hover(),
                _ => Sense::click(),
            };
            let resp = ui.interact(rect, id, sense);
            if let Row::Groove(gid) = r {
                let button = Rect::from_center_size(
                    pos2(rect.left() + 20.0 * k, rect.top() + 15.0 * k),
                    vec2(20.0 * k, 20.0 * k),
                );
                let on_button = resp
                    .interact_pointer_pos()
                    .is_some_and(|p| button.contains(p));
                // The button only hears (two quick clicks on it start and stop, never place).
                if on_button {
                    if resp.clicked() {
                        out.preview = Some(gid.clone());
                    }
                } else if resp.double_clicked() {
                    out.place = Some(gid.clone());
                } else if resp.clicked() {
                    clicked_row = Some(r.clone());
                }
                if resp.drag_started() {
                    out.started = Some(gid.clone());
                }
                if resp.secondary_clicked() && gid.starts_with(cantus_core::drumgroove::MINE) {
                    menu_for = resp.interact_pointer_pos().map(|p| (gid.clone(), p));
                }
                if resp.hovered() {
                    if let Some(g) = lib.get(gid) {
                        hint::set_text(
                            ui.ctx(),
                            &crate::grooves::display_name(g),
                            &t("grooves.row_tip"),
                            Caps::NONE,
                        );
                    }
                }
            } else {
                if resp.clicked() {
                    clicked_row = Some(r.clone());
                }
                if resp.hovered() {
                    let name = match r {
                        Row::Style(id, ..) => Some(crate::grooves::style_name(id)),
                        Row::Mine(_) => Some(t("grooves.mine")),
                        _ => None,
                    };
                    if let Some(n) = name {
                        hint::set_text(ui.ctx(), &n, &t("grooves.style_tip"), Caps::NONE);
                    }
                    if let Row::Unreadable(i) = r {
                        if let Some(u) = app.grooves.unreadable.get(*i) {
                            hint::set_text(
                                ui.ctx(),
                                &u.file,
                                &tf("grooves.unreadable_tip", &[("reason", &u.reason)]),
                                Caps::NONE,
                            );
                        }
                    }
                }
            }
            drawn.push((r.clone(), rect));
        }
        let painter = ui.painter().clone();
        with_brush(&painter, |b| {
            for (r, rect) in &drawn {
                match r {
                    Row::Family(f) => {
                        let tx = Text {
                            caps: true,
                            ..Text::key(f.label_key(), Role::Section, s.t.text_dim)
                                .align(Align2::LEFT_CENTER)
                                .policy(Policy::Elide(Elide::End))
                        };
                        let _ = text::paint(b, rect.shrink2(vec2(PAD * k, 0.0)), &tx, s.tk());
                    }
                    Row::Mine(n) => {
                        let open = app.grooves.open.contains("mine") || app.grooves.mine;
                        style_row(b, s, *rect, &t("grooves.mine"), &n.to_string(), open);
                    }
                    Row::Style(id, n, m) => {
                        let open = app.grooves.open.contains(id.as_str());
                        style_row(
                            b,
                            s,
                            *rect,
                            &crate::grooves::style_name(id),
                            &format!("{m} · {n}"),
                            open,
                        );
                    }
                    Row::Kind(kind, n) => {
                        let words = format!("{} · {n}", t(&kind.label_key()));
                        let tx =
                            Text::new(&words, Role::Label, s.t.text_dim).align(Align2::LEFT_CENTER);
                        let wr =
                            Rect::from_min_max(pos2(rect.left() + 22.0 * k, rect.top()), rect.max);
                        let tw = text::measure(b.ctx(), &tx, s.tk()).x;
                        let _ = text::paint(b, wr, &tx, s.tk());
                        b.hline(
                            wr.left() + tw + 6.0 * k,
                            rect.right() - PAD * k,
                            rect.center().y,
                            b.px(),
                            s.t.grid_strong,
                        );
                    }
                    Row::Groove(gid) => {
                        if let Some(g) = lib.get(gid) {
                            let sel = selected.as_deref() == Some(gid.as_str());
                            let on = playing.as_deref() == Some(gid.as_str());
                            groove_row(b, s, *rect, g, sel, on, if on { phase } else { None });
                        }
                    }
                    Row::Unreadable(i) => {
                        if let Some(u) = app.grooves.unreadable.get(*i) {
                            unreadable_row(b, s, *rect, u);
                        }
                    }
                }
            }
        });
    });
    app.grooves.rects = drawn;
    if let Some(r) = clicked_row {
        match r {
            Row::Mine(_) => toggle(&mut app.grooves.open, "mine"),
            Row::Style(id, ..) => toggle(&mut app.grooves.open, &id),
            Row::Groove(id) => app.grooves.selected = Some(id),
            _ => {}
        }
    }
    if menu_for.is_some() {
        app.grooves.menu = menu_for;
    }
    let content = shown.content_size.y.max(1.0);
    let len = (shown.inner_rect.height() / content).min(1.0);
    app.grooves.lane = None;
    if len < 1.0 {
        app.grooves.lane = Some(lane);
        let mut start = shown.state.offset.y / content;
        if crate::kit::widgets::scrollbar(
            ui,
            lane,
            Id::new("cantus-grooves-scroll"),
            &mut start,
            len,
        )
        .dragged()
        {
            app.grooves.scroll_to = Some(start * content);
        }
    }
    super::grooves_save::row_menu(app, ui.ctx());
}

fn toggle(set: &mut std::collections::BTreeSet<String>, id: &str) {
    if !set.remove(id) {
        set.insert(id.to_string());
    }
}

/// A style's row: ▸ (▾ open), its name, its metre and count at the right.
fn style_row(b: &mut Brush, s: &Style, r: Rect, name: &str, meta: &str, open: bool) {
    let k = s.k;
    if open {
        b.rrect(
            r.shrink2(vec2(4.0 * k, 0.5 * k)),
            s.r(3.0),
            Fill::Solid(s.t.deck_title),
        );
    }
    let c = pos2(r.left() + 14.0 * k, r.center().y);
    let ink = if open { s.t.text } else { s.t.text_dim };
    let tri = if open {
        [
            pos2(c.x - 3.5 * k, c.y - 2.0 * k),
            pos2(c.x + 3.5 * k, c.y - 2.0 * k),
            pos2(c.x, c.y + 2.5 * k),
        ]
    } else {
        [
            pos2(c.x - 2.0 * k, c.y - 3.5 * k),
            pos2(c.x - 2.0 * k, c.y + 3.5 * k),
            pos2(c.x + 2.5 * k, c.y),
        ]
    };
    b.polygon(&tri, ink);
    let m = Text::new(meta, Role::Label, s.t.text_dim).align(Align2::RIGHT_CENTER);
    let mw = text::measure(b.ctx(), &m, s.tk()).x;
    let _ = text::paint(
        b,
        Rect::from_min_max(
            pos2(r.right() - PAD * k - mw - 1.0, r.top()),
            pos2(r.right() - PAD * k, r.bottom()),
        ),
        &m,
        s.tk(),
    );
    let n = Text::new(name, Role::Body, s.t.text)
        .align(Align2::LEFT_CENTER)
        .policy(Policy::Elide(Elide::End));
    let _ = text::paint(
        b,
        Rect::from_min_max(
            pos2(r.left() + 24.0 * k, r.top()),
            pos2(r.right() - PAD * k - mw - 8.0 * k, r.bottom()),
        ),
        &n,
        s.tk(),
    );
}

/// A saved file that does not read: its name, and why, in the warning's colour.
fn unreadable_row(b: &mut Brush, s: &Style, r: Rect, u: &crate::grooves::Unreadable) {
    let k = s.k;
    let left = r.left() + 36.0 * k;
    let right = r.right() - PAD * k;
    let c = pos2(r.left() + 20.0 * k, r.top() + 15.0 * k);
    b.circle_stroke(c, 8.0 * k, 1.2 * k, s.t.danger);
    let bang = Text::new("!", Role::Label, s.t.danger).align(Align2::CENTER_CENTER);
    let _ = text::paint(
        b,
        Rect::from_center_size(c, vec2(16.0 * k, 16.0 * k)),
        &bang,
        s.tk(),
    );
    let name = Text::new(&u.file, Role::Body, s.t.text_dim)
        .align(Align2::LEFT_CENTER)
        .policy(Policy::Elide(Elide::Middle));
    let top = Rect::from_min_max(
        pos2(left, r.top() + 4.0 * k),
        pos2(right, r.top() + 22.0 * k),
    );
    let _ = text::paint(b, top, &name, s.tk());
    let why = tf("grooves.unreadable", &[("reason", &u.reason)]);
    let why = Text::new(&why, Role::Label, s.t.danger)
        .align(Align2::LEFT_CENTER)
        .policy(Policy::Elide(Elide::End));
    let low = Rect::from_min_max(
        pos2(left, r.top() + 22.0 * k),
        pos2(right, r.bottom() - 3.0 * k),
    );
    let _ = text::paint(b, low, &why, s.tk());
}

/// A groove's row: the button, the name, its length, tempo range and intensity, the
/// thumbnail; chosen, its tags under them.
fn groove_row(
    b: &mut Brush,
    s: &Style,
    r: Rect,
    g: &DrumGroove,
    sel: bool,
    on: bool,
    phase: Option<f32>,
) {
    let k = s.k;
    if sel {
        let rr = r.shrink2(vec2(4.0 * k, 1.0 * k));
        b.rrect(rr, s.r(4.0), Fill::Solid(s.t.selection_tint));
        b.rrect_stroke(b.snap_rect(rr), s.r(4.0), b.px(), s.t.selection);
    }
    let c = pos2(r.left() + 20.0 * k, r.top() + 15.0 * k);
    if on {
        b.circle(c, 9.0 * k, Fill::Solid(s.t.selection));
        glyph::paint(
            b,
            Rect::from_center_size(c, vec2(8.0 * k, 8.0 * k)),
            Glyph::Stop,
            s.t.primary_ink,
        );
    } else {
        b.circle_stroke(c, 9.0 * k, b.px(), s.t.edge);
        glyph::paint(
            b,
            Rect::from_center_size(c + vec2(1.0 * k, 0.0), vec2(9.0 * k, 9.0 * k)),
            Glyph::Play,
            s.t.text_dim,
        );
    }
    let thumb_r = Rect::from_min_size(
        pos2(r.right() - 112.0 * k, r.top() + 6.0 * k),
        vec2(100.0 * k, 28.0 * k),
    );
    let words_r = Rect::from_min_max(
        pos2(r.left() + 36.0 * k, r.top() + 2.0 * k),
        pos2(thumb_r.left() - 6.0 * k, r.top() + 22.0 * k),
    );
    let name = crate::grooves::display_name(g);
    let n = Text::new(&name, Role::Body, s.t.text)
        .align(Align2::LEFT_CENTER)
        .policy(Policy::Elide(Elide::End));
    let _ = text::paint(b, words_r, &n, s.tk());
    let meta = format!(
        "{} · {}–{} BPM",
        length_words(g),
        g.meta.tempo.min,
        g.meta.tempo.max
    );
    let m = Text::new(&meta, Role::Label, s.t.text_dim)
        .align(Align2::LEFT_CENTER)
        .policy(Policy::Elide(Elide::End));
    let mr = Rect::from_min_max(
        pos2(words_r.left(), r.top() + 22.0 * k),
        pos2(words_r.right() - 26.0 * k, r.top() + 38.0 * k),
    );
    let mw = text::measure(b.ctx(), &m, s.tk()).x.min(mr.width());
    let _ = text::paint(b, mr, &m, s.tk());
    pips(
        b,
        s,
        pos2(mr.left() + mw + 7.0 * k, mr.center().y + 4.0 * k),
        g.meta.intensity,
    );
    thumbnail(b, s, thumb_r, g, sel, phase);
    if sel {
        let mut x = words_r.left();
        for tag in g.meta.tags.iter().take(4) {
            let key = format!("grooves.tag.{}", tag.replace(['-', '.'], "_"));
            let word = if crate::i18n::has(crate::i18n::Locale::En, &key) {
                t(&key)
            } else {
                tag.clone()
            };
            let tx = Text::new(&word, Role::Label, s.t.text_dim).align(Align2::CENTER_CENTER);
            let w = text::measure(b.ctx(), &tx, s.tk()).x + 12.0 * k;
            if x + w > r.right() - PAD * k {
                break;
            }
            let cr = Rect::from_min_size(pos2(x, r.top() + 41.0 * k), vec2(w, 16.0 * k));
            b.rrect(cr, cr.height() * 0.5, Fill::Solid(s.t.well));
            let _ = text::paint(b, cr, &tx, s.tk());
            x = cr.right() + 4.0 * k;
        }
    }
}

/// Five small rising bars, `n` of them lit.
fn pips(b: &mut Brush, s: &Style, base: Pos2, n: u8) {
    let k = s.k;
    for i in 0..5u8 {
        let h = (3.0 + i as f32 * 1.6) * k;
        let r = Rect::from_min_max(
            pos2(base.x + i as f32 * 4.5 * k, base.y - h),
            pos2(base.x + i as f32 * 4.5 * k + 3.0 * k, base.y),
        );
        b.rect(
            r,
            Fill::Solid(if i < n { s.t.selection } else { s.t.grid_bar }),
        );
    }
}

/// A groove's thumbnail: three lanes, a stroke a tick as tall and strong as it is loud, the
/// bars marked, and the preview's place.
pub fn thumbnail(
    b: &mut Brush,
    s: &Style,
    r: Rect,
    g: &DrumGroove,
    accent: bool,
    phase: Option<f32>,
) {
    let k = s.k;
    b.rrect(r, s.r(3.0), Fill::Solid(s.t.ink));
    let bars = (g.length.0 as f32 / g.bar().0.max(1) as f32).max(0.25);
    let span = g.length.0.max(1) as f32;
    let inner = r.shrink2(vec2(3.0 * k, 3.0 * k));
    let mut x = 1.0;
    while x < bars {
        let px = inner.left() + inner.width() * x / bars;
        b.vline(
            px,
            r.top() + 2.0 * k,
            r.bottom() - 2.0 * k,
            b.px(),
            s.t.grid_bar,
        );
        x += 1.0;
    }
    let lane_h = inner.height() / 3.0;
    let ink = if accent { s.t.selection } else { s.t.text_dim };
    for h in &g.hits {
        let lane = match h.role.piece() {
            RolePiece::HiHat | RolePiece::Crash | RolePiece::Ride | RolePiece::Percussion => 0.0,
            RolePiece::Snare | RolePiece::Tom => 1.0,
            RolePiece::Kick => 2.0,
        };
        let v = h.velocity as f32 / 127.0;
        let px = inner.left() + inner.width() * (h.at.0 as f32 / span).clamp(0.0, 1.0);
        let bottom = inner.top() + (lane + 1.0) * lane_h - 0.5 * k;
        let top = inner.top() + lane * lane_h + lane_h * (1.0 - v) * 0.7;
        b.segment(
            pos2(px, top),
            pos2(px, bottom),
            1.3 * k,
            with_alpha(ink, 0.35 + 0.65 * v),
            false,
        );
    }
    if let Some(p) = phase {
        let px = inner.left() + inner.width() * p;
        b.vline(
            px,
            r.top() + 1.0 * k,
            r.bottom() - 1.0 * k,
            1.2 * k,
            s.t.text,
        );
    }
}

/// While a groove is dragged: its chip at the pointer and, where it would land on the
/// arrangement, a ghost (dimmed where nothing would happen).
pub fn drag_feedback(
    ctx: &Context,
    _app: &CantusApp,
    g: &DrumGroove,
    at: Pos2,
    landing: Option<&Landing>,
) {
    let s = Style::current();
    let k = s.k;
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Tooltip,
        Id::new("cantus-grooves-drag"),
    ));
    let colour: Color32 = s.t.selection;
    with_brush(&painter, |b| {
        let ghost = match landing {
            Some(Landing::Track(_, _, r)) | Some(Landing::NewTrack(_, r)) => Some(*r),
            _ => None,
        };
        if let Some(gr) = ghost {
            b.rrect(gr, s.r(3.0), Fill::Solid(with_alpha(colour, 0.30)));
            b.rrect_stroke(gr, s.r(3.0), 1.5 * k, s.t.focus);
            thumbnail(
                b,
                &s,
                gr.shrink2(vec2(4.0 * k, (gr.height() * 0.2).min(8.0 * k))),
                g,
                true,
                None,
            );
        }
        let words = match landing {
            Some(Landing::NewTrack(..)) => tf(
                "grooves.drop_new",
                &[("name", &crate::grooves::display_name(g))],
            ),
            Some(Landing::Clip(..)) => tf(
                "grooves.drop_clip",
                &[("name", &crate::grooves::display_name(g))],
            ),
            _ => crate::grooves::display_name(g),
        };
        let label = Text::new(&words, Role::Body, s.t.text);
        let w = text::measure(b.ctx(), &label, s.tk()).x.min(260.0 * k) + 20.0 * k;
        let chip = Rect::from_min_size(at + vec2(12.0 * k, 10.0 * k), vec2(w, 22.0 * k));
        let a = if landing.is_some() { 1.0 } else { 0.6 };
        b.rrect(chip, s.r(4.0), Fill::Solid(with_alpha(s.t.menu, a)));
        b.rrect_stroke(chip, s.r(4.0), b.px(), with_alpha(colour, a));
        let tr = chip.shrink2(vec2(10.0 * k, 0.0));
        let _ = text::paint(
            b,
            tr,
            &label
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::End)),
            s.tk(),
        );
    });
}
