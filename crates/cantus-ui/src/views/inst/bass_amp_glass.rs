//! The bass face's glass across the window (the board's `bass`, `sounding`, `marks`,
//! `glass_808` and `glass_synth`): one per engine, drawn in the board's points, every length
//! and level from the instrument's own laws (`bass_amp_law`) and every reading from the
//! parameters and the engine's report. Nothing here moves unless the report does.

use super::law;
use super::{
    glass_frame, head_words, line, mono, mono_lit, nb, put, sans, tri, tw, Face, Grab, Hit, Played,
};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::GravisInk;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use crate::views::fx::board::Map;
use cantus_core::{NativeSpec, TrackId};
use cantus_dsp::gravis::GravisSettings;
use cantus_engine::inst::bass::tel;
use egui::{vec2, Align2, Color32, Pos2, Rect, Sense};

/// The glass across the window, on the board.
const GX0: f32 = 12.0;
const GY0: f32 = 68.0;
const GX1: f32 = 1028.0;
const GY1: f32 = 276.0;
/// The bridge's x, px a mm along the string and across it, the strings' axis.
const XB: f32 = 166.0;
const K: f32 = 0.862;
const KW: f32 = 1.50;
const YC: f32 = 180.0;
/// The sounding string's corner at the pluck, px at full level (its height is not to
/// scale; its corner is).
const AMP: f32 = 15.0;
/// How near a handle a press takes it, board points.
const REACH: f32 = 14.0;

/// What the engine reports now, and whether it is this engine's note.
pub struct Live {
    pub sounding: bool,
    pub tele: cantus_engine::Telemetry,
}

/// A point `mm` from the bridge, board x.
fn xm(mm: f32) -> f32 {
    XB + mm * K
}

/// The gap between two strings at `mm` from the bridge (19 mm at the bridge, 9 at the nut),
/// board px.
fn spacing(mm: f32, scale: f32) -> f32 {
    (19.0 + (9.0 - 19.0) * mm / scale) * KW
}

/// String `row` (0 the top) of `n` at `mm`, board y.
fn string_y(row: usize, n: usize, mm: f32, scale: f32) -> f32 {
    YC + (row as f32 - (n as f32 - 1.0) * 0.5) * spacing(mm, scale)
}

/// Half the strings' spread at `mm` (the outer strings' distance from the axis).
fn half_span(n: usize, mm: f32, scale: f32) -> f32 {
    (n as f32 - 1.0) * 0.5 * spacing(mm, scale)
}

/// Half the neck's width at `mm`.
fn neck_half(n: usize, mm: f32, scale: f32) -> f32 {
    half_span(n, mm, scale) + 8.0
}

/// A cubic Bézier's points (board), `steps` of them after its start, into `out` (screen).
fn cubic(m: &Map, p: [(f32, f32); 4], steps: usize, out: &mut Vec<Pos2>) {
    for i in 1..=steps {
        let u = i as f32 / steps as f32;
        let v = 1.0 - u;
        let (a, b, c, d) = (v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u);
        out.push(m.p(
            a * p[0].0 + b * p[1].0 + c * p[2].0 + d * p[3].0,
            a * p[0].1 + b * p[1].1 + c * p[2].1 + d * p[3].1,
        ));
    }
}

/// A shape star-shaped about `centre` (screen), filled as a fan (its colour by height from
/// `top` at `y0` to `low` at `y1`, screen) and stroked round its edge.
fn star(
    b: &mut Brush,
    pts: &[Pos2],
    centre: Pos2,
    (top, low): (Color32, Color32),
    (y0, y1): (f32, f32),
    edge: (f32, Color32),
    gaps: &[Rect],
) {
    let at = |q: Pos2| top.lerp_to_gamma(low, ((q.y - y0) / (y1 - y0).max(1.0)).clamp(0.0, 1.0));
    let n = pts.len();
    for i in 0..n {
        let (a, z) = (pts[i], pts[(i + 1) % n]);
        b.shaded_tri([centre, a, z], [at(centre), at(a), at(z)]);
    }
    // The outline, broken where a word sits on it (a fret number on a horn), as a map
    // knocks a road out under a name.
    let mut run: Vec<Pos2> = Vec::new();
    let clear = |q: Pos2| !gaps.iter().any(|g| g.contains(q));
    for i in 0..n {
        let (a, z) = (pts[i], pts[(i + 1) % n]);
        let steps = ((z - a).length() / 1.5).ceil().max(1.0) as usize;
        for j in 0..=steps {
            let q = a.lerp(z, j as f32 / steps as f32);
            if clear(q) {
                if run.last() != Some(&q) {
                    run.push(q);
                }
            } else if !run.is_empty() {
                if run.len() > 1 {
                    b.polyline(&run, edge.0, edge.1);
                }
                run.clear();
            }
        }
    }
    if run.len() > 1 {
        b.polyline(&run, edge.0, edge.1);
    }
}

/// A handle (screen): its halo, the disc in `ink` with a white edge; a wider halo when
/// hovered or held.
fn handle(b: &mut Brush, k: f32, c: Pos2, ink: Color32, white: Color32, hot: bool) {
    let halo = if hot { 10.5 } else { 8.5 };
    b.circle(c, halo * k, Fill::Solid(with_alpha(ink, 0.25)));
    b.circle(c, 5.5 * k, Fill::Solid(ink));
    b.circle_stroke(c, 5.5 * k, 1.2 * k, white);
}

/// The glass's title at its top right and its facts under it (the board's `right_title`).
fn title(b: &mut Brush, s: &Style, m: &Map, p: &GravisInk, key: &str, facts: &str) {
    let ctx = b.ctx().clone();
    let wd = head_words(12.0, p.gl_ink);
    let w = tw(&ctx, s, m, &wd, Src::Key(key));
    wd.put(
        b,
        s,
        m,
        (GX1 - 14.0, GY0 + 21.0),
        w + 6.0,
        Align2::RIGHT_CENTER,
        Src::Key(key),
    );
    let room = 520.0;
    let words = super::fitted(
        &ctx,
        s,
        m,
        sans(11.0, p.gl_dim, false),
        Src::Str(facts),
        room,
    );
    put(
        b,
        s,
        m,
        words,
        (GX1 - 14.0, GY0 + 38.0),
        room + 4.0,
        Align2::RIGHT_CENTER,
        facts,
    );
}

