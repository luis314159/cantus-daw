//! Every word in a box (ADR 0024 §3).
//!
//! A text is painted into a rect with a [`Policy`], **measured before it is painted**,
//! and never painted outside the rect: what does not fit is abbreviated, then elided —
//! at the end, or in the middle ("GHO…ICK", FL's way with track names, so both ends of a
//! name stay recognisable) — or turned on its side when a column is narrower than the
//! word (`Rotate90`, the mixer's strip names). This is what removes the collisions at
//! their root (`cantus-audit.md` §4.1: labels painted unmeasured).
//!
//! **Abbreviations.** [`Policy::Abbreviate`] needs the text's i18n *key*: it looks up
//! `<key>.short` in any locale file (`fx.eq.freq.short = FREQ`) and uses the full label
//! when there is no short form. Generic short forms (ATK, DEC, SUS, REL, RES, FREQ,
//! THRESH…) live in `locales/areas/kit.*.txt`; a device's own live in its locale file.
//!
//! Results are cached per (text, role, box width, policy, scale, pixels per point), so a
//! label that did not change costs a hash and a lookup.

use super::brush::Brush;
use super::cache::{self, KitCache};
pub use crate::design::role::Role;
use egui::text::{LayoutJob, TextFormat};
use egui::{Align, Align2, Color32, Context, Galley, Pos2, Rect, Vec2};
use std::sync::Arc;

/// Where an overlong text loses its letters.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Default)]
pub enum Elide {
    /// "Reverb ret…" — for prose-like labels.
    End,
    /// "GHO…ICK" — the default for names.
    #[default]
    Middle,
}

/// What to do with a text wider than its box.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Policy {
    Elide(Elide),
    /// Read bottom to top; the box's *height* is the text's width.
    Rotate90(Elide),
    /// Try the `<key>.short` form, then elide at the end.
    Abbreviate,
}

impl Default for Policy {
    fn default() -> Self {
        Policy::Elide(Elide::Middle)
    }
}

/// Where the text comes from.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Src<'a> {
    /// A string already in the interface's language.
    Str(&'a str),
    /// An i18n key, looked up (and cached) in the current locale.
    Key(&'a str),
}

/// A text to paint in a box.
#[derive(Copy, Clone, Debug)]
pub struct Text<'a> {
    pub src: Src<'a>,
    pub role: Role,
    /// Set in capitals (device labels, sections, micro captions).
    pub caps: bool,
    pub align: Align2,
    pub policy: Policy,
    pub color: Color32,
}

impl<'a> Text<'a> {
    pub fn new(s: &'a str, role: Role, color: Color32) -> Self {
        Text {
            src: Src::Str(s),
            role,
            caps: role.caps(),
            align: Align2::CENTER_CENTER,
            policy: Policy::default(),
            color,
        }
    }

    pub fn key(key: &'a str, role: Role, color: Color32) -> Self {
        Text {
            src: Src::Key(key),
            ..Text::new("", role, color)
        }
    }

    pub fn caps(mut self, on: bool) -> Self {
        self.caps = on;
        self
    }

    pub fn align(mut self, a: Align2) -> Self {
        self.align = a;
        self
    }

    pub fn policy(mut self, p: Policy) -> Self {
        self.policy = p;
        self
    }
}

/// What was painted.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Painted {
    /// The area the text's letters occupy (inside the box).
    pub rect: Rect,
    /// Whether letters were dropped or replaced to make it fit.
    pub shortened: bool,
}

/// A unit's lettering laid over a role (round 32, ADR 0074): another weight or width of
/// the kit's faces, extra space between letters, values in the plain mono face. The
/// default is the role's own face.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Default)]
pub struct Face {
    /// The weight and whether condensed; `None` keeps the role's face.
    pub letters: Option<(crate::kit::skin::Weight, bool)>,
    /// Extra space between letters, in thousandths of an em, over the role's own.
    pub tracking_milli: i16,
    /// Values (and their units) in the plain mono face.
    pub mono: bool,
}

impl Face {
    /// The role's own face.
    pub const ROLE: Face = Face {
        letters: None,
        tracking_milli: 0,
        mono: false,
    };
}

