//! Chorda as **the music desk** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces7/chorda-A.png`, «Atril», and its Paper and Night boards): the piano
//! in its room where it was and as it was — the scene's own renderer, its menus over it —
//! in a lacquered frame with a gold hairline, and everything round it made the piano's own.
//! At the left the source list as calm rows ([`source`]); at the right the piano as drawings
//! that are its controls ([`piano`]): the lid at its angle, where you listen along the
//! stage, the microphones as the mixer's faders, the pedals and the dampers' law; under the
//! picture the keys with their red felt and one lacquered fallboard — Hammer, Resonance,
//! Output, Hardness the hero.
//!
//! Every control is the Play view's of today (the same keys, the same commands); *Classic*
//! in the ⋯ menu keeps the view of cards (`unit_views`: `{"chorda": "classic"}`). Mixer,
//! Edit, Voicing and Matrix are as they were.

#[path = "chorda_desk_parts.rs"]
mod parts;
#[path = "chorda_desk_piano.rs"]
mod piano;
#[path = "chorda_desk_source.rs"]
mod source;

use super::{designing, model2, now_of, view as scene};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::{ChordaInk, ChordaPal, CHORDA_ROOMS};
use crate::kit::{with_brush, Fill, Style};
use crate::views::fx::board::Map;
use crate::views::fx::unit_view;
use cantus_core::{NativeSpec, TrackId};
use egui::{pos2, vec2, Align2, Rect, Sense};
use parts::{heading, id, lacquer, put, sans, Cx, KnobAt, TITLE_Y};

/// Chorda in the settings' unit views.
pub const UNIT: &str = "chorda";
/// The view id of the music desk.
pub const NEW: &str = "desk";
/// The window the board was drawn on (its header the instrument shell's 28 points).
pub const WINDOW: (f32, f32) = (1119.0, 680.0);

/// Whether the Play view shows the music desk (not *Classic*, and units wear their faces).
pub fn on() -> bool {
    !unit_view::face::classic(UNIT)
}

/// Where the face drew its parts last frame (tests point at them).
#[derive(Clone, Debug)]
pub struct Hits {
    /// The piano's picture and the keyboard.
    pub picture: Rect,
    pub keyboard: Rect,
    /// Each control drawn: its name (a parameter's key, a row's or a key's word) and rect.
    pub controls: Vec<(String, Rect)>,
    /// What the face reads (a key and its text).
    pub values: Vec<(String, String)>,
    /// The keys lit on the keyboard.
    pub lit: Vec<u8>,
}

