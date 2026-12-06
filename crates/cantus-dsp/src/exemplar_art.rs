//! r42:strings-rec — how a note is played (ADR 0158): its **articulation** and **bow**, and
//! the **continuous controller crossfade** between dynamic layers.
//!
//! - **Articulation.** A zone may say which articulation it plays ([`ZoneParams::art`]: an
//!   articulation's code, `cantus_core::note_art::Articulation`'s index + 1). A note that
//!   names one ([`Exemplar::note_art`], handed just before its note-on) plays the zones of
//!   it — or of the nearest one the instrument has on that key ([`FALLBACK`]: a staccato
//!   where only a spiccato was recorded) — whatever keyswitch is in force; zones without an
//!   articulation always play. A note that names none plays as it always did: the keyswitch
//!   in force chooses (SFZ `sw_last`), so a key-switched instrument is played both ways.
//! - **Bow.** A zone may be a down- or an up-bow recording ([`ZoneParams::bow`]). A note's
//!   bow is its own when it names one; otherwise the bow turns at each new note while the
//!   instrument sounds, and starts down after a silence (as a player does), and a legato note
//!   keeps the bow it slurs from. A bow the key has no recording of plays the other.
//! - **Controller crossfade.** A zone may fade in and out across a controller's ranges (SFZ
//!   `xfin_loccN`/`xfin_hiccN`/`xfout_loccN`/`xfout_hiccN`, `xf_cccurve`): its gain follows
//!   the controller **continuously** while the note sounds, ramped sample by sample — never a
//!   switch between layers at thresholds (the design ADR 0158 holds to; Fable Sounds' US
//!   7,915,514 claims the stepped switch). Equal power by default: the squares of two layers
//!   crossfaded over one range sum to 1, so the level follows the layers' own loudness.
//!
//! Allocation-free: everything here runs on the audio thread at a note-on or a control step.

use super::*;
use crate::exemplar::voice::CONTROL; // r45:roll
use crate::math; // r45:roll

/// Articulation codes, as [`ZoneParams::art`] and [`Exemplar::note_art`] hold them
/// (`cantus_core::note_art::Articulation::ALL`'s order + 1; append only).
pub const SUSTAIN: u8 = 1;
pub const LEGATO: u8 = 2;
pub const STACCATO: u8 = 3;
pub const SPICCATO: u8 = 4;
pub const PIZZICATO: u8 = 5;
pub const TREMOLO: u8 = 6;
/// Bow codes ([`ZoneParams::bow`]).
pub const DOWN: u8 = 1;
pub const UP: u8 = 2;

/// For each articulation (by code − 1), the ones played in its place, nearest first, when
/// the key has no zone of it.
pub const FALLBACK: [[u8; 3]; 6] = [
    [SUSTAIN, LEGATO, 0],
    [LEGATO, SUSTAIN, 0],
    [STACCATO, SPICCATO, SUSTAIN],
    [SPICCATO, STACCATO, SUSTAIN],
    [PIZZICATO, 0, 0],
    [TREMOLO, SUSTAIN, 0],
];

/// Whether a note of this kind (an articulation code, 0 untagged) can be slurred: a
/// sustained bowed note — never a pizzicato, a spiccato or a staccato.
pub fn slurs(kind: u8) -> bool {
    matches!(kind, 0 | SUSTAIN | LEGATO | TREMOLO)
}

/// A zone's gain at controller value `c` (0…127) for its crossfade ranges (SFZ's rule:
/// below `xfin[0]` silent, from `xfin[1]` full; full to `xfout[0]`, silent above `xfout[1]`).
/// Power curve unless `gain`: the square root of the linear ramp.
#[inline]
pub fn cc_crossfade(xfin: [u8; 2], xfout: [u8; 2], gain: bool, c: f32) -> f32 {
    let ramp_in = if c < xfin[0] as f32 {
        0.0
    } else if c >= xfin[1] as f32 {
        1.0
    } else {
        (c - xfin[0] as f32) / (xfin[1] as f32 - xfin[0] as f32)
    };
    let ramp_out = if c <= xfout[0] as f32 {
        1.0
    } else if c > xfout[1] as f32 {
        0.0
    } else {
        (xfout[1] as f32 - c) / (xfout[1] as f32 - xfout[0] as f32)
    };
    let x = ramp_in * ramp_out;
    if gain {
        x
    } else {
        x.sqrt()
    }
}

