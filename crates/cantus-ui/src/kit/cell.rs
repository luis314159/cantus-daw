//! `Cell` — FL LuxeVerb's control cell: **the value pill on top, the control, the label
//! below**, one object. The pill takes drag, wheel and typing like the control; while
//! the control is dragged the pill lights in the section's hue. This is the cure for
//! loose words: a value, its control and its name cannot drift apart.

use super::brush::{Brush, Fill};
use super::color::{mix, shade};
use super::fader::{self, FaderLook};
use super::knob::{self, KnobLook, KnobSize};
use super::text::{self, Policy, Role, Src, Text};
use super::{State, Style, Tok};

/// The tokens a cell paints with (for inspect mode); its control registers itself.
pub const TOKENS: &[Tok] = &[
    Tok::Deck,
    Tok::ValuePill,
    Tok::ValuePillText,
    Tok::Label,
    Tok::Focus,
];
use egui::{Align2, Pos2, Rect, Vec2};

/// The control inside a cell.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Control<'a> {
    Knob(KnobLook<'a>),
    /// A vertical fader this tall (points at 100 %) — LuxeVerb's DRY and WET.
    Fader(FaderLook<'a>, f32),
}

/// What a cell shows.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CellLook<'a> {
    pub control: Control<'a>,
    /// The formatted value, shown in the pill.
    pub value: &'a str,
    /// The label; give an i18n key so `Abbreviate` can find its `.short` form.
    pub label: Src<'a>,
}

/// Where a cell's parts are.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CellRects {
    pub pill: Rect,
    pub control: Rect,
    pub label: Rect,
}

fn pill_h(size: KnobSize) -> f32 {
    match size {
        KnobSize::XL => 22.0,
        KnobSize::S | KnobSize::Mini => 14.0,
        _ => 16.0,
    }
}

/// The size of a cell around a knob of `size`, at 100 % (`plugin-instrument-uis.md`
/// §7.7: S 48, M 64, L 80, XL 112 wide).
pub fn size(size: KnobSize) -> Vec2 {
    let w = match size {
        KnobSize::Mini => 40.0,
        KnobSize::S => 48.0,
        KnobSize::M => 64.0,
        KnobSize::Ml => 72.0, // r45:looks
        KnobSize::L => 80.0,
        KnobSize::XL => 112.0,
    };
    let h = 6.0 + pill_h(size) + 4.0 + size.diameter() + 4.0 + 14.0 + 6.0;
    Vec2::new(w, h)
}

/// The size of a cell around a fader of `height` points.
pub fn fader_size(height: f32) -> Vec2 {
    Vec2::new(64.0, 6.0 + 16.0 + 4.0 + height + 4.0 + 14.0 + 6.0)
}

pub fn rects(rect: Rect, s: &Style, look: &CellLook<'_>) -> CellRects {
    let (ph, ch) = match look.control {
        Control::Knob(k) => (pill_h(k.size), k.size.diameter()),
        Control::Fader(_, h) => (16.0, h),
    };
    let pad = s.s(6.0);
    let pill_w = (rect.width() - s.s(4.0)).min(s.s(if ph > 20.0 { 96.0 } else { 72.0 }));
    // A cell given more height than it was designed for (`controls::RowOf`: a row with a
    // larger knob in it, round 44) keeps its name on the row's top line and its value on
    // the row's bottom line, the control centred between: names and values of a row share
    // their lines whatever each knob's size, as FL's rows do.
    let designed = s.s(6.0 + ph + 4.0 + ch + 4.0 + 14.0 + 6.0);
    let tall = rect.height() > designed + s.s(1.0);
    let band = if tall { ph.max(16.0) } else { ph };
    let pill = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.top() + pad + s.s(band) * 0.5),
        Vec2::new(pill_w, s.s(ph)),
    );
    let label_top = if tall {
        rect.bottom() - pad - s.s(14.0)
    } else {
        pill.bottom() + s.s(4.0) + s.s(ch) + s.s(4.0)
    };
    let control_y = if tall {
        (rect.top() + pad + s.s(band) + label_top) * 0.5
    } else {
        pill.bottom() + s.s(4.0) + s.s(ch) * 0.5
    };
    let control = Rect::from_center_size(
        Pos2::new(rect.center().x, control_y),
        Vec2::new(rect.width() - 2.0 * pad, s.s(ch)),
    );
    let label = Rect::from_min_max(
        Pos2::new(rect.left() + s.s(3.0), label_top),
        Pos2::new(rect.right() - s.s(3.0), label_top + s.s(14.0)),
    );
    CellRects {
        pill,
        control,
        label,
    }
}