/// A legend's line and words on the glass's first line from `x`; returns the x after them.
fn legend(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    x: f32,
    ink: Color32,
    text: &str,
) -> f32 {
    let ctx = b.ctx().clone();
    line(b, m, (x, GY0 + 17.0), (x + 14.0, GY0 + 17.0), 3.0, ink);
    let wd = sans(11.5, p.gl_ink, true);
    let w = tw(&ctx, s, m, &wd, Src::Str(text));
    put(
        b,
        s,
        m,
        wd,
        (x + 20.0, GY0 + 21.0),
        w + 6.0,
        Align2::LEFT_CENTER,
        text,
    );
    x + 38.0 + w
}

/// Hover help for a handle.
fn tip(ui: &egui::Ui, resp: &egui::Response, name: &str, tip_key: &str) {
    if resp.hovered() || resp.dragged() {
        hint::set_text(ui.ctx(), name, &t(tip_key), Caps::PARAM);
    }
}

/// A parameter's name, as its knob reads it.
fn name_of(spec: &NativeSpec, key: &str) -> String {
    spec.kind
        .param(key)
        .map_or(String::new(), |i| t(i.label_key))
}

/// A parameter set back to its default (a handle double-clicked).
fn reset(app: &mut CantusApp, track: TrackId, spec: &NativeSpec, key: &str) {
    if let Some(info) = spec.kind.param(key) {
        app.set_inst_value(track, key, info.default, false);
    }
}

/// A number with its sign, its minus as the boards write it.
fn signed(x: f32, places: usize) -> String {
    let text = format!("{x:+.places$}");
    super::minus(&text)
}

// ---- the String engine: the bass from above ----------------------------------------------------

/// The note the glass is drawn for: the one sounding, else the last heard, else the lowest
/// string open.
fn shown(face: &Face) -> Played {
    face.last.unwrap_or(Played {
        string: 0,
        fret: 0.0,
        note: 0.0,
    })
}

/// The fret dots a neck of `frets` has.
fn dots(frets: usize) -> impl Iterator<Item = usize> {
    [3usize, 5, 7, 9, 12, 15, 17, 19, 21, 24]
        .into_iter()
        .filter(move |f| *f <= frets)
}

/// What the String glass is drawn from: the strings, the note's string (its row from the
/// top), the vibrating length, whether it sounds.
#[derive(Copy, Clone)]
struct Neck {
    n: usize,
    scale: f32,
    row: usize,
    vib: f32,
    lit: bool,
    /// The fret the finger stops, when a note sounds on a fret the board has.
    finger: Option<usize>,
}

/// The frets whose numbers the board shows: the dots', and the finger's wherever it is.
fn numbered(frets: usize, finger: Option<usize>) -> Vec<usize> {
    let mut all: Vec<usize> = dots(frets).collect();
    if let Some(f) = finger.filter(|f| !all.contains(f)) {
        all.push(f);
    }
    all
}

/// Where fret `f`'s number sits (board units): under the neck, midway between its wires.
fn number_at(n: usize, scale: f32, f: usize) -> (f32, f32) {
    let mid = (law::vib_mm(scale, f as f32) + law::vib_mm(scale, f as f32 - 1.0)) * 0.5;
    (xm(mid), YC + neck_half(n, mid, scale) + 15.0)
}

/// The bass from above: the body, the bridge, the fingerboard with its frets and dots, the
/// nut, both pickups (handles), the strings by gauge; the sounding string lit from the bridge
/// to the finger, cornered at the pluck (a handle); its words. `face.last` is the note.
#[allow(clippy::too_many_arguments)]
pub(super) fn bass(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    face: &mut Face,
    track: TrackId,
    spec: &NativeSpec,
    gs: &GravisSettings,
    live: &Live,
    night: f32,
) {
    let k = m.k;
    let st = &gs.string;
    let n = st.strings.clamp(1, st.open.len());
    let scale = st.scale_mm.max(300.0);
    let play = shown(face);
    let string = play.string.min(n - 1);
    let neck = Neck {
        n,
        scale,
        row: n - 1 - string,
        vib: law::vib_mm(scale, play.fret),
        lit: live.sounding,
        finger: {
            let fret = play.fret.round() as usize;
            (live.sounding && play.fret > 0.25 && fret <= st.frets).then_some(fret)
        },
    };
    let inner = with_brush(ui.painter(), |b| {
        glass_frame(b, m, p, (GX0, GY0, GX1, GY1), (0.4, 0.5, 0.6), night)
    });
    face.hits.glass = inner;
    // The handles first: a drag moves them this frame.
    let (pluck, pu) = (st.pluck_mm, st.pu_mm);
    let top = YC - half_span(n, pluck, scale) - 20.0;
    let cover = |mm: f32| {
        let h = half_span(n, mm, scale) + 18.0;
        m.r(xm(mm) - 9.0 * K - 2.0, YC - h, 18.0 * K + 4.0, 2.0 * h)
    };
    let pluck_r = m.r(
        xm(pluck) - 10.0,
        top - 28.0,
        20.0,
        YC - top + 28.0 - half_span(n, pluck, scale) * 0.5,
    );
    let targets = [
        (
            Grab::Pluck,
            pluck_r,
            "str.pluck",
            "handle.pluck",
            pluck,
            (20.0, 400.0),
        ),
        (
            Grab::Pickup(0),
            cover(pu[0]).expand(3.0 * k),
            "str.pu1",
            "handle.pu1",
            pu[0],
            (20.0, 300.0),
        ),
        (
            Grab::Pickup(1),
            cover(pu[1]).expand(3.0 * k),
            "str.pu2",
            "handle.pu2",
            pu[1],
            (20.0, 300.0),
        ),
    ];
    let x_zero = m.p(xm(0.0), 0.0).x;
    let mut hot = None;
    for (which, r, key, name, at, (lo, hi)) in targets {
        let id = egui::Id::new(("gravis-bass-handle", track.0, name));
        let resp = ui.interact(r, id, Sense::click_and_drag());
        let tip_key = if which == Grab::Pluck {
            "face.gravis.pluck_tip"
        } else {
            "face.gravis.pickup_tip"
        };
        tip(ui, &resp, &name_of(spec, key), tip_key);
        if resp.hovered() {
            hot = Some(which);
        }
        if resp.drag_started() {
            let from = ui
                .input(|i| i.pointer.press_origin())
                .or(resp.interact_pointer_pos());
            face.grab = Some(which);
            face.grab_at = from.map_or(egui::Vec2::ZERO, |q| vec2(q.x - m.p(xm(at), 0.0).x, 0.0));
        }
        if resp.dragged() && face.grab == Some(which) {
            if let Some(q) = resp.interact_pointer_pos() {
                let mm = ((q.x - face.grab_at.x - x_zero) / (K * k))
                    .clamp(lo, hi)
                    .round();
                if (mm - at).abs() >= 0.5 {
                    app.set_inst_value(track, key, mm, true);
                }
            }
        }
        if resp.drag_stopped() {
            face.grab = None;
            app.end_gesture();
        }
        if resp.double_clicked() {
            reset(app, track, spec, key);
        }
        face.hits.note(name, r);
    }
    let hot = face.grab.or(hot);
    let painter = ui.painter_at(inner);
    with_brush(&painter, |b| {
        instrument(b, m, p, gs, neck, hot);
        if neck.lit {
            sounding(b, m, p, gs, neck, play, live.tele[tel::ENV]);
        }
        marks(b, s, m, p, face, gs, neck, hot);
    });
}

