//! Settings ▸ Appearance's look rows with **what each changes and a live preview** (round
//! 45, `looks`, ADR 0177 §7; the owner, 2026-12-05: *"faltan mostrar lo que se está
//! cambiando y el preview, así es más fácil para el user ver qué"*).
//!
//! A row is its name in the labels' column, then one tile per choice side by side — a
//! small render of the element under that choice, in the theme showing now, painted by the
//! element's own painter where one can be called — the choice's name under it; the chosen
//! tile outlined in the accent. Under the tiles, one line says what the setting changes. A
//! click on a tile chooses it; the arrows move the choice while a tile has the focus.

use super::workspace_settings::LABEL_W;
use super::workspace_widgets as w;
use crate::i18n::t;
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::{with_brush, Brush, Fill, State, Style};
use egui::{pos2, vec2, Align2, Rect, Sense, Ui, Vec2};

/// A preview's painter: the element under one choice, drawn into `rect` (points) in `s`
/// with `painter` (clipped to the tile): through the kit's brush (`with_brush`), or the
/// painter itself where the element is drawn so (a picture, a type icon).
pub type Paint<'a> = &'a dyn Fn(&egui::Painter, Rect, &Style);

/// A preview's painter, owned (for rows whose choices are made in a loop).
pub type Painting = Box<dyn Fn(&egui::Painter, Rect, &Style)>;

/// One choice of a row: its name's key and its picture.
pub struct Choice<'a> {
    pub key: &'static str,
    pub paint: Paint<'a>,
}

/// A tile's picture at 100 % (a row may ask for another: a title bar is wide).
pub const PIC: Vec2 = vec2(164.0, 60.0);
/// A wide element's picture (a title bar, a strip of heads).
pub const WIDE: Vec2 = vec2(260.0, 60.0);
/// A picker card's picture: at the card's own proportions, tall enough that the unit's name
/// on it reads whole (r47:inserts; at [`PIC`]'s height «Comprimo» was cut).
pub const CARD: Vec2 = vec2(164.0, 96.0);
/// The choice's name under it.
const NAME_H: f32 = 18.0;
/// Between two tiles.
const GAP: f32 = 8.0;

/// A tile as it was laid out (for the tests: `record`, `take_placed`).
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    /// The row's name key.
    pub key: &'static str,
    /// The choice's index in its row.
    pub index: usize,
    /// The tile (points, on the screen).
    pub rect: Rect,
    /// The page's clip where the row starts (what the page shows).
    pub page: Rect,
    /// The clip the tile is painted in (inside a scrolling row, that row's view).
    pub clip: Rect,
    /// Whether the row scrolls sideways (a tile wider than the room the page has).
    pub scrolls: bool,
}

thread_local! {
    static PLACED: std::cell::RefCell<Option<Vec<Placed>>> = const { std::cell::RefCell::new(None) };
    static PAGE: std::cell::Cell<Option<Rect>> = const { std::cell::Cell::new(None) };
    static SPILL: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}

/// Lay `body` in `ui` with `ui`'s width as the page its rows must stay in (the Settings
/// page's width: its clip reaches past it, over the scroll bar's lane). While [`record`] is
/// on, how far anything laid ran past the page's right edge is kept ([`take_spill`]).
pub fn within_page<R>(ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
    let page = ui.max_rect();
    let was = PAGE.with(|p| p.replace(Some(page)));
    let out = body(ui);
    PAGE.with(|p| p.set(was));
    if PLACED.with(|p| p.borrow().is_some()) {
        let spill = ui.min_rect().right() - page.right();
        SPILL.with(|s| s.set(s.get().max(spill)));
    }
    out
}

/// How far (points) the widest thing laid in a page ran past its right edge since the last
/// call (0 unless [`record`] is on; at most 0 when nothing did).
pub fn take_spill() -> f32 {
    SPILL.with(|s| s.replace(0.0))
}

/// Start (or stop) keeping every tile laid out on this thread (a test reads them with
/// [`take_placed`]); off by default, so the program keeps nothing.
pub fn record(on: bool) {
    PLACED.with(|p| *p.borrow_mut() = on.then(Vec::new));
}

