//! r51:w-editors — the inspector's channel card (the owner's board «Ficha del canal»,
//! approved 2026-12-21): what the strip is doing, said at the top — its band and name (the
//! title row, `Inspector::title`), then on a card tinted 10 % with its colour a meter with
//! its 0 dB mark, the level in a well, the pan on the calm knob, M and S. A click on «Level»
//! opens the Level section (width, VCAs, the safe switches) under it.
//!
//! The rest of the sheet keeps its sections; the folded ones become tiles two to a row
//! (`Sheet::flow`). Settings ▸ Appearance ▸ *Inspector: Card · Rows* keeps round 39's sheet
//! (the owner's standing rule: a new look is a setting).

use super::sections::LevelMeter;
use super::sheet::{self, Range, Sheet, GAIN};
use super::Act;
use crate::app::CantusApp;
use crate::kit::hint::{self, Caps};
use crate::kit::knob::{KnobLook, KnobSize};
use crate::kit::{cache, knob_calm, Fill, State, Tok};
use crate::views::mixer::look::{self, Pal, W};
use cantus_core::{Command, MergeKey, MixerStrip};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense};

/// How the inspector shows a channel (Settings ▸ Appearance ▸ *Inspector*).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Layout {
    /// The card at the top, the folded sections as tiles (the board, the default).
    #[default]
    Card,
    /// Round 39's sheet: the title row, every folded section a row.
    Rows,
}

/// Whether the card look is in force.
pub fn on(app: &CantusApp) -> bool {
    app.settings.look.inspector_layout == Layout::Card
}

/// Where the card's pan knob was drawn last frame (the context's temporary memory, by
/// `egui::Id::new(PAN_KNOB)`).
pub const PAN_KNOB: &str = "inspector-card-pan-knob";

/// The card's height under the band, at 100 %.
pub const CARD_H: f32 = 70.0;
/// The band's height (the title row in this look), at 100 %.
pub const BAND_H: f32 = 26.0;
/// The card's inset from the panel's edges.
pub const INSET: f32 = 10.0;

/// The card's ground: the panel 10 % toward the strip's colour (the desk's *Track colour*,
/// ADR 0184).
pub(crate) fn ground(p: &Pal, hue: Color32) -> Color32 {
    crate::kit::color::mix(p.surface, hue, 0.12)
}

/// The band's fill and its ink: the desk's bright band (round 48).
pub fn band(hue: Color32, s: &crate::kit::Style) -> (Color32, Color32) {
    crate::kit::desk_tokens::band_of(hue, s.t.text)
}

