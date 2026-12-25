//! Paper and needle's Key (`paper.rs`): where the detector listens, its level, high-pass and
//! stereo link, and its EQ on a small strip of chart paper — the key's spectrum, the EQ's
//! curve, the bands' numbered dots you drag — with the selected band's numbers under it.

use super::key::{band_menu, key_bands, key_curve, key_eq_gestures, KeyBandView};
use super::paper::{
    caps, knob_ui, menu_ui, mono, mono_semi, paper, paper_plate, sans, toggle_ui, well_ui, write,
    Plus, Role2,
};
use super::*;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::ComprimoInk;
use crate::kit::skin::Weight;
use crate::kit::Fill;
use crate::views::fx::board::Map;

/// The key EQ's paper (board).
pub const EQ: (f32, f32, f32, f32) = (532.0, 652.0, 340.0, 62.0);
/// Its dB scale: board points a dB (±18 dB over half the paper's height).
const PX_DB: f32 = 31.0 / 18.0;
/// The row under the paper.
const ROW_Y: f32 = 722.0;

/// The Key: its source, Key EQ's lever, Level, High-pass, Link; the EQ and its band.
#[allow(clippy::too_many_arguments)]
pub(super) fn key(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    cs: &CompSettings,
) {
    with_brush(ui.painter(), |b| {
        caps(11.0, p.dim, 0.06, Weight::SemiBold).put(
            b,
            s,
            m,
            (532.0, 566.0),
            140.0,
            Align2::LEFT_CENTER,
            Src::Key("comp.key_from"),
        );
    });
    st.paper.hits.key_from = source(host, st, ui, s, m, p);
    let on = cs.key_eq;
    let (r, click) = toggle_ui(
        ui,
        s,
        m,
        p,
        host,
        (752.0, 530.0, 124.0, 22.0),
        (Src::Key("comp.key_eq"), "", on),
        Role2::Param("key_eq"),
        ui.id().with("comp-paper-key-eq"),
        (frame::tr("comp.key_eq"), frame::tr("comp.key_eq_tip")),
    );
    st.paper.hits.key_eq = r;
    if click {
        host.set("key_eq", if on { 0.0 } else { 1.0 }, None);
    }
    let pills: [controls::Pill<'_>; 3] = [&db_plus, &hpf_hz, &pct];
    for (i, kn) in super::paper_deck::KEY_KNOBS.iter().enumerate() {
        let (r, out) = knob_ui(ui, s, m, p, host, kn, None, pills[i]);
        st.paper.hits.key_knobs[i] = r;
        write(host, kn.key, out.as_ref());
    }
    let bands = key_bands(host.spec());
    display(host, st, ui, s, m, p, cs, &bands);
    row(host, st, ui, s, m, p, &bands);
    band_menu(host, st, ui, s, &bands);
}

fn db_plus(v: f32, b: &mut String) {
    let _ = write!(b, "{} dB", Plus(v));
}

fn hpf_hz(v: f32, b: &mut String) {
    if v <= 20.5 {
        b.push_str(frame::tr("comp.off"));
    } else {
        let _ = write!(b, "{v:.0} Hz");
    }
}

fn pct(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0} %", v * 100.0);
}

fn freq(v: f32, b: &mut String) {
    let _ = if v >= 1_000.0 {
        write!(b, "{:.1} kHz", v / 1_000.0)
    } else {
        write!(b, "{v:.0} Hz")
    };
}

fn q(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.2} Q");
}

fn slope(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.0} dB/oct");
}

