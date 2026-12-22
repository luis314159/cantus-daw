//! A clip in the arrangement's calm dress (round 48, ADR 0186; ideas A2, A4, A7, B2–B5):
//! its body and its name's strip from `kit::desk_tokens`, the name as typed at 11 pt, kept
//! on screen while the clip's start scrolls away; the speaker of a muted clip, the chain of
//! a linked one and the line under its copies, the notches of a repeating one; what was
//! done to an audio clip, each only where it differs from its default; and the pills a
//! pointer brings (a whole name, how many copies, a curve's value).

use super::super::paint::ClipLook;
use super::super::slate::{say, width, W};
use crate::kit::color::{ensure_contrast, mix, with_alpha};
use crate::kit::desk_tokens;
use crate::kit::{Brush, Fill, Style, Tok};
use cantus_core::{AudioRegion, Ticks};
use egui::{pos2, vec2, Align2, Color32, Rect};

const TOKENS: &[Tok] = &[Tok::Ink, Tok::Text, Tok::Highlight, Tok::Auto];

/// A clip's corners.
const CORNER: f32 = 3.0;
/// The name starts here.
const NAME_X: f32 = 5.0;
/// Between the strip (or the top) and the content, and under it.
const ABOVE: f32 = 2.0;
const BELOW: f32 = 3.0;

/// What a clip paints with now.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Inks {
    pub body: Color32,
    pub name: Color32,
    /// The words on the strip.
    pub ink: Color32,
    /// The notes, the wave, the curve.
    pub note: Color32,
    /// Under the curve.
    pub fill: Color32,
    pub chosen: Color32,
    /// The seam of a repeat.
    pub seam: Color32,
}

/// How much of its track's colour a clip's body holds where the user chose a strength
/// (Settings ▸ Appearance ▸ *Clip colour*, a dark theme's), `None` for the design's.
fn share(t: &crate::kit::Tokens) -> Option<f32> {
    use crate::views::owner_look::ClipColour;
    if !t.dark {
        return None;
    }
    match crate::views::owner_look::clip_colour() {
        ClipColour::Theme => None,
        ClipColour::Soft => Some(0.20),
        ClipColour::Medium => Some(0.40),
        ClipColour::Vivid => Some(0.55),
    }
}

/// What a clip wears: its track's colour; muted, or silenced by another track's solo, 30 %
/// of it; an automation clip, the automation's violet.
pub fn inks(look: &ClipLook, s: &Style) -> Inks {
    let d = desk_tokens::of(&s.t);
    let quiet = look.muted || look.silent || look.dim;
    let c = d.clip(look.hue, look.step, share(&s.t));
    if look.auto {
        let (body, note, fill) = if quiet {
            let n = d.clip_muted_note;
            (d.clip_muted_body, n, mix(d.clip_muted_body, n, 0.20))
        } else {
            (d.clip_auto_body, d.clip_auto_line, d.clip_auto_fill2)
        };
        return Inks {
            body,
            name: body,
            ink: ensure_contrast(d.clip_auto_ink, body, 4.5),
            note,
            fill,
            chosen: ensure_contrast(s.t.highlight, body, 3.0),
            seam: mix(body, s.t.text, 0.20),
        };
    }
    let (body, name, ink, note) = if quiet {
        (c.muted_body, c.muted_name, c.muted_ink, c.muted_note)
    } else {
        (c.body, c.name, c.ink, c.note)
    };
    Inks {
        body,
        name,
        ink,
        note,
        fill: mix(body, note, 0.20),
        chosen: c.chosen,
        seam: mix(body, s.t.text, 0.20),
    }
}

/// The name's strip: 13 pt in rows of 44, 14 in taller ones, none in a short one.
pub fn strip_h(body: Rect, k: f32) -> f32 {
    let h = body.height() / k;
    if h < 36.0 {
        0.0
    } else if h < 50.0 {
        13.0 * k
    } else {
        14.0 * k
    }
}

