//! r46:drum-song — the song blocks' view (ADR 0179; the owner's mock-up, option A, in
//! `docs/round46/drum-song/`): a lane under a drum track that has a part, one block over
//! every section (its groove, *Vary*, its fills, an amber dot when a clip under it was
//! edited by hand); a click opens the block's settings; the track's menu makes the part
//! from the sections; a clip's menu puts a clip edited by hand back in its block or takes
//! it out. Every change is one undo step (`drumsong::lay_command`).

use super::arrangement::{TimelineGeometry, TrackRow};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::{mix, shade};
use crate::kit::text::{self, Elide, Policy, Role, Text};
use crate::kit::{Brush, Fill, Style, Tok};
use cantus_core::drumgroove_lib::GrooveLib;
use cantus_core::drumsong::{self as ds, DrumPart, SongBlock};
use cantus_core::{ClipId, Project, Track, TrackId};
use egui::{pos2, Align2, Rect};

/// The lane's height, a share of the arrangement's row (at least 34 points).
pub const HEIGHT: f32 = 0.62;

/// The lane's height for a track: some when it has a part with blocks.
pub fn height(project: &Project, t: &Track, base: f32) -> f32 {
    if ds::part_of(project, t.id).is_some_and(|p| !p.blocks.is_empty()) {
        (base * HEIGHT).round().max(34.0)
    } else {
        0.0
    }
}

/// Where a row's lane is, across `lanes`.
pub fn lane_rect(row: &TrackRow, lanes: Rect) -> Option<Rect> {
    (row.blocks > 0.0).then(|| {
        let top = row.top + row.height + row.takes + row.auto + row.pitch;
        Rect::from_min_max(
            pos2(lanes.left(), top),
            pos2(lanes.right(), top + row.blocks),
        )
    })
}

/// The library a block's groove is chosen from: Cantus's grooves and the user's saved ones
/// (r46 integration: the app's cached copy, reloaded after a save, rename or delete).
pub fn library(app: &mut CantusApp) -> std::sync::Arc<GrooveLib> {
    app.groove_lib()
}

/// One block as drawn: its section's span on screen.
pub struct Shown {
    pub track: TrackId,
    pub name: String,
    pub rect: Rect,
    pub edited: bool,
}

/// Every block in view, one per section (a block plays under each section of its name).
pub fn layout(app: &CantusApp, geo: &TimelineGeometry, lanes: Rect) -> Vec<Shown> {
    let p = app.project();
    let mut out = Vec::new();
    for (i, row) in geo.rows.iter().enumerate() {
        let Some(track) = p.tracks.get(i) else {
            continue;
        };
        let Some(lane) = lane_rect(row, lanes).filter(|r| r.intersects(lanes)) else {
            continue;
        };
        let Some(part) = ds::part_of(p, track.id) else {
            continue;
        };
        for s in &p.sections {
            let Some(block) = part.block(&s.name) else {
                continue;
            };
            let x0 = geo.x(super::ticks_to_beats(s.start));
            let x1 = geo.x(super::ticks_to_beats(s.end()));
            if x1 < lanes.left() || x0 > lanes.right() {
                continue;
            }
            // A clip of this section edited by hand, or deleted (a hole).
            let edited = part.laid.iter().any(|l| {
                l.section == s.id
                    && l.block == ds::key(&block.name)
                    && track.clip(l.clip).is_none_or(|c| part.edited(p, c))
            });
            out.push(Shown {
                track: track.id,
                name: block.name.clone(),
                rect: Rect::from_min_max(pos2(x0, lane.top()), pos2(x1, lane.bottom())),
                edited,
            });
        }
    }
    out
}

/// A block's second line: «Variar +1 · Relleno cada 8 · Crash».
pub fn words(b: &SongBlock) -> String {
    let v = if b.vary > 0 {
        format!("+{}", b.vary)
    } else {
        b.vary.to_string()
    };
    let mut w = vec![tf("drum_song.vary_word", &[("n", &v)])];
    w.push(if b.fill.every > 0 && !b.fills.is_empty() {
        tf("drum_song.fill_word", &[("n", &b.fill.every)])
    } else {
        t("drum_song.no_fill")
    });
    if b.fill.crash && b.fill.every > 0 {
        w.push(t("drum_song.crash"));
    }
    w.join(" · ")
}