thread_local! {
    static UNIT_INK: std::cell::Cell<Option<Color32>> = const { std::cell::Cell::new(None) };
}

/// Paint with a value's unit set in `ink` (round 39, `des-controls`: "2.40 kHz", the unit a
/// size down in ink 3): the Slate painters of a value wrap their text in it.
pub fn with_unit_ink<R>(ink: Option<Color32>, f: impl FnOnce() -> R) -> R {
    let before = UNIT_INK.with(|c| c.replace(ink));
    let r = f();
    UNIT_INK.with(|c| c.set(before));
    r
}

/// The ink of a value's unit, in every face (round 44, `polish`: the seven units whose
/// values are set in the mono face painted "+0.0 dB" number and unit in one ink, 9.6:1
/// both, where every other unit dims the unit; FL's "**130**.000"). `_face` is kept for
/// the callers' sake: the face sets the unit's letters, never its ink.
fn unit_ink(_face: Face) -> Option<Color32> {
    UNIT_INK.with(|c| c.get())
}

/// A unit's ink over `ground`: the theme's faint placeholder (ink 3), raised to the 4.5:1
/// every word keeps (a placeholder's own floor is 1.8:1, for "Slot 5"; a unit is read).
pub fn unit_ink_on(t: &crate::kit::tokens::Tokens, ground: Color32) -> Color32 {
    // On every plane a cell sits on in a unit's face, not only `ground` (round 44's second
    // review: "%" and "kHz" at 3.3–4.2:1 on Organum's, Lamina's and Unda's panels).
    super::color::ensure_contrast_all(
        t.placeholder,
        &[ground, t.deck, t.panel, t.panel_raised, t.deck_title],
        4.5,
    )
}

/// A value's number and its unit, split at the first space ("−3.5 dB" → ("−3.5", "dB");
/// "−∞ dB", "1/4 note", "35 %"), when the text before it is a number: an optional sign
/// (+ - − ±), then a digit, a decimal point or ∞. Words ("The song's", "de la canción",
/// "C sharp", "L 50") are no number followed by its unit and stay whole. No allocation.
fn number_and_unit(s: &str) -> Option<(&str, &str)> {
    let (num, unit) = s.split_once(' ')?;
    let mut rest = num
        .chars()
        .skip_while(|c| matches!(c, '+' | '-' | '\u{2212}' | '\u{b1}'));
    let numeric = matches!(rest.next(), Some('0'..='9' | '.' | '\u{221e}'))
        && num.chars().any(|c| c.is_ascii_digit() || c == '\u{221e}');
    (numeric && !unit.is_empty()).then_some((num, unit))
}

/// The room between a value's number and its unit, in points at 100 %.
pub const UNIT_GAP: f32 = 3.5;

fn job(s: &str, role: Role, k: f32, face: Face) -> LayoutJob {
    let mut j = LayoutJob::default();
    let format = |r: Role| {
        let font_id = match face.letters {
            // A mono readout set strong (round 51's faces): Plex Mono Medium at the boards'
            // 500, Plex Mono SemiBold at their 600.
            Some((crate::kit::skin::Weight::Medium, _))
                if face.mono && matches!(role, Role::Value | Role::Hero) =>
            {
                r.mono_strong(k)
            }
            Some((crate::kit::skin::Weight::SemiBold, _))
                if face.mono && matches!(role, Role::Value | Role::Hero) =>
            {
                r.mono_semibold(k)
            }
            _ if face.mono && matches!(role, Role::Value | Role::Hero) => r.mono_plain(k),
            Some((w, c)) if r == role => r.lettered(w, c, k),
            _ => r.font(k),
        };
        let extra = if r == role {
            face.tracking_milli as f32 * 0.001 * r.size() * k
        } else {
            0.0
        };
        TextFormat {
            font_id,
            extra_letter_spacing: r.tracking() * k + extra,
            color: Color32::PLACEHOLDER,
            valign: Align::BOTTOM,
            ..Default::default()
        }
    };
    // A value's unit ("2.40 kHz", "-12.5 dB") is set after the number in the smaller
    // condensed face, as FL sets an LCD's fraction smaller: the digits keep their mono
    // columns and the whole still fits a 64-pt cell. A value of words ("The song's",
    // "C sharp", "L 50") is no number with a unit: it is set whole, in the value's ink.
    // The unit stands UNIT_GAP after its number (round 51: the faces' boards set it 3 pt
    // after it in 16 of their value helpers and 4 pt in 23; the 2-pt hair before read as
    // one word, «120ms», at the small sizes).
    match (role, number_and_unit(s)) {
        (Role::Value | Role::Hero, Some((num, unit))) => {
            j.append(num, 0.0, format(role));
            let mut f = format(Role::Label);
            // r39:el-controls — the unit in ink 3 in a recessed family (the role's own face).
            if let Some(ink) = unit_ink(face) {
                f.color = ink;
            }
            j.append(unit, UNIT_GAP * k, f);
        }
        _ => j.append(s, 0.0, format(role)),
    }
    j.wrap.max_rows = 1;
    j
}

