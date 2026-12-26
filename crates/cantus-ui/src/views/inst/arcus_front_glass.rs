//! The two glasses of Arcus's face (a child of `views::inst::arcus::front`): the bow on
//! **Schelleng's diagram** and the note's **first second** of vibrato.
//!
//! What the diagram says, and from what:
//! - the wedge where the string speaks is the voice's own `limits` (cantus-dsp), called at
//!   every distance for the string that plays, at the bow speed whose limits are the ones
//!   the voice reports (`tel::FMIN`, `FMAX` at `tel::BETA`): it passes through them exactly;
//! - the rosin dot is the bow: `tel::BETA` and `tel::FORCE` of the newest note; with none
//!   sounding, what the settings give the next one ([`super::draw::now`], the read-out's own);
//! - **tremolo** is bowed: the dot is its strokes' while they sound — light, under the wedge
//!   by the voice's design, off the string at each turn. At rest only the contact is drawn:
//!   the strokes' force is the voice's own business until it plays;
//! - **pizzicato** leaves the bow off the string: there is no force and no wedge. The glass
//!   shows the string as the finger draws it aside, at `pizz.pos` of its length — and a note
//!   plucked by its own mark while the setting is Arco has no dot (its bow presses nothing).
//!
//! A drag moves what is drawn: the contact and the force (the dot goes where the pointer is,
//! as far as `bow.pos` and `bow.force` reach), or the pluck; a double-click puts them back at
//! their defaults, as a knob's.

use super::parts::{id, mono, put, sans, tw, Cx};
use super::vib::Vib;
use super::{draw::Now, Face};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::color::{mix, with_alpha};
use crate::kit::{with_brush, Brush, Fill};
use cantus_core::Command;
use cantus_dsp::arcus::tables::Instrument;
use cantus_dsp::arcus::voice::{bowing, limits};
use cantus_dsp::arcus::{ArcusSettings, Technique};
use egui::{Align2, Pos2, Rect, Sense};

/// A glass of the face: its frame and its dark ground, board rect.
fn glass(b: &mut Brush, c: &Cx<'_>, (x, y, w, h): (f32, f32, f32, f32)) {
    let (m, p, k) = (c.m, c.p, c.m.k);
    b.rrect(m.r(x, y, w, h), 5.0 * k, Fill::Solid(p.gls_edge));
    b.rrect(
        m.r(x + 2.0, y + 2.0, w - 4.0, h - 4.0),
        4.0 * k,
        Fill::V(mix(p.gls, p.white, 0.05), p.gls),
    );
}

/// The distances the diagram covers, as shares of the string.
const BETA: (f32, f32) = (0.02, 0.35);

/// The diagram's axes on the board: the contact across, the force up, both by octaves.
#[derive(Copy, Clone, Debug)]
struct Axes {
    x: (f32, f32),
    /// Its top and its foot.
    y: (f32, f32),
    /// The force at the foot and at the top, N.
    f: (f32, f32),
}

impl Axes {
    /// The forces the model bows each instrument with (`voice::bowing`): every note at every
    /// dynamic, Force, Contact and Bow speed from end to end — the cello's 0.11 … 46 N, the
    /// double bass's 0.29 … 101, the violin's 0.019 … 9.4 (in its cross-tunings too), the
    /// viola's 0.026 … 13.3 — and a little over for the arm's weight. A long note held at pp
    /// eases to 0.4 of its force: still on the axis at any Force, at the foot's edge only
    /// with Contact and Bow speed at their ends too (`docs/round51/faces7.md`, *Arcus: the
    /// force axis*). Marks each half decade.
    fn of(i: Instrument, (x, y, w, h): (f32, f32, f32, f32)) -> (Axes, &'static [f32]) {
        let (f, marks): (_, &[f32]) = match i {
            Instrument::Violin => ((0.017, 10.0), &[0.1, 0.3, 1.0, 3.0]),
            Instrument::Viola => ((0.024, 15.0), &[0.1, 0.3, 1.0, 3.0, 10.0]),
            Instrument::Cello => ((0.1, 50.0), &[0.3, 1.0, 3.0, 10.0, 30.0]),
            Instrument::Bass => ((0.25, 110.0), &[1.0, 3.0, 10.0, 30.0]),
        };
        let a = Axes {
            x: (x + 34.0, x + w - 8.0),
            y: (y + 10.0, y + h - 22.0),
            f,
        };
        (a, marks)
    }

