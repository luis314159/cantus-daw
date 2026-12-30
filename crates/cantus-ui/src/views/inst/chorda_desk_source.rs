//! The music desk's source list ([`super`]): the pianos Chorda can play, as calm rows in the
//! lacquer — the whole name on its own line, who recorded it and its licence under it, what
//! it needs at the right. The entries, their states and every action are the source list's
//! ([`list`]): the three filters; *Modelled* (Chorda 2, the previous models folded);
//! *Recorded* (the curated packs: the size to get, the download's progress and its stop, on
//! disk, playing, *Choose mics…*; the pianos one gets by hand, their page); *Your own
//! pianos* and *Install from a file…*; at the foot the pianos on disk and *Manage…*. It
//! scrolls under a fade.

use super::parts::{
    fit_word, hair, heading, id, key_ground, lacquer, lines, press, put, put_within, sans, tw, Cx,
    TITLE_Y,
};
use super::{Face, Hits};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::{mix, with_alpha};
use crate::kit::glyph_browser::{self, Glyph};
use crate::kit::hint::{self, Caps};
use crate::kit::{focus_ring, with_brush, Brush, Fill, State};
use crate::views::inst::chorda_source::list::{
    self, licence_word, size_words, Row, Section, MANUAL,
};
use crate::views::inst::chorda_source::read::PianoEntry;
use crate::views::inst::chorda_source::{self as source, DEFAULT_IMAGE};
use cantus_content::{Phase, Status};
use cantus_core::inst::chorda_source::{current_choice, SourceChoice};
use egui::{vec2, Align2, Color32, Rect, Sense};

/// The panel on the board, and where its list starts and ends.
const X: f32 = 8.0;
const Y: f32 = 36.0;
const W: f32 = 244.0;
const H: f32 = 611.0;
const TOP: f32 = 104.0;
const END: f32 = Y + H - 40.0;
/// A row's words start here and its control ends here.
const LEFT: f32 = X + 16.0;
const RIGHT: f32 = X + W - 14.0;

/// How far a name's second line is under its first.
const LINE: f32 = 15.0;

/// A piano's name on its row, whole: on one line, or on two where the letters are larger
/// than the board's (a window shrunk to the screen) or the name is long.
fn name_lines(ctx: &egui::Context, c: &Cx<'_>, name: &str) -> Vec<String> {
    let bold = sans(12.0, c.p.ink, true);
    let mut said = lines(ctx, c, &bold, name, RIGHT - LEFT);
    if said.len() > 2 {
        said = vec![said[0].clone(), said[1..].join(" ")];
    }
    said
}

/// How tall a row is, board points.
fn height(ctx: &egui::Context, c: &Cx<'_>, row: &Row) -> f32 {
    let more = |name: &str| LINE * name_lines(ctx, c, name).len().saturating_sub(1) as f32;
    match row {
        Row::Section(Section::Modelled) => 28.0,
        Row::Section(Section::Recorded) => 44.0,
        Row::Section(Section::Own) => 34.0,
        Row::Model(_) => 46.0,
        Row::Previous => 28.0,
        Row::Piano(e) => 52.0 + more(&e.name),
        Row::Manual(i) => 52.0 + more(MANUAL[*i].0),
        Row::InstallFile => 60.0,
    }
}

