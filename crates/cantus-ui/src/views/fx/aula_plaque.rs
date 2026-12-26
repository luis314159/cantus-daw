//! Aula as **a hall plaque** (round 51, second batch; ADR 0190's way; the approved board
//! `docs/round51/faces2/aula-A.png`, «Hall plaque»): on top, under a brass bezel, the
//! response as an envelope editor (`aula_glass.rs`) — its handles are the time controls, its
//! lows in gold and its highs in blue, the response as loaded a ghost, the Tone inset in its
//! corner and Reverse a key in its title row. Under it, on brushed brass, one calm row: the
//! rooms as engraved name plates by group (the one playing lit, each with its decay) with a
//! «Load file…» key, then Time (Stretch the hero, Pre-delay), Tone (Low cut, High cut,
//! Damping) and Space and output (Width, Mix the hero, Level) — one label line, one centre
//! line, one value line. A file dropped anywhere on the window is the response from then on
//! (`aula::framed`).
//!
//! The plates, the keys and the knobs are the unit's in every theme (`skin::boards`'s three
//! rooms); the glass stays dark. Night's backlight round the glass is the light recipe's glow
//! rings. Nothing animates: the glass changes when a parameter or the source does.

use super::super::board::{self as bd, Map, Readout, Words};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::glass::{self, Glass, Title};
use super::IR_KEYS;
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{AulaInk, AulaPal, AULA_ROOMS};
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1100.0, 640.0);

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The response's glass.
    pub glass: Rect,
    /// The Tone inset.
    pub inset: Rect,
    pub reverse: Rect,
    pub load: Rect,
    /// The rooms' groups: Rooms, Halls, Plates & springs.
    pub tabs: [Rect; 3],
    /// The five name plates of the group shown, and the `ir` index of each.
    pub rooms: [Rect; 5],
    pub room_ir: [usize; 5],
    /// The knobs: Stretch, Pre-delay, Low cut, High cut, Damping, Width, Mix, Level.
    pub knobs: [Rect; 8],
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            glass: n,
            inset: n,
            reverse: n,
            load: n,
            tabs: [n; 3],
            rooms: [n; 5],
            room_ir: [0; 5],
            knobs: [n; 8],
        }
    }
}

/// What the plaque remembers between frames.
#[derive(Debug, Default)]
pub struct Plaque {
    pub hits: Hits,
    pub glass: Glass,
    /// The group of rooms shown when the user chose one (else the playing room's).
    tab: Option<usize>,
    /// The room playing when that group was chosen: another room playing shows its own.
    tab_for: usize,
    /// The title row's words.
    pub title: Title,
    buf: String,
}

/// The rooms' groups: their names and the `ir` indices they hold (`aula_gen::FACTORY`'s
/// order: five rooms, five halls, three plates and two springs).
pub const GROUPS: [(&str, std::ops::Range<usize>); 3] = [
    ("face.aula.g_rooms", 0..5),
    ("face.aula.g_halls", 5..10),
    ("face.aula.g_plates", 10..15),
];

/// The group a room is in.
pub fn group_of(ir: usize) -> usize {
    GROUPS
        .iter()
        .position(|(_, r)| r.contains(&ir))
        .unwrap_or(1)
}

/// A knob of the row: its key, centre x, radius, hero.
#[derive(Copy, Clone, Debug)]
struct Knob {
    key: &'static str,
    name: &'static str,
    cx: f32,
    r: f32,
    hero: bool,
}

/// The row's knobs where the board draws them (`option_a` in
/// `tools/design/r51faces2/aula.py`): labels on y 433, centres on 498, wells from 558.
const KNOBS: [Knob; 8] = [
    Knob {
        key: "stretch",
        name: "fx.aula.stretch",
        cx: 370.0,
        r: 40.0,
        hero: true,
    },
    Knob {
        key: "predelay",
        name: "fx.aula.predelay",
        cx: 462.0,
        r: 22.0,
        hero: false,
    },
    Knob {
        key: "low",
        name: "fx.aula.low",
        cx: 578.0,
        r: 22.0,
        hero: false,
    },
    Knob {
        key: "high",
        name: "fx.aula.high",
        cx: 662.0,
        r: 22.0,
        hero: false,
    },
    Knob {
        key: "damp",
        name: "fx.aula.damp",
        cx: 746.0,
        r: 22.0,
        hero: false,
    },
    Knob {
        key: "width",
        name: "fx.aula.width",
        cx: 860.0,
        r: 22.0,
        hero: false,
    },
    Knob {
        key: "mix",
        name: "fx.aula.mix",
        cx: 948.0,
        r: 40.0,
        hero: true,
    },
    Knob {
        key: "level",
        name: "fx.aula.level",
        cx: 1036.0,
        r: 22.0,
        hero: false,
    },
];
const LABEL_Y: f32 = 433.0;
const KNOB_Y: f32 = 498.0;
const WELL_Y: f32 = 558.0;
/// A knob's cell: from the top of its ticks to its well's foot.
const CELL_Y: f32 = 448.0;
const CELL_H: f32 = 132.0;

impl Knob {
    fn half(&self) -> f32 {
        if self.hero {
            46.0
        } else {
            40.0
        }
    }