    fn px(&self, beta: f32) -> f32 {
        let u = (beta.max(1e-4) / BETA.0).ln() / (BETA.1 / BETA.0).ln();
        self.x.0 + (self.x.1 - self.x.0) * u
    }

    fn beta(&self, x: f32) -> f32 {
        let u = (x - self.x.0) / (self.x.1 - self.x.0);
        BETA.0 * (BETA.1 / BETA.0).powf(u)
    }

    fn py(&self, n: f32) -> f32 {
        let u = (n.max(1e-5) / self.f.0).ln() / (self.f.1 / self.f.0).ln();
        self.y.1 - (self.y.1 - self.y.0) * u
    }

    fn force(&self, y: f32) -> f32 {
        let u = (self.y.1 - y) / (self.y.1 - self.y.0);
        self.f.0 * (self.f.1 / self.f.0).powf(u)
    }
}

/// The wedge at one distance: the region's lower and upper force, N.
fn wedge(fs: &ArcusSettings, n: &Now) -> impl Fn(f32) -> (f32, f32) {
    let z0 = fs.instrument.spec().strings[n.string.min(3)].z0();
    // The limits grow with the bow's speed in proportion: the speed they were reported at.
    let unit = limits(z0, 1.0, f64::from(n.beta)).1;
    let v = if n.hi > 0.0 && unit > 0.0 {
        f64::from(n.hi) / unit
    } else {
        f64::from(n.speed.abs()).max(0.02)
    };
    move |beta| {
        let (lo, hi) = limits(z0, v, f64::from(beta));
        (lo as f32, hi as f32)
    }
}

/// The settings (`bow.pos`, `bow.force`) that put the shown note's bow at `beta` with
/// `force`, by the voice's own `bowing`, as near as their ranges reach.
fn aimed(fs: &ArcusSettings, n: &Now, beta: f32, force: f32) -> (f32, f32) {
    let spec = fs.instrument.spec();
    let string = &spec.strings[n.string.min(3)];
    // The note's own pitch; at rest the open string's, as `draw::now` works it out.
    let hz = if n.live {
        440.0 * 2f64.powf((f64::from(n.key) - 69.0) / 12.0)
    } else {
        string.open_hz()
    };
    let at = |pos: f32| {
        bowing(
            spec,
            f64::from(n.dynamic),
            f64::from(pos),
            0.0,
            f64::from(fs.bow_speed),
            string.z0(),
            48_000.0 / hz,
        )
    };
    let place = (beta / at(0.0).beta.max(1e-3) as f32).clamp(0.7, 1.4);
    // The knob reads × the distance; the voice takes octaves (`inst::arcus::settings`).
    let pos = (-2.0 * place.log2()).clamp(-1.0, 1.0);
    let press = (force / at(pos).force.max(1e-6) as f32).clamp(0.5, 2.0);
    (place, press)
}

