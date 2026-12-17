//! The arrangement's look choices (round 48, ADR 0186; the owner's board
//! `5v2-arrangement`, 2026-12-10): its **dress** — the calm headers and clips of the board,
//! or round 47's, kept byte for byte —, when a header shows its **buttons**, its **meter**,
//! and the **row height** the arrangement opens at. This machine's, in `settings.json`
//! (`look.arrange`), never the project's; the painters read them from here. Settings ▸
//! Appearance's four rows are here too, each choice drawn by the arrangement's own painters.

use super::head::{self, HEIGHTS};
use crate::app::CantusApp;
use crate::kit::{with_brush, Fill, Style};
use crate::views::appearance_preview::{tiles, Choice, Painting, PIC, WIDE};
use egui::{pos2, vec2, Rect, Ui};
use serde::{Deserialize, Serialize};

/// How the headers, the clips and the grid are drawn.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dress {
    /// The board's: a header tinted by *Track colour*, its name and what it plays; clips
    /// with their names as typed; a grid of phrases.
    #[default]
    Calm,
    /// Round 47's.
    Classic,
}

/// When a header shows its M, S, record and automation buttons (the calm dress).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrackButtons {
    /// A lit one at rest, a badge in its place; all four under the pointer.
    #[default]
    WhenOn,
    /// A lit one at rest is its coloured glyph alone; all four, and the badges, under the
    /// pointer.
    OnHover,
    /// All four, always.
    Always,
}

/// When a header shows its instrument's icon, under the number (the calm dress).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TypeIcons {
    /// At rest too (the owner's word, 2026-12-13).
    #[default]
    Always,
    /// Under the pointer, as round 48 drew them.
    OnHover,
}

impl TypeIcons {
    pub const ALL: [TypeIcons; 2] = [TypeIcons::Always, TypeIcons::OnHover];
}

/// The level bar at a header's right edge (the calm dress): nothing drawn at rest.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum HeadMeters {
    /// 3 pt.
    #[default]
    Thin,
    Off,
    /// 6 pt.
    Wide,
}

/// When a note clip says its chords' names (r48:kits, ADR 0189; the calm dress).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChordNames {
    /// In rows of 56 points and taller, on a line over the notes.
    #[default]
    Tall,
    Off,
    /// In lower rows too, in the clip's strip.
    Always,
}

impl ChordNames {
    pub const ALL: [ChordNames; 3] = [ChordNames::Tall, ChordNames::Off, ChordNames::Always];
}

impl Dress {
    pub const ALL: [Dress; 2] = [Dress::Calm, Dress::Classic];
}
impl TrackButtons {
    pub const ALL: [TrackButtons; 3] = [
        TrackButtons::WhenOn,
        TrackButtons::OnHover,
        TrackButtons::Always,
    ];
}
impl HeadMeters {
    pub const ALL: [HeadMeters; 3] = [HeadMeters::Thin, HeadMeters::Off, HeadMeters::Wide];

    /// How wide the bar is, in points.
    pub fn width(self) -> f32 {
        match self {
            HeadMeters::Thin => 3.0,
            HeadMeters::Off => 0.0,
            HeadMeters::Wide => 6.0,
        }
    }
}

/// The arrangement's choices.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ArrangeLook {
    pub dress: Dress,
    pub buttons: TrackButtons,
    pub meters: HeadMeters,
    /// The row height the arrangement opens at, in points: one of [`HEIGHTS`].
    pub row: u16,
    /// r48:kits — when its note clips say their chords.
    pub chords: ChordNames,
    /// r49 — when a header shows its instrument's icon.
    pub icons: TypeIcons,
}

impl Default for ArrangeLook {
    fn default() -> Self {
        ArrangeLook::DEFAULT
    }
}

impl ArrangeLook {
    const DEFAULT: ArrangeLook = ArrangeLook {
        dress: Dress::Calm,
        buttons: TrackButtons::WhenOn,
        meters: HeadMeters::Thin,
        row: head::ROW as u16,
        chords: ChordNames::Tall,
        icons: TypeIcons::Always,
    };

