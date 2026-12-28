//! Fluctus's three cards under the glass, with no titles — names on one line, rings on one
//! axis, wells on one line: Depth, the hero, and Smoothing; the cycle, what starts it and
//! where it listens; Offset and Output (`tools/design/r51polish/fluctus.py`, `controls`).

use super::parts::{cap, card, keys, reading, Keys, Mark, Pen, Place};
use super::strip::well_param;
use super::Editor;
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State as Look, Style};
use crate::views::fx::board::{self as bd, Words};
use crate::views::fx::host::{FxHost, KeySource, KeyTarget};
use crate::views::fx::{board_parts as parts, controls, frame, modfx};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The three cards.
const CARDS: [Place; 3] = [
    (16.0, 444.0, 330.0, 160.0),
    (354.0, 444.0, 446.0, 160.0),
    (808.0, 444.0, 176.0, 160.0),
];
/// The names' baseline, the rings' axis, the wells' top and height.
const NAME: f32 = 466.0;
const AXIS: f32 = 520.0;
const WELL: (f32, f32) = (574.0, 22.0);
/// A ring's cell: its top and height, from a little over its name to its well's foot.
const CELL: (f32, f32) = (450.0, 148.0);
/// The middle column: its left end and width.
const X: f32 = 370.0;
const W: f32 = 286.0;

/// A ring: its parameter and name, where it stands, and how it reads.
struct Ring {
    key: &'static str,
    label: &'static str,
    /// Its centre's x and its cap's radius, half its cell's width.
    at: (f32, f32, f32),
    /// Its name's size and track, its value's size.
    words: (f32, f32, f32),
    /// The ring round the cap: how far out, and how wide.
    round: (f32, f32),
    /// Where the modulation's rings start: inside the hero's ring, outside a small one's,
    /// four points clear of the name.
    marks: f32,
    well: fn(Rect, &Style) -> Rect,
    /// Where its arc starts.
    from: f32,
    read: fn(f32, &mut String),
}

const DEPTH: Ring = Ring {
    key: "depth",
    label: "fx.fluctus.depth",
    at: (112.0, 37.0, 66.0),
    words: (13.0, 0.16, 14.0),
    round: (8.0, 5.0),
    marks: 35.75,
    well: hero_well,
    from: 0.0,
    read: modfx::pct_pill,
};
const SMOOTH: Ring = Ring {
    key: "smooth",
    label: "fx.fluctus.smooth",
    at: (260.0, 27.0, 48.0),
    words: (11.5, 0.12, 13.0),
    round: (6.0, 3.6),
    marks: 38.0,
    well: small_well,
    from: 0.0,
    read: modfx::ms_pill,
};
const OFFSET: Ring = Ring {
    key: "offset",
    label: "fx.fluctus.offset",
    at: (728.0, 27.0, 48.0),
    read: modfx::pct_pill,
    ..SMOOTH
};
const OUTPUT: Ring = Ring {
    key: "out",
    label: "fx.fluctus.out",
    at: (896.0, 27.0, 48.0),
    from: 0.5,
    read: parts::db_readout,
    ..SMOOTH
};

/// A well `w` wide in a ring's cell on screen.
fn well_in(cell: Rect, w: f32) -> Rect {
    let k = cell.height() / CELL.1;
    let y = cell.top() + (WELL.0 - CELL.0) * k;
    let min = pos2(cell.center().x - w * 0.5 * k, y);
    Rect::from_min_size(min, vec2(w, WELL.1) * k)
}

fn hero_well(cell: Rect, _s: &Style) -> Rect {
    well_in(cell, 92.0)
}

fn small_well(cell: Rect, _s: &Style) -> Rect {
    well_in(cell, 72.0)
}

/// The three cards with everything on them.
pub(super) fn row(
    host: &mut dyn FxHost,
    ed: &mut Editor,
    ui: &mut egui::Ui,
    pen: Pen<'_>,
    cb: f32,
) {
    with_brush(ui.painter(), |b| {
        for r in CARDS {
            card(b, pen, r);
        }
    });
    ed.hits.depth = ring(host, ui, pen, &DEPTH);
    ed.hits.smooth = ring(host, ui, pen, &SMOOTH);
    ed.hits.offset = ring(host, ui, pen, &OFFSET);
    ed.hits.out = ring(host, ui, pen, &OUTPUT);
    lengths(host, ed, ui, pen, cb);
    let audio = triggers(host, ed, ui, pen);
    listens(host, ed, ui, pen, audio);
}