/// A clip as drawn.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Drawn {
    /// Its content's area.
    pub inner: Rect,
    /// Its chain's mark.
    pub link: Option<Rect>,
    /// Its name was cut to fit.
    pub cut: bool,
    /// Muted, its speaker is on its strip.
    pub speaker: bool,
    /// What its strip has free after its name: from where to where.
    pub words: (f32, f32),
}

/// Paint a clip's body, its strip and what the strip says. `name` is drawn when `named` (a
/// comp's windows are named together, [`comp_name`]); `linked`, with its chain.
#[allow(clippy::too_many_arguments)]
pub fn chrome(
    b: &mut Brush,
    body: Rect,
    visible: Rect,
    name: &str,
    named: bool,
    linked: bool,
    look: &ClipLook,
    c: &Inks,
    s: &Style,
) -> Drawn {
    b.register(body, "clip", TOKENS, &[]);
    let k = s.k;
    let body = b.snap_rect(body);
    let r = (CORNER * k).min(body.width() * 0.5);
    let strip = strip_h(body, k);
    b.rrect(body, r, Fill::Solid(c.body));
    if strip > 0.0 && c.name != c.body {
        // Rounded at its top only.
        let foot = b.snap(body.top() + strip);
        let head = Rect::from_min_max(body.min, pos2(body.right(), foot));
        b.rrect(head, r, Fill::Solid(c.name));
        let low = Rect::from_min_max(pos2(body.left(), head.top() + r), head.max);
        b.rect(b.snap_rect(low), Fill::Solid(c.name));
    }
    if look.copies {
        let y = b.snap(body.top() + strip.max(2.0 * k));
        let line = Rect::from_min_max(pos2(body.left(), y), pos2(body.right(), y + 2.0 * k));
        b.rect(b.snap_rect(line), Fill::Solid(c.chosen));
    }
    if look.lifted {
        b.rrect_stroke(body.shrink(0.5 * k), r, k, mix(c.body, s.t.text, 0.70));
    } else if look.selected {
        b.rrect_stroke(body.shrink(0.75 * k), r, 1.5 * k, c.chosen);
    }
    // The strip's words: the name kept inside what shows of the clip; in a lane too short
    // for a strip, over the content — only where it is chosen, or wide at the near zooms.
    let shown_w = body.right().min(visible.right()) - body.left().max(visible.left());
    let line = if strip > 0.0 {
        Rect::from_min_max(body.min, pos2(body.right(), body.top() + strip))
    } else {
        body
    };
    // (A short lane's words are as large as they fit it, or hidden.)
    let fit = super::super::paint::label_fit(strip > 0.0, body.height(), look.label_row);
    let words = !look.renaming
        && body.width() >= 14.0 * k
        && (strip > 0.0 || look.selected || (look.near && shown_w >= 80.0 * k));
    let mut out = Drawn {
        inner: Rect::from_min_max(
            pos2(body.left(), body.top() + strip + ABOVE * k),
            pos2(body.right(), body.bottom() - BELOW * k),
        ),
        link: None,
        cut: false,
        speaker: false,
        words: (
            body.left().max(visible.left()),
            body.right() - 4.0 * k - look.reserve,
        ),
    };
    if look.auto {
        out.inner.max.y = body.bottom() - 2.0 * k;
    }
    let (true, Some(fit)) = (words, fit) else {
        return out;
    };
    let ink = if strip > 0.0 {
        c.ink
    } else {
        ensure_contrast(s.t.text, c.body, 4.5)
    };
    let mut right = body.right() - 4.0 * k - look.reserve;
    if look.muted && body.width() >= 30.0 * k {
        // The clip's own mute: a speaker that is off (a muted track's clips say it by their
        // header's M).
        let at = Rect::from_center_size(
            pos2(right - 4.5 * k, line.center().y),
            vec2(9.0 * k, 9.0 * k),
        );
        // (With no strip it goes over the content, when that is drawn: [`mute_mark`].)
        if strip > 0.0 {
            speaker_off(b, at, ink);
            out.speaker = true;
        }
        right = at.left() - 3.0 * k;
    }
    out.words.1 = right;
    let left = body.left().max(visible.left()) + NAME_X * k;
    if !named || right - left < 6.0 * k {
        return out;
    }
    let chain = if linked { 18.0 * k } else { 0.0 };
    let room = Rect::from_min_max(
        pos2(left, line.top()),
        pos2((right - chain).max(left + 6.0 * k), line.bottom()),
    );
    let drawn = say(
        b,
        room,
        name,
        W::SemiBold,
        11.0 * fit,
        ink,
        Align2::LEFT_CENTER,
        s,
    );
    if let Some(p) = drawn {
        out.cut = p.shortened;
        out.words.0 = p.rect.right() + 4.0 * k;
        if linked && p.rect.right() + chain <= right + 1.0 {
            let at = Rect::from_center_size(
                pos2(p.rect.right() + 13.0 * k, line.center().y),
                vec2(10.0 * k, 6.0 * k),
            );
            chain_mark(b, at, ink);
            out.words.0 = at.right() + 4.0 * k;
            out.link = Some(at);
        }
    }
    out
}