/// The bow's glass: the diagram, or the plucked string.
pub(super) fn bow(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    face: &mut Face,
    r: (f32, f32, f32, f32),
    (fs, n): (&ArcusSettings, &Now),
) {
    with_brush(ui.painter(), |b| glass(b, c, r));
    if fs.technique == Technique::Pizzicato {
        plucked(app, ui, c, face, r, fs);
        return;
    }
    let (a, marks) = Axes::of(fs.instrument, r);
    let plot = Rect::from_min_max(c.m.p(a.x.0, a.y.0), c.m.p(a.x.1, a.y.1));
    let trem = fs.technique == Technique::Tremolo;
    // The bow's point: none while it presses nothing (lifted, or a plucked note), nor at
    // rest in a tremolo.
    let shown = if n.live { n.force > 1e-3 } else { !trem };
    let dot = shown.then(|| {
        let x = a.px(n.beta).clamp(a.x.0, a.x.1);
        (x, a.py(n.force).clamp(a.y.0, a.y.1))
    });
    let resp = ui.interact(plot, id(c.track, "diagram"), Sense::click_and_drag());
    let to = aim(app, ui, c, &resp, dot);
    if resp.double_clicked() {
        let keys: &[&str] = if trem {
            &["bow.pos"]
        } else {
            &["bow.pos", "bow.force"]
        };
        super::bow_home(app, c.track, keys, PAD);
    } else if let Some((x, y)) = to {
        let (beta, force) = (a.beta(x), a.force(y));
        let (place, press) = aimed(fs, n, beta, force);
        // One command for both, so the whole drag is one undo step.
        let set = |key: &str, value: f32| Command::SetInstrumentValue {
            track: c.track,
            key: key.to_string(),
            value,
        };
        let mut commands = vec![set("bow.pos", place)];
        if !trem {
            commands.push(set("bow.force", press));
        }
        let cmd = Command::Batch {
            label_key: "cmd.set_instrument_value".into(),
            commands,
        };
        app.exec_merging(cmd, super::pad_key(c.track, PAD));
    }
    if resp.drag_stopped() {
        app.end_gesture();
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
    }
    let hint = if trem {
        "face.arcus.hint.tremolo"
    } else {
        "face.arcus.hint.diagram"
    };
    crate::views::hint::said_with(resp, || t(hint));
    let contact = (trem && !n.live).then(|| a.px(n.beta).clamp(a.x.0, a.x.1));
    let at = wedge(fs, n);
    let names = names(ui.ctx(), c, &a, &at, (dot, contact), face, n.live);
    // Each name's letters (left, top, right, foot), and its word.
    let boxes: Vec<(Letters, String)> = names
        .iter()
        .map(|(name, (x, y))| {
            let word = t(name);
            let wd = sans(11.0, c.p.gls_ink, *name == "face.arcus.speaks");
            let half = tw(ui.ctx(), c, &wd, &word) * 0.5;
            let (up, down) = ink(c, &word);
            ((x - half, y - up, x + half, y + down), word)
        })
        .collect();
    let grid = grid(&a, marks, &boxes);
    diagram(ui, c, (&a, marks, plot), &grid, &at, dot, contact);
    with_brush(ui.painter(), |b| {
        for (name, at) in &names {
            let strong = *name == "face.arcus.speaks";
            let ink = if strong { c.p.gls_ink } else { c.p.gls_dim };
            let wd = sans(11.0, ink, strong);
            put(b, c, wd, *at, Align2::CENTER_CENTER, &t(name));
        }
    });
    let hits = &mut face.hits;
    for ((name, _), ((l, top, r, foot), word)) in names.iter().zip(boxes) {
        let q = Rect::from_min_max(c.m.p(l, top), c.m.p(r, foot));
        hits.names.push((*name, q));
        hits.read(name, word);
    }
    hits.grid = grid
        .iter()
        .map(|(p, q)| [c.m.p(p.0, p.1), c.m.p(q.0, q.1)])
        .collect();
    hits.plot = plot;
    hits.dot = dot.map(|(x, y)| c.m.p(x, y));
    hits.read("glass.beta", format!("{:.4}", n.beta));
    hits.read("glass.force", format!("{:.4}", n.force));
    let (lo, hi) = at(n.beta);
    hits.read("glass.lo", format!("{lo:.4}"));
    hits.read("glass.hi", format!("{hi:.4}"));
    hits.read("glass.axis", format!("{} {}", a.f.0, a.f.1));
    hits.note("glass", plot);
}

