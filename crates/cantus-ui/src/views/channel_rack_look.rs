//! The channel rack's look choices (round 48, ADR 0187): its rows — the calm ones of the
//! owner's board 6, or the rows of rounds 39 to 47 — and the colour a lit step takes. This
//! machine's, in `settings.json` (`look.rack`), never the project's. The painters read them
//! from the app ([`of`]).

use super::calm;
use crate::app::CantusApp;
use crate::kit::color::mix;
use crate::kit::desk_tokens;
use crate::kit::{with_brush, Brush, Fill, Style};
use crate::views::appearance_preview::{tiles, Choice, Painting, PIC};
use crate::views::owner_look::LookSettings;
use egui::{pos2, vec2, Color32, Painter, Rect};
use serde::{Deserialize, Serialize};

/// How the rack's rows are drawn.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Rows {
    /// The owner's board 6: raised keys in their channels' colours, quiet steps.
    #[default]
    Calm,
    /// Rounds 39 to 47's.
    Classic,
}

impl Rows {
    pub const ALL: [Rows; 2] = [Rows::Calm, Rows::Classic];
}

/// What a lit step wears in the calm rows.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StepColour {
    /// The theme's accent, every channel alike (the default of rounds 48–50).
    Accent,
    /// Its channel's, as its strip and its clips (r51:desk, board «Pasos en su color»: the
    /// default — at a glance the bass's steps are not the kit's).
    #[default]
    Channel,
}

impl StepColour {
    pub const ALL: [StepColour; 2] = [StepColour::Accent, StepColour::Channel];
}

/// The round whose defaults a rack's choices were last brought to.
const ROUND: u32 = 51;

/// The rack's choices.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RackLook {
    pub rows: Rows,
    pub steps: StepColour,
    /// The round whose defaults this file knows ([`settle`]); 0 in a file from before 51.
    #[serde(default)]
    pub since: u32,
}

impl Default for RackLook {
    fn default() -> Self {
        RackLook {
            rows: Rows::default(),
            steps: StepColour::default(),
            since: ROUND,
        }
    }
}

/// r51:desk — bring a settings file from before round 51 to its defaults: the steps of
/// rounds 48–50's default, the accent, wear their channel's colour now; once settled, the
/// accent chosen again stays. (The old file wrote the default by value.)
pub fn settle(look: &mut LookSettings) {
    if look.rack.since >= ROUND {
        return;
    }
    if look.rack.steps == StepColour::Accent {
        look.rack.steps = StepColour::Channel;
    }
    look.rack.since = ROUND;
}

/// The rack's choices now.
pub fn of(app: &CantusApp) -> RackLook {
    app.settings.look.rack
}

/// Settings ▸ Appearance's two rows of the rack, each choice a live picture.
pub fn settings_rows(look: &LookSettings, next: &mut LookSettings, ui: &mut egui::Ui) {
    let d = look.rack;
    let row = |ui: &mut egui::Ui, key, what, keys: &[&'static str], now, v: &[Painting]| {
        let choices: Vec<Choice<'_>> = keys
            .iter()
            .zip(v)
            .map(|(k, p)| Choice {
                key: k,
                paint: p.as_ref(),
            })
            .collect();
        tiles(ui, key, what, now, &choices, PIC)
    };
    let pictures: Vec<Painting> = Rows::ALL
        .into_iter()
        .map(|rows| {
            Box::new(move |p: &Painter, r: Rect, s: &Style| {
                with_brush(p, |b| match rows {
                    Rows::Calm => calm_picture(b, r, d.steps, s),
                    Rows::Classic => classic_picture(b, r, s),
                })
            }) as Painting
        })
        .collect();
    let keys = ["rack_look.rows.calm", "rack_look.rows.classic"];
    let now = usize::from(d.rows == Rows::Classic);
    if let Some(i) = row(
        ui,
        "rack_look.rows",
        "rack_look.rows.what",
        &keys,
        now,
        &pictures,
    ) {
        next.rack.rows = Rows::ALL[i];
    }
    let pictures: Vec<Painting> = StepColour::ALL
        .into_iter()
        .map(|c| {
            Box::new(move |p: &Painter, r: Rect, s: &Style| {
                with_brush(p, |b| calm_picture(b, r, c, s))
            }) as Painting
        })
        .collect();
    let keys = ["rack_look.steps.accent", "rack_look.steps.channel"];
    let now = usize::from(d.steps == StepColour::Channel);
    if let Some(i) = row(
        ui,
        "rack_look.steps",
        "rack_look.steps.what",
        &keys,
        now,
        &pictures,
    ) {
        next.rack.steps = StepColour::ALL[i];
    }
}

/// Where a picture's key stands in its row, in points: its left and its width.
const KEY_X: f32 = 6.0;
const KEY_W: f32 = 44.0;