fn resolve(src: Src<'_>, caps: bool) -> String {
    let s = match src {
        Src::Str(s) => s.to_string(),
        Src::Key(k) => crate::i18n::t(k),
    };
    if caps {
        upper(&s)
    } else {
        s
    }
}

/// Units keep their case in capitals (round 43, `polish`: "+40 DB", "460 NS" read as other
/// words): `dB`, `ms` and the rest are symbols, not letters of the word.
const UNITS: &[&str] = &[
    "dB", "dBFS", "dBTP", "dB/oct", "dB/s", "ns", "µs", "ms", "s", "Hz", "kHz", "st", "ct", "cm/s",
    "smp", "bpm",
];

/// `s` in capitals, its unit symbols as they are.
pub fn upper(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for (i, word) in s.split(' ').enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let core = word.trim_end_matches([',', '.', ';', ':', ')']);
        // A number's "k" (an axis's "1k", "2.5k", "10k") is the kilo's symbol too (round
        // 44's second review: capitals wrote "1K 10K" on four units' axes).
        let kilo = core
            .strip_suffix('k')
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit() || c == '.'));
        if UNITS.contains(&core) || kilo {
            out.push_str(word);
        } else {
            out.push_str(&word.to_uppercase());
        }
    }
    out
}

/// What a text is set in: its role, the scale and the lettering.
type Set = (Role, f32, Face);

fn layout(ctx: &Context, s: &str, (role, k, face): Set) -> Arc<Galley> {
    // A name in a script no bundled font has asks for the system's faces (round 26).
    crate::font_fallback::note_text(ctx, s);
    // The roles' weight follows the density the words are drawn at (`role::legible`): the
    // context's own, not whichever a brush last began with on this thread.
    crate::design::role::set_pixels_per_point(ctx.pixels_per_point());
    ctx.fonts_mut(|f| f.layout_job(job(s, role, k, face)))
}

/// The longest candidate `make(n)` (n = 0…max) whose width fits `w`, by bisection.
fn longest_fitting(
    ctx: &Context,
    set: Set,
    w: f32,
    max: usize,
    make: impl Fn(usize) -> String,
) -> Option<Arc<Galley>> {
    let fits = |n: usize| {
        let g = layout(ctx, &make(n), set);
        (g.size().x <= w + 0.01).then_some(g)
    };
    let mut best = fits(0)?;
    let (mut lo, mut hi) = (0usize, max);
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        match fits(mid) {
            Some(g) => {
                best = g;
                lo = mid;
            }
            None => hi = mid - 1,
        }
    }
    Some(best)
}

fn elide(ctx: &Context, s: &str, set: Set, w: f32, how: Elide) -> Option<Arc<Galley>> {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    match how {
        Elide::End => longest_fitting(ctx, set, w, n.saturating_sub(1), |m| {
            let mut t: String = chars[..m].iter().collect::<String>().trim_end().to_string();
            t.push('…');
            t
        }),
        Elide::Middle => longest_fitting(ctx, set, w, n.saturating_sub(1), |m| {
            let head = m.div_ceil(2);
            let tail = m / 2;
            let mut t: String = chars[..head]
                .iter()
                .collect::<String>()
                .trim_end()
                .to_string();
            t.push('…');
            t.extend(chars[n - tail..].iter());
            t
        }),
    }
}