/// The lanes: their ground, each block over its section.
pub fn paint(b: &mut Brush, app: &CantusApp, geo: &TimelineGeometry, lanes: Rect, s: &Style) {
    let t = &s.t;
    for row in geo.rows.iter() {
        let Some(r) = lane_rect(row, lanes).filter(|r| r.intersects(lanes)) else {
            continue;
        };
        b.register(
            r,
            "drum_blocks",
            &[Tok::Panel, Tok::Grid, Tok::Selection],
            &[],
        );
        b.rect(b.snap_rect(r), Fill::Solid(shade(t.row_black, -0.03)));
        b.hline(
            r.left(),
            r.right(),
            r.top() + 0.5 * b.px(),
            b.px(),
            t.grid_strong,
        );
    }
    let open = open_block(b.ctx(), app);
    for blk in layout(app, geo, lanes) {
        let Some(track) = app.project().track(blk.track) else {
            continue;
        };
        let Some(block) = ds::part_of(app.project(), blk.track).and_then(|p| p.block(&blk.name))
        else {
            continue;
        };
        let colour = crate::theme::track_color(track.color);
        let r = blk.rect.shrink2(egui::vec2(1.5 * s.k, 3.0 * s.k));
        let selected = open
            .as_ref()
            .is_some_and(|(tr, n)| *tr == blk.track && ds::key(n) == ds::key(&blk.name));
        let fill = mix(t.panel, colour, 0.22);
        b.rrect(
            r,
            s.r(4.0),
            Fill::Solid(if selected {
                t.selection
            } else {
                mix(colour, t.panel, 0.35)
            }),
        );
        b.rrect(
            r.shrink(if selected { 1.6 * s.k } else { b.px() }),
            s.r(3.5),
            Fill::Solid(fill),
        );
        let ink = t.text;
        let inner = r.shrink2(egui::vec2(8.0 * s.k, 2.0 * s.k));
        if inner.width() > 12.0 * s.k {
            let top = Rect::from_min_max(inner.min, pos2(inner.right(), inner.center().y));
            let bottom = Rect::from_min_max(pos2(inner.left(), inner.center().y), inner.max);
            let shown = crate::grooves::display_name(&block.groove); // r46 integration
            let name = Text::new(&shown, Role::Label, ink)
                .caps(false)
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::End));
            let _ = text::paint(b, top, &name, s.tk());
            let w = words(block);
            let sub = Text::new(&w, Role::Micro, t.text_dim)
                .caps(false)
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::End));
            let _ = text::paint(b, bottom, &sub, s.tk());
        }
        if blk.edited {
            let c = pos2(r.right() - 8.0 * s.k, r.top() + 8.0 * s.k);
            b.dot(c, 3.2 * s.k, edited_ink(s));
        }
    }
}

/// The amber that says «edited by hand».
pub fn edited_ink(s: &Style) -> egui::Color32 {
    s.t.highlight
}

/// The lane's header: «Partes de batería» and the style's name.
pub fn paint_header(
    b: &mut Brush,
    app: &CantusApp,
    track: &Track,
    row: &TrackRow,
    headers: Rect,
    tint: egui::Color32,
    s: &Style,
) {
    let Some(r) = lane_rect(row, headers) else {
        return;
    };
    b.register(r, "drum_blocks_header", &[Tok::Panel, Tok::TextDim], &[]);
    b.rect(b.snap_rect(r), Fill::Solid(shade(s.t.panel, -0.03)));
    b.rect(
        Rect::from_min_max(r.min, pos2(r.left() + 3.0 * s.k, r.bottom())),
        Fill::Solid(tint),
    );
    let inner = r.shrink2(egui::vec2(10.0 * s.k, 3.0 * s.k));
    let top = Rect::from_min_max(inner.min, pos2(inner.right(), inner.center().y));
    let bottom = Rect::from_min_max(pos2(inner.left(), inner.center().y), inner.max);
    let tx = Text::key("drum_song.lane", Role::Label, s.t.text)
        .caps(false)
        .align(Align2::LEFT_CENTER)
        .policy(Policy::Elide(Elide::End));
    let _ = text::paint(b, top, &tx, s.tk());
    if let Some(part) = ds::part_of(app.project(), track.id) {
        let n = part.blocks.len();
        let w = tf("drum_song.lane_sub", &[("n", &n)]);
        let sub = Text::new(&w, Role::Micro, s.t.text_dim)
            .caps(false)
            .align(Align2::LEFT_CENTER)
            .policy(Policy::Elide(Elide::End));
        let _ = text::paint(b, bottom, &sub, s.tk());
    }
}