/// The tiles laid out since the last call (empty unless [`record`] is on).
pub fn take_placed() -> Vec<Placed> {
    PLACED.with(|p| {
        p.borrow_mut()
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    })
}

/// The page the rows' words and tiles stay in, from `ui`'s clip: the Settings page's own width
/// where [`within_page`] says so (egui widens a column's room for every row after one that
/// ran past it, so a column's own width cannot be trusted), the clip less a margin otherwise.
fn page_of(ui: &Ui) -> Rect {
    let clip = ui.clip_rect();
    match PAGE.with(std::cell::Cell::get) {
        Some(p) => clip.intersect(p),
        None => Rect::from_min_max(
            clip.min,
            pos2(clip.right() - 12.0 * Style::current().k, clip.bottom()),
        ),
    }
}

/// How wide a row can be from `ui`'s cursor to the page's right edge (points).
pub fn room(ui: &Ui) -> f32 {
    (page_of(ui).right() - ui.cursor().left())
        .min(ui.available_width())
        .max(1.0)
}

/// Whether a page's width is set ([`within_page`]): its rows keep inside it.
pub fn in_page() -> bool {
    PAGE.with(std::cell::Cell::get).is_some()
}

/// A segmented choice `want` points wide (at 100 %) that keeps inside the page: narrower
/// where the page is, never narrower than its words need; on two lines or more when the page
/// cannot hold them all on one (the choice keeps one index: a line without it shows none
/// chosen); in a sideways scroll only when not even one word fits (r47:inserts; the owner's
/// rule: nothing cut, what does not fit wraps, and what still does not, scrolls).
pub fn segmented_fit(
    ui: &mut Ui,
    sel: &mut usize,
    labels: &[Src<'_>],
    name: &str,
    want: f32,
) -> egui::Response {
    let s = Style::current();
    let k = s.k.max(0.01);
    let room = room(ui);
    let natural = crate::kit::segmented::label_need(ui.ctx(), labels, &s) * labels.len() as f32;
    let per = crate::kit::segmented::label_need(ui.ctx(), labels, &s);
    let fit = (room / per.max(1.0)).floor() as usize;
    if natural <= room {
        let w = (want * k).min(room).max(natural);
        crate::kit::widgets::segmented(ui, sel, labels, name, w / k)
    } else if fit >= 2 {
        // As few lines as hold them, as even as they can be (6 in room for 4: 3 and 3).
        let lines = labels.len().div_ceil(fit);
        let each = labels.len().div_ceil(lines);
        let mut out: Option<egui::Response> = None;
        ui.vertical(|ui| {
            for (n, chunk) in labels.chunks(each).enumerate() {
                let from = n * each;
                let mine = (from..from + chunk.len()).contains(sel);
                let mut at = if mine { *sel - from } else { chunk.len() };
                let w = per * each as f32;
                let r = crate::kit::widgets::segmented(ui, &mut at, chunk, name, w / k);
                if r.changed() && at < chunk.len() {
                    *sel = from + at;
                }
                out = Some(match out.take() {
                    Some(o) => o | r,
                    None => r,
                });
            }
        });
        out.expect("a choice has words")
    } else {
        egui::ScrollArea::horizontal()
            .id_salt(("look-segments", name))
            .max_width(room)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                crate::kit::widgets::segmented(ui, sel, labels, name, natural / k)
            })
            .inner
    }
}

/// Lay `widths` (points) in rows no wider than `room`, in order: a tile goes on the row
/// above while it fits, else it starts the next. Every row holds at least one tile.
pub fn rows(widths: &[f32], gap: f32, room: f32) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut from = 0;
    let mut x = 0.0;
    for (i, &w) in widths.iter().enumerate() {
        if i > from && x + gap + w > room {
            out.push(from..i);
            from = i;
            x = 0.0;
        }
        x += if i > from { gap + w } else { w };
    }
    if from < widths.len() {
        out.push(from..widths.len());
    }
    out
}