/// The glass's pad, the diagram's or the pluck's: its gesture ([`super::pad_key`]).
const PAD: &str = "glass";

/// Where the pointer puts the glass's point this frame (board), if it does: a click places
/// it, and it goes with a pointer that has moved; the button held in place moves nothing,
/// and a click on the point itself (`dot`) leaves it where it is. A click is a step of its
/// own, left open so the double-click it may begin folds it in: the next click and the next
/// drag close it.
fn aim(
    app: &mut CantusApp,
    ui: &egui::Ui,
    c: &Cx<'_>,
    resp: &egui::Response,
    dot: Option<(f32, f32)>,
) -> Option<(f32, f32)> {
    let click = resp.clicked() && !resp.double_clicked() && !resp.triple_clicked();
    if click || resp.drag_started() {
        app.end_gesture();
    }
    let to = resp.interact_pointer_pos().map(|q| board(c, q))?;
    let on = click && dot.is_some_and(|d| (d.0 - to.0).hypot(d.1 - to.1) <= 9.0);
    ((click && !on) || super::draw::moved(ui, resp)).then_some(to)
}

/// A screen point on the board.
fn board(c: &Cx<'_>, q: Pos2) -> (f32, f32) {
    let o = c.m.p(0.0, 0.0);
    ((q.x - o.x) / c.m.k, (q.y - o.y) / c.m.k)
}

/// The contacts the grid marks.
const BETAS: [f32; 4] = [0.02, 0.05, 0.1, 0.2];

/// A name's letters on the board: left, top, right, foot.
type Letters = (f32, f32, f32, f32);
/// A piece of a line on the board, end to end.
type Piece = ((f32, f32), (f32, f32));

/// The grid's lines, each broken where a region's name stands on it: the ground there, the
/// wedge's too, stays as it is, so no word is laid over a line or on a patch.
fn grid(a: &Axes, marks: &[f32], names: &[(Letters, String)]) -> Vec<Piece> {
    /// From a name's letters to a line's middle: 2 of air and half the line.
    const AIR: f32 = 2.5;
    /// The least piece worth drawing: a shorter one beside a name reads as a stray mark.
    const LEAST: f32 = 3.0;
    let mut out = Vec::with_capacity(16);
    // What is left of a line from `from` to `to` without `cuts`.
    let mut broken =
        |from: f32, to: f32, mut cuts: Vec<(f32, f32)>, at: &dyn Fn(f32) -> (f32, f32)| {
            cuts.sort_by(|p, q| p.0.total_cmp(&q.0));
            let mut start = from;
            for (l, r) in cuts.into_iter().chain([(to, to)]) {
                if l - start >= LEAST {
                    out.push((at(start), at(l)));
                }
                start = start.max(r);
            }
        };
    for beta in BETAS {
        let x = a.px(beta);
        let on = names.iter().map(|(q, _)| q);
        let on = on.filter(|q| q.0 - AIR < x && x < q.2 + AIR);
        let cuts = on.map(|q| (q.1 - AIR, q.3 + AIR)).collect();
        broken(a.y.0, a.y.1, cuts, &|y| (x, y));
    }
    for n in marks {
        let y = a.py(*n);
        let on = names.iter().map(|(q, _)| q);
        let on = on.filter(|q| q.1 - AIR < y && y < q.3 + AIR);
        let cuts = on.map(|q| (q.0 - AIR, q.2 + AIR)).collect();
        broken(a.x.0, a.x.1, cuts, &|x| (x, y));
    }
    out
}