/// The galley for `text` fitted to `width` points, and whether it was shortened.
/// `None` when not even an ellipsis fits.
pub fn fit(
    ctx: &Context,
    c: &mut KitCache,
    text: &Text<'_>,
    k: f32,
    width: f32,
) -> Option<(Arc<Galley>, bool)> {
    fit_face(ctx, c, text, k, width, Face::ROLE)
}

/// [`fit`] in a unit's lettering.
pub fn fit_face(
    ctx: &Context,
    c: &mut KitCache,
    text: &Text<'_>,
    k: f32,
    width: f32,
    face: Face,
) -> Option<(Arc<Galley>, bool)> {
    let ppp = ctx.pixels_per_point();
    let wq = (width * ppp).floor() as i32;
    let locale = matches!(text.src, Src::Key(_)).then(crate::i18n::locale);
    let unit = matches!(text.role, Role::Value | Role::Hero)
        .then(|| unit_ink(face))
        .flatten()
        .map(cache::ckey);
    let base = cache::key((
        text.src,
        locale,
        text.role,
        text.caps,
        text.policy,
        k.to_bits(),
        ppp.to_bits(),
        unit,
    ));
    // The role's own face keeps the key it always had; a lettering is part of the key.
    let key = if face == Face::ROLE {
        cache::key((base, wq))
    } else {
        cache::key((base, wq, face))
    };
    c.fitted(key, || {
        let full = resolve(text.src, text.caps);
        fit_uncached(ctx, text, &full, (text.role, k, face), width)
    })
}

fn fit_uncached(
    ctx: &Context,
    text: &Text<'_>,
    full: &str,
    set: Set,
    width: f32,
) -> Option<(Arc<Galley>, bool)> {
    let g = layout(ctx, full, set);
    if g.size().x <= width + 0.01 {
        return Some((g, false));
    }
    let how = match text.policy {
        Policy::Elide(e) | Policy::Rotate90(e) => e,
        Policy::Abbreviate => {
            if let Src::Key(key) = text.src {
                let short_key = format!("{key}.short");
                let short = crate::i18n::t(&short_key);
                if short != short_key {
                    let short = if text.caps { upper(&short) } else { short };
                    let gs = layout(ctx, &short, set);
                    if gs.size().x <= width + 0.01 {
                        return Some((gs, true));
                    }
                    return elide(ctx, &short, set, width, Elide::End).map(|g| (g, true));
                }
            }
            Elide::End
        }
    };
    elide(ctx, full, set, width, how).map(|g| (g, true))
}

/// The natural size of a text, unshortened.
pub fn measure(ctx: &Context, text: &Text<'_>, k: f32) -> Vec2 {
    measure_face(ctx, text, k, Face::ROLE)
}

/// [`measure`] in a unit's lettering.
pub fn measure_face(ctx: &Context, text: &Text<'_>, k: f32, face: Face) -> Vec2 {
    // A measure taken before any brush began this frame (a button sizing itself to its
    // words) sets them in the weight its paint will: the context's density, not the last
    // brush's (`role::legible`; a Spanish button at 150 % lost its last letter).
    crate::design::role::set_pixels_per_point(ctx.pixels_per_point());
    cache::with(ctx, |c| {
        let key = cache::key((
            text.src,
            matches!(text.src, Src::Key(_)).then(crate::i18n::locale),
            text.role,
            text.caps,
            k.to_bits(),
            ctx.pixels_per_point().to_bits(),
            "measure",
        ));
        let key = if face == Face::ROLE {
            key
        } else {
            cache::key((key, face))
        };
        c.galley(ctx, key, || {
            job(&resolve(text.src, text.caps), text.role, k, face)
        })
        .size()
    })
}