impl Default for Hits {
    fn default() -> Self {
        Hits {
            picture: Rect::NOTHING,
            keyboard: Rect::NOTHING,
            controls: Vec::new(),
            values: Vec::new(),
            lit: Vec::new(),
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

/// The song a list of microphones was read from: the track and the project's revision.
type Stamp = (u64, u64);

/// What the face keeps between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    /// The source list's filter (0 all, 1 recorded, 2 modelled) and how far it is
    /// scrolled, board points.
    pub filter: u8,
    pub scroll: f32,
    /// The microphones of what plays (each one's level key and its name).
    outs: Option<(Stamp, Vec<(String, String)>)>,
}

/// The palette for the theme as installed.
fn pal() -> ChordaInk {
    ChordaPal::pick(&CHORDA_ROOMS, &crate::kit::tokens::current())
}

/// The scene's picture on the board, and its card.
const PICTURE: (f32, f32, f32, f32) = (261.0, 62.0, 597.0, 397.0);
const CARD: (f32, f32, f32, f32) = (256.0, 36.0, 607.0, 430.0);

/// The music desk in the editor's body `area`: the board whole, the keyboard included.
pub fn view(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    area: Rect,
) {
    super::layout::moved_once(app);
    let p = pal();
    let m = Map::instrument(area, WINDOW.0, WINDOW.1);
    let c = Cx {
        s,
        m: &m,
        p: &p,
        track,
        spec,
        read: (track.0, app.bus.revision()),
    };
    let mut face = std::mem::take(&mut app.inst.chorda.desk);
    face.hits = Hits::default();
    app.inst.chorda.area = Some(m.board());
    app.inst.chorda.view = Some(ui.clip_rect());
    with_brush(ui.painter(), |b| {
        b.rect(area, Fill::V(p.case_hi, p.case));
    });
    let now = now_of(&app.inst_telemetry());
    source::column(app, ui, &c, &mut face);
    framed(app, ui, &c, &mut face.hits);
    keyboard(app, ui, &c, &mut face.hits, now.playing.then_some(now.key));
    fallboard(app, ui, &c, &mut face.hits);
    piano::panel(app, ui, &c, &mut face, &now);
    app.inst.chorda.desk = face;
}

/// The piano in its room, in a lacquered frame with a gold hairline round the picture. The
/// picture, its menus and its lid are the scene's own card, drawn at the board's place and
/// size ([`scene::scene_card_in_a_row`]): only its picture shows, the frame and the title
/// are the desk's. The piano is framed for the board's picture: the scene's insets are
/// points of it, scaled with it, so it takes the same share of the picture at every scale.
fn framed(app: &mut CantusApp, ui: &mut egui::Ui, c: &Cx<'_>, hits: &mut Hits) {
    let (m, p) = (c.m, c.p);
    let k = m.k;
    let (cx, cy, cw, _) = CARD;
    let (x, y, w, h) = PICTURE;
    let picture = m.r(x, y, w, h);
    with_brush(ui.painter(), |b| {
        lacquer(b, c, CARD);
        let title = t("chorda.scene");
        heading(b, c, (cx + 14.0, cy + TITLE_Y, cw - 28.0), 12.5, &title, "");
        // The frame is one black edge, 2.5 wide, its corners round the picture's and the gold
        // line at its rim: nothing of it stands outside the line on a light plate.
        b.rrect(picture.expand(2.5 * k), 8.5 * k, Fill::Solid(p.black));
    });
    let busy = designing(app, c.track, c.spec);
    // The card's own measures (`kit::band::rects`): its title over the picture, its foot
    // under it.
    let s = c.s.scaled(m.tk);
    let whole = Rect::from_min_max(
        pos2(picture.left(), picture.top() - s.s(25.0)),
        pos2(picture.right(), picture.bottom() + s.s(6.0)),
    );
    let clip = ui.clip_rect();
    let layer = ui.layer_id();
    let first = ui.ctx().graphics_mut(|g| g.entry(layer).next_idx());
    ui.set_clip_rect(picture.intersect(clip));
    let mut frame = crate::scene::compose::PIANO_FRAME;
    frame.inset = frame.inset.map(|v| v * k);
    crate::scene::framed(frame, || {
        scene::scene_card_in_a_row(app, ui, c.track, c.spec, whole, &s, busy.as_deref());
    });
    ui.set_clip_rect(clip);
    // The card's title falls outside the clip: its words go, so nothing (a screen reader's
    // probe, a test) reads the title twice.
    ui.ctx().graphics_mut(|g| {
        let list = g.entry(layer);
        for i in first.0..list.next_idx().0 {
            list.mutate_shape(egui::layers::ShapeIdx(i), |q| {
                let out = match &q.shape {
                    egui::Shape::Text(t) => !t.visual_bounding_rect().intersects(picture),
                    _ => false,
                };
                if out {
                    q.shape = egui::Shape::Noop;
                }
            });
        }
    });
    with_brush(ui.painter(), |b| {
        // The picture's rounded corners stand on the frame's black.
        let rim = picture.expand(1.25 * k);
        b.rrect_stroke(rim, 7.25 * k, 2.5 * k, p.black);
        let line = picture.expand(2.0 * k);
        b.rrect_stroke(line, 8.0 * k, k, with_alpha(p.gold, 0.55));
    });
    hits.picture = picture;
}

/// The docked keyboard as the piano's: the lacquer's cheeks, the red key-slip felt, the
/// keys — held, or the newest note the engine plays, lit in the frame's gold; click to play
/// (lower on a key is louder), drag across to play a run.
fn keyboard(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    sounding: Option<u8>,
) {
    use crate::views::inst::{key_at, KEYBOARD_RANGE};
    let (m, p, track) = (c.m, c.p, c.track);
    let k = m.k;
    let (lo, hi) = KEYBOARD_RANGE;
    let (x0, y, w, h) = (256.0, 472.0, 607.0, 42.0);
    let slip = m.r(x0, y, w, h);
    let keys = m.r(x0 + 4.0, y + 5.0, w - 8.0, h - 7.0);
    let mut lit = app.inst.held.clone();
    if let Some(n) = sounding.filter(|n| !lit.contains(n)) {
        lit.push(n);
    }
    let black = |n: u8| matches!(n % 12, 1 | 3 | 6 | 8 | 10);
    let whites: Vec<u8> = (lo..=hi).filter(|n| !black(*n)).collect();
    let wk = keys.width() / whites.len() as f32;
    with_brush(ui.painter(), |b| {
        let ground = if p.light {
            mix(p.tab, p.edge, 0.2)
        } else {
            mix(p.laq, p.black, 0.35)
        };
        b.rrect(slip, 5.0 * k, Fill::Solid(ground));
        b.rrect(m.r(x0 + 4.0, y + 2.0, w - 8.0, 3.0), k, Fill::Solid(p.felt));
        for (i, n) in whites.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(keys.left() + i as f32 * wk + 0.5 * k, keys.top()),
                vec2(wk - k, keys.height()),
            );
            let fill = if lit.contains(n) {
                Fill::V(mix(p.gold, p.white, 0.4), p.gold)
            } else {
                Fill::V(p.key_w, mix(p.key_w, p.black, 0.08))
            };
            b.rrect(r, 2.0 * k, fill);
        }
        for (i, n) in whites.iter().enumerate().skip(1) {
            let sharp = whites[i - 1] + 1;
            if sharp == *n {
                continue;
            }
            let r = Rect::from_min_size(
                pos2(keys.left() + (i as f32 - 0.3) * wk, keys.top()),
                vec2(wk * 0.6, keys.height() * 0.6),
            );
            let fill = if lit.contains(&sharp) {
                Fill::Solid(p.gold)
            } else {
                Fill::V(mix(p.key_b, p.white, 0.2), p.key_b)
            };
            b.rrect(r, 1.5 * k, fill);
        }
    });
    hits.keyboard = keys;
    hits.lit = lit;
    crate::views::device_chrome::publish(
        ui.ctx(),
        crate::views::device_chrome::Spot::InstKeys(track),
        keys,
    );
    let resp = ui.interact(keys, id(track, "keys"), Sense::click_and_drag());
    let resp = crate::views::hint::said_with(resp, || t("ux.hint.keyboard"));
    let pointer = resp.interact_pointer_pos();
    let down = resp.is_pointer_button_down_on();
    let under = pointer.and_then(|q| key_at(keys, q));
    let playing = app.inst.held.first().copied();
    if down && under != playing {
        if let Some(n) = playing {
            app.engine.note_off(track, n);
            app.inst.held.clear();
        }
        if let (Some(n), Some(q)) = (under, pointer) {
            let deep = ((q.y - keys.top()) / keys.height()).clamp(0.0, 1.0);
            let velocity = (40.0 + 87.0 * deep).round() as u8;
            app.engine.note_on(track, n, velocity);
            app.inst.held.push(n);
        }
    } else if !down {
        for n in std::mem::take(&mut app.inst.held) {
            app.engine.note_off(track, n);
        }
    }
}