impl Exemplar {
    /// How the note `id` that starts next is played: an articulation code (0 none) and a
    /// bow code (0: the instrument turns the bow). Held until that note's note-on; a note-on
    /// of another id forgets it.
    pub fn note_art(&mut self, id: u64, art: u8, bow: u8) {
        self.pending_art = Some((id, art.min(TREMOLO), bow.min(UP)));
    }

    /// The articulation and bow handed for note `id`, taken.
    pub(super) fn take_art(&mut self, id: u64) -> (u8, u8) {
        match self.pending_art.take() {
            Some((i, a, b)) if i == id => (a, b),
            _ => (0, 0),
        }
    }

    /// The articulations (bit `code`) and, for articulation `art` (0: any), the bows (bit
    /// `code`) that some attack zone on `key` plays.
    fn art_on_key(&self, key: u8, art: u8) -> (u8, u8) {
        let (mut arts, mut bows) = (0u8, 0u8);
        for oi in 0..self.order_len {
            let zi = self.order[oi] as usize;
            let z = &self.zones[zi];
            if key < z.lo || key > z.hi || self.sources[zi].is_empty() {
                continue;
            }
            if !matches!(z.trig, Trig::Attack | Trig::First | Trig::Legato) {
                continue;
            }
            arts |= 1 << z.art.min(7);
            if art == 0 || z.art == art {
                bows |= 1 << z.bow.min(3);
            }
        }
        (arts, bows)
    }

    /// The note in slot `voice` given its articulation and bow (`art`, `bow`: what it asked
    /// for, 0 none): the articulation its zones are chosen by (after [`FALLBACK`]), what it
    /// plays, and its bow — its own, the one it slurs from (`slur_bow`), or the next turn.
    pub(super) fn choose_art(&mut self, voice: usize, art: u8, bow: u8, slur_bow: Option<u8>) {
        let key = self.slots[voice].key;
        let (arts, _) = self.art_on_key(key, 0);
        let chosen = if art == 0 {
            0
        } else {
            FALLBACK[(art - 1) as usize]
                .iter()
                .copied()
                .find(|a| *a != 0 && arts & (1 << a) != 0)
                .unwrap_or(0)
        };
        let kind = if chosen != 0 {
            chosen
        } else {
            self.kind_by_switch(voice)
        };
        let (_, bows) = self.art_on_key(key, chosen);
        let wanted = if bow != 0 {
            bow
        } else if let Some(b) = slur_bow {
            b
        } else if self.layers.iter().any(|l| l.active && l.slot != usize::MAX) {
            if self.bow_last == DOWN {
                UP
            } else {
                DOWN
            }
        } else {
            DOWN
        };
        // A bow the key has no recording of plays the other (never both: a doubled note).
        let other = if wanted == DOWN { UP } else { DOWN };
        let played = if bows & (1 << wanted) != 0 || bows & (1 << other) == 0 {
            wanted
        } else {
            other
        };
        self.bow_last = wanted;
        let s = &mut self.slots[voice];
        s.art = chosen;
        s.kind = kind;
        s.bow = played;
    }

    /// What a note of no articulation plays: the articulation of the first attack zone the
    /// keyswitch in force gives its key (0 untagged).
    fn kind_by_switch(&self, voice: usize) -> u8 {
        let s = self.slots[voice];
        for oi in 0..self.order_len {
            let zi = self.order[oi] as usize;
            let z = &self.zones[zi];
            if z.art != 0
                && s.key >= z.lo
                && s.key <= z.hi
                && matches!(z.trig, Trig::Attack | Trig::First | Trig::Legato)
                && self.art_ok(zi, &s)
            {
                return z.art;
            }
        }
        0
    }

    /// What the articulation and bow ask of zone `zi` for the note `s`, the keyswitch with
    /// them: a note that chose an articulation plays the zones of it (and the untagged),
    /// whatever switch is in force; otherwise the switch decides, as always.
    #[inline]
    pub(super) fn art_ok(&self, zi: usize, s: &Slot) -> bool {
        let z = &self.zones[zi];
        if s.art != 0 && z.art != 0 {
            if z.art != s.art {
                return false;
            }
        } else if z.sw >= 0 {
            let sw = if self.keyswitch >= 0 {
                self.keyswitch
            } else {
                self.globals.sw_default
            };
            if z.sw != sw {
                return false;
            }
        }
        !(z.bow != 0 && s.bow != 0 && z.bow != s.bow)
    }
}

