//! The console's stepped controls (round 51, seventh batch): the model, and the model's own
//! switches in their bracket — the VCA's ratio, attack and release; the opto's Compress or
//! Limit; the vari-mu's time positions and Compress or Limit. Every position is engraved
//! round its knob and the chosen one is lit.
//!
//! A click on an engraved position chooses it; a click on a knob steps it to the next (round
//! again after the last) and a drag turns it a position at a time; a click on the bat throws
//! it. Each click or drag is one undo step, and each control's menu offers automation and
//! MIDI learn (the kit's `stepped_offer`).

use super::super::board::Map;
use super::super::host::FxHost;
use super::super::{controls, frame};
use super::art;
use super::console_parts::{
    engraved, put, shadow, skirted, step_angle, step_word, text_w, vwell, Ink,
};
use super::face::Switch;
use crate::kit::board as part;
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Style};
use cantus_core::EffectSpec;
use egui::{pos2, vec2, Align2, Rect, Sense, Vec2};

/// Every stepped knob's radius (board).
const R: f32 = 34.0;
/// A bat's size, how far over the deck's line it stands (so its lower word clears its
/// name) and how far its words stand from it (board).
#[derive(Copy, Clone, Debug)]
struct Bat {
    size: f32,
    throw: f32,
    word: f32,
}

/// The bat among other controls, and the opto's, which has the deck's middle to itself.
const BAT: Bat = Bat {
    size: 25.0,
    throw: -8.0,
    word: 42.0,
};
const BAT_ALONE: Bat = Bat {
    size: 31.0,
    throw: -12.0,
    word: 50.0,
};
/// The size of an engraved position's word.
const WORD: f32 = 11.0;
/// Points of drag to a position.
const NOTCH: f32 = 22.0;

/// A stepped control on the board.
#[derive(Copy, Clone, Debug)]
pub struct Step {
    key: &'static str,
    name: &'static str,
    tip: &'static str,
    /// Its centre across the deck.
    cx: f32,
    /// Its positions' engraved words, and the words of its well.
    words: &'static [&'static str],
    values: &'static [&'static str],
    /// The degrees its positions spread over; 0 is a bat (down, up).
    spread: f32,
    /// The bat, when it is one.
    lever: Bat,
    /// Its well's text in one piece (no unit set apart).
    whole: bool,
}

const MODEL: Step = Step {
    key: "model",
    name: "fx.vinculum.model",
    tip: "vinculum.tip.model",
    cx: 140.0,
    words: &[
        "fx.vinculum.model.0",
        "fx.vinculum.model.1",
        "fx.vinculum.model.2",
    ],
    values: &[
        "fx.vinculum.model.0",
        "fx.vinculum.model.1",
        "fx.vinculum.model.2",
    ],
    spread: 120.0,
    lever: BAT,
    whole: true,
};

const RATIO: Step = Step {
    key: "ratio",
    name: "fx.vinculum.ratio",
    tip: "vinculum.tip.ratio",
    cx: 576.0,
    words: &[
        "fx.vinculum.ratio.0",
        "fx.vinculum.ratio.1",
        "fx.vinculum.ratio.2",
    ],
    values: &[
        "fx.vinculum.ratio.0",
        "fx.vinculum.ratio.1",
        "fx.vinculum.ratio.2",
    ],
    spread: 120.0,
    lever: BAT,
    whole: true,
};

const ATTACK: Step = Step {
    key: "att",
    name: "fx.vinculum.att",
    tip: "vinculum.tip.att",
    cx: 776.0,
    words: &[
        "vinculum.pos.att.0",
        "vinculum.pos.att.1",
        "vinculum.pos.att.2",
        "vinculum.pos.att.3",
        "vinculum.pos.att.4",
        "vinculum.pos.att.5",
    ],
    values: &[
        "fx.vinculum.att.0",
        "fx.vinculum.att.1",
        "fx.vinculum.att.2",
        "fx.vinculum.att.3",
        "fx.vinculum.att.4",
        "fx.vinculum.att.5",
    ],
    spread: 250.0,
    lever: BAT,
    whole: false,
};

const RELEASE: Step = Step {
    key: "rel",
    name: "fx.vinculum.rel",
    tip: "vinculum.tip.rel",
    cx: 976.0,
    words: &[
        "vinculum.pos.rel.0",
        "vinculum.pos.rel.1",
        "vinculum.pos.rel.2",
        "vinculum.pos.rel.3",
        "fx.vinculum.rel.4",
    ],
    values: &[
        "fx.vinculum.rel.0",
        "fx.vinculum.rel.1",
        "fx.vinculum.rel.2",
        "fx.vinculum.rel.3",
        "fx.vinculum.rel.4",
    ],
    spread: 250.0,
    lever: BAT,
    whole: false,
};