/// The panel.
pub(super) fn column(app: &mut CantusApp, ui: &mut egui::Ui, c: &Cx<'_>, face: &mut Face) {
    let m = c.m;
    with_brush(ui.painter(), |b| {
        lacquer(b, c, (X, Y, W, H));
        let title = t("chorda_source.title");
        heading(b, c, (X + 14.0, Y + TITLE_Y, W - 28.0), 13.0, &title, "");
    });
    tabs(ui, c, face);
    let rows = list::rows(app, face.filter);
    let ctx = ui.ctx().clone();
    let tall: Vec<f32> = rows.iter().map(|row| height(&ctx, c, row)).collect();
    let content: f32 = tall.iter().sum();
    let most = (content - (END - TOP)).max(0.0);
    let view = m.r(X + 4.0, TOP, W - 8.0, END - TOP);
    if ui.rect_contains_pointer(view) {
        face.scroll -= ui.input(|i| i.smooth_scroll_delta.y) / m.k;
    }
    bar(ui, c, face, content, most);
    face.scroll = face.scroll.clamp(0.0, most);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(view)
            .id_salt(id(c.track, "list")),
    );
    child.set_clip_rect(view.intersect(ui.clip_rect()));
    let choice = current_choice(c.spec);
    let mut y = TOP - face.scroll;
    for (row, h) in rows.iter().zip(tall) {
        if y + h > TOP && y < END {
            draw(app, &child, c, &mut face.hits, y, row, &choice);
        }
        y += h;
    }
    // More under the fold: the rows fade into the lacquer.
    if face.scroll < most - 0.5 {
        let at = (END - Y) / H;
        let foot = c.p.foot_shade * (at - 0.35) / 0.65;
        let ground = mix(c.p.laq, c.p.black, foot);
        with_brush(ui.painter(), |b| {
            b.rect(
                m.r(X + 4.0, END - 22.0, W - 8.0, 22.0),
                Fill::V(with_alpha(ground, 0.0), ground),
            );
        });
    }
    foot(app, ui, c, &mut face.hits);
}

/// *All · Recorded · Modelled*: the chosen one raised, a gold line under it.
fn tabs(ui: &egui::Ui, c: &Cx<'_>, face: &mut Face) {
    let (m, p) = (c.m, c.p);
    let k = m.k;
    let (x, y, w, h) = (X + 14.0, Y + 38.0, W - 28.0, 26.0);
    let ground = mix(p.tab, p.black, if p.light { 0.06 } else { 0.25 });
    with_brush(ui.painter(), |b| {
        let r = m.r(x, y, w, h);
        b.rrect(r, 5.0 * k, Fill::Solid(ground));
        b.rrect_stroke(r, 5.0 * k, k, p.edge);
    });
    let words = [
        "chorda_source.filter_all",
        "chorda_source.recorded",
        "chorda_source.modelled",
    ];
    let cw = w / words.len() as f32;
    for (i, key) in words.into_iter().enumerate() {
        let on = usize::from(face.filter.min(2)) == i;
        let sx = x + i as f32 * cw;
        let r = m.r(sx + 2.0, y + 2.0, cw - 4.0, h - 4.0);
        let word = t(key);
        let title = t("chorda_source.title");
        let resp = press(ui, id(c.track, ("tab", i)), r, &title, &word);
        let st = State::of(&resp, on);
        with_brush(ui.painter(), |b| {
            if on {
                b.rrect(r, 4.0 * k, Fill::V(mix(p.tab_on, p.white, 0.1), p.tab_on));
                b.rrect(
                    m.r(sx + 10.0, y + h - 4.0, cw - 20.0, 2.0),
                    k,
                    Fill::Solid(p.gold),
                );
            }
            let ink = if on || st.hovered { p.ink } else { p.dim };
            let at = (sx + cw * 0.5, y + h * 0.5 + 4.3);
            put(b, c, sans(12.0, ink, on), at, Align2::CENTER_CENTER, &word);
            if st.focused {
                focus_ring(b, r, 4.0 * k, c.s);
            }
        });
        if resp.clicked() {
            face.filter = i as u8;
            face.scroll = 0.0;
        }
        face.hits.note(format!("tab.{i}"), r);
    }
}

