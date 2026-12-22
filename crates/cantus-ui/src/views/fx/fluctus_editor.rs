//! Fluctus as **an editor with its sound** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces/fluctus-A-aprobada.png`, polished in `fluctus-pulido.jpg`): the curve
//! over two cycles on a beat grid, over the sound it shapes (before in grey, after in the
//! accent), a shape library at its side (Factory | Mine, each shape a small display of its
//! own, «Save shape» at the foot — ADR 0194), the chosen point's settings in a strip above
//! the glass (nothing covers the curve), the grid the points land on beside the title, and
//! the controls in three cards under it.
//!
//! Editing is the classic face's: drag a point (Shift: off the grid), double-click to add
//! one or take it away, drag a segment up or down to bend it. Nothing moves at rest: the
//! sound and the playhead follow the analyser and the telemetry, which stop with the audio
//! (ADR 0192).

use super::super::board::{self as bd, Map, Readout, Words};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::library::{self as lib, UserShape};
use super::{curve_points, State};
use crate::kit::board::{self as part, RingInk};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{FluctusInk, FluctusPal, FLUCTUS_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State as Look, Style};
use cantus_core::fx::fluctus::{point_keys, POINTS};
use cantus_core::fx::fluctus_shapes::{self as shapes, ShapePoint, FACTORY};
use cantus_dsp::fluctus::{Curve, FluctusSettings};
use cantus_dsp::modfx_clock::{division_beats, tel};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::collections::VecDeque;
use std::fmt::Write as _;

/// Columns of one cycle's sound.
const COLS: usize = 192;

/// The grids a point lands on: off, then note values (beats of each).
pub const GRIDS: [(&str, f32); 7] = [
    ("fluctus.grid.off", 0.0),
    ("1/4", 1.0),
    ("1/8", 0.5),
    ("1/16", 0.25),
    ("1/32", 0.125),
    ("1/8T", 1.0 / 3.0),
    ("1/16T", 1.0 / 6.0),
];
/// The grid with nothing chosen: 1/32.
pub const GRID_DEFAULT: usize = 4;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// Factory, Mine.
    pub tabs: [Rect; 2],
    /// The library's tiles shown, by place (factory or the user's, as the tab says).
    pub tiles: [Rect; 8],
    pub save: Rect,
    pub grid: [Rect; 7],
    pub plot: Rect,
    /// The point strip's level, place and tension wells, and its six segment keys.
    pub level: Rect,
    pub at: Rect,
    pub tension: Rect,
    pub segments: [Rect; 6],
    pub depth: Rect,
    pub smooth: Rect,
    pub lengths: [Rect; 5],
    pub offset: Rect,
    pub out: Rect,
    /// The draw tools (ADR 0196): select, pencil, line, random.
    pub tools: [Rect; 4],
    /// What starts the cycle: Sync, Notes, Audio.
    pub triggers: [Rect; 3],
    pub thresh: Rect,
    /// Where *Audio* listens (shown in that mode only).
    pub source: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            tabs: [n; 2],
            tiles: [n; 8],
            save: n,
            grid: [n; 7],
            plot: n,
            level: n,
            at: n,
            tension: n,
            segments: [n; 6],
            depth: n,
            smooth: n,
            lengths: [n; 5],
            offset: n,
            out: n,
            tools: [n; 4],
            triggers: [n; 3],
            thresh: n,
            source: n,
        }
    }
}

/// One cycle's sound, column by column: the input's peak and the output's.
#[derive(Clone, Debug)]
pub struct Sound {
    pub before: [f32; COLS],
    pub after: [f32; COLS],
    /// The last pairs taken (their count and the newest's bits), so each comes once.
    sig: (usize, u64),
}

impl Default for Sound {
    fn default() -> Self {
        Sound {
            before: [0.0; COLS],
            after: [0.0; COLS],
            sig: (0, 0),
        }
    }
}

impl Sound {
    /// The analyser's newest pairs, the cycle's phase at the last of them and the cycle's
    /// length in samples.
    pub fn feed(&mut self, pairs: &VecDeque<(f32, f32)>, phase_end: f32, span: f32) {
        let sig = (
            pairs.len(),
            pairs.back().map_or(0, |p| {
                (u64::from(p.0.to_bits()) << 32) | u64::from(p.1.to_bits())
            }),
        );
        if pairs.is_empty() || sig == self.sig || span < 1.0 {
            return;
        }
        self.sig = sig;
        let mut b = [0.0f32; COLS];
        let mut a = [0.0f32; COLS];
        let mut hit = [false; COLS];
        for (j, (x, y)) in pairs.iter().rev().enumerate() {
            let ph = phase_end - j as f32 / span;
            let c = ((ph.rem_euclid(1.0) * COLS as f32) as usize).min(COLS - 1);
            b[c] = b[c].max(x.abs());
            a[c] = a[c].max(y.abs());
            hit[c] = true;
        }
        for c in 0..COLS {
            if hit[c] {
                self.before[c] = b[c];
                self.after[c] = a[c];
            }
        }
    }

    fn any(&self) -> bool {
        self.before.iter().any(|v| *v > 1e-4)
    }
}

/// What the editor face remembers between frames.
#[derive(Debug)]
pub struct Editor {
    pub hits: Hits,
    pub sound: Sound,
    /// The grid chosen (an index into [`GRIDS`]).
    pub grid: usize,
    /// The library's tab: the factory's (false) or the user's.
    pub mine: bool,
    /// The user's shapes, read when the tab opens or one is saved.
    pub user: Option<Vec<UserShape>>,
    /// The library's first row shown (it scrolls).
    pub first: usize,
    buf: String,
    /// The draw tool in use (ADR 0196): 0 select, 1 pencil, 2 line.
    pub tool: usize,
    /// The pencil's path or the line's ends being dragged: places over both cycles (0 … 2)
    /// and levels.
    pub stroke: Vec<[f32; 2]>,
    /// The random curves drawn so far: the next one's seed.
    pub seed: u32,
    /// Where *Audio* listens, as the host last said (refreshed when the project changes).
    key: Option<(u64, Option<super::super::host::KeySource>)>,
}

impl Default for Editor {
    fn default() -> Self {
        Editor {
            hits: Hits::default(),
            sound: Sound::default(),
            grid: GRID_DEFAULT,
            mine: false,
            user: None,
            first: 0,
            buf: String::new(),
            tool: 0,
            stroke: Vec::new(),
            seed: 0,
            key: None,
        }
    }
}

/// The glass: the editor's place on the board; the plot inside it. The plot starts far enough
/// in that a chosen point's halo (12 points) at time 0 stays clear of the level words.
const GLASS: (f32, f32, f32, f32) = (206.0, 92.0, 770.0, 334.0);
const PX0: f32 = 254.0;
const PX1: f32 = 964.0;
const YTOP: f32 = 126.0;
const YBOT: f32 = 396.0;
/// The library's rail.
const RAIL: (f32, f32, f32, f32) = (24.0, 56.0, 170.0, 370.0);
/// The controls' cards.
const Y0: f32 = 444.0;
const CARD_H: f32 = 164.0;

/// The beats one cycle lasts (its note value).
fn cycle_beats(host: &dyn FxHost) -> f32 {
    division_beats(host.spec().get("div")) as f32
}

/// The points of the curve now, in place order: the shape they make.
pub fn shape_now(fs: &FluctusSettings) -> Vec<ShapePoint> {
    let (pts, n) = curve_points(fs);
    pts[..n]
        .iter()
        .map(|(_, p)| [p.x, p.y, p.tension, p.shape as f32])
        .collect()
}

/// Everything the editor face draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    fs: &FluctusSettings,
) {
    let m = Map::window(body);
    // The unit's accent, never the theme's modulation hue (round 32), at the board's scale.
    let s = modfx::body(s).scaled(m.k);
    let p = FluctusPal::pick(&FLUCTUS_ROOMS, &crate::kit::tokens::current());
    // The sound over one cycle, from the analyser, placed by the cycle's phase.
    let cb = cycle_beats(host);
    let tempo = if tel[tel::TEMPO] > 0.0 {
        tel[tel::TEMPO]
    } else {
        120.0
    };
    let span = cb * 60.0 / tempo * host.sample_rate();
    st.face.sound.feed(host.pairs(), tel[tel::PHASE_L], span);
    with_brush(&ui.painter_at(body), |b| {
        b.rect(b.snap_rect(body), Fill::Solid(p.deck));
        textures::lay(b, body, Tile::Carbon, p.weave0, 0.9);
        card(b, &m, &p, m.r(14.0, 46.0, 972.0, 390.0));
    });
    library(host, st, ui, &s, &m, &p, fs);
    strip(host, st, ui, &s, &m, &p, fs, cb);
    editor(host, st, ui, &s, &m, &p, tel, fs, cb);
    controls_row(host, st, ui, &s, &m, &p, tel, cb, tempo);
}