// ---------------------------------------------------------------------------------------------
// r45:roll — a plucked string's techniques (ADR 0171): palm mute, dead note, natural
// harmonic, slide, bend, hammer-on and pull-off. A note without any ([`Pluck::any`] false)
// takes none of the code below: it plays to the bit as before.

/// How a connected note joins the note before it.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Connect {
    #[default]
    None,
    /// Struck by the fretting finger: no pick attack, a little softer.
    Hammer,
    /// Plucked by the fretting finger leaving the string: no pick attack, a small snap.
    Pull,
    /// Slid into from the note before (or from `slide` semitones away).
    Slide,
}

/// A plucked note's techniques, handed in before its note-on ([`Exemplar::note_pluck`]).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Pluck {
    /// The palm rests on the strings at the bridge: shorter, darker.
    pub palm: bool,
    /// The fretting hand mutes the string: a pitchless click.
    pub dead: bool,
    /// A natural harmonic's partial (2 the 12th fret); 0 none.
    pub harmonic: u8,
    pub connect: Connect,
    /// A slide's start, semitones from the note (0: from the note before).
    pub slide: i16,
    /// A bend: cents the string is pushed up after the attack (0 none).
    pub bend_ct: i16,
    /// A released bend: cents the note starts above its pitch and falls from.
    pub release_ct: i16,
    /// The string it is played on (1 the highest; 0 not said): a connected note ends the
    /// note on its own string.
    pub string: u8,
}

impl Pluck {
    /// Whether it plays anything: a string said alone changes nothing (a strummed note).
    pub fn any(&self) -> bool {
        Pluck { string: 0, ..*self } != Pluck::default()
    }
}

/// Where a plucked layer's attack starts, in ms past the sample's start: a connected note has
/// no pick attack (ADR 0171: measured on the recordings, the pick's transient lasts ~6 ms).
pub fn pluck_skip_ms(p: &Pluck) -> f32 {
    match p.connect {
        Connect::None => 0.0,
        Connect::Hammer | Connect::Slide => 8.0,
        Connect::Pull => 5.0,
    }
}

/// The time a slide takes: 30 ms and 9 ms more per semitone, at most 160 (ADR 0171).
pub fn slide_ms(semis: f32) -> f32 {
    (30.0 + 9.0 * semis.abs()).min(160.0)
}

/// The time a bend takes to reach its height (or a released bend to fall): 110 ms for a whole
/// tone, in proportion, at least 50 (ADR 0171).
pub fn bend_ms(cents: f32) -> f32 {
    (cents.abs() * 0.55).clamp(50.0, 220.0)
}

/// The plucked-string stage's constants (ADR 0171), each measured against a recording beside
/// the plain note it changes (`tools/roll/measure.py`, `docs/round45/roll.md`). A build with
/// the `tune` feature reads `CANTUS_GUIT` (`key=value,…`) over them, so a tuning round tries
/// values without rebuilding; never in a distributed build.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct GuitK {
    /// Palm mute: the low-pass's corner, × the fundamental, within `palm_lo`…`palm_hi` Hz;
    /// the damping's time constant (s).
    pub palm_mul: f32,
    pub palm_lo: f32,
    pub palm_hi: f32,
    pub palm_tau: f32,
    /// Natural harmonic: the damping's time constant (s), the onset ramp (ms) and the
    /// fundamental's share taken out (a one-pole high-pass at `harm_hp` × the pitch, mixed).
    pub harm_tau: f32,
    pub harm_rise_ms: f32,
    pub harm_hp: f32,
    pub harm_tilt: f32,
    /// Dead note: the body's low-pass (Hz), its time constant (s) and level; the scrape's
    /// level, time constant (s) and band (one-pole low-pass and high-pass corners, Hz; 0 none).
    pub dead_lp: f32,
    pub dead_tau: f32,
    pub dead_body: f32,
    pub dead_click: f32,
    pub dead_click_tau: f32,
    pub dead_click_lp: f32,
    pub dead_click_hp: f32,
}