/// The ring `q` as the kit's cell, painted as the board paints it; its cell on screen.
fn ring(host: &mut dyn FxHost, ui: &mut egui::Ui, pen: Pen<'_>, q: &Ring) -> Rect {
    let rect = pen.m.r(q.at.0 - q.at.2, CELL.0, 2.0 * q.at.2, CELL.1);
    let paint = |b: &mut Brush, cell: Rect, s: &Style, st: Look, l: &CellLook<'_>| {
        // The style as the cell gives it.
        let pen = Pen {
            s,
            m: pen.m,
            p: pen.p,
        };
        face(b, pen, q, cell, st, l);
    };
    bd::knob(ui, pen.s, host, q.key, &q.read, rect, q.well, &paint);
    rect
}

/// A ring's whole cell: its name, the value as a ring of light round its cap, its well.
fn face(b: &mut Brush, pen: Pen<'_>, q: &Ring, cell: Rect, st: Look, l: &CellLook<'_>) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let (m, p) = (pen.m, pen.p);
    let k = m.k;
    let (cx, r, half) = q.at;
    let (size, track, digits) = q.words;
    let mid = Align2::CENTER_CENTER;
    let wide = 2.0 * half + 12.0;
    let ink = if st.disabled { p.dim } else { p.label };
    cap(b, pen, (cx, NAME), wide, mid, (size, track), ink, q.label);
    let c = m.p(cx, AXIS);
    let (out, w) = q.round;
    let at = (r + out) * k;
    b.arc(c, at, part::ang(0.0), part::ang(1.0), w * k, p.track, true);
    if (kl.value - q.from).abs() > 1e-3 {
        let a = part::ang(kl.value.min(q.from));
        let z = part::ang(kl.value.max(q.from));
        parts::bloom_arc(b, c, at, a, z, p.acc, p.glow, k);
        let ink = if st.disabled { p.dim } else { p.acc };
        b.arc(c, at, a, z, w * k, ink, true);
    }
    if q.from > 0.0 {
        // Its rest.
        let a = part::ang(q.from);
        let far = r + out + w * 0.5;
        let (i, o) = (
            part::at(c, (far + 2.0) * k, a),
            part::at(c, (far + 5.0) * k, a),
        );
        b.segment(i, o, 1.4 * k, p.dim, true);
    }
    dish(b, pen, c, r, kl.value);
    if st.hovered || st.active {
        b.circle_stroke(c, (r + 1.2) * k, k, with_alpha(p.acc, 0.7));
    }
    reading(b, pen, (q.well)(cell, pen.s), st, l.value, digits);
    bd::marks(b, c, q.marks * k, pen.s, st, l);
}

/// The cap: dark satin, a shallow dish in it, one white dot.
fn dish(b: &mut Brush, pen: Pen<'_>, c: Pos2, r: f32, v: f32) {
    let (p, k) = (pen.p, pen.m.k);
    let body = p.body;
    part::round_shadow(b, c, r * k, (r * 0.08 + 1.5) * k, p.black, 0.55);
    let satin = [
        (0.0, mix(body, p.white, 0.30)),
        (0.5, mix(body, p.white, 0.05)),
        (1.0, mix(body, p.black, 0.55)),
    ];
    b.circle(c, r * k, Fill::Stops(&satin));
    b.circle_stroke(c, (r - 0.5) * k, k, with_alpha(p.black, 0.75));
    // The light pools in the upper half of the dish.
    let hollow = [
        (0.0, mix(body, p.white, 0.24)),
        (0.5, mix(body, p.white, 0.03)),
        (1.0, mix(body, p.black, 0.28)),
    ];
    let inner = r * 0.86;
    b.circle(c, inner * k, Fill::Stops(&hollow));
    let light = [0.30, 0.02, 0.0].map(|alpha| with_alpha(p.white, alpha));
    parts::rim(b, c, inner * k, k, light);
    let dot = part::at(c, r * 0.60 * k, part::ang(v));
    let shade = with_alpha(p.black, 0.55);
    b.dot(dot + vec2(0.0, 0.8 * k), (r * 0.105).max(3.0) * k, shade);
    b.dot(dot, (r * 0.10).max(2.8) * k, p.white);
}

// ---- the cycle ---------------------------------------------------------------------------

/// The cycle's lengths offered as keys (indices into the note values) and their words.
const LENGTHS: [(f32, Mark); 5] = [
    (14.0, Mark::Str("1/16")),
    (11.0, Mark::Str("1/8")),
    (8.0, Mark::Str("1/4")),
    (5.0, Mark::Str("1/2")),
    (3.0, Mark::Key("fluctus.bar")),
];

