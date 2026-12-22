//! The user's own logo (round 51, the owner's request R3, board `peticion-logo-*.png`): a
//! studio's square picture — PNG or SVG, at least [`MIN_SIDE`] pixels — worn by the window's
//! and the taskbar's icon and by the splash in place of Cantus's.
//!
//! - **Checked off the interface's thread** ([`Job`]): the file is read, decoded and judged
//!   on a worker; a broken, non-square or too small picture is refused with a sentence that
//!   says which ([`Problem`]).
//! - **Kept with the settings, never with a song**: a good picture is copied into the
//!   settings folder as `own-logo-<hash>.<png|svg>` ([`adopt`]); the appearance file names
//!   that copy ([`OwnLogo`]). The newest few copies are kept so the page's undo can go back
//!   to an earlier one; older ones are removed when a new one comes.
//! - **Rendered at any size** ([`OwnImage::render`]): an SVG at the exact size; a PNG from a
//!   master of at most [`MASTER`] pixels, halved by a box filter until it is near the size
//!   asked and finished with a bicubic step, so 16 px reads cleanly.
//!
//! TRADEMARKS.md: the user's picture is the user's; the Cantus name stays in About and in the
//! window's title.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};

use resvg::tiny_skia::{self, Pixmap};
use resvg::usvg;

/// The smallest side a raster logo may have (the board: «desde 256 px»).
pub const MIN_SIDE: u32 = 256;
/// The largest side a raster logo may have (a picture past it is refused before it is
/// decoded: no decompression bomb reaches memory).
pub const MAX_SIDE: u32 = 8192;
/// The side of the master a raster logo is kept at in memory.
pub const MASTER: u32 = 512;
/// The largest file read (an SVG or PNG past it is refused).
pub const MAX_BYTES: u64 = 32 * 1024 * 1024;
/// How many copies of earlier uploads stay in the settings folder (for the page's undo).
pub const KEEP: usize = 4;
/// The copies' file stem.
pub const STEM: &str = "own-logo-";

/// The user's own logo as the appearance file names it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct OwnLogo {
    /// The copy's file name in the settings folder (`own-logo-<hash>.png`).
    pub file: String,
    /// Worn now (else Cantus's logo is, and the picture waits in its tile).
    pub on: bool,
}

impl Default for OwnLogo {
    fn default() -> Self {
        OwnLogo {
            file: String::new(),
            on: true,
        }
    }
}

/// Why a picture was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The file could not be read.
    Unreadable,
    /// Not a PNG or an SVG (by its bytes, whatever its name).
    Format,
    /// A PNG or SVG that does not decode.
    Broken,
    /// Not square: its width and height.
    NotSquare(u32, u32),
    /// Smaller than [`MIN_SIDE`]: its side.
    TooSmall(u32),
    /// Larger than [`MAX_SIDE`] or [`MAX_BYTES`].
    TooLarge,
    /// An SVG that draws nothing the renderer can show (text and embedded pictures are not
    /// drawn).
    Empty,
    /// The copy into the settings folder failed.
    Copy,
}

impl Problem {
    /// The sentence the page shows, translated.
    pub fn message(&self) -> String {
        use crate::i18n::{t, tf};
        match self {
            Problem::Unreadable => t("logo_own.problem.unreadable"),
            Problem::Format => t("logo_own.problem.format"),
            Problem::Broken => t("logo_own.problem.broken"),
            Problem::NotSquare(w, h) => tf(
                "logo_own.problem.square",
                &[("w", &w.to_string()), ("h", &h.to_string())],
            ),
            Problem::TooSmall(side) => tf(
                "logo_own.problem.small",
                &[("side", &side.to_string()), ("min", &MIN_SIDE.to_string())],
            ),
            Problem::TooLarge => tf("logo_own.problem.large", &[("max", &MAX_SIDE.to_string())]),
            Problem::Empty => t("logo_own.problem.empty"),
            Problem::Copy => t("logo_own.problem.copy"),
        }
    }
}

/// What the picture is drawn from.
enum Source {
    /// Premultiplied, square, at most [`MASTER`] on a side.
    Raster(Pixmap),
    /// The SVG's text (parsed again for each size: a size is asked for rarely).
    Svg(String),
}

/// A checked logo, ready to render.
pub struct OwnImage {
    /// Its content's hash: the same picture is the same id.
    pub id: u64,
    /// The side it was given at (a raster's pixels; an SVG's view box, rounded).
    pub side: u32,
    pub svg: bool,
    source: Source,
}

impl std::fmt::Debug for OwnImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OwnImage")
            .field("id", &self.id)
            .field("side", &self.side)
            .field("svg", &self.svg)
            .finish()
    }
}