/// A row of tiles: `key` its name, `what` the line saying what it changes, `now` the
/// chosen index. Returns the index of a tile clicked (or reached by an arrow) when it is
/// not the chosen one.
///
/// r47:inserts — the tiles go on as many lines as the page's width needs (round 47: at
/// 125 % on a 1 920-px screen the third tile of a row ran past the page, cut; egui's
/// wrapping layout in a column inside a row has no right edge to wrap at). A tile wider than
/// all the room the page has puts its row in a sideways scroll, never cut.
pub fn tiles(
    ui: &mut Ui,
    key: &'static str,
    what: &'static str,
    now: usize,
    choices: &[Choice<'_>],
    pic: Vec2,
) -> Option<usize> {
    let s = Style::current();
    let k = s.k;
    let mut out = None;
    // Each tile as wide as its name, whole, in the language shown (no choice is cut).
    let pics: Vec<Vec2> = choices
        .iter()
        .map(|c| {
            let name_w = text::measure(
                ui.ctx(),
                &Text::new(&t(c.key), Role::Label, s.t.text),
                s.tk(),
            )
            .x / k
                + 12.0;
            vec2(pic.x.max(name_w), pic.y)
        })
        .collect();
    labelled(ui, key, &pics, |ui, one| {
        ui.vertical(|ui| {
            let room = laid(ui, key, &pics, one, &mut |ui, i, rect, resp| {
                let c = &choices[i];
                let resp =
                    super::hint::said_with(resp, || format!("{} \u{2014} {}", t(key), t(c.key)));
                if resp.clicked() && i != now {
                    out = Some(i);
                }
                if resp.has_focus() {
                    let step = ui.input(|inp| {
                        i32::from(inp.key_pressed(egui::Key::ArrowRight))
                            - i32::from(inp.key_pressed(egui::Key::ArrowLeft))
                    });
                    let to = (now as i32 + step).clamp(0, choices.len() as i32 - 1) as usize;
                    if step != 0 && to != now {
                        out = Some(to);
                    }
                }
                let st = State::of(&resp, i == now);
                tile(
                    ui.painter(),
                    rect,
                    pics[i],
                    &s,
                    st,
                    c.paint,
                    &t(c.key),
                    false,
                );
            });
            super::workspace_settings::wrapped(ui, &t(what), Role::Label, s.t.text_dim, room);
            ui.add_space(4.0 * k);
        });
    });
    out
}

/// r48:drum (ADR 0185; the owner, 2026-12-10) — whether a row of tiles this wide (points) goes
/// under its name, one to a line: some tile does not fit the page beside the names' column.
pub fn narrow(tiles: &[f32], beside: f32) -> bool {
    tiles.iter().any(|w| *w > beside)
}

/// A row of tiles and its name: the name in the labels' column with the tiles at its right,
/// or, on a page too narrow for a tile there, the name above and the tiles one to a line.
/// `body` is told which. // r48:drum
fn labelled<R>(
    ui: &mut Ui,
    key: &'static str,
    pics: &[Vec2],
    body: impl FnOnce(&mut Ui, bool) -> R,
) -> R {
    let k = Style::current().k;
    let beside = room(ui) - LABEL_W * k - ui.spacing().item_spacing.x;
    let widths: Vec<f32> = pics.iter().map(|p| p.x * k).collect();
    if narrow(&widths, beside) {
        ui.vertical(|ui| {
            let w = room(ui);
            let (rect, _) = ui.allocate_exact_size(vec2(w, 20.0 * k), Sense::hover());
            let s = Style::current();
            with_brush(ui.painter(), |b| {
                let name = Text::key(key, Role::Label, s.t.text_dim)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::End));
                let _ = text::paint(b, rect, &name, s.tk());
            });
            body(ui, true)
        })
        .inner
    } else {
        ui.horizontal(|ui| {
            w::row_label(ui, key, LABEL_W, 24.0);
            body(ui, false)
        })
        .inner
    }
}

