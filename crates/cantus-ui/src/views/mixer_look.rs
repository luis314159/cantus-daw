//! How the desk looks in round 39 (des-mixer's sheets, approved by the owner; the measured
//! spec is `docs/round39/design/des-mixer/README.md`): the palette the mixer derives from
//! the theme's tokens, the fader's law that the meter shares, each width mode's measures,
//! and the strip's parts as drawings — the body and its stripe, the groove, ticks and cap,
//! the two meter bars, the keys, the insert panel, the EQ thumbnail, the socket and the
//! frozen hatch. Pure painting: the strip (`mixer_strip`) decides the boxes and senses.
//!
//! **No new colour** (README, Tokens): every colour here is a theme token or a mix of two.

use super::layout::WidthMode;
use crate::kit::color::{mix, with_alpha};
use crate::kit::glyph_mixer::{self as mg, Ink, MGlyph};
use crate::kit::text::{self, Elide, Policy, Role, Text};
use crate::kit::{Brush, Fill, Style};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};

/// The mixer's colours: Slate's names (`base surface raised well edge lip line ink1–4
/// accent play rec solo clip auto meter_lo/mid/hi`), taken from the theme's tokens, and the
/// few mixes des-mixer names.
#[derive(Copy, Clone, Debug)]
pub(crate) struct Pal {
    pub dark: bool,
    pub base: Color32,
    pub surface: Color32,
    pub raised: Color32,
    pub well: Color32,
    pub well_hi: Color32,
    pub edge: Color32,
    pub lip: Color32,
    pub line: Color32,
    pub ink1: Color32,
    pub ink2: Color32,
    pub ink3: Color32,
    pub ink4: Color32,
    pub accent: Color32,
    pub play: Color32,
    pub rec: Color32,
    pub solo: Color32,
    pub clip: Color32,
    pub auto: Color32,
    pub meter_lo: Color32,
    pub meter_mid: Color32,
    pub meter_hi: Color32,
    /// `strip.panel = mix(surface, well, .45)`: the insert list's and the EQ's ground.
    pub panel: Color32,
    /// `strip.empty = mix(surface, base, .55)`.
    pub empty: Color32,
    /// `fader.groove = mix(well, edge, .55)`.
    pub groove: Color32,
    /// `meter.groove = mix(well, ink4, .22)`.
    pub meter_groove: Color32,
    /// `bar.track = mix(well, ink4, .35)`.
    pub bar_track: Color32,
    /// A lit M key: the kit's amber (round 48, the owner's board), or `ink2 (Night) / ink3
    /// (Paper)` with Settings ▸ Appearance ▸ *Mute on: Grey*.
    pub mute_on: Color32,
    /// The strip's light from above: its top colour (surface + 3.5 % ink 1).
    pub strip_top: Color32,
    /// The fader cap's three stops, top to bottom (the flat cap, when the atlas is full).
    pub fcap: [Color32; 3],
    /// The drawn cap's metal, lit to shaded (round 43, `polish`: the theme's `fcap_*`, the
    /// strip's brightest neutrals, as the kit's faders wear them).
    pub metal: [Color32; 3],
    /// The light a cap's edges catch.
    pub catch: Color32,
    /// The shadow a cap casts on the strip.
    pub cap_shadow: Color32,
    /// The index engraved on an unchosen strip's cap.
    pub cap_index: Color32,
    /// A key's letter on a lit key.
    pub on_ink: Color32,
    /// The selection's tint over a selected strip's body (clear in Slate; r39:lapis2).
    pub sel_tint: Color32,
    /// r51:desk — what is cut into the body: the plate, the fader's slot, the ticks.
    pub sunk: crate::kit::desk_tokens::Sunk,
}

impl Pal {
    /// A compressor's live reduction written on `ground`: the solo colour, moved in lightness
    /// only as far as 4.5:1 asks (round 51: the meter's hot colour is a lamp's, and read
    /// under 4.5:1 as words in the light themes).
    pub fn reading(&self, ground: Color32) -> Color32 {
        crate::kit::color::ensure_contrast(self.solo, ground, 4.5)
    }

    pub fn of(s: &Style) -> Pal {
        let t = &s.t;
        let dark = t.dark;
        let base = t.panel;
        let surface = t.strip;
        let well = t.well;
        let ink1 = t.text;
        let ink3 = t.placeholder;
        let ink4 = mg::ink4(s);
        let edge = crate::kit::color::opaque(t.inner_shadow);
        let raised = if dark { t.deck_title } else { t.header_cell };
        let meter_lo = t.meter_low;
        let meter_hi = t.meter_high;
        // r45:polish — in a unit's own skin (an instrument's editor: Chorda's sources,
        // Tympanum's kits) the dim and quiet inks are held at 4.5:1 on every ground this look
        // paints words on: on their brown cards they read 4.0–4.4:1 («today's model»,
        // «On disk», «38»). The mixer's plain look is the theme's, unchanged.
        let (ink2, ink3) = if s.skin.key == crate::kit::skin::PLAIN.key {
            (t.text_dim, ink3)
        } else {
            let grounds = [surface, raised, well, mix(surface, well, 0.45), base];
            (
                crate::kit::color::ensure_contrast_all(t.text_dim, &grounds, 4.5),
                crate::kit::color::ensure_contrast_all(ink3, &grounds, 4.5),
            )
        };
        Pal {
            dark,
            base,
            surface,
            raised,
            well,
            well_hi: mix(well, ink1, 0.03),
            edge,
            lip: crate::kit::color::opaque(t.lip),
            line: t.grid_bar,
            ink1,
            ink2,
            ink3,
            ink4,
            accent: t.highlight,
            play: t.led,
            rec: t.danger,
            solo: t.meter_high,
            clip: t.meter_clip,
            auto: t.hue_mod,
            meter_lo,
            meter_mid: mix(meter_lo, meter_hi, 0.5),
            meter_hi,
            panel: mix(surface, well, 0.45),
            empty: mix(surface, base, 0.55),
            groove: mix(well, edge, 0.55),
            meter_groove: mix(well, ink4, 0.22),
            // The track of a value bar: the range's shape, 3:1 on what it lies on (round 44's
            // second review: Chorda's and Tympanum's tracks were 1.01:1 on their panels in
            // Night — a lone dot, no track).
            bar_track: crate::kit::color::ensure_contrast_all(
                mix(well, ink4, 0.35),
                &[base, surface, t.deck],
                3.0,
            ),
            // r40:look — lit in colour unless the owner's setting says grey; r48:desk: the
            // colour is the amber of the owner's board 3.
            mute_on: crate::views::owner_look::mute_fill(
                if dark { t.text_dim } else { ink3 },
                if s.skin.key == crate::kit::skin::PLAIN.key {
                    crate::kit::desk_tokens::of(t).badge_mute
                } else {
                    t.highlight // a unit's own skin keeps its accent
                },
            ),
            strip_top: if dark {
                mix(surface, ink1, 0.035)
            } else {
                mix(surface, t.light, 0.3)
            },
            fcap: if dark {
                [
                    mix(raised, ink1, 0.15),
                    mix(raised, ink1, 0.07),
                    mix(raised, ink1, 0.03),
                ]
            } else {
                [
                    t.light,
                    mix(t.light, surface, 0.3),
                    mix(surface, edge, 0.25),
                ]
            },
            metal: if dark {
                [t.fcap_hi, t.fcap_mid, t.fcap_lo]
            } else {
                [
                    t.light,
                    mix(t.light, surface, 0.3),
                    mix(surface, edge, 0.25),
                ]
            },
            catch: if dark {
                mix(t.fcap_hi, t.light, 0.6)
            } else {
                t.light
            },
            cap_shadow: if dark {
                t.dark_shade
            } else {
                crate::kit::color::opaque(t.drop)
            },
            cap_index: if dark { mix(edge, t.ink, 0.4) } else { t.text },
            on_ink: if dark { t.ink } else { t.light },
            sel_tint: t.selection_tint,
            sunk: crate::kit::desk_tokens::of(t)
                .face(
                    None,
                    crate::kit::desk_tokens::TrackColour::Band,
                    crate::kit::desk_tokens::Touch::Rest,
                )
                .sunk,
        }
    }