/// What starts the cycle, by the `trigger` parameter's value (ADR 0196).
const TRIGGERS: [Mark; 3] = [
    Mark::Key("fluctus.trigger.0"),
    Mark::Key("fluctus.trigger.1"),
    Mark::Key("fluctus.trigger.2"),
];

/// The cycle's time at the song's tempo: "484 ms at 124 BPM", its note value before it when
/// the keys do not hold it ("1/4D · 726 ms at 124 BPM").
pub(super) fn cycle_time(off_keys: Option<&str>, ms: f32, bpm: f32, out: &mut String) {
    if let Some(word) = off_keys {
        let _ = write!(out, "{word} \u{b7} ");
    }
    let mut words = frame::tr("fluctus.at_time").split("{}");
    out.push_str(words.next().unwrap_or(""));
    let _ = write!(out, "{ms:.0}");
    out.push_str(words.next().unwrap_or(""));
    let whole = (bpm - bpm.round()).abs() < 0.05;
    let _ = write!(out, "{bpm:.*}", if whole { 0 } else { 1 });
    out.push_str(words.next().unwrap_or(""));
}

/// The cycle's length as keys — one off them lights none — and its time.
fn lengths(host: &mut dyn FxHost, ed: &mut Editor, ui: &mut egui::Ui, pen: Pen<'_>, cb: f32) {
    let (m, p) = (pen.m, pen.p);
    let div = host.spec().get("div").round();
    let on = LENGTHS.iter().position(|(v, _)| *v == div);
    ed.buf.clear();
    let off_keys = on.is_none().then(|| modfx::div_word_of(div));
    cycle_time(off_keys, ed.span_ms(cb), ed.tempo, &mut ed.buf);
    with_brush(ui.painter(), |b| {
        let left = Align2::LEFT_CENTER;
        let name = "fluctus.card.cycle";
        cap(b, pen, (X, NAME), 90.0, left, (11.5, 0.12), p.label, name);
        let words = Words::new(11.0, p.dim).weight(Weight::Medium);
        let at = (X + W, NAME);
        let end = Align2::RIGHT_CENTER;
        words.put(b, pen.s, m, at, W - 94.0, end, Src::Str(&ed.buf));
    });
    let q = Keys {
        id: "fluctus-length",
        at: (X, 475.0, W, 28.0),
        widths: &[51.0, 51.0, 51.0, 51.0, 82.0],
        marks: &LENGTHS.map(|(_, mark)| mark),
        on,
        size: 11.5,
        glass: false,
    };
    let (picked, resps) = keys(ui, pen, &q, &mut ed.hits.lengths);
    let name = frame::tr("fx.fluctus.div");
    let mut learnt = false;
    for r in &resps {
        learnt |= controls::stepped_offer(ui, pen.s, host, "div", name, r);
    }
    // What the length is (r51 integration, fd4939f16) and, on the polished face, how long it
    // lasts now.
    if resps.iter().any(|r| r.hovered()) {
        let said = format!("{} · {}", frame::tr("fluctus.length_tip"), ed.buf);
        hint::set_text(ui.ctx(), name, &said, Caps::NONE);
    }
    if let (Some(i), false) = (picked, learnt) {
        if on != Some(i) {
            host.set("div", LENGTHS[i].0, None);
        }
    }
}

