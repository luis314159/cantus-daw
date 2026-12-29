//! Halitus as **the saxophone on its stage** (round 51, ADR 0190's way; the design and its
//! boards in `docs/round51/halitus-face.md`): the instrument itself is the picture
//! ([`scene`]), and when a note sounds its fingering is on it, the tube opens along the
//! breath's way to the first open hole, and the sound leaves there; beside it the note, the
//! note its player reads, its dynamic and the fingering as a teacher writes it ([`read`]).
//! Then the instrument as the player meets it: which one, the reed and the breath
//! ([`reed`]), the vibrato drawn as the pitch over a note's start ([`vib`]), the dynamic and
//! the tuning, the output; under them the macros, the modulation and the keyboard
//! ([`bands`]). The picture is played and turned by hand too ([`hands`]).
//!
//! **Edit** has the same controls with the reed and the vibrato large, and the reed's opening
//! over one period of the note.
//!
//! *Classic* in the ⋯ menu keeps the view of cards, in both (`unit_views`:
//! `{"halitus": "classic"}`); Matrix is the frame's.

#[path = "halitus_front_bands.rs"]
mod bands;
#[path = "halitus_front_hands.rs"]
mod hands;
#[path = "halitus_front_parts.rs"]
mod parts;
#[path = "halitus_read.rs"]
mod read;
#[path = "halitus_reed.rs"]
mod reed;
#[path = "halitus_scene.rs"]
pub mod scene;
#[path = "halitus_vib.rs"]
mod vib;

use super::{art, fingers, DYN_SOURCES, INSTRUMENTS, LEGATO_KINDS};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::skin::boards::{HalitusInk, HalitusPal, HALITUS_ROOMS};
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Fill, State, Style};
use crate::views::fx::board::Map;
use crate::views::fx::unit_view;
use crate::views::hint::said_with;
use cantus_core::{NativeSpec, TrackId};
use egui::{vec2, Align2, Pos2, Rect, Sense};
use parts::{below, card, cell, id, over, put, rail, sans, seed, Board, Cx};

/// Halitus in the settings' unit views.
pub const UNIT: &str = "halitus";
/// The view id of this face.
pub const NEW: &str = "stage";
/// The window the boards were drawn on.
pub const WINDOW: (f32, f32) = (1040.0, 680.0);
/// The board's body, between the window's header and its footer.
const BODY: f32 = 628.0;

/// Whether Play and Edit show this face (not *Classic*, and units wear their faces).
pub fn on() -> bool {
    !unit_view::face::classic(UNIT)
}

/// What the face shows of what sounds: the engine's own report of its one voice.
#[derive(Copy, Clone, Debug)]
pub(super) struct Now {
    /// The instrument shown, 0 alto, 1 tenor.
    pub inst: usize,
    /// The key that sounds; none at rest.
    pub key: Option<u8>,
    /// 0 (*pp*) … 4 (*ff*).
    pub dynamic: f32,
    pub folded: bool,
    /// The breath's noise, dB: the knob's own, or its automation's.
    pub aire: f32,
}

impl Now {
    fn of(app: &CantusApp, spec: &NativeSpec) -> Now {
        let (key, sounds, dynamic, folded) = super::now(app, spec);
        let inst = (spec.get("inst").round().max(0.0) as usize).min(1);
        // (For a block after the switch the voice is still the other instrument's.)
        let key = key.filter(|_| sounds == inst);
        Now {
            inst,
            key,
            dynamic: dynamic.clamp(0.0, 4.0),
            folded,
            aire: spec.get("aire"),
        }
    }

    fn sound(&self) -> Option<scene::Sound> {
        self.key.map(|key| scene::Sound {
            f: fingers::of(self.inst, key),
            // In steps finer than the eye's: a breath that trembles makes no new mesh.
            dynamic: (self.dynamic * 32.0).round() / 32.0,
            aire: self.aire,
        })
    }
}