    /// A strip's colour as its stripe wears it: the user's colour at `k` over the base (on
    /// Paper pulled toward ink first, so it reads on light ground).
    pub fn hue(&self, c: Color32, k: f32) -> Color32 {
        let c = if self.dark {
            c
        } else {
            mix(c, self.ink1, 0.18)
        };
        mix(self.base, c, k)
    }

    /// The stripe at a strip's head in its colour `c` at `k` ([`Self::hue`]), read on what it
    /// sits on: a strip's top at rest and a selected strip's body (round 39, `fix2`). On a
    /// light theme taken down in lightness (hue and saturation kept) until it reads at 3:1 on
    /// both (WCAG 1.4.11), as `kit::color::track_mark` holds the track's other marks; a dark
    /// theme's stripe is [`Self::hue`] as it was. A muted or silenced strip's dimmed stripe
    /// (`k` under 0.5) says that state and is left as it is.
    pub fn stripe(&self, c: Color32, k: f32) -> Color32 {
        let on = if k >= 1.0 { c } else { self.hue(c, k) };
        if self.dark || k < 0.5 {
            return on;
        }
        let grounds = [self.strip_top, self.surface, self.selected(c)];
        type Seen = (Color32, [Color32; 3], Color32);
        thread_local! {
            static SEEN: std::cell::RefCell<Vec<Seen>> = const { std::cell::RefCell::new(Vec::new()) };
        }
        SEEN.with(|v| {
            let mut v = v.borrow_mut();
            if let Some((_, _, out)) = v.iter().find(|(k, g, _)| *k == on && *g == grounds) {
                return *out;
            }
            let out = crate::kit::color::ensure_contrast_all(on, &grounds, 3.0);
            if v.len() >= 64 {
                v.clear();
            }
            v.push((on, grounds, out));
            out
        })
    }

    /// The selected strip's body: `mix(surface, hue, .13)` (Paper .14).
    /// Through the theme's selection tint (none in Slate; r39:lapis2).
    pub fn selected(&self, c: Color32) -> Color32 {
        // Round 43, `polish` (the look plan): a chosen strip is not flooded — its colour a
        // touch, the lapis at a little over half; its outline and its lit head say the rest.
        let body = mix(self.surface, c, if self.dark { 0.10 } else { 0.12 });
        crate::kit::color::selected_fill(body, self.sel_tint, 0.55)
    }

    /// r48:desk — the colour of a lit M, whatever *Mute on* says (its preview).
    pub fn mute_on_colour(&self, s: &Style) -> Color32 {
        crate::kit::desk_tokens::of(&s.t).badge_mute
    }

    /// r48:desk — this palette on a strip's own body (ADR 0184): the body in the strip's
    /// colour `hue` as strongly as the user's *Track colour* says, lifted when `chosen`, and
    /// every ink read on it. A high-contrast theme's strips keep the theme's own.
    pub fn strip(&self, s: &Style, hue: Option<Color32>, chosen: bool) -> Pal {
        use crate::kit::desk_tokens::{self, Touch, TrackColour};
        let t = &s.t;
        let level = if t.system.recessed() {
            desk_tokens::track_colour()
        } else {
            TrackColour::Band
        };
        let touch = if chosen { Touch::Selected } else { Touch::Rest };
        let desk = desk_tokens::of(t);
        let f = desk.strip_face(hue.map(|h| desk.hue(h)), level, touch);
        Pal {
            surface: f.fill,
            strip_top: f.fill,
            empty: f.fill,
            panel: mix(f.fill, self.well, 0.45),
            ink1: f.text,
            ink2: f.ink,
            ink3: f.quiet,
            ink4: f.mark,
            sunk: f.sunk,
            ..*self
        }
    }
}

/// The fader's law, which the meter beside it shares so one tick reads both: the fraction
/// of the travel from the top for each mark (README, "The fader's law").
pub(crate) mod law {
    const LAW: [(f32, f32); 9] = [
        (6.0, 0.0),
        (0.0, 0.16),
        (-6.0, 0.31),
        (-12.0, 0.45),
        (-18.0, 0.56),
        (-24.0, 0.65),
        (-36.0, 0.79),
        (-48.0, 0.88),
        (cantus_core::MIN_GAIN_DB, 1.0),
    ];
    /// The ticks: +6, 0, −6, −12, −18, −24, −36, −48.
    pub const TICKS: [f32; 8] = [6.0, 0.0, -6.0, -12.0, -18.0, -24.0, -36.0, -48.0];