/// A card (`Plate::Card`) at `r`: its shadow, its face, its edge and a lit top.
fn card(b: &mut Brush, m: &Map, p: &FluctusInk, r: Rect) {
    let k = m.k;
    let radius = 6.0 * k;
    b.rrect(
        r.translate(vec2(0.0, 1.5 * k)),
        radius,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(
        r,
        radius,
        Fill::V(mix(p.card, p.white, 0.04), mix(p.card, p.black, 0.08)),
    );
    b.rrect_stroke(r, radius, k, p.edge);
}

/// A titled card on the board, the accent's mark before its title.
fn titled(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FluctusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    key: &'static str,
) {
    card(b, m, p, m.r(x, y, w, h));
    b.rrect(
        m.r(x + 10.0, y + 11.0, 3.0, 10.0),
        1.2 * m.k,
        Fill::Solid(p.acc),
    );
    Words::label(10.5, p.label).caps(1.47).put(
        b,
        s,
        m,
        (x + 19.0, y + 20.0),
        w - 30.0,
        Align2::LEFT_CENTER,
        Src::Key(key),
    );
}

/// A choice of keys drawn as the board draws them (`segmented`): a sunk trough, the chosen
/// key lit in the accent. Returns the key clicked.
#[allow(clippy::too_many_arguments)]
fn segmented(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FluctusInk,
    id: &str,
    rects: &[Rect],
    words: &[Src<'_>],
    chosen: Option<usize>,
    size: f32,
    glass: bool,
) -> (Option<usize>, Vec<egui::Response>) {
    let k = m.k;
    let (ground, ink, on_ink, acc) = if glass {
        (p.gl_b, p.g_label, p.black, p.acc_d)
    } else {
        (p.card, p.label, p.on_ink, p.acc)
    };
    let all = rects
        .iter()
        .copied()
        .reduce(|a, b| a.union(b))
        .unwrap_or(Rect::NOTHING);
    with_brush(ui.painter(), |b| {
        b.rrect(
            all,
            4.0 * k,
            Fill::Solid(mix(ground, p.seg_mix, p.seg_mix_a)),
        );
        b.rrect_stroke(all, 4.0 * k, 0.8 * k, p.well_edge);
    });
    let mut picked = None;
    let mut resps = Vec::with_capacity(rects.len());
    for (i, (&r, word)) in rects.iter().zip(words).enumerate() {
        let on = chosen == Some(i);
        let resp = ui.interact(r, ui.id().with((id, i)), Sense::click());
        let st = Look::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            if on {
                b.rrect(
                    r.shrink(2.0 * k),
                    3.0 * k,
                    Fill::V(mix(acc, p.white, 0.12), acc),
                );
            } else if st.hovered {
                b.rrect(
                    r.shrink(2.0 * k),
                    3.0 * k,
                    Fill::Solid(with_alpha(ink, 0.08)),
                );
            }
            let w = Words::new(size, if on { on_ink } else { ink });
            let w = if on { w.strong() } else { w };
            w.put_in(b, s, m.tk, r, egui::Align::Center, *word);
            if st.focused {
                crate::kit::focus_ring(b, r, 3.0 * k, s);
            }
        });
        if resp.clicked() {
            picked = Some(i);
        }
        resps.push(resp);
    }
    (picked, resps)
}

/// A shape's curve at `u` (0 … 1).
fn shape_curve(points: &[ShapePoint]) -> Curve {
    let mut arr = [None; POINTS];
    for (slot, q) in arr.iter_mut().zip(points) {
        *slot = Some(cantus_dsp::fluctus::CurvePoint {
            x: q[0],
            y: q[1],
            tension: q[2],
            shape: q[3] as u8,
        });
    }
    Curve::new(&arr, cantus_engine::fx::fluctus::shape_at)
}

/// A shape's tile: a small display of its own — a faint beat grid, the area under the curve
/// in the accent's gradient, the curve, the name on a dark band; the chosen one ringed.
#[allow(clippy::too_many_arguments)]
fn tile(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FluctusInk,
    r: Rect,
    points: &[ShapePoint],
    name: Src<'_>,
    on: bool,
    hot: bool,
) {
    let k = m.k;
    if on {
        b.rrect(
            r.expand(3.0 * k),
            7.0 * k,
            Fill::Solid(with_alpha(p.ring, 0.18)),
        );
    }
    b.rrect(r, 5.0 * k, Fill::V(p.gl_t, p.gl_b));
    let edge = if on {
        p.ring
    } else if hot {
        p.g_dim
    } else {
        p.black
    };
    b.rrect_stroke(r, 5.0 * k, if on { 1.4 } else { 0.8 } * k, edge);
    let g = Rect::from_min_max(
        r.min + vec2(6.0, 7.0) * k,
        pos2(r.right() - 6.0 * k, r.bottom() - 19.0 * k),
    );
    for i in 1..4 {
        let x = g.left() + g.width() * i as f32 / 4.0;
        b.vline(x, g.top(), g.bottom(), 0.8 * k, p.grid);
    }
    b.hline(g.left(), g.right(), g.bottom(), 0.8 * k, p.grid_hi);
    let c = shape_curve(points);
    let mut pts = [Pos2::ZERO; 41];
    for (i, q) in pts.iter_mut().enumerate() {
        let u = i as f32 / 40.0;
        *q = pos2(
            g.left() + g.width() * u,
            g.bottom() - g.height() * c.at(u.min(0.9999)),
        );
    }
    b.area(
        &pts,
        g.bottom(),
        with_alpha(p.acc_d, if on { 0.35 } else { 0.2 }),
    );
    let line = if on {
        p.acc_d
    } else {
        mix(p.acc_d, p.white, 0.35)
    };
    b.polyline(&pts, if on { 1.7 } else { 1.3 } * k, line);
    let band = Rect::from_min_max(
        pos2(r.left() + k, r.bottom() - 17.0 * k),
        pos2(r.right() - k, r.bottom() - k),
    );
    b.rrect(band, 4.0 * k, Fill::Solid(with_alpha(p.black, 0.85)));
    let w = Words::new(10.0, if on { p.g_ink } else { p.g_label });
    let w = if on { w.strong() } else { w };
    w.put_in(
        b,
        s,
        m.tk,
        band.shrink2(vec2(4.0 * k, 0.0)),
        egui::Align::Min,
        name,
    );
}