/// A chain of two links, 10 × 6.
fn chain_mark(b: &mut Brush, r: Rect, ink: Color32) {
    let w = r.width() * 0.56;
    let h = r.height() * 0.62;
    let one = vec2(w, h);
    let line = (r.width() * 0.11).max(b.px());
    for c in [
        pos2(r.left() + w * 0.5, r.center().y - h * 0.10),
        pos2(r.right() - w * 0.5, r.center().y + h * 0.10),
    ] {
        b.rrect_stroke(Rect::from_center_size(c, one), h * 0.5, line, ink);
    }
}

/// The sign of a muted clip whose strip does not carry it — a row too short for one, a
/// clip too narrow — over its content: the speaker on a patch of the clip's own ground, or
/// a stroke across a clip narrower than that. (Its quiet colours alone tell it from a
/// sounding one by as little as 1.1:1, in a theme of soft colours.)
// r48:kits
pub fn mute_mark(b: &mut Brush, body: Rect, visible: Rect, c: &Inks, s: &Style) {
    let k = s.k;
    if !body.intersect(visible).is_positive() {
        return;
    }
    let ink = ensure_contrast(s.t.text, c.body, 4.5);
    if body.width() >= 15.0 * k && body.height() >= 11.0 * k {
        let at = Rect::from_center_size(
            pos2(
                (body.right() - 8.5 * k).max(body.left() + 6.5 * k),
                body.center().y,
            ),
            vec2(9.0, 9.0) * k,
        );
        let patch = at.expand(1.5 * k).intersect(body);
        b.rrect(b.snap_rect(patch), 2.0 * k, Fill::Solid(c.body));
        speaker_off(b, at, ink);
        return;
    }
    let r = body.shrink2(vec2(k, 2.0 * k));
    if r.is_positive() {
        b.segment(r.left_bottom(), r.right_top(), 1.2 * k, ink, false);
    }
}

/// A speaker struck out, in a 9-pt square.
fn speaker_off(b: &mut Brush, r: Rect, ink: Color32) {
    let u = r.width() / 9.0;
    let at = |x: f32, y: f32| r.min + vec2(x * u, y * u);
    let line = [
        at(0.6, 3.0),
        at(2.2, 3.0),
        at(4.6, 0.9),
        at(4.6, 8.1),
        at(2.2, 6.0),
        at(0.6, 6.0),
        at(0.6, 3.0),
    ];
    b.polyline(&line, 1.1 * u, ink);
    b.segment(at(5.8, 1.6), at(9.0, 7.6), 1.2 * u, ink, true);
}