const TIME: Step = Step {
    key: "time",
    name: "fx.vinculum.time",
    tip: "vinculum.tip.time",
    cx: 614.0,
    words: &[
        "vinculum.pos.time.0",
        "vinculum.pos.time.1",
        "vinculum.pos.time.2",
        "vinculum.pos.time.3",
        "vinculum.pos.time.4",
        "vinculum.pos.time.5",
    ],
    values: &[
        "face.vinculum.time.0",
        "face.vinculum.time.1",
        "face.vinculum.time.2",
        "face.vinculum.time.3",
        "face.vinculum.time.4",
        "face.vinculum.time.5",
    ],
    spread: 250.0,
    lever: BAT,
    whole: true,
};

const fn character(cx: f32, lever: Bat) -> Step {
    Step {
        key: "char",
        name: "fx.vinculum.char",
        tip: "vinculum.tip.char",
        cx,
        words: &["fx.vinculum.char.0", "fx.vinculum.char.1"],
        values: &["fx.vinculum.char.0", "fx.vinculum.char.1"],
        spread: 0.0,
        lever,
        whole: true,
    }
}

/// Each model's stepped controls, left to right.
pub const OF: [&[Step]; 3] = [
    &[MODEL, RATIO, ATTACK, RELEASE],
    &[MODEL, character(766.0, BAT_ALONE)],
    &[MODEL, TIME, character(806.0, BAT)],
];

impl Step {
    fn n(&self) -> usize {
        self.words.len()
    }

    fn bat(&self) -> bool {
        self.spread == 0.0
    }

    fn at(&self, spec: &EffectSpec) -> usize {
        (spec.get(self.key).round().max(0.0) as usize).min(self.n() - 1)
    }

    /// Where position `j`'s word is centred on the board (its middle), and its half width.
    fn word(
        &self,
        ctx: &egui::Context,
        s: &Style,
        m: &Map,
        i: &Ink,
        cy: f32,
        j: usize,
    ) -> (f32, f32, f32) {
        let w = engraved(WORD, i.p.legend, 0.04);
        let half = text_w(ctx, s, m, &w, Src::Key(self.words[j])) * 0.5;
        if self.bat() {
            // Up is Limit, down is Compress, over and under the bat's throw.
            let dy = if j == 1 { -1.0 } else { 1.0 } * self.lever.word;
            return (self.cx, cy + self.lever.throw + dy, half);
        }
        let a = step_angle(j, self.n(), self.spread);
        let (x, y) = step_word((self.cx, cy), R, a, half);
        (x, y, half)
    }
}

/// The control under the pointer, its gestures, then its face at deck height `cy` (board).
/// Its hits as [`Switch`]es (the pointer tests find them there).
pub fn step(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    i: &Ink,
    cy: f32,
    st: &Step,
) -> Switch {
    let ctx = ui.ctx().clone();
    let (k, n) = (m.k, st.n());
    let c = m.p(st.cx, cy);
    let knob = if st.bat() {
        let (at, size) = (st.lever.throw, st.lever.size);
        Rect::from_center_size(c + vec2(0.0, at * k), vec2(size * 1.4, size * 2.6) * k)
    } else {
        Rect::from_center_size(c, Vec2::splat(2.0 * R * k))
    };
    let mut positions = [Rect::NOTHING; 6];
    for (j, r) in positions.iter_mut().enumerate().take(n) {
        let (x, y, half) = st.word(&ctx, s, m, i, cy, j);
        *r = m.r(x - half - 2.0, y - 7.0, 2.0 * half + 4.0, 14.0);
    }
    // The gestures.
    let name = frame::tr(st.name);
    let id = ui.id().with(("vinculum-console", st.key));
    let resp = ui.interact(knob, id, Sense::click_and_drag());
    let now = st.at(host.spec());
    let word = frame::tr(st.values[now]);
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{name}: {word}"))
    });
    let learnt = controls::stepped_offer(ui, s, host, st.key, name, &resp);
    let mut hover = resp.hovered() || resp.dragged();
    if resp.clicked() && !learnt {
        host.set(st.key, ((now + 1) % n) as f32, None);
    }
    let turn = id.with("turn");
    if resp.drag_started() {
        ui.data_mut(|d| d.insert_temp(turn, 0.0f32));
    }
    if resp.dragged() && !learnt {
        let d = resp.drag_delta();
        let mut far = ui.data(|q| q.get_temp::<f32>(turn)).unwrap_or(0.0) + d.x - d.y;
        let steps = (far / NOTCH).trunc();
        if steps != 0.0 {
            far -= steps * NOTCH;
            let to = (now as f32 + steps).clamp(0.0, (n - 1) as f32);
            if to != now as f32 {
                host.set(st.key, to, Some(st.key));
            }
        }
        ui.data_mut(|q| q.insert_temp(turn, far));
    }
    if resp.drag_stopped() {
        host.end_gesture();
    }
    let mut over = None;
    for (j, r) in positions.iter().enumerate().take(n) {
        let resp = ui.interact(r.expand(2.0 * k), id.with(j), Sense::click());
        let learnt = controls::stepped_offer(ui, s, host, st.key, name, &resp);
        if resp.clicked() && !learnt && j != now {
            host.set(st.key, j as f32, None);
        }
        if resp.hovered() {
            over = Some(j);
            hover = true;
        }
    }
    if hover {
        hint::set_text(ui.ctx(), name, frame::tr(st.tip), Caps::NONE);
    }
    // What the gesture did is drawn this frame.
    let now = st.at(host.spec());
    let hot = resp.hovered() || resp.dragged();
    with_brush(ui.painter(), |b| face(b, s, m, i, cy, st, now, hot, over));
    Switch {
        key: st.key,
        knob,
        positions,
        n,
    }
}