fn open_id() -> egui::Id {
    egui::Id::new("drum-blocks-open")
}

/// The block whose settings are open, if any: its track and name — only in the project
/// they were opened in (the app's epoch: a song opened since closes them, the review's C4)
/// and while that track still has a part with that block.
pub fn open_block(ctx: &egui::Context, app: &CantusApp) -> Option<(TrackId, String)> {
    let (track, name, epoch) = ctx.data(|d| d.get_temp::<(TrackId, String, u64)>(open_id()))?;
    (epoch == app.epoch
        && ds::part_of(app.project(), track).is_some_and(|p| p.block(&name).is_some()))
    .then_some((track, name))
}

/// Open the settings of `track`'s block `name` (`None` closes them).
pub fn set_open_block(ctx: &egui::Context, app: &CantusApp, which: Option<(TrackId, String)>) {
    ctx.data_mut(|d| match which {
        Some((t, n)) => {
            d.insert_temp(open_id(), (t, n, app.epoch));
        }
        None => {
            d.remove::<(TrackId, String, u64)>(open_id());
            d.remove::<Rect>(egui::Id::new("drum-blocks-anchor"));
        }
    });
}

/// Whether `clip` of `track` is a block's clip edited by hand.
pub fn edited(project: &Project, track: TrackId, clip: ClipId) -> bool {
    let (Some(part), Some(c)) = (
        ds::part_of(project, track),
        project.track(track).and_then(|t| t.clip(clip)),
    ) else {
        return false;
    };
    part.edited(project, c)
}

/// The room «a mano» takes at a clip's title's right, when `clip` is a block's clip edited
/// by hand (0 otherwise): the arrangement keeps it free, so the name ends before it.
pub fn mark_room(b: &Brush, project: &Project, track: TrackId, clip: ClipId, s: &Style) -> f32 {
    if !edited(project, track, clip) {
        return 0.0;
    }
    let tx = Text::key("drum_song.by_hand", Role::Label, edited_ink(s)).caps(false);
    text::measure(b.ctx(), &tx, s.tk()).x + 8.0 * s.k
}

/// «a mano» in the room [`mark_room`] kept, in the amber of an edit by hand.
pub fn clip_mark(b: &mut Brush, room: Rect, s: &Style) {
    let tx = Text::key("drum_song.by_hand", Role::Label, edited_ink(s))
        .caps(false)
        .align(Align2::RIGHT_CENTER);
    let _ = text::paint(b, room, &tx, s.tk());
}

// ---- actions (each one undo step) ------------------------------------------------------

/// What laid clips are called: the grooves' names in the interface's language, as the
/// Grooves panel names its clips (the review's C5).
pub fn naming() -> ds::Naming {
    ds::Naming {
        groove: crate::grooves::clip_name,
        crash: t("drum_song.crash"),
    }
}

/// Lay `part` (all its blocks, or the block `only`; `force` laid again even if edited by
/// hand). Says why when it cannot, and what it could not lay (never a silent failure, never
/// an empty undo step).
pub fn lay(app: &mut CantusApp, part: &DrumPart, only: Option<&str>, force: &[ClipId]) -> bool {
    let (cmd, next, plan) = ds::lay_command(app.project(), part, only, force, &naming());
    if let Some(why) = plan.refused {
        app.set_status(t(why));
        return false;
    }
    let Some(cmd) = cmd else {
        app.set_status(t("drum_song.nothing_to_lay"));
        return false;
    };
    app.bus.reserve_ids(next);
    if !app.exec(cmd) {
        app.set_status(t("drum_song.refused.other"));
        return false;
    }
    if !plan.held.is_empty() {
        app.set_status(tf("drum_song.held", &[("n", &plan.held.len())]));
    } else if !plan.missing.is_empty() {
        let roles: Vec<String> = plan.missing.iter().map(|r| t(&r.label_key())).collect();
        app.set_status(tf("drum_song.missing", &[("roles", &roles.join(", "))]));
    }
    true
}

