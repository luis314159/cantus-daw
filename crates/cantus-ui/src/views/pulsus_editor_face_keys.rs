//! The pads as the 808's lamp keys (the board's foot): two rows of eight in the kit's order,
//! each key its lens, its name, its rendered hit, its note and its model; the selected one lit
//! whole in the 808 yellow (on Night it glows), a choke group's chips filled in the orange
//! second voice and a bus under its keys with a drop into each member; one *+ Pad ▾* after
//! the last. On the legend's line the kit's model and the chain's *Add insert ▾*. A click on
//! a key selects it and plays it (higher on the key is harder), a right-click offers Mute
//! and Remove, a sample from the browser dropped on it makes it play the sample.

use super::{cond, cond_plain, legend, mono, sans, tw, Hits};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::menu::Item;
use crate::kit::skin::boards::PulsusInk;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use crate::note_names::name as pitch_name;
use crate::views::fx::board::Map;
use crate::views::inst::sampler::parts;
use crate::views::pulsus_editor::{audition, set_field, Preview};
use cantus_core::{DrumPad, PadField, PadId, PadVoice, PulsusParams, TrackId};
use egui::{vec2, Align2, Pos2, Rect, Sense};

/// The legend line's baseline row and the keys' first row (board points).
const LINE: f32 = 496.0;
const ROW1: f32 = 510.0;
/// The keys' room: from the first row to just over the fold.
const FLOOR: f32 = 626.0;
const COLS: usize = 8;
const KEY_W: f32 = 119.0;
const GAP: f32 = 6.0;

/// The keys' geometry for `slots` keys: their height and the gap between rows.
fn rows_of(slots: usize) -> (usize, f32, f32) {
    let rows = slots.div_ceil(COLS).max(1);
    match rows {
        1 | 2 => (rows, 50.0, 12.0),
        _ => {
            let gap = if rows == 3 { 8.0 } else { 6.0 };
            let h = (FLOOR - ROW1 - gap * (rows - 1) as f32) / rows as f32;
            (rows, h, gap)
        }
    }
}

/// The voice and model a key names under the pad's name (the grid's caption).
fn caption(pad: &DrumPad) -> String {
    let models = pad.voice.models();
    if pad.voice == PadVoice::Tom {
        PadField::Material
            .choices(pad)
            .and_then(|n| n.get(pad.material as usize))
            .map(|k| t(k))
            .unwrap_or_else(|| t("pulsus.voice.tom"))
    } else if models.len() > 1 {
        t(models[pad.model_index()])
    } else {
        t(pad.voice.label_key())
    }
}