/// A repeat's seam in a clip: a notch at its strip's foot and a line down its body.
pub fn seam(b: &mut Brush, x: f32, body: Rect, c: &Inks, s: &Style) {
    let k = s.k;
    let strip = strip_h(body, k);
    let foot = b.snap(body.top() + strip);
    b.vline(x, foot, body.bottom() - k, b.px(), c.seam);
    if strip > 0.0 {
        b.vline(
            x,
            foot - 5.0 * k,
            foot,
            k.max(b.px()),
            with_alpha(c.ink, 0.55),
        );
    }
}

// ---- audio ----------------------------------------------------------------------------

/// What the strip says at its right end of an audio clip: an AI's stem, its gain, reversed,
/// its pitch edited — and with the pointer on it (`near`), its warp.
pub fn badge_text(a: &AudioRegion, ai: bool, near: bool, gain: bool, out: &mut String) {
    use std::fmt::Write as _;
    out.clear();
    let gap = |out: &mut String| {
        if !out.is_empty() {
            out.push_str("  ");
        }
    };
    if ai {
        out.push_str(&crate::i18n::t("stems.badge"));
    }
    if a.reverse {
        gap(out);
        out.push_str(&crate::i18n::t("audioclips.badge.reverse"));
    }
    if let Some(p) = a.pitch.as_deref().filter(|p| p.edited()) {
        gap(out);
        out.push_str(&crate::i18n::t(if p.bypass {
            "pitch.badge.original"
        } else {
            "pitch.badge"
        }));
    }
    if let Some(w) = a.warp.as_deref() {
        let cents = w.cents != 0 && w.mode.transposes();
        if near && w.follow {
            gap(out);
            out.push_str(&crate::i18n::t(&format!("warp.badge.{}", w.mode.id())));
        }
        if cents {
            gap(out);
            crate::warp::write_cents(out, w.cents);
        }
    }
    if gain && a.gain_db.abs() >= 0.05 {
        gap(out);
        let sign = if a.gain_db < 0.0 { '\u{2212}' } else { '+' };
        let from = out.len();
        let _ = write!(out, "{sign}{:.1} dB", a.gain_db.abs());
        decimal_sign(out, from);
    }
}

/// The numbers written into `out` from byte `from` on, with the language's decimal sign.
// r48:kits
fn decimal_sign(out: &mut String, from: usize) {
    if crate::i18n::locale() != crate::i18n::Locale::Es {
        return;
    }
    while let Some(i) = out[from..].find('.') {
        out.replace_range(from + i..=from + i, ",");
    }
}

/// How wide those words are, with the room before them.
pub fn badge_width(b: &Brush, words: &str, s: &Style) -> f32 {
    if words.is_empty() {
        0.0
    } else {
        width(b.ctx(), words, W::Regular, 11.0, s) + 8.0 * s.k
    }
}

/// Paint them.
pub fn badge(b: &mut Brush, body: Rect, words: &str, look: &ClipLook, s: &Style) {
    let k = s.k;
    let strip = strip_h(body, k);
    if words.is_empty() || strip <= 0.0 {
        return;
    }
    let c = inks(look, s);
    let r = Rect::from_min_max(
        pos2(body.left() + 4.0 * k, body.top()),
        pos2(body.right() - 4.0 * k, body.top() + strip),
    );
    let ink = ensure_contrast(mix(c.ink, c.name, 0.12), c.name, 4.5);
    let _ = say(b, r, words, W::Regular, 11.0, ink, Align2::RIGHT_CENTER, s);
}

/// The line a fade and a gain curve are drawn with over a wave.
pub fn line_ink(look: &ClipLook, s: &Style) -> Color32 {
    ensure_contrast(s.t.text, inks(look, s).body, 4.5)
}

/// A warp marker's tick on the strip's foot, 3 pt.
pub fn warp_tick(b: &mut Brush, x: f32, inner: Rect, s: &Style) {
    let k = s.k;
    let foot = inner.top() - ABOVE * k;
    let ink = with_alpha(s.t.text, 0.75);
    b.vline(x, foot - 3.0 * k, foot, k.max(b.px()), ink);
}