/// The thin bar at the list's right, while it holds more than it shows: it drags too.
fn bar(ui: &egui::Ui, c: &Cx<'_>, face: &mut Face, content: f32, most: f32) {
    if most <= 0.5 {
        return;
    }
    let m = c.m;
    let run = END - TOP - 8.0;
    let tall = (run * (END - TOP) / content).max(30.0);
    let x = X + W - 8.0;
    let resp = ui.interact(
        m.r(x - 3.0, TOP, 9.0, END - TOP),
        id(c.track, "bar"),
        Sense::drag(),
    );
    if resp.dragged() {
        face.scroll += resp.drag_delta().y / m.k * most / (run - tall).max(1.0);
    }
    let f = (face.scroll / most).clamp(0.0, 1.0);
    let lit = if resp.hovered() || resp.dragged() {
        // What it does, on the help line (ADR 0109).
        hint::fallback(ui.ctx(), &t("ux.hint.scrollbar"), "", Caps::NONE);
        0.8
    } else {
        0.45
    };
    with_brush(ui.painter(), |b| {
        b.rrect(
            m.r(x, TOP + 4.0 + (run - tall) * f, 3.0, tall),
            1.5 * m.k,
            Fill::Solid(with_alpha(c.p.dim, lit)),
        );
    });
}

/// The foot: the pianos on disk, and the content window.
fn foot(app: &mut CantusApp, ui: &egui::Ui, c: &Cx<'_>, hits: &mut Hits) {
    let (m, p) = (c.m, c.p);
    let y = Y + H - 18.0;
    let ctx = ui.ctx().clone();
    let size = size_words(list::on_disk(app));
    let said = tf("chorda_source.on_disk_total", &[("size", &size)]);
    let manage = t("chorda_source.manage");
    let mw = tw(&ctx, c, &sans(12.0, p.ink, true), &manage);
    let r = m.r(X + W - 14.0 - mw - 5.0, y - 13.0, mw + 10.0, 20.0);
    let tip = t("chorda_source.tip.manage");
    let resp = press(ui, id(c.track, "manage"), r, &manage, &tip);
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        b.segment(
            m.p(X + 14.0, y - 18.0),
            m.p(X + W - 14.0, y - 18.0),
            m.k,
            hair(p),
            false,
        );
        let dim = sans(11.5, p.dim, false);
        put(b, c, dim, (LEFT, y), Align2::LEFT_CENTER, &said);
        let ink = if st.hovered { p.gold_t } else { p.ink };
        let at = (X + W - 14.0, y);
        put(
            b,
            c,
            sans(12.0, ink, true),
            at,
            Align2::RIGHT_CENTER,
            &manage,
        );
        if st.focused {
            focus_ring(b, r, 3.0 * m.k, c.s);
        }
    });
    if resp.clicked() {
        app.samples.window.open = true;
    }
    hits.note("manage", r);
}

/// One row, its top at `y`.
fn draw(
    app: &mut CantusApp,
    ui: &egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    y: f32,
    row: &Row,
    choice: &SourceChoice,
) {
    match row {
        Row::Section(which) => section(ui, c, y, *which),
        Row::Model(v) => model(app, ui, c, hits, y, *v, choice),
        Row::Previous => previous(app, ui, c, hits, y, choice),
        Row::Piano(e) => piano(app, ui, c, hits, y, e, choice),
        Row::Manual(i) => manual(app, ui, c, hits, y, *i),
        Row::InstallFile => install(app, ui, c, hits, y),
    }
}

