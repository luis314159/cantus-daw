//! The selected piece's panel, at the editor's right: its name and size with *Hear*; its
//! articulations on their keys (a click plays one); where it is struck (a click on the head
//! plays it struck there: the centre, towards the edge, the rim, a cymbal's bell); its
//! sound (tune, damping, a snare's wires, level — `p{n}.*`); and which mics hear it, with
//! the way to the mixer. Scrolls when the window is shorter than it.

use super::cards::{knob_cell, value_words, Num};
use super::iu::{self, words};
use super::{def, press, Look};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::mix;
use crate::kit::glyph_browser::Glyph as Gb;
use crate::kit::{with_brush, Fill, Style};
use crate::views::mixer::look::{Pal, W};
use cantus_core::inst::tympanum_kit::{KitDef, PieceDef, PieceKind};
use cantus_core::{NativeSpec, TrackId};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense, Vec2};

const ART_ROW: f32 = 24.0;

/// The mics that hear piece `p`: its own, and every mic that hears the whole kit, less any
/// whose cell for it is off.
pub fn heard_by(def: &KitDef, spec: &NativeSpec, p: u16) -> Vec<String> {
    def.mics
        .iter()
        .filter(|m| m.main_for.contains(&p) || m.main_for.is_empty())
        .filter(|m| {
            let k = format!("b{p}.{}.on", m.output.0);
            spec.kind.param(&k).is_none() || spec.get(&k) >= 0.5
        })
        .map(|m| def::mic_name(def, m))
        .collect()
}

/// The articulation a point of the head plays: `d` is its distance from the centre, 0…1.
fn struck(pd: &PieceDef, d: f32) -> usize {
    let find = |ids: &[&str]| {
        ids.iter()
            .find_map(|id| pd.articulations.iter().position(|a| a.id == *id))
    };
    let at = if def::is_cymbal(pd.kind) {
        if d < 0.25 {
            find(&["bell"])
        } else if d > 0.85 {
            find(&["edge"])
        } else {
            find(&["bow", "edge", "closed"])
        }
    } else if d > 0.92 {
        find(&["rimshot", "rim"])
    } else if d > 0.6 {
        find(&["edge", "center"])
    } else {
        find(&["center"])
    };
    at.unwrap_or(0)
}

/// A part's heading: the classic card head, or the new face's programme heading over its
/// rule.
fn title(b: &mut crate::kit::Brush, s: &Style, r: Rect, name: &str, note: &str) {
    if super::face::on() {
        super::face::heading(b, s, r, name, note);
        super::face::rule(b, s, r.left(), r.right(), r.bottom());
    } else {
        iu::head(b, s, r, name, note);
    }
}

