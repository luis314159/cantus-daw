//! Arcus as **the bow** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces7/arcus-A.png`, «Arco», and its Paper and Night boards): the
//! instrument in its room where it was and as it was — today's scene, its live string, bow
//! and hands, its drag and its read-out, drawn by the same renderer ([`super::draw`]) at
//! the board's place and size — and beside it the instrument as the player meets it: which
//! one and how it is played, as drawings and keys with their marks; the bow on Schelleng's
//! diagram ([`glass`]) with Dynamic the hero and where, how hard and how fast the bow plays
//! beside it; the vibrato drawn as the pitch over a note's first second ([`vib`]); the body
//! and the output; under them the macros, the modulation and the keyboard ([`bands`]), the
//! shell's own in the face's maple.
//!
//! Every control is the Play view's of today (the same keys, the same commands); *Classic*
//! in the ⋯ menu keeps the view of cards (`unit_views`: `{"arcus": "classic"}`), and Edit
//! and Matrix are as they were.

#[path = "arcus_front_bands.rs"]
mod bands;
#[path = "arcus_front_glass.rs"]
mod glass;
#[path = "arcus_front_parts.rs"]
mod parts;
#[path = "arcus_front_vib.rs"]
pub mod vib;

use super::{draw, INSTRUMENTS, TECHNIQUES};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{ArcusInk, ArcusPal, ARCUS_ROOMS};
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, Function, Style};
use crate::views::fx::board::Map;
use crate::views::fx::unit_view;
use cantus_core::{Command, MergeKey, NativeSpec, TrackId};
use cantus_engine::inst::arcus::settings;
use egui::{vec2, Align2, Pos2, Rect, Sense};
use parts::{beside, heading, id, mono, put, sans, tw, under, wood, Cx};
use parts::{KnobAt, SideAt, HERO, SIDE};

/// Arcus in the settings' unit views.
pub const UNIT: &str = "arcus";
/// The view id of this face.
pub const NEW: &str = "bow";
/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1040.0, 680.0);
/// The board's body, between the window's header and its footer.
const BODY: f32 = 628.0;
/// Where the bands start on the board, under the picture and the column.
const BANDS_Y: f32 = 502.0;

/// Whether the Play view shows this face (not *Classic*, and units wear their faces).
pub fn on() -> bool {
    !unit_view::face::classic(UNIT)
}

/// Where the face drew its parts last frame (tests point at them).
#[derive(Clone, Debug)]
pub struct Hits {
    /// The instrument's picture (its read-out's plate on it), and the diagram's plot.
    pub picture: Rect,
    pub caption: Rect,
    pub plot: Rect,
    /// The bow's point on the diagram, when it has one.
    pub dot: Option<Pos2>,
    /// Each control drawn: its name (a parameter's key, `inst.0` … a choice) and rect.
    pub controls: Vec<(String, Rect)>,
    /// What the face reads (a key and its text).
    pub values: Vec<(String, String)>,
    /// The diagram's region names drawn: each one's key and its letters' box.
    pub names: Vec<(&'static str, Rect)>,
    /// The diagram's grid as drawn: each piece of its lines, end to end.
    pub grid: Vec<[Pos2; 2]>,
}

impl Default for Hits {
    fn default() -> Self {
        Hits {
            picture: Rect::NOTHING,
            caption: Rect::NOTHING,
            plot: Rect::NOTHING,
            dot: None,
            controls: Vec::new(),
            values: Vec::new(),
            names: Vec::new(),
            grid: Vec::new(),
        }
    }
}

impl Hits {
    /// The rect of the control named `name`.
    pub fn control(&self, name: &str) -> Option<Rect> {
        self.controls
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, r)| *r)
    }

    /// The text `key` read.
    pub fn value(&self, key: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    fn note(&mut self, name: impl Into<String>, r: Rect) {
        self.controls.push((name.into(), r));
    }

    fn read(&mut self, key: &str, text: impl Into<String>) {
        self.values.push((key.to_string(), text.into()));
    }
}