/// The grid and its figures, the wedge, the guides and the dot.
fn diagram(
    ui: &egui::Ui,
    c: &Cx<'_>,
    (a, marks, plot): (&Axes, &[f32], Rect),
    grid: &[Piece],
    at: &dyn Fn(f32) -> (f32, f32),
    dot: Option<(f32, f32)>,
    contact: Option<f32>,
) {
    let (m, p, k) = (c.m, c.p, c.m.k);
    with_brush(ui.painter(), |b| {
        let figure = mono(11.0, p.gls_dim);
        for (from, to) in grid {
            let (from, to) = (m.p(from.0, from.1), m.p(to.0, to.1));
            b.segment(from, to, k, p.gls_grid, false);
        }
        for beta in BETAS {
            let x = a.px(beta);
            let said = format!("{beta}");
            put(
                b,
                c,
                figure,
                (x, a.y.1 + 14.0),
                Align2::CENTER_CENTER,
                &said,
            );
        }
        for n in marks {
            let y = a.py(*n);
            let at = (a.x.0 - 4.0, y + 4.0);
            put(b, c, figure, at, Align2::RIGHT_CENTER, &format!("{n}"));
        }
        let unit = sans(11.0, p.gls_dim, true);
        put(
            b,
            c,
            unit,
            (a.x.1, a.y.1 + 14.0),
            Align2::RIGHT_CENTER,
            "\u{3b2}",
        );
        put(
            b,
            c,
            unit,
            (a.x.0 - 28.0, a.y.0 + 4.0),
            Align2::LEFT_CENTER,
            "N",
        );
    });
    with_brush(&ui.painter_at(plot), |b| {
        const STEPS: usize = 48;
        let curve = |i: usize| {
            let beta = BETA.0 * (BETA.1 / BETA.0).powf(i as f32 / STEPS as f32);
            let (lo, hi) = at(beta);
            let x = a.px(beta);
            (m.p(x, a.py(hi)), m.p(x, a.py(lo)))
        };
        let upper: [Pos2; STEPS + 1] = std::array::from_fn(|i| curve(i).0);
        let lower: [Pos2; STEPS + 1] = std::array::from_fn(|i| curve(i).1);
        b.between(&upper, &lower, with_alpha(p.gl_acc, 0.22));
        b.polyline(&upper, 1.6 * k, p.gl_acc);
        b.polyline(&lower, 1.6 * k, p.gl_acc);
        if let Some(x) = contact {
            let line = [m.p(x, a.y.0), m.p(x, a.y.1)];
            b.dashed(&line, k, p.gl_amb, 2.0 * k, 2.0 * k);
        }
        if let Some((x, y)) = dot {
            let (down, across) = ([m.p(x, y), m.p(x, a.y.1)], [m.p(a.x.0, y), m.p(x, y)]);
            b.dashed(&down, k, p.gl_amb, 2.0 * k, 2.0 * k);
            b.dashed(&across, k, p.gl_amb, 2.0 * k, 2.0 * k);
        }
    });
    if let Some((x, y)) = dot {
        with_brush(ui.painter(), |b| {
            let q = m.p(x, y);
            b.circle(q, 9.0 * k, Fill::Solid(with_alpha(p.gl_amb, 0.25)));
            b.circle(q, 5.0 * k, Fill::Solid(p.gl_amb));
            b.circle_stroke(q, 5.0 * k, 1.2 * k, p.gls);
        });
    }
}

/// How far `word`'s letters reach over and under their line at 11 points, on the board (its
/// lettering steps by eighths, so it is not quite the board's size at every scale): a name
/// is clear of the curves by its own ink, not by a line's height.
fn ink(c: &Cx<'_>, word: &str) -> (f32, f32) {
    let up = |ch: char| match ch {
        '\u{e1}' | '\u{e9}' | '\u{ed}' | '\u{f3}' | '\u{fa}' => 9.0,
        'b' | 'd' | 'f' | 'h' | 'k' | 'l' | 't' | 'i' | 'j' => 8.0,
        _ if ch.is_uppercase() => 8.0,
        _ => 6.0,
    };
    let down = word.contains(['g', 'j', 'p', 'q', 'y']);
    let over = word.chars().map(up).fold(6.0, f32::max);
    let q = c.m.tk / c.m.k * c.s.t.text_scale;
    (over * q, if down { 2.5 * q } else { 0.0 })
}

