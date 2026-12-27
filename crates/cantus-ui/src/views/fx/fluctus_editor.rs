//! Fluctus as **an editor with its sound** (round 51, ADR 0190's way; the approved board
//! `docs/round51/polish/fluctus-slate.png`, built from `fluctus-build.md` beside it): the
//! curve over two cycles standing on the floor of the sound it shapes, a shape library at its
//! side (ADR 0194), the chosen point's settings in a strip over the glass, and the controls
//! in three cards under it.
//!
//! The glass draws two lines, one truth each: the shape as it is drawn, fine, which is what
//! is edited; and the level the unit gives with it through Depth and Smoothing, bold — what
//! is left of the sound lies under it and the playhead's bead rides on it.
//!
//! Editing is the classic face's: drag a point (Shift: off the grid), double-click to add
//! one or take it away, drag a segment up or down to bend it. Everything that moves is taken
//! from one reading a frame ([`Editor::hear`]) and none is drawn once the readings stop or
//! the unit is bypassed; at rest nothing asks for a frame (ADR 0106).
//!
//! Its parts: `fluctus_sound.rs` (one cycle of what is heard), `fluctus_level.rs` (the two
//! lines), `fluctus_draw.rs` (the pointer's work), `fluctus_parts.rs` (cards, wells, keys),
//! and what stands on the board: `fluctus_shelf.rs`, `fluctus_strip.rs`, `fluctus_glass.rs`
//! and `fluctus_controls.rs`.

use super::library::UserShape;
use super::{curve_points, State};
use crate::kit::color::with_alpha;
use crate::kit::skin::boards::{FluctusPal, FLUCTUS_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::{with_brush, Fill, Style};
use crate::views::fx::board::Map;
use crate::views::fx::board_parts::Pulse;
use crate::views::fx::host::{FxHost, KeySource};
use crate::views::fx::modfx;
use cantus_core::fx::fluctus_shapes::ShapePoint;
use cantus_dsp::fluctus::{FluctusSettings, Trigger, T_LEVEL};
use cantus_dsp::modfx_clock::{division_beats, tel};
use egui::{Pos2, Rect};

#[path = "fluctus_controls.rs"]
mod controls;
#[path = "fluctus_draw.rs"]
mod draw;
#[path = "fluctus_glass.rs"]
mod glass;
#[path = "fluctus_level.rs"]
mod level;
#[path = "fluctus_parts.rs"]
mod parts;
#[path = "fluctus_shelf.rs"]
mod shelf;
#[path = "fluctus_sound.rs"]
mod sound;
#[path = "fluctus_strip.rs"]
mod strip;

pub use sound::{side_of, Sound};

/// The grids a point lands on: off, then note values (beats of each).
pub const GRIDS: [(&str, f32); 7] = [
    ("fluctus.grid.off", 0.0),
    ("1/4", 1.0),
    ("1/8", 0.5),
    ("1/16", 0.25),
    ("1/32", 0.125),
    ("1/8T", 1.0 / 3.0),
    ("1/16T", 1.0 / 6.0),
];
/// The grid with nothing chosen: 1/32.
pub const GRID_DEFAULT: usize = 4;

/// The editor's card on the board.
const CARD: parts::Place = (16.0, 40.0, 968.0, 396.0);
/// A level this low (dB) is not shown.
const HUSH_DB: f32 = -80.0;
/// What a block with no sound at all says of its level (dB).
const NONE_DB: f32 = -120.0;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// Factory, Mine.
    pub tabs: [Rect; 2],
    /// The library's tiles shown, by place (factory or the user's, as the tab says).
    pub tiles: [Rect; 8],
    pub save: Rect,
    pub grid: [Rect; 7],
    pub plot: Rect,
    /// The point strip's level, place and tension wells, and its six segment keys.
    pub level: Rect,
    pub at: Rect,
    pub tension: Rect,
    pub segments: [Rect; 6],
    pub depth: Rect,
    pub smooth: Rect,
    pub lengths: [Rect; 5],
    pub offset: Rect,
    pub out: Rect,
    /// The draw tools (ADR 0196): select, pencil, line, random.
    pub tools: [Rect; 4],
    /// What starts the cycle: Sync, Notes, Audio.
    pub triggers: [Rect; 3],
    pub thresh: Rect,
    /// Where *Audio* listens: always there, out of use in the other two.
    pub source: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            tabs: [n; 2],
            tiles: [n; 8],
            save: n,
            grid: [n; 7],
            plot: n,
            level: n,
            at: n,
            tension: n,
            segments: [n; 6],
            depth: n,
            smooth: n,
            lengths: [n; 5],
            offset: n,
            out: n,
            tools: [n; 4],
            triggers: [n; 3],
            thresh: n,
            source: n,
        }
    }
}