/// What the face keeps between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    /// Where the diagram's three region names stood last frame (board points): they stay
    /// while nothing crosses them.
    names: [Option<(f32, f32)>; 3],
    /// The macros' page (four to a page).
    macro_page: usize,
}

/// The palette for the theme as installed.
fn pal() -> ArcusInk {
    ArcusPal::pick(&ARCUS_ROOMS, &crate::kit::tokens::current())
}

/// The board in the editor's body `area`, its `need` points high with what is folded: its
/// scale, and the room `area` has over the board's shape, board points — a wider or a
/// taller window, or the bands folded, gives it to the picture and to the bow's diagram.
fn place(area: Rect, need: f32) -> (Map, f32, f32) {
    let w = WINDOW.0;
    let k = (area.width() / w).min(area.height() / need).clamp(0.4, 2.5);
    let body = Rect::from_min_size(area.min, vec2(w, BODY) * k);
    let m = Map::instrument(body, WINDOW.0, WINDOW.1);
    let ex = (area.width() / k - w).max(0.0);
    let ey = (area.height() / k - need).max(0.0);
    (m, ex, ey)
}

/// The face in the editor's body `area`, its bands and its keyboard included (the frame
/// draws none of its own under it). The ⋯ menu's Keyboard, Macros and Modulation fold them.
pub fn view(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    area: Rect,
) {
    let p = pal();
    let keys = crate::views::inst::keyboard_shown(app);
    let row = bands::height(!app.inst.macros_closed, !app.inst.mods_closed);
    // The board's body with both bands open and the keyboard; without, that much shorter.
    let need =
        BODY - (bands::height(true, true) - row) - if keys { 0.0 } else { bands::KEYS + 6.0 };
    let (m, ex, ey) = place(area, need);
    let c = Cx {
        s,
        m: &m,
        p: &p,
        track,
        spec,
    };
    let mut face = std::mem::take(&mut app.inst.arcus_front);
    face.hits = Hits::default();
    // The case: plain, the board's.
    with_brush(ui.painter(), |b| {
        b.rect(area, Fill::V(p.case_hi, p.case));
    });
    let fs = settings(spec);
    let now = draw::now(&fs, &app.inst_telemetry());
    scene(app, ui, &c, &mut face.hits, (ex, ey));
    // The column beside the picture, its four plates down it, the board's order: the last
    // two have the room their values' wells need under them, 8 clear of the plate's foot,
    // out of the two above.
    let x = 611.0 + ex;
    instrument(app, ui, &c, &mut face.hits, (x, 36.0));
    bow(app, ui, &c, &mut face, (x, 137.0, BOW + ey), (&fs, &now));
    let first = vib::Vib::of(
        &fs,
        vib::Note {
            key: now.key,
            dynamic: now.dynamic,
        },
    );
    vibrato(app, ui, &c, &mut face.hits, (x, 283.0 + ey), &first);
    body_output(app, ui, &c, &mut face.hits, (x, 381.0 + ey));
    let wide = WINDOW.0 - 16.0 + ex;
    let y = BANDS_Y + ey;
    bands::row(app, ui, &c, &mut face, (y, wide));
    if keys {
        bands::keyboard(app, ui, &c, &mut face, (y + row + 6.0, wide), &now);
    }
    app.inst.arcus_front = face;
}

