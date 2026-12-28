//! Organum as **the console** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces7/organum-A.png`, «Consola», its Paper, Night and Spanish boards): the
//! tonewheel organ as an organist meets it, in walnut with ivory stop tabs and printed
//! charts.
//!
//! - **The drawbars** hang from a rail, pulled out as far as they are set, numbered 1 … 8
//!   along the shaft and tipped brown, white or black; the registration on an ivory plate.
//!   Under them, in the same columns, **what each sounds on a C4**: its level by the drawbar
//!   law (`organum::wheels::drawbar_db`: 8 is 0 dB, 3 dB a step), the note it adds, the
//!   percussion's harmonic and the 1′ it takes.
//! - **The rotary speaker** from the front: the horn and the drum at the angles the engine
//!   reports, foreshortened as they turn, their speeds now and where they are heading, over
//!   Stop · Slow · Fast.
//! - **Percussion** as the instrument's tabs over its decay, with the level it has now;
//!   **vibrato** with its six-position selector over the scanner's line.
//! - Nine numbered dials, the macros, the modulation sources and the keyboard.
//!
//! Every control is the classic Play view's (the same keys, the same commands): a dial is
//! the kit's cell (drag, wheel, keys, double-click, typing, its menu, learn, modulation
//! dropped on it); a drawbar is dragged or clicked to a stop as the classic's; a tab is a
//! click, learnt as the classic switch. The turning parts come from the engine's report
//! (`inst::organ::tel`), and while nothing sounds and the rotors keep their speed they stand
//! where they were (ADR 0106). *Classic* in the ⋯ menu keeps the Play view of cards
//! (`unit_views`: `{"organum": "classic"}`); Edit and Matrix are the shell's as before.

#[path = "organ_console_bands.rs"]
mod bands;
#[path = "organ_console_bars.rs"]
mod bars;
#[path = "organ_console_cards.rs"]
mod cards;
#[path = "organ_console_parts.rs"]
mod parts;
#[path = "organ_console_rotary.rs"]
mod rotary;

use crate::app::CantusApp;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::{OrganumInk, OrganumPal, ORGANUM_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Baked, Brush, Fill, Style};
use crate::views::fx::board::{Map, Words};
use crate::views::fx::unit_view;
use cantus_core::{NativeSpec, TrackId};
use cantus_dsp::organum::OrganSettings;
use cantus_engine::inst::organ::{settings, tel};
use egui::{Align2, Color32, Rect};

/// Organum in the settings' unit views.
pub const UNIT: &str = "organum";
/// The view id of the console.
pub const NEW: &str = "console";
/// The window the board was drawn on (its header the instrument shell's 28 points).
pub const WINDOW: (f32, f32) = (1040.0, 680.0);

/// Whether the Play view shows the console (not *Classic*, and units wear their faces).
pub fn on() -> bool {
    !unit_view::face::classic(UNIT)
}

/// One column of «What it sounds on a C4».
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Column {
    /// The drawbar's level by its law, dB (`None` pushed in, or taken by the percussion).
    pub bar_db: Option<f32>,
    /// What of it is heard: normal percussion takes the upper drawbars down by its drop.
    pub heard_db: Option<f32>,
    /// The percussion's harmonic in this column, dB.
    pub perc_db: Option<f32>,
    /// The percussion takes this drawbar (the 1′).
    pub taken: bool,
}

/// What of the instrument turns, as drawn.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Turning {
    /// The rotors' angles, turns (0 at the listener).
    pub horn: f32,
    pub drum: f32,
    /// Their speeds now and where they are heading, rpm.
    pub horn_rpm: f32,
    pub drum_rpm: f32,
    pub horn_to: f32,
    pub drum_to: f32,
    /// The vibrato pickup's place on the line, 0 … 1.
    pub scanner: f32,
}