/// A group's head: its mark, its name, its note.
fn section(ui: &egui::Ui, c: &Cx<'_>, y: f32, which: Section) {
    let (m, p) = (c.m, c.p);
    let k = m.k;
    let name = sans(12.5, p.label, true);
    let note = sans(11.0, p.dim, false);
    with_brush(ui.painter(), |b| match which {
        Section::Modelled => {
            let base = y + 18.0;
            // A grand from above: the mark of the modelled pianos.
            let (gx, gy, z) = (X + 14.0, base - 12.0, 0.85);
            let q = |a: f32, o: f32| m.p(gx + a * z, gy + o * z);
            let rim = [
                q(0.0, 0.0),
                q(14.0, 0.0),
                q(14.0, 5.0),
                q(11.0, 12.0),
                q(6.0, 16.0),
                q(0.0, 16.0),
                q(0.0, 0.0),
            ];
            b.polyline(&rim, 1.3 * k, p.dim);
            b.segment(q(0.0, 3.0), q(14.0, 3.0), k, p.dim, false);
            let word = t("chorda_source.modelled");
            put(b, c, name, (X + 34.0, base), Align2::LEFT_CENTER, &word);
            // The note whole beside the name, or its short form (Spanish, in a small window).
            let ctx = b.ctx().clone();
            let room = W - 14.0 - 34.0 - 8.0 - tw(&ctx, c, &name, &word);
            let word = fit_word(&ctx, c, &note, "chorda_source.modelled_note", room);
            let at = (X + W - 14.0, base);
            put(b, c, note, at, Align2::RIGHT_CENTER, &word);
        }
        Section::Recorded => {
            let base = y + 20.0;
            // A sampled wave: the recorded ones'.
            for (i, h) in [4.0, 9.0, 14.0, 8.0, 11.0, 5.0, 2.0]
                .into_iter()
                .enumerate()
            {
                let x = X + 14.0 + i as f32 * 2.4;
                let (a, z) = (m.p(x, base - 5.0 - h * 0.5), m.p(x, base - 5.0 + h * 0.5));
                b.segment(a, z, 1.3 * k, p.dim, false);
            }
            let word = t("chorda_source.recorded");
            put(b, c, name, (X + 34.0, base), Align2::LEFT_CENTER, &word);
            let word = t("chorda_source.recorded_note");
            let at = (X + 34.0, base + 15.0);
            put(b, c, note, at, Align2::LEFT_CENTER, &word);
        }
        Section::Own => {
            let base = y + 22.0;
            let r = m.r(X + 13.0, base - 11.0, 14.0, 14.0);
            let _ = glyph_browser::paint(b, r, Glyph::File, p.dim);
            let word = t("chorda_source.own");
            put(b, c, name, (X + 34.0, base), Align2::LEFT_CENTER, &word);
        }
    });
}

/// A row's ground: lit in the skin's gold when it is the piano that plays, a shade up under
/// the pointer.
fn ground(b: &mut Brush, c: &Cx<'_>, (y, h): (f32, f32), on: bool, st: State) {
    let (m, p) = (c.m, c.p);
    let k = m.k;
    let r = m.r(X + 8.0, y, W - 16.0, h);
    if on {
        b.rrect(r, 5.0 * k, Fill::Solid(p.row_on));
        b.rrect_stroke(r, 5.0 * k, k, mix(p.gold, p.laq, 0.5));
        b.rrect(
            m.r(X + 8.0, y + 6.0, 3.0, h - 12.0),
            1.5 * k,
            Fill::Solid(p.gold),
        );
    } else if st.hovered {
        b.rrect(r, 5.0 * k, Fill::Solid(with_alpha(p.row_on, 0.6)));
    }
    if st.focused {
        focus_ring(b, r, 5.0 * k, c.s);
    }
}

/// One of Chorda's models: a click plays it.
fn model(
    app: &mut CantusApp,
    ui: &egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    y: f32,
    v: u8,
    choice: &SourceChoice,
) {
    let p = c.p;
    let on = *choice == SourceChoice::Model(v);
    let name = format!("Chorda {v}");
    let note = sans(11.0, p.dim, false);
    let sub = if v == 2 {
        // The whole line where it fits, its shorter form where it does not (Spanish).
        let whole = t("chorda_source.model2_sub");
        if tw(ui.ctx(), c, &note, &whole) <= W - 34.0 {
            whole
        } else {
            let short = t("face.chorda.model2_sub");
            crate::kit::text::probe::short_form(&whole, &short);
            short
        }
    } else {
        t("chorda_source.model1_sub")
    };
    let r = c.m.r(X + 8.0, y, W - 16.0, 42.0);
    let resp = press(
        ui,
        id(c.track, ("model", v)),
        r,
        &name,
        &t("chorda_source.tip.model"),
    );
    let st = State::of(&resp, on);
    with_brush(ui.painter(), |b| {
        ground(b, c, (y, 42.0), on, st);
        let ink = if on { p.ink } else { p.label };
        let at = (X + 20.0, y + 18.0);
        put(b, c, sans(12.5, ink, true), at, Align2::LEFT_CENTER, &name);
        put(b, c, note, (X + 20.0, y + 34.0), Align2::LEFT_CENTER, &sub);
    });
    if resp.clicked() && !on {
        app.chorda_switch(c.track, &SourceChoice::Model(v));
    }
    hits.note(format!("model.{v}"), r);
}