/// The panel in `r`.
#[allow(clippy::too_many_arguments)]
pub fn panel(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    def: &KitDef,
    s: &Style,
    r: Rect,
    lk: &mut Look,
) {
    let p = Pal::of(s);
    // r49:tympanum — on the new face the panel stands on the wall: no card.
    let stage = super::face::on();
    if !stage {
        with_brush(ui.painter(), |b| iu::card(b, s, r));
    }
    let Some(pd) = def
        .pieces
        .iter()
        .find(|x| x.index == lk.piece)
        .or(def.pieces.first())
    else {
        return;
    };
    // r51 faces8 — 16 from both sides of the panel to its content on the new face.
    let pad = s.s(if stage { 16.0 } else { 14.0 });
    let inner = r.shrink2(vec2(pad, s.s(4.0)));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(r)
            .id_salt(("tymp-piece", track.0)),
    );
    child.set_clip_rect(r.shrink(s.s(1.0)).intersect(ui.clip_rect()));
    if ui.ctx().pointer_hover_pos().is_some_and(|q| r.contains(q)) {
        lk.piece_scroll -= ui.input(|i| i.smooth_scroll_delta.y);
    }
    let mut y = inner.top() + s.s(6.0) - lk.piece_scroll;
    // The new face's panel is a little tighter: it has no card to pad it, and it must read
    // whole at the Kit view's least size.
    // r51 faces8 — the board's rows, 21 apart.
    let art_row = if stage { 21.0 } else { ART_ROW };
    let tight = |classic: f32, new: f32| s.s(if stage { new } else { classic });
    let x = inner.left();
    let w = inner.width();
    // The head: name, size, Hear.
    let name = def::piece_name(pd);
    let hear = t("tympanum.hear");
    let hw = iu::width(ui, s, &hear, 12.0, W::Medium) + s.s(38.0);
    // r51 faces8 — level with the name's top on the new face (the board's).
    let hr = Rect::from_min_size(pos2(x + w - hw, y + tight(4.0, 1.0)), vec2(hw, s.s(28.0)));
    let hresp = iu::button(
        &child,
        s,
        hr,
        child.id().with("hear"),
        &hear,
        iu::Lead::Glyph(Gb::Speaker),
        false,
        true,
    );
    let hresp = iu::hint(hresp, || t("tympanum.hear_tip"));
    if super::pressed(&hresp) {
        if let Some(a) = pd.articulations.first() {
            press(app, track, lk, a.key, pd.index);
        }
    }
    // The name, large on the new face unless a long one asks the classic size.
    let room = hr.left() - s.s(8.0) - x;
    let big = stage && iu::width(ui, s, &name, 21.0, W::SemiBold) <= room;
    let size = if big { 21.0 } else { 17.0 };
    with_brush(child.painter(), |b| {
        let nr = Rect::from_min_max(pos2(x, y), pos2(hr.left() - s.s(8.0), y + s.s(24.0)));
        words(
            b,
            s,
            &name,
            nr,
            Align2::LEFT_CENTER,
            size,
            W::SemiBold,
            p.ink1,
        );
        let sr = Rect::from_min_size(pos2(x, y + s.s(24.0)), vec2(w, s.s(16.0)));
        words(
            b,
            s,
            &def::size_text(pd),
            sr,
            Align2::LEFT_CENTER,
            11.0,
            W::Regular,
            p.ink3,
        );
    });
    y += tight(50.0, 48.0);
    // The articulations.
    with_brush(child.painter(), |b| {
        let hr = Rect::from_min_size(pos2(x, y), vec2(w, s.s(20.0)));
        title(b, s, hr, &t("tympanum.articulations"), &t("tympanum.key"));
    });
    y += tight(24.0, 22.0);
    for (i, a) in pd.articulations.iter().enumerate() {
        let row = Rect::from_min_size(pos2(x - s.s(6.0), y), vec2(w + s.s(12.0), s.s(art_row)));
        let resp = child.interact(row, child.id().with(("art", i)), Sense::click_and_drag());
        let an = def::said(&a.label);
        let kn = crate::controllers::note_name(a.key);
        let resp = iu::hint(resp, || {
            tf("tympanum.art_tip", &[("name", &an), ("key", &kn)])
        });
        if super::pressed(&resp) {
            press(app, track, lk, a.key, pd.index);
        }
        let lit = lk.last_key == a.key
            || (i == 0 && pd.articulations.iter().all(|x| x.key != lk.last_key));
        // r45:polish — the row's ground as painted: its key name and number are held on it
        // (the lit row's 6 % lift took the dim ink to 4.13:1 — sweep 4).
        let g = if lit {
            mix(p.surface, p.ink1, 0.06)
        } else if resp.hovered() {
            mix(p.surface, p.ink1, 0.03)
        } else {
            p.surface
        };
        let on_row = |ink| crate::kit::color::ensure_contrast_all(ink, &[g, p.surface], 4.6);
        with_brush(child.painter(), |b| {
            if lit || resp.hovered() {
                b.rrect(b.snap_rect(row), s.s(4.0), Fill::Solid(g));
            }
            // The play mark.
            let c = pos2(row.left() + s.s(12.0), row.center().y);
            let (h, d) = (s.s(3.5), s.s(3.0));
            let ink = if lit { p.accent } else { p.ink3 };
            b.polygon(
                &[
                    pos2(c.x - d * 0.6, c.y - h),
                    pos2(c.x + d, c.y),
                    pos2(c.x - d * 0.6, c.y + h),
                ],
                ink,
            );
            let nr = Rect::from_min_max(
                pos2(row.left() + s.s(24.0), row.top()),
                pos2(row.right() - s.s(70.0), row.bottom()),
            );
            words(
                b,
                s,
                &an,
                nr,
                Align2::LEFT_CENTER,
                12.0,
                if lit { W::SemiBold } else { W::Regular },
                p.ink1,
            );
            if stage {
                // r51 faces8 — the note and its number in the board's mono, ending 30 and 0
                // from the panel's right.
                let base = super::face_parts::baseline_in(s, row, 12.0);
                let end = row.right() - s.s(6.0);
                super::face_parts::mono_say(
                    b,
                    s,
                    &kn,
                    (end - s.s(30.0), base),
                    Align2::RIGHT_CENTER,
                    s.s(40.0),
                    11.0,
                    on_row(p.ink2),
                    false,
                );
                super::face_parts::mono_say(
                    b,
                    s,
                    &a.key.to_string(),
                    (end, base),
                    Align2::RIGHT_CENTER,
                    s.s(26.0),
                    11.0,
                    on_row(p.ink3),
                    false,
                );
            } else {
                let kr = Rect::from_min_max(
                    pos2(row.right() - s.s(70.0), row.top()),
                    pos2(row.right() - s.s(30.0), row.bottom()),
                );
                words(
                    b,
                    s,
                    &kn,
                    kr,
                    Align2::RIGHT_CENTER,
                    11.0,
                    W::Regular,
                    on_row(p.ink2),
                );
                let mr = Rect::from_min_max(
                    pos2(row.right() - s.s(28.0), row.top()),
                    pos2(row.right() - s.s(6.0), row.bottom()),
                );
                words(
                    b,
                    s,
                    &a.key.to_string(),
                    mr,
                    Align2::RIGHT_CENTER,
                    11.0,
                    W::Regular,
                    on_row(p.ink3),
                );
            }
        });
        y += s.s(art_row);
    }
    y += s.s(4.0);
    let note = if def.modelled {
        t("tympanum.modelled_note")
    } else {
        tf("tympanum.recorded_note", &[("n", &8)])
    };
    if stage {
        // r51 faces8 — the note at 11 (it was 10), its lines 14 apart.
        let lines = with_brush(child.painter(), |b| {
            super::face_parts::prose(
                b,
                &child,
                s,
                (x, y + s.s(11.0)),
                w,
                &note,
                (11.0, 14.0),
                p.ink3,
            )
        });
        y += s.s(14.0) * lines as f32 + s.s(14.0);
    } else {
        let used = with_brush(child.painter(), |b| {
            iu::prose(
                b,
                &child,
                s,
                Rect::from_min_size(pos2(x, y), vec2(w, s.s(40.0))),
                &note,
                p.ink3,
                Align2::LEFT_TOP,
            )
        });
        y += used + s.s(14.0);
    }
    // Where it is struck (on the new face its heading stands without a rule, the board's).
    with_brush(child.painter(), |b| {
        let hr = Rect::from_min_size(pos2(x, y), vec2(w, s.s(20.0)));
        if stage {
            super::face::heading(b, s, hr, &t("tympanum.struck"), &t("tympanum.struck_hint"));
        } else {
            title(b, s, hr, &t("tympanum.struck"), &t("tympanum.struck_hint"));
        }
    });
    y += tight(26.0, 20.0);
    y = struck_part(app, &child, track, spec, pd, s, pos2(x, y), w, lk);
    // Its sound (on the new face its rule runs on from the heading, the board's).
    with_brush(child.painter(), |b| {
        let hr = Rect::from_min_size(pos2(x, y), vec2(w, s.s(20.0)));
        if stage {
            let hw = super::face::heading(b, s, hr, &t("tympanum.sound"), "");
            super::face::rule(b, s, x + hw + s.s(10.0), x + w, hr.center().y);
        } else {
            title(b, s, hr, &t("tympanum.sound"), "");
        }
    });
    y += tight(22.0, 20.0);
    let n = pd.index;
    let mut cells: Vec<(String, &str, Num)> = vec![
        (
            format!("p{n}.tune"),
            "tympanum.tune",
            Num::new(-12.0, 12.0, 0.0, "st").signed(),
        ),
        (
            format!("p{n}.damp"),
            "tympanum.damp",
            Num::new(0.0, 1.0, 0.0, "%").pct(),
        ),
    ];
    if pd.kind == PieceKind::Snare {
        cells.push((
            format!("p{n}.wires"),
            "tympanum.wires",
            Num::new(0.0, 2.0, 1.0, "%").factor(), // r45:polish — a factor round 1
        ));
    }
    cells.push((
        format!("p{n}.level"),
        "tympanum.level",
        Num::new(-96.0, 12.0, 0.0, "dB"),
    ));
    if stage {
        // r51 faces8 — the board's: each cell at least 48, as wide as its name and its
        // longest value (reading pass: «−96.0 dB» and «+12.0 st» did not fit their wells),
        // names and wells 6 apart, the room left shared; the footlight knob 43 across; its
        // value (mono 11.5) in a well under it. Damping's Spanish name is the locale's short
        // form (`tympanum.damp.short`).
        const VALUE: f32 = 11.5;
        let names: Vec<String> = cells
            .iter()
            .map(|(_, label, _)| {
                if *label == "tympanum.damp" {
                    t("tympanum.damp.short")
                } else {
                    t(label)
                }
            })
            .collect();
        let parts: Vec<(f32, f32)> = cells
            .iter()
            .zip(&names)
            .map(|((_, _, num), name)| {
                (
                    iu::width(ui, s, name, 11.5, W::Regular),
                    super::face_parts::widest(ui.ctx(), s, num, VALUE) + s.s(4.0),
                )
            })
            .collect();
        let widths = super::face_parts::cell_widths(&parts, s.s(48.0), s.s(6.0));
        let extra = (w - widths.iter().sum::<f32>()) / cells.len().max(1) as f32;
        let mut cx = x;
        for (((key, _, num), (cw0, (_, well))), name) in
            cells.iter().zip(widths.iter().zip(&parts)).zip(&names)
        {
            let cw = cw0 + extra;
            let mid = cx + cw * 0.5;
            // r51 faces8 fix: the knob's centre 40 and the name's baseline 11.5 under the
            // row's top (were 37 and 10): the default's notch 1.5 further from the name's
            // ink (the display checker found 2-3 px, wants 2.8-3.5), and the name 1.5 lower
            // so the cap gap under the SOUND title passes 0.5 em in Spanish («SONIDO» over
            // «Afinación» read 0.48 at 10.5 — half a point is lost to the pixel at 100 %).
            // The well still ends inside the 97-pt row (40 + 24 + 18 = 82).
            let c = pos2(mid, y + s.s(40.0));
            let ww = (well + extra.max(0.0)).min(s.s(58.0).max(*well));
            super::face_parts::knob(
                app,
                &child,
                track,
                spec,
                s,
                super::face_parts::Bound {
                    key,
                    label: name,
                    num: *num,
                },
                super::face_parts::Place {
                    name: Rect::from_center_size(
                        pos2(mid, y + s.s(11.5) - 11.5 * 0.36 * s.k),
                        vec2(cw, s.s(16.0)),
                    ),
                    c,
                    across: s.s(super::face_parts::SOUND_KNOB),
                    well: Rect::from_min_size(
                        pos2(mid - ww * 0.5, c.y + s.s(24.0)),
                        vec2(ww, s.s(18.0)),
                    ),
                    size: VALUE,
                },
            );
            cx += cw;
        }
        y += s.s(97.0);
    } else {
        // Equal cells while every name fits its share; else each cell as wide as its name
        // and the room left shared evenly: a snare's «Amortiguación» beside «Bordonera»
        // overlapped in four equal cells in Spanish (the names reach 7 pt past their cells,
        // `knob_cell`).
        let room = w + s.s(12.0);
        let n_cells = cells.len() as f32;
        let needs: Vec<f32> = cells
            .iter()
            .map(|(_, label, _)| iu::width(ui, s, &t(label), 11.0, W::Regular) + s.s(4.0))
            .collect();
        let spare = room - needs.iter().sum::<f32>();
        let widths: Vec<f32> = if needs.iter().all(|n| *n <= room / n_cells) || spare < 0.0 {
            vec![room / n_cells; cells.len()]
        } else {
            needs.iter().map(|n| n + spare / n_cells).collect()
        };
        let mut cx = x - s.s(6.0);
        for ((key, label, num), cw) in cells.iter().zip(&widths) {
            let cr = Rect::from_min_size(pos2(cx, y), vec2(*cw, s.s(78.0)));
            knob_cell(app, &child, track, spec, s, cr, key, &t(label), *num);
            cx += cw;
        }
        y += s.s(84.0);
    }
    // Heard by.
    let open = t("tympanum.open_mixer");
    // r51 faces8 — the link at 12 in the board's weight on the new face.
    let (open_size, open_w) = if stage {
        (12.0, W::SemiBold)
    } else {
        (11.0, W::Medium)
    };
    let ow = iu::width(ui, s, &open, open_size, open_w) + s.s(2.0);
    let or = Rect::from_min_size(pos2(x + w - ow, y), vec2(ow, s.s(20.0)));
    let oresp = child.interact(or, child.id().with("open-mixer"), Sense::click());
    // fx/final — the help line names where the link goes (as Chorda's does).
    let oresp = iu::hint(oresp, || t("tympanum.open_mixer_tip"));
    if oresp.clicked() {
        if let Some(m) = def::main_of(def, pd.index) {
            lk.mic = m.output.0;
        }
        app.inst.view = super::super::View::Mixer; // r40:integration — the frame's Mixer
    }
    let mics = heard_by(def, spec, pd.index);
    let list = if mics.is_empty() {
        t("tympanum.heard_by_none")
    } else {
        mics.join(", ")
    };
    let used = with_brush(child.painter(), |b| {
        let hr = Rect::from_min_max(pos2(x, y), pos2(or.left() - s.s(6.0), y + s.s(20.0)));
        if stage {
            super::face::heading(b, s, hr, &t("tympanum.heard_by"), "");
        } else {
            words(
                b,
                s,
                &t("tympanum.heard_by"),
                hr,
                Align2::LEFT_CENTER,
                12.0,
                W::SemiBold,
                p.ink1,
            );
        }
        words(
            b,
            s,
            &open,
            or,
            Align2::RIGHT_CENTER,
            open_size,
            open_w,
            if oresp.hovered() { p.ink1 } else { p.accent },
        );
        if stage {
            // r51 faces8 — at 11.5 in ink 1, broken only between the mics' names, the
            // lines 15 apart from 32 under the heading's top.
            let lines = if mics.is_empty() {
                vec![list.clone()]
            } else {
                super::face_parts::list_lines(&child, s, &mics, w, 11.5)
            };
            for (i, line) in lines.iter().enumerate() {
                crate::views::mixer::look::say(
                    b,
                    s,
                    line,
                    x,
                    y + s.s(32.0 + 15.0 * i as f32),
                    Align2::LEFT_CENTER,
                    w,
                    11.5,
                    W::Regular,
                    p.ink1,
                );
            }
            s.s(15.0) * lines.len() as f32
        } else {
            iu::prose(
                b,
                &child,
                s,
                Rect::from_min_size(pos2(x, y + s.s(22.0)), vec2(w, s.s(60.0))),
                &list,
                p.ink2,
                Align2::LEFT_TOP,
            )
        }
    });
    y += tight(22.0, 20.0) + used + tight(10.0, 6.0);
    let content = y + lk.piece_scroll - r.top();
    lk.piece_scroll = lk.piece_scroll.clamp(0.0, (content - r.height()).max(0.0));
}