/// Where the face drew its parts last frame (tests point at them).
#[derive(Clone, Debug)]
pub struct Hits {
    /// The board on screen and the keyboard's keys.
    pub board: Rect,
    pub keyboard: Rect,
    /// Each control drawn: its name (a parameter's key, a tab's `key=index`, a menu's or a
    /// source's word) and rect.
    pub controls: Vec<(String, Rect)>,
    /// The words the wells and charts read (a key and its text).
    pub values: Vec<(String, String)>,
    /// What each drawbar sounds, 16′ first.
    pub columns: [Column; 9],
    /// The percussion's level now, 0 … 1 (`None` at rest).
    pub percussion: Option<f32>,
    /// The scanner's pickup, drawn while a manual goes through it.
    pub pickup: Option<f32>,
    /// The controls whose place the playing takes now, each with the value in force: those
    /// that show the live dot for it.
    pub live: Vec<(String, f32)>,
}

impl Default for Hits {
    fn default() -> Self {
        Hits {
            board: Rect::NOTHING,
            keyboard: Rect::NOTHING,
            controls: Vec::new(),
            values: Vec::new(),
            columns: [Column::default(); 9],
            percussion: None,
            pickup: None,
            live: Vec::new(),
        }
    }
}

impl Hits {
    /// The rect of the control named `name`.
    pub fn control(&self, name: &str) -> Option<Rect> {
        self.controls
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, r)| *r)
    }

    /// The text the well or chart `key` read.
    pub fn value(&self, key: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    fn note(&mut self, name: impl Into<String>, r: Rect) {
        self.controls.push((name.into(), r));
    }

    fn read(&mut self, key: &str, text: impl Into<String>) {
        self.values.push((key.to_string(), text.into()));
    }
}

/// What the woodwork was made for: the board's place, what is folded, the palette.
type WoodKey = (Rect, f32, [bool; 3], OrganumInk);

/// What the face keeps between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    /// The macros' page (four to a page).
    pub macro_page: usize,
    /// What turns, as last drawn: at rest it stands there.
    pub turning: Option<Turning>,
    /// The case and the walnut cards, tessellated once.
    wood: Option<(WoodKey, Baked)>,
}

/// What every part of the face draws with.
struct Kit<'a> {
    s: &'a Style,
    m: Map,
    p: OrganumInk,
    track: TrackId,
    spec: &'a NativeSpec,
    play: Playing,
}

/// What the instrument plays with where the playing takes a control's place, as the engine
/// reports it (nothing while it reports none): the swell under the pedal, the rotors' speed
/// under the mod wheel.
#[derive(Copy, Clone, Debug, Default)]
struct Playing {
    swell: Option<f32>,
    /// The expression pedal is short of its top.
    pedal: bool,
    speed: Option<usize>,
}

impl Playing {
    fn of(t: &cantus_engine::Telemetry) -> Playing {
        if t[tel::ALIVE] < 0.5 {
            return Playing::default();
        }
        Playing {
            swell: Some(t[tel::SWELL]),
            pedal: t[tel::PEDAL] < 1.0,
            speed: Some(t[tel::SPEED].round().clamp(0.0, 2.0) as usize),
        }
    }
}

/// The palette for the theme as installed.
fn pal() -> OrganumInk {
    OrganumPal::pick(&ORGANUM_ROOMS, &crate::kit::tokens::current())
}

// ---- words ---------------------------------------------------------------------------------

/// Words at `size` in `color`: the board's 600 is SemiBold, its 500 Regular.
fn sans(size: f32, color: Color32, strong: bool) -> Words {
    Words::new(size, color).weight(if strong {
        Weight::SemiBold
    } else {
        Weight::Regular
    })
}

/// The board's mono figures: at its 600 in Plex Mono SemiBold, at its 500 in Medium.
fn mono(size: f32, color: Color32, strong: bool) -> Words {
    if strong {
        Words::new(size, color).mono_semibold()
    } else {
        Words::new(size, color).mono_strong()
    }
}

/// The skin's engraved capitals (Plate::Engraved), `track` em apart.
fn caps(size: f32, color: Color32, track: f32) -> Words {
    Words::new(size, color).strong().caps(size * track)
}

