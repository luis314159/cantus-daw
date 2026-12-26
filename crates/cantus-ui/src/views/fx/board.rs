//! What round 51's faces of their own share (ADR 0190's way; the boards in
//! `docs/round51/faces/`): the board's coordinates in the editor's body, words placed on
//! it, the ⋯ menu's two faces, and a knob drawn as its board draws it while the kit's cell
//! keeps every gesture (drag, wheel, keys, typing, reset, its menu, learn, modulation).
//!
//! Each board is measured on a 1000 × 640 window (its body from y 28 to 616) and placed
//! whole in the editor's body: at the window's scale it is the board; in a body of another
//! shape (maximised) it grows to fit and stays centred — Concentus's wheel's way.

use super::controls::{self, Size};
use super::host::FxHost;
use super::unit_view::{self, face};
use crate::kit::cell::{CellLook, Control};
use crate::kit::knob::{self, KnobLook};
use crate::kit::menu::{Check, Item};
use crate::kit::skin::Weight;
use crate::kit::text::{self as ktext, Elide, Face, Policy, Role, Src, Text};
use crate::kit::{focus_ring, Brush, State, Style};
use egui::emath::GuiRounding as _;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Vec2};

/// The board's size: the body it was drawn for.
pub const BOARD: Vec2 = vec2(1000.0, 588.0);
/// The header over the body on the board: its y values are measured from the window's top.
const HEADER: f32 = 28.0;

/// The board's coordinates in the body: `o` is where the window's (0, 28) falls.
#[derive(Copy, Clone, Debug)]
pub struct Map {
    o: Pos2,
    /// The board's y where the body starts (its window's header above it).
    head: f32,
    /// The board's body: its width and its height under the header.
    size: Vec2,
    pub k: f32,
    /// The scale words are made at: `k` in eighths, so a window dragged to any size
    /// rasterises its text a few times, not at every pixel (the text cache keys on it).
    pub tk: f32,
}

impl Map {
    /// The board whole in `body`, centred (a board whose body starts at y 28).
    pub fn of(body: Rect) -> Map {
        Map::sized(body, HEADER, BOARD)
    }

    /// A round-51 board in `body`: drawn on the 1000 × 640 window whose frame's header is
    /// 38 points tall, so its body runs from y 38 to 616.
    pub fn window(body: Rect) -> Map {
        Map::sized(body, 38.0, vec2(1000.0, 578.0))
    }

    /// A round-51 board drawn on a `w` × `h` window (the frame's 38-point header and
    /// 24-point footer round its body): Aula's 1100 × 640, Phasis's 1240 × 640, Nitor's
    /// 1320 × 690.
    pub fn window_of(body: Rect, w: f32, h: f32) -> Map {
        Map::sized(body, 38.0, vec2(w, h - 62.0))
    }

    /// r51:faces3 — an instrument's board drawn on a `w` × `h` window: the instrument
    /// shell's 28-point header and 24-point footer round its body (Exemplar's 1040 × 680).
    pub fn instrument(body: Rect, w: f32, h: f32) -> Map {
        Map::sized(body, 28.0, vec2(w, h - 52.0))
    }

    fn sized(body: Rect, head: f32, size: Vec2) -> Map {
        let k = (body.width() / size.x)
            .min(body.height() / size.y)
            .clamp(0.4, 2.5);
        Map {
            o: body.center() - size * (0.5 * k),
            head,
            size,
            k,
            tk: ((k * 8.0).round() / 8.0).max(0.375),
        }
    }

    pub fn p(&self, x: f32, y: f32) -> Pos2 {
        pos2(self.o.x + x * self.k, self.o.y + (y - self.head) * self.k)
    }

    pub fn s(&self, v: f32) -> f32 {
        v * self.k
    }

    pub fn r(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.p(x, y), vec2(w, h) * self.k)
    }

    /// The whole board on screen.
    pub fn board(&self) -> Rect {
        Rect::from_min_max(
            self.p(0.0, self.head),
            self.p(self.size.x, self.head + self.size.y),
        )
    }
}

