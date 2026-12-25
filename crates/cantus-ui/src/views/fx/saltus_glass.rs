//! Saltus's screen in **the leap** (round 51, the approved board
//! `docs/round51/faces3/saltus-A.png`, «El salto», and its Harmony, Octave and Pedal
//! boards): a vacuum-fluorescent glass, dark in every theme, with a keyboard across its
//! middle. The notes heard are lit on it; each voice's leap arcs from every note heard to
//! where it lands — over the keys going up, under them going down — in the voice's colour,
//! as thick as the voice is loud, and the voice is named on the glass beside its arcs. Each
//! side's largest leap fills its half, so a third reads as well as an octave. The modes are
//! the glass's pills; Harmony's source, key and scale are menus on it; Pedal adds the
//! pedal's travel from heel to toe under the keys.
//!
//! Every note on it is the unit's: the notes heard are its telemetry (the poly engine's
//! chord, `T_CHORD`, or the tracker's one note), held when the sound stops (ADR 0192); the
//! landings are the settings' law (the engine's own degree arithmetic in Harmony), or the
//! voices' shifts the unit sends where only it knows (Harmony on a MIDI melody). Before
//! anything has been heard the leaps start from A3, the HEARD readout empty.

use super::super::board::{Map, Words};
use super::super::host::FxHost;
use super::super::{controls, frame};
use super::words;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::SaltusInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::saltus::voice::degree_step;
use cantus_dsp::saltus::{HarmonySource, Mode, Path, SaltusSettings};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The glass on the board (x, y, w, h).
pub const GLASS: (f32, f32, f32, f32) = (309.0, 51.0, 930.0, 584.0);
/// The keyboard's top and height under the glass's top.
const KT: f32 = 254.0;
const KH: f32 = 112.0;
/// The note the leaps start from before one is heard: A3.
pub const START: f32 = 57.0;
/// The keyboards the boards draw: G2 … A5 (Octave: C1 … D4), moved by octaves to hold
/// what is played.
const SPAN: (i32, i32) = (43, 81);
const SPAN_OCTAVE: (i32, i32) = (24, 62);

fn black(m: i32) -> bool {
    matches!(m.rem_euclid(12), 1 | 3 | 6 | 8 | 10)
}

/// A keyboard from `lo` to `hi` (white keys at both ends) across the glass, on the board.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Keys {
    pub lo: i32,
    pub hi: i32,
    x0: f32,
    kw: f32,
    pub kt: f32,
    pub kh: f32,
}

impl Keys {
    pub fn new(lo: i32, hi: i32) -> Keys {
        let (gx, gy, gw, _) = GLASS;
        let whites = (lo..=hi).filter(|m| !black(*m)).count().max(1);
        Keys {
            lo,
            hi,
            x0: gx + 20.0,
            kw: (gw - 40.0) / whites as f32,
            kt: gy + KT,
            kh: KH,
        }
    }

    fn whites_before(&self, m: i32) -> f32 {
        (self.lo..m).filter(|x| !black(*x)).count() as f32
    }

    /// A note's centre along the keys (a pitch between keys: between their centres).
    pub fn cx(&self, m: f32) -> f32 {
        let lo = m.floor();
        if m != lo {
            let a = self.cx(lo);
            return a + (self.cx(lo + 1.0) - a) * (m - lo);
        }
        let m = m as i32;
        if black(m) {
            self.x0 + self.whites_before(m) * self.kw
        } else {
            self.x0 + (self.whites_before(m) + 0.5) * self.kw
        }
    }

    /// The board rect of key `m`.
    pub fn key(&self, m: i32) -> (f32, f32, f32, f32) {
        if black(m) {
            let bw = self.kw * 0.6;
            (
                self.cx(m as f32) - bw * 0.5,
                self.kt - 0.5,
                bw,
                self.kh * 0.62,
            )
        } else {
            let x = self.x0 + self.whites_before(m) * self.kw;
            (x + 1.0, self.kt, self.kw - 2.0, self.kh)
        }
    }

    /// The key's bottom edge.
    fn bottom(&self, m: i32) -> f32 {
        self.kt + if black(m) { self.kh * 0.62 } else { self.kh }
    }

    /// The note under board x (a black key answers before the white under it).
    pub fn note_at(&self, x: f32, y: f32) -> i32 {
        (self.lo..=self.hi)
            .filter(|m| black(*m))
            .find(|m| {
                let (kx, ky, kw, kh) = self.key(*m);
                x >= kx && x <= kx + kw && y >= ky && y <= ky + kh
            })
            .or_else(|| {
                (self.lo..=self.hi).filter(|m| !black(*m)).find(|m| {
                    let (kx, _, kw, _) = self.key(*m);
                    x < kx + kw + 1.0
                })
            })
            .unwrap_or(self.hi)
    }
}

/// The keyboard that holds `notes` (rounded): the board's own when it does, else moved by
/// octaves, else widened to them with a key to spare each side.
pub fn span(mode: Mode, notes: impl Iterator<Item = f32> + Clone) -> (i32, i32) {
    let base = if mode == Mode::Octave {
        SPAN_OCTAVE
    } else {
        SPAN
    };
    let lo = notes.clone().map(|n| n.round() as i32).min();
    let hi = notes.map(|n| n.round() as i32).max();
    let (Some(lo), Some(hi)) = (lo, hi) else {
        return base;
    };
    for s in [0, -12, 12, -24, 24, -36, 36, -48, 48] {
        let (a, b) = (base.0 + s, base.1 + s);
        if a < lo && b > hi && a >= 0 && b <= 127 {
            return (a, b);
        }
    }
    let mut a = (lo - 2).max(0);
    while black(a) {
        a -= 1;
    }
    let mut b = (hi + 2).min(127);
    while black(b) {
        b += 1;
    }
    (a, b)
}

/// Whose a voice is: its colour.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Who {
    /// Voice 1, the octave up, the pedal: chartreuse.
    One,
    /// Voice 2, the octaves down: lilac.
    Two,
}

/// A voice on the glass: whose, its title, its name and line, its leaps.
#[derive(Clone, Debug, PartialEq)]
pub struct Voice {
    pub who: Who,
    /// Its title's key («Voice 1», «Down»), and its legend's («Voice 1 lands»).
    pub title: &'static str,
    pub lands: &'static str,
    /// Its name («Octave up», «Off», «+7.8 st») and its line («+12 st»).
    pub name: String,
    pub line: String,
    /// Silent: its name in the screen's dim ink.
    pub off: bool,
    /// Each leap: from a note heard, to its landing, as loud as.
    pub moves: Vec<(f32, f32, f32)>,
    /// The parameter a dragged landing sets (Shift's intervals).
    pub key: Option<&'static str>,
    /// Where it would be named: (top, left).
    pub at: (bool, bool),
}

/// The pedal's travel under the keys: heel, toe, now (notes) and the pedal (0 … 1).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Travel {
    pub heel: f32,
    pub toe: f32,
    pub now: f32,
    pub pedal: f32,
    pub heel_st: f32,
    pub toe_st: f32,
}