/// The card under the band: the meter, Level, Pan, M and S.
pub fn card(
    sh: &mut Sheet<'_>,
    app: &CantusApp,
    ms: &MixerStrip,
    hue: Color32,
    meter: &mut LevelMeter,
) {
    let s = sh.s;
    let k = s.k;
    let w = sh.width();
    let (row, _) = sh
        .ui
        .allocate_exact_size(vec2(w, s.s(CARD_H + 10.0)), Sense::hover());
    let card = Rect::from_min_max(
        pos2(row.left() + s.s(INSET), row.top()),
        pos2(row.right() - s.s(INSET), row.top() + s.s(CARD_H)),
    );
    let p = Pal::of(&s);
    let fill = ground(&p, hue);
    sh.b.register(card, "inspector_card", &[Tok::Panel, Tok::Text], &[]);
    sh.b.rrect(sh.b.snap_rect(card), s.r(6.0), Fill::Solid(fill));
    // Square under the band: the band's own corners are the card's.
    let top = Rect::from_min_size(card.min, vec2(card.width(), s.s(6.0)));
    sh.b.rect(sh.b.snap_rect(top), Fill::Solid(fill));
    let ink3 = crate::kit::color::ensure_contrast(p.ink3, fill, 4.5);
    // The meter: the strip's level in two bars on the fader's travel, its 0 dB mark.
    let mr = Rect::from_min_size(
        pos2(card.left() + s.s(10.0), card.top() + s.s(10.0)),
        vec2(card.width() - s.s(20.0), s.s(11.0)),
    );
    meter_bars(sh, app, ms, mr, meter);
    let unity = mr.left() + mr.width() * sheet::gain_pos(0.0);
    let mark = crate::kit::color::ensure_contrast(p.ink2, fill, 3.0);
    sh.b.vline(
        unity,
        mr.top() - s.s(2.0),
        mr.bottom() + s.s(2.0),
        (1.5 * k).max(sh.b.px()),
        mark,
    );
    // Level: its word (a click opens the Level section), its value in a well, dragged.
    let id = ms.id;
    let label_y = card.top() + s.s(38.0);
    let level_open = sheet::is_open(sh.ui.ctx(), "inspector.level");
    let lw = Rect::from_min_size(
        pos2(card.left() + s.s(10.0), card.top() + s.s(26.0)),
        vec2(s.s(64.0), s.s(14.0)),
    );
    let lr = sh
        .ui
        .interact(lw, Id::new(("insp-card-level-word", id)), Sense::click());
    let word = sheet::name(sh.fmt.tr("inspector51.level"));
    look::say(
        sh.b,
        &s,
        &word,
        lw.left(),
        label_y,
        Align2::LEFT_BOTTOM,
        lw.width(),
        11.0,
        W::Regular,
        if lr.hovered() || level_open {
            p.ink1
        } else {
            ink3
        },
    );
    if lr.hovered() {
        let tip = sheet::name(sh.fmt.tr("inspector51.level_tip"));
        hint::set_text(sh.ui.ctx(), &word, &tip, Caps::NONE);
    }
    if lr.clicked() {
        sheet::set_open(sh.ui.ctx(), "inspector.level", !level_open);
    }
    let well = Rect::from_min_size(
        pos2(card.left() + s.s(10.0), card.top() + s.s(44.0)),
        vec2(s.s(64.0), s.s(18.0)),
    );
    let d = sheet::drag(
        sh.ui,
        Id::new(("insp-card-gain", id)),
        well,
        ms.gain_db,
        &GAIN,
        true,
    );
    let gain = d.value.unwrap_or(ms.gain_db);
    if let Some(v) = d.value {
        sh.acts.push(Act::StripGain(id, v));
    }
    if d.ended {
        sh.acts.push(Act::EndGesture);
    }
    let st = State::of(&d.resp, false);
    let wf = crate::kit::color::mix(fill, p.well, if st.hovered { 0.75 } else { 0.62 });
    sh.b.rrect(sh.b.snap_rect(well), s.r(3.0), Fill::Solid(wf));
    let text = sheet::name(sh.fmt.get(
        cache::key(("insp-card-gain-v", id)),
        sheet::bits(gain),
        |b| sheet::db(gain, b),
    ));
    look::say(
        sh.b,
        &s,
        &text,
        well.center().x,
        well.center().y + s.s(4.5),
        Align2::CENTER_BOTTOM,
        well.width() - s.s(4.0),
        12.0,
        W::Medium,
        p.ink1,
    );
    if st.hovered || d.resp.dragged() {
        let name = sheet::name(sh.fmt.tr("inspector.volume"));
        hint::set(sh.ui.ctx(), &name, Caps::PARAM, d.resp.dragged(), |b| {
            b.push_str(&text);
            Ok(())
        });
    }
    // Pan: the word, the calm knob, its value.
    let px0 = card.left() + s.s(92.0);
    let word = sheet::name(sh.fmt.tr("inspector.pan"));
    look::say(
        sh.b,
        &s,
        &word,
        px0,
        label_y,
        Align2::LEFT_BOTTOM,
        s.s(60.0),
        11.0,
        W::Regular,
        ink3,
    );
    let kc = pos2(px0 + s.s(12.0), card.top() + s.s(53.0));
    let kr = Rect::from_center_size(kc, vec2(s.s(20.0), s.s(20.0)));
    // Published for the tests, which aim at it as a pointer does.
    sh.ui
        .ctx()
        .data_mut(|d| d.insert_temp(Id::new(PAN_KNOB), kr));
    let range = Range::lin(-1.0, 1.0, 0.0).bipolar();
    let d = sheet::drag(
        sh.ui,
        Id::new(("insp-card-pan", id)),
        kr,
        ms.pan,
        &range,
        false,
    );
    let pan = d.value.unwrap_or(ms.pan);
    if let Some(v) = d.value {
        sh.acts.push(Act::Merge(
            Command::SetStripPan { id, pan: v },
            MergeKey::of(&("spans", id.0)),
        ));
    }
    if d.ended {
        sh.acts.push(Act::EndGesture);
    }
    let kst = State::of(&d.resp, false);
    let look_ = KnobLook::new(KnobSize::Mini, range.pos(pan), 0.5);
    if knob_calm::applies(&s.t) {
        knob_calm::paint_mini(
            sh.b,
            kc,
            &s,
            8.0,
            knob_calm::Ground::Panel,
            kst,
            &look_,
            Default::default(),
        );
    } else {
        crate::kit::knob::paint(sh.b, kc, &s, kst, &look_);
    }
    let pv = sheet::name(
        sh.fmt
            .get(cache::key(("insp-card-pan-v", id)), sheet::bits(pan), |b| {
                sheet::pan(pan, b)
            }),
    );
    look::say(
        sh.b,
        &s,
        &pv,
        kc.x + s.s(16.0),
        kc.y + s.s(4.5),
        Align2::LEFT_BOTTOM,
        s.s(48.0),
        12.0,
        W::Medium,
        p.ink1,
    );
    if kst.hovered || d.resp.dragged() {
        hint::set(sh.ui.ctx(), &word, Caps::PARAM, d.resp.dragged(), |b| {
            b.push_str(&pv);
            Ok(())
        });
    }
    // M and S, unboxed, at the right (round 48's keys).
    let keys = [
        ("kit.mixer.mute", "M", ms.muted),
        ("kit.mixer.solo", "S", ms.soloed),
    ];
    for (i, (key, letter, on)) in keys.into_iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(
                card.right() - s.s(60.0) + i as f32 * s.s(26.0),
                card.top() + s.s(42.0),
            ),
            vec2(s.s(22.0), s.s(22.0)),
        );
        let resp = sh
            .ui
            .interact(r, Id::new(("insp-card-key", key, id)), Sense::click());
        // Unboxed (round 48's desk): the letter alone, lit in its colour with a tint under
        // it while on.
        let lit = if i == 0 { p.mute_on } else { p.solo };
        if on {
            let under = crate::kit::color::mix(fill, lit, 0.22);
            sh.b.rrect(sh.b.snap_rect(r), s.r(4.0), Fill::Solid(under));
        } else if resp.hovered() {
            let under = crate::kit::color::mix(fill, p.ink1, 0.06);
            sh.b.rrect(sh.b.snap_rect(r), s.r(4.0), Fill::Solid(under));
        }
        let ink = if on {
            crate::kit::color::ensure_contrast(lit, fill, 3.0)
        } else if resp.hovered() {
            p.ink1
        } else {
            ink3
        };
        look::say(
            sh.b,
            &s,
            letter,
            r.center().x,
            r.center().y + s.s(4.5),
            Align2::CENTER_BOTTOM,
            r.width(),
            12.0,
            W::Medium,
            ink,
        );
        if resp.hovered() {
            let word = sheet::name(sh.fmt.tr(key));
            hint::set_text(sh.ui.ctx(), &word, "", Caps::NONE);
        }
        if resp.clicked() {
            sh.acts.push(if i == 0 {
                Act::Exec(Command::SetStripMute {
                    id,
                    muted: !ms.muted,
                })
            } else {
                Act::ToggleSolo(id)
            });
        }
    }
}