/// Words on the board: `size` points at 1×, on the baseline `y`, from `x` by `align`
/// (left, centre or right), in a box `w` wide; `spacing` between letters, in points.
#[derive(Copy, Clone)]
pub struct Words {
    pub size: f32,
    pub role: Role,
    pub face: Option<(Weight, bool)>,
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
            face: Some((Weight::Regular, false)),
            mono: false,
            spacing: 0.0,
            caps: false,
            color,
        }
    }

    /// At `weight`.
    pub fn weight(mut self, weight: Weight) -> Words {
        self.face = Some((weight, false));
        self
    }

    pub fn strong(self) -> Words {
        self.weight(Weight::SemiBold)
    }

    /// The mono face of a readout.
    pub fn mono(mut self) -> Words {
        self.role = Role::Value;
        self.face = None;
        self.mono = true;
        self
    }

    /// The mono face of a readout in its medium weight (the boards' mono at 500).
    pub fn mono_strong(mut self) -> Words {
        self.role = Role::Value;
        self.face = Some((Weight::Medium, false));
        self.mono = true;
        self
    }

    /// The mono face of a readout in its semi-bold (the boards' mono at 600).
    pub fn mono_semibold(mut self) -> Words {
        self.role = Role::Value;
        self.face = Some((Weight::SemiBold, false));
        self.mono = true;
        self
    }

    /// Capitals, `spacing` points apart.
    pub fn caps(mut self, spacing: f32) -> Words {
        self.caps = true;
        self.spacing = spacing;
        self
    }

    /// An engraved label: semi-bold capitals, letters apart (the boards' `track=0.16`).
    pub fn label(size: f32, color: Color32) -> Words {
        Words::new(size, color).strong().caps(size * 0.16)
    }

    /// Paint `src` on the board; where the letters went.
    #[allow(clippy::too_many_arguments)]
    pub fn put(
        &self,
        b: &mut Brush,
        s: &Style,
        m: &Map,
        (x, y): (f32, f32),
        w: f32,
        align: Align2,
        src: Src<'_>,
    ) -> Rect {
        let h = self.size * 1.7 * m.k * s.t.text_scale;
        let mid = m.p(x, y - self.size * 0.36);
        let wide = w * m.k;
        let left = match align.x() {
            egui::Align::Min => mid.x,
            egui::Align::Center => mid.x - wide * 0.5,
            egui::Align::Max => mid.x - wide,
        };
        let rect = Rect::from_min_size(pos2(left, mid.y - h * 0.5), vec2(wide, h));
        self.put_in(b, s, m.tk, rect, align.x(), src)
    }

    /// [`Words::put`] with the letters' feet on the very pixel the board's `y` falls on,
    /// whatever their size: a row of names, or a number and its unit, has one baseline at
    /// every scale. `put` centres the line's box over `y`, and the roundings of the box and
    /// of its ascent part two sizes by a pixel (round 51, Arca and Vetus).
    #[allow(clippy::too_many_arguments)]
    pub fn put_level(
        &self,
        b: &mut Brush,
        s: &Style,
        m: &Map,
        (x, y): (f32, f32),
        w: f32,
        align: Align2,
        src: Src<'_>,
    ) -> Rect {
        // Plex's own metrics, in ems, and egui's arithmetic with them: a line as high as a
        // whole number of pixels, its glyphs at its foot (the kit's `valign`).
        const ASCENT: f32 = 1.025;
        const DESCENT: f32 = 0.275;
        let ppp = b.ppp();
        let px = |v: f32| (v * ppp).round();
        let pt = self.size * m.tk * s.t.text_scale;
        let ascent = (ASCENT * pt).round_ui();
        let line = ascent + (DESCENT * pt).round_ui();
        let high = px(line);
        let foot = px(ascent + high / ppp - line);
        let mid = (px(m.p(x, y).y) - foot + high * 0.5) / ppp;
        let off = (mid - m.p(x, y - self.size * 0.36).y) / m.k;
        self.put(b, s, m, (x, y + off), w, align, src)
    }

    /// Paint `src` in a screen `rect`, centred down it, along it by `align`.
    pub fn put_in(
        &self,
        b: &mut Brush,
        s: &Style,
        tk: f32,
        rect: Rect,
        align: egui::Align,
        src: Src<'_>,
    ) -> Rect {
        let grow = self.size / self.role.size();
        let k = tk * s.t.text_scale * grow;
        let extra = (self.spacing / self.size - self.role.tracking() / self.role.size()) * 1000.0;
        let face = Face {
            letters: self.face,
            tracking_milli: extra.round() as i16,
            mono: self.mono,
        };
        let t = Text {
            src,
            role: self.role,
            caps: self.caps,
            align: Align2([align, egui::Align::Center]),
            policy: Policy::Elide(Elide::End),
            color: self.color,
        };
        ktext::paint_face(b, rect, &t, k, face).map_or(Rect::NOTHING, |p| p.rect)
    }
}