/// The unit's readings of this frame, all of one moment; nothing once they stop.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// The readings are of now.
    pub fresh: bool,
    /// Where the unit is — its place over the two cycles drawn (0 … 2) — and the level it
    /// gives there.
    pub head: Option<[f32; 2]>,
    /// Something is heard, in or out.
    pub heard: bool,
}

/// What the editor face remembers between frames.
#[derive(Debug)]
pub struct Editor {
    pub hits: Hits,
    pub sound: Sound,
    /// The unit now.
    pub now: Now,
    pulse: Pulse,
    /// The unit's count of blocks when it last told something.
    count: f32,
    /// The song's tempo.
    tempo: f32,
    /// The two lines.
    level: level::Level,
    /// The grid chosen (an index into [`GRIDS`]).
    pub grid: usize,
    /// The library's tab: the factory's (false) or the user's.
    pub mine: bool,
    /// The user's shapes, read when the tab opens or one is saved.
    pub user: Option<Vec<UserShape>>,
    /// The library's first row shown (it scrolls), and the wheel's turn towards the next.
    pub first: usize,
    roll: f32,
    /// The draw tool in use (ADR 0196): 0 select, 1 pencil, 2 line.
    pub tool: usize,
    /// The pencil's path or the line's ends being dragged: places over both cycles (0 … 2)
    /// and levels.
    pub stroke: Vec<[f32; 2]>,
    /// The random curves drawn so far: the next one's seed.
    pub seed: u32,
    /// Where *Audio* listens, as the host last said (refreshed when the project changes).
    key: Option<(u64, Option<KeySource>)>,
    buf: String,
    pts: Vec<Pos2>,
}

impl Default for Editor {
    fn default() -> Self {
        Editor {
            hits: Hits::default(),
            sound: Sound::default(),
            now: Now::default(),
            pulse: Pulse::default(),
            count: 0.0,
            tempo: 120.0,
            level: level::Level::default(),
            grid: GRID_DEFAULT,
            mine: false,
            user: None,
            first: 0,
            roll: 0.0,
            tool: 0,
            stroke: Vec::new(),
            seed: 0,
            key: None,
            buf: String::new(),
            pts: Vec::new(),
        }
    }
}

/// The beats one cycle lasts (its note value).
fn cycle_beats(host: &dyn FxHost) -> f32 {
    division_beats(host.spec().get("div")) as f32
}