/// The values the measurements gave (round 45, the second roll session's tuning; first 100 ms
/// against the plain note, as `tools/roll/measure.py` reads them, the recording's in brackets):
/// the palm mute 0.30 as bright (0.30) at a corner of 13 × f0; the dead note 1.51 as bright
/// (1.44) with a periodicity of 0.10 (the open string's 0.98); the harmonic 1.37 as bright as a
/// plucked note at its pitch (1.40, octave-corrected) and 9.1 dB further down by half a second
/// (9.2) — a tilt taking 0.85 of what lies under twice its pitch, and τ 0.5 s.
pub const GUIT_K: GuitK = GuitK {
    palm_mul: 13.0,
    palm_lo: 500.0,
    palm_hi: 2_500.0,
    palm_tau: 0.16,
    harm_tau: 0.5,
    harm_rise_ms: 4.0,
    harm_hp: 2.0,
    harm_tilt: 0.85,
    dead_lp: 700.0,
    dead_tau: 0.008,
    dead_body: 0.4,
    dead_click: 0.5,
    dead_click_tau: 0.008,
    dead_click_lp: 1_100.0,
    dead_click_hp: 0.0,
};

/// The constants in force: [`GUIT_K`] (a `tune` build: `CANTUS_GUIT` over it, read once).
#[cfg(not(feature = "tune"))]
#[inline]
pub fn guit_k() -> &'static GuitK {
    &GUIT_K
}

/// The constants in force: [`GUIT_K`] (a `tune` build: `CANTUS_GUIT` over it, read once).
#[cfg(feature = "tune")]
pub fn guit_k() -> &'static GuitK {
    static K: std::sync::OnceLock<GuitK> = std::sync::OnceLock::new();
    K.get_or_init(|| {
        let mut k = GUIT_K;
        if let Ok(s) = std::env::var("CANTUS_GUIT") {
            for kv in s.split(',') {
                let mut it = kv.splitn(2, '=');
                let (Some(n), Some(v)) = (it.next(), it.next().and_then(|v| v.parse().ok())) else {
                    continue;
                };
                match n.trim() {
                    "palm_mul" => k.palm_mul = v,
                    "palm_lo" => k.palm_lo = v,
                    "palm_hi" => k.palm_hi = v,
                    "palm_tau" => k.palm_tau = v,
                    "harm_tau" => k.harm_tau = v,
                    "harm_rise" => k.harm_rise_ms = v,
                    "harm_hp" => k.harm_hp = v,
                    "harm_tilt" => k.harm_tilt = v,
                    "dead_lp" => k.dead_lp = v,
                    "dead_tau" => k.dead_tau = v,
                    "dead_body" => k.dead_body = v,
                    "dead_click" => k.dead_click = v,
                    "dead_click_tau" => k.dead_click_tau = v,
                    "dead_click_lp" => k.dead_click_lp = v,
                    "dead_click_hp" => k.dead_click_hp = v,
                    _ => {}
                }
            }
        }
        k
    })
}

/// A layer's plucked-string stage (ADR 0171): a one-pole low-pass, a tilt (a one-pole
/// high-pass mixed in), an exponential damping, an onset ramp and a band of noise (the
/// scrape). `on` false: never run.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Guit {
    pub on: bool,
    /// The low-pass's coefficient (0: none) and state.
    lp: f32,
    z: [f32; 2],
    /// The tilt: the high-pass's low-pass coefficient (0: none), its state, and how much of
    /// the low part is taken out.
    tilt_lp: f32,
    tz: [f32; 2],
    tilt: f32,
    /// The damping's level and its factor a sample (1: none).
    damp: f32,
    damp_mul: f32,
    /// The onset ramp (1 reached) and its step.
    rise: f32,
    rise_step: f32,
    /// The scrape's level, its factor a sample, its noise state and its filters' states.
    click: f32,
    click_mul: f32,
    rng: u32,
    hp: f32,
    nz_lo: f32,
    /// The scrape's band: a low-pass and a high-pass coefficient (0: none).
    click_lp: f32,
    click_hp: f32,
    /// The pitched part's level (a dead note keeps little of it).
    body: f32,
}

/// A one-pole low-pass's coefficient at `fc` Hz (`exp(−2π·fc/fs)`).
fn lp_coef(fc: f32, fs: f32) -> f32 {
    math::exp(-std::f32::consts::TAU * fc.min(0.45 * fs) / fs)
}

