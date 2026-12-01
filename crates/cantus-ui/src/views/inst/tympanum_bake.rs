//! **Baked pieces**, under the modelled kit's row in the kits list (round 43, BACKLOG §4c.3):
//! a chip a piece — *computed* at rest, the bake's progress with a *Stop* while it is working,
//! and its size once it is baked — then what the whole kit holds, and the switch that says who
//! decides when a piece is baked again (*Live again · Ask · Keep it*).
//!
//! A chip is a toggle, one command each ([`set_baked`], its own exact inverse). A baked piece
//! costs about a two-hundredth of the computed one (the kick: 35.6 % of a core against 0.17 %)
//! and plays the drum's own strokes, so what the face has to say is only *which* pieces are
//! finished and what that is holding in memory.
//!
//! Only a piece a **struck** voice stands in can be baked (model 7, ADR 0168: the kick, the
//! snare and the toms) — a hi-hat is still a table and costs almost nothing — so the row is
//! drawn only where there is something to offer.

use super::iu::{self, words};
use super::kits::size_text;
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::text::Src;
use crate::kit::{with_brush, Fill, Style};
use crate::views::mixer::look::{Pal, W};
use cantus_core::inst::tympanum::bake::{clear, set_baked, set_when, When};
use cantus_core::{NativeSpec, TrackId};
use cantus_engine::inst::tympanum_bake as bakes;
use egui::{pos2, vec2, Align2, Rect};
use std::path::PathBuf;

/// A chip's height and the gap between them, the title's line and the switch's (unscaled).
const CHIP: f32 = 24.0;
const GAP: f32 = 5.0;
const TITLE: f32 = 16.0;
const SWITCH: f32 = 24.0;
/// What the row leaves at its left and right together.
const SIDES: f32 = 20.0;
/// What a chip is at least and at most wide: the longest piece name of a kit fits, and three
/// of them fit across the kits list (222 points), which is the narrowest place this is drawn.
const CHIP_MIN: f32 = 56.0;
const CHIP_MAX: f32 = 96.0;

/// A piece the row offers: its index, the key of its name, the measured table its struck voice
/// stands in, and the pad the kit will play it with (what it would be baked at).
pub struct Piece {
    pub index: u16,
    pub label: String,
    pub table: u8,
    /// The MIDI key the kit plays it on — the pad's own note, which is what a sample pack's
    /// midimap has to say (§4c.3 item 2).
    pub key: u8,
    pub pad: cantus_dsp::pulsus::PadSettings,
}

/// The pieces of this modelled kit a struck voice stands in, in the kit's own order — empty
/// when the song does not play model 7 at all, so the row is not drawn.
pub fn pieces(spec: &NativeSpec, kit: &str) -> Vec<Piece> {
    // Model 3 is what brings the struck pieces in (ADR 0059's key, `tympanum_unit`).
    if spec.get("model") < 2.5 {
        return Vec::new();
    }
    let Some(m) = cantus_engine::inst::tympanum::cache::modelled(kit) else {
        return Vec::new();
    };
    let (pads, n) = cantus_engine::inst::tympanum::pads_of(spec, &m);
    let mut out: Vec<Piece> = Vec::new();
    for (note, p) in pads[..n].iter() {
        if p.model != 5 {
            continue;
        }
        let table = p.measured & !cantus_dsp::pulsus::MEASURED_FOOT;
        if !cantus_dsp::pulsus::bake::can_bake(table) {
            continue;
        }
        let index = p.bus as u16;
        // One chip a piece, whatever its articulations: they are all the one drum.
        if out.iter().any(|q| q.index == index) {
            continue;
        }
        let label = m
            .def
            .pieces
            .iter()
            .find(|d| d.index == index)
            .map(|d| t(&d.label))
            .unwrap_or_else(|| index.to_string());
        out.push(Piece {
            index,
            label,
            table,
            key: *note,
            pad: *p,
        });
    }
    out
}

/// How tall the row is for `n` pieces across `w` **points**: the title, the chips wrapped
/// onto as many lines as they need (the pieces and *All* at the end of them), and the switch
/// on a line of its own, full width — which is what its three words need in Spanish, where
/// three segments of a shared line cut them.
///
/// Nothing here ever overlaps and nothing is cut: the kits list's own rule, and
/// `tympanum_bake_e2e` holds it at every scale in both languages.
pub fn height(n: usize, w: f32) -> f32 {
    if n == 0 {
        return 0.0;
    }
    // The same width the row itself lays its chips across, worked out once: the two cannot be
    // allowed to disagree, or the last chip falls past the row's foot and is not drawn.
    // n pieces, then *All*, then *Pack* — the kit written out as a sample pack (§4c.3 item 2).
    let per = per_line(n + 2, w - SIDES);
    let lines = (n + 2).div_ceil(per) as f32;
    TITLE + lines * (CHIP + GAP) + SWITCH + 2.0
}