    /// Its row height as the arrangement takes it: the nearest of the heights it offers (a
    /// file edited by hand).
    pub fn row_points(&self) -> f32 {
        let want = f32::from(self.row);
        HEIGHTS
            .iter()
            .map(|(_, h)| *h)
            .min_by(|a, b| (a - want).abs().total_cmp(&(b - want).abs()))
            .unwrap_or(head::ROW)
    }
}

thread_local! {
    /// The painting thread's copy, set when the settings apply.
    static NOW: std::cell::Cell<ArrangeLook> =
        const { std::cell::Cell::new(ArrangeLook::DEFAULT) };
}

/// The choices now.
pub fn now() -> ArrangeLook {
    NOW.with(|c| c.get())
}

/// Whether the arrangement wears the calm dress now.
pub fn calm() -> bool {
    now().dress == Dress::Calm
}

/// Hand the painters the choices (from `owner_look::publish`).
pub fn publish(look: ArrangeLook) {
    NOW.with(|c| c.set(look));
}

/// Round 47's dress, everything else as it opens (the tests' and the pictures' other turn).
pub const CLASSIC: ArrangeLook = ArrangeLook {
    dress: Dress::Classic,
    ..ArrangeLook::DEFAULT
};

/// Run `f` with the choices `look` on this thread, then put back what was there (a
/// preview, a test).
pub fn with<R>(look: ArrangeLook, f: impl FnOnce() -> R) -> R {
    let was = NOW.with(|c| c.replace(look));
    let out = f();
    NOW.with(|c| c.set(was));
    out
}

/// Take the settings' row height (at start, and when it is chosen): the rows' zoom starts
/// there; a track's own height stays a multiple of it.
pub fn apply_row(app: &mut CantusApp) {
    app.arrangement.track_height = app.settings.look.arrange.row_points();
}

// ---- Settings ▸ Appearance ------------------------------------------------------------