impl Guit {
    /// The stage for a note at `hz` (its key's frequency) with these techniques, at `fs`;
    /// `seed` makes a dead note's click its own.
    pub fn of(p: &Pluck, hz: f32, fs: f32, seed: u32) -> Guit {
        let k = guit_k();
        let per = |secs: f32| math::exp(-1.0 / (secs * fs));
        let mut g = Guit {
            on: true,
            damp: 1.0,
            damp_mul: 1.0,
            rise: 1.0,
            body: 1.0,
            rng: seed | 1,
            ..Guit::default()
        };
        if p.palm {
            // The palm at the bridge: the partials above a few of the fundamental's are damped
            // first and the note dies within a third of a second.
            g.lp = lp_coef((hz * k.palm_mul).clamp(k.palm_lo, k.palm_hi), fs);
            g.damp_mul = per(k.palm_tau);
        }
        if p.harmonic > 0 {
            // A touched node: the string sounds its partial and the partials above it the node
            // lets through — not a pure tone (a recorded 12th-fret harmonic keeps them) — with
            // no pick transient (the touching finger takes it); the touched string loses its
            // partials faster than the open one.
            g.damp_mul = per(k.harm_tau);
            g.rise = 0.0;
            g.rise_step = 1.0 / (k.harm_rise_ms * 0.001 * fs);
            if k.harm_tilt > 0.0 && k.harm_hp > 0.0 {
                g.tilt_lp = lp_coef(hz * k.harm_hp, fs);
                g.tilt = k.harm_tilt;
            }
        }
        if p.dead {
            // The string cannot ring: a thud of what the pick set going, gone within a period
            // or two, under the pick's scrape across a damped string.
            g.lp = lp_coef(k.dead_lp, fs);
            g.damp_mul = per(k.dead_tau);
            g.body = k.dead_body;
            g.click = k.dead_click;
            g.click_mul = per(k.dead_click_tau);
            if k.dead_click_lp > 0.0 {
                g.click_lp = lp_coef(k.dead_click_lp, fs);
            }
            if k.dead_click_hp > 0.0 {
                g.click_hp = lp_coef(k.dead_click_hp, fs);
            }
        }
        match p.connect {
            Connect::None => {}
            Connect::Hammer | Connect::Slide => {
                g.rise = 0.0;
                g.rise_step = 1.0 / (0.002 * fs);
                g.body *= 0.75;
            }
            Connect::Pull => {
                g.rise = 0.0;
                g.rise_step = 1.0 / (0.001 * fs);
                g.body *= 0.85;
            }
        }
        g
    }

    /// One frame through the stage; the gain it adds.
    #[inline]
    pub fn next(&mut self, a: &mut f32, b: &mut f32) {
        if self.lp > 0.0 {
            let k = self.lp;
            self.z[0] = *a + k * (self.z[0] - *a);
            self.z[1] = *b + k * (self.z[1] - *b);
            *a = self.z[0];
            *b = self.z[1];
        }
        if self.tilt > 0.0 {
            let k = self.tilt_lp;
            self.tz[0] = *a + k * (self.tz[0] - *a);
            self.tz[1] = *b + k * (self.tz[1] - *b);
            *a -= self.tilt * self.tz[0];
            *b -= self.tilt * self.tz[1];
        }
        let mut g = self.damp * self.body;
        self.damp *= self.damp_mul;
        if self.rise < 1.0 {
            g *= self.rise;
            self.rise = (self.rise + self.rise_step).min(1.0);
        }
        *a *= g;
        *b *= g;
        if self.click > 1e-5 {
            self.rng ^= self.rng << 13;
            self.rng ^= self.rng >> 17;
            self.rng ^= self.rng << 5;
            let n = (self.rng >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0;
            // A band of noise: the scrape's energy is broadband, never at the note's pitch.
            let mut x = n;
            if self.click_lp > 0.0 {
                self.hp = x + self.click_lp * (self.hp - x);
                x = self.hp;
            }
            if self.click_hp > 0.0 {
                self.nz_lo = x + self.click_hp * (self.nz_lo - x);
                x -= self.nz_lo;
            }
            *a += x * self.click;
            *b += x * self.click;
            self.click *= self.click_mul;
        }
    }
}

impl Exemplar {
    /// r45:roll — the plucked-string techniques of the note `id` that starts next (ADR 0171).
    /// Held until that note's note-on; a note-on of another id forgets them.
    pub fn note_pluck(&mut self, id: u64, p: Pluck) {
        self.pending_pluck = Some((id, p));
    }