/// Three calm rows: their keys, their steps at three levels.
fn calm_picture(b: &mut Brush, r: Rect, colour: StepColour, s: &Style) {
    let (t, k) = (&s.t, s.k);
    let d = desk_tokens::of(t);
    b.rect(r, Fill::Solid(t.panel));
    let rh = r.height() / 3.0;
    let level = desk_tokens::track_colour();
    let rows: [(Color32, [f32; 8]); 3] = [
        (t.hue_dynamics, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.4]),
        (t.hue_source, [1.0, 0.0, 0.0, 0.7, 0.0, 0.0, 1.0, 0.0]),
        (t.hue_mod, [0.0, 0.0, 0.7, 0.0, 0.0, 0.0, 0.4, 0.0]),
    ];
    for (i, (hue, steps)) in rows.into_iter().enumerate() {
        let top = r.top() + rh * i as f32;
        let hue = d.hue(hue);
        let face = d.key(hue, level, false, false);
        let key = Rect::from_min_size(pos2(r.left() + KEY_X * k, top), vec2(KEY_W * k, rh))
            .shrink2(vec2(0.0, 2.0 * k));
        calm::key(b, b.snap_rect(key), &face, s);
        let name = Rect::from_center_size(
            pos2(key.left() + 16.0 * k, key.center().y),
            vec2(20.0 * k, 3.0 * k),
        );
        b.rrect(name, 1.5 * k, Fill::Solid(face.ink));
        let left = key.right() + 8.0 * k;
        let w = (r.right() - 4.0 * k - left) / 8.0;
        let caps = calm::Caps::of(w, rh, 4);
        for (step, v) in steps.into_iter().enumerate() {
            let cell = Rect::from_min_size(pos2(left + w * step as f32, top), vec2(w, rh));
            let cap = b.snap_rect(caps.cap(cell, step % 4).expand2(vec2(0.0, 1.0)));
            let ink = calm::StepInk::of(&d, hue, colour, (step >= 4, false), t);
            calm::idle(b, cap, &ink, s);
            if v > 0.0 {
                calm::lit(b, cap, v, false, None, &ink, s);
            }
        }
    }
}

/// Three rows of the old look: neutral plates, raised keys, the channel's colour in them.
fn classic_picture(b: &mut Brush, r: Rect, s: &Style) {
    let (t, k) = (&s.t, s.k);
    let room = crate::views::room::Room::of(t);
    b.rect(r, Fill::Solid(room.surface));
    let rh = r.height() / 3.0;
    let lod = super::paint::StepLod {
        cells: true,
        caps: true,
    };
    let rows: [(Color32, [f32; 8]); 3] = [
        (t.hue_dynamics, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.4]),
        (t.hue_source, [1.0, 0.0, 0.0, 0.7, 0.0, 0.0, 1.0, 0.0]),
        (t.hue_mod, [0.0, 0.0, 0.7, 0.0, 0.0, 0.0, 0.4, 0.0]),
    ];
    for (i, (hue, steps)) in rows.into_iter().enumerate() {
        let top = r.top() + rh * i as f32;
        let row = Rect::from_min_size(pos2(r.left(), top), vec2(r.width(), rh));
        b.rect(
            b.snap_rect(Rect::from_min_size(row.min, vec2(3.0 * k, rh))),
            Fill::Solid(mix(room.surface, hue, 0.72)),
        );
        let plate = Rect::from_min_size(pos2(r.left() + KEY_X * k, top), vec2(KEY_W * k, rh))
            .shrink2(vec2(0.0, 3.0 * k));
        b.rrect(b.snap_rect(plate), s.r(3.0), Fill::Solid(room.raised));
        let name = Rect::from_center_size(
            pos2(plate.left() + 16.0 * k, plate.center().y),
            vec2(20.0 * k, 3.0 * k),
        );
        b.rrect(name, 1.5 * k, Fill::Solid(room.ink1));
        let left = plate.right() + 8.0 * k;
        let w = (r.right() - 4.0 * k - left) / 8.0;
        for (step, v) in steps.into_iter().enumerate() {
            let cell = Rect::from_min_size(pos2(left + w * step as f32, top), vec2(w, rh));
            let cap = cell.shrink2(vec2(1.0 * k, 2.5 * k));
            super::paint::step_key(b, cap, v > 0.0, step >= 4, v, false, hue, false, lod, s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    /// A settings file from before round 48's rack opens on the calm rows and, since round
    /// 51, the channel's colour; one of rounds 48–50 that kept the accent (written by value)
    /// takes the channel's; once settled, the accent chosen again stays; a choice survives a
    /// round trip.
    #[test]
    fn an_old_file_takes_the_calm_rows_and_a_choice_is_kept() {
        let load = |json: &str| {
            serde_json::from_str::<Settings>(json)
                .expect("the file loads")
                .migrated()
                .look
                .rack
        };
        let calm = RackLook::default();
        assert_eq!((calm.rows, calm.steps), (Rows::Calm, StepColour::Channel));
        for old in [
            "{}",
            r#"{"look": {"mute_on": "Grey"}}"#,
            r#"{"look": {"desk": {"since": 48, "track_colour": "Strong"}}}"#,
            r#"{"look": {"rack": {}}}"#,
            r#"{"look": {"rack": {"rows": "Calm", "steps": "Accent"}}}"#,
        ] {
            assert_eq!(load(old), calm, "{old}");
        }
        let kept = r#"{"look": {"rack": {"rows": "Classic", "steps": "Accent", "since": 51}}}"#;
        assert_eq!(load(kept).steps, StepColour::Accent);
        assert_eq!(load(kept).rows, Rows::Classic);
        let mut s = Settings::default();
        s.look.rack = RackLook {
            rows: Rows::Classic,
            steps: StepColour::Accent,
            since: ROUND,
        };
        let text = serde_json::to_string(&s).expect("written");
        assert_eq!(load(&text), s.look.rack);
    }
}
