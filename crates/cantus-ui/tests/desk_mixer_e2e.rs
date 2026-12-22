//! Round 48, `desk` (ADR 0184), through `CantusApp::assemble`: each of the desk's rows in
//! Settings ▸ Appearance reaches the mixer (the tile clicked as a user clicks it, the mixer
//! drawn another way), every state of a strip still shows on it, and the empty strips fold
//! into one column that unfolds at a click.

mod paths_rig;

use cantus_core::{Command, EffectKind, StripId};
use cantus_ui::i18n::t;
use cantus_ui::kit::fader::FaderCap;
use cantus_ui::kit::knob_slate::KnobFinish;
use cantus_ui::views::mixer::layout::WidthMode;
use cantus_ui::views::mixer::{self, control_rect, Control};
use cantus_ui::views::owner_look_desk::EmptyStrips;
use cantus_ui::views::owner_look_more::StripHead;
use cantus_ui::views::workspace::Pane;
use cantus_ui::views::workspace_settings::{self, SettingsPage};
use egui::{pos2, Rect};
use paths_rig::*;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The looks are the process's: one test at a time.
fn serial() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Settings ▸ Appearance, the row `label`'s tile named `name` clicked; Settings closed.
fn choose(r: &mut Rig, label: &str, name: &str) {
    workspace_settings::open(&mut r.app, SettingsPage::Appearance);
    r.idle(3);
    let label = t(label);
    let want = format!("{label} — {name}");
    let mut tile = None;
    for _ in 0..160 {
        let window = r
            .ctx
            .memory(|m| m.area_rect(egui::Id::new("cantus-settings")))
            .expect("Settings is open");
        let at = r
            .texts
            .iter()
            .rev()
            .find(|x| x.text.trim() == label && x.seen == x.rect && window.contains_rect(x.rect))
            .map(|x| x.rect);
        if let Some(at) = at {
            // The row's tiles, beside the label or under it (a narrow page).
            let row = Rect::from_min_max(pos2(window.left(), at.top() - 6.0), window.max);
            for w in r.widgets_in(row) {
                if window.contains(w.center())
                    && r.hint_at(w.center()).as_deref() == Some(want.as_str())
                {
                    tile = Some(w);
                    break;
                }
            }
        }
        if tile.is_some() {
            break;
        }
        r.wheel(window.center() + egui::vec2(120.0, 0.0), -3.0, NONE);
    }
    let tile = tile.unwrap_or_else(|| panic!("«{want}» is on Settings ▸ Appearance"));
    r.click(tile.center());
    r.key(egui::Key::Escape, NONE);
    r.idle(3);
    assert!(!r.app.show_settings, "Settings closed");
}

fn mixer(r: &mut Rig) {
    r.app.workspace.reveal(Pane::Mixer);
    r.idle(3);
}

/// The pixels of `strip`'s column, its head to its foot.
fn column(r: &mut Rig, strip: StripId) -> Vec<[u8; 4]> {
    r.pointer = pos2(4.0, 4.0);
    r.idle(4);
    let head = control_rect(&r.ctx, Some(strip), Control::Head).expect("the strip shows");
    let foot = r.app.mixer.rows_seen().bottom();
    let c = r.canvas();
    let ppp = r.ctx.pixels_per_point();
    let mut px = Vec::new();
    let mut y = head.top();
    while y < foot - 1.0 {
        let mut x = head.left();
        while x < head.right() {
            px.push(c.pixel((x * ppp) as usize, (y * ppp) as usize));
            x += 1.0;
        }
        y += 1.0;
    }
    px
}

fn differ(a: &[[u8; 4]], b: &[[u8; 4]]) -> usize {
    a.iter().zip(b).filter(|(x, y)| x != y).count() + a.len().abs_diff(b.len())
}

fn rig(dir: &std::path::Path) -> Rig {
    let mut r = Rig::in_dir(dir, Some(cantus_ui::welcome_project()));
    r.idle(4);
    mixer::set_width_mode(&mut r.app, WidthMode::Wide);
    mixer(&mut r);
    // The whole height: every row of a strip shows.
    r.app.workspace.toggle_fold(Pane::Arrangement);
    r.idle(3);
    r
}