    /// The cell on the board.
    fn rect(&self) -> (f32, f32, f32, f32) {
        (self.cx - self.half(), CELL_Y, 2.0 * self.half(), CELL_H)
    }

    /// The well on the board.
    fn well(&self) -> (f32, f32, f32, f32) {
        let (w, h) = if self.hero {
            (84.0, 22.0)
        } else {
            (66.0, 20.0)
        };
        (self.cx - w * 0.5, WELL_Y, w, h)
    }
}

/// A point of knob `i`'s board in its cell on screen.
fn rel(i: usize, rect: Rect, x: f32, y: f32) -> Pos2 {
    let (x0, y0, w, _) = KNOBS[i].rect();
    let kk = rect.width() / w;
    rect.min + vec2(x - x0, y - y0) * kk
}

/// Knob `i`'s well on screen.
fn well_dyn(i: usize, rect: Rect) -> Rect {
    let (x, y, w, h) = KNOBS[i].well();
    let kk = rect.width() / KNOBS[i].rect().2;
    Rect::from_min_size(rel(i, rect, x, y), vec2(w, h) * kk)
}

/// Knob `I`'s well on screen: where its value is typed.
fn well_at<const I: usize>(rect: Rect, _s: &Style) -> Rect {
    well_dyn(I, rect)
}

/// The well functions by knob, for [`bd::knob`].
const WELLS: [fn(Rect, &Style) -> Rect; 8] = [
    well_at::<0>,
    well_at::<1>,
    well_at::<2>,
    well_at::<3>,
    well_at::<4>,
    well_at::<5>,
    well_at::<6>,
    well_at::<7>,
];

/// Everything the plaque draws and reaches, in `body`; returns the glass (the editor's
/// display).
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    pq: &mut Plaque,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
) -> Rect {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let s = modfx::body(s).scaled(m.k);
    // The room from the theme as installed (Speculum's reason: the style a unit's frame
    // hands its body may carry a display's ground).
    let p = AulaPal::pick(&AULA_ROOMS, &crate::kit::tokens::current());
    let sr = host.sample_rate();
    // The pictures come from the store's worker: while one is on its way (or a response
    // the engine asked for), the frame asks for another, and none once all are in.
    if pq.glass.refresh(host.spec(), sr) || cantus_engine::fx::aula_store::pending() {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(30));
    }
    let g = pq.glass.geo(host.spec());
    title_of(host, pq, &g);
    let (gx, gy, gw, gh) = glass::GLASS;
    pq.hits.glass = m.r(gx, gy, gw, gh);
    let mut title_end = 0.0;
    let mut spot = glass::INSET;
    with_brush(&ui.painter_at(body), |b| {
        b.rect(b.snap_rect(body), Fill::Solid(p.deck));
        brass(b, &m, &p, (14.0, 46.0, 1072.0, 344.0), false);
        glow(b, &m, &p);
        pq.glass.paint(b, &s, &m, &p, &g);
        title_end = glass::title(b, &s, &m, &p, &pq.title);
        glass::legend(b, &s, &m, &p);
        spot = pq.glass.inset_spot();
        glass::inset(b, &s, &m, &p, &g, host.spec(), sr, &mut pq.buf, spot);
        brass(b, &m, &p, (14.0, 398.0, 1072.0, 210.0), true);
        printed(b, &s, &m, &p);
    });
    let (ix, iy, iw, ih) = spot;
    pq.hits.inset = m.r(ix, iy, iw, ih);
    // Words on the title row after the Reverse key: the kernel being built, or a mix of 0.
    let rev = glass::reverse_at(title_end);
    let alive = tel[cantus_dsp::aula::T_PATHS] > 0.0;
    let note = if alive && tel[cantus_engine::fx::aula::T_READY] == 0.0 {
        Some("aula.loading")
    } else if host.spec().get("mix") == 0.0 {
        Some("aula.idle")
    } else {
        None
    };
    let mut forbid = [
        Rect::from_min_max(pos2(30.0, 60.0), pos2(title_end + 4.0, 80.0)),
        Rect::from_min_size(pos2(rev.0, rev.1), vec2(rev.2, rev.3)),
        Rect::from_min_size(pos2(838.0, 60.0), vec2(232.0, 18.0)),
        Rect::from_min_size(pos2(ix, iy), vec2(iw, ih)),
        Rect::NOTHING,
    ];
    if let Some(key) = note {
        with_brush(&ui.painter_at(body), |b| {
            let r = Words::new(11.0, p.chip_dim).put(
                b,
                &s,
                &m,
                (rev.0 + rev.2 + 14.0, 74.0),
                826.0 - (rev.0 + rev.2 + 14.0),
                Align2::LEFT_CENTER,
                Src::Key(key),
            );
            let x0 = (r.left() - m.p(0.0, 0.0).x) / m.k;
            let x1 = (r.right() - m.p(0.0, 0.0).x) / m.k;
            forbid[4] = Rect::from_min_max(pos2(x0, 60.0), pos2(x1, 80.0));
        });
    }
    if ui.rect_contains_pointer(pq.hits.inset) {
        hint::set_text(
            ui.ctx(),
            frame::tr("face.aula.tone"),
            frame::tr("face.aula.tone_tip"),
            Caps::NONE,
        );
    } else if ui.rect_contains_pointer(pq.hits.glass) {
        hint::set_text(
            ui.ctx(),
            frame::tr("aula.card.response"),
            frame::tr("face.aula.glass_tip"),
            Caps::NONE,
        );
    }
    reverse(host, ui, &s, &m, &p, rev, &mut pq.hits);
    pq.glass.handles(host, ui, &s, &m, &p, &g, &forbid);
    rooms(host, ui, &s, &m, &p, pq);
    knobs(host, ui, &s, &m, &p, &mut pq.hits);
    // A file carried over the window: the glass says it takes it.
    let over = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
    if over {
        with_brush(&ui.painter_at(body), |b| {
            let r = pq.hits.glass.shrink(3.0 * m.k);
            b.rrect(r, 4.0 * m.k, Fill::Solid(with_alpha(p.glass, 0.7)));
            b.dashed(
                &[
                    r.left_top(),
                    r.right_top(),
                    r.right_bottom(),
                    r.left_bottom(),
                    r.left_top(),
                ],
                1.5 * m.k,
                p.gold_d,
                6.0 * m.k,
                4.0 * m.k,
            );
            Words::new(13.0, p.gold_d).strong().put(
                b,
                &s,
                &m,
                (gx + gw * 0.5, gy + gh * 0.5),
                600.0,
                Align2::CENTER_CENTER,
                Src::Key("face.aula.drop"),
            );
        });
    }
    if !pq.glass.shaped.as_ref().is_some_and(|o| o.found) {
        modfx::idle_note(ui, &s, pq.hits.glass, "aula.drop");
    }
    pq.hits.glass
}

