//! The saxophone's pictures (round 51, the face of Halitus): the files the program carries,
//! put together into the textures the scene paints.
//!
//! - **The files** (`assets/halitus/`, 1.34 MB; Cantus's own: the instrument is modelled and
//!   lit by `tools/design/r51halitus`, with no photograph and no generated image in it; their
//!   hashes are held by a test). For each instrument: the picture at rest; the *cut*, the
//!   keywork's share of each pixel; the keys that move, pressed, in one sheet, and that
//!   sheet's two masks (red: where the pressed key replaces the picture; green: the keywork's
//!   share there); the curtain with the instrument's shadow, for dark themes and light ones.
//! - **[`Rest`]** is one instrument decoded: made on a worker when its window first shows it,
//!   shared, never changed.
//! - **[`Held`]** is what is on it now: the picture and the cut with the keys of a fingering
//!   moved (`picture = rest·(1−red) + moved·red`, `cut = cut·(1−red) + green`). A change of
//!   fingering writes again only the places of the keys that moved, and letting go brings the
//!   picture at rest back to the byte.
//! - **[`Art`]** is the textures of the instrument a window shows, at the very pixels it is
//!   shown at: made whole on the worker once for each size, then patched where a key moves.
//!   Only the instrument shown is in memory, and only while its window is open.

use super::places::{Places, ALTO, TENOR};
use crate::kit::color::with_alpha;
use egui::{Color32, ColorImage, Context, TextureHandle, TextureId, TextureOptions};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;

/// The picture's size: board points, and pixels of the files.
pub const POINTS: (f32, f32) = (442.0, 526.0);
pub const PIXELS: [usize; 2] = [884, 1052];
/// The curtain's own size, pixels.
const CURTAIN: [usize; 2] = [221, 263];

/// One instrument's files.
struct Files {
    rest: &'static [u8],
    cut: &'static [u8],
    keys: &'static [u8],
    masks: &'static [u8],
    dark: &'static [u8],
    light: &'static [u8],
}

macro_rules! files {
    ($inst:literal) => {
        Files {
            rest: include_bytes!(concat!("../../../assets/halitus/halitus-", $inst, ".png")),
            cut: include_bytes!(concat!(
                "../../../assets/halitus/halitus-",
                $inst,
                "-cut.png"
            )),
            keys: include_bytes!(concat!(
                "../../../assets/halitus/halitus-",
                $inst,
                "-keys.png"
            )),
            masks: include_bytes!(concat!(
                "../../../assets/halitus/halitus-",
                $inst,
                "-masks.png"
            )),
            dark: include_bytes!(concat!(
                "../../../assets/halitus/halitus-",
                $inst,
                "-noche.png"
            )),
            light: include_bytes!(concat!(
                "../../../assets/halitus/halitus-",
                $inst,
                "-papel.png"
            )),
        }
    };
}

/// The alto's files and the tenor's.
static FILES: [Files; 2] = [files!("alto"), files!("tenor")];

/// Instrument `inst`'s places (0 alto, 1 tenor).
pub fn places(inst: usize) -> &'static Places {
    [&ALTO, &TENOR][inst.min(1)]
}

/// A PNG's pixels, `N` channels of eight bits each; `None` when it is not one of that shape.
fn decode<const N: usize>(bytes: &[u8]) -> Option<([usize; 2], Vec<[u8; N]>)> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut buf).ok()?;
    let size = [frame.width as usize, frame.height as usize];
    if frame.color_type.samples() != N || buf.len() < size[0] * size[1] * N {
        return None;
    }
    let px = buf[..size[0] * size[1] * N]
        .chunks_exact(N)
        .map(|c| std::array::from_fn(|i| c[i]))
        .collect();
    Some((size, px))
}

/// One instrument as decoded, every key at rest.
pub struct Rest {
    pub inst: usize,
    /// Straight alpha, as the files are.
    picture: Vec<[u8; 4]>,
    cut: Vec<[u8; 1]>,
    sheet_w: usize,
    keys: Vec<[u8; 4]>,
    masks: Vec<[u8; 3]>,
    /// The sheet's keys in the order they are laid on: their names'.
    order: Vec<usize>,
}

impl Rest {
    pub fn load(inst: usize) -> Option<Rest> {
        let f = &FILES[inst.min(1)];
        let (size, picture) = decode::<4>(f.rest)?;
        let (cs, cut) = decode::<1>(f.cut)?;
        let (ks, keys) = decode::<4>(f.keys)?;
        let (ms, masks) = decode::<3>(f.masks)?;
        if size != PIXELS || cs != PIXELS || ks != ms {
            return None;
        }
        let sheet = &places(inst).sheet;
        let mut order: Vec<usize> = (0..sheet.len()).collect();
        order.sort_by_key(|i| sheet[*i].0);
        Some(Rest {
            inst: inst.min(1),
            picture,
            cut,
            sheet_w: ks[0],
            keys,
            masks,
            order,
        })
    }

