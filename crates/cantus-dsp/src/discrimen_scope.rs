//! What Discrimen tells its face (round 51, «Dos carriles»): a scope of the split, fine
//! enough to draw one hit, and the onsets its detector heard — each taken into the transient
//! part or left under the sensitivity. Only the editor reads it: the sound is not touched
//! and none of it counts toward rest (ADR 0031 §5.1).
//!
//! - **The columns**: the stream cut into columns of [`col_len`] samples (375 a second:
//!   128 samples at 48 kHz, 2.67 ms), counted from the start of the stream. Each holds the
//!   loudest sample of the transient part, of the body (both after their gain, compressor
//!   and tilt), of the input they were split from (delayed with them by the look-ahead) and
//!   the highest mask, **packed into one number** (three levels in 0.75 dB steps from
//!   −90 dBFS and the mask in eighths: 24 bits, which an `f32` carries exactly). The last
//!   [`COLS`] stay in the telemetry's ring with a running count (the family's way,
//!   `dynfx_meter`): an editor reading once a frame loses none (128 ms of slack).
//! - **The onsets**: the detector's attack reading crossing [`HEARD_DB`] starts one; it
//!   ends when the reading falls back under half that (or after [`ONSET_MS`]). It was
//!   **taken** when the mask reached one half during it — the sensitivity decides. Each is
//!   written, when it ends, as the column its first sample is heard in (the look-ahead's
//!   delay counted) and whether it was taken, into a ring of [`ONSETS`] with its own count.

use crate::dynfx_follow::to_db;
use crate::dynfx_meter::WRAP;

/// Columns a second.
pub const PER_SECOND: f32 = 375.0;
/// Columns kept in the telemetry's ring.
pub const COLS: usize = 48;
/// Where the ring starts in the 64 numbers; one number a column.
pub const COL_AT: usize = 16;
/// The running count of finished columns (the family's slot).
pub const COL_COUNT: usize = 2;
/// The running count of finished onsets.
pub const ONSET_COUNT: usize = 11;
/// Where the onsets' ring starts, and how many it keeps.
pub const ONSET_AT: usize = 12;
pub const ONSETS: usize = 4;
/// A packed level's step and floor, dB: 0 is silence (at or under the floor).
pub const STEP_DB: f32 = 0.75;
pub const FLOOR_DB: f32 = -90.0;
/// The attack reading an onset is heard at, dB: the most sensitive setting's full mask.
pub const HEARD_DB: f32 = 3.0;
/// The longest an onset is followed before it is decided, ms.
pub const ONSET_MS: f32 = 100.0;
/// An onset is heard only over this level (−80 dBFS): a breath of noise is no hit.
const HEARD_LEVEL: f32 = 1e-4;
/// Onsets are counted modulo this (and written times two plus the taken bit).
const ONSET_WRAP: u32 = 1 << 22;

/// Samples per column at `sample_rate`.
pub fn col_len(sample_rate: f32) -> usize {
    ((sample_rate / PER_SECOND).round() as usize).clamp(16, 4_096)
}

/// One column, as the editor reads it.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Col {
    /// The parts' and the input's loudest, dBFS; `None` at or under [`FLOOR_DB`].
    pub transient: Option<f32>,
    pub body: Option<f32>,
    pub input: Option<f32>,
    /// The mask's highest, 0 … 1 in eighths (0, 1/7 … 1).
    pub mask: f32,
}

/// A level in steps over the floor (0 … 127).
fn steps(level: f32) -> u32 {
    let db = to_db(level);
    if db <= FLOOR_DB {
        return 0;
    }
    (((db - FLOOR_DB) / STEP_DB).round() as u32).clamp(1, 127)
}

fn level_of(q: u32) -> Option<f32> {
    (q > 0).then_some(FLOOR_DB + q as f32 * STEP_DB)
}

/// One column packed: the transient, the body, the input (linear peaks) and the mask.
pub fn pack(transient: f32, body: f32, input: f32, mask: f32) -> f32 {
    let m = (mask.clamp(0.0, 1.0) * 7.0).round() as u32;
    (steps(transient) | steps(body) << 7 | steps(input) << 14 | m << 21) as f32
}

/// A packed column read back.
pub fn unpack(v: f32) -> Col {
    let b = if v.is_finite() && v > 0.0 {
        v as u32
    } else {
        0
    };
    Col {
        transient: level_of(b & 127),
        body: level_of(b >> 7 & 127),
        input: level_of(b >> 14 & 127),
        mask: (b >> 21 & 7) as f32 / 7.0,
    }
}

/// One onset read back: the column it starts in (modulo [`ONSET_WRAP`]) and whether the
/// transient part took it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Onset {
    pub col: u32,
    pub taken: bool,
}

impl Onset {
    /// How many columns before column `now` (a count as [`new_columns`] gives it) it
    /// starts: 0 is the newest.
    pub fn age(&self, now: u32) -> u32 {
        (now % ONSET_WRAP + ONSET_WRAP - self.col) % ONSET_WRAP
    }
}