/// What the glass shows, worked out from the settings and what the unit heard.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub mode: Mode,
    /// The notes heard (MIDI, fractional), and whether the unit heard them (else A3, the
    /// leaps' start before anything is heard).
    pub heard: Vec<f32>,
    pub live: bool,
    pub voices: Vec<Voice>,
    /// The pedal's whole travel, faint: (from, to).
    pub ghosts: Vec<(f32, f32)>,
    pub keys: Keys,
    /// Harmony: the pitch classes dotted on the keys, and the degrees counted from the note
    /// heard (the steps' notes).
    pub dots: u16,
    pub steps: Vec<i32>,
    pub travel: Option<Travel>,
}

/// The note of the scale `degrees` (pitch classes from `key`) nearest `n`, the lower on a
/// tie: where the engine counts a harmony's degrees from.
fn snap(n: i32, key: i32, degrees: &[u8]) -> i32 {
    (0..=6)
        .flat_map(|d| [n - d, n + d])
        .find(|m| degrees.contains(&((m - key).rem_euclid(12) as u8)))
        .unwrap_or(n)
}

/// The pitch classes held on MIDI, low to high.
fn classes(held: u16) -> Vec<u8> {
    (0..12u8).filter(|c| held & (1 << c) != 0).collect()
}

/// A note's name with its cents from the nearest key: «F4 −20 ct», «A3».
pub fn note_cents(m: f32, out: &mut String) {
    let r = m.round();
    words::note(r as i32, out);
    let ct = ((m - r) * 100.0).round() as i32;
    if ct != 0 {
        out.push(' ');
        words::signed(ct, out);
        out.push_str(" ct");
    }
}

/// `s` with its spaces unbreakable: a mono line set whole, as the board sets it (the kit
/// splits a value at its first space and sets the rest as a unit).
pub fn whole(s: &mut String) {
    if s.contains(' ') {
        *s = s.replace(' ', "\u{a0}");
    }
}

/// What the unit heard, for the glass.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Heard {
    pub notes: [f32; cantus_engine::fx::saltus::CHORD],
    pub n: usize,
    /// The whammy's pedal as followed, the voices' shifts now (Harmony on a melody), the
    /// pitch classes held on MIDI.
    pub pedal: f32,
    pub shifts: [Option<f32>; 2],
    pub held: u16,
}

impl Scene {
    /// The glass for settings `ss` and what was heard (`h.n == 0`: nothing yet).
    pub fn of(ss: &SaltusSettings, h: &Heard) -> Scene {
        let live = h.n > 0;
        let mut heard: Vec<f32> = if live {
            h.notes[..h.n].to_vec()
        } else {
            vec![START]
        };
        // Harmony, the octaves and the pedal on the mono engine move the one note.
        if cantus_dsp::saltus::path_of(ss) != Path::Poly {
            heard.truncate(1);
        }
        let mut sc = Scene {
            mode: ss.mode,
            heard,
            live,
            voices: Vec::new(),
            ghosts: Vec::new(),
            keys: Keys::new(SPAN.0, SPAN.1),
            dots: 0,
            steps: Vec::new(),
            travel: None,
        };
        match ss.mode {
            Mode::Shift => sc.shift(ss),
            Mode::Harmony => sc.harmony(ss, h),
            Mode::Octave => sc.octave(ss),
            Mode::Whammy => sc.pedal(ss, h),
        }
        let notes = sc
            .heard
            .iter()
            .copied()
            .chain(sc.voices.iter().flat_map(|v| v.moves.iter().map(|m| m.1)))
            .chain(sc.ghosts.iter().map(|g| g.1));
        let (lo, hi) = span(ss.mode, notes.collect::<Vec<_>>().into_iter());
        sc.keys = Keys::new(lo, hi);
        sc
    }

    fn shift(&mut self, ss: &SaltusSettings) {
        for i in 0..2 {
            let v = ss.voices[i];
            let iv = v.semitones + v.cents * 0.01;
            let off = v.level <= 0.0;
            let mut name = String::new();
            if off {
                name.push_str(frame::tr("saltus.d.off"));
            } else {
                words::interval(v.semitones as i32, &mut name);
            }
            let mut line = String::new();
            words::semitone_pill(v.semitones, &mut line);
            let ct = v.cents.round() as i32;
            if ct != 0 {
                line.push_str(" \u{b7} ");
                words::signed(ct, &mut line);
                line.push_str(" ct");
            }
            let moves = if off {
                Vec::new()
            } else {
                self.heard.iter().map(|&n| (n, n + iv, v.level)).collect()
            };
            self.voices.push(Voice {
                who: if i == 0 { Who::One } else { Who::Two },
                title: ["saltus.card.voice1", "saltus.card.voice2"][i],
                lands: ["face.saltus.v1_lands", "face.saltus.v2_lands"][i],
                name,
                line,
                off,
                moves,
                key: Some(cantus_engine::fx::saltus::VOICE_KEYS[i][0]),
                at: (iv >= 0.0, i == 0),
            });
        }
    }

    fn harmony(&mut self, ss: &SaltusSettings, h: &Heard) {
        let n = self.heard[0];
        let nr = n.round() as i32;
        let key = ss.key as i32 % 12;
        // The steps the degrees count on: the key's scale, or the chord held.
        let (base, degrees): (i32, Vec<u8>) = match ss.harmony_source {
            HarmonySource::Scale => (key, ss.scale.degrees().to_vec()),
            HarmonySource::Chord => (0, classes(h.held)),
            HarmonySource::Melody => (0, Vec::new()),
        };
        for c in 0..12u8 {
            if degrees.contains(&c) {
                self.dots |= 1 << ((i32::from(c) + base).rem_euclid(12));
            }
        }
        if !degrees.is_empty() {
            let from = snap(nr, base, &degrees);
            let (lo, hi) = (from - 13, from + 13);
            self.steps = (lo..=hi)
                .filter(|m| degrees.contains(&((m - base).rem_euclid(12) as u8)))
                .collect();
        }
        for i in 0..2 {
            let v = ss.voices[i];
            let off = v.level <= 0.0;
            let to = match ss.harmony_source {
                HarmonySource::Melody => h.shifts[i].map(|s| n + s),
                _ if degrees.is_empty() => None,
                _ => {
                    let m = snap(nr, base, &degrees);
                    let t = degree_step(m, v.degree, base, &degrees) - m + nr;
                    Some(n + (t - nr) as f32 + v.cents * 0.01)
                }
            };
            let mut name = String::new();
            let mut line = String::new();
            if off {
                name.push_str(frame::tr("saltus.d.off"));
            } else if ss.harmony_source == HarmonySource::Melody {
                name.push_str(frame::tr("saltus.d.melody_held"));
            } else {
                words::degrees(v.degree, &mut name);
            }
            if ss.harmony_source == HarmonySource::Melody {
                if let Some(t) = to {
                    words::note((t).round() as i32, &mut line);
                }
            } else {
                words::signed(v.degree, &mut line);
                line.push(' ');
                line.push_str(frame::tr("face.saltus.degrees_unit"));
                if let Some(t) = to {
                    line.push_str(" \u{b7} ");
                    words::note(t.round() as i32, &mut line);
                }
            }
            if ss.harmony_source == HarmonySource::Chord && degrees.is_empty() && !off {
                name.clear();
                name.push_str(frame::tr("saltus.d.nothing_held"));
            }
            let up = to.map_or(v.degree >= 0, |t| t >= n);
            self.voices.push(Voice {
                who: if i == 0 { Who::One } else { Who::Two },
                title: ["saltus.card.voice1", "saltus.card.voice2"][i],
                lands: ["face.saltus.v1_lands", "face.saltus.v2_lands"][i],
                name,
                line,
                off,
                moves: match to {
                    Some(t) if !off => vec![(n, t, v.level)],
                    _ => Vec::new(),
                },
                key: None,
                at: (up, i == 0),
            });
        }
    }