/// The instrument in its room on its plate: the picture and its drag are the classic card's
/// own (`picture_card`; here a click alone moves nothing), framed as the approved board
/// frames them at every scale of the window; its read-out is the face's ([`caption`]).
fn scene(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    (ex, ey): (f32, f32),
) {
    let (m, p) = (c.m, c.p);
    let (w, h) = (595.0 + ex, 460.0 + ey);
    let mut d = m.r(9.0, 62.0, 592.0 + ex, 429.0 + ey);
    with_brush(ui.painter(), |b| {
        wood(b, c, (8.0, 36.0, w, h), 24.0);
        heading(b, c, (20.0, 54.0, w - 24.0), &t("instrument.arcus"), "");
        let black = m.r(9.0, 61.0, w - 2.0, h - 27.0);
        b.rrect(black, 3.0 * m.k, Fill::Solid(p.black));
        d = b.snap_rect(d);
    });
    let ss = c.s.scaled(m.tk).function(Function::Source);
    let sd = super::face::on_display(&ss);
    let (fs, tele) = (settings(c.spec), app.inst_telemetry());
    // The camera keeps its margins in points: the same ones at every scale framed the
    // instrument smaller in a small window. The board's, at this window's scale.
    let mut frame = crate::scene::bowed_draw::frame_for(d.size() / m.k);
    frame.inset = frame.inset.map(|v| v * m.k);
    let hold = d.shrink(sd.s(4.0));
    let resp = draw::drag(app, ui, c.track, hold, "picture", false);
    // Double-clicked: the contact and the force back to the middle.
    if resp.double_clicked() {
        bow_home(app, c.track, &["bow.pos", "bow.force"], "scene");
    }
    crate::scene::framed(frame, || {
        draw::paint(app, ui, c.track, &fs, &tele, d, &sd);
    });
    with_brush(&ui.painter_at(d), |b| super::face::cover(b, d, &sd));
    hits.caption = caption(app, ui, c, d);
    hits.picture = d;
}

/// The bow back where a new instrument's player holds it: `keys` (its contact, its force) at
/// their defaults, one undo step — none when it is there already. The step is the gesture
/// `pad`'s, so the click that began a double-click on it is a part of it ([`pad_key`]).
fn bow_home(app: &mut CantusApp, track: TrackId, keys: &[&str], pad: &str) {
    let kind = cantus_core::InstrumentKind::BowedString;
    let to = |key: &str| kind.param(key).map_or(1.0, |i| i.default);
    let there = |spec: NativeSpec| keys.iter().all(|key| spec.get(key) == to(key));
    if app.native_of(track).is_none_or(there) {
        return;
    }
    let home = |key: &&str| Command::SetInstrumentValue {
        track,
        key: (*key).to_string(),
        value: to(key),
    };
    let cmd = Command::Batch {
        label_key: "cmd.set_instrument_value".into(),
        commands: keys.iter().map(home).collect(),
    };
    app.exec_merging(cmd, pad_key(track, pad));
    app.end_gesture();
}

/// The gesture of a pad of the face's (the scene, the force's diagram, the pluck's): its own,
/// so nothing else joins the step its click leaves open for a double-click.
fn pad_key(track: TrackId, pad: &str) -> MergeKey {
    MergeKey::of(&("inst", track.0, "arcus.front", pad))
}

/// The read-out along the picture's lower edge, as the classic card's (`readout_rows`), in
/// the face's lettering: the note, its string and its dynamic, and under them the bow's
/// three numbers — each name dim, each value in one face and one weight. Its plate is dense
/// enough that its words read 4.5:1 over anything the picture has behind them. Where it
/// stands.
fn caption(app: &CantusApp, ui: &egui::Ui, c: &Cx<'_>, d: Rect) -> Rect {
    const LINE: f32 = 17.0;
    const INNER: f32 = 5.0;
    const GAP: f32 = 16.0;
    let (p, k) = (c.p, c.m.k);
    let ctx = ui.ctx().clone();
    let (name, value) = (sans(11.5, p.dim, false), sans(11.5, p.ink, false));
    let rows = super::readout_rows(app, c.spec);
    let pairs: Vec<(String, &str, f32, f32)> = rows
        .iter()
        .map(|(key, said)| {
            let word = t(key);
            let (a, z) = (tw(&ctx, c, &name, &word), tw(&ctx, c, &value, said));
            (word, said.as_str(), a, z)
        })
        .collect();
    let long = |l: &[(String, &str, f32, f32)]| {
        let words: f32 = l.iter().map(|q| q.2 + INNER + q.3).sum();
        words + GAP * l.len().saturating_sub(1) as f32
    };
    let (first, second) = pairs.split_at(3);
    let w = long(first).max(long(second)) + 24.0;
    let size = vec2(w, 2.0 * LINE + 9.0) * k;
    let min = egui::pos2(d.center().x - size.x * 0.5, d.bottom() - 8.0 * k - size.y);
    let plate = Rect::from_min_size(min, size);
    // Its corner on the board.
    let o = c.m.p(0.0, 0.0);
    let (x0, y0) = ((plate.center().x - o.x) / k, (plate.top() - o.y) / k);
    with_brush(&ui.painter_at(d), |b| {
        b.rrect(plate, 5.0 * k, Fill::Solid(with_alpha(p.well, PLATE)));
        for (i, l) in [first, second].into_iter().enumerate() {
            let mut x = x0 - long(l) * 0.5;
            let y = y0 + 4.5 + LINE * i as f32 + 12.7;
            for (word, said, a, z) in l {
                put(b, c, name, (x, y), Align2::LEFT_CENTER, word);
                put(b, c, value, (x + a + INNER, y), Align2::LEFT_CENTER, said);
                x += a + INNER + z + GAP;
            }
        }
    });
    plate
}