/// r51:theme — where the figures' ink lies in a line set in `role` at `k`: the top of the
/// tallest and their foot, from the line's top, and the line's height. A line's box says
/// little of it (a face's ascent and descent are its own), and figures set large in a glass
/// are placed by what is seen.
pub fn figures_ink(ctx: &Context, role: Role, k: f32) -> (f32, f32, f32) {
    crate::design::role::set_pixels_per_point(ctx.pixels_per_point());
    let ppp = ctx.pixels_per_point();
    let g = cache::with(ctx, |c| {
        let key = cache::key(("figures-ink", role, k.to_bits(), ppp.to_bits()));
        c.galley(ctx, key, || job("0123456789", role, k, Face::ROLE))
    });
    let (mut top, mut foot) = (f32::MAX, f32::MIN);
    for row in &g.rows {
        for gl in &row.row.glyphs {
            // As epaint sets it: the glyph's picture on whole pixels.
            let y = ((gl.pos.y + gl.uv_rect.offset.y) * ppp).round() / ppp + row.pos.y;
            top = top.min(y);
            foot = foot.max(y + gl.uv_rect.size.y);
        }
    }
    (top, foot, g.size().y)
}

/// Every kit text cut on this thread while a probe runs (round 39, ADR 0109): what it
/// says whole, what was painted, where, and how it was cut — elided with "…", or not
/// painted at all (a box too small for an ellipsis, or too short for the line). A test
/// renders the views with it on and fails on any; off (the app), it costs a flag read.
pub mod probe {
    use std::cell::RefCell;

    /// One text the kit could not paint whole.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Cut {
        /// The text whole, in the interface's language.
        pub full: String,
        /// What was painted ("" when nothing was).
        pub shown: String,
        /// The box it had.
        pub rect: egui::Rect,
        /// "elided", "dropped" or "clipped" (whole, but partly past its painter's clip), or
        /// "short", a designed short form ([`take_shorts`]).
        pub how: &'static str,
    }

    thread_local! {
        static CUTS: RefCell<Option<Vec<Cut>>> = const { RefCell::new(None) };
        /// fx3:arca — the designed short forms (`<key>.short`) painted meanwhile.
        static SHORTS: RefCell<Vec<Cut>> = const { RefCell::new(Vec::new()) };
    }

    thread_local! {
        /// fxa — also note texts painted partly past their painter's clip ([`start_clipped`]).
        static CLIPPED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// [`start`], and note as cut every text painted whole but partly past its painter's
    /// clip — a label run out of its card or out of the window (fxa: the integrator found
    /// one the plain probe could not see). For a window drawn at its designed size, where
    /// nothing is scrolled: in a scrolled view a row half out of sight is clipped by design.
    pub fn start_clipped() {
        start();
        CLIPPED.with(|c| c.set(true));
    }

    /// Whether texts clipped by their painter are noted.
    pub fn clipped_on() -> bool {
        on() && CLIPPED.with(|c| c.get())
    }
    /// Start noting (what was noted before is dropped).
    pub fn start() {
        CUTS.with(|c| *c.borrow_mut() = Some(Vec::new()));
        SHORTS.with(|c| c.borrow_mut().clear());
        CLIPPED.with(|c| c.set(false));
    }

    /// Whether cuts are being noted.
    pub fn on() -> bool {
        CUTS.with(|c| c.borrow().is_some())
    }

    pub(super) fn note(cut: Cut) {
        CUTS.with(|c| {
            if let Some(v) = c.borrow_mut().as_mut() {
                v.push(cut);
            }
        });
    }

    /// The cuts noted since [`start`] (and stop noting them).
    pub fn take() -> Vec<Cut> {
        CUTS.with(|c| c.borrow_mut().take()).unwrap_or_default()
    }

    /// fx3:arca — note a designed short form painted in place of the whole word.
    pub(super) fn note_short(cut: Cut) {
        SHORTS.with(|c| c.borrow_mut().push(cut));
    }

    /// Note, while the probe runs, a short form a face chose itself (it measures its words on
    /// its board and paints the short one as any text, so the kit cannot tell).
    pub fn short_form(full: &str, shown: &str) {
        if on() && full != shown {
            note_short(Cut {
                full: full.to_string(),
                shown: shown.to_string(),
                rect: egui::Rect::NOTHING,
                how: "short",
            });
        }
    }

    /// fx3:arca — the designed short forms (`<key>.short`, "Realim." for "Realimentación")
    /// painted since [`start`]: not cuts, but a word not read whole — a window that promises
    /// every word whole asks for none.
    pub fn take_shorts() -> Vec<Cut> {
        SHORTS.with(|c| std::mem::take(&mut *c.borrow_mut()))
    }

    thread_local! {
        /// fx/final — the cards painted while [`start_cards`] runs: each one's rect and its
        /// painter's clip.
        static CARDS: RefCell<Option<Vec<(egui::Rect, egui::Rect)>>> = const { RefCell::new(None) };
    }

    /// Start noting every card the kit paints (`kit::band::card`, the instruments' cards):
    /// its whole rect, edge included, and the clip it was painted in — so a test can ask
    /// that a view at its designed size shows each card whole, not only its words
    /// (fx/final: Tympanum's cards lost their foot while every word still read whole).
    pub fn start_cards() {
        CARDS.with(|c| *c.borrow_mut() = Some(Vec::new()));
    }

    /// The cards noted since [`start_cards`], as (rect, clip) (and stop noting them).
    pub fn take_cards() -> Vec<(egui::Rect, egui::Rect)> {
        CARDS.with(|c| c.borrow_mut().take()).unwrap_or_default()
    }

    /// Note a card painted at `rect` in a painter clipped to `clip`, while noting.
    pub fn card(rect: egui::Rect, clip: egui::Rect) {
        CARDS.with(|c| {
            if let Some(v) = c.borrow_mut().as_mut() {
                v.push((rect, clip));
            }
        });
    }
}