/// *Previous models*: a chevron, the words, the version under it at the right — in gold
/// while it is the one that plays.
fn previous(
    app: &mut CantusApp,
    ui: &egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    y: f32,
    choice: &SourceChoice,
) {
    let playing = *choice == SourceChoice::Model(1);
    let (m, p) = (c.m, c.p);
    let open = app.inst.chorda_source_open_previous;
    let word = t("chorda_source.previous");
    let r = m.r(X + 8.0, y, W - 16.0, 26.0);
    let tip = t("chorda_source.tip.previous");
    let resp = press(ui, id(c.track, "previous"), r, &word, &tip);
    let st = State::of(&resp, open);
    with_brush(ui.painter(), |b| {
        let base = y + 16.0;
        let ink = if st.hovered { p.ink } else { p.label };
        let mark = if open {
            [
                m.p(X + 14.0, base - 7.0),
                m.p(X + 18.0, base - 3.0),
                m.p(X + 22.0, base - 7.0),
            ]
        } else {
            [
                m.p(X + 16.0, base - 9.0),
                m.p(X + 20.0, base - 5.0),
                m.p(X + 16.0, base - 1.0),
            ]
        };
        b.polyline(&mark, 1.4 * m.k, p.dim);
        let at = (X + 28.0, base);
        put(b, c, sans(12.0, ink, false), at, Align2::LEFT_CENTER, &word);
        let at = (X + W - 14.0, base);
        let ink = if playing { p.gold_t } else { p.dim };
        let one = sans(11.0, ink, playing);
        put(b, c, one, at, Align2::RIGHT_CENTER, "Chorda 1");
        if st.focused {
            focus_ring(b, r, 4.0 * m.k, c.s);
        }
    });
    if resp.clicked() {
        app.inst.chorda_source_open_previous = !open;
    }
    hits.note("previous", r);
}

/// A key's mark: the download's arrow into its tray, the cross that stops it, a tick.
#[derive(Copy, Clone, PartialEq)]
enum Mark {
    None,
    Get,
    Stop,
    Tick,
}

/// How wide a key with `text` and `mark` is, board points.
fn key_width(ctx: &egui::Context, c: &Cx<'_>, text: &str, mark: Mark) -> f32 {
    match mark {
        Mark::Stop => 22.0,
        Mark::None => tw(ctx, c, &sans(11.5, c.p.ink, true), text) + 18.0,
        Mark::Get => tw(ctx, c, &sans(11.5, c.p.ink, true), text) + 24.0,
        Mark::Tick => tw(ctx, c, &sans(11.5, c.p.dim, false), text) + 14.0,
    }
}

fn mark(b: &mut Brush, c: &Cx<'_>, (x, y): (f32, f32), what: Mark, ink: Color32) {
    let m = c.m;
    let w = 1.4 * m.k;
    match what {
        Mark::None => {}
        Mark::Get => {
            b.segment(m.p(x, y - 5.0), m.p(x, y + 2.0), w, ink, false);
            let tip = [
                m.p(x - 3.5, y - 1.0),
                m.p(x, y + 2.5),
                m.p(x + 3.5, y - 1.0),
            ];
            b.polyline(&tip, w, ink);
            b.segment(m.p(x - 5.0, y + 5.0), m.p(x + 5.0, y + 5.0), w, ink, false);
        }
        Mark::Stop => {
            let z = 3.5;
            b.segment(m.p(x - z, y - z), m.p(x + z, y + z), w, ink, true);
            b.segment(m.p(x - z, y + z), m.p(x + z, y - z), w, ink, true);
        }
        Mark::Tick => {
            let tick = [
                m.p(x - 4.0, y),
                m.p(x - 1.0, y + 3.0),
                m.p(x + 4.0, y - 3.5),
            ];
            b.polyline(&tick, w, ink);
        }
    }
}

