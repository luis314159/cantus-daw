//! *Recover your work* (round 22, `recovery`): what a session that is gone left — its
//! autosave, the takes recorded since the last save — offered once at start, with
//! *Restore* and *Discard*. Drawn with the dialogs' kit pieces (`interop::form`), as the
//! demo picker's *unsaved* question is.

use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::Style;
use crate::recovery_restore::Item;
use egui::{Align2, Vec2};

/// "just now", "12 min ago", "3 h ago", "2 days ago".
pub fn when(at: u64, now: u64) -> String {
    let s = now.saturating_sub(at);
    if s < 60 {
        t("recovery.when.now")
    } else if s < 3_600 {
        tf("recovery.when.minutes", &[("n", &(s / 60))])
    } else if s < 86_400 {
        tf("recovery.when.hours", &[("n", &(s / 3_600))])
    } else {
        tf("recovery.when.days", &[("n", &(s / 86_400))])
    }
}

/// The lines that describe `item`, in order.
pub fn lines(item: &Item, now: u64) -> Vec<String> {
    let mut v = vec![if item.crashed {
        tf("recovery.crashed", &[("name", &item.name)])
    } else {
        tf("recovery.closed", &[("name", &item.name)])
    }];
    match (item.autosave.is_some(), item.autosaved_at) {
        (true, Some(at)) => v.push(tf("recovery.autosaved", &[("when", &when(at, now))])),
        (true, None) => {}
        (false, _) => v.push(t("recovery.no_autosave")),
    }
    let n = item.take_count();
    if n > 0 {
        v.push(tf("recovery.takes", &[("n", &n)]));
    }
    v.push(match &item.project_path {
        Some(p) => tf("recovery.file", &[("path", &p.display())]),
        None => t("recovery.unsaved_project"),
    });
    v
}

/// Draw the offer while there is one.
pub fn frame(app: &mut CantusApp, ctx: &egui::Context) {
    let Some(item) = app.recovery.as_ref().and_then(|o| o.items.first()) else {
        return;
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let text = lines(item, now);
    let (mut restore, mut discard) = (false, false);
    crate::kit::dialog::window(t("recovery.title")) // r39:el-controls
        .id(egui::Id::new("cantus-recovery"))
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            // r51:panels — board 11's pattern: what happened in one sentence, what is left
            // as tiles, the rest folded, Discard at the left and Restore at the right.
            use crate::kit::dialog_parts::{self as dp, Tile};
            let s = Style::current();
            ui.set_width(s.s(480.0));
            ui.spacing_mut().item_spacing.y = s.s(10.0);
            // r39:el-controls — the kit's title row; closing it keeps the work for later.
            let _ = crate::kit::dialog::heading(ui, &t("recovery.title"));
            dp::lead(ui, &text[0]);
            let mut tiles = Vec::new();
            match (item.autosave.is_some(), item.autosaved_at) {
                (true, Some(at)) => tiles.push(Tile {
                    value: when(at, now),
                    unit: String::new(),
                    what: t("panels51.dialog.recovery.autosaved"),
                }),
                (true, None) => {}
                (false, _) => tiles.push(Tile {
                    value: "—".into(),
                    unit: String::new(),
                    what: t("panels51.dialog.recovery.no_autosave"),
                }),
            }
            tiles.push(Tile {
                value: item.take_count().to_string(),
                unit: t("panels51.dialog.recovery.takes"),
                what: t("panels51.dialog.recovery.takes_what"),
            });
            dp::tiles(ui, &tiles);
            dp::details(
                ui,
                egui::Id::new("cantus-recovery-details"),
                &t("panels51.dialog.recovery.details"),
                |ui| {
                    for line in text.iter().skip(1) {
                        dp::para(ui, line, s.t.text_dim);
                    }
                    dp::para(ui, &t("recovery.discard_note"), s.t.text_dim);
                },
            );
            let p = dp::footer_with(
                ui,
                Some(&t("recovery.discard")),
                None,
                Some(&t("recovery.restore")),
                true,
            );
            restore = p.primary;
            discard = p.secondary;
        });
    if restore {
        app.restore_recovery(0);
    } else if discard {
        app.discard_recovery();
    }
}