fn hash(bytes: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

fn is_png(bytes: &[u8]) -> bool {
    bytes.starts_with(b"\x89PNG\r\n\x1a\n")
}

fn is_svg(bytes: &[u8]) -> bool {
    let head = &bytes[..bytes.len().min(2048)];
    let s = String::from_utf8_lossy(head);
    let s = s.trim_start_matches('\u{feff}').trim_start();
    (s.starts_with("<?xml")
        || s.starts_with("<svg")
        || s.starts_with("<!--")
        || s.starts_with("<!DOCTYPE"))
        && s.contains("<svg")
}

impl OwnImage {
    /// Check and decode a picture's bytes.
    pub fn decode(bytes: &[u8]) -> Result<OwnImage, Problem> {
        if bytes.len() as u64 > MAX_BYTES {
            return Err(Problem::TooLarge);
        }
        if is_png(bytes) {
            decode_png(bytes)
        } else if is_svg(bytes) {
            decode_svg(bytes)
        } else {
            Err(Problem::Format)
        }
    }

    /// The extension its copy is kept under.
    pub fn ext(&self) -> &'static str {
        if self.svg {
            "svg"
        } else {
            "png"
        }
    }

    /// The picture at `px` × `px` pixels, premultiplied.
    pub fn render(&self, px: u32) -> Option<Pixmap> {
        let px = px.clamp(1, 1024);
        match &self.source {
            Source::Svg(text) => {
                let tree = usvg::Tree::from_str(text, &usvg::Options::default()).ok()?;
                render_tree(&tree, px)
            }
            Source::Raster(master) => Some(resample(master, px)),
        }
    }
}

fn render_tree(tree: &usvg::Tree, px: u32) -> Option<Pixmap> {
    let mut pix = Pixmap::new(px, px)?;
    let size = tree.size();
    let scale = px as f32 / size.width().max(size.height());
    // Centred, should the view box be a hair off square.
    let dx = (px as f32 - size.width() * scale) * 0.5;
    let dy = (px as f32 - size.height() * scale) * 0.5;
    resvg::render(
        tree,
        tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, dx, dy),
        &mut pix.as_mut(),
    );
    Some(pix)
}

/// Whether two sides are square: within one pixel in a hundred (a 512 × 511 export is a
/// square someone cropped by hand).
fn square(w: f32, h: f32) -> bool {
    (w - h).abs() <= (w.max(h) * 0.01).max(0.5)
}

fn decode_svg(bytes: &[u8]) -> Result<OwnImage, Problem> {
    let text = std::str::from_utf8(bytes).map_err(|_| Problem::Broken)?;
    let tree =
        usvg::Tree::from_str(text, &usvg::Options::default()).map_err(|_| Problem::Broken)?;
    let size = tree.size();
    let (w, h) = (size.width(), size.height());
    if !square(w, h) {
        return Err(Problem::NotSquare(w.round() as u32, h.round() as u32));
    }
    // It must draw something at a size the taskbar uses.
    let probe = render_tree(&tree, 64).ok_or(Problem::Broken)?;
    if !probe.pixels().iter().any(|p| p.alpha() > 24) {
        return Err(Problem::Empty);
    }
    Ok(OwnImage {
        id: hash(bytes),
        side: w.round() as u32,
        svg: true,
        source: Source::Svg(text.to_string()),
    })
}