/// Note a cut text while the probe runs: `shown` is what was painted (`None`: nothing).
fn note_cut(text: &Text<'_>, shown: Option<&Galley>, rect: Rect) {
    if !probe::on() {
        return;
    }
    let full = resolve(text.src, text.caps);
    let (shown, how) = match shown {
        Some(g) => (g.text().to_string(), "elided"),
        None => (String::new(), "dropped"),
    };
    // An abbreviation that fits (`<key>.short`) is a designed form, not a cut (noted apart:
    // fx3:arca).
    if how == "elided" && !shown.contains('\u{2026}') && !full.trim().is_empty() {
        probe::note_short(probe::Cut {
            full,
            shown,
            rect,
            how: "short",
        });
        return;
    }
    if full.trim().is_empty() {
        return;
    }
    probe::note(probe::Cut {
        full,
        shown,
        rect,
        how,
    });
}

/// Paint `text` inside `rect` at scale `k`: fitted by its policy, aligned, never outside.
/// Returns `None` when nothing could be painted (the box is too small for an ellipsis).
pub fn paint(brush: &mut Brush, rect: Rect, text: &Text<'_>, k: f32) -> Option<Painted> {
    paint_face(brush, rect, text, k, Face::ROLE)
}

/// [`paint`] in a unit's lettering ([`Face`]).
pub fn paint_face(
    brush: &mut Brush,
    rect: Rect,
    text: &Text<'_>,
    k: f32,
    face: Face,
) -> Option<Painted> {
    let rotated = matches!(text.policy, Policy::Rotate90(_));
    let (w, h) = if rotated {
        (rect.height(), rect.width())
    } else {
        (rect.width(), rect.height())
    };
    let Some((g, shortened)) = brush.with_cache(|ctx, c| fit_face(ctx, c, text, k, w, face)) else {
        note_cut(text, None, rect);
        return None;
    };
    let size = g.size();
    // A box too short for the line is a layout bug; paint nothing rather than overlap.
    if size.y > h * 1.34 + 1.0 {
        note_cut(text, None, rect);
        return None;
    }
    if shortened {
        note_cut(text, Some(&g), rect);
    }
    let snap = |v: f32| brush.snap(v);
    if rotated {
        // Rotated by −90°: the galley's width runs up the box, its height across.
        let x = match text.align.x() {
            Align::Min => rect.left(),
            Align::Center => rect.center().x - size.y * 0.5,
            Align::Max => rect.right() - size.y,
        };
        let y = match text.align.y() {
            Align::Min => rect.top() + size.x,
            Align::Center => rect.center().y + size.x * 0.5,
            Align::Max => rect.bottom(),
        };
        let pos = Pos2::new(snap(x), snap(y));
        let painted =
            Rect::from_min_size(Pos2::new(pos.x, pos.y - size.x), Vec2::new(size.y, size.x));
        brush.text(pos, g, text.color, -std::f32::consts::FRAC_PI_2);
        return Some(Painted {
            rect: painted,
            shortened,
        });
    }
    let r = text.align.align_size_within_rect(size, rect);
    let pos = Pos2::new(snap(r.min.x), snap(r.min.y));
    let painted = Rect::from_min_size(pos, size);
    // A text whole but painted past its painter's clip (a card's, the window's) is read
    // cut all the same: noted while the probe runs (fxa — the integrator's find).
    // Wholly outside (scrolled away) is not seen at all, so not a cut.
    if probe::clipped_on()
        && brush.clip.intersects(painted)
        && !brush.clip.expand(1.0).contains_rect(painted)
    {
        probe::note(probe::Cut {
            full: resolve(text.src, text.caps),
            shown: g.text().to_string(),
            rect: painted,
            how: "clipped",
        });
    }
    brush.text(pos, g, text.color, 0.0);
    Some(Painted {
        rect: Rect::from_min_size(pos, size),
        shortened,
    })
}