/// The legend's line and the keys, live.
#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    track: TrackId,
    kit: &PulsusParams,
    selected: Option<PadId>,
) {
    line(app, ui, s, m, p, hits, track, kit, selected);
    let n = kit.pads.len();
    let add = n < cantus_dsp::MAX_PADS;
    let slots = n + usize::from(add);
    let (_, kh, rgap) = rows_of(slots);
    let x0 = 18.0
        + (crate::views::pulsus_editor::face::WINDOW.0
            - 36.0
            - COLS as f32 * KEY_W
            - (COLS - 1) as f32 * GAP)
            * 0.5;
    let place = |i: usize| {
        let (c, r) = (i % COLS, i / COLS);
        (x0 + c as f32 * (KEY_W + GAP), ROW1 + r as f32 * (kh + rgap))
    };
    let chains: Vec<usize> = kit
        .pads
        .iter()
        .map(|q| cantus_core::padout::chain_effects(app.project(), q).len())
        .collect();
    let previews: Vec<Preview> = kit
        .pads
        .iter()
        .map(|q| {
            app.pulsus
                .preview(&mut app.engine.samples, q, kit.version)
                .clone()
        })
        .collect();
    let mut hovered = None;
    let mut menu_for = None;
    let mut clicked = None;
    for (i, pad) in kit.pads.iter().enumerate() {
        let (x, y) = place(i);
        let r = m.r(x, y, KEY_W, kh);
        let resp = ui.interact(
            r,
            ui.id().with(("pulsus-face-key", pad.id.0)),
            Sense::click(),
        );
        crate::samples::drop::publish(
            ui.ctx(),
            r,
            crate::samples::drop::Target::Pad { track, pad: i },
        );
        if resp.hovered() {
            hovered = Some(pad.id);
            hint::set_text(
                ui.ctx(),
                &pad.name,
                &pitch_name(pad.pitch),
                Caps {
                    menu: true,
                    ..Caps::NONE
                },
            );
        }
        if resp.secondary_clicked() {
            menu_for = Some(pad.id);
        }
        if resp.clicked() {
            let vel = resp
                .interact_pointer_pos()
                .map(|q| 127.0 - 67.0 * ((q.y - r.top()) / r.height()).clamp(0.0, 1.0))
                .unwrap_or(110.0);
            clicked = Some((pad.id, pad.pitch, vel as u8));
        }
        hits.note(format!("pad.{}", pad.pitch), r);
        hits.keys.push(pad.pitch);
    }
    with_brush(ui.painter(), |b| {
        b.register(m.board(), "pulsus.face.keys", &[], &[]);
        buses(b, m, p, hits, kit, &place, kh, rgap, x0);
        for (i, pad) in kit.pads.iter().enumerate() {
            let (x, y) = place(i);
            let lit = selected == Some(pad.id);
            if lit {
                hits.lit = Some(pad.pitch);
            }
            key(
                b,
                s,
                m,
                p,
                (x, y, KEY_W, kh),
                pad,
                &previews[i],
                lit,
                hovered == Some(pad.id),
                chains[i],
            );
        }
    });
    if add {
        let (x, y) = place(n);
        add_key(app, ui, s, m, p, hits, track, (x, y, KEY_W, kh));
    }
    if let Some((id, pitch, vel)) = clicked {
        app.pulsus.selected = Some(id);
        audition(app, track, pitch, vel);
    }
    pad_menu(app, ui, s, m, track, kit, menu_for, &place, kh);
}

