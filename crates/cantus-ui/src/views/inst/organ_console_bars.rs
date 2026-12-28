//! The console's drawbars (`organ_console`): the nine of the upper manual hanging from their
//! rail, and under them, in the same columns, what each sounds on a C4.

use super::super::drawbars::{manual_footages, registration, Kind, HARMONICS, MANUAL_KINDS};
use super::{deep, mono, nb, parts, sans, Column, Hits, Kit, DRAWBARS, SOUND};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill};
use cantus_core::inst::organ::UPPER;
use cantus_dsp::organum::wheels::drawbar_db;
use cantus_dsp::organum::OrganSettings;
use egui::{Align2, Sense};

/// The columns' centres: the drawbars' and the chart's under them.
const COL0: f32 = 60.0;
const COL_STEP: f32 = 38.0;
/// The rail the bars hang from, and a step of theirs: pulled out whole, a tip ends 11 points
/// over its footage (the board's 22 left 31 empty).
const RAIL: f32 = DRAWBARS.1 + 46.0;
const STEP: f32 = 24.5;
/// A bar's tip.
const TIP: (f32, f32) = (31.0, 24.0);
/// The note played, and what each drawbar adds to it, in semitones: 16′ an octave down, 8′
/// the note itself (the harmonics ½, 1½, 1, 2, 3, 4, 5, 6 and 8 of the 8′).
const NOTE: u8 = 60;
const ADDS: [i32; 9] = [-12, 7, 0, 12, 19, 24, 28, 31, 36];
/// The percussion's harmonics stand in the 4′'s column (2nd) and the 2⅔′'s (3rd).
const PERC_COL: [usize; 2] = [3, 4];
/// The chart's foot, dB under the 8's.
const FLOOR: f32 = -24.0;

fn col(i: usize) -> f32 {
    COL0 + COL_STEP * i as f32
}