/// The library's rail: Factory | Mine, the shapes as tiles in their groups, «Save shape»
/// at the foot. A tile puts its shape on the curve (one step of undo); the shape the curve
/// is now is ringed.
fn library(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FluctusInk,
    fs: &FluctusSettings,
) {
    let k = m.k;
    let (x, y, w, h) = RAIL;
    let ed = &mut st.face;
    ed.hits.tabs = [m.r(x, y, w * 0.5, 24.0), m.r(x + w * 0.5, y, w * 0.5, 24.0)];
    let words = [
        Src::Key("fluctus.lib.factory"),
        Src::Key("fluctus.lib.mine"),
    ];
    let (picked, _) = segmented(
        ui,
        s,
        m,
        p,
        "fluctus-lib-tab",
        &ed.hits.tabs,
        &words,
        Some(usize::from(ed.mine)),
        10.5,
        false,
    );
    if let Some(i) = picked {
        ed.mine = i == 1;
        ed.first = 0;
    }
    if ed.mine && ed.user.is_none() {
        ed.user = Some(lib::read_dir(&lib::user_dir()).0);
    }
    let now = shape_now(fs);
    let (tw, th, gap) = ((w - 14.0) * 0.5, 50.0, 8.0);
    ed.hits.tiles = [Rect::NOTHING; 8];
    let mut chosen: Option<Vec<ShapePoint>> = None;
    if !ed.mine {
        let mut yy = y + 44.0;
        let mut i = 0;
        let mut g = 0;
        while i < FACTORY.len() {
            let group = FACTORY[i].group_key;
            let n = FACTORY[i..]
                .iter()
                .take_while(|f| f.group_key == group)
                .count();
            with_brush(ui.painter(), |b| {
                Words::label(9.5, p.dim).caps(1.14).put(
                    b,
                    s,
                    m,
                    (x, yy),
                    w,
                    Align2::LEFT_CENTER,
                    Src::Key(group),
                );
            });
            yy += 6.0;
            for j in 0..n {
                let f = &FACTORY[i + j];
                let r = m.r(
                    x + (j % 2) as f32 * (tw + gap),
                    yy + (j / 2) as f32 * (th + gap),
                    tw,
                    th,
                );
                ed.hits.tiles[(i + j).min(7)] = r;
                let resp = ui.interact(r, ui.id().with(("fluctus-tile", f.id)), Sense::click());
                let on = shapes::matches(&now, f.points);
                let hot = resp.hovered();
                with_brush(ui.painter(), |b| {
                    tile(b, s, m, p, r, f.points, Src::Key(f.name_key), on, hot);
                });
                if resp.clicked() && !on {
                    chosen = Some(f.points.to_vec());
                }
                if hot {
                    hint::set_text(
                        ui.ctx(),
                        frame::tr(f.name_key),
                        frame::tr("fluctus.lib.tip"),
                        Caps::NONE,
                    );
                }
            }
            yy += n.div_ceil(2) as f32 * (th + gap) + 12.0;
            i += n;
            g += 1;
        }
        let _ = g;
    } else {
        let mut gone = false;
        let user = ed.user.as_deref().unwrap_or(&[]);
        let rows_shown = 5;
        let rows = user.len().div_ceil(2);
        ed.first = ed.first.min(rows.saturating_sub(rows_shown));
        let rail = m.r(x, y + 30.0, w, h - 64.0);
        if ui.rect_contains_pointer(rail) && rows > rows_shown {
            let d = ui.input(|i| i.smooth_scroll_delta.y);
            if d < -1.0 {
                ed.first = (ed.first + 1).min(rows - rows_shown);
            } else if d > 1.0 {
                ed.first = ed.first.saturating_sub(1);
            }
        }
        if user.is_empty() {
            with_brush(ui.painter(), |b| {
                Words::new(10.5, p.dim).put(
                    b,
                    s,
                    m,
                    (x + w * 0.5, y + 120.0),
                    w,
                    Align2::CENTER_CENTER,
                    Src::Key("fluctus.lib.none"),
                );
            });
        }
        for (n, u) in user
            .iter()
            .enumerate()
            .skip(ed.first * 2)
            .take(rows_shown * 2)
        {
            let j = n - ed.first * 2;
            let r = m.r(
                x + (j % 2) as f32 * (tw + gap),
                y + 40.0 + (j / 2) as f32 * (th + gap),
                tw,
                th,
            );
            if j < 8 {
                ed.hits.tiles[j] = r;
            }
            let resp = ui.interact(r, ui.id().with(("fluctus-mine", &u.file)), Sense::click());
            let on = shapes::matches(&now, &u.points);
            let hot = resp.hovered();
            with_brush(ui.painter(), |b| {
                tile(b, s, m, p, r, &u.points, Src::Str(&u.name), on, hot);
            });
            if resp.clicked() && !on {
                chosen = Some(u.points.clone());
            }
            if hot {
                hint::set_text(
                    ui.ctx(),
                    &u.name,
                    frame::tr("fluctus.lib.mine_tip"),
                    Caps::NONE,
                );
            }
            // Right-click: take it away from the library (the file; never a project).
            if resp.secondary_clicked() {
                let _ = lib::delete(&lib::user_dir(), &u.file);
                gone = true;
            }
        }
        // Read the folder again on the next frame.
        if gone {
            ed.user = None;
        }
        if rows > rows_shown {
            let track = m.r(x + w - 3.0, y + 34.0, 3.0, h - 72.0);
            let share = rows_shown as f32 / rows as f32;
            let at = ed.first as f32 / rows as f32;
            with_brush(ui.painter(), |b| {
                b.rrect(track, 1.5 * k, Fill::Solid(with_alpha(p.dash, 0.25)));
                let thumb = Rect::from_min_size(
                    pos2(track.left(), track.top() + track.height() * at),
                    vec2(track.width(), track.height() * share),
                );
                b.rrect(thumb, 1.5 * k, Fill::Solid(with_alpha(p.dash, 0.8)));
            });
        }
    }
    if let Some(points) = chosen {
        let edits = shapes::shape_edits(&points);
        host.apply(&edits, "cmd.fluctus_shape", None);
    }
    // The foot: save the curve as a shape of the user's own.
    let foot = m.r(x, y + h - 30.0, w - 8.0, 28.0);
    ed.hits.save = foot;
    let resp = ui.interact(foot, ui.id().with("fluctus-save"), Sense::click());
    let hot = resp.hovered();
    with_brush(ui.painter(), |b| {
        let edge = if hot { p.acc } else { p.dash };
        b.dashed(
            &[
                foot.left_top(),
                foot.right_top(),
                foot.right_bottom(),
                foot.left_bottom(),
                foot.left_top(),
            ],
            1.1 * k,
            edge,
            4.0 * k,
            3.0 * k,
        );
        Words::new(14.0, p.acc_t).strong().put(
            b,
            s,
            m,
            (x + 12.0, y + h - 16.0),
            14.0,
            Align2::LEFT_CENTER,
            Src::Str("+"),
        );
        Words::new(10.5, p.label).strong().put(
            b,
            s,
            m,
            (x + 26.0, y + h - 16.0),
            w - 40.0,
            Align2::LEFT_CENTER,
            Src::Key("fluctus.lib.save"),
        );
    });
    if hot {
        hint::set_text(
            ui.ctx(),
            frame::tr("fluctus.lib.save"),
            frame::tr("fluctus.lib.save_tip"),
            Caps::NONE,
        );
    }
    if resp.clicked() {
        let dir = lib::user_dir();
        let taken = lib::read_dir(&dir).0;
        let name = lib::next_name(frame::tr("fluctus.lib.my"), &taken);
        if lib::save(&dir, &name, &now).is_ok() {
            ed.mine = true;
            ed.user = None;
        }
    }
}

/// A position in the cycle as a note value from the cycle's start: `x` of a cycle of `cb`
/// beats («3/32»), or its share of the cycle where no note value says it.
pub fn note_at(x: f32, cb: f32, out: &mut String) {
    let whole = x * cb / 4.0;
    if whole.abs() < 1e-5 {
        out.push('0');
        return;
    }
    for d in [1u32, 2, 4, 8, 16, 32, 64, 3, 6, 12, 24, 48, 96] {
        let n = whole * d as f32;
        if (n - n.round()).abs() < 1e-3 {
            let (mut a, mut b) = (n.round() as u32, d);
            let g = gcd(a, b);
            a /= g;
            b /= g;
            if b == 1 {
                let _ = write!(out, "{a}");
            } else {
                let _ = write!(out, "{a}/{b}");
            }
            return;
        }
    }
    let _ = write!(out, "{:.0} %", x * 100.0);
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 {
        a.max(1)
    } else {
        gcd(b, a % b)
    }
}

/// A well that is a parameter's cell: drag it, type in it, learn it (the kit's cell).
#[allow(clippy::too_many_arguments)]
fn well_param(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FluctusInk,
    key: &'static str,
    pill: controls::Pill<'_>,
    r: Rect,
) {
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: Look, l: &CellLook<'_>| {
        let kk = m.k;
        part::well(b, rect, 3.0 * kk, p.well, p.well_edge, p.white, kk);
        if (st.hovered || st.active) && !st.disabled {
            b.rrect_stroke(rect, 3.0 * kk, kk, with_alpha(p.acc, 0.7));
        }
        // Polish: the number and its unit as every other readout on the face writes them
        // («100 %», the unit dimmed — ADR 0175 rule 5), right-aligned in the well.
        let (num, unit) = bd::split(l.value);
        let inner = rect.shrink2(vec2(6.0 * kk, 0.0));
        if unit.is_empty() {
            Words::new(11.0, p.ink).mono().put_in(
                b,
                s,
                m.tk,
                inner,
                egui::Align::Max,
                Src::Str(num),
            );
        } else {
            let ink = Readout {
                value: p.ink,
                unit: p.dim,
                size: 11.0,
                unit_size: 9.5,
            };
            let split_x = inner.right() - 6.0 * kk * unit.chars().count().max(1) as f32 - 3.0 * kk;
            bd::readout(b, s, m, inner, split_x, l.value, &ink);
        }
        if st.focused {
            crate::kit::focus_ring(b, rect, 3.0 * kk, s);
        }
    };
    bd::knob(ui, s, host, key, pill, r, |r, _| r, &paint);
}

/// A segment shape's mark (the automation editor's six), in `r`.
fn segment_glyph(b: &mut Brush, r: Rect, kind: usize, ink: Color32, k: f32) {
    let x = |u: f32| r.left() + 5.0 * k + (r.width() - 10.0 * k) * u;
    let y = |v: f32| r.bottom() - 5.0 * k - (r.height() - 10.0 * k) * v;
    let w = 1.5 * k;
    match kind {
        0 => {
            let mut q = [Pos2::ZERO; 13];
            for (i, pt) in q.iter_mut().enumerate() {
                let u = i as f32 / 12.0;
                *pt = pos2(x(u), y(1.0 - (1.0 - u) * (1.0 - u)));
            }
            b.polyline(&q, w, ink);
        }
        1 => {
            let mut q = [Pos2::ZERO; 13];
            for (i, pt) in q.iter_mut().enumerate() {
                let u = i as f32 / 12.0;
                *pt = pos2(x(u), y(u * u * (3.0 - 2.0 * u)));
            }
            b.polyline(&q, w, ink);
        }
        2 => b.polyline(
            &[
                pos2(x(0.0), y(0.0)),
                pos2(x(0.5), y(0.0)),
                pos2(x(0.5), y(1.0)),
                pos2(x(1.0), y(1.0)),
            ],
            w,
            ink,
        ),
        3 => {
            let q: [Pos2; 8] = std::array::from_fn(|j| {
                let i = j / 2;
                let u = (i + j % 2) as f32 / 4.0;
                pos2(x(u), y(i as f32 / 3.0))
            });
            b.polyline(&q, w, ink);
        }
        4 => b.polyline(
            &[
                pos2(x(0.0), y(0.0)),
                pos2(x(0.15), y(0.0)),
                pos2(x(0.15), y(1.0)),
                pos2(x(0.45), y(1.0)),
                pos2(x(0.45), y(0.0)),
                pos2(x(0.65), y(0.0)),
                pos2(x(0.65), y(1.0)),
                pos2(x(1.0), y(1.0)),
            ],
            w,
            ink,
        ),
        _ => {
            let mut q = [Pos2::ZERO; 17];
            for (i, pt) in q.iter_mut().enumerate() {
                let u = i as f32 / 16.0;
                *pt = pos2(
                    x(u),
                    y(0.5 + 0.5 * cantus_dsp::math::sin(std::f32::consts::TAU * u)),
                );
            }
            b.polyline(&q, w, ink);
        }
    }
}