/// The instrument from above, without the note: body, bridge, fingerboard, headstock, nut,
/// frets and dots, the pickups' covers (lit as `hot` says), the strings by gauge.
fn instrument(
    b: &mut Brush,
    m: &Map,
    p: &GravisInk,
    gs: &GravisSettings,
    neck: Neck,
    hot: Option<Grab>,
) {
    let k = m.k;
    let st = &gs.string;
    let Neck {
        n,
        scale,
        row,
        lit,
        finger,
        ..
    } = neck;
    // The fret numbers' rooms, kept clear of the body's outline.
    let gaps: Vec<Rect> = numbered(st.frets, finger)
        .into_iter()
        .map(|f| {
            let (x, y) = number_at(n, scale, f);
            m.r(x - 9.5, y - 7.5, 19.0, 15.0)
        })
        .collect();
    // The body: its tail bulge at the left, the two horns either side of the neck, off the
    // glass above and below.
    let (y0, y1) = (GY0 + 2.5, GY1 - 2.5);
    let (top, low) = (y0 - 30.0, y1 + 30.0);
    let j17 = law::vib_mm(scale, 17.0);
    let joint = xm(j17);
    let nh = neck_half(n, j17, scale);
    let mut pts = vec![m.p(xm(-150.0), YC)];
    cubic(
        m,
        [
            (xm(-150.0), YC),
            (xm(-150.0), YC - 70.0),
            (xm(-120.0), top),
            (xm(-60.0), top),
        ],
        10,
        &mut pts,
    );
    pts.push(m.p(xm(180.0), top));
    cubic(
        m,
        [
            (xm(180.0), top),
            (xm(260.0), top),
            (xm(330.0), y0 + 2.0),
            (xm(392.0), y0 + 8.0),
        ],
        10,
        &mut pts,
    );
    cubic(
        m,
        [
            (xm(392.0), y0 + 8.0),
            (xm(412.0), y0 + 12.0),
            (xm(400.0), YC - nh - 14.0),
            (joint, YC - nh),
        ],
        10,
        &mut pts,
    );
    pts.push(m.p(joint, YC + nh));
    cubic(
        m,
        [
            (joint, YC + nh),
            (xm(350.0), YC + nh + 10.0),
            (xm(368.0), y1 - 6.0),
            (xm(330.0), y1 - 4.0),
        ],
        10,
        &mut pts,
    );
    cubic(
        m,
        [
            (xm(330.0), y1 - 4.0),
            (xm(260.0), y1 + 2.0),
            (xm(220.0), low),
            (xm(140.0), low),
        ],
        10,
        &mut pts,
    );
    pts.push(m.p(xm(-60.0), low));
    cubic(
        m,
        [
            (xm(-60.0), low),
            (xm(-120.0), low),
            (xm(-150.0), YC + 70.0),
            (xm(-150.0), YC),
        ],
        10,
        &mut pts,
    );
    pts.pop();
    star(
        b,
        &pts,
        m.p(xm(110.0), YC),
        (mix(p.body, p.white, 0.05), p.body),
        (m.p(0.0, top).y, m.p(0.0, low).y),
        (1.4 * k, p.body_line),
        &gaps,
    );
    // The bridge and its saddles.
    let bw = half_span(n, 0.0, scale) + 16.0;
    let br = m.r(xm(-46.0), YC - bw, 46.0 * K + 4.0, 2.0 * bw);
    let shine = [(0.0, p.bridge0), (1.0, p.bridge1)];
    b.rrect(br, 3.0 * k, Fill::Stops(&shine));
    b.rrect_stroke(br, 3.0 * k, 0.8 * k, p.bridge_edge);
    for i in 0..n {
        let y = string_y(i, n, 0.0, scale);
        let r = m.r(xm(-26.0), y - 5.0, 26.0 * K, 10.0);
        b.rrect(r, 1.5 * k, Fill::Solid(p.saddle));
        b.rrect_stroke(r, 1.5 * k, 0.7 * k, p.saddle_edge);
    }
    // The fingerboard, from just past the last fret to the nut.
    let e = law::vib_mm(scale, st.frets as f32) - 14.0;
    let board = [
        m.p(xm(e), YC - neck_half(n, e, scale)),
        m.p(xm(scale), YC - neck_half(n, scale, scale)),
        m.p(xm(scale), YC + neck_half(n, scale, scale)),
        m.p(xm(e), YC + neck_half(n, e, scale)),
    ];
    b.polygon(&board, mix(p.gl, p.board_tint, 0.20));
    b.polyline(
        &[board[0], board[1], board[2], board[3], board[0]],
        1.1 * k,
        p.body_line,
    );
    // The headstock, running off the glass.
    let d = scale - 864.0;
    let hn = neck_half(n, scale, scale);
    let x1 = GX1 - 2.5;
    let mut hs = vec![m.p(xm(scale), YC - hn)];
    cubic(
        m,
        [
            (xm(scale), YC - hn),
            (xm(890.0 + d), YC - hn),
            (xm(900.0 + d), YC - 52.0),
            (xm(940.0 + d), YC - 58.0),
        ],
        8,
        &mut hs,
    );
    hs.push(m.p(x1 + 10.0, YC - 62.0));
    hs.push(m.p(x1 + 10.0, YC + 40.0));
    hs.push(m.p(xm(940.0 + d), YC + 36.0));
    cubic(
        m,
        [
            (xm(940.0 + d), YC + 36.0),
            (xm(905.0 + d), YC + 34.0),
            (xm(890.0 + d), YC + hn),
            (xm(scale), YC + hn),
        ],
        8,
        &mut hs,
    );
    hs.pop();
    star(
        b,
        &hs,
        m.p(xm(scale) + 70.0, YC - 8.0),
        (p.body, p.body),
        (0.0, 1.0),
        (1.1 * k, p.body_line),
        &gaps,
    );
    b.rrect(
        m.r(xm(scale) - 1.5, YC - hn, 4.0, 2.0 * hn),
        k,
        Fill::Solid(p.nut),
    );
    // The frets (a fretless neck's lines faint) and the dots.
    for f in 1..=st.frets {
        let mm = law::vib_mm(scale, f as f32);
        let (x, h) = (xm(mm), neck_half(n, mm, scale));
        let (w, ink) = if st.fretless {
            (0.8, with_alpha(p.wire, 0.35))
        } else {
            (1.5, p.wire)
        };
        line(b, m, (x, YC - h + 1.0), (x, YC + h - 1.0), w, ink);
    }
    for f in dots(st.frets) {
        let mid = (law::vib_mm(scale, f as f32) + law::vib_mm(scale, f as f32 - 1.0)) * 0.5;
        let hs = half_span(n, mid, scale);
        let ys: &[f32] = if f % 12 == 0 { &[-0.55, 0.55] } else { &[0.25] };
        for dy in ys {
            b.circle(
                m.p(xm(mid), YC + dy * hs),
                2.6 * k,
                Fill::Solid(mix(p.wire, p.gl, 0.3)),
            );
        }
    }
    // The pickups' covers (single coils, 18 mm wide), lit as the handles they are, each at
    // its level; their poles under every string.
    for (i, mm) in st.pu_mm.iter().enumerate() {
        let h = half_span(n, *mm, scale) + 18.0;
        let r = m.r(xm(*mm) - 9.0 * K - 2.0, YC - h, 18.0 * K + 4.0, 2.0 * h);
        let held = hot == Some(Grab::Pickup(i));
        b.rrect(r, 6.0 * k, Fill::Solid(p.coil));
        b.rrect_stroke(r, 6.0 * k, if held { 2.4 } else { 1.6 } * k, p.blue);
        let lv = st.pu_level[i].clamp(0.0, 1.0);
        b.rrect(
            r.shrink(2.5 * k),
            4.0 * k,
            Fill::Solid(with_alpha(p.blue, 0.10 + 0.34 * lv)),
        );
        for j in 0..n {
            for dd in [-0.22, 0.22] {
                let y = string_y(j, n, *mm, scale) + dd * 19.0 * KW;
                b.circle(m.p(xm(*mm), y), 1.9 * k, Fill::Solid(p.steel));
            }
        }
    }
    // The strings by gauge, the lowest at the bottom; the sounding one dimmed under its
    // lit part.
    for j in 0..n {
        let idx = n - 1 - j;
        let a = m.p(xm(0.0), string_y(j, n, 0.0, scale));
        let z = m.p(xm(scale), string_y(j, n, scale, scale));
        let ink = if lit && j == row {
            mix(p.steel, p.gl, 0.35)
        } else {
            p.steel
        };
        let w = law::gauge(st.open[idx]).max(1.1) * 0.95;
        b.segment(a, z, w * k, with_alpha(ink, 0.9), false);
    }
}