fn decode_png(bytes: &[u8]) -> Result<OwnImage, Problem> {
    let mut dec = png::Decoder::new_with_limits(
        std::io::Cursor::new(bytes),
        png::Limits {
            bytes: (MAX_SIDE as usize) * (MAX_SIDE as usize) * 8,
        },
    );
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().map_err(|_| Problem::Broken)?;
    let (w, h) = {
        let info = reader.info();
        (info.width, info.height)
    };
    if w > MAX_SIDE || h > MAX_SIDE {
        return Err(Problem::TooLarge);
    }
    if !square(w as f32, h as f32) {
        return Err(Problem::NotSquare(w, h));
    }
    if w.min(h) < MIN_SIDE {
        return Err(Problem::TooSmall(w.min(h)));
    }
    let size = reader.output_buffer_size().ok_or(Problem::Broken)?;
    let mut buf = vec![0; size];
    let frame = reader.next_frame(&mut buf).map_err(|_| Problem::Broken)?;
    let (ct, bd) = (frame.color_type, frame.bit_depth);
    if bd != png::BitDepth::Eight {
        return Err(Problem::Broken);
    }
    let channels = match ct {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Indexed => return Err(Problem::Broken),
    };
    let stride = frame.line_size;
    // The square: the smaller side, from the top left (a 1 % crop at most).
    let side = w.min(h);
    let mut pix = Pixmap::new(side, side).ok_or(Problem::Broken)?;
    let data = pix.pixels_mut();
    for y in 0..side as usize {
        let row = &buf[y * stride..];
        for x in 0..side as usize {
            let p = &row[x * channels..x * channels + channels];
            let (r, g, b, a) = match channels {
                1 => (p[0], p[0], p[0], 255),
                2 => (p[0], p[0], p[0], p[1]),
                3 => (p[0], p[1], p[2], 255),
                _ => (p[0], p[1], p[2], p[3]),
            };
            let pre = |c: u8| ((c as u16 * a as u16 + 127) / 255) as u8;
            data[y * side as usize + x] =
                tiny_skia::PremultipliedColorU8::from_rgba(pre(r), pre(g), pre(b), a)
                    .unwrap_or(tiny_skia::PremultipliedColorU8::TRANSPARENT);
        }
    }
    if !pix.pixels().iter().any(|p| p.alpha() > 24) {
        return Err(Problem::Empty);
    }
    let master = if side > MASTER {
        resample(&pix, MASTER)
    } else {
        pix
    };
    Ok(OwnImage {
        id: hash(bytes),
        side,
        svg: false,
        source: Source::Raster(master),
    })
}

/// Halve a square pixmap by a 2 × 2 box (premultiplied: the average is right).
fn halve(p: &Pixmap) -> Pixmap {
    let s = p.width();
    let n = (s / 2).max(1);
    let mut out = Pixmap::new(n, n).expect("a non-zero side");
    let src = p.pixels();
    let dst = out.pixels_mut();
    for y in 0..n as usize {
        for x in 0..n as usize {
            let at = |dx: usize, dy: usize| {
                let xx = (2 * x + dx).min(s as usize - 1);
                let yy = (2 * y + dy).min(s as usize - 1);
                src[yy * s as usize + xx]
            };
            let q = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
            let avg = |f: fn(&tiny_skia::PremultipliedColorU8) -> u8| {
                ((q.iter().map(|c| f(c) as u16).sum::<u16>() + 2) / 4) as u8
            };
            let a = avg(|c| c.alpha());
            let c = |v: u8| v.min(a);
            dst[y * n as usize + x] = tiny_skia::PremultipliedColorU8::from_rgba(
                c(avg(|c| c.red())),
                c(avg(|c| c.green())),
                c(avg(|c| c.blue())),
                a,
            )
            .unwrap_or(tiny_skia::PremultipliedColorU8::TRANSPARENT);
        }
    }
    out
}

/// A square pixmap at `px`: halved while it is at least twice as large, then one bicubic
/// step.
fn resample(p: &Pixmap, px: u32) -> Pixmap {
    let mut cur = p.clone();
    while cur.width() >= px * 2 && cur.width() > 1 {
        cur = halve(&cur);
    }
    if cur.width() == px {
        return cur;
    }
    let mut out = Pixmap::new(px, px).expect("a non-zero side");
    let k = px as f32 / cur.width() as f32;
    out.draw_pixmap(
        0,
        0,
        cur.as_ref(),
        &tiny_skia::PixmapPaint {
            quality: tiny_skia::FilterQuality::Bicubic,
            ..Default::default()
        },
        tiny_skia::Transform::from_scale(k, k),
        None,
    );
    out
}

/// Read a picture the user chose, check it, and copy it into `dir`: the copy's file name
/// and the picture. Older copies past [`KEEP`] are removed.
pub fn adopt(src: &Path, dir: &Path) -> Result<(String, OwnImage), Problem> {
    let len = std::fs::metadata(src)
        .map_err(|_| Problem::Unreadable)?
        .len();
    if len > MAX_BYTES {
        return Err(Problem::TooLarge);
    }
    let bytes = std::fs::read(src).map_err(|_| Problem::Unreadable)?;
    let img = OwnImage::decode(&bytes)?;
    let name = format!("{STEM}{:016x}.{}", img.id, img.ext());
    std::fs::create_dir_all(dir).map_err(|_| Problem::Copy)?;
    let to = dir.join(&name);
    if !to.exists() {
        // Written beside, then renamed: a reader never sees half a file.
        let tmp = dir.join(format!("{name}.part"));
        std::fs::write(&tmp, &bytes).map_err(|_| Problem::Copy)?;
        std::fs::rename(&tmp, &to).map_err(|_| {
            let _ = std::fs::remove_file(&tmp);
            Problem::Copy
        })?;
    } else {
        // Touched, so the newest-first order keeps it.
        let _ = std::fs::write(&to, &bytes);
    }
    prune(dir, &name);
    Ok((name, img))
}

