//! Round 25's parts of the appearance page (ADR 0046): each theme's **preview swatch**, and
//! the **taskbar icon's colour** — the mark as designed, the theme's accent, eight shipped
//! colours or one of the user's — applied to the window and the taskbar at once.

use super::appearance::change;
use super::workspace_widgets as w;
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::appearance::{self as appearance, IconColour, IconPreset};
use crate::kit::mark::MarkColours;
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::{with_brush, Brush, Fill, Style, Tokens};
use egui::{Align2, Context, Id, Order, Pos2, Rect, Sense, TextureHandle, Ui, Vec2};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// The tokens a base theme (`preset:<id>` or `user:<name>`) resolves to, for its preview.
/// Presets are worked out once per page; the user's own themes every time (they change).
pub fn preview_tokens(app: &mut CantusApp, base: &str) -> Tokens {
    if base.starts_with("preset:") {
        if let Some((_, t)) = app.appearance_page.previews.iter().find(|(b, _)| b == base) {
            return *t;
        }
    }
    let t = app
        .appearance
        .base_theme(base, appearance::Mode::Dark)
        .kit_tokens();
    if base.starts_with("preset:") {
        app.appearance_page.previews.push((base.to_string(), t));
    }
    t
}

/// A theme in miniature, painted with its own tokens: the toolbar with a lit key, the
/// browser beside the arrangement's rows, a selected clip, the playhead, and a meter.
pub fn paint_preview(b: &mut Brush, rect: Rect, t: &Tokens, k: f32) {
    let r = b.snap_rect(rect);
    let rad = 4.0 * k;
    b.rrect(r, rad, Fill::Solid(t.ink));
    let inner = r.shrink(1.0);
    // The toolbar, its lit key and a line of text.
    let bar = Rect::from_min_max(
        inner.min,
        Pos2::new(inner.right(), inner.top() + inner.height() * 0.24),
    );
    b.rect(bar, Fill::Solid(t.top_bar_face()));
    let key = Rect::from_center_size(
        Pos2::new(bar.left() + bar.height() * 0.8, bar.center().y),
        Vec2::splat(bar.height() * 0.62),
    );
    b.rrect(key, 1.5 * k, Fill::Solid(t.highlight));
    b.hline(
        key.right() + 3.0 * k,
        key.right() + bar.width() * 0.32,
        bar.center().y,
        (bar.height() * 0.22).max(1.0),
        t.text,
    );
    // The browser (a panel with two lines of text) and the rows beside it.
    let body_top = bar.bottom();
    let side = Rect::from_min_max(
        Pos2::new(inner.left(), body_top),
        Pos2::new(inner.left() + inner.width() * 0.28, inner.bottom()),
    );
    b.rect(side, Fill::Solid(t.panel));
    let lh = (side.height() * 0.09).max(1.0);
    for (i, f) in [0.62, 0.45, 0.55].iter().enumerate() {
        let y = side.top() + side.height() * (0.22 + 0.24 * i as f32);
        let c = if i == 0 { t.text } else { t.text_dim };
        b.hline(
            side.left() + 3.0 * k,
            side.left() + side.width() * f,
            y,
            lh,
            c,
        );
    }
    let rows = Rect::from_min_max(
        Pos2::new(side.right(), body_top),
        Pos2::new(inner.right() - inner.width() * 0.1, inner.bottom()),
    );
    let n = 4;
    for i in 0..n {
        let h = rows.height() / n as f32;
        let row = Rect::from_min_size(
            Pos2::new(rows.left(), rows.top() + h * i as f32),
            Vec2::new(rows.width(), h),
        );
        b.rect(
            row,
            Fill::Solid(if i % 2 == 0 { t.row_white } else { t.row_black }),
        );
    }
    // A clip in the selection's colour and one in a section hue.
    let h = rows.height() / n as f32;
    let clip = Rect::from_min_size(
        Pos2::new(rows.left() + rows.width() * 0.12, rows.top() + h * 1.15),
        Vec2::new(rows.width() * 0.42, h * 0.7),
    );
    b.rrect(clip, 1.0 * k, Fill::Solid(t.selection));
    let clip2 = Rect::from_min_size(
        Pos2::new(rows.left() + rows.width() * 0.4, rows.top() + h * 2.15),
        Vec2::new(rows.width() * 0.45, h * 0.7),
    );
    b.rrect(clip2, 1.0 * k, Fill::Solid(t.hue_source));
    // The playhead.
    b.vline(
        rows.left() + rows.width() * 0.66,
        rows.top(),
        rows.bottom(),
        (1.2 * k).max(1.0),
        t.playhead,
    );
    // A meter: its well, then low and high.
    let m = Rect::from_min_max(Pos2::new(rows.right(), body_top), inner.max);
    b.rect(m, Fill::Solid(t.meter_well));
    let mw = m.width() * 0.5;
    let mx = m.center().x - mw * 0.5;
    let low = Rect::from_min_max(
        Pos2::new(mx, m.top() + m.height() * 0.45),
        Pos2::new(mx + mw, m.bottom() - 2.0 * k),
    );
    b.rect(low, Fill::Solid(t.meter_low));
    let high = Rect::from_min_max(
        Pos2::new(mx, m.top() + m.height() * 0.28),
        Pos2::new(mx + mw, low.top()),
    );
    b.rect(high, Fill::Solid(t.meter_high));
    b.rrect_stroke(r, rad, 1.0, t.edge);
}