/// The upper manual's drawbars, their registration on an ivory plate.
pub(super) fn drawbars(app: &mut CantusApp, ui: &mut egui::Ui, c: &Kit<'_>, hits: &mut Hits) {
    let (x, y, w, h) = DRAWBARS;
    let m = &c.m;
    let feet = manual_footages();
    let mut values = [0.0f32; 9];
    let mut hot = [false; 9];
    let mut focus = [false; 9];
    for (i, key) in UPPER.into_iter().enumerate() {
        // The column from the rail to the foot of the last stop's tip.
        let slot = m.r(col(i) - 17.0, RAIL - 12.0, 34.0, 8.0 * STEP + TIP.1 + 14.0);
        let id = egui::Id::new(("organ-console-bar", c.track.0, key));
        let resp = ui.interact(slot, id, Sense::click_and_drag());
        let learning = crate::controllers::stepped_inst(app, ui, c.track, c.spec, key, &resp);
        let was = c.spec.get(key);
        let mut v = was;
        if let Some(q) = resp.interact_pointer_pos().filter(|_| !learning) {
            if resp.dragged() || resp.clicked() {
                // The tip's middle under the pointer.
                let top = m.p(0.0, RAIL + TIP.1 * 0.5).y;
                v = ((q.y - top) / (STEP * m.k)).round().clamp(0.0, 8.0);
            }
        }
        let steps = parts::steps(ui, &resp);
        if steps != 0 && !learning {
            v = (was.round() + steps as f32).clamp(0.0, 8.0);
        }
        if resp.double_clicked() {
            v = c.spec.kind.param(key).map_or(v, |i| i.default);
        }
        if v != was {
            app.set_inst_value(c.track, key, v, true);
        }
        if resp.drag_stopped() || resp.clicked() || steps != 0 {
            app.end_gesture();
        }
        hot[i] = resp.hovered() || resp.dragged();
        focus[i] = resp.has_focus();
        if hot[i] {
            let db = if v <= 0.0 {
                t("organ.bar_off")
            } else {
                super::minus(&format!("{:+.0} dB", drawbar_db(v)))
            };
            let tip = tf(
                "organ.bar_tip",
                &[
                    ("foot", &feet[i]),
                    ("h", &HARMONICS[i]),
                    ("n", &(v as i32)),
                    ("db", &db),
                ],
            );
            hint::set_text(ui.ctx(), &tip, "", Caps::PARAM);
        }
        resp.widget_info(|| egui::WidgetInfo::slider(true, f64::from(v), parts::name_of(c, key)));
        values[i] = v;
        hits.note(key, slot);
    }
    let reg = registration(&values);
    hits.read("registration", reg.clone());
    let p = &c.p;
    with_brush(ui.painter(), |b| {
        parts::title(
            b,
            c,
            (x + 12.0, y + 20.0),
            Src::Key("organ.upper_manual"),
            // Its rule ends as far from the plate as the others' from their card's edge.
            w - 152.0,
            None,
        );
        // The registration on an ivory plate, as a console prints it (2 · 4 · 3).
        let plate = (x + w - 128.0, y + 8.0, 118.0, 22.0);
        c.rect(b, plate, 3.0, Fill::V(p.tab0, p.tab1));
        c.outline(b, plate, 3.0, 0.8, p.tab_edge);
        c.put(
            b,
            mono(13.0, p.tab_ink, true),
            (x + w - 69.0, y + 24.0),
            Align2::CENTER_CENTER,
            Src::Str(&nb(&reg)),
        );
        // The rail.
        c.rect(
            b,
            (x + 8.0, RAIL - 12.0, w - 16.0, 12.0),
            2.0,
            Fill::V(deep(p, p.wood2, 0.35), deep(p, p.wood2, 0.6)),
        );
        let lip = with_alpha(p.black0, 0.6);
        c.line(b, (x + 8.0, RAIL), (x + w - 8.0, RAIL), 1.2, lip);
        let channel = with_alpha(deep(p, p.wood2, if p.light { 0.12 } else { 0.30 }), 0.55);
        for i in 0..9 {
            let cx = col(i);
            let run = (cx - 8.0, RAIL, 16.0, 8.0 * STEP + 4.0);
            c.rect(b, run, 3.0, Fill::Solid(channel));
            for n in 1..=8 {
                let ty = RAIL + n as f32 * STEP;
                c.line(
                    b,
                    (cx - 8.0, ty),
                    (cx - 5.0, ty),
                    0.8,
                    with_alpha(p.dim, 0.5),
                );
            }
            c.rect(
                b,
                (cx - 9.0, RAIL - 9.0, 18.0, 7.0),
                2.0,
                Fill::Solid(p.slot),
            );
            bar(b, c, cx, values[i], MANUAL_KINDS[i], hot[i], focus[i]);
            c.put(
                b,
                sans(12.5, p.label, true),
                (cx, y + h - 14.0),
                Align2::CENTER_CENTER,
                Src::Str(feet[i]),
            );
        }
    });
}