/// Where the face drew its parts last frame (tests point at them).
#[derive(Clone, Debug)]
pub struct Hits {
    /// The stage inside its frame, and where the picture stands on it.
    pub picture: Rect,
    pub stage: Option<scene::Stage>,
    /// Whether the picture was there (it is made on a worker).
    pub ready: bool,
    /// Each control drawn: its name (a parameter's key, `inst.0` … a choice) and rect.
    pub controls: Vec<(String, Rect)>,
    /// What the face reads (a key and its text).
    pub values: Vec<(String, String)>,
    /// The touches marked on the instrument, and those lit in the chart, by name.
    pub marks: Vec<&'static str>,
    pub fingers: Vec<&'static str>,
}

impl Default for Hits {
    fn default() -> Self {
        Hits {
            picture: Rect::NOTHING,
            stage: None,
            ready: false,
            controls: Vec::new(),
            values: Vec::new(),
            marks: Vec::new(),
            fingers: Vec::new(),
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
    /// The macros' page (four to a page).
    macro_page: usize,
    /// What the hand has hold of.
    grip: Option<hands::Grip>,
}

/// One track's pictures and what a note adds to them, kept while its editor is open.
#[derive(Debug, Default)]
pub struct Stand {
    pub art: art::Art,
    pub kept: scene::Kept,
}

/// The palette for the theme as installed.
fn pal() -> HalitusInk {
    HalitusPal::pick(&HALITUS_ROOMS, &crate::kit::tokens::current())
}

/// The board in the editor's body `area`, its `need` points high with what is folded: its
/// scale, and the room `area` has over the board's shape, board points — a wider or a taller
/// window gives it to the stage and to the displays.
fn place(area: Rect, need: f32) -> (Map, f32, f32) {
    let w = WINDOW.0;
    let k = (area.width() / w).min(area.height() / need).clamp(0.4, 2.5);
    let body = Rect::from_min_size(area.min, vec2(w, BODY) * k);
    let m = Map::instrument(body, WINDOW.0, WINDOW.1);
    let ex = (area.width() / k - w).max(0.0);
    let ey = (area.height() / k - need).max(0.0);
    (m, ex, ey)
}

/// The face in the editor's body `area`, Play or `edit`, its bands and its keyboard included
/// (the frame draws none of its own under it). The ⋯ menu's Keyboard, Macros and Modulation
/// fold them.
#[allow(clippy::too_many_arguments)]
pub fn view(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    area: Rect,
    edit: bool,
) {
    let p = pal();
    let keys = crate::views::inst::keyboard_shown(app);
    let need = BODY - if keys { 0.0 } else { bands::KEYS + 6.0 };
    let (m, ex, ey) = place(area, need);
    let c = Cx {
        s,
        m: &m,
        p: &p,
        track,
        spec,
    };
    let mut face = std::mem::take(&mut app.inst.halitus_front);
    face.hits = Hits::default();
    let now = Now::of(app, spec);
    with_brush(ui.painter(), |b| b.rect(area, Fill::Solid(p.bg)));
    let mut asked = None;
    if edit {
        self::edit(app, ui, &c, &mut face, (ex, ey), &now);
    } else {
        asked = stage(app, ui, &c, &mut face, (ex, ey), &now);
        column(app, ui, &c, &mut face, (461.0 + ex, ey), &now);
    }
    if keys {
        let at = (594.0 + ey, WINDOW.0 - 16.0 + ex);
        let key = bands::keyboard(app, ui, &c, &mut face.hits, at, &now);
        asked = asked.or(key);
    }
    hands::play(app, ui, track, asked);
    app.inst.halitus_front = face;
}

/// The saxophone on its stage, what is read beside it, and what the hand does with it. The
/// note the hand asks for.
fn stage(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    face: &mut Face,
    (ex, ey): (f32, f32),
    now: &Now,
) -> Option<(u8, u8)> {
    let mut d = c.m.r(10.5, 38.5, 440.0 + ex, 548.0 + ey);
    with_brush(ui.painter(), |b| d = b.snap_rect(d));
    // The words' middle, beside the instrument, and the stage's top on the board.
    let (cx, y) = (381.5 + 0.5 * ex, 37.5 + ey);
    let mut stand = app
        .inst
        .halitus_stands
        .remove(&c.track.0)
        .unwrap_or_default();
    let sound = now.sound();
    let shows = scene::Shows {
        sound,
        fine: c.spec.get("fine"),
        art: &mut stand.art,
        kept: &mut stand.kept,
        words: c.m.p(cx + 1.0, y + 216.0),
    };
    let (st, ready) = scene::paint(ui, c, d, now.inst, shows);
    app.inst.halitus_stands.insert(c.track.0, stand);
    let hits = &mut face.hits;
    (hits.picture, hits.stage, hits.ready) = (d, Some(st), ready);
    if let (Some(sound), true) = (&sound, ready) {
        let marked = |n: &&str| super::places(now.inst).touches.iter().any(|(t, _)| t == n);
        hits.marks = sound.f.touches().filter(marked).collect();
    }
    let asked = hands::stage(app, ui, c, face, (&st, d));
    let hits = &mut face.hits;
    let f = sound.map(|s| s.f);
    with_brush(&ui.painter_at(d), |b| {
        read::words(b, c, hits, (cx, y), now);
        read::chart(b, c, hits, (cx, y + 138.0), f.as_ref());
    });
    if let Some(r) = hits.control("chart") {
        let resp = ui.interact(r, id(c.track, "chart"), Sense::hover());
        said_with(resp, || t("halitus.fingers.hint"));
    }
    asked
}

/// Play's column from `x`: the instrument, the reed and the vibrato, the dynamic with the
/// tuning and the output, the bands. A taller window's room, and the folded bands', go to the
/// reed's and the vibrato's displays.
fn column(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    face: &mut Face,
    (x, ey): (f32, f32),
    now: &Now,
) {
    let row = bands::height(!app.inst.macros_closed, !app.inst.mods_closed);
    let more = ey + bands::height(true, true) - row;
    let hits = &mut face.hits;
    with_brush(ui.painter(), |b| {
        card(b, c, (x, 36.0, 571.0, 104.0), &t("halitus.inst"));
        let words = sans(12.0, c.p.text, false);
        let at = (x + 466.0, 84.0);
        put(b, c, words, at, Align2::CENTER_CENTER, &t("halitus.legato"));
    });
    tiles(app, ui, c, hits, (x + 10.0, 64.0, 352.0, 68.0));
    let r = (x + 376.0, 94.0, 183.0, 28.0);
    rail(app, ui, c, hits, "legato", r, &LEGATO_KINDS);
    // The reed, and the vibrato.
    let (y, h) = (146.0, 184.0 + more);
    let r = (x + 10.0, y + 28.0, 238.0, 95.0 + more);
    with_brush(ui.painter(), |b| {
        card(b, c, (x, y, 258.0, h), &t("halitus.reed"));
    });
    reed_view(app, ui, c, face, r, now);
    let foot = y + 156.0 + more;
    let at = (x + 95.0, foot);
    cell(app, ui, c, &mut face.hits, "aire", at, (62.0, 100.0));
    let bx = x + 264.0;
    with_brush(ui.painter(), |b| {
        card(b, c, (bx, y, 307.0, h), &t("halitus.vib.depth"));
    });
    vibrato_view(app, ui, c, face, (bx + 10.0, y + 28.0, 287.0, 95.0 + more));
    let hits = &mut face.hits;
    let at = (bx + 33.0, foot);
    cell(app, ui, c, hits, "vib.depth", at, (52.0, 70.0));
    let at = (bx + 151.0, foot);
    cell(app, ui, c, hits, "vib.rate", at, (68.0, 121.0));
    // The dynamic and the tuning.
    let y = 336.0 + more;
    with_brush(ui.painter(), |b| {
        card(b, c, (x, y, 390.0, 150.0), &t("halitus.dynamic"));
        let words = sans(12.0, c.p.text, false);
        let at = (x + 11.0, y + 40.0);
        put(b, c, words, at, Align2::LEFT_CENTER, &t("halitus.dyn.src"));
        vib::hairpin(b, c, hits, (x + 252.0, y + 35.0, 126.0, 20.0), now);
    });
    hairpin_hint(ui, c, hits);
    let r = (x + 10.0, y + 47.0, 224.0, 26.0);
    rail(app, ui, c, hits, "dyn.src", r, &DYN_SOURCES);
    for (i, key) in ["bend", "transpose", "fine"].iter().enumerate() {
        let at = (x + 32.0 + 129.0 * i as f32, y + 121.0);
        over(app, ui, c, hits, key, at, 116.0);
    }
    // The output.
    let bx = x + 396.0;
    with_brush(ui.painter(), |b| {
        card(b, c, (bx, y, 175.0, 150.0), &t("halitus.output"));
    });
    let how = (19.0, 72.0, 80.0);
    below(app, ui, c, hits, "gain", (bx + 48.0, y + 80.0), how);
    let at = (bx + 131.0, y + 80.0);
    die(app, ui, c, hits, at, (y + 50.0, y + 106.0, 58.0));
    bands::row(app, ui, c, face, (x, y + 156.0, 571.0));
}

/// Edit: the reed and the vibrato large, with the reed's opening over a period of the note;
/// under them the instrument, the dynamic with the tuning and the output.
fn edit(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    face: &mut Face,
    (ex, ey): (f32, f32),
    now: &Now,
) {
    // A wider window's room goes to the two displays, in their boards' shares.
    let (a, z) = ((0.6 * ex).round(), ex - (0.6 * ex).round());
    let (y, h) = (36.0, 330.0 + ey);
    let high = 222.0 + ey;
    with_brush(ui.painter(), |b| {
        card(b, c, (8.0, y, 610.0 + a, h), &t("halitus.reed"));
        let r = (436.0 + a, y + 30.0, 172.0, high);
        reed::opening(b, c, &mut face.hits, r, now);
        if let Some(key) = now.key {
            let (x, y) = (608.0 + a, y + 288.0 + ey);
            let end = Align2::RIGHT_CENTER;
            let note = read::note(key);
            put(b, c, sans(22.0, c.p.title, true), (x, y), end, &note);
            let written = read::written(now.inst, key);
            put(
                b,
                c,
                sans(12.0, c.p.dim, false),
                (x, y + 18.0),
                end,
                &written,
            );
            face.hits.read("note", note);
            face.hits.read("written", written);
        }
    });
    reed_view(app, ui, c, face, (18.0, y + 30.0, 410.0 + a, high), now);
    let foot = y + 291.0 + ey;
    cell(
        app,
        ui,
        c,
        &mut face.hits,
        "aire",
        (52.0, foot),
        (62.0, 200.0),
    );
    let x = 624.0 + a;
    with_brush(ui.painter(), |b| {
        card(b, c, (x, y, 408.0 + z, h), &t("halitus.vib.depth"));
    });
    let r = (x + 10.0, y + 30.0, 388.0 + z, high);
    vibrato_view(app, ui, c, face, r);
    let hits = &mut face.hits;
    let at = (x + 44.0, foot);
    cell(app, ui, c, hits, "vib.depth", at, (62.0, 110.0));
    let at = (x + 208.0, foot);
    cell(app, ui, c, hits, "vib.rate", at, (70.0, 160.0));
    // The second row: the instrument, the dynamic and the tuning, the output.
    let (y, h) = (372.0 + ey, 216.0);
    let words = sans(12.0, c.p.text, false);
    let left = Align2::LEFT_CENTER;
    with_brush(ui.painter(), |b| {
        card(b, c, (8.0, y, 330.0, h), &t("halitus.inst"));
        put(b, c, words, (18.0, y + 156.0), left, &t("halitus.legato"));
    });
    tiles(app, ui, c, hits, (18.0, y + 32.0, 310.0, 92.0));
    let r = (18.0, y + 168.0, 310.0, 30.0);
    rail(app, ui, c, hits, "legato", r, &LEGATO_KINDS);
    let x = 344.0;
    let wide = 446.0 + ex;
    with_brush(ui.painter(), |b| {
        card(b, c, (x, y, wide, h), &t("halitus.dynamic"));
        let at = (x + 10.0, y + 46.0);
        put(b, c, words, at, left, &t("halitus.dyn.src"));
        vib::hairpin(b, c, hits, (x + 268.0, y + 52.0, 164.0, 28.0), now);
    });
    hairpin_hint(ui, c, hits);
    let r = (x + 10.0, y + 56.0, 236.0, 28.0);
    rail(app, ui, c, hits, "dyn.src", r, &DYN_SOURCES);
    for (i, key) in ["bend", "transpose", "fine"].iter().enumerate() {
        let at = (x + 76.0 + 147.0 * i as f32, y + 150.0);
        below(app, ui, c, hits, key, at, (22.0, 62.0, 140.0));
    }
    let x = x + wide + 6.0;
    with_brush(ui.painter(), |b| {
        card(b, c, (x, y, 236.0, h), &t("halitus.output"));
    });
    let how = (22.0, 76.0, 110.0);
    below(app, ui, c, hits, "gain", (x + 70.0, y + 150.0), how);
    let at = (x + 172.0, y + 150.0);
    die(app, ui, c, hits, at, (y + 117.0, y + 179.0, 60.0));
}

/// The reed's view and its bead.
fn reed_view(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    face: &mut Face,
    r: Board,
    now: &Now,
) {
    let at = reed::Cut::of(c, r);
    let hot = hands::breath(app, ui, c, face, &at, now.aire);
    reed::view(ui, c, &mut face.hits, r, (now, hot));
}

/// The vibrato's view and its bead.
fn vibrato_view(app: &mut CantusApp, ui: &mut egui::Ui, c: &Cx<'_>, face: &mut Face, r: Board) {
    let set = (c.spec.get("vib.depth"), c.spec.get("vib.rate"));
    let (n, hot) = hands::vibrato(app, ui, c, face, &vib::Plot::of(r), set);
    let at = with_brush(ui.painter(), |b| vib::view(b, c, r, set, (n, hot)));
    face.hits.note("vibrato", c.m.r(r.0, r.1, r.2, r.3));
    face.hits
        .read("vib.bead", format!("{:.1} {:.1}", at.0, at.1));
}

/// What the hairpin says, on the help line.
fn hairpin_hint(ui: &mut egui::Ui, c: &Cx<'_>, hits: &Hits) {
    if let Some(r) = hits.control("hairpin") {
        let resp = ui.interact(r, id(c.track, "hairpin"), Sense::hover());
        said_with(resp, || t("halitus.hint.hairpin"));
    }
}

/// The two instruments as tiles: each one's own picture, its name and the notes it reaches.
fn tiles(app: &mut CantusApp, ui: &mut egui::Ui, c: &Cx<'_>, hits: &mut Hits, (x, y, w, h): Board) {
    let (m, p, k) = (c.m, c.p, c.m.k);
    let tw = (w - 8.0) * 0.5;
    let left = |i: usize| x + i as f32 * (tw + 8.0);
    let cells: [Rect; 2] = std::array::from_fn(|i| m.r(left(i), y, tw, h));
    let picked = parts::choose(app, ui, c, hits, "inst", &cells, &INSTRUMENTS);
    let ctx = ui.ctx().clone();
    let ih = h - 8.0;
    for (i, r) in cells.iter().enumerate() {
        let on = i == picked.now;
        let hot = picked.over == Some(i);
        with_brush(ui.painter(), |b| {
            let ground = if on { p.on } else { p.well };
            b.rrect(*r, 4.0 * k, Fill::Solid(ground));
            let (line, ink) = match (on, hot) {
                (true, _) => (1.6, p.accent),
                (_, true) => (1.0, p.track),
                _ => (1.0, p.well_edge),
            };
            b.rrect_stroke(*r, 4.0 * k, line * k, ink);
        });
        let ppp = ctx.pixels_per_point();
        if let Some((tex, wide)) = art::tile(&ctx, i, ih * k * ppp) {
            let whole = |v: f32| (v * ppp).round() / ppp;
            let at = m.p(left(i) + 8.0, y + 4.0);
            let high = whole(ih * k);
            let size = vec2(whole(high * wide), high);
            let at = Rect::from_min_size(Pos2::new(whole(at.x), whole(at.y)), size);
            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            ui.painter().image(tex, at, uv, p.white);
        }
        with_brush(ui.painter(), |b| {
            let lx = left(i) + 8.0 + ih * 0.56 + 8.0;
            let room = left(i) + tw - 5.0 - lx;
            let words = sans(12.0, if on { p.title } else { p.text }, on);
            let key = match INSTRUMENTS[i] {
                Src::Key(key) => key,
                Src::Str(s) => s,
            };
            let name = parts::fit_word(&ctx, c, &words, key, room);
            let side = Align2::LEFT_CENTER;
            put(b, c, words, (lx, y + 0.5 * h - 3.0), side, &name);
            let (lo, hi) = super::range(i);
            let said = format!("{} \u{2013} {}", read::note(lo), read::note(hi));
            let words = sans(11.0, if on { p.text } else { p.dim }, false);
            put(b, c, words, (lx, y + 0.5 * h + 13.0), side, &said);
            hits.read(&format!("range.{i}"), said);
            if on && picked.focused {
                focus_ring(b, *r, 4.0 * k, c.s);
            }
        });
    }
}

/// The seed: its name at `name`, the die at (`x`, `y`) that throws another, and its number in
/// a well under it.
fn die(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    (x, y): (f32, f32),
    (name, well, w): (f32, f32, f32),
) {
    let (m, p, k) = (c.m, c.p, c.m.k);
    let word = t("halitus.seed");
    let r = m.r(x - 14.0, y - 14.0, 28.0, 28.0);
    let tip = t("halitus.hint.die");
    let resp = bands::press(ui, id(c.track, "die"), r, &word, &tip);
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let words = sans(12.0, p.text, false);
        put(b, c, words, (x, name), Align2::CENTER_CENTER, &word);
        b.rrect(r, 5.0 * k, Fill::Solid(p.on));
        let edge = if st.hovered { p.accent } else { p.track };
        b.rrect_stroke(r, 5.0 * k, 1.4 * k, edge);
        for (dx, dy) in [
            (-7.0, -7.0),
            (7.0, 7.0),
            (0.0, 0.0),
            (-7.0, 7.0),
            (7.0, -7.0),
        ] {
            b.dot(m.p(x + dx, y + dy), 2.1 * k, p.text);
        }
        if st.focused {
            focus_ring(b, r, 5.0 * k, c.s);
        }
    });
    hits.note("die", r);
    if resp.clicked() {
        let was = c.spec.get("seed").round().clamp(0.0, 9999.0) as u32;
        let next = (scene::chance(was + 70_001) * 10_000.0) as u32 % 10_000;
        let next = if next == was {
            (was + 1) % 10_000
        } else {
            next
        };
        app.set_inst_value(c.track, "seed", next as f32, false);
    }
    seed(app, ui, c, hits, (x - 0.5 * w, well, w));
}