    fn octave(&mut self, ss: &SaltusSettings) {
        let up_off = ss.up1 <= 0.0;
        let mut up = Voice {
            who: Who::One,
            title: "face.saltus.up",
            lands: "face.saltus.up_lands",
            name: String::new(),
            line: String::new(),
            off: up_off,
            moves: Vec::new(),
            key: None,
            at: (true, true),
        };
        if up_off {
            up.name.push_str(frame::tr("saltus.d.off"));
        } else {
            words::interval(12, &mut up.name);
            up.moves = self.heard.iter().map(|&n| (n, n + 12.0, ss.up1)).collect();
        }
        words::semitone_pill(12.0, &mut up.line);
        let mut down = Voice {
            who: Who::Two,
            title: "face.saltus.down",
            lands: "face.saltus.down_lands",
            name: String::new(),
            line: String::new(),
            off: ss.sub1 <= 0.0 && ss.sub2 <= 0.0,
            moves: Vec::new(),
            key: None,
            at: (false, false),
        };
        for &n in &self.heard {
            if ss.sub1 > 0.0 {
                down.moves.push((n, n - 12.0, ss.sub1));
            }
            if ss.sub2 > 0.0 {
                down.moves.push((n, n - 24.0, ss.sub2));
            }
        }
        match (ss.sub1 > 0.0, ss.sub2 > 0.0) {
            (true, true) => {
                down.name.push_str(frame::tr("face.saltus.octaves_down"));
                down.line.push_str(frame::tr("face.saltus.both_down"));
            }
            (false, true) => {
                words::interval(-24, &mut down.name);
                words::semitone_pill(-24.0, &mut down.line);
            }
            (one, false) => {
                if one {
                    words::interval(-12, &mut down.name);
                } else {
                    down.name.push_str(frame::tr("saltus.d.off"));
                }
                words::semitone_pill(-12.0, &mut down.line);
            }
        }
        self.voices.push(up);
        self.voices.push(down);
    }

    fn pedal(&mut self, ss: &SaltusSettings, h: &Heard) {
        let g = h.pedal.clamp(0.0, 1.0);
        let iv = cantus_dsp::saltus::whammy_interval(ss, g);
        let n = self.heard[0];
        let level = ss.voices[0].level;
        let off = level <= 0.0;
        let mut name = String::new();
        words::fine_st(iv, &mut name);
        let mut line = String::new();
        note_cents(n + iv, &mut line);
        for st in [ss.toe, ss.heel] {
            if st != 0.0 && (st - iv).abs() > 0.05 && !self.ghosts.iter().any(|x| x.1 == n + st) {
                self.ghosts.push((n, n + st));
            }
        }
        self.travel = Some(Travel {
            heel: n + ss.heel,
            toe: n + ss.toe,
            now: n + iv,
            pedal: g,
            heel_st: ss.heel,
            toe_st: ss.toe,
        });
        self.voices.push(Voice {
            who: Who::One,
            title: "face.saltus.pedal_title",
            lands: "face.saltus.pedal_lands",
            name,
            line,
            off,
            moves: if off {
                Vec::new()
            } else {
                self.heard.iter().map(|&m| (m, m + iv, level)).collect()
            },
            key: None,
            at: (iv >= 0.0, true),
        });
    }
}

// ------------------------------------------------------------------ painting

/// How strong Night's bloom is: none in Slate and Paper, whole in Night.
pub fn bloom(p: &SaltusInk) -> f32 {
    (p.glow / 2.4).clamp(0.0, 1.0)
}

/// `words`' width on the board, in board points.
pub fn text_w(b: &Brush, s: &Style, m: &Map, words: &Words, src: Src<'_>) -> f32 {
    use crate::kit::text::{self as ktext, Elide, Face, Policy, Text};
    let grow = words.size / words.role.size();
    let k = m.tk * s.t.text_scale * grow;
    let extra = (words.spacing / words.size - words.role.tracking() / words.role.size()) * 1000.0;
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
    ktext::measure_face(b.ctx(), &t, k, face).x / m.k
}

/// A voice's colour and its bright twin.
pub fn colours(p: &SaltusInk, who: Who) -> (Color32, Color32) {
    match who {
        Who::One => (p.chart, p.chart_hi),
        Who::Two => (p.lilac, p.lilac_hi),
    }
}

/// Words at `size` in `color`, at weight `w`: the board's 600 is SemiBold; its 500 is set
/// Regular (the kit's Plex Sans Medium is its SemiBold, a step heavier than the board's).
pub fn sans(size: f32, color: Color32, w: Weight) -> Words {
    Words::new(size, color).weight(w)
}

/// The glass's window: a dark bezel, the glass, its faint mesh and one reflection across
/// its top.
pub fn bezel(b: &mut Brush, m: &Map, p: &SaltusInk) {
    let k = m.k;
    let (x, y, w, h) = GLASS;
    let outer = m.r(x - 5.0, y - 5.0, w + 10.0, h + 10.0);
    b.rrect_soft(
        outer.translate(vec2(2.0, 3.0) * k),
        11.0 * k,
        Fill::Solid(with_alpha(p.black, 0.45)),
        3.0 * k,
    );
    b.rrect(outer, 11.0 * k, Fill::V(p.bezel0, p.bezel1));
    let glass = m.r(x, y, w, h);
    b.rrect(glass, 8.0 * k, Fill::Solid(p.vfd));
    // The radial glow of the glass's middle (the board's radial ground).
    let c = m.p(x + w * 0.5, y + h * 0.45);
    b.radial(
        glass.shrink(2.0 * k),
        c,
        vec2(w * 0.8, h * 0.8) * k,
        &[(0.0, p.glass_mid), (1.0, p.vfd)],
        12,
    );
    mesh(b, m, p);
    b.rrect(
        m.r(x + 6.0, y + 3.0, w - 12.0, 26.0),
        6.0 * k,
        Fill::V(with_alpha(p.white, 0.045), with_alpha(p.white, 0.0)),
    );
    let yy = b.snap_mid(m.p(0.0, y + 48.0).y);
    b.hline(
        m.p(x + 12.0, 0.0).x,
        m.p(x + w - 12.0, 0.0).x,
        yy,
        k,
        p.vgrid,
    );
}