/// A drawbar pulled out `value` steps: the shaft printed with its numbers 1 … 8 (the one at
/// the rail's lip is its setting), the tip in the instrument's colour with the number.
fn bar(b: &mut Brush, c: &Kit<'_>, cx: f32, value: f32, kind: Kind, hot: bool, focused: bool) {
    let p = &c.p;
    let n = value.round().clamp(0.0, 8.0) as usize;
    let foot = RAIL + n as f32 * STEP;
    if n > 0 {
        // Turned wood in the light: bright down its middle.
        let r = c.m.r(cx - 6.0, RAIL, 12.0, foot - RAIL);
        b.hrect(r, &[(0.0, p.shaft0), (0.5, p.shaft1), (1.0, p.shaft2)]);
        for (i, digit) in DIGITS.iter().enumerate().take(n + 1).skip(1) {
            let top = RAIL + (n - i) as f32 * STEP;
            c.line(b, (cx - 6.0, top), (cx + 6.0, top), 0.7, p.shaft_line);
            c.put(
                b,
                mono(11.0, p.shaft_ink, false),
                (cx, top + STEP * 0.62 + 3.5),
                Align2::CENTER_CENTER,
                Src::Str(digit),
            );
        }
    }
    let (hi, lo, ink) = match kind {
        Kind::Sub => (p.brown0, p.brown1, p.cream),
        Kind::Octave => (p.ivory0, p.ivory1, p.ivory_ink),
        Kind::Mutation => (p.ebony0, p.ebony1, p.cream),
    };
    let white = kind == Kind::Octave;
    let edge = match (white, p.light) {
        (true, true) => (1.4, p.tip_edge_p),
        (true, false) => (0.8, p.tip_edge),
        _ => (0.8, p.black0),
    };
    let tip = (cx - TIP.0 * 0.5, foot, TIP.0, TIP.1);
    let under = (tip.0, tip.1 + 2.0, tip.2, tip.3);
    c.rect(b, under, 6.0, Fill::Solid(super::dark(p, 0.5)));
    let lift = if hot && !white { 0.10 } else { 0.0 };
    let shine = |x| mix(x, p.white, lift);
    c.rect(b, tip, 6.0, Fill::V(shine(hi), shine(lo)));
    c.outline(b, tip, 6.0, edge.0, edge.1);
    let y = foot + 2.0;
    c.line(
        b,
        (cx - TIP.0 * 0.5 + 5.0, y),
        (cx + TIP.0 * 0.5 - 5.0, y),
        0.9,
        with_alpha(p.white, 0.35),
    );
    if hot {
        let ring = (tip.0 - 1.5, tip.1 - 1.5, tip.2 + 3.0, tip.3 + 3.0);
        c.outline(b, ring, 7.5, 1.5, p.acc);
    }
    if focused {
        focus_ring(b, c.m.r(tip.0, tip.1, tip.2, tip.3), 6.0 * c.m.k, c.s);
    }
    c.put(
        b,
        mono(13.0, ink, true),
        (cx, foot + TIP.1 * 0.5 + 4.6),
        Align2::CENTER_CENTER,
        Src::Str(DIGITS[n]),
    );
}

const DIGITS: [&str; 9] = ["0", "1", "2", "3", "4", "5", "6", "7", "8"];

/// What each of the upper manual's drawbars sounds, by the settings the engine plays: its
/// level by the drawbar law; what of it is heard, the percussion at its normal volume taking
/// the drawbars down by its drop; the percussion's harmonic (Soft lowers it by its level);
/// the 1′, silent while the percussion takes it.
pub(super) fn columns(o: &OrganSettings) -> [Column; 9] {
    let mut out = [Column::default(); 9];
    let drop = if o.perc_on && !o.perc_soft {
        o.perc_drop_db.min(0.0)
    } else {
        0.0
    };
    for (i, col) in out.iter_mut().enumerate() {
        col.taken = i == 8 && o.perc_on && o.perc_steal;
        if o.upper[i] > 0.0 && !col.taken {
            let db = drawbar_db(o.upper[i]);
            col.bar_db = Some(db);
            col.heard_db = Some(db + drop);
        }
    }
    if o.perc_on {
        let soft = if o.perc_soft { o.perc_soft_db } else { 0.0 };
        out[PERC_COL[usize::from(o.perc_third)]].perc_db = Some(soft);
    }
    out
}

/// The note drawbar `i` adds to the one played, named as the user names notes.
fn note(i: usize) -> String {
    crate::controllers::note_name((i32::from(NOTE) + ADDS[i]).clamp(0, 127) as u8)
}