    /// How much of the pixel (`x`, `y`) the keywork covers at rest, of 255.
    pub fn covers(&self, x: usize, y: usize) -> u8 {
        self.cut.get(y * PIXELS[0] + x).map_or(0, |c| c[0])
    }

    /// The sheet's bit of the key or cup `name`, 0 when it has no picture of its own.
    pub fn bit(&self, name: &str) -> u64 {
        places(self.inst)
            .sheet
            .iter()
            .position(|(n, _)| *n == name)
            .map_or(0, |i| 1 << i)
    }
}

/// A premultiplied pixel and the keywork's share of it, 0 … 255.
type Px = ([u8; 4], u8);

/// What is on the picture now: [`Rest`] with some keys moved.
pub struct Held {
    pub rest: Arc<Rest>,
    /// Premultiplied, with the keywork's share beside it.
    now: Vec<Px>,
    down: u64,
}

fn premultiplied(p: [u8; 4], cut: u8) -> [f32; 5] {
    let a = f32::from(p[3]) / 255.0;
    [
        f32::from(p[0]) * a,
        f32::from(p[1]) * a,
        f32::from(p[2]) * a,
        f32::from(p[3]),
        f32::from(cut),
    ]
}

fn stored(p: [f32; 5]) -> Px {
    let b = |v: f32| (v + 0.5).clamp(0.0, 255.0) as u8;
    ([b(p[0]), b(p[1]), b(p[2]), b(p[3])], b(p[4]))
}

/// A box in the picture's pixels: left, top, right, bottom (past the end).
pub type Box4 = [usize; 4];

impl Held {
    pub fn new(rest: Arc<Rest>) -> Held {
        let now = rest
            .picture
            .iter()
            .zip(&rest.cut)
            .map(|(p, c)| stored(premultiplied(*p, c[0])))
            .collect();
        Held { rest, now, down: 0 }
    }

    /// Which of the sheet's keys are moved.
    pub fn down(&self) -> u64 {
        self.down
    }

    /// Move the keys of `down` (the sheet's bits) and let go of the others: the places written
    /// again.
    pub fn hold(&mut self, down: u64) -> Vec<Box4> {
        let changed = self.down ^ down;
        self.down = down;
        let sheet = &places(self.rest.inst).sheet;
        let mut out = Vec::new();
        for (i, (_, [_, _, w, h, x, y])) in sheet.iter().enumerate() {
            if changed & (1 << i) != 0 {
                let (x, y) = (usize::from(*x), usize::from(*y));
                let place = [x, y, x + usize::from(*w), y + usize::from(*h)];
                self.write(place);
                out.push(place);
            }
        }
        out
    }

    /// Write `place` again from the picture at rest and every key down that reaches into it,
    /// in their order.
    fn write(&mut self, [x0, y0, x1, y1]: Box4) {
        let (r, sheet) = (&self.rest, &places(self.rest.inst).sheet);
        let (x1, y1) = (x1.min(PIXELS[0]), y1.min(PIXELS[1]));
        for y in y0..y1 {
            for x in x0..x1 {
                let at = y * PIXELS[0] + x;
                let mut p = premultiplied(r.picture[at], r.cut[at][0]);
                for i in r.order.iter().filter(|i| self.down & (1 << **i) != 0) {
                    let [sx, sy, w, h, px, py] = sheet[*i].1.map(usize::from);
                    if x < px || y < py || x >= px + w || y >= py + h {
                        continue;
                    }
                    let from = (sy + y - py) * r.sheet_w + sx + x - px;
                    let [red, green, _] = r.masks[from].map(|v| f32::from(v) / 255.0);
                    let k = premultiplied(r.keys[from], 0);
                    for c in 0..4 {
                        p[c] = p[c] * (1.0 - red) + k[c] * red;
                    }
                    p[4] = p[4] * (1.0 - red) + 255.0 * green;
                }
                self.now[at] = stored(p);
            }
        }
    }

    /// The picture's pixel, premultiplied, and the keywork's share there (tests).
    pub fn pixel(&self, x: usize, y: usize) -> Px {
        self.now[y * PIXELS[0] + x]
    }
}

