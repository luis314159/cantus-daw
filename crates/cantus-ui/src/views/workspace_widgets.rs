//! Small controls the workspace's own pages need, drawn with the kit's painters and its
//! lighting recipe: a push button, a glyph key, a colour swatch, a text field in a well,
//! a section band. Each writes its hint like a kit widget.

use crate::kit::color::{shade, with_alpha};
use crate::kit::glyph::{self, Glyph};
use crate::kit::hint::{self, Caps};
use crate::kit::light::{self, RaisedOpts};
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::{band, focus_ring, with_brush, Fill, State, Style, Tok};
use egui::{Align2, Color32, Rect, Response, Sense, Ui, Vec2};

/// The tokens a push button paints with.
pub const BUTTON_TOKENS: &[Tok] = &[Tok::PanelRaised, Tok::Text, Tok::TextDim, Tok::Focus];
/// The tokens a swatch paints with (beside the colour it shows).
pub const SWATCH_TOKENS: &[Tok] = &[Tok::Edge, Tok::Focus];

/// A push button of `width` points (0 = as wide as its label), 22 pt high.
pub fn button(ui: &mut Ui, label: Src<'_>, width: f32, enabled: bool) -> Response {
    let s = Style::current();
    let tk = s.tk();
    let h = s.d(22.0);
    let text = Text {
        src: label,
        role: Role::Control,
        caps: false,
        align: Align2::CENTER_CENTER,
        policy: Policy::Elide(Elide::End),
        color: s.t.text,
    };
    let w = if width > 0.0 {
        width * s.k
    } else {
        text::measure(ui.ctx(), &text, tk).x + 20.0 * s.k
    };
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), sense);
    // Its words on the help line (round 39, ADR 0109).
    let resp = super::hint::said_with(resp, || match label {
        Src::Key(k) => crate::i18n::t(k),
        Src::Str(s) => s.to_string(),
    });
    let st = State {
        disabled: !enabled,
        ..State::of(&resp, false)
    };
    if s.t.system.recessed() {
        // r39:el-controls — the kit's secondary button (`kit::dialog`).
        with_brush(ui.painter(), |b| {
            crate::kit::dialog::button(
                b,
                rect,
                &s,
                st,
                crate::kit::dialog::Kind::Secondary,
                label,
                None,
            )
        });
        return resp;
    }
    with_brush(ui.painter(), |b| {
        b.register(rect, "button", BUTTON_TOKENS, &[]);
        let base = if st.active {
            shade(s.t.panel_raised, -0.04)
        } else if st.hovered {
            shade(s.t.panel_raised, 0.04)
        } else {
            s.t.panel_raised
        };
        let r = s.s(s.t.radius);
        light::raised(
            b,
            rect,
            r,
            base,
            RaisedOpts {
                drop: !st.active,
                k: s.k,
                alpha: st.alpha(),
                depth: s.t.depth,
                ..Default::default()
            },
        );
        let ink = if enabled { s.t.text } else { s.t.text_dim };
        let _ = text::paint(
            b,
            rect.shrink2(Vec2::new(6.0 * s.k, 0.0)),
            &Text {
                color: ink.gamma_multiply(st.alpha()),
                ..text
            },
            tk,
        );
        if st.focused {
            focus_ring(b, rect, r, &s);
        }
    });
    resp
}

/// A square key showing a glyph; `lit` paints it in the highlight (FL's active key).
pub fn glyph_key(ui: &mut Ui, g: Glyph, lit: bool, size: f32, tip: &str) -> Response {
    let s = Style::current();
    let side = size * s.k;
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    let st = State::of(&resp, lit);
    if st.hovered {
        hint::set_text(ui.ctx(), tip, "", Caps::NONE);
    }
    with_brush(ui.painter(), |b| {
        crate::kit::cap::toolbar_key(
            b,
            rect,
            &s.scaled(side / 28.0),
            st,
            crate::kit::cap::KeyFace::Glyph(g),
        )
    });
    resp.on_hover_text(tip)
}