/// The names of the diagram's regions, each where nothing is drawn (its middle and its
/// line, board points): over the wedge the string is raucous, in it it speaks, under it only
/// its surface sounds. A name stays where it was while the bow moves clear of it, and a
/// region too thin for its name goes without (*speaks* at a low dynamic): a name is never
/// cut, never over a curve or the point, and ends 4 points short of the plot's right edge.
#[allow(clippy::too_many_arguments)]
fn names(
    ctx: &egui::Context,
    c: &Cx<'_>,
    a: &Axes,
    at: &dyn Fn(f32) -> (f32, f32),
    (dot, contact): (Option<(f32, f32)>, Option<f32>),
    face: &mut Face,
    live: bool,
) -> Vec<(&'static str, (f32, f32))> {
    // Each region's name, and its place on the board's own diagram (shares of the plot,
    // from the left and from the foot).
    const REGIONS: [(&str, (f32, f32)); 3] = [
        ("face.arcus.raucous", (0.32, 0.85)),
        ("face.arcus.speaks", (0.80, 0.33)),
        ("face.arcus.surface", (0.24, 0.20)),
    ];
    /// The air round a name's letters; the point's own halo, and its least (its glow is 9);
    /// how far a name may stand past the plot's top, on the glass's margin; how far from the
    /// plot's right edge its letters end.
    const GAP: f32 = 2.0;
    const HALO: f32 = 10.0;
    const GLOW: f32 = 9.2;
    const OVER: f32 = 4.0;
    const EDGE: f32 = 4.0;
    /// The places tried, across and up.
    const GRID: (usize, usize) = (48, 32);
    let mut out = Vec::with_capacity(3);
    for (i, (key, want)) in REGIONS.into_iter().enumerate() {
        let wd = sans(11.0, c.p.gls_ink, i == 1);
        let word = t(key);
        let half = tw(ctx, c, &wd, &word) * 0.5;
        let (up, down) = ink(c, &word);
        let clear = |(x, y): (f32, f32), halo: f32| {
            let (l, r) = (x - half - GAP, x + half + GAP);
            let (top, foot) = (y - up - GAP, y + down + GAP);
            if l < a.x.0 || r > a.x.1 - EDGE + GAP || top < a.y.0 - OVER || foot > a.y.1 {
                return false;
            }
            let on = |px: f32, y0: f32, y1: f32| l < px && px < r && top < y1 && y0 < foot;
            let crossed = dot.is_some_and(|(dx, dy)| {
                let near = (
                    dx.clamp(l + GAP, r - GAP) - dx,
                    dy.clamp(top + GAP, foot - GAP) - dy,
                );
                let near = near.0.hypot(near.1) < halo;
                near || on(dx, dy, a.y.1) || (top < dy && dy < foot && l < dx)
            }) || contact.is_some_and(|px| on(px, a.y.0, a.y.1));
            if crossed {
                return false;
            }
            // The wedge's edges fall to the right: a box clears them at its two ends.
            let (l_lo, l_hi) = at(a.beta(l));
            let (r_lo, r_hi) = at(a.beta(r.min(a.x.1)));
            match i {
                0 => foot < a.py(l_hi).min(a.py(r_hi)),
                1 => top > a.py(l_hi).max(a.py(r_hi)) && foot < a.py(l_lo).min(a.py(r_lo)),
                _ => top > a.py(l_lo).max(a.py(r_lo)),
            }
        };
        let own = (
            a.x.0 + want.0 * (a.x.1 - a.x.0),
            a.y.1 - want.1 * (a.y.1 - a.y.0),
        );
        let kept = face.names[i].filter(|q| live && clear(*q, GLOW));
        let place = kept.or_else(|| clear(own, HALO).then_some(own));
        let place = place.or_else(|| {
            let mut best: Option<(f32, (f32, f32))> = None;
            for n in 0..(GRID.0 * GRID.1) {
                let u = ((n % GRID.0) as f32 + 0.5) / GRID.0 as f32;
                let v = ((n / GRID.0) as f32 + 0.5) / GRID.1 as f32;
                let q = (a.x.0 + u * (a.x.1 - a.x.0), a.y.0 + v * (a.y.1 - a.y.0));
                let far = (q.0 - own.0).hypot(q.1 - own.1);
                if best.is_none_or(|(d, _)| far < d) && clear(q, HALO) {
                    best = Some((far, q));
                }
            }
            best.map(|(_, q)| q)
        });
        // Between the point and the right edge the wedge is hardly taller than its name: a
        // place there falls between the grid's, so each is looked for across the wedge.
        let place = place.or_else(|| {
            let steps = if i == 1 { 0..65 } else { 0..0 };
            let columns = steps.filter_map(|n| {
                let x = a.x.1 - EDGE - 0.02 - 0.25 * n as f32 - half;
                let (l, r) = (x - half - GAP, x + half + GAP);
                let over = a.py(at(a.beta(l)).1).max(a.py(at(a.beta(r)).1));
                let under = a.py(at(a.beta(l)).0).min(a.py(at(a.beta(r)).0));
                let (top, foot) = (over + GAP + up, under.min(a.y.1) - GAP - down);
                (foot > top).then_some((x, top, foot))
            });
            let mut spots = columns.flat_map(|(x, top, foot)| {
                (0..9).map(move |v| (x, top + (foot - top) * (v as f32 + 0.5) / 9.0))
            });
            spots.find(|q| clear(*q, GLOW))
        });
        face.names[i] = place;
        if let Some(q) = place {
            out.push((key, q));
        }
    }
    out
}