/// `place` of the picture at `size` pixels: each the mean of the picture's pixels it covers
/// (as many of them as it is smaller). `read` gives a pixel of the picture, four channels
/// premultiplied, 0 … 255.
fn shrink(size: [usize; 2], place: Box4, read: impl Fn(usize, usize) -> [f32; 4]) -> ColorImage {
    let r = [
        PIXELS[0] as f32 / size[0] as f32,
        PIXELS[1] as f32 / size[1] as f32,
    ];
    let [x0, y0, x1, y1] = place;
    let mut out = Vec::with_capacity((x1 - x0) * (y1 - y0) * 4);
    // The share of source pixel `s` in the span `a … z`.
    let share = |s: usize, a: f32, z: f32| (z.min(s as f32 + 1.0) - a.max(s as f32)).max(0.0);
    for y in y0..y1 {
        let (ya, yz) = (y as f32 * r[1], (y + 1) as f32 * r[1]);
        for x in x0..x1 {
            let (xa, xz) = (x as f32 * r[0], (x + 1) as f32 * r[0]);
            let (mut sum, mut all) = ([0.0f32; 4], 0.0f32);
            for sy in ya as usize..(yz.ceil() as usize).min(PIXELS[1]) {
                let wy = share(sy, ya, yz);
                for sx in xa as usize..(xz.ceil() as usize).min(PIXELS[0]) {
                    let w = wy * share(sx, xa, xz);
                    if w > 0.0 {
                        let p = read(sx, sy);
                        for c in 0..4 {
                            sum[c] += p[c] * w;
                        }
                        all += w;
                    }
                }
            }
            for s in sum {
                out.push((s / all.max(1e-6) + 0.5) as u8);
            }
        }
    }
    ColorImage::from_rgba_premultiplied([x1 - x0, y1 - y0], &out)
}

/// Where the picture's `place` falls at `size` pixels, whole pixels round it.
fn seen(size: [usize; 2], place: Box4) -> Box4 {
    let at = |v: usize, i: usize| v as f32 * size[i] as f32 / PIXELS[i] as f32;
    [
        at(place[0], 0).floor() as usize,
        at(place[1], 1).floor() as usize,
        (at(place[2], 0).ceil() as usize).min(size[0]),
        (at(place[3], 1).ceil() as usize).min(size[1]),
    ]
}

fn wide(p: [u8; 4]) -> [f32; 4] {
    p.map(f32::from)
}

/// The keywork alone: the picture's colour by the keywork's share.
fn works((p, cut): Px) -> [f32; 4] {
    let k = f32::from(cut) / f32::from(p[3]).max(1.0);
    let [r, g, b, _] = p;
    [
        f32::from(r) * k,
        f32::from(g) * k,
        f32::from(b) * k,
        f32::from(cut),
    ]
}

/// The curtain at `size` pixels from its small file: a smooth surface through it (a cubic
/// B-spline, so its pleats have no corners), its steps of one level broken up by an ordered
/// pattern, so a slow shade never bands.
fn curtain(inst: usize, light: bool, size: [usize; 2]) -> Option<ColorImage> {
    let f = &FILES[inst.min(1)];
    let (cs, px) = decode::<3>(if light { f.light } else { f.dark })?;
    if cs != CURTAIN {
        return None;
    }
    let weights = |v: f32| {
        let i = v.floor();
        let t = v - i;
        let u = 1.0 - t;
        let w = [
            u * u * u / 6.0,
            (3.0 * t * t * t - 6.0 * t * t + 4.0) / 6.0,
            (3.0 * u * u * u - 6.0 * u * u + 4.0) / 6.0,
            t * t * t / 6.0,
        ];
        (i as isize - 1, w)
    };
    let along = |n: usize, from: usize| -> Vec<(isize, [f32; 4])> {
        (0..n)
            .map(|i| weights((i as f32 + 0.5) * from as f32 / n as f32 - 0.5))
            .collect()
    };
    let (xs, ys) = (along(size[0], cs[0]), along(size[1], cs[1]));
    let clamp = |v: isize, n: usize| v.clamp(0, n as isize - 1) as usize;
    // Down first: each row of the size asked, as wide as the file.
    let mut rows = Vec::with_capacity(size[1] * cs[0]);
    for (y, w) in &ys {
        for x in 0..cs[0] {
            let mut sum = [0.0f32; 3];
            for (j, w) in w.iter().enumerate() {
                let p = px[clamp(y + j as isize, cs[1]) * cs[0] + x];
                for c in 0..3 {
                    sum[c] += f32::from(p[c]) * w;
                }
            }
            rows.push(sum);
        }
    }
    const DITHER: [[f32; 4]; 4] = [
        [0.0, 8.0, 2.0, 10.0],
        [12.0, 4.0, 14.0, 6.0],
        [3.0, 11.0, 1.0, 9.0],
        [15.0, 7.0, 13.0, 5.0],
    ];
    let mut out = Vec::with_capacity(size[0] * size[1] * 4);
    for y in 0..size[1] {
        for (x, (from, w)) in xs.iter().enumerate() {
            let mut sum = [0.0f32; 3];
            for (j, w) in w.iter().enumerate() {
                let p = rows[y * cs[0] + clamp(from + j as isize, cs[0])];
                for c in 0..3 {
                    sum[c] += p[c] * w;
                }
            }
            let up = (DITHER[y % 4][x % 4] + 0.5) / 16.0;
            out.extend(sum.map(|v| (v + up).clamp(0.0, 255.0) as u8));
            out.push(255);
        }
    }
    Some(ColorImage::from_rgba_premultiplied(size, &out))
}