/// The chosen point's settings, in a strip above the glass: its number, its level and
/// place (wells that are its parameters), its segment's shape and tension; the legend of
/// the sound at the strip's right end.
#[allow(clippy::too_many_arguments)]
fn strip(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FluctusInk,
    fs: &FluctusSettings,
    cb: f32,
) {
    let k = m.k;
    let (x, y, w) = (206.0, 56.0, 770.0);
    let chosen = super::curve::marked_point(st, fs);
    st.selected = chosen;
    let ground = mix(p.card, p.black, if p.light { 0.04 } else { 0.18 });
    let lab = Words::label(10.0, p.label).caps(1.0);
    // Polish: words are put two points under the strip's middle (y + 17) — a line's box
    // centres its capitals two points high — so they read level with the wells' numbers.
    // The point's number follows its word (in board points), whatever its language's length.
    let point_end = with_brush(ui.painter(), |b| {
        let r = m.r(x, y, w, 30.0);
        b.rrect(r, 5.0 * k, Fill::Solid(ground));
        b.rrect_stroke(r, 5.0 * k, 0.8 * k, p.well_edge);
        let said = lab.put(
            b,
            s,
            m,
            (x + 10.0, y + 17.0),
            60.0,
            Align2::LEFT_CENTER,
            Src::Key("fluctus.strip.point"),
        );
        // The legend of the sound, from the strip's right end.
        let after = Words::new(10.0, p.label).put(
            b,
            s,
            m,
            (x + w - 10.0, y + 17.0),
            70.0,
            Align2::RIGHT_CENTER,
            Src::Key("fluctus.after"),
        );
        let sw = Rect::from_center_size(
            pos2(after.left() - 9.0 * k, m.p(0.0, y + 15.0).y),
            vec2(10.0, 9.0) * k,
        );
        b.rect(sw, Fill::Solid(with_alpha(p.acc, 0.45)));
        let before_right = (sw.left() - m.p(0.0, 0.0).x) / k - 9.0;
        let before = Words::new(10.0, p.label).put(
            b,
            s,
            m,
            (before_right, y + 17.0),
            70.0,
            Align2::RIGHT_CENTER,
            Src::Key("fluctus.before"),
        );
        b.hline(
            before.left() - 15.0 * k,
            before.left() - 4.0 * k,
            m.p(0.0, y + 15.0).y,
            1.4 * k,
            p.dim,
        );
        (said.right() - m.p(0.0, 0.0).x) / k
    });
    let badge = point_end + 12.0;
    let Some(n) = chosen else {
        with_brush(ui.painter(), |b| {
            Words::new(10.5, p.dim).put(
                b,
                s,
                m,
                (x + 80.0, y + 15.0),
                400.0,
                Align2::LEFT_CENTER,
                Src::Key("fluctus.no_point"),
            );
        });
        return;
    };
    let keys = point_keys()[n];
    let (pts, count) = curve_points(fs);
    let place = pts[..count].iter().position(|(i, _)| *i == n).unwrap_or(0) + 1;
    with_brush(ui.painter(), |b| {
        let c = m.p(badge, y + 15.0);
        b.circle(c, 8.0 * k, Fill::Solid(p.white));
        b.circle_stroke(c, 8.0 * k, 2.0 * k, p.acc);
        const PLACES: [&str; 16] = [
            "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16",
        ];
        let num = PLACES[place.clamp(1, 16) - 1];
        Words::new(10.0, p.black).strong().put_in(
            b,
            s,
            m.tk,
            Rect::from_center_size(c, vec2(16.0, 16.0) * k),
            egui::Align::Center,
            Src::Str(num),
        );
        lab.put(
            b,
            s,
            m,
            (badge + 16.0, y + 17.0),
            x + 128.0 - (badge + 16.0),
            Align2::LEFT_CENTER,
            Src::Key("fluctus.strip.level"),
        );
        lab.put(
            b,
            s,
            m,
            (x + 190.0, y + 17.0),
            24.0,
            Align2::LEFT_CENTER,
            Src::Key("fluctus.strip.at"),
        );
        lab.put(
            b,
            s,
            m,
            (x + 274.0, y + 17.0),
            64.0,
            Align2::LEFT_CENTER,
            Src::Key("fluctus.strip.segment"),
        );
        lab.put(
            b,
            s,
            m,
            (x + 516.0, y + 17.0),
            60.0,
            Align2::LEFT_CENTER,
            Src::Key("fluctus.strip.tension"),
        );
    });
    let ed = &mut st.face;
    // Polish: the wells a step narrower and the keys closer, so the legend at the strip's
    // right end has room for its words in every language («— Antes ■ Después»).
    ed.hits.level = m.r(x + 132.0, y + 5.0, 52.0, 20.0);
    ed.hits.at = m.r(x + 214.0, y + 5.0, 52.0, 20.0);
    ed.hits.tension = m.r(x + 578.0, y + 5.0, 56.0, 20.0);
    well_param(host, ui, s, m, p, keys[2], &modfx::pct_pill, ed.hits.level);
    let at = |v: f32, out: &mut String| note_at(v, cb, out);
    well_param(host, ui, s, m, p, keys[1], &at, ed.hits.at);
    // A true minus (U+2212), as every other readout on the faces writes it.
    let tension = |v: f32, out: &mut String| {
        let sign = if v < -0.005 { '\u{2212}' } else { '+' };
        let _ = write!(out, "{sign}{:.2}", v.abs());
    };
    well_param(host, ui, s, m, p, keys[3], &tension, ed.hits.tension);
    // The segment's shape: six keys.
    let now = host.spec().get(keys[4]).round().max(0.0) as usize;
    let name = frame::tr("fx.fluctus.p.s");
    for (j, seg_key) in SEGMENT_KEYS.iter().enumerate() {
        let r = m.r(x + 340.0 + j as f32 * 28.0, y + 4.0, 26.0, 22.0);
        ed.hits.segments[j] = r;
        let on = j == now;
        let resp = ui.interact(r, ui.id().with(("fluctus-seg", j)), Sense::click());
        let word = frame::tr(seg_key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let lk = Look::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            if on {
                b.rrect(r, 3.0 * k, Fill::Solid(p.acc));
            } else {
                b.rrect(r, 3.0 * k, Fill::V(p.btn0, p.btn1));
                b.rrect_stroke(
                    r,
                    3.0 * k,
                    0.8 * k,
                    if lk.hovered { p.label } else { p.well_edge },
                );
            }
            segment_glyph(b, r, j, if on { p.on_ink } else { p.btn_ink }, k);
            if lk.focused {
                crate::kit::focus_ring(b, r, 3.0 * k, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, keys[4], name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set(keys[4], j as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), word, frame::tr("fluctus.segment_tip"), Caps::NONE);
        }
    }
}

/// The segment shapes' names, by index.
const SEGMENT_KEYS: [&str; 6] = [
    "fluctus.shape.0",
    "fluctus.shape.1",
    "fluctus.shape.2",
    "fluctus.shape.3",
    "fluctus.shape.4",
    "fluctus.shape.5",
];

/// The plot's two cycles: x of a place `u` (0 … 2) and back, y of a level and back.
#[derive(Copy, Clone, Debug)]
struct Plot {
    r: Rect,
}

impl Plot {
    fn x(&self, u: f32) -> f32 {
        self.r.left() + self.r.width() * u * 0.5
    }
    fn y(&self, v: f32) -> f32 {
        self.r.bottom() - self.r.height() * v
    }
    /// The place in the cycle (0 … 1) under screen x, and which cycle.
    fn u(&self, px: f32) -> (f32, usize) {
        let t = ((px - self.r.left()) / self.r.width() * 2.0).clamp(0.0, 1.9999);
        (t.fract(), t as usize)
    }
    /// The place under screen x over both cycles (0 … 2).
    fn t(&self, px: f32) -> f32 {
        ((px - self.r.left()) / self.r.width() * 2.0).clamp(0.0, 1.9999)
    }
    fn v(&self, py: f32) -> f32 {
        ((self.r.bottom() - py) / self.r.height()).clamp(0.0, 1.0)
    }
}

/// The steps of the chosen grid in one cycle of `cb` beats (0: off).
fn grid_steps(grid: usize, cb: f32) -> f32 {
    let beats = GRIDS[grid.min(GRIDS.len() - 1)].1;
    if beats <= 0.0 {
        0.0
    } else {
        (cb / beats).round().max(1.0)
    }
}

/// The glass: its title and the grid's keys on top, the beat grid, the sound before and
/// after, the curve over two cycles with its points, the playhead; edited with the pointer.
#[allow(clippy::too_many_arguments)]
fn editor(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FluctusInk,
    tel: &[f32; 64],
    fs: &FluctusSettings,
    cb: f32,
) {
    let k = m.k;
    let (ex, ey, ew, eh) = GLASS;
    let glass = m.r(ex, ey, ew, eh);
    with_brush(ui.painter(), |b| {
        b.rrect(glass.expand(k), 5.0 * k, Fill::Solid(p.black));
        b.rrect(glass, 4.0 * k, Fill::V(p.gl_t, p.gl_b));
        Words::label(10.0, p.g_dim).caps(1.2).put(
            b,
            s,
            m,
            (ex + 12.0, ey + 16.0),
            228.0,
            Align2::LEFT_CENTER,
            Src::Key("fluctus.title"),
        );
        Words::label(9.5, p.g_dim).caps(0.7).put(
            b,
            s,
            m,
            (ex + 474.0, ey + 16.0),
            58.0,
            Align2::RIGHT_CENTER,
            Src::Key("fluctus.grid"),
        );
    });
    // The grid the points land on, beside the title.
    for (i, r) in st.face.hits.grid.iter_mut().enumerate() {
        let wide = if i >= 5 { 40.0 } else { 34.0 };
        let left = ex + 480.0 + [0.0, 34.0, 68.0, 102.0, 136.0, 170.0, 210.0][i];
        *r = m.r(left, ey + 6.0, wide, 20.0);
    }
    let words: [Src<'_>; 7] = std::array::from_fn(|i| {
        let w = GRIDS[i].0;
        if w.starts_with("fluctus.") {
            Src::Key(w)
        } else {
            Src::Str(w)
        }
    });
    let hits_grid = st.face.hits.grid;
    let (picked, resps) = segmented(
        ui,
        s,
        m,
        p,
        "fluctus-grid",
        &hits_grid,
        &words,
        Some(st.face.grid),
        9.5,
        true,
    );
    if let Some(i) = picked {
        st.face.grid = i;
    }
    if resps.iter().any(|r| r.hovered()) {
        hint::set_text(
            ui.ctx(),
            frame::tr("fluctus.grid_name"),
            frame::tr("fluctus.grid_tip"),
            Caps::NONE,
        );
    }
    // The draw tools (ADR 0196), between the title and the grid: a mode, or a random curve
    // at once.
    if let Some(i) = tools(ui, s, m, p, st) {
        if i < 3 {
            st.face.tool = i;
            st.face.stroke.clear();
        } else {
            random(host, st, cb);
        }
    }
    let plot = Plot {
        r: Rect::from_min_max(m.p(PX0, YTOP), m.p(PX1, YBOT)),
    };
    st.face.hits.plot = plot.r;
    st.plot = Some(plot.r);
    let resp = ui.interact(
        plot.r,
        ui.id().with("fluctus-face-curve"),
        Sense::click_and_drag(),
    );
    edit(host, st, ui, &resp, plot, fs, cb, k);
    // What is drawn is what is now set (the edit above may have moved it).
    let fs = cantus_engine::fx::fluctus::settings(host.spec());
    let steps = grid_steps(st.face.grid, cb);
    let ed = &mut st.face;
    with_brush(&ui.painter_at(glass), |b| {
        // The beat grid: the chosen grid's steps (or sixteenths of the cycle), the cycles'
        // starts brighter; under it the time in note values.
        let minor = if steps > 0.0 && steps <= 32.0 {
            steps
        } else {
            16.0
        };
        let n = (minor * 2.0) as usize;
        for i in 0..=n {
            let u = 2.0 * i as f32 / n as f32;
            let major = (u.fract()).abs() < 1e-4;
            let x = plot.x(u);
            let col = if major { p.grid_hi } else { p.grid };
            b.vline(
                x,
                plot.r.top() - 8.0 * k,
                plot.r.bottom(),
                if major { 1.2 } else { 0.8 } * k,
                col,
            );
        }
        for q in 0..=4 {
            let u = q as f32 * 0.5;
            ed.buf.clear();
            note_at(u, cb, &mut ed.buf);
            Words::new(10.0, p.g_dim).mono().put(
                b,
                s,
                m,
                (PX0 + (PX1 - PX0) * u * 0.5, YBOT + 19.0),
                60.0,
                Align2::CENTER_CENTER,
                Src::Str(&ed.buf),
            );
        }
        for (v, word) in [(1.0, "100 %"), (0.5, "50 %"), (0.0, "0 %")] {
            let y = plot.y(v);
            b.hline(plot.r.left(), plot.r.right(), y, k, p.grid);
            Words::new(9.5, p.g_dim).mono().put_in(
                b,
                s,
                m.tk,
                Rect::from_min_max(
                    pos2(glass.left(), y - 8.0 * k),
                    pos2(plot.r.left() - 14.0 * k, y + 8.0 * k),
                ),
                egui::Align::Max,
                Src::Str(word),
            );
        }
        // The sound: before as a grey contour, after filled in the accent.
        if ed.sound.any() {
            let mid = (plot.r.top() + plot.r.bottom()) * 0.5;
            let amp = plot.r.height() * 0.36;
            let peak = ed.sound.before.iter().fold(1e-6f32, |a, v| a.max(*v));
            let mut top_a = [Pos2::ZERO; COLS * 2];
            let mut bot_a = [Pos2::ZERO; COLS * 2];
            let mut top_b = [Pos2::ZERO; COLS * 2];
            let mut bot_b = [Pos2::ZERO; COLS * 2];
            for i in 0..COLS * 2 {
                let c = i % COLS;
                let x = plot.x(2.0 * i as f32 / (COLS * 2 - 1) as f32);
                let hb = amp * (ed.sound.before[c] / peak).min(1.0);
                let ha = amp * (ed.sound.after[c] / peak).min(1.0);
                top_b[i] = pos2(x, mid - hb);
                bot_b[i] = pos2(x, mid + hb);
                top_a[i] = pos2(x, mid - ha);
                bot_a[i] = pos2(x, mid + ha);
            }
            // Quieter than the curve (review: the curve leads): the after a soft fill, the
            // before a faint contour.
            b.between(&top_a, &bot_a, with_alpha(p.acc_d, 0.2));
            b.polyline(&top_b, k, with_alpha(p.g_dim, 0.5));
            b.polyline(&bot_b, k, with_alpha(p.g_dim, 0.5));
        }
        // The curve over two cycles.
        let c = Curve::new(&fs.points, cantus_engine::fx::fluctus::shape_at);
        let mut line = [Pos2::ZERO; 401];
        for (i, q) in line.iter_mut().enumerate() {
            let u = 2.0 * i as f32 / 400.0;
            let ph = if i == 400 { 0.9999 } else { u.fract() };
            *q = pos2(plot.x(u), plot.y(c.at(ph)));
        }
        b.polyline(&line, 2.4 * k, p.acc_d);
        // Its points, in both cycles; the chosen one large, numbered under it.
        let (pts, count) = curve_points(&fs);
        for (place, (n, q)) in pts[..count].iter().enumerate() {
            for cyc in 0..2 {
                let at = pos2(plot.x(q.x + cyc as f32), plot.y(q.y));
                if st.selected == Some(*n) {
                    b.circle(at, 12.0 * k, Fill::Solid(with_alpha(p.acc_d, 0.22)));
                    b.circle(at, 7.0 * k, Fill::Solid(p.white));
                    b.circle_stroke(at, 7.0 * k, 2.0 * k, p.acc_d);
                    if cyc == 0 {
                        ed.buf.clear();
                        let _ = write!(ed.buf, "{}", place + 1);
                        let below = if q.y > 0.15 { 22.0 } else { -22.0 };
                        // At the cycle's ends the number steps in, clear of the level scale's
                        // «0%» and «100%» beside the plot.
                        let side = if q.x < 0.04 {
                            16.0
                        } else if q.x > 0.96 {
                            -16.0
                        } else {
                            0.0
                        };
                        Words::new(10.0, p.g_ink).strong().put_in(
                            b,
                            s,
                            m.tk,
                            Rect::from_center_size(
                                at + vec2(side * k, below * k),
                                vec2(20.0, 14.0) * k,
                            ),
                            egui::Align::Center,
                            Src::Str(&ed.buf),
                        );
                    }
                } else {
                    b.circle(at, 4.5 * k, Fill::Solid(p.acc_d));
                    b.circle_stroke(at, 4.5 * k, 1.2 * k, p.black);
                }
            }
        }
        // The playhead: where the unit is in its cycle, in the cycle the song is in.
        if tel[tel::BLOCKS] > 0.0 && tel[tel::PLAYING] > 0.5 {
            let t = host.transport();
            let cyc = t.playing_at.map_or(0, |ticks| {
                let per = f64::from(cb) * cantus_core::PPQ as f64;
                ((ticks as f64 / per).floor() as i64).rem_euclid(2) as usize
            });
            let ph = tel[tel::PHASE_L].clamp(0.0, 0.9999);
            let x = plot.x(ph + cyc as f32);
            b.vline(x, plot.r.top() - 8.0 * k, plot.r.bottom(), 1.2 * k, p.cyan);
            b.circle(pos2(x, plot.y(c.at(ph))), 4.5 * k, Fill::Solid(p.cyan));
        }
    });
    // A stroke being drawn (ADR 0196): the pencil's path or the line, over the curve.
    if st.face.stroke.len() > 1 {
        let stroke = &st.face.stroke;
        with_brush(ui.painter(), |b| {
            let pts: Vec<Pos2> = stroke
                .iter()
                .map(|q| pos2(plot.x(q[0]), plot.y(q[1])))
                .collect();
            b.polyline(&pts, 2.0 * k, p.cyan);
            for q in [pts[0], pts[pts.len() - 1]] {
                b.circle(q, 3.5 * k, Fill::Solid(p.cyan));
            }
        });
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("fluctus.curve_tip"),
            frame::tr(if st.face.tool == 0 {
                "fluctus.curve_how"
            } else {
                TOOL_KEYS[st.face.tool]
            }),
            Caps::NONE,
        );
    }
    if fs.depth == 0.0 {
        modfx::idle_note(ui, s, plot.r, "fluctus.idle");
    }
}