/// A key at a row's right (20 board points tall, on the line under the name), or, for a
/// state, its words alone. Whether it was clicked.
#[allow(clippy::too_many_arguments)]
fn key(
    ui: &egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    name: String,
    y: f32,
    text: &str,
    what: Mark,
    tip: &str,
) -> bool {
    let (m, p) = (c.m, c.p);
    let w = key_width(ui.ctx(), c, text, what);
    let (x, top) = (RIGHT - w, y + 24.0);
    let r = m.r(x, top, w, 20.0);
    let base = top + 14.2;
    hits.read(&name, text);
    if what == Mark::Tick {
        with_brush(ui.painter(), |b| {
            mark(b, c, (x + 5.0, top + 10.0), what, p.gold);
            let at = (RIGHT, base);
            let dim = sans(11.5, p.dim, false);
            put(b, c, dim, at, Align2::RIGHT_CENTER, text);
        });
        hits.note(name, r);
        return false;
    }
    let said = if text.is_empty() { tip } else { text };
    let resp = press(ui, id(c.track, &name), r, said, tip);
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        key_ground(b, c, r, st);
        let at = if what == Mark::Stop { 11.0 } else { 10.0 };
        mark(b, c, (x + at, top + 10.0), what, p.label);
        let mid = if what == Mark::Get {
            x + 17.0 + (w - 17.0) * 0.5
        } else {
            x + w * 0.5
        };
        if !text.is_empty() {
            let ink = sans(11.5, p.ink, true);
            put(b, c, ink, (mid, base), Align2::CENTER_CENTER, text);
        }
    });
    hits.note(name, r);
    resp.clicked()
}

/// A piano's row: the hairline over it, its ground, its name whole, the line under it. Its
/// response, its place, and where what stands under a name of one line starts from (its
/// `y`, a line down when the name takes two).
#[allow(clippy::too_many_arguments)]
fn item(
    ui: &egui::Ui,
    c: &Cx<'_>,
    y: f32,
    salt: &str,
    name: &str,
    about: &str,
    room: f32,
    on: bool,
    tip: &str,
) -> (egui::Response, Rect, f32) {
    let (m, p) = (c.m, c.p);
    let said = name_lines(ui.ctx(), c, name);
    let down = LINE * said.len().saturating_sub(1) as f32;
    let r = m.r(X + 8.0, y + 3.0, W - 16.0, 47.0 + down);
    let resp = press(ui, id(c.track, ("row", salt)), r, name, tip);
    let st = State::of(&resp, on);
    with_brush(ui.painter(), |b| {
        if !on {
            b.segment(m.p(X + 14.0, y), m.p(X + W - 14.0, y), m.k, hair(p), false);
        }
        ground(b, c, (y + 3.0, 47.0 + down), on, st);
        let bold = sans(12.0, p.ink, true);
        for (i, line) in said.iter().enumerate() {
            let at = (LEFT, y + 18.0 + LINE * i as f32);
            put_within(b, c, bold, at, RIGHT - LEFT, line);
        }
        if !about.is_empty() {
            let dim = sans(11.0, p.dim, false);
            put_within(b, c, dim, (LEFT, y + 36.0 + down), room, about);
        }
    });
    (resp, r, y + down)
}