/// Lay a row's tiles (`pics`, their pictures at 100 %) in the column it is given: `one` to a
/// line (a narrow page), or on as many lines as the page's width needs, in a sideways scroll when one tile is wider than all the
/// room there is. `each` allocates nothing: it answers and paints the tile laid at `rect`.
/// Returns the room the page shows from the column's left (what the line under the tiles
/// wraps at).
fn laid(
    ui: &mut Ui,
    key: &'static str,
    pics: &[Vec2],
    one: bool,
    each: &mut dyn FnMut(&mut Ui, usize, Rect, egui::Response),
) -> f32 {
    let k = Style::current().k;
    // As wide as the page shows from here (a vertical in a row has no right edge).
    let page = page_of(ui);
    let room = room(ui);
    let widths: Vec<f32> = pics.iter().map(|p| p.x * k).collect();
    let lines = if one {
        (0..widths.len()).map(|i| i..i + 1).collect() // r48:drum
    } else {
        rows(&widths, GAP * k, room)
    };
    let scrolls = widths.iter().any(|w| *w > room);
    let mut lay = |ui: &mut Ui| {
        for line in lines.iter().cloned() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP * k;
                for i in line {
                    let size = vec2(pics[i].x, pics[i].y + NAME_H) * k;
                    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
                    PLACED.with(|p| {
                        if let Some(v) = p.borrow_mut().as_mut() {
                            v.push(Placed {
                                key,
                                index: i,
                                rect,
                                page,
                                clip: ui.clip_rect(),
                                scrolls,
                            });
                        }
                    });
                    each(ui, i, rect, resp);
                }
            });
        }
    };
    if scrolls {
        egui::ScrollArea::horizontal()
            .id_salt(("look-tiles", key))
            .max_width(room)
            .auto_shrink([false, true])
            .show(ui, |ui| lay(ui));
    } else {
        lay(ui);
    }
    room.max(120.0 * k)
}

/// One tile: the picture in a well of the panel's ground, its name under it.
#[allow(clippy::too_many_arguments)]
fn tile(
    painter: &egui::Painter,
    rect: Rect,
    size: Vec2,
    s: &Style,
    st: State,
    paint: Paint<'_>,
    name: &str,
    default: bool,
) {
    let k = s.k;
    let t = &s.t;
    let pic = Rect::from_min_size(rect.min, size * k);
    let ground = if st.hovered {
        crate::kit::color::mix(t.panel, t.text, 0.04)
    } else {
        t.panel
    };
    with_brush(painter, |b| {
        b.rrect(b.snap_rect(pic), 4.0 * k, Fill::Solid(ground))
    });
    // The element, clipped to its tile.
    let inner = pic.shrink(3.0 * k);
    let clipped = painter.with_clip_rect(inner.intersect(painter.clip_rect()));
    paint(&clipped, inner, s);
    with_brush(painter, |b| frame(b, rect, pic, s, st, name, default));
}

/// The tile's outline and its name.
fn frame(b: &mut Brush, rect: Rect, pic: Rect, s: &Style, st: State, name: &str, default: bool) {
    let k = s.k;
    let t = &s.t;
    let (edge, w) = if st.lit {
        (t.highlight, 2.0 * k)
    } else if st.hovered {
        (t.text_dim, b.px())
    } else {
        (t.edge, b.px())
    };
    b.rrect_stroke(b.snap_rect(pic).shrink(w * 0.5), 4.0 * k, w, edge);
    if st.focused {
        crate::kit::focus_ring(b, pic, 4.0 * k, s);
    }
    if default {
        // The choice a new install starts with, in the picture's corner.
        let words = crate::i18n::t("looks.default");
        let tag = Rect::from_min_size(
            pic.min + vec2(5.0 * k, 5.0 * k),
            vec2(
                text::measure(b.ctx(), &Text::new(&words, Role::Micro, t.text), s.tk()).x
                    + 10.0 * k,
                14.0 * k,
            ),
        );
        b.rrect(
            tag,
            7.0 * k,
            Fill::Solid(crate::kit::color::with_alpha(t.highlight, 0.85)),
        );
        let _ = text::paint(
            b,
            tag,
            &Text::new(&words, Role::Micro, crate::kit::color::on_fill(t.highlight))
                .align(Align2::CENTER_CENTER),
            s.tk(),
        );
    }
    let label = Rect::from_min_max(pos2(rect.left(), pic.bottom()), rect.max);
    let ink = if st.lit { t.text } else { t.text_dim };
    let _ = text::paint(
        b,
        label,
        &Text::new(name, Role::Label, ink)
            .align(Align2::CENTER_CENTER)
            .policy(Policy::Elide(Elide::End)),
        s.tk(),
    );
}