/// A unit's two faces in its ⋯ menu (ADR 0190): its own (the default) and Classic.
#[derive(Copy, Clone, Debug)]
pub struct Faces {
    /// The unit's name for its view preference (`settings.json`'s `unit_views`).
    pub unit: &'static str,
    /// Its own face's id and name.
    pub own: (&'static str, &'static str),
}

impl Faces {
    /// Its two faces, its own first.
    pub fn views(&self) -> [(&'static str, &'static str); 2] {
        [self.own, (face::CLASSIC, "face.classic")]
    }

    /// The old face is chosen (or units wear no faces of their own).
    pub fn classic(&self) -> bool {
        face::classic(self.unit)
    }

    /// The menu's rows: the band, then the two faces, the shown one checked.
    pub fn rows(&self) -> [Item<'static>; 3] {
        let classic = self.classic();
        let row = |(id, key): (&'static str, &'static str)| Item::Action {
            label: Src::Key(key),
            check: Check::Radio((id == face::CLASSIC) == classic),
            shortcut: None,
            submenu: false,
            enabled: true,
        };
        let [a, b] = self.views();
        [Item::Band(Src::Key("face.band")), row(a), row(b)]
    }

    /// The rows the ⋯ menu shows: none when units wear no faces of their own.
    pub fn more<'a>(rows: &'a [Item<'a>; 3]) -> &'a [Item<'a>] {
        if crate::kit::skin::enabled() {
            rows
        } else {
            &[]
        }
    }

    /// The face the menu's row `more` chose (row 0 is the band), applied on this thread;
    /// the host keeps it in the settings.
    pub fn picked(&self, more: Option<usize>) -> Option<&'static str> {
        let i = more?.checked_sub(1)?;
        let (id, _) = *self.views().get(i)?;
        unit_view::set_view(self.unit, id);
        Some(id)
    }
}

/// The board rect `Words::put_in` centres a `size`-point word in so it sits on the board's
/// baseline `y` from `x`, `w` wide — as `Words::put` places it (its middle 0.36 of its size
/// over the baseline). For a value a cell paints in a rect of its own (r51 faces5: the
/// macros' readings of Calor, Gravis and Unda each sat on their own guess of it).
pub fn on_baseline(m: &Map, (x, y): (f32, f32), w: f32, size: f32) -> Rect {
    let h = size * 1.7;
    m.r(x, y - size * 0.36 - h * 0.5, w, h)
}

/// A child area for a control at `r`, laid out from its top left.
pub fn at(ui: &mut egui::Ui, r: Rect) -> egui::Ui {
    ui.new_child(
        egui::UiBuilder::new()
            .max_rect(r)
            .layout(egui::Layout::left_to_right(egui::Align::Min)),
    )
}