/// The kit's model, the upgrade for an older kit, and the chain's *Add insert ▾*, on the
/// pads' legend line.
#[allow(clippy::too_many_arguments)]
fn line(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    track: TrackId,
    kit: &PulsusParams,
    selected: Option<PadId>,
) {
    let k = m.k;
    let ctx = ui.ctx().clone();
    let ex = crate::views::pulsus_editor::face::WINDOW.0 - 22.0;
    let model = match kit.version {
        0 | 1 => t("pulsus.model1"),
        2 => t("pulsus.model2"),
        _ => t("pulsus.model3"),
    };
    let chain_words = cond(11.5, p.print, 0.2);
    let cw = tw(&ctx, s, m, &chain_words, Src::Key("padout.chain"));
    let mw = tw(&ctx, s, m, &sans(12.0, p.uink, false), Src::Str(&model)) + 24.0;
    let mx = ex - 172.0 - cw - 28.0 - mw;
    let old = kit.version < cantus_core::PULSUS_MODEL;
    let up_words = sans(12.0, p.lit_ink, true);
    let uw = if old {
        tw(&ctx, s, m, &up_words, Src::Key("pulsus.upgrade")) + 24.0
    } else {
        0.0
    };
    let ux = mx - 8.0 - uw;
    let legend_end = if old { ux } else { mx };
    with_brush(ui.painter(), |b| {
        legend(
            b,
            s,
            m,
            p,
            (24.0, LINE),
            legend_end - 34.0,
            Src::Key("pulsus.card.pads"),
        );
        let wr = m.r(mx, LINE - 12.0, mw, 24.0);
        crate::kit::board::well(
            b,
            wr,
            3.0 * k,
            p.well,
            with_alpha(p.well_edge, 0.6),
            p.white,
            k,
        );
        sans(12.0, p.uink, false).put_in(b, s, m.tk, wr, egui::Align::Center, Src::Str(&model));
        chain_words.put(
            b,
            s,
            m,
            (ex - 182.0, LINE + 4.0),
            cw + 6.0,
            Align2::RIGHT_CENTER,
            Src::Key("padout.chain"),
        );
    });
    let wr = m.r(mx, LINE - 12.0, mw, 24.0);
    if ui
        .interact(wr, ui.id().with("pulsus-face-model"), Sense::hover())
        .hovered()
    {
        hint::set_text(&ctx, &t("pulsus.kit.version"), &model, Caps::NONE);
    }
    hits.values.push(("kit_model".into(), model.clone()));
    if old {
        let ur = m.r(ux, LINE - 12.0, uw, 24.0);
        let resp = ui.interact(ur, ui.id().with("pulsus-face-upgrade"), Sense::click());
        with_brush(ui.painter(), |b| {
            let top = if resp.hovered() {
                p.lit_t
            } else {
                mix(p.lit_t, p.lit, 0.5)
            };
            b.rrect(ur, 4.0 * k, Fill::V(top, p.lit));
            b.rrect_stroke(ur, 4.0 * k, k, p.sel);
            up_words.put_in(
                b,
                s,
                m.tk,
                ur,
                egui::Align::Center,
                Src::Key("pulsus.upgrade"),
            );
        });
        if resp.hovered() {
            let tip = if kit.version <= 1 {
                "pulsus.upgrade_tip"
            } else {
                "pulsus.upgrade_lanes_tip"
            };
            hint::set_text(&ctx, &t("pulsus.upgrade"), &t(tip), Caps::NONE);
        }
        if resp.clicked() {
            crate::views::pulsus_editor::upgrade(app, track);
        }
        hits.note("upgrade", ur);
    }
    // The chain's Add insert ▾: an insert on the selected pad's own chain.
    let Some(pad) = selected.and_then(|id| kit.by_id(id)) else {
        return;
    };
    let ir = m.r(ex - 172.0, LINE - 12.0, 172.0, 24.0);
    let id = ui.id().with(("pulsus-face-chain", pad.id.0));
    let resp = ui.interact(ir, id, Sense::click());
    with_brush(ui.painter(), |b| {
        let edge = if resp.hovered() { p.sel } else { p.well_edge };
        crate::kit::board::well(b, ir, 3.0 * k, p.well, with_alpha(edge, 0.6), p.white, k);
        sans(12.5, p.val, false).put(
            b,
            s,
            m,
            (ex - 160.0, LINE + 4.4),
            140.0,
            Align2::LEFT_CENTER,
            Src::Key("padout.chain_add"),
        );
        let caret = [
            m.p(ex - 18.0, LINE - 2.0),
            m.p(ex - 14.0, LINE + 2.5),
            m.p(ex - 10.0, LINE - 2.0),
        ];
        b.polyline(&caret, 1.4 * k, p.dim);
    });
    if resp.hovered() {
        hint::set_text(
            &ctx,
            &t("padout.chain_add"),
            &pad.name,
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    let kinds = crate::views::pulsus_editor::panel::chain::kinds();
    let names: Vec<String> = kinds.iter().map(|q| t(q.name_key())).collect();
    let labels: Vec<Src<'_>> = names.iter().map(|q| Src::Str(q)).collect();
    let items = parts::radio_items(&labels, None);
    if let Some(i) = parts::dropdown(ui, id.with("list"), ir, s, &items, resp.clicked()) {
        if let Some(kind) = kinds.get(i) {
            app.add_to_pad_chain(track, pad.id, *kind);
        }
    }
    hits.note("chain", ir);
}

/// One lamp key (board rect): its shadow, its face (lit whole when selected, its lens
/// white-hot, a glow on Night), its name, its rendered hit, its note and model, its choke
/// chip and the count of its chain's inserts.
#[allow(clippy::too_many_arguments)]
fn key(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    pad: &DrumPad,
    preview: &Preview,
    lit: bool,
    hot: bool,
    fx: usize,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    b.rrect(
        r.translate(vec2(0.0, 2.0 * k)),
        5.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    if lit {
        if p.glow > 0.0 {
            // Night: the lit key glows on the dark carbon — the kit's glow rings.
            for (grow, a) in [(1.5, 0.34), (3.5, 0.18), (6.0, 0.08)] {
                b.rrect_stroke(
                    r.expand(grow * k),
                    (5.0 + grow) * k,
                    3.0 * k,
                    with_alpha(p.lit, a),
                );
            }
        }
        let top = if hot {
            mix(p.lit_t, p.white, 0.12)
        } else {
            p.lit_t
        };
        b.rrect(r, 5.0 * k, Fill::V(top, p.lit));
        b.rrect_stroke(r.shrink(0.8 * k), 5.0 * k, 1.6 * k, p.sel);
    } else {
        let top = if hot {
            mix(p.key_t, p.white, 0.07)
        } else {
            p.key_t
        };
        b.rrect(r, 5.0 * k, Fill::V(top, p.key_b));
        b.rrect_stroke(r.shrink(0.5 * k), 5.0 * k, k, p.key_edge);
    }
    let lens = if lit { p.lens_lit } else { p.lens_off };
    b.rrect(
        m.r(x + 8.0, y + 5.0, w - 16.0, 3.5),
        1.75 * k,
        Fill::Solid(lens),
    );
    let (ink, dim) = if lit {
        (p.lit_ink, p.lit_ink)
    } else {
        (p.key_ink, p.key_dim)
    };
    let full = h >= 44.0;
    let chip_y = if full { y + 10.0 } else { y + 11.0 };
    let chip_x = x + w - 20.0;
    let mut name_end = x + w - 8.0;
    if pad.choke > 0 {
        b.rrect(
            m.r(chip_x, chip_y, 13.0, 14.0),
            3.0 * k,
            Fill::Solid(p.choke),
        );
        let mut letter = [0u8; 4];
        let l = crate::views::pulsus_editor::choke_letter(pad.choke).encode_utf8(&mut letter);
        let mut wd = sans(11.0, p.choke_ink, true);
        wd.face = Some((crate::kit::skin::Weight::SemiBold, false));
        wd.put_in(
            b,
            s,
            m.tk,
            m.r(chip_x, chip_y, 13.0, 14.0),
            egui::Align::Center,
            Src::Str(l),
        );
        name_end = chip_x - 4.0;
    }
    if fx > 0 {
        let fw = 30.0;
        let fx_x = name_end - fw;
        let fr = m.r(fx_x, chip_y, fw, 14.0);
        b.rrect_stroke(fr, 3.0 * k, k, dim);
        let label = crate::i18n::tf("pulsus.pad.fx_chip", &[("n", &fx.to_string())]);
        sans(11.0, dim, true).put_in(b, s, m.tk, fr, egui::Align::Center, Src::Str(&label));
        name_end = fx_x - 4.0;
    }
    let name_y = if full { y + 21.0 } else { y + 22.0 };
    let name_ink = if pad.muted { dim } else { ink };
    // A long name (a localised «Hi-hat de pedal») a hair smaller before it is elided.
    let ctx = b.ctx().clone();
    let room = name_end - x - 9.0;
    let size = [12.5, 12.0, 11.5, 11.0]
        .into_iter()
        .find(|z| tw(&ctx, s, m, &sans(*z, name_ink, true), Src::Str(&pad.name)) <= room)
        .unwrap_or(11.0);
    let put = sans(size, name_ink, true).put(
        b,
        s,
        m,
        (x + 9.0, name_y),
        name_end - x - 9.0,
        Align2::LEFT_CENTER,
        Src::Str(&pad.name),
    );
    if pad.muted && put.is_positive() {
        // Struck through, not only dimmed: a state is never carried by colour alone.
        b.hline(put.left(), put.right(), put.center().y, k, name_ink);
    }
    if h >= 30.0 {
        let note = pitch_name(pad.pitch);
        mono(11.0, dim).put(
            b,
            s,
            m,
            (x + 9.0, y + h - 5.0),
            40.0,
            Align2::LEFT_CENTER,
            Src::Str(&note),
        );
        cond_plain(11.0, dim).put(
            b,
            s,
            m,
            (x + w - 8.0, y + h - 5.0),
            w - 44.0,
            Align2::RIGHT_CENTER,
            Src::Str(&caption(pad)),
        );
    }
    if full {
        let x1 = x + w - 9.0 - if pad.choke > 0 { 24.0 } else { 0.0 };
        wave(
            b,
            m,
            (x + 9.0, x1, y + 31.0),
            preview,
            if lit { p.lit_ink } else { p.wave_pad },
        );
    }
}

/// A pad's rendered hit as the grid draws it (min/max columns over its own span), from `x0`
/// to `x1` about `mid`, 5.5 points to its peak — on a square-root scale, so a key 11 points
/// tall still shows how long its hit rings (a tail at −24 dB draws at a quarter of the
/// peak, not invisible under a pixel).
fn wave(
    b: &mut Brush,
    m: &Map,
    (x0, x1, mid): (f32, f32, f32),
    preview: &Preview,
    ink: egui::Color32,
) {
    let n = preview.columns.len();
    if n == 0 || x1 <= x0 + 2.0 {
        return;
    }
    let cols = (((x1 - x0) * m.k * b.ppp()) as usize).clamp(8, n);
    let peak = preview.peak.max(1e-4);
    let mut top = Vec::with_capacity(cols + 1);
    let mut bot = Vec::with_capacity(cols + 1);
    for c in 0..cols {
        let from = c * n / cols;
        let to = ((c + 1) * n / cols).max(from + 1).min(n);
        let (mut lo, mut hi) = (0.0f32, 0.0f32);
        for (a, z) in &preview.columns[from..to] {
            lo = lo.min(*a);
            hi = hi.max(*z);
        }
        let x = x0 + (x1 - x0) * c as f32 / (cols - 1) as f32;
        let curve = |v: f32| v.signum() * (v.abs() / peak).sqrt() * 5.5;
        top.push(m.p(x, mid - curve(hi) - 0.4));
        bot.push(m.p(x, mid - curve(lo) + 0.4));
    }
    b.between(&top, &bot, ink);
}

/// The choke groups' buses in the second voice: under each row of a group's keys a bus from
/// its first member's chip to its last, a drop from each member's key into it; rows of one
/// group joined at the keys' left.
#[allow(clippy::too_many_arguments)]
fn buses(
    b: &mut Brush,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    kit: &PulsusParams,
    place: &dyn Fn(usize) -> (f32, f32),
    kh: f32,
    rgap: f32,
    x0: f32,
) {
    let k = m.k;
    let line = |b: &mut Brush, a: (f32, f32), z: (f32, f32)| {
        b.segment(m.p(a.0, a.1), m.p(z.0, z.1), 2.0 * k, p.choke, false);
    };
    for group in 1..=cantus_core::CHOKE_GROUPS {
        let members: Vec<usize> = kit
            .pads
            .iter()
            .enumerate()
            .filter(|(_, q)| q.choke == group)
            .map(|(i, _)| i)
            .collect();
        if members.len() < 2 {
            continue;
        }
        hits.buses
            .push(members.iter().map(|&i| kit.pads[i].pitch).collect());
        let mut rows: Vec<(f32, f32, f32)> = Vec::new(); // (bus y, first x, last x)
        for &i in &members {
            let (x, y) = place(i);
            let cx = x + KEY_W - 13.5;
            let by = y + kh + rgap * 0.5;
            line(b, (cx, y + kh), (cx, by));
            match rows.iter_mut().find(|r| (r.0 - by).abs() < 0.5) {
                Some(r) => {
                    r.1 = r.1.min(cx);
                    r.2 = r.2.max(cx);
                }
                None => rows.push((by, cx, cx)),
            }
        }
        for r in &rows {
            if r.2 > r.1 {
                line(b, (r.1, r.0), (r.2, r.0));
            }
        }
        for w in rows.windows(2) {
            let side = x0 - 3.0;
            line(b, (w[0].1, w[0].0), (side, w[0].0));
            line(b, (side, w[0].0), (side, w[1].0));
            line(b, (side, w[1].0), (w[1].1, w[1].0));
        }
    }
}

/// *+ Pad ▾*: a dashed empty place; its list adds a pad of the voice chosen.
#[allow(clippy::too_many_arguments)]
fn add_key(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    track: TrackId,
    (x, y, w, h): (f32, f32, f32, f32),
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let id = ui.id().with("pulsus-face-add");
    let resp = ui.interact(r, id, Sense::click());
    let ink = if resp.hovered() { p.print } else { p.dim };
    let ctx = ui.ctx().clone();
    let words = sans(12.5, ink, true);
    let lw = tw(&ctx, s, m, &words, Src::Key("pulsus.pad.add"));
    with_brush(ui.painter(), |b| {
        let pts = [
            r.left_top(),
            r.right_top(),
            r.right_bottom(),
            r.left_bottom(),
            r.left_top(),
        ];
        b.dashed(&pts, 1.1 * k, p.rule, 4.0 * k, 3.0 * k);
        let lx = x + w * 0.5 - (lw + 14.0) * 0.5;
        let mid = y + h * 0.5;
        words.put(
            b,
            s,
            m,
            (lx, mid + 5.0),
            lw + 4.0,
            Align2::LEFT_CENTER,
            Src::Key("pulsus.pad.add"),
        );
        let mx = lx + lw + 10.0;
        let caret = [
            m.p(mx - 4.0, mid - 1.0),
            m.p(mx, mid + 3.5),
            m.p(mx + 4.0, mid - 1.0),
        ];
        b.polyline(&caret, 1.4 * k, ink);
    });
    if resp.hovered() {
        hint::set_text(
            &ctx,
            &t("pulsus.pad.add"),
            "",
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    let voices: Vec<Src<'_>> = PadVoice::ALL
        .iter()
        .map(|v| Src::Key(v.label_key()))
        .collect();
    let items = parts::radio_items(&voices, None);
    if let Some(i) = parts::dropdown(ui, id.with("list"), r, s, &items, resp.clicked()) {
        crate::views::pulsus_editor::add_pad(app, track, PadVoice::ALL[i]);
    }
    hits.note("add_pad", r);
}

/// A key's right-click menu: mute (or unmute) and remove.
#[allow(clippy::too_many_arguments)]
fn pad_menu(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    track: TrackId,
    kit: &PulsusParams,
    menu_for: Option<PadId>,
    place: &dyn Fn(usize) -> (f32, f32),
    kh: f32,
) {
    let id = egui::Id::new(("pulsus-face-pad-menu", track.0));
    if let Some(q) = menu_for {
        ui.data_mut(|d| d.insert_temp(id.with("pad"), q));
    }
    let Some(pid) = ui.data(|d| d.get_temp::<PadId>(id.with("pad"))) else {
        return;
    };
    let Some(i) = kit.index_of(pid) else {
        return;
    };
    let pad = kit.pads[i].clone();
    let (x, y) = place(i);
    let mute_key = if pad.muted {
        "pulsus.unmute"
    } else {
        "pad.mute"
    };
    let items = [
        Item::action(Src::Key(mute_key)),
        Item::action(Src::Key("pad.remove")),
    ];
    let c: Pos2 = m.p(x + KEY_W * 0.5, y + kh * 0.5);
    let anchor = Rect::from_min_size(c, vec2(KEY_W * 0.5 * m.k, 0.0));
    match parts::dropdown(ui, id, anchor, s, &items, menu_for.is_some()) {
        Some(0) => {
            let v = if pad.muted { 0.0 } else { 1.0 };
            set_field(app, track, pad.id, PadField::Mute, v, false);
        }
        Some(_) => app.remove_pad(track, i),
        None => {}
    }
}