/// What starts the cycle (ADR 0196), and the level a hit needs; whether it is *Audio*.
fn triggers(host: &mut dyn FxHost, ed: &mut Editor, ui: &mut egui::Ui, pen: Pen<'_>) -> bool {
    let p = pen.p;
    let now = host.spec().get("trigger").round().clamp(0.0, 2.0) as usize;
    let audio = now == 2;
    with_brush(ui.painter(), |b| {
        let (left, end) = (Align2::LEFT_CENTER, Align2::RIGHT_CENTER);
        let name = "fx.fluctus.trigger";
        cap(b, pen, (X, 526.0), 150.0, left, (11.5, 0.12), p.label, name);
        let ink = if audio { p.label } else { p.dim };
        let name = "fx.fluctus.thresh";
        cap(b, pen, (X + W, 526.0), 130.0, end, (11.5, 0.06), ink, name);
    });
    let q = Keys {
        id: "fluctus-trigger",
        at: (X, 535.0, 192.0, 28.0),
        widths: &[64.0; 3],
        marks: &TRIGGERS,
        on: Some(now),
        size: 11.5,
        glass: false,
    };
    let (picked, resps) = keys(ui, pen, &q, &mut ed.hits.triggers);
    let name = frame::tr("fx.fluctus.trigger");
    let mut learnt = false;
    for r in &resps {
        learnt |= controls::stepped_offer(ui, pen.s, host, "trigger", name, r);
    }
    if resps.iter().any(|r| r.hovered()) {
        hint::set_text(ui.ctx(), name, frame::tr("fluctus.trigger_tip"), Caps::NONE);
    }
    if let (Some(i), false) = (picked, learnt) {
        if i != now {
            host.set("trigger", i as f32, None);
        }
    }
    let r = pen.m.r(X + W - 82.0, 535.0, 82.0, 28.0);
    ed.hits.thresh = r;
    let idle = (!audio).then_some("fluctus.thresh.idle");
    let read: controls::Pill<'_> = &parts::db_readout;
    well_param(host, ui, pen, ("thresh", read), r, 13.0, idle);
    if audio && ui.rect_contains_pointer(r) && !ui.input(|i| i.pointer.any_down()) {
        let name = frame::tr("fx.fluctus.thresh");
        hint::set_text(ui.ctx(), name, frame::tr("fluctus.thresh_tip"), Caps::NONE);
    }
    audio
}

/// Where *Audio* listens: its field, always there; out of use, dim and not to be clicked in
/// the other two.
const FIELD: Place = (X, 572.0, W, 24.0);

/// The field: any strip of the desk in Cantus, or the plug-in's sidechain input in another
/// DAW. The host's answer is kept until its revision moves.
fn listens(host: &mut dyn FxHost, ed: &mut Editor, ui: &mut egui::Ui, pen: Pen<'_>, audio: bool) {
    let rev = host.revision();
    if ed.key.as_ref().is_none_or(|(r, _)| *r != rev) {
        ed.key = Some((rev, host.key_source()));
    }
    let r = pen.m.r(FIELD.0, FIELD.1, FIELD.2, FIELD.3);
    ed.hits.source = r;
    let source = ed.key.as_ref().and_then(|(_, k)| k.as_ref());
    if let (Some(KeySource::Switch(on)), true) = (source, audio) {
        switch(host, ui, pen, *on);
        return;
    }
    let own = frame::tr("fluctus.listen_own");
    let shown = match source {
        Some(KeySource::Strips {
            current: Some(_),
            label,
            ..
        }) => label.as_str(),
        Some(KeySource::Switch(true)) => frame::tr("fluctus.listen_side"),
        _ => own,
    };
    let id = ui.id().with("fluctus-listen");
    // The list's own word for it: `controls::list` closes the field under this id.
    let open_id = id.with("open");
    let name = frame::tr("fluctus.trigger.2");
    let (
        true,
        Some(KeySource::Strips {
            current, options, ..
        }),
    ) = (audio, source)
    else {
        ui.data_mut(|d| d.remove::<bool>(open_id));
        let resp = ui.interact(r, id, Sense::hover());
        let st = Look {
            disabled: true,
            ..Look::REST
        };
        with_brush(ui.painter(), |b| field(b, pen, r, shown, st));
        if resp.hovered() {
            let why = if audio {
                "fluctus.listen_tip"
            } else {
                "fluctus.listen.idle"
            };
            hint::set_text(ui.ctx(), name, frame::tr(why), Caps::NONE);
        }
        return;
    };
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    let resp = ui.interact(r, id, Sense::click());
    crate::kit::widgets::say_drop_down(&resp, || format!("{name}: {shown}"));
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(open_id, open));
    }
    if resp.hovered() {
        let caps = Caps {
            menu: true,
            ..Caps::NONE
        };
        hint::set_text(ui.ctx(), name, frame::tr("fluctus.listen_tip"), caps);
    }
    let st = Look::of(&resp, open);
    with_brush(ui.painter(), |b| field(b, pen, r, shown, st));
    if !open {
        return;
    }
    let anchor = controls::Anchor {
        at: r.left_bottom(),
        field: r,
    };
    let mut items = vec![frame::radio(Src::Str(own), current.is_none())];
    items.extend(
        options
            .iter()
            .map(|(sid, text)| frame::radio(Src::Str(text), *current == Some(*sid))),
    );
    if let Some(i) = controls::list(ui, pen.s, id, anchor, W, &items) {
        let target = if i == 0 {
            None
        } else {
            options.get(i - 1).map(|o| o.0)
        };
        host.set_key_source(KeyTarget::Strip(target));
    }
}