/// Blur `a` (one channel, `w` wide) by a Gaussian of `sigma` pixels, as three boxes.
fn blur(a: &mut [f32], w: usize, sigma: f32) {
    let h = a.len() / w;
    let r = ((sigma * sigma * 4.0 + 1.0).sqrt() * 0.5).round().max(1.0) as usize;
    let mut line = Vec::new();
    let mut pass = |a: &mut [f32], n: usize, at: &dyn Fn(usize) -> usize| {
        line.clear();
        line.extend((0..n).map(|i| a[at(i)]));
        let get = |i: isize| line[i.clamp(0, n as isize - 1) as usize];
        let mut sum: f32 = (-(r as isize)..=r as isize).map(get).sum();
        for i in 0..n {
            a[at(i)] = sum / (2 * r + 1) as f32;
            sum += get((i + r + 1) as isize) - get(i as isize - r as isize);
        }
    };
    for _ in 0..3 {
        for y in 0..h {
            pass(a, w, &|x| y * w + x);
        }
        for x in 0..w {
            pass(a, h, &|y| y * w + x);
        }
    }
}

/// The light in the bell's mouth and round it, for the note that leaves there, as bright as
/// *ff* makes it: the mouth takes the breath's colour and keeps its own light and shade. Its
/// box in the picture's pixels, and its pixels (premultiplied; the light laid round the mouth
/// covers only a part of what it adds).
fn bell(rest: &Rest, air: [f32; 3]) -> (Box4, Vec<[f32; 4]>) {
    const ROOM: f32 = 66.0;
    let lip = &places(rest.inst).lip;
    let ends = |i: usize| {
        let v = lip.iter().map(|p| p[i] * 2.0);
        let (lo, hi) = v.fold((f32::MAX, f32::MIN), |(a, z), v| (a.min(v), z.max(v)));
        let n = PIXELS[i] as f32;
        (
            (lo - ROOM).max(0.0) as usize,
            (hi + ROOM).min(n).ceil() as usize,
        )
    };
    let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
    let (w, h) = (x1 - x0, y1 - y0);
    // The mouth: inside the lip's outline.
    let mut mouth = vec![0.0f32; w * h];
    for (i, m) in mouth.iter_mut().enumerate() {
        let (x, y) = ((x0 + i % w) as f32 + 0.5, (y0 + i / w) as f32 + 0.5);
        let mut inside = false;
        for k in 0..lip.len() {
            let ([ax, ay], [bx, by]) = (lip[k], lip[(k + 1) % lip.len()]);
            let (ax, ay, bx, by) = (ax * 2.0, ay * 2.0, bx * 2.0, by * 2.0);
            if (ay > y) != (by > y) && x < (bx - ax) * (y - ay) / (by - ay) + ax {
                inside = !inside;
            }
        }
        *m = if inside { 1.0 } else { 0.0 };
    }
    let (mut near, mut far) = (mouth.clone(), mouth.clone());
    blur(&mut near, w, 7.0);
    blur(&mut far, w, 26.0);
    let px = (0..w * h)
        .map(|i| {
            let at = (y0 + i / w) * PIXELS[0] + x0 + i % w;
            let p = premultiplied(rest.picture[at], 0).map(|v| v / 255.0);
            let v = (0.30 * p[0] + 0.55 * p[1] + 0.15 * p[2]).clamp(0.0, 1.0);
            let cover = 0.92 * near[i];
            let light = far[i] * (1.0 - mouth[i]) * 0.30;
            let under = 1.0 - 0.55 * light;
            let c = |a: f32| {
                let lit = a * (0.16 + 0.92 * v) + (v - 0.75).max(0.0) * 0.8;
                (lit.clamp(0.0, 1.0) * cover * under + a * light) * 255.0
            };
            let a = 1.0 - (1.0 - cover) * under;
            [c(air[0]), c(air[1]), c(air[2]), a * 255.0]
        })
        .collect();
    ([x0, y0, x1, y1], px)
}