/// How many chips fit across `w` points of **content** (the sides already taken off).
fn per_line(chips: usize, w: f32) -> usize {
    ((w / (CHIP_MIN + GAP)).floor().max(1.0) as usize).min(chips.max(1))
}

/// The row.
pub fn row(
    app: &mut CantusApp,
    ui: &egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    kit: &str,
    s: &Style,
    r: Rect,
) {
    let list = pieces(spec, kit);
    if list.is_empty() {
        return;
    }
    let p = Pal::of(s);
    let rate = app.engine.sample_rate as f32;
    let x0 = r.left() + s.s(SIDES * 0.6);
    let right = r.right() - s.s(SIDES * 0.4);
    let w = (right - x0).max(s.s(40.0));

    // The title, and at the right what the whole kit is holding — short, because the kits
    // list is 222 points wide and the whole of it belongs in the title's own words.
    let (held, bytes) = bakes::held();
    let tresp = ui.interact(
        Rect::from_min_size(pos2(x0, r.top()), vec2(w, s.s(TITLE))),
        ui.id().with(("tymp-bake-title", track.0)),
        egui::Sense::hover(),
    );
    let _ = iu::hint(tresp, || t("tympanum.bake.tip"));
    with_brush(ui.painter(), |b| {
        let tr = Rect::from_min_size(pos2(x0, r.top()), vec2(w * 0.55, s.s(TITLE)));
        words(
            b,
            s,
            &t("tympanum.bake"),
            tr,
            Align2::LEFT_CENTER,
            10.0,
            W::Medium,
            p.ink2,
        );
        let line = if held == 0 {
            t("tympanum.bake.nothing")
        } else {
            tf(
                "tympanum.bake.held",
                &[("pieces", &held), ("size", &size_text(bytes as u64))],
            )
        };
        let hr = Rect::from_min_size(pos2(x0 + w * 0.45, r.top()), vec2(w * 0.55, s.s(TITLE)));
        words(
            b,
            s,
            &line,
            hr,
            Align2::RIGHT_CENTER,
            9.0,
            W::Regular,
            p.ink3,
        );
    });

    // A chip a piece, wrapped, then *All* and *Pack* at the end of them.
    let chips = list.len() + 2;
    let per = per_line(chips, w / s.s(1.0));
    let cw = ((w - s.s(GAP) * (per as f32 - 1.0)) / per as f32).clamp(s.s(CHIP_MIN), s.s(CHIP_MAX));
    let place = |i: usize| {
        Rect::from_min_size(
            pos2(
                x0 + (i % per) as f32 * (cw + s.s(GAP)),
                r.top() + s.s(TITLE) + (i / per) as f32 * s.s(CHIP + GAP),
            ),
            vec2(cw, s.s(CHIP)),
        )
    };
    let mut all_baked = true;
    let mut any_baked = false;
    for (i, piece) in list.iter().enumerate() {
        let cr = place(i);
        if cr.bottom() > r.bottom() + 0.5 {
            return;
        }
        let on = chip(app, ui, track, spec, kit, s, cr, piece, rate, &p);
        all_baked &= on;
        any_baked |= on;
    }
    // *All* — bake every piece, or give them all back their computed voice.
    let ar = place(list.len());
    if ar.bottom() <= r.bottom() + 0.5 {
        let label = if all_baked {
            t("tympanum.bake.none")
        } else {
            t("tympanum.bake.all")
        };
        let resp = iu::button(
            ui,
            s,
            ar,
            ui.id().with(("tymp-bake-all", track.0)),
            &label,
            iu::Lead::None,
            all_baked,
            true,
        );
        let resp = iu::hint(resp, || {
            if all_baked {
                t("tympanum.bake.none_tip")
            } else {
                t("tympanum.bake.all_tip")
            }
        });
        if resp.clicked() {
            if all_baked {
                if let Some(cmd) = clear(app.project(), track) {
                    app.exec(cmd);
                }
            } else {
                // Every piece, each its own command: one undo step a piece, as a kit's own
                // edits are (`tympanum::cmd`), in the kit's order.
                for q in &list {
                    if let Some(cmd) = set_baked(app.project(), track, q.index, true) {
                        app.exec(cmd);
                    }
                }
            }
            app.resync_engine();
        }
    }
    let _ = any_baked;

    // *Pack* — the whole kit written out as a sample pack another program can load
    // (§4c.3 item 2, `tympanum_pack_job`). While it is writing, the chip is its own progress
    // and a *Stop*; once it is done, what it wrote (or why it did not) is under the hand.
    let pr = place(list.len() + 1);
    if pr.bottom() <= r.bottom() + 0.5 {
        if let Some(job) = app.inst.tympanum_pack.as_mut() {
            job.poll();
        }
        let job = app.inst.tympanum_pack.as_ref();
        let running = job.is_some_and(|j| j.running());
        let pct = job
            .filter(|j| j.running())
            .map(|j| {
                let (d, a) = j.progress();
                (100 * d / a.max(1)).min(99)
            })
            .unwrap_or(0);
        let label = if running {
            format!("{pct} %")
        } else {
            t("tympanum.bake.pack")
        };
        let resp = iu::button(
            ui,
            s,
            pr,
            ui.id().with(("tymp-bake-pack", track.0)),
            &label,
            iu::Lead::None,
            running,
            true,
        );
        let resp = iu::hint(resp, || match app.inst.tympanum_pack.as_ref() {
            Some(j) if j.running() => tf(
                "tympanum.bake.pack_working_tip",
                &[("dir", &j.dir.display().to_string())],
            ),
            Some(j) => match j.result.as_ref() {
                Some(Ok(w)) => tf(
                    "tympanum.bake.pack_done_tip",
                    &[
                        ("samples", &w.samples),
                        ("size", &size_text(w.bytes)),
                        ("dir", &j.dir.display().to_string()),
                        ("file", &w.kit_file),
                    ],
                ),
                Some(Err(e)) => tf("tympanum.bake.pack_failed_tip", &[("why", e)]),
                None => t("tympanum.bake.pack_tip"),
            },
            None => t("tympanum.bake.pack_tip"),
        });
        if resp.clicked() {
            if running {
                if let Some(j) = app.inst.tympanum_pack.as_ref() {
                    j.stop();
                }
            } else if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                // Into a folder of the kit's own inside the chosen one: a kit is a dozen
                // files and a folder a piece, and nobody picks Documents meaning to have
                // them strewn across it.
                let into = cantus_content::tympanum_pack::folder_for(&dir, kit);
                export_to(app, kit, &list, rate, into);
            }
        }
    }

    // The switch, on its own line and full width: Live · Ask · Keep.
    let labels = [
        Src::Key(When::Live.label_key()),
        Src::Key(When::Ask.label_key()),
        Src::Key(When::Keep.label_key()),
    ];
    let now = When::ALL
        .iter()
        .position(|x| *x == When::of(spec))
        .unwrap_or(0);
    let sr = Rect::from_min_size(
        pos2(x0, r.bottom() - s.s(SWITCH)),
        vec2(w, s.s(SWITCH - 2.0)),
    );
    let (wresp, chosen) = crate::kit::widgets::Segmented::new(now, &labels)
        .id(ui.id().with(("tymp-bake-when", track.0)))
        .name(&t("tympanum.bake.when"))
        .style(*s)
        .show_at(ui, sr);
    let _ = iu::hint(wresp, || t("tympanum.bake.when_tip"));
    if let Some(i) = chosen {
        if let Some(cmd) = set_when(app.project(), track, When::ALL[i.min(2)]) {
            app.exec(cmd);
            app.resync_engine();
        }
    }
}