/// The value as painted in `room`: whole where it fits; a number too wide with its unit
/// gives the unit up rather than its digits (round 44: every value got its unit, and in a
/// narrow window "−34.0 dB" was cut to "−34.0…" — the label and the hint say the unit).
fn fitting<'a>(ctx: &egui::Context, s: &Style, value: &'a str, role: Role, room: f32) -> &'a str {
    let whole = Text::new(value, role, s.t.text);
    if text::measure_face(ctx, &whole, s.tk(), s.skin.lettering.value()).x <= room {
        return value;
    }
    let numeric = |n: &str| {
        n.chars().any(|c| c.is_ascii_digit())
            && n.chars()
                .all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '+' | '-' | '\u{2212}'))
    };
    match value.split_once(' ') {
        Some((num, unit)) if !unit.is_empty() && numeric(num) => num,
        _ => value,
    }
}

/// Paint a cell in `rect` (of [`size`]).
pub fn paint(b: &mut Brush, rect: Rect, s: &Style, st: State, look: &CellLook<'_>) -> CellRects {
    if s.t.system.recessed() {
        return paint_slate(b, rect, s, st, look);
    }
    b.register(rect, "cell", TOKENS, &[s.hue_tok]);
    let a = st.alpha();
    let f = |c: egui::Color32| c.gamma_multiply(a);
    let dark = s.t.dark;
    let mut bg = shade(s.t.deck, if dark { -0.035 } else { -0.03 });
    if st.hovered && !st.disabled {
        bg = shade(bg, if dark { 0.015 } else { -0.01 });
    }
    let rect = b.snap_rect(rect);
    b.rrect(rect, s.r(6.0), Fill::Solid(f(bg)));
    let r = rects(rect, s, look);

    // The pill: pale, dark text; lit in the hue while the control is dragged.
    let pill_fill = if st.active {
        mix(s.t.value_pill, s.hue, 0.45)
    } else {
        s.t.value_pill
    };
    // r45:polish — on the pill as lit (its ramp a shade each way), not its flat colour: a
    // face's pale pill read 4.0–4.1:1 at its foot in Paper (round 45's checker: Unda,
    // Multiplex, Vibrans).
    let pill_text = super::color::ensure_contrast_all(
        s.t.value_pill_text,
        &[
            pill_fill,
            shade(pill_fill, 0.03 * s.t.depth.max(1.0)),
            shade(pill_fill, -0.03 * s.t.depth.max(1.0)),
        ],
        4.5,
    );
    let role = match look.control {
        Control::Knob(k) if k.size == KnobSize::XL => Role::Hero,
        _ => Role::Value,
    };
    let shown = fitting(b.ctx(), s, look.value, role, rect.width() - s.s(8.0));
    let value = Text::new(shown, role, f(pill_text)).policy(Policy::Elide(text::Elide::End));
    // A value in words wider than the pill ("Fast attack", a scale's name): the pill grows
    // into its cell — never past it — rather than cut them. Values that fit keep the pill.
    let words = text::measure_face(b.ctx(), &value, s.tk(), s.skin.lettering.value()).x;
    let room = rect.width() - s.s(4.0);
    let pill = if words > r.pill.width() - s.s(4.0) && room > r.pill.width() {
        Rect::from_center_size(
            r.pill.center(),
            Vec2::new((words + s.s(8.0)).min(room), r.pill.height()),
        )
    } else {
        r.pill
    };
    let pill = b.snap_rect(pill);
    b.rrect(
        pill,
        s.r(3.0),
        Fill::V(
            f(shade(pill_fill, 0.02 * s.t.depth)),
            f(shade(pill_fill, -0.02 * s.t.depth)),
        ),
    );
    let _ = text::paint_face(
        b,
        pill.shrink2(Vec2::new(s.s(2.0), 0.0)),
        &value,
        s.tk(),
        s.skin.lettering.value(),
    );

    // The control.
    let control_state = State {
        focused: false,
        ..st
    };
    match look.control {
        Control::Knob(k) => knob::paint(b, r.control.center(), s, control_state, &k),
        Control::Fader(fl, _) => fader::paint(b, r.control, s, control_state, &fl),
    }

    // The label, in caps, abbreviated when it must be.
    let t = Text {
        src: look.label,
        role: Role::Label,
        caps: true,
        align: Align2::CENTER_CENTER,
        policy: Policy::Abbreviate,
        color: f(s.t.label),
    };
    let _ = text::paint(b, r.label, &t, s.tk());
    if st.focused {
        super::focus_ring(b, rect, s.r(6.0), s);
    }
    r
}

/// The tokens a Slate cell paints with (round 39): its name and value; its control
/// registers itself.
pub const SLATE_TOKENS: &[Tok] = &[
    Tok::TextDim,
    Tok::Text,
    Tok::Placeholder,
    Tok::Disabled,
    Tok::Focus,
    Tok::Auto,
];

/// A number and its unit ("2.40 kHz" → ("2.40", "kHz")): the unit is the last word when
/// it holds no digit.
pub fn split_unit(value: &str) -> (&str, &str) {
    match value.rsplit_once(' ') {
        Some((n, u))
            if !u.is_empty()
                && !u.chars().any(|c| c.is_ascii_digit())
                && n.chars().any(|c| c.is_ascii_digit()) =>
        {
            (n, u)
        }
        _ => (value, ""),
    }
}