/// How a board's knob is drawn: on the cell's rect, in its style and state, with its look.
pub type Paint<'a> = &'a dyn Fn(&mut Brush, Rect, &Style, State, &CellLook<'_>);

/// A knob of `key` at `r` (screen), drawn by `paint`, its value typed at `value`: the
/// kit's cell with every gesture, its value written back as one undo step per gesture.
#[allow(clippy::too_many_arguments)]
pub fn knob(
    ui: &mut egui::Ui,
    s: &Style,
    host: &mut dyn FxHost,
    key: &'static str,
    pill: controls::Pill<'_>,
    r: Rect,
    value: fn(Rect, &Style) -> Rect,
    paint: Paint<'_>,
) {
    let spec = host.spec();
    let Some(info) = spec.param(key) else {
        return;
    };
    let v = spec.get(key);
    let mut c = at(ui, r);
    let out = controls::Cell::param(info, v)
        .size(Size::M)
        .format(pill)
        .face(controls::Face {
            size: r.size() / s.k,
            value,
            paint,
        })
        .show_in(&mut c, s, host, key);
    if let Some(v) = out.changed {
        host.set(key, v, Some(key));
    }
    if out.done {
        host.end_gesture();
    }
}

/// A knob's look in its cell.
pub fn look<'a>(l: &'a CellLook<'_>) -> Option<&'a KnobLook<'a>> {
    match &l.control {
        Control::Knob(k) => Some(k),
        _ => None,
    }
}

/// What every board knob draws over itself: the modulation arriving (rings outside
/// radius `r`), where modulation has it now, and the focus ring.
pub fn marks(b: &mut Brush, c: Pos2, r: f32, s: &Style, st: State, l: &CellLook<'_>) {
    if let Some(k) = look(l) {
        knob::paint_rings(b, c, s, st, k, r);
        knob::paint_live(b, c, s, st, k, r + s.s(2.4), s.s(2.6));
    }
    if st.focused {
        let rr = r + s.s(6.0);
        focus_ring(b, Rect::from_center_size(c, Vec2::splat(2.0 * rr)), rr, s);
    }
}

/// A readout split into its number and its unit ("6.20 Hz" → "6.20", "Hz"; "75%" → "75",
/// "%"; "1/8T" stays whole): the boards set the unit apart in a dim ink.
pub fn split(text: &str) -> (&str, &str) {
    let end = text
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_ascii_digit())
        .map(|(i, c)| i + c.len_utf8());
    match end {
        Some(i) if !text[..i].contains('/') => {
            let unit = text[i..].trim();
            (text[..i].trim_end(), unit)
        }
        _ => (text, ""),
    }
}

/// The inks of a readout in its well.
#[derive(Copy, Clone, Debug)]
pub struct Readout {
    pub value: Color32,
    pub unit: Color32,
    pub size: f32,
    pub unit_size: f32,
}

/// A readout in `well` (screen): the number ends at `split_x` (screen), its unit starts
/// just after it; a readout with no unit is centred.
pub fn readout(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    well: Rect,
    split_x: f32,
    text: &str,
    ink: &Readout,
) {
    let (num, unit) = split(text);
    let num_w = Words::new(ink.size, ink.value).mono();
    if unit.is_empty() {
        num_w.put_in(b, s, m.tk, well, egui::Align::Center, Src::Str(num));
        return;
    }
    let left = Rect::from_min_max(well.min, pos2(split_x, well.max.y));
    num_w.put_in(
        b,
        s,
        m.tk,
        left.with_min_x(well.left() - m.s(20.0)),
        egui::Align::Max,
        Src::Str(num),
    );
    let right = Rect::from_min_max(pos2(split_x + m.s(3.0), well.min.y), well.max);
    Words::new(ink.unit_size, ink.unit).put_in(
        b,
        s,
        m.tk,
        right.with_max_x(well.right() + m.s(12.0)),
        egui::Align::Min,
        Src::Str(unit),
    );
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn readouts_split_at_their_unit() {
        assert_eq!(split("6.20 Hz"), ("6.20", "Hz"));
        assert_eq!(split("75%"), ("75", "%"));
        assert_eq!(split("90\u{b0}"), ("90", "\u{b0}"));
        assert_eq!(split("+3.3 dB"), ("+3.3", "dB"));
        assert_eq!(split("1/8T"), ("1/8T", ""));
        assert_eq!(split("1/8"), ("1/8", ""));
        assert_eq!(split("\u{2212}12 dB"), ("\u{2212}12", "dB"));
        assert_eq!(split("Off"), ("Off", ""));
    }
}

/// The colours of a Δ key (ADR 0195) on its board: lit in the unit's accent, its words in
/// the ink that reads on it; dark, a key of the plate.
#[derive(Copy, Clone, Debug)]
pub struct DeltaInk {
    pub acc: Color32,
    pub on_ink: Color32,
    pub ground: Color32,
    pub ink: Color32,
    pub edge: Color32,
    pub white: Color32,
    pub black: Color32,
}