/// The VFD's faint mesh: a lattice of diamonds 6 points across, half-point lines of the
/// phosphor's green at 7 % (under a pixel, a pixel wide at the ink it would spread).
fn mesh(b: &mut Brush, m: &Map, p: &SaltusInk) {
    let k = m.k;
    let (x, y, w, h) = GLASS;
    let (x0, y0, x1, y1) = (x + 3.0, y + 3.0, x + w - 3.0, y + h - 3.0);
    let px = b.px();
    let (lw, a) = if 0.5 * k < px {
        (px, 0.07 * 0.5 * k / px)
    } else {
        (0.5 * k, 0.07)
    };
    let ink = with_alpha(p.mesh, a);
    // Lines x − y = c and x + y = c, every 6 points (the diamonds' corners on the grid).
    let mut c = (x0 - y1) - (x0 - y1).rem_euclid(6.0);
    while c <= x1 - y0 {
        let (xa, xb) = ((y0 + c).max(x0), (y1 + c).min(x1));
        if xb > xa {
            b.segment(m.p(xa, xa - c), m.p(xb, xb - c), lw, ink, false);
        }
        c += 6.0;
    }
    let mut c = (x0 + y0) - (x0 + y0).rem_euclid(6.0) + 3.0;
    while c <= x1 + y1 {
        let (xa, xb) = ((c - y1).max(x0), (c - y0).min(x1));
        if xb > xa {
            b.segment(m.p(xa, c - xa), m.p(xb, c - xb), lw, ink, false);
        }
        c += 6.0;
    }
}

/// A leap's room above the keys (and below them).
fn room(keys: &Keys) -> f32 {
    keys.kt - (GLASS.1 + 130.0)
}

/// Where a leap from `a` to `b` starts its arc (board y): over the keys or under them —
/// under the degrees' ruler in Harmony.
fn start_y(keys: &Keys, up: bool, mode: Mode) -> f32 {
    if up {
        keys.kt - 3.0
    } else if mode == Mode::Harmony {
        keys.kt + keys.kh + 44.0
    } else {
        keys.kt + keys.kh + 3.0
    }
}

/// How tall each semitone makes a leap on each side: the side's largest leap fills its half.
fn per(sc: &Scene, up: bool) -> f32 {
    let big = sc
        .voices
        .iter()
        .flat_map(|v| v.moves.iter())
        .map(|(a, b, _)| (*a, *b))
        .chain(sc.ghosts.iter().copied().filter(|_| up))
        .filter(|(a, b)| (b >= a) == up)
        .map(|(a, b)| (b - a).abs())
        .fold(1.0f32, f32::max);
    ((room(&sc.keys) / 0.75 - 40.0) / big).min(24.0)
}

/// A leap's points on the board, from `a` to `b`, `per` board points a semitone.
pub fn leap_points(sc: &Scene, a: f32, b: f32, per: f32) -> [(f32, f32); 41] {
    let up = b >= a;
    let k = &sc.keys;
    let (mut x0, mut x1) = (k.cx(a), k.cx(b));
    if (x1 - x0).abs() < 6.0 {
        // A unison still leaps: a small loop over its key.
        let d = if b >= a { 6.0 } else { -6.0 };
        x0 -= d;
        x1 = x0 + 2.0 * d;
    }
    let y0 = start_y(k, up, sc.mode);
    let h = 40.0 + per * (b - a).abs();
    let sg = if up { -1.0 } else { 1.0 };
    std::array::from_fn(|i| {
        let u = i as f32 / 40.0;
        let v = 1.0 - u;
        let bx = v * v * v * x0 + 3.0 * v * v * u * x0 + 3.0 * v * u * u * x1 + u * u * u * x1;
        (bx, y0 + sg * h * 3.0 * v * u)
    })
}

/// The keyboard, the notes heard and the landings lit, Harmony's scale dotted.
fn keyboard(b: &mut Brush, s: &Style, m: &Map, p: &SaltusInk, sc: &Scene, buf: &mut String) {
    let k = m.k;
    let keys = &sc.keys;
    // What lights each key: a landing in its voice's colour; a note heard over that.
    let mut lit: Vec<(i32, Color32, Color32, Color32)> = Vec::new();
    for v in &sc.voices {
        let (col, hi) = colours(p, v.who);
        for (_, to, _) in &v.moves {
            lit.push((to.round() as i32, mix(p.key_w, col, 0.32), col, hi));
        }
    }
    for n in &sc.heard {
        let (f, e, ink) = if sc.live {
            (p.chart, p.chart_hi, p.heard_ink)
        } else {
            (
                mix(p.key_w, p.chart, 0.14),
                with_alpha(p.chart, 0.55),
                p.chart,
            )
        };
        lit.push((n.round() as i32, f, e, ink));
    }
    let lit_of = |n: i32| lit.iter().rev().find(|l| l.0 == n).copied();
    let name = Words::new(11.5, p.vdim).mono();
    for n in (keys.lo..=keys.hi).filter(|n| !black(*n)) {
        let (x, y, w, h) = keys.key(n);
        let r = m.r(x, y, w, h);
        let l = lit_of(n);
        let (f, e) = l.map_or((p.key_w, p.key_w_edge), |l| (l.1, l.2));
        b.rrect(r, 3.0 * k, Fill::Solid(f));
        b.rrect_stroke(r, 3.0 * k, if l.is_some() { 1.2 } else { 1.0 } * k, e);
        let ink = match l {
            Some(l) => Some((l.3, 11.5)),
            None if n.rem_euclid(12) == 0 => Some((p.vdim, 11.0)),
            None => None,
        };
        if let Some((ink, size)) = ink {
            buf.clear();
            words::note(n, buf);
            // A lit key's name in the board's 600; the Cs left unlit in its 500.
            let mut wd = if l.is_some() { name.mono_semibold() } else { name };
            wd.color = ink;
            wd.size = size;
            wd.put(
                b,
                s,
                m,
                (x + w * 0.5, y + h - 10.0),
                keys.kw,
                Align2::CENTER_CENTER,
                Src::Str(buf),
            );
        }
    }
    for n in (keys.lo..=keys.hi).filter(|n| black(*n)) {
        let (x, y, w, h) = keys.key(n);
        let r = m.r(x, y, w, h);
        match lit_of(n) {
            Some(l) => {
                b.rrect(r, 2.5 * k, Fill::Solid(l.1));
                b.rrect_stroke(r, 2.5 * k, k, l.2);
                buf.clear();
                words::note(n, buf);
                // Named where the name fits the key («F#4»; Spanish's «Fa#4» may not: the
                // HEARD readout and the voices' lines name it then).
                let wd = Words::new(11.0, l.3).mono();
                if text_w(b, s, m, &wd, Src::Str(buf)) <= w - 2.0 {
                    wd.put(
                        b,
                        s,
                        m,
                        (x + w * 0.5, y + h - 8.0),
                        w + 10.0,
                        Align2::CENTER_CENTER,
                        Src::Str(buf),
                    );
                }
            }
            None => {
                b.rrect(r, 2.5 * k, Fill::Solid(p.key_b));
                b.rrect_stroke(r, 2.5 * k, k, p.black);
                let yy = m.p(0.0, y + h - 3.0).y;
                b.hline(
                    m.p(x + 2.5, 0.0).x,
                    m.p(x + w - 2.5, 0.0).x,
                    yy,
                    1.2 * k,
                    p.key_w_edge,
                );
            }
        }
    }
    // Harmony: the scale (or the chord held) dotted on its keys.
    if sc.dots != 0 {
        for n in keys.lo..=keys.hi {
            if sc.dots & (1 << n.rem_euclid(12)) != 0 && lit_of(n).is_none() {
                let y = keys.bottom(n) - if black(n) { 10.0 } else { 26.0 };
                b.circle(m.p(keys.cx(n as f32), y), 2.6 * k, Fill::Solid(p.vdim));
            }
        }
    }
}

