//! Concentus as **a wheel** (round 49, ADR 0190; the approved board
//! `docs/round49/design/concentus-A-calm.svg`): one large dial in a turned silver bezel,
//! each voice's delay going round it (two LFO cycles make a turn), Mix as its hub, the
//! eight models stepping down its left flank, the mono correlation as an arc on its right,
//! and LFO, Voices and Output along the foot.
//!
//! The composition is measured on the board's 1000 × 640 window (its body from y 28 to
//! 616) and placed whole in the editor's body: at the window's scale it is the board; in a
//! body of another shape (maximised) it grows to fit and stays centred, so the dial's
//! words keep their places round the rim.

use super::super::host::FxHost;
use crate::kit::color::{contrast, ensure_contrast_all, mix, shade};
use crate::kit::skin::WHEEL_METAL;
use crate::kit::text::{self as ktext, Elide, Face, Policy, Role, Src, Text};
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_dsp::concentus::ConcentusSettings;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Vec2};

#[path = "concentus_wheel_dial.rs"]
mod dial;
#[path = "concentus_wheel_foot.rs"]
mod foot;
#[path = "concentus_wheel_side.rs"]
mod side;
pub(super) use side::Mono;

/// The board's size: the body it was drawn for.
pub(super) const BOARD: Vec2 = vec2(1000.0, 588.0);
/// The header over the body on the board: its y values are measured from the window's top.
const HEADER: f32 = 28.0;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    pub models: [Rect; 8],
    pub mix: Rect,
    pub sync: Rect,
    pub shapes: Rect,
    pub rate: Rect,
    pub voices: Rect,
    pub delay: Rect,
    pub depth: Rect,
    pub width: Rect,
    pub tone: Rect,
    pub out: Rect,
    /// The dial's glass, where the voices are drawn.
    pub glass: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            models: [n; 8],
            mix: n,
            sync: n,
            shapes: n,
            rate: n,
            voices: n,
            delay: n,
            depth: n,
            width: n,
            tone: n,
            out: n,
            glass: n,
        }
    }
}

/// What the dial's static body was built from: the same, and it is painted again from
/// `Baked` with no tessellating (the bezel, the glass, the marks, every voice's line).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct BodyKey {
    pub pal: Pal,
    pub at: [u32; 4],
    pub cs: ConcentusSettings,
    pub top: f32,
}

/// What the wheel remembers between frames.
#[derive(Debug, Default)]
pub struct State {
    pub hits: Hits,
    /// The dial's static body and what it was made from.
    pub(super) body: Option<(BodyKey, crate::kit::Baked)>,
    /// Numbers are written here (no allocation once it has grown).
    buf: String,
}

/// The board's coordinates in the body: `o` is where the window's (0, 28) falls.
#[derive(Copy, Clone, Debug)]
pub(super) struct Map {
    o: Pos2,
    pub k: f32,
    /// The scale words are made at: `k` in eighths, so a window dragged to any size
    /// rasterises its text a few times, not at every pixel (the text cache keys on it).
    pub tk: f32,
}

impl Map {
    /// The board whole in `body`, centred.
    pub fn of(body: Rect) -> Map {
        let k = (body.width() / BOARD.x)
            .min(body.height() / BOARD.y)
            .clamp(0.4, 2.5);
        Map {
            o: body.center() - BOARD * (0.5 * k),
            k,
            tk: ((k * 8.0).round() / 8.0).max(0.375),
        }
    }

    pub fn p(&self, x: f32, y: f32) -> Pos2 {
        pos2(self.o.x + x * self.k, self.o.y + (y - HEADER) * self.k)
    }

    pub fn s(&self, v: f32) -> f32 {
        v * self.k
    }

    pub fn r(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.p(x, y), vec2(w, h) * self.k)
    }
}