/// How near a point the pointer must be to take it, points at 100 %.
const NEAR: f32 = 9.0;

/// The nearest point within reach of `at`, in either cycle, by number.
fn nearest(fs: &FluctusSettings, plot: Plot, at: Pos2, k: f32) -> Option<usize> {
    let (pts, n) = curve_points(fs);
    pts[..n]
        .iter()
        .flat_map(|(i, q)| {
            (0..2).map(move |c| (*i, pos2(plot.x(q.x + c as f32), plot.y(q.y)).distance(at)))
        })
        .filter(|(_, d)| *d <= NEAR * k)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// The point whose segment holds `u` (0 … 1), by number.
fn segment_at(fs: &FluctusSettings, u: f32) -> Option<usize> {
    let (pts, n) = curve_points(fs);
    if n == 0 {
        return None;
    }
    let i = pts[..n].partition_point(|(_, q)| q.x <= u);
    Some(if i == 0 { pts[n - 1].0 } else { pts[i - 1].0 })
}

/// The pointer on the curve: drag a point (on the chosen grid; Shift: off it), drag a
/// segment up or down to bend it, double-click to add a point or take one away.
#[allow(clippy::too_many_arguments)]
fn edit(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &egui::Ui,
    resp: &egui::Response,
    plot: Plot,
    fs: &FluctusSettings,
    cb: f32,
    k: f32,
) {
    use super::curve::Grab;
    if st.face.tool != 0 {
        draw(host, st, ui, resp, plot, fs, cb);
        return;
    }
    let fine = ui.input(|i| i.modifiers.shift);
    let steps = grid_steps(st.face.grid, cb);
    let place = |px: f32| {
        let (u, _) = plot.u(px);
        if fine || steps <= 0.0 {
            u
        } else {
            ((u * steps).round() / steps).min(1.0)
        }
    };
    if resp.drag_started() {
        let origin = ui.input(|i| i.pointer.press_origin());
        if let Some(at) = origin.or(resp.interact_pointer_pos()) {
            st.gesture += 1;
            st.drag = match nearest(fs, plot, at, k) {
                Some(n) => {
                    st.selected = Some(n);
                    Some(Grab::Point(n))
                }
                None => segment_at(fs, plot.u(at.x).0).map(|n| Grab::Tension {
                    n,
                    from: fs.points[n].map_or(0.0, |q| q.tension),
                    y0: at.y,
                }),
            };
        }
    }
    if let (Some(g), Some(at), true) = (st.drag, resp.interact_pointer_pos(), resp.dragged()) {
        match g {
            Grab::Point(n) => {
                let keys = point_keys()[n];
                host.apply(
                    &[(keys[1], Some(place(at.x))), (keys[2], Some(plot.v(at.y)))],
                    "cmd.fluctus_point",
                    Some(st.gesture),
                );
            }
            Grab::Tension { n, from, y0 } => {
                // Dragging up bulges the segment up, whichever way it runs.
                let (pts, count) = curve_points(fs);
                let j = pts[..count].iter().position(|(i, _)| *i == n);
                let rising = j.is_none_or(|j| pts[(j + 1) % count].1.y >= pts[j].1.y);
                let delta = (y0 - at.y) / (80.0 * k);
                let t = if rising { from - delta } else { from + delta };
                let key = point_keys()[n][3];
                host.set(key, t.clamp(-1.0, 1.0), Some(key));
            }
        }
    }
    if resp.drag_stopped() && st.drag.take().is_some() {
        host.end_gesture();
    }
    if resp.clicked() {
        if let Some(at) = resp.interact_pointer_pos() {
            if let Some(n) = nearest(fs, plot, at, k) {
                st.selected = Some(n);
            }
        }
    }
    if resp.double_clicked() {
        let Some(at) = resp.interact_pointer_pos() else {
            return;
        };
        let used = fs.points.iter().flatten().count();
        match nearest(fs, plot, at, k) {
            Some(n) if used > 1 => {
                let keys = point_keys()[n];
                let mut edits: [(&str, Option<f32>); 5] = [(keys[0], Some(0.0)); 5];
                for f in 1..5 {
                    edits[f] = (keys[f], None);
                }
                host.apply(&edits, "cmd.fluctus_point_remove", None);
                if st.selected == Some(n) {
                    st.selected = None;
                }
            }
            Some(_) => {}
            None => {
                if let Some(n) = (0..POINTS).find(|n| fs.points[*n].is_none()) {
                    let keys = point_keys()[n];
                    host.apply(
                        &[
                            (keys[0], Some(1.0)),
                            (keys[1], Some(place(at.x))),
                            (keys[2], Some(plot.v(at.y))),
                            (keys[3], Some(0.0)),
                            (keys[4], Some(0.0)),
                        ],
                        "cmd.fluctus_point_add",
                        None,
                    );
                    st.selected = Some(n);
                }
            }
        }
    }
}

/// A ring's cell (`rcell` on the board): its name over it, the value ring, its readout in
/// a well; `hero` the large one.
#[allow(clippy::too_many_arguments)]
fn ring_cell(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FluctusInk,
    (key, pill, label): (&'static str, controls::Pill<'_>, &'static str),
    (cx, top): (f32, f32),
    hero: bool,
) -> Rect {
    let r_ring = if hero { 34.0 } else { 24.0 };
    let wh = if hero { 24.0 } else { 19.0 };
    let w = 110.0;
    let h = 26.0 + 2.0 * r_ring + 10.0 + wh;
    let rect = m.r(cx - w * 0.5, top, w, h);
    let value = if hero { hero_well } else { small_well };
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: Look, l: &CellLook<'_>| {
        let Some(kl) = bd::look(l) else {
            return;
        };
        let kk = rect.width() / w;
        let top = Rect::from_min_size(rect.min, vec2(rect.width(), 20.0 * kk));
        Words::label(if hero { 11.0 } else { 10.5 }, p.label)
            .caps(1.32)
            .put_in(b, s, m.tk, top, egui::Align::Center, Src::Key(label));
        let c = pos2(rect.center().x, rect.top() + (26.0 + r_ring) * kk);
        let rr = r_ring * kk;
        let from = if (kl.default - 0.5).abs() < 0.02 {
            0.5
        } else {
            0.0
        };
        let ink = RingInk {
            track: p.track,
            arc: if st.disabled { p.dim } else { p.acc },
            body: p.body,
            dot: p.white,
            shade: p.black,
            light: p.white,
        };
        part::ring(
            b,
            c,
            rr,
            kl.value,
            from,
            if hero { 4.4 } else { 3.2 } * kk,
            &ink,
            kk,
        );
        if (st.hovered || st.active) && !st.disabled {
            b.circle_stroke(c, rr + 4.0 * kk, kk, with_alpha(p.acc, 0.55));
        }
        let well = value(rect, s);
        part::well(b, well, 4.0 * kk, p.well, p.well_edge, p.white, kk);
        let ink = Readout {
            value: p.ink,
            unit: p.dim,
            size: if hero { 16.0 } else { 11.5 },
            unit_size: if hero { 11.5 } else { 9.5 },
        };
        bd::readout(b, s, m, well, well.center().x + 4.0 * kk, l.value, &ink);
        bd::marks(b, c, rr + 4.0 * kk, s, st, l);
    };
    bd::knob(ui, s, host, key, pill, rect, value, &paint);
    rect
}

/// A hero ring's well, at its cell's foot.
fn hero_well(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / 110.0;
    Rect::from_min_size(
        pos2(rect.center().x - 43.0 * kk, rect.bottom() - 24.0 * kk),
        vec2(86.0, 24.0) * kk,
    )
}

/// A small ring's well, at its cell's foot.
fn small_well(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / 110.0;
    Rect::from_min_size(
        pos2(rect.center().x - 31.0 * kk, rect.bottom() - 19.0 * kk),
        vec2(62.0, 19.0) * kk,
    )
}

/// A value's well that is its whole cell.
fn whole(rect: Rect, _s: &Style) -> Rect {
    rect
}

/// What starts the cycle, by the `trigger` parameter's value (ADR 0196).
const TRIGGER_KEYS: [&str; 3] = [
    "fluctus.trigger.0",
    "fluctus.trigger.1",
    "fluctus.trigger.2",
];

/// The draw tools' words (ADR 0196): select, pencil, line, random.
const TOOL_KEYS: [&str; 4] = [
    "fluctus.tool.0",
    "fluctus.tool.1",
    "fluctus.tool.2",
    "fluctus.tool.3",
];

/// The draw tools' keys on the glass (ADR 0196): select, pencil and line — the one in use
/// lit — and random, which draws at once. Returns the key clicked.
fn tools(ui: &mut egui::Ui, s: &Style, m: &Map, p: &FluctusInk, st: &mut State) -> Option<usize> {
    let k = m.k;
    let (ex, ey, _, _) = GLASS;
    for (i, r) in st.face.hits.tools.iter_mut().enumerate() {
        *r = m.r(ex + 300.0 + i as f32 * 28.0, ey + 6.0, 26.0, 20.0);
    }
    let rects = st.face.hits.tools;
    let all = rects[0].union(rects[3]);
    with_brush(ui.painter(), |b| {
        b.rrect(
            all,
            4.0 * k,
            Fill::Solid(mix(p.gl_b, p.seg_mix, p.seg_mix_a)),
        );
        b.rrect_stroke(all, 4.0 * k, 0.8 * k, p.well_edge);
        Words::label(9.5, p.g_dim).caps(1.14).put(
            b,
            s,
            m,
            (ex + 294.0, ey + 16.0),
            60.0,
            Align2::RIGHT_CENTER,
            Src::Key("fluctus.draw"),
        );
    });
    let mut clicked = None;
    for (i, &r) in rects.iter().enumerate() {
        let on = i < 3 && st.face.tool == i;
        let resp = ui.interact(r, ui.id().with(("fluctus-tool", i)), Sense::click());
        let word = frame::tr(TOOL_KEYS[i]);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let look = Look::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            if on {
                b.rrect(
                    r.shrink(2.0 * k),
                    3.0 * k,
                    Fill::V(mix(p.acc_d, p.white, 0.12), p.acc_d),
                );
            } else if look.hovered {
                b.rrect(
                    r.shrink(2.0 * k),
                    3.0 * k,
                    Fill::Solid(with_alpha(p.g_label, 0.08)),
                );
            }
            tool_glyph(b, r, i, if on { p.black } else { p.g_label }, k);
            if look.focused {
                crate::kit::focus_ring(b, r, 3.0 * k, s);
            }
        });
        if resp.hovered() {
            hint::set_text(ui.ctx(), frame::tr("fluctus.draw"), word, Caps::NONE);
        }
        if resp.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}