/// The leaps, the pedal's faint travel, their ends' dots; bloomed in Night.
fn leaps(b: &mut Brush, m: &Map, p: &SaltusInk, sc: &Scene) {
    let k = m.k;
    let glow = bloom(p);
    let (up_per, down_per) = (per(sc, true), per(sc, false));
    for (a, z) in &sc.ghosts {
        let pts = leap_points(sc, *a, *z, if z >= a { up_per } else { down_per });
        let pts: Vec<Pos2> = pts.iter().map(|(x, y)| m.p(*x, *y)).collect();
        b.dashed(&pts, 1.2 * k, with_alpha(p.chart, 0.45), 3.0 * k, 5.0 * k);
    }
    for v in &sc.voices {
        let (col, _) = colours(p, v.who);
        for (a, z, lvl) in &v.moves {
            let pts = leap_points(sc, *a, *z, if z >= a { up_per } else { down_per });
            let pts: Vec<Pos2> = pts.iter().map(|(x, y)| m.p(*x, *y)).collect();
            let w = (1.6 + 4.0 * lvl.clamp(0.0, 1.0)) * k;
            if glow > 0.0 {
                b.glow_polyline(&pts, w, col, with_alpha(col, 0.4 * glow), 3.0 * glow * k);
            } else {
                b.polyline(&pts, w, col);
            }
            b.circle(pts[0], 3.2 * k, Fill::Solid(col));
            b.circle(pts[40], 3.2 * k, Fill::Solid(p.vfd));
            b.circle_stroke(pts[40], 3.2 * k, 2.0 * k, col);
        }
    }
}

/// Where each voice is named (board: x, title's baseline, anchored left): the place it
/// would take, else the first free of the others — never over a leap, never two in one.
fn caption_places(sc: &Scene, widths: &[f32]) -> Vec<(f32, f32, bool)> {
    let (gx, gy, gw, gh) = GLASS;
    let (up_per, down_per) = (per(sc, true), per(sc, false));
    let arcs: Vec<(f32, f32)> = sc
        .voices
        .iter()
        .flat_map(|v| v.moves.iter())
        .map(|(a, z, _)| (*a, *z))
        .chain(sc.ghosts.iter().copied())
        .flat_map(|(a, z)| leap_points(sc, a, z, if z >= a { up_per } else { down_per }))
        .collect();
    let slot = |top: bool, left: bool, w: f32| {
        let y = if top { gy + 94.0 } else { gy + gh - 92.0 };
        let x = if left { gx + 26.0 } else { gx + gw - 26.0 - w };
        (x, y, left)
    };
    let free = |(x, y, _): (f32, f32, bool), w: f32| {
        !arcs
            .iter()
            .any(|(ax, ay)| *ax > x - 8.0 && *ax < x + w + 8.0 && *ay > y - 20.0 && *ay < y + 52.0)
    };
    // Harmony's menus stand in the glass's bottom right.
    let blocked = |top: bool, left: bool| sc.mode == Mode::Harmony && !top && !left;
    let mut taken: Vec<(bool, bool)> = Vec::new();
    let mut out = Vec::new();
    for (v, w) in sc.voices.iter().zip(widths) {
        let (top, left) = v.at;
        let order = [(top, left), (top, !left), (!top, left), (!top, !left)];
        let pick = order
            .iter()
            .copied()
            .filter(|o| !taken.contains(o) && !blocked(o.0, o.1))
            .find(|o| free(slot(o.0, o.1, *w), *w))
            .or_else(|| {
                order
                    .iter()
                    .copied()
                    .find(|o| !taken.contains(o) && !blocked(o.0, o.1))
            })
            .unwrap_or((top, left));
        taken.push(pick);
        out.push(slot(pick.0, pick.1, *w));
    }
    out
}

/// Each voice named on the glass, beside its leaps: whose, what interval, where.
fn captions(b: &mut Brush, s: &Style, m: &Map, p: &SaltusInk, sc: &Scene) {
    let title = |col| sans(12.0, col, Weight::SemiBold).caps(12.0 * 0.16);
    let name = |col| sans(19.0, col, Weight::SemiBold);
    let line = Words::new(12.0, p.vink).mono();
    let lines: Vec<String> = sc
        .voices
        .iter()
        .map(|v| {
            let mut l = v.line.clone();
            whole(&mut l);
            l
        })
        .collect();
    let widths: Vec<f32> = sc
        .voices
        .iter()
        .map(|v| {
            let (col, _) = colours(p, v.who);
            text_w(b, s, m, &title(col), Src::Key(v.title)).max(text_w(
                b,
                s,
                m,
                &name(col),
                Src::Str(&v.name),
            ))
        })
        .zip(&lines)
        .map(|(w, l)| w.max(text_w(b, s, m, &line, Src::Str(l))))
        .collect();
    for (((v, (x, y, left)), w), l) in sc
        .voices
        .iter()
        .zip(caption_places(sc, &widths))
        .zip(&widths)
        .zip(&lines)
    {
        let (col, _) = colours(p, v.who);
        let (ax, align) = if left {
            (x, Align2::LEFT_CENTER)
        } else {
            (x + w, Align2::RIGHT_CENTER)
        };
        let box_w = w + 40.0;
        title(col).put(b, s, m, (ax, y), box_w, align, Src::Key(v.title));
        let ink = if v.off { p.vdim } else { col };
        name(ink).put(b, s, m, (ax, y + 24.0), box_w, align, Src::Str(&v.name));
        line.put(b, s, m, (ax, y + 44.0), box_w, align, Src::Str(l));
    }
}

/// Harmony's ruler: the degrees counted from the note heard, under the keys.
fn ruler(b: &mut Brush, s: &Style, m: &Map, p: &SaltusInk, sc: &Scene, buf: &mut String) {
    if sc.mode != Mode::Harmony || sc.steps.is_empty() {
        return;
    }
    let (gx, _, _, _) = GLASS;
    let keys = &sc.keys;
    let y = keys.kt + keys.kh + 30.0;
    sans(11.0, p.vdim, Weight::SemiBold).caps(11.0 * 0.12).put(
        b,
        s,
        m,
        (gx + 26.0, y),
        90.0,
        Align2::LEFT_CENTER,
        Src::Key("face.saltus.degrees_ruler"),
    );
    let n = sc.heard[0].round() as i32;
    let Some(i0) = sc
        .steps
        .iter()
        .position(|m| *m >= n)
        .filter(|i| sc.steps[*i] == n)
        .or_else(|| sc.steps.iter().position(|m| *m >= n))
    else {
        return;
    };
    for (j, st) in sc.steps.iter().enumerate() {
        let d = j as i32 - i0 as i32;
        let x = keys.cx(*st as f32);
        if d.abs() > 7 || x < gx + 110.0 || *st < keys.lo || *st > keys.hi {
            continue;
        }
        let lands = sc
            .voices
            .iter()
            .find(|v| v.moves.iter().any(|mv| mv.1.round() as i32 == *st));
        let (col, size) = match lands {
            Some(v) => (colours(p, v.who).0, 12.0),
            None if d == 0 => (p.chart, 12.0),
            None => (p.vdim, 11.0),
        };
        buf.clear();
        words::signed(d, buf);
        // A landing note and the note heard in the board's 600; the other degrees its 500.
        let digits = if lands.is_some() || d == 0 {
            Words::new(size, col).mono_semibold()
        } else {
            Words::new(size, col).mono()
        };
        digits.put(
            b,
            s,
            m,
            (x, y),
            30.0,
            Align2::CENTER_CENTER,
            Src::Str(buf),
        );
    }
}