    /// Where `db` sits on the travel, 0 at the top … 1 at the foot.
    pub fn frac(db: f32) -> f32 {
        if db >= LAW[0].0 {
            return 0.0;
        }
        for w in LAW.windows(2) {
            let ((a, fa), (b, fb)) = (w[0], w[1]);
            if db >= b {
                return fa + (fb - fa) * (a - db) / (a - b);
            }
        }
        1.0
    }

    /// The level at `f` of the travel (the inverse of [`frac`]); the foot is silence.
    pub fn db_at(f: f32) -> f32 {
        let f = f.clamp(0.0, 1.0);
        if f >= 1.0 {
            return cantus_core::MIN_GAIN_DB;
        }
        for w in LAW.windows(2) {
            let ((a, fa), (b, fb)) = (w[0], w[1]);
            if f <= fb {
                let db = a + (b - a) * (f - fa) / (fb - fa);
                return db.max(cantus_core::MIN_GAIN_DB);
            }
        }
        cantus_core::MIN_GAIN_DB
    }
}

/// A strip's measures across, in points from its left edge (README, "Fader and meter
/// geometry"): the groove's centre, the cap, the meter's left and each bar's width.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct Geom {
    pub groove_x: f32,
    pub cap: egui::Vec2,
    pub meter_x: f32,
    pub bar_w: f32,
    /// Between the meter's two bars.
    pub gap: f32,
}

pub(crate) fn geom(mode: WidthMode, master: bool) -> Geom {
    // r48:desk — the owner's boards 3 and 4: the groove, the cap's width, the meter's two
    // bars and their gap; *Studio — line* is low and wide, the other caps as they were.
    let line = crate::kit::fader::cap() == crate::kit::fader::FaderCap::StudioLine;
    let (gx, cw, ch, mx, mw, gap) = match (mode, master) {
        // Round 43, `polish`: the caps a solid block, as tall as wide (were 16 × 10, 22 × 13
        // and 26 × 14); with its
        // 1-px rim a cap's half stays within the travel's 10-pt overhang (`layout::OVERHANG`),
        // so at either end it never reaches the row beside the fader.
        // r51:desk — board «Calma que se lee» (`mixer51.py`): the meter one readable stereo
        // pair (2 × 5.5 wide, 2 × 4.5 compact, the master 2 × 7; were 3, 3 and 5–9 with a
        // gap of 3), the slot moved so its ticks fit to its left.
        (WidthMode::Compact, false) => (10.0, 14.0, 22.0, 19.0, 4.5, 1.0),
        (WidthMode::Wide, false) => (24.0, 18.0, 32.0, 38.0, 5.5, 1.0),
        (WidthMode::Xl, false) => (30.0, 22.0, 32.0, 62.0, 7.0, 1.0),
        (WidthMode::Compact, true) => (16.0, 16.0, 22.0, 30.0, 7.0, 1.0),
        (WidthMode::Wide, true) => (30.0, 18.0, 32.0, 52.0, 7.0, 1.0),
        (WidthMode::Xl, true) => (50.0, 22.0, 32.0, 90.0, 9.0, 1.0),
    };
    let cap = match (line, mode) {
        (false, _) => vec2(cw, ch),
        // (With its 1-px rim: 18 × 14, 24 × 14.)
        (true, WidthMode::Compact) => vec2(16.0, 13.0),
        (true, WidthMode::Wide) => vec2(22.0, 13.0),
        (true, WidthMode::Xl) => vec2(26.0, 15.0),
    };
    Geom {
        groove_x: gx,
        cap,
        meter_x: mx,
        bar_w: mw,
        gap,
    }
}

/// r51:auto — [`geom`] at one of the desk's widths (the boards of `mezclador-espacio.md`):
/// Compact and Wide with room, and a docked Large's fader in its column of
/// [`super::strip::MIX`] points (the master's of [`super::strip::MIX_MASTER`]).
pub(crate) fn geom_at(step: super::width::Step, master: bool) -> Geom {
    use super::width::Step;
    let g = geom(step.parts(), master);
    let line = crate::kit::fader::cap() == crate::kit::fader::FaderCap::StudioLine;
    let (groove_x, meter_x, bar_w) = match (step, master) {
        (Step::CompactRoomy, false) => {
            let w = if line { 20.0 } else { 18.0 };
            return Geom {
                groove_x: 16.0,
                cap: vec2(w, g.cap.y),
                meter_x: 29.0,
                bar_w: 5.0,
                ..g
            };
        }
        (Step::WideRoomy, false) => (35.5, 52.5, 7.0),
        (Step::Beside | Step::BesideRoomy, false) => (23.0, 38.0, 6.0),
        (Step::Beside | Step::BesideRoomy, true) => (34.0, 51.0, 7.0),
        _ => return g,
    };
    Geom {
        groove_x,
        meter_x,
        bar_w,
        ..g
    }
}

/// The master's width.
pub(crate) fn master_w(mode: WidthMode) -> f32 {
    match mode {
        // r48:desk — one strip and a half (the owner's board 4).
        // r51:desk — 54 (board «Calma que se lee»): its loudness in one line at 11 pt.
        WidthMode::Compact => 54.0,
        WidthMode::Wide => 93.0,
        WidthMode::Xl => 144.0,
    }
}

/// The weights des-mixer sets type in.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum W {
    Regular,
    Medium,
    SemiBold,
}

/// A text in des-mixer's terms: `size` points in weight `w`, as one of the kit's roles
/// scaled (Slate: Label is Regular 11, Control Medium 12, Section SemiBold 11).
pub(crate) fn words(s: &str, size: f32, w: W, color: Color32, k: f32) -> (Text<'_>, f32) {
    let (role, base) = match w {
        W::Regular => (Role::Label, 11.0),
        W::Medium => (Role::Control, 12.0),
        W::SemiBold => (Role::Section, 11.0),
    };
    (Text::new(s, role, color).caps(false), k * size / base)
}