/// The six rows.
pub fn settings(app: &mut CantusApp, ui: &mut Ui) {
    let look = app.settings.look.arrange;
    let mut next = look;
    let row = |ui: &mut Ui,
               key: &'static str,
               what: &'static str,
               now: usize,
               all: &[(&'static str, ArrangeLook)],
               shot: Shot| {
        let paints: Vec<Painting> = all
            .iter()
            .map(|(_, l)| {
                let l = *l;
                Box::new(move |p: &egui::Painter, r: Rect, s: &Style| picture(p, r, s, l, shot))
                    as Painting
            })
            .collect();
        let choices: Vec<Choice<'_>> = all
            .iter()
            .zip(&paints)
            .map(|((key, _), p)| Choice {
                key,
                paint: p.as_ref(),
            })
            .collect();
        let size = if shot == Shot::Dress { WIDE } else { PIC };
        tiles(ui, key, what, now, &choices, size)
    };
    let dresses = [
        ("arrange_look.dress.calm", Dress::Calm),
        ("arrange_look.dress.classic", Dress::Classic),
    ]
    .map(|(k, dress)| (k, ArrangeLook { dress, ..look }));
    let at = |d| Dress::ALL.iter().position(|x| *x == d).unwrap_or(0);
    if let Some(i) = row(
        ui,
        "arrange_look.dress",
        "arrange_look.dress.what",
        at(look.dress),
        &dresses,
        Shot::Dress,
    ) {
        next.dress = Dress::ALL[i];
    }
    // The next two belong to the calm dress, and are drawn in it.
    let calm = ArrangeLook {
        dress: Dress::Calm,
        ..look
    };
    let buttons = [
        ("arrange_look.buttons.when_on", TrackButtons::WhenOn),
        ("arrange_look.buttons.on_hover", TrackButtons::OnHover),
        ("arrange_look.buttons.always", TrackButtons::Always),
    ]
    .map(|(k, buttons)| (k, ArrangeLook { buttons, ..calm }));
    let at = TrackButtons::ALL
        .iter()
        .position(|x| *x == look.buttons)
        .unwrap_or(0);
    if let Some(i) = row(
        ui,
        "arrange_look.buttons",
        "arrange_look.buttons.what",
        at,
        &buttons,
        Shot::Buttons,
    ) {
        next.buttons = TrackButtons::ALL[i];
    }
    let icons = [
        ("arrange_look.icons.always", TypeIcons::Always),
        ("arrange_look.icons.on_hover", TypeIcons::OnHover),
    ]
    .map(|(k, icons)| (k, ArrangeLook { icons, ..calm }));
    let at = TypeIcons::ALL
        .iter()
        .position(|x| *x == look.icons)
        .unwrap_or(0);
    if let Some(i) = row(
        ui,
        "arrange_look.icons",
        "arrange_look.icons.what",
        at,
        &icons,
        Shot::Icons,
    ) {
        next.icons = TypeIcons::ALL[i];
    }
    let meters = [
        ("arrange_look.meters.thin", HeadMeters::Thin),
        ("arrange_look.meters.off", HeadMeters::Off),
        ("arrange_look.meters.wide", HeadMeters::Wide),
    ]
    .map(|(k, meters)| (k, ArrangeLook { meters, ..calm }));
    let at = HeadMeters::ALL
        .iter()
        .position(|x| *x == look.meters)
        .unwrap_or(0);
    if let Some(i) = row(
        ui,
        "arrange_look.meters",
        "arrange_look.meters.what",
        at,
        &meters,
        Shot::Meters,
    ) {
        next.meters = HeadMeters::ALL[i];
    }
    let heights = HEIGHTS.map(|(k, h)| {
        (
            k,
            ArrangeLook {
                row: h as u16,
                ..look
            },
        )
    });
    let at = HEIGHTS
        .iter()
        .position(|(_, h)| *h == look.row_points())
        .unwrap_or(0);
    if let Some(i) = row(
        ui,
        "arrange_look.row",
        "arrange_look.row.what",
        at,
        &heights,
        Shot::Rows,
    ) {
        next.row = HEIGHTS[i].1 as u16;
        // Chosen again after a zoom of the rows: back to it, though the setting is the same.
        app.arrangement.track_height = next.row_points();
    }
    // r48:kits (ADR 0189)
    let chords = [
        ("arrange_look.chords.tall", ChordNames::Tall),
        ("arrange_look.chords.off", ChordNames::Off),
        ("arrange_look.chords.always", ChordNames::Always),
    ]
    .map(|(k, chords)| (k, ArrangeLook { chords, ..calm }));
    let at = ChordNames::ALL
        .iter()
        .position(|x| *x == look.chords)
        .unwrap_or(0);
    if let Some(i) = row(
        ui,
        "arrange_look.chords",
        "arrange_look.chords.what",
        at,
        &chords,
        Shot::Chords,
    ) {
        next.chords = ChordNames::ALL[i];
    }
    if next != look {
        let mut all = app.settings.look.clone();
        all.arrange = next;
        crate::views::owner_look::set(app, all);
    }
}

/// What a tile shows.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Shot {
    /// A header and the start of its clip.
    Dress,
    /// A muted track's header.
    Buttons,
    /// A header at rest and its instrument's icon.
    Icons,
    /// A sounding one's.
    Meters,
    /// Rows at their height.
    Rows,
    /// A clip and its chords: in a tall row, or in a low one's strip. // r48:kits
    Chords,
}

/// A tile's picture, by the arrangement's own painters, under the choices `look`.
fn picture(p: &egui::Painter, r: Rect, s: &Style, look: ArrangeLook, shot: Shot) {
    with(look, || {
        let mut icon_at = None;
        let k = s.k;
        let t = &s.t;
        let mut project = cantus_core::Project::new("");
        let mut track = project.make_track("Lead");
        track.color = cantus_core::Color {
            r: t.hue_mod.r(),
            g: t.hue_mod.g(),
            b: t.hue_mod.b(),
        };
        track.instrument = cantus_core::InstrumentSpec::Native(cantus_core::NativeSpec::new(
            cantus_core::InstrumentKind::Wavetable,
        ));
        track.muted = shot == Shot::Buttons;
        let words = crate::swap::instrument_name(&track.instrument);
        let h = if shot == Shot::Rows {
            look.row_points()
        } else {
            head::ROW
        } * k;
        with_brush(p, |b| {
            b.rect(r, Fill::Solid(t.ink));
            if shot == Shot::Chords {
                let h = match look.chords {
                    ChordNames::Always => head::ROW,
                    _ => 56.0,
                };
                let top = r.top() + ((r.height() - h * k) * 0.5).max(0.0);
                let lane = Rect::from_min_size(pos2(r.left(), top), vec2(r.width(), h * k));
                let place = super::chords::place(look, h);
                super::calm::clip::sample_with(b, lane, &track, place, s);
                return;
            }
            let top = if h < r.height() {
                r.top() + ((r.height() - h) * 0.5).min(8.0 * k)
            } else {
                r.top()
            };
            let w = match shot {
                Shot::Dress => 150.0 * k,
                Shot::Rows => r.width() * 0.56,
                _ => r.width(),
            };
            let n = if shot == Shot::Buttons { 4 } else { 2 };
            let mut y = top;
            let mut number = 1;
            while y < r.bottom() && number <= 4 {
                let row = Rect::from_min_size(pos2(r.left(), y), vec2(w, h));
                let rects = head::rects(row, 0, n, false, s);
                let l = head::Look {
                    level: if shot == Shot::Meters { 0.62 } else { 0.0 },
                    ..Default::default()
                };
                let num = number.to_string();
                head::track(b, &rects, &track, &num, &words, "", "", "", "", l, s);
                if shot == Shot::Icons && look.icons == TypeIcons::Always {
                    icon_at = Some(rects.kind);
                }
                if w + 8.0 * k < r.width() {
                    let lane = Rect::from_min_max(pos2(row.right(), y), pos2(r.right(), y + h));
                    super::calm::clip::sample(b, lane, &track, s);
                }
                y += h;
                number += 1;
                if shot != Shot::Rows {
                    break;
                }
            }
        });
        if let Some(at) = icon_at {
            let ink = super::calm::hue(crate::theme::track_color(track.color), s);
            let face = crate::kit::desk_tokens::of(&t.clone()).face(
                Some(ink),
                crate::kit::desk_tokens::track_colour(),
                super::calm::touch(false, false),
            );
            crate::icons::paint_track_icon(p, at, track.icon(), face.ink);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;
    use crate::views::owner_look::LookSettings;

    fn load(json: &str) -> LookSettings {
        serde_json::from_str::<Settings>(json)
            .expect("the file loads")
            .migrated()
            .look
    }

    /// A settings file from before round 48 (and one with no look at all) opens on the
    /// board's: calm, buttons when on, thin meters, rows of 44; a choice survives a round
    /// trip; a height no menu offers becomes the nearest one.
    #[test]
    fn an_old_settings_file_opens_calm_and_a_choice_is_kept() {
        let d = ArrangeLook::default();
        assert_eq!(d.dress, Dress::Calm);
        assert_eq!(d.buttons, TrackButtons::WhenOn);
        assert_eq!(d.meters, HeadMeters::Thin);
        assert_eq!(d.icons, TypeIcons::Always);
        assert_eq!(d.row_points(), 44.0);
        assert_eq!(load("{}").arrange, d);
        let old = r#"{"look": {"mute_on": "Grey", "clips": "Vivid"}}"#;
        assert_eq!(load(old).arrange, d);
        let mut s = Settings::default();
        s.look.arrange = ArrangeLook {
            dress: Dress::Classic,
            buttons: TrackButtons::Always,
            meters: HeadMeters::Wide,
            row: 56,
            chords: ChordNames::Always,
            icons: TypeIcons::OnHover,
        };
        let text = serde_json::to_string(&s).expect("written");
        assert_eq!(load(&text).arrange, s.look.arrange);
        let odd = ArrangeLook { row: 47, ..d };
        assert_eq!(odd.row_points(), 44.0);
        let half = r#"{"look": {"arrange": {"meters": "Off"}}}"#;
        assert_eq!(load(half).arrange.meters, HeadMeters::Off);
        assert_eq!(load(half).arrange.row, 44);
    }
}