    /// The techniques handed for note `id`, taken.
    pub(super) fn take_pluck(&mut self, id: u64) -> Pluck {
        match self.pending_pluck.take() {
            Some((i, p)) if i == id => p,
            _ => Pluck::default(),
        }
    }
}

impl Exemplar {
    /// r45:roll — a connected note (hammer-on, pull-off, slide) starts on the string the note
    /// before it rings on, and that note ends within 4 ms (ADR 0171; review A-M3). Which note:
    /// one on the same string when the notes say their strings; else by the gesture — a
    /// hammer-on comes from the nearest note under it (within an octave), a pull-off from the
    /// nearest over it, a slide from the note at its start (`slide` semitones away, or the last
    /// key played) or the nearest. Never a note that starts at the same instant (a double stop
    /// hammered on ends two notes, not each other), never one already ending, never one on
    /// another said string. Allocation-free.
    pub(super) fn end_for_connect(&mut self, voice: usize) {
        let new = self.slots[voice];
        let p = new.pluck;
        let key = new.key as i32;
        let live = |i: usize| {
            self.layers
                .iter()
                .any(|l| l.active && l.slot == i && l.fade_step == 0.0)
        };
        let (target, reach) = match (p.connect, p.slide, self.last_key) {
            (Connect::Slide, 0, Some(k)) => (k as i32, 24),
            (Connect::Slide, d, _) => (key + d.clamp(-24, 24) as i32, 24),
            _ => (key, 12),
        };
        let mut best: Option<(usize, i32)> = None;
        for (i, s) in self.slots.iter().enumerate() {
            if i == voice || s.layers == 0 || s.start == new.start || !live(i) {
                continue;
            }
            let (ns, cs) = (p.string, s.pluck.string);
            if ns != 0 && cs != 0 && ns != cs {
                continue;
            }
            let k = s.key as i32;
            // The same said string is the note, whatever its pitch.
            let d = if ns != 0 && ns == cs {
                -1
            } else {
                let side = match p.connect {
                    Connect::Hammer => k < key,
                    Connect::Pull => k > key,
                    _ => true,
                };
                if !side || (k - target).abs() > reach {
                    continue;
                }
                (k - target).abs()
            };
            let better = match best {
                None => true,
                Some((b, bd)) => d < bd || (d == bd && self.slots[b].start < s.start),
            };
            if better {
                best = Some((i, d));
            }
        }
        let Some((prev, _)) = best else {
            return;
        };
        let fade = (0.004 * self.fs).max(1.0);
        for l in self.layers.iter_mut() {
            if l.active && l.slot == prev {
                l.fade_out(fade);
            }
        }
    }

    /// r45:roll — the plucked-string stage and pitch gesture of a layer just started for a
    /// note with techniques (ADR 0171).
    pub(super) fn start_pluck(&mut self, li: usize, s: &Slot) {
        let p = s.pluck;
        let hz = 440.0 * math::exp2((s.key as f32 - 69.0) / 12.0);
        let seed = (s.id as u32) ^ ((s.id >> 32) as u32) ^ 0x9E37_79B9;
        let steps = |ms: f32| ((ms * self.fs / 1000.0) / CONTROL as f32).max(1.0) as f64;
        // Held to the DSP's own range whatever arrives (review A-L2): a slide of two octaves
        // at most, a bend of two.
        let from = match (p.connect, p.slide, self.last_key) {
            (Connect::Slide, 0, Some(k)) => k as f64 - s.key as f64,
            (Connect::Slide, d, _) => d.clamp(-24, 24) as f64,
            _ => 0.0,
        };
        let (bend_ct, release_ct) = (
            p.bend_ct.clamp(-2_400, 2_400),
            p.release_ct.clamp(-2_400, 2_400),
        );
        let l = &mut self.layers[li];
        l.guit = Guit::of(&p, hz, self.fs, seed);
        if from != 0.0 {
            l.glide = from;
            l.glide_step = -from / steps(slide_ms(from as f32));
        } else if bend_ct != 0 {
            let b = bend_ct as f64 / 100.0;
            l.semis += b;
            l.glide = -b;
            l.glide_step = b / steps(bend_ms(bend_ct as f32));
        } else if release_ct != 0 {
            let r = release_ct as f64 / 100.0;
            l.glide = r;
            l.glide_step = -r / steps(bend_ms(release_ct as f32));
        }
    }
}