/// The pedal's travel under the keys: heel to toe, lit as far as it is pressed.
fn travel(b: &mut Brush, s: &Style, m: &Map, p: &SaltusInk, sc: &Scene, buf: &mut String) {
    let Some(t) = sc.travel else {
        return;
    };
    let k = m.k;
    let keys = &sc.keys;
    let ty = keys.kt + keys.kh + 40.0;
    let (xa, xb, xp) = (keys.cx(t.heel), keys.cx(t.toe), keys.cx(t.now));
    let y = m.p(0.0, ty).y;
    b.segment(m.p(xa, ty), m.p(xb, ty), 2.0 * k, p.vdim, true);
    b.segment(m.p(xa, ty), m.p(xp, ty), 4.0 * k, p.chart, true);
    b.circle(m.p(xp, ty), 6.0 * k, Fill::Solid(p.chart_hi));
    let label = sans(11.0, p.vdim, Weight::SemiBold).caps(11.0 * 0.08);
    for (x, key, st) in [
        (xa, "face.saltus.heel_at", t.heel_st),
        (xb, "face.saltus.toe_at", t.toe_st),
    ] {
        b.segment(
            pos2(m.p(x, 0.0).x, y - 6.0 * k),
            pos2(m.p(x, 0.0).x, y + 6.0 * k),
            1.4 * k,
            p.vdim,
            false,
        );
        buf.clear();
        buf.push_str(frame::tr(key));
        buf.push_str(" \u{b7} ");
        words::semitone_pill(st, buf);
        label.put(
            b,
            s,
            m,
            (x, ty + 24.0),
            160.0,
            Align2::CENTER_CENTER,
            Src::Str(buf),
        );
    }
    buf.clear();
    let _ = write!(buf, "{:.0}\u{a0}%", t.pedal * 100.0);
    let near = (xp - xa).abs() < 64.0 || (xp - xb).abs() < 64.0;
    let py = if near { ty - 16.0 } else { ty + 24.0 };
    Words::new(12.0, p.chart_hi).mono_semibold().put(
        b,
        s,
        m,
        (xp, py),
        80.0,
        Align2::CENTER_CENTER,
        Src::Str(buf),
    );
}

/// The legend at the glass's foot: what each lit key means; and at its right, what the
/// engine running does and costs (none in Harmony, whose menus stand there).
fn legend(b: &mut Brush, s: &Style, m: &Map, p: &SaltusInk, sc: &Scene, tail: &str) {
    let k = m.k;
    let (gx, gy, gw, gh) = GLASS;
    let ly = gy + gh - 22.0;
    let mut lx = gx + 26.0;
    let word = sans(11.5, p.vink, Weight::Regular);
    let mut items: Vec<(Color32, Color32, &'static str)> =
        vec![(p.chart, p.chart, "face.saltus.heard_key")];
    for v in &sc.voices {
        if !v.moves.is_empty() {
            let (col, _) = colours(p, v.who);
            items.push((col, mix(p.key_w, col, 0.32), v.lands));
        }
    }
    for (col, fill, key) in items {
        let r = m.r(lx, ly - 10.0, 14.0, 12.0);
        b.rrect(r, 2.0 * k, Fill::Solid(fill));
        b.rrect_stroke(r, 2.0 * k, 1.2 * k, col);
        let w = text_w(b, s, m, &word, Src::Key(key));
        word.put(
            b,
            s,
            m,
            (lx + 20.0, ly - 4.0),
            w + 8.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        lx += 20.0 + w + 22.0;
    }
    if !tail.is_empty() {
        sans(11.5, p.vdim, Weight::Regular).put(
            b,
            s,
            m,
            (gx + gw - 26.0, ly - 4.0),
            gw * 0.5,
            Align2::RIGHT_CENTER,
            Src::Str(tail),
        );
    }
}

/// HEARD and the notes, at the glass's top right.
fn heard(b: &mut Brush, s: &Style, m: &Map, p: &SaltusInk, sc: &Scene, buf: &mut String) {
    let (gx, gy, gw, _) = GLASS;
    buf.clear();
    if sc.live {
        for (i, n) in sc.heard.iter().enumerate() {
            if i > 0 {
                buf.push_str(" \u{b7} ");
            }
            words::note(n.round() as i32, buf);
        }
    } else {
        buf.push('\u{2014}');
    }
    whole(buf);
    let value = Words::new(13.0, p.chart_hi).mono_semibold();
    let x = gx + gw - 18.0;
    let w = text_w(b, s, m, &value, Src::Str(buf));
    value.put(
        b,
        s,
        m,
        (x, gy + 30.0),
        w + 10.0,
        Align2::RIGHT_CENTER,
        Src::Str(buf),
    );
    sans(11.0, p.vdim, Weight::SemiBold).caps(11.0 * 0.12).put(
        b,
        s,
        m,
        (x - w - 10.0, gy + 30.0),
        90.0,
        Align2::RIGHT_CENTER,
        Src::Key("saltus.d.heard"),
    );
}

/// The glass's picture: its window, the keys, the leaps, the voices' names, the legend.
#[allow(clippy::too_many_arguments)]
pub fn paint(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SaltusInk,
    sc: &Scene,
    tail: &str,
    buf: &mut String,
) {
    bezel(b, m, p);
    keyboard(b, s, m, p, sc, buf);
    ruler(b, s, m, p, sc, buf);
    leaps(b, m, p, sc);
    travel(b, s, m, p, sc, buf);
    captions(b, s, m, p, sc);
    legend(b, s, m, p, sc, tail);
    heard(b, s, m, p, sc, buf);
}

/// What each mode does, in a line beside the pills.
pub const EXPLAIN: [&str; 4] = [
    "face.saltus.explain.0",
    "face.saltus.explain.1",
    "face.saltus.explain.2",
    "face.saltus.explain.3",
];

/// The modes, the glass's pills: a click chooses one (its menu learns the mode). Returns
/// each pill's rect.
pub fn modes(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SaltusInk,
) -> [Rect; 4] {
    let k = m.k;
    let (gx, gy, _, _) = GLASS;
    let now = host.spec().get("mode").round().clamp(0.0, 3.0) as usize;
    let name = frame::tr("fx.saltus.mode");
    let word = sans(12.0, p.vdim, Weight::SemiBold);
    let mut mx = gx + 16.0;
    let mut out = [Rect::NOTHING; 4];
    for (i, key) in words::MODES.iter().enumerate() {
        let pw = with_brush(ui.painter(), |b| text_w(b, s, m, &word, Src::Key(key))) + 30.0;
        let r = m.r(mx, gy + 12.0, pw, 26.0);
        out[i] = r;
        let on = i == now;
        let resp = ui.interact(r, ui.id().with(("saltus-mode", i)), Sense::click());
        let label = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, label)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            if on {
                b.rrect(r, 13.0 * k, Fill::Solid(with_alpha(p.chart, 0.16)));
                b.rrect_stroke(r, 13.0 * k, 1.3 * k, p.chart);
            } else if st.hovered {
                b.rrect_stroke(r, 13.0 * k, k, with_alpha(p.chart, 0.45));
            }
            let ink = if on {
                p.chart_hi
            } else if st.hovered {
                p.vink
            } else {
                p.vdim
            };
            let mut w = word;
            w.color = ink;
            w.put(
                b,
                s,
                m,
                (mx + pw * 0.5, gy + 30.0),
                pw,
                Align2::CENTER_CENTER,
                Src::Key(key),
            );
            if st.focused {
                crate::kit::focus_ring(b, r, 13.0 * k, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, "mode", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("mode", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), label, frame::tr("saltus.d.mode_tip"), Caps::NONE);
        }
        mx += pw + 8.0;
    }
    with_brush(ui.painter(), |b| {
        sans(11.5, p.vdim, Weight::Regular).put(
            b,
            s,
            m,
            (mx + 10.0, gy + 30.0),
            460.0,
            Align2::LEFT_CENTER,
            Src::Key(EXPLAIN[now]),
        );
    });
    out
}

/// A menu on the glass at board rect `r` with its caption over it: the value and a caret,
/// a click opens its list (kept open by `id`). Returns its response and whether it is open.
#[allow(clippy::too_many_arguments)]
fn chip(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SaltusInk,
    r: (f32, f32, f32, f32),
    caption: &'static str,
    value: &str,
    id: egui::Id,
    enabled: bool,
) -> (egui::Response, bool) {
    let k = m.k;
    let (x, y, w, h) = r;
    let rect = m.r(x, y, w, h);
    let resp = ui.interact(
        rect,
        id,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false) && enabled;
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(open_id, open));
    }
    let st = State::of(&resp, open);
    with_brush(ui.painter(), |b| {
        sans(11.0, p.vdim, Weight::SemiBold).caps(11.0 * 0.10).put(
            b,
            s,
            m,
            (x, y - 8.0),
            w + 40.0,
            Align2::LEFT_CENTER,
            Src::Key(caption),
        );
        let edge = if st.hovered || open { p.chart } else { p.vdim };
        b.rrect(rect, 14.0 * k, Fill::Solid(mix(p.vfd, p.chart, 0.08)));
        b.rrect_stroke(
            rect,
            14.0 * k,
            k,
            if enabled {
                edge
            } else {
                with_alpha(p.vdim, 0.5)
            },
        );
        let ink = if enabled { p.vink } else { p.vdim };
        sans(12.0, ink, Weight::SemiBold).put(
            b,
            s,
            m,
            (x + 14.0, y + 19.0),
            w - 40.0,
            Align2::LEFT_CENTER,
            Src::Str(value),
        );
        let (ax, ay) = (x + w - 16.0, y + 14.0);
        b.polygon(
            &[
                m.p(ax - 4.5, ay - 2.0),
                m.p(ax + 4.5, ay - 2.0),
                m.p(ax, ay + 3.5),
            ],
            ink,
        );
        if st.focused {
            crate::kit::focus_ring(b, rect, 14.0 * k, s);
        }
    });
    (resp, open)
}