/// Keep the newest [`KEEP`] copies (and `keep`); remove the rest. Ordered by time, then by
/// name — never by the directory's order.
fn prune(dir: &Path, keep: &str) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut copies: Vec<(std::time::SystemTime, String)> = rd
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let ours = name.starts_with(STEM) && (name.ends_with(".png") || name.ends_with(".svg"));
            let t = e.metadata().ok()?.modified().ok()?;
            ours.then_some((t, name))
        })
        .collect();
    copies.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    for (_, name) in copies.into_iter().skip(KEEP) {
        if name != keep {
            let _ = std::fs::remove_file(dir.join(name));
        }
    }
}

/// Read a kept copy again (at start, or when the appearance names another).
pub fn load(dir: &Path, file: &str) -> Result<OwnImage, Problem> {
    // Only a copy of ours, by name: a hand-edited file cannot point outside the folder.
    if !file.starts_with(STEM) || file.contains(['/', '\\']) || file.contains("..") {
        return Err(Problem::Unreadable);
    }
    let bytes = std::fs::read(dir.join(file)).map_err(|_| Problem::Unreadable)?;
    OwnImage::decode(&bytes)
}

/// A picture being checked on a worker.
pub struct Job {
    rx: mpsc::Receiver<Result<(String, OwnImage), Problem>>,
    /// The file the user chose.
    pub from: PathBuf,
}

impl Job {
    /// Check `src` and copy it into `dir`, on a worker.
    pub fn start(src: PathBuf, dir: PathBuf) -> Job {
        let (tx, rx) = mpsc::channel();
        let from = src.clone();
        std::thread::Builder::new()
            .name("cantus-own-logo".into())
            .spawn(move || {
                let _ = tx.send(adopt(&src, &dir));
            })
            .expect("a thread");
        Job { rx, from }
    }

    /// The outcome, once there is one.
    pub fn poll(&self) -> Option<Result<(String, Arc<OwnImage>), Problem>> {
        match self.rx.try_recv() {
            Ok(r) => Some(r.map(|(n, i)| (n, Arc::new(i)))),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Err(Problem::Unreadable)),
        }
    }

    /// Wait for the outcome (tests, and the shooters).
    pub fn wait(&self) -> Result<(String, Arc<OwnImage>), Problem> {
        match self.rx.recv() {
            Ok(r) => r.map(|(n, i)| (n, Arc::new(i))),
            Err(_) => Err(Problem::Unreadable),
        }
    }
}

/// The kept copy the interface wears, loaded on a worker the first time it is asked for.
#[derive(Default)]
enum Slot {
    #[default]
    None,
    Loading(PathBuf, mpsc::Receiver<Result<OwnImage, Problem>>),
    Ready(PathBuf, Arc<OwnImage>),
    Failed(PathBuf, Problem),
}

fn slot() -> &'static Mutex<Slot> {
    static S: std::sync::OnceLock<Mutex<Slot>> = std::sync::OnceLock::new();
    S.get_or_init(|| Mutex::new(Slot::None))
}

/// What [`current`] knows of a kept copy.
#[derive(Clone, Debug)]
pub enum Now {
    /// Read and checked.
    Ready(Arc<OwnImage>),
    /// Being read (ask again next frame).
    Loading,
    /// It could not be read (moved, deleted, damaged): Cantus's logo is worn meanwhile.
    Failed(Problem),
}

/// The kept copy `dir/file`: ready, loading (a worker reads it; nothing waits), or failed.
pub fn current(dir: &Path, file: &str) -> Now {
    let path = dir.join(file);
    let mut s = slot().lock().unwrap_or_else(|e| e.into_inner());
    if let Slot::Loading(p, rx) = &*s {
        if *p == path {
            match rx.try_recv() {
                Ok(Ok(img)) => *s = Slot::Ready(path.clone(), Arc::new(img)),
                Ok(Err(e)) => *s = Slot::Failed(path.clone(), e),
                Err(mpsc::TryRecvError::Empty) => return Now::Loading,
                Err(mpsc::TryRecvError::Disconnected) => {
                    *s = Slot::Failed(path.clone(), Problem::Unreadable)
                }
            }
        }
    }
    match &*s {
        Slot::Ready(p, img) if *p == path => return Now::Ready(img.clone()),
        Slot::Failed(p, e) if *p == path => return Now::Failed(e.clone()),
        _ => {}
    }
    let (tx, rx) = mpsc::channel();
    let (d, f) = (dir.to_path_buf(), file.to_string());
    let spawned = std::thread::Builder::new()
        .name("cantus-own-logo-load".into())
        .spawn(move || {
            let _ = tx.send(load(&d, &f));
        });
    if spawned.is_err() {
        *s = Slot::Failed(path, Problem::Unreadable);
        return Now::Failed(Problem::Unreadable);
    }
    *s = Slot::Loading(path, rx);
    Now::Loading
}

