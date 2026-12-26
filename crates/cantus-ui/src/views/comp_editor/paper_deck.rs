//! Paper and needle's controls (`paper.rs`): the FET face's Dynamics and Time, the third
//! unit's Style and its engine, the Key and the Output — every control of the classic face,
//! each the kit's cell or a key with its parameter's menu and learn.

use super::paper::{
    caps, foot, key_ui, knob_ui, lever, menu_ui, mono, sans, text_w, toggle_ui, write, Hue,
    KeyLook, Knob, Plus, Role2, Signed,
};
use super::*;
use crate::kit::skin::boards::ComprimoInk;
use crate::kit::skin::Weight;
use crate::views::fx::board::Map;

const MINUS_80: &str = "\u{2212}80";

/// The ratio's click stops on its log 1 … ∞ travel (1, 1.5, 2, 3, 4, 6, 8, 10, 20, ∞).
const RATIO_MARKS: [f32; 10] = [
    0.0,
    0.088_046,
    0.150_515,
    0.238_561,
    std::f32::consts::LOG10_2,
    0.389_076,
    0.451_545,
    0.5,
    0.650_515,
    1.0,
];

/// A knob of a row: `r` in radius, its well `ww` wide, its cell `cw`.
#[allow(clippy::too_many_arguments)]
const fn knob(
    key: &'static str,
    label: &'static str,
    short: &'static str,
    (cx, top): (f32, f32),
    (r, ww, cw, gap): (f32, f32, f32, f32),
    hue: Hue,
    size: f32,
    value: fn(Rect, &Style) -> Rect,
) -> Knob {
    Knob {
        key,
        label,
        short,
        cx,
        top,
        r,
        ww,
        cw,
        hero: false,
        hue,
        size,
        gap,
        drop: 0.0,
        ends: None,
        stops: None,
        value,
    }
}