/// The title row's words for the source playing: a room's name, or a file's (and why it
/// does not play, when it does not); then its format, its length as shaped and a pack's
/// credit.
fn title_of(host: &mut dyn FxHost, pq: &mut Plaque, g: &glass::Geo) {
    use cantus_engine::fx::aula_store::{status, IrStatus};
    let paths = pq.glass.shaped.as_ref().map_or(0, |o| o.paths);
    let t = &mut pq.title;
    t.name.clear();
    t.more.clear();
    t.failed = false;
    let fmt = match paths {
        1 => "face.aula.fmt_1",
        2 => "face.aula.fmt_2",
        4 => "face.aula.fmt_4",
        _ => "",
    };
    let file = host.spec().ir.as_deref().cloned();
    match file {
        None => {
            let i = (host.spec().get("ir").round().max(0.0) as usize).min(IR_KEYS.len() - 1);
            t.name.push_str(frame::tr(IR_KEYS[i]));
        }
        Some(f) => {
            t.name.push_str(f.name());
            if let IrStatus::Failed(why) = status(&f.path) {
                let missing = match host.daw() {
                    Some((app, _, _)) => !super::resolve(app, &f.path).exists(),
                    None => false,
                };
                t.failed = true;
                t.more = if missing {
                    crate::i18n::tf("aula.missing", &[("path", &f.path)])
                } else {
                    crate::i18n::tf("aula.failed", &[("why", &why)])
                };
                return;
            }
        }
    }
    if !fmt.is_empty() {
        let _ = write!(t.more, "\u{b7} {} \u{b7} {:.2} s", frame::tr(fmt), g.kept);
    }
    if let Some(c) = host
        .spec()
        .ir
        .as_ref()
        .and_then(|f| f.pack.as_deref())
        .and_then(super::credit_of)
    {
        let _ = write!(
            t.more,
            " \u{b7} {}",
            crate::i18n::tf("aula.credit", &[("credit", &c)])
        );
    }
}

/// A hash of `i` to 0 … 1 (the brushing's lines are the same every frame).
fn hash(i: u32, seed: u32) -> f32 {
    let mut h = i
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(seed.wrapping_mul(0x85EB_CA77));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65_535.0
}

/// Brushed brass (`Material::Brushed`, the board's `brushed` and `plate`): a soft shadow
/// under it, the plate's ground with its long grain lines, light down it, its edge, a lit
/// lip along its top; `screws` at its corners.
fn brass(b: &mut Brush, m: &Map, p: &AulaInk, (x, y, w, h): (f32, f32, f32, f32), screws: bool) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    b.rrect_soft(
        r.translate(vec2(0.0, 2.0 * k)),
        6.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
        1.5 * k,
    );
    b.rrect(r, 6.0 * k, Fill::Solid(p.plate0));
    // The grain: a line every 1.7 points, light or dark, of its own weight and strength.
    let mut yy = y + 1.0;
    let mut i = 0u32;
    while yy < y + h - 1.0 {
        let line = yy + (hash(i, 1) - 0.5) * 0.8;
        let hgt = 0.4 + 0.6 * hash(i, 2);
        let col = if hash(i, 3) < 0.55 { p.white } else { p.black };
        let a = (0.15 + 0.85 * hash(i, 4)) * p.grain;
        b.rect(
            Rect::from_min_max(m.p(x + 2.0, line), m.p(x + w - 2.0, line + hgt)),
            Fill::Solid(with_alpha(col, a)),
        );
        yy += 1.7;
        i += 1;
    }
    b.rrect(
        r,
        6.0 * k,
        Fill::Stops(&[
            (0.0, with_alpha(p.white, 0.06)),
            (0.5, with_alpha(p.white, 0.0)),
            (1.0, with_alpha(p.black, 0.10)),
        ]),
    );
    b.rrect_stroke(r, 6.0 * k, k, p.edge);
    b.hline(
        m.p(x + 6.0, 0.0).x,
        m.p(x + w - 6.0, 0.0).x,
        m.p(0.0, y + 0.8).y,
        0.8 * k,
        with_alpha(p.white, 0.14),
    );
    if screws {
        for (cx, cy) in [
            (x + 9.0, y + 9.0),
            (x + w - 9.0, y + 9.0),
            (x + 9.0, y + h - 9.0),
            (x + w - 9.0, y + h - 9.0),
        ] {
            part::screw(b, m.p(cx, cy), 3.6 * k, p.screw, p.white, p.black);
        }
    }
}