/// Paint `s` with its baseline at `y`, anchored at `x` by `align` (left, centre or right),
/// at most `room` wide (then the ellipsis, never a glyph cut). Returns its width.
#[allow(clippy::too_many_arguments)]
pub(crate) fn say(
    b: &mut Brush,
    st: &Style,
    s: &str,
    x: f32,
    y: f32,
    align: Align2,
    room: f32,
    size: f32,
    w: W,
    color: Color32,
) -> f32 {
    if s.is_empty() || room <= 1.0 {
        return 0.0;
    }
    let (t, k) = words(s, size, w, color, st.tk());
    let t = t
        .align(Align2([align.x(), egui::Align::Center]))
        .policy(Policy::Elide(Elide::End));
    // The line's box at the style's scale, as its words are set (`words` scales them by
    // `st.tk()`): at a unit's 200 % a box of the 100 % height was too short for the line
    // and `text::paint` dropped it (fx/final: Chorda's and Tympanum's labels gone at 200 %).
    let h = size * 1.6 * st.tk();
    let cy = y - size * 0.36 * st.k;
    let left = match align.x() {
        egui::Align::Min => x,
        egui::Align::Center => x - room * 0.5,
        egui::Align::Max => x - room,
    };
    let r = Rect::from_min_max(pos2(left, cy - h * 0.5), pos2(left + room, cy + h * 0.5));
    text::paint(b, r, &t, k).map_or(0.0, |p| p.rect.width())
}

/// How wide `s` is set at `size` in `w`.
pub(crate) fn width_of(ctx: &egui::Context, st: &Style, s: &str, size: f32, w: W) -> f32 {
    let (t, k) = words(s, size, w, st.t.text, st.tk());
    text::measure(ctx, &t, k).x
}

/// A square outline a point wide inside `r`, on the pixel grid when `r` is.
pub(crate) fn outline(b: &mut Brush, r: Rect, col: Color32) {
    let w = crate::kit::baked::hairline(b);
    for side in [
        Rect::from_min_max(r.min, pos2(r.right(), r.top() + w)),
        Rect::from_min_max(pos2(r.left(), r.bottom() - w), r.max),
        Rect::from_min_max(
            pos2(r.left(), r.top() + w),
            pos2(r.left() + w, r.bottom() - w),
        ),
        Rect::from_min_max(
            pos2(r.right() - w, r.top() + w),
            pos2(r.right(), r.bottom() - w),
        ),
    ] {
        b.rect(side, Fill::Solid(col));
    }
}

/// A key's box (a desk has two a strip): its corners rounded by 3, a point wide.
pub(crate) fn key_box(b: &mut Brush, key: Rect, col: Color32) {
    crate::kit::baked::rrect_line(b, key, 3.0, col);
}

/// The strip's body: square (round 43, `polish`: the desk is one slab), lit from above
/// (surface + 3.5 % ink 1 at the top, surface from 35 % down) — or a flat fill (selected,
/// empty).
pub(crate) fn body(b: &mut Brush, r: Rect, p: &Pal, flat: Option<Color32>) {
    let r = b.snap_rect(r);
    match flat {
        Some(c) => b.rect(r, Fill::Solid(c)),
        None => {
            let stops = [(0.0, p.strip_top), (0.35, p.surface), (1.0, p.surface)];
            b.rect(r, Fill::Stops(&stops));
        }
    }
}

/// The joint between two butted strips: a 1-px line down a strip's right edge (round 48:
/// the panel's shade, the owner's board 4).
pub(crate) fn joint(b: &mut Brush, s: &Style, r: Rect) {
    let r = b.snap_rect(r);
    let px = b.px();
    b.rect(
        Rect::from_min_max(pos2(r.right() - px, r.top()), r.max),
        Fill::Solid(crate::kit::desk_tokens::of(&s.t).joint),
    );
}

/// The stripe at the strip's top, 3 high, in the strip's colour.
pub(crate) fn stripe(b: &mut Brush, r: Rect, c: Color32) {
    let r = b.snap_rect(Rect::from_min_size(r.min, vec2(r.width(), 3.0)));
    b.rect(r, Fill::Solid(c));
}

/// The fader's groove (round 43, `polish`: a slot cut into the strip, no longer a flat
/// bar): 4 px, `fader.groove` taken toward the edge, 3 past each end of the travel; its
/// upper and left walls in shade, its lower lip and right wall catching the light.
pub(crate) fn groove(b: &mut Brush, gx: f32, top: f32, bot: f32, p: &Pal) {
    let px = b.px();
    let r = b.snap_rect(Rect::from_min_max(
        pos2(gx - 2.0, top - 3.0),
        pos2(gx + 2.0, bot + 3.0),
    ));
    b.rrect(r, 2.0, Fill::Solid(mix(p.groove, p.edge, 0.15)));
    // The walls: the left in shade, the right lit.
    b.rect(
        Rect::from_min_size(pos2(r.left(), r.top() + 2.0), vec2(px, r.height() - 4.0)),
        Fill::Solid(with_alpha(p.edge, 0.8)),
    );
    b.rect(
        Rect::from_min_size(
            pos2(r.right() - px, r.top() + 2.0),
            vec2(px, r.height() - 4.0),
        ),
        Fill::Solid(with_alpha(p.lip, 0.55)),
    );
    // The lip at the foot.
    b.rect(
        Rect::from_min_size(
            pos2(r.left() + 1.0, r.bottom() - px),
            vec2(r.width() - 2.0, px),
        ),
        Fill::Solid(with_alpha(p.lip, 0.7)),
    );
}

/// r51:desk — a desk fader's slot (the owner's board «Calma que se lee», `fader_slot`): cut
/// 4 pt wide into the strip's own colour, 2 past each end of the travel, its lip in the
/// light under its foot. Round 48's was one quiet light line.
pub(crate) fn desk_slot(b: &mut Brush, gx: f32, top: f32, bot: f32, p: &Pal) {
    let r = b.snap_rect(Rect::from_min_max(
        pos2(gx - 2.0, top - 2.0),
        pos2(gx + 2.0, bot + 2.0),
    ));
    b.rrect(r, 2.0, Fill::Solid(p.sunk.slot));
    let lip = Rect::from_min_size(pos2(r.left(), r.bottom()), vec2(r.width(), 1.0));
    b.rect(b.snap_rect(lip), Fill::Solid(p.sunk.lip));
}