#[allow(clippy::too_many_arguments)]
fn face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    i: &Ink,
    cy: f32,
    st: &Step,
    now: usize,
    hot: bool,
    over: Option<usize>,
) {
    let (k, p, ctx) = (m.k, &i.p, b.ctx().clone());
    let c = m.p(st.cx, cy);
    for (j, key) in st.words.iter().enumerate() {
        let lit = j == now;
        let ink = if lit || over == Some(j) {
            p.legend
        } else {
            p.leg_dim
        };
        if !st.bat() {
            let a = step_angle(j, st.n(), st.spread);
            b.segment(
                part::at(c, (R + 5.0) * k, a),
                part::at(c, (R + 10.0) * k, a),
                if lit { 1.4 } else { 1.0 } * k,
                ink,
                false,
            );
        }
        let (x, y, _) = st.word(&ctx, s, m, i, cy, j);
        let mut words = engraved(WORD, ink, 0.04);
        if !lit {
            words.face = Some((crate::kit::skin::Weight::Medium, true));
        }
        put(
            b,
            s,
            m,
            &words,
            (x, y + WORD * 0.36),
            Align2::CENTER_CENTER,
            Src::Key(key),
        );
        if lit && st.bat() {
            // The bat's chosen word underlined: its lever says it too.
            let half = text_w(&ctx, s, m, &words, Src::Key(key)) * 0.5;
            let (x0, x1) = (m.p(x - half, 0.0).x, m.p(x + half, 0.0).x);
            b.hline(x0, x1, m.p(0.0, y + 7.5).y, k, with_alpha(p.legend, 0.8));
        }
    }
    if st.bat() {
        let at = c + vec2(0.0, st.lever.throw * k);
        art::toggle(b, s, at, st.lever.size * k, now == 1, hot);
    } else {
        shadow(b, m, i, c, R);
        skirted(b, m, i, c, R, step_angle(now, st.n(), st.spread), hot);
    }
    let foot = cy + R + 32.0;
    let words = engraved(12.0, p.legend, 0.10);
    put(
        b,
        s,
        m,
        &words,
        (st.cx, foot),
        Align2::CENTER_CENTER,
        Src::Key(st.name),
    );
    let value = Src::Str(frame::tr(st.values[now]));
    vwell(b, s, m, i, (st.cx, foot + 8.0), 70.0, value, st.whole);
}

/// The bracket over the model's own controls, from `x0` to `x1` at height `y` (board), its
/// words `key` in its middle.
pub fn bracket(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    i: &Ink,
    (x0, x1): (f32, f32),
    y: f32,
    key: &str,
) {
    let k = m.k;
    let line = with_alpha(i.p.f_edge, 0.7);
    let words = engraved(11.0, i.p.leg_dim, 0.08);
    let half = text_w(&b.ctx().clone(), s, m, &words, Src::Key(key)) * 0.5;
    let mid = (x0 + x1) * 0.5;
    let at = |x: f32, y: f32| pos2(m.p(x, 0.0).x, m.p(0.0, y).y);
    b.polyline(
        &[at(x0, y + 6.0), at(x0, y), at(mid - half - 8.0, y)],
        k,
        line,
    );
    b.polyline(
        &[at(mid + half + 8.0, y), at(x1, y), at(x1, y + 6.0)],
        k,
        line,
    );
    put(
        b,
        s,
        m,
        &words,
        (mid, y + 4.0),
        Align2::CENTER_CENTER,
        Src::Key(key),
    );
}