/// The string that sounds, from the bridge to the finger, pulled into a corner at the pluck
/// (as high as the level now allows); the finger on the board.
fn sounding(
    b: &mut Brush,
    m: &Map,
    p: &GravisInk,
    gs: &GravisSettings,
    neck: Neck,
    play: Played,
    env: f32,
) {
    let k = m.k;
    let Neck {
        n, scale, row, vib, ..
    } = neck;
    let amp = AMP * env.clamp(0.0, 1.0).sqrt();
    let at = gs.string.pluck_mm.min(vib - 1.0).max(1.0);
    let (xb, yb) = (xm(0.0), string_y(row, n, 0.0, scale));
    let (xp, yp) = (xm(at), string_y(row, n, at, scale));
    let (xf, yf) = (xm(vib), string_y(row, n, vib, scale));
    let quad = [
        m.p(xb, yb),
        m.p(xp, yp - amp),
        m.p(xf, yf),
        m.p(xp, yp + amp),
    ];
    b.polygon(&quad, with_alpha(p.blue, 0.16));
    b.dashed(
        &[quad[0], quad[3], quad[2]],
        k,
        with_alpha(p.blue, 0.65),
        4.0 * k,
        3.0 * k,
    );
    b.polyline(&[quad[0], quad[1], quad[2]], 2.6 * k, p.blue);
    if play.fret > 0.25 {
        let f = m.p(xf, yf);
        b.circle(f, 8.0 * k, Fill::Solid(with_alpha(p.blue, 0.25)));
        b.circle(f, 5.0 * k, Fill::Solid(p.blue));
        b.circle_stroke(f, 5.0 * k, 1.2 * k, p.white);
    }
}