/// Night: the glass's backlight on the bezel round it — glow rings fading out from the
/// glass's edge, and a bright line along it.
fn glow(b: &mut Brush, m: &Map, p: &AulaInk) {
    if p.glow <= 0.0 {
        return;
    }
    let k = m.k;
    let (x, y, w, h) = glass::GLASS;
    let r = m.r(x, y, w, h);
    for i in 0..6 {
        let f = 1.0 - i as f32 / 6.0;
        b.rrect_stroke(
            r.expand((1.0 + i as f32) * k),
            (4.0 + i as f32 * 0.6) * k,
            k,
            with_alpha(p.gold_d, 0.10 * f * p.glow),
        );
    }
    b.rrect_stroke(
        r.expand(2.0 * k),
        5.0 * k,
        1.2 * k,
        with_alpha(p.gold_d, 0.45 * p.glow),
    );
}

/// An engraved section name with printed rules either side (`Plate::Engraved`).
#[allow(clippy::too_many_arguments)]
fn engraved(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &AulaInk,
    x0: f32,
    x1: f32,
    y: f32,
    key: &'static str,
) {
    let k = m.k;
    let r = Words::label(11.5, p.engrave).put(
        b,
        s,
        m,
        ((x0 + x1) * 0.5, y),
        x1 - x0,
        Align2::CENTER_CENTER,
        Src::Key(key),
    );
    let ry = m.p(0.0, y - 4.0).y;
    let rule = with_alpha(p.rule, 0.8);
    b.hline(m.p(x0, 0.0).x, r.left() - 10.0 * k, ry, k, rule);
    b.hline(r.right() + 8.0 * k, m.p(x1, 0.0).x, ry, k, rule);
}

/// A rule between sections: a dark line and a lit one beside it.
fn vrule(b: &mut Brush, m: &Map, p: &AulaInk, x: f32) {
    let k = m.k;
    let (y0, y1) = (m.p(0.0, 412.0).y, m.p(0.0, 594.0).y);
    let (dark, lit) = if p.light { (0.18, 0.5) } else { (0.35, 0.08) };
    b.vline(m.p(x, 0.0).x, y0, y1, k, with_alpha(p.black, dark));
    b.vline(m.p(x + 1.0, 0.0).x, y0, y1, k, with_alpha(p.white, lit));
}

/// What is printed on the lower plate and does not move: the sections' names and rules,
/// the knobs' names.
fn printed(b: &mut Brush, s: &Style, m: &Map, p: &AulaInk) {
    for x in [308.0, 520.0, 804.0] {
        vrule(b, m, p, x);
    }
    // A point over the board's 418: 0.5 em from each name's baseline to the knobs' names'
    // capitals (check_titles).
    engraved(b, s, m, p, 322.0, 506.0, 417.0, "face.aula.time");
    engraved(b, s, m, p, 534.0, 790.0, 417.0, "face.aula.tone");
    engraved(b, s, m, p, 818.0, 1072.0, 417.0, "face.aula.space");
    for (i, kn) in KNOBS.iter().enumerate() {
        let size = if kn.hero { 12.0 } else { 11.0 };
        let mut w = Words::new(size, p.label).strong();
        w.spacing = size * 0.04;
        // The names fill their column; the narrow ones may use the gap to the next.
        let room = if i == 4 { 96.0 } else { 2.0 * kn.half() + 6.0 };
        w.put(
            b,
            s,
            m,
            (kn.cx, LABEL_Y),
            room,
            Align2::CENTER_CENTER,
            Src::Key(kn.name),
        );
    }
}