/// A number's minus as the boards write it (U+2212).
fn minus(text: &str) -> String {
    text.replace('-', "\u{2212}")
}

/// `text` with its spaces made no-break ones: set whole.
fn nb(text: &str) -> String {
    text.replace(' ', "\u{a0}")
}

impl Kit<'_> {
    /// `words`' width on the board, in board points.
    fn tw(&self, ctx: &egui::Context, words: &Words, src: Src<'_>) -> f32 {
        use crate::kit::text::{self as ktext, Elide, Face, Policy, Text};
        let grow = words.size / words.role.size();
        let k = self.m.tk * self.s.t.text_scale * grow;
        let extra =
            (words.spacing / words.size - words.role.tracking() / words.role.size()) * 1000.0;
        let face = Face {
            letters: words.face,
            tracking_milli: extra.round() as i16,
            mono: words.mono,
        };
        let t = Text {
            src,
            role: words.role,
            caps: words.caps,
            align: Align2::LEFT_CENTER,
            policy: Policy::Elide(Elide::End),
            color: words.color,
        };
        ktext::measure_face(ctx, &t, k, face).x / self.m.k
    }

    /// `words` at the board's own size. Words are made at the scale's nearest eighth
    /// (`Map::tk`): in a window shrunk to fit the screen they came out up to a tenth wider
    /// than the board they stand on.
    fn exact(&self, words: Words) -> Words {
        let by = (self.m.k / self.m.tk).min(1.0);
        Words {
            size: words.size * by,
            spacing: words.spacing * by,
            ..words
        }
    }

    /// `words` at their size, or a quarter point smaller at a time (down to nine tenths, and
    /// never under 11 points of the board) where `src` is wider than `room` board points.
    fn fitted(&self, ctx: &egui::Context, words: Words, src: Src<'_>, room: f32) -> Words {
        let mut w = words;
        let eleven = 11.0 * (self.m.k / self.m.tk).min(1.0);
        let least = (words.size * 0.9).max(eleven).min(words.size);
        while w.size > least && self.tw(ctx, &w, src) > room {
            w.size = (w.size - 0.25).max(least);
            w.spacing = words.spacing * w.size / words.size;
        }
        w
    }

    /// `src` on the board at baseline `y`, set by `align` (left, centre, right) from `x`,
    /// whole (its box a little wider than its letters). Its width, in board points.
    fn put(
        &self,
        b: &mut Brush,
        words: Words,
        (x, y): (f32, f32),
        align: Align2,
        src: Src<'_>,
    ) -> f32 {
        let ctx = b.ctx().clone();
        let w = self.tw(&ctx, &words, src);
        words.put(b, self.s, &self.m, (x, y), w + 2.0, align, src);
        w
    }

    /// A line on the board, `w` board points wide.
    fn line(&self, b: &mut Brush, a: (f32, f32), z: (f32, f32), w: f32, color: Color32) {
        let m = &self.m;
        b.segment(m.p(a.0, a.1), m.p(z.0, z.1), w * m.k, color, false);
    }

    /// A filled rect on the board, radius `r`.
    fn rect(&self, b: &mut Brush, (x, y, w, h): (f32, f32, f32, f32), r: f32, fill: Fill<'_>) {
        b.rrect(self.m.r(x, y, w, h), r * self.m.k, fill);
    }

    /// A rect's outline on the board, `sw` wide.
    fn outline(
        &self,
        b: &mut Brush,
        (x, y, w, h): (f32, f32, f32, f32),
        r: f32,
        sw: f32,
        color: Color32,
    ) {
        b.rrect_stroke(self.m.r(x, y, w, h), r * self.m.k, sw * self.m.k, color);
    }
}

// ---- the face ------------------------------------------------------------------------------