/// The wheel's colours: the theme's tokens as the sheet tints them, arranged as the board
/// arranges its room, and the sheet's metals. Every ink meets 4.5:1 on what it is read on.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Pal {
    pub dark: bool,
    /// The room, top and foot.
    pub room: [Color32; 2],
    /// A model's key.
    pub key: Color32,
    /// The foot's three panels.
    pub panel: Color32,
    /// The dial's glass: its middle and its rim.
    pub glass: [Color32; 2],
    pub well: Color32,
    pub text: Color32,
    pub dim: Color32,
    /// Marks and hairlines, at an alpha of their own.
    pub ring: Color32,
    pub shadow: Color32,
    /// The voices: left (or voice 1), right (2), 3 and 4.
    pub voice: [Color32; 4],
    pub ok: Color32,
    pub danger: Color32,
    /// On the chosen key.
    pub on_accent: Color32,
    pub bezel: [Color32; 4],
    pub cap: [Color32; 2],
}

impl Pal {
    pub fn of(s: &Style) -> Pal {
        let t = &s.t;
        let dark = t.dark;
        let room = if dark {
            [t.panel, t.device_ground]
        } else {
            [t.panel, mix(t.panel, t.deck, 0.8)]
        };
        let key = if dark {
            mix(t.panel, t.deck, 0.55)
        } else {
            mix(t.panel, t.ink, 0.65)
        };
        let panel = if dark {
            mix(t.panel, t.device_ground, 0.35)
        } else {
            mix(t.panel, t.deck, 0.45)
        };
        let glass = if dark {
            [
                mix(t.panel, t.device_ground, 0.6),
                shade(t.device_ground, -0.05),
            ]
        } else {
            [t.ink, mix(t.ink, t.deck, 0.65)]
        };
        let grounds = [room[0], room[1], panel, glass[0]];
        let read = |c: Color32| ensure_contrast_all(c, &grounds, 4.5);
        let accent = read(t.hue_tone);
        let second = read(s.skin.accent2_in(dark).unwrap_or(t.text_dim));
        let ink = super::super::canvas::Ink::of(s);
        let fourth = read(ink.third(s, crate::kit::Function::Output));
        let on_accent = if contrast(t.ink, accent) >= contrast(t.text, accent) {
            t.ink
        } else {
            t.text
        };
        Pal {
            dark,
            room,
            key,
            panel,
            glass,
            // The board's wells on paper are white, on slate they sink.
            well: if dark {
                t.well
            } else {
                mix(t.well, t.light, 0.9)
            },
            text: read(t.text),
            dim: read(t.text_dim),
            ring: t.text,
            shadow: t.dark_shade,
            voice: [accent, second, read(t.text), fourth],
            ok: read(ink.ok),
            danger: read(ink.danger),
            on_accent: ensure_contrast_all(on_accent, &[accent], 4.5),
            bezel: std::array::from_fn(|i| WHEEL_METAL.bezel[i].get(dark).rgb()),
            cap: std::array::from_fn(|i| WHEEL_METAL.cap[i].get(dark).rgb()),
        }
    }
}

/// Words on the board: `size` points at 1×, on the baseline `y`, from `x` by `align`
/// (left, centre or right), in a box `w` wide; `spacing` between letters, in points.
#[derive(Copy, Clone)]
pub(super) struct Words {
    pub size: f32,
    pub role: Role,
    pub face: Option<(crate::kit::skin::Weight, bool)>,
    pub mono: bool,
    pub spacing: f32,
    pub caps: bool,
    pub color: Color32,
}

impl Words {
    pub fn new(size: f32, color: Color32) -> Words {
        Words {
            size,
            role: Role::Body,
            face: Some((crate::kit::skin::Weight::Regular, false)),
            mono: false,
            spacing: 0.0,
            caps: false,
            color,
        }
    }

    /// Condensed, at `weight`.
    pub fn condensed(mut self, weight: crate::kit::skin::Weight) -> Words {
        self.face = Some((weight, true));
        self
    }

    pub fn strong(mut self) -> Words {
        self.face = Some((crate::kit::skin::Weight::SemiBold, false));
        self
    }

    /// At `weight` (r51 faces8: the board's 500 is `Medium`).
    pub fn weight(mut self, weight: crate::kit::skin::Weight) -> Words {
        self.face = Some((weight, false));
        self
    }

    /// The mono face of a readout in its medium weight (the board's mono at 500).
    pub fn mono_strong(mut self) -> Words {
        self.role = Role::Value;
        self.face = Some((crate::kit::skin::Weight::Medium, false));
        self.mono = true;
        self
    }