/// Where each of Harmony's menus was drawn (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Chips {
    pub hsrc: Rect,
    pub key: Rect,
    pub scale: Rect,
    pub notes: Rect,
}

impl Default for Chips {
    fn default() -> Self {
        Chips {
            hsrc: Rect::NOTHING,
            key: Rect::NOTHING,
            scale: Rect::NOTHING,
            notes: Rect::NOTHING,
        }
    }
}

/// A stepped parameter's menu chip: its list of `names`, the chosen one checked.
#[allow(clippy::too_many_arguments)]
fn stepped_chip(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SaltusInk,
    r: (f32, f32, f32, f32),
    caption: &'static str,
    key: &'static str,
    names: &[&'static str],
    tip: &'static str,
) -> Rect {
    let now = (host.spec().get(key).round().max(0.0) as usize).min(names.len() - 1);
    let id = ui.id().with(("saltus-chip", key));
    let (resp, open) = chip(ui, s, m, p, r, caption, frame::tr(names[now]), id, true);
    let name = host
        .spec()
        .param(key)
        .map_or("", |i| frame::tr(i.label_key));
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if learnt {
        ui.data_mut(|d| d.insert_temp(id.with("open"), false));
    } else if open {
        let items: Vec<crate::kit::menu::Item<'_>> = names
            .iter()
            .enumerate()
            .map(|(i, n)| frame::radio(Src::Key(n), i == now))
            .collect();
        let at = controls::Anchor {
            at: resp.rect.left_bottom(),
            field: resp.rect,
        };
        if let Some(i) = controls::list(ui, s, id, at, r.2.max(150.0), &items) {
            if i != now {
                host.set(key, i as f32, None);
            }
        }
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr(tip), Caps::NONE);
    }
    resp.rect
}

/// The track whose notes Saltus hears, as a chip (in Cantus; in another host the notes
/// come from its note input and the chip says so, greyed).
#[allow(clippy::too_many_arguments)]
pub fn notes_chip(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SaltusInk,
    r: (f32, f32, f32, f32),
    enabled: bool,
    pill: bool,
) -> Rect {
    use cantus_core::{Command, TrackId};
    let id = ui.id().with("saltus-notes-from");
    let Some((app, strip, effect)) = host.daw() else {
        let (resp, _) = if pill {
            plate_menu(ui, s, m, p, r, frame::tr("saltus.midi_host"), id, false)
        } else {
            chip(
                ui,
                s,
                m,
                p,
                r,
                "face.saltus.notes_from",
                frame::tr("saltus.midi_host"),
                id,
                false,
            )
        };
        return resp.rect;
    };
    let current = app
        .project()
        .effect(strip, effect)
        .and_then(|e| e.midi_from);
    let name = current
        .and_then(|t| app.project().track(t))
        .map(|t| t.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| frame::tr("saltus.midi_none").to_string());
    let (resp, open) = if pill {
        plate_menu(ui, s, m, p, r, &name, id, enabled)
    } else {
        chip(ui, s, m, p, r, "face.saltus.notes_from", &name, id, enabled)
    };
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("face.saltus.notes_from"),
            frame::tr(if enabled {
                "saltus.midi_tip"
            } else {
                "face.saltus.notes_why"
            }),
            Caps::NONE,
        );
    }
    if open && enabled {
        let tracks: Vec<(TrackId, String)> = app
            .project()
            .tracks
            .iter()
            .map(|t| (t.id, t.name.clone()))
            .collect();
        let mut items = vec![frame::radio(
            Src::Key("saltus.midi_none"),
            current.is_none(),
        )];
        items.extend(
            tracks
                .iter()
                .map(|(t, n)| frame::radio(Src::Str(n), current == Some(*t))),
        );
        let at = controls::Anchor {
            at: resp.rect.left_bottom(),
            field: resp.rect,
        };
        if let Some(i) = controls::list(ui, s, id, at, r.2.max(180.0), &items) {
            let source = if i == 0 { None } else { Some(tracks[i - 1].0) };
            if source != current {
                app.exec(Command::SetEffectMidiSource {
                    strip,
                    effect,
                    source,
                });
            }
        }
    }
    resp.rect
}