/// The cards of the board that never move: the drawbars, the rotary, percussion, vibrato,
/// what it sounds; the three dial cards stand in `cards::DIALS`.
const DRAWBARS: (f32, f32, f32, f32) = (10.0, 36.0, 384.0, 300.0);
const ROTARY: (f32, f32, f32, f32) = (404.0, 36.0, 308.0, 300.0);
const PERCUSSION: (f32, f32, f32, f32) = (722.0, 36.0, 308.0, 144.0);
const VIBRATO: (f32, f32, f32, f32) = (722.0, 188.0, 308.0, 148.0);
const SOUND: (f32, f32, f32, f32) = (10.0, 344.0, 384.0, 146.0);

/// What turns, from the engine's report (or the settings with no engine): live while
/// something sounds or a rotor is changing speed, else where it stood, so the face at rest
/// is still (ADR 0106).
fn turning(o: &OrganSettings, t: &cantus_engine::Telemetry, last: Option<Turning>) -> Turning {
    let r = &o.rotary;
    let live = super::cabinet::Rotors::of(r, t);
    let alive = t[tel::ALIVE] > 0.5;
    // Where they are heading: the engine's own word (the mod wheel past half way turns them
    // to fast whatever the tabs say), or the tab's.
    let speed = if alive {
        t[tel::SPEED].round().clamp(0.0, 2.0) as usize
    } else {
        r.speed as usize
    };
    let (horn_to, drum_to) = [
        (0.0, 0.0),
        (r.horn_slow_rpm, r.drum_slow_rpm),
        (r.horn_fast_rpm, r.drum_fast_rpm),
    ][speed];
    let now = Turning {
        horn: live.horn_angle,
        drum: live.drum_angle,
        horn_rpm: live.horn_rpm,
        drum_rpm: live.drum_rpm,
        horn_to,
        drum_to,
        scanner: t[tel::SCANNER].clamp(0.0, 1.0),
    };
    let sounding = t[crate::views::inst::TEL_VOICES] > 0.0
        || t[tel::PEAK_L].max(t[tel::PEAK_R]) > 1e-5
        || t[tel::PERC] > 1e-3;
    match last {
        Some(l) if alive && !sounding && !changing(&now) => Turning {
            horn: l.horn,
            drum: l.drum,
            scanner: l.scanner,
            ..now
        },
        _ => now,
    }
}

/// Whether a rotor is still on its way to the speed it is heading for.
fn changing(t: &Turning) -> bool {
    (t.horn_rpm - t.horn_to).abs() > 0.5 || (t.drum_rpm - t.drum_to).abs() > 0.5
}

/// The console in the editor's body `area`: the board whole, macros, modulation and keyboard
/// included (the frame draws none of its own under it). The ⋯ menu's Keyboard, Macros and
/// Modulation fold them: the board closes up over what is folded.
pub fn view(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    area: Rect,
) {
    let mut face = std::mem::take(&mut app.inst.organ.console);
    face.hits = Hits::default();
    let o = settings(spec);
    let tele = app.inst_telemetry();
    let turn = turning(&o, &tele, face.turning);
    face.turning = Some(turn);
    if tele[tel::ALIVE] > 0.5 && changing(&turn) {
        // A rotor speeding up or down is a movement of its own: silent or not, it is shown.
        use crate::views::workspace_ticker::{moving, Reason};
        moving(ui.ctx(), Reason::Live);
    }
    let keys = crate::views::inst::keyboard_shown(app);
    let (macros, mods) = (!app.inst.macros_closed, !app.inst.mods_closed);
    let band_row = macros || mods;
    let h = WINDOW.1 - if keys { 0.0 } else { 62.0 } - if band_row { 0.0 } else { 96.0 };
    let c = Kit {
        s,
        m: Map::instrument(area, WINDOW.0, h),
        p: pal(),
        track,
        spec,
        play: Playing::of(&tele),
    };
    face.hits.board = c.m.board();
    let bands_y = 498.0;
    woodwork(ui, &c, &mut face, area, [macros, mods, keys], bands_y);
    bars::drawbars(app, ui, &c, &mut face.hits);
    bars::sound(ui, &c, &mut face.hits, &o);
    rotary::card(app, ui, &c, &mut face.hits, &o, &turn);
    cards::percussion(app, ui, &c, &mut face.hits, &o, tele[tel::PERC]);
    cards::vibrato(app, ui, &c, &mut face.hits, &o, turn.scanner);
    cards::dials(app, ui, &c, &mut face.hits);
    if band_row {
        bands::macros_and_mods(app, ui, &c, &mut face, bands_y);
    }
    if keys {
        let y = if band_row { 594.0 } else { bands_y };
        bands::keyboard(app, ui, &c, &mut face.hits, y);
    }
    app.inst.organ.console = face;
}