/// A lamp (an LED): lit, a glow round a bright core in `hue`; dark, a dull bead.
fn led(b: &mut Brush, c: Pos2, r: f32, on: bool, hue: egui::Color32, p: &AulaInk) {
    if on {
        let reach = r * 2.6;
        b.radial(
            Rect::from_center_size(c, vec2(2.0, 2.0) * (reach + 1.0)),
            c,
            vec2(reach, reach),
            &[(0.0, with_alpha(hue, 0.45)), (1.0, with_alpha(hue, 0.0))],
            8,
        );
        b.circle(c, r, Fill::Solid(mix(hue, p.black, 0.3)));
        b.circle(c, r * 0.8, Fill::Solid(hue));
        b.circle(
            c + vec2(-0.2, -0.3) * r,
            r * 0.4,
            Fill::Solid(mix(hue, p.white, 0.7)),
        );
    } else {
        b.circle(c, r, Fill::Solid(with_alpha(p.black, 0.9)));
        b.circle(c, r - 0.6 * (r / 3.2), Fill::Solid(p.led_off));
    }
}

/// A dark key of the plaque (`SwitchShape::Lamp`): its shadow, its body lit from the top,
/// a lit hairline under its top edge; brighter while pointed at.
fn key_body(
    b: &mut Brush,
    m: &Map,
    p: &AulaInk,
    r: Rect,
    top: egui::Color32,
    foot: egui::Color32,
    st: State,
) {
    let k = m.k;
    let lift = if st.hovered && !st.disabled {
        0.08
    } else {
        0.0
    };
    b.rrect(
        r.translate(vec2(0.0, 1.5 * k)),
        4.0 * k,
        Fill::Solid(with_alpha(p.black, 0.45)),
    );
    b.rrect(
        r,
        4.0 * k,
        Fill::V(mix(top, p.white, lift), mix(foot, p.white, lift)),
    );
    b.rrect_stroke(r, 4.0 * k, 0.8 * k, p.black);
    b.hline(
        r.left() + 4.0 * k,
        r.right() - 4.0 * k,
        r.top() + k,
        0.8 * k,
        with_alpha(p.white, 0.14),
    );
}