/// r51:panels — `text` set along a line that starts at `foot` and rises at `angle` radians
/// from the horizontal (the routing matrix's column names at 60°, board 9), at most `len`
/// long (shortened by its policy). The line runs through the middle of the letters.
pub fn paint_along(
    brush: &mut Brush,
    foot: Pos2,
    len: f32,
    angle: f32,
    text: &Text<'_>,
    k: f32,
) -> Option<Painted> {
    let (g, shortened) = brush.with_cache(|ctx, c| fit_face(ctx, c, text, k, len, Face::ROLE))?;
    let size = g.size();
    // egui turns a galley round its top left by `rot` (clockwise for positive y down): a
    // rise is a negative turn.
    let rot = -angle;
    let (sin, cos) = rot.sin_cos();
    let half = size.y * 0.5;
    // The top left sits half the letters' height off the line, across it.
    let pos = foot + Vec2::new(sin * half, -cos * half);
    let along = Vec2::new(cos, sin) * size.x;
    let across = Vec2::new(-sin, cos) * size.y;
    let painted = Rect::from_points(&[pos, pos + along, pos + across, pos + along + across]);
    brush.text(pos, g, text.color, rot);
    Some(Painted {
        rect: painted,
        shortened,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `job` as it stood before round 41's fix (every first space split a value), word for
    /// word: a number and its unit are held to the very same job.
    fn legacy_job(s: &str, role: Role, k: f32, face: Face) -> LayoutJob {
        let mut j = LayoutJob::default();
        let format = |r: Role| {
            let font_id = match face.letters {
                _ if face.mono && matches!(role, Role::Value | Role::Hero) => r.mono_plain(k),
                Some((w, c)) if r == role => r.lettered(w, c, k),
                _ => r.font(k),
            };
            let extra = if r == role {
                face.tracking_milli as f32 * 0.001 * r.size() * k
            } else {
                0.0
            };
            TextFormat {
                font_id,
                extra_letter_spacing: r.tracking() * k + extra,
                color: Color32::PLACEHOLDER,
                valign: Align::BOTTOM,
                ..Default::default()
            }
        };
        match (role, s.split_once(' ')) {
            (Role::Value | Role::Hero, Some((num, unit))) if !unit.is_empty() => {
                j.append(num, 0.0, format(role));
                let mut f = format(Role::Label);
                if let Some(ink) = unit_ink(face) {
                    f.color = ink;
                }
                j.append(unit, super::UNIT_GAP * k, f);
            }
            _ => j.append(s, 0.0, format(role)),
        }
        j.wrap.max_rows = 1;
        j
    }

    /// Words a value or a choice shows (Nitor's Key, Sub follows; Off, Tonic; a pan's side).
    const WORDS: &[&str] = &[
        "The song's",
        "de la canción",
        "La",
        "Off",
        "Tonic",
        "On",
        "C sharp",
        "E flat",
        "Do sostenido",
        "The bass, an octave down",
        "La tónica de la canción",
        "Octave down",
        "L 50",
        "R 12",
        "C#4 major",
    ];

    /// Numbers with their units, as the units' formatters write them.
    const NUMBERS: &[&str] = &[
        "\u{2212}3.5 dB",
        "-12.5 dB",
        "+6.0 dB",
        "2.2 kHz",
        "250 ms",
        "+8 ct",
        "35 %",
        "1/4 note",
        ".5 s",
        "\u{b1}3 st",
        "\u{2212}\u{221e} dB",
        "\u{221e} s",
        "120.00 BPM",
        "4:1 ratio",
    ];

    /// The text of a job's section `i`.
    fn part(j: &LayoutJob, i: usize) -> &str {
        let r = &j.sections[i].byte_range;
        &j.text[r.start.0..r.end.0]
    }

    const ROLES: [Role; 2] = [Role::Value, Role::Hero];

    fn faces() -> [Face; 3] {
        [
            Face::ROLE,
            Face {
                letters: None,
                tracking_milli: 0,
                mono: true,
            },
            Face {
                letters: Some((crate::kit::skin::Weight::SemiBold, true)),
                tracking_milli: 40,
                mono: false,
            },
        ]
    }

    #[test]
    fn a_value_of_words_is_one_ink_whole() {
        let ink = crate::kit::tokens::current().get(crate::kit::Tok::TextDim);
        with_unit_ink(Some(ink), || {
            for s in WORDS {
                for role in ROLES {
                    for face in faces() {
                        let j = job(s, role, 1.0, face);
                        assert_eq!(j.text, *s);
                        assert_eq!(j.sections.len(), 1, "{s:?} in {role:?} split in two");
                        let f = &j.sections[0].format;
                        assert_eq!(f.color, Color32::PLACEHOLDER, "{s:?}: one ink");
                        let word = job("Off", role, 1.0, face);
                        assert_eq!(*f, word.sections[0].format, "{s:?}: the value's face");
                    }
                }
            }
        });
    }

    #[test]
    fn a_number_and_its_unit_split_as_before() {
        let ink = crate::kit::tokens::current().get(crate::kit::Tok::TextDim);
        for unit_ink in [None, Some(ink)] {
            with_unit_ink(unit_ink, || {
                for s in NUMBERS {
                    for role in ROLES {
                        for face in faces() {
                            for k in [1.0, 1.25, 2.0] {
                                let j = job(s, role, k, face);
                                assert_eq!(j.sections.len(), 2, "{s:?}: number and unit");
                                assert_eq!(j, legacy_job(s, role, k, face), "{s:?} moved");
                                let (num, unit) = s.split_once(' ').unwrap();
                                assert_eq!(part(&j, 0), num);
                                assert_eq!(part(&j, 1), unit);
                                // Every face dims the unit (round 44): the mono's too.
                                let want = unit_ink.unwrap_or(Color32::PLACEHOLDER);
                                assert_eq!(j.sections[1].format.color, want, "{s:?} {face:?}");
                            }
                        }
                    }
                }
            });
        }
    }

    #[test]
    fn a_number_joined_to_its_unit_stays_whole() {
        for s in ["2.2kHz", "+8ct", "35%", "\u{2212}3.5dB", "C", "R12", "L50"] {
            for role in ROLES {
                let j = job(s, role, 1.0, Face::ROLE);
                assert_eq!(j, legacy_job(s, role, 1.0, Face::ROLE), "{s:?} moved");
                assert_eq!(j.sections.len(), 1, "{s:?}");
            }
        }
    }

    #[test]
    fn a_label_is_never_split() {
        for s in WORDS.iter().chain(NUMBERS) {
            for role in [Role::Label, Role::Section, Role::Micro] {
                assert_eq!(job(s, role, 1.0, Face::ROLE).sections.len(), 1, "{s:?}");
            }
        }
    }
}

#[cfg(test)]
mod kilo_tests {
    use super::upper;

    #[test]
    fn capitals_keep_a_number_s_kilo_and_the_units() {
        assert_eq!(upper("1k 10k 2.5k"), "1k 10k 2.5k");
        assert_eq!(upper("100 hz"), "100 HZ");
        assert_eq!(upper("-6 dB"), "-6 dB");
        assert_eq!(upper("pink k"), "PINK K");
    }
}