    /// The mono face of a readout.
    pub fn mono(mut self) -> Words {
        self.role = Role::Value;
        self.face = None;
        self.mono = true;
        self
    }

    /// A section's title: condensed capitals, letters apart.
    pub fn section(color: Color32) -> Words {
        let mut w = Words::new(11.0, color).condensed(crate::kit::skin::Weight::SemiBold);
        w.spacing = 2.5;
        w.caps = true;
        w
    }

    /// Paint `src`; where the letters went.
    #[allow(clippy::too_many_arguments)]
    pub fn put(
        &self,
        b: &mut Brush,
        s: &Style,
        m: &Map,
        at: (f32, f32),
        w: f32,
        align: Align2,
        src: Src<'_>,
    ) -> Rect {
        self.put_as(b, s, m, at, w, align, src, Policy::Elide(Elide::End))
    }

    /// [`Words::put`], a name too wide for `w` giving way to its locale's short form (its
    /// `.short` key) rather than shrinking (r51 faces8: the foot's knob names).
    #[allow(clippy::too_many_arguments)]
    pub fn put_short(
        &self,
        b: &mut Brush,
        s: &Style,
        m: &Map,
        at: (f32, f32),
        w: f32,
        align: Align2,
        src: Src<'_>,
    ) -> Rect {
        self.put_as(b, s, m, at, w, align, src, Policy::Abbreviate)
    }

    /// How wide `src` is set, in board points.
    pub fn width(&self, ctx: &egui::Context, s: &Style, m: &Map, src: Src<'_>) -> f32 {
        let t = Text {
            src,
            role: self.role,
            caps: self.caps,
            align: Align2::CENTER_CENTER,
            policy: Policy::Elide(Elide::End),
            color: self.color,
        };
        ktext::measure_face(ctx, &t, self.k(s, m), self.face_of()).x / m.k
    }

    /// The scale the words are set at.
    fn k(&self, s: &Style, m: &Map) -> f32 {
        let grow = self.size / self.role.size();
        m.tk * s.t.text_scale * grow
    }

    /// The lettering: the weight, and the extra tracking over the role's own.
    fn face_of(&self) -> Face {
        let extra = (self.spacing / self.size - self.role.tracking() / self.role.size()) * 1000.0;
        Face {
            letters: self.face,
            tracking_milli: extra.round() as i16,
            mono: self.mono,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn put_as(
        &self,
        b: &mut Brush,
        s: &Style,
        m: &Map,
        (x, y): (f32, f32),
        w: f32,
        align: Align2,
        src: Src<'_>,
        policy: Policy,
    ) -> Rect {
        let k = self.k(s, m);
        let face = self.face_of();
        let h = self.size * 1.7 * m.k * s.t.text_scale;
        let mid = m.p(x, y - self.size * 0.36);
        let wide = w * m.k;
        let left = match align.x() {
            egui::Align::Min => mid.x,
            egui::Align::Center => mid.x - wide * 0.5,
            egui::Align::Max => mid.x - wide,
        };
        let rect = Rect::from_min_size(pos2(left, mid.y - h * 0.5), vec2(wide, h));
        let t = Text {
            src,
            role: self.role,
            caps: self.caps,
            align: Align2([align.x(), egui::Align::Center]),
            policy,
            color: self.color,
        };
        ktext::paint_face(b, rect, &t, k, face).map_or(Rect::NOTHING, |p| p.rect)
    }
}

/// Everything the wheel draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    cs: &ConcentusSettings,
) {
    let m = Map::of(body);
    // The unit's accent, never the theme's modulation hue (round 32), at the board's scale.
    let s = super::super::modfx::body(s).scaled(m.k);
    let pal = Pal::of(&s);
    let mono = super::mono_read(st, ui, tel, cs);
    with_brush(&ui.painter_at(body), |b| {
        b.rect(b.snap_rect(body), Fill::V(pal.room[0], pal.room[1]));
    });
    side::models(host, ui, &s, &m, &pal, &mut st.wheel.hits);
    dial::dial(host, st, ui, &s, &m, &pal, tel, cs);
    side::mono(st, ui, &s, &m, &pal, mono);
    foot::deck(host, ui, &s, &m, &pal, cs, &mut st.wheel.hits);
}