/// How dense the read-out's plate is over the picture.
const PLATE: f32 = 0.92;

// ---- the instrument -------------------------------------------------------------------------

/// How long each instrument is, m, in `inst`'s order (the approved board's words).
const LENGTHS: [f32; 4] = [1.23, 1.80, 0.60, 0.67];

/// Which instrument, as drawn tiles with their real lengths, and how it is played, as keys
/// with their marks.
fn instrument(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    (x, y): (f32, f32),
) {
    let (m, p, k) = (c.m, c.p, c.m.k);
    with_brush(ui.painter(), |b| {
        wood(b, c, (x, y, 421.0, 95.0), 95.0);
        heading(b, c, (x + 12.0, y + 18.0, 397.0), &t("arcus.inst"), "");
    });
    // The four tiles.
    let w = (421.0 - 24.0 - 18.0) / 4.0;
    let tile = |i: usize| m.r(x + 12.0 + i as f32 * (w + 6.0), y + 26.0, w, 36.0);
    let tiles: [Rect; 4] = std::array::from_fn(tile);
    let picked = choose(app, ui, c, hits, "inst", &tiles, &INSTRUMENTS);
    with_brush(ui.painter(), |b| {
        for (i, r) in tiles.iter().enumerate() {
            let on = i == picked.now;
            let over = picked.over == Some(i);
            let lift = if over && !on { 0.08 } else { 0.0 };
            let fill = if on {
                Fill::V(mix(p.seg_on, p.white, 0.08), p.seg_on)
            } else if p.light {
                Fill::Solid(mix(p.seg, p.white, 2.0 * lift))
            } else {
                Fill::Solid(mix(mix(p.seg, p.black, 0.2), p.white, lift))
            };
            b.rrect(*r, 5.0 * k, fill);
            b.rrect_stroke(*r, 5.0 * k, k, if on { p.acc } else { p.edge });
            let tx = x + 12.0 + i as f32 * (w + 6.0);
            silhouette(b, c, (tx + 11.0, y + 59.0), 31.0);
            let ink = if on { p.ink } else { p.dim };
            let name = word(&INSTRUMENTS[i]);
            let at = (tx + 22.0, y + 42.0);
            put(b, c, sans(12.0, ink, on), at, Align2::LEFT_CENTER, &name);
            let ink = if on { p.label } else { p.dim };
            let long = format!("{:.2} m", LENGTHS[i]);
            let at = (tx + 22.0, y + 56.0);
            put(b, c, mono(11.0, ink), at, Align2::LEFT_CENTER, &long);
        }
        if picked.focused {
            focus_ring(b, tiles[picked.now], 5.0 * k, c.s);
        }
    });
    // The three ways to play.
    let (bx, by, bw, bh) = (x + 12.0, y + 67.0, 397.0, 22.0);
    let cw = bw / 3.0;
    let cells: [Rect; 3] = std::array::from_fn(|i| m.r(bx + i as f32 * cw, by, cw, bh));
    let picked = choose(app, ui, c, hits, "tech", &cells, &TECHNIQUES);
    let ctx = ui.ctx().clone();
    with_brush(ui.painter(), |b| {
        let deep = if p.light { 0.04 } else { 0.25 };
        let bar = m.r(bx, by, bw, bh);
        b.rrect(bar, 11.0 * k, Fill::Solid(mix(p.seg, p.black, deep)));
        b.rrect_stroke(bar, 11.0 * k, k, p.edge);
        for i in 0..3 {
            let on = i == picked.now;
            let cx = bx + (i as f32 + 0.5) * cw;
            if on {
                let r = m.r(bx + i as f32 * cw + 2.0, by + 2.0, cw - 4.0, bh - 4.0);
                b.rrect(r, 9.0 * k, Fill::V(mix(p.seg_on, p.white, 0.1), p.seg_on));
                let line = m.r(cx - 14.0, by + bh - 4.0, 28.0, 2.0);
                b.rrect(line, k, Fill::Solid(p.acc));
            }
            let lit = on || picked.over == Some(i);
            let ink = if lit { p.ink } else { p.dim };
            let wd = sans(12.0, ink, on);
            let name = word(&TECHNIQUES[i]);
            let half = tw(&ctx, c, &wd, &name) * 0.5;
            mark(b, c, i, (cx - half - 12.0, by + bh * 0.5), ink);
            let at = (cx + 8.0, by + bh * 0.5 + 4.3);
            put(b, c, wd, at, Align2::CENTER_CENTER, &name);
        }
        if picked.focused {
            focus_ring(b, bar, 11.0 * k, c.s);
        }
    });
}