/// The scope's state in the DSP.
#[derive(Clone, Debug)]
pub struct Scope {
    len: usize,
    n: usize,
    acc: [f32; 4],
    count: u32,
    ring: [f32; COLS],
    // ---- the onset being followed ----
    on: bool,
    on_col: u32,
    on_mask: f32,
    on_age: u32,
    on_max: u32,
    onsets: [f32; ONSETS],
    onset_count: u32,
}

impl Scope {
    pub fn new(sample_rate: f32) -> Scope {
        Scope {
            len: col_len(sample_rate),
            n: 0,
            acc: [0.0; 4],
            count: 0,
            ring: [0.0; COLS],
            on: false,
            on_col: 0,
            on_mask: 0.0,
            on_age: 0,
            on_max: (ONSET_MS * 0.001 * sample_rate) as u32,
            onsets: [0.0; ONSETS],
            onset_count: 0,
        }
    }

    pub fn reset(&mut self) {
        let (len, on_max) = (self.len, self.on_max);
        *self = Scope {
            len,
            on_max,
            ..Scope::new(48_000.0)
        };
    }

    /// One sample: the detector's attack reading `attack_db` and level `level` (the input
    /// now), its mask `m0` now, `look` samples of look-ahead; then the parts' and the
    /// delayed input's peaks and the mask the audio is split by.
    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub fn push(
        &mut self,
        attack_db: f32,
        level: f32,
        m0: f32,
        look: usize,
        transient: f32,
        body: f32,
        input: f32,
        m: f32,
    ) {
        if self.on {
            self.on_mask = self.on_mask.max(m0);
            self.on_age += 1;
            if attack_db < HEARD_DB * 0.5 || self.on_age >= self.on_max {
                self.decide();
            }
        } else if attack_db >= HEARD_DB && level > HEARD_LEVEL {
            self.on = true;
            self.on_col = (self.count + ((self.n + look) / self.len) as u32) % ONSET_WRAP;
            self.on_mask = m0;
            self.on_age = 0;
        }
        let a = &mut self.acc;
        a[0] = a[0].max(transient);
        a[1] = a[1].max(body);
        a[2] = a[2].max(input);
        a[3] = a[3].max(m);
        self.n += 1;
        if self.n == self.len {
            self.finish();
        }
    }

    /// The onset followed is over: into the ring, taken or not.
    fn decide(&mut self) {
        let taken = u32::from(self.on_mask >= 0.5);
        self.onsets[self.onset_count as usize % ONSETS] = (self.on_col * 2 + taken) as f32;
        self.onset_count = (self.onset_count + 1) % WRAP;
        self.on = false;
    }

    fn finish(&mut self) {
        let [t, b, i, m] = self.acc;
        self.ring[self.count as usize % COLS] = pack(t, b, i, m);
        self.count = (self.count + 1) % WRAP;
        self.n = 0;
        self.acc = [0.0; 4];
    }

    /// `frames` samples of silence (the unit at rest): what processing them would leave.
    pub fn skip(&mut self, mut frames: usize) {
        if self.on {
            self.decide();
        }
        while frames > 0 && self.n > 0 {
            let take = (self.len - self.n).min(frames);
            self.n += take;
            frames -= take;
            if self.n == self.len {
                self.finish();
            }
        }
        let whole = frames / self.len;
        for _ in 0..whole.min(COLS) {
            self.finish();
        }
        let more = (whole - whole.min(COLS)) % WRAP as usize;
        self.count = ((self.count as usize + more) % WRAP as usize) as u32;
        // What is left of a partial column was taken above (then `frames` is 0).
        self.n += frames % self.len;
    }

    /// Into the telemetry: the column count and ring, the onset count and ring.
    pub fn write(&self, out: &mut [f32; 64]) {
        out[COL_COUNT] = self.count as f32;
        out[COL_AT..COL_AT + COLS].copy_from_slice(&self.ring);
        out[ONSET_COUNT] = self.onset_count as f32;
        out[ONSET_AT..ONSET_AT + ONSETS].copy_from_slice(&self.onsets);
    }
}

/// The columns an editor has not seen yet, oldest first, each with its count: from the
/// telemetry, given the count it saw last (`None` the first time: the whole ring).
pub fn new_columns(tel: &[f32; 64], last: Option<u32>, mut f: impl FnMut(u32, Col)) -> u32 {
    let now = tel[COL_COUNT] as u32;
    let fresh = match last {
        Some(l) => ((now + WRAP - l) % WRAP).min(COLS as u32),
        None => now.min(COLS as u32),
    };
    for j in 0..fresh {
        let c = (now + WRAP - fresh + j) % WRAP;
        f(c, unpack(tel[COL_AT + c as usize % COLS]));
    }
    now
}

/// The onsets an editor has not seen yet, oldest first (the same way).
pub fn new_onsets(tel: &[f32; 64], last: Option<u32>, mut f: impl FnMut(Onset)) -> u32 {
    let now = tel[ONSET_COUNT] as u32;
    let fresh = match last {
        Some(l) => ((now + WRAP - l) % WRAP).min(ONSETS as u32),
        None => now.min(ONSETS as u32),
    };
    for j in 0..fresh {
        let c = (now + WRAP - fresh + j) % WRAP;
        let v = tel[ONSET_AT + c as usize % ONSETS].max(0.0) as u32;
        f(Onset {
            col: v / 2,
            taken: v & 1 == 1,
        });
    }
    now
}