/// Hammer · Resonance · Output on one lacquered fallboard, gold rules between; Hardness the
/// hero. The first model keeps its width at the output: its knobs stand a little closer.
/// Every group has the same margins between its wells and the rules or the board's ends.
fn fallboard(app: &mut CantusApp, ui: &mut egui::Ui, c: &Cx<'_>, hits: &mut Hits) {
    let (m, p) = (c.m, c.p);
    let (x, y, w, h) = (256.0, 520.0, 607.0, 127.0);
    /// Each knob: its key, its centre on the board, its radius, its well's width, the room
    /// its name has.
    type Row = &'static [(&'static str, f32, f32, Option<f32>, f32)];
    const TWO: Row = &[
        ("hardness", 44.0, 20.0, None, 60.0),
        ("dynamics", 110.5, 15.0, None, 60.0),
        ("vel.curve", 183.0, 15.0, Some(56.0), 72.0),
        ("sympathy", 277.0, 15.0, None, 60.0),
        ("body", 343.0, 15.0, None, 68.0),
        ("decay", 409.0, 15.0, None, 60.0),
        ("tilt", 497.0, 15.0, Some(60.0), 60.0),
        ("gain", 563.0, 15.0, Some(60.0), 60.0),
    ];
    const ONE: Row = &[
        ("hardness", 40.0, 20.0, Some(56.0), 56.0),
        ("dynamics", 103.0, 15.0, Some(50.0), 56.0),
        ("vel.curve", 163.0, 15.0, Some(50.0), 56.0),
        ("sympathy", 237.0, 15.0, Some(50.0), 56.0),
        ("body", 297.0, 15.0, Some(50.0), 56.0),
        ("decay", 357.0, 15.0, Some(50.0), 56.0),
        ("tilt", 435.0, 15.0, Some(58.0), 56.0),
        ("width", 501.0, 15.0, Some(54.0), 56.0),
        ("gain", 566.0, 15.0, Some(58.0), 56.0),
    ];
    let (row, rules) = if model2(c.spec) {
        (TWO, [233.0, 453.0])
    } else {
        (ONE, [200.0, 394.0])
    };
    with_brush(ui.painter(), |b| {
        lacquer(b, c, (x, y, w, h));
        let mut gold = sans(12.5, p.gold_t, true);
        gold.spacing = 12.5 * 0.03;
        let starts = [0.0, rules[0], rules[1]];
        let names = ["chorda.hammer", "chorda.resonance", "chorda.output"];
        for (sx, name) in starts.into_iter().zip(names) {
            let at = (x + sx + 14.0, y + 18.0);
            put(b, c, gold, at, Align2::LEFT_CENTER, &t(name));
            if sx > 0.0 {
                let (a, z) = (m.p(x + sx, y + 10.0), m.p(x + sx, y + h - 10.0));
                b.segment(a, z, 0.9 * m.k, with_alpha(p.gold, 0.55), false);
            }
        }
    });
    // One line of centres, one of names and one of wells, whatever the knob's size.
    for &(key, cx, r, well, room) in row {
        let at = (x + cx, y + 71.0);
        parts::knob(app, ui, c, hits, key, at, KnobAt { r, well, room });
    }
}
