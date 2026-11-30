//! **A bake on disk** (round 43, BACKLOG §4c.3 item 1; ADR 0169's amendment):
//! `<cache>/tympanum/<key>.cbake`, little-endian, written once and read by every song that
//! asks for the same drum.
//!
//! A bake is **deterministic** — the same piece at the same tuning, ring, gain, grid and rate
//! renders the same samples — so a cached one and a fresh one are the same bits: this is a
//! *speed*, never a meaning. What it buys is the seconds back: a kick takes about twelve
//! seconds to bake and about thirty milliseconds to read, so a song that asked for baked
//! pieces plays them from the first bar after a restart instead of playing live until the
//! workers catch up.
//!
//! **The name is a hint; the file proves itself.** The file's name is FNV-1a (stable across
//! builds and platforms, as `pitch_disk` names its analyses) over what the bake *is*, and the
//! file then repeats that identity inside itself: [`read`] refuses a file whose stored
//! identity is not the one asked for. So a hash collision cannot serve one drum's sound for
//! another's — the worst it can do is miss a cache and bake again. The identity is the kit,
//! the piece and its table, the tuning, ring and gain by their bits, the grid (its velocities
//! and takes), the rate, the trim, and `DSP_VERSION`: change any of them and it is another
//! file, which is what keeps a better engine from playing an older sound.
//!
//! **It is the instrument's cache, not the project's**, exactly as §4c.3 asked: the same drum
//! is the same file for every song, so re-baking after an undo costs nothing and two songs
//! share the files.
//!
//! Everything here runs off the audio thread: the worker reads before it renders, and the
//! sweep runs when the folder is set.

use cantus_dsp::pulsus::bake::{BakeSpec, Baked};
use std::io::Write;
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 4] = b"CBK1";

/// What a cache folder may hold before the oldest bakes are let go (bytes). A six-piece kit
/// is a little under 100 MB (`bake_weight`), so this is room for a few kits and the edits of
/// a working week, and a drum that falls out of it is simply baked again.
pub const BUDGET: u64 = 4 * 1024 * 1024 * 1024;

/// A file younger than this is left alone by the sweep, whatever the budget says: another
/// Cantus window may be in the middle of writing it (RELEASING L5 — one data folder, two live
/// processes), and a cache is never worth taking somebody else's work for.
const SPARE_SECS: u64 = 600;

/// What exactly a file holds, written inside it and checked on reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    pub kit: String,
    pub piece: u16,
    pub table: u8,
    ratio: u32,
    decay: u32,
    gain: u32,
    velocities: Vec<u8>,
    takes: u32,
    rate: u32,
    floor: u32,
    longest: u32,
    dsp: u32,
}

impl Name {
    /// The identity of the bake a kit is asking for.
    pub fn of(kit: &str, piece: u16, table: u8, s: &BakeSpec, rate: f32) -> Name {
        // The grid the bake will really be made on, floors and all — not the one that was
        // asked for. Two specs that differ only in what those floors fix are one sound, so
        // they must be one file.
        let velocities = s.layers();
        Name {
            kit: kit.to_string(),
            piece,
            table,
            ratio: s.ratio.to_bits(),
            decay: s.decay.to_bits(),
            gain: s.gain.to_bits(),
            velocities,
            takes: s.per_layer() as u32,
            rate: (rate as u32).max(1),
            floor: s.floor_db.to_bits(),
            longest: s.longest_s.to_bits(),
            dsp: cantus_dsp::DSP_VERSION,
        }
    }

    /// The identity, as the bytes that are written and hashed.
    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(48 + self.kit.len() + self.velocities.len());
        out.extend_from_slice(&(self.kit.len() as u32).to_le_bytes());
        out.extend_from_slice(self.kit.as_bytes());
        out.extend_from_slice(&self.piece.to_le_bytes());
        out.push(self.table);
        for v in [
            self.ratio,
            self.decay,
            self.gain,
            self.takes,
            self.rate,
            self.floor,
            self.longest,
            self.dsp,
        ] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&(self.velocities.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.velocities);
        out
    }

    /// Where this bake's file stands in `dir`.
    pub fn file(&self, dir: &Path) -> PathBuf {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for b in self.bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        dir.join(format!("{h:016x}.cbake"))
    }
}

/// Write a bake out, through a temporary file so a reader never sees half of one.
pub fn write(file: &Path, name: &Name, b: &Baked) -> std::io::Result<()> {
    let mut out = Vec::with_capacity(b.bytes() * 2 + 256);
    out.extend_from_slice(MAGIC);
    let id = name.bytes();
    out.extend_from_slice(&(id.len() as u32).to_le_bytes());
    out.extend_from_slice(&id);
    out.extend_from_slice(&(b.velocities.len() as u32).to_le_bytes());
    out.extend_from_slice(&b.velocities);
    for l in &b.levels {
        out.extend_from_slice(&l.to_le_bytes());
    }
    for v in [b.ratio, b.decay, b.gain] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(&(b.per_layer as u32).to_le_bytes());
    out.extend_from_slice(&(b.count() as u32).to_le_bytes());
    for i in 0..b.count() {
        let (sound, air) = b.nth(i);
        out.extend_from_slice(&(sound.len() as u32).to_le_bytes());
        for x in sound.iter().chain(air.iter()) {
            out.extend_from_slice(&x.to_le_bytes());
        }
    }
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // The temporary file carries the process in its name: two Cantus windows baking the same
    // drum at the same time must not write into one another's half-written file.
    let tmp = file.with_extension(format!("cbake.{}.tmp", std::process::id()));
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(&out)?;
        f.sync_all()?;
    }
    // And the rename is the publication: whoever gets there second overwrites a file that
    // holds the same bits, since a bake of one identity is one sound.
    std::fs::rename(&tmp, file)
}