// ---- the comp's name --------------------------------------------------------------------

/// Where a comp's name was drawn: its part that opens the comps' menu.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CompChip {
    pub track: cantus_core::TrackId,
    /// The passage it names: its first window.
    pub clip: cantus_core::ClipId,
    pub rect: Rect,
}

/// The name of a comp over the run of its windows `run`: "Voz · Comp A · 3 de 5 tomas",
/// its ▾ under the pointer. Returns where a press opens its menu.
#[allow(clippy::too_many_arguments)]
pub fn comp_name(
    b: &mut Brush,
    run: Rect,
    visible: Rect,
    name: &str,
    takes: &str,
    hot: bool,
    look: &ClipLook,
    s: &Style,
) -> Option<Rect> {
    let k = s.k;
    let strip = strip_h(run, k);
    let c = inks(look, s);
    let left = run.left().max(visible.left()) + NAME_X * k;
    if strip <= 0.0 {
        // r48:kits — a row too short for a strip: the plain name, over the wave.
        let fit = super::super::paint::label_fit(false, run.height(), look.label_row)?;
        let right = run.right().min(visible.right()) - 4.0 * k;
        if right - left < 60.0 * k {
            return None;
        }
        let w = width(b.ctx(), name, W::SemiBold, 11.0 * fit, s).min(right - left);
        let room = Rect::from_min_max(pos2(left, run.top()), pos2(left + w + k, run.bottom()));
        let patch = room.expand2(vec2(2.0, -1.0) * k);
        b.rrect(b.snap_rect(patch), 2.0 * k, Fill::Solid(c.body));
        let ink = ensure_contrast(s.t.text, c.body, 4.5);
        let l = Align2::LEFT_CENTER;
        let p = say(b, room, name, W::SemiBold, 11.0 * fit, ink, l, s)?;
        return Some(Rect::from_x_y_ranges(p.rect.x_range(), run.y_range()));
    }
    let room = Rect::from_min_max(
        pos2(left, run.top()),
        pos2(run.right() - 4.0 * k, run.top() + strip),
    );
    if room.width() < 12.0 * k {
        return None;
    }
    let l = Align2::LEFT_CENTER;
    let p = say(b, room, name, W::SemiBold, 11.0, c.ink, l, s)?;
    let mut x = p.rect.right();
    if p.shortened {
        return Some(Rect::from_x_y_ranges(p.rect.x_range(), room.y_range()));
    }
    if hot && x + 10.0 * k < room.right() {
        let at = Rect::from_center_size(pos2(x + 6.0 * k, room.center().y), vec2(8.0, 8.0) * k);
        crate::kit::glyph::paint(b, at, crate::kit::glyph::Glyph::Down, c.ink);
        x = at.right() - 1.0 * k;
    }
    let chip = Rect::from_min_max(room.min, pos2(x, room.bottom()));
    let rest = Rect::from_min_max(pos2(x + 3.0 * k, room.top()), room.max);
    if rest.width() > 20.0 * k {
        let _ = say(b, rest, takes, W::SemiBold, 11.0, c.ink, l, s);
    }
    Some(chip)
}

/// The take a comp's window plays, at its foot.
pub fn take_number(b: &mut Brush, w: Rect, lanes: Rect, lane: u8, look: &ClipLook, s: &Style) {
    let k = s.k;
    let left = w.left().max(lanes.left()) + 4.0 * k;
    let r = Rect::from_min_max(
        pos2(left, w.bottom() - 13.0 * k),
        pos2(left + 14.0 * k, w.bottom() - k),
    );
    if r.right() > w.right() || strip_h(w, k) <= 0.0 {
        return;
    }
    let c = inks(look, s);
    b.rrect(r, 2.0 * k, Fill::Solid(c.name));
    let mut digits = crate::views::clips_chrome::Digits::default();
    let n = digits.fmt(i64::from(lane));
    let _ = say(b, r, n, W::SemiBold, 9.0, c.ink, Align2::CENTER_CENTER, s);
}