#[test]
fn every_row_of_the_desk_in_appearance_reaches_the_mixer() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let s = r.app.project().tracks[0].strip.expect("a strip");
    // The owner's defaults (ADR 0184).
    let look = &r.app.settings.look;
    assert_eq!(look.more.strip_head, StripHead::Bright);
    assert_eq!(look.desk.empty_strips, EmptyStrips::Show);
    assert_eq!(look.knobs(true).finish, KnobFinish::Calm);
    assert_eq!(r.app.appearance.fader, FaderCap::StudioLine);
    let mut was = column(&mut r, s);
    let finish = t("owner_look.knob.glow");
    for (label, name) in [
        ("desk.track", t("desk.track.strong")),
        ("desk.track", t("desk.track.band")),
        ("looks.head", t("looks.head.equal")),
        ("look.fader", t("kit.fader.studio")),
        ("owner_look.knob", finish),
    ] {
        choose(&mut r, label, &name);
        mixer(&mut r);
        let now = column(&mut r, s);
        let n = differ(&was, &now);
        assert!(n > 60, "{label} ▸ {name}: {n} pixels of the strip differ");
        was = now;
    }
    // Back to the defaults by their tiles: the strip as it was drawn.
    choose(&mut r, "desk.track", &t("desk.track.soft"));
    choose(&mut r, "looks.head", &t("desk.head.bright"));
    choose(&mut r, "look.fader", &t("desk.fader.line"));
    choose(&mut r, "owner_look.knob", &t("desk.knob.calm"));
    let look = &r.app.settings.look;
    assert_eq!(look.more.strip_head, StripHead::Bright);
    assert_eq!(r.app.appearance.fader, FaderCap::StudioLine);
}

#[test]
fn no_state_of_a_strip_was_lost() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let (track, s) = {
        let t = &r.app.project().tracks[0];
        (t.id, t.strip.expect("a strip"))
    };
    let other = r
        .app
        .project()
        .strips
        .iter()
        .map(|x| x.id)
        .find(|x| *x != s)
        .expect("another strip");
    r.app.select_strip(other);
    let rest = column(&mut r, s);
    assert_eq!(
        differ(&rest, &column(&mut r, s)),
        0,
        "still while nothing moves"
    );
    let mut seen: Vec<(&str, Vec<[u8; 4]>)> = vec![("rest", rest.clone())];
    let mut say = |r: &mut Rig, what: &'static str, least: usize| {
        let now = column(r, s);
        let n = differ(&rest, &now);
        assert!(
            n >= least,
            "{what}: {n} pixels of the strip differ from rest"
        );
        for (w, px) in &seen {
            assert!(differ(px, &now) > 0, "{what} looks as {w}");
        }
        seen.push((what, now));
    };
    let set = |r: &mut Rig, c: Command| r.app.exec(c);
    set(&mut r, Command::SetStripMute { id: s, muted: true });
    say(&mut r, "muted", 60);
    set(
        &mut r,
        Command::SetStripMute {
            id: s,
            muted: false,
        },
    );
    set(
        &mut r,
        Command::SetStripSolo {
            id: s,
            soloed: true,
        },
    );
    say(&mut r, "soloed", 60);
    set(
        &mut r,
        Command::SetStripSolo {
            id: s,
            soloed: false,
        },
    );
    set(
        &mut r,
        Command::SetTrackArmed {
            id: track,
            armed: true,
        },
    );
    say(&mut r, "armed", 12);
    set(
        &mut r,
        Command::SetTrackArmed {
            id: track,
            armed: false,
        },
    );
    set(
        &mut r,
        Command::SetStripPhaseInvert {
            id: s,
            invert: true,
        },
    );
    say(&mut r, "polarity", 60);
    set(
        &mut r,
        Command::SetStripPhaseInvert {
            id: s,
            invert: false,
        },
    );
    set(&mut r, Command::SetStripPan { id: s, pan: 0.6 });
    say(&mut r, "panned", 10);
    set(&mut r, Command::SetStripPan { id: s, pan: 0.0 });
    set(
        &mut r,
        Command::SetStripOutput {
            id: s,
            output: Some(other),
        },
    );
    say(&mut r, "routed to the chosen one", 60);
    set(
        &mut r,
        Command::SetStripOutput {
            id: s,
            output: None,
        },
    );
    r.app.add_effect(s, EffectKind::Compressor);
    r.app.select_strip(other);
    say(&mut r, "an insert", 12);
    let fx = r
        .app
        .project()
        .strip(s)
        .expect("it")
        .effects
        .last()
        .map(|e| e.id);
    set(
        &mut r,
        Command::SetEffectBypass {
            strip: s,
            effect: fx.expect("the insert"),
            bypass: true,
        },
    );
    say(&mut r, "a bypassed insert", 12);
    r.app.automate(cantus_core::AutoTarget::StripPan(s));
    r.app.select_strip(other);
    say(&mut r, "automated", 12);
    r.app.select_strip(s);
    say(&mut r, "chosen", 400);
}