/// A menu on the plate (the Pedal's «Notes from»): a pill trough with the value and a
/// caret; greyed while it does nothing. Returns its response and whether it is open.
#[allow(clippy::too_many_arguments)]
pub fn plate_menu(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SaltusInk,
    r: (f32, f32, f32, f32),
    value: &str,
    id: egui::Id,
    enabled: bool,
) -> (egui::Response, bool) {
    let k = m.k;
    let (x, y, w, h) = r;
    let rect = m.r(x, y, w, h);
    let resp = ui.interact(
        rect,
        id,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false) && enabled;
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(open_id, open));
    }
    let st = State::of(&resp, open);
    with_brush(ui.painter(), |b| {
        let fade = |c: Color32| if enabled { c } else { mix(c, p.plate1, 0.4) };
        b.rrect(rect, h * 0.5 * k, Fill::Solid(fade(p.pill)));
        let edge = if enabled && (st.hovered || open) {
            p.c1
        } else {
            p.pill_edge
        };
        b.rrect_stroke(rect, h * 0.5 * k, k, fade(edge));
        let ink = if enabled { p.label } else { p.dim };
        sans(12.0, ink, Weight::Regular).put(
            b,
            s,
            m,
            (x + 14.0, y + h * 0.5 + 4.0),
            w - 40.0,
            Align2::LEFT_CENTER,
            Src::Str(value),
        );
        if enabled {
            let (ax, ay) = (x + w - 16.0, y + h * 0.5);
            b.polygon(
                &[
                    m.p(ax - 4.5, ay - 2.0),
                    m.p(ax + 4.5, ay - 2.0),
                    m.p(ax, ay + 3.5),
                ],
                ink,
            );
        }
        if st.focused {
            crate::kit::focus_ring(b, rect, h * 0.5 * k, s);
        }
    });
    (resp, open)
}

/// Harmony's menus on the glass, right of the legend: where its degrees are counted, and
/// the key and scale (or, counting in what MIDI holds, the track it hears).
pub fn chips(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SaltusInk,
    ss: &SaltusSettings,
) -> Chips {
    let mut out = Chips::default();
    if ss.mode != Mode::Harmony {
        return out;
    }
    let (gx, gy, gw, gh) = GLASS;
    let ly = gy + gh - 22.0;
    let (y, h) = (ly - 32.0, 28.0);
    let value = sans(12.0, p.vink, Weight::SemiBold);
    let width = |ui: &egui::Ui, src: Src<'_>, board: f32| {
        with_brush(ui.painter(), |b| text_w(b, s, m, &value, src)).max(board - 40.0) + 40.0
    };
    let mut x = gx + gw - 26.0;
    if ss.harmony_source == HarmonySource::Scale {
        let ws = width(ui, Src::Key(words::SCALES[ss.scale as usize]), 104.0);
        x -= ws;
        out.scale = stepped_chip(
            host,
            ui,
            s,
            m,
            p,
            (x, y, ws, h),
            "saltus.l.scale",
            "scale",
            &words::SCALES,
            "face.saltus.scale_tip",
        );
        let wk = width(ui, Src::Key(words::KEYS[ss.key as usize % 12]), 76.0);
        x -= wk + 12.0;
        out.key = stepped_chip(
            host,
            ui,
            s,
            m,
            p,
            (x, y, wk, h),
            "saltus.l.key",
            "key",
            &words::KEYS,
            "face.saltus.key_tip",
        );
    } else {
        let wn = 190.0;
        x -= wn;
        out.notes = notes_chip(host, ui, s, m, p, (x, y, wn, h), true, false);
    }
    let wh = width(ui, Src::Key(words::HSRC[ss.harmony_source as usize]), 160.0);
    x -= wh + 12.0;
    out.hsrc = stepped_chip(
        host,
        ui,
        s,
        m,
        p,
        (x, y, wh, h),
        "saltus.l.counts",
        "hsrc",
        &words::HSRC,
        "face.saltus.hsrc_tip",
    );
    out
}

/// Shift's landings: drag one to another key and the voice's interval goes there (one
/// undo step per drag); the glass's help line says so. `drag` is the voice held.
pub fn drag(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    m: &Map,
    sc: &Scene,
    held: &mut Option<usize>,
    glass: Rect,
) {
    let g = ui.interact(glass, ui.id().with("saltus-leap"), Sense::click_and_drag());
    let pointer = g.interact_pointer_pos().or(g.hover_pos());
    let board = |q: Pos2| {
        let o = m.p(0.0, 0.0);
        ((q.x - o.x) / m.k, (q.y - o.y) / m.k)
    };
    let (up_per, down_per) = (per(sc, true), per(sc, false));
    if g.drag_started() {
        // Where the press began, not where the drag was recognised: a quick drag starts
        // on the ring it was meant for.
        let origin = ui.input(|i| i.pointer.press_origin()).or(pointer);
        if let Some(q) = origin {
            let (bx, by) = board(q);
            *held = sc
                .voices
                .iter()
                .enumerate()
                .filter(|(_, v)| v.key.is_some())
                .flat_map(|(i, v)| v.moves.iter().map(move |mv| (i, mv)))
                .map(|(i, (a, z, _))| {
                    let pts = leap_points(sc, *a, *z, if z >= a { up_per } else { down_per });
                    let (x, y) = pts[40];
                    (i, (x - bx).hypot(y - by))
                })
                .filter(|(_, d)| *d < 16.0)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i);
        }
    }
    if let (Some(i), Some(q)) = (*held, pointer) {
        if g.dragged() {
            if let Some(key) = sc.voices.get(i).and_then(|v| v.key) {
                let (bx, _) = board(q);
                let to = sc.keys.note_at(bx, sc.keys.kt + sc.keys.kh * 0.8);
                let st = (to - sc.heard[0].round() as i32).clamp(-24, 24) as f32;
                if st != host.spec().get(key) {
                    host.set(key, st, Some(key));
                }
            }
        }
    }
    if g.drag_stopped() && held.take().is_some() {
        host.end_gesture();
    }
    if g.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("saltus.d.leap_tip"),
            if sc.mode == Mode::Shift {
                frame::tr("saltus.d.leap_how")
            } else {
                ""
            },
            Caps::NONE,
        );
    }
}