/// Two windows of a comp that meet at `x` joined: the gap and the corners between them
/// filled, a seam's line in their place (`body`, the right one's).
pub fn join(b: &mut Brush, x: f32, body: Rect, look: &ClipLook, s: &Style) {
    let k = s.k;
    let c = inks(look, s);
    let (foot, r, px) = (b.snap(body.top() + strip_h(body, k)), CORNER * k, b.px());
    let x = b.snap(x - 0.5 * px);
    let mut fill = |w: f32, y0: f32, y1: f32, ink: Color32| {
        let r = Rect::from_min_max(pos2(x - w, y0), pos2(x + px + w, y1));
        b.rect(b.snap_rect(r), Fill::Solid(ink));
    };
    fill(px, body.top(), body.bottom(), c.body);
    fill(px + r, body.top(), foot, c.name);
    fill(px + r, body.bottom() - r, body.bottom(), c.body);
    b.vline(x + 0.5 * px, foot, body.bottom() - k, px, c.seam);
}

/// A seam between two windows of a comp: a small bow where one fades into the other.
pub fn seam_bow(b: &mut Brush, x: f32, half: f32, body: Rect, ink: Color32, s: &Style) {
    let k = s.k;
    let half = half.max(3.0 * k);
    let (y0, y1) = (body.bottom() - 11.0 * k, body.bottom() - 3.0 * k);
    let n = 8;
    for flip in [false, true] {
        let pts: [egui::Pos2; 9] = std::array::from_fn(|i| {
            let u = i as f32 / n as f32;
            // Equal power: the one falls as the other rises.
            let g = (u * std::f32::consts::FRAC_PI_2).sin();
            let px = if flip {
                x + half - 2.0 * half * u
            } else {
                x - half + 2.0 * half * u
            };
            pos2(px, y1 - (y1 - y0) * g)
        });
        b.polyline(&pts, k, ink);
    }
}

// ---- the pills ----------------------------------------------------------------------------

/// A pill of words over the lanes, its left at `at`, kept inside `within`.
pub fn pill(b: &mut Brush, at: egui::Pos2, words: &str, within: Rect, s: &Style) -> Rect {
    let k = s.k;
    let w = width(b.ctx(), words, W::Regular, 11.0, s) + 12.0 * k;
    let h = 17.0 * k;
    let x =
        at.x.min(within.right() - w - 2.0 * k)
            .max(within.left() + 2.0 * k);
    let y =
        at.y.min(within.bottom() - h - 2.0 * k)
            .max(within.top() + 1.0 * k);
    let r = b.snap_rect(Rect::from_min_size(pos2(x, y), vec2(w, h)));
    b.register(r, "pill", TOKENS, &[]);
    let ground = pill_ground(s);
    b.rrect(r, 3.0 * k, Fill::Solid(ground));
    let ink = ensure_contrast(mix(ground, s.t.text, 0.92), ground, 4.5);
    let _ = say(b, r, words, W::Regular, 11.0, ink, Align2::CENTER_CENTER, s);
    r
}

/// The ground of a pill: between the lanes' ground and a menu's, opaque.
pub fn pill_ground(s: &Style) -> Color32 {
    let t = &s.t;
    if t.dark {
        mix(t.ink, t.toolbar, 0.35)
    } else {
        mix(t.toolbar, t.ink, 0.8)
    }
}