// ---- on the screen --------------------------------------------------------------------------

/// What a window wants to show.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Want {
    pub inst: usize,
    /// A light theme's curtain.
    pub light: bool,
    /// The picture's size, pixels; never more than the files have.
    pub size: [usize; 2],
}

impl Want {
    pub fn new(inst: usize, light: bool, size: [f32; 2]) -> Want {
        let px = |i: usize| (size[i].round().max(1.0) as usize).min(PIXELS[i]);
        Want {
            inst: inst.min(1),
            light,
            size: [px(0), px(1)],
        }
    }
}

/// What the worker hands over: the instrument at rest at the size asked.
struct Made {
    want: Want,
    rest: Arc<Rest>,
    now: Option<Held>,
    picture: ColorImage,
    works: ColorImage,
    curtain: ColorImage,
    bell: (Box4, ColorImage),
}

/// Make `want`'s textures; `rest` is the instrument already decoded, if it was.
fn make(want: Want, rest: Option<Arc<Rest>>, air: [f32; 3]) -> Option<Made> {
    let (rest, now) = match rest.filter(|r| r.inst == want.inst) {
        Some(r) => (r, None),
        None => {
            let r = Arc::new(Rest::load(want.inst)?);
            (r.clone(), Some(Held::new(r)))
        }
    };
    let whole = [0, 0, want.size[0], want.size[1]];
    let px = |x: usize, y: usize| {
        let at = y * PIXELS[0] + x;
        stored(premultiplied(rest.picture[at], rest.cut[at][0]))
    };
    let picture = shrink(want.size, whole, |x, y| wide(px(x, y).0));
    let keywork = shrink(want.size, whole, |x, y| works(px(x, y)));
    let ([x0, y0, x1, y1], lit) = bell(&rest, air);
    let place = seen(want.size, [x0, y0, x1, y1]);
    let glow = shrink(want.size, place, |x, y| {
        if x < x0 || y < y0 || x >= x1 || y >= y1 {
            [0.0; 4]
        } else {
            lit[(y - y0) * (x1 - x0) + x - x0]
        }
    });
    Some(Made {
        want,
        now,
        picture,
        works: keywork,
        curtain: curtain(want.inst, want.light, want.size)?,
        bell: (place, glow),
        rest,
    })
}

/// The textures, ready to paint.
#[derive(Copy, Clone, Debug)]
pub struct Shown {
    pub picture: TextureId,
    pub works: TextureId,
    pub curtain: TextureId,
    pub bell: TextureId,
    /// Where the bell's light lies, in shares of the picture.
    pub bell_at: egui::Rect,
}

struct Loaded {
    want: Want,
    now: Held,
    picture: TextureHandle,
    works: TextureHandle,
    curtain: TextureHandle,
    bell: (egui::Rect, TextureHandle),
}

/// The pictures of the instrument one window shows.
#[derive(Default)]
pub struct Art {
    loaded: Option<Loaded>,
    coming: Option<Receiver<Option<Made>>>,
    /// What was asked for last: a picture that cannot be made is not asked for twice.
    asked: Option<Want>,
    /// How many times textures were made whole, and places of them written again (tests).
    pub made: u32,
    pub patched: u32,
}

impl std::fmt::Debug for Art {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Art")
            .field("shows", &self.shows())
            .field("asked", &self.asked)
            .field("made", &self.made)
            .field("patched", &self.patched)
            .finish_non_exhaustive()
    }
}

impl Art {
    /// What its textures are of.
    pub fn shows(&self) -> Option<Want> {
        self.loaded.as_ref().map(|l| l.want)
    }

    /// Whether a picture is on its way.
    pub fn building(&self) -> bool {
        self.coming.is_some()
    }