/// A colour swatch: the colour in a well, outlined; `changed` marks one the user set.
pub fn swatch(ui: &mut Ui, c: Color32, size: Vec2, changed: bool, tip: &str) -> Response {
    let s = Style::current();
    let (rect, resp) = ui.allocate_exact_size(size * s.k, Sense::click());
    let st = State::of(&resp, false);
    if st.hovered {
        hint::set_text(ui.ctx(), tip, "", Caps::NONE);
    }
    with_brush(ui.painter(), |b| {
        b.register(rect, "swatch", SWATCH_TOKENS, &[]);
        let r = b.snap_rect(rect);
        let rad = s.r(3.0);
        b.rrect(
            r,
            rad,
            Fill::Solid(shade(s.t.edge, if st.hovered { 0.1 } else { 0.0 })),
        );
        b.rrect(
            r.shrink(b.px()),
            (rad - b.px()).max(0.0),
            Fill::Solid(c.to_opaque()),
        );
        // The light falls on it like on everything else: a faint top edge.
        b.hline(
            r.left() + rad,
            r.right() - rad,
            r.top() + b.px() * 1.5,
            b.px(),
            with_alpha(shade(c.to_opaque(), 0.18), 0.8),
        );
        if changed {
            // A dot in the corner: this colour is the user's, not the theme's.
            b.circle(
                egui::pos2(r.right() - 4.0 * s.k, r.top() + 4.0 * s.k),
                2.2 * s.k,
                Fill::Solid(s.t.brand),
            );
        }
        if st.focused {
            focus_ring(b, r, rad, &s);
        }
    });
    resp.on_hover_text(tip)
}

/// A single-line text field: the kit's field (`kit::field`), standing — a click opens a
/// session (the words selected), Enter or a click elsewhere keeps it, Esc puts the words
/// back. `id` is the field's own, salted by what it edits (a row's channel): rows of one
/// kind each have theirs (final review: an id from the `Ui` was shared by sibling rows).
pub fn text_field(
    ui: &mut Ui,
    id: egui::Id,
    text: &mut String,
    hint_key: &str,
    width: f32,
) -> Response {
    let s = Style::current();
    let h = s.d(24.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width * s.k, h), Sense::hover());
    let hint_text = crate::i18n::t(hint_key);
    crate::kit::field::Field::new(id)
        .hint(&hint_text)
        .show(ui, rect, text)
        .resp
}

/// A section band across `ui`'s width: the kit's `SectionBand`.
pub fn band(ui: &mut Ui, title: Src<'_>) -> Rect {
    let s = Style::current();
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), s.d(band::BAND)),
        Sense::hover(),
    );
    with_brush(ui.painter(), |b| {
        if s.t.system.recessed() {
            // r39:el-topbar — `dir-a`'s dialogs: a section is its title, 11 SemiBold in
            // ink 3, in title case at the foot of its room; no bar behind it.
            // On a dialog's raised sheet too (`menu`, round 44's review: 3.59:1 there).
            let ink = crate::kit::color::ensure_contrast_all(
                s.t.placeholder,
                &[s.t.toolbar, s.t.panel, s.t.menu],
                4.5,
            );
            let t = match title {
                Src::Key(k) => Text::key(k, Role::Section, ink),
                Src::Str(w) => Text::new(w, Role::Section, ink),
            };
            let _ = text::paint(
                b,
                rect,
                &t.align(Align2::LEFT_BOTTOM)
                    .policy(Policy::Elide(Elide::End)),
                s.tk(),
            );
        } else {
            band::section(b, rect, &s, State::REST, title, None, false)
        }
    });
    rect
}

/// A label | value row's label: right-aligned in a column of `width` (ADR 0024 §7).
pub fn row_label(ui: &mut Ui, key: &str, width: f32, height: f32) {
    let s = Style::current();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width * s.k, height * s.k), Sense::hover());
    // r39:el-topbar — `dir-a`'s dialogs: labels 11 in ink 2. Round 44 (`polish`, the FL
    // comparison; the owner delegated it): at the right of their column, beside their
    // control as FL sets a form — at the left, "Output device" sat 125–140 px from its list.
    let (role, align) = if s.t.system.recessed() {
        (Role::Label, Align2::RIGHT_CENTER)
    } else {
        (Role::Body, Align2::RIGHT_CENTER)
    };
    // A little air before the control (the row's own gap is 4 pt).
    let rect = if s.t.system.recessed() {
        rect.with_max_x(rect.right() - s.s(6.0))
    } else {
        rect
    };
    with_brush(ui.painter(), |b| {
        let _ = text::paint(
            b,
            rect,
            &Text::key(key, role, s.t.text_dim)
                .align(align)
                .policy(Policy::Abbreviate),
            s.tk(),
        );
    });
}

/// A label left-aligned in a box of `width` × `height` points (beside a swatch).
pub fn row_label_left(ui: &mut Ui, key: &str, width: f32, height: f32) {
    let s = Style::current();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width * s.k, height * s.k), Sense::hover());
    with_brush(ui.painter(), |b| {
        let _ = text::paint(
            b,
            rect,
            &Text::key(key, Role::Body, s.t.text)
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::End)),
            s.tk(),
        );
    });
}