/// r51 faces8 — where the struck head's spot stands: the last hit's place (`v`, the head's
/// radius 1 at its edge) on a head of centre `c` whose playing area reaches `reach`, and no
/// spot before the piece is hit. One rule for both faces: a spot is a reading, so the
/// offset's own place (a third of the way out at +0 %) is never drawn as if it were a hit.
fn struck_spot(v: Option<Vec2>, c: Pos2, reach: f32) -> Option<Pos2> {
    v.map(|v| c + v * reach * 0.92)
}

/// The head seen from above with the last hit's spot; at its right where hits land (from
/// the centre, how widely) and the last hit's strength. Returns the y under it.
#[allow(clippy::too_many_arguments)]
fn struck_part(
    app: &mut CantusApp,
    ui: &egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    pd: &PieceDef,
    s: &Style,
    at: Pos2,
    w: f32,
    lk: &mut Look,
) -> f32 {
    let p = Pal::of(s);
    let stage = super::face::on();
    // r51 faces8 — the head 84 across on the new face (the board's), so its sliders and
    // their wells stand beside it.
    let d = s.s(if stage { 84.0 } else { 96.0 });
    let c = pos2(at.x + d * 0.5, at.y + d * 0.5);
    let rad = d * 0.5;
    let hit = Rect::from_center_size(c, vec2(d, d));
    let resp = ui.interact(
        hit,
        ui.id().with(("struck", pd.index)),
        Sense::click_and_drag(),
    );
    let resp = iu::hint(resp, || t("tympanum.struck_tip"));
    if super::pressed(&resp) {
        if let Some(q) = resp.interact_pointer_pos() {
            let v = (q - c) / rad;
            let dist = v.length().min(1.0);
            let a = struck(pd, dist);
            lk.piece = pd.index;
            let key = format!("p{}.pos", pd.index);
            if spec.kind.param(&key).is_some() {
                app.set_inst_value(track, &key, (dist * 2.0 - 1.0).clamp(-1.0, 1.0), false);
            }
            if let Some(art) = pd.articulations.get(a) {
                press(app, track, lk, art.key, pd.index);
            }
            if let Some(h) = lk.hit.as_mut() {
                h.2 = v.clamp(Vec2::splat(-1.0), Vec2::splat(1.0));
            }
        }
    }
    let n = pd.index;
    let from = Num::new(-1.0, 1.0, 0.0, "%").pct().signed();
    let spread = Num::new(0.0, 1.0, cantus_core::inst::tympanum::SPREAD, "%")
        .pct()
        .pm();
    let fk = format!("p{n}.pos");
    let sk = format!("p{n}.spread");
    let (fv, sv) = (from.value(spec, &fk), spread.value(spec, &sk));
    let last = lk.hit.filter(|h| h.0 == n);
    // The spot (see below): where it stands, if it is drawn at all — the same rule on both
    // faces (`struck_spot`).
    let zone = if stage { 0.76 } else { 1.0 };
    let spot_at = struck_spot(last.map(|h| h.2), c, rad * zone);
    ui.ctx()
        .data_mut(|d| d.insert_temp(super::face::struck_head_id(track), (hit, spot_at)));
    with_brush(ui.painter(), |b| {
        let cym = def::is_cymbal(pd.kind);
        // The head from above: on the new face the piece's own disc, as along the lip.
        if stage {
            super::row::disc(b, s, c, rad, pd.kind);
        } else {
            b.circle(c, rad, Fill::Solid(p.well));
            b.circle_stroke(c, rad - s.s(1.0), s.s(1.2), mix(p.well, p.ink1, 0.45));
        }
        let (dash, bell, spot_ink) = if stage {
            (
                crate::kit::skin::stage_look::HEAD_MARK,
                crate::kit::skin::stage_look::HEAD_MARK,
                crate::kit::skin::stage_look::SPOT,
            )
        } else {
            (
                mix(p.well, p.ink1, 0.25),
                mix(p.well, p.ink1, 0.18),
                p.accent,
            )
        };
        // A disc's head is narrower than the classic circle: the zones keep inside it
        // (`zone`, above).
        // The zones: the playing area (dashed rings), a cymbal's bell.
        for f in [0.33, 0.66] {
            let pts: Vec<Pos2> = (0..=48)
                .map(|i| {
                    let a = i as f32 / 48.0 * std::f32::consts::TAU;
                    c + vec2(cantus_dsp::math::cos(a), cantus_dsp::math::sin(a)) * rad * zone * f
                })
                .collect();
            b.dashed(&pts, b.px(), dash, s.s(2.0), s.s(3.0));
        }
        if cym && !stage {
            b.circle(c, rad * 0.22, Fill::Solid(bell));
        }
        // The spot: the last hit's only, on both faces (r51 faces8 fix) — while *Last hit*
        // reads a dash there is no spot, so a «+0 %» never sits beside a spot off the
        // centre (the offset counts from the piece's own spot, not from the head's centre).
        if let Some(q) = spot_at {
            b.circle(
                q,
                s.s(5.5),
                Fill::Solid(crate::kit::color::with_alpha(spot_ink, 0.3)),
            );
            b.circle(q, s.s(3.5), Fill::Solid(spot_ink));
        }
        if stage {
            return;
        }
        // The figures at its right.
        let fx = c.x + rad + s.s(14.0);
        let fw = at.x + w - fx;
        let rows = [
            (
                t("tympanum.from_centre"),
                from.text(fv),
                Some((fv + 1.0) * 0.5),
            ),
            (t("tympanum.spread"), spread.text(sv), Some(sv)),
            (
                t("tympanum.last_hit"),
                (
                    last.map_or("\u{2014}".to_string(), |h| h.1.to_string()),
                    String::new(),
                ),
                None,
            ),
        ];
        for (i, (label, (num, unit), bar)) in rows.iter().enumerate() {
            let ry = at.y + s.s(4.0) + i as f32 * s.s(32.0);
            let lr = Rect::from_min_size(pos2(fx, ry), vec2(fw, s.s(16.0)));
            words(
                b,
                s,
                label,
                lr,
                Align2::LEFT_CENTER,
                11.0,
                W::Regular,
                p.ink2,
            );
            value_words(b, s, &p, lr, num, unit, Align2::RIGHT_CENTER);
            if let Some(v) = bar {
                let br = Rect::from_min_size(
                    pos2(fx, lr.bottom() + s.s(4.0)),
                    vec2(fw * 0.35, s.s(3.0)),
                );
                b.rrect(b.snap_rect(br), s.s(1.5), Fill::Solid(p.bar_track));
                let fr =
                    Rect::from_min_size(br.min, vec2(br.width() * v.clamp(0.0, 1.0), br.height()));
                b.rrect(b.snap_rect(fr), s.s(1.5), Fill::Solid(p.ink2));
                crate::views::inspector::look::handle(
                    b,
                    &p,
                    pos2(fr.right(), br.center().y),
                    false,
                    1.0,
                );
            }
        }
    });
    if stage {
        let fx = c.x + rad + s.s(14.0);
        let rows = [
            (fk.as_str(), t("tympanum.from_centre"), from),
            (sk.as_str(), t("tympanum.spread"), spread),
        ];
        struck_sliders(app, ui, track, spec, s, (fx, at.y, at.x + w), &rows);
        let last_words = last.map_or("\u{2014}".to_string(), |h| h.1.to_string());
        with_brush(ui.painter(), |b| {
            let y = at.y + s.s(87.0);
            let say = crate::views::mixer::look::say;
            say(
                b,
                s,
                &t("tympanum.last_hit"),
                fx,
                y,
                Align2::LEFT_CENTER,
                at.x + w - fx - s.s(40.0),
                11.5,
                W::Regular,
                p.ink1,
            );
            say(
                b,
                s,
                &last_words,
                at.x + w - s.s(4.0),
                y,
                Align2::RIGHT_CENTER,
                s.s(40.0),
                12.0,
                W::SemiBold,
                p.ink1,
            );
        });
    }
    at.y + d + s.s(14.0)
}