    /// The textures for `want` with the keys `down` moved: the ones there while others of
    /// another size or theme are made on the worker, none until the first are (or while
    /// another instrument's are).
    pub fn get<'n>(
        &mut self,
        ctx: &Context,
        want: Want,
        air: Color32,
        down: impl Iterator<Item = &'n str>,
    ) -> Option<Shown> {
        self.take(ctx);
        if self.shows() != Some(want) && self.asked != Some(want) && self.coming.is_none() {
            self.ask(ctx, want, air);
        }
        let l = self.loaded.as_mut().filter(|l| l.want.inst == want.inst)?;
        let bits = down.fold(0, |b, name| b | l.now.rest.bit(name));
        if bits != l.now.down() {
            let places = l.now.hold(bits);
            self.patched += places.len() as u32;
            for p in places {
                l.write(p);
            }
        }
        Some(Shown {
            picture: l.picture.id(),
            works: l.works.id(),
            curtain: l.curtain.id(),
            bell: l.bell.1.id(),
            bell_at: l.bell.0,
        })
    }

    fn ask(&mut self, ctx: &Context, want: Want, air: Color32) {
        self.asked = Some(want);
        let rest = self.loaded.as_ref().map(|l| l.now.rest.clone());
        let air = [air.r(), air.g(), air.b()].map(|v| f32::from(v) / 255.0);
        let (tx, rx) = channel();
        if crate::scene::blocking() {
            let _ = tx.send(make(want, rest, air));
            self.coming = Some(rx);
            self.take(ctx);
            return;
        }
        let ctx = ctx.clone();
        let started = std::thread::Builder::new()
            .name("halitus-art".into())
            .spawn(move || {
                let made = make(want, rest, air);
                // (Nobody waits any more: the window closed meanwhile.)
                if tx.send(made).is_ok() {
                    ctx.request_repaint();
                }
            });
        self.coming = started.is_ok().then_some(rx);
    }

    /// Take in what the worker made.
    fn take(&mut self, ctx: &Context) {
        let made = match self.coming.as_ref().map(Receiver::try_recv) {
            None | Some(Err(TryRecvError::Empty)) => return,
            Some(Ok(made)) => made,
            Some(Err(TryRecvError::Disconnected)) => None,
        };
        self.coming = None;
        let Some(m) = made else {
            log::error!("halitus: its pictures could not be made");
            return;
        };
        self.made += 1;
        let load =
            |name: &str, img: ColorImage| ctx.load_texture(name, img, TextureOptions::LINEAR);
        let mut now = match (m.now, self.loaded.take()) {
            (Some(n), _) => n,
            (None, Some(l)) if Arc::ptr_eq(&l.now.rest, &m.rest) => l.now,
            (None, _) => Held::new(m.rest),
        };
        let [w, h] = m.want.size.map(|v| v as f32);
        let [x0, y0, x1, y1] = m.bell.0.map(|v| v as f32);
        let bell_at =
            egui::Rect::from_min_max(egui::pos2(x0 / w, y0 / h), egui::pos2(x1 / w, y1 / h));
        // The textures come at rest: what is held is written into them again.
        let down = now.down();
        now.hold(0);
        let mut l = Loaded {
            want: m.want,
            picture: load("halitus-picture", m.picture),
            works: load("halitus-keywork", m.works),
            curtain: load("halitus-curtain", m.curtain),
            bell: (bell_at, load("halitus-bell", m.bell.1)),
            now,
        };
        for p in l.now.hold(down) {
            l.write(p);
        }
        self.loaded = Some(l);
    }
}

impl Loaded {
    /// Write `place` of the picture into the two textures.
    fn write(&mut self, place: Box4) {
        let size = self.want.size;
        let to = seen(size, place);
        let at = [to[0], to[1]];
        if to[2] <= to[0] || to[3] <= to[1] {
            return;
        }
        let now = &self.now;
        let picture = shrink(size, to, |x, y| wide(now.pixel(x, y).0));
        let keywork = shrink(size, to, |x, y| works(now.pixel(x, y)));
        self.picture
            .set_partial(at, picture, TextureOptions::LINEAR);
        self.works.set_partial(at, keywork, TextureOptions::LINEAR);
    }
}

// ---- the small pictures ---------------------------------------------------------------------

/// The two instruments at rest, small: their pixels' box and themselves, 336 pixels tall.
type Small = [(ColorImage, f32); 2];

static SMALL: std::sync::OnceLock<Option<Small>> = std::sync::OnceLock::new();
/// The windows waiting for them.
static WAITING: std::sync::Mutex<Option<Vec<Context>>> = std::sync::Mutex::new(None);

/// Decode both pictures and keep them 336 pixels tall, cut to the instrument (its peg left
/// out), each with its width over its height.
fn small() -> Option<Small> {
    let one = |inst: usize| {
        let (size, px) = decode::<4>(FILES[inst].rest)?;
        let on = |x: usize, y: usize| px[y * size[0] + x][3] > 76;
        let mut b = [size[0], size[1], 0, 0];
        for y in 0..size[1] {
            for x in 0..size[0] {
                if on(x, y) {
                    b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
                }
            }
        }
        let (x0, y0) = (b[0].saturating_sub(4), b[1].saturating_sub(4));
        let (w, h) = (b[2] + 4 - x0, b[3].saturating_sub(30) - y0);
        let to = [(w * 336).div_ceil(h), 336];
        let read = |x: usize, y: usize| px[(y0 + y) * size[0] + (x0 + x).min(size[0] - 1)];
        Some((mean([w, h], to, read), w as f32 / h as f32))
    };
    Some([one(0)?, one(1)?])
}