/// A draw tool's glyph in its key: an arrow, a pencil, a line between two points, a die.
fn tool_glyph(b: &mut Brush, r: Rect, kind: usize, ink: Color32, k: f32) {
    let c = r.center();
    let at = |x: f32, y: f32| pos2(c.x + x * k, c.y + y * k);
    match kind {
        0 => {
            let pts = [
                at(-3.0, -6.0),
                at(-3.0, 5.0),
                at(-0.4, 2.6),
                at(1.6, 6.6),
                at(3.4, 5.8),
                at(1.4, 1.8),
                at(4.6, 1.6),
                at(-3.0, -6.0),
            ];
            b.polyline(&pts, 1.2 * k, ink);
        }
        1 => {
            b.segment(at(-2.6, 2.6), at(4.6, -4.6), 3.0 * k, ink, false);
            b.polygon(&[at(-3.7, 1.5), at(-1.5, 3.7), at(-5.6, 5.6)], ink);
        }
        2 => {
            b.segment(at(-5.5, 4.5), at(5.5, -4.5), 1.3 * k, ink, true);
            b.circle(at(-5.5, 4.5), 2.0 * k, Fill::Solid(ink));
            b.circle(at(5.5, -4.5), 2.0 * k, Fill::Solid(ink));
        }
        _ => {
            let d = Rect::from_center_size(c, vec2(11.0, 11.0) * k);
            b.rrect_stroke(d, 2.2 * k, 1.2 * k, ink);
            for (x, y) in [(-2.6, -2.6), (0.0, 0.0), (2.6, 2.6)] {
                b.circle(at(x, y), 1.1 * k, Fill::Solid(ink));
            }
        }
    }
}