/// «What it sounds on a C4», under the drawbars and in their columns.
pub(super) fn sound(ui: &mut egui::Ui, c: &Kit<'_>, hits: &mut Hits, o: &OrganSettings) {
    let (x, y, w, h) = SOUND;
    let p = &c.p;
    let (px, py, pw, ph) = (x + 10.0, y + 30.0, w - 20.0, h - 40.0);
    let (base, top) = (py + ph - 22.0, py + 24.0);
    let yd = |db: f32| top + (base - top) * (db / FLOOR).clamp(0.0, 1.0);
    let cols = columns(o);
    hits.columns = cols;
    let played = crate::controllers::note_name(NOTE);
    let title = tf("face.organum.sound", &[("note", &played)]);
    with_brush(ui.painter(), |b| {
        let head = (x + 12.0, y + 20.0);
        parts::title(b, c, head, Src::Str(&title), w - 24.0, None);
        parts::paper(b, c, (px, py, pw, ph), 12.0);
        for db in [0.0f32, -12.0, -24.0] {
            let gy = yd(db);
            c.line(b, (px + 30.0, gy), (px + pw - 4.0, gy), 0.9, p.pgrid);
            let word = super::minus(&format!("{db:.0}"));
            c.put(
                b,
                mono(11.0, p.pdim, false),
                (px + 4.0, gy + 4.0),
                Align2::LEFT_CENTER,
                Src::Str(&word),
            );
        }
        legend(b, c, (px, py, pw));
        for (i, col_) in cols.iter().enumerate() {
            let cx = col(i);
            if let (Some(law), Some(heard)) = (col_.bar_db, col_.heard_db) {
                // Its level by the law, faint above what of it is heard.
                if heard < law - 0.05 {
                    let ghost = (cx - 8.0, yd(law), 16.0, yd(heard) - yd(law));
                    c.rect(b, ghost, 1.0, Fill::Solid(with_alpha(p.pink, 0.35)));
                }
                let r = (cx - 8.0, yd(heard), 16.0, base - yd(heard));
                c.rect(b, r, 1.0, Fill::Solid(p.pink));
            }
            if let Some(db) = col_.perc_db {
                // Hollow; a little wider where a drawbar sounds the same note.
                let hw = if col_.bar_db.is_some() { 11.0 } else { 8.0 };
                let r = (cx - hw, yd(db), hw * 2.0, base - yd(db));
                c.outline(b, r, 1.0, 1.8, p.amber_p);
            }
            let sounds = col_.bar_db.is_some() || col_.perc_db.is_some();
            let ink = if sounds { p.pink } else { p.pdim };
            c.put(
                b,
                mono(11.0, ink, sounds),
                (cx, base + 15.0),
                Align2::CENTER_CENTER,
                Src::Str(&note(i)),
            );
            if col_.taken {
                let (a, z) = (base - 14.0, base - 2.0);
                c.line(b, (cx - 6.0, a), (cx + 6.0, z), 1.4, p.pdim);
                c.line(b, (cx - 6.0, z), (cx + 6.0, a), 1.4, p.pdim);
                // Over its column, inside the paper («tomada» is wider than its column).
                let src = Src::Key("face.organum.taken");
                let words = sans(11.0, p.pdim, false);
                let half = c.tw(b.ctx(), &words, src) * 0.5;
                let at = (cx.min(px + pw - 4.0 - half), base - 20.0);
                c.put(b, words, at, Align2::CENTER_CENTER, src);
            }
        }
    });
    hits.read("sound", title);
    // What the column under the pointer says, on the help line.
    let rect = c.m.r(px, py, pw, ph);
    let id = egui::Id::new(("organ-console-sound", c.track.0));
    let resp = ui.interact(rect, id, Sense::hover());
    if let Some(q) = resp.hover_pos() {
        let bx = (q.x - c.m.p(0.0, 0.0).x) / c.m.k;
        let i = ((bx - COL0) / COL_STEP).round().clamp(0.0, 8.0) as usize;
        let said = said(&cols[i], i);
        let tip = t("face.organum.sound_tip");
        hint::set_text(ui.ctx(), &said, &tip, Caps::NONE);
    }
}