/// Where the detector's key comes from: any strip of the desk (Cantus), or the plug-in's
/// sidechain input switched on (another DAW routes it).
fn source(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
) -> Rect {
    let rev = host.revision();
    if st.key.as_ref().is_none_or(|(r, _)| *r != rev) {
        st.key = Some((rev, host.key_source()));
    }
    let id = ui.id().with("comp-paper-key-from");
    let at = (532.0, 574.0, 140.0, 24.0);
    let tip = (frame::tr("comp.key_from"), frame::tr("comp.key_tip"));
    let mut target = None;
    let rect = match st.key.as_ref().and_then(|(_, k)| k.as_ref()) {
        Some(KeySource::Strips {
            current,
            label,
            options,
        }) => {
            let current = *current;
            let value = if current.is_none() {
                Src::Key("comp.key_own")
            } else {
                Src::Str(label.as_str())
            };
            let (r, _, open) = menu_ui(ui, s, m, p, at, (value, 12.0), id, tip);
            if let Some(a) = open {
                let mut items = vec![frame::radio(Src::Key("comp.key_own"), current.is_none())];
                items.extend(
                    options
                        .iter()
                        .map(|(sid, text)| frame::radio(Src::Str(text), current == Some(*sid))),
                );
                if let Some(i) = controls::list(ui, s, id, a, 180.0, &items) {
                    let to = if i == 0 {
                        None
                    } else {
                        options.get(i - 1).map(|o| o.0)
                    };
                    target = Some(KeyTarget::Strip(to));
                }
            }
            r
        }
        Some(KeySource::Switch(on)) => {
            let on = *on;
            let value = Src::Key(if on {
                "export.sidechain.external"
            } else {
                "comp.key_own"
            });
            let (r, _, open) = menu_ui(ui, s, m, p, at, (value, 12.0), id, tip);
            if let Some(a) = open {
                let items = [
                    frame::radio(Src::Key("comp.key_own"), !on),
                    frame::radio(Src::Key("export.sidechain.external"), on),
                ];
                if let Some(i) = controls::list(ui, s, id, a, 180.0, &items) {
                    target = Some(KeyTarget::Switch(i == 1));
                }
            }
            r
        }
        None => Rect::NOTHING,
    };
    if let Some(t) = target {
        host.set_key_source(t);
    }
    rect
}

/// A band's dot's level on the paper: its gain, a cut's −3 dB at its corner, else 0.
fn dot_db(v: &KeyBandView) -> f32 {
    if v.shape.has_gain() {
        v.gain
    } else if matches!(v.shape, EqShape::LowCut | EqShape::HighCut) {
        -3.0
    } else {
        0.0
    }
}