/// r51:panels — the window in miniature, painted with the tokens `t` (board 8's «Así se
/// ve»): the top bar, the browser and the inspector, six tracks' heads and clips in the
/// sections' hues, the mixer's strips tinted 10 % with their meters. A knob turned on the
/// page shows here at once.
pub fn paint_window(b: &mut Brush, rect: Rect, t: &Tokens, k: f32) {
    use crate::kit::color::{mix, with_alpha};
    let r = b.snap_rect(rect);
    let rad = 6.0 * k;
    b.rrect(r, rad, Fill::Solid(t.ink));
    let (x, y, w, h) = (r.left(), r.top(), r.width(), r.height());
    let u = h / 240.0;
    let top = Rect::from_min_size(r.min, Vec2::new(w, 12.0 * u));
    b.rrect(top, rad, Fill::Solid(t.top_bar_face()));
    b.rect(
        Rect::from_min_max(Pos2::new(x, top.center().y), top.right_bottom()),
        Fill::Solid(t.top_bar_face()),
    );
    let play = Rect::from_min_size(Pos2::new(x + w * 0.42, y + 3.0 * u), Vec2::splat(6.0 * u));
    b.rrect(play, 1.0 * u, Fill::Solid(t.meter_low));
    let side = w * 0.16;
    b.rect(
        Rect::from_min_size(
            Pos2::new(x + 1.0, top.bottom()),
            Vec2::new(side, h - 13.0 * u),
        ),
        Fill::Solid(t.panel_raised),
    );
    b.rect(
        Rect::from_min_size(
            Pos2::new(x + w - side - 1.0, top.bottom()),
            Vec2::new(side, h - 13.0 * u),
        ),
        Fill::Solid(t.panel_raised),
    );
    let ax = x + side + 2.0;
    let aw = w * 0.68 - 4.0;
    let hues = [
        t.hue_dynamics,
        t.hue_dynamics,
        t.hue_source,
        t.hue_tone,
        t.hue_mod,
        t.hue_space,
    ];
    let tint = |hue| mix(t.strip, hue, 0.10);
    for (i, hue) in hues.iter().enumerate() {
        let ry = y + 18.0 * u + i as f32 * 12.0 * u;
        b.rrect(
            Rect::from_min_size(Pos2::new(ax, ry), Vec2::new(30.0 * u, 10.0 * u)),
            1.0,
            Fill::Solid(tint(*hue)),
        );
        let off = (i % 3) as f32 * 20.0 * u;
        b.rrect(
            Rect::from_min_size(
                Pos2::new(ax + 34.0 * u + off, ry + 1.0 * u),
                Vec2::new((aw - 60.0 * u - off).max(4.0), 8.0 * u),
            ),
            1.0,
            Fill::Solid(with_alpha(*hue, 0.6)),
        );
    }
    let my = y + (18.0 + 6.0 * 12.0 + 6.0) * u;
    let sw = aw / 14.0;
    for i in 0..14 {
        let hue = hues[i % 6];
        let sx = ax + i as f32 * sw;
        b.rrect(
            Rect::from_min_max(Pos2::new(sx, my), Pos2::new(sx + sw - 1.0, y + h - 4.0 * u)),
            1.0,
            Fill::Solid(tint(hue)),
        );
        let mt = my + (20.0 + (i % 4) as f32 * 6.0) * u;
        b.rect(
            Rect::from_min_max(
                Pos2::new(sx + sw * 0.5, mt),
                Pos2::new(sx + sw * 0.5 + (2.0 * u).max(1.0), y + h - 8.0 * u),
            ),
            Fill::Solid(t.meter_low),
        );
    }
    b.rrect_stroke(r, rad, 1.0, t.edge);
}

