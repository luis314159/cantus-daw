//! `Segmented` — equal segments in a well, 1-px dividers, the selected one lit: filled,
//! its word in full-strength text, and a 2-pt underline in the section's hue. FL's
//! LIMIT | COMP, Play | Edit | Matrix, A | B.

use super::brush::{Brush, Fill};
use super::color::{shade, with_alpha};
use super::light;
use super::text::{self, Policy, Role, Src, Text};
use super::{focus_ring, State, Style, Tok};

/// The tokens a segmented control paints with in a dark theme, beside its section hue
/// (for inspect mode): the selected segment is a lighter well.
pub const DARK_TOKENS: &[Tok] = &[
    Tok::Well,
    Tok::Text,
    Tok::TextDim,
    Tok::Focus,
    Tok::InnerShadow,
    Tok::Lip,
    Tok::Bevel,
];
/// In a light theme: the selected segment is a raised light tile, its word in the ink
/// (r37:finish — judge 8: a knob-dark pill was a dark island on Paper).
pub const LIGHT_TOKENS: &[Tok] = &[
    Tok::Well,
    Tok::PanelRaised,
    Tok::Text,
    Tok::Label,
    Tok::Focus,
    Tok::InnerShadow,
    Tok::Lip,
    Tok::Bevel,
];
use egui::{Align2, Pos2, Rect};

/// The rect of segment `i` of `n` in `rect`.
pub fn segment(rect: Rect, n: usize, i: usize) -> Rect {
    let n = n.max(1) as f32;
    let w = rect.width() / n;
    Rect::from_min_max(
        Pos2::new(rect.left() + w * i as f32, rect.top()),
        Pos2::new(rect.left() + w * (i as f32 + 1.0), rect.bottom()),
    )
}

/// The segment under `x`, if any.
pub fn hit(rect: Rect, n: usize, x: f32) -> Option<usize> {
    if n == 0 || x < rect.left() || x >= rect.right() {
        return None;
    }
    Some((((x - rect.left()) / rect.width()) * n as f32) as usize).map(|i| i.min(n - 1))
}