/// A picture of `from` pixels at `to`, each the mean of the ones it covers; `read` is
/// straight, or premultiplied with an alpha of 255.
fn mean(from: [usize; 2], to: [usize; 2], read: impl Fn(usize, usize) -> [u8; 4]) -> ColorImage {
    let mut out = Vec::with_capacity(to[0] * to[1] * 4);
    let span = |i: usize, k: usize| {
        let a = i * from[k] / to[k];
        a..((i + 1) * from[k]).div_ceil(to[k]).max(a + 1).min(from[k])
    };
    for y in 0..to[1] {
        for x in 0..to[0] {
            let (mut sum, mut n) = ([0.0f32; 5], 0.0);
            for sy in span(y, 1) {
                for sx in span(x, 0) {
                    let p = premultiplied(read(sx, sy), 0);
                    for c in 0..5 {
                        sum[c] += p[c];
                    }
                    n += 1.0;
                }
            }
            out.extend(sum[..4].iter().map(|s| (s / n + 0.5) as u8));
        }
    }
    ColorImage::from_rgba_premultiplied(to, &out)
}

/// The small pictures a window has on its screen, by instrument and height in pixels.
type Tiles = Vec<((usize, usize), TextureHandle)>;

/// Instrument `inst` at rest, `high` pixels tall, and its width over its height: decoded once
/// on a worker the first time any window asks, made for each height once. `None` until then.
pub fn tile(ctx: &Context, inst: usize, high: f32) -> Option<(TextureId, f32)> {
    let inst = inst.min(1);
    let high = (high.round().max(8.0) as usize).min(336);
    let made = match SMALL.get() {
        Some(s) => s.as_ref()?,
        None if crate::scene::blocking() => SMALL.get_or_init(small).as_ref()?,
        None => {
            let mut w = WAITING.lock().unwrap_or_else(|e| e.into_inner());
            match w.as_mut() {
                Some(all) => {
                    if !all.contains(ctx) {
                        all.push(ctx.clone());
                    }
                }
                None => {
                    *w = Some(vec![ctx.clone()]);
                    let _ = std::thread::Builder::new()
                        .name("halitus-tiles".into())
                        .spawn(|| {
                            SMALL.get_or_init(small);
                            let mut w = WAITING.lock().unwrap_or_else(|e| e.into_inner());
                            for c in w.iter_mut().flat_map(|w| w.drain(..)) {
                                c.request_repaint();
                            }
                        });
                }
            }
            return None;
        }
    };
    let (img, wide) = &made[inst];
    let key = egui::Id::new("halitus-tiles");
    let there = ctx.data(|d| {
        let t = d.get_temp::<Arc<Tiles>>(key)?;
        t.iter()
            .find(|(k, _)| *k == (inst, high))
            .map(|(_, h)| h.id())
    });
    if let Some(id) = there {
        return Some((id, *wide));
    }
    let to = [((high as f32 * wide).round() as usize).max(1), high];
    let read = |x: usize, y: usize| {
        let p = img.pixels[y * img.size[0] + x];
        // `mean` reads straight alpha: what is there is premultiplied.
        p.to_srgba_unmultiplied()
    };
    let shot = mean(img.size, to, read);
    let handle = ctx.load_texture("halitus-tile", shot, TextureOptions::LINEAR);
    let id = handle.id();
    ctx.data_mut(|d| {
        let mut t: Tiles = d
            .get_temp::<Arc<Tiles>>(key)
            .map(|t| t.as_ref().clone())
            .unwrap_or_default();
        // The heights of a window being resized: the oldest go.
        if t.len() >= 12 {
            drop(t.remove(0));
        }
        t.push(((inst, high), handle));
        d.insert_temp(key, Arc::new(t));
    });
    Some((id, *wide))
}

/// The breath's light laid on what is there: `air` at strength `a`, covering only a part of
/// what it adds.
pub fn glow(air: Color32, a: f32) -> Color32 {
    with_alpha(air, 0.55 * a) + with_alpha(air, 0.45 * a).additive()
}

#[cfg(test)]
mod tests {
    use super::super::fingers;
    use super::*;

    fn held(inst: usize, key: u8) -> Held {
        let mut h = Held::new(Arc::new(Rest::load(inst).unwrap()));
        let bits = fingers::of(inst, key)
            .down()
            .fold(0, |b, n| b | h.rest.bit(n));
        h.hold(bits);
        h
    }