/// The plug-in's sidechain input, on or off: two keys in the field's place.
fn switch(host: &mut dyn FxHost, ui: &mut egui::Ui, pen: Pen<'_>, on: bool) {
    let q = Keys {
        id: "fluctus-listen",
        at: FIELD,
        widths: &[W * 0.5; 2],
        marks: &[
            Mark::Key("fluctus.listen_own"),
            Mark::Key("fluctus.listen_side"),
        ],
        on: Some(usize::from(on)),
        size: 11.5,
        glass: false,
    };
    let (picked, resps) = keys(ui, pen, &q, &mut []);
    if resps.iter().any(|r| r.hovered()) {
        let name = frame::tr("fluctus.trigger.2");
        hint::set_text(ui.ctx(), name, frame::tr("fluctus.listen_tip"), Caps::NONE);
    }
    if let Some(i) = picked {
        if (i == 1) != on {
            host.set_key_source(KeyTarget::Switch(i == 1));
        }
    }
}

/// The field itself: a well with the name in it and the chevron of a list.
fn field(b: &mut Brush, pen: Pen<'_>, r: Rect, shown: &str, st: Look) {
    let (m, p) = (pen.m, pen.p);
    let k = m.k;
    let edge = if (st.hovered || st.lit) && !st.disabled {
        p.acc
    } else {
        p.well_edge
    };
    parts::well(b, r, p.well, edge, pen.lip(), k);
    let (ink, sign) = if st.disabled {
        (p.dim, p.dim)
    } else {
        (p.ink, p.label)
    };
    let words = Words::new(12.0, ink).weight(Weight::Medium);
    let at = (X + 12.0, WELL.0 + 14.2);
    words.put(
        b,
        pen.s,
        m,
        at,
        W - 44.0,
        Align2::LEFT_CENTER,
        Src::Str(shown),
    );
    let (vx, vy) = (X + W - 15.0, WELL.0 + 8.0);
    let chevron = [m.p(vx - 5.0, vy), m.p(vx, vy + 5.0), m.p(vx + 5.0, vy)];
    b.polyline(&chevron, 1.6 * k, sign);
    if st.focused {
        focus_ring(b, r, 3.5 * k, pen.s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{set_thread_locale, Locale};

    /// The cycle's time in both languages; a length off the keys says which it is, dotted
    /// as the reader's language writes it.
    #[test]
    fn the_cycles_time_is_said_in_the_readers_language() {
        let say = |off: Option<&str>, ms: f32, bpm: f32| {
            let mut out = String::new();
            cycle_time(off, ms, bpm, &mut out);
            out
        };
        set_thread_locale(Locale::En);
        assert_eq!(say(None, 483.9, 124.0), "484 ms at 124 BPM");
        let dotted = modfx::div_word_of(6.0);
        assert_eq!(
            say(Some(dotted), 725.8, 124.0),
            "1/4D \u{b7} 726 ms at 124 BPM"
        );
        assert_eq!(say(None, 481.9, 124.5), "482 ms at 124.5 BPM");
        set_thread_locale(Locale::Es);
        let dotted = modfx::div_word_of(6.0);
        assert_eq!(
            say(Some(dotted), 725.8, 124.0),
            "1/4P \u{b7} 726 ms a 124 BPM"
        );
        set_thread_locale(Locale::En);
    }

    /// Every name keeps four points clear of its ring and of the modulation's.
    #[test]
    fn the_modulations_rings_stand_clear_of_names_and_wells() {
        for q in [&DEPTH, &SMOOTH, &OFFSET, &OUTPUT] {
            let (_, r, _) = q.at;
            let (out, w) = q.round;
            let value = r + out + w * 0.5;
            // One ring of modulation: three points out, two wide (`knob::paint_rings`).
            let first = q.marks + 4.0;
            let most = value.max(first);
            assert!(AXIS - most >= NAME + 4.0, "{}: under its name", q.key);
            // The arcs' lowest point: their ends, an eighth of a turn under the axis.
            let low = AXIS + most * std::f32::consts::FRAC_1_SQRT_2;
            assert!(low + 4.0 <= WELL.0, "{}: over its well", q.key);
            let inside = first <= r + out - w * 0.5;
            assert!(inside || q.marks + 2.0 >= value, "{}: off its arc", q.key);
        }
    }
}