/// A cell in a recessed family (round 39, `des-controls`' knob sheet): no pill and no box —
/// the name above in ink 2 (ink 1 under the hand), the control, the value below in ink 1
/// with its unit a size down in ink 3; the value in the accent while held, in the clip's
/// colour when a clip drives it. The pill's rect stays where the hand takes typing.
fn paint_slate(b: &mut Brush, rect: Rect, s: &Style, st: State, look: &CellLook<'_>) -> CellRects {
    b.register(rect, "cell", SLATE_TOKENS, &[]);
    let rect = b.snap_rect(rect);
    let r = rects(rect, s, look);
    let t = &s.t;
    let d = super::automate::current_driving();
    let name_ink = if st.disabled {
        t.disabled
    } else if st.hovered || st.active || st.focused {
        t.text
    } else {
        t.text_dim
    };
    let name = Text {
        src: look.label,
        role: Role::Label,
        caps: false,
        align: Align2::CENTER_CENTER,
        policy: Policy::Abbreviate,
        color: name_ink,
    };
    let _ = text::paint(b, r.pill, &name, s.tk());
    let control_state = State {
        focused: st.focused,
        ..st
    };
    match look.control {
        Control::Knob(k) => knob::paint(b, r.control.center(), s, control_state, &k),
        Control::Fader(fl, _) => fader::paint(b, r.control, s, control_state, &fl),
    }
    let value_ink = if st.disabled {
        t.disabled
    } else if st.active {
        t.focus
    } else if d.clip {
        t.auto
    } else {
        t.text
    };
    let role = match look.control {
        Control::Knob(k) if k.size == KnobSize::XL => Role::Hero,
        _ => Role::Value,
    };
    // The value sits where the label sat: just under the control (the hero's a size taller,
    // into the cell's foot). Its unit is set a size down after the number, in one run
    // (`text`'s value layout), so the value reads as one text.
    let row = if role == Role::Hero {
        Rect::from_min_max(
            r.label.min - Vec2::new(0.0, s.s(2.0)),
            r.label.max + Vec2::new(0.0, s.s(6.0)),
        )
    } else {
        r.label
    };
    let shown = fitting(b.ctx(), s, look.value, role, row.width());
    let whole = Text::new(shown, role, value_ink).policy(Policy::Elide(text::Elide::End));
    let unit = (!st.disabled).then(|| text::unit_ink_on(t, t.deck));
    let _ = text::with_unit_ink(unit, || {
        text::paint_face(b, row, &whole, s.tk(), s.skin.lettering.value())
    });
    r
}

#[cfg(test)]
mod row_tests {
    use super::*;

    fn look(z: KnobSize) -> CellLook<'static> {
        CellLook {
            control: Control::Knob(KnobLook::new(z, 0.5, 0.5)),
            value: "+0.0 dB",
            label: Src::Str("Mid"),
        }
    }

    /// Round 44 (`polish`, the FL comparison's D6): in a row with a larger knob, every
    /// cell's name shares one line and every value another — the smaller cells laid out
    /// as tall as the larger (`controls::RowOf`), top-aligned as the card's row puts them.
    #[test]
    fn a_row_with_a_larger_knob_shares_its_name_and_value_lines() {
        for k in [1.0, 1.25, 2.0] {
            let s = Style::new(crate::theme_slate::slate_night_tokens()).scaled(k);
            for big in [KnobSize::L, KnobSize::XL] {
                let h = size(big).y * k;
                let top = 100.0;
                let at = |z: KnobSize| {
                    let r = Rect::from_min_size(Pos2::new(0.0, top), Vec2::new(size(z).x * k, h));
                    rects(r, &s, &look(z))
                };
                let b = at(big);
                for z in [KnobSize::S, KnobSize::M] {
                    let c = at(z);
                    if big != KnobSize::XL {
                        let d = (c.pill.center().y - b.pill.center().y).abs();
                        assert!(d <= 1.0, "{z:?} beside {big:?} at {k}: names {d} apart");
                    }
                    let d = (c.label.center().y - b.label.center().y).abs();
                    assert!(d <= 0.01, "{z:?} beside {big:?} at {k}: values {d} apart");
                    assert!(
                        c.control.top() >= c.pill.bottom() && c.control.bottom() <= c.label.top()
                    );
                }
            }
            // A cell at its own height is laid out as it always was.
            let z = KnobSize::M;
            let r = Rect::from_min_size(Pos2::ZERO, size(z) * k);
            let c = rects(r, &s, &look(z));
            let want = s.s(6.0) + s.s(16.0) + s.s(4.0) + s.s(z.diameter()) + s.s(4.0);
            assert!(
                (c.label.top() - want).abs() < 0.01,
                "{} vs {want}",
                c.label.top()
            );
        }
    }
}