/// The logos on screen, per context: their texture and quad, kept while the choice, the
/// theme and the pixel size stay the same (the kit's `logo::paint` builds the SVG to key
/// its cache on every call, which the toolbar cannot afford every frame).
type Logos = std::sync::Arc<std::sync::Mutex<Vec<LogoQuad>>>;

struct LogoQuad {
    key: (crate::kit::logo::LogoChoice, u64, u32),
    rect: Rect,
    mesh: std::sync::Arc<egui::epaint::Mesh>,
}

/// Paint the logo `choice` in the square `rect` at its exact pixel size, from a cached
/// texture and quad: a steady frame allocates nothing.
pub fn paint_logo(
    painter: &egui::Painter,
    rect: Rect,
    choice: crate::kit::logo::LogoChoice,
    tokens: &crate::kit::Tokens,
) {
    use crate::kit::logo::{self, Tint};
    let ctx = painter.ctx();
    let ppp = ctx.pixels_per_point();
    let snap = |v: f32| (v * ppp).round() / ppp;
    let rect = Rect::from_min_max(
        egui::pos2(snap(rect.min.x), snap(rect.min.y)),
        egui::pos2(snap(rect.max.x), snap(rect.max.y)),
    );
    let px = (rect.width().min(rect.height()) * ppp).round().max(1.0) as u32;
    let theme = if choice.tint != Tint::Original {
        tokens.generation
    } else {
        0
    };
    let key = (choice, theme, px);
    let logos: Logos = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Logos>(egui::Id::new("cantus-logo-quads"))
            .clone()
    });
    let mesh = {
        let mut logos = logos.lock().unwrap_or_else(|e| e.into_inner());
        match logos.iter().find(|q| q.key == key && q.rect == rect) {
            Some(q) => Some(q.mesh.clone()),
            None => logo::texture_now(ctx, choice.logo(), choice.tint, tokens, px).map(|tex| {
                let side = px as f32 / ppp;
                let r = Rect::from_min_size(rect.min, Vec2::splat(side));
                let mut m = egui::epaint::Mesh::with_texture(tex);
                m.add_rect_with_uv(
                    r,
                    Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
                let mesh = std::sync::Arc::new(m);
                logos.retain(|q| q.rect != rect);
                if logos.len() > 16 {
                    logos.remove(0);
                }
                logos.push(LogoQuad {
                    key,
                    rect,
                    mesh: mesh.clone(),
                });
                mesh
            }),
        }
    };
    if let Some(m) = mesh {
        painter.add(egui::Shape::Mesh(m));
    }
}

/// A glyph painted in a square of `size` points, not a control.
pub fn paint_glyph(ui: &Ui, rect: Rect, g: Glyph, c: Color32) {
    with_brush(ui.painter(), |b| glyph::paint(b, rect, g, c));
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2, Event, Modifiers, PointerButton, Pos2};

    /// Final review, fields 3: two rows of one kind (an audio routing's outputs) each have
    /// a field of their own — typing into the second never writes the first.
    #[test]
    fn sibling_rows_each_have_a_field_of_their_own() {
        let ctx = egui::Context::default();
        crate::design::install_fonts(&ctx);
        crate::design::install_style(&ctx);
        let mut names = vec!["Out 1".to_string(), "Out 2".to_string()];
        let mut rects = vec![Rect::NOTHING; 2];
        let mut frame = 0u64;
        let mut run = |names: &mut Vec<String>, rects: &mut Vec<Rect>, events: Vec<Event>| {
            frame += 1;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0))),
                time: Some(frame as f64 / 60.0),
                events,
                ..Default::default()
            };
            ctx.run_ui(input, |ui| {
                for (c, name) in names.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        let id = egui::Id::new(("routing-name", false, c));
                        rects[c] = text_field(ui, id, name, "devices.routing.name_out", 200.0).rect;
                    });
                }
            })
            .textures_delta
            .clear();
        };
        run(&mut names, &mut rects, Vec::new());
        let at = rects[1].center();
        run(&mut names, &mut rects, vec![Event::PointerMoved(at)]);
        for pressed in [true, false] {
            run(
                &mut names,
                &mut rects,
                vec![Event::PointerButton {
                    pos: at,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
        run(&mut names, &mut rects, vec![Event::Text("Monitors".into())]);
        run(
            &mut names,
            &mut rects,
            vec![Event::PointerMoved(pos2(390.0, 290.0))],
        );
        assert_eq!(names, ["Out 1", "Monitors"], "each row its own field");
    }
}