/// A piano one gets from its author's page by hand.
fn manual(app: &mut CantusApp, ui: &egui::Ui, c: &Cx<'_>, hits: &mut Hits, y: f32, i: usize) {
    let (name, what, page) = MANUAL[i];
    let tip = t("chorda_source.tip.manual");
    // The key's words give way to the line beside them, which is whole: *Open page* or *Open*.
    let ctx = ui.ctx();
    let about = tw(ctx, c, &sans(11.0, c.p.dim, false), what);
    let beside = |word: &str| RIGHT - LEFT - 8.0 - key_width(ctx, c, word, Mark::None);
    let mut word = t("chorda_source.open_page");
    if about > beside(&word) {
        let short = t("chorda_source.open_page.short");
        crate::kit::text::probe::short_form(&word, &short);
        word = short;
    }
    let salt = format!("page.{i}");
    let (_, r, y) = item(ui, c, y, &salt, name, what, beside(&word), false, &tip);
    hits.note(format!("row.{name}"), r);
    if key(ui, c, hits, salt, y, &word, Mark::None, &tip) {
        crate::audio_setup::drivers::open_url(page);
        app.set_status(tf("chorda_source.manual_note", &[("name", &name)]));
    }
}

/// A recorded piano: a click plays it when it is on disk; at its right what it needs or
/// what it is.
fn piano(
    app: &mut CantusApp,
    ui: &egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    y: f32,
    e: &PianoEntry,
    choice: &SourceChoice,
) {
    let ctx = ui.ctx().clone();
    let on = matches!(choice, SourceChoice::Recorded(x) if *x == e.source);
    let installed = e.installed();
    let busy = e
        .images
        .iter()
        .find_map(|i| match app.samples.content().status(&i.pack) {
            Status::Busy(ph) => Some((i.pack.clone(), ph)),
            _ => None,
        });
    // The image to get first: a set's default, else the one there is.
    let first = e
        .images
        .iter()
        .find(|i| i.output == DEFAULT_IMAGE)
        .or(e.images.first());
    let size = first.map_or(0, |i| i.download);
    let licence = licence_word(&e.licence);
    let full = if e.author.is_empty() {
        licence.clone()
    } else {
        format!("{} \u{b7} {licence}", e.author)
    };
    let pack = &e.source.pack;
    let dim = sans(11.0, c.p.dim, false);
    let room = |text: &str, what: Mark| RIGHT - LEFT - 8.0 - key_width(&ctx, c, text, what);
    // The key's words: a download's its size alone in every row, the arrow says *Get*.
    let (what, word) = if busy.is_some() {
        (Mark::Stop, String::new())
    } else if !installed {
        (Mark::Get, size_words(size))
    } else if e.images.len() > 1 {
        (Mark::None, t("chorda_source.choose_mics"))
    } else if on {
        (Mark::Tick, t("chorda_source.playing"))
    } else {
        (Mark::Tick, t("chorda_source.on_disk"))
    };
    // The line beside it: the author and the licence, or the licence alone.
    let about = if busy.is_some() {
        String::new()
    } else if tw(&ctx, c, &dim, &full) <= room(&word, what) {
        full.clone()
    } else {
        licence.clone()
    };
    let tip = t(if installed {
        "chorda_source.tip.piano"
    } else {
        "chorda_source.tip.get"
    });
    // The help line says who recorded it whole when the row could not.
    let tip = format!("{full}. {tip}");
    let beside = room(&word, what);
    let (resp, r, y) = item(ui, c, y, pack, &e.name, &about, beside, on, &tip);
    hits.note(format!("row.{pack}"), r);
    if resp.clicked() && installed && !on {
        app.chorda_switch(c.track, &SourceChoice::Recorded(e.source.clone()));
    }
    match what {
        Mark::Stop => {
            let tip = t("chorda_source.tip.cancel");
            if let Some((id, ph)) = busy {
                progress(ui, c, y, size, ph.as_ref());
                if key(ui, c, hits, format!("stop.{pack}"), y, "", what, &tip) {
                    app.samples.content().cancel(&id);
                }
            }
        }
        Mark::Get => {
            let tip = t("chorda_source.tip.get");
            if key(ui, c, hits, format!("get.{pack}"), y, &word, what, &tip) {
                if let Some(i) = first {
                    app.samples.content().install(&i.pack);
                }
            }
        }
        Mark::None => {
            let tip = t("chorda_source.tip.choose");
            if key(ui, c, hits, format!("mics.{pack}"), y, &word, what, &tip) {
                if !on {
                    app.chorda_switch(c.track, &SourceChoice::Recorded(e.source.clone()));
                }
                app.inst.view = crate::views::inst::View::Mixer;
            }
        }
        Mark::Tick => {
            key(ui, c, hits, format!("is.{pack}"), y, &word, what, "");
        }
    }
}