/// Paint the control in `rect`: `labels[selected]` lit, `hovered` a step lighter.
pub fn paint(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    labels: &[Src<'_>],
    selected: usize,
    hovered: Option<usize>,
) {
    let n = labels.len();
    if n == 0 {
        return;
    }
    if s.t.system.recessed() && !matches!(s.skin.switch, super::skin::SwitchShape::Lamp) {
        paint_slate(b, rect, s, st, labels, selected, hovered);
        return;
    }
    let toks = match (
        matches!(s.skin.switch, super::skin::SwitchShape::Lamp),
        s.t.dark,
    ) {
        (true, true) => &[
            Tok::Well,
            Tok::Text,
            Tok::TextDim,
            Tok::Light,
            Tok::Focus,
            Tok::InnerShadow,
            Tok::Lip,
        ][..],
        (true, false) => &[
            Tok::Well,
            Tok::Text,
            Tok::Label,
            Tok::Light,
            Tok::Focus,
            Tok::InnerShadow,
            Tok::Lip,
        ][..],
        (false, true) => DARK_TOKENS,
        (false, false) => LIGHT_TOKENS,
    };
    b.register(rect, "segmented", toks, &[s.hue_tok]);
    let a = st.alpha();
    let f = |c: egui::Color32| c.gamma_multiply(a);
    let r = s.s(s.t.radius) + s.r(1.0);
    let rect = b.snap_rect(rect);
    let (sel_fill, base) = fills(s);
    let m = light::Material::of(&s.t);
    light::recess(b, rect, r, base, &m, a, s.k);
    let px = b.px();
    let inner = rect.shrink(px);
    let sel_text = super::color::ensure_contrast(s.t.text, sel_fill, 4.5);
    for (i, label) in labels.iter().enumerate() {
        let seg = b.snap_rect(segment(inner, n, i));
        let lamp = matches!(s.skin.switch, super::skin::SwitchShape::Lamp);
        if i == selected && lamp {
            // A unit whose switches are lamps (round 32, ADR 0074): the chosen segment
            // glows whole in its hue.
            b.rrect(
                seg,
                (r - px).max(0.0),
                Fill::V(f(shade(sel_fill, 0.06)), f(shade(sel_fill, -0.06))),
            );
            b.hline(
                seg.left() + r,
                seg.right() - r,
                seg.top() + px * 0.5,
                px,
                f(with_alpha(s.t.light, 0.35)),
            );
        } else if i == selected {
            // The chosen segment stands up in the well: a small object, its bevel lit.
            let lit = light::Raised::at(sel_fill, s.t.depth);
            b.rrect(seg, (r - px).max(0.0), Fill::V(f(lit.top), f(lit.bottom)));
            b.hline(
                seg.left() + r,
                seg.right() - r,
                seg.top() + px * 0.5,
                px,
                f(m.bevel),
            );
            // The underline, in the hue.
            let u = s.s(2.0);
            b.rect(
                b.snap_rect(Rect::from_min_max(
                    Pos2::new(seg.left() + s.s(3.0), seg.bottom() - u),
                    Pos2::new(seg.right() - s.s(3.0), seg.bottom()),
                )),
                Fill::Solid(f(s.hue)),
            );
        } else if hovered == Some(i) {
            b.rrect(
                seg,
                (r - px).max(0.0),
                Fill::Solid(f(shade(base, if s.t.dark { 0.04 } else { -0.03 }))),
            );
        }
        if i > 0 && i != selected && i != selected + 1 {
            b.vline(
                seg.left(),
                seg.top() + s.s(4.0),
                seg.bottom() - s.s(4.0),
                px,
                f(shade(base, -0.12)),
            );
        }
        // r45:polish — every word at 4.5:1 on what it lies on: a lamp's glow (opaque — its
        // translucent fill read 1.45:1 under its number, Lenis's band «1»), the recess's
        // base (Lenis's unchosen numbers 2.6–3.7:1; round 45's checker).
        let color = if i == selected && lamp {
            let g = super::color::opaque(sel_fill);
            super::color::ensure_contrast_all(
                super::color::on_fill(g),
                &[g, shade(g, 0.06), shade(g, -0.06)],
                4.5,
            )
        } else if i == selected {
            sel_text
        } else {
            rest_ink(s, base, hovered == Some(i))
        };
        let t = Text {
            src: *label,
            role: Role::Control,
            caps: false,
            align: Align2::CENTER_CENTER,
            policy: Policy::Abbreviate,
            color: f(color),
        };
        // r45:polish — over the hue's underline the word is centred on what lies above it, so
        // a descender never reaches the line (Exemplar's «Loop»: its «p» on a dark violet);
        // every segment of an underlined control alike, so its words keep one baseline.
        let word_box = if !lamp {
            Rect::from_min_max(seg.min, Pos2::new(seg.right(), seg.bottom() - s.s(4.0)))
        } else {
            seg
        };
        let _ = text::paint(b, word_box.shrink2(egui::vec2(s.s(4.0), 0.0)), &t, s.tk());
    }
    if st.focused {
        focus_ring(b, rect, r, s);
    }
}

/// The chosen segment's fill and the well's, as `paint` lays them (round 44, `polish`: a
/// choice must read in greyscale too, as FL lights a button whole — the chosen fill is held
/// [`ON_STEP`]:1 off the well in luminance, whatever the skin's hue; Vetus's chosen key sat
/// at 1.43:1 and Latitudo's pill at 1.86:1).
pub fn fills(s: &Style) -> (egui::Color32, egui::Color32) {
    use super::color::{ensure_contrast, opaque};
    let t = &s.t;
    let lamp = matches!(s.skin.switch, super::skin::SwitchShape::Lamp);
    // A light look has no lighter fill than its white tile: there the chosen segment is
    // said by its frame in the accent (Slate) or its underline in the hue, both kept.
    let step = |c: egui::Color32, on: egui::Color32| {
        if t.dark || lamp {
            ensure_contrast(opaque(c), opaque(on), ON_STEP)
        } else {
            c
        }
    };
    if t.system.recessed() && !lamp {
        let pill = if t.dark { t.menu } else { t.light };
        return (step(pill, t.well), opaque(t.well));
    }
    let base = if t.dark { t.well } else { shade(t.well, 0.06) };
    let chosen = if lamp {
        s.hue
    } else if t.dark {
        shade(base, 0.13)
    } else {
        t.panel_raised
    };
    (step(chosen, base), base)
}

/// How far a chosen segment or a lit key stands from its unchosen neighbours in luminance:
/// FL's ON button reads in greyscale; 2:1 is the step two greys need to read as two states.
pub const ON_STEP: f32 = 2.0;

/// The width one segment needs for the widest of `labels` (at this style's scale): the word
/// in the role the segments set it in, the 4-pt inset each side and 6 pt of air each side.
pub fn label_need(ctx: &egui::Context, labels: &[Src<'_>], s: &Style) -> f32 {
    labels
        .iter()
        .map(|l| {
            let t = Text::new("", Role::Control, s.t.text);
            let t = Text { src: *l, ..t };
            text::measure(ctx, &t, s.tk()).x
        })
        .fold(0.0f32, f32::max)
        + s.s(20.0)
}

/// The tokens a Slate segmented control paints with (for inspect mode).
pub const SLATE_TOKENS: &[Tok] = &[
    Tok::Well,
    Tok::InnerShadow,
    Tok::Lip,
    Tok::Menu,
    Tok::Text,
    Tok::TextDim,
    Tok::Placeholder,
    Tok::Focus,
];

/// A segmented control in a recessed family (round 39, `des-controls`' switches sheet): a
/// well; the chosen segment lifts, inset 2 pt — Night a raised pill with a lit top, Paper a
/// white one framed in the well's edge — its word Medium in ink 1; under the hand a step
/// lifted and ink 2; the others ink 3; 1-px dividers only between unchosen neighbours.
/// Never coloured: a choice among equals stays neutral.
fn paint_slate(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    labels: &[Src<'_>],
    selected: usize,
    hovered: Option<usize>,
) {
    b.register(rect, "segmented", SLATE_TOKENS, &[]);
    let n = labels.len();
    let a = st.alpha();
    let f = |c: egui::Color32| c.gamma_multiply(a);
    let t = &s.t;
    let r = s.s(t.radius);
    let rect = b.snap_rect(rect);
    super::cap::well_body(b, rect, r, s, t.well, a);
    let px = b.px();
    let inner = rect.shrink(px);
    let inset = s.s(2.0);
    let edge = super::color::opaque(t.inner_shadow);
    let (chosen, _) = fills(s);
    for (i, label) in labels.iter().enumerate() {
        let seg = b.snap_rect(segment(inner, n, i));
        let pill = seg.shrink(inset - px);
        if i == selected {
            if t.dark {
                b.rrect(pill, (r - inset).max(px), Fill::Solid(f(chosen)));
                b.hline(
                    pill.left() + s.s(2.0),
                    pill.right() - s.s(2.0),
                    pill.top() + px * 0.5,
                    px,
                    f(super::color::mix(chosen, t.text, 0.16)),
                );
            } else {
                // Round 43 (two reviews: on Paper the white pill read quieter than the
                // tinted words beside it): the chosen pill framed in the accent.
                let frame = super::color::mix(edge, t.focus, 0.65);
                b.rrect(pill, (r - inset).max(px), Fill::Solid(f(frame)));
                b.rrect(
                    pill.shrink(px),
                    (r - inset - px).max(px),
                    Fill::Solid(f(chosen)),
                );
            }
        } else if hovered == Some(i) && !st.disabled {
            b.rrect(
                pill,
                (r - inset).max(px),
                Fill::Solid(f(super::cap::well_fill(
                    s,
                    State {
                        hovered: true,
                        ..State::REST
                    },
                ))),
            );
        }
        if i > 0 && i != selected && i != selected + 1 {
            b.vline(
                seg.left(),
                seg.top() + s.s(5.0),
                seg.bottom() - s.s(5.0),
                px,
                f(super::color::mix(t.well, t.placeholder, 0.35)),
            );
        }
        // One weight for every segment, so a word that fits chosen fits unchosen (the
        // segments' widths are laid out for it); the choice is said by the pill and the ink.
        let role = Role::Control;
        let color = if st.disabled {
            t.disabled
        } else if i == selected {
            super::color::ensure_contrast(t.text, chosen, 4.5)
        } else if hovered == Some(i) {
            t.text_dim
        } else if t.dark {
            // r45:polish — a choice is read: 4.5:1 on the well (the placeholder ink is
            // faint on purpose; round 45's checker read unchosen segments at 3.7:1).
            super::color::ensure_contrast(t.placeholder, t.well, 4.5)
        } else {
            // The unchosen words neutral on Paper: a tinted ink read as the chosen one.
            let mut h = super::color::Hsl::of(super::color::opaque(t.placeholder));
            h.s *= 0.35;
            super::color::ensure_contrast(h.rgb(), t.well, 4.5)
        };
        let tt = Text {
            src: *label,
            role,
            caps: false,
            align: Align2::CENTER_CENTER,
            policy: Policy::Abbreviate,
            color: f(color),
        };
        let _ = text::paint(b, seg.shrink2(egui::vec2(s.s(4.0), 0.0)), &tt, s.tk());
    }
    if st.focused {
        focus_ring(b, rect, r, s);
    }
}

/// r45:polish — an unchosen segment's word, held on the recess as painted, not its flat base:
/// its gradient runs a shade either side and its inner shadow darkens the top (Paper at
/// 100 %: the unchosen words read 4.27–4.41:1; roll's finding). The chosen word keeps the
/// full-strength text on its raised cap; the unchosen the dim (dark) or label (light) ink.
fn rest_ink(s: &Style, base: egui::Color32, hovered: bool) -> egui::Color32 {
    let o = super::color::opaque(base);
    let well = rest_planes(o);
    let ink = if hovered {
        s.t.text
    } else if s.t.dark {
        s.t.text_dim
    } else {
        s.t.label
    };
    super::color::ensure_contrast_all(ink, &well, 4.6)
}

/// What an unchosen word lies on: the recess's base and its gradient's two ends.
fn rest_planes(o: egui::Color32) -> [egui::Color32; 3] {
    [o, shade(o, -0.05), shade(o, 0.03)]
}

#[cfg(test)]
mod on_step_tests {
    use super::*;
    use crate::kit::color::{contrast, opaque};
    use crate::kit::skin::{self, Skin, Unit};

    /// Every unit's face and colourway in every shipped theme, as an editor wears it.
    fn styles() -> Vec<(String, Style)> {
        let mut sheets: Vec<&'static Skin> = vec![&skin::PLAIN];
        for u in Unit::all() {
            sheets.push(skin::of(u));
            sheets.extend(skin::colourways(u).iter().map(|c| c.sheet));
        }
        let mut out = Vec::new();
        for (key, make) in crate::theme::PRESETS {
            for sheet in &sheets {
                let s = Style::new(make().kit_tokens()).skinned(sheet);
                out.push((format!("{} in {key}", sheet.key), s));
            }
        }
        out
    }

    /// r45:polish — an unchosen word at 4.5:1 on its recess as painted, in every unit's
    /// face and colourway of every shipped theme (roll's finding in Paper at 100 %), resting
    /// and hovered; the chosen word stays apart from it.
    #[test]
    fn an_unchosen_word_holds_on_the_recess_in_every_theme() {
        let mut bad = Vec::new();
        for (name, s) in styles() {
            let (_, base) = fills(&s);
            let planes = rest_planes(opaque(base));
            for hovered in [false, true] {
                let ink = rest_ink(&s, base, hovered);
                let worst = planes
                    .iter()
                    .map(|p| contrast(ink, *p))
                    .fold(f32::MAX, f32::min);
                if worst < 4.5 {
                    bad.push(format!("{name} hovered={hovered}: {worst:.2}"));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn a_chosen_segment_reads_in_greyscale_in_every_dark_look() {
        let mut bad = Vec::new();
        for (tag, s) in styles() {
            let (chosen, well) = fills(&s);
            let lamp = matches!(s.skin.switch, skin::SwitchShape::Lamp);
            if s.t.dark || lamp {
                let got = contrast(opaque(chosen), opaque(well));
                if got + 1e-3 < ON_STEP {
                    bad.push(format!("{tag}: chosen segment at {got:.2}"));
                }
            }
            let ink = crate::kit::color::ensure_contrast(s.t.text, chosen, 4.5);
            let got = contrast(ink, opaque(chosen));
            if !lamp && got + 1e-3 < 4.5 {
                bad.push(format!("{tag}: its word at {got:.2}"));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn a_lit_key_reads_in_greyscale_in_every_dark_look() {
        let mut bad = Vec::new();
        for (tag, s) in styles() {
            let (lit, unlit) = crate::views::fx::controls::key_fills(&s);
            if s.t.dark {
                let got = contrast(opaque(lit), opaque(unlit));
                if got + 1e-3 < ON_STEP {
                    bad.push(format!("{tag}: lit key at {got:.2}"));
                }
            }
            for (what, fill, word) in [("lit", lit, s.t.text), ("unlit", unlit, s.t.label)] {
                let ink = crate::kit::color::ensure_contrast(word, fill, 4.5);
                let got = contrast(ink, opaque(fill));
                if got + 1e-3 < 4.5 {
                    bad.push(format!("{tag}: the {what} key's word at {got:.2}"));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