/// The glass's words and marks: its title and facts; the pluck in red over the strings, the
/// pickups in blue under them; the dots' fret numbers (the finger's lit); the strings' names
/// past the nut; how to use it.
#[allow(clippy::too_many_arguments)]
fn marks(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    face: &mut Face,
    gs: &GravisSettings,
    neck: Neck,
    hot: Option<Grab>,
) {
    let ctx = b.ctx().clone();
    let st = &gs.string;
    let Neck {
        n,
        scale,
        row,
        vib,
        lit,
        finger,
    } = neck;
    // The title and the facts: the strings, the length, the neck, the string's stiffness at
    // the note and how sharp it makes the 10th partial.
    let bee = law::stiffness_b(st, st.open[n - 1 - row], vib);
    let ct = law::stretch_ct(bee, 10.0) as f32;
    let frets = if st.fretless {
        t("face.gravis.fretless")
    } else {
        tf("face.gravis.frets", &[("n", &st.frets.to_string())])
    };
    let facts = tf(
        "face.gravis.bass_facts",
        &[
            ("n", &n.to_string()),
            ("mm", &format!("{scale:.0}")),
            ("neck", &frets),
            ("b", &format!("{:.1}e\u{2212}4", bee * 1e4)),
            ("ct", &signed(ct, 0)),
        ],
    );
    let facts = nb_units(&facts);
    title(b, s, m, p, "face.gravis.bass_title", &facts);
    face.hits.read("facts", facts);
    // The pluck: its word, its mark, a dashed line down to the string.
    let pluck = st.pluck_mm;
    let xp = xm(pluck);
    let top = YC - half_span(n, pluck, scale) - 20.0;
    let red = p.red;
    line_dashed(
        b,
        m,
        (xp, top + 1.0),
        (xp, string_y(row, n, pluck, scale) - AMP - 4.0),
        1.3,
        red,
    );
    let w = if hot == Some(Grab::Pluck) { 2.0 } else { 0.0 };
    tri(
        b,
        m,
        [
            (xp - 7.0 - w, top - 11.0 - w),
            (xp + 7.0 + w, top - 11.0 - w),
            (xp, top),
        ],
        Some(red),
        (0.0, red),
    );
    let word = nb(&tf(
        "face.gravis.pluck_mm",
        &[("mm", &format!("{pluck:.0}"))],
    ));
    put(
        b,
        s,
        m,
        sans(11.5, red, true),
        (xp, top - 16.0),
        140.0,
        Align2::CENTER_CENTER,
        &word,
    );
    face.hits.read("pluck", word);
    // The pickups: a mark under each cover (filled where it is the louder half), their words
    // outside them — the nearer the bridge to its left, the other to its right.
    let near = if st.pu_mm[0] <= st.pu_mm[1] { 0 } else { 1 };
    let yb = YC + half_span(n, st.pu_mm[near], scale) + 33.0;
    for (i, mm) in st.pu_mm.iter().enumerate() {
        let x = xm(*mm);
        let y = YC + half_span(n, *mm, scale) + 18.0;
        let fill = (st.pu_level[i] > 0.5).then_some(p.blue);
        let g = if hot == Some(Grab::Pickup(i)) {
            1.5
        } else {
            0.0
        };
        tri(
            b,
            m,
            [
                (x - 6.0 - g, y + 12.0 + g),
                (x + 6.0 + g, y + 12.0 + g),
                (x, y + 3.0),
            ],
            fill,
            (1.2, p.blue),
        );
        let key = if i == 0 {
            "face.gravis.bridge_mm"
        } else {
            "face.gravis.neck_mm"
        };
        let word = nb(&tf(key, &[("mm", &format!("{mm:.0}"))]));
        let (xx, align) = if i == near {
            (x - 11.0, Align2::RIGHT_CENTER)
        } else {
            (x + 11.0, Align2::LEFT_CENTER)
        };
        put(
            b,
            s,
            m,
            sans(11.5, p.blue, true),
            (xx, yb),
            150.0,
            align,
            &word,
        );
        face.hits.read(if i == 0 { "pu1" } else { "pu2" }, word);
    }
    // The dots' fret numbers, and the finger's fret wherever it is.
    for f in numbered(st.frets, finger) {
        let on = finger == Some(f);
        let wd = if on {
            mono_lit(11.0, p.blue)
        } else {
            mono(11.0, p.gl_dim)
        };
        put(
            b,
            s,
            m,
            wd,
            number_at(n, scale, f),
            24.0,
            Align2::CENTER_CENTER,
            &f.to_string(),
        );
    }
    // How to use it, at the bottom right.
    let hint = t("face.gravis.bass_hint");
    let words = super::fitted(
        &ctx,
        s,
        m,
        sans(11.0, p.gl_dim, false),
        Src::Str(&hint),
        460.0,
    );
    put(
        b,
        s,
        m,
        words,
        (GX1 - 14.0, GY1 - 12.0),
        464.0,
        Align2::RIGHT_CENTER,
        &hint,
    );
    // The strings' names past the nut, the sounding one lit.
    for j in 0..n {
        let idx = n - 1 - j;
        let on = lit && j == row;
        let name = crate::views::inst::bass::note_name(st.open[idx]);
        let wd = if on {
            mono_lit(11.0, p.blue)
        } else {
            mono(11.0, p.gl_ink)
        };
        let y = string_y(j, n, scale, scale) + 4.0;
        put(
            b,
            s,
            m,
            wd,
            (xm(scale) + 11.0, y),
            30.0,
            Align2::LEFT_CENTER,
            &name,
        );
    }
}

/// A dashed line on the board, `w` wide, dashes 3 and gaps 2.5.
fn line_dashed(b: &mut Brush, m: &Map, a: (f32, f32), z: (f32, f32), w: f32, ink: Color32) {
    let k = m.k;
    b.dashed(
        &[m.p(a.0, a.1), m.p(z.0, z.1)],
        w * k,
        ink,
        3.0 * k,
        2.5 * k,
    );
}

/// A sentence's number–unit pairs held together (`864 mm`, `+34 ct`, `55.00 Hz`): the space
/// before a unit made a no-break one.
fn nb_units(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let chars: Vec<char> = text.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        let glued = *c == ' '
            && i > 0
            && chars[i - 1].is_ascii_digit()
            && chars
                .get(i + 1)
                .is_some_and(|n| n.is_alphabetic() || *n == '%');
        out.push(if glued { '\u{a0}' } else { *c });
    }
    out
}

// ---- the 808: the hit as it plays ------------------------------------------------------------

/// The note a glass is drawn for: the one heading now, else A1 (the board's).
fn note_of(live: &Live) -> f32 {
    if live.sounding {
        live.tele[tel::TARGET]
    } else {
        33.0
    }
}

/// `note` and its pitch as the boards write them: `A1 · 55.00 Hz`.
fn note_hz(note: f32, a4: f32) -> String {
    let hz = cantus_dsp::gravis::voice::hz(note as f64, a4 as f64);
    nb_units(&format!(
        "{} \u{b7} {hz:.2} Hz",
        crate::views::inst::bass::note_name(note)
    ))
}

/// A handle's press area: `REACH` board points about its centre (screen).
fn reach(m: &Map, c: Pos2) -> Rect {
    Rect::from_center_size(c, vec2(2.0, 2.0) * REACH * m.k)
}