/// A row without pictures (a choice with nothing small to show): its name, a segmented
/// choice and what it changes (`<key>.what`).
pub fn plain_row(
    ui: &mut Ui,
    key: &'static str,
    now: usize,
    keys: &[&'static str],
) -> Option<usize> {
    let mut sel = now;
    let mut changed = false;
    ui.horizontal(|ui| {
        w::row_label(ui, key, LABEL_W, 24.0);
        let labels: Vec<Src<'_>> = keys.iter().map(|k| Src::Key(k)).collect();
        changed = segmented_fit(ui, &mut sel, &labels, &t(key), 440.0).changed();
    });
    changed.then_some(sel)
}

/// The painter and picture size of a look row by its name's key, for the rows that pick by
/// index (Settings ▸ Appearance ▸ *Layout and controls*, `owner_look`): the choice's index
/// drawn. `None` for a row with nothing small to show.
#[allow(clippy::type_complexity)]
pub fn painter_for(key: &str) -> Option<(fn(&egui::Painter, Rect, &Style, usize), Vec2)> {
    use super::appearance_shows as sh;
    use super::owner_look as ol;
    let f: fn(&egui::Painter, Rect, &Style, usize) = match key {
        "owner_look.maximise" => |p, r, s, i| {
            sh::maximise(
                p,
                r,
                s,
                [ol::MaximiseKeeps::Inspector, ol::MaximiseKeeps::Nothing][i.min(1)],
            )
        },
        "owner_look.topbar" => |p, r, s, i| sh::topbar(p, r, s, i),
        "owner_look.dock" => |p, r, s, i| {
            sh::dock(
                p,
                r,
                s,
                [ol::DockPlace::Edge, ol::DockPlace::AfterStrips][i.min(1)],
            )
        },
        "owner_look.values" => |p, r, s, i| {
            sh::values(
                p,
                r,
                s,
                [ol::ValueStyle::Bars, ol::ValueStyle::Slim][i.min(1)],
            )
        },
        "owner_look.mute" => {
            |p, r, s, i| sh::mute(p, r, s, [ol::MuteOn::Colour, ol::MuteOn::Grey][i.min(1)])
        }
        "owner_look.clips" => |p, r, s, i| sh::clips(p, r, s, ol::ClipColour::ALL[i.min(3)]),
        "owner_look.tags" => |p, r, s, i| sh::tags_at(p, r, s, i),
        "owner_look.clock" => |p, r, s, i| sh::clock(p, r, s, ol::ClockFace::ALL[i.min(2)]),
        _ => return None,
    };
    let size = match key {
        "owner_look.topbar" | "owner_look.dock" => WIDE,
        _ => PIC,
    };
    Some((f, size))
}

/// A look row that picks by index (`owner_look`'s): its tiles where it has a painter, its
/// segmented choice otherwise; what it changes under it (`<key>.what`) either way.
pub fn routed(ui: &mut Ui, key: &'static str, now: usize, keys: &[&'static str]) -> Option<usize> {
    let what: &'static str = what_key(key);
    match painter_for(key) {
        Some((f, size)) => {
            let paints: Vec<Painting> = (0..keys.len())
                .map(|i| {
                    Box::new(move |p: &egui::Painter, r: Rect, s: &Style| f(p, r, s, i)) as Painting
                })
                .collect();
            let choices: Vec<Choice<'_>> = keys
                .iter()
                .zip(&paints)
                .map(|(k, p)| Choice {
                    key: k,
                    paint: p.as_ref(),
                })
                .collect();
            tiles(ui, key, what, now, &choices, size)
        }
        None => plain_row(ui, key, now, keys),
    }
}

/// The key of the line saying what row `key` changes.
pub fn what_key(key: &str) -> &'static str {
    match key {
        "owner_look.maximise" => "owner_look.maximise.what",
        "owner_look.topbar" => "owner_look.topbar.what",
        "owner_look.dock" => "owner_look.dock.what",
        "owner_look.values" => "owner_look.values.what",
        "owner_look.mute" => "owner_look.mute.what",
        "owner_look.clips" => "owner_look.clips.what",
        "owner_look.tags" => "owner_look.tags.what",
        "owner_look.clock" => "owner_look.clock.what",
        _ => "looks.preview",
    }
}