impl Editor {
    /// Take this frame's readings, `t` the interface's clock (s): the picture whole is drawn
    /// from them. While another editor is the one being read, or once the audio stops, they
    /// are not of now and nothing is taken; bypassed, the picture is the one at rest.
    pub(super) fn hear(
        &mut self,
        host: &dyn FxHost,
        tel: &[f32; 64],
        fs: &FluctusSettings,
        t: f64,
    ) {
        let told = tel[tel::SAMPLE_RATE] > 0.0;
        let fresh = self.pulse.beat(told.then_some(tel[tel::BLOCKS]), t);
        let moved = tel[tel::BLOCKS] != self.count;
        self.count = tel[tel::BLOCKS];
        let song = host.transport();
        self.tempo = if fresh && tel[tel::TEMPO] > 0.0 {
            tel[tel::TEMPO]
        } else {
            (song.ticks_per_second * 60.0 / cantus_core::PPQ as f64).max(1.0) as f32
        };
        self.now = Now::default();
        if host.bypassed() == Some(true) {
            self.sound.clear();
            return;
        }
        if !fresh {
            return;
        }
        let cb = cycle_beats(host);
        let ph = tel[tel::PHASE_L].clamp(0.0, 0.9999);
        let sync = fs.trigger == Trigger::Sync;
        let (in_db, out_db) = (tel[tel::IN_PEAK], tel[tel::OUT_PEAK]);
        // The pairs go with the phase of a block just worked on, never with an old one; and
        // in silence (which is pairs too) the picture stays as last heard.
        if moved && in_db > NONE_DB {
            let cycle = sound::Cycle {
                phase: tel[tel::PHASE_L],
                span: self.span_ms(cb) * 1e-3 * host.sample_rate(),
                // Where a note or a hit starts the cycle again: the phase it starts at.
                start: (!sync).then_some(fs.offset),
                gain: cantus_dsp::math::db_to_gain(fs.out_db),
            };
            self.sound.feed(host.pairs(), cycle);
        }
        let side = if sync {
            // While the song plays, in the song's cycle.
            (tel[tel::PLAYING] > 0.5).then(|| {
                song.playing_at.map_or(0, |ticks| {
                    let per = f64::from(cb) * cantus_core::PPQ as f64;
                    side_of(ticks as f64 / per, fs.offset, ph)
                })
            })
        } else {
            // While something sounds: there is one cycle, the one last started.
            (in_db > NONE_DB).then_some(0)
        };
        self.now = Now {
            fresh: true,
            head: side.map(|cycle| [cycle as f32 + ph, tel[T_LEVEL]]),
            heard: in_db > HUSH_DB || out_db > HUSH_DB,
        };
    }

    /// Something of the picture still moves: frames wanted.
    pub fn live(&self) -> bool {
        self.now.fresh && (self.now.head.is_some() || self.now.heard)
    }

    /// A cycle of `cb` beats at the song's tempo, in ms.
    fn span_ms(&self, cb: f32) -> f32 {
        cb * 60_000.0 / self.tempo
    }
}

/// The points of the curve now, in place order: the shape they make.
pub fn shape_now(fs: &FluctusSettings) -> Vec<ShapePoint> {
    let (pts, n) = curve_points(fs);
    pts[..n]
        .iter()
        .map(|(_, p)| [p.x, p.y, p.tension, p.shape as f32])
        .collect()
}

/// Everything the editor face draws and reaches, in `body`.
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    fs: &FluctusSettings,
) {
    let m = Map::of(body);
    // The unit's accent, never the theme's modulation hue (round 32), at the board's scale.
    let s = modfx::body(s).scaled(m.k);
    let p = FluctusPal::pick(&FLUCTUS_ROOMS, &crate::kit::tokens::current());
    let pen = parts::Pen {
        s: &s,
        m: &m,
        p: &p,
    };
    let cb = cycle_beats(host);
    with_brush(&ui.painter_at(body), |b| {
        // The cloth, lit from above.
        b.rect(b.snap_rect(body), Fill::Solid(p.deck2));
        textures::lay(b, body, Tile::Cloth, p.deck1, 1.0);
        let (up, down) = if p.light { (0.20, 0.04) } else { (0.03, 0.22) };
        let light = Fill::V(with_alpha(p.white, up), with_alpha(p.black, down));
        b.rect(b.snap_rect(body), light);
        parts::card(b, pen, CARD);
    });
    shelf::shelf(host, &mut st.face, ui, pen, fs);
    strip::strip(host, st, ui, pen, fs, cb);
    glass::glass(host, st, ui, pen, fs, cb);
    controls::row(host, &mut st.face, ui, pen, cb);
}