/// Pizzicato's glass: the string from the bridge to the stopping finger, drawn aside where
/// it is plucked (the shape a pluck lets go of is this triangle); a click or a drag moves the
/// place.
fn plucked(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    face: &mut Face,
    (x, y, w, h): (f32, f32, f32, f32),
    fs: &ArcusSettings,
) {
    let (m, p, k) = (c.m, c.p, c.m.k);
    let (x0, x1) = (x + 16.0, x + w - 16.0);
    let r = m.r(x + 2.0, y + 2.0, w - 4.0, h - 4.0);
    let u = fs.pizz_pos.clamp(0.0, 1.0);
    let line = y + h * 0.70;
    let pull = (h * 0.24).min(40.0);
    let peak = (x0 + u * (x1 - x0), line - pull);
    let resp = ui.interact(r, id(c.track, "pluck"), Sense::click_and_drag());
    let to = aim(app, ui, c, &resp, Some(peak));
    if resp.double_clicked() {
        super::bow_home(app, c.track, &["pizz.pos"], PAD);
    } else if let Some((at, _)) = to {
        let cmd = Command::SetInstrumentValue {
            track: c.track,
            key: "pizz.pos".into(),
            value: ((at - x0) / (x1 - x0)).clamp(0.05, 0.5),
        };
        app.exec_merging(cmd, super::pad_key(c.track, PAD));
    }
    if resp.drag_stopped() {
        app.end_gesture();
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    crate::views::hint::said_with(resp, || t("face.arcus.hint.pluck"));
    let said = format!("{:.0} %", 100.0 * u);
    with_brush(ui.painter(), |b| {
        let title = t("face.arcus.plucked");
        let top = (x + w * 0.5, y + 18.0);
        put(
            b,
            c,
            sans(11.0, p.gls_ink, true),
            top,
            Align2::CENTER_CENTER,
            &title,
        );
        // Where the string rests.
        let rest = [m.p(x0, line), m.p(x1, line)];
        b.dashed(&rest, k, p.gls_grid, 3.0 * k, 3.0 * k);
        let string = [m.p(x0, line), m.p(peak.0, peak.1), m.p(x1, line)];
        b.polyline(&string, 1.6 * k, p.gl_acc);
        // The bridge under one end, the stopping finger's place at the other.
        b.segment(
            m.p(x0, line - 5.0),
            m.p(x0, line + 7.0),
            2.0 * k,
            p.gls_dim,
            true,
        );
        b.circle(m.p(x1, line), 3.0 * k, Fill::Solid(p.gls_dim));
        let q = m.p(peak.0, peak.1);
        b.circle(q, 9.0 * k, Fill::Solid(with_alpha(p.gl_amb, 0.25)));
        b.circle(q, 5.0 * k, Fill::Solid(p.gl_amb));
        b.circle_stroke(q, 5.0 * k, 1.2 * k, p.gls);
        let dim = sans(11.0, p.gls_dim, false);
        let foot = y + h - 10.0;
        let (near, far) = (t("face.arcus.bridge"), t("face.arcus.finger"));
        put(b, c, dim, (x + 10.0, foot), Align2::LEFT_CENTER, &near);
        put(b, c, dim, (x + w - 10.0, foot), Align2::RIGHT_CENTER, &far);
        // Beside the pulled point, on the long side of the string.
        let at = (peak.0 + 13.0, peak.1 + 2.0);
        put(b, c, mono(11.0, p.gls_ink), at, Align2::LEFT_CENTER, &said);
    });
    let hits = &mut face.hits;
    hits.plot = r;
    hits.dot = Some(m.p(peak.0, peak.1));
    hits.read("glass.pluck", said);
    hits.note("glass", r);
}

/// The pitch over a note's first second: nothing until the delay, then the vibrato growing
/// to its depth at its rate. The words keep the strip over the curve.
pub(super) fn vibrato(b: &mut Brush, c: &Cx<'_>, r: (f32, f32, f32, f32), v: &Vib) {
    const STEPS: usize = 160;
    let (m, p, k) = (c.m, c.p, c.m.k);
    let (x, y, w, h) = r;
    glass(b, c, r);
    let (x0, x1, mid) = (x + 10.0, x + w - 10.0, y + h * 0.5 + 7.0);
    b.segment(m.p(x0, mid), m.p(x1, mid), k, p.gls_grid, false);
    // The scale: as many octaves over the board's ±16 cents as the depth asks for.
    let mut full = 16.0;
    while v.cents > full && full < 512.0 {
        full *= 2.0;
    }
    let up = (h * 0.5 - 12.0) / full;
    let dim = mono(11.0, p.gls_dim);
    let ctx = b.ctx().clone();
    let end = "1 s";
    put(b, c, dim, (x1, y + 14.0), Align2::RIGHT_CENTER, end);
    if v.cents.abs() >= 0.05 {
        let ms = 1000.0 * v.delay;
        let said = if ms < 1000.0 {
            format!("{ms:.0} ms")
        } else {
            format!("{:.2} s", v.delay)
        };
        let long = tw(&ctx, c, &dim, &said);
        let last = x1 - tw(&ctx, c, &dim, end) - 8.0;
        if v.delay < 1.0 {
            let dx = x0 + (x1 - x0) * v.delay;
            let line = [m.p(dx, y + 6.0), m.p(dx, y + h - 6.0)];
            b.dashed(&line, k, p.gl_amb, 2.0 * k, 2.0 * k);
            let (at, side) = if dx + 4.0 + long <= last {
                (dx + 4.0, Align2::LEFT_CENTER)
            } else {
                ((dx - 4.0).min(last), Align2::RIGHT_CENTER)
            };
            put(b, c, dim, (at, y + 14.0), side, &said);
        } else {
            // It comes after the picture's second: its time alone, by the end.
            put(b, c, dim, (last, y + 14.0), Align2::RIGHT_CENTER, &said);
        }
    }
    let pts: Vec<Pos2> = v
        .first_second(STEPS)
        .into_iter()
        .enumerate()
        .map(|(i, ct)| {
            let u = i as f32 / STEPS as f32;
            m.p(x0 + (x1 - x0) * u, mid - ct * up)
        })
        .collect();
    b.polyline(&pts, 1.6 * k, p.gl_acc);
}