/// r51:desk — the desk's scale: six marks, the 0 dB one the long, brighter one.
pub(crate) const DESK_TICKS: [(f32, &str); 6] = [
    (6.0, "+6"),
    (0.0, "0"),
    (-6.0, "\u{2212}6"),
    (-12.0, "\u{2212}12"),
    (-24.0, "\u{2212}24"),
    (-48.0, "\u{2212}48"),
];

/// r51:desk — the scale's ticks to the left of the slot at `gx`, always shown (board «Calma
/// que se lee»): `len` long (4, Compact 3), 0 dB 3 longer, a point thick (0 dB 1.4) in the
/// body's [`crate::kit::desk_tokens::Sunk`] inks. Returns where the longest tick starts.
pub(crate) fn desk_ticks(b: &mut Brush, gx: f32, top: f32, bot: f32, len: f32, p: &Pal) -> f32 {
    let x1 = gx - 5.0;
    for (d, _) in DESK_TICKS {
        let zero = d == 0.0;
        let y = top + (bot - top) * law::frac(d);
        let (w, h, c) = if zero {
            (len + 3.0, 1.4, p.sunk.zero)
        } else {
            (len, 1.0, p.sunk.tick)
        };
        let r = Rect::from_min_max(pos2(x1 - w, y - h * 0.5), pos2(x1, y + h * 0.5));
        b.rect(b.snap_rect(r), Fill::Solid(c));
    }
    x1 - len - 3.0
}

/// r51:desk — the scale's numbers once on the desk, on the master (board «Calma que se
/// lee»): Regular 11 in ink 2, right-aligned at `right`, each on its tick.
pub(crate) fn desk_numbers(b: &mut Brush, st: &Style, right: f32, top: f32, bot: f32, p: &Pal) {
    for (d, s) in DESK_TICKS {
        let y = (top + (bot - top) * law::frac(d)).round() + 4.0;
        say(
            b,
            st,
            s,
            right,
            y,
            Align2::RIGHT_BOTTOM,
            22.0,
            11.0,
            W::Regular,
            p.ink2,
        );
    }
}

/// r48:desk — a strip's EQ as the owner's board 3 draws it: one line on the strip, no panel
/// and no fill (an EQ that shapes nothing lies flat).
pub(crate) fn eq_line(
    b: &mut Brush,
    r: Rect,
    db: &[f32],
    shaped: bool,
    ink: Color32,
    pts: &mut Vec<Pos2>,
) {
    let mid = r.center().y;
    // ±12 dB fill the row's half.
    let k = (r.height() * 0.5 - 0.5) / 12.0;
    let n = db.len().max(2);
    pts.clear();
    for (i, d) in db.iter().enumerate() {
        let y = if shaped { mid - d * k } else { mid };
        pts.push(pos2(
            r.left() + r.width() * i as f32 / (n - 1) as f32,
            y.clamp(r.top(), r.bottom()),
        ));
    }
    if pts.len() >= 2 {
        b.polyline(pts, 1.0, ink);
    }
}

/// r51:auto — a strip's EQ where it has a well of its own (a docked Large, the board of
/// `mezclador-espacio.md`): the curve over its 0 dB line, cut into the strip's own colour.
pub(crate) fn eq_well(
    b: &mut Brush,
    r: Rect,
    db: &[f32],
    shaped: bool,
    p: &Pal,
    ink: Color32,
    pts: &mut Vec<Pos2>,
) {
    crate::kit::baked::rrect(b, b.snap_rect(r), 3.0, p.sunk.plate);
    let mid = r.center().y;
    let zero = Rect::from_min_max(
        pos2(r.left() + 4.0, mid - 0.5),
        pos2(r.right() - 4.0, mid + 0.5),
    );
    if !shaped {
        // Flat: the line itself, quiet but there.
        b.rect(b.snap_rect(zero), Fill::Solid(p.ink3));
        return;
    }
    b.rect(b.snap_rect(zero), Fill::Solid(p.sunk.tick));
    // ±12 dB fill the well's half; a cut deeper than that leaves by its foot.
    let inner = r.shrink2(vec2(4.0, 4.0));
    curve(b, inner, inner.height() * 0.5 / 12.0, db, 1.4, ink, pts);
}

/// r51:auto — [`eq_line`] on a Wide strip with room: on the strip, no well, at a docked
/// Large's scale ([`super::layout::EQ_PER_DB`]) where its row has its 28 points, ±12 dB in the
/// 12 it keeps on a short desk; what the row does not hold leaves by its foot.
pub(crate) fn eq_line_scaled(
    b: &mut Brush,
    r: Rect,
    db: &[f32],
    shaped: bool,
    ink: Color32,
    pts: &mut Vec<Pos2>,
) {
    if shaped {
        let least = (r.height() * 0.5 - 0.5) / 12.0;
        let grown = ((r.height() - 12.0) / super::layout::EQ_GROWS).clamp(0.0, 1.0);
        let k = least + (super::layout::EQ_PER_DB - least) * grown;
        curve(b, r, k, db, 1.2, ink, pts);
    } else {
        eq_line(b, r, db, shaped, ink, pts);
    }
}

/// r51:auto — an EQ's curve in `r` at `k` points a dB, 0 dB in its middle: held at its top,
/// cut at its foot.
fn curve(
    b: &mut Brush,
    inner: Rect,
    k: f32,
    db: &[f32],
    width: f32,
    ink: Color32,
    pts: &mut Vec<Pos2>,
) {
    let mid = inner.center().y;
    let n = db.len().max(2);
    pts.clear();
    for (i, d) in db.iter().enumerate() {
        let y = mid - d * k;
        if y > inner.bottom() {
            if pts.len() >= 2 {
                b.polyline(pts, width, ink);
            }
            pts.clear();
            continue;
        }
        pts.push(pos2(
            inner.left() + inner.width() * i as f32 / (n - 1) as f32,
            y.max(inner.top()),
        ));
    }
    if pts.len() >= 2 {
        b.polyline(pts, width, ink);
    }
}

/// The scale's ticks at `tx`: 0 dB 3 px in ink 3, the others 2 px `mix(ink4, base, .25)`.
pub(crate) fn ticks(b: &mut Brush, tx: f32, top: f32, bot: f32, p: &Pal) {
    let px = b.px();
    for d in law::TICKS {
        let y = b.snap(top + (bot - top) * law::frac(d));
        let (w, c) = if d == 0.0 {
            (3.0, p.ink3)
        } else {
            (2.0, mix(p.ink4, p.base, 0.25))
        };
        b.rect(
            Rect::from_min_size(pos2(b.snap(tx), y), vec2(w, px)),
            Fill::Solid(c),
        );
    }
}