/// The key's EQ on its paper: the key's spectrum (what the detector hears), the EQ's
/// curve, the bands' dots numbered at the paper's top. Double-click to add a band, drag a
/// dot, the wheel for Q (a cut's slope), Alt+click to bypass, right-click for its menu.
#[allow(clippy::too_many_arguments)]
fn display(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    cs: &CompSettings,
    bands: &[KeyBandView; KEY_BANDS],
) {
    let k = m.k;
    let (x, y, w, h) = EQ;
    let rect = m.r(x, y, w, h);
    st.paper.hits.key_paper = rect;
    // The EQ's scale as the classic display measures it (±24 dB over 0.45 of its height
    // either side of the middle), so the editor's geometry points at the same dots.
    let yc = y + h * 0.42;
    let tall = PX_DB * KEY_DB / 0.45;
    let virt = m.r(x, yc - tall * 0.5, w, tall);
    st.geometry.key_eq = Some(virt);
    let resp = ui.interact(
        rect,
        ui.id().with("comp-key-eq-display"),
        Sense::click_and_drag(),
    );
    let span = (KEY_HI_HZ / KEY_LO_HZ).ln();
    let x_of = |hz: f32| virt.left() + (hz / KEY_LO_HZ).ln() / span * virt.width();
    let hz_of =
        |px: f32| KEY_LO_HZ * (span * ((px - virt.left()) / virt.width()).clamp(0.0, 1.0)).exp();
    let y_of = |d: f32| virt.center().y - (d / KEY_DB).clamp(-1.0, 1.0) * virt.height() * 0.45;
    let db_of = |py: f32| (virt.center().y - py) / (virt.height() * 0.45) * KEY_DB;
    let axis = rect.bottom() - 14.0 * k;
    // The spectrum from −90 dB at the axis to −10 dB at 0.8 of the paper over it.
    let spec_y = |d: f32| axis - ((d + 90.0) / 80.0).clamp(0.0, 1.0) * (h - 14.0) * 0.8 * k;
    let rev = host.revision();
    if st.key_curve.as_ref().is_none_or(|(r, _)| *r != rev) {
        let mut c = [0.0; KEY_POINTS];
        key_curve(bands, &mut c);
        st.key_curve = Some((rev, c));
    }
    let curve = st.key_curve.as_ref().map_or(&[0.0; KEY_POINTS], |(_, c)| c);
    // The key's spectrum: its own input when the key is this strip; the key itself (the
    // output) while you listen to it. A key from elsewhere is not tapped otherwise.
    let internal = match st.key.as_ref().and_then(|(_, k)| k.as_ref()) {
        Some(KeySource::Strips { current, .. }) => current.is_none(),
        Some(KeySource::Switch(on)) => !on,
        None => true,
    };
    let source = if cs.listen == Listen::Key {
        Some(1)
    } else if internal {
        Some(0)
    } else {
        None
    };
    let an = st.analyser.as_ref().filter(|a| a.has_data());
    let dot = |v: &KeyBandView| pos2(x_of(v.freq.clamp(KEY_LO_HZ, KEY_HI_HZ)), y_of(dot_db(v)));
    let hit = |pt: Pos2| {
        (0..KEY_BANDS)
            .filter(|b| bands[*b].used)
            .map(|b| (b, dot(&bands[b]).distance(pt)))
            .filter(|(_, d)| *d < 10.0 * k)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(b, _)| b)
    };
    let hovered = resp.hover_pos().and_then(hit);
    let pressed_on = ui.input(|i| i.pointer.press_origin()).and_then(hit);
    let selected = st.key_band;
    let buf = &mut st.paper.buf;
    with_brush(&ui.painter_at(rect.expand(2.0 * k)), |b| {
        paper(b, m, p, rect);
        let ticks = [
            (50.0f32, "50", false),
            (100.0, "100", true),
            (500.0, "500", false),
            (1_000.0, "1k", true),
            (5_000.0, "5k", false),
            (10_000.0, "10k", true),
        ];
        for (hz, word, heavy) in ticks {
            let xx = b.snap_mid(x_of(hz));
            b.vline(
                xx,
                rect.top() + k,
                axis,
                0.7 * k,
                if heavy { p.grid_hi } else { p.grid },
            );
            mono(11.0, p.paper_dim).put_in(
                b,
                s,
                m.tk,
                Rect::from_center_size(pos2(xx, rect.bottom() - 7.5 * k), vec2(34.0, 14.0) * k),
                egui::Align::Center,
                Src::Str(word),
            );
        }
        b.hline(
            rect.left(),
            rect.right(),
            b.snap_mid(y_of(0.0)),
            0.8 * k,
            p.grid_hi,
        );
        let mut pts = [Pos2::ZERO; KEY_POINTS];
        let clip = Rect::from_min_max(rect.min, pos2(rect.right(), axis));
        if let (Some(which), Some(an)) = (source, an) {
            for (i, q) in pts.iter_mut().enumerate() {
                let hz = KEY_LO_HZ * (span * i as f32 / (KEY_POINTS - 1) as f32).exp();
                let d = an.level_db(which, DISPLAY_SR, hz, 1.0 / 6.0) + 4.5 * (hz / 1_000.0).log2();
                *q = pos2(x_of(hz), spec_y(d));
            }
            b.area(&pts, axis, with_alpha(p.spectrum, 0.28));
        }
        // The curve: solid when the EQ is in, dashed when it is out.
        for (i, q) in pts.iter_mut().enumerate() {
            let hz = KEY_LO_HZ * (span * i as f32 / (KEY_POINTS - 1) as f32).exp();
            *q = pos2(x_of(hz), y_of(curve[i]).clamp(clip.top(), clip.bottom()));
        }
        if cs.key_eq {
            b.polyline(&pts, 2.0 * k, p.trace);
        } else {
            b.dashed(&pts, 1.25 * k, p.trace, 4.0 * k, 3.0 * k);
        }
        // The dots, numbered at the paper's top with a leader down to them.
        for (i, v) in bands.iter().enumerate() {
            if !v.used {
                continue;
            }
            let at = dot(v);
            let at = pos2(at.x, at.y.clamp(rect.top() + 23.0 * k, axis - 4.0 * k));
            let sel = selected == Some(i) || hovered == Some(i);
            let r = if sel { 7.0 } else { 6.0 } * k;
            b.dashed(
                &[
                    pos2(at.x, rect.top() + 16.0 * k),
                    pos2(at.x, at.y - r - 2.0 * k),
                ],
                0.8 * k,
                p.paper_dim,
                2.0 * k,
                2.0 * k,
            );
            let fill = if sel && v.on {
                p.trace
            } else if v.on {
                p.paper
            } else {
                mix(p.paper, p.grid, 0.5)
            };
            b.circle(at, r, Fill::Solid(fill));
            b.circle_stroke(at, r, 1.6 * k, if v.on { p.trace } else { p.trace_in });
            let num =
                Rect::from_center_size(pos2(at.x, rect.top() + 9.0 * k), vec2(12.0, 12.0) * k);
            paper_plate(b, m, p, num);
            buf.clear();
            let _ = write!(buf, "{}", i + 1);
            sans(11.5, p.paper_ink, Weight::SemiBold).put_in(
                b,
                s,
                m.tk,
                Rect::from_center_size(pos2(at.x, rect.top() + 9.0 * k), vec2(16.0, 14.0) * k),
                egui::Align::Center,
                Src::Str(buf),
            );
        }
        if !cs.key_eq {
            sans(11.0, p.paper_dim, Weight::Regular).put_in(
                b,
                s,
                m.tk,
                Rect::from_min_size(rect.min + vec2(6.0, 2.0) * k, vec2(120.0, 14.0) * k),
                egui::Align::Min,
                Src::Key("comp.bypassed"),
            );
        }
        if !bands.iter().any(|v| v.used) {
            sans(11.5, p.paper_dim, Weight::Regular).put_in(
                b,
                s,
                m.tk,
                Rect::from_min_max(
                    rect.min + vec2(8.0, 4.0) * k,
                    pos2(rect.right() - 8.0 * k, axis - 18.0 * k),
                ),
                egui::Align::Center,
                Src::Key("face.comprimo.key_eq_empty"),
            );
        }
    });
    key_eq_gestures(
        host,
        st,
        ui,
        &resp,
        bands,
        (hovered, pressed_on),
        (&hz_of, &db_of),
    );
}