#[test]
fn the_empty_strips_fold_into_one_column_and_unfold_at_a_click() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    // The last strip nothing uses.
    let last = {
        let p = r.app.project();
        p.strips
            .iter()
            .rev()
            .find(|x| {
                x.name.is_empty()
                    && x.effects.is_empty()
                    && x.dock == cantus_core::Dock::Middle
                    && p.tracks_on_strip(x.id).next().is_none()
            })
            .expect("an unused strip")
            .id
    };
    assert!(
        control_rect(&r.ctx, Some(last), Control::Head).is_some(),
        "shown by default"
    );
    choose(&mut r, "desk.empty", &t("desk.empty.fold"));
    assert_eq!(
        r.app.settings.look.desk.empty_strips,
        EmptyStrips::Fold,
        "chosen"
    );
    mixer(&mut r);
    r.idle(3);
    let more = t("desk.fold.more");
    let key = r.must(&more);
    let head = control_rect(&r.ctx, Some(last), Control::Head);
    assert!(
        head.is_none_or(|h| !r.app.mixer.rows_seen().contains_rect(h)),
        "the last strip is folded"
    );
    r.click(key.center());
    r.idle(3);
    assert!(r.text(&more).is_none(), "unfolded");
    assert!(control_rect(&r.ctx, Some(last), Control::Head).is_some());
}

/// r51:desk — docked under the arrangement, the desk folds its empty strips into «+N» until
/// the user chooses (board «Calma que se lee», 1b); with the mixer on its own they show, as
/// round 48 approved; *Show* chosen in Settings shows them docked too.
#[test]
fn docked_the_empty_strips_fold_until_the_user_chooses() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let last = {
        let p = r.app.project();
        p.strips
            .iter()
            .rev()
            .find(|x| {
                x.name.is_empty()
                    && x.effects.is_empty()
                    && x.dock == cantus_core::Dock::Middle
                    && p.tracks_on_strip(x.id).next().is_none()
            })
            .expect("an unused strip")
            .id
    };
    let shown = |r: &mut Rig| {
        control_rect(&r.ctx, Some(last), Control::Head)
            .is_some_and(|h| r.app.mixer.rows_seen().contains_rect(h))
    };
    assert!(shown(&mut r), "the mixer on its own: shown");
    assert_eq!(r.app.settings.look.desk.empty_docked, None);
    // Docked under the arrangement: folded, the fold's key in its place.
    r.app.workspace.toggle_fold(Pane::Arrangement);
    r.idle(4);
    assert!(cantus_ui::views::mixer::docked(&r.app), "docked");
    let more = t("desk.fold.more");
    assert!(r.text(&more).is_some(), "the fold's key");
    assert!(!shown(&mut r), "docked: folded");
    // *Show* chosen: shown docked too, and the choice is kept for both.
    choose(&mut r, "desk.empty", &t("desk.empty.show"));
    mixer(&mut r);
    r.idle(3);
    assert_eq!(
        r.app.settings.look.desk.empty_docked,
        Some(EmptyStrips::Show)
    );
    assert!(cantus_ui::views::mixer::docked(&r.app), "still docked");
    assert!(r.text(&more).is_none(), "no fold");
}