/// Reverse, a lamp key in the glass's title row with its swell glyph (a reversed
/// envelope): a click turns it on and off, one undo step each; right-click learns it.
fn reverse(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AulaInk,
    (x, y, w, h): (f32, f32, f32, f32),
    hits: &mut Hits,
) {
    let r = m.r(x, y, w, h);
    hits.reverse = r;
    let on = host.spec().get("reverse") >= 0.5;
    let name = frame::tr("fx.aula.reverse");
    let resp = ui.interact(r, ui.id().with("aula-reverse"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
    let st = State::of(&resp, false).lit(on);
    let k = m.k;
    with_brush(ui.painter(), |b| {
        key_body(b, m, p, r, p.key0, p.key1, st);
        led(b, m.p(x + 13.0, y + h * 0.5), 3.2 * k, on, p.gold_d, p);
        let (gx, gy) = (x + 24.0, y + h * 0.5 + 5.0);
        let tri = [m.p(gx, gy), m.p(gx + 14.0, gy - 10.0), m.p(gx + 14.0, gy)];
        b.polygon(&tri, with_alpha(p.key_ink, 0.25));
        b.polyline(&[tri[0], tri[1], tri[2], tri[0]], 1.1 * k, p.key_ink);
        let tx = x + 42.0;
        let mut words = Words::new(11.0, if on { p.gold_d } else { p.key_ink }).strong();
        words.spacing = 11.0 * 0.06;
        words.put(
            b,
            s,
            m,
            (tx + (x + w - tx) * 0.5 - 2.0, y + h * 0.5 + 4.0),
            x + w - tx - 2.0,
            Align2::CENTER_CENTER,
            Src::Key("fx.aula.reverse"),
        );
        if st.focused {
            crate::kit::focus_ring(b, r, 4.0 * k, s);
        }
    });
    let learnt = controls::stepped_offer(ui, s, host, "reverse", name, &resp);
    if resp.clicked() && !learnt {
        host.set("reverse", if on { 0.0 } else { 1.0 }, None);
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            name,
            frame::tr("face.aula.reverse_tip"),
            Caps::NONE,
        );
    }
}

/// The rooms: the header with its «Load file…» key, the groups' tabs, the group's five
/// name plates — the one playing lit — each with its decay (the middle band's RT60). A
/// plate's click plays it (a file playing gives way), one undo step; the plates are the
/// `ir` parameter's control (its menu, learn).
fn rooms(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AulaInk,
    pq: &mut Plaque,
) {
    let (x, y, w) = (32.0, 412.0, 262.0);
    let k = m.k;
    let file_on = host.spec().ir.is_some();
    let now = (host.spec().get("ir").round().max(0.0) as usize).min(IR_KEYS.len() - 1);
    if pq.tab.is_some() && pq.tab_for != now {
        pq.tab = None;
    }
    let shown = pq.tab.unwrap_or_else(|| group_of(now));
    // The header: «ROOM», its rule, the Load key.
    with_brush(ui.painter(), |b| {
        let r = Words::label(11.5, p.engrave).put(
            b,
            s,
            m,
            (x, y + 13.0),
            120.0,
            Align2::LEFT_CENTER,
            Src::Key("face.aula.room"),
        );
        let ry = m.p(0.0, y + 9.0).y;
        b.hline(
            r.right() + 8.0 * k,
            m.p(x + w - 106.0, 0.0).x,
            ry,
            k,
            with_alpha(p.rule, 0.8),
        );
    });
    load_key(
        host,
        ui,
        s,
        m,
        p,
        (x + w - 96.0, y, 96.0, 20.0),
        &mut pq.hits,
    );
    // The screen reader hears what plays, as Classic's list says it.
    let spoken = super::source_words(host.spec());
    let all = m.r(x, y + 28.0, w, 22.0 + 6.0 + 5.0 * 28.0);
    ui.interact(all, ui.id().with("aula-rooms-spoken"), Sense::hover())
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &spoken));
    // The groups' tabs, each as wide as its words want.
    let ty = y + 28.0;
    let tr = m.r(x, ty, w, 22.0);
    with_brush(ui.painter(), |b| {
        b.rrect(
            tr,
            4.0 * k,
            Fill::Solid(mix(p.seg_ground, p.seg_mix, p.seg_mix_a)),
        );
        b.rrect_stroke(tr, 4.0 * k, 0.8 * k, p.well_edge);
    });
    let weights = [0.27f32, 0.27, 0.46];
    let mut tx = x;
    for (j, (key, _)) in GROUPS.iter().enumerate() {
        let cw = w * weights[j];
        let r = m.r(tx, ty, cw, 22.0);
        pq.hits.tabs[j] = r;
        let on = j == shown;
        let resp = ui.interact(r, ui.id().with(("aula-group", j)), Sense::click());
        let word = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false);
        with_brush(ui.painter(), |b| {
            if on {
                b.rrect(
                    r.shrink(2.0 * k),
                    3.0 * k,
                    Fill::V(mix(p.acc, p.white, 0.12), p.acc),
                );
            } else {
                if j > 0 && j != shown + 1 {
                    let a = if p.light { 0.35 } else { 0.08 };
                    b.vline(
                        r.left(),
                        r.top() + 5.0 * k,
                        r.bottom() - 5.0 * k,
                        0.6 * k,
                        with_alpha(p.sep, a),
                    );
                }
                if st.hovered {
                    b.rrect(
                        r.shrink(2.0 * k),
                        3.0 * k,
                        Fill::Solid(with_alpha(p.white, 0.06)),
                    );
                }
            }
            let words = if on {
                Words::new(11.0, p.on_ink).strong()
            } else {
                Words::new(11.0, p.label)
            };
            words.put(
                b,
                s,
                m,
                (tx + cw * 0.5, ty + 15.0),
                cw - 6.0,
                Align2::CENTER_CENTER,
                Src::Key(key),
            );
            if st.focused {
                crate::kit::focus_ring(b, r, 3.0 * k, s);
            }
        });
        if resp.clicked() && !on {
            pq.tab = Some(j);
            pq.tab_for = now;
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), word, frame::tr("face.aula.group_tip"), Caps::NONE);
        }
        tx += cw;
    }
    // The name plates.
    let name = frame::tr("fx.aula.ir");
    let range = GROUPS[shown].1.clone();
    for (j, ir) in range.enumerate().take(5) {
        let py = y + 58.0 + 28.0 * j as f32;
        let r = m.r(x, py, w, 24.0);
        pq.hits.rooms[j] = r;
        pq.hits.room_ir[j] = ir;
        let on = !file_on && ir == now;
        let resp = ui.interact(r, ui.id().with(("aula-room", ir)), Sense::click());
        let word = frame::tr(IR_KEYS[ir]);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        let decay = cantus_dsp::aula_gen::FACTORY
            .get(ir)
            .map_or(0.0, |f| f.heard_rt());
        pq.buf.clear();
        let _ = write!(pq.buf, "{decay:.1} s");
        let buf = &pq.buf;
        with_brush(ui.painter(), |b| {
            plate(b, s, m, p, (x, py, w, 24.0), st, IR_KEYS[ir], buf);
        });
        let learnt = controls::stepped_offer(ui, s, host, "ir", name, &resp);
        if resp.clicked() && !learnt && (!on || file_on) {
            if !on {
                host.set("ir", ir as f32, None);
            }
            // Choosing one of Cantus's own is choosing it: a file gives way.
            if file_on {
                if let Some((app, strip, effect)) = host.daw() {
                    super::set_file(app, strip, effect, None);
                }
            }
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), word, frame::tr("face.aula.room_tip"), Caps::NONE);
        }
    }
}