// Dynamics' four stand 4 under the board's 332: THRESHOLD keeps the gap under DYNAMICS
// that its row's other heads keep over their first words (check_titles).
const THR: Knob = Knob {
    hero: true,
    ends: Some((MINUS_80, "0")),
    gap: 14.0,
    ..knob(
        "thr",
        "fx.comp.thr",
        "",
        (100.0, 336.0),
        (42.0, 84.0, 112.0, 14.0),
        Hue::Amber,
        11.5,
        foot::<84, 23, 112>,
    )
};
const RATIO: Knob = Knob {
    ends: Some(("1", "\u{221e}")),
    stops: Some(&RATIO_MARKS),
    drop: 6.0,
    ..knob(
        "ratio",
        "fx.comp.ratio",
        "",
        (198.0, 336.0),
        (26.0, 54.0, 64.0, 14.0),
        Hue::Amber,
        11.5,
        foot::<54, 21, 64>,
    )
};
const KNEE: Knob = knob(
    "knee",
    "fx.comp.knee",
    "fx.comp.knee.short",
    (268.0, 336.0),
    (21.0, 54.0, 60.0, 9.0),
    Hue::Amber,
    11.5,
    foot::<54, 21, 60>,
);
const RANGE: Knob = knob(
    "range",
    "fx.comp.range",
    "",
    (332.0, 336.0),
    (21.0, 52.0, 58.0, 9.0),
    Hue::Amber,
    11.5,
    foot::<52, 21, 58>,
);
const ATT: Knob = knob(
    "att",
    "fx.comp.att",
    "",
    (960.0, 332.0),
    (26.0, 64.0, 72.0, 9.0),
    Hue::Time,
    11.5,
    foot::<64, 21, 72>,
);
const REL: Knob = knob(
    "rel",
    "fx.comp.rel",
    "fx.comp.rel.short",
    (1040.0, 332.0),
    (26.0, 64.0, 72.0, 9.0),
    Hue::Time,
    11.5,
    foot::<64, 21, 72>,
);
const HOLD: Knob = knob(
    "hold",
    "fx.comp.hold",
    "",
    (1120.0, 332.0),
    (21.0, 54.0, 60.0, 9.0),
    Hue::Time,
    11.5,
    foot::<54, 21, 60>,
);
const LOOK: Knob = knob(
    "look",
    "fx.comp.look",
    "fx.comp.look.short",
    (1184.0, 332.0),
    (21.0, 54.0, 60.0, 9.0),
    Hue::Time,
    11.5,
    foot::<54, 21, 60>,
);
/// The engine's five, at their columns.
const ENGINE: [(&str, &str, f32); 5] = [
    ("det_rms", "fx.comp.det_rms.short", 76.0),
    ("det_fb", "fx.comp.det_fb.short", 168.0),
    ("det_prog", "fx.comp.det_prog.short", 262.0),
    ("det_dual", "fx.comp.det_dual.short", 362.0),
    ("det_curve", "fx.comp.det_curve.short", 466.0),
];
const ENGINE_LABELS: [&str; 5] = [
    "fx.comp.det_rms",
    "fx.comp.det_fb",
    "fx.comp.det_prog",
    "fx.comp.det_dual",
    "fx.comp.det_curve",
];
pub(super) const KEY_KNOBS: [Knob; 3] = [
    knob(
        "key_gain",
        "fx.comp.key_gain",
        "",
        (710.0, 550.0),
        (20.0, 54.0, 58.0, 9.0),
        Hue::Amber,
        11.5,
        foot::<54, 21, 58>,
    ),
    knob(
        "key_hpf",
        "fx.comp.key_hpf.short",
        "",
        (772.0, 550.0),
        (20.0, 46.0, 58.0, 9.0),
        Hue::Amber,
        11.5,
        foot::<46, 21, 58>,
    ),
    knob(
        "link",
        "fx.comp.link",
        "fx.comp.link.short",
        (836.0, 550.0),
        (20.0, 54.0, 58.0, 9.0),
        Hue::Amber,
        11.5,
        foot::<54, 21, 58>,
    ),
];
const OUT_KNOBS: [Knob; 5] = [
    knob(
        "makeup",
        "fx.comp.makeup",
        "fx.comp.makeup.short",
        (928.0, 550.0),
        (23.0, 56.0, 60.0, 6.0),
        Hue::Out,
        11.5,
        foot::<56, 21, 60>,
    ),
    knob(
        "dry",
        "fx.comp.dry",
        "",
        (990.0, 550.0),
        (20.0, 56.0, 60.0, 12.0),
        Hue::Out,
        11.5,
        foot::<56, 21, 60>,
    ),
    knob(
        "mix",
        "fx.comp.mix",
        "",
        (1052.0, 550.0),
        (20.0, 56.0, 60.0, 12.0),
        Hue::Out,
        11.5,
        foot::<56, 21, 60>,
    ),
    knob(
        "in_gain",
        "fx.comp.in_gain",
        "",
        (1122.0, 550.0),
        (20.0, 56.0, 60.0, 12.0),
        Hue::Out,
        11.5,
        foot::<56, 21, 60>,
    ),
    knob(
        "out_gain",
        "fx.comp.out_gain",
        "",
        (1190.0, 550.0),
        (20.0, 56.0, 60.0, 12.0),
        Hue::Out,
        11.5,
        foot::<56, 21, 60>,
    ),
];

// ---- pills -----------------------------------------------------------------------------

fn db1(v: f32, b: &mut String) {
    let _ = write!(b, "{} dB", Signed(v, 1));
}

fn db0(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.0} dB");
}

fn db_plus(v: f32, b: &mut String) {
    let _ = write!(b, "{} dB", Plus(v));
}

fn pct(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0} %", v * 100.0);
}

/// `2.0 ms`, `140 ms`, `1.20 s`; under a millisecond, two decimals.
fn msec(v: f32, b: &mut String) {
    let _ = if v >= 1_000.0 {
        write!(b, "{:.2} s", v / 1_000.0)
    } else if v >= 10.0 {
        write!(b, "{v:.0} ms")
    } else if v >= 1.0 {
        write!(b, "{v:.1} ms")
    } else {
        write!(b, "{v:.2} ms")
    };
}

fn look_ms(v: f32, b: &mut String) {
    if v <= 0.005 {
        b.push_str(frame::tr("comp.off"));
    } else {
        msec(v, b);
    }
}

fn dry_db(v: f32, b: &mut String) {
    if v <= cantus_dsp::comprimo::DRY_OFF_DB + 0.05 {
        b.push_str(frame::tr("comp.off"));
    } else {
        db1(v, b);
    }
}