/// The cap at `y` (its centre line): a 1-px `edge`, the `fcap` gradient, two grip lines
/// when it is tall enough, the centre line (ink 1, or the strip's colour when selected).
pub(crate) fn cap_flat(
    b: &mut Brush,
    gx: f32,
    y: f32,
    size: egui::Vec2,
    p: &Pal,
    centre: Color32,
    hot: bool,
) {
    let (hw, hh) = (size.x * 0.5, (size.y * 0.5).floor());
    let y = b.snap(y);
    let outer = Rect::from_min_max(
        pos2(gx - hw - 1.0, y - hh - 1.0),
        pos2(gx + hw + 1.0, y + hh + 1.0),
    );
    // (Round 43: drawn only when the atlas has no room for the hand-drawn caps.)
    b.rrect(b.snap_rect(outer), 2.5, Fill::Solid(p.edge));
    let inner = Rect::from_min_max(pos2(gx - hw, y - hh), pos2(gx + hw, y + hh));
    let f = if hot {
        [
            mix(p.fcap[0], p.ink1, 0.08),
            mix(p.fcap[1], p.ink1, 0.08),
            mix(p.fcap[2], p.ink1, 0.08),
        ]
    } else {
        p.fcap
    };
    let stops = [(0.0, f[0]), (0.5, f[1]), (1.0, f[2])];
    b.rrect(b.snap_rect(inner), 2.0, Fill::Stops(&stops));
    let grip = mix(p.fcap[1], p.edge, 0.55);
    let px = b.px();
    if size.y >= 11.0 {
        for gy in [y - hh + 2.0, y + hh - 2.0] {
            b.rect(
                Rect::from_min_size(pos2(gx - hw + 4.0, gy), vec2(size.x - 8.0, px)),
                Fill::Solid(grip),
            );
        }
    }
    b.rect(
        Rect::from_min_size(pos2(gx - hw + 2.0, y), vec2(size.x - 4.0, px)),
        Fill::Solid(centre),
    );
}

/// The cap the appearance chose (*Faders*: the theme's, Classic, Metal — `kit::fader::cap`)
/// at `y` on `host`: the desk's own [`cap`] for the theme's, else the kit's chosen face in
/// the same footprint (beta.14: the desk drew its own whatever was chosen). A selected
/// strip (`centre` is its colour) lights the chosen cap as the kit's faders do.
#[allow(clippy::too_many_arguments)]
pub(crate) fn fader_cap(
    b: &mut Brush,
    gx: f32,
    y: f32,
    size: egui::Vec2,
    p: &Pal,
    centre: Color32,
    hot: bool,
    host: crate::kit::fader::Host,
    hue: Option<Color32>,
) {
    use crate::kit::fader;
    let with = fader::cap();
    let r = b.snap_rect(Rect::from_center_size(pos2(gx, b.snap(y)), size));
    let st = crate::kit::State {
        hovered: hot,
        lit: centre != p.ink1,
        ..crate::kit::State::REST
    };
    // The mixer's own designs (round 43): drawn by hand in `mixer_cap`; Metal too, on the
    // desk its polished silver (the look plan), where a unit keeps the kit's.
    if with.desk_only() || with == fader::FaderCap::Metal {
        let (hw, hh) = (size.x * 0.5, (size.y * 0.5).floor());
        let yy = b.snap(y);
        let outer = b.snap_rect(Rect::from_min_max(
            pos2(gx - hw - 1.0, yy - hh - 1.0),
            pos2(gx + hw + 1.0, yy + hh + 1.0),
        ));
        if !super::cap::paint(b, outer, p, centre, hot, with, hue) {
            cap_flat(b, gx, y, size, p, centre, hot);
        }
    } else if !fader::paint_chosen_cap(b, r, &Style::current(), st, with) {
        cap_flat(b, gx, y, size, p, centre, hot);
    }
    fader::note(host, r, with);
}

/// What a meter shows: two levels and their held peaks in dB, or nothing (stopped).
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct Bars {
    pub level: [f32; 2],
    pub hold: [f32; 2],
}

/// The two bars on the fader's law (README, Meter): grooves `meter.groove`; green to −12,
/// yellow-green to −3, amber to 0, `clip` above; the held peak 1 px; the clip cell 8 above
/// the travel, lit `clip` once the strip went over. Stopped: the grooves alone. `dim`: a
/// muted strip's meter at 38 %.
#[allow(clippy::too_many_arguments)]
pub(crate) fn meter(
    b: &mut Brush,
    mx: f32,
    top: f32,
    bot: f32,
    bw: f32,
    bars: Option<Bars>,
    clipped: bool,
    dim: bool,
    p: &Pal,
) {
    let gap = 1.0;
    // Round 43, `polish` (delivery C): the two bars in one recessed well, visible at rest —
    // its walls, its lip, and each bar's zones shown faintly before any signal fills them.
    {
        let px = b.px();
        let well = b.snap_rect(Rect::from_min_max(
            pos2(mx - 1.0, top - 4.0),
            pos2(mx + 2.0 * bw + gap + 1.0, bot + 4.0),
        ));
        b.rrect(well, 1.5, Fill::Solid(mix(p.meter_groove, p.edge, 0.45)));
        b.vline(
            well.left() + 0.5 * px,
            well.top() + 1.5,
            well.bottom() - 1.5,
            px,
            with_alpha(p.edge, 0.9),
        );
        b.hline(
            well.left() + 1.0,
            well.right() - 1.0,
            well.bottom() - 0.5 * px,
            px,
            with_alpha(p.lip, 0.7),
        );
        b.vline(
            well.right() - 0.5 * px,
            well.top() + 1.5,
            well.bottom() - 1.5,
            px,
            with_alpha(p.lip, 0.45),
        );
    }
    for k in 0..2 {
        let x = mx + k as f32 * (bw + gap);
        let r = Rect::from_min_max(pos2(x, top - 3.0), pos2(x + bw, bot + 3.0));
        b.rrect(b.snap_rect(r), 1.0, Fill::Solid(p.meter_groove));
    }
    // Round 43, `polish` (the look plan): at rest the meter is its well alone — no zones
    // tinted, no idle clip cell; colour is spent on a signal. The clip cell lights when it
    // has clipped.
    meter_fill(b, (mx, bw, gap), (top, bot), bars, Some(clipped), dim, p);
}