    /// The alto's A4, put together from the files, is the design's own: `ref-alto-69.png`,
    /// which `picture.py` made in Python from the same files, within a level.
    #[test]
    fn a_fingering_is_put_together_as_the_design_does() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/round51/halitus-face/layers/ref-alto-69.png");
        let (size, want) = decode::<4>(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(size, PIXELS);
        let h = held(0, 69);
        assert!(h.down().count_ones() >= 6, "{:b}", h.down());
        let (mut moved, rest) = (0, Held::new(h.rest.clone()));
        for (i, p) in want.iter().enumerate() {
            let want = premultiplied(*p, 0);
            let (x, y) = (i % size[0], i / size[0]);
            let got = h.pixel(x, y).0;
            for c in 0..4 {
                let off = (f32::from(got[c]) - want[c]).abs();
                assert!(off <= 1.51, "({x}, {y}) channel {c}: {got:?}, {want:?}");
            }
            moved += usize::from(got != rest.pixel(x, y).0);
        }
        assert!(moved > 5_000, "only {moved} pixels moved");
    }

    /// Holding any note and letting go brings the picture at rest back, to the byte; so does
    /// going from note to note.
    #[test]
    fn letting_go_brings_the_rest_back_to_the_byte() {
        for inst in [0, 1] {
            let mut h = Held::new(Arc::new(Rest::load(inst).unwrap()));
            let rest = h.now.clone();
            let line = [58u8, 71, 89, 66, 70, 81, 61];
            for w in line {
                let bits = fingers::written(w).down().fold(0, |b, n| b | h.rest.bit(n));
                h.hold(bits);
                assert!(h.now != rest, "{inst}: written {w} moved nothing");
                let mut fresh = Held::new(h.rest.clone());
                fresh.hold(bits);
                assert!(h.now == fresh.now, "{inst}: {w} depends on what was held");
            }
            h.hold(0);
            assert!(h.now == rest, "{inst}: not the picture at rest");
        }
    }

    /// Every key and cup a fingering moves is in the sheet, and every place of the sheet lies
    /// inside its sheet and inside the picture.
    #[test]
    fn every_place_of_the_sheet_is_inside() {
        for inst in [0, 1] {
            let r = Rest::load(inst).unwrap();
            let rows = r.keys.len() / r.sheet_w;
            for (name, p) in &places(inst).sheet {
                let [sx, sy, w, h, x, y] = p.map(usize::from);
                assert!(sx + w <= r.sheet_w && sy + h <= rows, "{inst} {name}");
                assert!(x + w <= PIXELS[0] && y + h <= PIXELS[1], "{inst} {name}");
            }
            for w in fingers::WRITTEN {
                for name in fingers::written(w).down() {
                    assert!(r.bit(name) != 0, "{inst}: {name} has no picture");
                }
            }
        }
    }

    /// A place written again is what the whole picture made anew would have there: patching
    /// a texture and making it whole are the same, at sizes a window has.
    #[test]
    fn a_patch_is_the_whole_picture_s_own_piece() {
        let h = held(0, 69);
        let sheet = &places(0).sheet;
        for size in [[332, 395], [442, 526], [663, 789], PIXELS] {
            let all = [0, 0, size[0], size[1]];
            let whole = shrink(size, all, |x, y| wide(h.pixel(x, y).0));
            let [_, _, w, t, x, y] = sheet[4].1.map(usize::from);
            let to = seen(size, [x, y, x + w, y + t]);
            let piece = shrink(size, to, |x, y| wide(h.pixel(x, y).0));
            for (i, p) in piece.pixels.iter().enumerate() {
                let (px, py) = (to[0] + i % piece.size[0], to[1] + i / piece.size[0]);
                assert_eq!(*p, whole.pixels[py * size[0] + px], "{size:?} {px} {py}");
            }
        }
    }

    /// The files are the ones `picture.py ship` made for the design (their SHA-256 as the
    /// approved boards were drawn with), and together no more than it said.
    #[test]
    fn the_files_are_the_design_s() {
        let hex = cantus_core::audio_edit::wav::sha256_hex;
        let mut said = String::new();
        let mut all = 0;
        for (inst, f) in ["alto", "tenor"].iter().zip(&FILES) {
            for (name, b) in [
                ("", f.rest),
                ("-cut", f.cut),
                ("-keys", f.keys),
                ("-masks", f.masks),
                ("-noche", f.dark),
                ("-papel", f.light),
            ] {
                all += b.len();
                said += &format!("{}  halitus-{inst}{name}.png\n", hex(b));
            }
        }
        let want = include_str!("../../../assets/halitus/SHA256SUMS").replace('\r', "");
        assert_eq!(said, want);
        assert!(all < 1_400_000, "{all} bytes");
    }
}