// ---- the FET face ------------------------------------------------------------------------

/// Dynamics: Threshold the hero (the line on the history and the point on the curve),
/// Ratio with its click stops (Shift: free), Knee, Range; the oversampling's three keys.
pub(super) fn dynamics(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
) {
    let (r, out) = knob_ui(ui, s, m, p, host, &THR, None, &db1);
    st.paper.hits.thr = r;
    write(host, "thr", out.as_ref());
    // The ratio: while dragged the knob follows the pointer and the value the stops.
    let shown = st.ratio_drag.unwrap_or_else(|| host.spec().get("ratio"));
    let (r, out) = knob_ui(ui, s, m, p, host, &RATIO, Some(shown), &ratio_pill);
    st.paper.hits.ratio = r;
    if let Some(out) = out {
        if let Some(v) = out.changed {
            let free = ui.input(|i| i.modifiers.shift);
            st.ratio_drag = out.resp.dragged().then_some(v);
            host.set("ratio", if free { v } else { snap_ratio(v) }, Some("ratio"));
        }
        if out.done {
            st.ratio_drag = None;
            host.end_gesture();
        }
    }
    let (r, out) = knob_ui(ui, s, m, p, host, &KNEE, None, &db1);
    st.paper.hits.knee = r;
    write(host, "knee", out.as_ref());
    let (r, out) = knob_ui(ui, s, m, p, host, &RANGE, None, &db0);
    st.paper.hits.range = r;
    write(host, "range", out.as_ref());
    with_brush(ui.painter(), |b| {
        caps(11.0, p.dim, 0.06, Weight::SemiBold).put(
            b,
            s,
            m,
            (266.0, 474.0),
            150.0,
            Align2::CENTER_CENTER,
            Src::Key("fx.comp.os"),
        );
    });
    let now = host.spec().get("os").round() as usize;
    let kw = (136.0 - 6.0) / 3.0;
    let mut pick = None;
    for (i, key) in OS_KEYS.iter().enumerate() {
        let look = KeyLook {
            word: Src::Key(key),
            on: i == now,
            size: 11.5,
            lamp: false,
            edited: false,
            short: "",
        };
        let (r, click) = key_ui(
            ui,
            s,
            m,
            p,
            host,
            (200.0 + i as f32 * (kw + 3.0), 482.0, kw, 22.0),
            &look,
            Role2::Param("os"),
            ui.id().with(("comp-paper-os", i)),
            (frame::tr("fx.comp.os"), frame::tr("comp.os_tip")),
        );
        st.paper.hits.os[i] = r;
        if click && i != now {
            pick = Some(i);
        }
    }
    if let Some(i) = pick {
        host.set("os", i as f32, None);
    }
}