struct Cursor<'a> {
    b: &'a [u8],
    at: usize,
}

impl Cursor<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let s = self.b.get(self.at..self.at.checked_add(N)?)?;
        self.at += N;
        s.try_into().ok()
    }
    fn u32(&mut self) -> Option<u32> {
        self.take::<4>().map(u32::from_le_bytes)
    }
    fn f32(&mut self) -> Option<f32> {
        self.take::<4>().map(f32::from_le_bytes)
    }
    fn bytes(&mut self, n: usize) -> Option<&[u8]> {
        let s = self.b.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(s)
    }
    fn floats(&mut self, n: usize) -> Option<Vec<f32>> {
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            out.push(self.f32()?);
        }
        Some(out)
    }
}

/// The bake `name` asks for, from `file`; `None` for a file that is not one, that holds
/// another drum, or that is cut short. **It never half-answers**: a file that does not read
/// whole to its last byte is refused and the piece is baked again.
pub fn read(file: &Path, name: &Name) -> Option<Baked> {
    let b = std::fs::read(file).ok()?;
    let mut c = Cursor { b: &b, at: 0 };
    if c.take::<4>()? != *MAGIC {
        return None;
    }
    let id_len = c.u32()? as usize;
    // The file's own word on what it holds, against what was asked for: a name is a hint and
    // this is the proof, so no collision can ever serve one drum's sound for another's.
    if c.bytes(id_len)? != name.bytes().as_slice() {
        return None;
    }
    let layers = c.u32()? as usize;
    if layers == 0 || layers > 127 {
        return None;
    }
    let velocities = c.bytes(layers)?.to_vec();
    let levels = c.floats(layers)?;
    let (ratio, decay, gain) = (c.f32()?, c.f32()?, c.f32()?);
    let per_layer = c.u32()? as usize;
    let count = c.u32()? as usize;
    // Before anything is reserved: a take is at least one frame of sound and one of air, so
    // a file this short cannot hold what it claims (a truncated or corrupt file asking for
    // gigabytes gets nothing).
    if count != layers.checked_mul(per_layer)? || count == 0 || count > b.len() / 12 + 1 {
        return None;
    }
    let mut takes = Vec::with_capacity(count);
    let mut press = Vec::with_capacity(count);
    for _ in 0..count {
        let n = c.u32()? as usize;
        if n > (b.len() - c.at) / 8 {
            return None;
        }
        takes.push(c.floats(n)?);
        press.push(c.floats(n)?);
    }
    if c.at != b.len() {
        return None;
    }
    Baked::from_parts(
        velocities, per_layer, ratio, decay, gain, levels, takes, press,
    )
}

/// How much the folder holds (bytes).
pub fn held(dir: &Path) -> u64 {
    ours(dir).iter().map(|(_, n, _)| *n).sum()
}

/// The bakes in `dir`: the file, its size and its age in seconds.
fn ours(dir: &Path) -> Vec<(PathBuf, u64, u64)> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let now = std::time::SystemTime::now();
    let mut out: Vec<(PathBuf, u64, u64)> = rd
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == "cbake"))
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            let age = m
                .modified()
                .ok()
                .and_then(|t| now.duration_since(t).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            Some((e.path(), m.len(), age))
        })
        .collect();
    // Nothing here depends on the order the file system hands them out (RELEASING L4): the
    // oldest first, and the name breaks a tie.
    out.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
    out
}

/// Let the oldest bakes go until the folder is inside `budget`; returns how many were let go.
///
/// A file younger than [`SPARE_SECS`] is left alone whatever the budget says, because another
/// Cantus window may be writing it (RELEASING L5). A file that will not be removed — another
/// process has it open, which Windows refuses — is simply left, and the next sweep tries
/// again: a cache that cannot be trimmed is slow, never wrong.
pub fn sweep(dir: &Path, budget: u64) -> usize {
    let files = ours(dir);
    let mut held: u64 = files.iter().map(|(_, n, _)| *n).sum();
    let mut gone = 0;
    for (path, bytes, age) in files {
        if held <= budget {
            break;
        }
        if age < SPARE_SECS {
            continue;
        }
        if std::fs::remove_file(&path).is_ok() {
            held = held.saturating_sub(bytes);
            gone += 1;
        }
    }
    if gone > 0 {
        log::info!(
            "tympanum: {gone} cached bakes let go, {} MB held",
            held / (1024 * 1024)
        );
    }
    gone
}

/// Let every cached bake go, whatever its age — Settings' *Clear*, which the user asked for
/// in so many words. Returns how many went. A bake is deterministic, so this costs the
/// seconds of baking the next time and never a sound; a file another process has open is
/// left where it is and goes on the next sweep.
pub fn empty(dir: &Path) -> usize {
    let mut gone = 0;
    for (path, _, _) in ours(dir) {
        if std::fs::remove_file(&path).is_ok() {
            gone += 1;
        }
    }
    gone
}

#[cfg(test)]
#[path = "tympanum_bake_disk_tests.rs"]
mod tests;