/// r51:desk — a desk strip's meter (the owner's board «Calma que se lee», 2026-12-21;
/// `mixer51.py`, `meter_bars`): one stereo meter in a recessed well (the theme's meter
/// ground, a point round the bars), its two bars on the fader's law with `gap` between, a
/// held peak 1.5 pt tall on each, and the clip lamp over the well — the well's own colour
/// at rest, lit once the strip went over. Round 48's were two bare 3-pt bars.
#[allow(clippy::too_many_arguments)]
pub(crate) fn desk_meter(
    b: &mut Brush,
    s: &Style,
    (mx, bw, gap): (f32, f32, f32),
    (top, bot): (f32, f32),
    bars: Option<Bars>,
    clipped: bool,
    dim: bool,
    p: &Pal,
) {
    let w = 2.0 * bw + gap;
    // (Square: a 1.5-pt corner on a well this tall is not seen, and two triangles are
    // cheaper than a rounded one's fan, 64 strips over.)
    let well = Rect::from_min_max(pos2(mx - 1.0, top - 1.0), pos2(mx + w + 1.0, bot + 1.0));
    b.rect(b.snap_rect(well), Fill::Solid(s.t.meter_well));
    let lamp = Rect::from_min_size(pos2(mx - 1.0, top - 7.0), vec2(w + 2.0, 4.0));
    let lit = if clipped { p.clip } else { s.t.meter_well };
    crate::kit::baked::rrect(b, b.snap_rect(lamp), 1.0, lit);
    meter_fill(b, (mx, bw, gap), (top, bot), bars, None, dim, p);
}

/// What a meter's two bars show (see [`meter`]).
/// `cell`: the old meter's clip cell and its bars 3 past the travel's foot (`Some`,
/// whether it clipped); the desk's (`None`) stops at the foot, its peak 1.5 pt in ink 2.
fn meter_fill(
    b: &mut Brush,
    (mx, bw, gap): (f32, f32, f32),
    (top, bot): (f32, f32),
    bars: Option<Bars>,
    cell: Option<bool>,
    dim: bool,
    p: &Pal,
) {
    let desk = cell.is_none();
    if cell == Some(true) {
        let cw = 2.0 * bw + gap;
        let cell = Rect::from_min_size(pos2(mx, top - 8.0), vec2(cw, 3.0));
        b.rrect(b.snap_rect(cell), 1.0, Fill::Solid(p.clip));
    }
    let Some(bars) = bars else {
        return;
    };
    let (mut lo, mut mid, mut hi) = (p.meter_lo, p.meter_mid, p.meter_hi);
    if dim {
        lo = mix(p.surface, lo, 0.38);
        mid = mix(p.surface, mid, 0.38);
        hi = mix(p.surface, hi, 0.38);
    }
    let ppp = b.ppp();
    let snap = move |v: f32| (v * ppp).round() / ppp;
    let fy = move |d: f32| snap(top + (bot - top) * law::frac(d));
    let (ylo, yhi, y0) = (fy(-12.0), fy(-3.0), fy(0.0));
    let bottom = snap(if desk { bot } else { bot + 3.0 });
    let px = b.px();
    let peak_h = if desk { snap(1.5).max(px) } else { px };
    for k in 0..2 {
        let x = snap(mx + k as f32 * (bw + gap));
        let bw = snap(mx + k as f32 * (bw + gap) + bw) - x;
        let v = bars.level[k];
        if v > crate::kit::meter::MIN_DB {
            let ty = fy(v);
            let seg = |b: &mut Brush, a: f32, z: f32, c: Color32| {
                if z > a {
                    b.rect(
                        Rect::from_min_max(pos2(x, a), pos2(x + bw, z)),
                        Fill::Solid(c),
                    );
                }
            };
            seg(b, ty.max(ylo), bottom, lo);
            if ty < ylo {
                seg(b, ty.max(yhi), ylo, mid);
            }
            if ty < yhi {
                seg(b, ty.max(y0), yhi, hi);
            }
            if ty < y0 {
                seg(b, ty, y0, p.clip);
            }
        }
        let h = bars.hold[k];
        if h > crate::kit::meter::MIN_DB {
            let zone = if h < -12.0 {
                lo
            } else if h < -3.0 {
                mid
            } else {
                hi
            };
            let c = if h > 0.0 {
                p.clip
            } else if desk {
                p.ink2
            } else {
                mix(zone, p.ink1, 0.35)
            };
            let y = if desk { fy(h) - snap(0.5) } else { fy(h) };
            b.rect(
                Rect::from_min_size(pos2(x, y), vec2(bw, peak_h)),
                Fill::Solid(c),
            );
        }
    }
}

/// Slate's well: a 1-px lip showing under, a 1-px dark edge, the flat well inside.
pub(crate) fn well(b: &mut Brush, r: Rect, p: &Pal, hot: bool) {
    let r = b.snap_rect(r);
    let px = b.px();
    b.rrect(r, 3.0, Fill::Solid(p.lip));
    b.rrect(
        Rect::from_min_max(r.min, pos2(r.right(), r.bottom() - px)),
        3.0,
        Fill::Solid(p.edge),
    );
    b.rrect(
        r.shrink(px),
        2.0,
        Fill::Solid(if hot { p.well_hi } else { p.well }),
    );
}

/// A glyph of set 3 centred at `c`, des-mixer's `size` across.
pub(crate) fn glyph(
    b: &mut Brush,
    s: &Style,
    c: Pos2,
    size: f32,
    g: MGlyph,
    ink: Ink,
    ground: Color32,
) {
    let inks = mg::inks(s, ink, ground);
    let _ = mg::paint(b, c, size, g, &inks, 1.0);
}

/// r45:polish — ink 4 held at 3:1 (a mark, ADR 0175 rule 2) on the strip's planes: the
/// «+» to add an insert, a send or a strip read 1.9–2.6:1 (round 45's review).
pub(crate) fn mark_ink(p: &Pal) -> Color32 {
    crate::kit::color::ensure_contrast_all(p.ink4, &[p.surface, p.panel, p.empty], 3.0)
}