/// While a piano comes: the bar and how far, under its name.
fn progress(ui: &egui::Ui, c: &Cx<'_>, y: f32, total: u64, ph: Option<&Phase>) {
    let (m, p) = (c.m, c.p);
    let f = crate::views::samples_content::fraction(ph).clamp(0.0, 1.0);
    let done = match ph {
        Some(Phase::Downloading { done, .. }) => *done,
        _ => (total as f64 * f64::from(f)) as u64,
    };
    let said = tf(
        "chorda_source.progress",
        &[
            ("pct", &format!("{:.0}", f * 100.0)),
            ("done", &size_words(done)),
            ("total", &size_words(total)),
        ],
    );
    let w = RIGHT - 30.0 - LEFT;
    with_brush(ui.painter(), |b| {
        b.rrect(m.r(LEFT, y + 25.0, w, 3.0), 1.5 * m.k, Fill::Solid(p.track));
        b.rrect(
            m.r(LEFT, y + 25.0, w * f, 3.0),
            1.5 * m.k,
            Fill::Solid(p.gold),
        );
        let dim = sans(11.0, p.dim, false);
        put_within(b, c, dim, (LEFT, y + 42.0), w, &said);
    });
}

/// *Install from a file…*: a dashed place with the formats it takes; while a piano installs
/// from a file, its progress there.
fn install(app: &mut CantusApp, ui: &egui::Ui, c: &Cx<'_>, hits: &mut Hits, y: f32) {
    let (m, p) = (c.m, c.p);
    let k = m.k;
    let r = m.r(X + 14.0, y + 6.0, W - 28.0, 46.0);
    hits.note("install", r);
    let plays = cantus_content::manifest::Plays::Chorda;
    if let Some((job, ph)) = source::install_under_way(app, plays) {
        source::install_progress_box(app, ui, &c.s.scaled(m.tk), r, &job, ph.as_ref());
        return;
    }
    let word = t("chorda_source.install_file");
    let tip = t("chorda_source.tip.install");
    let resp = press(ui, id(c.track, "install"), r, &word, &tip);
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let q = b.snap_rect(r);
        let ink = if st.hovered { p.gold } else { p.dim };
        let round = [
            q.left_top(),
            q.right_top(),
            q.right_bottom(),
            q.left_bottom(),
            q.left_top(),
        ];
        b.dashed(&round, k, with_alpha(ink, 0.8), 4.0 * k, 3.0 * k);
        let at = m.p(X + 26.0, y + 20.0);
        let z = 4.0 * k;
        b.segment(
            at - vec2(z, 0.0),
            at + vec2(z, 0.0),
            1.4 * k,
            p.label,
            false,
        );
        b.segment(
            at - vec2(0.0, z),
            at + vec2(0.0, z),
            1.4 * k,
            p.label,
            false,
        );
        let ctx = b.ctx().clone();
        let bold = sans(12.0, p.ink, true);
        let word = fit_word(&ctx, c, &bold, "chorda_source.install_file", W - 62.0);
        put(b, c, bold, (X + 38.0, y + 24.0), Align2::LEFT_CENTER, &word);
        let dim = sans(11.0, p.dim, false);
        let kinds = "SFZ \u{b7} Decent Sampler \u{b7} SF2";
        put(b, c, dim, (X + 38.0, y + 41.0), Align2::LEFT_CENTER, kinds);
        if st.focused {
            focus_ring(b, r, 3.0 * k, c.s);
        }
    });
    if resp.clicked() {
        source::install_from_file(app, c.track);
    }
}