/// The mixer's knobs (ADR 0175 §4, `polish`'s settings; the owner: *"importante mostrar
/// preview al user"*): Calma (round 48's, the default) and the six combinations of a finish
/// (Glow, Crisp) and a line round the light (none, Fine 1, Fine 2) side by side, each a knob
/// turned off centre so its light shows, drawn by the mixer's own `preview_knob` in the theme
/// showing now; the default of this kind of theme marked. Returns the
/// combination clicked when it is not the one in force.
pub fn knob_combos(
    ui: &mut Ui,
    dark: bool,
    now: crate::kit::knob_slate::KnobChoice,
) -> Option<crate::kit::knob_slate::KnobChoice> {
    use crate::kit::knob_slate::{KnobChoice, KnobFinish, LightLine};
    let s = Style::current();
    let k = s.k;
    let default = KnobChoice::default_for(dark);
    // r48:desk — Calma first (the default; it has no line round its light), then the sphere's
    // two finishes with each line.
    let combos: Vec<KnobChoice> = std::iter::once(KnobChoice::CALM)
        .chain([KnobFinish::Glow, KnobFinish::Crisp].iter().flat_map(|f| {
            LightLine::ALL.iter().map(move |l| KnobChoice {
                finish: *f,
                line: *l,
            })
        }))
        .collect();
    let finish_key = |f: KnobFinish| match f {
        KnobFinish::Glow => "owner_look.knob.glow",
        KnobFinish::Crisp => "owner_look.knob.crisp",
        KnobFinish::Calm => "desk.knob.calm", // r48:desk
    };
    let line_key = |l: LightLine| match l {
        LightLine::None => "owner_look.line.none",
        LightLine::Fine1 => "owner_look.line.fine1",
        LightLine::Fine2 => "owner_look.line.fine2",
    };
    let mut out = None;
    let names: Vec<String> = combos
        .iter()
        .map(|c| match c.line {
            LightLine::None => t(finish_key(c.finish)),
            l => format!("{} \u{b7} {}", t(finish_key(c.finish)), t(line_key(l))),
        })
        .collect();
    let pics: Vec<Vec2> = names
        .iter()
        .map(|name| {
            let name_w = text::measure(ui.ctx(), &Text::new(name, Role::Label, s.t.text), s.tk()).x
                / k
                + 12.0;
            vec2(PIC.x.max(name_w), PIC.y)
        })
        .collect();
    labelled(ui, "owner_look.knob", &pics, |ui, one| {
        ui.vertical(|ui| {
            let room = laid(
                ui,
                "owner_look.knob",
                &pics,
                one,
                &mut |ui, i, rect, resp| {
                    let (c, name) = (combos[i], &names[i]);
                    let resp = super::hint::said_with(resp, || {
                        format!("{} \u{2014} {name}", t("owner_look.knob"))
                    });
                    if resp.clicked() && c != now {
                        out = Some(c);
                    }
                    let paint = move |p: &egui::Painter, r: Rect, s: &Style| {
                        with_brush(p, |b| {
                            let pal = super::mixer::look::Pal::of(s);
                            b.rect(r, Fill::Solid(pal.surface));
                            super::mixer::preview_knob(
                                b,
                                // (r48:desk — the default's beside its mark.)
                                r.center() + vec2(if c == default { 24.0 * s.k } else { 0.0 }, 0.0),
                                s,
                                16.0,
                                super::mixer::PREVIEW_PAN,
                                c,
                                State::REST,
                            );
                        })
                    };
                    let st = State::of(&resp, c == now);
                    tile(
                        ui.painter(),
                        rect,
                        pics[i],
                        &s,
                        st,
                        &paint,
                        name,
                        c == default,
                    );
                },
            );
            let note = if dark {
                "owner_look.knob.note_dark"
            } else {
                "owner_look.knob.note_light"
            };
            super::workspace_settings::wrapped(ui, &t(note), Role::Label, s.t.text_dim, room);
            ui.add_space(4.0 * k);
        });
    });
    out
}