/// The hit as it plays, on a square-root clock (its first 50 ms a quarter of the width): the
/// voice's own wave in blue, before the click and the drive; the pitch falling onto the note
/// in red with the knock's wedge over its start; two handles — the start for the drop, the
/// landing for its time. While a note plays, a line where it is.
#[allow(clippy::too_many_arguments)]
pub(super) fn hit(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    face: &mut Face,
    track: TrackId,
    spec: &NativeSpec,
    gs: &GravisSettings,
    live: &Live,
    night: f32,
) {
    let k = m.k;
    let e = gs.e808;
    let inner = with_brush(ui.painter(), |b| {
        glass_frame(b, m, p, (GX0, GY0, GX1, GY1), (0.4, 0.5, 0.6), night)
    });
    face.hits.glass = inner;
    let (x0, x1, y0, y1) = (34.0, 962.0, GY0 + 50.0, GY1 - 24.0);
    // The pitch axis: two octaves, four when the drop is longer; kept while the drop is
    // dragged so it does not move under the pointer.
    let axis = if face.grab == Some(Grab::Drop) {
        face.grab_axis
    } else if e.pitch_st <= 24.0 {
        24.0
    } else {
        48.0
    };
    let xt = |ms: f32| x0 + (ms.max(0.0) / 800.0).sqrt() * (x1 - x0);
    let ys = |st: f32| y1 - st / axis * (y1 - y0);
    let note = note_of(live);
    // The handles first: a drag moves them this frame.
    let drop_c = m.p(xt(0.0), ys(e.pitch_st));
    let time_c = m.p(xt(e.pitch_ms), ys(0.0));
    let (sy0, sy1) = (m.p(0.0, y0).y, m.p(0.0, y1).y);
    let (sx0, sx1) = (m.p(x0, 0.0).x, m.p(x1, 0.0).x);
    let mut hot = None;
    for (which, c, key, name) in [
        (Grab::Drop, drop_c, "808.pitch", "handle.drop"),
        (Grab::Time, time_c, "808.pitch_time", "handle.time"),
    ] {
        let r = reach(m, c);
        let id = egui::Id::new(("gravis-808-handle", track.0, name));
        let resp = ui.interact(r, id, Sense::click_and_drag());
        let tip_key = if which == Grab::Drop {
            "face.gravis.drop_tip"
        } else {
            "face.gravis.time_tip"
        };
        tip(ui, &resp, &name_of(spec, key), tip_key);
        if resp.hovered() {
            hot = Some(which);
        }
        if resp.drag_started() {
            let from = ui
                .input(|i| i.pointer.press_origin())
                .or(resp.interact_pointer_pos())
                .unwrap_or(c);
            face.grab = Some(which);
            face.grab_axis = axis;
            face.grab_at = from - c;
        }
        if resp.dragged() && face.grab == Some(which) {
            if let Some(q) = resp.interact_pointer_pos() {
                let q = q - face.grab_at;
                let (value, now) = if which == Grab::Drop {
                    let st = (sy1 - q.y) / (sy1 - sy0).max(1.0) * face.grab_axis;
                    ((st.clamp(0.0, 48.0) * 10.0).round() / 10.0, e.pitch_st)
                } else {
                    let f = ((q.x - sx0) / (sx1 - sx0).max(1.0)).clamp(0.0, 1.0);
                    (
                        ((f * f * 800.0).clamp(1.0, 500.0) * 10.0).round() / 10.0,
                        e.pitch_ms,
                    )
                };
                if (value - now).abs() > 1e-4 {
                    app.set_inst_value(track, key, value, true);
                }
            }
        }
        if resp.drag_stopped() {
            face.grab = None;
            app.end_gesture();
        }
        if resp.double_clicked() {
            reset(app, track, spec, key);
        }
        face.hits.note(name, r);
    }
    let hot = face.grab.or(hot);
    // The voice's own wave, made again only when what it is made from changes.
    let base = cantus_dsp::gravis::voice::hz(note as f64, gs.a4 as f64);
    if !matches!(&face.hit, Some(h) if h.made_for == (e, base)) {
        let (wave, peak) = law::hit(&e, base, 12_000.0, 800.0, 4);
        face.hit = Some(Hit {
            made_for: (e, base),
            wave,
            peak,
        });
    }
    let painter = ui.painter_at(inner);
    let hit = face.hit.take();
    with_brush(&painter, |b| {
        let grid = p.gl_grid;
        for ms in [5.0f32, 20.0, 50.0, 100.0, 200.0, 400.0, 800.0] {
            line(b, m, (xt(ms), y0), (xt(ms), y1), 1.0, grid);
            let word = nb(&format!("{ms:.0} ms"));
            put(
                b,
                s,
                m,
                mono(11.0, p.gl_dim),
                (xt(ms), y1 + 16.0),
                60.0,
                Align2::CENTER_CENTER,
                &word,
            );
        }
        let step = axis / 2.0;
        for i in 0..3 {
            let st = i as f32 * step;
            line(b, m, (x0, ys(st)), (x1, ys(st)), 1.0, grid);
            let word = if i == 0 {
                crate::views::inst::bass::note_name(note)
            } else {
                nb(&format!("+{st:.0} st"))
            };
            put(
                b,
                s,
                m,
                mono(11.0, p.gl_dim),
                (x1 + 8.0, ys(st) + 4.0),
                56.0,
                Align2::LEFT_CENTER,
                &word,
            );
        }
        if let Some(h) = &hit {
            let mid = (y0 + y1) * 0.5;
            let amp = (y1 - y0) * 0.5 * 0.92 / h.peak.max(1e-6);
            let pts: Vec<Pos2> = h
                .wave
                .iter()
                .map(|(ms, v)| m.p(xt(*ms), mid - v * amp))
                .collect();
            b.area(&pts, m.p(0.0, mid).y, with_alpha(p.blue, 0.22));
            b.polyline(&pts, 1.5 * k, p.blue);
        }
        // The pitch: the drop (and the sigh) in red, the knock's wedge over its first 8 ms.
        let ts: Vec<f32> = (0..=600)
            .map(|i| 800.0 * (i as f32 / 600.0).powi(2))
            .collect();
        let slow = |ms: f32| law::drop_st(&e, ms) + law::sigh_st(&e, ms);
        if e.knock > 0.0 {
            let kn: Vec<f32> = ts.iter().copied().filter(|ms| *ms <= 8.0).collect();
            let upper: Vec<Pos2> = kn
                .iter()
                .map(|ms| m.p(xt(*ms), ys(slow(*ms) + law::knock_st(&e, *ms))))
                .collect();
            let lower: Vec<Pos2> = kn.iter().map(|ms| m.p(xt(*ms), ys(slow(*ms)))).collect();
            b.between(&upper, &lower, with_alpha(p.knock, 0.55));
            b.polyline(&upper, 1.6 * k, p.knock);
        }
        let red: Vec<Pos2> = ts.iter().map(|ms| m.p(xt(*ms), ys(slow(*ms)))).collect();
        b.polyline(&red, 2.6 * k, p.red);
        if live.sounding {
            let age = live.tele[tel::AGE_MS];
            if age < 800.0 {
                line(
                    b,
                    m,
                    (xt(age), y0 - 4.0),
                    (xt(age), y1),
                    1.2,
                    with_alpha(p.gl_ink, 0.6),
                );
            }
        }
        handle(b, k, drop_c, p.red, p.white, hot == Some(Grab::Drop));
        handle(b, k, time_c, p.red, p.white, hot == Some(Grab::Time));
        // The legend, the caption, the title and its facts.
        let drop = if e.pitch_st > 0.05 {
            tf(
                "face.gravis.drop_legend",
                &[
                    ("st", &signed(e.pitch_st, 1)),
                    ("ms", &format!("{:.0}", e.pitch_ms)),
                ],
            )
        } else {
            t("face.gravis.drop_none")
        };
        let knock = law::knock_st(&e, 0.0);
        let knock = if knock > 0.05 {
            tf("face.gravis.knock_legend", &[("st", &signed(knock, 1))])
        } else {
            t("face.gravis.knock_none")
        };
        let (drop, knock) = (nb_units(&drop), nb_units(&knock));
        let x = legend(b, s, m, p, x0, p.red, &drop);
        legend(b, s, m, p, x, p.knock, &knock);
        let cap = t("face.gravis.hit_caption");
        put(
            b,
            s,
            m,
            sans(11.0, p.gl_dim, false),
            (x0, GY0 + 38.0),
            440.0,
            Align2::LEFT_CENTER,
            &cap,
        );
        let facts = tf("face.gravis.hit_facts", &[("now", &note_hz(note, gs.a4))]);
        title(b, s, m, p, "face.gravis.hit_title", &facts);
        face.hits.read("drop", drop);
        face.hits.read("knock", knock);
        face.hits.read("facts", facts);
    });
    face.hit = hit;
}