/// A choice's word.
fn word(src: &Src<'_>) -> String {
    match src {
        Src::Key(k) => t(k),
        Src::Str(s) => (*s).to_string(),
    }
}

/// A stepped parameter's choices as the hand finds them this frame.
struct Picked {
    now: usize,
    over: Option<usize>,
    focused: bool,
}

/// The stepped parameter `key` over `cells`, one rect a choice: a click sets it, one undo
/// step; its menu, its mapped mark and the learn mode are the kit's switch's
/// (`organ::parts::switch`).
fn choose(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    key: &str,
    cells: &[Rect],
    words: &[Src<'static>],
) -> Picked {
    let (track, spec) = (c.track, c.spec);
    let mut now = (spec.get(key).round().max(0.0) as usize).min(cells.len() - 1);
    let whole = cells[0].union(cells[cells.len() - 1]);
    let resp = ui.interact(whole, id(track, key), Sense::click());
    let over = resp
        .hover_pos()
        .and_then(|q| cells.iter().position(|r| r.contains(q)));
    let name = spec
        .kind
        .param(key)
        .map(|i| t(i.label_key))
        .unwrap_or_default();
    if resp.hovered() {
        let said = over.map(|i| word(&words[i])).unwrap_or_default();
        hint::set_text(ui.ctx(), &name, &said, Caps::PARAM);
    }
    for (i, r) in cells.iter().enumerate() {
        hits.note(format!("{key}.{i}"), *r);
    }
    app.controllers
        .inst_words
        .note(spec.kind, key, || crate::controllers_words::srcs(words));
    let learning = crate::controllers::stepped_inst(app, ui, track, spec, key, &resp);
    if let Some(i) = over.filter(|i| resp.clicked() && !learning && *i != now) {
        app.set_inst_value(track, key, i as f32, false);
        now = i;
    }
    Picked {
        now,
        over,
        focused: resp.has_focus(),
    }
}

/// A bowed instrument upright, its foot at `at` (board), `h` tall: the two bouts and the
/// waist, the neck, the scroll, the endpin (a sign, not a figure: one outline for the four,
/// their lengths said in words).
fn silhouette(b: &mut Brush, c: &Cx<'_>, (cx, foot): (f32, f32), h: f32) {
    let (m, p, k) = (c.m, c.p, c.m.k);
    let (body, bw) = (h * 0.58, h * 0.30);
    let (y0, y1) = (foot - body - h * 0.05, foot - h * 0.05);
    let top = foot - h;
    // The right side: the board's two curves, from the neck to the foot.
    let curve = |q: [(f32, f32); 4], u: f32| {
        let v = 1.0 - u;
        let w = [v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u];
        let x = (0..4).map(|i| w[i] * q[i].0).sum::<f32>();
        let y = (0..4).map(|i| w[i] * q[i].1).sum::<f32>();
        (x, y)
    };
    let waist = (bw * 0.28, y0 + body * 0.42);
    let upper = [
        (0.0, y0),
        (bw * 0.55, y0),
        (bw * 0.42, y0 + body * 0.32),
        waist,
    ];
    let lower = [
        waist,
        (bw * 0.62, y0 + body * 0.55),
        (bw * 0.6, y1),
        (0.0, y1),
    ];
    let side = |i: usize| {
        if i <= 8 {
            curve(upper, i as f32 / 8.0)
        } else {
            curve(lower, (i - 8) as f32 / 10.0)
        }
    };
    let right: [Pos2; 19] = std::array::from_fn(|i| {
        let (dx, y) = side(i);
        m.p(cx + dx, y)
    });
    let left: [Pos2; 19] = std::array::from_fn(|i| {
        let (dx, y) = side(i);
        m.p(cx - dx, y)
    });
    b.between(&left, &right, p.sil);
    b.polyline(&left, 0.9 * k, p.sil_edge);
    b.polyline(&right, 0.9 * k, p.sil_edge);
    let neck = (h * 0.035).max(1.2) * k;
    b.segment(m.p(cx, y0), m.p(cx, top + 3.0), neck, p.sil_edge, true);
    let scroll = (h * 0.04).max(1.4) * k;
    b.circle(m.p(cx, top + 2.5), scroll, Fill::Solid(p.sil_edge));
    b.segment(m.p(cx, y1), m.p(cx, foot), k, p.sil_edge, true);
}

/// The mark of a way to play, its middle at `at`: a stroke (the stick over its hair), a
/// pluck (a dot and its flick), the tremolo's three slashes.
fn mark(b: &mut Brush, c: &Cx<'_>, tech: usize, (x, y): (f32, f32), ink: egui::Color32) {
    let (m, k) = (c.m, c.m.k);
    let mut line = |x0: f32, y0: f32, x1: f32, y1: f32, w: f32| {
        b.segment(m.p(x + x0, y + y0), m.p(x + x1, y + y1), w * k, ink, true);
    };
    match tech {
        0 => {
            line(-7.0, -2.0, 7.0, -2.0, 1.4);
            line(-7.0, 2.0, 7.0, 2.0, 0.8);
        }
        1 => {
            let flick: [Pos2; 9] = std::array::from_fn(|i| {
                let u = i as f32 / 8.0;
                let v = 1.0 - u;
                let (a, q, z) = (v * v, 2.0 * v * u, u * u);
                m.p(x - a + 4.0 * q + 7.0 * z, y - 6.0 * q - 4.0 * z)
            });
            b.polyline(&flick, 1.3 * k, ink);
            b.circle(m.p(x - 3.0, y + 2.0), 2.2 * k, Fill::Solid(ink));
        }
        _ => {
            for i in 0..3 {
                let at = 4.0 * i as f32;
                line(at - 6.0, 4.0, at - 2.0, -4.0, 1.4);
            }
        }
    }
}

// ---- the bow, the vibrato, the body ----------------------------------------------------------

/// The bow's plate, board points high.
const BOW: f32 = 140.0;

/// The bow: its place on Schelleng's diagram, and the four numbers a player turns, Dynamic
/// the hero.
fn bow(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    face: &mut Face,
    (x, y, h): (f32, f32, f32),
    (fs, now): (&cantus_dsp::arcus::ArcusSettings, &draw::Now),
) {
    with_brush(ui.painter(), |b| {
        wood(b, c, (x, y, 421.0, h), h);
        heading(b, c, (x + 12.0, y + 18.0, 397.0), &t("face.arcus.bow"), "");
    });
    let glass = (x + 10.0, y + 26.0, 172.0, h - 34.0);
    glass::bow(app, ui, c, face, glass, (fs, now));
    // Two rows of two, in the middle of what a taller window adds: each column's knobs on
    // one line, its names and its wells on another.
    let mid = y + (h - BOW) * 0.5;
    let hits = &mut face.hits;
    // A modulated number's ring ends 9.4 out of its knob: its name and its well stand 4.6
    // clear of it or more, and the first column's wells 6 clear of the second's rings.
    let (a, z) = (x + 213.0, x + 326.0);
    for (key, cx, cy, r) in [
        ("dyn", a, 55.0, HERO),
        ("bow.pos", a, 109.0, SIDE),
        ("bow.force", z, 55.0, SIDE),
        ("bow.speed", z, 109.0, SIDE),
    ] {
        let how = SideAt {
            at: (cx, mid + cy),
            r,
            names: if cx == a { x + 245.0 } else { x + 355.0 },
            room: if cx == a { 56.0 } else { 61.0 },
            // On the bow's own card «Speed» says it, and ends clear of the card's edge; the
            // help line says the whole name.
            word: (key == "bow.speed").then_some("arcus.bow.speed.short"),
        };
        beside(app, ui, c, hits, key, how);
    }
}

/// The vibrato: the note's first second, its depth and its rate in words over it, and its
/// three knobs.
fn vibrato(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    (x, y): (f32, f32),
    v: &vib::Vib,
) {
    let said = if v.cents.abs() < 0.05 {
        t("face.arcus.no_vibrato")
    } else {
        format!("\u{b1}{:.0} ct \u{b7} {:.1} Hz", v.cents, v.hz)
    };
    with_brush(ui.painter(), |b| {
        wood(b, c, (x, y, 421.0, 92.0), 92.0);
        // The rule stops where the picture does: the knobs' names stand after it.
        heading(
            b,
            c,
            (x + 12.0, y + 18.0, 194.0),
            &t("arcus.vibrato"),
            &said,
        );
        glass::vibrato(b, c, (x + 10.0, y + 26.0, 196.0, 58.0), v);
    });
    hits.read("vib.said", said);
    let r = c.m.r(x + 10.0, y + 26.0, 196.0, 58.0);
    let resp = ui.interact(r, id(c.track, "first-second"), Sense::hover());
    crate::views::hint::said_with(resp, || t("face.arcus.hint.vibrato"));
    let how = KnobAt {
        r: 13.0,
        well: 56.0,
        room: 60.0,
    };
    for (i, key) in ["vib.depth", "vib.rate", "vib.delay"].iter().enumerate() {
        let at = (x + 250.0 + 66.0 * i as f32, y + 4.0);
        under(app, ui, c, hits, key, at, how);
    }
}

/// The body and the string, and the output beside them on the same plate.
fn body_output(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    (x, y): (f32, f32),
) {
    let h = 115.0;
    with_brush(ui.painter(), |b| {
        wood(b, c, (x, y, 421.0, h), h);
        heading(b, c, (x + 12.0, y + 18.0, 236.0), &t("arcus.body"), "");
        heading(b, c, (x + 270.0, y + 18.0, 139.0), &t("arcus.output"), "");
        let (a, z) = (c.m.p(x + 262.0, y + 10.0), c.m.p(x + 262.0, y + h - 10.0));
        let line = with_alpha(c.p.dim, 0.4);
        b.segment(a, z, 0.8 * c.m.k, line, false);
    });
    let how = |well: f32, room: f32| KnobAt {
        r: 14.0,
        well,
        room,
    };
    for (i, key) in ["body.mix", "body.size", "body.ring"].iter().enumerate() {
        let at = (x + 44.0 + 84.0 * i as f32, y + 25.0);
        under(app, ui, c, hits, key, at, how(58.0, 78.0));
    }
    for (i, key) in ["ring", "gain"].iter().enumerate() {
        let at = (x + 306.0 + 76.0 * i as f32, y + 25.0);
        under(app, ui, c, hits, key, at, how(62.0, 70.0));
    }
}