/// An engraved brass name plate: bevelled, a lamp at the left, the room's decay at the
/// right; the one playing polished gold with dark ink (Night: its light round it).
#[allow(clippy::too_many_arguments)]
fn plate(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &AulaInk,
    (x, y, w, h): (f32, f32, f32, f32),
    st: State,
    key: &'static str,
    time: &str,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let on = st.lit;
    b.rrect(
        r.translate(vec2(0.0, 1.2 * k)),
        3.0 * k,
        Fill::Solid(with_alpha(p.black, if p.light { 0.12 } else { 0.35 })),
    );
    if on && p.glow > 0.0 {
        b.rrect(
            r.expand(3.0 * k),
            6.0 * k,
            Fill::Solid(with_alpha(p.gold_d, 0.16 * p.glow)),
        );
    }
    let lift = if st.hovered && !on { 0.06 } else { 0.0 };
    let (ink, dim) = if on {
        // On paper the lit plate is a deeper gold: its white words read at 4.5:1 or more
        // (the board's own gold held them at 4.1).
        let deep = if p.light { 0.18 } else { 0.0 };
        let (on0, on1) = (
            mix(p.plaque_on0, p.black, deep),
            mix(p.plaque_on1, p.black, deep),
        );
        b.rrect(r, 3.0 * k, Fill::V(on0, on1));
        b.rrect_stroke(r, 3.0 * k, 0.8 * k, mix(on1, p.black, 0.4));
        b.hline(
            r.left() + 3.0 * k,
            r.right() - 3.0 * k,
            r.top() + k,
            0.8 * k,
            with_alpha(p.white, 0.45),
        );
        led(b, m.p(x + 12.0, y + h * 0.5), 3.2 * k, true, p.led_on, p);
        let dim = if p.light {
            p.room_dim_light
        } else {
            p.room_dim_dark
        };
        (p.on_ink, dim)
    } else {
        b.rrect(
            r,
            3.0 * k,
            Fill::V(mix(p.plaque0, p.white, lift), mix(p.plaque1, p.white, lift)),
        );
        b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.edge);
        b.hline(
            r.left() + 3.0 * k,
            r.right() - 3.0 * k,
            r.top() + k,
            0.8 * k,
            with_alpha(p.white, if p.light { 0.6 } else { 0.10 }),
        );
        b.circle(
            m.p(x + 12.0, y + h * 0.5),
            3.2 * k,
            Fill::Solid(mix(p.plaque1, p.black, 0.45)),
        );
        (p.plaque_ink, p.dim)
    };
    let name = if on {
        Words::new(11.0, ink).strong()
    } else {
        Words::new(11.0, ink)
    };
    name.put(
        b,
        s,
        m,
        (x + 24.0, y + h * 0.5 + 4.0),
        w - 80.0,
        Align2::LEFT_CENTER,
        Src::Key(key),
    );
    Words::new(11.0, dim).mono().put(
        b,
        s,
        m,
        (x + w - 9.0, y + h * 0.5 + 4.0),
        50.0,
        Align2::RIGHT_CENTER,
        Src::Str(time),
    );
    if st.focused {
        crate::kit::focus_ring(b, r, 3.0 * k, s);
    }
}

/// «Load file…»: a dark key that opens the file picker (in Cantus; a plug-in's host
/// gives no project to keep the file in).
fn load_key(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AulaInk,
    (x, y, w, h): (f32, f32, f32, f32),
    hits: &mut Hits,
) {
    let r = m.r(x, y, w, h);
    hits.load = r;
    let resp = ui.interact(r, ui.id().with("aula-load"), Sense::click());
    let name = frame::tr("face.aula.load");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        key_body(b, m, p, r, p.load0, p.load1, st);
        Words::new(11.0, p.load_ink).strong().put(
            b,
            s,
            m,
            (x + w * 0.5, y + 14.5),
            w - 6.0,
            Align2::CENTER_CENTER,
            Src::Key("face.aula.load"),
        );
        if st.focused {
            crate::kit::focus_ring(b, r, 4.0 * m.k, s);
        }
    });
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr("aula.load.tip"), Caps::NONE);
    }
    if resp.clicked() {
        if let Some((app, strip, effect)) = host.daw() {
            if let Some(f) = rfd::FileDialog::new()
                .add_filter("Audio", &super::EXTENSIONS)
                .pick_file()
            {
                super::set_file(app, strip, effect, Some(f.to_string_lossy().to_string()));
            }
        }
    }
}