/// *Drum part from sections*: a block for every section name (the ones the part has kept,
/// new ones for new names), laid over the song.
pub fn make_part(app: &mut CantusApp, track: TrackId) -> bool {
    if app.project().sections.is_empty() {
        app.set_status(t("drum_song.no_sections"));
        return false;
    }
    let lib = library(app);
    let fresh = ds::from_sections(app.project(), track, &lib, ds::DEFAULT_STYLE);
    let part = match ds::part_of(app.project(), track) {
        Some(old) => {
            let mut p = old.clone();
            for b in fresh.blocks {
                if p.block(&b.name).is_none() {
                    p.blocks.push(b);
                }
            }
            p
        }
        None => fresh,
    };
    lay(app, &part, None, &[])
}

/// Change the block `name` of `track`'s part and lay it again (one undo step).
pub fn set_block(
    app: &mut CantusApp,
    track: TrackId,
    name: &str,
    edit: impl FnOnce(&mut SongBlock),
) -> bool {
    let Some(mut part) = ds::part_of(app.project(), track).cloned() else {
        return false;
    };
    let meter = app.project().time_signature;
    let lib = library(app);
    let Some(b) = part
        .blocks
        .iter_mut()
        .find(|b| ds::key(&b.name) == ds::key(name))
    else {
        return false;
    };
    let before = b.fill;
    edit(b);
    b.vary = b.vary.clamp(-ds::VARY_MAX, ds::VARY_MAX);
    if b.fill.every == 0 {
        b.fills.clear();
    } else if b.fill != before || b.fills.is_empty() {
        b.fills = ds::fills_for(&lib, &b.groove.meta.style.clone(), meter, b.fill.length);
    }
    let only = b.name.clone();
    lay(app, &part, Some(&only), &[])
}

/// *Back to the block's groove*: a clip edited by hand laid again from the block of the
/// section it lies in now (never another block's whole part, the review's C8).
pub fn back_to_block(app: &mut CantusApp, track: TrackId, clip: ClipId) -> bool {
    let Some(part) = ds::part_of(app.project(), track).cloned() else {
        return false;
    };
    let Some(l) = part.laid_of(clip).cloned() else {
        return false;
    };
    let home = app
        .project()
        .section(l.section)
        .map(|s| s.name.clone())
        .filter(|n| part.block(n).is_some());
    let Some(home) = home else {
        app.set_status(t("drum_song.no_block_here"));
        return false;
    };
    lay(app, &part, Some(&home), &[clip])
}

/// *Back to the block's groove* for a whole block: every clip of its sections edited by
/// hand, and every one the user deleted, laid again (one undo step).
pub fn block_back(app: &mut CantusApp, track: TrackId, name: &str) -> bool {
    let Some(part) = ds::part_of(app.project(), track).cloned() else {
        return false;
    };
    let force = ds::block_edits(app.project(), &part, name);
    lay(app, &part, Some(name), &force)
}

/// *Take out of the block*: the clip stays as it is and the block forgets it.
pub fn take_out(app: &mut CantusApp, track: TrackId, clip: ClipId) -> bool {
    let Some(mut part) = ds::part_of(app.project(), track).cloned() else {
        return false;
    };
    part.laid.retain(|l| l.clip != clip);
    app.exec(cantus_core::Command::SetDrumPart {
        track,
        part: Some(Box::new(part)),
    })
}

/// *Remove the drum part*: the blocks go, and so do the clips they laid that nobody edited
/// (one undo step); clips edited by hand stay, as the user's own (the review's finding 1).
pub fn remove_part(app: &mut CantusApp, track: TrackId) -> bool {
    match ds::remove_command(app.project(), track) {
        Some(cmd) => app.exec(cmd),
        None => false,
    }
}

/// A section renamed, its drum blocks carried with it (one undo step; the review's C8).
pub fn rename_section(app: &mut CantusApp, id: cantus_core::SectionId, name: &str) -> bool {
    match ds::rename_section(app.project(), id, name) {
        Some(cmd) => app.exec(cmd),
        None => false,
    }
}

#[path = "drum_blocks_ui.rs"]
mod ui_of;
pub use ui_of::{clip_menu, input, list_room, track_menu};