/// The shipped colours of the icon as square chips, each the mark in its colour on the
/// taskbar it suits (round 25's chips; since round 51 inside *Other…*'s popup).
fn preset_chips(app: &mut CantusApp, ui: &mut Ui) {
    let s = Style::current();
    let k = s.k;
    let tokens = crate::kit::tokens::current();
    let current = app.appearance.icon;
    let side = 34.0 * k;
    let backs = appearance::taskbar_previews();
    let light = app.taskbar.light();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(4.0 * k);
        for p in IconPreset::ALL {
            let choice = IconColour::Preset(p);
            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(side + 6.0 * k), Sense::click());
            let on = choice == current;
            // A dark taskbar behind the light colours, a light one behind Graphite.
            let back = if p == IconPreset::Graphite {
                backs[1]
            } else {
                backs[0]
            };
            let mark = choice.mark_on(&tokens, light);
            let tex = mark_texture(
                ui.ctx(),
                &mark,
                (side * 0.7 * ui.ctx().pixels_per_point()).round() as u32,
            );
            with_brush(ui.painter(), |b| {
                let chip = rect.shrink(3.0 * k);
                b.rrect(chip, s.r(6.0), Fill::Solid(back));
                if on || resp.hovered() {
                    b.rrect_stroke(
                        rect.shrink(1.0),
                        s.r(7.0),
                        if on { 2.0 * k } else { 1.0 },
                        if on { s.t.selection } else { s.t.text_dim },
                    );
                }
                if let Some(tex) = &tex {
                    let px = tex.size()[0] as f32 / b.ppp();
                    let at = b.snap_rect(Rect::from_center_size(chip.center(), Vec2::splat(px)));
                    b.foreign(tex.id(), Rect::from_min_size(at.min, Vec2::splat(px)));
                }
            });
            let resp = resp.on_hover_text(t(p.name_key()));
            if resp.clicked() {
                change(app, |a| a.icon = choice);
            }
        }
    });
}