// ---- the Synth: the filter and the wave through it -------------------------------------------

/// The filter's curve over `hs` (Hz) as runs of board points: a run ends where the curve
/// falls under the glass's floor (it is not drawn along the edge) and the top lets the
/// resonance's peak rise into the legend's room.
fn runs(
    curve: impl Fn(f32) -> f32,
    xh: impl Fn(f32) -> f32,
    yd: impl Fn(f32) -> f32,
    m: &Map,
) -> Vec<Vec<Pos2>> {
    let mut out: Vec<Vec<Pos2>> = Vec::new();
    let mut run: Vec<Pos2> = Vec::new();
    for i in 0..=240 {
        let hz = 20.0 * 1000f32.powf(i as f32 / 240.0);
        let d = curve(hz);
        if d > -48.0 {
            run.push(m.p(xh(hz), yd(d.min(34.0))));
        } else if run.len() > 1 {
            out.push(std::mem::take(&mut run));
        } else {
            run.clear();
        }
    }
    if run.len() > 1 {
        out.push(run);
    }
    out
}

/// What the synth sounds like, on one axis of hertz and one of dB: the wave's harmonics
/// through the filter (as it stands now while a note plays — the envelope, the key and the
/// accent in it — else A1 through the filter as set), the filter as set in blue with its
/// handle (across the cutoff, up the resonance, one undo step), the filter now in red; the
/// accent sweep's switch and its charge.
#[allow(clippy::too_many_arguments)]
pub(super) fn filter(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    face: &mut Face,
    track: TrackId,
    spec: &NativeSpec,
    gs: &GravisSettings,
    live: &Live,
    night: f32,
) {
    use crate::views::inst::bass::synth::response_db;
    use cantus_dsp::gravis::filter::DiodeCal;
    let k = m.k;
    let sy = &gs.synth;
    let inner = with_brush(ui.painter(), |b| {
        glass_frame(b, m, p, (GX0, GY0, GX1, GY1), (0.4, 0.5, 0.6), night)
    });
    face.hits.glass = inner;
    let (x0, x1, y0, y1) = (48.0, 1010.0, GY0 + 50.0, GY1 - 24.0);
    let ln1000 = 1000f32.ln();
    let xh = |hz: f32| x0 + (hz.max(1.0) / 20.0).ln() / ln1000 * (x1 - x0);
    let yd = |d: f32| y0 + (24.0 - d.max(-48.0)) / 72.0 * (y1 - y0);
    let kind = spec.get("syn.filter").round().clamp(0.0, 3.0) as usize;
    let (cutoff, reso, comp) = (
        spec.get("syn.cutoff"),
        spec.get("syn.reso"),
        spec.get("syn.bass_comp"),
    );
    let cal = DiodeCal::compute();
    let set = |hz: f32| response_db(kind, hz, cutoff, reso, comp, &cal);
    // The filter now: the engine's cutoff, the accent's resonance on an accented note.
    let tele = &live.tele;
    let accented = live.sounding && tele[tel::VELOCITY] >= sy.accent_vel;
    let now = (live.sounding && tele[tel::CUTOFF] > 0.0).then(|| {
        let q = if accented {
            (reso + 0.15 * sy.accent).min(1.0)
        } else {
            reso
        };
        (tele[tel::CUTOFF], q)
    });
    // The handle on the set curve at the cutoff.
    let hc = m.p(xh(cutoff), yd(set(cutoff).min(34.0)));
    let r = reach(m, hc);
    let id = egui::Id::new(("gravis-synth-handle", track.0));
    let resp = ui.interact(r, id, Sense::click_and_drag());
    tip(
        ui,
        &resp,
        &name_of(spec, "syn.cutoff"),
        "face.gravis.filter_tip",
    );
    let (sx0, sx1) = (m.p(x0, 0.0).x, m.p(x1, 0.0).x);
    if resp.drag_started() {
        let from = ui
            .input(|i| i.pointer.press_origin())
            .or(resp.interact_pointer_pos())
            .unwrap_or(hc);
        face.grab = Some(Grab::Filter);
        face.grab_at = from - hc;
    }
    if resp.dragged() && face.grab == Some(Grab::Filter) {
        if let Some(q) = resp.interact_pointer_pos() {
            let f = ((q.x - face.grab_at.x - sx0) / (sx1 - sx0).max(1.0)).clamp(0.0, 1.0);
            let hz = (20.0 * 1000f32.powf(f)).clamp(20.0, 20_000.0);
            let q = (reso - resp.drag_delta().y / (m.s(y1 - y0) * 0.8)).clamp(0.0, 1.0);
            let cmd = |key: &str, value: f32| cantus_core::Command::SetInstrumentValue {
                track,
                key: key.into(),
                value,
            };
            app.exec_merging(
                cantus_core::Command::Batch {
                    label_key: "cmd.set_instrument_value".into(),
                    commands: vec![cmd("syn.cutoff", hz), cmd("syn.reso", q)],
                },
                cantus_core::MergeKey::of(&("gravis-filter", track.0)),
            );
        }
    }
    if resp.drag_stopped() {
        face.grab = None;
        app.end_gesture();
    }
    if resp.double_clicked() {
        reset(app, track, spec, "syn.cutoff");
        reset(app, track, spec, "syn.reso");
    }
    face.hits.note("handle.filter", r);
    let hot = face.grab == Some(Grab::Filter) || resp.hovered();
    // The accent sweep's switch, after its word on the caption's line.
    let ctx = ui.ctx().clone();
    let word = name_of(spec, "syn.accent_sweep");
    let ww = tw(&ctx, s, m, &sans(11.0, p.gl_dim, false), Src::Str(&word));
    let bx = x0 + ww + 9.0;
    let bat = m.r(bx, GY0 + 27.5, 26.0, 14.0);
    let on = spec.get("syn.accent_sweep") > 0.5;
    let sid = egui::Id::new(("gravis-synth-sweep", track.0));
    let sw = super::press(
        ui,
        sid,
        bat.expand(3.0 * k),
        &word,
        &t("face.gravis.sweep_tip"),
    );
    if sw.clicked() {
        app.set_inst_value(track, "syn.accent_sweep", if on { 0.0 } else { 1.0 }, false);
    }
    face.hits.note("syn.accent_sweep", bat);
    // The harmonics heard: the wave's, through the filter now (or as set, for A1).
    let note = note_of(live);
    let f0 = if live.sounding && tele[tel::F0] > 0.0 {
        tele[tel::F0]
    } else {
        cantus_dsp::gravis::voice::hz(33.0, gs.a4 as f64) as f32
    };
    let (fc, q) = now.unwrap_or((cutoff, reso));
    let mut heard = Vec::with_capacity(64);
    let mut n = 1usize;
    while (n as f32) * f0 <= 20_000.0 && n <= 400 {
        let a = law::harmonic(sy.wave, sy.pw, n);
        let d = if a > 0.0 {
            20.0 * a.log10() + response_db(kind, n as f32 * f0, fc, q, comp, &cal)
        } else {
            f32::NEG_INFINITY
        };
        heard.push(d);
        n += 1;
    }
    face.hits.partials = heard.iter().take(law::PARTIALS).copied().collect();
    let painter = ui.painter_at(inner);
    with_brush(&painter, |b| {
        let grid = p.gl_grid;
        for (hz, lab) in [
            (50.0f32, "50"),
            (100.0, "100"),
            (200.0, "200"),
            (500.0, "500"),
            (1000.0, "1k"),
            (2000.0, "2k"),
            (5000.0, "5k"),
            (10_000.0, "10k"),
            (20_000.0, "20\u{a0}kHz"),
        ] {
            line(b, m, (xh(hz), y0), (xh(hz), y1), 1.0, grid);
            let align = if hz >= 20_000.0 {
                Align2::RIGHT_CENTER
            } else {
                Align2::CENTER_CENTER
            };
            put(
                b,
                s,
                m,
                mono(11.0, p.gl_dim),
                (xh(hz), y1 + 16.0),
                60.0,
                align,
                lab,
            );
        }
        for d in [24.0f32, 0.0, -24.0, -48.0] {
            line(b, m, (x0, yd(d)), (x1, yd(d)), 1.0, grid);
            let word = if d == 0.0 {
                "0\u{a0}dB".to_string()
            } else {
                signed(d, 0)
            };
            put(
                b,
                s,
                m,
                sans(11.0, p.gl_dim, false),
                (x0 - 6.0, yd(d) + 4.0),
                40.0,
                Align2::RIGHT_CENTER,
                &word,
            );
        }
        for (i, d) in heard.iter().enumerate() {
            if *d > -47.5 {
                let x = xh((i + 1) as f32 * f0);
                let w = if i < 11 { 3.0 } else { 1.8 };
                b.segment(
                    m.p(x, yd(d.min(34.0))),
                    m.p(x, y1),
                    w * k,
                    with_alpha(p.blue, 0.8),
                    false,
                );
            }
        }
        for run in runs(set, xh, yd, m) {
            b.polyline(&run, 2.4 * k, p.blue);
        }
        if let Some((fc, q)) = now {
            let live_curve = |hz: f32| response_db(kind, hz, fc, q, comp, &cal);
            for run in runs(live_curve, xh, yd, m) {
                b.polyline(&run, 2.4 * k, p.red);
            }
        }
        handle(b, k, hc, p.blue, p.white, hot);
        // The legend: the filter as set, and now.
        let mut hz = String::new();
        crate::views::inst::frame::write_readout(cutoff, "Hz", &mut hz);
        let set_word = nb_units(&tf(
            "face.gravis.set_legend",
            &[("hz", &hz), ("pct", &format!("{:.0}", reso * 100.0))],
        ));
        let x = legend(b, s, m, p, x0, p.blue, &set_word);
        if now.is_some() {
            legend(b, s, m, p, x, p.red, &t("face.gravis.now_legend"));
        }
        face.hits.read("set", set_word);
        // The accent sweep: its word, its switch, its charge now.
        put(
            b,
            s,
            m,
            sans(11.0, p.gl_dim, false),
            (x0, GY0 + 38.0),
            ww + 4.0,
            Align2::LEFT_CENTER,
            &word,
        );
        let (fill, edge, knob) = if on {
            (mix(p.gl, p.blue, 0.35), p.blue, bx + 19.0)
        } else {
            (p.gl_grid, p.gl_dim, bx + 7.0)
        };
        b.rrect(bat, 7.0 * k, Fill::Solid(fill));
        b.rrect_stroke(bat, 7.0 * k, 1.2 * k, edge);
        b.circle(m.p(knob, GY0 + 34.5), 4.8 * k, Fill::Solid(p.gl_ink));
        if sw.has_focus() {
            crate::kit::focus_ring(b, bat, 7.0 * k, s);
        }
        let sweep = if live.sounding {
            tele[tel::SWEEP].clamp(0.0, 1.0)
        } else {
            0.0
        };
        b.rrect(
            m.r(bx + 36.0, GY0 + 31.0, 110.0, 7.0),
            3.5 * k,
            Fill::Solid(p.gl_grid),
        );
        if sweep > 0.0 {
            b.rrect(
                m.r(bx + 36.0, GY0 + 31.0, (110.0 * sweep).max(7.0), 7.0),
                3.5 * k,
                Fill::Solid(p.red),
            );
        }
        let pct = nb(&format!("{:.0} %", sweep * 100.0));
        put(
            b,
            s,
            m,
            mono(11.0, p.gl_ink),
            (bx + 154.0, GY0 + 38.5),
            50.0,
            Align2::LEFT_CENTER,
            &pct,
        );
        // The title and its facts: when the curve in red is, or what the bars are at rest.
        let facts = match now {
            Some((fc, _)) => {
                let mut hz = String::new();
                crate::views::inst::frame::write_readout(fc, "Hz", &mut hz);
                let key = if accented {
                    "face.gravis.filter_facts_accent"
                } else {
                    "face.gravis.filter_facts"
                };
                let age = tele[tel::AGE_MS].max(0.0);
                tf(
                    key,
                    &[
                        ("ms", &format!("{age:.0}")),
                        ("note", &crate::views::inst::bass::note_name(note)),
                        ("hz", &hz),
                    ],
                )
            }
            None => tf(
                "face.gravis.filter_rest",
                &[("note", &crate::views::inst::bass::note_name(note))],
            ),
        };
        let facts = nb_units(&facts);
        title(b, s, m, p, "face.gravis.filter_title", &facts);
        face.hits.read("facts", facts);
    });
}