/// The curve under the pointer says its value in the parameter's unit ("Corte 2,4 kHz"),
/// its point lit.
pub fn curve_value(
    b: &mut Brush,
    app: &crate::app::CantusApp,
    drawn: &super::super::autolanes::Drawn,
    pointer: egui::Pos2,
    lanes: Rect,
    s: &Style,
) {
    let p = app.project();
    let clip = p.track(drawn.track).and_then(|t| t.clip(drawn.clip));
    let Some((clip, auto)) = clip.and_then(|c| Some((c, c.automation.as_ref()?))) else {
        return;
    };
    let (_, what) = crate::automation::target_parts(p, &auto.target);
    let Some(range) = cantus_core::automation::range::range_of(p, &auto.target) else {
        return;
    };
    let period = clip.period().filter(|x| *x < clip.length);
    let mut tick = Ticks(drawn.frame.tick(pointer.x).round() as i64);
    if let Some(x) = period {
        tick = Ticks(tick.0.rem_euclid(x.0.max(1)));
    }
    let Some(v) = auto.value_at(tick.0.max(0) as f64) else {
        return;
    };
    let c = pos2(pointer.x, drawn.frame.y(v));
    let d = desk_tokens::of(&s.t);
    b.dot(c, 3.0 * s.k, d.clip_auto_line);
    let mut words = format!("{what} ");
    let from = words.len();
    crate::automation::write_value(p, &auto.target, range.value(v), &mut words);
    decimal_sign(&mut words, from); // r48:kits — the value's, not the name's
    pill(b, c + vec2(6.0, -22.0) * s.k, &words, lanes, s);
}

/// A sample of a clip for a Settings tile, in the dress in force.
pub fn sample(b: &mut Brush, lane: Rect, track: &cantus_core::Track, s: &Style) {
    sample_with(b, lane, track, None, s)
}

/// [`sample`], with its chords' names where they go (r48:kits).
pub fn sample_with(
    b: &mut Brush,
    lane: Rect,
    track: &cantus_core::Track,
    place: Option<super::super::chords::Place>,
    s: &Style,
) {
    let k = s.k;
    let body = Rect::from_min_max(
        pos2(lane.left() + k, lane.top() + k),
        pos2(lane.right() + 4.0 * k, lane.bottom() - k),
    );
    let colour = crate::theme::track_color(track.color);
    let tint = crate::views::clips_chrome::Tints::default().of(colour, s);
    let mark = super::hue(colour, s);
    let look = ClipLook {
        muted: track.muted,
        label_row: 14.0 * k,
        ..ClipLook::plain(tint, mark)
    };
    let inner = if super::super::look::calm() {
        use super::super::chords;
        let c = inks(&look, s);
        let d = chrome(b, body, lane, &track.name, true, false, &look, &c, s);
        let mut inner = d.inner;
        if let Some(place) = place {
            let (top, foot, from) = match place {
                chords::Place::Line => {
                    let top = inner.top();
                    inner.min.y += chords::LINE * k;
                    (top, inner.top(), body.left())
                }
                chords::Place::Strip => {
                    let foot = body.top() + strip_h(body, k);
                    (body.top(), foot, d.words.0)
                }
            };
            let line = Rect::from_min_max(pos2(from, top), pos2(body.right(), foot));
            chords::sample(b, line, body.left(), chords::ink(place, &c, s), s);
        }
        inner
    } else {
        super::super::paint::clip_chrome(b, body, lane, &track.name, None, look, s).0
    };
    let ink = super::super::paint::note_ink(&look, s);
    if inner.height() < 8.0 * k {
        return;
    }
    let notes = [
        (0.0, 12.0, 0.8),
        (15.0, 8.0, 0.45),
        (26.0, 18.0, 0.1),
        (47.0, 10.0, 0.55),
    ];
    for (x, w, y) in notes {
        let r = Rect::from_min_size(
            pos2(
                inner.left() + x * k,
                inner.top() + y * (inner.height() - 3.0 * k),
            ),
            vec2(w * k, 3.0 * k),
        );
        if super::super::look::calm() {
            b.rrect(r, 1.5 * k, Fill::Solid(ink));
        } else {
            b.rect(b.snap_rect(r), Fill::Solid(ink));
        }
    }
}