/// Hand a picture just checked by a [`Job`] to [`current`], so it is not read again.
pub fn remember(dir: &Path, file: &str, img: Arc<OwnImage>) {
    let mut s = slot().lock().unwrap_or_else(|e| e.into_inner());
    *s = Slot::Ready(dir.join(file), img);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A square PNG of `w` × `h`: a disc on a transparent ground.
    pub fn png_bytes(w: u32, h: u32) -> Vec<u8> {
        let mut pix = Pixmap::new(w, h).unwrap();
        let mut paint = tiny_skia::Paint::default();
        paint.set_color_rgba8(200, 120, 40, 255);
        let r = w.min(h) as f32 * 0.4;
        let path = tiny_skia::PathBuilder::from_circle(w as f32 * 0.5, h as f32 * 0.5, r).unwrap();
        pix.fill_path(
            &path,
            &paint,
            tiny_skia::FillRule::Winding,
            tiny_skia::Transform::identity(),
            None,
        );
        pix.encode_png().unwrap()
    }

    const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><rect x="10" y="10" width="80" height="80" rx="16" fill="#2a6"/></svg>"##;

    #[test]
    fn a_good_png_and_svg_decode_and_render_at_every_icon_size() {
        for bytes in [
            png_bytes(300, 300),
            png_bytes(1024, 1024),
            SVG.as_bytes().to_vec(),
        ] {
            let img = OwnImage::decode(&bytes).expect("decodes");
            for px in [16, 24, 32, 48, 64, 256] {
                let p = img.render(px).unwrap();
                assert_eq!((p.width(), p.height()), (px, px));
                let c = p.pixel(px / 2, px / 2).unwrap();
                assert!(c.alpha() > 200, "{px}: the middle is drawn");
                assert_eq!(p.pixel(0, 0).unwrap().alpha(), 0, "{px}: the corner is not");
            }
        }
    }

    #[test]
    fn bad_pictures_are_refused_with_their_reason() {
        assert_eq!(
            OwnImage::decode(&png_bytes(400, 300)).unwrap_err(),
            Problem::NotSquare(400, 300)
        );
        assert_eq!(
            OwnImage::decode(&png_bytes(128, 128)).unwrap_err(),
            Problem::TooSmall(128)
        );
        assert_eq!(
            OwnImage::decode(b"GIF89a....").unwrap_err(),
            Problem::Format
        );
        let mut cut = png_bytes(300, 300);
        cut.truncate(cut.len() / 2);
        assert_eq!(OwnImage::decode(&cut).unwrap_err(), Problem::Broken);
        let wide = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 100"><rect width="200" height="100"/></svg>"#;
        assert_eq!(
            OwnImage::decode(wide.as_bytes()).unwrap_err(),
            Problem::NotSquare(200, 100)
        );
        let empty = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><text x="10" y="50">Hi</text></svg>"#;
        assert_eq!(
            OwnImage::decode(empty.as_bytes()).unwrap_err(),
            Problem::Empty
        );
        assert_eq!(OwnImage::decode(b"<svg").unwrap_err(), Problem::Broken);
        for p in [
            Problem::NotSquare(4, 3),
            Problem::TooSmall(9),
            Problem::Format,
        ] {
            assert!(!p.message().is_empty());
        }
    }

    #[test]
    fn a_copy_is_kept_by_its_content_and_old_copies_go() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("in");
        std::fs::create_dir_all(&src).unwrap();
        let keep = dir.path().join("settings");
        let mut names = Vec::new();
        for side in [256, 260, 264, 268, 272, 276] {
            let f = src.join(format!("{side}.png"));
            std::fs::write(&f, png_bytes(side, side)).unwrap();
            let (name, _) = adopt(&f, &keep).unwrap();
            assert!(name.starts_with(STEM) && name.ends_with(".png"));
            names.push(name);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let left: Vec<_> = std::fs::read_dir(&keep).unwrap().flatten().collect();
        assert_eq!(left.len(), KEEP, "the newest {KEEP} stay");
        assert!(keep.join(names.last().unwrap()).exists());
        assert!(load(&keep, names.last().unwrap()).is_ok());
        assert_eq!(load(&keep, "../x.png").unwrap_err(), Problem::Unreadable);
    }
}