/// r51 (ADR 0195): the «Δ Listen to difference» key at `r` (board), bound to the unit's
/// `delta`: a click turns it on and off (one undo step each), right-click learns it, the
/// hint says what it does. Returns its rect on screen.
pub fn delta_key(
    ui: &mut egui::Ui,
    s: &Style,
    host: &mut dyn FxHost,
    m: &Map,
    r: (f32, f32, f32, f32),
    ink: &DeltaInk,
    tip: &'static str,
) -> Rect {
    use crate::kit::color::mix;
    use crate::kit::hint::{self, Caps};
    use crate::kit::Fill;
    let rect = m.r(r.0, r.1, r.2, r.3);
    let spec = host.spec();
    let on = spec.get("delta") >= 0.5;
    let name = spec
        .param("delta")
        .map_or("", |i| super::frame::tr(i.label_key));
    let resp = ui.interact(rect, ui.id().with("fx-delta-key"), egui::Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
    let st = State::of(&resp, false).lit(on);
    let k = m.k;
    crate::kit::with_brush(ui.painter(), |b| {
        let (top, bottom) = if on {
            (mix(ink.acc, ink.white, 0.12), ink.acc)
        } else if st.hovered {
            (
                mix(ink.ground, ink.white, 0.16),
                mix(ink.ground, ink.black, 0.15),
            )
        } else {
            (
                mix(ink.ground, ink.white, 0.10),
                mix(ink.ground, ink.black, 0.25),
            )
        };
        b.rrect(rect, 4.0 * k, Fill::V(top, bottom));
        b.rrect_stroke(rect, 4.0 * k, 0.8 * k, ink.edge);
        let c = if on { ink.on_ink } else { ink.ink };
        let (x, y, h) = (r.0, r.1, r.3);
        Words::new(17.0, c).strong().put(
            b,
            s,
            m,
            (x + 15.0, y + h * 0.5),
            20.0,
            Align2::CENTER_CENTER,
            Src::Str("\u{394}"),
        );
        let words = Words::new(10.0, c).weight(Weight::Medium);
        words.put(
            b,
            s,
            m,
            (x + 28.0, y + h * 0.5 - 6.0),
            r.2 - 31.0,
            Align2::LEFT_CENTER,
            Src::Key("face.delta.a"),
        );
        words.put(
            b,
            s,
            m,
            (x + 28.0, y + h * 0.5 + 6.0),
            r.2 - 31.0,
            Align2::LEFT_CENTER,
            Src::Key("face.delta.b"),
        );
        if st.focused {
            focus_ring(b, rect, 4.0 * k, s);
        }
    });
    let learnt = controls::stepped_offer(ui, s, host, "delta", name, &resp);
    if resp.clicked() && !learnt {
        host.set("delta", if on { 0.0 } else { 1.0 }, None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, super::frame::tr(tip), Caps::NONE);
    }
    rect
}

/// r51 (ADR 0195): the display's word while Δ is on — «Δ You hear what is taken off» — a
/// dark tag in its corner, right-aligned at `(right, y)` (board), so a thin sound is
/// explained where the eye already is.
#[allow(clippy::too_many_arguments)]
pub fn delta_badge(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    (right, y): (f32, f32),
    width: f32,
    ground: Color32,
    mark: Color32,
    ink: Color32,
    key: &'static str,
) {
    use crate::kit::Fill;
    let rect = m.r(right - width, y, width, 20.0);
    b.rrect(rect, 3.0 * m.k, Fill::Solid(ground));
    Words::new(12.0, mark).strong().put(
        b,
        s,
        m,
        (right - width + 10.0, y + 10.0),
        14.0,
        Align2::LEFT_CENTER,
        Src::Str("\u{394}"),
    );
    Words::new(10.0, ink).weight(Weight::Medium).put(
        b,
        s,
        m,
        (right - width + 24.0, y + 10.0),
        width - 30.0,
        Align2::LEFT_CENTER,
        Src::Key(key),
    );
}