/// The fader cap every fader wears (round 37, the owner's choice): Classic or Metal, live.
/// // r37:finish
pub fn fader_section(app: &mut CantusApp, ui: &mut Ui) {
    use crate::kit::fader::FaderCap;
    let s = Style::current();
    w::band(ui, Src::Key("look.fader"));
    let mut sel = FaderCap::ALL
        .iter()
        .position(|c| *c == app.appearance.fader)
        .unwrap_or(0);
    let labels: Vec<Src<'_>> = FaderCap::ALL
        .iter()
        .map(|c| Src::Key(c.name_key()))
        .collect();
    let tip = t("look.fader.tip");
    if crate::kit::widgets::segmented(ui, &mut sel, &labels, &tip, 480.0).changed() {
        let c = FaderCap::ALL[sel];
        change(app, |a| a.fader = c);
    }
    caption(ui, &t("look.fader.note"), s.t.text_dim);
    // The mixer's knobs (round 43).
    use crate::kit::knob_slate::DeskKnob;
    w::band(ui, Src::Key("look.knob"));
    let mut sel = DeskKnob::ALL
        .iter()
        .position(|c| *c == app.appearance.knob)
        .unwrap_or(0);
    let labels: Vec<Src<'_>> = DeskKnob::ALL
        .iter()
        .map(|c| Src::Key(c.name_key()))
        .collect();
    let tip = t("look.knob.tip");
    if crate::kit::widgets::segmented(ui, &mut sel, &labels, &tip, 480.0).changed() {
        let c = DeskKnob::ALL[sel];
        change(app, |a| a.knob = c);
    }
    caption(ui, &t("look.knob.note"), s.t.text_dim);
}

fn caption(ui: &mut Ui, s: &str, color: egui::Color32) {
    let st = Style::current();
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0 * st.k), Sense::hover());
    with_brush(ui.painter(), |b| {
        let _ = text::paint(
            b,
            rect,
            &Text::new(s, Role::Label, color)
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::End)),
            st.tk(),
        );
    });
}

/// The colour picker for the user's own icon colour.
pub fn popups(app: &mut CantusApp, ctx: &Context) {
    let Some(at) = app.appearance_page.icon_picker else {
        return;
    };
    let s = Style::current();
    let mut c = match app.appearance.icon {
        IconColour::Custom(c) => appearance::rgb(c),
        _ => crate::kit::tokens::current().brand,
    };
    let mut close = false;
    let area = egui::Area::new(Id::new("cantus-icon-picker"))
        .order(Order::Foreground)
        .fixed_pos(at + Vec2::new(8.0, 0.0))
        .constrain(true)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(s.t.menu)
                .corner_radius(s.r(6.0))
                .inner_margin(10.0 * s.k)
                .show(ui, |ui| {
                    ui.set_max_width(320.0 * s.k);
                    caption(ui, &t("logo_own.icon.shipped"), s.t.menu_text);
                    preset_chips(app, ui);
                    caption(ui, &t("look.icon.pick"), s.t.menu_text);
                    if egui::widgets::color_picker::color_picker_color32(
                        ui,
                        &mut c,
                        egui::widgets::color_picker::Alpha::Opaque,
                    ) {
                        let [r, g, b, _] = c.to_array();
                        change(app, |a| a.icon = IconColour::Custom([r, g, b]));
                    }
                    if w::button(ui, Src::Key("workspace.close"), 0.0, true).clicked() {
                        close = true;
                    }
                });
        });
    let outside = ctx.input(|i| i.pointer.any_pressed())
        && !ctx
            .pointer_interact_pos()
            .is_some_and(|p| area.response.rect.contains(p));
    if close || outside || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.appearance_page.icon_picker = None;
    }
}

type MarkTextures = Arc<Mutex<HashMap<(MarkColours, u32), TextureHandle>>>;

/// The mark in `c` at `px` pixels, as a texture (rendered once per colour and size).
fn mark_texture(ctx: &Context, c: &MarkColours, px: u32) -> Option<TextureHandle> {
    let px = px.clamp(8, 256);
    let store: MarkTextures = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<MarkTextures>(Id::new("cantus-mark-textures"))
            .clone()
    });
    let mut map = store.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(t) = map.get(&(*c, px)) {
        return Some(t.clone());
    }
    let pix = crate::window_icon::render(c, px)?;
    let img = egui::ColorImage::from_rgba_premultiplied([px as usize, px as usize], pix.data());
    let tex = ctx.load_texture(
        format!("cantus-mark-{px}-{:?}", c),
        img,
        egui::TextureOptions::LINEAR,
    );
    if map.len() > 64 {
        map.clear();
    }
    map.insert((*c, px), tex.clone());
    Some(tex)
}