/// The case and every walnut card, painted from what was tessellated last while nothing of
/// it changed: the grain is long strokes, the same every frame.
fn woodwork(
    ui: &egui::Ui,
    c: &Kit<'_>,
    face: &mut Face,
    area: Rect,
    shown: [bool; 3],
    bands_y: f32,
) {
    let key: WoodKey = (area, c.m.k, shown, c.p);
    with_brush(ui.painter(), |b| {
        if let Some((k, baked)) = &face.wood {
            if *k == key && b.replay(baked) {
                return;
            }
        }
        let baked = b.record(|b| {
            let p = &c.p;
            b.rect(area, Fill::V(p.case0, p.case1));
            for (i, r) in [DRAWBARS, ROTARY, PERCUSSION, VIBRATO, SOUND]
                .into_iter()
                .enumerate()
            {
                parts::wood(b, c, r, 11 + i as u32);
            }
            for (i, d) in cards::DIALS.iter().enumerate() {
                parts::wood(b, c, (d.x, 344.0, d.w, 146.0), 21 + i as u32);
            }
            let [macros, mods, _] = shown;
            let (a, z) = bands::rects(macros, mods, bands_y);
            for (i, r) in [a, z].into_iter().flatten().enumerate() {
                parts::wood(b, c, r, 30 + i as u32);
            }
        });
        face.wood = Some((key, baked));
    });
}

/// The black an overlay darkens the wood with, at `a`.
fn dark(p: &OrganumInk, a: f32) -> Color32 {
    with_alpha(p.black0, a)
}

/// A wood tone taken `f` of the way to black.
fn deep(p: &OrganumInk, c: Color32, f: f32) -> Color32 {
    mix(c, p.black0, f)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing(horn: f32, rpm: f32, to: f32) -> cantus_engine::Telemetry {
        let mut t = [0.0; cantus_engine::TELEMETRY_LEN];
        t[tel::ALIVE] = 1.0;
        t[tel::HORN_ANGLE] = horn;
        t[tel::DRUM_ANGLE] = horn;
        t[tel::HORN_RPM] = rpm;
        t[tel::DRUM_RPM] = rpm * 0.9;
        t[tel::SPEED] = to;
        t
    }

    /// Nothing sounds and the rotors keep their speed: the picture stands (ADR 0106), its
    /// speeds true; a key down, or a change of speed, moves it again.
    #[test]
    fn at_rest_the_rotors_stand_where_they_were() {
        let o = OrganSettings::default();
        let first = turning(&o, &playing(0.1, 40.0, 1.0), None);
        assert_eq!(first.horn, 0.1);
        let mut settled = playing(0.4, o.rotary.horn_slow_rpm, 1.0);
        settled[tel::DRUM_RPM] = o.rotary.drum_slow_rpm;
        let rest = turning(&o, &settled, Some(first));
        assert_eq!(rest.horn, 0.1, "at rest it stands");
        assert_eq!(rest.horn_rpm, o.rotary.horn_slow_rpm, "and says its speed");
        settled[crate::views::inst::TEL_VOICES] = 1.0;
        assert_eq!(turning(&o, &settled, Some(first)).horn, 0.4, "a key down");
        let up = playing(0.7, 60.0, 2.0);
        let t = turning(&o, &up, Some(first));
        assert_eq!(t.horn, 0.7, "a rotor changing speed");
        assert_eq!(
            t.horn_to, o.rotary.horn_fast_rpm,
            "to the engine's own target"
        );
    }
}
