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
/// The choice's name under it.
const NAME_H: f32 = 18.0;
/// Between two tiles.
const GAP: f32 = 8.0;

/// A row of tiles: `key` its name, `what` the line saying what it changes, `now` the
/// chosen index. Returns the index of a tile clicked (or reached by an arrow) when it is
/// not the chosen one.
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
    ui.horizontal(|ui| {
        w::row_label(ui, key, LABEL_W, 24.0);
        ui.vertical(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = GAP * k;
                for (i, c) in choices.iter().enumerate() {
                    // As wide as its name, whole, in the language shown (no choice is cut).
                    let name_w = text::measure(
                        ui.ctx(),
                        &Text::new(&t(c.key), Role::Label, s.t.text),
                        s.tk(),
                    )
                    .x / k
                        + 12.0;
                    let pic = vec2(pic.x.max(name_w), pic.y);
                    let size = vec2(pic.x, pic.y + NAME_H) * k;
                    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
                    let resp = super::hint::said_with(resp, || {
                        format!("{} \u{2014} {}", t(key), t(c.key))
                    });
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
                    tile(ui.painter(), rect, pic, &s, st, c.paint, &t(c.key), false);
                }
            });
            // As wide as the page shows from here (a vertical in a row has no right edge).
            let room = (ui.clip_rect().right() - ui.cursor().left() - 12.0 * k)
                .min(ui.available_width())
                .max(120.0 * k);
            super::workspace_settings::wrapped(ui, &t(what), Role::Label, s.t.text_dim, room);
            ui.add_space(4.0 * k);
        });
    });
    out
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
        changed = crate::kit::widgets::segmented(ui, &mut sel, &labels, &t(key), 440.0).changed();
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
/// preview al user"*): the six combinations of a finish (Glow, Crisp) and a line round the
/// light (none, Fine 1, Fine 2) side by side, each a knob turned off centre so its light
/// shows, drawn by the mixer's own `preview_knob` in the theme showing now; the default of
/// this kind of theme (light: Crisp with Fine 1; dark: Crisp, no line) marked. Returns the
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
    let combos: Vec<KnobChoice> = KnobFinish::ALL
        .iter()
        .flat_map(|f| {
            LightLine::ALL.iter().map(move |l| KnobChoice {
                finish: *f,
                line: *l,
            })
        })
        .collect();
    let finish_key = |f: KnobFinish| match f {
        KnobFinish::Glow => "owner_look.knob.glow",
        KnobFinish::Crisp => "owner_look.knob.crisp",
    };
    let line_key = |l: LightLine| match l {
        LightLine::None => "owner_look.line.none",
        LightLine::Fine1 => "owner_look.line.fine1",
        LightLine::Fine2 => "owner_look.line.fine2",
    };
    let mut out = None;
    ui.horizontal(|ui| {
        w::row_label(ui, "owner_look.knob", LABEL_W, 24.0);
        ui.vertical(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = GAP * k;
                for c in &combos {
                    let name = match c.line {
                        LightLine::None => t(finish_key(c.finish)),
                        l => format!("{} \u{b7} {}", t(finish_key(c.finish)), t(line_key(l))),
                    };
                    let name_w =
                        text::measure(ui.ctx(), &Text::new(&name, Role::Label, s.t.text), s.tk()).x
                            / k
                            + 12.0;
                    let pic = vec2(PIC.x.max(name_w), PIC.y);
                    let (rect, resp) =
                        ui.allocate_exact_size(vec2(pic.x, pic.y + NAME_H) * k, Sense::click());
                    let resp = super::hint::said_with(resp, || {
                        format!("{} \u{2014} {name}", t("owner_look.knob"))
                    });
                    if resp.clicked() && *c != now {
                        out = Some(*c);
                    }
                    let choice = *c;
                    let paint = move |p: &egui::Painter, r: Rect, s: &Style| {
                        with_brush(p, |b| {
                            let pal = super::mixer::look::Pal::of(s);
                            b.rect(r, Fill::Solid(pal.surface));
                            super::mixer::preview_knob(
                                b,
                                r.center(),
                                s,
                                16.0,
                                super::mixer::PREVIEW_PAN,
                                choice,
                                State::REST,
                            );
                        })
                    };
                    let st = State::of(&resp, *c == now);
                    tile(
                        ui.painter(),
                        rect,
                        pic,
                        &s,
                        st,
                        &paint,
                        &name,
                        *c == default,
                    );
                }
            });
            let note = if dark {
                "owner_look.knob.note_dark"
            } else {
                "owner_look.knob.note_light"
            };
            let room = (ui.clip_rect().right() - ui.cursor().left() - 12.0 * k)
                .min(ui.available_width())
                .max(120.0 * k);
            super::workspace_settings::wrapped(ui, &t(note), Role::Label, s.t.text_dim, room);
            ui.add_space(4.0 * k);
        });
    });
    out
}