/// **Write this kit out as a sample pack**, into `dir` (BACKLOG §4c.3 item 2): every piece
/// baked — through the engine's own `make`, so a drum already cached is read rather than
/// rendered again — and every take written as a DrumGizmo kit, in a worker with a bar.
///
/// This is the whole of what the chip does once the folder is chosen, and it is public so a
/// test can reach it: the native folder dialog is the one step a headless test cannot press,
/// and everything after it is here.
pub fn export_to(app: &mut CantusApp, kit: &str, list: &[Piece], rate: f32, dir: PathBuf) {
    let asked: Vec<crate::tympanum_pack_job::Asked> = list
        .iter()
        .map(|p| crate::tympanum_pack_job::Asked {
            name: p.label.clone(),
            key: p.key,
            table: p.table,
            piece: p.index,
            spec: bakes::spec_of(&p.pad),
        })
        .collect();
    app.inst.tympanum_pack = crate::tympanum_pack_job::Job::start(kit, dir, asked, rate);
}

/// One piece's chip: its name, lit when the piece is baked, with its own bar along the foot
/// while it is baking. The chip stays narrow on purpose — the kits list is 222 points wide —
/// so what it holds, what it is doing and what it gave up are in the row's status line and in
/// the chip's own words under the hand.
///
/// Returns whether the song has this piece baked.
#[allow(clippy::too_many_arguments)]
fn chip(
    app: &mut CantusApp,
    ui: &egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    kit: &str,
    s: &Style,
    r: Rect,
    piece: &Piece,
    rate: f32,
    p: &Pal,
) -> bool {
    let want = cantus_core::inst::tympanum::bake::is_baked(spec, piece.index);
    let key = bakes::Key::of(
        kit,
        piece.index,
        piece.table,
        &bakes::spec_of(&piece.pad),
        rate,
    );
    let exact = bakes::ready(&key);
    let working = bakes::progress(kit, piece.index);
    // Asked for, nothing baked at these settings, and an older bake kept instead: the sound
    // the owner is hearing is the one from before, and the chip has to say so.
    let stale = if want && exact.is_none() && working.is_none() {
        bakes::ready_stale(kit, piece.index)
    } else {
        None
    };
    let lit = want && (exact.is_some() || stale.is_some());
    let resp = ui.interact(
        r,
        ui.id().with(("tymp-bake-piece", track.0, piece.index)),
        egui::Sense::click(),
    );
    let hovered = resp.hovered();
    with_brush(ui.painter(), |b| {
        let fill = if lit {
            Fill::Solid(p.well_hi)
        } else if hovered {
            Fill::Solid(p.raised)
        } else {
            Fill::Solid(p.well)
        };
        b.rrect(b.snap_rect(r), s.s(4.0), fill);
        // The name, in the accent when it is baked, dimmed while it is being made.
        let ink = if lit {
            p.accent
        } else if stale.is_some() {
            p.auto
        } else if working.is_some() {
            p.ink3
        } else {
            p.ink2
        };
        let nr = Rect::from_min_size(
            pos2(r.left() + s.s(5.0), r.top()),
            vec2((r.width() - s.s(10.0)).max(s.s(8.0)), r.height() - s.s(3.0)),
        );
        words(
            b,
            s,
            &piece.label,
            nr,
            Align2::CENTER_CENTER,
            10.0,
            W::Medium,
            ink,
        );
        // A working piece draws its own bar along the chip's foot; a kept one a full bar in
        // the colour that means *this is not what your settings say*.
        let bar = Rect::from_min_size(
            pos2(r.left() + s.s(3.0), r.bottom() - s.s(3.5)),
            vec2((r.width() - s.s(6.0)).max(s.s(4.0)), s.s(2.0)),
        );
        if let Some((done, all)) = working {
            let f = (done as f32 / all.max(1) as f32).clamp(0.0, 1.0);
            b.rrect(b.snap_rect(bar), s.s(1.0), Fill::Solid(p.bar_track));
            let fill = Rect::from_min_size(bar.min, vec2(bar.width() * f, bar.height()));
            b.rrect(b.snap_rect(fill), s.s(1.0), Fill::Solid(p.accent));
        } else if stale.is_some() {
            b.rrect(b.snap_rect(bar), s.s(1.0), Fill::Solid(p.auto));
        }
    });
    let resp = iu::hint(resp, || match (&working, &stale, &exact) {
        (Some((done, all)), _, _) => tf(
            "tympanum.bake.piece_baking_tip",
            &[
                ("piece", &piece.label),
                ("pct", &(100 * done / (*all).max(1))),
            ],
        ),
        (None, Some(_), _) => tf("tympanum.bake.piece_stale_tip", &[("piece", &piece.label)]),
        (None, None, Some(b)) => tf(
            "tympanum.bake.piece_baked_tip",
            &[
                ("piece", &piece.label),
                ("size", &size_text(b.bytes() as u64)),
                ("layers", &b.velocities.len()),
                ("takes", &b.per_layer),
            ],
        ),
        _ => tf("tympanum.bake.piece_live_tip", &[("piece", &piece.label)]),
    });
    if resp.clicked() {
        // Working: the click stops it (the piece stays as the song asks, and is offered
        // again). Otherwise it is the toggle.
        if working.is_some() {
            bakes::stop(kit, piece.index);
        } else if let Some(cmd) = set_baked(app.project(), track, piece.index, !want) {
            app.exec(cmd);
            app.resync_engine();
        }
    }
    want
}