/// The chart's legend and its scale's words, on the paper's top line: 23 points under the
/// card's title, the line of the dials' names in the cards beside it.
fn legend(b: &mut Brush, c: &Kit<'_>, (px, py, pw): (f32, f32, f32)) {
    let p = &c.p;
    let mut lx = px + 30.0;
    c.rect(b, (lx, py + 4.0, 10.0, 10.0), 1.0, Fill::Solid(p.pink));
    let words = sans(11.0, p.pink, false);
    let at = (lx + 14.0, py + 13.0);
    lx += 26.0
        + c.put(
            b,
            words,
            at,
            Align2::LEFT_CENTER,
            Src::Key("face.organum.drawbar"),
        );
    c.outline(b, (lx + 0.8, py + 4.8, 8.4, 8.4), 1.0, 1.6, p.amber_p);
    c.put(
        b,
        sans(11.0, p.amber_p, true),
        (lx + 14.0, py + 13.0),
        Align2::LEFT_CENTER,
        Src::Key("face.organum.percussion"),
    );
    c.put(
        b,
        sans(11.0, p.pdim, false),
        (px + pw - 6.0, py + 13.0),
        Align2::RIGHT_CENTER,
        Src::Key("face.organum.db_step"),
    );
}

/// A column in words: «C5 · 4′ −6 dB · percussion 0 dB».
fn said(col: &Column, i: usize) -> String {
    let mut out = format!("{} \u{b7} {}", note(i), manual_footages()[i]);
    if col.taken {
        out.push_str(&format!(" \u{b7} {}", t("face.organum.taken")));
    } else {
        match col.heard_db {
            Some(db) => out.push_str(&format!(" {db:.0} dB")),
            None => out.push_str(&format!(" {}", t("organ.bar_off"))),
        }
    }
    if let Some(db) = col.perc_db {
        out.push_str(&format!(
            " \u{b7} {} {db:.0} dB",
            t("face.organum.percussion")
        ));
    }
    super::minus(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(upper: [f32; 9], f: impl FnOnce(&mut OrganSettings)) -> [Column; 9] {
        let mut o = OrganSettings {
            upper,
            ..OrganSettings::default()
        };
        f(&mut o);
        columns(&o)
    }

    fn near(a: Option<f32>, b: f32) -> bool {
        a.is_some_and(|a| (a - b).abs() < 0.01)
    }

    /// The law the wheels are gained by: 8 is 0 dB, each step 3 dB, 0 silent.
    #[test]
    fn a_step_is_three_decibels_and_nothing_sounds_pushed_in() {
        let c = set([8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0, 0.0], |_| {});
        for (i, col) in c.iter().take(8).enumerate() {
            assert!(near(col.bar_db, -3.0 * i as f32), "{i}: {col:?}");
            assert_eq!(col.bar_db, col.heard_db, "no percussion, no drop");
            assert_eq!(col.perc_db, None);
        }
        assert_eq!(c[8], Column::default(), "the 1′ pushed in");
    }

    #[test]
    fn the_percussion_adds_its_harmonic_takes_the_1_and_drops_the_bars() {
        let all = [8.0; 9];
        let third = set(all, |o| o.perc_on = true);
        assert!(near(third[4].perc_db, 0.0), "the 3rd stands at the 2⅔′");
        assert!(third[8].taken && third[8].bar_db.is_none(), "the 1′ taken");
        let drop = OrganSettings::default().perc_drop_db;
        assert!(near(third[2].bar_db, 0.0) && near(third[2].heard_db, drop));

        let soft = set(all, |o| {
            o.perc_on = true;
            o.perc_third = false;
            o.perc_soft = true;
            o.perc_steal = false;
        });
        let level = OrganSettings::default().perc_soft_db;
        assert!(near(soft[3].perc_db, level), "the 2nd at the 4′, softer");
        assert_eq!(soft[4].perc_db, None);
        assert!(near(soft[2].heard_db, 0.0), "soft percussion drops nothing");
        assert!(!soft[8].taken && near(soft[8].bar_db, 0.0), "the 1′ left");
    }

    /// The columns' notes are the harmonics the footages stand for.
    #[test]
    fn each_column_adds_its_harmonic_to_the_note() {
        let ratio = [0.5f32, 1.5, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0];
        for (i, r) in ratio.into_iter().enumerate() {
            assert_eq!(ADDS[i], (12.0 * r.log2()).round() as i32, "{i}");
        }
    }
}