/// Time: Attack and Release (beside the burst they shape), Hold, Lookahead; the auto
/// release and the release snapped to a note at the tempo.
pub(super) fn time(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    cs: &CompSettings,
) {
    let rows: [(&Knob, controls::Pill<'_>); 4] = [
        (&ATT, &msec),
        (&REL, &msec),
        (&HOLD, &msec),
        (&LOOK, &look_ms),
    ];
    for (i, (kn, pill)) in rows.into_iter().enumerate() {
        let (r, out) = knob_ui(ui, s, m, p, host, kn, None, pill);
        write(host, kn.key, out.as_ref());
        match i {
            0 => st.paper.hits.att = r,
            1 => st.paper.hits.rel = r,
            2 => st.paper.hits.hold = r,
            _ => st.paper.hits.look = r,
        }
    }
    let on = cs.auto_release;
    let (r, click) = toggle_ui(
        ui,
        s,
        m,
        p,
        host,
        (930.0, 470.0, 146.0, 24.0),
        (Src::Key("fx.comp.auto_rel"), "fx.comp.auto_rel.short", on),
        Role2::Param("auto_rel"),
        ui.id().with("comp-paper-auto-rel"),
        (
            frame::tr("fx.comp.auto_rel"),
            frame::tr("comp.tip.auto_rel"),
        ),
    );
    st.paper.hits.auto_rel = r;
    if click {
        host.set("auto_rel", if on { 0.0 } else { 1.0 }, None);
    }
    st.paper.hits.note = note_menu(host, ui, s, m, p, cs.release_ms);
}

/// The release as a note value at the tempo: the nearest one is named in the field, and its
/// list snaps to any — a snap, not a mode, so the release stays in ms.
fn note_menu(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    rel_ms: f32,
) -> Rect {
    let bpm = host.transport().ticks_per_second / cantus_core::PPQ as f64 * 60.0;
    let quarter_ms = 60_000.0 / (bpm as f32).max(1.0);
    let near = NOTES
        .iter()
        .find(|(_, q)| ((q * quarter_ms) / rel_ms - 1.0).abs() < 0.03)
        .map(|(n, _)| *n);
    let id = ui.id().with("comp-paper-note");
    let value = near.unwrap_or(frame::tr("comp.note"));
    let (r, _, at) = menu_ui(
        ui,
        s,
        m,
        p,
        (1084.0, 470.0, 138.0, 24.0),
        (Src::Str(value), 12.0),
        id,
        (frame::tr("comp.note"), frame::tr("comp.note_tip")),
    );
    if let Some(at) = at {
        // The rows exist only while the list is open.
        let rows: Vec<(String, f32, bool)> = NOTES
            .iter()
            .map(|(name, q)| (*name, q * quarter_ms))
            .filter(|(_, ms)| (5.0..=5_000.0).contains(ms))
            .map(|(name, ms)| {
                let mut text = format!("{name}   ");
                controls::write_readout(ms, "ms", &mut text);
                (text, ms, near == Some(name))
            })
            .collect();
        let items: Vec<Item<'_>> = rows
            .iter()
            .map(|(text, _, on)| frame::radio(Src::Str(text), *on))
            .collect();
        if let Some(i) = controls::list(ui, s, id, at, 170.0, &items) {
            if let Some((_, ms, _)) = rows.get(i) {
                host.set("rel", *ms, None);
            }
        }
    }
    r
}

// ---- the style and its engine -------------------------------------------------------------

/// The nine styles as interlocking push keys (a custom engine's base stays lit and keeps
/// the kit's mark of an edited preset); the engine's lever and its name under them; Back to
/// the style; the engine's five knobs — turning one makes the style Custom, from the
/// style's own numbers, in the same step of undo.
pub(super) fn style(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    cs: &CompSettings,
) {
    style_words_for(st, host.revision(), cs);
    let idx = cs.style.index().min(8);
    let custom = cs.engine.is_some();
    let (kw, kh) = ((468.0 - 6.0) / 3.0, (66.0 - 6.0) / 3.0);
    let mut pick = None;
    for (i, key) in STYLE_KEYS.iter().enumerate() {
        let look = KeyLook {
            word: Src::Key(key),
            on: i == idx,
            size: 11.5,
            lamp: true,
            edited: custom && i == idx,
            short: "",
        };
        let (row, col) = (i / 3, i % 3);
        let (r, click) = key_ui(
            ui,
            s,
            m,
            p,
            host,
            (
                40.0 + col as f32 * (kw + 3.0),
                552.0 + row as f32 * (kh + 3.0),
                kw,
                kh,
            ),
            &look,
            Role2::Param("style"),
            ui.id().with(("comp-paper-style", i)),
            (frame::tr("fx.comp.style"), ""),
        );
        st.paper.hits.styles[i] = r;
        // What the style is, in words: its detector, feedback and release.
        if ui.rect_contains_pointer(r) {
            let words = style_words(CompStyle::ALL[i]);
            hint::set_text(ui.ctx(), frame::tr(key), &words, Caps::NONE);
        }
        if click && (i != idx || custom) {
            pick = Some(i);
        }
    }
    if let Some(i) = pick {
        set_style(host, CompStyle::ALL[i]);
    }
    engine(host, st, ui, s, m, p, cs);
}

/// The engine: its lever and name over the five knobs, Back to the style.
fn engine(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    cs: &CompSettings,
) {
    let custom = cs.engine.is_some();
    let Some((_, [_, name, _, back])) = st.words.style.as_ref() else {
        return;
    };
    let head = m.r(38.0, 626.0, 318.0, 20.0);
    st.paper.hits.engine = head;
    let resp = ui.interact(head, ui.id().with("comp-paper-engine"), Sense::click());
    resp.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Checkbox,
            true,
            custom,
            frame::tr("comp.engine"),
        )
    });
    let lit_ink = if custom { p.acc_t } else { p.label };
    with_brush(ui.painter(), |b| {
        lever(b, m, p, (46.0, 634.0), custom);
        let words = caps(11.5, lit_ink, 0.08, Weight::SemiBold);
        words.put(
            b,
            s,
            m,
            (58.0, 641.0),
            120.0,
            Align2::LEFT_CENTER,
            Src::Key("comp.engine"),
        );
        let ex = 58.0 + text_w(b, s, m, &words, Src::Key("comp.engine"));
        let sub = sans(12.0, lit_ink, Weight::SemiBold);
        let dot = "\u{b7} ";
        sub.put(
            b,
            s,
            m,
            (ex + 8.0, 641.0),
            20.0,
            Align2::LEFT_CENTER,
            Src::Str(dot),
        );
        let nx = ex + 8.0 + text_w(b, s, m, &sub, Src::Str(dot));
        sub.put(
            b,
            s,
            m,
            (nx, 641.0),
            352.0 - nx - 4.0,
            Align2::LEFT_CENTER,
            Src::Str(name),
        );
        let rx = nx + text_w(b, s, m, &sub, Src::Str(name)) + 10.0;
        if rx < 352.0 {
            b.hline(
                m.p(rx, 0.0).x,
                m.p(352.0, 0.0).x,
                m.p(0.0, 637.0).y,
                m.k,
                p.rule,
            );
        }
        if resp.has_focus() {
            crate::kit::focus_ring(b, head, 3.0 * m.k, s);
        }
    });
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("comp.engine"),
            frame::tr(if custom {
                "comp.engine_custom"
            } else {
                "face.comprimo.engine_tip"
            }),
            Caps::NONE,
        );
    }
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(m.r(362.0, 625.0, 146.0, 24.0)));
    if !custom {
        child.disable();
    }
    let (r, go_back) = toggle_ui(
        &mut child,
        s,
        m,
        p,
        host,
        (362.0, 625.0, 146.0, 24.0),
        (Src::Str(back), "", false),
        Role2::Own,
        ui.id().with("comp-paper-back"),
        (frame::tr("comp.engine"), frame::tr("comp.engine_custom")),
    );
    st.paper.hits.back = r;
    if resp.clicked() {
        if custom {
            host.set("custom", 0.0, None);
        } else {
            // On: the style's own numbers become the engine's, one step of undo.
            let v = engine_values(&cs.detector());
            set_engine(host, v[0].0, v[0].1, false);
        }
    } else if go_back && custom {
        host.set("custom", 0.0, None);
    }
    let values = engine_values(&cs.detector());
    let pills: [controls::Pill<'_>; 5] = [&rms_pill, &pct, &prog_pill, &pct, &curve_pill];
    for (i, (&(key, short, cx), (_, value))) in ENGINE.iter().zip(values).enumerate() {
        let kn = Knob {
            gap: 6.0,
            ..knob(
                key,
                ENGINE_LABELS[i],
                short,
                (cx, 648.0),
                (22.0, 52.0, 84.0, 6.0),
                Hue::Amber,
                11.0,
                foot::<52, 21, 84>,
            )
        };
        let (r, out) = knob_ui(ui, s, m, p, host, &kn, Some(value), pills[i]);
        st.paper.hits.engine_knobs[i] = r;
        if let Some(out) = out {
            if let Some(v) = out.changed {
                set_engine(host, key, v, true);
            }
            if out.done {
                host.end_gesture();
            }
        }
    }
}