/// r51 faces8 — where hits land, on the new face: each figure's name over its slider (a
/// 4-pt track, a 14-pt thumb, its fill from the default) and its value in a well at its
/// end, as the board draws them; a drag along the row moves it, one undo step a drag.
fn struck_sliders(
    app: &mut CantusApp,
    ui: &egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    (fx, top, right): (f32, f32, f32),
    rows: &[(&str, String, Num); 2],
) {
    let p = Pal::of(s);
    for (i, (key, label, num)) in rows.iter().enumerate() {
        let t0 = top + s.s(36.0) * i as f32;
        let cy = t0 + s.s(28.0);
        // r51 faces8 reading pass: the well as wide as the longest value («−100 %»), the
        // thumb 6 clear of it at the end of its travel.
        let ww = super::face_parts::widest(ui.ctx(), s, num, 12.0).max(s.s(40.0)) + s.s(4.0);
        let (x0, x1) = super::face_parts::travel(s, fx, right - ww - s.s(6.0));
        let hit = Rect::from_min_max(pos2(fx, t0 + s.s(2.0)), pos2(right, cy + s.s(9.0)));
        let bar = Rect::from_min_max(pos2(x0, cy - s.s(2.0)), pos2(x1, cy + s.s(2.0)));
        let (resp, pos, n, u) =
            super::cards::bar_input(app, ui, track, spec, (hit, bar), key, label, *num);
        let from = super::face_parts::origin(spec, key, *num);
        let hot = resp.hovered() || resp.dragged();
        // Out of use in the kit's state (r51 faces8: a recorded kit, a struck drum, a cymbal's
        // Spread): the kit's disabled look, the value kept, the help line says why.
        let idle = super::face_parts::idle(spec, key);
        if i == 0 {
            ui.ctx()
                .data_mut(|d| d.insert_temp(super::face::struck_slider_id(track), hit));
        }
        with_brush(ui.painter(), |b| {
            crate::views::mixer::look::say(
                b,
                s,
                label,
                fx,
                t0 + s.s(14.0),
                Align2::LEFT_CENTER,
                right - fx,
                11.5,
                W::Regular,
                if idle { p.ink3 } else { p.ink1 },
            );
            super::face_parts::slider(b, s, (x0, x1, cy), pos, Some(from), (hot, idle));
            let well = Rect::from_min_size(pos2(right - ww, cy - s.s(9.0)), vec2(ww, s.s(18.0)));
            super::face_parts::value_well(b, s, well, (&n, &u), 12.0, idle);
        });
    }
}