/// A random stepped curve on the grid (ADR 0196): one held level per step, in eighths, from
/// the editor's seed — one command, one undo.
fn random(host: &mut dyn FxHost, st: &mut State, cb: f32) {
    st.face.seed = st.face.seed.wrapping_add(1);
    let steps = grid_steps(st.face.grid, cb);
    let steps = if steps <= 0.0 {
        8
    } else {
        (steps as usize).clamp(2, POINTS)
    };
    let pts = random_shape(st.face.seed, steps);
    host.apply(&shapes::shape_edits(&pts), "cmd.fluctus_draw", None);
}

/// `steps` held levels from `seed`, the same for the same seed.
pub fn random_shape(seed: u32, steps: usize) -> Vec<ShapePoint> {
    let mut x = seed.wrapping_mul(0x9E37_79B9) | 1;
    (0..steps)
        .map(|i| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            let v = (x >> 8) as f32 / 16_777_216.0;
            [i as f32 / steps as f32, (v * 8.0).round() / 8.0, 0.0, 2.0]
        })
        .collect()
}

/// The pencil's and the line's drag on the glass (ADR 0196): the stroke is kept as the
/// pointer moves and drawn over the curve; on release it becomes the curve's points — one
/// command («Draw Fluctus's curve»), one undo.
fn draw(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &egui::Ui,
    resp: &egui::Response,
    plot: Plot,
    fs: &FluctusSettings,
    cb: f32,
) {
    let ed = &mut st.face;
    let here = |pos: Pos2| [plot.t(pos.x), plot.v(pos.y)];
    if resp.drag_started() {
        ed.stroke.clear();
        let origin = ui.input(|i| i.pointer.press_origin());
        if let Some(pos) = origin.or(resp.interact_pointer_pos()) {
            ed.stroke.push(here(pos));
        }
    }
    if resp.dragged() && !ed.stroke.is_empty() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let q = here(pos);
            if ed.tool == 1 {
                let last = ed.stroke[ed.stroke.len() - 1];
                if (last[0] - q[0]).abs() > 0.002 || (last[1] - q[1]).abs() > 0.004 {
                    ed.stroke.push(q);
                }
            } else {
                ed.stroke.truncate(1);
                ed.stroke.push(q);
            }
        }
    }
    if resp.drag_stopped() && !ed.stroke.is_empty() {
        let stroke = std::mem::take(&mut ed.stroke);
        let fine = ui.input(|i| i.modifiers.shift);
        let steps = if fine { 0.0 } else { grid_steps(ed.grid, cb) };
        let pts = if ed.tool == 1 {
            pencil(&stroke)
        } else {
            line(&shape_now(fs), &stroke, steps)
        };
        if pts.len() >= 2 {
            host.apply(&shapes::shape_edits(&pts), "cmd.fluctus_draw", None);
        }
    }
}

/// A pencil's path (places over both cycles, levels) as the curve's points: in the cycle
/// it began in, in place order, thinned to what the curve holds.
pub fn pencil(stroke: &[[f32; 2]]) -> Vec<ShapePoint> {
    let Some(first) = stroke.first() else {
        return Vec::new();
    };
    let cyc = first[0].floor();
    let pts: Vec<[f32; 2]> = stroke
        .iter()
        .map(|q| [(q[0] - cyc).clamp(0.0, 1.0), q[1].clamp(0.0, 1.0)])
        .collect();
    thin(&pts, POINTS)
        .into_iter()
        .map(|q| [q[0], q[1], 0.0, 0.0])
        .collect()
}

/// A line dragged from the stroke's first place to its last (on the grid of `steps`, 0:
/// off): the points between them give way to its two ends.
pub fn line(now: &[ShapePoint], stroke: &[[f32; 2]], steps: f32) -> Vec<ShapePoint> {
    let (Some(a), Some(z)) = (stroke.first(), stroke.last()) else {
        return Vec::new();
    };
    let cyc = a[0].floor();
    let snap = |t: f32| {
        let u = (t - cyc).clamp(0.0, 1.0);
        if steps > 0.0 {
            (u * steps).round() / steps
        } else {
            u
        }
    };
    let (mut a, mut z) = ([snap(a[0]), a[1]], [snap(z[0]), z[1]]);
    if z[0] < a[0] {
        std::mem::swap(&mut a, &mut z);
    }
    if z[0] - a[0] < 1e-3 {
        return Vec::new();
    }
    let mut out: Vec<ShapePoint> = now
        .iter()
        .filter(|q| q[0] < a[0] - 1e-4 || q[0] > z[0] + 1e-4)
        .take(POINTS - 2)
        .copied()
        .collect();
    out.push([a[0], a[1], 0.0, 0.0]);
    out.push([z[0], z[1], 0.0, 0.0]);
    out.sort_by(|p, q| p[0].total_cmp(&q[0]));
    out
}

/// A path thinned (Ramer–Douglas–Peucker) to at most `most` points: in place order, the
/// tolerance raised until it fits.
pub fn thin(path: &[[f32; 2]], most: usize) -> Vec<[f32; 2]> {
    let mut pts = path.to_vec();
    pts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    pts.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-4);
    if pts.len() <= 2 {
        return pts;
    }
    let mut eps = 0.004;
    loop {
        let mut keep = vec![false; pts.len()];
        keep[0] = true;
        keep[pts.len() - 1] = true;
        rdp(&pts, 0, pts.len() - 1, eps, &mut keep);
        if keep.iter().filter(|k| **k).count() <= most.max(2) {
            return pts
                .iter()
                .zip(&keep)
                .filter(|(_, k)| **k)
                .map(|(q, _)| *q)
                .collect();
        }
        eps *= 1.5;
    }
}

fn rdp(p: &[[f32; 2]], a: usize, z: usize, eps: f32, keep: &mut [bool]) {
    if z <= a + 1 {
        return;
    }
    let (dx, dy) = (p[z][0] - p[a][0], p[z][1] - p[a][1]);
    let len = (dx * dx + dy * dy).sqrt().max(1e-9);
    let mut far = (0.0f32, a);
    for (i, q) in p.iter().enumerate().take(z).skip(a + 1) {
        let d = ((q[0] - p[a][0]) * dy - (q[1] - p[a][1]) * dx).abs() / len;
        if d > far.0 {
            far = (d, i);
        }
    }
    if far.0 > eps {
        keep[far.1] = true;
        rdp(p, a, far.1, eps, keep);
        rdp(p, far.1, z, eps, keep);
    }
}