/// A 5-px plus on the pixel grid, ink 4: the first empty row's "add".
pub(crate) fn plus(b: &mut Brush, c: Pos2, ink: Color32) {
    let px = b.px();
    let (x, y) = (b.snap(c.x), b.snap(c.y));
    b.rect(
        Rect::from_min_size(pos2(x - 2.0, y), vec2(5.0, px)),
        Fill::Solid(ink),
    );
    b.rect(
        Rect::from_min_size(pos2(x, y - 2.0), vec2(px, 5.0)),
        Fill::Solid(ink),
    );
}

/// The quiet panel the insert list and the EQ sit on: `strip.panel`, r 3, no edge.
pub(crate) fn panel(b: &mut Brush, r: Rect, p: &Pal) {
    b.rrect(b.snap_rect(r), 3.0, Fill::Solid(p.panel));
}

/// A frozen strip's sound block: 1-px `accent` lines at 22 %, 4 px apart, at 45°.
pub(crate) fn hatch(b: &mut Brush, r: Rect, p: &Pal) {
    let c = with_alpha(p.accent, 0.22);
    let step = 4.0 * std::f32::consts::SQRT_2;
    let mut d = 0.0;
    // Lines x + y = const, clipped to the rect.
    while d < r.width() + r.height() {
        let (sx, sy) = (r.left() + d, r.top());
        let a = if sx <= r.right() {
            pos2(sx, sy)
        } else {
            pos2(r.right(), sy + (sx - r.right()))
        };
        let end_x = r.left() + d - r.height();
        let z = if end_x >= r.left() {
            pos2(end_x, r.bottom())
        } else {
            pos2(r.left(), r.top() + d)
        };
        if a.y < r.bottom() && z.x <= r.right() {
            b.segment(a, z, b.px(), c, false);
        }
        d += step;
    }
}

/// "−6.0", "+1.4", "0.0" (one decimal, a true minus); silence writes nothing (no "−∞").
pub(crate) fn write_db(out: &mut String, db: f32) {
    use std::fmt::Write as _;
    if db <= cantus_core::MIN_GAIN_DB + 0.01 {
        return;
    }
    if db < -0.05 {
        let _ = write!(out, "\u{2212}{:.1}", -db);
    } else if db >= 0.05 {
        let _ = write!(out, "+{:.1}", db);
    } else {
        out.push_str("0.0");
    }
}

/// r51:desk — [`write_db`], and in a narrow well (`short`) a level of 10 dB or more whole:
/// "−12", "−4.5" (board «Calma que se lee», Compact).
pub(crate) fn write_db_short(out: &mut String, db: f32, short: bool) {
    use std::fmt::Write as _;
    if !short || db.abs() < 9.95 || db <= cantus_core::MIN_GAIN_DB + 0.01 {
        return write_db(out, db);
    }
    if db < 0.0 {
        let _ = write!(out, "\u{2212}{:.0}", -db);
    } else {
        let _ = write!(out, "+{:.0}", db);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrow_well_writes_ten_decibels_whole() {
        let w = |db: f32, short: bool| {
            let mut s = String::new();
            write_db_short(&mut s, db, short);
            s
        };
        assert_eq!(w(-12.04, true), "\u{2212}12");
        assert_eq!(w(-12.04, false), "\u{2212}12.0");
        assert_eq!(w(-4.5, true), "\u{2212}4.5");
        assert_eq!(w(cantus_core::MIN_GAIN_DB, true), "");
    }

    #[test]
    fn the_law_is_des_mixers_and_inverts() {
        for (db, f) in [
            (6.0, 0.0),
            (0.0, 0.16),
            (-6.0, 0.31),
            (-12.0, 0.45),
            (-24.0, 0.65),
            (-48.0, 0.88),
        ] {
            assert!((law::frac(db) - f).abs() < 1e-5, "{db}");
            assert!((law::db_at(f) - db).abs() < 1e-3, "{f}");
        }
        assert_eq!(law::frac(cantus_core::MIN_GAIN_DB), 1.0);
        assert_eq!(law::frac(12.0), 0.0);
        assert_eq!(law::db_at(1.0), cantus_core::MIN_GAIN_DB);
        for i in 0..=100 {
            let f = i as f32 / 100.0;
            assert!((law::frac(law::db_at(f)) - f).abs() < 1e-3, "{f}");
        }
    }

    /// Round 51: the live gain reduction reads at 4.5:1 on every ground a row of the
    /// inspector takes (at rest, under the pointer, dragged) and on the open card, in every
    /// shipped theme; the raw solo colour did not somewhere, or this measures nothing.
    #[test]
    fn a_live_reduction_reads_on_every_row_in_every_theme() {
        use crate::kit::color::contrast;
        let mut short = 0;
        for (id, theme) in crate::theme::PRESETS {
            let p = Pal::of(&Style::new(theme().kit_tokens()));
            for ground in [
                p.surface,
                mix(p.surface, p.ink1, 0.04),
                p.raised,
                mix(p.base, p.surface, 0.55),
            ] {
                short += usize::from(contrast(p.solo, ground) < 4.5);
                let c = contrast(p.reading(ground), ground);
                assert!(c >= 4.5, "{id}: on {ground:?} at {c:.2}:1");
            }
        }
        assert!(short > 0, "the raw colour read everywhere already");
    }

    #[test]
    fn the_strip_widths_are_the_sheets() {
        assert_eq!(WidthMode::Compact.pitch(), 32.0);
        assert_eq!(WidthMode::Wide.pitch(), 62.0);
        assert_eq!(WidthMode::Xl.pitch(), 96.0);
        assert_eq!(master_w(WidthMode::Wide), 93.0);
        assert_eq!(geom(WidthMode::Wide, false).meter_x, 38.0);
    }

    #[test]
    fn silence_writes_no_minus_infinity() {
        let mut s = String::new();
        write_db(&mut s, cantus_core::MIN_GAIN_DB);
        assert!(s.is_empty());
        write_db(&mut s, -3.54);
        assert_eq!(s, "\u{2212}3.5");
        s.clear();
        write_db(&mut s, 1.44);
        assert_eq!(s, "+1.4");
    }
}