// ---- the output ----------------------------------------------------------------------------

/// The output, in its blue: Make-up, Dry, Mix, Input, Output; the auto gain and what it
/// measured; the loudness out (momentary, short-term, integrated) and its reset.
#[allow(clippy::too_many_arguments)]
pub(super) fn output(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    cs: &CompSettings,
    tel: &Tele,
) {
    let pills: [controls::Pill<'_>; 5] = [&db_plus, &dry_db, &pct, &db_plus, &db_plus];
    for (i, kn) in OUT_KNOBS.iter().enumerate() {
        let (r, out) = knob_ui(ui, s, m, p, host, kn, None, pills[i]);
        st.paper.hits.out_knobs[i] = r;
        write(host, kn.key, out.as_ref());
    }
    let on = cs.auto_gain;
    let (r, click) = toggle_ui(
        ui,
        s,
        m,
        p,
        host,
        (896.0, 658.0, 112.0, 24.0),
        (Src::Key("fx.comp.auto_gain"), "fx.comp.auto_gain.short", on),
        Role2::Param("auto_gain"),
        ui.id().with("comp-paper-auto-gain"),
        (
            frame::tr("fx.comp.auto_gain"),
            frame::tr("comp.tip.auto_gain"),
        ),
    );
    st.paper.hits.auto_gain = r;
    if click {
        host.set("auto_gain", if on { 0.0 } else { 1.0 }, None);
    }
    let live = tel.live();
    let gain = if live { tel.get(tele::AUTO_GAIN) } else { 0.0 };
    let compare = (cs.listen == Listen::Compare && live).then(|| tel.get(tele::COMPARE));
    let tenth = |v: f32| (v * 10.0).round() as i32;
    let lang = crate::i18n::locale();
    let key = (
        if on { tenth(gain) } else { i32::MIN },
        compare.map_or(i32::MIN, tenth),
        lang,
    );
    let integrated = st.integrated();
    let measured = cached(&mut st.paper.measured, key, || {
        if let Some(c) = compare {
            tf("face.comprimo.compare", &[("db", &Plus(c))])
        } else if on {
            tf("face.comprimo.measured", &[("db", &Plus(gain))])
        } else {
            String::new()
        }
    });
    let v = |i: usize| {
        if live {
            tel.get(i)
        } else {
            loudness::SILENCE
        }
    };
    let lufs = [v(tele::OUT_M), v(tele::OUT_S), integrated];
    let buf = &mut st.paper.buf;
    with_brush(ui.painter(), |b| {
        if !measured.is_empty() {
            sans(12.0, p.ink, Weight::Regular).put(
                b,
                s,
                m,
                (1016.0, 675.0),
                206.0,
                Align2::LEFT_CENTER,
                Src::Str(measured),
            );
        }
        caps(11.0, p.dim, 0.06, Weight::SemiBold).put(
            b,
            s,
            m,
            (896.0, 702.0),
            200.0,
            Align2::LEFT_CENTER,
            Src::Key("comp.loudness"),
        );
        let letters = ["comp.lufs_m", "comp.lufs_s", "comp.lufs_i"];
        for (i, (key, l)) in letters.iter().zip(lufs).enumerate() {
            let x = 896.0 + i as f32 * 64.0;
            let ok = i == 1;
            // S in the ok green, held at 4.5:1 on the plate's darkest.
            let green = crate::kit::color::ensure_contrast(
                p.ok,
                crate::kit::color::mix(p.plate, p.black, 0.08),
                4.7,
            );
            let (lc, vc) = if ok { (green, green) } else { (p.dim, p.ink) };
            let letter = sans(11.5, lc, Weight::SemiBold);
            let lw = text_w(b, s, m, &letter, Src::Key(key));
            letter.put(
                b,
                s,
                m,
                (x, 726.0),
                lw + 4.0,
                Align2::LEFT_CENTER,
                Src::Key(key),
            );
            buf.clear();
            if l <= loudness::SILENCE + 1.0 || !l.is_finite() {
                buf.push('\u{2014}');
            } else {
                let _ = write!(buf, "{}", Signed(l, 1));
            }
            mono(12.5, vc).put(
                b,
                s,
                m,
                (x + lw.max(10.0) + 4.0, 726.0),
                48.0,
                Align2::LEFT_CENTER,
                Src::Str(buf),
            );
        }
    });
    let (r, reset) = toggle_ui(
        ui,
        s,
        m,
        p,
        host,
        (1100.0, 708.0, 122.0, 24.0),
        (Src::Key("comp.lufs_reset"), "", false),
        Role2::Own,
        ui.id().with("comp-paper-reset-i"),
        (
            frame::tr("comp.lufs_reset"),
            frame::tr("comp.lufs_reset_tip"),
        ),
    );
    st.paper.hits.reset_i = r;
    if reset {
        st.reset_loudness();
    }
}