/// r51:window (ADR 0198, board 1b) — a new song's right dock (its last places, kept for
/// returns) is empty strips too: docked under the arrangement they fold with the rest into
/// the one «+N» column, not left pinned at the desk's far edge past a gap; the mixer on its
/// own still shows them.
#[test]
fn docked_the_right_dock_s_empty_places_fold_with_the_rest() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let right: Vec<StripId> = {
        let p = r.app.project();
        p.strips
            .iter()
            .filter(|x| x.dock == cantus_core::Dock::Right)
            .map(|x| x.id)
            .collect()
    };
    assert!(right.len() >= 2, "the welcome song keeps a right dock");
    let drawn = |r: &Rig| {
        right
            .iter()
            .filter(|&&id| {
                control_rect(&r.ctx, Some(id), Control::Head)
                    .is_some_and(|h| r.app.mixer.rows_seen().intersects(h))
            })
            .count()
    };
    assert_eq!(drawn(&r), right.len(), "the mixer on its own: shown");
    r.app.workspace.toggle_fold(Pane::Arrangement);
    r.idle(4);
    assert!(cantus_ui::views::mixer::docked(&r.app), "docked");
    assert!(r.text(&t("desk.fold.more")).is_some(), "the fold's key");
    assert_eq!(
        drawn(&r),
        0,
        "docked: the right dock's empty places are folded"
    );
}

/// r51:desk — the strip's meter is left and right apart (`Meters::strip_lr`): the song's first
/// track panned hard left, playing through the real engine, lights its strip's left bar and
/// leaves the right bar dark, in Wide and in Compact.
#[test]
fn a_hard_left_signal_lights_only_the_left_bar() {
    let _one = serial();
    let mut p = cantus_ui::demos::startup_project();
    let lead = p.tracks[0].strip.expect("the first track has a strip");
    p.strips
        .iter_mut()
        .find(|s| s.id == lead)
        .expect("its strip")
        .pan = -1.0;
    let (mut r, mut proc) = Rig::with_engine(p);
    r.app.workspace.toggle_fold(Pane::Arrangement);
    mixer(&mut r);
    let mut audio = vec![0f32; 800 * 2];
    if !r.app.engine.is_playing() {
        r.app.toggle_play();
    }
    let well = cantus_ui::kit::Style::current().t.meter_well;
    for mode in [WidthMode::Wide, WidthMode::Compact] {
        mixer::set_width_mode(&mut r.app, mode);
        // The desk laid out again in its new width before its meter is read.
        for _ in 0..4 {
            proc.process(&mut audio, 2);
            r.idle(1);
        }
        let (mut left, mut right) = (0usize, 0usize);
        for _ in 0..90 {
            proc.process(&mut audio, 2);
            r.idle(1);
            let m = control_rect(&r.ctx, Some(lead), Control::Meter).expect("the meter");
            let c = r.canvas();
            let ppp = r.ctx.pixels_per_point();
            // The two bars either side of the meter's middle, a point apart.
            let (bw, gap) = if mode == WidthMode::Wide {
                (5.5, 1.0)
            } else {
                (4.5, 1.0)
            };
            let lit = |x: f32| {
                let mut n = 0;
                let mut y = m.top() + 10.0;
                while y < m.bottom() - 4.0 {
                    let px = c.pixel((x * ppp) as usize, (y * ppp) as usize);
                    let d = (0..3)
                        .map(|k| (px[k] as i32 - [well.r(), well.g(), well.b()][k] as i32).abs())
                        .max()
                        .unwrap_or(0);
                    if d > 40 {
                        n += 1;
                    }
                    y += 1.0;
                }
                n
            };
            let cx = m.center().x;
            left = left.max(lit(cx - (gap + bw) * 0.5));
            right = right.max(lit(cx + (gap + bw) * 0.5));
        }
        assert!(left > 10, "{mode:?}: the left bar lit ({left} points)");
        assert_eq!(right, 0, "{mode:?}: the right bar dark");
    }
}