/// Under the paper, the selected band: ‹ its number › (through the bands in use), its
/// shape, frequency, gain and Q (or a cut's slope), on or off; its ⋯ menu in the paper's
/// corner (shape, bypass, remove).
#[allow(clippy::too_many_arguments)]
fn row(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    bands: &[KeyBandView; KEY_BANDS],
) {
    let k = m.k;
    let hits = &mut st.paper.hits;
    hits.band_prev = Rect::NOTHING;
    hits.band_next = Rect::NOTHING;
    hits.shape = Rect::NOTHING;
    hits.band_wells = [Rect::NOTHING; 3];
    hits.band_on = Rect::NOTHING;
    hits.band_menu = Rect::NOTHING;
    let Some(b) = st.key_band.filter(|b| bands[*b].used) else {
        with_brush(ui.painter(), |br| {
            sans(11.5, p.dim, Weight::Regular).put(
                br,
                s,
                m,
                (536.0, ROW_Y + 15.0),
                336.0,
                Align2::LEFT_CENTER,
                Src::Key("face.comprimo.band_none"),
            );
        });
        return;
    };
    let v = bands[b];
    // ⋯ in the paper's free corner: the band's menu.
    let dots = m.r(852.0, 655.0, 18.0, 14.0);
    let resp = ui.interact(dots, ui.id().with("comp-paper-band-menu"), Sense::click());
    with_brush(ui.painter(), |br| {
        let hot = resp.hovered() || st.band_menu.is_some();
        br.rrect(
            dots,
            3.0 * k,
            Fill::Solid(mix(p.paper, p.black, if hot { 0.14 } else { 0.08 })),
        );
        br.rrect_stroke(dots, 3.0 * k, 0.8 * k, p.paper_dim);
        for i in 0..3 {
            br.circle(
                m.p(852.0 + 5.0 + i as f32 * 4.0, 662.0),
                1.3 * k,
                Fill::Solid(p.paper_ink),
            );
        }
    });
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("comp.key_band_menu"),
            "",
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    if resp.clicked() {
        st.band_menu = match st.band_menu {
            Some(_) => None,
            None => Some((pos2(dots.right() - 200.0 * k, dots.bottom()), dots)),
        };
    }
    st.paper.hits.band_menu = dots;
    // ‹ n ›: step through the bands in use.
    let prev = m.r(531.0, ROW_Y, 14.0, 22.0);
    let next = m.r(561.0, ROW_Y, 14.0, 22.0);
    let used: [bool; KEY_BANDS] = std::array::from_fn(|i| bands[i].used);
    let step = |from: usize, by: usize| {
        let mut i = from;
        for _ in 0..KEY_BANDS {
            i = (i + by) % KEY_BANDS;
            if used[i] {
                break;
            }
        }
        i
    };
    for (r, by, tag) in [(prev, KEY_BANDS - 1, "prev"), (next, 1, "next")] {
        let resp = ui.interact(r, ui.id().with(("comp-paper-band", tag)), Sense::click());
        if resp.hovered() {
            hint::set_text(ui.ctx(), frame::tr("comp.key_band_step"), "", Caps::NONE);
        }
        if resp.clicked() {
            st.key_band = Some(step(b, by));
        }
        let ink = if resp.hovered() { p.ink } else { p.label };
        with_brush(ui.painter(), |br| {
            sans(15.0, ink, Weight::SemiBold).put_in(
                br,
                s,
                m.tk,
                r,
                egui::Align::Center,
                Src::Str(if by == 1 { "\u{203a}" } else { "\u{2039}" }),
            );
        });
    }
    st.paper.hits.band_prev = prev;
    st.paper.hits.band_next = next;
    let buf = &mut st.paper.buf;
    with_brush(ui.painter(), |br| {
        buf.clear();
        let _ = write!(buf, "{}", b + 1);
        mono_semi(12.5, p.ink).put(
            br,
            s,
            m,
            (553.0, ROW_Y + 16.0),
            16.0,
            Align2::CENTER_CENTER,
            Src::Str(buf),
        );
    });
    // The shape.
    let shape = v.shape.index().min(8);
    let id = ui.id().with(("comp-paper-shape", b));
    let (r, _, at) = menu_ui(
        ui,
        s,
        m,
        p,
        (574.0, ROW_Y, 82.0, 22.0),
        (Src::Key(SHAPE_KEYS[shape]), 11.5),
        id,
        (frame::tr("fx.comp.sc.shape"), ""),
    );
    st.paper.hits.shape = r;
    if let Some(at) = at {
        let items: [Item<'_>; 9] =
            std::array::from_fn(|i| frame::radio(Src::Key(SHAPE_KEYS[i]), i == shape));
        if let Some(i) = controls::list(ui, s, id, at, 140.0, &items) {
            host.set(band_key(b, F_SHAPE), i as f32, None);
        }
    }
    // Its numbers: frequency, then gain and Q, or a cut's slope, or Q.
    let mut wells: [Field<'_>; 3] = [
        (F_FREQ, (659.0, ROW_Y, 54.0, 22.0), &freq),
        (F_GAIN, (716.0, ROW_Y, 50.0, 22.0), &gain),
        (F_Q, (769.0, ROW_Y, 41.0, 22.0), &q),
    ];
    let n = if v.shape.has_slope() {
        wells[1] = (F_SLOPE, (716.0, ROW_Y, 94.0, 22.0), &slope);
        2
    } else if v.shape.has_gain() {
        3
    } else {
        wells[1] = (F_Q, (716.0, ROW_Y, 50.0, 22.0), &q);
        2
    };
    for (i, (f, at, pill)) in wells.into_iter().take(n).enumerate() {
        let key = band_key(b, f);
        let (r, out) = well_ui(ui, s, m, p, host, key, at, pill);
        st.paper.hits.band_wells[i] = r;
        if let Some(out) = out {
            if let Some(x) = out.changed {
                let x = if f == F_SLOPE {
                    ((x / 6.0).round() * 6.0).clamp(6.0, 96.0)
                } else {
                    x
                };
                host.set(key, x, Some(key));
            }
            if out.done {
                host.end_gesture();
            }
        }
    }
    let on_key = band_key(b, F_ON);
    let (r, click) = toggle_ui(
        ui,
        s,
        m,
        p,
        host,
        (813.0, ROW_Y, 60.0, 22.0),
        (Src::Key("comp.band_on"), "comp.band_on.short", v.on),
        Role2::Param(on_key),
        ui.id().with(("comp-paper-band-on", b)),
        (frame::tr("comp.band_on"), frame::tr("eq.bypass_band")),
    );
    st.paper.hits.band_on = r;
    if click {
        host.set(on_key, if v.on { 0.0 } else { 1.0 }, None);
    }
}

/// A band's number under the paper: its field, where (board), how it reads.
type Field<'a> = (usize, (f32, f32, f32, f32), controls::Pill<'a>);

fn gain(v: f32, b: &mut String) {
    let _ = write!(b, "{} dB", Plus(v));
}