/// The soft knob (`KnobShape::Soft`, the board's `soft_knob`): a printed tick ring (the
/// ends and the middle long), the value's arc from `from` on its track, a soft-touch rubber
/// body lit from the top left, a satin rim that stands off the brass (on Paper the dark body
/// does), a hero's inner ring, a cream pointer. `r` in board points, `kk` the scale.
#[allow(clippy::too_many_arguments)]
fn soft(
    b: &mut Brush,
    c: Pos2,
    r: f32,
    kk: f32,
    v: f32,
    from: f32,
    hero: bool,
    p: &AulaInk,
    hot: bool,
) {
    let tr = r + if hero { 7.0 } else { 5.0 };
    for i in 0..11 {
        let a = part::ang(i as f32 / 10.0);
        let big = i == 0 || i == 10 || i == 5;
        let len = if big { 7.0 } else { 5.0 } + if hero { 1.0 } else { 0.0 };
        b.segment(
            part::at(c, (tr + 2.0) * kk, a),
            part::at(c, (tr + len) * kk, a),
            if big { 1.2 } else { 1.0 } * kk,
            p.scale,
            false,
        );
    }
    let ar = (r + 3.2) * kk;
    b.arc(
        c,
        ar,
        part::ang(0.0),
        part::ang(1.0),
        3.0 * kk,
        mix(p.plate1, p.black, 0.45),
        true,
    );
    if (v - from).abs() > 1e-3 {
        b.arc(
            c,
            ar,
            part::ang(v.min(from)),
            part::ang(v.max(from)),
            3.0 * kk,
            p.acc,
            true,
        );
    }
    let rr = r * kk;
    part::round_shadow(b, c, rr, 2.6 * kk, p.black, 0.6);
    // The body: the board's radial light (its centre up and to the left, its reach 1.5
    // radii) as a shaded fan over a plain disc that keeps the edge smooth.
    b.circle(c, rr, Fill::Solid(p.body));
    let light = c + vec2(-0.2 * rr, -0.36 * rr);
    let reach = 1.5 * rr;
    let shade = |q: Pos2| {
        let t = (q.distance(light) / reach).clamp(0.0, 1.0);
        if t < 0.6 {
            mix(mix(p.body, p.white, 0.20), p.body, t / 0.6)
        } else {
            mix(p.body, mix(p.body, p.black, 0.4), (t - 0.6) / 0.4)
        }
    };
    const N: usize = 40;
    let inner = rr - 0.6;
    let ring = |i: usize, f: f32| {
        c + egui::Vec2::angled(std::f32::consts::TAU * i as f32 / N as f32) * (inner * f)
    };
    for i in 0..N {
        let (z0, z1) = (ring(i, 0.5), ring(i + 1, 0.5));
        let (o0, o1) = (ring(i, 1.0), ring(i + 1, 1.0));
        b.shaded_tri([c, z0, z1], [shade(c), shade(z0), shade(z1)]);
        b.shaded_tri([z0, o0, o1], [shade(z0), shade(o0), shade(o1)]);
        b.shaded_tri([z0, o1, z1], [shade(z0), shade(o1), shade(z1)]);
    }
    if p.rim_a > 0.0 {
        b.circle_stroke(c, rr - 0.7 * kk, 1.4 * kk, with_alpha(p.rim, p.rim_a));
    } else {
        b.circle_stroke(
            c,
            rr - 1.2 * kk,
            kk,
            with_alpha(mix(p.body, p.white, 0.25), 0.55),
        );
    }
    if hero {
        b.circle_stroke(c, rr * 0.62, kk, with_alpha(p.black, 0.35));
        b.circle_stroke(c, rr * 0.62 - kk, 0.6 * kk, with_alpha(p.white, 0.08));
    }
    let a = part::ang(v);
    b.segment(
        part::at(c, rr * 0.32, a),
        part::at(c, rr * 0.86, a),
        (r * 0.085).max(2.0) * kk,
        p.pointer,
        true,
    );
    if hot {
        b.circle_stroke(c, ar + 2.6 * kk, 1.2 * kk, with_alpha(p.acc, 0.7));
    }
}

/// Knob `i`'s cell as the board draws it: the knob, its value in its well (the number and,
/// dimmer, its unit), the modulation's marks. (The kit's painter arguments, and the room's.)
#[allow(clippy::too_many_arguments)]
fn knob_face(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &AulaInk,
    m: &Map,
    i: usize,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let kn = &KNOBS[i];
    let kk = rect.width() / kn.rect().2;
    let c = rel(i, rect, kn.cx, KNOB_Y);
    soft(
        b,
        c,
        kn.r,
        kk,
        kl.value,
        kl.default,
        kn.hero,
        p,
        (st.hovered || st.active) && !st.disabled,
    );
    let well = well_dyn(i, rect);
    part::well(
        b,
        well,
        3.0 * kk,
        p.well,
        with_alpha(p.well_edge, 0.6),
        p.white,
        kk,
    );
    let ink = Readout {
        value: if st.disabled { p.dim } else { p.ink },
        unit: p.dim,
        size: if kn.hero { 13.5 } else { 12.0 },
        unit_size: 11.0,
    };
    let split = rel(i, rect, kn.cx + if kn.hero { 6.0 } else { 4.0 }, 0.0).x;
    bd::readout(b, s, m, well, split, l.value, &ink);
    bd::marks(b, c, (kn.r + 14.0) * kk, s, st, l);
}

/// A % readout as the board prints it: «110 %» splits as `110` and `%`.
fn pct(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0}%", v * 100.0);
}

fn ms(v: f32, b: &mut String) {
    super::glass::Grip::Predelay.write(v, b);
}

fn low(v: f32, b: &mut String) {
    if v <= cantus_dsp::aula_shape::LOW_OFF * 1.001 {
        b.push_str(frame::tr("aula.onoff.0"));
    } else {
        modfx::hz_pill(v, b);
    }
}

fn high(v: f32, b: &mut String) {
    if v >= cantus_dsp::aula_shape::HIGH_OFF * 0.999 {
        b.push_str(frame::tr("aula.onoff.0"));
    } else {
        modfx::hz_pill(v, b);
    }
}

/// The row's eight knobs.
fn knobs(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AulaInk,
    hits: &mut Hits,
) {
    let pills: [controls::Pill<'_>; 8] =
        [&pct, &ms, &low, &high, &pct, &pct, &pct, &modfx::db_pill];
    for (i, kn) in KNOBS.iter().enumerate() {
        let (x, y, w, h) = kn.rect();
        let r = m.r(x, y, w, h);
        hits.knobs[i] = r;
        let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
            knob_face(b, rect, s, st, l, p, m, i);
        };
        bd::knob(ui, s, host, kn.key, pills[i], r, WELLS[i], &paint);
    }
}