/// The strip's level as two bars in `r` on the fader's travel (green, amber from −12,
/// the hot colours to 0, the clip colour above), with the Level section's ballistics.
fn meter_bars(sh: &mut Sheet<'_>, app: &CantusApp, ms: &MixerStrip, r: Rect, m: &mut LevelMeter) {
    let s = sh.s;
    let p = Pal::of(&s);
    sh.b.rrect(sh.b.snap_rect(r), s.r(2.0), Fill::Solid(p.meter_groove));
    let levels = super::sections::meter_levels(sh.ui, app, Some(ms.id), m);
    let Some(levels) = levels else {
        return;
    };
    let colour = |db: f32| {
        if db > 0.0 {
            p.clip
        } else if db > -3.0 {
            p.meter_hi
        } else if db > -12.0 {
            p.meter_mid
        } else {
            p.meter_lo
        }
    };
    let inner = r.shrink(s.s(1.0));
    let lane_h = (inner.height() - s.s(1.0)) * 0.5;
    for (ch, db) in levels.into_iter().enumerate() {
        let lane = Rect::from_min_size(
            pos2(inner.left(), inner.top() + ch as f32 * (lane_h + s.s(1.0))),
            vec2(inner.width(), lane_h),
        );
        let x = lane.left() + lane.width() * sheet::gain_pos(db).clamp(0.0, 1.0);
        if x > lane.left() + 0.5 {
            let lit = Rect::from_min_max(lane.min, pos2(x, lane.bottom()));
            sh.b.rrect(sh.b.snap_rect(lit), s.r(1.0), Fill::Solid(colour(db)));
        }
    }
}

/// Settings ▸ Appearance's row: *Inspector: Card and tiles · Rows (round 39)*.
pub fn settings_row(app: &mut CantusApp, ui: &mut egui::Ui) {
    use super::super::workspace_settings::{note, LABEL_W};
    use super::super::workspace_widgets as w;
    use crate::kit::text::Src;
    ui.horizontal(|ui| {
        w::row_label(ui, "inspector51.layout", LABEL_W, 24.0);
        let mut sel = usize::from(app.settings.look.inspector_layout == Layout::Rows);
        let labels = [
            Src::Key("inspector51.layout.card"),
            Src::Key("inspector51.layout.rows"),
        ];
        let name = crate::i18n::t("inspector51.layout");
        // As wide as the page leaves it, 300 at most (at 200 % on a 1 366-px screen the page
        // is narrower than the label and 300: `tests/appearance_tiles_fit.rs`).
        let k = crate::kit::Style::current().k;
        let width = (ui.available_width() / k - 8.0).clamp(160.0, 300.0);
        if crate::kit::widgets::segmented(ui, &mut sel, &labels, &name, width).changed() {
            app.settings.look.inspector_layout = if sel == 1 { Layout::Rows } else { Layout::Card };
            app.store_settings();
        }
    });
    note(ui, &crate::i18n::t("inspector51.layout.note"), false);
}