/// The cycle's lengths offered as keys (indices into the note values) and their words.
const LENGTHS: [(f32, &str); 5] = [
    (14.0, "1/16"),
    (11.0, "1/8"),
    (8.0, "1/4"),
    (5.0, "1/2"),
    (3.0, "fluctus.bar"),
];

/// The three cards under the glass: Amount (Depth, Smooth), Cycle (its length as keys, its
/// time at the song's tempo, the offset) and Output.
#[allow(clippy::too_many_arguments)]
fn controls_row(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FluctusInk,
    tel: &[f32; 64],
    cb: f32,
    tempo: f32,
) {
    let _ = tel;
    with_brush(ui.painter(), |b| {
        titled(b, s, m, p, (14.0, Y0, 330.0, CARD_H), "fx.group.amount");
        titled(b, s, m, p, (352.0, Y0, 440.0, CARD_H), "fluctus.card.cycle");
        titled(
            b,
            s,
            m,
            p,
            (800.0, Y0, 186.0, CARD_H),
            "fluctus.card.output",
        );
    });
    let ed = &mut st.face;
    ed.hits.depth = ring_cell(
        host,
        ui,
        s,
        m,
        p,
        ("depth", &modfx::pct_pill, "fx.fluctus.depth"),
        (104.0, Y0 + 30.0),
        true,
    );
    ed.hits.smooth = ring_cell(
        host,
        ui,
        s,
        m,
        p,
        ("smooth", &modfx::ms_pill, "fx.fluctus.smooth"),
        (252.0, Y0 + 38.0),
        false,
    );
    ed.hits.offset = ring_cell(
        host,
        ui,
        s,
        m,
        p,
        ("offset", &modfx::pct_pill, "fx.fluctus.offset"),
        (724.0, Y0 + 38.0),
        false,
    );
    ed.hits.out = ring_cell(
        host,
        ui,
        s,
        m,
        p,
        ("out", &modfx::db_pill, "fx.fluctus.out"),
        (893.0, Y0 + 38.0),
        false,
    );
    // The cycle's length as keys; a length the keys do not hold lights none.
    with_brush(ui.painter(), |b| {
        Words::label(10.5, p.label).caps(1.26).put(
            b,
            s,
            m,
            (368.0, Y0 + 42.0),
            200.0,
            Align2::LEFT_CENTER,
            Src::Key("fx.fluctus.div"),
        );
    });
    let div = host.spec().get("div").round();
    for (i, r) in ed.hits.lengths.iter_mut().enumerate() {
        *r = m.r(368.0 + i as f32 * 54.0, Y0 + 50.0, 54.0, 26.0);
    }
    let words: [Src<'_>; 5] = std::array::from_fn(|i| {
        let w = LENGTHS[i].1;
        if w.starts_with("fluctus.") {
            Src::Key(w)
        } else {
            Src::Str(w)
        }
    });
    let chosen = LENGTHS.iter().position(|(v, _)| *v == div);
    let hits_len = ed.hits.lengths;
    let (picked, resps) = segmented(
        ui,
        s,
        m,
        p,
        "fluctus-length",
        &hits_len,
        &words,
        chosen,
        11.0,
        false,
    );
    let name = frame::tr("fx.fluctus.div");
    let mut learnt = false;
    for r in &resps {
        learnt |= controls::stepped_offer(ui, s, host, "div", name, r);
    }
    if let (Some(i), false) = (picked, learnt) {
        host.set("div", LENGTHS[i].0, None);
    }
    // What starts the cycle (ADR 0196): its three keys, the level a hit needs, and in
    // *Audio* where it listens.
    let trig = host.spec().get("trigger").round().clamp(0.0, 2.0) as usize;
    let audio = trig == 2;
    with_brush(ui.painter(), |b| {
        Words::label(10.5, p.label).caps(1.26).put(
            b,
            s,
            m,
            (368.0, Y0 + 92.0),
            186.0,
            Align2::LEFT_CENTER,
            Src::Key("fx.fluctus.trigger"),
        );
        Words::label(10.5, if audio { p.label } else { p.dim })
            .caps(1.26)
            .put(
                b,
                s,
                m,
                (566.0, Y0 + 92.0),
                100.0,
                Align2::LEFT_CENTER,
                Src::Key("fx.fluctus.thresh"),
            );
    });
    for (i, r) in ed.hits.triggers.iter_mut().enumerate() {
        *r = m.r(368.0 + i as f32 * 62.0, Y0 + 100.0, 62.0, 26.0);
    }
    let words: [Src<'_>; 3] = std::array::from_fn(|i| Src::Key(TRIGGER_KEYS[i]));
    let hits_trig = ed.hits.triggers;
    let (picked, resps) = segmented(
        ui,
        s,
        m,
        p,
        "fluctus-trigger",
        &hits_trig,
        &words,
        Some(trig),
        11.0,
        false,
    );
    let name = frame::tr("fx.fluctus.trigger");
    let mut learnt = false;
    for r in &resps {
        learnt |= controls::stepped_offer(ui, s, host, "trigger", name, r);
    }
    if resps.iter().any(|r| r.hovered()) {
        hint::set_text(ui.ctx(), name, frame::tr("fluctus.trigger_tip"), Caps::NONE);
    }
    if let (Some(i), false) = (picked, learnt) {
        host.set("trigger", i as f32, None);
    }
    // The sensitivity: a value in a well (drag, Shift fine, double-click to type, the right
    // button to learn), lit only where it is heard.
    ed.hits.thresh = m.r(566.0, Y0 + 100.0, 84.0, 26.0);
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: Look, l: &CellLook<'_>| {
        if bd::look(l).is_none() {
            return;
        }
        let kk = rect.width() / 84.0;
        let edge = if (st.hovered || st.active) && !st.disabled {
            p.acc
        } else {
            p.well_edge
        };
        part::well(b, rect, 4.0 * kk, p.well, edge, p.white, kk);
        let ink = Readout {
            value: if audio { p.ink } else { p.dim },
            unit: p.dim,
            size: 11.5,
            unit_size: 9.5,
        };
        bd::readout(b, s, m, rect, rect.center().x + 4.0 * kk, l.value, &ink);
    };
    bd::knob(
        ui,
        s,
        host,
        "thresh",
        &modfx::db_pill,
        ed.hits.thresh,
        whole,
        &paint,
    );
    if ui.rect_contains_pointer(ed.hits.thresh) {
        hint::set_text(
            ui.ctx(),
            frame::tr("fx.fluctus.thresh"),
            frame::tr("fluctus.thresh_tip"),
            Caps::NONE,
        );
    }
    ed.hits.source = Rect::NOTHING;
    if audio {
        let r = m.r(536.0, Y0 + 133.0, 116.0, 22.0);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
        ed.hits.source = super::super::dynfx::key_source(
            host,
            &mut ed.key,
            &mut child,
            s,
            116.0,
            "fluctus.listen_own",
            "fluctus.listen_tip",
            ["fluctus.listen_own", "fluctus.listen_side"],
        )
        .unwrap_or(Rect::NOTHING);
    }
    // The cycle's time at the song's tempo.
    ed.buf.clear();
    let _ = write!(ed.buf, "{:.0}", cb * 60_000.0 / tempo);
    with_brush(ui.painter(), |b| {
        // «AT 120 BPM»: the words around the tempo, the tempo in figures.
        let words = frame::tr("fluctus.at_tempo");
        let (before, after) = words.split_once("{}").unwrap_or((words, ""));
        let mut text = std::mem::take(&mut ed.buf);
        let ms = text.len();
        let _ = write!(text, "{before}{tempo:.0}{after}");
        Words::label(10.0, p.dim).caps(1.0).put(
            b,
            s,
            m,
            (368.0, Y0 + 144.0),
            74.0,
            Align2::LEFT_CENTER,
            Src::Str(&text[ms..]),
        );
        text.truncate(ms);
        ed.buf = text;
        let well = m.r(448.0, Y0 + 134.0, 74.0, 20.0);
        part::well(b, well, 4.0 * m.k, p.well, p.well_edge, p.white, m.k);
        let ink = Readout {
            value: p.ink,
            unit: p.dim,
            size: 11.5,
            unit_size: 9.5,
        };
        let mut text = std::mem::take(&mut ed.buf);
        text.push_str(" ms");
        bd::readout(b, s, m, well, m.p(500.0, 0.0).x, &text, &ink);
        ed.buf = text;
    });
}

impl Sound {
    /// Sample `i` of a cycle `span` samples long, heard before and after (a demo's feed).
    pub fn mark(&mut self, i: usize, span: usize, before: f32, after: f32) {
        let c = (i * COLS / span.max(1)).min(COLS - 1);
        self.before[c] = self.before[c].max(before.abs());
        self.after[c] = self.after[c].max(after.abs());
    }

    /// Keep what is marked: the analyser's pairs taken so far are not read again.
    pub fn hold(&mut self) {
        self.sig = (0, 1);
    }
}
